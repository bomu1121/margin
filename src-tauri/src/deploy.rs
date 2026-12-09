//! SSH deployment for the private PackRunner panel.
//!
//! The iframe never receives a Tauri handle, a private key or a saved
//! password. It picks a saved target and one of the two fixed PackRunner
//! projects; this module owns host-key verification, SFTP upload, SHA256
//! comparison, atomic directory replacement, backups, rollback and logs.

use std::collections::HashMap;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use chrono::Local;
use russh::ChannelMsg;
use russh::client;
use russh::keys::{HashAlg, PrivateKeyWithHashAlg, PublicKeyOrCertificate, load_secret_key};
use russh_sftp::client::SftpSession;
use russh_sftp::protocol::OpenFlags;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use tauri::{AppHandle, Emitter};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio_util::sync::CancellationToken;
use uuid::Uuid;

use crate::packrunner;

const MAX_ZIP_BYTES: u64 = 512 * 1024 * 1024;
const MAX_LOG_LINES: usize = 900;
const MAX_HISTORY: usize = 100;
const BACKUP_KEEP: usize = 5;
const REMOTE_TIMEOUT: Duration = Duration::from_secs(300);

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct DeployTarget {
    id: String,
    name: String,
    host: String,
    port: u16,
    username: String,
    auth: String,
    private_key_path: Option<String>,
    remote_root: String,
    zip_prefix: Option<String>,
    post_deploy_script: Option<String>,
    host_key_fingerprint: String,
    created_ms: i64,
    updated_ms: i64,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct TargetInput {
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    name: String,
    #[serde(default)]
    host: String,
    #[serde(default)]
    port: Option<u16>,
    #[serde(default)]
    username: String,
    #[serde(default)]
    auth: String,
    #[serde(default)]
    private_key_path: Option<String>,
    #[serde(default)]
    remote_root: String,
    #[serde(default)]
    zip_prefix: Option<String>,
    #[serde(default)]
    post_deploy_script: Option<String>,
    #[serde(default)]
    host_key_fingerprint: String,
    #[serde(default)]
    password: Option<String>,
    #[serde(default)]
    private_key_passphrase: Option<String>,
    #[serde(default)]
    clear_secret: Option<bool>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct DeploySecret {
    password: Option<String>,
    passphrase: Option<String>,
}

impl DeploySecret {
    fn is_empty(&self) -> bool {
        self.password.as_deref().unwrap_or_default().is_empty()
            && self.passphrase.as_deref().unwrap_or_default().is_empty()
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct DeployHistory {
    id: String,
    target_id: String,
    target_name: String,
    project_id: String,
    project_name: String,
    at: i64,
    status: String,
    zip_bytes: u64,
    sha256: String,
    duration_ms: u64,
    remote_root: String,
    backup_path: String,
    log_path: String,
    error: String,
    log_tail: Vec<String>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct DeployProgress {
    request_id: String,
    stage: String,
    percent: u8,
    message: String,
}

#[derive(Clone, Debug)]
struct ObservedKey {
    fingerprint: String,
    algorithm: String,
}

struct HostKeyHandler {
    expected: String,
    allow_unknown: bool,
    observed: Arc<Mutex<Option<ObservedKey>>>,
}

impl client::Handler for HostKeyHandler {
    type Error = russh::Error;

    async fn check_server_key(
        &mut self,
        server_public_key: &PublicKeyOrCertificate,
    ) -> Result<bool, Self::Error> {
        let key = server_public_key.public_key();
        let observed = ObservedKey {
            fingerprint: key.fingerprint(HashAlg::Sha256).to_string(),
            algorithm: format!("{:?}", key.algorithm()),
        };
        let fingerprint = observed.fingerprint.clone();
        if let Ok(mut slot) = self.observed.lock() {
            *slot = Some(observed);
        }
        if self.allow_unknown || self.expected.is_empty() {
            Ok(self.allow_unknown)
        } else {
            Ok(fingerprint == self.expected)
        }
    }
}

#[derive(Debug)]
struct ZipPlan {
    strip_components: u8,
    source_prefix: String,
    entries: usize,
}

struct DeploySuccess {
    backup_path: String,
    strip_components: u8,
    sha256: String,
    zip_bytes: u64,
    duration_ms: u64,
}

pub struct DeployService {
    root: PathBuf,
    app: Option<AppHandle>,
    cancels: Mutex<HashMap<String, CancellationToken>>,
    run_lock: tokio::sync::Mutex<()>,
    config_lock: Mutex<()>,
}

impl DeployService {
    pub fn new(root: PathBuf, app: Option<AppHandle>) -> Self {
        Self {
            root,
            app,
            cancels: Mutex::new(HashMap::new()),
            run_lock: tokio::sync::Mutex::new(()),
            config_lock: Mutex::new(()),
        }
    }

    pub async fn rpc(
        &self,
        method: &str,
        params: Value,
        request_id: Option<String>,
    ) -> Result<Value, String> {
        match method {
            "targets" => Ok(json!({
                "targets": self.target_views()?,
                "history": self.history()?,
            })),
            "history" => Ok(json!(self.history()?)),
            "saveTarget" => self.save_target(&params),
            "deleteTarget" => self.delete_target(&params),
            "probe" => self.probe(&params).await,
            "deploy" => {
                let _guard = self.run_lock.lock().await;
                self.deploy(&params, request_id).await
            }
            "rollback" => {
                let _guard = self.run_lock.lock().await;
                self.rollback(&params, request_id).await
            }
            "cancel" => {
                let id = require_str(&params, "requestId")?;
                Ok(json!(self.cancel(id)))
            }
            other => Err(format!("不支持的 deploy 方法：{other}")),
        }
    }

    pub fn cancel(&self, request_id: &str) -> bool {
        let token = self
            .cancels
            .lock()
            .ok()
            .and_then(|items| items.get(request_id).cloned());
        if let Some(token) = token {
            token.cancel();
            true
        } else {
            false
        }
    }

    fn ensure_dirs(&self) -> Result<(), String> {
        fs::create_dir_all(self.root.join("logs"))
            .map_err(|error| format!("创建部署日志目录失败：{error}"))?;
        fs::create_dir_all(self.root.join("secrets"))
            .map_err(|error| format!("创建部署凭据目录失败：{error}"))?;
        Ok(())
    }

    fn targets_path(&self) -> PathBuf {
        self.root.join("targets.json")
    }

    fn history_path(&self) -> PathBuf {
        self.root.join("history.json")
    }

    fn secret_path(&self, id: &str) -> PathBuf {
        self.root.join("secrets").join(format!("{id}.dpapi"))
    }

    fn logs_dir(&self) -> PathBuf {
        self.root.join("logs")
    }

    fn read_targets(&self) -> Result<Vec<DeployTarget>, String> {
        let path = self.targets_path();
        if !path.is_file() {
            return Ok(Vec::new());
        }
        let raw =
            fs::read_to_string(&path).map_err(|error| format!("读取部署目标失败：{error}"))?;
        if raw.trim().is_empty() {
            return Ok(Vec::new());
        }
        serde_json::from_str(&raw).map_err(|error| format!("部署目标配置损坏：{error}"))
    }

    fn write_targets(&self, targets: &[DeployTarget]) -> Result<(), String> {
        self.ensure_dirs()?;
        let raw = serde_json::to_string_pretty(targets)
            .map_err(|error| format!("序列化部署目标失败：{error}"))?;
        fs::write(self.targets_path(), raw).map_err(|error| format!("保存部署目标失败：{error}"))
    }

    fn target_views(&self) -> Result<Vec<Value>, String> {
        Ok(self
            .read_targets()?
            .into_iter()
            .map(|target| {
                json!({
                    "id": target.id,
                    "name": target.name,
                    "host": target.host,
                    "port": target.port,
                    "username": target.username,
                    "auth": target.auth,
                    "privateKeyPath": target.private_key_path,
                    "remoteRoot": target.remote_root,
                    "zipPrefix": target.zip_prefix,
                    "postDeployScript": target.post_deploy_script,
                    "hostKeyFingerprint": target.host_key_fingerprint,
                    "createdMs": target.created_ms,
                    "updatedMs": target.updated_ms,
                    "hasSecret": self.secret_path(&target.id).is_file(),
                })
            })
            .collect())
    }

    fn history(&self) -> Result<Vec<DeployHistory>, String> {
        let path = self.history_path();
        if !path.is_file() {
            return Ok(Vec::new());
        }
        let raw =
            fs::read_to_string(&path).map_err(|error| format!("读取部署历史失败：{error}"))?;
        if raw.trim().is_empty() {
            return Ok(Vec::new());
        }
        serde_json::from_str(&raw).map_err(|error| format!("部署历史损坏：{error}"))
    }

    fn append_history(&self, item: DeployHistory) -> Result<(), String> {
        let _guard = self
            .config_lock
            .lock()
            .map_err(|_| "部署历史锁不可用".to_string())?;
        self.ensure_dirs()?;
        let mut rows = self.history()?;
        rows.insert(0, item);
        rows.truncate(MAX_HISTORY);
        let raw = serde_json::to_string_pretty(&rows)
            .map_err(|error| format!("序列化部署历史失败：{error}"))?;
        fs::write(self.history_path(), raw).map_err(|error| format!("保存部署历史失败：{error}"))
    }

    fn target(&self, id: &str) -> Result<DeployTarget, String> {
        self.read_targets()?
            .into_iter()
            .find(|target| target.id == id)
            .ok_or_else(|| format!("部署目标不存在：{id}"))
    }

    fn read_secret(&self, id: &str) -> Result<DeploySecret, String> {
        let path = self.secret_path(id);
        if !path.is_file() {
            return Ok(DeploySecret::default());
        }
        let encrypted = fs::read(&path).map_err(|error| format!("读取部署凭据失败：{error}"))?;
        let plain = unprotect_secret(&encrypted)?;
        serde_json::from_slice(&plain).map_err(|error| format!("部署凭据格式损坏：{error}"))
    }

    fn write_secret(&self, id: &str, secret: &DeploySecret) -> Result<(), String> {
        self.ensure_dirs()?;
        let path = self.secret_path(id);
        if secret.is_empty() {
            if path.exists() {
                fs::remove_file(path).map_err(|error| format!("删除部署凭据失败：{error}"))?;
            }
            return Ok(());
        }
        let plain =
            serde_json::to_vec(secret).map_err(|error| format!("序列化部署凭据失败：{error}"))?;
        let encrypted = protect_secret(&plain)?;
        fs::write(path, encrypted).map_err(|error| format!("保存部署凭据失败：{error}"))
    }

    fn save_target(&self, params: &Value) -> Result<Value, String> {
        let input: TargetInput = serde_json::from_value(params.clone())
            .map_err(|error| format!("部署目标参数无效：{error}"))?;
        let mut target = target_from_input(&input, true)?;
        let _guard = self
            .config_lock
            .lock()
            .map_err(|_| "部署目标锁不可用".to_string())?;
        let mut targets = self.read_targets()?;
        if let Some(existing) = targets.iter().find(|item| item.id == target.id) {
            target.created_ms = existing.created_ms;
        }
        let existing_secret = self.read_secret(&target.id).unwrap_or_default();
        let mut secret = DeploySecret::default();
        if input.clear_secret == Some(true) {
            if target.auth == "password" {
                return Err("密码认证必须提供密码".into());
            }
        } else if target.auth == "password" {
            secret.password = nonempty(input.password.clone()).or(existing_secret.password);
            if secret.password.is_none() {
                return Err("密码认证必须提供密码".into());
            }
        } else {
            secret.passphrase =
                nonempty(input.private_key_passphrase.clone()).or(existing_secret.passphrase);
        }
        self.write_secret(&target.id, &secret)?;
        target.updated_ms = now_ms();
        if let Some(existing) = targets.iter_mut().find(|item| item.id == target.id) {
            *existing = target.clone();
        } else {
            targets.push(target.clone());
        }
        targets.sort_by(|left, right| left.name.to_lowercase().cmp(&right.name.to_lowercase()));
        self.write_targets(&targets)?;
        Ok(json!({
            "id": target.id,
            "name": target.name,
            "host": target.host,
            "port": target.port,
            "username": target.username,
            "auth": target.auth,
            "privateKeyPath": target.private_key_path,
            "remoteRoot": target.remote_root,
            "zipPrefix": target.zip_prefix,
            "postDeployScript": target.post_deploy_script,
            "hostKeyFingerprint": target.host_key_fingerprint,
            "createdMs": target.created_ms,
            "updatedMs": target.updated_ms,
            "hasSecret": !secret.is_empty(),
        }))
    }

    fn delete_target(&self, params: &Value) -> Result<Value, String> {
        let id = require_str(params, "id")?;
        let _guard = self
            .config_lock
            .lock()
            .map_err(|_| "部署目标锁不可用".to_string())?;
        let mut targets = self.read_targets()?;
        let before = targets.len();
        targets.retain(|target| target.id != id);
        if targets.len() == before {
            return Ok(json!({ "deleted": false }));
        }
        self.write_targets(&targets)?;
        let secret = self.secret_path(id);
        if secret.exists() {
            fs::remove_file(secret).map_err(|error| format!("删除部署凭据失败：{error}"))?;
        }
        Ok(json!({ "deleted": true }))
    }

    async fn probe(&self, params: &Value) -> Result<Value, String> {
        let input: TargetInput = serde_json::from_value(params.clone())
            .map_err(|error| format!("连接参数无效：{error}"))?;
        let target = target_from_input(&input, false)?;
        let existing = self.read_secret(&target.id).unwrap_or_default();
        let secret = secret_from_input(&target, &input, existing)?;
        let (session, observed) = self.connect_only(&target, &secret, true).await?;
        let value = self.observed_key(&observed);
        let _ = session
            .disconnect(russh::Disconnect::ByApplication, "", "probe complete")
            .await;
        Ok(value)
    }

    async fn connect_only(
        &self,
        target: &DeployTarget,
        secret: &DeploySecret,
        allow_unknown: bool,
    ) -> Result<
        (
            client::Handle<HostKeyHandler>,
            Arc<Mutex<Option<ObservedKey>>>,
        ),
        String,
    > {
        let observed = Arc::new(Mutex::new(None));
        let handler = HostKeyHandler {
            expected: target.host_key_fingerprint.clone(),
            allow_unknown,
            observed: observed.clone(),
        };
        let config = client::Config {
            inactivity_timeout: Some(Duration::from_secs(600)),
            keepalive_interval: Some(Duration::from_secs(30)),
            keepalive_max: 3,
            ..Default::default()
        };
        let connect = tokio::time::timeout(
            Duration::from_secs(20),
            client::connect(
                Arc::new(config),
                (target.host.clone(), target.port),
                handler,
            ),
        )
        .await
        .map_err(|_| format!("连接 {}:{} 超时", target.host, target.port))?;
        let mut session = match connect {
            Ok(session) => session,
            Err(error) => {
                let seen = self.observed_key(&observed);
                if let Some(fingerprint) = seen.get("hostKeyFingerprint").and_then(Value::as_str) {
                    return Err(format!(
                        "SSH 主机密钥校验失败：{error}；服务器当前指纹 {fingerprint}。请重新读取并确认指纹。"
                    ));
                }
                return Err(format!("连接 SSH 失败：{error}"));
            }
        };
        if allow_unknown {
            return Ok((session, observed));
        }
        let authenticated = match target.auth.as_str() {
            "password" => {
                let password = secret
                    .password
                    .as_deref()
                    .filter(|value| !value.is_empty())
                    .ok_or_else(|| "没有可用的 SSH 密码".to_string())?;
                session
                    .authenticate_password(target.username.clone(), password.to_string())
                    .await
                    .map_err(|error| format!("SSH 密码认证失败：{error}"))?
                    .success()
            }
            "key" => {
                let path = target
                    .private_key_path
                    .as_deref()
                    .ok_or_else(|| "没有配置私钥路径".to_string())?;
                let passphrase = secret
                    .passphrase
                    .as_deref()
                    .filter(|value| !value.is_empty());
                let key = load_secret_key(path, passphrase)
                    .map_err(|error| format!("读取私钥失败：{error}"))?;
                let hash = session
                    .best_supported_rsa_hash()
                    .await
                    .map_err(|error| format!("读取 SSH 算法失败：{error}"))?
                    .flatten();
                session
                    .authenticate_publickey(
                        target.username.clone(),
                        PrivateKeyWithHashAlg::new(Arc::new(key), hash),
                    )
                    .await
                    .map_err(|error| format!("SSH 公钥认证失败：{error}"))?
                    .success()
            }
            other => return Err(format!("不支持的认证方式：{other}")),
        };
        if !authenticated {
            return Err("SSH 认证被服务器拒绝".into());
        }
        Ok((session, observed))
    }

    fn observed_key(&self, observed: &Arc<Mutex<Option<ObservedKey>>>) -> Value {
        let value = observed.lock().ok().and_then(|slot| slot.clone());
        match value {
            Some(key) => json!({
                "hostKeyFingerprint": key.fingerprint,
                "hostKeyAlgorithm": key.algorithm,
            }),
            None => json!({}),
        }
    }

    async fn deploy(&self, params: &Value, request_id: Option<String>) -> Result<Value, String> {
        let target_id = require_str(params, "targetId")?.to_string();
        let project_id = require_str(params, "projectId")?.to_string();
        let (project_name, zip_path) = packrunner::project_zip_path(&project_id)?;
        if !zip_path.is_file() {
            return Err(format!(
                "没有找到 {} 的 dist.zip；先在打包台完成构建。",
                project_name
            ));
        }
        let target = self.target(&target_id)?;
        if target.host_key_fingerprint.is_empty() {
            return Err("部署目标还没有确认 SSH 主机指纹".into());
        }
        let secret = self.read_secret(&target.id)?;
        let request_id = request_id
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| format!("deploy-{}", Uuid::new_v4().simple()));
        let history_id = Uuid::new_v4().simple().to_string();
        let token = CancellationToken::new();
        if let Ok(mut items) = self.cancels.lock() {
            items.insert(request_id.clone(), token.clone());
        }
        let started = Instant::now();
        let mut log = Vec::new();
        let result = self
            .deploy_inner(
                &target,
                &secret,
                &project_id,
                &project_name,
                &zip_path,
                &request_id,
                &token,
                &mut log,
            )
            .await;
        if let Ok(mut items) = self.cancels.lock() {
            items.remove(&request_id);
        }
        let log_path = self.write_log(&history_id, &log);
        match result {
            Ok(success) => {
                let item = DeployHistory {
                    id: history_id,
                    target_id: target.id.clone(),
                    target_name: target.name.clone(),
                    project_id: project_id.clone(),
                    project_name: project_name.clone(),
                    at: now_ms(),
                    status: "success".into(),
                    zip_bytes: success.zip_bytes,
                    sha256: success.sha256.clone(),
                    duration_ms: success.duration_ms,
                    remote_root: target.remote_root.clone(),
                    backup_path: success.backup_path.clone(),
                    log_path: log_path.clone(),
                    error: String::new(),
                    log_tail: tail(&log, 40),
                };
                self.append_history(item)?;
                self.emit(&request_id, "done", 100, "部署完成");
                Ok(json!({
                    "targetId": target.id,
                    "targetName": target.name,
                    "projectId": project_id,
                    "projectName": project_name,
                    "remoteRoot": target.remote_root,
                    "backupPath": success.backup_path,
                    "stripComponents": success.strip_components,
                    "sha256": success.sha256,
                    "zipBytes": success.zip_bytes,
                    "durationMs": success.duration_ms,
                    "logPath": log_path,
                    "log": log,
                }))
            }
            Err(error) => {
                let item = DeployHistory {
                    id: history_id,
                    target_id: target.id.clone(),
                    target_name: target.name.clone(),
                    project_id: project_id.clone(),
                    project_name: project_name.clone(),
                    at: now_ms(),
                    status: if error.contains("已取消") {
                        "cancelled"
                    } else {
                        "failed"
                    }
                    .into(),
                    zip_bytes: 0,
                    sha256: String::new(),
                    duration_ms: started.elapsed().as_millis() as u64,
                    remote_root: target.remote_root.clone(),
                    backup_path: String::new(),
                    log_path: log_path.clone(),
                    error: error.clone(),
                    log_tail: tail(&log, 40),
                };
                self.append_history(item)?;
                self.emit(&request_id, "error", 100, &error);
                Err(format!("{error}\n部署日志：{log_path}"))
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    async fn deploy_inner(
        &self,
        target: &DeployTarget,
        secret: &DeploySecret,
        project_id: &str,
        project_name: &str,
        zip_path: &Path,
        request_id: &str,
        token: &CancellationToken,
        log: &mut Vec<String>,
    ) -> Result<DeploySuccess, String> {
        let started = Instant::now();
        self.emit(request_id, "prepare", 2, "检查部署目标与 dist.zip");
        check_cancel(token)?;
        let metadata =
            fs::metadata(zip_path).map_err(|error| format!("读取 dist.zip 信息失败：{error}"))?;
        if metadata.len() == 0 || metadata.len() > MAX_ZIP_BYTES {
            return Err(format!("dist.zip 大小异常：{} 字节", metadata.len()));
        }
        let plan = inspect_zip(zip_path, target.zip_prefix.as_deref())?;
        let local_sha = sha256_file(zip_path)?;
        push_log(
            log,
            request_id,
            self,
            "prepare",
            5,
            format!(
                "{} · {} · {:.1} MB · {}",
                project_name,
                project_id,
                metadata.len() as f64 / 1024.0 / 1024.0,
                local_sha
            ),
        );

        self.emit(request_id, "connect", 10, "建立 SSH 连接并校验主机指纹");
        let (session, _observed) = self.connect_only(target, secret, false).await?;
        check_cancel(token)?;
        self.emit(request_id, "auth", 18, "SSH 认证成功，打开 SFTP");
        let channel = session
            .channel_open_session()
            .await
            .map_err(|error| format!("打开 SSH 通道失败：{error}"))?;
        channel
            .request_subsystem(true, "sftp")
            .await
            .map_err(|error| format!("启动 SFTP 子系统失败：{error}"))?;
        let sftp = SftpSession::new(channel.into_stream())
            .await
            .map_err(|error| format!("初始化 SFTP 失败：{error}"))?;

        let remote = RemotePlan::new(&target.remote_root)?;
        let result = self
            .deploy_remote(
                &session,
                &sftp,
                target,
                zip_path,
                metadata.len(),
                &plan,
                &local_sha,
                &remote,
                request_id,
                token,
                log,
            )
            .await;
        self.emit(request_id, "cleanup", 96, "清理临时文件");
        let cleanup_token = CancellationToken::new();
        let _ = self
            .run_remote(
                &session,
                &format!("rm -rf -- {}", q(&remote.release)),
                request_id,
                "cleanup",
                96,
                &cleanup_token,
                log,
                Duration::from_secs(60),
            )
            .await;
        if result.is_ok() {
            let _ = self
                .prune_backups(&session, &sftp, &remote, request_id, &cleanup_token, log)
                .await;
        }
        let _ = sftp.close().await;
        let _ = session
            .disconnect(russh::Disconnect::ByApplication, "", "deploy complete")
            .await;
        self.emit(request_id, "cleanup", 99, "关闭 SSH 连接");
        match result {
            Ok(mut success) => {
                success.duration_ms = started.elapsed().as_millis() as u64;
                Ok(success)
            }
            Err(error) => Err(error),
        }
    }

    #[allow(clippy::too_many_arguments)]
    async fn deploy_remote(
        &self,
        session: &client::Handle<HostKeyHandler>,
        sftp: &SftpSession,
        target: &DeployTarget,
        zip_path: &Path,
        zip_bytes: u64,
        plan: &ZipPlan,
        local_sha: &str,
        remote: &RemotePlan,
        request_id: &str,
        token: &CancellationToken,
        log: &mut Vec<String>,
    ) -> Result<DeploySuccess, String> {
        check_cancel(token)?;
        self.emit(request_id, "upload", 22, "准备远端临时目录");
        let _ = self
            .run_remote(
                session,
                &format!("rm -rf -- {}", q(&remote.release)),
                request_id,
                "prepare",
                22,
                token,
                log,
                Duration::from_secs(60),
            )
            .await;
        sftp.create_dir(&remote.release)
            .await
            .map_err(|error| format!("创建远端临时目录失败：{error}"))?;
        sftp.create_dir(&remote.extract)
            .await
            .map_err(|error| format!("创建远端解压目录失败：{error}"))?;
        sftp.create_dir(&remote.content)
            .await
            .map_err(|error| format!("创建远端内容目录失败：{error}"))?;
        self.upload_file(
            sftp,
            zip_path,
            zip_bytes,
            &remote.payload,
            request_id,
            token,
        )
        .await?;

        check_cancel(token)?;
        self.emit(request_id, "verify", 58, "校验远端 dist.zip 的 SHA256");
        let remote_sha = self
            .run_remote(
                session,
                &format!("sha256sum -- {}", q(&remote.payload)),
                request_id,
                "verify",
                58,
                token,
                log,
                Duration::from_secs(120),
            )
            .await?
            .split_whitespace()
            .next()
            .unwrap_or_default()
            .to_string();
        if remote_sha != local_sha {
            return Err(format!(
                "远端 SHA256 不一致（本地 {local_sha}，远端 {remote_sha}）。未切换线上目录。"
            ));
        }
        push_log(log, request_id, self, "verify", 62, "SHA256 一致，开始解压");

        check_cancel(token)?;
        self.emit(request_id, "extract", 64, "解压到临时版本目录");
        self.run_remote(
            session,
            &format!(
                "unzip -q -o -- {} -d {}",
                q(&remote.payload),
                q(&remote.extract)
            ),
            request_id,
            "extract",
            64,
            token,
            log,
            REMOTE_TIMEOUT,
        )
        .await?;
        let source = if plan.source_prefix.is_empty() {
            format!("{}/.", remote.extract)
        } else {
            format!("{}/{}/.", remote.extract, plan.source_prefix)
        };
        let source_dir = if plan.source_prefix.is_empty() {
            remote.extract.clone()
        } else {
            format!("{}/{}", remote.extract, plan.source_prefix)
        };
        if !sftp
            .try_exists(&source_dir)
            .await
            .map_err(|error| format!("检查解压结果失败：{error}"))?
        {
            return Err(format!("ZIP 内没有预期的目录：{}", plan.source_prefix));
        }
        self.run_remote(
            session,
            &format!("cp -a -- {} {}", q(&source), q(&remote.content)),
            request_id,
            "extract",
            70,
            token,
            log,
            REMOTE_TIMEOUT,
        )
        .await?;
        if !sftp
            .try_exists(&format!("{}/index.html", remote.content))
            .await
            .map_err(|error| format!("检查 index.html 失败：{error}"))?
        {
            return Err("部署内容缺少 index.html；没有切换线上目录".into());
        }

        check_cancel(token)?;
        let root_exists = sftp
            .try_exists(&target.remote_root)
            .await
            .map_err(|error| format!("检查线上目录失败：{error}"))?;
        let backup = if root_exists {
            self.emit(request_id, "backup", 76, "备份当前线上目录");
            sftp.rename(&target.remote_root, &remote.backup)
                .await
                .map_err(|error| format!("备份线上目录失败：{error}"))?;
            Some(remote.backup.clone())
        } else {
            None
        };

        // 从备份成功开始，线上目录已经不存在；之后的任何失败或取消都必须恢复备份。
        let switched: Result<DeploySuccess, String> = async {
            check_cancel(token)?;
            self.emit(request_id, "switch", 82, "切换到新版本");
            sftp.rename(&remote.content, &target.remote_root)
                .await
                .map_err(|error| format!("切换线上目录失败：{error}"))?;

            if let Some(script) = target.post_deploy_script.as_deref() {
                check_cancel(token)?;
                self.emit(request_id, "script", 88, format!("执行发布后脚本 {script}"));
                let command = format!(
                    "cd -- {} && WENSU_DEPLOY=1 WENSU_BACKUP={} /bin/sh ./{}",
                    q(&target.remote_root),
                    q(backup.as_deref().unwrap_or("")),
                    script
                );
                self.run_remote(
                    session,
                    &command,
                    request_id,
                    "script",
                    88,
                    token,
                    log,
                    REMOTE_TIMEOUT,
                )
                .await
                .map_err(|error| format!("发布后脚本失败：{error}"))?;
            }

            Ok(DeploySuccess {
                backup_path: backup.clone().unwrap_or_default(),
                strip_components: plan.strip_components,
                sha256: local_sha.to_string(),
                zip_bytes,
                duration_ms: 0,
            })
        }
        .await;

        match switched {
            Ok(success) => Ok(success),
            Err(error) => {
                let restore = self
                    .restore_after_failed_switch(
                        session,
                        sftp,
                        target,
                        backup.as_deref(),
                        &remote.replaced,
                        request_id,
                        log,
                    )
                    .await;
                match restore {
                    Ok(()) => Err(format!("{error}（已恢复原版本）")),
                    Err(restore_error) => {
                        Err(format!("{error}；恢复原版本失败：{restore_error}"))
                    }
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    async fn restore_after_failed_switch(
        &self,
        session: &client::Handle<HostKeyHandler>,
        sftp: &SftpSession,
        target: &DeployTarget,
        backup: Option<&str>,
        discard: &str,
        request_id: &str,
        log: &mut Vec<String>,
    ) -> Result<(), String> {
        self.emit(request_id, "restore", 92, "部署失败，恢复原版本");
        let cleanup_token = CancellationToken::new();
        let root_exists = sftp
            .try_exists(&target.remote_root)
            .await
            .map_err(|error| format!("检查线上目录失败：{error}"))?;
        if root_exists {
            if sftp
                .try_exists(discard)
                .await
                .map_err(|error| format!("检查临时目录失败：{error}"))?
            {
                self.run_remote(
                    session,
                    &format!("rm -rf -- {}", q(discard)),
                    request_id,
                    "restore",
                    92,
                    &cleanup_token,
                    log,
                    Duration::from_secs(60),
                )
                .await?;
            }
            sftp.rename(&target.remote_root, discard)
                .await
                .map_err(|error| format!("移开失败的新版本失败：{error}"))?;
        }
        if let Some(backup) = backup {
            sftp.rename(backup, &target.remote_root)
                .await
                .map_err(|error| format!("恢复原版本失败：{error}"))?;
        }
        if root_exists {
            let _ = self
                .run_remote(
                    session,
                    &format!("rm -rf -- {}", q(discard)),
                    request_id,
                    "restore",
                    93,
                    &cleanup_token,
                    log,
                    Duration::from_secs(60),
                )
                .await;
        }
        let message = if backup.is_some() {
            "原版本已恢复"
        } else {
            "已移除失败的新版本"
        };
        push_log(log, request_id, self, "restore", 94, message);
        Ok(())
    }

    async fn upload_file(
        &self,
        sftp: &SftpSession,
        local: &Path,
        total: u64,
        remote: &str,
        request_id: &str,
        token: &CancellationToken,
    ) -> Result<(), String> {
        let mut source = tokio::fs::File::open(local)
            .await
            .map_err(|error| format!("打开 dist.zip 失败：{error}"))?;
        let mut target = sftp
            .open_with_flags(
                remote,
                OpenFlags::CREATE | OpenFlags::TRUNCATE | OpenFlags::WRITE,
            )
            .await
            .map_err(|error| format!("创建远端上传文件失败：{error}"))?;
        let mut buffer = vec![0u8; 256 * 1024];
        let mut sent = 0u64;
        let mut last_percent = 22u8;
        self.emit(request_id, "upload", 22, "上传 dist.zip");
        loop {
            check_cancel(token)?;
            let read = tokio::select! {
                _ = token.cancelled() => return Err("已取消".into()),
                read = source.read(&mut buffer) => read.map_err(|error| format!("读取 dist.zip 失败：{error}"))?,
            };
            if read == 0 {
                break;
            }
            target
                .write_all(&buffer[..read])
                .await
                .map_err(|error| format!("写入远端文件失败：{error}"))?;
            sent += read as u64;
            let percent = 22 + ((sent.saturating_mul(33) / total.max(1)) as u8).min(33);
            if percent >= last_percent + 3 {
                last_percent = percent;
                self.emit(
                    request_id,
                    "upload",
                    percent,
                    format!(
                        "上传 dist.zip · {:.1}%",
                        sent as f64 / total.max(1) as f64 * 100.0
                    ),
                );
            }
        }
        target
            .shutdown()
            .await
            .map_err(|error| format!("完成远端上传失败：{error}"))?;
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    async fn run_remote(
        &self,
        session: &client::Handle<HostKeyHandler>,
        command: &str,
        request_id: &str,
        stage: &str,
        percent: u8,
        token: &CancellationToken,
        log: &mut Vec<String>,
        timeout: Duration,
    ) -> Result<String, String> {
        check_cancel(token)?;
        let future = async {
            let mut channel = session
                .channel_open_session()
                .await
                .map_err(|error| format!("打开远端命令通道失败：{error}"))?;
            channel
                .exec(true, command.as_bytes().to_vec())
                .await
                .map_err(|error| format!("执行远端命令失败：{error}"))?;
            let mut stdout = String::new();
            let mut stderr = String::new();
            let mut pending_out = String::new();
            let mut pending_err = String::new();
            let mut exit = None;
            loop {
                let message = tokio::select! {
                    _ = token.cancelled() => return Err("已取消".into()),
                    message = channel.wait() => message,
                };
                let Some(message) = message else {
                    break;
                };
                match message {
                    ChannelMsg::Data { data } => {
                        let text = String::from_utf8_lossy(&data);
                        append_remote_output(
                            self,
                            request_id,
                            stage,
                            percent,
                            log,
                            &mut stdout,
                            &mut pending_out,
                            &text,
                            "stdout",
                        );
                    }
                    ChannelMsg::ExtendedData { data, .. } => {
                        let text = String::from_utf8_lossy(&data);
                        append_remote_output(
                            self,
                            request_id,
                            stage,
                            percent,
                            log,
                            &mut stderr,
                            &mut pending_err,
                            &text,
                            "stderr",
                        );
                    }
                    ChannelMsg::ExitStatus { exit_status } => exit = Some(exit_status),
                    _ => {}
                }
            }
            flush_remote_line(
                self,
                request_id,
                stage,
                percent,
                log,
                &mut stdout,
                &mut pending_out,
                "stdout",
            );
            flush_remote_line(
                self,
                request_id,
                stage,
                percent,
                log,
                &mut stderr,
                &mut pending_err,
                "stderr",
            );
            if let Some(code) = exit {
                if code != 0 {
                    let output = format!("{stdout}\n{stderr}");
                    let lines: Vec<&str> = output.lines().collect();
                    return Err(format!(
                        "远端命令退出码 {code}：{}",
                        tail(&lines, 8).join("\n")
                    ));
                }
            }
            Ok(stdout)
        };
        tokio::time::timeout(timeout, future)
            .await
            .map_err(|_| format!("远端命令超时（{} 秒）", timeout.as_secs()))?
    }

    async fn prune_backups(
        &self,
        session: &client::Handle<HostKeyHandler>,
        sftp: &SftpSession,
        remote: &RemotePlan,
        request_id: &str,
        token: &CancellationToken,
        log: &mut Vec<String>,
    ) -> Result<(), String> {
        let mut names = Vec::new();
        let mut entries = sftp
            .read_dir(&remote.parent)
            .await
            .map_err(|error| format!("读取远端备份目录失败：{error}"))?;
        while let Some(entry) = entries.next() {
            let name = entry.file_name();
            if entry.file_type().is_dir() && name.starts_with(&remote.backup_prefix) {
                names.push(name);
            }
        }
        names.sort();
        names.reverse();
        for name in names.into_iter().skip(BACKUP_KEEP) {
            let path = join_remote(&remote.parent, &name);
            let _ = self
                .run_remote(
                    session,
                    &format!("rm -rf -- {}", q(&path)),
                    request_id,
                    "cleanup",
                    97,
                    token,
                    log,
                    Duration::from_secs(60),
                )
                .await;
        }
        Ok(())
    }

    async fn rollback(&self, params: &Value, request_id: Option<String>) -> Result<Value, String> {
        let target_id = require_str(params, "targetId")?.to_string();
        let history_id = require_str(params, "historyId")?.to_string();
        let target = self.target(&target_id)?;
        let history = self
            .history()?
            .into_iter()
            .find(|item| item.id == history_id)
            .ok_or_else(|| "找不到这条部署记录".to_string())?;
        if history.backup_path.is_empty() {
            return Err("这条部署记录没有可回滚的备份".into());
        }
        let remote = RemotePlan::new(&target.remote_root)?;
        let backup_prefix = format!("{}/{}", remote.parent, remote.backup_prefix);
        if !history.backup_path.starts_with(&backup_prefix) {
            return Err("部署记录中的备份路径不属于当前目标".into());
        }
        let backup_name = &history.backup_path[backup_prefix.len()..];
        if !valid_component(backup_name, 120) {
            return Err("部署记录中的备份路径不合法".into());
        }
        let request_id = request_id
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| format!("rollback-{}", Uuid::new_v4().simple()));
        let history_row = Uuid::new_v4().simple().to_string();
        let token = CancellationToken::new();
        if let Ok(mut items) = self.cancels.lock() {
            items.insert(request_id.clone(), token.clone());
        }
        let started = Instant::now();
        let mut log = Vec::new();
        self.emit(&request_id, "connect", 8, "连接服务器准备回滚");
        let result: Result<(String, bool), String> = async {
            let secret = self.read_secret(&target.id)?;
            let (session, _) = self.connect_only(&target, &secret, false).await?;
            let channel = session
                .channel_open_session()
                .await
                .map_err(|error| format!("打开 SSH 通道失败：{error}"))?;
            channel
                .request_subsystem(true, "sftp")
                .await
                .map_err(|error| format!("启动 SFTP 失败：{error}"))?;
            let sftp = SftpSession::new(channel.into_stream())
                .await
                .map_err(|error| format!("初始化 SFTP 失败：{error}"))?;
            if !sftp
                .try_exists(&history.backup_path)
                .await
                .map_err(|error| format!("检查备份失败：{error}"))?
            {
                return Err("备份目录已经不存在".into());
            }
            check_cancel(&token)?;
            self.emit(&request_id, "backup", 35, "移开当前版本");
            // 回滚时把当前版本存成标准备份目录，让它参与 BACKUP_KEEP 清理，
            // 而不是留下永不清理的 .wensu-*-replaced-* 目录。
            let replaced = remote.backup.clone();
            let had_current = sftp
                .try_exists(&target.remote_root)
                .await
                .map_err(|error| format!("检查当前版本失败：{error}"))?;
            if had_current {
                sftp.rename(&target.remote_root, &replaced)
                    .await
                    .map_err(|error| format!("移开当前版本失败：{error}"))?;
            }
            self.emit(&request_id, "switch", 75, "恢复备份目录");
            if let Err(error) = sftp.rename(&history.backup_path, &target.remote_root).await {
                if had_current {
                    let _ = sftp.rename(&replaced, &target.remote_root).await;
                }
                return Err(format!("恢复备份失败：{error}"));
            }
            push_log(
                &mut log,
                &request_id,
                self,
                "switch",
                90,
                format!("已恢复 {}", history.backup_path),
            );
            let cleanup_token = CancellationToken::new();
            let _ = self
                .prune_backups(&session, &sftp, &remote, &request_id, &cleanup_token, &mut log)
                .await;
            let _ = sftp.close().await;
            let _ = session
                .disconnect(russh::Disconnect::ByApplication, "", "rollback complete")
                .await;
            Ok((replaced, had_current))
        }
        .await;
        if let Ok(mut items) = self.cancels.lock() {
            items.remove(&request_id);
        }
        let log_path = self.write_log(&history_row, &log);
        match result {
            Ok((replaced, had_current)) => {
                let item = DeployHistory {
                    id: history_row,
                    target_id: target.id.clone(),
                    target_name: target.name.clone(),
                    project_id: history.project_id,
                    project_name: history.project_name,
                    at: now_ms(),
                    status: "rollback".into(),
                    zip_bytes: 0,
                    sha256: String::new(),
                    duration_ms: started.elapsed().as_millis() as u64,
                    remote_root: target.remote_root.clone(),
                    backup_path: if had_current { replaced } else { String::new() },
                    log_path: log_path.clone(),
                    error: String::new(),
                    log_tail: tail(&log, 40),
                };
                self.append_history(item)?;
                self.emit(&request_id, "done", 100, "回滚完成");
                Ok(json!({
                    "targetId": target.id,
                    "targetName": target.name,
                    "remoteRoot": target.remote_root,
                    "durationMs": started.elapsed().as_millis() as u64,
                    "logPath": log_path,
                    "log": log,
                }))
            }
            Err(error) => {
                let item = DeployHistory {
                    id: history_row,
                    target_id: target.id.clone(),
                    target_name: target.name.clone(),
                    project_id: history.project_id,
                    project_name: history.project_name,
                    at: now_ms(),
                    status: "rollbackFailed".into(),
                    zip_bytes: 0,
                    sha256: String::new(),
                    duration_ms: started.elapsed().as_millis() as u64,
                    remote_root: target.remote_root.clone(),
                    backup_path: String::new(),
                    log_path: log_path.clone(),
                    error: error.clone(),
                    log_tail: tail(&log, 40),
                };
                self.append_history(item)?;
                self.emit(&request_id, "error", 100, &error);
                Err(format!("回滚失败：{error}\n部署日志：{log_path}"))
            }
        }
    }

    fn write_log(&self, id: &str, log: &[String]) -> String {
        let _ = self.ensure_dirs();
        let path = self.logs_dir().join(format!("deploy-{id}.log"));
        let _ = fs::write(&path, log.join("\r\n"));
        path.display().to_string()
    }

    fn emit(&self, request_id: &str, stage: &str, percent: u8, message: impl Into<String>) {
        if let Some(app) = &self.app {
            let _ = app.emit(
                "deploy-progress",
                DeployProgress {
                    request_id: request_id.to_string(),
                    stage: stage.to_string(),
                    percent,
                    message: message.into(),
                },
            );
        }
    }
}

struct RemotePlan {
    parent: String,
    release: String,
    extract: String,
    content: String,
    payload: String,
    backup: String,
    replaced: String,
    backup_prefix: String,
}

impl RemotePlan {
    fn new(root: &str) -> Result<Self, String> {
        let (parent, base) =
            split_remote(root).ok_or_else(|| "远端目录必须是绝对路径".to_string())?;
        let suffix = &Uuid::new_v4().simple().to_string()[..10];
        let stamp = Local::now().format("%Y%m%d-%H%M%S").to_string();
        let release = join_remote(&parent, &format!(".wensu-{base}-release-{stamp}-{suffix}"));
        let extract = format!("{release}/extract");
        let content = format!("{release}/content");
        let payload = format!("{release}/dist.zip");
        let backup_prefix = format!(".wensu-{base}-backup-");
        let backup = join_remote(&parent, &format!("{backup_prefix}{stamp}-{suffix}"));
        let replaced = join_remote(&parent, &format!(".wensu-{base}-replaced-{stamp}-{suffix}"));
        Ok(Self {
            parent,
            release,
            extract,
            content,
            payload,
            backup,
            replaced,
            backup_prefix,
        })
    }
}

fn target_from_input(
    input: &TargetInput,
    require_fingerprint: bool,
) -> Result<DeployTarget, String> {
    let id = input
        .id
        .clone()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| format!("deploy-{}", Uuid::new_v4().simple()));
    if !valid_id(&id) {
        return Err("部署目标 id 只能包含字母、数字、下划线和短横线".into());
    }
    let name = input.name.trim();
    if name.is_empty() || name.chars().count() > 64 {
        return Err("部署目标名称需要 1–64 个字符".into());
    }
    let host = input.host.trim();
    if !valid_host(host) {
        return Err("SSH 主机地址无效".into());
    }
    let username = input.username.trim();
    if !valid_component(username, 64) {
        return Err("SSH 用户名只能是字母、数字、点、下划线或短横线".into());
    }
    let auth = match input.auth.as_str() {
        "password" => "password",
        "key" => "key",
        _ => return Err("认证方式只能是 password 或 key".into()),
    };
    let private_key_path = nonempty(input.private_key_path.clone());
    if auth == "key" {
        let path = private_key_path
            .as_deref()
            .ok_or_else(|| "公钥认证需要填写私钥路径".to_string())?;
        if !Path::new(path).is_file() {
            return Err(format!("私钥文件不存在：{path}"));
        }
    }
    let remote_root = normalize_remote_root(&input.remote_root)?;
    let zip_prefix = match nonempty(input.zip_prefix.clone()) {
        Some(value) => Some(normalize_zip_prefix(&value)?),
        None => None,
    };
    let post_deploy_script = nonempty(input.post_deploy_script.clone());
    if let Some(script) = &post_deploy_script {
        validate_script(script)?;
    }
    let fingerprint = input.host_key_fingerprint.trim().to_string();
    if require_fingerprint && !valid_fingerprint(&fingerprint) {
        return Err("请先读取并确认 SSH 主机指纹（SHA256:…）".into());
    }
    let now = now_ms();
    Ok(DeployTarget {
        id,
        name: name.to_string(),
        host: host.to_string(),
        port: input.port.unwrap_or(22),
        username: username.to_string(),
        auth: auth.to_string(),
        private_key_path,
        remote_root,
        zip_prefix,
        post_deploy_script,
        host_key_fingerprint: fingerprint,
        created_ms: now,
        updated_ms: now,
    })
}

fn secret_from_input(
    target: &DeployTarget,
    input: &TargetInput,
    existing: DeploySecret,
) -> Result<DeploySecret, String> {
    if input.clear_secret == Some(true) {
        if target.auth == "password" {
            return Err("密码认证必须提供密码".into());
        }
        return Ok(DeploySecret::default());
    }
    match target.auth.as_str() {
        "password" => {
            let password = nonempty(input.password.clone()).or(existing.password);
            if password.is_none() {
                return Err("密码认证必须提供密码".into());
            }
            Ok(DeploySecret {
                password,
                passphrase: None,
            })
        }
        "key" => Ok(DeploySecret {
            password: None,
            passphrase: nonempty(input.private_key_passphrase.clone()).or(existing.passphrase),
        }),
        other => Err(format!("不支持的认证方式：{other}")),
    }
}

fn inspect_zip(path: &Path, requested_prefix: Option<&str>) -> Result<ZipPlan, String> {
    let file = fs::File::open(path).map_err(|error| format!("打开 dist.zip 失败：{error}"))?;
    let mut archive =
        zip::ZipArchive::new(file).map_err(|error| format!("dist.zip 格式无效：{error}"))?;
    let mut names = Vec::new();
    for index in 0..archive.len() {
        let entry = archive
            .by_index(index)
            .map_err(|error| format!("读取 ZIP 条目失败：{error}"))?;
        let name = entry.name().replace('\\', "/");
        if name.starts_with('/') || name.contains('\0') || name.split('/').any(|part| part == "..")
        {
            return Err(format!("ZIP 包含不安全路径：{name}"));
        }
        if entry.is_dir() {
            continue;
        }
        if entry.unix_mode().is_some_and(|mode| mode & 0o170000 == 0o120000) {
            return Err(format!("ZIP 包含符号链接，拒绝部署：{name}"));
        }
        let parts = name
            .split('/')
            .filter(|part| !part.is_empty() && *part != ".")
            .collect::<Vec<_>>();
        if parts.is_empty() {
            continue;
        }
        names.push(name);
    }
    if names.is_empty() {
        return Err("dist.zip 是空的".into());
    }

    let prefix = match requested_prefix {
        Some(value) => normalize_zip_prefix(value)?,
        None => detect_zip_prefix(&names)?,
    };
    let index_html = if prefix.is_empty() {
        "index.html".to_string()
    } else {
        format!("{prefix}/index.html")
    };
    if !names.iter().any(|name| name == &index_html) {
        return Err(format!(
            "ZIP 内目录 {} 下没有 index.html；请检查 ZIP 内目录是否正确",
            if prefix.is_empty() { "(根目录)" } else { prefix.as_str() }
        ));
    }
    let prefix_dir = format!("{prefix}/");
    let entries = names
        .iter()
        .filter(|name| prefix.is_empty() || name.starts_with(&prefix_dir))
        .count();
    let strip_components = if prefix.is_empty() { 0 } else { prefix.split('/').count() as u8 };
    Ok(ZipPlan {
        strip_components,
        source_prefix: prefix,
        entries,
    })
}

fn detect_zip_prefix(names: &[String]) -> Result<String, String> {
    let mut candidates: Vec<(usize, String)> = Vec::new();
    for name in names {
        if name.rsplit('/').next() != Some("index.html") {
            continue;
        }
        let parent = name.rsplit_once('/').map(|(parent, _)| parent).unwrap_or("");
        let depth = if parent.is_empty() {
            0
        } else {
            parent.split('/').count()
        };
        if !candidates.iter().any(|(_, value)| value == parent) {
            candidates.push((depth, parent.to_string()));
        }
    }
    if candidates.is_empty() {
        return Err("ZIP 里没有 index.html，无法确定部署根目录".into());
    }
    let shallowest = candidates.iter().map(|(depth, _)| *depth).min().unwrap_or(0);
    candidates.retain(|(depth, _)| *depth == shallowest);
    if candidates.len() > 1 {
        let mut values = candidates
            .into_iter()
            .map(|(_, value)| if value.is_empty() { "(根目录)".to_string() } else { value })
            .collect::<Vec<_>>();
        values.sort();
        return Err(format!(
            "ZIP 内有多个 index.html 目录：{}；请在部署目标里填写 ZIP 内目录，例如 dist/production",
            values.join("、")
        ));
    }
    Ok(candidates.remove(0).1)
}

fn normalize_zip_prefix(value: &str) -> Result<String, String> {
    let raw = value.trim();
    if raw.starts_with('/') {
        return Err("ZIP 内目录必须是相对路径，例如 dist/production".into());
    }
    let prefix = raw.trim_end_matches('/');
    if prefix.is_empty() {
        return Ok(String::new());
    }
    if prefix.chars().count() > 240 {
        return Err("ZIP 内目录过长".into());
    }
    let parts = prefix.split('/').collect::<Vec<_>>();
    if parts.len() > 8 {
        return Err("ZIP 内目录最多 8 层".into());
    }
    for part in parts {
        if !valid_component(part, 80) {
            return Err(format!("ZIP 内目录包含不支持的片段：{part}"));
        }
    }
    Ok(prefix.to_string())
}

fn sha256_file(path: &Path) -> Result<String, String> {
    let mut file = fs::File::open(path).map_err(|error| format!("打开 dist.zip 失败：{error}"))?;
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 1024 * 1024];
    loop {
        let read = file
            .read(&mut buffer)
            .map_err(|error| format!("读取 dist.zip 失败：{error}"))?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(hex::encode(hasher.finalize()))
}

fn normalize_remote_root(value: &str) -> Result<String, String> {
    let root = value.trim().trim_end_matches('/');
    if root.is_empty() || !root.starts_with('/') {
        return Err("远端目录必须是绝对路径，例如 /docker/site/model".into());
    }
    if root == "/" {
        return Err("不能把服务器根目录作为部署目标".into());
    }
    if root.chars().count() > 240 {
        return Err("远端目录过长".into());
    }
    for part in root[1..].split('/') {
        if !valid_component(part, 80) {
            return Err(format!("远端目录包含不支持的片段：{part}"));
        }
    }
    Ok(root.to_string())
}

fn validate_script(script: &str) -> Result<(), String> {
    if script.starts_with('/') || script.chars().count() > 160 {
        return Err("发布后脚本必须是远端目录内的相对 .sh 路径".into());
    }
    let parts = script.split('/').collect::<Vec<_>>();
    if parts.is_empty() || parts.len() > 4 || !script.ends_with(".sh") {
        return Err("发布后脚本必须是当前目录内的相对 .sh 文件".into());
    }
    if parts.iter().any(|part| !valid_component(part, 80)) {
        return Err("发布后脚本路径包含不支持的字符".into());
    }
    Ok(())
}

fn valid_component(value: &str, max: usize) -> bool {
    !value.is_empty()
        && value.chars().count() <= max
        && value != "."
        && value != ".."
        && value
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | '-'))
}

fn valid_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 80
        && value
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | '-'))
}

fn valid_host(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 253
        && !value.starts_with('-')
        && !value.ends_with('-')
        && value
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '-' | ':' | '_'))
}

fn valid_fingerprint(value: &str) -> bool {
    value.starts_with("SHA256:") && value.len() >= 20 && !value.chars().any(char::is_whitespace)
}

fn split_remote(path: &str) -> Option<(String, String)> {
    let (parent, base) = path.rsplit_once('/')?;
    Some((
        if parent.is_empty() {
            "/".into()
        } else {
            parent.into()
        },
        base.into(),
    ))
}

fn join_remote(parent: &str, name: &str) -> String {
    if parent == "/" {
        format!("/{name}")
    } else {
        format!("{parent}/{name}")
    }
}

fn q(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\\''"))
}

fn require_str<'a>(params: &'a Value, key: &str) -> Result<&'a str, String> {
    params
        .get(key)
        .and_then(Value::as_str)
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| format!("缺少参数：{key}"))
}

