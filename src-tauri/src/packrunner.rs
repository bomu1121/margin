//! PackRunner: a deliberately narrow host capability for the fixed local
//! projects the user ships from this machine. It never accepts an arbitrary
//! working directory or shell command; the UI chooses a hard-coded project
//! and preset, and the host owns branch validation, dist cleanup and ZIP
//! layout. See docs/PLUGIN_SDK.md §13.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

use chrono::{Datelike, Local, TimeZone, Timelike};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tauri::{AppHandle, Emitter};
use tokio::io::{AsyncBufReadExt, BufReader as AsyncBufReader};
use tokio::process::Command;
use walkdir::WalkDir;

pub(crate) const ADMIN_PATH: &str = r"D:\Develop\项目\教育算力共享服务平台\data-element-admin-web";
pub(crate) const COMPUTING_PATH: &str =
    r"D:\Develop\项目\教育算力共享服务平台\data-element-computing-web";
pub(crate) const PORTAL_PATH: &str = r"D:\Develop\项目\教育算力共享服务平台\data-portal";
pub(crate) const PORTAL_AUTH_SDK_DIR: &str = "dist-portal-auth-sdk";
pub(crate) const PORTAL_AUTH_SDK_ZIP: &str = "dist-portal-auth-sdk.zip";
pub(crate) const PORTAL_AUTH_SDK_REMOTE_DIR: &str = "portal-auth-sdk";
pub(crate) const PORTAL_AUTH_SDK_FILES: [&str; 3] =
    ["portal-auth-sdk.js", "portal-auth-sdk.css", "version.json"];
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const SDK_PAIR_TOLERANCE_MS: i64 = 10 * 60 * 1000;

#[derive(Clone)]
pub(crate) struct DeployArtifacts {
    pub(crate) project_name: String,
    pub(crate) main_zip: PathBuf,
    pub(crate) sdk_zip: Option<PathBuf>,
}

/// Resolve only the fixed projects and their expected deploy packages.
/// Deploy never accepts a path from the panel, so an iframe cannot turn into a
/// general local-file upload primitive.
pub(crate) fn deploy_artifacts(
    project_id: &str,
    state_root: &Path,
) -> Result<DeployArtifacts, String> {
    let (project_name, project_root) = project_identity(project_id)?;
    let main_zip = project_root.join("dist.zip");
    if !main_zip.is_file() {
        return Err(format!(
            "没有找到 {project_name} 的 dist.zip；先在打包台完成构建。"
        ));
    }
    let sdk_zip = if project_id == "computing" {
        portal_auth_sdk_for_deploy(state_root, project_id, &project_root)?
    } else {
        None
    };
    Ok(DeployArtifacts {
        project_name: project_name.to_string(),
        main_zip,
        sdk_zip,
    })
}

pub(crate) fn deploy_production_artifacts(
    project_id: &str,
    state_root: &Path,
) -> Result<DeployArtifacts, String> {
    let (_, project_root) = project_identity(project_id)?;
    deploy_production_artifacts_in(project_id, state_root, &project_root)
}

pub(crate) fn deploy_production_artifacts_in(
    project_id: &str,
    state_root: &Path,
    project_root: &Path,
) -> Result<DeployArtifacts, String> {
    let (project_name, _) = project_identity(project_id)?;
    let manifest = read_artifact_manifest(state_root, project_id).ok_or_else(|| {
        format!(
            "没有找到 {project_name} 的正式产物清单；请先切到 develop 分支，用 prod-193 预设重新打包。"
        )
    })?;
    if manifest.project_id != project_id {
        return Err(format!(
            "{project_name} 的产物清单项目不匹配：{}",
            manifest.project_id
        ));
    }
    if manifest.preset_id != "prod-193" {
        return Err(format!(
            "{project_name} 当前产物不是 prod-193 正式构建（清单为 {}）；请重新打包。",
            manifest.preset_id
        ));
    }
    if manifest.branch != "develop" {
        return Err(format!(
            "{project_name} 正式产物必须来自 develop 分支，清单记录为：{}；请切回 develop 重新打包。",
            if manifest.branch.trim().is_empty() {
                "未知"
            } else {
                manifest.branch.as_str()
            }
        ));
    }
    if manifest.commit.trim().is_empty() {
        return Err(format!(
            "{project_name} 的正式产物清单缺少 commit；请重新打包。"
        ));
    }

    let main_zip = project_root.join("dist.zip");
    if !main_zip.is_file() {
        return Err(format!(
            "没有找到 {project_name} 的 dist.zip；请先在 develop 分支用 prod-193 重新打包。"
        ));
    }
    if artifact_marker(&main_zip) != Some(manifest.main.clone()) {
        return Err(format!(
            "{project_name} 的 dist.zip 与正式产物清单不一致；请重新打包后再发布。"
        ));
    }
    let main_entry = if project_id == "admin" {
        "dist/production/index.html"
    } else {
        "dist/index.html"
    };
    if !zip_has_entries(&main_zip, &[main_entry]) {
        return Err(format!(
            "{project_name} 的正式 ZIP 布局不正确：缺少 {main_entry}；请重新打包。"
        ));
    }

    let sdk_zip = if project_id == "computing" {
        let sdk_marker = manifest.sdk.as_ref().ok_or_else(|| {
            "算力端正式产物清单缺少 SDK 包；请重新运行 prod-193 预设。".to_string()
        })?;
        let sdk_zip = project_root.join(PORTAL_AUTH_SDK_ZIP);
        if !sdk_zip.is_file() {
            return Err(
                "没有找到算力端 dist-portal-auth-sdk.zip；请重新运行 prod-193 预设。".into(),
            );
        }
        if artifact_marker(&sdk_zip) != Some(sdk_marker.clone()) {
            return Err(
                "算力端 SDK 包与正式产物清单不一致；请重新运行 prod-193 预设。".into(),
            );
        }
        if !zip_has_sdk_entries(&sdk_zip) {
            return Err(
                "算力端 SDK 包缺少 portal-auth-sdk.js / .css / version.json；请重新打包。"
                    .into(),
            );
        }
        Some(sdk_zip)
    } else {
        None
    };

    Ok(DeployArtifacts {
        project_name: project_name.to_string(),
        main_zip,
        sdk_zip,
    })
}

