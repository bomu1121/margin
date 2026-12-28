//! SSH deployment for the private PackRunner panel.
//!
//! The iframe never receives a Tauri handle, a private key or a saved
//! password. It picks a saved target and one of the fixed PackRunner
//! projects; this module owns host-key verification, SFTP upload, SHA256
//! comparison, in-place replacement and logs. It never creates remote backup
//! directories or temporary files outside the selected site directories.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::future::Future;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::pin::Pin;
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
const REMOTE_TIMEOUT: Duration = Duration::from_secs(300);

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct DeployTarget {
    id: String,
    name: String,
    #[serde(default)]
    project_id: Option<String>,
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
    project_id: Option<String>,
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
    #[serde(default)]
    sdk_remote_root: String,
    #[serde(default)]
    sdk_zip_bytes: u64,
    #[serde(default)]
    sdk_sha256: String,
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

struct ArtifactPlan {
    label: &'static str,
    zip_path: PathBuf,
    zip_bytes: u64,
    sha256: String,
    zip: ZipPlan,
    remote: RemotePlan,
    required_files: Vec<&'static str>,
}

impl ArtifactPlan {
    fn new(
        label: &'static str,
        zip_path: &Path,
        requested_prefix: Option<&str>,
        required_files: Vec<&'static str>,
        remote: RemotePlan,
    ) -> Result<Self, String> {
        if !zip_path.is_file() {
            return Err(format!("没有找到 {label}：{}", zip_path.display()));
        }
        let metadata =
            fs::metadata(zip_path).map_err(|error| format!("读取 {label} 信息失败：{error}"))?;
        if metadata.len() == 0 || metadata.len() > MAX_ZIP_BYTES {
            return Err(format!("{label}大小异常：{} 字节", metadata.len()));
        }
        let zip = inspect_zip(zip_path, requested_prefix, &required_files)?;
        let sha256 = sha256_file(zip_path)?;
        Ok(Self {
            label,
            zip_path: zip_path.to_path_buf(),
            zip_bytes: metadata.len(),
            sha256,
            zip,
            remote,
            required_files,
        })
    }

    fn is_commit_file(&self, relative_path: &str) -> bool {
        if self.label == "SDK 包" {
            relative_path == "version.json"
        } else {
            relative_path == "index.html"
        }
    }
}

struct PreparedPlan<'a> {
    plan: &'a ArtifactPlan,
    local_dir: PathBuf,
    assets: Vec<(String, u64)>,
    commits: Vec<(String, u64)>,
    file_count: usize,
}

struct LocalWorkDir {
    path: PathBuf,
}

impl LocalWorkDir {
    fn new() -> Result<Self, String> {
        let path = std::env::temp_dir().join(format!("yebian-deploy-{}", Uuid::new_v4().simple()));
        fs::create_dir_all(&path).map_err(|error| format!("创建本机临时目录失败：{error}"))?;
        Ok(Self { path })
    }
}

impl Drop for LocalWorkDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

#[derive(Debug)]
struct ArtifactSuccess {
    remote_root: String,
    strip_components: u8,
    sha256: String,
    zip_bytes: u64,
}

#[derive(Debug)]
struct DeploySuccess {
    main: ArtifactSuccess,
    sdk: Option<ArtifactSuccess>,
    duration_ms: u64,
}

type RemoteFuture<'a, T> = Pin<Box<dyn Future<Output = Result<T, String>> + Send + 'a>>;

trait RemoteOps: Send + Sync {
    fn exists<'a>(&'a self, path: &'a str) -> RemoteFuture<'a, bool>;
    fn create_dir<'a>(&'a self, path: &'a str) -> RemoteFuture<'a, ()>;
    #[allow(clippy::too_many_arguments)]
    fn upload_file<'a>(
        &'a self,
        local: &'a Path,
        remote: &'a str,
        label: &'a str,
        request_id: &'a str,
        token: &'a CancellationToken,
        percent: u8,
    ) -> RemoteFuture<'a, ()>;
    #[allow(clippy::too_many_arguments)]
    fn verify_sha256<'a>(
        &'a self,
        remote_path: &'a str,
        expected: &'a str,
        label: &'a str,
        token: &'a CancellationToken,
    ) -> RemoteFuture<'a, ()>;
    #[allow(clippy::too_many_arguments)]
    fn run_shell<'a>(
        &'a self,
        command: &'a str,
        request_id: &'a str,
        stage: &'a str,
        percent: u8,
        token: &'a CancellationToken,
        log: &'a mut Vec<String>,
        timeout: Duration,
    ) -> RemoteFuture<'a, String>;
}

