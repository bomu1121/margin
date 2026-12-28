//! Narrow local-project launcher for the VibeFather workbench plugin.
//!
//! The plugin keeps tutorial text in the note vault. This host module owns only
//! the device-local project registry and a constrained launcher: every recipe
//! must be detected from the selected folder, and the panel can never submit
//! an arbitrary shell string or working directory command.

use std::collections::{HashMap, VecDeque};
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncRead, BufReader};
use tokio::process::Command;
use tokio_util::sync::CancellationToken;
use uuid::Uuid;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const MAX_PROJECTS: usize = 100;
const MAX_IMPORTS: usize = 360;
const MAX_IMPORT_HTML_CHARS: usize = 400_000;
const MAX_LOG_LINES: usize = 250;
const MAX_LINE_CHARS: usize = 1200;
const ALLOWED_RUNNERS: &[&str] = &["npm", "pnpm", "yarn", "bun"];

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ProjectRecipe {
    pub kind: String,
    #[serde(default)]
    pub runner: String,
    #[serde(default)]
    pub script: String,
    #[serde(default)]
    pub entry: String,
}

impl ProjectRecipe {
    fn normalized(&self) -> Self {
        Self {
            kind: self.kind.trim().to_ascii_lowercase(),
            runner: self.runner.trim().to_ascii_lowercase(),
            script: self.script.trim().to_string(),
            entry: self.entry.trim().replace('\\', "/"),
        }
    }