fn project_identity(project_id: &str) -> Result<(&'static str, PathBuf), String> {
    match project_id {
        "admin" => Ok(("管理端", PathBuf::from(ADMIN_PATH))),
        "computing" => Ok(("算力端", PathBuf::from(COMPUTING_PATH))),
        "portal" => Ok(("门户端", PathBuf::from(PORTAL_PATH))),
        other => Err(format!("未知打包项目：{other}")),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PackLayout {
    /// Webpack/Vue CLI projects write `dist/<env>` and need a folder rename
    /// before the server script can consume them.
    EnvFolders,
    /// Vite projects write a flat `dist/`; the server script already accepts it.
    Flat,
}

impl PackLayout {
    fn as_str(self) -> &'static str {
        match self {
            Self::EnvFolders => "env-folders",
            Self::Flat => "flat",
        }
    }
}

#[derive(Clone, Debug)]
pub struct PackPreset {
    pub id: String,
    pub label: String,
    pub script: String,
    pub clean_script: Option<String>,
    pub output_env: Option<String>,
    pub zip_env: String,
    pub note: String,
}

#[derive(Clone, Debug)]
pub struct PackProject {
    pub id: String,
    pub name: String,
    pub subtitle: String,
    pub path: PathBuf,
    pub node_version: String,
    pub layout: PackLayout,
    pub presets: Vec<PackPreset>,
}

fn preset(
    id: &str,
    label: &str,
    script: &str,
    clean_script: Option<&str>,
    output_env: Option<&str>,
    zip_env: &str,
    note: &str,
) -> PackPreset {
    PackPreset {
        id: id.to_string(),
        label: label.to_string(),
        script: script.to_string(),
        clean_script: clean_script.map(str::to_string),
        output_env: output_env.map(str::to_string),
        zip_env: zip_env.to_string(),
        note: note.to_string(),
    }
}

fn default_projects() -> Vec<PackProject> {
    vec![
        PackProject {
            id: "admin".into(),
            name: "管理端".into(),
            subtitle: "data-element-admin-web · Vue CLI".into(),
            path: PathBuf::from(ADMIN_PATH),
            node_version: "16.20.2".into(),
            layout: PackLayout::EnvFolders,
            presets: vec![
                preset(
                    "test",
                    "测试环境 (test)",
                    "build:test",
                    None,
                    Some("test"),
                    "test",
                    "构建到 dist/test；部署脚本按 test 取包。",
                ),
                preset(
                    "test-193",
                    "193 测试 (test-193)",
                    "build:test-193",
                    Some("build:test-193:clean"),
                    Some("test"),
                    "test",
                    "该环境当前也输出到 dist/test；服务器按 test 部署。",
                ),
                preset(
                    "prod-193",
                    "193 生产 (production-193)",
                    "build:prod-193",
                    None,
                    Some("production-193"),
                    "production",
                    "默认把 production-193 改名为 production 后再打包。",
                ),
                preset(
                    "prod",
                    "生产 (production)",
                    "build:prod",
                    None,
                    Some("production"),
                    "production",
                    "构建到 dist/production，原样打包。",
                ),
                preset(
                    "prod-187",
                    "187 生产 (production-187)",
                    "build:prod-187",
                    None,
                    Some("production-187"),
                    "production",
                    "默认把 production-187 改名为 production 后再打包。",
                ),
            ],
        },
        PackProject {
            id: "computing".into(),
            name: "算力端".into(),
            subtitle: "data-element-computing-web · Vite".into(),
            path: PathBuf::from(COMPUTING_PATH),
            node_version: "22.12.0".into(),
            layout: PackLayout::Flat,
            presets: vec![
                preset(
                    "test",
                    "测试环境 (test)",
                    "build:test",
                    None,
                    None,
                    "dist",
                    "并行构建 main / embed / workOrder，主包输出到 dist。",
                ),
                preset(
                    "test-193",
                    "193 测试 (test-193)",
                    "build:test-193",
                    None,
                    None,
                    "dist",
                    "并行构建 main / embed / workOrder / portal-auth-sdk。",
                ),
                preset(
                    "prod-193",
                    "193 生产 (production-193)",
                    "build:prod-193",
                    None,
                    None,
                    "dist",
                    "并行构建 main / embed / workOrder / portal-auth-sdk。",
                ),
                preset(
                    "prod",
                    "生产 (production)",
                    "build:prod",
                    None,
                    None,
                    "dist",
                    "并行构建 main / embed / workOrder。",
                ),
                preset(
                    "prod-187",
                    "187 生产 (production-187)",
                    "build:prod-187",
                    None,
                    None,
                    "dist",
                    "并行构建 main / embed / workOrder。",
                ),
            ],
        },
        PackProject {
            id: "portal".into(),
            name: "门户端".into(),
            subtitle: "data-portal · Vite".into(),
            path: PathBuf::from(PORTAL_PATH),
            node_version: "22.12.0".into(),
            layout: PackLayout::Flat,
            presets: vec![
                preset(
                    "test-193",
                    "193 测试 (test)",
                    "build:test",
                    None,
                    None,
                    "dist",
                    "193 测试构建；npm run build:test 扁平输出到 dist/。",
                ),
                preset(
                    "prod-193",
                    "193 生产 (production-193)",
                    "build:prod-193",
                    None,
                    None,
                    "dist",
                    "193 正式构建扁平输出到 dist/。",
                ),
            ],
        },
    ]
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ZipInfo {
    path: String,
    bytes: u64,
    modified_ms: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PortalAuthSdkState {
    NotApplicable,
    NotRequired,
    Absent,
    Ready,
    Stale,
    Missing,
}

impl PortalAuthSdkState {
    fn as_str(self) -> &'static str {
        match self {
            Self::NotApplicable => "not-applicable",
            Self::NotRequired => "not-required",
            Self::Absent => "none",
            Self::Ready => "ready",
            Self::Stale => "stale",
            Self::Missing => "missing",
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SdkBuildArtifact {
    path: String,
    dir: String,
    bytes: u64,
    entries: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ArtifactMarker {
    bytes: u64,
    modified_ms: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ArtifactManifest {
    project_id: String,
    preset_id: String,
    #[serde(default)]
    branch: String,
    #[serde(default)]
    commit: String,
    built_at_ms: i64,
    main: ArtifactMarker,
    sdk: Option<ArtifactMarker>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PresetView {
    id: String,
    label: String,
    script: String,
    clean_script: Option<String>,
    output_env: Option<String>,
    zip_env: String,
    note: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ProjectStatus {
    id: String,
    name: String,
    subtitle: String,
    path: String,
    node_version: String,
    node_ready: bool,
    layout: String,
    exists: bool,
    branch: String,
    commit: String,
    dirty: bool,
    dirty_files: usize,
    presets: Vec<PresetView>,
    dist_entries: Vec<String>,
    zip: Option<ZipInfo>,
    sdk_zip: Option<ZipInfo>,
    sdk_required: bool,
    sdk_state: String,
    error: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct BranchInfo {
    name: String,
    current: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct BranchList {
    current: String,
    dirty: bool,
    dirty_files: usize,
    branches: Vec<BranchInfo>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct LogEntry {
    stream: String,
    line: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct BuildResult {
    project_id: String,
    preset_id: String,
    label: String,
    node_version: String,
    branch: String,
    commit: String,
    dirty_at_start: bool,
    duration_ms: u64,
    dist_dir: String,
    zip_path: String,
    zip_bytes: u64,
    zip_entries: usize,
    sdk: Option<SdkBuildArtifact>,
    renamed_from: Option<String>,
    renamed_to: Option<String>,
    removed: Vec<String>,
    precleaned: Vec<String>,
    warnings: Vec<String>,
    log: Vec<LogEntry>,
    log_path: String,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct Progress {
    request_id: String,
    stage: String,
    percent: u8,
    message: String,
}

struct FinalizeOutcome {
    dist_dir: PathBuf,
    renamed: Option<(String, String)>,
    removed: Vec<String>,
    warnings: Vec<String>,
}

struct ZipOutcome {
    path: PathBuf,
    bytes: u64,
    entries: usize,
}

pub struct PackRunner {
    root: PathBuf,
    projects: Vec<PackProject>,
    app: Option<AppHandle>,
    pids: Mutex<HashMap<String, u32>>,
    cancelled: Mutex<HashSet<String>>,
    project_locks: Mutex<HashMap<String, Arc<tokio::sync::Mutex<()>>>>,
    artifact_lock: Arc<Mutex<()>>,
}

impl PackRunner {
    pub fn new(root: PathBuf, app: Option<AppHandle>) -> Self {
        Self {
            root,
            projects: default_projects(),
            app,
            pids: Mutex::new(HashMap::new()),
            cancelled: Mutex::new(HashSet::new()),
            project_locks: Mutex::new(HashMap::new()),
            artifact_lock: Arc::new(Mutex::new(())),
        }
    }

    #[cfg(test)]
    fn for_test(root: PathBuf, projects: Vec<PackProject>) -> Self {
        Self {
            root,
            projects,
            app: None,
            pids: Mutex::new(HashMap::new()),
            cancelled: Mutex::new(HashSet::new()),
            project_locks: Mutex::new(HashMap::new()),
            artifact_lock: Arc::new(Mutex::new(())),
        }
    }

    /// Shared with DeployService so a build cannot rewrite dist.zip while a
    /// deploy is validating or copying the current release artifacts.
    pub(crate) fn artifact_lock(&self) -> Arc<Mutex<()>> {
        self.artifact_lock.clone()
    }

    fn project_lock(&self, project_id: &str) -> Arc<tokio::sync::Mutex<()>> {
        let mut locks = self
            .project_locks
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        locks
            .entry(project_id.to_string())
            .or_insert_with(|| Arc::new(tokio::sync::Mutex::new(())))
            .clone()
    }

    fn project(&self, id: &str) -> Result<&PackProject, String> {
        self.projects
            .iter()
            .find(|project| project.id == id)
            .ok_or_else(|| format!("未知打包项目：{id}"))
    }

    fn preset<'a>(&self, project: &'a PackProject, id: &str) -> Result<&'a PackPreset, String> {
        project
            .presets
            .iter()
            .find(|preset| preset.id == id)
            .ok_or_else(|| format!("项目 {} 没有打包预设：{id}", project.id))
    }

    fn backups_dir(&self) -> PathBuf {
        self.root.join("backups")
    }

    fn logs_dir(&self) -> PathBuf {
        self.root.join("logs")
    }

    fn emit(&self, request_id: &str, stage: &str, percent: u8, message: impl Into<String>) {
        if let Some(app) = &self.app {
            let _ = app.emit(
                "packrunner-progress",
                Progress {
                    request_id: request_id.to_string(),
                    stage: stage.to_string(),
                    percent,
                    message: message.into(),
                },
            );
        }
    }

    pub async fn rpc(
        &self,
        method: &str,
        params: Value,
        request_id: Option<String>,
    ) -> Result<Value, String> {
        match method {
            "projects" => Ok(json!(self.projects_status())),
            "branches" => {
                let project = self.project(require_str(&params, "projectId")?)?;
                Ok(json!(self.branches(project)?))
            }
            "switchBranch" => self.switch_branch(&params).await,
            "build" => {
                let request_id = request_id
                    .filter(|value| !value.trim().is_empty())
                    .unwrap_or_else(|| format!("packrunner-{}", now_ms()));
                let result = self.build(&params, &request_id).await?;
                Ok(json!(result))
            }
            "cancel" => {
                let id = require_str(&params, "requestId")?;
                Ok(json!(self.cancel(id)))
            }
            "openOutput" => self.open_output(&params),
            other => Err(format!("不支持的 pack 方法：{other}")),
        }
    }

    fn projects_status(&self) -> Vec<ProjectStatus> {
        self.projects
            .iter()
            .map(|project| {
                let exists = project.path.is_dir();
                let (branch, commit, dirty_files, git_error) = if exists {
                    git_state(&project.path)
                } else {
                    (String::new(), String::new(), 0, "项目目录不存在".to_string())
                };
                let dist_entries = list_entries(&project.path.join("dist"));
                let zip = zip_info(&project.path.join("dist.zip"));
                let sdk_required =
                    portal_auth_sdk_required(&self.root, &project.id, &project.path);
                let sdk_zip = if project.id == "computing" && sdk_required {
                    zip_info(&project.path.join(PORTAL_AUTH_SDK_ZIP))
                } else {
                    None
                };
                let sdk_state = if project.id != "computing" {
                    PortalAuthSdkState::NotApplicable
                } else if sdk_required {
                    portal_auth_sdk_state(&self.root, &project.id, &project.path)
                } else {
                    PortalAuthSdkState::NotRequired
                };
                ProjectStatus {
                    id: project.id.clone(),
                    name: project.name.clone(),
                    subtitle: project.subtitle.clone(),
                    path: project.path.display().to_string(),
                    node_version: project.node_version.clone(),
                    node_ready: node_executable(&project.node_version).is_file(),
                    layout: project.layout.as_str().to_string(),
                    exists,
                    branch,
                    commit,
                    dirty: dirty_files > 0,
                    dirty_files,
                    presets: project
                        .presets
                        .iter()
                        .map(|preset| PresetView {
                            id: preset.id.clone(),
                            label: preset.label.clone(),
                            script: preset.script.clone(),
                            clean_script: preset.clean_script.clone(),
                            output_env: preset.output_env.clone(),
                            zip_env: preset.zip_env.clone(),
                            note: preset.note.clone(),
                        })
                        .collect(),
                    dist_entries,
                    zip,
                    sdk_zip,
                    sdk_required,
                    sdk_state: sdk_state.as_str().to_string(),
                    error: git_error,
                }
            })
            .collect()
    }

    fn branches(&self, project: &PackProject) -> Result<BranchList, String> {
        if !project.path.is_dir() {
            return Err(format!("项目目录不存在：{}", project.path.display()));
        }
        let (current, _, dirty_files, error) = git_state(&project.path);
        if !error.is_empty() {
            return Err(error);
        }
        let output = git(&project.path, &["for-each-ref", "--format=%(refname:short)", "refs/heads"])?;
        let mut branches: Vec<BranchInfo> = output
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(|name| BranchInfo {
                name: name.to_string(),
                current: name == current,
            })
            .collect();
        branches.sort_by(|a, b| {
            b.current
                .cmp(&a.current)
                .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
        });
        Ok(BranchList {
            current,
            dirty: dirty_files > 0,
            dirty_files,
            branches,
        })
    }

    async fn switch_branch(&self, params: &Value) -> Result<Value, String> {
        let project = self.project(require_str(params, "projectId")?)?;
        let project_lock = self.project_lock(&project.id);
        let _project_guard = project_lock.lock().await;
        let branch = require_str(params, "branch")?.trim();
        if branch.is_empty() {
            return Err("分支名不能为空".into());
        }
        if !project.path.is_dir() {
            return Err(format!("项目目录不存在：{}", project.path.display()));
        }
        let (current, _, dirty_files, error) = git_state(&project.path);
        if !error.is_empty() {
            return Err(error);
        }
        if dirty_files > 0 {
            return Err(format!(
                "工作区有 {dirty_files} 个未提交改动，宿主拒绝切分支；请先提交或 stash。"
            ));
        }
        if branch == current {
            return Ok(json!({ "branch": current, "changed": false }));
        }
        let local = git(&project.path, &["for-each-ref", "--format=%(refname:short)", "refs/heads"])?;
        if !local.lines().any(|name| name.trim() == branch) {
            return Err(format!("本机没有这个分支：{branch}"));
        }
        let mut checkout_command = std::process::Command::new("git");
        checkout_command.args(["-C", &project.path.display().to_string(), "switch", branch]);
        let checkout = no_window(&mut checkout_command)
            .output()
            .map_err(|error| format!("无法运行 git：{error}"))?;
        if !checkout.status.success() {
            let stderr = String::from_utf8_lossy(&checkout.stderr).trim().to_string();
            let mut fallback_command = std::process::Command::new("git");
            fallback_command.args(["-C", &project.path.display().to_string(), "checkout", branch]);
            let fallback = no_window(&mut fallback_command)
                .output()
                .map_err(|error| format!("无法运行 git：{error}"))?;
            if !fallback.status.success() {
                return Err(format!("切换分支失败：{stderr}"));
            }
        }
        let (next, commit, _, error) = git_state(&project.path);
        if !error.is_empty() {
            return Err(error);
        }
        Ok(json!({ "branch": next, "commit": commit, "changed": true }))
    }

    pub fn cancel(&self, request_id: &str) -> bool {
        let pid = self
            .pids
            .lock()
            .ok()
            .and_then(|mut pids| pids.remove(request_id));
        let Some(pid) = pid else {
            return false;
        };
        if let Ok(mut cancelled) = self.cancelled.lock() {
            cancelled.insert(request_id.to_string());
        }
        kill_process_tree(pid);
        true
    }

    async fn build(&self, params: &Value, request_id: &str) -> Result<BuildResult, String> {
        let project = self.project(require_str(params, "projectId")?)?;
        let project_lock = self.project_lock(&project.id);
        let _project_guard = project_lock.lock().await;
        let preset = self.preset(project, require_str(params, "presetId")?)?;
        if !project.path.is_dir() {
            return Err(format!("项目目录不存在：{}", project.path.display()));
        }
        let started = Instant::now();
        let stamp = Local::now().format("%Y%m%d-%H%M%S").to_string();
        let mut warnings = Vec::new();
        let (branch, commit, dirty_files, git_error) = git_state(&project.path);
        if !git_error.is_empty() {
            warnings.push(git_error.clone());
        }
        ensure_production_build_ready(
            &project.name,
            &preset.id,
            &branch,
            &commit,
            &git_error,
        )?;
        if dirty_files > 0 {
            warnings.push(format!("构建开始时工作区有 {dirty_files} 个未提交改动。"));
        }

        self.emit(request_id, "prepare", 3, "检查项目目录与预设");
        let log = Arc::new(Mutex::new(Vec::<LogEntry>::new()));
        let percent = Arc::new(AtomicU8::new(4));
        let preclean = params
            .get("preclean")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let prune = params
            .get("prune")
            .or_else(|| params.get("clean"))
            .and_then(Value::as_bool)
            .unwrap_or(project.layout == PackLayout::EnvFolders);
        let mut precleaned = Vec::new();
        if preclean {
            if let Some(script) = preset.clean_script.as_deref() {
                self.emit(
                    request_id,
                    "clean",
                    6,
                    format!("npm run {script}（构建前清理）"),
                );
                push_log(
                    &log,
                    "stdout",
                    format!("> npm run {script}  # 构建前清理"),
                );
            } else {
                self.emit(request_id, "clean", 6, "清理缓存与上次产物");
                precleaned = self.preclean(project, preset)?;
                push_log(
                    &log,
                    "stdout",
                    if precleaned.is_empty() {
                        "> clean: 没有需要清理的缓存或产物".to_string()
                    } else {
                        format!("> clean: 已删除 {}", precleaned.join(", "))
                    },
                );
            }
        }
        let script = if preclean {
            preset.clean_script.as_deref().unwrap_or(&preset.script)
        } else {
            &preset.script
        };
        self.emit(
            request_id,
            "build",
            8,
            format!("Node {} · npm run {}", project.node_version, script),
        );

        let mut command = build_command(project, script)?;
        let mut child = command
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .stdin(Stdio::null())
            .spawn()
            .map_err(|error| format!("启动 npm 失败：{error}"))?;
        let pid = child
            .id()
            .ok_or_else(|| "无法读取构建进程 PID".to_string())?;
        if let Ok(mut pids) = self.pids.lock() {
            pids.insert(request_id.to_string(), pid);
        }

        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| "无法读取构建 stdout".to_string())?;
        let stderr = child
            .stderr
            .take()
            .ok_or_else(|| "无法读取构建 stderr".to_string())?;
        let stdout_task = tokio::spawn(read_stream(
            stdout,
            "stdout",
            request_id.to_string(),
            log.clone(),
            percent.clone(),
            self.app.clone(),
        ));
        let stderr_task = tokio::spawn(read_stream(
            stderr,
            "stderr",
            request_id.to_string(),
            log.clone(),
            percent.clone(),
            self.app.clone(),
        ));
        let status = child.wait().await;
        let _ = stdout_task.await;
        let _ = stderr_task.await;
        if let Ok(mut pids) = self.pids.lock() {
            pids.remove(request_id);
        }
        let cancelled = self
            .cancelled
            .lock()
            .map(|mut set| set.remove(request_id))
            .unwrap_or(false);
        let status = status.map_err(|error| format!("等待构建进程失败：{error}"))?;
        if cancelled {
            return Err("已取消".into());
        }
        if !status.success() {
            let tail = log_tail(&log, 24);
            return Err(format!(
                "构建失败（exit {}）。最后输出：\n{}",
                status.code().unwrap_or(-1),
                tail.join("\n")
            ));
        }

        percent.store(72, Ordering::Relaxed);
        self.emit(request_id, "verify", 72, "检查构建产物");
        let output_dir = match project.layout {
            PackLayout::EnvFolders => {
                let env = preset
                    .output_env
                    .as_deref()
                    .ok_or_else(|| format!("预设 {} 缺少输出目录", preset.id))?;
                project.path.join("dist").join(env)
            }
            PackLayout::Flat => project.path.join("dist"),
        };
        if !output_dir.join("index.html").is_file() {
            return Err(format!(
                "构建完成但没有找到入口文件：{}",
                output_dir.join("index.html").display()
            ));
        }

        percent.store(80, Ordering::Relaxed);
        self.emit(request_id, "finalize", 80, "整理 dist 目录");
        let rename_to = optional_str(params, "renameTo");
        let artifact_guard = self
            .artifact_lock
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let finalized = self.finalize(project, preset, rename_to, prune, &stamp)?;
        warnings.extend(finalized.warnings);

        let wants_sdk = project.id == "computing" && preset.script.contains("-193");
        let sdk_dir = if wants_sdk {
            let dir = project.path.join(PORTAL_AUTH_SDK_DIR);
            validate_portal_auth_sdk_dir(&dir)?;
            Some(dir)
        } else {
            None
        };

        percent.store(90, Ordering::Relaxed);
        self.emit(request_id, "zip", 90, "生成 dist.zip");
        let zip_path = project.path.join("dist.zip");
        let zipped = zip_dist(&project.path, &finalized.dist_dir, &zip_path)?;

        let sdk = if let Some(sdk_dir) = sdk_dir {
            percent.store(94, Ordering::Relaxed);
            self.emit(request_id, "zip", 94, "生成 dist-portal-auth-sdk.zip");
            let sdk_zip_path = project.path.join(PORTAL_AUTH_SDK_ZIP);
            let zipped_sdk = zip_dist(&project.path, &sdk_dir, &sdk_zip_path)?;
            push_log(
                &log,
                "stdout",
                format!(
                    "> sdk zip: {}（{} 项，{} 字节）",
                    sdk_zip_path.display(),
                    zipped_sdk.entries,
                    zipped_sdk.bytes
                ),
            );
            Some(SdkBuildArtifact {
                path: sdk_zip_path.display().to_string(),
                dir: sdk_dir.display().to_string(),
                bytes: zipped_sdk.bytes,
                entries: zipped_sdk.entries,
            })
        } else {
            None
        };
        let main_marker = artifact_marker(&zip_path)
            .ok_or_else(|| format!("无法读取 {} 信息", zip_path.display()))?;
        let sdk_marker = match &sdk {
            Some(item) => Some(
                artifact_marker(Path::new(&item.path))
                    .ok_or_else(|| format!("无法读取 {} 信息", item.path))?,
            ),
            None => None,
        };
        write_artifact_manifest(
            &self.root,
            &ArtifactManifest {
                project_id: project.id.clone(),
                preset_id: preset.id.clone(),
                branch: branch.clone(),
                commit: commit.clone(),
                built_at_ms: Local::now().timestamp_millis(),
                main: main_marker,
                sdk: sdk_marker,
            },
        )?;
        drop(artifact_guard);

        let log_path = self.write_log(project, &stamp, &log);
        percent.store(100, Ordering::Relaxed);
        self.emit(request_id, "done", 100, "打包完成");
        let log_entries = log.lock().map(|items| items.clone()).unwrap_or_default();
        Ok(BuildResult {
            project_id: project.id.clone(),
            preset_id: preset.id.clone(),
            label: preset.label.clone(),
            node_version: project.node_version.clone(),
            branch,
            commit,
            dirty_at_start: dirty_files > 0,
            duration_ms: started.elapsed().as_millis() as u64,
            dist_dir: finalized.dist_dir.display().to_string(),
            zip_path: zipped.path.display().to_string(),
            zip_bytes: zipped.bytes,
            zip_entries: zipped.entries,
            sdk,
            renamed_from: finalized.renamed.as_ref().map(|(from, _)| from.clone()),
            renamed_to: finalized.renamed.as_ref().map(|(_, to)| to.clone()),
            removed: finalized.removed,
            precleaned,
            warnings,
            log: log_entries,
            log_path,
        })
    }

    fn finalize(
        &self,
        project: &PackProject,
        preset: &PackPreset,
        rename_to: Option<&str>,
        clean: bool,
        stamp: &str,
    ) -> Result<FinalizeOutcome, String> {
        match project.layout {
            PackLayout::Flat => {
                let mut warnings = Vec::new();
                if clean {
                    warnings.push(
                        "该项目输出扁平 dist，清理 dist 会删除本次构建本身，已跳过。".to_string(),
                    );
                }
                Ok(FinalizeOutcome {
                    dist_dir: project.path.join("dist"),
                    renamed: None,
                    removed: Vec::new(),
                    warnings,
                })
            }
            PackLayout::EnvFolders => {
                let output_env = preset
                    .output_env
                    .as_deref()
                    .ok_or_else(|| format!("预设 {} 缺少输出目录", preset.id))?;
                let dist = project.path.join("dist");
                let source = dist.join(output_env);
                if !source.is_dir() {
                    return Err(format!("构建产物目录不存在：{}", source.display()));
                }
                let target_name = rename_to.unwrap_or(&preset.zip_env).trim();
                if !safe_dir_name(target_name) {
                    return Err(format!("产物目录名不合法：{target_name}"));
                }
                let target = dist.join(target_name);
                let mut renamed = None;
                if source != target {
                    if target.exists() {
                        let backup = self
                            .backups_dir()
                            .join(&project.id)
                            .join(format!("{stamp}-{target_name}"));
                        move_entry(&target, &backup)?;
                    }
                    fs::rename(&source, &target).map_err(|error| {
                        format!(
                            "无法把 {} 改名为 {}：{error}",
                            source.display(),
                            target.display()
                        )
                    })?;
                    renamed = Some((output_env.to_string(), target_name.to_string()));
                }

                let mut removed = Vec::new();
                if clean {
                    let entries = fs::read_dir(&dist)
                        .map_err(|error| format!("读取 dist 失败：{error}"))?;
                    for entry in entries {
                        let entry = entry.map_err(|error| format!("读取 dist 项失败：{error}"))?;
                        let name = entry.file_name().to_string_lossy().to_string();
                        if name == target_name {
                            continue;
                        }
                        remove_entry(&entry.path())?;
                        removed.push(name);
                    }
                }
                Ok(FinalizeOutcome {
                    dist_dir: target,
                    renamed,
                    removed,
                    warnings: Vec::new(),
                })
            }
        }
    }

    fn preclean(&self, project: &PackProject, preset: &PackPreset) -> Result<Vec<String>, String> {
        let mut paths = Vec::new();
        match project.layout {
            PackLayout::EnvFolders => {
                let env = preset
                    .output_env
                    .as_deref()
                    .ok_or_else(|| format!("预设 {} 缺少输出目录", preset.id))?;
                paths.push(project.path.join("dist").join(env));
            }
            PackLayout::Flat => {
                for name in ["dist", "dist-embed", "dist-workOrder"] {
                    paths.push(project.path.join(name));
                }
                if preset.script.contains("-193") {
                    paths.push(project.path.join(PORTAL_AUTH_SDK_DIR));
                }
            }
        }
        let mut removed = Vec::new();
        for path in paths {
            if !path.exists() {
                continue;
            }
            remove_entry(&path)?;
            removed.push(zip_name(&project.path, &path));
        }
        Ok(removed)
    }

    fn write_log(&self, project: &PackProject, stamp: &str, log: &Arc<Mutex<Vec<LogEntry>>>) -> String {
        let dir = self.logs_dir();
        if fs::create_dir_all(&dir).is_err() {
            return String::new();
        }
        let path = dir.join(format!("{}-{stamp}.log", project.id));
        let entries = log.lock().map(|items| items.clone()).unwrap_or_default();
        let mut text = String::new();
        for entry in entries {
            text.push_str(&format!("[{}] {}\n", entry.stream, entry.line));
        }
        match fs::write(&path, text) {
            Ok(()) => path.display().to_string(),
            Err(_) => String::new(),
        }
    }

    fn open_output(&self, params: &Value) -> Result<Value, String> {
        let project = self.project(require_str(params, "projectId")?)?;
        let zip_path = project.path.join("dist.zip");
        let target = if zip_path.is_file() {
            zip_path
        } else {
            let dist = project.path.join("dist");
            if !dist.is_dir() {
                return Err("当前项目还没有 dist 或 dist.zip".into());
            }
            dist
        };
        open_in_explorer(&target)?;
        Ok(json!({ "path": target.display().to_string() }))
    }
}

fn require_str<'a>(params: &'a Value, key: &str) -> Result<&'a str, String> {
    params
        .get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| format!("缺少参数：{key}"))
}

fn optional_str<'a>(params: &'a Value, key: &str) -> Option<&'a str> {
    params
        .get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
}

fn safe_dir_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && name != "."
        && name != ".."
        && name
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | '-'))
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or(0)
}

fn modified_ms(path: &Path) -> u64 {
    fs::metadata(path)
        .and_then(|meta| meta.modified())
        .ok()
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or(0)
}

fn ensure_production_build_ready(
    project_name: &str,
    preset_id: &str,
    branch: &str,
    commit: &str,
    git_error: &str,
) -> Result<(), String> {
    if preset_id != "prod-193" {
        return Ok(());
    }
    if !git_error.is_empty() {
        return Err(format!(
            "{project_name} 正式构建前无法确认分支与提交：{git_error}"
        ));
    }
    if branch != "develop" {
        return Err(format!(
            "{project_name} 正式构建 prod-193 只能使用 develop 分支，当前分支为 {}；未执行清理和构建。",
            if branch.trim().is_empty() {
                "未知"
            } else {
                branch
            }
        ));
    }
    if commit.trim().is_empty() {
        return Err(format!(
            "{project_name} 正式构建 prod-193 无法读取当前提交；未执行清理和构建。"
        ));
    }
    Ok(())
}

fn artifact_marker(path: &Path) -> Option<ArtifactMarker> {
    let meta = fs::metadata(path).ok()?;
    if !meta.is_file() {
        return None;
    }
    Some(ArtifactMarker {
        bytes: meta.len(),
        modified_ms: modified_ms(path),
    })
}

fn artifact_manifest_path(state_root: &Path, project_id: &str) -> PathBuf {
    state_root
        .join("artifacts")
        .join(format!("{project_id}.json"))
}

fn read_artifact_manifest(state_root: &Path, project_id: &str) -> Option<ArtifactManifest> {
    let raw = fs::read_to_string(artifact_manifest_path(state_root, project_id)).ok()?;
    serde_json::from_str(&raw).ok()
}

fn write_artifact_manifest(
    state_root: &Path,
    manifest: &ArtifactManifest,
) -> Result<(), String> {
    let path = artifact_manifest_path(state_root, &manifest.project_id);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("创建产物清单目录失败：{error}"))?;
    }
    let raw = serde_json::to_string_pretty(manifest)
        .map_err(|error| format!("序列化产物清单失败：{error}"))?;
    fs::write(&path, raw).map_err(|error| format!("保存产物清单失败：{error}"))
}

fn validate_portal_auth_sdk_dir(dir: &Path) -> Result<(), String> {
    if !dir.is_dir() {
        return Err(format!(
            "193 预设没有生成 SDK 目录：{}；请检查 portal-auth-sdk 构建脚本。",
            dir.display()
        ));
    }
    for name in PORTAL_AUTH_SDK_FILES {
        let path = dir.join(name);
        if !path.is_file() {
            return Err(format!(
                "SDK 构建产物缺少 {name}：{}；请检查 portal-auth-sdk 构建结果。",
                path.display()
            ));
        }
    }
    Ok(())
}

fn portal_auth_sdk_state(
    state_root: &Path,
    project_id: &str,
    project_root: &Path,
) -> PortalAuthSdkState {
    if project_id != "computing" {
        return PortalAuthSdkState::NotApplicable;
    }
    let main_zip = project_root.join("dist.zip");
    let sdk_zip = project_root.join(PORTAL_AUTH_SDK_ZIP);
    if !sdk_zip.is_file() {
        return if project_root.join(PORTAL_AUTH_SDK_DIR).is_dir() {
            PortalAuthSdkState::Absent
        } else {
            PortalAuthSdkState::Missing
        };
    }
    if !main_zip.is_file() {
        return PortalAuthSdkState::Stale;
    }
    if !zip_has_entries(&main_zip, &["dist/index.html"]) || !zip_has_sdk_entries(&sdk_zip) {
        return PortalAuthSdkState::Stale;
    }
    // 打包台自己的构建有清单快速路径；只有两份 ZIP 都与旧清单不一致时，
    // 才视为手动或外部重建，并按 ZIP 内真实构建时间判断配对关系。
    if let Some(manifest) = read_artifact_manifest(state_root, project_id) {
        if manifest.project_id == project_id {
            let main_matches = artifact_marker(&main_zip) == Some(manifest.main);
            let sdk_matches = manifest.sdk.is_some()
                && artifact_marker(&sdk_zip) == manifest.sdk;
            if main_matches && sdk_matches {
                return PortalAuthSdkState::Ready;
            }
            if main_matches || sdk_matches {
                return PortalAuthSdkState::Stale;
            }
        }
    }
    let main_time = match zip_entry_local_ms(&main_zip, "dist/index.html") {
        Ok(value) => value,
        Err(_) => return PortalAuthSdkState::Stale,
    };
    let sdk_time = match sdk_zip_built_at_ms(&sdk_zip) {
        Ok(value) => value,
        Err(_) => match zip_entry_local_ms(&sdk_zip, "dist-portal-auth-sdk/version.json") {
            Ok(value) => value,
            Err(_) => return PortalAuthSdkState::Stale,
        },
    };
    if (main_time - sdk_time).abs() <= SDK_PAIR_TOLERANCE_MS {
        PortalAuthSdkState::Ready
    } else {
        PortalAuthSdkState::Stale
    }
}

/// Only 193 builds publish the portal-auth SDK alongside the main site.
/// Regular test/prod builds have no SDK and must stay deployable on their own.
fn portal_auth_sdk_required(state_root: &Path, project_id: &str, project_root: &Path) -> bool {
    if project_id != "computing" {
        return false;
    }
    let main_zip = project_root.join("dist.zip");
    let sdk_zip = project_root.join(PORTAL_AUTH_SDK_ZIP);
    if let Some(manifest) = read_artifact_manifest(state_root, project_id) {
        if manifest.project_id == project_id
            && artifact_marker(&main_zip) == Some(manifest.main)
        {
            return manifest.preset_id.contains("-193") || manifest.sdk.is_some();
        }
    }
    sdk_zip.is_file()
}

fn zip_has_entries(path: &Path, entries: &[&str]) -> bool {
    let Ok(file) = fs::File::open(path) else {
        return false;
    };
    let Ok(mut archive) = zip::ZipArchive::new(file) else {
        return false;
    };
    entries
        .iter()
        .all(|name| archive.by_name(name).is_ok())
}

fn zip_has_sdk_entries(path: &Path) -> bool {
    let Ok(file) = fs::File::open(path) else {
        return false;
    };
    let Ok(mut archive) = zip::ZipArchive::new(file) else {
        return false;
    };
    PORTAL_AUTH_SDK_FILES.iter().all(|name| {
        archive
            .by_name(&format!("{PORTAL_AUTH_SDK_DIR}/{name}"))
            .is_ok()
    })
}

fn zip_entry_local_ms(path: &Path, name: &str) -> Result<i64, String> {
    let file = fs::File::open(path).map_err(|error| format!("打开 ZIP 失败：{error}"))?;
    let mut archive =
        zip::ZipArchive::new(file).map_err(|error| format!("ZIP 格式无效：{error}"))?;
    let entry = archive
        .by_name(name)
        .map_err(|_| format!("ZIP 缺少 {name}"))?;
    let dt = entry
        .last_modified()
        .ok_or_else(|| format!("{name} 缺少修改时间"))?;
    let local = Local
        .with_ymd_and_hms(
            dt.year() as i32,
            dt.month() as u32,
            dt.day() as u32,
            dt.hour() as u32,
            dt.minute() as u32,
            dt.second() as u32,
        )
        .single()
        .ok_or_else(|| format!("{name} 修改时间无效"))?;
    Ok(local.timestamp_millis())
}

fn sdk_zip_built_at_ms(path: &Path) -> Result<i64, String> {
    let file = fs::File::open(path).map_err(|error| format!("打开 SDK ZIP 失败：{error}"))?;
    let mut archive =
        zip::ZipArchive::new(file).map_err(|error| format!("SDK ZIP 格式无效：{error}"))?;
    let mut entry = archive
        .by_name("dist-portal-auth-sdk/version.json")
        .map_err(|_| "SDK ZIP 缺少 dist-portal-auth-sdk/version.json".to_string())?;
    let mut raw = String::new();
    entry
        .read_to_string(&mut raw)
        .map_err(|error| format!("读取 SDK version.json 失败：{error}"))?;
    let value: Value = serde_json::from_str(&raw)
        .map_err(|error| format!("SDK version.json 无效：{error}"))?;
    let built_at = value
        .get("builtAt")
        .and_then(Value::as_str)
        .ok_or_else(|| "SDK version.json 缺少 builtAt".to_string())?;
    let parsed = chrono::DateTime::parse_from_rfc3339(built_at)
        .map_err(|error| format!("SDK builtAt 无效：{error}"))?;
    Ok(parsed.timestamp_millis())
}

fn portal_auth_sdk_for_deploy(
    state_root: &Path,
    project_id: &str,
    project_root: &Path,
) -> Result<Option<PathBuf>, String> {
    if !portal_auth_sdk_required(state_root, project_id, project_root) {
        return Ok(None);
    }
    match portal_auth_sdk_state(state_root, project_id, project_root) {
        PortalAuthSdkState::NotApplicable | PortalAuthSdkState::NotRequired => Ok(None),
        PortalAuthSdkState::Ready => Ok(Some(project_root.join(PORTAL_AUTH_SDK_ZIP))),
        PortalAuthSdkState::Missing => Err(
            "算力端 SDK 目录不存在：请重新运行 193 预设，并确认 portal-auth-sdk 构建成功。"
                .into(),
        ),
        PortalAuthSdkState::Absent => Err(
            "算力端 SDK 包未同步：请重新运行 193 预设，同时生成 dist.zip 和 dist-portal-auth-sdk.zip。"
                .into(),
        ),
        PortalAuthSdkState::Stale => Err(
            "算力端 SDK 包已过期：dist.zip 与 SDK 包不是同一次 193 构建，请重新打包后再发布。"
                .into(),
        ),
    }
}

fn zip_info(path: &Path) -> Option<ZipInfo> {
    let meta = fs::metadata(path).ok()?;
    if !meta.is_file() {
        return None;
    }
    Some(ZipInfo {
        path: path.display().to_string(),
        bytes: meta.len(),
        modified_ms: modified_ms(path),
    })
}

fn list_entries(path: &Path) -> Vec<String> {
    let Ok(entries) = fs::read_dir(path) else {
        return Vec::new();
    };
    let mut names: Vec<String> = entries
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().to_string())
        .collect();
    names.sort();
    names
}