fn nonempty(value: Option<String>) -> Option<String> {
    value.filter(|item| !item.is_empty())
}

fn now_ms() -> i64 {
    Local::now().timestamp_millis()
}

fn check_cancel(token: &CancellationToken) -> Result<(), String> {
    if token.is_cancelled() {
        Err("已取消".into())
    } else {
        Ok(())
    }
}

fn push_log(
    log: &mut Vec<String>,
    request_id: &str,
    service: &DeployService,
    stage: &str,
    percent: u8,
    message: impl Into<String>,
) {
    let message = message.into();
    log.push(message.clone());
    if log.len() > MAX_LOG_LINES {
        log.drain(..log.len() - MAX_LOG_LINES);
    }
    service.emit(request_id, stage, percent, message);
}

#[allow(clippy::too_many_arguments)]
fn append_remote_output(
    service: &DeployService,
    request_id: &str,
    stage: &str,
    percent: u8,
    log: &mut Vec<String>,
    all: &mut String,
    pending: &mut String,
    text: &str,
    stream: &str,
) {
    if all.len() < 256 * 1024 {
        all.push_str(text);
    }
    pending.push_str(text);
    while let Some(index) = pending.find('\n') {
        let line = pending[..index].trim_end_matches('\r').to_string();
        pending.drain(..=index);
        if line.is_empty() {
            continue;
        }
        push_log(
            log,
            request_id,
            service,
            stream,
            percent,
            format!("[{stream}] {line}"),
        );
    }
    let _ = stage;
}

