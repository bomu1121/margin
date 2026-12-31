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
use serde_json::{Map, Value, json};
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
const PRODUCTION_HOST: &str = "10.10.48.193";
const PRODUCTION_PORTS: [u16; 2] = [20122, 20222];
const PRODUCTION_PROJECTS: [&str; 3] = ["admin", "computing", "portal"];
const GATE_DIR: &str = "/docker/site";
const GATE_JSON_PATH: &str = "/docker/site/release-gate.json";
const GATE_ENABLED_PATH: &str = "/docker/site/enabled";
const GATE_OPEN_BYTES: &[u8] = b"enabled\n";

const GATE_FIELD_PATHS: [(&[&str], &str); 6] = [
    (&["page", "documentTitle"], "page.documentTitle"),
    (&["page", "title"], "page.title"),
    (&["page", "greeting"], "page.greeting"),
    (&["page", "noticeText"], "page.noticeText"),
    (&["page", "schedule", "startTime"], "page.schedule.startTime"),
    (&["page", "schedule", "endTime"], "page.schedule.endTime"),
];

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

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct ProductionStepState {
    project_id: String,
    port: u16,
    status: String,
    sha256: String,
    sdk_sha256: String,
    error: String,
    started_ms: Option<i64>,
    finished_ms: Option<i64>,
}