fn git(path: &Path, args: &[&str]) -> Result<String, String> {
    let mut command = std::process::Command::new("git");
    command.arg("-C").arg(path).args(args);
    let output = no_window(&mut command)
        .output()
        .map_err(|error| format!("无法运行 git：{error}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(if stderr.is_empty() {
            "git 命令失败".to_string()
        } else {
            stderr
        });
    }
    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}

fn git_state(path: &Path) -> (String, String, usize, String) {
    let branch = git(path, &["rev-parse", "--abbrev-ref", "HEAD"]).unwrap_or_default();
    let commit = git(path, &["rev-parse", "--short", "HEAD"]).unwrap_or_default();
    let status = git(path, &["status", "--porcelain=v1"]);
    match status {
        Ok(text) => {
            let dirty_files = text.lines().filter(|line| !line.trim().is_empty()).count();
            (
                branch.trim().to_string(),
                commit.trim().to_string(),
                dirty_files,
                String::new(),
            )
        }
        Err(error) => (
            branch.trim().to_string(),
            commit.trim().to_string(),
            0,
            error,
        ),
    }
}

fn node_version_dir(version: &str) -> PathBuf {
    let root = std::env::var_os("NVM_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"D:\Develop\nvm"));
    root.join(format!("v{version}"))
}

fn node_executable(version: &str) -> PathBuf {
    #[cfg(windows)]
    {
        node_version_dir(version).join("node.exe")
    }
    #[cfg(not(windows))]
    {
        node_version_dir(version).join("bin").join("node")
    }
}

fn build_command(project: &PackProject, script: &str) -> Result<Command, String> {
    if !script
        .chars()
        .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, ':' | '-' | '_' | '.'))
    {
        return Err(format!("脚本名不合法：{script}"));
    }
    #[cfg(windows)]
    {
        let node_dir = node_version_dir(&project.node_version);
        if !node_executable(&project.node_version).is_file() {
            return Err(format!(
                "找不到 Node {}：{}。请先执行 nvm install {}。",
                project.node_version,
                node_executable(&project.node_version).display(),
                project.node_version
            ));
        }
        let mut paths = vec![node_dir];
        if let Some(existing) = std::env::var_os("PATH") {
            paths.extend(std::env::split_paths(&existing));
        }
        let path = std::env::join_paths(paths)
            .map_err(|error| format!("无法设置 Node {} 的 PATH：{error}", project.node_version))?;
        let mut command = Command::new("cmd");
        command
            .args(["/C", "npm", "run", script])
            .current_dir(&project.path)
            .env("PATH", path)
            .env("NODE_VERSION", &project.node_version)
            .env("NO_COLOR", "1")
            .env("FORCE_COLOR", "0")
            .creation_flags(CREATE_NO_WINDOW);
        Ok(command)
    }
    #[cfg(not(windows))]
    {
        let mut command = Command::new("sh");
        command
            .args(["-lc", &format!("npm run {script}")])
            .current_dir(&project.path)
            .env("NO_COLOR", "1")
            .env("FORCE_COLOR", "0");
        Ok(command)
    }
}