#[allow(clippy::too_many_arguments)]
fn flush_remote_line(
    service: &DeployService,
    request_id: &str,
    stage: &str,
    percent: u8,
    log: &mut Vec<String>,
    _all: &mut String,
    pending: &mut String,
    stream: &str,
) {
    let line = pending.trim_end_matches('\r').to_string();
    pending.clear();
    if !line.is_empty() {
        push_log(
            log,
            request_id,
            service,
            stream,
            percent,
            format!("[{stream}] {line}"),
        );
    }
    let _ = stage;
}

fn tail<T: Clone>(items: &[T], count: usize) -> Vec<T> {
    let start = items.len().saturating_sub(count);
    items[start..].to_vec()
}

#[cfg(windows)]
fn protect_secret(plain: &[u8]) -> Result<Vec<u8>, String> {
    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::Security::Cryptography::{
        CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData,
    };
    let entropy_bytes = b"com.yebian.notes.deploy.v1";
    let input = CRYPT_INTEGER_BLOB {
        cbData: plain.len() as u32,
        pbData: plain.as_ptr() as *mut u8,
    };
    let entropy = CRYPT_INTEGER_BLOB {
        cbData: entropy_bytes.len() as u32,
        pbData: entropy_bytes.as_ptr() as *mut u8,
    };
    let mut output = CRYPT_INTEGER_BLOB {
        cbData: 0,
        pbData: std::ptr::null_mut(),
    };
    let ok = unsafe {
        CryptProtectData(
            &input,
            std::ptr::null(),
            &entropy,
            std::ptr::null(),
            std::ptr::null(),
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut output,
        )
    };
    if ok == 0 {
        return Err(format!(
            "Windows DPAPI 加密凭据失败：{}",
            std::io::Error::last_os_error()
        ));
    }
    let bytes =
        unsafe { std::slice::from_raw_parts(output.pbData, output.cbData as usize).to_vec() };
    unsafe {
        LocalFree(output.pbData as _);
    }
    Ok(bytes)
}