struct SshRemote<'a> {
    service: &'a DeployService,
    session: &'a client::Handle<HostKeyHandler>,
    sftp: &'a SftpSession,
}

impl RemoteOps for SshRemote<'_> {
    fn exists<'a>(&'a self, path: &'a str) -> RemoteFuture<'a, bool> {
        Box::pin(async move {
            self.sftp
                .try_exists(path)
                .await
                .map_err(|error| format!("检查远端路径失败：{error}"))
        })
    }

    fn create_dir<'a>(&'a self, path: &'a str) -> RemoteFuture<'a, ()> {
        Box::pin(async move {
            self.sftp
                .create_dir(path)
                .await
                .map_err(|error| format!("创建远端目录 {path} 失败：{error}"))
        })
    }

    fn upload_file<'a>(
        &'a self,
        local: &'a Path,
        remote: &'a str,
        label: &'a str,
        request_id: &'a str,
        token: &'a CancellationToken,
        percent: u8,
    ) -> RemoteFuture<'a, ()> {
        Box::pin(async move {
            self.service
                .upload_file(self.sftp, local, remote, label, request_id, token, percent)
                .await
        })
    }

    fn verify_sha256<'a>(
        &'a self,
        remote_path: &'a str,
        expected: &'a str,
        label: &'a str,
        token: &'a CancellationToken,
    ) -> RemoteFuture<'a, ()> {
        Box::pin(async move {
            check_cancel(token)?;
            let mut file = self
                .sftp
                .open(remote_path)
                .await
                .map_err(|error| format!("回读 {label} 失败：{error}"))?;
            let mut hasher = Sha256::new();
            let mut buffer = vec![0u8; 256 * 1024];
            loop {
                let read = tokio::select! {
                    _ = token.cancelled() => return Err("已取消".into()),
                    read = file.read(&mut buffer) => read.map_err(|error| format!("回读 {label} 失败：{error}"))?,
                };
                if read == 0 {
                    break;
                }
                hasher.update(&buffer[..read]);
            }
            let actual = hex::encode(hasher.finalize());
            if actual != expected {
                return Err(format!(
                    "远端 {label} SHA256 不一致（本地 {expected}，远端 {actual}）"
                ));
            }
            Ok(())
        })
    }

    fn run_shell<'a>(
        &'a self,
        command: &'a str,
        request_id: &'a str,
        stage: &'a str,
        percent: u8,
        token: &'a CancellationToken,
        log: &'a mut Vec<String>,
        timeout: Duration,
    ) -> RemoteFuture<'a, String> {
        Box::pin(async move {
            self.service
                .run_remote(
                    self.session,
                    command,
                    request_id,
                    stage,
                    percent,
                    token,
                    log,
                    timeout,
                )
                .await
        })
    }
}

pub struct DeployService {
    root: PathBuf,
    pack_root: PathBuf,
    app: Option<AppHandle>,
    cancels: Mutex<HashMap<String, CancellationToken>>,
    run_lock: tokio::sync::Mutex<()>,
    config_lock: Mutex<()>,
}