async fn read_stream<R>(
    stream: R,
    label: &'static str,
    request_id: String,
    log: Arc<Mutex<Vec<LogEntry>>>,
    percent: Arc<AtomicU8>,
    app: Option<AppHandle>,
) where
    R: tokio::io::AsyncRead + Unpin,
{
    let mut reader = AsyncBufReader::new(stream);
    let mut line = String::new();
    loop {
        line.clear();
        match reader.read_line(&mut line).await {
            Ok(0) => break,
            Ok(_) => {
                let text = line.trim_end_matches(['\r', '\n']).to_string();
                if text.is_empty() {
                    continue;
                }
                let text = text.chars().take(1200).collect::<String>();
                if let Ok(mut entries) = log.lock() {
                    if entries.len() < 5000 {
                        entries.push(LogEntry {
                            stream: label.to_string(),
                            line: text.clone(),
                        });
                    }
                }
                if let Some(app) = &app {
                    let _ = app.emit(
                        "packrunner-progress",
                        Progress {
                            request_id: request_id.clone(),
                            stage: label.to_string(),
                            percent: percent.load(Ordering::Relaxed),
                            message: text,
                        },
                    );
                }
            }
            Err(_) => break,
        }
    }
}

fn log_tail(log: &Arc<Mutex<Vec<LogEntry>>>, limit: usize) -> Vec<String> {
    log.lock()
        .map(|entries| {
            entries
                .iter()
                .rev()
                .take(limit)
                .rev()
                .map(|entry| format!("[{}] {}", entry.stream, entry.line))
                .collect()
        })
        .unwrap_or_default()
}