    fn label(&self) -> String {
        match self.kind.as_str() {
            "package-script" => format!("{} run {}", self.runner, self.script),
            "static" => format!("静态入口 {}", self.entry),
            "node" => format!("node {}", self.entry),
            "python" => format!("python {}", self.entry),
            _ => "未知启动方式".to_string(),
        }
    }
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct DetectedRecipe {
    id: String,
    #[serde(flatten)]
    recipe: ProjectRecipe,
    label: String,
    detail: String,
    recommended: bool,
    needs_install: bool,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FolderInspection {
    folder: String,
    name: String,
    recipes: Vec<DetectedRecipe>,
    recommended_recipe_id: String,
    package_manager: String,
    warnings: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VibeProject {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    /// Longer project introduction shown directly on the project page.
    #[serde(default)]
    pub intro: String,
    #[serde(default)]
    pub note_id: String,
    #[serde(default)]
    pub note_title: String,
    #[serde(default)]
    pub source_url: String,
    pub folder: String,
    pub recipe: ProjectRecipe,
    #[serde(default)]
    pub created_at: u64,
    #[serde(default)]
    pub updated_at: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VibeImport {
    pub id: String,
    #[serde(default)]
    pub concept_id: String,
    #[serde(default)]
    pub concept_title: String,
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub source_name: String,
    #[serde(default)]
    pub source_kind: String,
    #[serde(default)]
    pub html: String,
    #[serde(default)]
    pub excerpt: String,
    #[serde(default)]
    pub text_chars: u64,
    #[serde(default)]
    pub created_at: u64,
    #[serde(default)]
    pub updated_at: u64,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct VibeImportSummary {
    id: String,
    concept_id: String,
    concept_title: String,
    category: String,
    title: String,
    source_name: String,
    source_kind: String,
    excerpt: String,
    text_chars: u64,
    created_at: u64,
    updated_at: u64,
}

impl VibeImport {
    fn summary(&self) -> VibeImportSummary {
        VibeImportSummary {
            id: self.id.clone(),
            concept_id: self.concept_id.clone(),
            concept_title: self.concept_title.clone(),
            category: self.category.clone(),
            title: self.title.clone(),
            source_name: self.source_name.clone(),
            source_kind: self.source_kind.clone(),
            excerpt: self.excerpt.clone(),
            text_chars: self.text_chars,
            created_at: self.created_at,
            updated_at: self.updated_at,
        }
    }
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ProjectView {
    #[serde(flatten)]
    project: VibeProject,
    exists: bool,
    needs_install: bool,
    recipe_ready: bool,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct RunView {
    run_id: u64,
    status: String,
    pid: Option<u32>,
    url: Option<String>,
    started_at: u64,
    exit_code: Option<i32>,
    error: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct LogLine {
    seq: u64,
    stream: String,
    text: String,
    at: u64,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct LogsResponse {
    run_id: u64,
    lines: Vec<LogLine>,
    next_seq: u64,
    reset: bool,
}

struct RuntimeState {
    run_id: u64,
    status: String,
    pid: Option<u32>,
    url: Option<String>,
    started_at: u64,
    exit_code: Option<i32>,
    error: String,
    logs: VecDeque<LogLine>,
    next_seq: u64,
    cancel: CancellationToken,
}

impl RuntimeState {
    fn new(run_id: u64, status: &str) -> Self {
        Self {
            run_id,
            status: status.to_string(),
            pid: None,
            url: None,
            started_at: now_ms(),
            exit_code: None,
            error: String::new(),
            logs: VecDeque::new(),
            next_seq: 1,
            cancel: CancellationToken::new(),
        }
    }

    fn view(&self) -> RunView {
        RunView {
            run_id: self.run_id,
            status: self.status.clone(),
            pid: self.pid,
            url: self.url.clone(),
            started_at: self.started_at,
            exit_code: self.exit_code,
            error: self.error.clone(),
        }
    }

    fn push_log(&mut self, stream: &str, text: String) {
        let line = LogLine {
            seq: self.next_seq,
            stream: stream.to_string(),
            text: clean_line(&text),
            at: now_ms(),
        };
        self.next_seq += 1;
        self.logs.push_back(line);
        while self.logs.len() > MAX_LOG_LINES {
            self.logs.pop_front();
        }
    }
}

#[derive(Serialize, Deserialize)]
struct RegistryFile {
    #[serde(default = "default_registry_version")]
    version: u32,
    #[serde(default)]
    projects: Vec<VibeProject>,
}

#[derive(Serialize, Deserialize)]
struct ImportsFile {
    #[serde(default = "default_registry_version")]
    version: u32,
    #[serde(default)]
    imports: Vec<VibeImport>,
}

fn default_registry_version() -> u32 {
    1
}

pub struct VibeFatherLauncher {
    root: PathBuf,
    projects: Mutex<Vec<VibeProject>>,
    imports: Mutex<Vec<VibeImport>>,
    runs: Arc<Mutex<HashMap<String, RuntimeState>>>,
    next_run_id: AtomicU64,
    allow_system_open: bool,
}

impl VibeFatherLauncher {
    pub fn new(root: PathBuf) -> Self {
        let _ = fs::create_dir_all(&root);
        let projects = load_registry(&root);
        let imports = load_imports(&root);
        Self {
            root,
            projects: Mutex::new(projects),
            imports: Mutex::new(imports),
            runs: Arc::new(Mutex::new(HashMap::new())),
            next_run_id: AtomicU64::new(1),
            allow_system_open: true,
        }
    }

    #[cfg(test)]
    fn for_test(root: PathBuf, allow_system_open: bool) -> Self {
        let _ = fs::create_dir_all(&root);
        let projects = load_registry(&root);
        let imports = load_imports(&root);
        Self {
            projects: Mutex::new(projects),
            imports: Mutex::new(imports),
            root,
            runs: Arc::new(Mutex::new(HashMap::new())),
            next_run_id: AtomicU64::new(1),
            allow_system_open,
        }
    }

    pub async fn rpc(&self, method: &str, params: Value) -> Result<Value, String> {
        match method {
            "snapshot" => Ok(json!(self.snapshot())),
            "imports" => Ok(json!(self.import_summaries())),
            "importDetail" => Ok(json!(self.import_detail(&params)?)),
            "inspectFolder" => {
                let folder = require_str(&params, "folder")?;
                Ok(json!(self.inspect_folder(folder)?))
            }
            "logs" => Ok(json!(self.logs(&params)?)),
            "saveProject" => {
                self.save_project(&params)?;
                Ok(json!(self.snapshot()))
            }
            "deleteProject" => {
                self.delete_project(&params)?;
                Ok(json!(self.snapshot()))
            }
            "saveImport" => Ok(json!(self.save_import(&params)?)),
            "deleteImport" => Ok(json!(self.delete_import(&params)?)),
            "start" => Ok(json!({ "state": self.start(&params)? })),
            "stop" => Ok(json!({ "state": self.stop(&params)? })),
            "openPreview" => Ok(json!(self.open_preview(&params)?)),
            "openFolder" => Ok(json!(self.open_folder(&params)?)),
            other => Err(format!("不支持的 vibefather 方法：{other}")),
        }
    }

    fn snapshot(&self) -> Value {
        let projects = self
            .projects
            .lock()
            .map(|guard| guard.clone())
            .unwrap_or_default();
        let runs = self
            .runs
            .lock()
            .map(|guard| {
                guard
                    .iter()
                    .map(|(id, runtime)| (id.clone(), runtime.view()))
                    .collect::<HashMap<_, _>>()
            })
            .unwrap_or_default();
        let views = projects
            .into_iter()
            .map(|project| {
                let inspection = detect_folder(Path::new(&project.folder)).ok();
                let recipe = project.recipe.normalized();
                let recipe_ready = inspection
                    .as_ref()
                    .map(|item| item.recipes.iter().any(|candidate| candidate.recipe == recipe))
                    .unwrap_or(false);
                let needs_install = inspection
                    .as_ref()
                    .map(|item| {
                        item.recipes
                            .iter()
                            .find(|candidate| candidate.recipe == recipe)
                            .map(|candidate| candidate.needs_install)
                            .unwrap_or(false)
                    })
                    .unwrap_or(false);
                ProjectView {
                    exists: Path::new(&project.folder).is_dir(),
                    project,
                    needs_install,
                    recipe_ready,
                }
            })
            .collect::<Vec<_>>();
        json!({ "projects": views, "states": runs })
    }

    fn import_summaries(&self) -> Vec<VibeImportSummary> {
        let imports = self
            .imports
            .lock()
            .map(|guard| guard.clone())
            .unwrap_or_default();
        let mut summaries = imports.iter().map(VibeImport::summary).collect::<Vec<_>>();
        summaries.sort_by(|left, right| {
            right
                .updated_at
                .cmp(&left.updated_at)
                .then_with(|| right.created_at.cmp(&left.created_at))
        });
        summaries
    }

    fn import_detail(&self, params: &Value) -> Result<VibeImport, String> {
        let id = require_str(params, "importId")?;
        let imports = self
            .imports
            .lock()
            .map_err(|_| "导入草稿锁损坏".to_string())?;
        imports
            .iter()
            .find(|item| item.id == id)
            .cloned()
            .ok_or_else(|| "导入草稿不存在".to_string())
    }

    fn save_import(&self, params: &Value) -> Result<Vec<VibeImportSummary>, String> {
        let existing_id = optional_str(params, "id");
        let concept_id = clean_single_line(require_str(params, "conceptId")?, "关联概念", 160)?;
        let concept_title =
            clean_single_line(&optional_str(params, "conceptTitle"), "概念标题", 160)?;
        let category = clean_single_line(&optional_str(params, "category"), "教程分类", 80)?;
        let title = clean_single_line(&optional_str(params, "title"), "草稿标题", 200)?;
        let title = if title.is_empty() {
            "未命名 HTML 草稿".to_string()
        } else {
            title
        };
        let source_name = clean_single_line(&optional_str(params, "sourceName"), "来源名称", 180)?;
        let source_kind = optional_str(params, "sourceKind");
        if !matches!(source_kind.as_str(), "html" | "paste") {
            return Err("导入草稿来源类型无效".into());
        }
        let html = clean_multi_line(
            require_str(params, "html")?.to_string(),
            "HTML 内容",
            MAX_IMPORT_HTML_CHARS,
        )?;
        if html.is_empty() {
            return Err("HTML 内容不能为空".into());
        }
        if contains_blocked_markup(&html) {
            return Err("HTML 草稿包含未清理的脚本、样式或外部资源标签".into());
        }
        let excerpt = clean_single_line(&optional_str(params, "excerpt"), "内容摘要", 240)?;
        let html_chars = html.chars().count() as u64;
        let text_chars = params
            .get("textChars")
            .and_then(Value::as_u64)
            .unwrap_or(html_chars)
            .min(html_chars.max(1));
        let now = now_ms();

        let mut imports = self
            .imports
            .lock()
            .map_err(|_| "导入草稿锁损坏".to_string())?;
        let (id, created_at) = if existing_id.is_empty() {
            if imports.len() >= MAX_IMPORTS {
                return Err(format!("导入草稿数量不能超过 {MAX_IMPORTS} 条"));
            }
            (Uuid::new_v4().to_string(), now)
        } else {
            let current = imports
                .iter()
                .find(|item| item.id == existing_id)
                .ok_or_else(|| "导入草稿不存在，无法更新".to_string())?;
            (current.id.clone(), current.created_at)
        };
        let import = VibeImport {
            id: id.clone(),
            concept_id,
            concept_title,
            category,
            title,
            source_name,
            source_kind,
            html,
            excerpt,
            text_chars,
            created_at,
            updated_at: now,
        };
        if let Some(existing) = imports.iter_mut().find(|item| item.id == id) {
            *existing = import;
        } else {
            imports.push(import);
        }
        save_imports(&self.root, &imports)?;
        let mut summaries = imports.iter().map(VibeImport::summary).collect::<Vec<_>>();
        summaries.sort_by(|left, right| {
            right
                .updated_at
                .cmp(&left.updated_at)
                .then_with(|| right.created_at.cmp(&left.created_at))
        });
        Ok(summaries)
    }

    fn delete_import(&self, params: &Value) -> Result<Vec<VibeImportSummary>, String> {
        let id = require_str(params, "importId")?;
        let mut imports = self
            .imports
            .lock()
            .map_err(|_| "导入草稿锁损坏".to_string())?;
        let before = imports.len();
        imports.retain(|item| item.id != id);
        if imports.len() == before {
            return Err("导入草稿不存在".into());
        }
        save_imports(&self.root, &imports)?;
        let mut summaries = imports.iter().map(VibeImport::summary).collect::<Vec<_>>();
        summaries.sort_by(|left, right| {
            right
                .updated_at
                .cmp(&left.updated_at)
                .then_with(|| right.created_at.cmp(&left.created_at))
        });
        Ok(summaries)
    }

    fn inspect_folder(&self, folder: &str) -> Result<FolderInspection, String> {
        let path = PathBuf::from(folder.trim());
        validate_project_folder(&path)?;
        detect_folder(&path)
    }

    fn logs(&self, params: &Value) -> Result<LogsResponse, String> {
        let id = require_str(params, "projectId")?;
        let after = params.get("after").and_then(Value::as_u64).unwrap_or(0);
        let runs = self.runs.lock().map_err(|_| "运行状态锁损坏".to_string())?;
        let Some(runtime) = runs.get(id) else {
            return Ok(LogsResponse {
                run_id: 0,
                lines: Vec::new(),
                next_seq: 0,
                reset: false,
            });
        };
        let latest = runtime.next_seq.saturating_sub(1);
        let reset = after > latest;
        let lines = runtime
            .logs
            .iter()
            .filter(|line| reset || line.seq > after)
            .cloned()
            .collect();
        Ok(LogsResponse {
            run_id: runtime.run_id,
            lines,
            next_seq: latest,
            reset,
        })
    }

    fn save_project(&self, params: &Value) -> Result<(), String> {
        let existing_id = optional_str(params, "id");
        let name = clean_single_line(require_str(params, "name")?, "项目名称", 80)?;
        let description = clean_multi_line(optional_str(params, "description"), "项目简介", 400)?;
        let intro = clean_multi_line(optional_str(params, "intro"), "项目介绍", 4000)?;
        let note_id = clean_single_line(&optional_str(params, "noteId"), "关联笔记", 160)?;
        let note_title = clean_single_line(&optional_str(params, "noteTitle"), "笔记标题", 160)?;
        let source_url = validate_source_url(&optional_str(params, "sourceUrl"))?;
        let folder = normalize_folder(require_str(params, "folder")?)?;
        let folder_path = PathBuf::from(&folder);
        validate_project_folder(&folder_path)?;
        let recipe_value = params
            .get("recipe")
            .cloned()
            .ok_or_else(|| "缺少启动方式".to_string())?;
        let requested: ProjectRecipe = serde_json::from_value(recipe_value)
            .map_err(|error| format!("启动方式格式无效：{error}"))?;
        let requested = requested.normalized();
        let inspection = detect_folder(&folder_path)?;
        let matched = inspection
            .recipes
            .iter()
            .find(|candidate| candidate.recipe == requested)
            .ok_or_else(|| "启动方式不属于当前项目目录，请重新选择目录并检测".to_string())?;
        let recipe = matched.recipe.clone();
        let now = now_ms();

        let mut projects = self.projects.lock().map_err(|_| "项目清单锁损坏".to_string())?;
        let (id, created_at) = if existing_id.is_empty() {
            if projects.len() >= MAX_PROJECTS {
                return Err(format!("项目数量不能超过 {MAX_PROJECTS} 个"));
            }
            (Uuid::new_v4().to_string(), now)
        } else {
            let current = projects
                .iter()
                .find(|project| project.id == existing_id)
                .ok_or_else(|| "项目不存在，无法更新".to_string())?;
            (current.id.clone(), current.created_at)
        };
        if projects
            .iter()
            .any(|project| project.id != id && same_folder(&project.folder, &folder))
        {
            return Err("这个目录已经被另一个项目条目使用".into());
        }
        let project = VibeProject {
            id: id.clone(),
            name,
            description,
            intro,
            note_id,
            note_title,
            source_url,
            folder,
            recipe,
            created_at,
            updated_at: now,
        };
        if let Some(existing) = projects.iter_mut().find(|item| item.id == id) {
            *existing = project;
        } else {
            projects.push(project);
        }
        save_registry(&self.root, &projects)
    }

    fn delete_project(&self, params: &Value) -> Result<(), String> {
        let id = require_str(params, "projectId")?;
        let mut projects = self.projects.lock().map_err(|_| "项目清单锁损坏".to_string())?;
        let before = projects.len();
        projects.retain(|project| project.id != id);
        if projects.len() == before {
            return Err("项目不存在".into());
        }
        self.stop_internal(id);
        save_registry(&self.root, &projects)?;
        if let Ok(mut runs) = self.runs.lock() {
            runs.remove(id);
        }
        Ok(())
    }

    fn start(&self, params: &Value) -> Result<RunView, String> {
        let id = require_str(params, "projectId")?.to_string();
        let project = self
            .projects
            .lock()
            .map_err(|_| "项目清单锁损坏".to_string())?
            .iter()
            .find(|project| project.id == id)
            .cloned()
            .ok_or_else(|| "项目不存在".to_string())?;
        let folder = PathBuf::from(&project.folder);
        validate_project_folder(&folder)?;
        let recipe = project.recipe.normalized();
        let inspection = detect_folder(&folder)?;
        let matched = inspection
            .recipes
            .iter()
            .find(|candidate| candidate.recipe == recipe)
            .cloned()
            .ok_or_else(|| "项目目录里已经找不到原来的启动方式，请编辑项目后重新检测目录".to_string())?;

        {
            let runs = self.runs.lock().map_err(|_| "运行状态锁损坏".to_string())?;
            if let Some(runtime) = runs.get(&id) {
                if matches!(runtime.status.as_str(), "installing" | "starting" | "running") {
                    return Ok(runtime.view());
                }
            }
        }

        let run_id = self.next_run_id.fetch_add(1, Ordering::Relaxed);
        if recipe.kind == "static" {
            let entry_path = safe_entry_path(&folder, &recipe.entry)?;
            if self.allow_system_open {
                open_target(&entry_path.display().to_string())?;
            }
            let mut runtime = RuntimeState::new(run_id, "running");
            runtime.push_log("system", format!("已打开静态入口：{}", recipe.entry));
            let view = runtime.view();
            let mut runs = self.runs.lock().map_err(|_| "运行状态锁损坏".to_string())?;
            runs.insert(id, runtime);
            return Ok(view);
        }

        let initial_status = if recipe.kind == "package-script" && matched.needs_install {
            "installing"
        } else {
            "starting"
        };
        let mut runtime = RuntimeState::new(run_id, initial_status);
        runtime.push_log("system", format!("准备启动：{}", recipe.label()));
        let cancel = runtime.cancel.clone();
        let view = runtime.view();
        {
            let mut runs = self.runs.lock().map_err(|_| "运行状态锁损坏".to_string())?;
            runs.insert(id.clone(), runtime);
        }

        let runs = self.runs.clone();
        tokio::spawn(async move {
            run_project_task(runs, id, project, recipe, matched.needs_install, run_id, cancel).await;
        });
        Ok(view)
    }

    fn stop(&self, params: &Value) -> Result<RunView, String> {
        let id = require_str(params, "projectId")?;
        Ok(self.stop_internal(id))
    }

    fn stop_internal(&self, id: &str) -> RunView {
        let Ok(mut runs) = self.runs.lock() else {
            return RunView {
                run_id: 0,
                status: "stopped".into(),
                pid: None,
                url: None,
                started_at: 0,
                exit_code: None,
                error: String::new(),
            };
        };
        let Some(runtime) = runs.get_mut(id) else {
            return RunView {
                run_id: 0,
                status: "stopped".into(),
                pid: None,
                url: None,
                started_at: 0,
                exit_code: None,
                error: String::new(),
            };
        };
        runtime.cancel.cancel();
        if let Some(pid) = runtime.pid.take() {
            kill_process_tree(pid);
        }
        if matches!(runtime.status.as_str(), "installing" | "starting" | "running") {
            runtime.status = "stopped".into();
            runtime.error.clear();
            runtime.push_log("system", "已停止项目".into());
        }
        runtime.view()
    }

    fn open_preview(&self, params: &Value) -> Result<Value, String> {
        let id = require_str(params, "projectId")?;
        let project = self
            .projects
            .lock()
            .map_err(|_| "项目清单锁损坏".to_string())?
            .iter()
            .find(|project| project.id == id)
            .cloned()
            .ok_or_else(|| "项目不存在".to_string())?;
        let runs = self.runs.lock().map_err(|_| "运行状态锁损坏".to_string())?;
        let runtime = runs
            .get(id)
            .ok_or_else(|| "项目还没有启动".to_string())?;
        if runtime.status != "running" {
            return Err("项目当前不在运行状态".into());
        }
        if project.recipe.kind == "static" {
            let path = safe_entry_path(Path::new(&project.folder), &project.recipe.entry)?;
            if self.allow_system_open {
                open_target(&path.display().to_string())?;
            }
            return Ok(json!({ "entry": path.display().to_string() }));
        }
        let url = runtime
            .url
            .clone()
            .ok_or_else(|| "还没有从日志里检测到本地预览地址".to_string())?;
        if !is_loopback_url(&url) {
            return Err("只允许打开本机 localhost / 127.0.0.1 预览地址".into());
        }
        if self.allow_system_open {
            open_target(&url)?;
        }
        Ok(json!({ "url": url }))
    }

    fn open_folder(&self, params: &Value) -> Result<Value, String> {
        let id = require_str(params, "projectId")?;
        let folder = self
            .projects
            .lock()
            .map_err(|_| "项目清单锁损坏".to_string())?
            .iter()
            .find(|project| project.id == id)
            .map(|project| project.folder.clone())
            .ok_or_else(|| "项目不存在".to_string())?;
        let path = Path::new(&folder);
        if !path.is_dir() {
            return Err(format!("项目目录不存在：{folder}"));
        }
        if self.allow_system_open {
            open_directory(path)?;
        }
        Ok(json!({ "opened": folder }))
    }
}

async fn run_project_task(
    runs: Arc<Mutex<HashMap<String, RuntimeState>>>,
    project_id: String,
    project: VibeProject,
    recipe: ProjectRecipe,
    needs_install: bool,
    run_id: u64,
    cancel: CancellationToken,
) {
    let folder = PathBuf::from(&project.folder);
    if recipe.kind == "package-script" && needs_install {
        append_log(
            &runs,
            &project_id,
            run_id,
            "system",
            format!("未找到 node_modules，先执行 {} install", recipe.runner),
        );
        let install = match build_install_command(&recipe.runner, &folder) {
            Ok(command) => command,
            Err(error) => {
                fail_run(&runs, &project_id, run_id, error.clone());
                append_log(&runs, &project_id, run_id, "stderr", error);
                return;
            }
        };
        match run_command(
            &runs,
            &project_id,
            run_id,
            install,
            false,
            false,
            &cancel,
        )
        .await
        {
            RunOutcome::Cancelled => {
                finish_stopped(&runs, &project_id, run_id);
                return;
            }
            RunOutcome::SpawnFailed(error) => {
                fail_run(&runs, &project_id, run_id, format!("依赖安装启动失败：{error}"));
                return;
            }
            RunOutcome::Exited(code) => {
                if code != Some(0) {
                    let message = format!(
                        "依赖安装失败（exit {}）",
                        code.map(|value| value.to_string()).unwrap_or_else(|| "?".into())
                    );
                    append_log(&runs, &project_id, run_id, "stderr", message.clone());
                    fail_run(&runs, &project_id, run_id, message);
                    return;
                }
                append_log(&runs, &project_id, run_id, "system", "依赖安装完成，开始启动项目");
                update_runtime(&runs, &project_id, run_id, |runtime| {
                    runtime.status = "starting".into();
                });
            }
        }
    }

    let launch = match build_launch_command(&recipe, &folder) {
        Ok(command) => command,
        Err(error) => {
            fail_run(&runs, &project_id, run_id, error.clone());
            append_log(&runs, &project_id, run_id, "stderr", error);
            return;
        }
    };
    update_runtime(&runs, &project_id, run_id, |runtime| {
        runtime.status = "starting".into();
    });
    append_log(
        &runs,
        &project_id,
        run_id,
        "system",
        format!("> {}", recipe.label()),
    );
    let outcome = run_command(
        &runs,
        &project_id,
        run_id,
        launch,
        true,
        true,
        &cancel,
    )
    .await;
    match outcome {
        RunOutcome::Cancelled => finish_stopped(&runs, &project_id, run_id),
        RunOutcome::SpawnFailed(error) => {
            let message = format!("启动失败：{error}");
            append_log(&runs, &project_id, run_id, "stderr", message.clone());
            fail_run(&runs, &project_id, run_id, message);
        }
        RunOutcome::Exited(code) => {
            if code == Some(0) {
                append_log(&runs, &project_id, run_id, "system", "进程已退出");
                finish_stopped_with_code(&runs, &project_id, run_id, code);
            } else {
                let message = format!(
                    "进程退出（exit {}）",
                    code.map(|value| value.to_string()).unwrap_or_else(|| "?".into())
                );
                append_log(&runs, &project_id, run_id, "stderr", message.clone());
                update_runtime(&runs, &project_id, run_id, |runtime| {
                    runtime.status = "failed".into();
                    runtime.exit_code = code;
                    runtime.error = message;
                    runtime.pid = None;
                });
            }
        }
    }
}

enum RunOutcome {
    Cancelled,
    SpawnFailed(String),
    Exited(Option<i32>),
}

async fn run_command(
    runs: &Arc<Mutex<HashMap<String, RuntimeState>>>,
    project_id: &str,
    run_id: u64,
    mut command: Command,
    mark_running: bool,
    detect_url: bool,
    cancel: &CancellationToken,
) -> RunOutcome {
    command
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .stdin(Stdio::null());
    let mut child = match command.spawn() {
        Ok(child) => child,
        Err(error) => return RunOutcome::SpawnFailed(error.to_string()),
    };
    let pid = child.id();
    update_runtime(runs, project_id, run_id, |runtime| {
        runtime.pid = pid;
        if mark_running {
            runtime.status = "running".into();
        }
    });
    let stdout = child.stdout.take();
    let stderr = child.stderr.take();
    let stdout_task = stdout.map(|stream| {
        tokio::spawn(read_stream(
            stream,
            "stdout",
            runs.clone(),
            project_id.to_string(),
            run_id,
            detect_url,
        ))
    });
    let stderr_task = stderr.map(|stream| {
        tokio::spawn(read_stream(
            stream,
            "stderr",
            runs.clone(),
            project_id.to_string(),
            run_id,
            detect_url,
        ))
    });

    let result = tokio::select! {
        status = child.wait() => Some(status),
        _ = cancel.cancelled() => {
            if let Some(pid) = pid {
                kill_process_tree(pid);
            }
            let _ = child.start_kill();
            let _ = child.wait().await;
            None
        }
    };
    if let Some(task) = stdout_task {
        let _ = task.await;
    }
    if let Some(task) = stderr_task {
        let _ = task.await;
    }
    update_runtime(runs, project_id, run_id, |runtime| {
        runtime.pid = None;
    });
    match result {
        None => RunOutcome::Cancelled,
        Some(Ok(status)) => RunOutcome::Exited(status.code()),
        Some(Err(error)) => RunOutcome::SpawnFailed(error.to_string()),
    }
}

async fn read_stream<R>(
    stream: R,
    label: &'static str,
    runs: Arc<Mutex<HashMap<String, RuntimeState>>>,
    project_id: String,
    run_id: u64,
    detect_url: bool,
) where
    R: AsyncRead + Unpin,
{
    let mut reader = BufReader::new(stream);
    let mut line = String::new();
    loop {
        line.clear();
        match reader.read_line(&mut line).await {
            Ok(0) | Err(_) => break,
            Ok(_) => {
                let text = line.trim_end_matches(['\r', '\n']).to_string();
                if text.is_empty() {
                    continue;
                }
                let cleaned = clean_line(&text);
                if detect_url {
                    if let Some(url) = extract_local_url(&cleaned) {
                        let prefer = cleaned.to_ascii_lowercase().contains("local");
                        update_runtime(&runs, &project_id, run_id, |runtime| {
                            if runtime.url.is_none() || prefer {
                                runtime.url = Some(url);
                            }
                        });
                    }
                }
                append_log(&runs, &project_id, run_id, label, cleaned);
            }
        }
    }
}

fn append_log(
    runs: &Arc<Mutex<HashMap<String, RuntimeState>>>,
    project_id: &str,
    run_id: u64,
    stream: &str,
    text: impl Into<String>,
) {
    update_runtime(runs, project_id, run_id, |runtime| {
        runtime.push_log(stream, text.into());
    });
}

fn update_runtime(
    runs: &Arc<Mutex<HashMap<String, RuntimeState>>>,
    project_id: &str,
    run_id: u64,
    update: impl FnOnce(&mut RuntimeState),
) {
    let Ok(mut map) = runs.lock() else {
        return;
    };
    let Some(runtime) = map.get_mut(project_id) else {
        return;
    };
    if runtime.run_id != run_id {
        return;
    }
    update(runtime);
}

fn fail_run(
    runs: &Arc<Mutex<HashMap<String, RuntimeState>>>,
    project_id: &str,
    run_id: u64,
    error: String,
) {
    update_runtime(runs, project_id, run_id, |runtime| {
        runtime.status = "failed".into();
        runtime.error = error;
        runtime.pid = None;
    });
}

fn finish_stopped(
    runs: &Arc<Mutex<HashMap<String, RuntimeState>>>,
    project_id: &str,
    run_id: u64,
) {
    finish_stopped_with_code(runs, project_id, run_id, None);
}

fn finish_stopped_with_code(
    runs: &Arc<Mutex<HashMap<String, RuntimeState>>>,
    project_id: &str,
    run_id: u64,
    code: Option<i32>,
) {
    update_runtime(runs, project_id, run_id, |runtime| {
        runtime.status = "stopped".into();
        runtime.exit_code = code;
        runtime.error.clear();
        runtime.pid = None;
    });
}

fn detect_folder(path: &Path) -> Result<FolderInspection, String> {
    let mut warnings = Vec::new();
    let mut recipes: Vec<DetectedRecipe> = Vec::new();
    let mut package_manager = String::new();
    let mut package_scripts: Vec<String> = Vec::new();
    let package_json = path.join("package.json");
    if package_json.is_file() {
        match fs::read_to_string(&package_json)
            .map_err(|error| error.to_string())
            .and_then(|text| {
                serde_json::from_str::<Value>(&text)
                    .map_err(|error| format!("package.json 解析失败：{error}"))
            }) {
            Ok(manifest) => {
                package_manager = detect_package_manager(path, &manifest);
                if let Some(scripts) = manifest.get("scripts").and_then(Value::as_object) {
                    for (name, value) in scripts {
                        if value.is_string() && safe_script_name(name) {
                            package_scripts.push(name.clone());
                        }
                    }
                } else {
                    warnings.push("package.json 里没有 scripts".into());
                }
            }
            Err(error) => warnings.push(error),
        }
    }
    package_scripts.sort_by(|left, right| {
        script_priority(left)
            .cmp(&script_priority(right))
            .then_with(|| left.to_ascii_lowercase().cmp(&right.to_ascii_lowercase()))
    });
    package_scripts.truncate(30);
    let needs_install = !path.join("node_modules").is_dir();
    if !package_scripts.is_empty() && ALLOWED_RUNNERS.contains(&package_manager.as_str()) {
        for script in &package_scripts {
            recipes.push(DetectedRecipe {
                id: format!("package:{package_manager}:{script}"),
                recipe: ProjectRecipe {
                    kind: "package-script".into(),
                    runner: package_manager.clone(),
                    script: script.clone(),
                    entry: String::new(),
                },
                label: format!("{package_manager} run {script}"),
                detail: if needs_install {
                    format!("首次启动会先执行 {package_manager} install")
                } else {
                    format!("依赖目录 node_modules 已存在")
                },
                recommended: false,
                needs_install,
            });
        }
    }

    for entry in ["index.html", "dist/index.html"] {
        if path.join(entry).is_file() {
            recipes.push(DetectedRecipe {
                id: format!("static:{entry}"),
                recipe: ProjectRecipe {
                    kind: "static".into(),
                    runner: String::new(),
                    script: String::new(),
                    entry: entry.into(),
                },
                label: format!("静态入口 {entry}"),
                detail: "直接打开本地页面".into(),
                recommended: false,
                needs_install: false,
            });
        }
    }

    let has_launch_script = package_scripts
        .iter()
        .any(|script| script_priority(script) < 10);
    if !has_launch_script {
        for entry in ["server.js", "app.js", "index.js", "main.js"] {
            if path.join(entry).is_file() {
                recipes.push(DetectedRecipe {
                    id: format!("node:{entry}"),
                    recipe: ProjectRecipe {
                        kind: "node".into(),
                        runner: "node".into(),
                        script: String::new(),
                        entry: entry.into(),
                    },
                    label: format!("node {entry}"),
                    detail: "使用系统 Node 启动".into(),
                    recommended: false,
                    needs_install: false,
                });
                break;
            }
        }
    }
    for entry in ["main.py", "app.py", "run.py", "server.py"] {
        if path.join(entry).is_file() {
            let venv = path.join(".venv");
            recipes.push(DetectedRecipe {
                id: format!("python:{entry}"),
                recipe: ProjectRecipe {
                    kind: "python".into(),
                    runner: "python".into(),
                    script: String::new(),
                    entry: entry.into(),
                },
                label: format!("Python · {entry}"),
                detail: if venv.is_dir() {
                    "使用项目 .venv 或系统 Python".into()
                } else {
                    "使用系统 Python".into()
                },
                recommended: false,
                needs_install: false,
            });
            break;
        }
    }
    recipes.truncate(40);
    if recipes.is_empty() {
        warnings.push(
            "未检测到可启动入口：需要 package.json 启动脚本、index.html、server.js 或 main.py".into(),
        );
    }
    let recommended_index = recommended_index(&recipes);
    let recommended_recipe_id = if let Some(index) = recommended_index {
        recipes[index].recommended = true;
        recipes[index].id.clone()
    } else {
        String::new()
    };
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("未命名项目")
        .to_string();
    Ok(FolderInspection {
        folder: path.display().to_string(),
        name,
        recipes,
        recommended_recipe_id,
        package_manager,
        warnings,
    })
}

fn recommended_index(recipes: &[DetectedRecipe]) -> Option<usize> {
    recipes
        .iter()
        .position(|item| item.recipe.kind == "package-script" && script_priority(&item.recipe.script) < 10)
        .or_else(|| recipes.iter().position(|item| item.recipe.kind == "static"))
        .or_else(|| recipes.iter().position(|item| item.recipe.kind == "package-script"))
        .or_else(|| recipes.iter().position(|item| item.recipe.kind == "node"))
        .or_else(|| recipes.iter().position(|item| item.recipe.kind == "python"))
}

fn detect_package_manager(folder: &Path, manifest: &Value) -> String {
    if let Some(value) = manifest.get("packageManager").and_then(Value::as_str) {
        let runner = value.split('@').next().unwrap_or("").trim();
        if ALLOWED_RUNNERS.contains(&runner) {
            return runner.to_string();
        }
    }
    for (file, runner) in [
        ("pnpm-lock.yaml", "pnpm"),
        ("yarn.lock", "yarn"),
        ("bun.lockb", "bun"),
        ("bun.lock", "bun"),
        ("package-lock.json", "npm"),
    ] {
        if folder.join(file).is_file() {
            return runner.to_string();
        }
    }
    "npm".into()
}

fn script_priority(name: &str) -> u8 {
    match name.to_ascii_lowercase().as_str() {
        "dev" => 0,
        "start" => 1,
        "serve" => 2,
        "preview" => 3,
        "dev:web" => 4,
        "start:dev" => 5,
        "web" => 6,
        _ => 10,
    }
}

fn safe_script_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && !name.starts_with('-')
        && name
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, ':' | '-' | '_' | '.'))
}

fn validate_project_folder(path: &Path) -> Result<(), String> {
    if path.as_os_str().is_empty() {
        return Err("项目目录不能为空".into());
    }
    let raw = path.to_string_lossy();
    if raw.len() > 1000 || raw.chars().any(|ch| matches!(ch, '\0' | '\r' | '\n')) {
        return Err("项目目录格式无效".into());
    }
    if !path.is_dir() {
        return Err(format!("项目目录不存在：{}", path.display()));
    }
    if path.parent().is_none() {
        return Err("不能把磁盘根目录作为项目目录".into());
    }
    Ok(())
}

fn normalize_folder(value: &str) -> Result<String, String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err("项目目录不能为空".into());
    }
    let path = PathBuf::from(trimmed);
    validate_project_folder(&path)?;
    let canonical = fs::canonicalize(&path).unwrap_or(path);
    let raw = canonical.to_string_lossy();
    #[cfg(windows)]
    let raw = raw.strip_prefix(r"\\?\").unwrap_or(&raw);
    let text = raw.trim_end_matches(['\\', '/']).to_string();
    if text.is_empty() {
        return Err("项目目录格式无效".into());
    }
    Ok(text)
}

fn same_folder(left: &str, right: &str) -> bool {
    let normalize = |value: &str| {
        value
            .trim()
            .trim_end_matches(['\\', '/'])
            .replace('/', "\\")
            .to_ascii_lowercase()
    };
    normalize(left) == normalize(right)
}

fn clean_single_line(value: &str, label: &str, max: usize) -> Result<String, String> {
    let trimmed = value.trim();
    if trimmed.chars().count() > max {
        return Err(format!("{label}不能超过 {max} 个字符"));
    }
    if trimmed.chars().any(|ch| matches!(ch, '\r' | '\n' | '\0')) {
        return Err(format!("{label}不能包含换行符"));
    }
    Ok(trimmed.to_string())
}

fn clean_multi_line(value: String, label: &str, max: usize) -> Result<String, String> {
    let normalized = value.replace("\r\n", "\n").trim().to_string();
    if normalized.chars().count() > max {
        return Err(format!("{label}不能超过 {max} 个字符"));
    }
    if normalized.contains('\0') {
        return Err(format!("{label}包含非法字符"));
    }
    Ok(normalized)
}

fn validate_source_url(value: &str) -> Result<String, String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Ok(String::new());
    }
    if trimmed.len() > 2048 {
        return Err("来源链接不能超过 2048 个字符".into());
    }
    let parsed = url::Url::parse(trimmed).map_err(|_| "来源链接格式无效".to_string())?;
    if !matches!(parsed.scheme(), "http" | "https")
        || parsed.host_str().is_none()
        || !parsed.username().is_empty()
        || parsed.password().is_some()
    {
        return Err("来源链接只接受不含账号密码的 http/https 地址".into());
    }
    Ok(trimmed.to_string())
}

fn safe_entry_path(folder: &Path, entry: &str) -> Result<PathBuf, String> {
    let relative = Path::new(entry);
    if relative.is_absolute()
        || relative
            .components()
            .any(|part| !matches!(part, Component::Normal(_)))
    {
        return Err("入口路径必须是项目目录内的相对路径".into());
    }
    let path = folder.join(relative);
    if !path.is_file() {
        return Err(format!("入口文件不存在：{}", path.display()));
    }
    Ok(path)
}

fn build_install_command(runner: &str, folder: &Path) -> Result<Command, String> {
    validate_runner(runner)?;
    let mut command = if cfg!(windows) {
        let mut command = Command::new("cmd");
        command.args(["/D", "/S", "/C", &format!("{runner} install")]);
        #[cfg(windows)]
        command.creation_flags(CREATE_NO_WINDOW);
        command
    } else {
        let mut command = Command::new(runner);
        command.arg("install");
        command
    };
    command
        .current_dir(folder)
        .env("NO_COLOR", "1")
        .env("FORCE_COLOR", "0");
    Ok(command)
}

fn build_launch_command(recipe: &ProjectRecipe, folder: &Path) -> Result<Command, String> {
    match recipe.kind.as_str() {
        "package-script" => {
            validate_runner(&recipe.runner)?;
            if !safe_script_name(&recipe.script) {
                return Err("启动脚本名不合法".into());
            }
            let mut command = if cfg!(windows) {
                let mut command = Command::new("cmd");
                command.args([
                    "/D",
                    "/S",
                    "/C",
                    &format!("{} run {}", recipe.runner, recipe.script),
                ]);
                #[cfg(windows)]
                command.creation_flags(CREATE_NO_WINDOW);
                command
            } else {
                let mut command = Command::new(&recipe.runner);
                command.args(["run", &recipe.script]);
                command
            };
            command
                .current_dir(folder)
                .env("NO_COLOR", "1")
                .env("FORCE_COLOR", "0");
            Ok(command)
        }
        "node" => {
            let entry = safe_entry_path(folder, &recipe.entry)?;
            let mut command = Command::new("node");
            command.arg(entry).current_dir(folder);
            #[cfg(windows)]
            command.creation_flags(CREATE_NO_WINDOW);
            Ok(command)
        }
        "python" => {
            let entry = safe_entry_path(folder, &recipe.entry)?;
            let python = python_executable(folder);
            let mut command = Command::new(&python);
            command.args(["-u", &entry.to_string_lossy()]).current_dir(folder);
            #[cfg(windows)]
            command.creation_flags(CREATE_NO_WINDOW);
            Ok(command)
        }
        other => Err(format!("不支持的启动方式：{other}")),
    }
}

fn validate_runner(runner: &str) -> Result<(), String> {
    if ALLOWED_RUNNERS.contains(&runner) {
        Ok(())
    } else {
        Err(format!("不支持的包管理器：{runner}"))
    }
}

fn python_executable(folder: &Path) -> String {
    let candidates = if cfg!(windows) {
        [".venv/Scripts/python.exe", "venv/Scripts/python.exe"]
    } else {
        [".venv/bin/python", "venv/bin/python"]
    };
    for candidate in candidates {
        let path = folder.join(candidate);
        if path.is_file() {
            return path.display().to_string();
        }
    }
    "python".into()
}

fn load_registry(root: &Path) -> Vec<VibeProject> {
    let Ok(text) = fs::read_to_string(root.join("projects.json")) else {
        return Vec::new();
    };
    serde_json::from_str::<RegistryFile>(&text)
        .map(|registry| registry.projects)
        .unwrap_or_default()
}

fn save_registry(root: &Path, projects: &[VibeProject]) -> Result<(), String> {
    fs::create_dir_all(root).map_err(|error| format!("创建项目配置目录失败：{error}"))?;
    let registry = RegistryFile {
        version: 1,
        projects: projects.to_vec(),
    };
    let text = serde_json::to_string_pretty(&registry)
        .map_err(|error| format!("序列化项目配置失败：{error}"))?;
    let temp = root.join("projects.json.tmp");
    fs::write(&temp, format!("{text}\n")).map_err(|error| format!("写入项目配置失败：{error}"))?;
    fs::rename(&temp, root.join("projects.json"))
        .map_err(|error| format!("保存项目配置失败：{error}"))
}

fn load_imports(root: &Path) -> Vec<VibeImport> {
    let Ok(text) = fs::read_to_string(root.join("imports.json")) else {
        return Vec::new();
    };
    serde_json::from_str::<ImportsFile>(&text)
        .map(|registry| registry.imports)
        .unwrap_or_default()
}

fn save_imports(root: &Path, imports: &[VibeImport]) -> Result<(), String> {
    fs::create_dir_all(root).map_err(|error| format!("创建导入草稿目录失败：{error}"))?;
    let registry = ImportsFile {
        version: 1,
        imports: imports.to_vec(),
    };
    let text = serde_json::to_string_pretty(&registry)
        .map_err(|error| format!("序列化导入草稿失败：{error}"))?;
    let temp = root.join("imports.json.tmp");
    fs::write(&temp, format!("{text}\n")).map_err(|error| format!("写入导入草稿失败：{error}"))?;
    fs::rename(&temp, root.join("imports.json"))
        .map_err(|error| format!("保存导入草稿失败：{error}"))
}

fn contains_blocked_markup(html: &str) -> bool {
    let lower = html.to_ascii_lowercase();
    [
        "<script",
        "<iframe",
        "<object",
        "<embed",
        "<link",
        "<meta",
        "<base",
        "<form",
        "<style",
        "<svg",
        "<math",
        "<template",
        "<frame",
        "<applet",
    ]
    .iter()
    .any(|tag| lower.contains(tag))
}

fn require_str<'a>(params: &'a Value, key: &str) -> Result<&'a str, String> {
    params
        .get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| format!("缺少参数：{key}"))
}

