//! GitPane's host side. The plugin UI is a sandboxed iframe; it never gets
//! Tauri IPC or a filesystem path directly. This service owns a small,
//! device-local repository registry and executes a fixed set of git commands
//! with argument arrays, timeouts and bounded output.

use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Mutex;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::process::Command;

const MAX_REPOS: usize = 40;
const MAX_OUTPUT_BYTES: usize = 4 * 1024 * 1024;
const MAX_DIFF_CHARS: usize = 420_000;
const MAX_TEXT_BYTES: u64 = 600_000;
const MAX_TEXT_LINES: usize = 4_000;
const MAX_MESSAGE_CHARS: usize = 8_000;
const MAX_PATH_CHARS: usize = 4_096;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RepoEntry {
    pub id: String,
    pub name: String,
    pub path: String,
    #[serde(default)]
    pub added_at: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RepoSummary {
    pub id: String,
    pub name: String,
    pub path: String,
    pub branch: String,
    pub head: String,
    pub upstream: String,
    pub ahead: u32,
    pub behind: u32,
    pub staged: u32,
    pub unstaged: u32,
    pub untracked: u32,
    pub changed: u32,
    pub detached: bool,
    pub error: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RepoStatus {
    pub id: String,
    pub name: String,
    pub path: String,
    pub branch: String,
    pub head: String,
    pub upstream: String,
    pub ahead: u32,
    pub behind: u32,
    pub staged: u32,
    pub unstaged: u32,
    pub untracked: u32,
    pub changed: u32,
    pub detached: bool,
    pub error: String,
    pub files: Vec<FileChange>,
    pub operation: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileChange {
    pub path: String,
    pub orig_path: String,
    pub index: String,
    pub worktree: String,
    pub untracked: bool,
    pub conflicted: bool,
    pub kind: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GitCommit {
    pub hash: String,
    pub short_hash: String,
    pub parents: Vec<String>,
    pub author: String,
    pub email: String,
    pub time: i64,
    pub refs: Vec<String>,
    pub subject: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GitBranch {
    pub name: String,
    pub full: String,
    pub kind: String,
    pub current: bool,
    pub upstream: String,
    pub remote: String,
    pub short_hash: String,
    pub commit_date: i64,
    pub author: String,
    pub subject: String,
    pub ahead: u32,
    pub behind: u32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GitDiff {
    pub path: String,
    pub staged: bool,
    pub patch: String,
    pub binary: bool,
    pub truncated: bool,
    pub old_text: String,
    pub new_text: String,
    pub full_text: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CommitFile {
    pub path: String,
    pub orig_path: String,
    pub status: String,
    pub kind: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionResult {
    pub ok: bool,
    pub output: String,
    pub code: i32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct Registry {
    #[serde(default)]
    repos: Vec<RepoEntry>,
}

pub struct GitPaneService {
    root: PathBuf,
    state: Mutex<Registry>,
    commands: Mutex<Vec<String>>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PathParams {
    path: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct IdParams {
    id: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PathsParams {
    id: String,
    paths: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CommitParams {
    id: String,
    message: String,
    #[serde(default)]
    all: bool,
    #[serde(default)]
    amend: bool,
    #[serde(default)]
    no_verify: bool,
    #[serde(default)]
    signoff: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct FetchParams {
    id: String,
    remote: Option<String>,
    #[serde(default)]
    prune: bool,
    #[serde(default)]
    all: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PullParams {
    id: String,
    remote: Option<String>,
    branch: Option<String>,
    #[serde(default)]
    rebase: bool,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct GitActionParams {
    #[serde(default)]
    id: String,
    #[serde(default)]
    op: String,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    target: Option<String>,
    #[serde(default)]
    remote: Option<String>,
    #[serde(default)]
    message: Option<String>,
    #[serde(default)]
    force: bool,
    #[serde(default)]
    rebase: bool,
    #[serde(default)]
    prune: bool,
    #[serde(default)]
    include_untracked: bool,
    #[serde(default)]
    staged: bool,
    #[serde(default)]
    index: Option<usize>,
    #[serde(default)]
    paths: Vec<String>,
    #[serde(default)]
    untracked: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct DiffParams {
    id: String,
    path: String,
    staged: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CommitFilesParams {
    id: String,
    hash: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CommitDiffParams {
    id: String,
    hash: String,
    path: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct LogParams {
    id: String,
    limit: Option<usize>,
}

#[derive(Debug)]
struct ParsedStatus {
    branch: String,
    head: String,
    upstream: String,
    has_ab: bool,
    ahead: u32,
    behind: u32,
    detached: bool,
    files: Vec<FileChange>,
}

impl GitPaneService {
    pub fn open(root: PathBuf) -> Self {
        let _ = fs::create_dir_all(&root);
        let state = fs::read_to_string(root.join("repos.json"))
            .ok()
            .and_then(|text| serde_json::from_str::<Registry>(&text).ok())
            .unwrap_or_default();
        Self {
            root,
            state: Mutex::new(state),
            commands: Mutex::new(Vec::new()),
        }
    }

    pub async fn call(&self, method: &str, params: Value) -> Result<Value, String> {
        match method {
            "listRepos" => encode(self.list_repos()),
            "summary" => encode(self.summaries().await),
            "addRepo" => {
                let input: PathParams = decode(params)?;
                encode(self.add_repo(&input.path).await)
            }
            "removeRepo" => {
                let input: IdParams = decode(params)?;
                encode(self.remove_repo(&input.id))
            }
            "status" => {
                let input: IdParams = decode(params)?;
                encode(self.status(&input.id).await)
            }
            "log" => {
                let input: LogParams = decode(params)?;
                encode(self.log(&input.id, input.limit).await)
            }
            "branches" => {
                let input: IdParams = decode(params)?;
                encode(self.branches(&input.id).await)
            }
            "diff" => {
                let input: DiffParams = decode(params)?;
                encode(self.diff(&input.id, &input.path, input.staged).await)
            }
            "commitFiles" => {
                let input: CommitFilesParams = decode(params)?;
                encode(self.commit_files(&input.id, &input.hash).await)
            }
            "commitDiff" => {
                let input: CommitDiffParams = decode(params)?;
                encode(self.commit_diff(&input.id, &input.hash, &input.path).await)
            }
            "stage" => {
                let input: PathsParams = decode(params)?;
                encode(self.stage(&input.id, &input.paths).await)
            }
            "unstage" => {
                let input: PathsParams = decode(params)?;
                encode(self.unstage(&input.id, &input.paths).await)
            }
            "stageAll" => {
                let input: IdParams = decode(params)?;
                encode(self.stage_all(&input.id).await)
            }
            "unstageAll" => {
                let input: IdParams = decode(params)?;
                encode(self.unstage_all(&input.id).await)
            }
            "commit" => {
                let input: CommitParams = decode(params)?;
                encode(self.commit_with(&input).await)
            }
            "fetch" => {
                let input: FetchParams = decode(params)?;
                encode(
                    self.fetch(&input.id, input.remote.as_deref(), input.prune, input.all)
                        .await,
                )
            }
            "pull" => {
                let input: PullParams = decode(params)?;
                let remote = input
                    .remote
                    .as_deref()
                    .map(str::trim)
                    .filter(|value| !value.is_empty());
                let branch = input
                    .branch
                    .as_deref()
                    .map(str::trim)
                    .filter(|value| !value.is_empty());
                match (remote, branch) {
                    (Some(remote), Some(branch)) => {
                        encode(self.pull_from(&input.id, remote, branch).await)
                    }
                    (None, None) => encode(self.pull_upstream_with(&input.id, input.rebase).await),
                    _ => Err("远端和分支需要同时指定".into()),
                }
            }
            "gitAction" => {
                let input: GitActionParams = decode(params)?;
                encode(self.git_action(&input).await)
            }
            "gitOutput" => encode(Ok(self.git_output())),
            "pickRepoFolder" => Err("请通过宿主选择目录".into()),
            _ => Err(format!("不支持的 GitPane 操作：{method}")),
        }
    }

    pub fn list_repos(&self) -> Result<Vec<RepoEntry>, String> {
        let state = self.state.lock().map_err(|_| "仓库注册表锁损坏")?;
        Ok(state.repos.clone())
    }

    pub async fn summaries(&self) -> Result<Vec<RepoSummary>, String> {
        let repos = self.list_repos()?;
        let mut out = Vec::with_capacity(repos.len());
        for repo in repos {
            match self.status(&repo.id).await {
                Ok(status) => out.push(summary_from_status(&status)),
                Err(error) => out.push(RepoSummary {
                    id: repo.id,
                    name: repo.name,
                    path: repo.path,
                    branch: String::new(),
                    head: String::new(),
                    upstream: String::new(),
                    ahead: 0,
                    behind: 0,
                    staged: 0,
                    unstaged: 0,
                    untracked: 0,
                    changed: 0,
                    detached: false,
                    error,
                }),
            }
        }
        Ok(out)
    }

    async fn add_repo(&self, raw_path: &str) -> Result<RepoSummary, String> {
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
        let is_worktree = self.git_is_worktree(&root).await?;
        if !is_worktree {
            return Err("这个目录不是 Git 工作区（裸仓库请使用工作副本）".into());
        }
        let canonical_root =
            fs::canonicalize(&root).map_err(|error| format!("无法读取仓库根目录：{error}"))?;
        let path = canonical_root.to_string_lossy().to_string();
        let id = fnv1a(&path.to_lowercase());
        let name = canonical_root
            .file_name()
            .and_then(|value| value.to_str())
            .filter(|value| !value.is_empty())
            .unwrap_or("repo")
            .to_string();

        let existing = {
            let state = self.state.lock().map_err(|_| "仓库注册表锁损坏")?;
            state
                .repos
                .iter()
                .find(|repo| repo.id == id || repo.path.eq_ignore_ascii_case(&path))
                .map(|repo| repo.id.clone())
        };
        if let Some(existing_id) = existing {
            let status = self.status(&existing_id).await?;
            return Ok(summary_from_status(&status));
        }
        {
            let mut state = self.state.lock().map_err(|_| "仓库注册表锁损坏")?;
            if state.repos.len() >= MAX_REPOS {
                return Err(format!("最多添加 {MAX_REPOS} 个仓库"));
            }
            state.repos.push(RepoEntry {
                id: id.clone(),
                name,
                path,
                added_at: now_seconds(),
            });
            self.save(&state)?;
        }
        let status = self.status(&id).await?;
        Ok(summary_from_status(&status))
    }

    fn remove_repo(&self, id: &str) -> Result<bool, String> {
        let mut state = self.state.lock().map_err(|_| "仓库注册表锁损坏")?;
        let before = state.repos.len();
        state.repos.retain(|repo| repo.id != id);
        if state.repos.len() == before {
            return Ok(false);
        }
        self.save(&state)?;
        Ok(true)
    }

    fn save(&self, state: &Registry) -> Result<(), String> {
        let text = serde_json::to_string_pretty(state).map_err(|error| error.to_string())?;
        fs::create_dir_all(&self.root)
            .map_err(|error| format!("无法创建 GitPane 目录：{error}"))?;
        fs::write(self.root.join("repos.json"), text)
            .map_err(|error| format!("无法保存仓库列表：{error}"))
    }

    fn repo(&self, id: &str) -> Result<RepoEntry, String> {
        let state = self.state.lock().map_err(|_| "仓库注册表锁损坏")?;
        state
            .repos
            .iter()
            .find(|repo| repo.id == id)
            .cloned()
            .ok_or_else(|| "仓库不在 GitPane 列表中".to_string())
    }
}

fn parse_status_output(bytes: &[u8]) -> ParsedStatus {
    let text = String::from_utf8_lossy(bytes);
    let mut tokens = text.split('\0');
    let mut parsed = ParsedStatus {
        branch: String::new(),
        head: String::new(),
        upstream: String::new(),
        has_ab: false,
        ahead: 0,
        behind: 0,
        detached: false,
        files: Vec::new(),
    };

    while let Some(raw) = tokens.next() {
        let record = raw.trim_end_matches('\n');
        if record.is_empty() {
            continue;
        }
        if let Some(header) = record.strip_prefix("# ") {
            if let Some(value) = header.strip_prefix("branch.oid ") {
                parsed.head = if value == "(initial)" {
                    String::new()
                } else {
                    value.to_string()
                };
            } else if let Some(value) = header.strip_prefix("branch.head ") {
                parsed.detached = value == "(detached)";
                parsed.branch = value.to_string();
            } else if let Some(value) = header.strip_prefix("branch.upstream ") {
                parsed.upstream = value.to_string();
            } else if let Some(value) = header.strip_prefix("branch.ab ") {
                parsed.has_ab = true;
                for part in value.split_whitespace() {
                    if let Some(count) = part.strip_prefix('+') {
                        parsed.ahead = count.parse().unwrap_or(0);
                    } else if let Some(count) = part.strip_prefix('-') {
                        parsed.behind = count.parse().unwrap_or(0);
                    }
                }
            }
            continue;
        }
        if let Some(path) = record.strip_prefix("? ") {
            parsed.files.push(FileChange {
                path: path.to_string(),
                orig_path: String::new(),
                index: ".".into(),
                worktree: "?".into(),
                untracked: true,
                conflicted: false,
                kind: "untracked".into(),
            });
            continue;
        }
        if record.starts_with("! ") {
            continue;
        }
        if record.starts_with("1 ") {
            let fields: Vec<&str> = record.splitn(9, ' ').collect();
            if fields.len() == 9 {
                let (index, worktree) = split_xy(fields[1]);
                parsed.files.push(FileChange {
                    path: fields[8].to_string(),
                    orig_path: String::new(),
                    index: index.to_string(),
                    worktree: worktree.to_string(),
                    untracked: false,
                    conflicted: false,
                    kind: change_kind(index, worktree, false, false).into(),
                });
            }
            continue;
        }
        if record.starts_with("2 ") {
            let fields: Vec<&str> = record.splitn(10, ' ').collect();
            if fields.len() == 10 {
                let (index, worktree) = split_xy(fields[1]);
                let orig_path = tokens
                    .next()
                    .unwrap_or("")
                    .trim_end_matches('\n')
                    .to_string();
                parsed.files.push(FileChange {
                    path: fields[9].to_string(),
                    orig_path,
                    index: index.to_string(),
                    worktree: worktree.to_string(),
                    untracked: false,
                    conflicted: false,
                    kind: change_kind(index, worktree, false, false).into(),
                });
            }
            continue;
        }
        if record.starts_with("u ") {
            let fields: Vec<&str> = record.splitn(11, ' ').collect();
            if fields.len() == 11 {
                let (index, worktree) = split_xy(fields[1]);
                parsed.files.push(FileChange {
                    path: fields[10].to_string(),
                    orig_path: String::new(),
                    index: index.to_string(),
                    worktree: worktree.to_string(),
                    untracked: false,
                    conflicted: true,
                    kind: "conflicted".into(),
                });
            }
        }
    }
    parsed
}

fn split_xy(value: &str) -> (&str, &str) {
    if value.len() >= 2 {
        (&value[0..1], &value[1..2])
    } else {
        (".", ".")
    }
}

fn parse_ahead_behind(bytes: &[u8]) -> Option<(u32, u32)> {
    let text = String::from_utf8_lossy(bytes);
    let mut parts = text.split_whitespace();
    let ahead = parts.next()?.parse().ok()?;
    let behind = parts.next()?.parse().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some((ahead, behind))
}

fn change_kind(index: &str, worktree: &str, untracked: bool, conflicted: bool) -> &'static str {
    if conflicted {
        return "conflicted";
    }
    if untracked {
        return "untracked";
    }
    let code = if !worktree.is_empty() && worktree != "." {
        worktree
    } else {
        index
    };
    match code {
        "M" => "modified",
        "A" => "added",
        "D" => "deleted",
        "R" => "renamed",
        "C" => "copied",
        "T" => "typechange",
        "U" => "conflicted",
        _ => "unknown",
    }
}

fn parse_log_output(bytes: &[u8]) -> Vec<GitCommit> {
    let text = String::from_utf8_lossy(bytes);
    let mut commits = Vec::new();
    for raw in text.split('\u{1e}') {
        let record = raw.trim_matches('\n');
        if record.is_empty() {
            continue;
        }
        let fields: Vec<&str> = record.split('\u{1f}').collect();
        if fields.len() < 8 {
            continue;
        }
        let refs = fields[6]
            .split(", ")
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(ToOwned::to_owned)
            .collect();
        commits.push(GitCommit {
            hash: fields[0].to_string(),
            short_hash: fields[1].to_string(),
            parents: fields[2]
                .split_whitespace()
                .map(ToOwned::to_owned)
                .collect(),
            author: fields[3].to_string(),
            email: fields[4].to_string(),
            time: fields[5].parse().unwrap_or(0),
            refs,
            subject: fields[7].to_string(),
        });
    }
    commits
}

fn parse_branch_output(bytes: &[u8]) -> Vec<GitBranch> {
    let text = String::from_utf8_lossy(bytes);
    let mut branches = Vec::new();
    for line in text.lines() {
        let fields: Vec<&str> = line.split('\t').collect();
        if fields.len() < 4 {
            continue;
        }
        let full = fields[0].trim();
        let short = fields[1].trim();
        // `%(refname:short)` of `refs/remotes/origin/HEAD` is just `origin`,
        // so the `/HEAD` suffix alone does not catch the symbolic ref. Check
        // the full refname too, otherwise the branch picker offers a fake
        // `origin` branch that `git checkout origin` cannot use as a branch.
        if short.is_empty() || short.ends_with("/HEAD") || full.ends_with("/HEAD") {
            continue;
        }
        let kind = if full.starts_with("refs/heads/") {
            "local"
        } else if full.starts_with("refs/remotes/") {
            "remote"
        } else if full.starts_with("refs/tags/") {
            "tag"
        } else {
            continue;
        };
        let remote = if kind == "remote" {
            short
                .split_once('/')
                .map(|(value, _)| value)
                .unwrap_or("")
                .to_string()
        } else {
            String::new()
        };
        let field = |index: usize| fields.get(index).map(|value| value.trim()).unwrap_or("");
        // Annotated tags expose the tag object in the plain fields and the
        // tagged commit in the `*` fields. Prefer the peeled commit, matching
        // VS Code's parseRefs (`*subject`/`*authorname`/`*committerdate` first).
        let peeled_short = field(5);
        let short_hash = if peeled_short.is_empty() {
            field(4)
        } else {
            peeled_short
        };
        let commit_date = field(7)
            .parse::<i64>()
            .ok()
            .filter(|value| *value > 0)
            .or_else(|| field(6).parse::<i64>().ok())
            .unwrap_or(0);
        let author = if field(9).is_empty() { field(8) } else { field(9) };
        let subject = if field(11).is_empty() {
            field(10)
        } else {
            field(11)
        };
        let track = field(12);
        let (ahead, behind) = if kind == "local" && !track.is_empty() && track != "[gone]" {
            let ahead = track
                .split("ahead ")
                .nth(1)
                .and_then(|value| value.split(|ch: char| !ch.is_ascii_digit()).next())
                .and_then(|value| value.parse::<u32>().ok())
                .unwrap_or(0);
            let behind = track
                .split("behind ")
                .nth(1)
                .and_then(|value| value.split(|ch: char| !ch.is_ascii_digit()).next())
                .and_then(|value| value.parse::<u32>().ok())
                .unwrap_or(0);
            (ahead, behind)
        } else {
            (0, 0)
        };
        branches.push(GitBranch {
            name: short.to_string(),
            full: full.to_string(),
            kind: kind.into(),
            current: fields[3].trim() == "*",
            upstream: fields[2].trim().to_string(),
            remote,
            short_hash: short_hash.to_string(),
            commit_date,
            author: author.to_string(),
            subject: subject.to_string(),
            ahead,
            behind,
        });
    }
    fn kind_rank(kind: &str) -> u8 {
        match kind {
            "local" => 0,
            "remote" => 1,
            "tag" => 2,
            _ => 3,
        }
    }
    branches.sort_by(|left, right| {
        (kind_rank(&left.kind), left.name.to_lowercase())
            .cmp(&(kind_rank(&right.kind), right.name.to_lowercase()))
    });
    branches
}

fn detect_operation(root: &Path) -> String {
    let Some(git_dir) = resolve_git_dir(root) else {
        return String::new();
    };
    if git_dir.join("MERGE_HEAD").is_file() {
        return "merge".into();
    }
    if git_dir.join("rebase-merge").is_dir() || git_dir.join("rebase-apply").is_dir() {
        return "rebase".into();
    }
    if git_dir.join("CHERRY_PICK_HEAD").is_file() {
        return "cherry-pick".into();
    }
    if git_dir.join("REVERT_HEAD").is_file() {
        return "revert".into();
    }
    if git_dir.join("BISECT_LOG").is_file() {
        return "bisect".into();
    }
    String::new()
}

fn resolve_git_dir(root: &Path) -> Option<PathBuf> {
    let dot_git = root.join(".git");
    if dot_git.is_dir() {
        return fs::canonicalize(dot_git).ok();
    }
    if !dot_git.is_file() {
        return None;
    }
    let text = fs::read_to_string(&dot_git).ok()?;
    let target = text.trim().strip_prefix("gitdir:")?.trim();
    let path = PathBuf::from(target);
    let path = if path.is_absolute() {
        path
    } else {
        root.join(path)
    };
    fs::canonicalize(path).ok()
}

fn validate_relative_path(path: &str) -> Result<(), String> {
    if path.trim().is_empty() || path.chars().count() > MAX_PATH_CHARS {
        return Err("文件路径为空或过长".into());
    }
    if path
        .chars()
        .any(|ch| ch == '\0' || ch == '\r' || ch == '\n')
    {
        return Err("文件路径包含非法字符".into());
    }
    let candidate = Path::new(path);
    if candidate.is_absolute() {
        return Err("只允许仓库内相对路径".into());
    }
    for component in candidate.components() {
        match component {
            std::path::Component::Normal(_) | std::path::Component::CurDir => {}
            _ => return Err("文件路径不能越过仓库根目录".into()),
        }
    }
    Ok(())
}

fn validate_path_list(paths: &[String]) -> Result<Vec<String>, String> {
    if paths.is_empty() {
        return Err("没有要处理的文件".into());
    }
    if paths.len() > 2_000 {
        return Err("一次选择的文件过多".into());
    }
    let mut out = Vec::with_capacity(paths.len());
    for path in paths {
        validate_relative_path(path)?;
        let normalized = path.trim().replace('\\', "/");
        if !out.contains(&normalized) {
            out.push(normalized);
        }
    }
    Ok(out)
}

fn remove_untracked_path(root: &Path, path: &str) -> Result<(), String> {
    let full = root.join(path);
    let metadata =
        fs::symlink_metadata(&full).map_err(|error| format!("无法读取 {path}：{error}"))?;
    if metadata.is_dir() {
        let canonical_root =
            fs::canonicalize(root).map_err(|error| format!("无法读取仓库根目录：{error}"))?;
        let canonical_full =
            fs::canonicalize(&full).map_err(|error| format!("无法读取 {path}：{error}"))?;
        if !canonical_full.starts_with(&canonical_root) {
            return Err("文件路径不能越过仓库根目录".into());
        }
        fs::remove_dir_all(&full).map_err(|error| format!("无法删除 {path}：{error}"))?;
    } else {
        fs::remove_file(&full).map_err(|error| format!("无法删除 {path}：{error}"))?;
    }
    Ok(())
}

fn ignore_pattern(root: &Path, path: &str) -> String {
    let normalized = path.replace('\\', "/");
    let escaped = normalized.replace('[', "\\[");
    if root.join(path).is_dir() && !escaped.ends_with('/') {
        format!("{escaped}/")
    } else {
        escaped
    }
}

fn validate_hash(hash: &str) -> Result<(), String> {
    let value = hash.trim();
    if value.len() < 4 || value.len() > 64 || !value.chars().all(|ch| ch.is_ascii_hexdigit()) {
        return Err("提交哈希无效".into());
    }
    Ok(())
}

fn required_arg(value: Option<&str>, label: &str) -> Result<String, String> {
    let value = value.map(str::trim).unwrap_or("");
    if value.is_empty() {
        return Err(format!("请填写{label}"));
    }
    if value.chars().any(char::is_control) {
        return Err(format!("{label}包含非法字符"));
    }
    if value.chars().count() > 512 {
        return Err(format!("{label}过长"));
    }
    Ok(value.to_string())
}

fn ensure_git_arg(value: &str, label: &str) -> Result<(), String> {
    if value.starts_with('-') {
        return Err(format!("{label}不能以 - 开头"));
    }
    if value.chars().any(char::is_control) {
        return Err(format!("{label}包含非法字符"));
    }
    Ok(())
}

fn required_ref(value: Option<&str>, label: &str) -> Result<String, String> {
    let value = required_arg(value, label)?;
    ensure_git_arg(&value, label)?;
    Ok(value)
}

fn ensure_path_arg(value: &str) -> Result<(), String> {
    if value.chars().count() > MAX_PATH_CHARS {
        return Err("路径过长".into());
    }
    if value.chars().any(char::is_control) {
        return Err("路径包含非法字符".into());
    }
    Ok(())
}

fn stash_ref(index: Option<usize>) -> Result<String, String> {
    let index = index.unwrap_or(0);
    if index > 9_999 {
        return Err("储藏序号不合法".into());
    }
    Ok(format!("stash@{{{index}}}"))
}

fn commit_file_kind(letter: char) -> &'static str {
    match letter {
        'A' => "added",
        'M' => "modified",
        'D' => "deleted",
        'R' => "renamed",
        'C' => "copied",
        'T' => "typechange",
        'U' => "conflicted",
        _ => "unknown",
    }
}

fn parse_commit_files(bytes: &[u8]) -> Vec<CommitFile> {
    let text = String::from_utf8_lossy(bytes);
    let mut parts = text.split('\u{0}').filter(|part| !part.is_empty());
    let mut files = Vec::new();
    while let Some(raw) = parts.next() {
        let code = raw.trim();
        if code.is_empty() {
            continue;
        }
        let letter = code.chars().next().unwrap_or('?');
        let (path, orig_path) = if letter == 'R' || letter == 'C' {
            let from = parts.next().unwrap_or_default().to_string();
            let to = parts.next().unwrap_or_default().to_string();
            (to, from)
        } else {
            (parts.next().unwrap_or_default().to_string(), String::new())
        };
        if path.is_empty() {
            continue;
        }
        files.push(CommitFile {
            path,
            orig_path,
            status: letter.to_string(),
            kind: commit_file_kind(letter).to_string(),
        });
    }
    files
}

fn synthetic_file_diff(root: &Path, path: &str) -> Option<(String, bool, bool)> {
    let full = root.join(path);
    let metadata = fs::symlink_metadata(&full).ok()?;
    let header = format!(
        "diff --git a/{path} b/{path}\nnew file mode 100644\n--- /dev/null\n+++ b/{path}\n"
    );
    if metadata.file_type().is_symlink() {
        let target = fs::read_link(&full).ok()?;
        let line = target.to_string_lossy();
        return Some((format!("{header}@@ -0,0 +1,1 @@\n+{line}\n"), false, false));
    }
    if !metadata.is_file() {
        return None;
    }
    let limit: u64 = 1024 * 1024;
    let file = fs::File::open(&full).ok()?;
    let mut bytes = Vec::new();
    file.take(limit).read_to_end(&mut bytes).ok()?;
    let binary = bytes.iter().take(8_000).any(|byte| *byte == 0);
    if binary {
        return Some((String::new(), true, metadata.len() > limit));
    }
    let text = String::from_utf8_lossy(&bytes).replace("\r\n", "\n");
    let lines: Vec<&str> = text.split('\n').collect();
    let body = lines
        .iter()
        .map(|line| format!("+{line}"))
        .collect::<Vec<_>>()
        .join("\n");
    Some((
        format!("{header}@@ -0,0 +1,{} @@\n{body}\n", lines.len()),
        false,
        metadata.len() > limit,
    ))
}

fn chars_len(text: &str) -> usize {
    text.chars().count()
}

fn bounded_text(text: String) -> Option<String> {
    if text.len() > MAX_TEXT_BYTES as usize {
        return None;
    }
    if text.lines().count() > MAX_TEXT_LINES {
        return None;
    }
    Some(text)
}

fn read_worktree_text(root: &Path, path: &str) -> Option<String> {
    let full = root.join(path);
    let metadata = fs::metadata(&full).ok()?;
    if !metadata.is_file() || metadata.len() > MAX_TEXT_BYTES {
        return None;
    }
    let bytes = fs::read(&full).ok()?;
    if bytes.iter().take(8_000).any(|byte| *byte == 0) {
        return None;
    }
    bounded_text(String::from_utf8_lossy(&bytes).replace("\r\n", "\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_porcelain_v2_with_rename_and_untracked() {
        let raw = b"# branch.oid abcdef0123456789\0# branch.head main\0# branch.upstream origin/main\0# branch.ab +2 -1\01 .M N... 100644 100644 100644 aaa bbb src/main.rs\02 R. N... 100644 100644 100644 ccc ddd R100 renamed.txt\0old name.txt\0? notes/new.md\0";
        let parsed = parse_status_output(raw);
        assert_eq!(parsed.branch, "main");
        assert_eq!(parsed.upstream, "origin/main");
        assert!(parsed.has_ab);
        assert_eq!(parsed.ahead, 2);
        assert_eq!(parsed.behind, 1);
        assert_eq!(parsed.files.len(), 3);
        assert_eq!(parsed.files[0].kind, "modified");
        assert_eq!(parsed.files[0].index, ".");
        assert_eq!(parsed.files[0].worktree, "M");
        assert_eq!(parsed.files[1].kind, "renamed");
        assert_eq!(parsed.files[1].path, "renamed.txt");
        assert_eq!(parsed.files[1].orig_path, "old name.txt");
        assert!(parsed.files[2].untracked);
        assert_eq!(parsed.files[2].index, ".");
    }

    #[test]
    fn parses_rev_list_ahead_behind_counts() {
        assert_eq!(parse_ahead_behind(b"3\t1\n"), Some((3, 1)));
        assert_eq!(parse_ahead_behind(b"0 4"), Some((0, 4)));
        assert_eq!(parse_ahead_behind(b""), None);
        assert_eq!(parse_ahead_behind(b"1"), None);
        assert_eq!(parse_ahead_behind(b"1\t2\t3"), None);
    }

    #[test]
    fn status_marks_branch_ab_only_when_present() {
        let without = parse_status_output(b"# branch.oid abcdef\0# branch.head feature\0");
        assert!(!without.has_ab);
        assert_eq!(without.ahead, 0);
        assert_eq!(without.behind, 0);
    }

    #[test]
    fn parses_log_field_and_record_separators() {
        let raw = b"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\0";
        let _ = raw;
        let text = "abcdef0123456789\u{1f}abcdef0\u{1f}1111111 2222222\u{1f}Alice\u{1f}a@example.com\u{1f}1700000000\u{1f}HEAD -> main, origin/main\u{1f}feat: parser\u{1e}\n";
        let commits = parse_log_output(text.as_bytes());
        assert_eq!(commits.len(), 1);
        assert_eq!(commits[0].short_hash, "abcdef0");
        assert_eq!(commits[0].parents.len(), 2);
        assert_eq!(commits[0].refs, vec!["HEAD -> main", "origin/main"]);
        assert_eq!(commits[0].subject, "feat: parser");
    }

    #[test]
    fn branch_list_skips_symbolic_remote_head() {
        let raw = b"refs/heads/main\tmain\torigin/main\t*\nrefs/remotes/origin/HEAD\torigin\t\t \nrefs/remotes/origin/main\torigin/main\t\t \n";
        let branches = parse_branch_output(raw);
        assert_eq!(branches.len(), 2);
        assert!(
            branches
                .iter()
                .all(|branch| !branch.full.ends_with("/HEAD"))
        );
        assert!(!branches.iter().any(|branch| branch.name == "origin"));
    }

    #[test]
    fn branch_list_parses_details_tags_and_tracking() {
        let raw = concat!(
            "refs/tags/v1.0\tv1.0\t\t \ttagobj1\tcommit7\t1600000000\t1700000000\t",
            "Tagger\tAuthor\ttag subject\tcommit subject\t\n",
            "refs/remotes/origin/dev\torigin/dev\t\t \tdef5678\t\t1690000000\t\t",
            "Remote Author\t\tremote subject\t\t\n",
            "refs/heads/main\tmain\torigin/main\t*\tabc1234\t\t1695000000\t\t",
            "Ada\t\tfeat: local\t\t[ahead 2, behind 1]\n"
        );
        let branches = parse_branch_output(raw.as_bytes());
        assert_eq!(branches.len(), 3);
        assert_eq!(branches[0].kind, "local");
        assert!(branches[0].current);
        assert_eq!(branches[0].short_hash, "abc1234");
        assert_eq!(branches[0].commit_date, 1695000000);
        assert_eq!(branches[0].author, "Ada");
        assert_eq!(branches[0].subject, "feat: local");
        assert_eq!((branches[0].ahead, branches[0].behind), (2, 1));

        assert_eq!(branches[1].kind, "remote");
        assert_eq!(branches[1].short_hash, "def5678");
        assert_eq!(branches[1].author, "Remote Author");
        assert_eq!(branches[1].subject, "remote subject");

        let tag = &branches[2];
        assert_eq!(tag.kind, "tag");
        assert_eq!(tag.full, "refs/tags/v1.0");
        assert_eq!(tag.short_hash, "commit7");
        assert_eq!(tag.commit_date, 1700000000);
        assert_eq!(tag.author, "Author");
        assert_eq!(tag.subject, "commit subject");
        assert_eq!((tag.ahead, tag.behind), (0, 0));
    }

    #[test]
    fn parses_commit_file_list_with_renames() {
        let raw = b"M\0src/app.txt\0R100\0old.txt\0new.txt\0A\0notes.md\0";
        let files = parse_commit_files(raw);
        assert_eq!(files.len(), 3);
        assert_eq!(files[0].path, "src/app.txt");
        assert_eq!(files[0].kind, "modified");
        assert_eq!(files[0].status, "M");
        assert_eq!(files[1].path, "new.txt");
        assert_eq!(files[1].orig_path, "old.txt");
        assert_eq!(files[1].kind, "renamed");
        assert_eq!(files[2].kind, "added");
    }

    #[test]
    fn rejects_paths_outside_the_repository() {
        assert!(validate_relative_path("src/main.rs").is_ok());
        assert!(validate_relative_path("docs/中文.md").is_ok());
        assert!(validate_relative_path("../secrets.txt").is_err());
        assert!(validate_relative_path("C:/Windows/win.ini").is_err());
        assert!(validate_relative_path("/etc/passwd").is_err());
    }

    #[test]
    fn fnv_id_is_stable() {
        assert_eq!(fnv1a("d:/develop/yebian"), fnv1a("d:/develop/yebian"));
        assert_ne!(fnv1a("d:/develop/yebian"), fnv1a("d:/develop/gitpane"));
    }

    #[tokio::test]
    async fn pull_upstream_fast_forwards_from_tracking_branch() {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|value| value.as_nanos())
            .unwrap_or(0);
        let base = std::env::temp_dir().join(format!(
            "yebian-gitpane-pull-{}-{stamp}",
            std::process::id()
        ));
        let seed = base.join("seed");
        let work = base.join("work");
        let other = base.join("other");
        fs::create_dir_all(&base).expect("create test root");

        let run = |dir: &Path, args: &[&str]| {
            let output = std::process::Command::new("git")
                .args(args)
                .current_dir(dir)
                .output()
                .expect("run git");
            assert!(
                output.status.success(),
                "git {:?} failed: {}",
                args,
                String::from_utf8_lossy(&output.stderr)
            );
            output
        };
        let configure = |dir: &Path| {
            run(dir, &["config", "user.email", "gitpane@example.test"]);
            run(dir, &["config", "user.name", "GitPane Test"]);
            run(dir, &["config", "pull.rebase", "false"]);
        };

        run(&base, &["init", "--bare", "-b", "main", "remote.git"]);
        run(&base, &["clone", "remote.git", "seed"]);
        configure(&seed);
        fs::write(seed.join("README.md"), "initial\n").expect("seed file");
        run(&seed, &["add", "README.md"]);
        run(&seed, &["commit", "-m", "initial"]);
        run(&seed, &["push", "-u", "origin", "main"]);

        run(&base, &["clone", "remote.git", "work"]);
        run(&base, &["clone", "remote.git", "other"]);
        configure(&work);
        configure(&other);
        fs::write(other.join("README.md"), "remote update\n").expect("remote file");
        run(&other, &["add", "README.md"]);
        run(&other, &["commit", "-m", "remote update"]);
        run(&other, &["push"]);

        let registry = serde_json::json!({
            "repos": [{
                "id": "repo",
                "name": "repo",
                "path": work.to_string_lossy(),
                "addedAt": 0
            }]
        });
        fs::write(base.join("repos.json"), registry.to_string()).expect("registry");

        let service = GitPaneService::open(base.clone());
        let result = service.pull_upstream("repo").await.expect("pull upstream");
        assert!(result.ok, "pull failed: {}", result.output);
        assert!(
            fs::read_to_string(work.join("README.md"))
                .expect("work file")
                .contains("remote update")
        );
        let _ = fs::remove_dir_all(&base);
    }

    #[tokio::test]
    async fn status_reports_unpushed_commits_without_upstream() {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|value| value.as_nanos())
            .unwrap_or(0);
        let base = std::env::temp_dir().join(format!(
            "yebian-gitpane-ahead-{}-{stamp}",
            std::process::id()
        ));
        fs::create_dir_all(&base).expect("create test root");
        let seed = base.join("seed");
        let work = base.join("work");
        let run = |dir: &Path, args: &[&str]| {
            let output = std::process::Command::new("git")
                .args(args)
                .current_dir(dir)
                .output()
                .expect("run git");
            assert!(
                output.status.success(),
                "git {:?} failed: {}",
                args,
                String::from_utf8_lossy(&output.stderr)
            );
            output
        };
        let configure = |dir: &Path| {
            run(dir, &["config", "user.email", "gitpane@example.test"]);
            run(dir, &["config", "user.name", "GitPane Test"]);
        };

        run(&base, &["init", "--bare", "-b", "main", "remote.git"]);
        run(&base, &["clone", "remote.git", "seed"]);
        configure(&seed);
        fs::write(seed.join("README.md"), "initial\n").expect("seed file");
        run(&seed, &["add", "README.md"]);
        run(&seed, &["commit", "-m", "initial"]);
        run(&seed, &["push", "-u", "origin", "main"]);

        run(&base, &["clone", "remote.git", "work"]);
        configure(&work);
        fs::write(work.join("local.txt"), "local commit\n").expect("local file");
        run(&work, &["add", "local.txt"]);
        run(&work, &["commit", "-m", "local commit"]);

        let standalone = base.join("standalone");
        run(&base, &["init", "-b", "main", "standalone"]);
        configure(&standalone);
        fs::write(standalone.join("notes.txt"), "local repo\n").expect("standalone file");
        run(&standalone, &["add", "notes.txt"]);
        run(&standalone, &["commit", "-m", "standalone commit"]);

        let registry = serde_json::json!({
            "repos": [
                {
                    "id": "repo",
                    "name": "repo",
                    "path": work.to_string_lossy(),
                    "addedAt": 0
                },
                {
                    "id": "standalone",
                    "name": "standalone",
                    "path": standalone.to_string_lossy(),
                    "addedAt": 0
                }
            ]
        });
        fs::write(base.join("repos.json"), registry.to_string()).expect("registry");
        let service = GitPaneService::open(base.clone());

        let tracked = service.status("repo").await.expect("status with upstream");
        assert_eq!(tracked.upstream, "origin/main");
        assert_eq!(tracked.ahead, 1);
        assert_eq!(tracked.behind, 0);

        run(&work, &["branch", "--unset-upstream"]);
        let untracked = service
            .status("repo")
            .await
            .expect("status without upstream");
        assert_eq!(untracked.upstream, "");
        assert_eq!(
            untracked.ahead, 1,
            "local commits must still count as unpushed"
        );
        assert_eq!(untracked.behind, 0);

        run(&work, &["checkout", "-b", "local-only", "origin/main"]);
        fs::write(work.join("branch.txt"), "branch commit\n").expect("branch file");
        run(&work, &["add", "branch.txt"]);
        run(&work, &["commit", "-m", "branch commit"]);
        let local_only = service
            .status("repo")
            .await
            .expect("status on local-only branch");
        assert_eq!(local_only.branch, "local-only");
        assert_eq!(local_only.ahead, 1);
        assert_eq!(local_only.behind, 0);

        let no_remote = service
            .status("standalone")
            .await
            .expect("status without any remote");
        assert_eq!(no_remote.upstream, "");
        assert_eq!(no_remote.ahead, 1, "commits without a remote are unpushed");
        assert_eq!(no_remote.behind, 0);

        let _ = fs::remove_dir_all(&base);
    }

    #[tokio::test]
    async fn diff_exposes_both_sides_for_side_by_side_view() {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|value| value.as_nanos())
            .unwrap_or(0);
        let base = std::env::temp_dir().join(format!(
            "yebian-gitpane-split-{}-{stamp}",
            std::process::id()
        ));
        fs::create_dir_all(&base).expect("create test root");
        let work = base.join("repo");
        let run = |dir: &Path, args: &[&str]| {
            let output = std::process::Command::new("git")
                .args(args)
                .current_dir(dir)
                .output()
                .expect("run git");
            assert!(
                output.status.success(),
                "git {:?} failed: {}",
                args,
                String::from_utf8_lossy(&output.stderr)
            );
            output
        };
        run(&base, &["init", "-b", "main", "repo"]);
        run(&work, &["config", "user.email", "gitpane@example.test"]);
        run(&work, &["config", "user.name", "GitPane Test"]);
        fs::create_dir_all(work.join("src")).expect("create src");
        fs::write(
            work.join("src/site.css"),
            ".panel {\n  display: flex;\n  gap: 8px;\n}\n",
        )
        .expect("seed css");
        run(&work, &["add", "."]);
        run(&work, &["commit", "-m", "initial"]);
        fs::write(
            work.join("src/site.css"),
            ".panel {\n  display: flex;\n  gap: 6px;\n}\n",
        )
        .expect("edit css");

        let registry = serde_json::json!({
            "repos": [{
                "id": "repo",
                "name": "repo",
                "path": work.to_string_lossy(),
                "addedAt": 0
            }]
        });
        fs::write(base.join("repos.json"), registry.to_string()).expect("registry");

        let service = GitPaneService::open(base.clone());
        let unstaged = service
            .diff("repo", "src/site.css", false)
            .await
            .expect("unstaged diff");
        assert!(unstaged.full_text, "host did not provide both file sides");
        assert!(unstaged.old_text.contains("gap: 8px"));
        assert!(unstaged.new_text.contains("gap: 6px"));
        assert!(unstaged.patch.contains("-  gap: 8px;"));

        service
            .stage("repo", &["src/site.css".to_string()])
            .await
            .expect("stage css");
        let staged = service
            .diff("repo", "src/site.css", true)
            .await
            .expect("staged diff");
        assert!(staged.full_text, "staged diff lost the full text");
        assert!(staged.old_text.contains("gap: 8px"));
        assert!(staged.new_text.contains("gap: 6px"));
        let _ = fs::remove_dir_all(&base);
    }

    #[tokio::test]
    async fn git_action_discards_paths_and_updates_gitignore() {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|value| value.as_nanos())
            .unwrap_or(0);
        let base = std::env::temp_dir().join(format!(
            "yebian-gitpane-discard-{}-{stamp}",
            std::process::id()
        ));
        fs::create_dir_all(&base).expect("create test root");
        let work = base.join("work");
        let run = |dir: &Path, args: &[&str]| {
            let output = std::process::Command::new("git")
                .args(args)
                .current_dir(dir)
                .output()
                .expect("run git");
            assert!(
                output.status.success(),
                "git {:?} failed: {}",
                args,
                String::from_utf8_lossy(&output.stderr)
            );
            output
        };
        run(&base, &["init", "-b", "main", "work"]);
        run(&work, &["config", "user.email", "gitpane@example.test"]);
        run(&work, &["config", "user.name", "GitPane Test"]);
        fs::write(work.join("tracked.txt"), "initial\n").expect("tracked file");
        run(&work, &["add", "tracked.txt"]);
        run(&work, &["commit", "-m", "initial"]);
        fs::write(work.join("tracked.txt"), "changed\n").expect("modify tracked");
        fs::write(work.join("untracked.txt"), "remove me\n").expect("untracked file");

        let registry = serde_json::json!({
            "repos": [{
                "id": "repo",
                "name": "work",
                "path": work.to_string_lossy(),
                "addedAt": 0
            }]
        });
        fs::write(base.join("repos.json"), registry.to_string()).expect("registry");
        let service = GitPaneService::open(base.clone());

        let discarded_untracked = service
            .git_action(&GitActionParams {
                id: "repo".into(),
                op: "discard".into(),
                paths: vec!["untracked.txt".into()],
                untracked: true,
                ..Default::default()
            })
            .await
            .expect("discard untracked");
        assert!(discarded_untracked.ok, "{}", discarded_untracked.output);
        assert!(!work.join("untracked.txt").exists());

        let discarded_tracked = service
            .git_action(&GitActionParams {
                id: "repo".into(),
                op: "discard".into(),
                paths: vec!["tracked.txt".into()],
                ..Default::default()
            })
            .await
            .expect("discard tracked");
        assert!(discarded_tracked.ok, "{}", discarded_tracked.output);
        assert_eq!(
            fs::read_to_string(work.join("tracked.txt"))
                .expect("restored file")
                .trim(),
            "initial"
        );

        let escaped = service
            .git_action(&GitActionParams {
                id: "repo".into(),
                op: "ignore".into(),
                paths: vec!["../outside.txt".into()],
                ..Default::default()
            })
            .await
            .expect_err("path traversal must be rejected");
        assert!(escaped.contains("越过") || escaped.contains("相对路径"));

        let ignored = service
            .git_action(&GitActionParams {
                id: "repo".into(),
                op: "ignore".into(),
                paths: vec!["notes/todo.md".into()],
                ..Default::default()
            })
            .await
            .expect("ignore path");
        assert!(ignored.ok, "{}", ignored.output);
        let ignore_text = fs::read_to_string(work.join(".gitignore")).expect(".gitignore");
        assert!(ignore_text.lines().any(|line| line == "notes/todo.md"));
        let _ = fs::remove_dir_all(&base);
    }

    #[tokio::test]
    async fn git_action_stashes_and_creates_branches() {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|value| value.as_nanos())
            .unwrap_or(0);
        let base = std::env::temp_dir().join(format!(
            "yebian-gitpane-actions-{}-{stamp}",
            std::process::id()
        ));
        let work = base.join("work");
        fs::create_dir_all(&work).expect("create repo");
        let run = |dir: &Path, args: &[&str]| {
            let output = std::process::Command::new("git")
                .args(args)
                .current_dir(dir)
                .output()
                .expect("run git");
            assert!(
                output.status.success(),
                "git {:?} failed: {}",
                args,
                String::from_utf8_lossy(&output.stderr)
            );
        };
        run(&work, &["init", "-b", "main"]);
        run(&work, &["config", "user.email", "gitpane@example.test"]);
        run(&work, &["config", "user.name", "GitPane Test"]);
        fs::write(work.join("a.txt"), "one\n").expect("seed file");
        run(&work, &["add", "a.txt"]);
        run(&work, &["commit", "-m", "initial"]);
        fs::write(work.join("a.txt"), "two\n").expect("edit file");

        let registry = serde_json::json!({
            "repos": [{
                "id": "repo",
                "name": "repo",
                "path": work.to_string_lossy(),
                "addedAt": 0
            }]
        });
        fs::write(base.join("repos.json"), registry.to_string()).expect("registry");
        let service = GitPaneService::open(base.clone());

        let stash = service
            .git_action(&GitActionParams {
                id: "repo".into(),
                op: "stashPush".into(),
                ..Default::default()
            })
            .await
            .expect("stash push");
        assert!(stash.ok, "stash failed: {}", stash.output);
        assert_eq!(
            fs::read_to_string(work.join("a.txt")).unwrap().trim(),
            "one"
        );

        let pop = service
            .git_action(&GitActionParams {
                id: "repo".into(),
                op: "stashPop".into(),
                index: Some(0),
                ..Default::default()
            })
            .await
            .expect("stash pop");
        assert!(pop.ok, "stash pop failed: {}", pop.output);
        assert_eq!(
            fs::read_to_string(work.join("a.txt")).unwrap().trim(),
            "two"
        );

        let branch = service
            .git_action(&GitActionParams {
                id: "repo".into(),
                op: "branchCreate".into(),
                name: Some("feature/from-menu".into()),
                ..Default::default()
            })
            .await
            .expect("branch create");
        assert!(branch.ok, "branch failed: {}", branch.output);
        assert!(
            service
                .branches("repo")
                .await
                .expect("branches")
                .iter()
                .any(|item| item.name == "feature/from-menu")
        );

        let tag = service
            .git_action(&GitActionParams {
                id: "repo".into(),
                op: "tagCreate".into(),
                name: Some("v-test".into()),
                target: Some("feature/from-menu".into()),
                message: Some("release".into()),
                ..Default::default()
            })
            .await
            .expect("tag create");
        assert!(tag.ok, "tag create failed: {}", tag.output);
        let tag_object = std::process::Command::new("git")
            .args(["cat-file", "-t", "v-test"])
            .current_dir(&work)
            .output()
            .expect("tag object type");
        assert_eq!(String::from_utf8_lossy(&tag_object.stdout).trim(), "tag");
        let listed_tags = service.branches("repo").await.expect("branches with tags");
        let listed_tag = listed_tags
            .iter()
            .find(|item| item.kind == "tag" && item.name == "v-test")
            .expect("tag in branch snapshot");
        assert!(!listed_tag.short_hash.is_empty());

        fs::write(work.join("a.txt"), "staged change\n").expect("write staged");
        std::process::Command::new("git")
            .args(["add", "a.txt"])
            .current_dir(&work)
            .status()
            .expect("stage a.txt");
        fs::write(work.join("a.txt"), "unstaged change\n").expect("write unstaged");
        let discard_all = service
            .git_action(&GitActionParams {
                id: "repo".into(),
                op: "discardAll".into(),
                ..Default::default()
            })
            .await
            .expect("discard all");
        assert!(discard_all.ok, "discard all failed: {}", discard_all.output);
        assert_eq!(
            fs::read_to_string(work.join("a.txt")).unwrap().trim(),
            "staged change"
        );
        let staged_after = std::process::Command::new("git")
            .args(["diff", "--cached", "--name-only"])
            .current_dir(&work)
            .output()
            .expect("staged files");
        assert!(
            String::from_utf8_lossy(&staged_after.stdout).contains("a.txt"),
            "discardAll should preserve staged changes"
        );

        let rejected = service
            .git_action(&GitActionParams {
                id: "repo".into(),
                op: "checkout".into(),
                name: Some("--orphan".into()),
                ..Default::default()
            })
            .await;
        assert!(rejected.is_err(), "option-like ref should be rejected");
        let _ = fs::remove_dir_all(&base);
    }
}

fn decode<T: DeserializeOwned>(params: Value) -> Result<T, String> {
    serde_json::from_value(params).map_err(|error| format!("参数不正确：{error}"))
}

fn encode<T: Serialize>(value: Result<T, String>) -> Result<Value, String> {
    let value = value?;
    serde_json::to_value(value).map_err(|error| format!("序列化结果失败：{error}"))
}

fn summary_from_status(status: &RepoStatus) -> RepoSummary {
    RepoSummary {
        id: status.id.clone(),
        name: status.name.clone(),
        path: status.path.clone(),
        branch: status.branch.clone(),
        head: status.head.clone(),
        upstream: status.upstream.clone(),
        ahead: status.ahead,
        behind: status.behind,
        staged: status.staged,
        unstaged: status.unstaged,
        untracked: status.untracked,
        changed: status.changed,
        detached: status.detached,
        error: status.error.clone(),
    }
}

fn now_seconds() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|value| value.as_secs() as i64)
        .unwrap_or(0)
}

fn fnv1a(text: &str) -> String {
    let mut hash: u64 = 0xcbf29ce484222325;
    for byte in text.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("{hash:016x}")
}

#[derive(Debug)]
struct GitOutput {
    code: i32,
    success: bool,
    stdout: Vec<u8>,
    stderr: Vec<u8>,
}

impl GitOutput {
    fn error_text(&self) -> String {
        let text = String::from_utf8_lossy(&self.stderr);
        let text = text.trim();
        if text.is_empty() {
            format!("git 退出码 {}", self.code)
        } else {
            text.chars().take(2_400).collect()
        }
    }

    fn combined_text(&self) -> String {
        let stdout = String::from_utf8_lossy(&self.stdout);
        let stderr = String::from_utf8_lossy(&self.stderr);
        let mut out = String::new();
        if !stdout.trim().is_empty() {
            out.push_str(stdout.trim());
        }
        if !stderr.trim().is_empty() {
            if !out.is_empty() {
                out.push('\n');
            }
            out.push_str(stderr.trim());
        }
        out.chars().take(8_000).collect()
    }
}

impl GitPaneService {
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

    async fn git_is_worktree(&self, path: &Path) -> Result<bool, String> {
        let output = self
            .run_git(path, &["rev-parse", "--is-inside-work-tree"], 15)
            .await?;
        Ok(output.success && String::from_utf8_lossy(&output.stdout).trim() == "true")
    }

    async fn status(&self, id: &str) -> Result<RepoStatus, String> {
        let repo = self.repo(id)?;
        let root = PathBuf::from(&repo.path);
        let path = root.as_path();
        if !path.is_dir() {
            return Err("仓库目录不存在或不可访问".into());
        }
        let output = self
            .run_git(path, &["status", "--porcelain=v2", "-z", "--branch"], 30)
            .await?;
        if !output.success {
            return Err(format!("读取仓库状态失败：{}", output.error_text()));
        }
        let parsed = parse_status_output(&output.stdout);
        let (ahead, behind) = if parsed.has_ab {
            (parsed.ahead, parsed.behind)
        } else {
            self.tracking_counts_without_upstream(
                path,
                &parsed.upstream,
                &parsed.branch,
                &parsed.head,
                parsed.detached,
            )
            .await
        };
        let staged = parsed
            .files
            .iter()
            .filter(|file| !file.index.is_empty() && file.index != ".")
            .count() as u32;
        let unstaged = parsed
            .files
            .iter()
            .filter(|file| !file.untracked && !file.worktree.is_empty() && file.worktree != ".")
            .count() as u32;
        let untracked = parsed.files.iter().filter(|file| file.untracked).count() as u32;
        Ok(RepoStatus {
            id: repo.id,
            name: repo.name,
            path: repo.path,
            branch: parsed.branch,
            head: parsed.head,
            upstream: parsed.upstream,
            ahead,
            behind,
            staged,
            unstaged,
            untracked,
            changed: parsed.files.len() as u32,
            detached: parsed.detached,
            error: String::new(),
            files: parsed.files,
            operation: detect_operation(&root),
        })
    }

    // git status only emits branch.ab when the branch has a live upstream.
    // Local branches that were never published still need ahead/behind counts,
    // otherwise the UI reports zero unpushed commits.
    async fn tracking_counts_without_upstream(
        &self,
        root: &Path,
        upstream: &str,
        branch: &str,
        head: &str,
        detached: bool,
    ) -> (u32, u32) {
        if detached || branch.is_empty() || head.is_empty() {
            return (0, 0);
        }
        if !upstream.is_empty() {
            let reference = format!("HEAD...{upstream}");
            if let Ok(output) = self
                .run_git(
                    root,
                    &["rev-list", "--left-right", "--count", &reference],
                    30,
                )
                .await
            {
                if output.success {
                    if let Some(counts) = parse_ahead_behind(&output.stdout) {
                        return counts;
                    }
                }
            }
        } else {
            let output = match self.run_git(root, &["remote"], 15).await {
                Ok(output) if output.success => output,
                _ => return (0, 0),
            };
            let mut remotes: Vec<String> = String::from_utf8_lossy(&output.stdout)
                .lines()
                .map(str::trim)
                .filter(|name| !name.is_empty())
                .map(ToOwned::to_owned)
                .collect();
            if let Some(index) = remotes.iter().position(|name| name == "origin") {
                let origin = remotes.remove(index);
                remotes.insert(0, origin);
            }
            for remote in &remotes {
                let reference = format!("HEAD...refs/remotes/{remote}/{branch}");
                if let Ok(output) = self
                    .run_git(
                        root,
                        &["rev-list", "--left-right", "--count", &reference],
                        30,
                    )
                    .await
                {
                    if output.success {
                        if let Some(counts) = parse_ahead_behind(&output.stdout) {
                            return counts;
                        }
                    }
                }
            }
        }
        if let Ok(output) = self
            .run_git(
                root,
                &["rev-list", "--count", "HEAD", "--not", "--remotes"],
                30,
            )
            .await
        {
            if output.success {
                if let Ok(ahead) = String::from_utf8_lossy(&output.stdout).trim().parse() {
                    return (ahead, 0);
                }
            }
        }
        (0, 0)
    }

    async fn log(&self, id: &str, limit: Option<usize>) -> Result<Vec<GitCommit>, String> {
        let repo = self.repo(id)?;
        let limit = limit.unwrap_or(150).clamp(1, 500).to_string();
        let output = self
            .run_git(
                Path::new(&repo.path),
                &[
                    "log",
                    "--all",
                    "--date-order",
                    "--date=unix",
                    "--pretty=format:%H%x1f%h%x1f%P%x1f%an%x1f%ae%x1f%at%x1f%D%x1f%s%x1e",
                    "--max-count",
                    &limit,
                ],
                30,
            )
            .await?;
        if !output.success {
            let text = output.error_text();
            if text.contains("does not have any commits yet")
                || text.contains("unknown revision")
                || text.contains("bad default revision")
            {
                return Ok(Vec::new());
            }
            return Err(format!("读取提交历史失败：{text}"));
        }
        Ok(parse_log_output(&output.stdout))
    }

    async fn branches(&self, id: &str) -> Result<Vec<GitBranch>, String> {
        let repo = self.repo(id)?;
        let output = self
            .run_git(
                Path::new(&repo.path),
                &[
                    "for-each-ref",
                    concat!(
                        "--format=%(refname)%09%(refname:short)%09%(upstream:short)%09%(HEAD)",
                        "%09%(objectname:short)%09%(*objectname:short)",
                        "%09%(committerdate:unix)%09%(*committerdate:unix)",
                        "%09%(authorname)%09%(*authorname)",
                        "%09%(subject)%09%(*subject)",
                        "%09%(upstream:track)"
                    ),
                    "refs/heads",
                    "refs/remotes",
                    "refs/tags",
                ],
                20,
            )
            .await?;
        if !output.success {
            return Err(format!("读取分支失败：{}", output.error_text()));
        }
        Ok(parse_branch_output(&output.stdout))
    }

    async fn blob_text(&self, root: &Path, spec: &str) -> Option<String> {
        let size = self
            .run_git(root, &["cat-file", "-s", spec], 15)
            .await
            .ok()?;
        if !size.success {
            return None;
        }
        let bytes: u64 = String::from_utf8_lossy(&size.stdout).trim().parse().ok()?;
        if bytes > MAX_TEXT_BYTES {
            return None;
        }
        let output = self.run_git(root, &["show", spec], 30).await.ok()?;
        if !output.success {
            return None;
        }
        bounded_text(String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n"))
    }

    async fn diff(&self, id: &str, path: &str, staged: bool) -> Result<GitDiff, String> {
        validate_relative_path(path)?;
        let repo = self.repo(id)?;
        let root = Path::new(&repo.path);
        let output = if staged {
            self.run_git(
                root,
                &[
                    "diff",
                    "--cached",
                    "--no-color",
                    "--no-ext-diff",
                    "--unified=3",
                    "--",
                    path,
                ],
                30,
            )
            .await?
        } else {
            self.run_git(
                root,
                &[
                    "diff",
                    "--no-color",
                    "--no-ext-diff",
                    "--unified=3",
                    "--",
                    path,
                ],
                30,
            )
            .await?
        };
        if !output.success {
            return Err(format!("读取差异失败：{}", output.error_text()));
        }
        let mut patch = String::from_utf8_lossy(&output.stdout).to_string();
        let mut binary = patch.contains("Binary files") || patch.contains("GIT binary patch");
        let mut truncated = false;

        if !staged && patch.trim().is_empty() {
            if let Some((synthetic, is_binary, was_truncated)) = synthetic_file_diff(root, path) {
                patch = synthetic;
                binary = is_binary;
                truncated = was_truncated;
            }
        }
        if chars_len(&patch) > MAX_DIFF_CHARS {
            patch = patch.chars().take(MAX_DIFF_CHARS).collect();
            truncated = true;
        }
        let (old_text, new_text, full_text) = if binary || truncated {
            (String::new(), String::new(), false)
        } else {
            let old_missing = patch.contains("--- /dev/null");
            let new_missing = patch.contains("+++ /dev/null");
            let old = if old_missing {
                Some(String::new())
            } else if staged {
                self.blob_text(root, &format!("HEAD:{path}")).await
            } else {
                self.blob_text(root, &format!(":{path}")).await
            };
            let new = if new_missing {
                Some(String::new())
            } else if staged {
                self.blob_text(root, &format!(":{path}")).await
            } else {
                read_worktree_text(root, path)
            };
            match (old, new) {
                (Some(old), Some(new)) => (old, new, true),
                _ => (String::new(), String::new(), false),
            }
        };
        Ok(GitDiff {
            path: path.to_string(),
            staged,
            patch,
            binary,
            truncated,
            old_text,
            new_text,
            full_text,
        })
    }

    async fn commit_files(&self, id: &str, hash: &str) -> Result<Vec<CommitFile>, String> {
        validate_hash(hash)?;
        let repo = self.repo(id)?;
        let root = Path::new(&repo.path);
        let parent = format!("{hash}^");
        let has_parent = self
            .run_git(root, &["rev-parse", "--verify", "--quiet", &parent], 15)
            .await?
            .success;
        let output = if has_parent {
            self.run_git(
                root,
                &["diff", "--name-status", "-M", "-z", &parent, hash],
                30,
            )
            .await?
        } else {
            self.run_git(
                root,
                &[
                    "diff-tree",
                    "--root",
                    "--no-commit-id",
                    "--name-status",
                    "-r",
                    "-M",
                    "-z",
                    hash,
                ],
                30,
            )
            .await?
        };
        if !output.success {
            return Err(format!("读取提交文件失败：{}", output.error_text()));
        }
        Ok(parse_commit_files(&output.stdout))
    }

    async fn commit_diff(&self, id: &str, hash: &str, path: &str) -> Result<GitDiff, String> {
        validate_hash(hash)?;
        validate_relative_path(path)?;
        let repo = self.repo(id)?;
        let root = Path::new(&repo.path);
        let parent = format!("{hash}^");
        let has_parent = self
            .run_git(root, &["rev-parse", "--verify", "--quiet", &parent], 15)
            .await?
            .success;
        let args: Vec<&str> = if has_parent {
            vec![
                "diff",
                "--no-color",
                "--no-ext-diff",
                "--unified=3",
                "-M",
                &parent,
                hash,
                "--",
                path,
            ]
        } else {
            vec![
                "show",
                "--format=",
                "--no-color",
                "--no-ext-diff",
                "--unified=3",
                hash,
                "--",
                path,
            ]
        };
        let output = self.run_git(root, &args, 30).await?;
        if !output.success {
            return Err(format!("读取提交差异失败：{}", output.error_text()));
        }
        let mut patch = String::from_utf8_lossy(&output.stdout)
            .trim_start_matches('\n')
            .to_string();
        let binary = patch.contains("Binary files") || patch.contains("GIT binary patch");
        let mut truncated = false;
        if chars_len(&patch) > MAX_DIFF_CHARS {
            patch = patch.chars().take(MAX_DIFF_CHARS).collect();
            truncated = true;
        }
        let (old_text, new_text, full_text) = if binary || truncated {
            (String::new(), String::new(), false)
        } else {
            let old_missing = patch.contains("--- /dev/null");
            let new_missing = patch.contains("+++ /dev/null");
            let old = if old_missing || !has_parent {
                Some(String::new())
            } else {
                self.blob_text(root, &format!("{parent}:{path}")).await
            };
            let new = if new_missing {
                Some(String::new())
            } else {
                self.blob_text(root, &format!("{hash}:{path}")).await
            };
            match (old, new) {
                (Some(old), Some(new)) => (old, new, true),
                _ => (String::new(), String::new(), false),
            }
        };
        Ok(GitDiff {
            path: path.to_string(),
            staged: false,
            patch,
            binary,
            truncated,
            old_text,
            new_text,
            full_text,
        })
    }

    async fn stage(&self, id: &str, paths: &[String]) -> Result<(), String> {
        if paths.is_empty() {
            return Err("没有要暂存的文件".into());
        }
        for path in paths {
            validate_relative_path(path)?;
        }
        let repo = self.repo(id)?;
        let mut args = vec!["add", "-A", "--"];
        args.extend(paths.iter().map(String::as_str));
        let output = self.run_git(Path::new(&repo.path), &args, 60).await?;
        if !output.success {
            return Err(format!("暂存失败：{}", output.error_text()));
        }
        Ok(())
    }

    async fn unstage(&self, id: &str, paths: &[String]) -> Result<(), String> {
        if paths.is_empty() {
            return Err("没有要取消暂存的文件".into());
        }
        for path in paths {
            validate_relative_path(path)?;
        }
        let repo = self.repo(id)?;
        let root = Path::new(&repo.path);
        let has_head = self.has_head(root).await?;
        let mut args = if has_head {
            vec!["restore", "--staged", "--"]
        } else {
            vec!["rm", "--cached", "-r", "-q", "--"]
        };
        args.extend(paths.iter().map(String::as_str));
        let output = self.run_git(root, &args, 60).await?;
        if !output.success {
            return Err(format!("取消暂存失败：{}", output.error_text()));
        }
        Ok(())
    }

    async fn stage_all(&self, id: &str) -> Result<(), String> {
        let repo = self.repo(id)?;
        let output = self
            .run_git(Path::new(&repo.path), &["add", "-A", "--", "."], 60)
            .await?;
        if !output.success {
            return Err(format!("暂存全部失败：{}", output.error_text()));
        }
        Ok(())
    }

    async fn unstage_all(&self, id: &str) -> Result<(), String> {
        let repo = self.repo(id)?;
        let root = Path::new(&repo.path);
        let has_head = self.has_head(root).await?;
        let args = if has_head {
            vec!["restore", "--staged", "--", "."]
        } else {
            vec!["rm", "--cached", "-r", "-q", "--", "."]
        };
        let output = self.run_git(root, &args, 60).await?;
        if !output.success {
            return Err(format!("取消全部暂存失败：{}", output.error_text()));
        }
        Ok(())
    }

    async fn has_head(&self, root: &Path) -> Result<bool, String> {
        let output = self
            .run_git(root, &["rev-parse", "--verify", "--quiet", "HEAD"], 15)
            .await?;
        Ok(output.success)
    }

    async fn commit_with(&self, input: &CommitParams) -> Result<ActionResult, String> {
        let message = input.message.trim();
        if message.chars().count() > MAX_MESSAGE_CHARS {
            return Err(format!("提交信息不能超过 {MAX_MESSAGE_CHARS} 个字符"));
        }
        let repo = self.repo(&input.id)?;
        let root = Path::new(&repo.path);
        let operation = detect_operation(root);
        if input.all {
            let staged = self.run_git(root, &["add", "-A"], 120).await?;
            if !staged.success {
                return Ok(ActionResult {
                    ok: false,
                    output: staged.combined_text(),
                    code: staged.code,
                });
            }
        }
        // A rebase conflict is resolved by `git rebase --continue`, not by a
        // regular commit on the detached HEAD. Upstream does the same in
        // Repository.commit() and suppresses the editor via GIT_EDITOR=true.
        if operation == "rebase" {
            let output = self
                .run_git(root, &["rebase", "--continue"], 180)
                .await?;
            return Ok(ActionResult {
                ok: output.success,
                output: output.combined_text(),
                code: output.code,
            });
        }
        if operation == "merge" && message.is_empty() {
            let output = self.run_git(root, &["commit", "--no-edit"], 120).await?;
            return Ok(ActionResult {
                ok: output.success,
                output: output.combined_text(),
                code: output.code,
            });
        }
        if message.is_empty() {
            return Err("提交信息不能为空".into());
        }
        let mut args: Vec<&str> = vec!["commit"];
        if input.amend {
            args.push("--amend");
        }
        if input.no_verify {
            args.push("--no-verify");
        }
        if input.signoff {
            args.push("--signoff");
        }
        args.push("-m");
        args.push(message);
        let output = self.run_git(root, &args, 120).await?;
        Ok(ActionResult {
            ok: output.success,
            output: output.combined_text(),
            code: output.code,
        })
    }

    async fn fetch(
        &self,
        id: &str,
        remote: Option<&str>,
        prune: bool,
        all: bool,
    ) -> Result<ActionResult, String> {
        let repo = self.repo(id)?;
        self.fetch_action(&repo, remote, prune, all).await
    }

    async fn fetch_action(
        &self,
        repo: &RepoEntry,
        remote: Option<&str>,
        prune: bool,
        all: bool,
    ) -> Result<ActionResult, String> {
        if all {
            let mut args: Vec<&str> = vec!["fetch", "--all"];
            if prune {
                args.push("--prune");
            }
            let output = self.run_git(Path::new(&repo.path), &args, 240).await?;
            let text = if output.success && output.combined_text().trim().is_empty() {
                "已从所有远端获取更新".to_string()
            } else {
                output.combined_text()
            };
            return Ok(ActionResult {
                ok: output.success,
                output: text,
                code: output.code,
            });
        }
        let remotes = self.remote_names(Path::new(&repo.path)).await?;
        let remote = match remote {
            Some(value) if !value.trim().is_empty() => {
                let value = value.trim();
                if !remotes.iter().any(|name| name == value) {
                    return Err(format!("远端不存在：{value}"));
                }
                value.to_string()
            }
            _ => remotes
                .iter()
                .find(|name| name.as_str() == "origin")
                .cloned()
                .or_else(|| remotes.first().cloned())
                .ok_or_else(|| "这个仓库没有配置远端".to_string())?,
        };
        let mut args: Vec<&str> = vec!["fetch"];
        if prune {
            args.push("--prune");
        }
        args.push(&remote);
        let output = self.run_git(Path::new(&repo.path), &args, 180).await?;
        let text = if output.success && output.combined_text().trim().is_empty() {
            format!("已获取 {remote}")
        } else {
            output.combined_text()
        };
        Ok(ActionResult {
            ok: output.success,
            output: text,
            code: output.code,
        })
    }

    async fn remote_names(&self, root: &Path) -> Result<Vec<String>, String> {
        let output = self.run_git(root, &["remote"], 15).await?;
        if !output.success {
            return Err(format!("读取远端失败：{}", output.error_text()));
        }
        Ok(String::from_utf8_lossy(&output.stdout)
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(ToOwned::to_owned)
            .collect())
    }

    async fn pull_upstream(&self, id: &str) -> Result<ActionResult, String> {
        self.pull_upstream_with(id, false).await
    }

    async fn pull_upstream_with(&self, id: &str, rebase: bool) -> Result<ActionResult, String> {
        let repo = self.repo(id)?;
        let current = self.status(id).await?;
        if current.detached || current.branch.is_empty() {
            return Err("当前是 detached HEAD，不能拉取".into());
        }
        if current.upstream.trim().is_empty() {
            return Err("当前分支没有设置上游，请使用“拉取自…”选择远端分支".into());
        }
        let args: Vec<&str> = if rebase {
            vec!["pull", "--rebase"]
        } else {
            vec!["pull"]
        };
        let output = self.run_git(Path::new(&repo.path), &args, 180).await?;
        let text = if output.success && output.combined_text().trim().is_empty() {
            format!("已从 {} 拉取到 {}", current.upstream, current.branch)
        } else {
            output.combined_text()
        };
        Ok(ActionResult {
            ok: output.success,
            output: text,
            code: output.code,
        })
    }

    async fn pull_from(
        &self,
        id: &str,
        remote: &str,
        branch: &str,
    ) -> Result<ActionResult, String> {
        if remote.trim().is_empty() || branch.trim().is_empty() {
            return Err("远端和分支不能为空".into());
        }
        if remote.chars().any(|ch| ch.is_control()) || branch.chars().any(|ch| ch.is_control()) {
            return Err("远端或分支名包含非法字符".into());
        }
        let repo = self.repo(id)?;
        let fetched = self.fetch_action(&repo, Some(remote), true, false).await?;
        if !fetched.ok {
            return Ok(ActionResult {
                ok: false,
                output: format!("fetch 失败：{}", fetched.output),
                code: fetched.code,
            });
        }
        let current = self.status(id).await?;
        if current.detached || current.branch.is_empty() {
            return Err("当前是 detached HEAD，不能拉取".into());
        }
        let full_ref = format!("refs/remotes/{remote}/{branch}");
        let verify = self
            .run_git(
                Path::new(&repo.path),
                &["rev-parse", "--verify", "--quiet", &full_ref],
                15,
            )
            .await?;
        if !verify.success {
            return Err(format!("远端分支不存在：{remote}/{branch}"));
        }
        let merge = self
            .run_git(
                Path::new(&repo.path),
                &["merge", "--no-edit", &full_ref],
                180,
            )
            .await?;
        let mut text = if merge.success {
            format!("已从 {remote}/{branch} 合并到 {}\n", current.branch)
        } else {
            String::new()
        };
        text.push_str(&merge.combined_text());
        Ok(ActionResult {
            ok: merge.success,
            output: text,
            code: merge.code,
        })
    }

    fn git_output(&self) -> String {
        let log = self
            .commands
            .lock()
            .map(|lines| lines.clone())
            .unwrap_or_default();
        if log.is_empty() {
            "还没有执行过 Git 命令。".to_string()
        } else {
            log.join("\n")
        }
    }

    async fn act(
        &self,
        repo: &RepoEntry,
        args: &[&str],
        timeout: u64,
        ok_text: &str,
    ) -> Result<ActionResult, String> {
        let output = self.run_git(Path::new(&repo.path), args, timeout).await?;
        let text = if output.success && output.combined_text().trim().is_empty() {
            ok_text.to_string()
        } else {
            output.combined_text()
        };
        Ok(ActionResult {
            ok: output.success,
            output: text,
            code: output.code,
        })
    }

    async fn push_action(
        &self,
        repo: &RepoEntry,
        force: bool,
        remote: Option<&str>,
        branch: Option<&str>,
        set_upstream: bool,
    ) -> Result<ActionResult, String> {
        if set_upstream && remote.is_none() {
            return Err("发布分支需要指定远端".into());
        }
        let mut args: Vec<String> = vec!["push".into()];
        if force {
            args.push("--force-with-lease".into());
        }
        if set_upstream {
            args.push("-u".into());
        }
        if let Some(remote) = remote.map(str::trim).filter(|value| !value.is_empty()) {
            let remotes = self.remote_names(Path::new(&repo.path)).await?;
            if !remotes.iter().any(|name| name == remote) {
                return Err(format!("远端不存在：{remote}"));
            }
            args.push(remote.to_string());
        }
        if let Some(branch) = branch.map(str::trim).filter(|value| !value.is_empty()) {
            ensure_git_arg(branch, "分支名")?;
            args.push(branch.to_string());
        }
        let refs: Vec<&str> = args.iter().map(String::as_str).collect();
        self.act(repo, &refs, 300, "已推送").await
    }

    async fn git_action(&self, input: &GitActionParams) -> Result<ActionResult, String> {
        if input.op == "output" {
            return Ok(ActionResult {
                ok: true,
                output: self.git_output(),
                code: 0,
            });
        }
        if input.op == "clone" {
            return self.clone_repo(input).await;
        }
        let repo = self.repo(&input.id)?;
        let root = Path::new(&repo.path);
        match input.op.as_str() {
            "push" => {
                self.push_action(
                    &repo,
                    input.force,
                    input.remote.as_deref(),
                    input.name.as_deref(),
                    false,
                )
                .await
            }
            "publish" => {
                self.push_action(
                    &repo,
                    false,
                    input.remote.as_deref(),
                    input.name.as_deref(),
                    true,
                )
                .await
            }
            "sync" => {
                let pulled = self.pull_upstream_with(&input.id, input.rebase).await?;
                if !pulled.ok {
                    return Ok(pulled);
                }
                let pushed = self.push_action(&repo, false, None, None, false).await?;
                Ok(ActionResult {
                    ok: pushed.ok,
                    output: format!("{}\n{}", pulled.output.trim(), pushed.output.trim()),
                    code: pushed.code,
                })
            }
            "checkout" => {
                let target = required_ref(input.name.as_deref(), "分支或提交")?;
                self.act(
                    &repo,
                    &["checkout", &target],
                    120,
                    &format!("已签出 {target}"),
                )
                .await
            }
            "merge" => {
                let target = required_ref(input.name.as_deref(), "分支")?;
                self.act(
                    &repo,
                    &["merge", "--no-edit", &target],
                    180,
                    &format!("已合并 {target}"),
                )
                .await
            }
            "rebase" => {
                let target = required_ref(input.name.as_deref(), "分支")?;
                self.act(
                    &repo,
                    &["rebase", &target],
                    240,
                    &format!("已变基到 {target}"),
                )
                .await
            }
            "rebaseAbort" => {
                self.act(&repo, &["rebase", "--abort"], 60, "已中止变基")
                    .await
            }
            "undoCommit" => {
                let parent = self
                    .run_git(root, &["rev-parse", "--verify", "--quiet", "HEAD~1"], 15)
                    .await?;
                if !parent.success {
                    return Err("还没有可以撤消的提交".into());
                }
                self.act(
                    &repo,
                    &["reset", "--soft", "HEAD~1"],
                    60,
                    "已撤消上次提交，改动仍在工作区",
                )
                .await
            }
            "discardAll" => {
                // VS Code's Discard All Changes works on the working tree
                // resources only: tracked files are restored from the index
                // and untracked files are removed, while staged changes stay
                // staged.
                let restore = self
                    .act(&repo, &["checkout-index", "-a", "-f"], 60, "已放弃所有改动")
                    .await?;
                if !restore.ok {
                    return Ok(restore);
                }
                self.act(&repo, &["clean", "-fd"], 120, "已放弃所有改动")
                    .await
            }
            "discard" => {
                let paths = validate_path_list(&input.paths)?;
                if input.untracked {
                    for path in &paths {
                        remove_untracked_path(root, path)?;
                    }
                    return Ok(ActionResult {
                        ok: true,
                        output: format!("已删除 {} 个未跟踪文件", paths.len()),
                        code: 0,
                    });
                }
                let mut args: Vec<&str> = vec!["restore", "--worktree", "--"];
                args.extend(paths.iter().map(String::as_str));
                self.act(&repo, &args, 60, "已放弃改动").await
            }
            "ignore" => {
                let paths = validate_path_list(&input.paths)?;
                let ignore_file = root.join(".gitignore");
                let existing = fs::read_to_string(&ignore_file).unwrap_or_default();
                let mut additions: Vec<String> = Vec::new();
                for path in &paths {
                    let pattern = ignore_pattern(root, path);
                    if existing.lines().any(|line| line.trim() == pattern)
                        || additions.iter().any(|line| line == &pattern)
                    {
                        continue;
                    }
                    additions.push(pattern);
                }
                if additions.is_empty() {
                    return Ok(ActionResult {
                        ok: true,
                        output: "这些路径已经在 .gitignore 中".into(),
                        code: 0,
                    });
                }
                let mut next = existing;
                if !next.is_empty() && !next.ends_with('\n') {
                    next.push('\n');
                }
                for line in &additions {
                    next.push_str(line);
                    next.push('\n');
                }
                fs::write(&ignore_file, next)
                    .map_err(|error| format!("无法写入 .gitignore：{error}"))?;
                Ok(ActionResult {
                    ok: true,
                    output: format!("已将 {} 个路径添加到 .gitignore", additions.len()),
                    code: 0,
                })
            }
            "branchCreate" => {
                let name = required_ref(input.name.as_deref(), "分支名")?;
                match input
                    .target
                    .as_deref()
                    .map(str::trim)
                    .filter(|value| !value.is_empty())
                {
                    Some(start) => {
                        ensure_git_arg(start, "起始引用")?;
                        self.act(
                            &repo,
                            &["branch", &name, start],
                            60,
                            &format!("已创建分支 {name}"),
                        )
                        .await
                    }
                    None => {
                        self.act(&repo, &["branch", &name], 60, &format!("已创建分支 {name}"))
                            .await
                    }
                }
            }
            "branchRename" => {
                let old = required_ref(input.name.as_deref(), "分支名")?;
                let new = required_ref(input.target.as_deref(), "新分支名")?;
                self.act(
                    &repo,
                    &["branch", "-m", &old, &new],
                    60,
                    &format!("已重命名为 {new}"),
                )
                .await
            }
            "branchDelete" => {
                let name = required_ref(input.name.as_deref(), "分支名")?;
                self.act(
                    &repo,
                    &["branch", "-d", &name],
                    60,
                    &format!("已删除分支 {name}"),
                )
                .await
            }
            "branchDeleteRemote" => {
                let (remote, branch) = self.split_remote_ref(&repo, input).await?;
                self.act(
                    &repo,
                    &["push", &remote, "--delete", &branch],
                    180,
                    &format!("已删除远程分支 {remote}/{branch}"),
                )
                .await
            }
            "tagCreate" => {
                let name = required_ref(input.name.as_deref(), "标记名")?;
                let target = input
                    .target
                    .as_deref()
                    .map(str::trim)
                    .filter(|value| !value.is_empty());
                if let Some(target) = target {
                    ensure_git_arg(target, "起始引用")?;
                }
                let mut args: Vec<String> = vec!["tag".into()];
                if let Some(message) = input
                    .message
                    .as_deref()
                    .map(str::trim)
                    .filter(|value| !value.is_empty())
                {
                    args.push("-a".into());
                    args.push(name.clone());
                    args.push("-m".into());
                    args.push(message.to_string());
                } else {
                    args.push(name.clone());
                }
                if let Some(target) = target {
                    args.push(target.to_string());
                }
                let refs: Vec<&str> = args.iter().map(String::as_str).collect();
                self.act(&repo, &refs, 60, &format!("已创建标记 {name}"))
                    .await
            }
            "cherryPick" => {
                let hash = required_ref(input.name.as_deref(), "提交")?;
                let short: String = hash.chars().take(7).collect();
                self.act(
                    &repo,
                    &["cherry-pick", &hash],
                    180,
                    &format!("已挑拣提交 {short}"),
                )
                .await
            }
            "cherryPickAbort" => {
                self.act(&repo, &["cherry-pick", "--abort"], 60, "已中止挑拣")
                    .await
            }
            "tagDelete" => {
                let name = required_ref(input.name.as_deref(), "标记名")?;
                self.act(
                    &repo,
                    &["tag", "-d", &name],
                    60,
                    &format!("已删除标记 {name}"),
                )
                .await
            }
            "tagDeleteRemote" => {
                let (remote, name) = self.split_remote_ref(&repo, input).await?;
                self.act(
                    &repo,
                    &["push", &remote, "--delete", &name],
                    180,
                    &format!("已删除远程标记 {remote}/{name}"),
                )
                .await
            }
            "tagPush" => {
                let remote = self.default_remote(&repo, input.remote.as_deref()).await?;
                self.act(
                    &repo,
                    &["push", &remote, "--tags"],
                    240,
                    &format!("已推送标记到 {remote}"),
                )
                .await
            }
            "remoteAdd" => {
                let name = required_arg(input.name.as_deref(), "远端名")?;
                let url = required_arg(input.target.as_deref(), "远端地址")?;
                self.act(
                    &repo,
                    &["remote", "add", &name, &url],
                    60,
                    &format!("已添加远端 {name}"),
                )
                .await
            }
            "remoteRemove" => {
                let name = required_arg(input.name.as_deref(), "远端名")?;
                self.act(
                    &repo,
                    &["remote", "remove", &name],
                    60,
                    &format!("已删除远端 {name}"),
                )
                .await
            }
            "remoteList" => self.act(&repo, &["remote", "-v"], 30, "没有配置远端").await,
            "stashPush" => {
                let mut args: Vec<String> = vec!["stash".into(), "push".into()];
                if input.include_untracked {
                    args.push("--include-untracked".into());
                }
                if input.staged {
                    args.push("--staged".into());
                }
                if let Some(message) = input
                    .message
                    .as_deref()
                    .map(str::trim)
                    .filter(|value| !value.is_empty())
                {
                    args.push("-m".into());
                    args.push(message.to_string());
                }
                let refs: Vec<&str> = args.iter().map(String::as_str).collect();
                self.act(&repo, &refs, 120, "已储藏改动").await
            }
            "stashApply" => {
                let target = stash_ref(input.index)?;
                self.act(&repo, &["stash", "apply", &target], 120, "已应用储藏")
                    .await
            }
            "stashPop" => {
                let target = stash_ref(input.index)?;
                self.act(&repo, &["stash", "pop", &target], 120, "已弹出储藏")
                    .await
            }
            "stashDrop" => {
                let target = stash_ref(input.index)?;
                self.act(&repo, &["stash", "drop", &target], 60, "已删除储藏")
                    .await
            }
            "stashDropAll" => {
                self.act(&repo, &["stash", "clear"], 60, "已删除所有储藏")
                    .await
            }
            "stashList" => self.act(&repo, &["stash", "list"], 30, "没有储藏").await,
            "stashShow" => {
                let target = stash_ref(input.index)?;
                self.act(&repo, &["stash", "show", "--stat", &target], 30, "储藏为空")
                    .await
            }
            "tagList" => self.act(&repo, &["tag", "--list"], 30, "没有标记").await,
            "worktreeCreate" => {
                let path = required_arg(input.name.as_deref(), "工作树路径")?;
                ensure_path_arg(&path)?;
                let target = required_arg(input.target.as_deref(), "分支或提交")?;
                self.act(
                    &repo,
                    &["worktree", "add", &path, &target],
                    180,
                    &format!("已创建工作树 {path}"),
                )
                .await
            }
            "worktreeDelete" => {
                let path = required_arg(input.name.as_deref(), "工作树路径")?;
                ensure_path_arg(&path)?;
                self.act(
                    &repo,
                    &["worktree", "remove", &path],
                    120,
                    &format!("已删除工作树 {path}"),
                )
                .await
            }
            "worktreeList" => {
                self.act(
                    &repo,
                    &["worktree", "list", "--porcelain"],
                    30,
                    "没有工作树",
                )
                .await
            }
            "mergeAbort" => {
                self.act(&repo, &["merge", "--abort"], 60, "已中止合并")
                    .await
            }
            other => Err(format!("不支持的 Git 操作：{other}")),
        }
    }

    async fn clone_repo(&self, input: &GitActionParams) -> Result<ActionResult, String> {
        let url = required_arg(input.name.as_deref(), "仓库地址")?;
        let target = required_arg(input.target.as_deref(), "目标目录")?;
        ensure_path_arg(&target)?;
        let target_path = PathBuf::from(&target);
        let parent = target_path
            .parent()
            .ok_or_else(|| "目标目录缺少父目录".to_string())?;
        let output = self
            .run_git(parent, &["clone", "--", &url, &target], 600)
            .await?;
        if !output.success {
            return Ok(ActionResult {
                ok: false,
                output: output.combined_text(),
                code: output.code,
            });
        }
        let added = self.add_repo(&target).await?;
        Ok(ActionResult {
            ok: true,
            output: format!("已克隆到 {}（{}）", target, added.name),
            code: output.code,
        })
    }

    async fn default_remote(
        &self,
        repo: &RepoEntry,
        requested: Option<&str>,
    ) -> Result<String, String> {
        let remotes = self.remote_names(Path::new(&repo.path)).await?;
        if let Some(name) = requested.map(str::trim).filter(|value| !value.is_empty()) {
            if !remotes.iter().any(|item| item == name) {
                return Err(format!("远端不存在：{name}"));
            }
            return Ok(name.to_string());
        }
        remotes
            .iter()
            .find(|name| name.as_str() == "origin")
            .cloned()
            .or_else(|| remotes.first().cloned())
            .ok_or_else(|| "这个仓库没有配置远端".to_string())
    }

    async fn split_remote_ref(
        &self,
        repo: &RepoEntry,
        input: &GitActionParams,
    ) -> Result<(String, String), String> {
        let value = required_arg(input.name.as_deref(), "远程引用")?;
        let remotes = self.remote_names(Path::new(&repo.path)).await?;
        if let Some((head, rest)) = value.split_once('/') {
            if remotes.iter().any(|name| name == head) && !rest.is_empty() {
                return Ok((head.to_string(), rest.to_string()));
            }
        }
        let remote = self.default_remote(repo, input.remote.as_deref()).await?;
        Ok((remote, value))
    }

    async fn run_git(
        &self,
        dir: &Path,
        args: &[&str],
        timeout_secs: u64,
    ) -> Result<GitOutput, String> {
        if let Ok(mut log) = self.commands.lock() {
            if log.len() >= 200 {
                log.remove(0);
            }
            log.push(format!("$ git {}", args.join(" ")));
        }
        let mut command = Command::new("git");
        command
            .arg("-c")
            .arg("core.quotepath=false")
            .arg("-c")
            .arg("color.ui=false")
            .args(args)
            .current_dir(dir)
            .env("GIT_TERMINAL_PROMPT", "0")
            .env("GIT_MERGE_AUTOEDIT", "no")
            .env("GIT_EDITOR", "true")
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
        let total = output.stdout.len() + output.stderr.len();
        if total > MAX_OUTPUT_BYTES {
            return Err(format!(
                "git 输出超过 {} MiB，已拒绝加载",
                MAX_OUTPUT_BYTES / 1024 / 1024
            ));
        }
        Ok(GitOutput {
            code: output.status.code().unwrap_or(-1),
            success: output.status.success(),
            stdout: output.stdout,
            stderr: output.stderr,
        })
    }
}