fn push_log(log: &Arc<Mutex<Vec<LogEntry>>>, stream: &str, line: String) {
    if let Ok(mut entries) = log.lock() {
        entries.push(LogEntry {
            stream: stream.to_string(),
            line,
        });
    }
}

fn remove_entry(path: &Path) -> Result<(), String> {
    let result = if path.is_dir() {
        fs::remove_dir_all(path)
    } else {
        fs::remove_file(path)
    };
    result.map_err(|error| format!("删除 {} 失败：{error}", path.display()))
}

fn move_entry(source: &Path, target: &Path) -> Result<(), String> {
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("创建备份目录失败：{error}"))?;
    }
    if fs::rename(source, target).is_ok() {
        return Ok(());
    }
    copy_entry(source, target)?;
    remove_entry(source)
}

fn copy_entry(source: &Path, target: &Path) -> Result<(), String> {
    if source.is_dir() {
        fs::create_dir_all(target).map_err(|error| format!("创建备份目录失败：{error}"))?;
        for entry in fs::read_dir(source).map_err(|error| format!("读取目录失败：{error}"))? {
            let entry = entry.map_err(|error| format!("读取目录项失败：{error}"))?;
            copy_entry(&entry.path(), &target.join(entry.file_name()))?;
        }
        Ok(())
    } else {
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(|error| format!("创建备份目录失败：{error}"))?;
        }
        fs::copy(source, target)
            .map(|_| ())
            .map_err(|error| format!("备份 {} 失败：{error}", source.display()))
    }
}