#[cfg(not(windows))]
fn protect_secret(_plain: &[u8]) -> Result<Vec<u8>, String> {
    Err("当前平台不支持 Windows DPAPI 凭据存储".into())
}

#[cfg(windows)]
fn unprotect_secret(encrypted: &[u8]) -> Result<Vec<u8>, String> {
    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::Security::Cryptography::{
        CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptUnprotectData,
    };
    let entropy_bytes = b"com.yebian.notes.deploy.v1";
    let input = CRYPT_INTEGER_BLOB {
        cbData: encrypted.len() as u32,
        pbData: encrypted.as_ptr() as *mut u8,
    };
    let entropy = CRYPT_INTEGER_BLOB {
        cbData: entropy_bytes.len() as u32,
        pbData: entropy_bytes.as_ptr() as *mut u8,
    };
    let mut output = CRYPT_INTEGER_BLOB {
        cbData: 0,
        pbData: std::ptr::null_mut(),
    };
    let ok = unsafe {
        CryptUnprotectData(
            &input,
            std::ptr::null_mut(),
            &entropy,
            std::ptr::null(),
            std::ptr::null(),
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut output,
        )
    };
    if ok == 0 {
        return Err(format!(
            "Windows DPAPI 解密凭据失败：{}",
            std::io::Error::last_os_error()
        ));
    }
    let bytes =
        unsafe { std::slice::from_raw_parts(output.pbData, output.cbData as usize).to_vec() };
    unsafe {
        LocalFree(output.pbData as _);
    }
    Ok(bytes)
}

