//! SSH deployment for the private PackRunner panel.
//!
//! The iframe never receives a Tauri handle, a private key or a saved
//! password. It picks a saved target and one of the two fixed PackRunner
//! projects; this module owns host-key verification, SFTP upload, SHA256
//! comparison, atomic directory replacement, backups, rollback and logs.

use std::collections::HashMap;
use std::future::Future;
use std::fs;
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
const BACKUP_KEEP: usize = 5;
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
    backup_path: String,
    #[serde(default)]
    sdk_remote_root: String,
    #[serde(default)]
    sdk_backup_path: String,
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
        let metadata = fs::metadata(zip_path)
            .map_err(|error| format!("读取 {label} 信息失败：{error}"))?;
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
}

#[derive(Debug)]
struct ArtifactSuccess {
    remote_root: String,
    backup_path: String,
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
    fn rename<'a>(&'a self, from: &'a str, to: &'a str) -> RemoteFuture<'a, ()>;
    fn list_backup_dirs<'a>(
        &'a self,
        parent: &'a str,
        prefix: &'a str,
    ) -> RemoteFuture<'a, Vec<String>>;
    #[allow(clippy::too_many_arguments)]
    fn upload<'a>(
        &'a self,
        local: &'a Path,
        total: u64,
        remote: &'a str,
        label: &'a str,
        request_id: &'a str,
        token: &'a CancellationToken,
    ) -> RemoteFuture<'a, ()>;
    #[allow(clippy::too_many_arguments)]
    fn verify_sha256<'a>(
        &'a self,
        remote_path: &'a str,
        expected: &'a str,
        label: &'a str,
        request_id: &'a str,
        stage: &'a str,
        percent: u8,
        token: &'a CancellationToken,
        log: &'a mut Vec<String>,
    ) -> RemoteFuture<'a, ()>;
    #[allow(clippy::too_many_arguments)]
    fn extract_zip<'a>(
        &'a self,
        payload: &'a str,
        extract_dir: &'a str,
        request_id: &'a str,
        stage: &'a str,
        percent: u8,
        token: &'a CancellationToken,
        log: &'a mut Vec<String>,
    ) -> RemoteFuture<'a, ()>;
    #[allow(clippy::too_many_arguments)]
    fn copy_tree<'a>(
        &'a self,
        source: &'a str,
        dest: &'a str,
        request_id: &'a str,
        stage: &'a str,
        percent: u8,
        token: &'a CancellationToken,
        log: &'a mut Vec<String>,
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
                .map_err(|error| format!("创建远端临时目录失败：{error}"))
        })
    }

    fn rename<'a>(&'a self, from: &'a str, to: &'a str) -> RemoteFuture<'a, ()> {
        Box::pin(async move {
            self.sftp
                .rename(from, to)
                .await
                .map_err(|error| format!("移动远端目录失败：{error}"))
        })
    }

    fn list_backup_dirs<'a>(
        &'a self,
        parent: &'a str,
        prefix: &'a str,
    ) -> RemoteFuture<'a, Vec<String>> {
        Box::pin(async move {
            let mut names = Vec::new();
            let mut entries = self
                .sftp
                .read_dir(parent)
                .await
                .map_err(|error| format!("读取远端备份目录失败：{error}"))?;
            while let Some(entry) = entries.next() {
                let name = entry.file_name();
                if entry.file_type().is_dir() && name.starts_with(prefix) {
                    names.push(name);
                }
            }
            Ok(names)
        })
    }

    fn upload<'a>(
        &'a self,
        local: &'a Path,
        total: u64,
        remote: &'a str,
        label: &'a str,
        request_id: &'a str,
        token: &'a CancellationToken,
    ) -> RemoteFuture<'a, ()> {
        Box::pin(async move {
            self.service
                .upload_file(
                    self.sftp,
                    local,
                    total,
                    remote,
                    label,
                    request_id,
                    token,
                )
                .await
        })
    }

    fn verify_sha256<'a>(
        &'a self,
        remote_path: &'a str,
        expected: &'a str,
        label: &'a str,
        request_id: &'a str,
        stage: &'a str,
        percent: u8,
        token: &'a CancellationToken,
        log: &'a mut Vec<String>,
    ) -> RemoteFuture<'a, ()> {
        Box::pin(async move {
            let remote_sha = self
                .service
                .run_remote(
                    self.session,
                    &format!("sha256sum -- {}", q(remote_path)),
                    request_id,
                    stage,
                    percent,
                    token,
                    log,
                    Duration::from_secs(120),
                )
                .await?
                .split_whitespace()
                .next()
                .unwrap_or_default()
                .to_string();
            if remote_sha != expected {
                return Err(format!(
                    "远端 {label} SHA256 不一致（本地 {expected}，远端 {remote_sha}）。未切换线上目录。"
                ));
            }
            Ok(())
        })
    }

    fn extract_zip<'a>(
        &'a self,
        payload: &'a str,
        extract_dir: &'a str,
        request_id: &'a str,
        stage: &'a str,
        percent: u8,
        token: &'a CancellationToken,
        log: &'a mut Vec<String>,
    ) -> RemoteFuture<'a, ()> {
        Box::pin(async move {
            self.service
                .run_remote(
                    self.session,
                    &format!("unzip -q -o {} -d {}", q(payload), q(extract_dir)),
                    request_id,
                    stage,
                    percent,
                    token,
                    log,
                    REMOTE_TIMEOUT,
                )
                .await
                .map(|_| ())
        })
    }

    fn copy_tree<'a>(
        &'a self,
        source: &'a str,
        dest: &'a str,
        request_id: &'a str,
        stage: &'a str,
        percent: u8,
        token: &'a CancellationToken,
        log: &'a mut Vec<String>,
    ) -> RemoteFuture<'a, ()> {
        Box::pin(async move {
            self.service
                .run_remote(
                    self.session,
                    &format!("cp -a -- {} {}", q(source), q(dest)),
                    request_id,
                    stage,
                    percent,
                    token,
                    log,
                    REMOTE_TIMEOUT,
                )
                .await
                .map(|_| ())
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
            Some(Value::String(value)) if !value.trim().is_empty() => Some(value.trim().to_string()),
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
        let zip_prefix = if target_project == "computing" {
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
                    backup_path: success.main.backup_path.clone(),
                    sdk_remote_root: success
                        .sdk
                        .as_ref()
                        .map(|item| item.remote_root.clone())
                        .unwrap_or_default(),
                    sdk_backup_path: success
                        .sdk
                        .as_ref()
                        .map(|item| item.backup_path.clone())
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
                    "backupPath": success.main.backup_path,
                    "stripComponents": success.main.strip_components,
                    "sha256": success.main.sha256,
                    "zipBytes": success.main.zip_bytes,
                    "sdkRemoteRoot": success.sdk.as_ref().map(|item| item.remote_root.clone()).unwrap_or_default(),
                    "sdkBackupPath": success.sdk.as_ref().map(|item| item.backup_path.clone()).unwrap_or_default(),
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
                    backup_path: String::new(),
                    sdk_remote_root: String::new(),
                    sdk_backup_path: String::new(),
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
            let sdk_remote = RemotePlan::sibling(
                &target.remote_root,
                packrunner::PORTAL_AUTH_SDK_REMOTE_DIR,
            )?;
            if sdk_remote.root == plans[0].remote.root {
                return Err("算力端主站远端目录不能就是 portal-auth-sdk；请换一个主站目录。".into());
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
        self.emit(
            request_id,
            "preflight",
            19,
            "检查远端命令、发布父目录与写权限",
        );
        let preflight = remote_preflight_command(&plans);
        self.run_remote(
            &session,
            &preflight,
            request_id,
            "preflight",
            19,
            token,
            log,
            Duration::from_secs(30),
        )
        .await?;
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
            .deploy_remote(
                &remote,
                target,
                &plans,
                request_id,
                token,
                log,
            )
            .await;
        self.emit(request_id, "cleanup", 96, "清理临时文件");
        let cleanup_token = CancellationToken::new();
        for plan in &plans {
            let _ = self
                .run_remote(
                    &session,
                    &format!("rm -rf -- {}", q(&plan.remote.release)),
                    request_id,
                    "cleanup",
                    96,
                    &cleanup_token,
                    log,
                    Duration::from_secs(60),
                )
                .await;
        }
        if result.is_ok() {
            for plan in &plans {
                let _ = self
                    .prune_backups(&remote, &plan.remote, request_id, &cleanup_token, log)
                    .await;
            }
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
    async fn deploy_remote<R: RemoteOps>(
        &self,
        remote: &R,
        target: &DeployTarget,
        plans: &[ArtifactPlan],
        request_id: &str,
        token: &CancellationToken,
        log: &mut Vec<String>,
    ) -> Result<DeploySuccess, String> {
        for (index, plan) in plans.iter().enumerate() {
            let base = 22 + (index as u8 * 10).min(20);
            check_cancel(token)?;
            self.emit(
                request_id,
                "upload",
                base,
                format!("准备 {} 远端临时目录", plan.label),
            );
            let _ = remote
                .run_shell(
                    &format!("rm -rf -- {}", q(&plan.remote.release)),
                    request_id,
                    "prepare",
                    base,
                    token,
                    log,
                    Duration::from_secs(60),
                )
                .await;
            remote
                .create_dir(&plan.remote.release)
                .await
                .map_err(|error| format!("创建 {} 远端临时目录失败：{error}", plan.label))?;
            remote
                .create_dir(&plan.remote.extract)
                .await
                .map_err(|error| format!("创建 {} 远端解压目录失败：{error}", plan.label))?;
            remote
                .create_dir(&plan.remote.content)
                .await
                .map_err(|error| format!("创建 {} 远端内容目录失败：{error}", plan.label))?;
            remote
                .upload(
                &plan.zip_path,
                plan.zip_bytes,
                &plan.remote.payload,
                plan.label,
                request_id,
                token,
            )
            .await?;

            check_cancel(token)?;
            self.emit(
                request_id,
                "verify",
                base + 4,
                format!("校验远端 {} 的 SHA256", plan.label),
            );
            remote
                .verify_sha256(
                    &plan.remote.payload,
                    &plan.sha256,
                    plan.label,
                    request_id,
                    "verify",
                    base + 4,
                    token,
                    log,
                )
                .await?;
            push_log(
                log,
                request_id,
                self,
                "verify",
                base + 5,
                format!("{} SHA256 一致，开始解压", plan.label),
            );

            check_cancel(token)?;
            self.emit(
                request_id,
                "extract",
                base + 6,
                format!("解压 {} 到临时版本目录", plan.label),
            );
            remote
                .extract_zip(
                    &plan.remote.payload,
                    &plan.remote.extract,
                request_id,
                "extract",
                base + 6,
                token,
                log,
            )
            .await?;
            let source = if plan.zip.source_prefix.is_empty() {
                format!("{}/.", plan.remote.extract)
            } else {
                format!("{}/{}/.", plan.remote.extract, plan.zip.source_prefix)
            };
            let source_dir = if plan.zip.source_prefix.is_empty() {
                plan.remote.extract.clone()
            } else {
                format!("{}/{}", plan.remote.extract, plan.zip.source_prefix)
            };
            if !remote
                .exists(&source_dir)
                .await
                .map_err(|error| format!("检查 {} 解压结果失败：{error}", plan.label))?
            {
                return Err(format!(
                    "{} 的 ZIP 内没有预期目录：{}",
                    plan.label, plan.zip.source_prefix
                ));
            }
            remote
                .copy_tree(
                    &source,
                    &plan.remote.content,
                request_id,
                "extract",
                base + 8,
                token,
                log,
            )
            .await?;
            for file in &plan.required_files {
                let path = format!("{}/{}", plan.remote.content, file);
                if !remote
                    .exists(&path)
                    .await
                    .map_err(|error| format!("检查 {} 的 {file} 失败：{error}", plan.label))?
                {
                    return Err(format!(
                        "{} 部署内容缺少 {file}；没有切换线上目录",
                        plan.label
                    ));
                }
            }
        }

        // 两个包都完成上传、校验和解压后才动线上目录。
        let mut backups: Vec<Option<String>> = vec![None; plans.len()];
        for (index, plan) in plans.iter().enumerate() {
            check_cancel(token)?;
            let root_exists = remote
                .exists(&plan.remote.root)
                .await
                .map_err(|error| format!("检查 {} 线上目录失败：{error}", plan.label))?;
            if !root_exists {
                continue;
            }
            self.emit(
                request_id,
                "backup",
                76 + (index as u8 * 2).min(4),
                format!("备份当前 {} 线上目录", plan.label),
            );
            if let Err(error) = remote.rename(&plan.remote.root, &plan.remote.backup).await {
                let message = format!("备份 {} 线上目录失败：{error}", plan.label);
                let not_switched = vec![false; plans.len()];
                let restore_errors = self
                    .restore_artifacts(
                        remote,
                        plans,
                        &backups,
                        &not_switched,
                        request_id,
                        log,
                    )
                    .await;
                return Err(with_restore_note(message, restore_errors));
            }
            backups[index] = Some(plan.remote.backup.clone());
        }

        // 从第一次备份成功开始，线上目录已经不存在；之后的任何失败或取消都必须恢复。
        let mut switched = vec![false; plans.len()];
        let main_backup = backups[0].clone().unwrap_or_default();
        let switched_result: Result<(), String> = async {
            for (index, plan) in plans.iter().enumerate() {
                check_cancel(token)?;
                self.emit(
                    request_id,
                    "switch",
                    82 + (index as u8 * 3).min(6),
                    format!("切换到新版本 · {}", plan.label),
                );
                remote
                    .rename(&plan.remote.content, &plan.remote.root)
                    .await
                    .map_err(|error| format!("切换 {} 线上目录失败：{error}", plan.label))?;
                switched[index] = true;
                push_log(
                    log,
                    request_id,
                    self,
                    "switch",
                    86,
                    format!("{} 已切换", plan.label),
                );
            }

            if let Some(script) = target.post_deploy_script.as_deref() {
                check_cancel(token)?;
                self.emit(request_id, "script", 90, format!("执行发布后脚本 {script}"));
                let command = format!(
                    "cd -- {} && WENSU_DEPLOY=1 WENSU_BACKUP={} /bin/sh ./{}",
                    q(&target.remote_root),
                    q(&main_backup),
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
            Ok(())
        }
        .await;

        match switched_result {
            Ok(()) => {
                let main = ArtifactSuccess {
                    remote_root: plans[0].remote.root.clone(),
                    backup_path: backups[0].clone().unwrap_or_default(),
                    strip_components: plans[0].zip.strip_components,
                    sha256: plans[0].sha256.clone(),
                    zip_bytes: plans[0].zip_bytes,
                };
                let sdk = plans.get(1).map(|plan| ArtifactSuccess {
                    remote_root: plan.remote.root.clone(),
                    backup_path: backups[1].clone().unwrap_or_default(),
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
            Err(error) => {
                let restore_errors = self
                    .restore_artifacts(
                        remote,
                        plans,
                        &backups,
                        &switched,
                        request_id,
                        log,
                    )
                    .await;
                Err(with_restore_note(error, restore_errors))
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    async fn restore_artifacts<R: RemoteOps>(
        &self,
        remote: &R,
        plans: &[ArtifactPlan],
        backups: &[Option<String>],
        switched: &[bool],
        request_id: &str,
        log: &mut Vec<String>,
    ) -> Vec<String> {
        self.emit(request_id, "restore", 92, "部署失败，恢复主站包与 SDK 包");
        let cleanup_token = CancellationToken::new();
        let mut errors = Vec::new();
        for (index, plan) in plans.iter().enumerate().rev() {
            let root_exists = match remote.exists(&plan.remote.root).await {
                Ok(value) => value,
                Err(error) => {
                    errors.push(format!("检查 {} 线上目录失败：{error}", plan.label));
                    continue;
                }
            };
            let mut moved_failed = false;
            if root_exists && (switched[index] || backups[index].is_some()) {
                if remote.exists(&plan.remote.replaced).await.unwrap_or(false) {
                    if let Err(error) = remote
                        .run_shell(
                            &format!("rm -rf -- {}", q(&plan.remote.replaced)),
                            request_id,
                            "restore",
                            92,
                            &cleanup_token,
                            log,
                            Duration::from_secs(60),
                        )
                        .await
                    {
                        errors.push(format!("清理 {} 旧临时目录失败：{error}", plan.label));
                        continue;
                    }
                }
                if let Err(error) = remote.rename(&plan.remote.root, &plan.remote.replaced).await {
                    errors.push(format!("移开失败 {} 新版本失败：{error}", plan.label));
                    continue;
                }
                moved_failed = true;
            }
            let restored = match &backups[index] {
                Some(backup) => match remote.rename(backup, &plan.remote.root).await {
                    Ok(()) => true,
                    Err(error) => {
                        errors.push(format!("恢复 {} 原版本失败：{error}", plan.label));
                        false
                    }
                },
                None => false,
            };
            // 恢复成功后清掉失败的新版本；备份恢复失败时保留它，避免线上两份都没了。
            if moved_failed && (restored || backups[index].is_none()) {
                if let Err(error) = remote
                    .run_shell(
                        &format!("rm -rf -- {}", q(&plan.remote.replaced)),
                        request_id,
                        "restore",
                        93,
                        &cleanup_token,
                        log,
                        Duration::from_secs(60),
                    )
                    .await
                {
                    errors.push(format!("清理 {} 失败版本失败：{error}", plan.label));
                }
            }
        }
        if errors.is_empty() {
            push_log(log, request_id, self, "restore", 94, "原版本已恢复");
        } else {
            push_log(
                log,
                request_id,
                self,
                "restore",
                94,
                format!("恢复原版本失败：{}", errors.join("；")),
            );
        }
        errors
    }

    async fn upload_file(
        &self,
        sftp: &SftpSession,
        local: &Path,
        total: u64,
        remote: &str,
        label: &str,
        request_id: &str,
        token: &CancellationToken,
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
        let mut sent = 0u64;
        let mut last_percent = 22u8;
        self.emit(request_id, "upload", 22, format!("上传 {label}"));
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
            sent += read as u64;
            let percent = 22 + ((sent.saturating_mul(33) / total.max(1)) as u8).min(33);
            if percent >= last_percent + 3 {
                last_percent = percent;
                self.emit(
                    request_id,
                    "upload",
                    percent,
                    format!(
                        "上传 {label} · {:.1}%",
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

    async fn prune_backups<R: RemoteOps>(
        &self,
        ops: &R,
        remote: &RemotePlan,
        request_id: &str,
        token: &CancellationToken,
        log: &mut Vec<String>,
    ) -> Result<(), String> {
        let mut names = ops
            .list_backup_dirs(&remote.parent, &remote.backup_prefix)
            .await?;
        names.sort();
        names.reverse();
        for name in names.into_iter().skip(BACKUP_KEEP) {
            let path = join_remote(&remote.parent, &name);
            let _ = ops
                .run_shell(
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

    #[allow(clippy::too_many_arguments)]
    async fn rollback_remote<R: RemoteOps>(
        &self,
        remote: &R,
        target: &DeployTarget,
        history: &DeployHistory,
        main_remote: &RemotePlan,
        sdk_remote: Option<&RemotePlan>,
        sdk_history_backup: Option<&str>,
        request_id: &str,
        token: &CancellationToken,
        log: &mut Vec<String>,
    ) -> Result<(String, bool, String, bool), String> {
        if !remote.exists(&history.backup_path).await? {
            return Err("备份目录已经不存在".into());
        }
        if let Some(backup) = sdk_history_backup {
            if !remote.exists(backup).await? {
                return Err("SDK 备份目录已经不存在".into());
            }
        }
        check_cancel(token)?;
        self.emit(request_id, "backup", 35, "移开当前版本");
        // 回滚时把当前版本存成标准备份目录，让它参与 BACKUP_KEEP 清理，
        // 而不是留下永不清理的 .wensu-*-replaced-* 目录。
        let main_new_backup = main_remote.backup.clone();
        let had_main_current = remote
            .exists(&target.remote_root)
            .await
            .map_err(|error| format!("检查当前版本失败：{error}"))?;
        if had_main_current {
            remote
                .rename(&target.remote_root, &main_new_backup)
                .await
                .map_err(|error| format!("移开当前版本失败：{error}"))?;
        }
        let sdk_new_backup = sdk_remote.map(|plan| plan.backup.clone());
        let had_sdk_current = if let Some(plan) = sdk_remote {
            match remote.exists(&plan.root).await {
                Ok(value) => value,
                Err(error) => {
                    let mut restore_errors = Vec::new();
                    if had_main_current {
                        if let Err(restore_error) = remote
                            .rename(&main_new_backup, &target.remote_root)
                            .await
                        {
                            restore_errors.push(format!("恢复当前主站版本失败：{restore_error}"));
                        }
                    }
                    return Err(with_restore_note(
                        format!("检查当前 SDK 版本失败：{error}"),
                        restore_errors,
                    ));
                }
            }
        } else {
            false
        };
        if had_sdk_current {
            if let (Some(plan), Some(backup)) = (sdk_remote, sdk_new_backup.as_deref()) {
                if let Err(error) = remote.rename(&plan.root, backup).await {
                    let mut restore_errors = Vec::new();
                    if had_main_current {
                        if let Err(restore_error) = remote
                            .rename(&main_new_backup, &target.remote_root)
                            .await
                        {
                            restore_errors.push(format!("恢复当前主站版本失败：{restore_error}"));
                        }
                    }
                    return Err(with_restore_note(
                        format!("移开当前 SDK 版本失败：{error}"),
                        restore_errors,
                    ));
                }
            }
        }
        self.emit(request_id, "switch", 75, "恢复备份目录");
        if let Err(error) = remote
            .rename(&history.backup_path, &target.remote_root)
            .await
        {
            let mut restore_errors = Vec::new();
            if had_main_current {
                if let Err(restore_error) = remote
                    .rename(&main_new_backup, &target.remote_root)
                    .await
                {
                    restore_errors.push(format!("恢复当前主站版本失败：{restore_error}"));
                }
            }
            if had_sdk_current {
                if let (Some(plan), Some(backup)) = (sdk_remote, sdk_new_backup.as_deref()) {
                    if let Err(restore_error) = remote.rename(backup, &plan.root).await {
                        restore_errors.push(format!("恢复当前 SDK 版本失败：{restore_error}"));
                    }
                }
            }
            return Err(with_restore_note(
                format!("恢复主站包备份失败：{error}"),
                restore_errors,
            ));
        }
        if let (Some(plan), Some(backup)) = (sdk_remote, sdk_history_backup) {
            if let Err(error) = remote.rename(backup, &plan.root).await {
                let mut restore_errors = Vec::new();
                if let Err(restore_error) = remote
                    .rename(&target.remote_root, &history.backup_path)
                    .await
                {
                    restore_errors.push(format!("放回原主站备份失败：{restore_error}"));
                }
                if had_main_current {
                    if let Err(restore_error) = remote
                        .rename(&main_new_backup, &target.remote_root)
                        .await
                    {
                        restore_errors.push(format!("恢复当前主站版本失败：{restore_error}"));
                    }
                }
                if had_sdk_current {
                    if let Some(current) = sdk_new_backup.as_deref() {
                        if let Err(restore_error) = remote.rename(current, &plan.root).await {
                            restore_errors.push(format!("恢复当前 SDK 版本失败：{restore_error}"));
                        }
                    }
                }
                return Err(with_restore_note(
                    format!("恢复 SDK 包备份失败：{error}"),
                    restore_errors,
                ));
            }
        }
        push_log(
            log,
            request_id,
            self,
            "switch",
            90,
            if sdk_remote.is_some() {
                "已恢复主站包与 SDK 包".to_string()
            } else {
                format!("已恢复 {}", history.backup_path)
            },
        );
        let cleanup_token = CancellationToken::new();
        let _ = self
            .prune_backups(remote, main_remote, request_id, &cleanup_token, log)
            .await;
        if let Some(plan) = sdk_remote {
            let _ = self
                .prune_backups(remote, plan, request_id, &cleanup_token, log)
                .await;
        }
        Ok((
            main_new_backup,
            had_main_current,
            sdk_new_backup.unwrap_or_default(),
            had_sdk_current,
        ))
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
        validate_rollback_history(&target, &history)?;
        if history.backup_path.is_empty() {
            return Err("这条部署记录没有可回滚的备份".into());
        }
        let main_remote = RemotePlan::new(&target.remote_root)?;
        validate_history_backup(&main_remote, &history.backup_path, "主站包")?;
        let sdk_remote = if history.sdk_remote_root.is_empty() {
            None
        } else {
            let expected = RemotePlan::sibling(
                &target.remote_root,
                packrunner::PORTAL_AUTH_SDK_REMOTE_DIR,
            )?;
            if expected.root != history.sdk_remote_root {
                return Err("部署记录中的 SDK 目录不属于当前目标".into());
            }
            Some(expected)
        };
        let sdk_history_backup = match (&sdk_remote, history.sdk_backup_path.as_str()) {
            (Some(plan), path) if !path.is_empty() => {
                validate_history_backup(plan, path, "SDK 包")?;
                Some(path.to_string())
            }
            _ => None,
        };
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
        let result: Result<(String, bool, String, bool), String> = async {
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
            let result = {
                let remote = SshRemote {
                    service: self,
                    session: &session,
                    sftp: &sftp,
                };
                self.rollback_remote(
                    &remote,
                    &target,
                    &history,
                    &main_remote,
                    sdk_remote.as_ref(),
                    sdk_history_backup.as_deref(),
                    &request_id,
                    &token,
                    &mut log,
                )
                .await
            };
            let _ = sftp.close().await;
            let _ = session
                .disconnect(russh::Disconnect::ByApplication, "", "rollback complete")
                .await;
            result
        }
        .await;
        if let Ok(mut items) = self.cancels.lock() {
            items.remove(&request_id);
        }
        let log_path = self.write_log(&history_row, &log);
        match result {
            Ok((main_backup, had_main_current, sdk_backup, had_sdk_current)) => {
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
                    backup_path: if had_main_current {
                        main_backup
                    } else {
                        String::new()
                    },
                    sdk_remote_root: sdk_remote
                        .as_ref()
                        .map(|plan| plan.root.clone())
                        .unwrap_or_default(),
                    sdk_backup_path: if had_sdk_current {
                        sdk_backup
                    } else {
                        String::new()
                    },
                    sdk_zip_bytes: 0,
                    sdk_sha256: String::new(),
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
                    sdk_remote_root: String::new(),
                    sdk_backup_path: String::new(),
                    sdk_zip_bytes: 0,
                    sdk_sha256: String::new(),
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

#[derive(Clone, Debug)]
struct RemotePlan {
    root: String,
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
        let root = normalize_remote_root(root)?;
        Self::from_normalized_root(root)
    }

    fn sibling(root: &str, name: &str) -> Result<Self, String> {
        let root = normalize_remote_root(root)?;
        let (parent, _) = split_remote(&root)
            .ok_or_else(|| "远端目录必须是绝对路径".to_string())?;
        Self::from_normalized_root(join_remote(&parent, name))
    }

    fn from_normalized_root(root: String) -> Result<Self, String> {
        let (parent, base) =
            split_remote(&root).ok_or_else(|| "远端目录必须是绝对路径".to_string())?;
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
            root,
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
    let zip_prefix = if project_id.as_deref() == Some("computing") {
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

fn validate_target_project(project_id: &str, target_project_id: Option<&str>) -> Result<(), String> {
    match (project_id, target_project_id) {
        ("admin", None | Some("admin")) => Ok(()),
        ("admin", Some("computing")) => {
            Err("部署目标绑定的是算力端，不能用于管理端；请选择或新增管理端目标。".into())
        }
        ("computing", Some("computing")) => Ok(()),
        ("computing", _) => Err(
            "部署目标未绑定算力端；请在发布页新增或编辑目标，把所属项目设为「算力端」，并确认远端目录。"
                .into(),
        ),
        _ => Ok(()),
    }
}

fn requested_zip_prefix<'a>(project_id: &str, zip_prefix: Option<&'a str>) -> Option<&'a str> {
    if project_id == "admin" {
        zip_prefix
    } else {
        None
    }
}

fn remote_preflight_command(plans: &[ArtifactPlan]) -> String {
    let mut parents: Vec<String> = Vec::new();
    for plan in plans {
        if !parents.iter().any(|parent| parent == &plan.remote.parent) {
            parents.push(plan.remote.parent.clone());
        }
    }
    if parents.is_empty() {
        return String::new();
    }
    let quoted_parents = parents
        .iter()
        .map(|parent| q(parent))
        .collect::<Vec<_>>()
        .join(" ");
    format!(
        "for tool in sha256sum unzip cp rm; do command -v \"$tool\" >/dev/null 2>&1 || {{ echo \"远端缺少命令：$tool\" >&2; exit 127; }}; done\nfor dir in {quoted_parents}; do test -d \"$dir\" || {{ echo \"远端发布父目录不存在：$dir\" >&2; exit 126; }}; test -w \"$dir\" || {{ echo \"远端发布父目录不可写：$dir\" >&2; exit 126; }}; done"
    )
}

fn validate_rollback_history(target: &DeployTarget, history: &DeployHistory) -> Result<(), String> {
    if history.target_id != target.id {
        return Err("这条部署记录不属于当前目标，不能用当前目标的凭据回滚".into());
    }
    if history.remote_root != target.remote_root {
        return Err(
            "部署目标的远端目录已变更，不能回滚旧记录；请先恢复原远端目录或选择对应目标".into(),
        );
    }
    if !matches!(history.status.as_str(), "success" | "rollback") {
        return Err("这条部署记录不是可回滚状态".into());
    }
    validate_target_project(&history.project_id, target.project_id.as_deref())?;
    if !history.sdk_backup_path.is_empty() && history.sdk_remote_root.is_empty() {
        return Err("部署记录中的 SDK 备份路径缺少远端目录".into());
    }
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
    let file = fs::File::open(path).map_err(|error| format!("打开 {archive_name} 失败：{error}"))?;
    let mut archive = zip::ZipArchive::new(file)
        .map_err(|error| format!("{archive_name} 格式无效：{error}"))?;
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
            if prefix.is_empty() { "(根目录)" } else { prefix.as_str() },
            missing.join("、")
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

fn detect_zip_prefix(names: &[String], required_files: &[&str]) -> Result<String, String> {
    let Some(anchor) = required_files.first() else {
        return Err("没有指定 ZIP 必检文件".into());
    };
    let mut candidates: Vec<(usize, String)> = Vec::new();
    for name in names {
        if name.rsplit('/').next() != Some(*anchor) {
            continue;
        }
        let parent = name.rsplit_once('/').map(|(parent, _)| parent).unwrap_or("");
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
    let shallowest = candidates.iter().map(|(depth, _)| *depth).min().unwrap_or(0);
    candidates.retain(|(depth, _)| *depth == shallowest);
    if candidates.len() > 1 {
        let mut values = candidates
            .into_iter()
            .map(|(_, value)| if value.is_empty() { "(根目录)".to_string() } else { value })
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

fn validate_history_backup(
    plan: &RemotePlan,
    backup_path: &str,
    label: &str,
) -> Result<(), String> {
    let backup_prefix = format!("{}/{}", plan.parent, plan.backup_prefix);
    if !backup_path.starts_with(&backup_prefix) {
        return Err(format!("部署记录中的 {label} 备份路径不属于当前目标"));
    }
    let backup_name = &backup_path[backup_prefix.len()..];
    if !valid_component(backup_name, 120) {
        return Err(format!("部署记录中的 {label} 备份路径不合法"));
    }
    Ok(())
}

fn with_restore_note(error: String, restore_errors: Vec<String>) -> String {
    if restore_errors.is_empty() {
        format!("{error}（已恢复原版本）")
    } else {
        format!("{error}；恢复原版本失败：{}", restore_errors.join("；"))
    }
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
    use std::collections::{HashMap, HashSet};
    use std::io::{Cursor, Write};

    fn temp_dir(label: &str) -> PathBuf {
        let path =
            std::env::temp_dir().join(format!("yebian-deploy-{label}-{}", Uuid::new_v4().simple()));
        fs::create_dir_all(&path).unwrap();
        path
    }

    fn write_zip(path: &Path, names: &[&str]) {
        let files = names
            .iter()
            .map(|name| (*name, b"test".as_slice()))
            .collect::<Vec<_>>();
        write_zip_files(path, &files);
    }

    fn write_zip_files(path: &Path, files: &[(&str, &[u8])]) {
        let file = fs::File::create(path).unwrap();
        let mut writer = zip::ZipWriter::new(file);
        let options = zip::write::SimpleFileOptions::default();
        for (name, content) in files {
            writer.start_file(*name, options).unwrap();
            writer.write_all(content).unwrap();
        }
        writer.finish().unwrap();
    }

    #[derive(Default)]
    struct FakeRemote {
        dirs: Mutex<HashSet<String>>,
        files: Mutex<HashMap<String, Vec<u8>>>,
        fail_upload: Mutex<Option<String>>,
        fail_rename_from: Mutex<Option<String>>,
        fail_rename_to: Mutex<Option<String>>,
        fail_shell_contains: Mutex<Option<String>>,
    }

    impl FakeRemote {
        fn new() -> Self {
            let fake = Self::default();
            fake.ensure_dir("/");
            fake
        }

        fn ensure_dir(&self, path: &str) {
            let mut dirs = self.dirs.lock().unwrap();
            ensure_dir_locked(&mut dirs, path);
        }

        fn put_file(&self, path: &str, bytes: &[u8]) {
            let mut dirs = self.dirs.lock().unwrap();
            if let Some((parent, _)) = path.rsplit_once('/') {
                ensure_dir_locked(&mut dirs, if parent.is_empty() { "/" } else { parent });
            }
            drop(dirs);
            self.files
                .lock()
                .unwrap()
                .insert(path.to_string(), bytes.to_vec());
        }

        fn file(&self, path: &str) -> Option<Vec<u8>> {
            self.files.lock().unwrap().get(path).cloned()
        }

        fn has(&self, path: &str) -> bool {
            self.files.lock().unwrap().contains_key(path)
                || self.dirs.lock().unwrap().contains(path)
        }

        fn remove_path(&self, path: &str) {
            let prefix = format!("{path}/");
            let mut dirs = self.dirs.lock().unwrap();
            dirs.retain(|item| item != path && !item.starts_with(&prefix));
            drop(dirs);
            let mut files = self.files.lock().unwrap();
            files.retain(|item, _| item != path && !item.starts_with(&prefix));
        }

        fn set_failure(slot: &Mutex<Option<String>>, value: &str) {
            *slot.lock().unwrap() = Some(value.to_string());
        }

        fn take_failure(slot: &Mutex<Option<String>>, value: &str) -> bool {
            let mut guard = slot.lock().unwrap();
            if guard
                .as_deref()
                .is_some_and(|pattern| value.contains(pattern))
            {
                *guard = None;
                true
            } else {
                false
            }
        }
    }

    fn ensure_dir_locked(dirs: &mut HashSet<String>, path: &str) {
        let mut current = String::new();
        for part in path.trim_matches('/').split('/').filter(|part| !part.is_empty()) {
            current.push('/');
            current.push_str(part);
            dirs.insert(current.clone());
        }
    }

    impl RemoteOps for FakeRemote {
        fn exists<'a>(&'a self, path: &'a str) -> RemoteFuture<'a, bool> {
            Box::pin(async move { Ok(self.has(path)) })
        }

        fn create_dir<'a>(&'a self, path: &'a str) -> RemoteFuture<'a, ()> {
            Box::pin(async move {
                self.ensure_dir(path);
                Ok(())
            })
        }

        fn rename<'a>(&'a self, from: &'a str, to: &'a str) -> RemoteFuture<'a, ()> {
            Box::pin(async move {
                if Self::take_failure(&self.fail_rename_from, from) {
                    return Err("模拟移动源目录失败".into());
                }
                if Self::take_failure(&self.fail_rename_to, to) {
                    return Err("模拟移动目标目录失败".into());
                }
                let mut dirs = self.dirs.lock().unwrap();
                let mut files = self.files.lock().unwrap();
                if dirs.contains(to) || files.contains_key(to) {
                    return Err("模拟目标已存在".into());
                }
                let dir_prefix = format!("{from}/");
                let dir_keys = dirs
                    .iter()
                    .filter(|item| item.as_str() == from || item.starts_with(&dir_prefix))
                    .cloned()
                    .collect::<Vec<_>>();
                let file_prefix = format!("{from}/");
                let file_keys = files
                    .keys()
                    .filter(|item| item.as_str() == from || item.starts_with(&file_prefix))
                    .cloned()
                    .collect::<Vec<_>>();
                if dir_keys.is_empty() && file_keys.is_empty() {
                    return Err("模拟源目录不存在".into());
                }
                if let Some((parent, _)) = to.rsplit_once('/') {
                    ensure_dir_locked(&mut dirs, if parent.is_empty() { "/" } else { parent });
                }
                for key in dir_keys {
                    dirs.remove(&key);
                    dirs.insert(format!("{to}{}", &key[from.len()..]));
                }
                for key in file_keys {
                    let bytes = files.remove(&key).unwrap();
                    files.insert(format!("{to}{}", &key[from.len()..]), bytes);
                }
                Ok(())
            })
        }

        fn list_backup_dirs<'a>(
            &'a self,
            parent: &'a str,
            prefix: &'a str,
        ) -> RemoteFuture<'a, Vec<String>> {
            Box::pin(async move {
                let dirs = self.dirs.lock().unwrap();
                let parent_prefix = format!("{parent}/");
                let mut names = dirs
                    .iter()
                    .filter_map(|item| item.strip_prefix(&parent_prefix))
                    .filter(|name| !name.is_empty() && !name.contains('/') && name.starts_with(prefix))
                    .map(str::to_string)
                    .collect::<Vec<_>>();
                names.sort();
                Ok(names)
            })
        }

        fn upload<'a>(
            &'a self,
            local: &'a Path,
            _total: u64,
            remote: &'a str,
            label: &'a str,
            _request_id: &'a str,
            _token: &'a CancellationToken,
        ) -> RemoteFuture<'a, ()> {
            Box::pin(async move {
                if Self::take_failure(&self.fail_upload, label) {
                    return Err("模拟上传失败".into());
                }
                let bytes = fs::read(local).map_err(|error| format!("读取本地包失败：{error}"))?;
                self.put_file(remote, &bytes);
                Ok(())
            })
        }

        fn verify_sha256<'a>(
            &'a self,
            remote_path: &'a str,
            expected: &'a str,
            label: &'a str,
            _request_id: &'a str,
            _stage: &'a str,
            _percent: u8,
            _token: &'a CancellationToken,
            _log: &'a mut Vec<String>,
        ) -> RemoteFuture<'a, ()> {
            Box::pin(async move {
                let bytes = self
                    .file(remote_path)
                    .ok_or_else(|| format!("模拟远端缺少待校验包：{remote_path}"))?;
                let mut hasher = Sha256::new();
                hasher.update(&bytes);
                let actual = hex::encode(hasher.finalize());
                if actual != expected {
                    return Err(format!("远端 {label} SHA256 不一致"));
                }
                Ok(())
            })
        }

        fn extract_zip<'a>(
            &'a self,
            payload: &'a str,
            extract_dir: &'a str,
            _request_id: &'a str,
            _stage: &'a str,
            _percent: u8,
            _token: &'a CancellationToken,
            _log: &'a mut Vec<String>,
        ) -> RemoteFuture<'a, ()> {
            Box::pin(async move {
                let bytes = self
                    .file(payload)
                    .ok_or_else(|| "模拟远端缺少 ZIP".to_string())?;
                let mut archive = zip::ZipArchive::new(Cursor::new(bytes))
                    .map_err(|error| format!("模拟解压失败：{error}"))?;
                for index in 0..archive.len() {
                    let mut entry = archive
                        .by_index(index)
                        .map_err(|error| format!("模拟读取条目失败：{error}"))?;
                    let name = entry.name().replace('\\', "/");
                    let target = format!("{extract_dir}/{}", name.trim_start_matches('/'));
                    if entry.is_dir() {
                        self.ensure_dir(target.trim_end_matches('/'));
                        continue;
                    }
                    let mut content = Vec::new();
                    entry
                        .read_to_end(&mut content)
                        .map_err(|error| format!("模拟读取 ZIP 内容失败：{error}"))?;
                    self.put_file(&target, &content);
                }
                Ok(())
            })
        }

        fn copy_tree<'a>(
            &'a self,
            source: &'a str,
            dest: &'a str,
            _request_id: &'a str,
            _stage: &'a str,
            _percent: u8,
            _token: &'a CancellationToken,
            _log: &'a mut Vec<String>,
        ) -> RemoteFuture<'a, ()> {
            Box::pin(async move {
                let base = source.trim_end_matches("/.").trim_end_matches('/');
                let prefix = format!("{base}/");
                let entries = self
                    .files
                    .lock()
                    .unwrap()
                    .iter()
                    .filter(|(path, _)| path.as_str() == base || path.starts_with(&prefix))
                    .map(|(path, bytes)| (path.clone(), bytes.clone()))
                    .collect::<Vec<_>>();
                if entries.is_empty() {
                    return Err(format!("模拟复制源目录不存在：{base}"));
                }
                self.ensure_dir(dest);
                for (path, bytes) in entries {
                    let suffix = path.strip_prefix(base).unwrap_or(&path);
                    let suffix = suffix.trim_start_matches('/');
                    let target = if suffix.is_empty() {
                        dest.to_string()
                    } else {
                        format!("{dest}/{suffix}")
                    };
                    self.put_file(&target, &bytes);
                }
                Ok(())
            })
        }

        fn run_shell<'a>(
            &'a self,
            command: &'a str,
            _request_id: &'a str,
            _stage: &'a str,
            _percent: u8,
            _token: &'a CancellationToken,
            _log: &'a mut Vec<String>,
            _timeout: Duration,
        ) -> RemoteFuture<'a, String> {
            Box::pin(async move {
                if Self::take_failure(&self.fail_shell_contains, command) {
                    return Err("模拟远端命令失败".into());
                }
                if let Some(rest) = command.strip_prefix("rm -rf -- ") {
                    let path = rest.trim().trim_matches('\'');
                    self.remove_path(path);
                }
                Ok(String::new())
            })
        }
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
        let plan = inspect_zip(&path, None, &["index.html"]).unwrap();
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
        let plan = inspect_zip(&path, None, &["index.html"]).unwrap();
        assert_eq!(plan.strip_components, 1);
        assert_eq!(plan.source_prefix, "dist");
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn sdk_zip_plan_requires_versioned_entry_files() {
        let root = temp_dir("zip-sdk");
        let path = root.join("dist-portal-auth-sdk.zip");
        write_zip(
            &path,
            &[
                "dist-portal-auth-sdk/portal-auth-sdk.js",
                "dist-portal-auth-sdk/portal-auth-sdk.css",
                "dist-portal-auth-sdk/version.json",
                "dist-portal-auth-sdk/assets/left-panel.webp",
            ],
        );
        let plan = inspect_zip(&path, None, &packrunner::PORTAL_AUTH_SDK_FILES).unwrap();
        assert_eq!(plan.source_prefix, packrunner::PORTAL_AUTH_SDK_DIR);
        assert_eq!(plan.strip_components, 1);
        assert_eq!(plan.entries, 4);

        let incomplete = root.join("incomplete.zip");
        write_zip(
            &incomplete,
            &[
                "dist-portal-auth-sdk/portal-auth-sdk.js",
                "dist-portal-auth-sdk/portal-auth-sdk.css",
            ],
        );
        let error =
            inspect_zip(&incomplete, None, &packrunner::PORTAL_AUTH_SDK_FILES).unwrap_err();
        assert!(error.contains("version.json"));
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn sdk_remote_root_is_a_sibling_of_the_main_site() {
        let plan = RemotePlan::sibling("/docker/site/model", "portal-auth-sdk").unwrap();
        assert_eq!(plan.root, "/docker/site/portal-auth-sdk");
        assert_eq!(plan.parent, "/docker/site");
        assert!(plan.backup.starts_with("/docker/site/.wensu-portal-auth-sdk-backup-"));
    }

    #[test]
    fn target_project_must_match_the_release() {
        assert!(validate_target_project("computing", Some("computing")).is_ok());
        assert!(validate_target_project("computing", None)
            .unwrap_err()
            .contains("未绑定算力端"));
        assert!(validate_target_project("computing", Some("admin"))
            .unwrap_err()
            .contains("未绑定算力端"));

        assert!(validate_target_project("admin", None).is_ok());
        assert!(validate_target_project("admin", Some("admin")).is_ok());
        assert!(validate_target_project("admin", Some("computing"))
            .unwrap_err()
            .contains("不能用于管理端"));
    }

    #[test]
    fn computing_releases_ignore_a_legacy_admin_zip_prefix() {
        assert_eq!(requested_zip_prefix("computing", Some("dist/test")), None);
        assert_eq!(
            requested_zip_prefix("admin", Some("dist/test")),
            Some("dist/test")
        );
    }

    #[test]
    fn target_input_parses_and_validates_project_binding() {
        let root = temp_dir("target-project");
        let key = root.join("id_ed25519");
        fs::write(&key, b"test").unwrap();
        let make_input = |project_id: Option<&str>| TargetInput {
            id: Some("target-193-computing".into()),
            name: "193 算力端".into(),
            project_id: project_id.map(str::to_string),
            host: "10.10.48.193".into(),
            port: Some(25222),
            username: "root".into(),
            auth: "key".into(),
            private_key_path: Some(key.display().to_string()),
            remote_root: "/docker/site/model".into(),
            zip_prefix: Some("dist/test".into()),
            post_deploy_script: None,
            host_key_fingerprint: "SHA256:0123456789abcdef".into(),
            password: None,
            private_key_passphrase: None,
            clear_secret: None,
        };

        let target = target_from_input(&make_input(Some("computing")), true).unwrap();
        assert_eq!(target.project_id.as_deref(), Some("computing"));
        assert_eq!(target.zip_prefix, None);
        let legacy = target_from_input(&make_input(None), true).unwrap();
        assert_eq!(legacy.project_id, None);
        assert_eq!(legacy.zip_prefix.as_deref(), Some("dist/test"));
        let error = target_from_input(&make_input(Some("other")), true).unwrap_err();
        assert!(error.contains("所属项目无效"));
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn duplicate_target_copies_connection_and_secret_for_computing() {
        let root = temp_dir("target-copy");
        let service = DeployService::new(root.clone(), root.join("packrunner"), None);
        let source = service
            .save_target(&json!({
                "name": "193 测试（管理端）",
                "projectId": "admin",
                "host": "10.10.48.193",
                "port": 25222,
                "username": "root",
                "auth": "password",
                "remoteRoot": "/docker/site/model-management",
                "zipPrefix": "dist/test",
                "hostKeyFingerprint": "SHA256:0123456789abcdef",
                "password": "not-a-real-secret",
            }))
            .unwrap();
        let source_id = source["id"].as_str().unwrap().to_string();
        let copy = service
            .duplicate_target(&json!({
                "sourceId": source_id,
                "name": "193 测试（算力端）",
                "projectId": "computing",
                "remoteRoot": "/docker/site/model",
                "zipPrefix": "dist/test",
            }))
            .unwrap();
        let copy_id = copy["id"].as_str().unwrap().to_string();
        assert_ne!(copy_id, source_id);
        assert_eq!(copy["projectId"], "computing");
        assert_eq!(copy["remoteRoot"], "/docker/site/model");
        assert_eq!(copy["zipPrefix"], Value::Null);
        assert_eq!(copy["host"], "10.10.48.193");
        assert_eq!(copy["hasSecret"], true);
        assert_eq!(
            service.read_secret(&copy_id).unwrap().password.as_deref(),
            Some("not-a-real-secret")
        );
        assert_eq!(service.read_targets().unwrap().len(), 2);
        let missing_remote = service.duplicate_target(&json!({
            "sourceId": source_id,
            "name": "193 测试（算力端缺目录）",
            "projectId": "computing",
        }));
        assert!(missing_remote
            .unwrap_err()
            .contains("必须填写新的远端目录"));
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn rollback_history_must_match_target_and_status() {
        let target = DeployTarget {
            id: "target-computing".into(),
            name: "算力端 193".into(),
            project_id: Some("computing".into()),
            host: "10.10.48.193".into(),
            port: 25222,
            username: "root".into(),
            auth: "password".into(),
            private_key_path: None,
            remote_root: "/docker/site/model".into(),
            zip_prefix: None,
            post_deploy_script: None,
            host_key_fingerprint: "SHA256:0123456789abcdef".into(),
            created_ms: 1,
            updated_ms: 1,
        };
        let mut history = DeployHistory {
            id: "history-1".into(),
            target_id: target.id.clone(),
            target_name: target.name.clone(),
            project_id: "computing".into(),
            project_name: "算力端".into(),
            at: 1,
            status: "success".into(),
            zip_bytes: 1,
            sha256: "abc".into(),
            duration_ms: 1,
            remote_root: target.remote_root.clone(),
            backup_path: "/docker/site/.wensu-model-backup-old".into(),
            sdk_remote_root: "/docker/site/portal-auth-sdk".into(),
            sdk_backup_path: "/docker/site/.wensu-portal-auth-sdk-backup-old".into(),
            sdk_zip_bytes: 1,
            sdk_sha256: "def".into(),
            log_path: String::new(),
            error: String::new(),
            log_tail: Vec::new(),
        };
        assert!(validate_rollback_history(&target, &history).is_ok());

        history.target_id = "other-target".into();
        assert!(validate_rollback_history(&target, &history)
            .unwrap_err()
            .contains("不属于当前目标"));
        history.target_id = target.id.clone();
        history.remote_root = "/docker/site/other".into();
        assert!(validate_rollback_history(&target, &history)
            .unwrap_err()
            .contains("远端目录已变更"));
        history.remote_root = target.remote_root.clone();
        history.status = "cancelled".into();
        assert!(validate_rollback_history(&target, &history)
            .unwrap_err()
            .contains("可回滚状态"));
        history.status = "success".into();
        history.project_id = "admin".into();
        assert!(validate_rollback_history(&target, &history).is_err());
        history.project_id = "computing".into();
        history.sdk_remote_root.clear();
        assert!(validate_rollback_history(&target, &history)
            .unwrap_err()
            .contains("缺少远端目录"));
    }

    #[test]
    fn remote_preflight_checks_required_tools_and_parent_dirs() {
        let root = temp_dir("preflight-command");
        let main_zip = root.join("dist.zip");
        let sdk_zip = root.join("dist-portal-auth-sdk.zip");
        write_zip(&main_zip, &["dist/index.html"]);
        write_zip(
            &sdk_zip,
            &[
                "dist-portal-auth-sdk/portal-auth-sdk.js",
                "dist-portal-auth-sdk/portal-auth-sdk.css",
                "dist-portal-auth-sdk/version.json",
            ],
        );
        let plans = vec![
            ArtifactPlan::new(
                "主站包",
                &main_zip,
                None,
                vec!["index.html"],
                RemotePlan::new("/docker/site/model").unwrap(),
            )
            .unwrap(),
            ArtifactPlan::new(
                "SDK 包",
                &sdk_zip,
                None,
                packrunner::PORTAL_AUTH_SDK_FILES.to_vec(),
                RemotePlan::sibling("/docker/site/model", "portal-auth-sdk").unwrap(),
            )
            .unwrap(),
        ];
        let command = remote_preflight_command(&plans);
        assert!(command.contains("sha256sum unzip cp rm"));
        assert!(command.contains("test -d"));
        assert!(command.contains("test -w"));
        assert_eq!(command.matches("'/docker/site'").count(), 1);
        let _ = fs::remove_dir_all(root);
    }

    fn computing_target() -> DeployTarget {
        DeployTarget {
            id: "target-computing".into(),
            name: "算力端 193".into(),
            project_id: Some("computing".into()),
            host: "10.10.48.193".into(),
            port: 25222,
            username: "root".into(),
            auth: "password".into(),
            private_key_path: None,
            remote_root: "/docker/site/model".into(),
            zip_prefix: None,
            post_deploy_script: None,
            host_key_fingerprint: "SHA256:0123456789abcdef".into(),
            created_ms: 1,
            updated_ms: 1,
        }
    }

    fn dual_plans(root: &Path) -> (Vec<ArtifactPlan>, RemotePlan, RemotePlan) {
        let main_zip = root.join("dist.zip");
        let sdk_zip = root.join("dist-portal-auth-sdk.zip");
        write_zip_files(
            &main_zip,
            &[
                ("dist/index.html", b"new-main"),
                ("dist/assets/app.js", b"new-main-js"),
            ],
        );
        write_zip_files(
            &sdk_zip,
            &[
                ("dist-portal-auth-sdk/portal-auth-sdk.js", b"new-sdk-js"),
                ("dist-portal-auth-sdk/portal-auth-sdk.css", b"new-sdk-css"),
                ("dist-portal-auth-sdk/version.json", b"new-sdk-version"),
            ],
        );
        let main_remote = RemotePlan::new("/docker/site/model").unwrap();
        let sdk_remote = RemotePlan::sibling("/docker/site/model", "portal-auth-sdk").unwrap();
        let plans = vec![
            ArtifactPlan::new(
                "主站包",
                &main_zip,
                None,
                vec!["index.html"],
                main_remote.clone(),
            )
            .unwrap(),
            ArtifactPlan::new(
                "SDK 包",
                &sdk_zip,
                None,
                packrunner::PORTAL_AUTH_SDK_FILES.to_vec(),
                sdk_remote.clone(),
            )
            .unwrap(),
        ];
        (plans, main_remote, sdk_remote)
    }

    fn seed_existing_release(fake: &FakeRemote) {
        fake.ensure_dir("/docker/site");
        fake.put_file("/docker/site/model/index.html", b"old-main");
        fake.put_file("/docker/site/model/assets/old.js", b"old-asset");
        fake.put_file(
            "/docker/site/portal-auth-sdk/portal-auth-sdk.js",
            b"old-sdk-js",
        );
        fake.put_file("/docker/site/portal-auth-sdk/version.json", b"old-sdk-version");
    }

    fn success_history(target: &DeployTarget, success: &DeploySuccess) -> DeployHistory {
        DeployHistory {
            id: "history-1".into(),
            target_id: target.id.clone(),
            target_name: target.name.clone(),
            project_id: "computing".into(),
            project_name: "算力端".into(),
            at: 1,
            status: "success".into(),
            zip_bytes: success.main.zip_bytes,
            sha256: success.main.sha256.clone(),
            duration_ms: 1,
            remote_root: target.remote_root.clone(),
            backup_path: success.main.backup_path.clone(),
            sdk_remote_root: success
                .sdk
                .as_ref()
                .map(|item| item.remote_root.clone())
                .unwrap_or_default(),
            sdk_backup_path: success
                .sdk
                .as_ref()
                .map(|item| item.backup_path.clone())
                .unwrap_or_default(),
            sdk_zip_bytes: success.sdk.as_ref().map(|item| item.zip_bytes).unwrap_or(0),
            sdk_sha256: success
                .sdk
                .as_ref()
                .map(|item| item.sha256.clone())
                .unwrap_or_default(),
            log_path: String::new(),
            error: String::new(),
            log_tail: Vec::new(),
        }
    }

    #[tokio::test]
    async fn dual_package_deploy_and_rollback_work_on_simulated_remote() {
        let root = temp_dir("sim-ok");
        let service = DeployService::new(root.join("state"), root.join("packrunner"), None);
        let target = computing_target();
        let (plans, _deploy_main_remote, _deploy_sdk_remote) = dual_plans(&root);
        let fake = FakeRemote::new();
        seed_existing_release(&fake);
        let token = CancellationToken::new();
        let mut log = Vec::new();

        let success = service
            .deploy_remote(&fake, &target, &plans, "deploy-1", &token, &mut log)
            .await
            .unwrap();
        assert!(success.sdk.is_some());
        assert_eq!(
            fake.file("/docker/site/model/index.html"),
            Some(b"new-main".to_vec())
        );
        assert_eq!(
            fake.file("/docker/site/portal-auth-sdk/portal-auth-sdk.js"),
            Some(b"new-sdk-js".to_vec())
        );
        assert_eq!(
            fake.file(&format!("{}/index.html", success.main.backup_path)),
            Some(b"old-main".to_vec())
        );
        let sdk_success = success.sdk.as_ref().unwrap();
        assert_eq!(
            fake.file(&format!(
                "{}/portal-auth-sdk.js",
                sdk_success.backup_path
            )),
            Some(b"old-sdk-js".to_vec())
        );

        let history = success_history(&target, &success);
        let rollback_main = RemotePlan::new("/docker/site/model").unwrap();
        let rollback_sdk =
            RemotePlan::sibling("/docker/site/model", "portal-auth-sdk").unwrap();
        let rollback = service
            .rollback_remote(
                &fake,
                &target,
                &history,
                &rollback_main,
                Some(&rollback_sdk),
                Some(&history.sdk_backup_path),
                "rollback-1",
                &token,
                &mut log,
            )
            .await
            .unwrap();
        assert_eq!(
            fake.file("/docker/site/model/index.html"),
            Some(b"old-main".to_vec())
        );
        assert_eq!(
            fake.file("/docker/site/portal-auth-sdk/portal-auth-sdk.js"),
            Some(b"old-sdk-js".to_vec())
        );
        assert_eq!(
            fake.file(&format!("{}/index.html", rollback.0)),
            Some(b"new-main".to_vec())
        );
        assert_eq!(
            fake.file(&format!("{}/portal-auth-sdk.js", rollback.2)),
            Some(b"new-sdk-js".to_vec())
        );
        let _ = fs::remove_dir_all(root);
    }

    #[tokio::test]
    async fn deploy_restores_both_packages_when_sdk_switch_fails() {
        let root = temp_dir("sim-switch-fail");
        let service = DeployService::new(root.join("state"), root.join("packrunner"), None);
        let target = computing_target();
        let (plans, _main_remote, sdk_remote) = dual_plans(&root);
        let fake = FakeRemote::new();
        seed_existing_release(&fake);
        FakeRemote::set_failure(&fake.fail_rename_to, &sdk_remote.root);
        let mut log = Vec::new();

        let error = service
            .deploy_remote(
                &fake,
                &target,
                &plans,
                "deploy-switch-fail",
                &CancellationToken::new(),
                &mut log,
            )
            .await
            .unwrap_err();
        assert!(error.contains("已恢复原版本"));
        assert_eq!(
            fake.file("/docker/site/model/index.html"),
            Some(b"old-main".to_vec())
        );
        assert_eq!(
            fake.file("/docker/site/portal-auth-sdk/portal-auth-sdk.js"),
            Some(b"old-sdk-js".to_vec())
        );
        let _ = fs::remove_dir_all(root);
    }

    #[tokio::test]
    async fn deploy_restores_prior_release_when_post_script_fails() {
        let root = temp_dir("sim-script-fail");
        let service = DeployService::new(root.join("state"), root.join("packrunner"), None);
        let mut target = computing_target();
        target.post_deploy_script = Some("restart.sh".into());
        let (plans, _main_remote, _sdk_remote) = dual_plans(&root);
        let fake = FakeRemote::new();
        seed_existing_release(&fake);
        FakeRemote::set_failure(&fake.fail_shell_contains, "restart.sh");
        let mut log = Vec::new();

        let error = service
            .deploy_remote(
                &fake,
                &target,
                &plans,
                "deploy-script-fail",
                &CancellationToken::new(),
                &mut log,
            )
            .await
            .unwrap_err();
        assert!(error.contains("发布后脚本失败"));
        assert!(error.contains("已恢复原版本"));
        assert_eq!(
            fake.file("/docker/site/model/index.html"),
            Some(b"old-main".to_vec())
        );
        assert_eq!(
            fake.file("/docker/site/portal-auth-sdk/portal-auth-sdk.js"),
            Some(b"old-sdk-js".to_vec())
        );
        let _ = fs::remove_dir_all(root);
    }

    #[tokio::test]
    async fn rollback_keeps_current_main_when_sdk_move_fails() {
        let root = temp_dir("sim-rollback-fail");
        let service = DeployService::new(root.join("state"), root.join("packrunner"), None);
        let target = computing_target();
        let main_remote = RemotePlan::new("/docker/site/model").unwrap();
        let sdk_remote = RemotePlan::sibling("/docker/site/model", "portal-auth-sdk").unwrap();
        let fake = FakeRemote::new();
        fake.ensure_dir("/docker/site");
        fake.put_file("/docker/site/model/index.html", b"current-main");
        fake.put_file("/docker/site/portal-auth-sdk/portal-auth-sdk.js", b"current-sdk");
        fake.put_file(
            "/docker/site/.wensu-model-backup-old/index.html",
            b"previous-main",
        );
        fake.put_file(
            "/docker/site/.wensu-portal-auth-sdk-backup-old/portal-auth-sdk.js",
            b"previous-sdk",
        );
        FakeRemote::set_failure(&fake.fail_rename_from, &sdk_remote.root);
        let history = DeployHistory {
            id: "history-old".into(),
            target_id: target.id.clone(),
            target_name: target.name.clone(),
            project_id: "computing".into(),
            project_name: "算力端".into(),
            at: 1,
            status: "success".into(),
            zip_bytes: 1,
            sha256: String::new(),
            duration_ms: 1,
            remote_root: target.remote_root.clone(),
            backup_path: "/docker/site/.wensu-model-backup-old".into(),
            sdk_remote_root: sdk_remote.root.clone(),
            sdk_backup_path: "/docker/site/.wensu-portal-auth-sdk-backup-old".into(),
            sdk_zip_bytes: 0,
            sdk_sha256: String::new(),
            log_path: String::new(),
            error: String::new(),
            log_tail: Vec::new(),
        };
        let mut log = Vec::new();

        let error = service
            .rollback_remote(
                &fake,
                &target,
                &history,
                &main_remote,
                Some(&sdk_remote),
                Some(&history.sdk_backup_path),
                "rollback-fail",
                &CancellationToken::new(),
                &mut log,
            )
            .await
            .unwrap_err();
        assert!(error.contains("移开当前 SDK 版本失败"));
        assert_eq!(
            fake.file("/docker/site/model/index.html"),
            Some(b"current-main".to_vec())
        );
        assert_eq!(
            fake.file("/docker/site/portal-auth-sdk/portal-auth-sdk.js"),
            Some(b"current-sdk".to_vec())
        );
        assert!(fake.has("/docker/site/.wensu-model-backup-old"));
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
        let error = inspect_zip(&path, None, &["index.html"]).unwrap_err();
        assert!(error.contains("多个包含 index.html"));
        assert!(error.contains("dist/production"));

        let plan = inspect_zip(&path, Some("dist/production"), &["index.html"]).unwrap();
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
        assert!(inspect_zip(&path, Some("/dist"), &["index.html"]).is_err());
        assert!(inspect_zip(&path, Some("dist/../etc"), &["index.html"]).is_err());
        assert!(inspect_zip(&path, Some("dist/development"), &["index.html"]).is_err());
        assert!(inspect_zip(&path, Some("dist/production"), &["index.html"]).is_ok());
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn zip_plan_rejects_unsafe_paths() {
        let root = temp_dir("zip-unsafe");
        let path = root.join("dist.zip");
        write_zip(&path, &["dist/../index.html"]);
        let error = inspect_zip(&path, None, &["index.html"]).unwrap_err();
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
        let error = inspect_zip(&path, None, &["index.html"]).unwrap_err();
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
        let service = DeployService::new(root.join("state"), root.join("packrunner"), None);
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