fn optional_str(params: &Value, key: &str) -> String {
    params
        .get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .unwrap_or("")
        .to_string()
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or(0)
}

fn clean_line(value: &str) -> String {
    let stripped = strip_ansi(value);
    stripped.chars().take(MAX_LINE_CHARS).collect()
}

fn strip_ansi(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let mut chars = value.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\u{1b}' {
            if chars.peek() == Some(&'[') {
                chars.next();
                for next in chars.by_ref() {
                    if ('@'..='~').contains(&next) {
                        break;
                    }
                }
            }
            continue;
        }
        out.push(ch);
    }
    out
}

fn extract_local_url(value: &str) -> Option<String> {
    let cleaned = strip_ansi(value);
    let lower = cleaned.to_ascii_lowercase();
    let mut search_from = 0;
    while let Some(offset) = lower[search_from..].find("http") {
        let start = search_from + offset;
        let tail = &cleaned[start..];
        if !(tail.starts_with("http://") || tail.starts_with("https://")) {
            search_from = start + 4;
            continue;
        }
        let end = tail
            .char_indices()
            .find(|(_, ch)| {
                ch.is_whitespace()
                    || matches!(ch, '"' | '\'' | '<' | '>' | ')' | ']' | '}' | ',' | ';')
            })
            .map(|(index, _)| index)
            .unwrap_or(tail.len());
        let candidate = tail[..end].trim_end_matches(['.', ':', '!', '?']);
        if let Ok(url) = url::Url::parse(candidate) {
            if is_loopback_url(url.as_str()) {
                return Some(url.to_string());
            }
        }
        search_from = start + 4;
    }
    None
}