impl DeployService {
    pub fn new(root: PathBuf, pack_root: PathBuf, app: Option<AppHandle>) -> Self {
        Self {
            root,
            pack_root,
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
            "duplicateTarget" => self.duplicate_target(&params),
            "deleteTarget" => self.delete_target(&params),
            "probe" => self.probe(&params).await,
            "deploy" => {
                let _guard = self.run_lock.lock().await;
                self.deploy(&params, request_id).await
            }
            "rollback" => Err("部署已改为直接覆盖，不再保留服务器备份，因此不支持回滚。".into()),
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
            .map(|target| target_view_json(&target, self.secret_path(&target.id).is_file()))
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
            if target.project_id.is_none() {
                target.project_id = existing.project_id.clone();
            }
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
        Ok(target_view_json(&target, !secret.is_empty()))
    }

    fn duplicate_target(&self, params: &Value) -> Result<Value, String> {
        let source_id = require_str(params, "sourceId")?;
        let _guard = self
            .config_lock
            .lock()
            .map_err(|_| "部署目标锁不可用".to_string())?;
        let mut targets = self.read_targets()?;
        let source = targets
            .iter()
            .find(|target| target.id == source_id)
            .cloned()
            .ok_or_else(|| format!("源部署目标不存在：{source_id}"))?;
        let source_secret = self.read_secret(&source.id)?;
        if source.auth == "password" && source_secret.password.is_none() {
            return Err("源目标没有可复制的已保存密码，请新建目标并重新输入凭据".into());
        }
        let project_id = match params.get("projectId") {
            Some(Value::String(value)) if !value.trim().is_empty() => {
                Some(value.trim().to_string())
            }
            Some(Value::String(_)) | Some(Value::Null) | None => source.project_id.clone(),
            _ => return Err("部署目标所属项目无效".into()),
        };
        let name = params
            .get("name")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| format!("{} 副本", source.name));
        let requested_remote_root = params
            .get("remoteRoot")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string);
        let source_project = source.project_id.as_deref().unwrap_or("admin");
        let target_project = project_id.as_deref().unwrap_or(source_project);
        let remote_root = match requested_remote_root {
            Some(value) => value,
            None if source_project == target_project => source.remote_root.clone(),
            None => {
                return Err(
                    "复制到其他项目时必须填写新的远端目录，不能沿用原项目的部署路径。".into(),
                );
            }
        };
        let zip_prefix = if is_flat_project(target_project) {
            None
        } else {
            params
                .get("zipPrefix")
                .and_then(Value::as_str)
                .map(str::to_string)
                .or_else(|| source.zip_prefix.clone())
        };
        let input = TargetInput {
            id: None,
            name,
            project_id,
            host: source.host.clone(),
            port: Some(source.port),
            username: source.username.clone(),
            auth: source.auth.clone(),
            private_key_path: source.private_key_path.clone(),
            remote_root,
            zip_prefix,
            post_deploy_script: source.post_deploy_script.clone(),
            host_key_fingerprint: source.host_key_fingerprint.clone(),
            password: None,
            private_key_passphrase: None,
            clear_secret: None,
        };
        let target = target_from_input(&input, true)?;
        let mut secret = DeploySecret::default();
        if target.auth == "password" {
            secret.password = source_secret.password;
        } else {
            secret.passphrase = source_secret.passphrase;
        }
        self.write_secret(&target.id, &secret)?;
        targets.push(target.clone());
        targets.sort_by(|left, right| left.name.to_lowercase().cmp(&right.name.to_lowercase()));
        self.write_targets(&targets)?;
        Ok(target_view_json(&target, !secret.is_empty()))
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
        let target = self.target(&target_id)?;
        validate_target_project(&project_id, target.project_id.as_deref())?;
        let artifacts = packrunner::deploy_artifacts(&project_id, &self.pack_root)?;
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
                &artifacts,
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
                    project_name: artifacts.project_name.clone(),
                    at: now_ms(),
                    status: "success".into(),
                    zip_bytes: success.main.zip_bytes,
                    sha256: success.main.sha256.clone(),
                    duration_ms: success.duration_ms,
                    remote_root: target.remote_root.clone(),
                    sdk_remote_root: success
                        .sdk
                        .as_ref()
                        .map(|item| item.remote_root.clone())
                        .unwrap_or_default(),
                    sdk_zip_bytes: success.sdk.as_ref().map(|item| item.zip_bytes).unwrap_or(0),
                    sdk_sha256: success
                        .sdk
                        .as_ref()
                        .map(|item| item.sha256.clone())
                        .unwrap_or_default(),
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
                    "projectName": artifacts.project_name,
                    "remoteRoot": target.remote_root,
                    "stripComponents": success.main.strip_components,
                    "sha256": success.main.sha256,
                    "zipBytes": success.main.zip_bytes,
                    "sdkRemoteRoot": success.sdk.as_ref().map(|item| item.remote_root.clone()).unwrap_or_default(),
                    "sdkSha256": success.sdk.as_ref().map(|item| item.sha256.clone()).unwrap_or_default(),
                    "sdkZipBytes": success.sdk.as_ref().map(|item| item.zip_bytes).unwrap_or(0),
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
                    project_name: artifacts.project_name.clone(),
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
                    sdk_remote_root: String::new(),
                    sdk_zip_bytes: 0,
                    sdk_sha256: String::new(),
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
        artifacts: &packrunner::DeployArtifacts,
        request_id: &str,
        token: &CancellationToken,
        log: &mut Vec<String>,
    ) -> Result<DeploySuccess, String> {
        let started = Instant::now();
        self.emit(request_id, "prepare", 2, "检查部署目标、主包与 SDK 包");
        check_cancel(token)?;
        let main_remote = RemotePlan::new(&target.remote_root)?;
        let requested_prefix = requested_zip_prefix(project_id, target.zip_prefix.as_deref());
        let mut plans = vec![ArtifactPlan::new(
            "主站包",
            &artifacts.main_zip,
            requested_prefix,
            vec!["index.html"],
            main_remote,
        )?];
        if let Some(sdk_zip) = artifacts.sdk_zip.as_deref() {
            let sdk_remote =
                RemotePlan::sibling(&target.remote_root, packrunner::PORTAL_AUTH_SDK_REMOTE_DIR)?;
            if sdk_remote.root == plans[0].remote.root {
                return Err(
                    "算力端主站远端目录不能就是 portal-auth-sdk；请换一个主站目录。".into(),
                );
            }
            plans.push(ArtifactPlan::new(
                "SDK 包",
                sdk_zip,
                None,
                packrunner::PORTAL_AUTH_SDK_FILES.to_vec(),
                sdk_remote,
            )?);
        }
        for plan in &plans {
            push_log(
                log,
                request_id,
                self,
                "prepare",
                5,
                format!(
                    "{} · {} · {:.1} MB · {}",
                    plan.label,
                    project_id,
                    plan.zip_bytes as f64 / 1024.0 / 1024.0,
                    plan.sha256
                ),
            );
        }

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
        let remote = SshRemote {
            service: self,
            session: &session,
            sftp: &sftp,
        };

        let result = self
            .deploy_remote(&remote, target, &plans, request_id, token, log)
            .await;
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
    async fn deploy_remote<R: RemoteOps>(
        &self,
        remote: &R,
        target: &DeployTarget,
        plans: &[ArtifactPlan],
        request_id: &str,
        token: &CancellationToken,
        log: &mut Vec<String>,
    ) -> Result<DeploySuccess, String> {
        for plan in plans {
            check_cancel(token)?;
            if !remote.exists(&plan.remote.root).await? {
                return Err(format!(
                    "{} 的远端目录不存在：{}；请先在服务器确认该目录，部署不会自动创建站点目录",
                    plan.label, plan.remote.root
                ));
            }
        }

        let work = LocalWorkDir::new()?;
        let mut prepared = Vec::new();
        for (index, plan) in plans.iter().enumerate() {
            check_cancel(token)?;
            self.emit(
                request_id,
                "prepare",
                12 + (index as u8 * 2).min(6),
                format!("准备 {} 本地文件", plan.label),
            );
            let local_dir = work.path.join(format!("plan-{index}"));
            let extracted = extract_zip_for_plan(plan, &local_dir)?;
            let file_count = extracted.len();
            let mut assets = Vec::new();
            let mut commits = Vec::new();
            for rel in extracted {
                let local_path = local_join(&local_dir, &rel);
                let size = fs::metadata(&local_path)
                    .map_err(|error| {
                        format!("读取本地文件 {} 失败：{error}", local_path.display())
                    })?
                    .len();
                if plan.is_commit_file(&rel) {
                    commits.push((rel, size));
                } else {
                    assets.push((rel, size));
                }
            }
            prepared.push(PreparedPlan {
                plan,
                local_dir,
                assets,
                commits,
                file_count,
            });
        }

        let total_bytes = prepared
            .iter()
            .flat_map(|item| item.assets.iter().chain(item.commits.iter()))
            .map(|(_, size)| *size)
            .sum::<u64>()
            .max(1);
        let mut written_bytes = 0u64;
        let mut last_percent = 22u8;
        let mut known_dirs = plans
            .iter()
            .map(|plan| plan.remote.root.clone())
            .collect::<HashSet<_>>();

        for item in &prepared {
            for (rel, size) in &item.assets {
                check_cancel(token)?;
                let local_path = local_join(&item.local_dir, rel);
                let remote_path = join_remote(&item.plan.remote.root, rel);
                let label = format!("{} · {rel}", item.plan.label);
                let percent = upload_percent(written_bytes, *size, total_bytes, 22, 62);
                if percent >= last_percent + 2 {
                    last_percent = percent;
                    self.emit(request_id, "upload", percent, format!("上传 {label}"));
                }
                upload_target_file(
                    remote,
                    &mut known_dirs,
                    &local_path,
                    &remote_path,
                    &label,
                    request_id,
                    token,
                    percent,
                )
                .await?;
                written_bytes = written_bytes.saturating_add(*size);
            }
        }

        for item in prepared.iter().rev() {
            for (rel, size) in &item.commits {
                check_cancel(token)?;
                let local_path = local_join(&item.local_dir, rel);
                let remote_path = join_remote(&item.plan.remote.root, rel);
                let label = format!("{} · {rel}", item.plan.label);
                let percent = upload_percent(written_bytes, *size, total_bytes, 22, 62);
                if percent >= last_percent + 2 {
                    last_percent = percent;
                    self.emit(request_id, "upload", percent, format!("上传 {label}"));
                }
                upload_target_file(
                    remote,
                    &mut known_dirs,
                    &local_path,
                    &remote_path,
                    &label,
                    request_id,
                    token,
                    percent,
                )
                .await?;
                written_bytes = written_bytes.saturating_add(*size);
            }
            self.emit(
                request_id,
                "verify",
                88,
                format!(
                    "{} 已写入 {} 个文件并完成 SHA256 校验",
                    item.plan.label, item.file_count
                ),
            );
            push_log(
                log,
                request_id,
                self,
                "verify",
                88,
                format!(
                    "{} 已直接覆盖到 {}，共 {} 个文件，逐文件 SHA256 校验通过",
                    item.plan.label, item.plan.remote.root, item.file_count
                ),
            );
        }

        if let Some(script) = target.post_deploy_script.as_deref() {
            check_cancel(token)?;
            self.emit(request_id, "script", 90, format!("执行发布后脚本 {script}"));
            let command = format!(
                "cd -- {} && WENSU_DEPLOY=1 /bin/sh ./{}",
                q(&target.remote_root),
                script
            );
            remote
                .run_shell(
                    &command,
                    request_id,
                    "script",
                    90,
                    token,
                    log,
                    REMOTE_TIMEOUT,
                )
                .await
                .map_err(|error| format!("发布后脚本失败：{error}"))?;
        }

        let main = ArtifactSuccess {
            remote_root: plans[0].remote.root.clone(),
            strip_components: plans[0].zip.strip_components,
            sha256: plans[0].sha256.clone(),
            zip_bytes: plans[0].zip_bytes,
        };
        let sdk = plans.get(1).map(|plan| ArtifactSuccess {
            remote_root: plan.remote.root.clone(),
            strip_components: plan.zip.strip_components,
            sha256: plan.sha256.clone(),
            zip_bytes: plan.zip_bytes,
        });
        Ok(DeploySuccess {
            main,
            sdk,
            duration_ms: 0,
        })
    }
    async fn upload_file(
        &self,
        sftp: &SftpSession,
        local: &Path,
        remote: &str,
        label: &str,
        request_id: &str,
        token: &CancellationToken,
        percent: u8,
    ) -> Result<(), String> {
        let mut source = tokio::fs::File::open(local)
            .await
            .map_err(|error| format!("打开 {label} 失败：{error}"))?;
        let mut target = sftp
            .open_with_flags(
                remote,
                OpenFlags::CREATE | OpenFlags::TRUNCATE | OpenFlags::WRITE,
            )
            .await
            .map_err(|error| format!("创建远端上传文件失败：{error}"))?;
        let mut buffer = vec![0u8; 256 * 1024];
        self.emit(request_id, "upload", percent, format!("上传 {label}"));
        loop {
            check_cancel(token)?;
            let read = tokio::select! {
                _ = token.cancelled() => return Err("已取消".into()),
                read = source.read(&mut buffer) => read.map_err(|error| format!("读取 {label} 失败：{error}"))?,
            };
            if read == 0 {
                break;
            }
            target
                .write_all(&buffer[..read])
                .await
                .map_err(|error| format!("写入远端文件失败：{error}"))?;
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

#[derive(Clone, Debug)]
struct RemotePlan {
    root: String,
}

impl RemotePlan {
    fn new(root: &str) -> Result<Self, String> {
        let root = normalize_remote_root(root)?;
        Ok(Self { root })
    }

    fn sibling(root: &str, name: &str) -> Result<Self, String> {
        let root = normalize_remote_root(root)?;
        let (parent, _) =
            split_remote(&root).ok_or_else(|| "远端目录必须是绝对路径".to_string())?;
        Self::new(&join_remote(&parent, name))
    }
}

fn target_view_json(target: &DeployTarget, has_secret: bool) -> Value {
    json!({
        "id": target.id,
        "name": target.name,
        "projectId": target.project_id,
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
        "hasSecret": has_secret,
    })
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
    let project_id = match input.project_id.as_deref().map(str::trim) {
        None | Some("") => None,
        Some("admin") => Some("admin".to_string()),
        Some("computing") => Some("computing".to_string()),
        Some("portal") => Some("portal".to_string()),
        Some(other) => return Err(format!("部署目标所属项目无效：{other}")),
    };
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
    let zip_prefix = if project_id.as_deref().is_some_and(is_flat_project) {
        None
    } else {
        match nonempty(input.zip_prefix.clone()) {
            Some(value) => Some(normalize_zip_prefix(&value)?),
            None => None,
        }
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
        project_id,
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

fn validate_target_project(
    project_id: &str,
    target_project_id: Option<&str>,
) -> Result<(), String> {
    match (project_id, target_project_id) {
        ("admin", None | Some("admin")) => Ok(()),
        ("admin", Some("computing")) => {
            Err("部署目标绑定的是算力端，不能用于管理端；请选择或新增管理端目标。".into())
        }
        ("admin", Some("portal")) => {
            Err("部署目标绑定的是门户端，不能用于管理端；请选择或新增管理端目标。".into())
        }
        ("admin", Some(_)) => {
            Err("部署目标不属于管理端；请选择或新增管理端目标。".into())
        }
        ("computing", Some("computing")) => Ok(()),
        ("computing", Some("portal")) => {
            Err("部署目标绑定的是门户端，不能用于算力端；请选择或新增算力端目标。".into())
        }
        ("computing", _) => Err(
            "部署目标未绑定算力端；请在发布页新增或编辑目标，把所属项目设为「算力端」，并确认远端目录。"
                .into(),
        ),
        ("portal", Some("portal")) => Ok(()),
        ("portal", None) => Err(
            "部署目标未绑定门户端；请在发布页新增或编辑目标，把所属项目设为「门户端」，并确认远端目录。"
                .into(),
        ),
        ("portal", Some(_)) => Err(
            "部署目标绑定的是其他项目，不能用于门户端；请选择或新增门户端目标。".into(),
        ),
        _ => Ok(()),
    }
}

fn is_flat_project(project_id: &str) -> bool {
    matches!(project_id, "computing" | "portal")
}

fn requested_zip_prefix<'a>(project_id: &str, zip_prefix: Option<&'a str>) -> Option<&'a str> {
    if project_id == "admin" {
        zip_prefix
    } else {
        None
    }
}

fn local_join(base: &Path, relative: &str) -> PathBuf {
    relative
        .split('/')
        .fold(base.to_path_buf(), |path, part| path.join(part))
}

fn upload_percent(
    written_bytes: u64,
    current_bytes: u64,
    total_bytes: u64,
    start: u8,
    span: u8,
) -> u8 {
    let total = total_bytes.max(1);
    let done = written_bytes.saturating_add(current_bytes).min(total);
    let ratio = done as f64 / total as f64;
    start.saturating_add(((ratio * span as f64).round() as u8).min(span))
}

fn extract_zip_for_plan(plan: &ArtifactPlan, dest: &Path) -> Result<Vec<String>, String> {
    let archive_name = plan
        .zip_path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("ZIP");
    let prefix = plan.zip.source_prefix.trim_matches('/');
    let prefix_dir = if prefix.is_empty() {
        String::new()
    } else {
        format!("{prefix}/")
    };
    let file = fs::File::open(&plan.zip_path)
        .map_err(|error| format!("打开 {archive_name} 失败：{error}"))?;
    let mut archive =
        zip::ZipArchive::new(file).map_err(|error| format!("{archive_name} 格式无效：{error}"))?;
    fs::create_dir_all(dest).map_err(|error| format!("创建本机临时目录失败：{error}"))?;
    let mut files = Vec::new();
    for index in 0..archive.len() {
        let mut entry = archive
            .by_index(index)
            .map_err(|error| format!("读取 ZIP 条目失败：{error}"))?;
        if entry.is_dir() {
            continue;
        }
        let name = entry.name().replace('\\', "/");
        let normalized = name
            .split('/')
            .filter(|part| !part.is_empty() && *part != ".")
            .collect::<Vec<_>>()
            .join("/");
        if !prefix_dir.is_empty() && !normalized.starts_with(&prefix_dir) {
            continue;
        }
        let relative = if prefix_dir.is_empty() {
            normalized
        } else {
            normalized[prefix_dir.len()..].to_string()
        };
        if relative.is_empty()
            || relative.starts_with('/')
            || relative
                .split('/')
                .any(|part| part.is_empty() || part == "." || part == "..")
        {
            return Err(format!("{archive_name} 包含不安全的文件路径：{relative}"));
        }
        let local_path = local_join(dest, &relative);
        if let Some(parent) = local_path.parent() {
            fs::create_dir_all(parent).map_err(|error| format!("创建本机临时目录失败：{error}"))?;
        }
        let mut output =
            fs::File::create(&local_path).map_err(|error| format!("创建本地文件失败：{error}"))?;
        std::io::copy(&mut entry, &mut output)
            .map_err(|error| format!("解压 {archive_name} 失败：{error}"))?;
        files.push(relative);
    }
    files.sort();
    if files.is_empty() {
        return Err(format!(
            "{archive_name} 在 ZIP 内目录 {} 下没有可部署文件",
            if prefix.is_empty() {
                "(根目录)"
            } else {
                prefix
            }
        ));
    }
    for required in &plan.required_files {
        if !files.iter().any(|relative| relative == required) {
            return Err(format!("{archive_name} 的部署内容缺少必要文件：{required}"));
        }
    }
    Ok(files)
}

async fn ensure_remote_dir<R: RemoteOps>(
    remote: &R,
    known: &mut HashSet<String>,
    path: &str,
) -> Result<(), String> {
    if known.contains(path) {
        return Ok(());
    }
    let mut pending = Vec::new();
    let mut current = path.trim_end_matches('/').to_string();
    loop {
        if known.contains(&current) {
            break;
        }
        if remote.exists(&current).await? {
            known.insert(current.clone());
            break;
        }
        pending.push(current.clone());
        match split_remote(&current) {
            Some((parent, _)) if parent != current => current = parent,
            _ => break,
        }
    }
    for dir in pending.into_iter().rev() {
        remote.create_dir(&dir).await?;
        known.insert(dir);
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
async fn upload_target_file<R: RemoteOps>(
    remote: &R,
    known_dirs: &mut HashSet<String>,
    local: &Path,
    remote_path: &str,
    label: &str,
    request_id: &str,
    token: &CancellationToken,
    percent: u8,
) -> Result<(), String> {
    if let Some((parent, _)) = remote_path.rsplit_once('/') {
        if !parent.is_empty() {
            ensure_remote_dir(remote, known_dirs, parent).await?;
        }
    }
    let expected = sha256_file(local)?;
    remote
        .upload_file(local, remote_path, label, request_id, token, percent)
        .await?;
    remote
        .verify_sha256(remote_path, &expected, label, token)
        .await?;
    Ok(())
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

fn inspect_zip(
    path: &Path,
    requested_prefix: Option<&str>,
    required_files: &[&str],
) -> Result<ZipPlan, String> {
    let archive_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("ZIP");
    let file =
        fs::File::open(path).map_err(|error| format!("打开 {archive_name} 失败：{error}"))?;
    let mut archive =
        zip::ZipArchive::new(file).map_err(|error| format!("{archive_name} 格式无效：{error}"))?;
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
        if entry
            .unix_mode()
            .is_some_and(|mode| mode & 0o170000 == 0o120000)
        {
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
        return Err(format!("{archive_name} 是空的"));
    }

    let prefix = match requested_prefix {
        Some(value) => normalize_zip_prefix(value)?,
        None => detect_zip_prefix(&names, required_files)?,
    };
    let mut missing = Vec::new();
    for file in required_files {
        let required = if prefix.is_empty() {
            (*file).to_string()
        } else {
            format!("{prefix}/{file}")
        };
        if !names.iter().any(|name| name == &required) {
            missing.push(*file);
        }
    }
    if !missing.is_empty() {
        return Err(format!(
            "ZIP 内目录 {} 下缺少 {}；请检查 ZIP 内目录是否正确",
            if prefix.is_empty() {
                "(根目录)"
            } else {
                prefix.as_str()
            },
            missing.join("、")
        ));
    }
    let prefix_dir = format!("{prefix}/");
    let entries = names
        .iter()
        .filter(|name| prefix.is_empty() || name.starts_with(&prefix_dir))
        .count();
    let strip_components = if prefix.is_empty() {
        0
    } else {
        prefix.split('/').count() as u8
    };
    Ok(ZipPlan {
        strip_components,
        source_prefix: prefix,
        entries,
    })
}

fn detect_zip_prefix(names: &[String], required_files: &[&str]) -> Result<String, String> {
    let Some(anchor) = required_files.first() else {
        return Err("没有指定 ZIP 必检文件".into());
    };
    let mut candidates: Vec<(usize, String)> = Vec::new();
    for name in names {
        if name.rsplit('/').next() != Some(*anchor) {
            continue;
        }
        let parent = name
            .rsplit_once('/')
            .map(|(parent, _)| parent)
            .unwrap_or("");
        let complete = required_files.iter().all(|file| {
            let expected = if parent.is_empty() {
                (*file).to_string()
            } else {
                format!("{parent}/{file}")
            };
            names.iter().any(|name| name == &expected)
        });
        if !complete {
            continue;
        }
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
        return Err(format!(
            "ZIP 里没有完整的 {}，无法确定部署根目录",
            required_files.join("、")
        ));
    }
    let shallowest = candidates
        .iter()
        .map(|(depth, _)| *depth)
        .min()
        .unwrap_or(0);
    candidates.retain(|(depth, _)| *depth == shallowest);
    if candidates.len() > 1 {
        let mut values = candidates
            .into_iter()
            .map(|(_, value)| {
                if value.is_empty() {
                    "(根目录)".to_string()
                } else {
                    value
                }
            })
            .collect::<Vec<_>>();
        values.sort();
        return Err(format!(
            "ZIP 内有多个包含 {} 的目录：{}；请在部署目标里填写 ZIP 内目录，例如 dist/production",
            required_files.join("、"),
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
#[path = "deploy_tests.rs"]
mod tests;