fn zip_dist(project: &Path, dist: &Path, zip_path: &Path) -> Result<ZipOutcome, String> {
    if !dist.is_dir() {
        return Err(format!("目录不存在：{}", dist.display()));
    }
    let archive_name = zip_path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("output.zip");
    let temp = project.join(format!("{archive_name}.tmp"));
    let _ = fs::remove_file(&temp);
    let file = fs::File::create(&temp).map_err(|error| format!("创建 ZIP 失败：{error}"))?;
    let mut writer = zip::ZipWriter::new(std::io::BufWriter::new(file));
    let dir_options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
        .unix_permissions(0o755);
    let file_options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
        .unix_permissions(0o644);
    let mut entries = 0usize;
    let mut files = Vec::new();
    for entry in WalkDir::new(dist).follow_links(false) {
        let entry = entry.map_err(|error| format!("遍历 dist 失败：{error}"))?;
        let path = entry.path();
        if entry.file_type().is_dir() {
            let name = zip_name(project, path) + "/";
            writer
                .add_directory(name, dir_options.last_modified_time(zip_mtime(path)))
                .map_err(|error| format!("写入 ZIP 目录失败：{error}"))?;
            entries += 1;
        } else if entry.file_type().is_file() {
            files.push((path.to_path_buf(), zip_mtime(path)));
        }
    }
    for (path, modified) in files {
        let name = zip_name(project, &path);
        writer
            .start_file(name, file_options.last_modified_time(modified))
            .map_err(|error| format!("写入 ZIP 失败：{error}"))?;
        let mut input =
            fs::File::open(&path).map_err(|error| format!("读取 {} 失败：{error}", path.display()))?;
        let mut buffer = [0u8; 64 * 1024];
        loop {
            let read = input
                .read(&mut buffer)
                .map_err(|error| format!("读取 {} 失败：{error}", path.display()))?;
            if read == 0 {
                break;
            }
            writer
                .write_all(&buffer[..read])
                .map_err(|error| format!("写入 ZIP 失败：{error}"))?;
        }
        entries += 1;
    }
    let mut output = writer.finish().map_err(|error| format!("完成 ZIP 失败：{error}"))?;
    output.flush().map_err(|error| format!("刷新 ZIP 失败：{error}"))?;
    drop(output);
    let bytes = fs::metadata(&temp)
        .map(|meta| meta.len())
        .map_err(|error| format!("读取 ZIP 大小失败：{error}"))?;
    if zip_path.exists() {
        fs::remove_file(zip_path)
            .map_err(|error| format!("替换旧 {archive_name} 失败：{error}"))?;
    }
    fs::rename(&temp, zip_path)
        .map_err(|error| format!("保存 {archive_name} 失败：{error}"))?;
    Ok(ZipOutcome {
        path: zip_path.to_path_buf(),
        bytes,
        entries,
    })
}