fn is_loopback_url(value: &str) -> bool {
    let Ok(url) = url::Url::parse(value) else {
        return false;
    };
    if !matches!(url.scheme(), "http" | "https") {
        return false;
    }
    matches!(url.host_str(), Some("localhost") | Some("127.0.0.1") | Some("::1"))
}

fn open_target(target: &str) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        use windows_sys::Win32::UI::Shell::ShellExecuteW;
        let wide =
            |value: &str| -> Vec<u16> { value.encode_utf16().chain(std::iter::once(0)).collect() };
        let operation = wide("open");
        let target_wide = wide(target);
        let result = unsafe {
            ShellExecuteW(
                std::ptr::null_mut(),
                operation.as_ptr(),
                target_wide.as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                1,
            )
        };
        if result as isize <= 32 {
            return Err(format!("无法打开目标（ShellExecute 返回 {}）", result as isize));
        }
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(target)
            .spawn()
            .map_err(|error| error.to_string())?;
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        std::process::Command::new("xdg-open")
            .arg(target)
            .spawn()
            .map_err(|error| error.to_string())?;
    }
    Ok(())
}

fn open_directory(path: &Path) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        let mut command = std::process::Command::new("explorer.exe");
        command.arg(path);
        command
            .spawn()
            .map(|_| ())
            .map_err(|error| format!("打开目录失败：{error}"))
    }
    #[cfg(not(target_os = "windows"))]
    {
        open_target(&path.display().to_string())
    }
}