#[cfg(not(windows))]
fn unprotect_secret(_encrypted: &[u8]) -> Result<Vec<u8>, String> {
    Err("当前平台不支持 Windows DPAPI 凭据存储".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn temp_dir(label: &str) -> PathBuf {
        let path =
            std::env::temp_dir().join(format!("yebian-deploy-{label}-{}", Uuid::new_v4().simple()));
        fs::create_dir_all(&path).unwrap();
        path
    }

    fn write_zip(path: &Path, names: &[&str]) {
        let file = fs::File::create(path).unwrap();
        let mut writer = zip::ZipWriter::new(file);
        let options = zip::write::SimpleFileOptions::default();
        for name in names {
            writer.start_file(*name, options).unwrap();
            writer.write_all(b"test").unwrap();
        }
        writer.finish().unwrap();
    }

    #[test]
    fn remote_staging_paths_stay_under_the_parent() {
        let plan = RemotePlan::new("/docker/site/model").unwrap();
        assert_eq!(plan.parent, "/docker/site");
        assert!(
            plan.release
                .starts_with("/docker/site/.wensu-model-release-")
        );
        assert!(plan.backup.starts_with("/docker/site/.wensu-model-backup-"));
    }

    #[test]
    fn remote_root_rejects_root_and_traversal() {
        assert!(normalize_remote_root("/docker/site/model").is_ok());
        assert!(normalize_remote_root("/").is_err());
        assert!(normalize_remote_root("relative/path").is_err());
        assert!(normalize_remote_root("/docker/../etc").is_err());
        assert!(normalize_remote_root("/docker/site/模型").is_err());
    }

    #[test]
    fn script_must_be_a_local_shell_file() {
        assert!(validate_script("restart.sh").is_ok());
        assert!(validate_script("scripts/restart.sh").is_ok());
        assert!(validate_script("../restart.sh").is_err());
        assert!(validate_script("/tmp/restart.sh").is_err());
        assert!(validate_script("restart.php").is_err());
        assert!(validate_script("restart.sh; rm -rf /").is_err());
    }

    #[test]
    fn zip_plan_detects_packrunner_wrapper() {
        let root = temp_dir("zip-wrapper");
        let path = root.join("dist.zip");
        write_zip(
            &path,
            &["dist/production/index.html", "dist/production/js/app.js"],
        );
        let plan = inspect_zip(&path, None).unwrap();
        assert_eq!(plan.strip_components, 2);
        assert_eq!(plan.source_prefix, "dist/production");
        assert_eq!(plan.entries, 2);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn zip_plan_detects_flat_dist_wrapper() {
        let root = temp_dir("zip-flat");
        let path = root.join("dist.zip");
        write_zip(&path, &["dist/index.html", "dist/assets/index.js"]);
        let plan = inspect_zip(&path, None).unwrap();
        assert_eq!(plan.strip_components, 1);
        assert_eq!(plan.source_prefix, "dist");
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn zip_plan_requires_prefix_when_multiple_apps_exist() {
        let root = temp_dir("zip-multi");
        let path = root.join("dist.zip");
        write_zip(
            &path,
            &[
                "dist/development/index.html",
                "dist/production/index.html",
                "dist/test/index.html",
            ],
        );
        let error = inspect_zip(&path, None).unwrap_err();
        assert!(error.contains("多个 index.html"));
        assert!(error.contains("dist/production"));

        let plan = inspect_zip(&path, Some("dist/production")).unwrap();
        assert_eq!(plan.strip_components, 2);
        assert_eq!(plan.source_prefix, "dist/production");
        assert_eq!(plan.entries, 1);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn zip_plan_rejects_invalid_or_missing_prefix() {
        let root = temp_dir("zip-prefix");
        let path = root.join("dist.zip");
        write_zip(&path, &["dist/production/index.html"]);
        assert!(inspect_zip(&path, Some("/dist")).is_err());
        assert!(inspect_zip(&path, Some("dist/../etc")).is_err());
        assert!(inspect_zip(&path, Some("dist/development")).is_err());
        assert!(inspect_zip(&path, Some("dist/production")).is_ok());
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn zip_plan_rejects_unsafe_paths() {
        let root = temp_dir("zip-unsafe");
        let path = root.join("dist.zip");
        write_zip(&path, &["dist/../index.html"]);
        let error = inspect_zip(&path, None).unwrap_err();
        assert!(error.contains("不安全路径"));
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn zip_plan_rejects_symlink_entries() {
        let root = temp_dir("zip-symlink");
        let path = root.join("dist.zip");
        let file = fs::File::create(&path).unwrap();
        let mut writer = zip::ZipWriter::new(file);
        let options = zip::write::SimpleFileOptions::default();
        writer
            .add_symlink("dist/index.html", "/etc/passwd", options)
            .unwrap();
        writer.finish().unwrap();
        let error = inspect_zip(&path, None).unwrap_err();
        assert!(error.contains("符号链接"));
        let _ = fs::remove_dir_all(root);
    }

    #[cfg(windows)]
    #[test]
    fn dpapi_round_trips_credentials() {
        let plain = br#"{"password":"not-a-real-secret"}"#;
        let encrypted = protect_secret(plain).unwrap();
        assert_ne!(encrypted, plain);
        assert_eq!(unprotect_secret(&encrypted).unwrap(), plain);
    }

    #[tokio::test]
    #[ignore = "network smoke test: requires SSH access to github.com:22"]
    async fn network_smoke_probe_public_host_key() {
        let root = temp_dir("probe-network");
        let key = root.join("id_ed25519");
        fs::write(&key, b"not a real key; probe does not authenticate").unwrap();
        let service = DeployService::new(root.join("state"), None);
        let value = service
            .probe(&json!({
                "name": "github",
                "host": "github.com",
                "port": 22,
                "username": "git",
                "auth": "key",
                "privateKeyPath": key.display().to_string(),
                "remoteRoot": "/tmp/wensu-probe",
            }))
            .await
            .unwrap();
        let fingerprint = value
            .get("hostKeyFingerprint")
            .and_then(Value::as_str)
            .unwrap_or_default();
        assert!(fingerprint.starts_with("SHA256:"));
        assert!(value.get("hostKeyAlgorithm").and_then(Value::as_str).is_some());
        let _ = fs::remove_dir_all(root);
    }
}