impl ProductionStepState {
    fn pending(project_id: &str, port: u16) -> Self {
        Self {
            project_id: project_id.to_string(),
            port,
            status: "pending".into(),
            sha256: String::new(),
            sdk_sha256: String::new(),
            error: String::new(),
            started_ms: None,
            finished_ms: None,
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct ProductionReleaseState {
    session_id: String,
    phase: String,
    selected_projects: Vec<String>,
    attempted_projects: Vec<String>,
    steps: Vec<ProductionStepState>,
    gate_prepared: bool,
    gate_closed: bool,
    gate_saved: bool,
    gate_valid: bool,
    gate_open: bool,
    gate_json: Value,
    gate_backup_dir: String,
    active_request_id: String,
    last_error: String,
    logs: Vec<String>,
    confirmed_at_ms: Option<i64>,
    completed_at_ms: Option<i64>,
    updated_ms: i64,
}

impl ProductionReleaseState {
    fn idle() -> Self {
        Self {
            session_id: String::new(),
            phase: "idle".into(),
            selected_projects: Vec::new(),
            attempted_projects: Vec::new(),
            steps: production_steps(),
            gate_prepared: false,
            gate_closed: false,
            gate_saved: false,
            gate_valid: false,
            gate_open: false,
            gate_json: Value::Object(Map::new()),
            gate_backup_dir: String::new(),
            active_request_id: String::new(),
            last_error: String::new(),
            logs: Vec::new(),
            confirmed_at_ms: None,
            completed_at_ms: None,
            updated_ms: 0,
        }
    }
}

fn production_steps() -> Vec<ProductionStepState> {
    PRODUCTION_PROJECTS
        .iter()
        .flat_map(|project_id| {
            PRODUCTION_PORTS
                .iter()
                .map(move |port| ProductionStepState::pending(project_id, *port))
        })
        .collect()
}

#[derive(Clone, Debug)]
struct GateSnapshot {
    json: Vec<u8>,
    enabled: Option<Vec<u8>>,
}

enum GateRemoteOp {
    Snapshot,
    Close,
    Save { json: Vec<u8> },
    Open,
    Restore {
        json: Vec<u8>,
        enabled: Option<Vec<u8>>,
    },
}

enum GateRemoteResult {
    Snapshot(GateSnapshot),
    EnabledRemoved(bool),
    Unit,
}

#[derive(Debug)]
struct ProductionStepOutcome {
    sha256: String,
    sdk_sha256: String,
}

#[derive(Clone)]
struct ProductionStepJob {
    target: DeployTarget,
    secret: DeploySecret,
    project_id: String,
    artifacts: packrunner::DeployArtifacts,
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

/// A frozen copy of the local release packages used by one deploy operation.
/// Later builds may overwrite `dist.zip` at its fixed path; the snapshot keeps
/// the validated bytes stable until the upload finishes, then cleans itself up.
struct ArtifactSnapshot {
    dir: PathBuf,
    artifacts: packrunner::DeployArtifacts,
}

impl ArtifactSnapshot {
    fn create(root: &Path, source: &packrunner::DeployArtifacts) -> Result<Self, String> {
        let dir = root
            .join("snapshots")
            .join(Uuid::new_v4().simple().to_string());
        fs::create_dir_all(&dir).map_err(|error| format!("创建产物快照目录失败：{error}"))?;
        let result = (|| -> Result<Self, String> {
            let main_name = source
                .main_zip
                .file_name()
                .ok_or_else(|| "主站包文件名异常".to_string())?;
            let main_zip = dir.join(main_name);
            fs::copy(&source.main_zip, &main_zip)
                .map_err(|error| format!("复制主站包到快照失败：{error}"))?;
            let sdk_zip = match &source.sdk_zip {
                Some(sdk) => {
                    let sdk_name = sdk
                        .file_name()
                        .ok_or_else(|| "SDK 包文件名异常".to_string())?;
                    let target = dir.join(sdk_name);
                    fs::copy(sdk, &target)
                        .map_err(|error| format!("复制 SDK 包到快照失败：{error}"))?;
                    Some(target)
                }
                None => None,
            };
            Ok(Self {
                dir: dir.clone(),
                artifacts: packrunner::DeployArtifacts {
                    project_name: source.project_name.clone(),
                    main_zip,
                    sdk_zip,
                },
            })
        })();
        if result.is_err() {
            let _ = fs::remove_dir_all(&dir);
        }
        result
    }

    fn artifacts(&self) -> packrunner::DeployArtifacts {
        self.artifacts.clone()
    }
}

impl Drop for ArtifactSnapshot {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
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
    fn read_file<'a>(&'a self, path: &'a str) -> RemoteFuture<'a, Vec<u8>>;
    fn write_bytes<'a>(&'a self, path: &'a str, bytes: &'a [u8]) -> RemoteFuture<'a, ()>;
    fn remove_file<'a>(&'a self, path: &'a str) -> RemoteFuture<'a, ()>;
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

    fn read_file<'a>(&'a self, path: &'a str) -> RemoteFuture<'a, Vec<u8>> {
        Box::pin(async move {
            let mut file = self
                .sftp
                .open(path)
                .await
                .map_err(|error| format!("读取远端文件 {path} 失败：{error}"))?;
            let mut bytes = Vec::new();
            file.read_to_end(&mut bytes)
                .await
                .map_err(|error| format!("读取远端文件 {path} 失败：{error}"))?;
            Ok(bytes)
        })
    }

    fn write_bytes<'a>(&'a self, path: &'a str, bytes: &'a [u8]) -> RemoteFuture<'a, ()> {
        Box::pin(async move {
            let mut file = self
                .sftp
                .open_with_flags(
                    path,
                    OpenFlags::CREATE | OpenFlags::TRUNCATE | OpenFlags::WRITE,
                )
                .await
                .map_err(|error| format!("打开远端文件 {path} 失败：{error}"))?;
            file.write_all(bytes)
                .await
                .map_err(|error| format!("写入远端文件 {path} 失败：{error}"))?;
            file.shutdown()
                .await
                .map_err(|error| format!("完成远端文件 {path} 写入失败：{error}"))?;
            Ok(())
        })
    }

    fn remove_file<'a>(&'a self, path: &'a str) -> RemoteFuture<'a, ()> {
        Box::pin(async move {
            self.sftp
                .remove_file(path)
                .await
                .map_err(|error| format!("删除远端文件 {path} 失败：{error}"))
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
    artifact_lock: Arc<Mutex<()>>,
}

impl DeployService {
    pub fn new(root: PathBuf, pack_root: PathBuf, app: Option<AppHandle>) -> Self {
        Self::new_with_artifact_lock(root, pack_root, app, Arc::new(Mutex::new(())))
    }

    pub fn new_with_artifact_lock(
        root: PathBuf,
        pack_root: PathBuf,
        app: Option<AppHandle>,
        artifact_lock: Arc<Mutex<()>>,
    ) -> Self {
        Self {
            root,
            pack_root,
            app,
            cancels: Mutex::new(HashMap::new()),
            run_lock: tokio::sync::Mutex::new(()),
            config_lock: Mutex::new(()),
            artifact_lock,
        }
    }

    /// Must be called while holding `artifact_lock`, after the source artifacts
    /// have been resolved and validated.
    fn snapshot_artifacts(
        &self,
        source: &packrunner::DeployArtifacts,
    ) -> Result<ArtifactSnapshot, String> {
        ArtifactSnapshot::create(&self.root, source)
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
            "productionState" => self.production_state(),
            "productionGatePrepare" => {
                let _guard = self.run_lock.lock().await;
                self.production_gate_prepare().await
            }
            "productionGateSave" => {
                let _guard = self.run_lock.lock().await;
                self.production_gate_save(&params).await
            }
            "productionGateOpen" => {
                let _guard = self.run_lock.lock().await;
                self.production_gate_open().await
            }
            "productionGateRestore" => {
                let _guard = self.run_lock.lock().await;
                self.production_gate_restore(&params).await
            }
            "productionRun" => {
                let _guard = self.run_lock.lock().await;
                self.production_run(&params, request_id, false).await
            }
            "productionResend" => {
                let _guard = self.run_lock.lock().await;
                self.production_run(&params, request_id, true).await
            }
            "productionConfirmUnlock" => {
                let _guard = self.run_lock.lock().await;
                self.production_confirm_unlock(&params).await
            }
            "productionCancel" => {
                let state = self.read_production_state()?;
                let request_id = params
                    .get("requestId")
                    .and_then(Value::as_str)
                    .filter(|value| !value.trim().is_empty())
                    .map(str::to_string)
                    .unwrap_or_else(|| state.active_request_id.clone());
                if request_id.is_empty() {
                    return Ok(json!({ "cancelled": false }));
                }
                Ok(json!({ "cancelled": self.cancel(&request_id) }))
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

    fn production_state_path(&self) -> PathBuf {
        self.root.join("production-release.json")
    }

    fn read_production_state(&self) -> Result<ProductionReleaseState, String> {
        let path = self.production_state_path();
        if !path.is_file() {
            return Ok(ProductionReleaseState::idle());
        }
        let raw = fs::read_to_string(&path)
            .map_err(|error| format!("读取正式发布状态失败：{error}"))?;
        if raw.trim().is_empty() {
            return Ok(ProductionReleaseState::idle());
        }
        let mut state: ProductionReleaseState = serde_json::from_str(&raw)
            .map_err(|error| format!("正式发布状态损坏：{error}"))?;
        let expected_steps = production_steps();
        let steps_match = state.steps.len() == expected_steps.len()
            && state
                .steps
                .iter()
                .zip(expected_steps.iter())
                .all(|(actual, expected)| {
                    actual.project_id == expected.project_id && actual.port == expected.port
                });
        if !steps_match {
            state.steps = expected_steps;
        }
        Ok(state)
    }

    fn save_production_state(&self, state: &mut ProductionReleaseState) -> Result<(), String> {
        let _guard = self
            .config_lock
            .lock()
            .map_err(|_| "正式发布状态锁不可用".to_string())?;
        state.updated_ms = now_ms();
        self.ensure_dirs()?;
        let raw = serde_json::to_string_pretty(state)
            .map_err(|error| format!("序列化正式发布状态失败：{error}"))?;
        fs::write(self.production_state_path(), raw)
            .map_err(|error| format!("保存正式发布状态失败：{error}"))
    }

    fn production_state(&self) -> Result<Value, String> {
        let state = self.read_production_state()?;
        serde_json::to_value(state).map_err(|error| format!("序列化正式发布状态失败：{error}"))
    }

    fn production_is_running(&self, state: &ProductionReleaseState) -> bool {
        if state.active_request_id.is_empty() {
            return false;
        }
        self.cancels
            .lock()
            .ok()
            .is_some_and(|items| items.contains_key(&state.active_request_id))
    }

    fn production_port_target(&self, port: u16) -> Result<DeployTarget, String> {
        let targets = self.read_targets()?;
        let mut matches = targets
            .into_iter()
            .filter(|target| target.host == PRODUCTION_HOST && target.port == port)
            .collect::<Vec<_>>();
        matches.sort_by_key(|target| {
            let priority = match target.project_id.as_deref() {
                Some("admin") => 0,
                Some("computing") => 1,
                Some("portal") => 2,
                _ => 3,
            };
            (priority, target.id.clone())
        });
        matches.into_iter().next().ok_or_else(|| {
            format!(
                "正式目标未配置：{PRODUCTION_HOST}:{port}；请先在部署目标中配置该端口。"
            )
        })
    }

    fn production_target(&self, project_id: &str, port: u16) -> Result<DeployTarget, String> {
        if !PRODUCTION_PROJECTS.contains(&project_id) {
            return Err(format!("未知正式发布项目：{project_id}"));
        }
        let expected_root = production_remote_root(project_id)?;
        let targets = self.read_targets()?;
        let mut matches = targets
            .into_iter()
            .filter(|target| {
                target.host == PRODUCTION_HOST
                    && target.port == port
                    && target.project_id.as_deref() == Some(project_id)
            })
            .collect::<Vec<_>>();
        if matches.is_empty() {
            return Err(format!(
                "正式目标未配置：{} 在 {PRODUCTION_HOST}:{port}；请先配置项目绑定的正式目标。",
                production_project_label(project_id)
            ));
        }
        if matches.len() > 1 {
            let names = matches
                .iter()
                .map(|target| target.name.clone())
                .collect::<Vec<_>>()
                .join("、");
            return Err(format!(
                "正式目标配置存在歧义：{} 在 {PRODUCTION_HOST}:{port} 匹配到多个目标（{names}）。",
                production_project_label(project_id)
            ));
        }
        let mut target = matches.remove(0);
        if target.remote_root != expected_root {
            return Err(format!(
                "{} 的正式远端目录必须是 {expected_root}，当前配置为 {}。",
                production_project_label(project_id),
                target.remote_root
            ));
        }
        target.zip_prefix = if project_id == "admin" {
            Some("dist/production".into())
        } else {
            None
        };
        if target.host_key_fingerprint.trim().is_empty() {
            return Err(format!(
                "{} 的正式目标尚未确认 SSH 主机指纹。",
                production_project_label(project_id)
            ));
        }
        Ok(target)
    }

    fn gate_backup_port_dir(&self, session_id: &str, port: u16) -> PathBuf {
        self.root
            .join("gate-backups")
            .join(session_id)
            .join(port.to_string())
    }

    fn backup_gate_snapshots(
        &self,
        session_id: &str,
        snapshots: &[(u16, GateSnapshot)],
    ) -> Result<PathBuf, String> {
        let base = self.root.join("gate-backups").join(session_id);
        for (port, snapshot) in snapshots {
            let dir = self.gate_backup_port_dir(session_id, *port);
            fs::create_dir_all(&dir)
                .map_err(|error| format!("创建门禁备份目录失败：{error}"))?;
            fs::write(dir.join("release-gate.json"), &snapshot.json)
                .map_err(|error| format!("备份 {port} 门禁 JSON 失败：{error}"))?;
            let enabled_path = dir.join("enabled.bin");
            match &snapshot.enabled {
                Some(bytes) => fs::write(&enabled_path, bytes)
                    .map_err(|error| format!("备份 {port} 门禁状态失败：{error}"))?,
                None => {
                    if enabled_path.exists() {
                        fs::remove_file(&enabled_path).map_err(|error| {
                            format!("清理 {port} 旧门禁状态备份失败：{error}")
                        })?;
                    }
                }
            }
        }
        Ok(base)
    }

    fn read_gate_backup(
        &self,
        state: &ProductionReleaseState,
        port: u16,
    ) -> Result<GateSnapshot, String> {
        if state.session_id.is_empty() || !valid_id(&state.session_id) {
            return Err("门禁备份会话无效".into());
        }
        let dir = self.gate_backup_port_dir(&state.session_id, port);
        let json = fs::read(dir.join("release-gate.json"))
            .map_err(|error| format!("读取 {port} 门禁 JSON 备份失败：{error}"))?;
        let enabled_path = dir.join("enabled.bin");
        let enabled = if enabled_path.is_file() {
            Some(fs::read(&enabled_path).map_err(|error| {
                format!("读取 {port} 门禁状态备份失败：{error}")
            })?)
        } else {
            None
        };
        Ok(GateSnapshot { json, enabled })
    }

    async fn open_sftp_session(
        &self,
        target: &DeployTarget,
        secret: &DeploySecret,
    ) -> Result<(client::Handle<HostKeyHandler>, SftpSession), String> {
        let (session, _observed) = self.connect_only(target, secret, false).await?;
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
        Ok((session, sftp))
    }

    async fn gate_port_operation(
        &self,
        port: u16,
        operation: GateRemoteOp,
    ) -> Result<GateRemoteResult, String> {
        let target = self.production_port_target(port)?;
        let secret = self.read_secret(&target.id)?;
        let (session, sftp) = self.open_sftp_session(&target, &secret).await?;
        let remote = SshRemote {
            service: self,
            session: &session,
            sftp: &sftp,
        };
        let result = apply_gate_operation(&remote, operation).await;
        let _ = sftp.close().await;
        let _ = session
            .disconnect(russh::Disconnect::ByApplication, "", "gate operation complete")
            .await;
        result
    }

    async fn production_gate_prepare(&self) -> Result<Value, String> {
        self.production_gate_prepare_with(|port, operation| {
            self.gate_port_operation(port, operation)
        })
        .await
    }

    async fn production_gate_prepare_with<G, Fut>(&self, mut gate_op: G) -> Result<Value, String>
    where
        G: FnMut(u16, GateRemoteOp) -> Fut,
        Fut: Future<Output = Result<GateRemoteResult, String>>,
    {
        let mut state = self.read_production_state()?;
        if self.production_is_running(&state) || state.phase == "deploying" {
            return Err("正式发布任务正在运行，不能重新准备门禁。".into());
        }
        if !matches!(state.phase.as_str(), "idle" | "restored" | "completed") {
            return Err(
                "当前正式发布链路尚未结束；请先完成最终确认解除门禁，或恢复门禁备份。".into(),
            );
        }

        let mut snapshots = Vec::new();
        for port in PRODUCTION_PORTS {
            let snapshot = match gate_op(port, GateRemoteOp::Snapshot).await? {
                GateRemoteResult::Snapshot(snapshot) => snapshot,
                _ => return Err("读取门禁快照返回了意外结果".into()),
            };
            parse_gate_json_bytes(&snapshot.json, port)?;
            snapshots.push((port, snapshot));
        }
        let gate_json = parse_gate_json_bytes(&snapshots[0].1.json, PRODUCTION_PORTS[0])?;
        let session_id = Uuid::new_v4().simple().to_string();
        let backup_dir = self.backup_gate_snapshots(&session_id, &snapshots)?;

        for (index, (port, _snapshot)) in snapshots.iter().enumerate() {
            if let Err(error) = gate_op(*port, GateRemoteOp::Close).await {
                if index > 0 {
                    if let Some(enabled) = snapshots[0].1.enabled.clone() {
                        let _ = gate_op(
                            snapshots[0].0,
                            GateRemoteOp::Restore {
                                json: snapshots[0].1.json.clone(),
                                enabled: Some(enabled),
                            },
                        )
                        .await;
                    }
                }
                return Err(format!("关闭 {port} 门禁失败：{error}"));
            }
        }

        state = ProductionReleaseState::idle();
        state.session_id = session_id;
        state.phase = "editing".into();
        state.selected_projects = PRODUCTION_PROJECTS
            .iter()
            .map(|project| (*project).to_string())
            .collect();
        state.gate_prepared = true;
        state.gate_closed = true;
        state.gate_valid = validate_gate_json(&gate_json);
        state.gate_json = gate_json;
        state.gate_backup_dir = backup_dir.display().to_string();
        state.logs.push(format!(
            "已备份两端原始门禁并关闭 {} 门禁，等待编辑门禁信息。",
            PRODUCTION_HOST
        ));
        self.save_production_state(&mut state)?;
        serde_json::to_value(state).map_err(|error| format!("序列化正式发布状态失败：{error}"))
    }

    async fn production_gate_save(&self, params: &Value) -> Result<Value, String> {
        self.production_gate_save_with(params, |port, operation| {
            self.gate_port_operation(port, operation)
        })
        .await
    }

    async fn production_gate_save_with<G, Fut>(
        &self,
        params: &Value,
        mut gate_op: G,
    ) -> Result<Value, String>
    where
        G: FnMut(u16, GateRemoteOp) -> Fut,
        Fut: Future<Output = Result<GateRemoteResult, String>>,
    {
        let mut state = self.read_production_state()?;
        if self.production_is_running(&state) || state.phase == "deploying" {
            return Err("正式发布任务正在运行，不能编辑门禁信息。".into());
        }
        if !state.gate_prepared || state.session_id.is_empty() {
            return Err("请先准备门禁并完成两端备份。".into());
        }
        if state.gate_open {
            return Err("门禁仍处于开启状态，不能编辑门禁 JSON；请先恢复备份或完成解除。".into());
        }
        if !matches!(state.phase.as_str(), "editing" | "gate-ready") {
            return Err("当前阶段不能编辑门禁信息。".into());
        }
        let submitted = parse_gate_input(params)?;
        let snapshot_20122 = self.read_gate_backup(&state, PRODUCTION_PORTS[0])?;
        let snapshot_20222 = self.read_gate_backup(&state, PRODUCTION_PORTS[1])?;
        let base_20122 = parse_gate_json_bytes(&snapshot_20122.json, PRODUCTION_PORTS[0])?;
        let base_20222 = parse_gate_json_bytes(&snapshot_20222.json, PRODUCTION_PORTS[1])?;
        let merged_20122 = merge_gate_payload(&base_20122, &submitted)?;
        let merged_20222 = merge_gate_payload(&base_20222, &submitted)?;
        let bytes_20122 = serde_json::to_vec_pretty(&merged_20122)
            .map_err(|error| format!("序列化门禁 JSON 失败：{error}"))?;
        let bytes_20222 = serde_json::to_vec_pretty(&merged_20222)
            .map_err(|error| format!("序列化门禁 JSON 失败：{error}"))?;

        if let Err(error) = gate_op(
            PRODUCTION_PORTS[0],
            GateRemoteOp::Save {
                json: bytes_20122,
            },
        )
        .await
        {
            return Err(format!(
                "保存 {} 门禁 JSON 失败：{error}",
                PRODUCTION_PORTS[0]
            ));
        }
        if let Err(error) = gate_op(
            PRODUCTION_PORTS[1],
            GateRemoteOp::Save {
                json: bytes_20222,
            },
        )
        .await
        {
            let _ = gate_op(
                PRODUCTION_PORTS[0],
                GateRemoteOp::Restore {
                    json: snapshot_20122.json,
                    enabled: None,
                },
            )
            .await;
            return Err(format!(
                "保存 {} 门禁 JSON 失败：{error}",
                PRODUCTION_PORTS[1]
            ));
        }

        state.gate_json = merged_20122;
        state.gate_valid = validate_gate_json(&state.gate_json);
        state.gate_saved = true;
        state.gate_closed = true;
        state.last_error.clear();
        state.phase = if state.gate_valid {
            "gate-ready".into()
        } else {
            "editing".into()
        };
        state.logs.push(if state.gate_valid {
            "门禁 JSON 已保存到两端；必填字段完整，可以开启门禁。".into()
        } else {
            "门禁草稿已保存到两端；必填字段尚未完整，不能开启门禁。".into()
        });
        trim_state_logs(&mut state);
        self.save_production_state(&mut state)?;
        serde_json::to_value(state).map_err(|error| format!("序列化正式发布状态失败：{error}"))
    }

    async fn production_gate_open(&self) -> Result<Value, String> {
        self.production_gate_open_with(|port, operation| {
            self.gate_port_operation(port, operation)
        })
        .await
    }

    async fn production_gate_open_with<G, Fut>(&self, mut gate_op: G) -> Result<Value, String>
    where
        G: FnMut(u16, GateRemoteOp) -> Fut,
        Fut: Future<Output = Result<GateRemoteResult, String>>,
    {
        let mut state = self.read_production_state()?;
        if self.production_is_running(&state) || state.phase == "deploying" {
            return Err("正式发布任务正在运行，不能切换门禁。".into());
        }
        if !state.gate_prepared || !state.gate_saved {
            return Err("请先保存完整的门禁信息，再开启门禁。".into());
        }
        if !state.gate_valid {
            return Err("门禁信息必填字段尚未完整，不能开启门禁。".into());
        }
        if state.gate_open || state.phase == "gate-open" {
            return Err("门禁已经开启。".into());
        }
        if state.phase != "gate-ready" {
            return Err("当前阶段不能开启门禁；请先保存完整的门禁信息。".into());
        }

        if let Err(error) = gate_op(PRODUCTION_PORTS[0], GateRemoteOp::Open).await {
            return Err(format!("开启 {} 门禁失败：{error}", PRODUCTION_PORTS[0]));
        }
        if let Err(error) = gate_op(PRODUCTION_PORTS[1], GateRemoteOp::Open).await {
            let _ = gate_op(PRODUCTION_PORTS[0], GateRemoteOp::Close).await;
            return Err(format!("开启 {} 门禁失败：{error}", PRODUCTION_PORTS[1]));
        }
        state.gate_open = true;
        state.gate_closed = false;
        state.phase = "gate-open".into();
        state.last_error.clear();
        state.logs.push(format!(
            "已在 {}:{} 开启门禁，可以开始正式发布。",
            PRODUCTION_HOST,
            PRODUCTION_PORTS
                .iter()
                .map(|port| port.to_string())
                .collect::<Vec<_>>()
                .join(" / ")
        ));
        trim_state_logs(&mut state);
        self.save_production_state(&mut state)?;
        serde_json::to_value(state).map_err(|error| format!("序列化正式发布状态失败：{error}"))
    }

    async fn production_gate_restore(&self, params: &Value) -> Result<Value, String> {
        self.production_gate_restore_with(params, |port, operation| {
            self.gate_port_operation(port, operation)
        })
        .await
    }

    async fn production_gate_restore_with<G, Fut>(
        &self,
        params: &Value,
        mut gate_op: G,
    ) -> Result<Value, String>
    where
        G: FnMut(u16, GateRemoteOp) -> Fut,
        Fut: Future<Output = Result<GateRemoteResult, String>>,
    {
        if params.get("confirm").and_then(Value::as_bool) != Some(true) {
            return Err("恢复门禁备份需要显式确认 confirm=true。".into());
        }
        let mut state = self.read_production_state()?;
        if self.production_is_running(&state) || state.phase == "deploying" {
            return Err("正式发布任务正在运行，不能恢复门禁备份。".into());
        }
        if !state.gate_prepared || state.session_id.is_empty() {
            return Err("当前没有可恢复的门禁备份。".into());
        }
        let snapshot_20122 = self.read_gate_backup(&state, PRODUCTION_PORTS[0])?;
        let snapshot_20222 = self.read_gate_backup(&state, PRODUCTION_PORTS[1])?;

        if let Err(error) = gate_op(
            PRODUCTION_PORTS[0],
            GateRemoteOp::Restore {
                json: snapshot_20122.json,
                enabled: snapshot_20122.enabled,
            },
        )
        .await
        {
            state.last_error = format!("恢复 {} 门禁备份失败：{error}", PRODUCTION_PORTS[0]);
            self.save_production_state(&mut state)?;
            return Err(state.last_error.clone());
        }
        if let Err(error) = gate_op(
            PRODUCTION_PORTS[1],
            GateRemoteOp::Restore {
                json: snapshot_20222.json,
                enabled: snapshot_20222.enabled,
            },
        )
        .await
        {
            state.last_error = format!("恢复 {} 门禁备份失败：{error}", PRODUCTION_PORTS[1]);
            self.save_production_state(&mut state)?;
            return Err(state.last_error.clone());
        }

        state.phase = "restored".into();
        state.selected_projects.clear();
        state.attempted_projects.clear();
        state.steps = production_steps();
        state.gate_prepared = false;
        state.gate_closed = false;
        state.gate_saved = false;
        state.gate_valid = false;
        state.gate_open = false;
        state.gate_json = Value::Object(Map::new());
        state.active_request_id.clear();
        state.last_error.clear();
        state.confirmed_at_ms = None;
        state.completed_at_ms = None;
        state.logs.push("已恢复两端原始门禁 JSON 与原始 enabled 状态。".into());
        trim_state_logs(&mut state);
        self.save_production_state(&mut state)?;
        serde_json::to_value(state).map_err(|error| format!("序列化正式发布状态失败：{error}"))
    }

    async fn production_confirm_unlock(&self, params: &Value) -> Result<Value, String> {
        self.production_confirm_unlock_with(params, |port, operation| {
            self.gate_port_operation(port, operation)
        })
        .await
    }

    async fn production_confirm_unlock_with<G, Fut>(
        &self,
        params: &Value,
        mut gate_op: G,
    ) -> Result<Value, String>
    where
        G: FnMut(u16, GateRemoteOp) -> Fut,
        Fut: Future<Output = Result<GateRemoteResult, String>>,
    {
        if params.get("confirm").and_then(Value::as_bool) != Some(true) {
            return Err("解除门禁需要最终确认 confirm=true。".into());
        }
        let mut state = self.read_production_state()?;
        if self.production_is_running(&state) || state.phase == "deploying" {
            return Err("正式发布任务正在运行，不能解除门禁。".into());
        }
        if state.phase != "waiting-confirm" {
            return Err("只有全部已尝试项目的步骤成功后，才能最终确认解除门禁。".into());
        }
        if !state.gate_prepared || !state.gate_open || !state.gate_valid {
            return Err("当前门禁状态不允许解除。".into());
        }
        if !production_ready_to_confirm(&state) {
            return Err("仍有已尝试项目的步骤未成功，不能解除门禁。".into());
        }

        for (index, port) in PRODUCTION_PORTS.into_iter().enumerate() {
            if let Err(error) = gate_op(port, GateRemoteOp::Close).await {
                if index > 0 {
                    if let Err(rollback) =
                        gate_op(PRODUCTION_PORTS[0], GateRemoteOp::Open).await
                    {
                        state.logs.push(format!(
                            "解除门禁失败后重新开启 {} 门禁失败：{rollback}",
                            PRODUCTION_PORTS[0]
                        ));
                    }
                }
                state.last_error = format!("解除 {port} 门禁失败：{error}");
                trim_state_logs(&mut state);
                self.save_production_state(&mut state)?;
                return Err(state.last_error.clone());
            }
        }
        let now = now_ms();
        state.phase = "completed".into();
        state.gate_open = false;
        state.gate_closed = true;
        state.active_request_id.clear();
        state.last_error.clear();
        state.confirmed_at_ms = Some(now);
        state.completed_at_ms = Some(now);
        state.logs.push(format!(
            "用户已最终确认，解除 {} 两端门禁，本次正式环境部署结束。",
            PRODUCTION_HOST
        ));
        trim_state_logs(&mut state);
        self.save_production_state(&mut state)?;
        serde_json::to_value(state).map_err(|error| format!("序列化正式发布状态失败：{error}"))
    }

    async fn production_run(
        &self,
        params: &Value,
        request_id: Option<String>,
        resend: bool,
    ) -> Result<Value, String> {
        self.production_run_with(
            params,
            request_id,
            resend,
            |project_id, state_root| {
                packrunner::deploy_production_artifacts(project_id, state_root)
            },
            |job, request_id, token| {
                let service = self;
                async move {
                    let ProductionStepJob {
                        target,
                        secret,
                        project_id,
                        artifacts: project_artifacts,
                    } = job;
                    let started = Instant::now();
                    let history_id = Uuid::new_v4().simple().to_string();
                    let mut log = Vec::new();
                    service.emit(
                        &request_id,
                        "production",
                        2,
                        format!(
                            "正式发布 {} -> {}:{}",
                            production_project_label(&project_id),
                            PRODUCTION_HOST,
                            target.port
                        ),
                    );
                    let deploy_result = service
                        .deploy_inner(
                            &target,
                            &secret,
                            &project_id,
                            &project_artifacts,
                            &request_id,
                            &token,
                            &mut log,
                        )
                        .await;
                    let log_path = service.write_log(&history_id, &log);
                    let duration_ms = started.elapsed().as_millis() as u64;
                    let history_result = match &deploy_result {
                        Ok(success) => service.append_history(DeployHistory {
                            id: history_id,
                            target_id: target.id.clone(),
                            target_name: target.name.clone(),
                            project_id: project_id.clone(),
                            project_name: project_artifacts.project_name.clone(),
                            at: now_ms(),
                            status: "success".into(),
                            zip_bytes: success.main.zip_bytes,
                            sha256: success.main.sha256.clone(),
                            duration_ms,
                            remote_root: target.remote_root.clone(),
                            sdk_remote_root: success
                                .sdk
                                .as_ref()
                                .map(|item| item.remote_root.clone())
                                .unwrap_or_default(),
                            sdk_zip_bytes: success
                                .sdk
                                .as_ref()
                                .map(|item| item.zip_bytes)
                                .unwrap_or(0),
                            sdk_sha256: success
                                .sdk
                                .as_ref()
                                .map(|item| item.sha256.clone())
                                .unwrap_or_default(),
                            log_path: log_path.clone(),
                            error: String::new(),
                            log_tail: tail(&log, 40),
                        }),
                        Err(error) => service.append_history(DeployHistory {
                            id: history_id,
                            target_id: target.id.clone(),
                            target_name: target.name.clone(),
                            project_id: project_id.clone(),
                            project_name: project_artifacts.project_name.clone(),
                            at: now_ms(),
                            status: if error.contains("已取消") {
                                "cancelled"
                            } else {
                                "failed"
                            }
                            .into(),
                            zip_bytes: 0,
                            sha256: String::new(),
                            duration_ms,
                            remote_root: target.remote_root.clone(),
                            sdk_remote_root: String::new(),
                            sdk_zip_bytes: 0,
                            sdk_sha256: String::new(),
                            log_path: log_path.clone(),
                            error: error.clone(),
                            log_tail: tail(&log, 40),
                        }),
                    };
                    if let Err(error) = history_result {
                        log.push(format!("保存部署历史失败：{error}"));
                    }
                    let outcome = match deploy_result {
                        Ok(success) => Ok(ProductionStepOutcome {
                            sha256: success.main.sha256,
                            sdk_sha256: success
                                .sdk
                                .map(|item| item.sha256)
                                .unwrap_or_default(),
                        }),
                        Err(error) if error.contains("已取消") => Err("已取消".into()),
                        Err(error) => Err(format!("{error}\n部署日志：{log_path}")),
                    };
                    (outcome, log)
                }
            },
        )
        .await
    }

    async fn production_run_with<A, F, Fut>(
        &self,
        params: &Value,
        request_id: Option<String>,
        resend: bool,
        artifacts_for: A,
        mut step_runner: F,
    ) -> Result<Value, String>
    where
        A: Fn(&str, &Path) -> Result<packrunner::DeployArtifacts, String>,
        F: FnMut(ProductionStepJob, String, CancellationToken) -> Fut,
        Fut: Future<Output = (Result<ProductionStepOutcome, String>, Vec<String>)>,
    {
        let selected = parse_project_ids(params)?;
        let mut state = self.read_production_state()?;
        if self.production_is_running(&state) || state.phase == "deploying" {
            return Err("正式发布任务正在运行。".into());
        }
        if !state.gate_prepared || !state.gate_saved || !state.gate_valid || !state.gate_open {
            return Err("请先完成门禁编辑、保存并开启门禁，再开始正式发布。".into());
        }
        if !matches!(
            state.phase.as_str(),
            "gate-open" | "waiting-confirm" | "failed" | "cancelled"
        ) {
            return Err("当前阶段不能执行正式发布。".into());
        }

        // One frozen snapshot per selected project, shared by both ports and
        // kept alive until every formal release step for that run finishes.
        let mut snapshots: Vec<ArtifactSnapshot> = Vec::new();
        let mut jobs = HashMap::new();
        for project_id in &selected {
            let project_artifacts = {
                let _guard = self
                    .artifact_lock
                    .lock()
                    .unwrap_or_else(|error| error.into_inner());
                let source = artifacts_for(project_id, &self.pack_root)?;
                let snapshot = self.snapshot_artifacts(&source)?;
                let artifacts = snapshot.artifacts();
                snapshots.push(snapshot);
                artifacts
            };
            for port in PRODUCTION_PORTS {
                let target = self.production_target(project_id, port)?;
                let secret = self.read_secret(&target.id)?;
                if target.auth == "password"
                    && secret.password.as_deref().unwrap_or_default().is_empty()
                {
                    return Err(format!(
                        "{} 在 {} 的正式目标没有可用 SSH 密码。",
                        production_project_label(project_id),
                        port
                    ));
                }
                jobs.insert(
                    (project_id.clone(), port),
                    ProductionStepJob {
                        target,
                        secret,
                        project_id: project_id.clone(),
                        artifacts: project_artifacts.clone(),
                    },
                );
            }
        }

        let request_id = request_id
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| format!("production-{}", Uuid::new_v4().simple()));
        let token = CancellationToken::new();
        if let Ok(mut items) = self.cancels.lock() {
            items.insert(request_id.clone(), token.clone());
        }

        state.selected_projects = selected.clone();
        state.attempted_projects = PRODUCTION_PROJECTS
            .iter()
            .filter(|project| {
                state.attempted_projects.iter().any(|item| item == **project)
                    || selected.iter().any(|item| item == **project)
            })
            .map(|project| (*project).to_string())
            .collect();
        for step in &mut state.steps {
            if selected.iter().any(|project| project == &step.project_id) {
                *step = ProductionStepState::pending(&step.project_id, step.port);
            }
        }
        state.phase = "deploying".into();
        state.active_request_id = request_id.clone();
        state.last_error.clear();
        state.confirmed_at_ms = None;
        state.completed_at_ms = None;
        state.logs.push(format!(
            "=== {}：{} ===",
            if resend { "局部重发" } else { "正式发布" },
            selected.join(" -> ")
        ));
        trim_state_logs(&mut state);
        if let Err(error) = self.save_production_state(&mut state) {
            if let Ok(mut items) = self.cancels.lock() {
                items.remove(&request_id);
            }
            return Err(error);
        }

        let step_request_id = request_id.clone();
        let step_token = token.clone();
        let result = self
            .execute_production_steps(&mut state, &selected, &token, |project_id, port| {
                let Some(job) = jobs.get(&(project_id.to_string(), port)).cloned() else {
                    unreachable!("正式发布预检已覆盖全部已选项目与端口");
                };
                let request_id = step_request_id.clone();
                let token = step_token.clone();
                step_runner(job, request_id, token)
            })
            .await;

        if let Ok(mut items) = self.cancels.lock() {
            items.remove(&request_id);
        }
        state.active_request_id.clear();
        if let Err(error) = &result {
            state.last_error = error.clone();
        }
        self.save_production_state(&mut state)?;
        match result {
            Ok(()) => {
                serde_json::to_value(state)
                    .map_err(|error| format!("序列化正式发布状态失败：{error}"))
            }
            Err(error) => Err(error),
        }
    }

    async fn execute_production_steps<F, Fut>(
        &self,
        state: &mut ProductionReleaseState,
        selected: &[String],
        token: &CancellationToken,
        mut run_step: F,
    ) -> Result<(), String>
    where
        F: FnMut(&str, u16) -> Fut,
        Fut: Future<Output = (Result<ProductionStepOutcome, String>, Vec<String>)>,
    {
        for project_id in PRODUCTION_PROJECTS {
            if !selected.iter().any(|item| item == project_id) {
                continue;
            }
            for port in PRODUCTION_PORTS {
                if token.is_cancelled() {
                    let step = production_step_mut(state, project_id, port);
                    step.status = "cancelled".into();
                    step.error = "已取消".into();
                    step.finished_ms = Some(now_ms());
                    state.phase = "cancelled".into();
                    state.last_error = "已取消".into();
                    state.logs.push(format!(
                        "{} {port} 已取消，门禁保持开启。",
                        production_project_label(project_id)
                    ));
                    trim_state_logs(state);
                    self.save_production_state(state)?;
                    return Err("已取消".into());
                }

                {
                    let step = production_step_mut(state, project_id, port);
                    *step = ProductionStepState::pending(project_id, port);
                    step.status = "running".into();
                    step.started_ms = Some(now_ms());
                }
                state.phase = "deploying".into();
                state.logs.push(format!(
                    "开始串行发布：{} -> {PRODUCTION_HOST}:{port}",
                    production_project_label(project_id)
                ));
                trim_state_logs(state);
                self.save_production_state(state)?;

                let (result, step_logs) = run_step(project_id, port).await;
                state.logs.extend(step_logs);
                trim_state_logs(state);
                match result {
                    Ok(outcome) => {
                        let step = production_step_mut(state, project_id, port);
                        step.status = "success".into();
                        step.sha256 = outcome.sha256;
                        step.sdk_sha256 = outcome.sdk_sha256;
                        step.error.clear();
                        step.finished_ms = Some(now_ms());
                        state
                            .logs
                            .push(format!("{} {port} 发布成功。", production_project_label(project_id)));
                        trim_state_logs(state);
                        self.save_production_state(state)?;
                    }
                    Err(error) => {
                        let cancelled = token.is_cancelled() || error.contains("已取消");
                        let step = production_step_mut(state, project_id, port);
                        step.status = if cancelled { "cancelled" } else { "failed" }.into();
                        step.error = error.clone();
                        step.finished_ms = Some(now_ms());
                        state.phase = if cancelled { "cancelled" } else { "failed" }.into();
                        state.last_error = error.clone();
                        state.logs.push(format!(
                            "{} {port} {}：{error}",
                            production_project_label(project_id),
                            if cancelled { "已取消" } else { "发布失败" }
                        ));
                        trim_state_logs(state);
                        self.save_production_state(state)?;
                        return Err(error);
                    }
                }
            }
        }

        if token.is_cancelled() {
            state.phase = "cancelled".into();
            state.last_error = "已取消".into();
            state.logs.push("正式发布已取消，门禁保持开启。".into());
            trim_state_logs(state);
            self.save_production_state(state)?;
            return Err("已取消".into());
        }
        if production_ready_to_confirm(state) {
            state.phase = "waiting-confirm".into();
            state.last_error.clear();
            state.logs.push(
                "已选择的正式发布步骤全部成功；等待用户确认后解除门禁，期间可局部重发。"
                    .into(),
            );
        } else {
            state.phase = "failed".into();
            state.last_error = "仍有已尝试项目的步骤未成功，请继续局部重发后再解除门禁。".into();
        }
        trim_state_logs(state);
        self.save_production_state(state)?;
        Ok(())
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
        let snapshot = {
            let _guard = self
                .artifact_lock
                .lock()
                .unwrap_or_else(|error| error.into_inner());
            let source = packrunner::deploy_artifacts(&project_id, &self.pack_root)?;
            self.snapshot_artifacts(&source)?
        };
        let artifacts = snapshot.artifacts();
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

fn production_remote_root(project_id: &str) -> Result<&'static str, String> {
    match project_id {
        "admin" => Ok("/docker/site/model-management"),
        "computing" => Ok("/docker/site/model"),
        "portal" => Ok("/docker/site/portal"),
        other => Err(format!("未知正式发布项目：{other}")),
    }
}

fn production_project_label(project_id: &str) -> &'static str {
    match project_id {
        "admin" => "管理端",
        "computing" => "算力端",
        "portal" => "门户端",
        _ => "未知项目",
    }
}

fn production_step_mut<'a>(
    state: &'a mut ProductionReleaseState,
    project_id: &str,
    port: u16,
) -> &'a mut ProductionStepState {
    state
        .steps
        .iter_mut()
        .find(|step| step.project_id == project_id && step.port == port)
        .expect("production state must contain all project and port steps")
}

fn parse_gate_json_bytes(bytes: &[u8], port: u16) -> Result<Value, String> {
    let value: Value = serde_json::from_slice(bytes)
        .map_err(|error| format!("{port} 门禁 JSON 无法解析：{error}"))?;
    if !value.is_object() {
        return Err(format!("{port} 门禁 JSON 必须是对象"));
    }
    Ok(value)
}

fn parse_gate_input(params: &Value) -> Result<Value, String> {
    let raw = params.get("gateJson").unwrap_or(params);
    let value = match raw {
        Value::String(text) => serde_json::from_str::<Value>(text)
            .map_err(|error| format!("门禁 JSON 字符串无法解析：{error}"))?,
        Value::Object(_) => raw.clone(),
        _ => return Err("门禁 JSON 必须是对象或 JSON 字符串".into()),
    };
    if !value.is_object() {
        return Err("门禁 JSON 顶层必须是对象".into());
    }
    Ok(value)
}

fn value_at_path<'a>(value: &'a Value, path: &[&str]) -> Option<&'a Value> {
    let (first, rest) = path.split_first()?;
    let child = value.as_object()?.get(*first)?;
    if rest.is_empty() {
        Some(child)
    } else {
        value_at_path(child, rest)
    }
}

fn set_value_at_path(root: &mut Map<String, Value>, path: &[&str], value: Value) {
    let Some((first, rest)) = path.split_first() else {
        return;
    };
    if rest.is_empty() {
        root.insert((*first).to_string(), value);
        return;
    }
    let entry = root
        .entry((*first).to_string())
        .or_insert_with(|| Value::Object(Map::new()));
    if !entry.is_object() {
        *entry = Value::Object(Map::new());
    }
    if let Some(child) = entry.as_object_mut() {
        set_value_at_path(child, rest, value);
    }
}

fn merge_gate_payload(base: &Value, submitted: &Value) -> Result<Value, String> {
    if !base.is_object() {
        return Err("原始门禁 JSON 顶层必须是对象".into());
    }
    if !submitted.is_object() {
        return Err("提交的门禁 JSON 顶层必须是对象".into());
    }
    let mut merged = base.clone();
    let root = merged
        .as_object_mut()
        .ok_or_else(|| "原始门禁 JSON 顶层必须是对象".to_string())?;
    for (path, _) in GATE_FIELD_PATHS {
        let next = value_at_path(submitted, path)
            .cloned()
            .unwrap_or_else(|| Value::String(String::new()));
        set_value_at_path(root, path, next);
    }
    Ok(merged)
}

fn validate_gate_json(value: &Value) -> bool {
    GATE_FIELD_PATHS.iter().all(|(path, _)| {
        value_at_path(value, path)
            .and_then(Value::as_str)
            .is_some_and(|text| !text.trim().is_empty())
    })
}

fn parse_project_ids(params: &Value) -> Result<Vec<String>, String> {
    let raw = params
        .get("projectIds")
        .ok_or_else(|| "请至少选择一个正式发布项目".to_string())?;
    let items = raw
        .as_array()
        .ok_or_else(|| "projectIds 必须是数组".to_string())?;
    if items.is_empty() {
        return Err("请至少选择一个正式发布项目".into());
    }
    let mut seen = HashSet::new();
    for item in items {
        let project_id = item
            .as_str()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .ok_or_else(|| "projectIds 只能包含项目 id 字符串".to_string())?;
        if !PRODUCTION_PROJECTS.contains(&project_id) {
            return Err(format!("未知正式发布项目：{project_id}"));
        }
        seen.insert(project_id.to_string());
    }
    Ok(PRODUCTION_PROJECTS
        .iter()
        .filter(|project_id| seen.contains(**project_id))
        .map(|project_id| (*project_id).to_string())
        .collect())
}

fn trim_state_logs(state: &mut ProductionReleaseState) {
    if state.logs.len() > MAX_LOG_LINES {
        let excess = state.logs.len() - MAX_LOG_LINES;
        state.logs.drain(0..excess);
    }
}

fn production_ready_to_confirm(state: &ProductionReleaseState) -> bool {
    if state.attempted_projects.is_empty() {
        return false;
    }
    state.attempted_projects.iter().all(|project_id| {
        PRODUCTION_PORTS.iter().all(|port| {
            state.steps.iter().any(|step| {
                step.project_id == *project_id
                    && step.port == *port
                    && step.status == "success"
            })
        })
    })
}

async fn apply_gate_operation<R: RemoteOps>(
    remote: &R,
    operation: GateRemoteOp,
) -> Result<GateRemoteResult, String> {
    match operation {
        GateRemoteOp::Snapshot => {
            let json = remote.read_file(GATE_JSON_PATH).await?;
            let enabled = if remote.exists(GATE_ENABLED_PATH).await? {
                Some(remote.read_file(GATE_ENABLED_PATH).await?)
            } else {
                None
            };
            Ok(GateRemoteResult::Snapshot(GateSnapshot { json, enabled }))
        }
        GateRemoteOp::Close => {
            let existed = remote.exists(GATE_ENABLED_PATH).await?;
            if existed {
                remote.remove_file(GATE_ENABLED_PATH).await?;
            }
            Ok(GateRemoteResult::EnabledRemoved(existed))
        }
        GateRemoteOp::Save { json } => {
            if remote.exists(GATE_ENABLED_PATH).await? {
                return Err("门禁仍处于开启状态，不能覆盖门禁 JSON；请先关闭门禁。".into());
            }
            remote.write_bytes(GATE_JSON_PATH, &json).await?;
            Ok(GateRemoteResult::Unit)
        }
        GateRemoteOp::Open => {
            if remote.exists(GATE_ENABLED_PATH).await? {
                return Err("门禁已经开启。".into());
            }
            remote.write_bytes(GATE_ENABLED_PATH, GATE_OPEN_BYTES).await?;
            Ok(GateRemoteResult::Unit)
        }
        GateRemoteOp::Restore { json, enabled } => {
            remote.write_bytes(GATE_JSON_PATH, &json).await?;
            match enabled {
                Some(bytes) => remote.write_bytes(GATE_ENABLED_PATH, &bytes).await?,
                None => {
                    if remote.exists(GATE_ENABLED_PATH).await? {
                        remote.remove_file(GATE_ENABLED_PATH).await?;
                    }
                }
            }
            Ok(GateRemoteResult::Unit)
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