fn zip_name(project: &Path, path: &Path) -> String {
    path.strip_prefix(project)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

/// ZIP stores DOS local time without a timezone; keep the file's real
/// modification time so `unzip` does not land every entry at 1980-01-01.
fn zip_mtime(path: &Path) -> zip::DateTime {
    fs::metadata(path)
        .and_then(|meta| meta.modified())
        .ok()
        .map(|time| {
            let local: chrono::DateTime<Local> = time.into();
            zip::DateTime::from_date_and_time(
                local.year() as u16,
                local.month() as u8,
                local.day() as u8,
                local.hour() as u8,
                local.minute() as u8,
                local.second() as u8,
            )
        })
        .and_then(Result::ok)
        .unwrap_or_else(zip::DateTime::default_for_write)
}

fn kill_process_tree(pid: u32) {
    #[cfg(windows)]
    {
        let mut command = std::process::Command::new("taskkill");
        command
            .args(["/PID", &pid.to_string(), "/T", "/F"])
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        let _ = no_window(&mut command).status();
    }
    #[cfg(not(windows))]
    {
        let _ = std::process::Command::new("kill")
            .args(["-TERM", &pid.to_string()])
            .status();
    }
}

fn no_window(command: &mut std::process::Command) -> &mut std::process::Command {
    #[cfg(windows)]
    {
        command.creation_flags(CREATE_NO_WINDOW);
    }
    command
}

fn open_in_explorer(path: &Path) -> Result<(), String> {
    #[cfg(windows)]
    {
        std::process::Command::new("explorer.exe")
            .arg(format!("/select,{}", path.display()))
            .spawn()
            .map(|_| ())
            .map_err(|error| format!("打开资源管理器失败：{error}"))
    }
    #[cfg(not(windows))]
    {
        let target = if path.is_dir() {
            path.to_path_buf()
        } else {
            path.parent().unwrap_or(path).to_path_buf()
        };
        std::process::Command::new("open")
            .arg(target)
            .spawn()
            .map(|_| ())
            .map_err(|error| format!("打开目录失败：{error}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "yebian-pack-{tag}-{}-{}",
            std::process::id(),
            now_ms()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn fixture_project(root: &Path) -> PackProject {
        let project_root = root.join("admin");
        fs::create_dir_all(project_root.join("dist/production-193")).unwrap();
        fs::create_dir_all(project_root.join("dist/production")).unwrap();
        fs::create_dir_all(project_root.join("dist/test")).unwrap();
        fs::write(project_root.join("dist/production-193/index.html"), "new").unwrap();
        fs::write(project_root.join("dist/production/index.html"), "old").unwrap();
        fs::write(project_root.join("dist/test/index.html"), "test").unwrap();
        PackProject {
            id: "admin".into(),
            name: "管理端".into(),
            subtitle: "test".into(),
            path: project_root,
            node_version: "16.20.2".into(),
            layout: PackLayout::EnvFolders,
            presets: vec![preset(
                "prod-193",
                "193 生产",
                "build:prod-193",
                None,
                Some("production-193"),
                "production",
                "",
            )],
        }
    }

    #[test]
    fn env_finalize_renames_and_keeps_only_the_target() {
        let root = temp_dir("finalize");
        let project = fixture_project(&root);
        let runner = PackRunner::for_test(root.join("state"), vec![project.clone()]);
        let preset = &project.presets[0];
        let outcome = runner
            .finalize(&project, preset, Some("production"), true, "20260101-000000")
            .unwrap();
        assert_eq!(outcome.dist_dir, project.path.join("dist/production"));
        assert_eq!(
            fs::read_to_string(project.path.join("dist/production/index.html")).unwrap(),
            "new"
        );
        let mut names = list_entries(&project.path.join("dist"));
        names.sort();
        assert_eq!(names, vec!["production"]);
        assert_eq!(
            outcome.renamed,
            Some(("production-193".into(), "production".into()))
        );
        assert_eq!(
            fs::read_to_string(
                root.join("state/backups/admin/20260101-000000-production/index.html")
            )
            .unwrap(),
            "old"
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn env_finalize_can_keep_other_environments() {
        let root = temp_dir("keep");
        let project = fixture_project(&root);
        let runner = PackRunner::for_test(root.join("state"), vec![project.clone()]);
        let preset = &project.presets[0];
        runner
            .finalize(
                &project,
                preset,
                Some("production-193"),
                false,
                "20260101-000000",
            )
            .unwrap();
        let mut names = list_entries(&project.path.join("dist"));
        names.sort();
        assert_eq!(names, vec!["production", "production-193", "test"]);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn zip_includes_the_dist_wrapper() {
        let root = temp_dir("zip");
        let project = fixture_project(&root);
        let zip_path = project.path.join("dist.zip");
        let outcome = zip_dist(
            &project.path,
            &project.path.join("dist/production-193"),
            &zip_path,
        )
        .unwrap();
        assert!(outcome.entries >= 2);
        let file = fs::File::open(&zip_path).unwrap();
        let mut archive = zip::ZipArchive::new(file).unwrap();
        let mut names = (0..archive.len())
            .map(|index| archive.by_index(index).unwrap().name().to_string())
            .collect::<Vec<_>>();
        names.sort();
        assert!(names.iter().any(|name| name == "dist/production-193/index.html"));
        assert!(names.iter().any(|name| name == "dist/production-193/"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn safe_dir_name_rejects_traversal() {
        assert!(safe_dir_name("production"));
        assert!(safe_dir_name("test-193"));
        assert!(!safe_dir_name(".."));
        assert!(!safe_dir_name("../escape"));
        assert!(!safe_dir_name("a/b"));
        assert!(!safe_dir_name(""));
    }

    #[test]
    fn default_projects_pin_the_real_node_versions() {
        let projects = default_projects();
        let admin = projects.iter().find(|project| project.id == "admin").unwrap();
        assert_eq!(admin.node_version, "16.20.2");
        let test_193 = admin
            .presets
            .iter()
            .find(|preset| preset.id == "test-193")
            .unwrap();
        assert_eq!(
            test_193.clean_script.as_deref(),
            Some("build:test-193:clean")
        );
        let computing = projects
            .iter()
            .find(|project| project.id == "computing")
            .unwrap();
        assert_eq!(computing.node_version, "22.12.0");
        let portal = projects.iter().find(|project| project.id == "portal").unwrap();
        assert_eq!(portal.name, "门户端");
        assert_eq!(portal.subtitle, "data-portal · Vite");
        assert_eq!(portal.path, PathBuf::from(PORTAL_PATH));
        assert_eq!(portal.node_version, "22.12.0");
        assert_eq!(portal.layout, PackLayout::Flat);
        assert_eq!(portal.presets.len(), 2);
        let portal_test = portal
            .presets
            .iter()
            .find(|preset| preset.id == "test-193")
            .unwrap();
        assert_eq!(portal_test.script, "build:test");
        assert_eq!(portal_test.zip_env, "dist");
        let portal_prod = portal
            .presets
            .iter()
            .find(|preset| preset.id == "prod-193")
            .unwrap();
        assert_eq!(portal_prod.script, "build:prod-193");
        assert_eq!(portal_prod.zip_env, "dist");
        assert!(portal_prod.output_env.is_none());
    }

    #[test]
    fn project_identity_covers_the_fixed_projects_only() {
        let (name, path) = project_identity("portal").unwrap();
        assert_eq!(name, "门户端");
        assert_eq!(path, PathBuf::from(PORTAL_PATH));
        assert!(project_identity("other").unwrap_err().contains("未知打包项目"));
    }

    #[test]
    fn preclean_removes_the_target_env_and_keeps_the_cache() {
        let root = temp_dir("preclean");
        let project = fixture_project(&root);
        fs::create_dir_all(project.path.join("node_modules/.cache/hard-source")).unwrap();
        fs::write(project.path.join("node_modules/.cache/hard-source/state"), "cache").unwrap();
        let runner = PackRunner::for_test(root.join("state"), vec![project.clone()]);
        let removed = runner.preclean(&project, &project.presets[0]).unwrap();
        assert_eq!(removed, vec!["dist/production-193"]);
        assert!(project.path.join("node_modules/.cache/hard-source/state").is_file());
        assert!(!project.path.join("dist/production-193").exists());
        assert!(project.path.join("dist/production").is_dir());
        assert!(project.path.join("dist/test").is_dir());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn flat_preclean_only_removes_the_sdk_for_193_presets() {
        let root = temp_dir("flat-preclean");
        let project_root = root.join("computing");
        let make_products = || {
            for name in ["dist", "dist-embed", "dist-workOrder", "dist-portal-auth-sdk"] {
                fs::create_dir_all(project_root.join(name)).unwrap();
                fs::write(project_root.join(name).join("index.js"), name).unwrap();
            }
        };
        make_products();
        let project = PackProject {
            id: "computing".into(),
            name: "算力端".into(),
            subtitle: "test".into(),
            path: project_root.clone(),
            node_version: "22.12.0".into(),
            layout: PackLayout::Flat,
            presets: vec![
                preset("test", "测试", "build:test", None, None, "dist", ""),
                preset(
                    "test-193",
                    "193 测试",
                    "build:test-193",
                    None,
                    None,
                    "dist",
                    "",
                ),
            ],
        };
        let runner = PackRunner::for_test(root.join("state"), vec![project.clone()]);
        let removed = runner.preclean(&project, &project.presets[0]).unwrap();
        assert_eq!(removed, vec!["dist", "dist-embed", "dist-workOrder"]);
        assert!(project_root.join("dist-portal-auth-sdk").is_dir());

        make_products();
        let removed = runner.preclean(&project, &project.presets[1]).unwrap();
        assert_eq!(
            removed,
            vec![
                "dist",
                "dist-embed",
                "dist-workOrder",
                "dist-portal-auth-sdk"
            ]
        );
        assert!(!project_root.join("dist-portal-auth-sdk").exists());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn sdk_zip_and_manifest_must_come_from_the_same_build() {
        let root = temp_dir("sdk-manifest");
        let project_root = root.join("computing");
        let dist_dir = project_root.join("dist");
        let sdk_dir = project_root.join(PORTAL_AUTH_SDK_DIR);
        fs::create_dir_all(&dist_dir).unwrap();
        fs::create_dir_all(sdk_dir.join("assets")).unwrap();
        fs::write(dist_dir.join("index.html"), "main").unwrap();
        for name in PORTAL_AUTH_SDK_FILES {
            fs::write(sdk_dir.join(name), name).unwrap();
        }
        fs::write(sdk_dir.join("assets/left-panel.webp"), "asset").unwrap();
        let main_zip = zip_dist(&project_root, &dist_dir, &project_root.join("dist.zip")).unwrap();
        let sdk_zip = zip_dist(
            &project_root,
            &sdk_dir,
            &project_root.join(PORTAL_AUTH_SDK_ZIP),
        )
        .unwrap();
        let state_root = root.join("state");
        write_artifact_manifest(
            &state_root,
            &ArtifactManifest {
                project_id: "computing".into(),
                preset_id: "test-193".into(),
                branch: "test".into(),
                commit: "abc123".into(),
                built_at_ms: 1,
                main: artifact_marker(&main_zip.path).unwrap(),
                sdk: Some(artifact_marker(&sdk_zip.path).unwrap()),
            },
        )
        .unwrap();

        assert_eq!(
            portal_auth_sdk_state(&state_root, "computing", &project_root),
            PortalAuthSdkState::Ready
        );
        assert!(portal_auth_sdk_for_deploy(&state_root, "computing", &project_root)
            .unwrap()
            .is_some());

        let mut bytes = fs::read(&main_zip.path).unwrap();
        bytes.push(0);
        fs::write(&main_zip.path, bytes).unwrap();
        assert_eq!(
            portal_auth_sdk_state(&state_root, "computing", &project_root),
            PortalAuthSdkState::Stale
        );
        assert!(portal_auth_sdk_for_deploy(&state_root, "computing", &project_root)
            .unwrap_err()
            .contains("已过期"));

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn regular_test_build_can_deploy_without_sdk() {
        let root = temp_dir("sdk-regular");
        let project_root = root.join("computing");
        let dist_dir = project_root.join("dist");
        fs::create_dir_all(&dist_dir).unwrap();
        fs::write(dist_dir.join("index.html"), "main").unwrap();
        let main_zip = zip_dist(&project_root, &dist_dir, &project_root.join("dist.zip")).unwrap();
        let state_root = root.join("state");
        write_artifact_manifest(
            &state_root,
            &ArtifactManifest {
                project_id: "computing".into(),
                preset_id: "test".into(),
                branch: "test".into(),
                commit: "abc123".into(),
                built_at_ms: 1,
                main: artifact_marker(&main_zip.path).unwrap(),
                sdk: None,
            },
        )
        .unwrap();

        assert!(!portal_auth_sdk_required(
            &state_root,
            "computing",
            &project_root
        ));
        assert!(portal_auth_sdk_for_deploy(&state_root, "computing", &project_root)
            .unwrap()
            .is_none());

        // An old SDK zip left in the project root must not be published with a
        // non-193 build.
        fs::write(project_root.join(PORTAL_AUTH_SDK_ZIP), "old sdk").unwrap();
        assert!(!portal_auth_sdk_required(
            &state_root,
            "computing",
            &project_root
        ));
        assert!(portal_auth_sdk_for_deploy(&state_root, "computing", &project_root)
            .unwrap()
            .is_none());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn sdk_build_still_requires_the_paired_sdk_zip() {
        let root = temp_dir("sdk-required");
        let project_root = root.join("computing");
        let dist_dir = project_root.join("dist");
        let sdk_dir = project_root.join(PORTAL_AUTH_SDK_DIR);
        fs::create_dir_all(&dist_dir).unwrap();
        fs::create_dir_all(&sdk_dir).unwrap();
        fs::write(dist_dir.join("index.html"), "main").unwrap();
        for name in PORTAL_AUTH_SDK_FILES {
            fs::write(sdk_dir.join(name), name).unwrap();
        }
        let main_zip = zip_dist(&project_root, &dist_dir, &project_root.join("dist.zip")).unwrap();
        let sdk_zip = zip_dist(
            &project_root,
            &sdk_dir,
            &project_root.join(PORTAL_AUTH_SDK_ZIP),
        )
        .unwrap();
        let state_root = root.join("state");
        write_artifact_manifest(
            &state_root,
            &ArtifactManifest {
                project_id: "computing".into(),
                preset_id: "test-193".into(),
                branch: "test".into(),
                commit: "abc123".into(),
                built_at_ms: 1,
                main: artifact_marker(&main_zip.path).unwrap(),
                sdk: Some(artifact_marker(&sdk_zip.path).unwrap()),
            },
        )
        .unwrap();
        assert!(portal_auth_sdk_required(
            &state_root,
            "computing",
            &project_root
        ));
        assert!(portal_auth_sdk_for_deploy(&state_root, "computing", &project_root)
            .unwrap()
            .is_some());

        fs::remove_file(project_root.join(PORTAL_AUTH_SDK_ZIP)).unwrap();
        assert!(portal_auth_sdk_required(
            &state_root,
            "computing",
            &project_root
        ));
        let error = portal_auth_sdk_for_deploy(&state_root, "computing", &project_root)
            .unwrap_err();
        assert!(error.contains("SDK"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn sdk_pairing_falls_back_to_zip_build_times_without_manifest() {
        use std::io::Write as _;

        fn write_zip_at(path: &Path, entries: &[(&str, &str)], at: chrono::DateTime<Local>) {
            let file = fs::File::create(path).unwrap();
            let mut writer = zip::ZipWriter::new(file);
            let modified = zip::DateTime::from_date_and_time(
                at.year() as u16,
                at.month() as u8,
                at.day() as u8,
                at.hour() as u8,
                at.minute() as u8,
                at.second() as u8,
            )
            .unwrap();
            let options = zip::write::SimpleFileOptions::default()
                .last_modified_time(modified);
            for (name, content) in entries {
                writer.start_file(*name, options).unwrap();
                writer.write_all(content.as_bytes()).unwrap();
            }
            writer.finish().unwrap();
        }

        let root = temp_dir("sdk-external");
        let project_root = root.join("computing");
        fs::create_dir_all(&project_root).unwrap();
        let state_root = root.join("state");
        let sdk_time = Local.with_ymd_and_hms(2026, 12, 14, 18, 36, 35).single().unwrap();
        let built_at = sdk_time
            .to_utc()
            .to_rfc3339_opts(chrono::SecondsFormat::Millis, true);
        let version = format!("{{\"builtAt\":\"{built_at}\"}}");
        write_zip_at(
            &project_root.join(PORTAL_AUTH_SDK_ZIP),
            &[
                ("dist-portal-auth-sdk/portal-auth-sdk.js", "js"),
                ("dist-portal-auth-sdk/portal-auth-sdk.css", "css"),
                ("dist-portal-auth-sdk/version.json", version.as_str()),
            ],
            sdk_time,
        );
        let main_time = sdk_time + chrono::Duration::seconds(47);
        let main_zip = project_root.join("dist.zip");
        write_zip_at(&main_zip, &[("dist/index.html", "main")], main_time);
        assert_eq!(
            portal_auth_sdk_state(&state_root, "computing", &project_root),
            PortalAuthSdkState::Ready
        );
        assert!(portal_auth_sdk_for_deploy(&state_root, "computing", &project_root)
            .unwrap()
            .is_some());
        write_artifact_manifest(
            &state_root,
            &ArtifactManifest {
                project_id: "computing".into(),
                preset_id: "test-193".into(),
                branch: "test".into(),
                commit: "abc123".into(),
                built_at_ms: 1,
                main: ArtifactMarker {
                    bytes: 1,
                    modified_ms: 1,
                },
                sdk: Some(ArtifactMarker {
                    bytes: 1,
                    modified_ms: 1,
                }),
            },
        )
        .unwrap();
        assert_eq!(
            portal_auth_sdk_state(&state_root, "computing", &project_root),
            PortalAuthSdkState::Ready
        );

        write_zip_at(
            &main_zip,
            &[("dist/index.html", "rebuilt main")],
            main_time + chrono::Duration::hours(2),
        );
        assert_eq!(
            portal_auth_sdk_state(&state_root, "computing", &project_root),
            PortalAuthSdkState::Stale
        );
        assert!(portal_auth_sdk_for_deploy(&state_root, "computing", &project_root)
            .unwrap_err()
            .contains("已过期"));

        fs::remove_file(&project_root.join(PORTAL_AUTH_SDK_ZIP)).unwrap();
        assert_eq!(
            portal_auth_sdk_state(&state_root, "computing", &project_root),
            PortalAuthSdkState::Missing
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn sdk_dir_requires_the_versioned_entry_files() {
        let root = temp_dir("sdk-files");
        let sdk_dir = root.join(PORTAL_AUTH_SDK_DIR);
        fs::create_dir_all(&sdk_dir).unwrap();
        for name in PORTAL_AUTH_SDK_FILES {
            fs::write(sdk_dir.join(name), name).unwrap();
        }
        assert!(validate_portal_auth_sdk_dir(&sdk_dir).is_ok());
        fs::remove_file(sdk_dir.join("version.json")).unwrap();
        let error = validate_portal_auth_sdk_dir(&sdk_dir).unwrap_err();
        assert!(error.contains("version.json"));
        assert_eq!(
            portal_auth_sdk_state(&root, "admin", &root),
            PortalAuthSdkState::NotApplicable
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[tokio::test]
    async fn project_locks_serialize_same_project_but_not_different_projects() {
        let root = temp_dir("project-locks");
        let runner = PackRunner::for_test(root.join("state"), Vec::new());
        let admin_lock = runner.project_lock("admin");
        let admin_again = runner.project_lock("admin");
        let portal_lock = runner.project_lock("portal");
        assert!(Arc::ptr_eq(&admin_lock, &admin_again));
        assert!(!Arc::ptr_eq(&admin_lock, &portal_lock));

        let held = admin_lock.lock().await;
        assert!(admin_again.try_lock().is_err());
        assert!(portal_lock.try_lock().is_ok());
        drop(held);
        assert!(admin_again.try_lock().is_ok());
        let _ = fs::remove_dir_all(&root);
    }
}