fn kill_process_tree(pid: u32) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt as StdCommandExt;
        let mut command = std::process::Command::new("taskkill");
        command
            .args(["/PID", &pid.to_string(), "/T", "/F"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(CREATE_NO_WINDOW);
        let _ = command.status();
    }
    #[cfg(not(windows))]
    {
        let _ = std::process::Command::new("kill")
            .args(["-TERM", &pid.to_string()])
            .status();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "yebian-vibefather-{tag}-{}-{}",
            std::process::id(),
            now_ms()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn project_folder(root: &Path) -> PathBuf {
        let folder = root.join("demo-project");
        fs::create_dir_all(&folder).unwrap();
        fs::write(
            folder.join("package.json"),
            r#"{"scripts":{"dev":"vite","build":"vite build"}}"#,
        )
        .unwrap();
        fs::write(folder.join("index.html"), "<!doctype html><title>demo</title>").unwrap();
        folder
    }

    #[test]
    fn detect_folder_finds_package_static_and_recommended_recipe() {
        let root = temp_dir("detect");
        let folder = project_folder(&root);
        let inspection = detect_folder(&folder).unwrap();
        assert_eq!(inspection.package_manager, "npm");
        assert_eq!(inspection.recommended_recipe_id, "package:npm:dev");
        assert!(inspection.recipes.iter().any(|item| {
            item.recipe.kind == "package-script" && item.recipe.script == "dev" && item.needs_install
        }));
        assert!(inspection
            .recipes
            .iter()
            .any(|item| item.recipe.kind == "static" && item.recipe.entry == "index.html"));
        let _ = fs::remove_dir_all(root);
    }

    #[tokio::test]
    async fn save_project_rejects_a_recipe_not_detected_in_the_folder() {
        let root = temp_dir("save");
        let folder = project_folder(&root);
        let launcher = VibeFatherLauncher::for_test(root.join("state"), false);
        let error = launcher
            .save_project(&json!({
                "name": "Demo",
                "folder": folder,
                "recipe": {
                    "kind": "package-script",
                    "runner": "npm",
                    "script": "rm-everything"
                }
            }))
            .unwrap_err();
        assert!(error.contains("启动方式不属于当前项目目录"));
        launcher
            .save_project(&json!({
                "name": "Demo",
                "folder": folder,
                "recipe": {
                    "kind": "static",
                    "entry": "index.html"
                }
            }))
            .unwrap();
        let snapshot = launcher.snapshot();
        assert_eq!(snapshot["projects"].as_array().unwrap().len(), 1);
        let _ = fs::remove_dir_all(root);
    }

    #[tokio::test]
    async fn static_project_starts_stops_and_persists_registry() {
        let root = temp_dir("static");
        let folder = project_folder(&root);
        let state_root = root.join("state");
        let launcher = VibeFatherLauncher::for_test(state_root.clone(), false);
        launcher
            .save_project(&json!({
                "name": "静态演示",
                "description": "只用于测试",
                "folder": folder,
                "sourceUrl": "https://example.com/project",
                "noteId": "note-1",
                "noteTitle": "教程一",
                "recipe": { "kind": "static", "entry": "index.html" }
            }))
            .unwrap();
        let id = launcher.snapshot()["projects"][0]["id"]
            .as_str()
            .unwrap()
            .to_string();
        let started = launcher.start(&json!({ "projectId": id })).unwrap();
        assert_eq!(started.status, "running");
        assert!(launcher.open_preview(&json!({ "projectId": id })).is_ok());
        let stopped = launcher.stop(&json!({ "projectId": id })).unwrap();
        assert_eq!(stopped.status, "stopped");
        launcher
            .delete_project(&json!({ "projectId": id }))
            .unwrap();
        let reopened = VibeFatherLauncher::for_test(state_root, false);
        assert!(reopened.snapshot()["projects"].as_array().unwrap().is_empty());
        let _ = fs::remove_dir_all(root);
    }

    #[tokio::test]
    async fn package_script_starts_emits_a_loopback_url_and_stops() {
        let root = temp_dir("package");
        let folder = root.join("node-demo");
        fs::create_dir_all(folder.join("node_modules")).unwrap();
        fs::write(
            folder.join("package.json"),
            r#"{"scripts":{"dev":"node -e \"console.log('Local: http://localhost:43219/'); setInterval(() => {}, 1000)\""}}"#,
        )
        .unwrap();
        let launcher = VibeFatherLauncher::for_test(root.join("state"), false);
        launcher
            .save_project(&json!({
                "name": "Node 演示",
                "folder": folder,
                "recipe": {
                    "kind": "package-script",
                    "runner": "npm",
                    "script": "dev"
                }
            }))
            .unwrap();
        let id = launcher.snapshot()["projects"][0]["id"]
            .as_str()
            .unwrap()
            .to_string();
        launcher.start(&json!({ "projectId": id })).unwrap();

        let mut detected_url = None;
        for _ in 0..80 {
            tokio::time::sleep(std::time::Duration::from_millis(150)).await;
            let snapshot = launcher.snapshot();
            let state = &snapshot["states"][&id];
            if state["status"] == "failed" {
                let logs = launcher.logs(&json!({ "projectId": id, "after": 0 })).unwrap();
                panic!(
                    "project failed to start: {} / {:?}",
                    state["error"], logs.lines
                );
            }
            if let Some(url) = state["url"].as_str() {
                detected_url = Some(url.to_string());
                break;
            }
        }
        assert_eq!(detected_url.as_deref(), Some("http://localhost:43219/"));
        let stopped = launcher.stop(&json!({ "projectId": id })).unwrap();
        assert_eq!(stopped.status, "stopped");
        tokio::time::sleep(std::time::Duration::from_millis(250)).await;
        let logs = launcher.logs(&json!({ "projectId": id, "after": 0 })).unwrap();
        assert!(logs.lines.iter().any(|line| line.text.contains("> npm run dev")));
        assert!(logs
            .lines
            .iter()
            .any(|line| line.text.contains("http://localhost:43219/")));
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn extracts_loopback_urls_and_strips_ansi() {
        assert_eq!(
            extract_local_url("  Local:   \u{1b}[32mhttp://localhost:5173/\u{1b}[0m"),
            Some("http://localhost:5173/".into())
        );
        assert_eq!(extract_local_url("Network: http://192.168.1.2:5173/"), None);
        assert_eq!(strip_ansi("\u{1b}[31merror\u{1b}[0m"), "error");
    }

    #[tokio::test]
    async fn import_drafts_persist_summaries_and_detail_without_touching_notes() {
        let root = temp_dir("import");
        let state_root = root.join("state");
        let launcher = VibeFatherLauncher::for_test(state_root.clone(), false);
        let saved = launcher
            .rpc(
                "saveImport",
                json!({
                    "conceptId": "vibefather-concept-03-01",
                    "conceptTitle": "什么是提示词",
                    "category": "提示词、上下文与智能体",
                    "title": "什么是提示词",
                    "sourceName": "什么是提示词.html",
                    "sourceKind": "html",
                    "html": "<h1>什么是提示词</h1><p>给 AI 的指令。</p>",
                    "excerpt": "给 AI 的指令。",
                    "textChars": 18
                }),
            )
            .await
            .unwrap();
        let summaries = saved.as_array().unwrap();
        assert_eq!(summaries.len(), 1);
        assert!(summaries[0].get("html").is_none());
        assert_eq!(summaries[0]["conceptId"], "vibefather-concept-03-01");
        let id = summaries[0]["id"].as_str().unwrap().to_string();

        let detail = launcher
            .rpc("importDetail", json!({ "importId": id }))
            .await
            .unwrap();
        assert!(detail["html"].as_str().unwrap().contains("什么是提示词"));
        assert!(!state_root.join("notes.md").exists());

        let reopened = VibeFatherLauncher::for_test(state_root, false);
        let persisted = reopened.rpc("imports", json!({})).await.unwrap();
        assert_eq!(persisted.as_array().unwrap().len(), 1);
        assert_eq!(persisted[0]["title"], "什么是提示词");

        let after_delete = reopened
            .rpc("deleteImport", json!({ "importId": id }))
            .await
            .unwrap();
        assert!(after_delete.as_array().unwrap().is_empty());
        assert!(
            reopened
                .rpc("importDetail", json!({ "importId": id }))
                .await
                .is_err()
        );
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn import_drafts_reject_unclean_or_unassigned_content() {
        let root = temp_dir("import-reject");
        let launcher = VibeFatherLauncher::for_test(root.join("state"), false);
        let blocked = launcher
            .save_import(&json!({
                "conceptId": "concept-1",
                "sourceKind": "html",
                "html": "<p>ok</p><script>alert(1)</script>"
            }))
            .unwrap_err();
        assert!(blocked.contains("未清理"));
        let missing_concept = launcher
            .save_import(&json!({
                "conceptId": " ",
                "sourceKind": "paste",
                "html": "<p>ok</p>"
            }))
            .unwrap_err();
        assert!(missing_concept.contains("缺少参数：conceptId"));
        let bad_kind = launcher
            .save_import(&json!({
                "conceptId": "concept-1",
                "sourceKind": "url",
                "html": "<p>ok</p>"
            }))
            .unwrap_err();
        assert!(bad_kind.contains("来源类型无效"));
        let _ = fs::remove_dir_all(root);
    }
}
