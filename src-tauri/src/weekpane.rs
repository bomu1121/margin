//! WeekPane's host side: validate local worktrees, read commits from every ref
//! inside a time window, and normalize them into evidence the plugin can
//! review. The iframe never receives a path it can execute or a git shell.

use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Mutex;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::process::Command;
use tokio_util::sync::CancellationToken;

use crate::production::{self, clients};

const MAX_RECENT: usize = 12;
const MAX_REPORTS: usize = 20;
const MAX_PATH_CHARS: usize = 4_096;
const MAX_REPORT_ID_CHARS: usize = 80;
const MAX_DRAFT_CHARS: usize = 2_000_000;
const MAX_COMMITS: usize = 6_000;
const MAX_REPOS: usize = 8;
const MAX_OUTPUT_BYTES: usize = 16 * 1024 * 1024;
const MAX_BODY_CHARS: usize = 4_000;
const MAX_FILES_PER_COMMIT: usize = 80;
const MAX_PROMPT_COMMITS: usize = 500;
const MAX_PROMPT_CHARS: usize = 120_000;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecentRepo {
    pub path: String,
    pub name: String,
    #[serde(default)]
    pub last_used: i64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct Registry {
    #[serde(default)]
    repos: Vec<RecentRepo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BranchInfo {
    pub name: String,
    pub full: String,
    pub kind: String,
    pub current: bool,
    pub updated: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RepoInfo {
    pub path: String,
    pub name: String,
    pub branch: String,
    pub head: String,
    pub author: String,
    pub email: String,
    pub branches: Vec<BranchInfo>,
    pub recent: Vec<RecentRepo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthorInfo {
    pub name: String,
    pub email: String,
    pub commits: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CommitEvidence {
    #[serde(default)]
    pub key: String,
    #[serde(default)]
    pub repo: String,
    #[serde(default)]
    pub repo_path: String,
    pub hash: String,
    pub short_hash: String,
    pub author: String,
    pub email: String,
    pub time: i64,
    pub iso: String,
    pub source: String,
    pub subject: String,
    pub body: String,
    pub files: Vec<String>,
    pub additions: u32,
    pub deletions: u32,
    pub merge: bool,
    pub binary: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanResult {
    pub path: String,
    pub name: String,
    pub branch: String,
    pub head: String,
    pub author: String,
    pub email: String,
    pub branches: Vec<BranchInfo>,
    pub since: String,
    pub until: String,
    pub commits: Vec<CommitEvidence>,
    pub authors: Vec<AuthorInfo>,
    pub additions: u32,
    pub deletions: u32,
    pub active_days: Vec<String>,
    pub total: usize,
    pub truncated: bool,
    pub scanned_branches: u32,
    #[serde(default)]
    pub repos: Vec<RepoScan>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RepoScan {
    pub path: String,
    pub name: String,
    pub branch: String,
    pub head: String,
    pub author: String,
    pub email: String,
    pub branches: Vec<BranchInfo>,
    pub additions: u32,
    pub deletions: u32,
    pub total: usize,
    pub truncated: bool,
    pub scanned_branches: u32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanParams {
    #[serde(default)]
    pub paths: Vec<String>,
    pub path: String,
    pub since: String,
    pub until: String,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub exclude_merges: bool,
    #[serde(default)]
    pub exclude_bots: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PathParams {
    path: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GenerateParams {
    #[serde(default)]
    pub paths: Vec<String>,
    pub path: String,
    pub since: String,
    pub until: String,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub exclude_merges: bool,
    #[serde(default)]
    pub exclude_bots: bool,
    #[serde(default)]
    pub excluded: Vec<String>,
    #[serde(default)]
    pub extra_context: String,
    #[serde(default)]
    pub tone: String,
}

impl GenerateParams {
    fn scan_params(&self) -> ScanParams {
        ScanParams {
            paths: self.paths.clone(),
            path: self.path.clone(),
            since: self.since.clone(),
            until: self.until.clone(),
            author: self.author.clone(),
            exclude_merges: self.exclude_merges,
            exclude_bots: self.exclude_bots,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportItem {
    pub summary: String,
    #[serde(default)]
    pub evidence_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportSection {
    pub heading: String,
    #[serde(default)]
    pub items: Vec<ReportItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WeeklyReport {
    pub title: String,
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub brief: Vec<ReportItem>,
    #[serde(default)]
    pub brief_groups: Vec<ReportSection>,
    #[serde(default)]
    pub sections: Vec<ReportSection>,
    #[serde(default)]
    pub risks: Vec<ReportItem>,
    #[serde(default)]
    pub next_steps: Vec<ReportItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EvidenceRef {
    pub id: String,
    #[serde(default)]
    pub key: String,
    #[serde(default)]
    pub repo: String,
    pub hash: String,
    pub short_hash: String,
    pub subject: String,
    pub source: String,
    pub iso: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GenerateUsage {
    pub prompt_tokens: u64,
    pub completion_tokens: u64,
    pub estimated_cost: f64,
    pub currency: String,
    pub priced: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GenerateResult {
    pub report: WeeklyReport,
    pub evidence: Vec<EvidenceRef>,
    pub engine: String,
    pub warning: String,
    pub provider: String,
    pub model: String,
    pub usage: GenerateUsage,
    #[serde(default)]
    pub history_id: String,
    #[serde(default)]
    pub saved_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportRecord {
    pub id: String,
    pub created_at: i64,
    pub updated_at: i64,
    pub title: String,
    pub repo_path: String,
    pub repo_name: String,
    pub since: String,
    pub until: String,
    pub author: String,
    pub exclude_merges: bool,
    pub exclude_bots: bool,
    pub tone: String,
    pub extra_context: String,
    #[serde(default)]
    pub excluded: Vec<String>,
    pub scan: ScanResult,
    pub result: GenerateResult,
    #[serde(default)]
    pub markdown: String,
}

impl ReportRecord {
    fn summary(&self) -> ReportSummary {
        ReportSummary {
            id: self.id.clone(),
            created_at: self.created_at,
            updated_at: self.updated_at,
            title: self.title.clone(),
            repo_name: self.repo_name.clone(),
            repo_path: self.repo_path.clone(),
            since: self.since.clone(),
            until: self.until.clone(),
            commits: self.result.evidence.len(),
            total_commits: self.scan.commits.len(),
            engine: self.result.engine.clone(),
            provider: self.result.provider.clone(),
            model: self.result.model.clone(),
            estimated_cost: self.result.usage.estimated_cost,
            currency: self.result.usage.currency.clone(),
            has_markdown: !self.markdown.trim().is_empty(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportSummary {
    pub id: String,
    pub created_at: i64,
    pub updated_at: i64,
    pub title: String,
    pub repo_name: String,
    pub repo_path: String,
    pub since: String,
    pub until: String,
    pub commits: usize,
    pub total_commits: usize,
    pub engine: String,
    pub provider: String,
    pub model: String,
    pub estimated_cost: f64,
    pub currency: String,
    pub has_markdown: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct ReportRegistry {
    #[serde(default)]
    reports: Vec<ReportRecord>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ReportIdParams {
    id: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SaveDraftParams {
    id: String,
    #[serde(default)]
    markdown: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveArchiveParams {
    #[serde(default)]
    pub parent: String,
    pub title: String,
    #[serde(default)]
    pub format: String,
    pub content: String,
}

const MAX_ARCHIVE_BYTES: usize = 512 * 1024;

fn without_front_matter(content: &str) -> &str {
    let content = content.trim_start_matches('\u{feff}');
    let trimmed = content.trim_start_matches(['\r', '\n']);
    let Some(rest) = trimmed.strip_prefix("---") else {
        return content;
    };
    let Some(rest) = rest.strip_prefix('\n').or_else(|| rest.strip_prefix("\r\n")) else {
        return content;
    };
    let mut offset = content.len() - rest.len();
    for line in rest.split_inclusive('\n') {
        let marker = line.trim();
        offset += line.len();
        if marker == "---" {
            return &content[offset..];
        }
    }
    content
}

/// Keeps archive writes narrow: callers choose only a folder, title and
/// format. Front matter, identity and tags are owned by the host, so a plugin
/// cannot smuggle extra note metadata through the generated body.
pub fn archive_content(content: &str, format: &str) -> Result<(String, Vec<&'static str>), String> {
    if content.len() > MAX_ARCHIVE_BYTES {
        return Err("归档内容超过 512 KiB".into());
    }
    let body = without_front_matter(content).trim_start();
    if body.trim().is_empty() {
        return Err("归档内容为空".into());
    }
    match format.trim().to_ascii_lowercase().as_str() {
        "html" | "html-note" => {
            if !body.to_ascii_lowercase().contains("<html") {
                return Err("HTML 归档缺少完整的 html 文档".into());
            }
            Ok((body.to_string(), vec!["格式/HTML", "周报"]))
        }
        "" | "md" | "markdown" => Ok((body.to_string(), vec!["周报"])),
        other => Err(format!("不支持的归档格式：{other}")),
    }
}

pub struct WeekPaneService {
    root: PathBuf,
    state: Mutex<Registry>,
    reports: Mutex<ReportRegistry>,
    /// Running `generate` calls, keyed by the host-provided run id. The token
    /// is cancelled by `weekpane_cancel`; the command removes it when done.
    cancels: Mutex<HashMap<String, CancellationToken>>,
}

#[derive(Debug)]
struct GitOutput {
    success: bool,
    stdout: Vec<u8>,
    stderr: Vec<u8>,
}

impl GitOutput {
    fn error_text(&self) -> String {
        let text = String::from_utf8_lossy(&self.stderr).trim().to_string();
        if text.is_empty() {
            "git 命令失败".into()
        } else {
            text.chars().take(2_400).collect()
        }
    }
}

impl WeekPaneService {
    pub fn open(root: PathBuf) -> Self {
        let _ = fs::create_dir_all(&root);
        let state = fs::read_to_string(root.join("recent.json"))
            .ok()
            .and_then(|text| serde_json::from_str::<Registry>(&text).ok())
            .unwrap_or_default();
        let reports = fs::read_to_string(root.join("reports.json"))
            .ok()
            .and_then(|text| serde_json::from_str::<ReportRegistry>(&text).ok())
            .unwrap_or_default();
        Self {
            root,
            state: Mutex::new(state),
            reports: Mutex::new(reports),
            cancels: Mutex::new(HashMap::new()),
        }
    }

    /// Registers one cancellable `generate` run. Empty or overlong ids are
    /// rejected before reaching the map so cancellation cannot be used to grow
    /// it without bound.
    pub fn begin_run(&self, run_id: &str) -> Result<CancellationToken, String> {
        if run_id.is_empty() || run_id.chars().count() > 160 {
            return Err("生成任务 id 无效".into());
        }
        let token = CancellationToken::new();
        let mut runs = self.cancels.lock().map_err(|_| "生成任务锁损坏")?;
        if runs.contains_key(run_id) {
            return Err("同一生成任务正在运行".into());
        }
        runs.insert(run_id.to_string(), token.clone());
        Ok(token)
    }

    pub fn cancel_run(&self, run_id: &str) -> bool {
        let Ok(runs) = self.cancels.lock() else {
            return false;
        };
        let Some(token) = runs.get(run_id) else {
            return false;
        };
        token.cancel();
        true
    }

    pub fn end_run(&self, run_id: &str) {
        if let Ok(mut runs) = self.cancels.lock() {
            runs.remove(run_id);
        }
    }

    pub async fn call(&self, method: &str, params: Value) -> Result<Value, String> {
        match method {
            "listRecent" => encode(Ok(self.recent())),
            "inspect" => {
                let input: PathParams = decode(params)?;
                encode(self.inspect(&input.path).await)
            }
            "scan" => {
                let input: ScanParams = decode(params)?;
                encode(self.scan(input).await)
            }
            "listReports" => encode(Ok(self.list_reports())),
            "loadReport" => {
                let input: ReportIdParams = decode(params)?;
                encode(self.load_report(&input.id))
            }
            "deleteReport" => {
                let input: ReportIdParams = decode(params)?;
                encode(self.delete_report(&input.id))
            }
            "saveReportDraft" => {
                let input: SaveDraftParams = decode(params)?;
                encode(self.save_report_draft(&input.id, &input.markdown))
            }
            "pickRepo" => Err("请通过宿主选择目录".into()),
            _ => Err(format!("不支持的 WeekPane 操作：{method}")),
        }
    }

    pub fn recent(&self) -> Vec<RecentRepo> {
        self.state
            .lock()
            .map(|state| state.repos.clone())
            .unwrap_or_default()
    }

    pub fn list_reports(&self) -> Vec<ReportSummary> {
        let mut reports = self
            .reports
            .lock()
            .map(|store| {
                store
                    .reports
                    .iter()
                    .map(ReportRecord::summary)
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        reports.sort_by(|left, right| {
            right
                .created_at
                .cmp(&left.created_at)
                .then_with(|| right.updated_at.cmp(&left.updated_at))
                .then_with(|| left.id.cmp(&right.id))
        });
        reports
    }

    pub fn load_report(&self, raw_id: &str) -> Result<ReportRecord, String> {
        let id = validate_report_id(raw_id)?;
        self.reports
            .lock()
            .map_err(|_| "生成记录锁损坏")?
            .reports
            .iter()
            .find(|report| report.id == id)
            .cloned()
            .ok_or_else(|| "这条生成记录不存在或已被删除".into())
    }

    pub fn delete_report(&self, raw_id: &str) -> Result<bool, String> {
        let id = validate_report_id(raw_id)?;
        let mut store = self.reports.lock().map_err(|_| "生成记录锁损坏")?;
        let mut next = store.clone();
        let before = next.reports.len();
        next.reports.retain(|report| report.id != id);
        if next.reports.len() == before {
            return Ok(false);
        }
        self.persist_reports(&next)?;
        *store = next;
        Ok(true)
    }

    pub fn save_report_draft(&self, raw_id: &str, markdown: &str) -> Result<ReportSummary, String> {
        let id = validate_report_id(raw_id)?;
        if markdown.chars().count() > MAX_DRAFT_CHARS {
            return Err("周报草稿过长，无法保存".into());
        }
        let mut store = self.reports.lock().map_err(|_| "生成记录锁损坏")?;
        let mut next = store.clone();
        let record = next
            .reports
            .iter_mut()
            .find(|report| report.id == id)
            .ok_or_else(|| "这条生成记录不存在或已被删除".to_string())?;
        record.markdown = markdown.to_string();
        record.updated_at = now_seconds();
        record.result.saved_at = record.updated_at;
        let summary = record.summary();
        self.persist_reports(&next)?;
        *store = next;
        Ok(summary)
    }

    fn save_report(
        &self,
        input: &GenerateParams,
        scan: &ScanResult,
        result: &GenerateResult,
    ) -> Result<ReportSummary, String> {
        let id = validate_report_id(&result.history_id)?;
        let record = ReportRecord {
            id: id.to_string(),
            created_at: result.saved_at.max(now_seconds()),
            updated_at: result.saved_at.max(now_seconds()),
            title: result.report.title.clone(),
            repo_path: scan.path.clone(),
            repo_name: scan.name.clone(),
            since: scan.since.clone(),
            until: scan.until.clone(),
            author: input.author.trim().to_string(),
            exclude_merges: input.exclude_merges,
            exclude_bots: input.exclude_bots,
            tone: input.tone.clone(),
            extra_context: input.extra_context.trim().to_string(),
            excluded: input
                .excluded
                .iter()
                .filter(|key| is_commit_ref(key))
                .cloned()
                .collect(),
            scan: scan.clone(),
            result: result.clone(),
            markdown: String::new(),
        };
        let summary = record.summary();
        let mut store = self.reports.lock().map_err(|_| "生成记录锁损坏")?;
        let mut next = store.clone();
        next.reports.retain(|item| item.id != record.id);
        next.reports.insert(0, record);
        next.reports
            .sort_by(|left, right| right.created_at.cmp(&left.created_at));
        next.reports.truncate(MAX_REPORTS);
        self.persist_reports(&next)?;
        *store = next;
        Ok(summary)
    }

    fn persist_reports(&self, store: &ReportRegistry) -> Result<(), String> {
        let text = serde_json::to_string_pretty(store).map_err(|error| error.to_string())?;
        fs::create_dir_all(&self.root)
            .map_err(|error| format!("无法创建 WeekPane 目录：{error}"))?;
        fs::write(self.root.join("reports.json"), text)
            .map_err(|error| format!("无法保存周报历史：{error}"))
    }

    pub async fn inspect(&self, raw_path: &str) -> Result<RepoInfo, String> {
        let input = raw_path.trim();
        if input.is_empty() || input.chars().count() > MAX_PATH_CHARS {
            return Err("仓库路径为空或过长".into());
        }
        let candidate = PathBuf::from(input);
        if !candidate.is_dir() {
            return Err("选择的路径不是目录".into());
        }
        let canonical =
            fs::canonicalize(&candidate).map_err(|error| format!("无法读取目录：{error}"))?;
        let root = self.git_top_level(&canonical).await?;
        let inside = self
            .run_git(&root, &["rev-parse", "--is-inside-work-tree"], 15)
            .await?;
        if !inside.success || String::from_utf8_lossy(&inside.stdout).trim() != "true" {
            return Err("这个目录不是 Git 工作区（裸仓库请使用工作副本）".into());
        }
        let canonical_root =
            fs::canonicalize(&root).map_err(|error| format!("无法读取仓库根目录：{error}"))?;
        let path = display_path(&canonical_root);
        let name = canonical_root
            .file_name()
            .and_then(|value| value.to_str())
            .filter(|value| !value.is_empty())
            .unwrap_or("repo")
            .to_string();
        let heads = self
            .run_git(&canonical_root, &["rev-parse", "HEAD"], 15)
            .await?;
        let head = if heads.success {
            String::from_utf8_lossy(&heads.stdout).trim().to_string()
        } else {
            String::new()
        };
        let branch_out = self
            .run_git(&canonical_root, &["rev-parse", "--abbrev-ref", "HEAD"], 15)
            .await?;
        let branch = if branch_out.success {
            let value = String::from_utf8_lossy(&branch_out.stdout)
                .trim()
                .to_string();
            if value == "HEAD" {
                String::new()
            } else {
                value
            }
        } else {
            String::new()
        };
        let author = self.git_config(&canonical_root, "user.name").await;
        let email = self.git_config(&canonical_root, "user.email").await;
        let branches = self.branches(&canonical_root).await?;
        let recent = self.touch_recent(&path, &name)?;
        Ok(RepoInfo {
            path,
            name,
            branch,
            head,
            author,
            email,
            branches,
            recent,
        })
    }

    pub async fn scan(&self, input: ScanParams) -> Result<ScanResult, String> {
        let since = normalize_rfc3339(&input.since, false)?;
        let until = normalize_rfc3339(&input.until, true)?;
        if since > until {
            return Err("开始时间晚于结束时间".into());
        }
        let author = input.author.trim();
        if author.chars().count() > 200 || author.chars().any(|ch| ch.is_control()) {
            return Err("作者筛选条件无效".into());
        }
        let paths = selected_paths(&input)?;
        let mut repos = Vec::with_capacity(paths.len());
        let mut commits = Vec::new();
        let mut authors: HashMap<String, AuthorInfo> = HashMap::new();
        let mut additions = 0u32;
        let mut deletions = 0u32;
        let mut total = 0usize;
        let mut truncated = false;
        for path in &paths {
            let (repo, mut parsed, repo_authors) = self
                .scan_one(
                    path,
                    &since,
                    &until,
                    author,
                    input.exclude_merges,
                    input.exclude_bots,
                )
                .await?;
            additions = additions.saturating_add(repo.additions);
            deletions = deletions.saturating_add(repo.deletions);
            total = total.saturating_add(repo.total);
            truncated |= repo.truncated;
            commits.append(&mut parsed);
            for item in repo_authors {
                let entry =
                    authors
                        .entry(item.email.to_lowercase())
                        .or_insert_with(|| AuthorInfo {
                            name: item.name.clone(),
                            email: item.email.clone(),
                            commits: 0,
                        });
                entry.commits = entry.commits.saturating_add(item.commits);
            }
            repos.push(repo);
        }
        commits.sort_by(|left, right| right.time.cmp(&left.time));
        if commits.len() > MAX_COMMITS {
            commits.truncate(MAX_COMMITS);
            truncated = true;
        }
        let mut days = BTreeSet::new();
        for commit in &commits {
            if let Ok(value) = DateTime::parse_from_rfc3339(&commit.iso) {
                days.insert(value.with_timezone(&Local).format("%Y-%m-%d").to_string());
            }
        }
        let mut authors: Vec<AuthorInfo> = authors.into_values().collect();
        authors.sort_by(|left, right| {
            right
                .commits
                .cmp(&left.commits)
                .then_with(|| left.name.cmp(&right.name))
        });
        let first = repos
            .first()
            .ok_or_else(|| "没有可扫描的项目".to_string())?;
        let name = repos
            .iter()
            .map(|repo| repo.name.as_str())
            .collect::<Vec<_>>()
            .join(" + ");
        let scanned_branches = repos.iter().map(|repo| repo.scanned_branches).sum();
        Ok(ScanResult {
            path: first.path.clone(),
            name,
            branch: first.branch.clone(),
            head: first.head.clone(),
            author: first.author.clone(),
            email: first.email.clone(),
            branches: first.branches.clone(),
            since,
            until,
            commits,
            authors,
            additions,
            deletions,
            active_days: days.into_iter().collect(),
            total,
            truncated,
            scanned_branches,
            repos,
        })
    }

    async fn scan_one(
        &self,
        path: &str,
        since: &str,
        until: &str,
        author: &str,
        exclude_merges: bool,
        exclude_bots: bool,
    ) -> Result<(RepoScan, Vec<CommitEvidence>, Vec<AuthorInfo>), String> {
        let repo = self.inspect(path).await?;
        let root = PathBuf::from(&repo.path);
        let mut args: Vec<String> = vec![
            "log".into(),
            "--branches".into(),
            "--remotes".into(),
            "--date-order".into(),
            "--source".into(),
            "--no-color".into(),
            "--no-ext-diff".into(),
            "--date=iso-strict".into(),
            format!("--since={since}"),
            format!("--until={until}"),
            format!("--max-count={}", MAX_COMMITS + 1),
            "--pretty=format:%x1e%H%x1f%h%x1f%an%x1f%ae%x1f%aI%x1f%S%x1f%P%x1f%s%x1f%b%x1d".into(),
            "--numstat".into(),
        ];
        if exclude_merges {
            args.push("--no-merges".into());
        }
        if !author.is_empty() {
            // `--author` takes a regex. The input is bounded and passed as one
            // argument; a leading '-' cannot turn it into another option.
            args.push(format!("--author={author}"));
        }
        let refs: Vec<&str> = args.iter().map(String::as_str).collect();
        let output = self.run_git(&root, &refs, 60).await?;
        if !output.success {
            return Err(format!("读取提交记录失败：{}", output.error_text()));
        }
        let mut parsed = parse_scan_output(&output.stdout, exclude_bots);
        let truncated = parsed.commits.len() > MAX_COMMITS;
        if truncated {
            parsed.commits.truncate(MAX_COMMITS);
        }
        for commit in &mut parsed.commits {
            commit.repo = repo.name.clone();
            commit.repo_path = repo.path.clone();
            commit.key = commit_key(&repo.path, &commit.hash);
        }
        let additions = parsed.commits.iter().map(|item| item.additions).sum();
        let deletions = parsed.commits.iter().map(|item| item.deletions).sum();
        let authors = parsed.authors;
        let scanned_branches = repo.branches.len() as u32;
        let repo_scan = RepoScan {
            path: repo.path,
            name: repo.name,
            branch: repo.branch,
            head: repo.head,
            author: repo.author,
            email: repo.email,
            branches: repo.branches,
            additions,
            deletions,
            total: parsed.total,
            truncated,
            scanned_branches,
        };
        Ok((repo_scan, parsed.commits, authors))
    }

    async fn git_top_level(&self, path: &Path) -> Result<PathBuf, String> {
        let output = self
            .run_git(path, &["rev-parse", "--show-toplevel"], 15)
            .await?;
        if !output.success {
            return Err(format!("不是一个 Git 仓库：{}", output.error_text()));
        }
        let text = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if text.is_empty() {
            return Err("无法确定 Git 仓库根目录".into());
        }
        Ok(PathBuf::from(text))
    }

    async fn git_config(&self, root: &Path, key: &str) -> String {
        let output = self.run_git(root, &["config", "--get", key], 10).await;
        match output {
            Ok(value) if value.success => String::from_utf8_lossy(&value.stdout).trim().to_string(),
            _ => String::new(),
        }
    }

    async fn branches(&self, root: &Path) -> Result<Vec<BranchInfo>, String> {
        let output = self
            .run_git(
                root,
                &[
                    "for-each-ref",
                    "--format=%(refname)\t%(refname:short)\t%(committerdate:unix)\t%(HEAD)",
                    "refs/heads",
                    "refs/remotes",
                ],
                20,
            )
            .await?;
        if !output.success {
            return Err(format!("读取分支失败：{}", output.error_text()));
        }
        let text = String::from_utf8_lossy(&output.stdout);
        let mut branches = Vec::new();
        for line in text.lines() {
            // for-each-ref does not expand pretty-format `%x1f`; a literal tab
            // is safe here because ref names cannot contain tabs.
            let fields: Vec<&str> = line.split('\t').collect();
            if fields.len() < 4 {
                continue;
            }
            let full = fields[0].trim();
            let name = fields[1].trim();
            if name.is_empty() || name.ends_with("/HEAD") || full.ends_with("/HEAD") {
                continue;
            }
            let kind = if full.starts_with("refs/heads/") {
                "local"
            } else if full.starts_with("refs/remotes/") {
                "remote"
            } else {
                continue;
            };
            branches.push(BranchInfo {
                name: name.to_string(),
                full: full.to_string(),
                kind: kind.into(),
                current: fields[3].trim() == "*",
                updated: fields[2].trim().parse().unwrap_or(0),
            });
        }
        branches.sort_by(|left, right| {
            (left.kind != "local", left.name.to_lowercase())
                .cmp(&(right.kind != "local", right.name.to_lowercase()))
        });
        Ok(branches)
    }

    fn touch_recent(&self, path: &str, name: &str) -> Result<Vec<RecentRepo>, String> {
        let mut state = self.state.lock().map_err(|_| "最近项目锁损坏")?;
        state
            .repos
            .retain(|repo| !repo.path.eq_ignore_ascii_case(path));
        state.repos.insert(
            0,
            RecentRepo {
                path: path.into(),
                name: name.into(),
                last_used: now_seconds(),
            },
        );
        state.repos.truncate(MAX_RECENT);
        let text = serde_json::to_string_pretty(&*state).map_err(|error| error.to_string())?;
        fs::create_dir_all(&self.root)
            .map_err(|error| format!("无法创建 WeekPane 目录：{error}"))?;
        fs::write(self.root.join("recent.json"), text)
            .map_err(|error| format!("无法保存最近项目：{error}"))?;
        Ok(state.repos.clone())
    }

    async fn run_git(
        &self,
        dir: &Path,
        args: &[&str],
        timeout_secs: u64,
    ) -> Result<GitOutput, String> {
        let mut command = Command::new("git");
        command
            .arg("-c")
            .arg("core.quotepath=false")
            .arg("-c")
            .arg("color.ui=false")
            .args(args)
            .current_dir(dir)
            .env("GIT_TERMINAL_PROMPT", "0")
            .env("GIT_OPTIONAL_LOCKS", "0")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);
        let child = command
            .spawn()
            .map_err(|error| format!("无法启动 git，请确认已安装并加入 PATH：{error}"))?;
        let output =
            match tokio::time::timeout(Duration::from_secs(timeout_secs), child.wait_with_output())
                .await
            {
                Ok(Ok(output)) => output,
                Ok(Err(error)) => return Err(format!("运行 git 失败：{error}")),
                Err(_) => return Err(format!("git 命令超过 {timeout_secs} 秒，已终止")),
            };
        if output.stdout.len() + output.stderr.len() > MAX_OUTPUT_BYTES {
            return Err(format!(
                "git 输出超过 {} MiB，请缩小时间范围或增加作者筛选",
                MAX_OUTPUT_BYTES / 1024 / 1024
            ));
        }
        Ok(GitOutput {
            success: output.status.success(),
            stdout: output.stdout,
            stderr: output.stderr,
        })
    }
}

struct ParsedScan {
    commits: Vec<CommitEvidence>,
    authors: Vec<AuthorInfo>,
    total: usize,
}

fn parse_scan_output(bytes: &[u8], exclude_bots: bool) -> ParsedScan {
    let text = String::from_utf8_lossy(bytes);
    let mut commits = Vec::new();
    let mut authors: HashMap<String, AuthorInfo> = HashMap::new();
    let mut seen = BTreeSet::new();
    let mut total = 0usize;
    for raw in text.split('\u{1e}') {
        let record = raw.trim_start_matches('\n');
        if record.is_empty() {
            continue;
        }
        let fields: Vec<&str> = record.splitn(9, '\u{1f}').collect();
        if fields.len() < 9 {
            continue;
        }
        let hash = fields[0].trim();
        if !seen.insert(hash.to_string()) {
            continue;
        }
        total += 1;
        let author = fields[2].trim().to_string();
        let email = fields[3].trim().to_string();
        if exclude_bots && is_bot(&author, &email) {
            continue;
        }
        let iso = fields[4].trim().to_string();
        let time = DateTime::parse_from_rfc3339(&iso)
            .map(|value| value.timestamp())
            .unwrap_or(0);
        let source = clean_source(fields[5].trim());
        let parents = fields[6].split_whitespace().count();
        let subject = fields[7]
            .replace(['\u{1e}', '\u{1f}', '\u{1d}'], " ")
            .trim()
            .to_string();
        let (body, numstat) = fields[8]
            .split_once('\u{1d}')
            .map(|(body, rest)| (body, rest))
            .unwrap_or((fields[8], ""));
        let body: String = body
            .replace(['\u{1e}', '\u{1f}', '\u{1d}'], " ")
            .trim()
            .chars()
            .take(MAX_BODY_CHARS)
            .collect();
        let mut files = Vec::new();
        let mut additions = 0u32;
        let mut deletions = 0u32;
        let mut binary = false;
        for line in numstat.lines() {
            let columns: Vec<&str> = line.split('\t').collect();
            if columns.len() < 3 {
                continue;
            }
            if columns[0] == "-" || columns[1] == "-" {
                binary = true;
            } else {
                additions = additions.saturating_add(columns[0].parse().unwrap_or(0));
                deletions = deletions.saturating_add(columns[1].parse().unwrap_or(0));
            }
            if files.len() < MAX_FILES_PER_COMMIT {
                files.push(columns[2].to_string());
            }
        }
        let entry = authors
            .entry(email.to_lowercase())
            .or_insert_with(|| AuthorInfo {
                name: author.clone(),
                email: email.clone(),
                commits: 0,
            });
        entry.commits += 1;
        commits.push(CommitEvidence {
            key: String::new(),
            repo: String::new(),
            repo_path: String::new(),
            hash: hash.to_string(),
            short_hash: fields[1].trim().to_string(),
            author,
            email,
            time,
            iso,
            source,
            subject,
            body,
            files,
            additions,
            deletions,
            merge: parents > 1,
            binary,
        });
    }
    let mut authors: Vec<AuthorInfo> = authors.into_values().collect();
    authors.sort_by(|left, right| {
        right
            .commits
            .cmp(&left.commits)
            .then_with(|| left.name.cmp(&right.name))
    });
    ParsedScan {
        commits,
        authors,
        total,
    }
}

fn is_bot(author: &str, email: &str) -> bool {
    let name = author.to_lowercase();
    let mail = email.to_lowercase();
    name.contains("[bot]")
        || name.ends_with("bot")
        || name.contains("github-actions")
        || name.contains("dependabot")
        || name.contains("renovate")
        || mail.contains("bot@")
        || mail.contains("noreply@github.com") && name.contains("github")
}

fn clean_source(value: &str) -> String {
    value
        .strip_prefix("refs/heads/")
        .or_else(|| value.strip_prefix("refs/remotes/"))
        .unwrap_or(value)
        .to_string()
}

fn normalize_rfc3339(value: &str, end_of_day: bool) -> Result<String, String> {
    let text = value.trim();
    if text.is_empty() || text.chars().count() > 40 {
        return Err("时间范围无效".into());
    }
    if let Ok(parsed) = DateTime::parse_from_rfc3339(text) {
        return Ok(parsed.to_rfc3339());
    }
    let date = chrono::NaiveDate::parse_from_str(text, "%Y-%m-%d")
        .map_err(|_| "时间范围需要 ISO 8601 日期或带时区的时间".to_string())?;
    let time = if end_of_day {
        date.and_hms_opt(23, 59, 59).unwrap_or_default()
    } else {
        date.and_hms_opt(0, 0, 0).unwrap_or_default()
    };
    let local = time
        .and_local_timezone(Local)
        .single()
        .unwrap_or_else(|| time.and_utc().with_timezone(&Local));
    Ok(local.to_rfc3339())
}

fn decode<T: serde::de::DeserializeOwned>(value: Value) -> Result<T, String> {
    serde_json::from_value(value).map_err(|error| format!("参数无效：{error}"))
}

fn validate_report_id(raw: &str) -> Result<&str, String> {
    let id = raw.trim();
    if id.is_empty() || id.chars().count() > MAX_REPORT_ID_CHARS {
        return Err("生成记录 id 无效".into());
    }
    if !id
        .chars()
        .all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_')
    {
        return Err("生成记录 id 无效".into());
    }
    Ok(id)
}

fn encode<T: Serialize>(value: Result<T, String>) -> Result<Value, String> {
    value.and_then(|value| serde_json::to_value(value).map_err(|error| error.to_string()))
}

fn now_seconds() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|value| value.as_secs() as i64)
        .unwrap_or(0)
}

/// Build a report from a fresh scan, not from plugin-supplied text. Excluded
/// hashes are validated against the real history, so the model never receives
/// a commit that does not exist in the selected range.
pub async fn generate<F>(
    service: &WeekPaneService,
    production: &production::ProductionService,
    input: GenerateParams,
    token: &CancellationToken,
    progress: F,
) -> Result<GenerateResult, String>
where
    F: Fn(&str, u8, &str),
{
    let excluded: BTreeSet<String> = input
        .excluded
        .iter()
        .filter(|key| is_commit_ref(key))
        .cloned()
        .collect();
    if token.is_cancelled() {
        return Err("已取消".into());
    }
    progress("scan", 5, "正在读取 Git 提交…");
    // Dropping the scan future also drops the child git process
    // (`kill_on_drop`), so cancelling does not wait for a 60s git log.
    let scan = tokio::select! {
        _ = token.cancelled() => return Err("已取消".into()),
        scan = service.scan(input.scan_params()) => scan?,
    };
    progress("scan", 30, &format!("已读取 {} 条提交", scan.commits.len()));
    let selected: Vec<&CommitEvidence> = scan
        .commits
        .iter()
        .filter(|commit| !excluded.contains(&commit.hash) && !excluded.contains(&commit.key))
        .collect();
    if selected.is_empty() {
        return Err("这段时间没有可分析的提交；换一个时间范围或放宽筛选条件".into());
    }
    let evidence: Vec<EvidenceRef> = selected
        .iter()
        .enumerate()
        .map(|(index, commit)| EvidenceRef {
            id: format!("E{}", index + 1),
            key: commit.key.clone(),
            repo: commit.repo.clone(),
            hash: commit.hash.clone(),
            short_hash: commit.short_hash.clone(),
            subject: commit.subject.clone(),
            source: commit.source.clone(),
            iso: commit.iso.clone(),
        })
        .collect();
    let valid_ids: BTreeSet<String> = evidence.iter().map(|item| item.id.clone()).collect();
    let extra = input
        .extra_context
        .trim()
        .chars()
        .take(4_000)
        .collect::<String>();
    let tone = match input.tone.trim() {
        "detailed" => "详细",
        "concise" => "精简",
        _ => "标准",
    };
    let system = "你是一名严谨的研发周报编辑。你只能依据用户提供的 Git 证据写周报。禁止编造未提交的功能、上线、验收、百分比、业务指标或用户反馈；不要把手头计划写成已完成事项。每条完成事项和风险都必须带上真实的 evidenceIds；下周计划可以不带 evidenceIds，但必须写成打算做的事，不能写成已经发生。合并同一主题的提交，保留分支、模块和风险差异，不要只复述提交标题。输出必须是 JSON，不要 Markdown 代码围栏。";
    progress("prompt", 35, "正在整理证据与提示词…");
    let user = build_report_prompt(&scan, &selected, &evidence, &extra, tone, &input.author);
    let ai = report_ai_config(production)?;
    if token.is_cancelled() {
        return Err("已取消".into());
    }
    progress("ai", 40, "模型正在生成周报…");
    let chat = clients::chat(&ai, system, &user, token).await?;
    if token.is_cancelled() {
        return Err("已取消".into());
    }
    progress("validate", 85, "正在校验证据引用…");
    let (report, engine, warning) = match parse_report(&chat.content, &valid_ids) {
        Ok(report) => (report, "ai".to_string(), String::new()),
        Err(error) => (
            fallback_report(&scan, &selected, &evidence, &input.tone),
            "local".to_string(),
            format!("模型输出没有通过证据校验，已改用 Git 证据生成保守草稿：{error}"),
        ),
    };
    let usage = production::Usage {
        prompt_tokens: chat.prompt_tokens,
        uncached_input_tokens: chat.uncached_input_tokens,
        completion_tokens: chat.completion_tokens,
        cached_tokens: chat.cached_tokens,
        cache_write_tokens: chat.cache_write_tokens,
        reasoning_tokens: chat.reasoning_tokens,
        provider_cost: chat.provider_cost.unwrap_or(0.0),
        provider_currency: chat.provider_currency.clone().unwrap_or_default(),
        currency: "CNY".into(),
        ..production::Usage::default()
    };
    let priced = production
        .record_ai_usage("weekpane", &scan.name, &ai.provider, &ai.model, &usage)
        .await
        .unwrap_or_else(|_| usage.clone());
    let history_id = format!("wr-{}", uuid::Uuid::new_v4().simple());
    let saved_at = now_seconds();
    let mut result = GenerateResult {
        report,
        evidence,
        engine,
        warning,
        provider: ai.provider,
        model: ai.model,
        usage: GenerateUsage {
            prompt_tokens: priced.prompt_tokens,
            completion_tokens: priced.completion_tokens,
            estimated_cost: priced.estimated_cost,
            currency: priced.currency,
            priced: priced.priced,
        },
        history_id: history_id.clone(),
        saved_at,
    };
    progress("save", 94, "正在保存历史记录…");
    if let Err(error) = service.save_report(&input, &scan, &result) {
        result.history_id.clear();
        result.saved_at = 0;
        if !result.warning.is_empty() {
            result.warning.push(' ');
        }
        result
            .warning
            .push_str(&format!("周报已生成，但历史记录保存失败：{error}"));
    }
    progress("done", 100, "周报已生成");
    Ok(result)
}

fn report_ai_config(
    production: &production::ProductionService,
) -> Result<clients::AiConfig, String> {
    let settings = production.settings();
    let key = production.store().ai_key(&settings.ai_provider);
    if key.trim().is_empty() && !matches!(settings.ai_provider.as_str(), "ollama" | "lmstudio") {
        return Err("还没有配置 AI API Key；请先在「设置 → 模型与检索」里配置模型".into());
    }
    Ok(clients::AiConfig {
        provider: settings.ai_provider.clone(),
        protocol: settings.ai_protocol,
        base_url: settings.ai_base_url,
        model: settings.ai_model,
        api_key: if key.trim().is_empty() {
            "local".into()
        } else {
            key
        },
        retries: settings.retries.min(2),
    })
}

fn build_report_prompt(
    scan: &ScanResult,
    selected: &[&CommitEvidence],
    evidence: &[EvidenceRef],
    extra: &str,
    tone: &str,
    author_filter: &str,
) -> String {
    let ids: HashMap<&str, &str> = evidence
        .iter()
        .map(|item| (item.key.as_str(), item.id.as_str()))
        .collect();
    let shown = selected.len().min(MAX_PROMPT_COMMITS);
    let mut lines = Vec::with_capacity(shown);
    let mut used = 0usize;
    for commit in selected.iter().take(shown) {
        let id = ids.get(commit.key.as_str()).copied().unwrap_or("E?");
        let files = commit
            .files
            .iter()
            .take(6)
            .cloned()
            .collect::<Vec<_>>()
            .join(", ");
        let body = commit
            .body
            .replace('\n', " ")
            .chars()
            .take(240)
            .collect::<String>();
        let line = format!(
            "[{id}] {repo} · {date} | {source} | {subject} | +{add}/-{del} | {author}{files}{body}\n",
            id = id,
            repo = if commit.repo.is_empty() { &scan.name } else { &commit.repo },
            date = commit.iso,
            source = if commit.source.is_empty() {
                "HEAD"
            } else {
                &commit.source
            },
            subject = commit.subject,
            add = commit.additions,
            del = commit.deletions,
            author = commit.author,
            files = if files.is_empty() {
                String::new()
            } else {
                format!(" | {files}")
            },
            body = if body.is_empty() {
                String::new()
            } else {
                format!(" | {body}")
            },
        );
        if used + line.chars().count() > MAX_PROMPT_CHARS {
            break;
        }
        used += line.chars().count();
        lines.push(line);
    }
    let branches: BTreeSet<String> = selected
        .iter()
        .map(|commit| {
            let branch = if commit.source.is_empty() {
                "HEAD"
            } else {
                &commit.source
            };
            format!(
                "{}@{branch}",
                if commit.repo.is_empty() {
                    &scan.name
                } else {
                    &commit.repo
                }
            )
        })
        .collect();
    let additions: u32 = selected.iter().map(|commit| commit.additions).sum();
    let deletions: u32 = selected.iter().map(|commit| commit.deletions).sum();
    let omitted = selected.len().saturating_sub(lines.len());
    let omitted_note = if omitted == 0 {
        String::new()
    } else {
        format!("\n其余 {} 条提交未逐条展开；统计数字仍包含它们。", omitted)
    };
    format!(
        "项目：{repo}\n项目数：{repo_count}\n统计周期：{since} 至 {until}\n主项目当前分支：{branch}\n扫描分支数：{branches_count}\n作者：{author}\n提交数：{commits}\n活跃天数：{days}\n代码变更：+{additions} / -{deletions}\n提交涉及引用：{refs}\n写作语气：{tone}\n\n【Git 证据】\n{evidence}\n\n【用户补充】\n{extra}\n\n请输出 JSON：\n{{\"title\":\"标题\",\"summary\":\"一句话概括本周进展\",\"briefGroups\":[{{\"heading\":\"算力后台\",\"items\":[{{\"summary\":\"公司周报短版条目\",\"evidenceIds\":[\"E1\"]}}]}}],\"sections\":[{{\"heading\":\"本周重点\",\"items\":[{{\"summary\":\"事项\",\"evidenceIds\":[\"E1\"]}}]}}],\"risks\":[{{\"summary\":\"风险\",\"evidenceIds\":[\"E2\"]}}],\"nextSteps\":[{{\"summary\":\"下周计划\",\"evidenceIds\":[]}}]}}\n要求：briefGroups 1-4 个，按公司业务栏目归类（例如“算力后台”“算力前台”），标题不要使用仓库目录名；每组 1-8 条，每条一句话，最多 120 个汉字，只写已完成的具体改动，不写风险、计划或证据编号，且每条必须引用有效证据；sections 2-4 个；section 优先使用“本周重点 / 实际完成”，风险和下周计划分别写入 risks / nextSteps，不要重复放进 sections；每条 summary 一句话，最多 80 个汉字；不要输出 JSON 之外的内容。",
        repo = scan.name,
        repo_count = scan.repos.len().max(1),
        since = scan.since,
        until = scan.until,
        branch = if scan.branch.is_empty() { "detached HEAD" } else { &scan.branch },
        branches_count = scan.scanned_branches,
        author = if author_filter.trim().is_empty() { "全部作者" } else { author_filter.trim() },
        commits = selected.len(),
        days = scan.active_days.len(),
        additions = additions,
        deletions = deletions,
        refs = branches.into_iter().collect::<Vec<_>>().join(", "),
        tone = tone,
        evidence = format!("{}{}", lines.join(""), omitted_note),
        extra = if extra.is_empty() { "无" } else { extra },
    )
    .chars()
    .take(MAX_PROMPT_CHARS + 8_000)
    .collect()
}

fn parse_report(raw: &str, valid_ids: &BTreeSet<String>) -> Result<WeeklyReport, String> {
    let candidate = extract_json(raw).ok_or_else(|| "没有找到 JSON 对象".to_string())?;
    let value: Value =
        serde_json::from_str(&candidate).map_err(|error| format!("JSON 无法解析：{error}"))?;
    let title = text_field(value.get("title"), 120).unwrap_or_else(|| "本周工作总结".into());
    let summary = text_field(value.get("summary"), 400).unwrap_or_default();
    let sections = parse_sections(value.get("sections"), valid_ids)?;
    if sections.is_empty() {
        return Err("没有带有效证据的段落".into());
    }
    let mut brief_groups = parse_sections(value.get("briefGroups"), valid_ids)?;
    let brief = if !brief_groups.is_empty() {
        brief_groups
            .iter()
            .flat_map(|group| group.items.iter())
            .take(12)
            .cloned()
            .collect::<Vec<_>>()
    } else {
        let mut items = parse_items(value.get("brief"), valid_ids, true, 12);
        if items.is_empty() {
            items = sections
                .iter()
                .flat_map(|section| section.items.iter())
                .take(12)
                .cloned()
                .collect();
        }
        if !items.is_empty() {
            brief_groups.push(ReportSection {
                heading: "本周完成".into(),
                items: items.clone(),
            });
        }
        items
    };
    let risks = parse_items(value.get("risks"), valid_ids, true, 8);
    let next_steps = parse_items(value.get("nextSteps"), valid_ids, false, 8);
    Ok(WeeklyReport {
        title,
        summary,
        brief,
        brief_groups,
        sections,
        risks,
        next_steps,
    })
}

fn parse_sections(
    value: Option<&Value>,
    valid_ids: &BTreeSet<String>,
) -> Result<Vec<ReportSection>, String> {
    let Some(items) = value.and_then(Value::as_array) else {
        return Ok(Vec::new());
    };
    let mut sections = Vec::new();
    for candidate in items.iter().take(6) {
        let heading = text_field(candidate.get("heading"), 40).unwrap_or_default();
        if heading.is_empty() {
            continue;
        }
        let parsed = parse_items(candidate.get("items"), valid_ids, true, 12);
        if !parsed.is_empty() {
            sections.push(ReportSection {
                heading,
                items: parsed,
            });
        }
    }
    Ok(sections)
}

fn parse_items(
    value: Option<&Value>,
    valid_ids: &BTreeSet<String>,
    require_evidence: bool,
    limit: usize,
) -> Vec<ReportItem> {
    let Some(items) = value.and_then(Value::as_array) else {
        return Vec::new();
    };
    let mut result = Vec::new();
    for candidate in items.iter().take(limit) {
        let Some(summary) = text_field(candidate.get("summary"), 400) else {
            continue;
        };
        let evidence_ids = candidate
            .get("evidenceIds")
            .and_then(Value::as_array)
            .map(|ids| {
                ids.iter()
                    .filter_map(Value::as_str)
                    .filter(|id| valid_ids.contains(*id))
                    .take(6)
                    .map(ToOwned::to_owned)
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        if require_evidence && evidence_ids.is_empty() {
            continue;
        }
        result.push(ReportItem {
            summary,
            evidence_ids,
        });
    }
    result
}

fn text_field(value: Option<&Value>, limit: usize) -> Option<String> {
    let text = value?.as_str()?.trim();
    if text.is_empty() {
        return None;
    }
    Some(text.chars().take(limit).collect())
}

fn extract_json(raw: &str) -> Option<String> {
    let text = raw.trim();
    let fenced = text
        .split("```")
        .find(|part| part.trim_start().starts_with('{'))
        .map(|part| part.trim());
    let candidate = fenced.unwrap_or(text);
    let start = candidate.find('{')?;
    let end = candidate.rfind('}')?;
    if end <= start {
        return None;
    }
    Some(candidate[start..=end].to_string())
}

fn fallback_report(
    scan: &ScanResult,
    selected: &[&CommitEvidence],
    evidence: &[EvidenceRef],
    tone: &str,
) -> WeeklyReport {
    let ids: HashMap<&str, &str> = evidence
        .iter()
        .map(|item| (item.hash.as_str(), item.id.as_str()))
        .collect();
    let limit = if tone == "concise" {
        10
    } else if tone == "detailed" {
        24
    } else {
        16
    };
    let items = selected
        .iter()
        .take(limit)
        .map(|commit| ReportItem {
            summary: clean_subject(&commit.subject),
            evidence_ids: ids
                .get(commit.hash.as_str())
                .map(|id| vec![(*id).to_string()])
                .unwrap_or_default(),
        })
        .collect::<Vec<_>>();
    let brief = items.iter().take(12).cloned().collect::<Vec<_>>();
    let brief_groups = vec![ReportSection {
        heading: "本周完成".into(),
        items: brief.clone(),
    }];
    let additions: u32 = selected.iter().map(|commit| commit.additions).sum();
    let deletions: u32 = selected.iter().map(|commit| commit.deletions).sum();
    WeeklyReport {
        title: format!("{} 工作周报", scan.name),
        summary: format!(
            "统计周期 {} 至 {}，覆盖 {} 个分支引用，{} 条提交，净变更 +{} / -{}。",
            short_date(&scan.since),
            short_date(&scan.until),
            scan.scanned_branches,
            selected.len(),
            additions,
            deletions
        ),
        sections: vec![ReportSection {
            heading: "本周完成".into(),
            items,
        }],
        brief,
        brief_groups,
        risks: Vec::new(),
        next_steps: vec![
            ReportItem {
                summary: "补充测试、验收结论和尚未体现在提交里的业务结果".into(),
                evidence_ids: vec![],
            },
            ReportItem {
                summary: "把跨分支的遗留改动收口，确认下周优先处理项".into(),
                evidence_ids: vec![],
            },
        ],
    }
}

fn clean_subject(subject: &str) -> String {
    let trimmed = subject.trim();
    let without_type = trimmed
        .split_once(':')
        .filter(|(prefix, _)| {
            matches!(
                prefix.trim().to_lowercase().as_str(),
                "feat"
                    | "fix"
                    | "refactor"
                    | "chore"
                    | "docs"
                    | "style"
                    | "test"
                    | "perf"
                    | "ci"
                    | "build"
                    | "revert"
            ) || prefix.trim().to_lowercase().starts_with("feat(")
                || prefix.trim().to_lowercase().starts_with("fix(")
        })
        .map(|(_, rest)| rest.trim())
        .unwrap_or(trimmed);
    without_type.chars().take(120).collect()
}

fn short_date(value: &str) -> String {
    value.split('T').next().unwrap_or(value).to_string()
}

fn display_path(path: &Path) -> String {
    let text = path.to_string_lossy();
    if let Some(rest) = text.strip_prefix(r"\\?\UNC\") {
        format!(r"\\{rest}")
    } else if let Some(rest) = text.strip_prefix(r"\\?\") {
        rest.to_string()
    } else {
        text.into_owned()
    }
}

fn selected_paths(input: &ScanParams) -> Result<Vec<String>, String> {
    let source = if input.paths.is_empty() {
        vec![input.path.clone()]
    } else {
        input.paths.clone()
    };
    let mut paths = Vec::new();
    let mut seen = BTreeSet::new();
    for raw in source {
        let path = raw.trim();
        if path.is_empty() {
            continue;
        }
        if path.chars().count() > MAX_PATH_CHARS || path.chars().any(|ch| ch.is_control()) {
            return Err("项目路径无效".into());
        }
        let identity = path.replace('/', "\\").to_lowercase();
        if seen.insert(identity) {
            paths.push(path.to_string());
        }
    }
    if paths.is_empty() {
        return Err("还没有选择项目".into());
    }
    if paths.len() > MAX_REPOS {
        return Err(format!("一次最多同时扫描 {MAX_REPOS} 个项目"));
    }
    Ok(paths)
}

fn commit_key(path: &str, hash: &str) -> String {
    format!("{path}::{hash}")
}

fn is_hex_hash(value: &str) -> bool {
    let len = value.len();
    (7..=64).contains(&len) && value.chars().all(|ch| ch.is_ascii_hexdigit())
}

fn is_commit_ref(value: &str) -> bool {
    value.rsplit("::").next().map(is_hex_hash).unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generation_runs_can_be_cancelled_by_id() {
        let base =
            std::env::temp_dir().join(format!("yebian-weekpane-cancel-{}", uuid::Uuid::new_v4()));
        let service = WeekPaneService::open(base);
        let token = service.begin_run("panel:generate").unwrap();
        assert!(!token.is_cancelled());
        assert!(service.begin_run("panel:generate").is_err());
        assert!(service.cancel_run("panel:generate"));
        assert!(token.is_cancelled());
        service.end_run("panel:generate");
        assert!(service.begin_run("panel:generate").is_ok());
    }

    #[test]
    fn parses_commits_and_numstat() {
        let raw = concat!(
            "\u{1e}abc123\u{1f}abc123\u{1f}Ada\u{1f}ada@example.com\u{1f}2026-12-01T10:00:00+08:00",
            "\u{1f}refs/heads/main\u{1f}p1 p2\u{1f}feat: add report\u{1f}body line\u{1d}\n",
            "12\t3\tsrc/app.ts\n-\t-\tpublic/logo.png\n",
            "\u{1e}def456\u{1f}def456\u{1f}Bot\u{1f}bot@example.com\u{1f}2026-12-01T11:00:00+08:00",
            "\u{1f}refs/remotes/origin/dev\u{1f}p1\u{1f}chore: bump\u{1f}\u{1d}\n1\t1\tpackage.json\n",
        );
        let parsed = parse_scan_output(raw.as_bytes(), true);
        assert_eq!(parsed.total, 2);
        assert_eq!(parsed.commits.len(), 1);
        let commit = &parsed.commits[0];
        assert_eq!(commit.source, "main");
        assert_eq!(commit.additions, 12);
        assert_eq!(commit.deletions, 3);
        assert_eq!(commit.files.len(), 2);
        assert!(commit.merge);
        assert!(commit.binary);
        assert_eq!(commit.body, "body line");
    }

    #[test]
    fn normalizes_dates() {
        assert!(normalize_rfc3339("2026-12-01T00:00:00+08:00", false).is_ok());
        assert!(normalize_rfc3339("2026-12-01", true).is_ok());
        assert!(normalize_rfc3339("-1", false).is_err());
    }

    #[test]
    fn archive_body_owns_frontmatter_and_keeps_html_tag() {
        let html = "---\ntitle: old\ntags:\n  - 格式/HTML\n---\n\n<!doctype html><html><body>x</body></html>\n";
        let (body, tags) = archive_content(html, "html").unwrap();
        assert!(body.starts_with("<!doctype html>"));
        assert_eq!(tags, vec!["格式/HTML", "周报"]);

        let (body, tags) = archive_content("# 周报\n\n正文", "markdown").unwrap();
        assert_eq!(body, "# 周报\n\n正文");
        assert_eq!(tags, vec!["周报"]);
        assert!(archive_content("plain", "html").is_err());
        assert!(archive_content("   ", "markdown").is_err());
    }

    #[test]
    fn validates_brief_against_evidence_and_falls_back_to_sections() {
        let ids = BTreeSet::from(["E1".to_string()]);
        let raw = r#"{
            "title": "demo",
            "summary": "done",
            "brief": [
                {"summary": "kept", "evidenceIds": ["E1"]},
                {"summary": "dropped", "evidenceIds": ["E9"]},
                {"summary": "no evidence"}
            ],
            "sections": [
                {"heading": "本周重点", "items": [{"summary": "section item", "evidenceIds": ["E1"]}]}
            ]
        }"#;
        let report = parse_report(raw, &ids).expect("parse report");
        assert_eq!(report.brief.len(), 1);
        assert_eq!(report.brief[0].summary, "kept");

        let without_brief = r#"{
            "title": "demo",
            "summary": "done",
            "sections": [
                {"heading": "本周重点", "items": [{"summary": "section item", "evidenceIds": ["E1"]}]}
            ]
        }"#;
        let report = parse_report(without_brief, &ids).expect("parse report without brief");
        assert_eq!(report.brief.len(), 1);
        assert_eq!(report.brief[0].summary, "section item");

        let grouped = r#"{
            "title": "demo",
            "summary": "done",
            "briefGroups": [
                {"heading": "算力后台", "items": [{"summary": "后台事项", "evidenceIds": ["E1"]}]},
                {"heading": "算力前台", "items": [{"summary": "前台事项", "evidenceIds": ["E1"]}]}
            ],
            "sections": [
                {"heading": "本周重点", "items": [{"summary": "section item", "evidenceIds": ["E1"]}]}
            ]
        }"#;
        let report = parse_report(grouped, &ids).expect("parse grouped brief");
        assert_eq!(report.brief_groups.len(), 2);
        assert_eq!(report.brief_groups[0].heading, "算力后台");
        assert_eq!(report.brief_groups[1].heading, "算力前台");
        assert_eq!(report.brief.len(), 2);
    }

    #[test]
    fn strips_windows_extended_path_prefix_for_display() {
        assert_eq!(
            display_path(Path::new(r"\\?\D:\Develop\yebian")),
            r"D:\Develop\yebian"
        );
        assert_eq!(
            display_path(Path::new(r"\\?\UNC\server\share\repo")),
            r"\\server\share\repo"
        );
        assert_eq!(
            display_path(Path::new(r"D:\Develop\yebian")),
            r"D:\Develop\yebian"
        );
    }

    #[test]
    fn persists_reports_and_markdown_drafts() {
        let base =
            std::env::temp_dir().join(format!("yebian-weekpane-history-{}", uuid::Uuid::new_v4()));
        let state = base.join("state");
        let scan = ScanResult {
            path: r"D:\Develop\demo".into(),
            name: "demo".into(),
            branch: "main".into(),
            head: "abc1234".into(),
            author: "Ada".into(),
            email: "ada@example.test".into(),
            branches: vec![BranchInfo {
                name: "main".into(),
                full: "refs/heads/main".into(),
                kind: "local".into(),
                current: true,
                updated: 1,
            }],
            since: "2026-11-30T00:00:00+08:00".into(),
            until: "2026-12-06T23:59:59+08:00".into(),
            commits: Vec::new(),
            authors: Vec::new(),
            additions: 12,
            deletions: 3,
            active_days: vec!["2026-12-01".into()],
            total: 1,
            truncated: false,
            scanned_branches: 1,
            repos: Vec::new(),
        };
        let result = GenerateResult {
            report: WeeklyReport {
                title: "demo 工作周报".into(),
                summary: "完成一条提交".into(),
                brief: Vec::new(),
                brief_groups: Vec::new(),
                sections: Vec::new(),
                risks: Vec::new(),
                next_steps: Vec::new(),
            },
            evidence: vec![EvidenceRef {
                id: "E1".into(),
                key: "demo::a1b2c3d4".into(),
                repo: "demo".into(),
                hash: "a1b2c3d4".into(),
                short_hash: "a1b2c3d".into(),
                subject: "feat: demo".into(),
                source: "main".into(),
                iso: "2026-12-01T10:00:00+08:00".into(),
            }],
            engine: "local".into(),
            warning: String::new(),
            provider: "test".into(),
            model: "test".into(),
            usage: GenerateUsage::default(),
            history_id: "wr-test".into(),
            saved_at: now_seconds(),
        };
        let input = GenerateParams {
            paths: Vec::new(),
            path: scan.path.clone(),
            since: scan.since.clone(),
            until: scan.until.clone(),
            author: "Ada".into(),
            exclude_merges: false,
            exclude_bots: true,
            excluded: vec![format!("{}::a1b2c3d4", scan.path)],
            extra_context: "补充验收结论".into(),
            tone: "standard".into(),
        };

        let service = WeekPaneService::open(state.clone());
        let summary = service
            .save_report(&input, &scan, &result)
            .expect("save report");
        assert_eq!(summary.id, "wr-test");
        assert_eq!(summary.commits, 1);
        assert!(state.join("reports.json").exists());
        let summary = service
            .save_report_draft("wr-test", "# demo 工作周报\n\n手改后的验收结论")
            .expect("save draft");
        assert!(summary.has_markdown);
        drop(service);

        let reopened = WeekPaneService::open(state);
        let loaded = reopened.load_report("wr-test").expect("load report");
        assert_eq!(loaded.scan.name, "demo");
        assert_eq!(loaded.markdown, "# demo 工作周报\n\n手改后的验收结论");
        assert_eq!(loaded.result.history_id, "wr-test");
        assert_eq!(loaded.excluded, vec![format!("{}::a1b2c3d4", scan.path)]);
        assert!(reopened.delete_report("wr-test").expect("delete report"));
        assert!(reopened.load_report("wr-test").is_err());
        let _ = fs::remove_dir_all(&base);
    }

    #[tokio::test]
    async fn scans_every_local_branch_inside_the_window() {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|value| value.as_nanos())
            .unwrap_or(0);
        let base = std::env::temp_dir().join(format!(
            "yebian-weekpane-scan-{}-{stamp}",
            std::process::id()
        ));
        let repo = base.join("repo");
        fs::create_dir_all(&repo).expect("create repo");

        let run = |args: &[&str], date: Option<&str>| {
            let mut command = std::process::Command::new("git");
            command.args(args).current_dir(&repo);
            if let Some(value) = date {
                command
                    .env("GIT_AUTHOR_DATE", value)
                    .env("GIT_COMMITTER_DATE", value);
            }
            let output = command.output().expect("run git");
            assert!(
                output.status.success(),
                "git {:?} failed: {}",
                args,
                String::from_utf8_lossy(&output.stderr)
            );
            output
        };

        run(&["init", "-b", "main"], None);
        run(&["config", "user.email", "weekpane@example.test"], None);
        run(&["config", "user.name", "WeekPane Test"], None);
        fs::write(repo.join("README.md"), "initial\n").expect("write initial");
        run(&["add", "README.md"], None);
        run(
            &["commit", "-m", "feat: initial"],
            Some("2026-12-01T10:00:00+08:00"),
        );
        run(&["checkout", "-b", "feature/report"], None);
        fs::write(repo.join("report.txt"), "feature\n").expect("write feature");
        run(&["add", "report.txt"], None);
        run(
            &["commit", "-m", "feat: report"],
            Some("2026-12-02T10:00:00+08:00"),
        );
        let stash = run(
            &[
                "commit-tree",
                "HEAD^{tree}",
                "-p",
                "HEAD",
                "-m",
                "feat: stash-only draft",
            ],
            Some("2026-12-03T10:00:00+08:00"),
        );
        let stash_hash = String::from_utf8_lossy(&stash.stdout).trim().to_string();
        run(&["update-ref", "refs/stash", &stash_hash], None);
        run(&["checkout", "main"], None);
        fs::write(repo.join("outside.txt"), "outside\n").expect("write outside");
        run(&["add", "outside.txt"], None);
        run(
            &["commit", "-m", "feat: outside"],
            Some("2026-12-08T10:00:00+08:00"),
        );

        let service = WeekPaneService::open(base.join("state"));
        let result = service
            .scan(ScanParams {
                paths: Vec::new(),
                path: repo.to_string_lossy().to_string(),
                since: "2026-11-30T00:00:00+08:00".into(),
                until: "2026-12-06T23:59:59+08:00".into(),
                author: String::new(),
                exclude_merges: true,
                exclude_bots: true,
            })
            .await
            .expect("scan repo");

        assert_eq!(result.commits.len(), 2);
        assert_eq!(result.scanned_branches, 2);
        assert!(result.commits.iter().any(|commit| commit.source == "main"));
        assert!(result
            .commits
            .iter()
            .any(|commit| commit.source == "feature/report"));
        assert!(!result
            .commits
            .iter()
            .any(|commit| commit.subject.contains("outside")));
        assert!(!result
            .commits
            .iter()
            .any(|commit| commit.subject.contains("stash-only")));
        let _ = fs::remove_dir_all(&base);
    }

    #[tokio::test]
    async fn scans_multiple_repos_into_one_evidence_set() {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|value| value.as_nanos())
            .unwrap_or(0);
        let base = std::env::temp_dir().join(format!(
            "yebian-weekpane-multi-{}-{stamp}",
            std::process::id()
        ));

        fn make_repo(repo: &Path, name: &str, email: &str, subject: &str, date: &str) {
            fs::create_dir_all(repo).expect("create repo");
            let run = |args: &[&str]| {
                let output = std::process::Command::new("git")
                    .args(args)
                    .current_dir(repo)
                    .env("GIT_AUTHOR_DATE", date)
                    .env("GIT_COMMITTER_DATE", date)
                    .output()
                    .expect("run git");
                assert!(
                    output.status.success(),
                    "git {:?} failed: {}",
                    args,
                    String::from_utf8_lossy(&output.stderr)
                );
            };
            run(&["init", "-b", "main"]);
            run(&["config", "user.email", email]);
            run(&["config", "user.name", name]);
            fs::write(repo.join("README.md"), subject).expect("write file");
            run(&["add", "README.md"]);
            run(&["commit", "-m", subject]);
        }

        let alpha = base.join("alpha");
        let beta = base.join("beta");
        make_repo(
            &alpha,
            "Ada",
            "ada@example.test",
            "feat: alpha",
            "2026-12-01T10:00:00+08:00",
        );
        make_repo(
            &beta,
            "Lin",
            "lin@example.test",
            "feat: beta",
            "2026-12-02T10:00:00+08:00",
        );

        let service = WeekPaneService::open(base.join("state"));
        let result = service
            .scan(ScanParams {
                paths: vec![
                    alpha.to_string_lossy().to_string(),
                    beta.to_string_lossy().to_string(),
                ],
                path: alpha.to_string_lossy().to_string(),
                since: "2026-11-30T00:00:00+08:00".into(),
                until: "2026-12-06T23:59:59+08:00".into(),
                author: String::new(),
                exclude_merges: true,
                exclude_bots: true,
            })
            .await
            .expect("scan both repos");

        assert_eq!(result.repos.len(), 2);
        assert_eq!(result.name, "alpha + beta");
        assert_eq!(result.scanned_branches, 2);
        assert_eq!(result.commits.len(), 2);
        assert_eq!(result.authors.len(), 2);
        assert!(result.commits.iter().any(|commit| commit.repo == "alpha"));
        assert!(result.commits.iter().any(|commit| commit.repo == "beta"));
        assert!(result
            .commits
            .iter()
            .all(|commit| commit.key == commit_key(&commit.repo_path, &commit.hash)));
        let excluded = result.commits[0].key.clone();
        assert_eq!(
            result
                .commits
                .iter()
                .filter(|commit| commit.key != excluded)
                .count(),
            1
        );
        let _ = fs::remove_dir_all(&base);
    }
}
