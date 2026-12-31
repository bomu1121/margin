//! WeekPane's host side: validate local worktrees, read commits from every ref
//! inside a time window, and normalize them into evidence the plugin can
//! review. The iframe never receives a path it can execute or a git shell.

use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Mutex;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use chrono::{DateTime, Datelike, Duration as ChronoDuration, Local, NaiveDate};
use sha2::{Digest, Sha256};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::process::Command;
use tokio_util::sync::CancellationToken;

use crate::production::{self, clients};

const MAX_RECENT: usize = 12;
const MAX_PATH_CHARS: usize = 4_096;
const MAX_REPORT_ID_CHARS: usize = 80;
const MAX_DRAFT_CHARS: usize = 2_000_000;
const MAX_EXTRA_CHARS: usize = 6_000;
const MAX_REQUIRED_POINTS: usize = 200;
const MAX_DAILY_REPORTS: usize = 31;
const MAX_DAILY_DIGEST_CHARS: usize = 16_000;
const MAX_COMMITS: usize = 6_000;
const MAX_REPOS: usize = 8;
const MAX_AUTHOR_FILTER_CHARS: usize = 200;
const AUTHOR_FILTER_SEPARATORS: [char; 6] = ['、', ',', '，', ';', '；', '|'];
const MAX_OUTPUT_BYTES: usize = 16 * 1024 * 1024;
const MAX_BODY_CHARS: usize = 4_000;
const MAX_FILES_PER_COMMIT: usize = 80;
const MAX_PROMPT_COMMITS: usize = 500;
const MAX_PROMPT_CHARS: usize = 120_000;
const MAX_WEEKLY_BRIEF_GROUPS: usize = 3;
const MAX_WEEKLY_BRIEF_ITEMS: usize = 6;
const MAX_SCHEDULE_FILE_BYTES: u64 = 20 * 1024 * 1024;
const MAX_SCHEDULE_RAW_CHARS: usize = 400_000;
const MAX_SCHEDULE_ITEMS_PER_DOC: usize = 400;
const MAX_SCHEDULE_PLAN_ITEMS: usize = 24;
const MAX_SCHEDULE_GRID_ROWS: usize = 2_000;
const MAX_SCHEDULE_GRID_COLS: usize = 60;
const SCHEDULE_IMAGE_EXTENSIONS: [&str; 6] = ["png", "jpg", "jpeg", "webp", "bmp", "gif"];

const SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS weekpane_reports (
  id TEXT PRIMARY KEY,
  created_at INTEGER NOT NULL,
  updated_at INTEGER NOT NULL,
  title TEXT NOT NULL DEFAULT '',
  kind TEXT NOT NULL DEFAULT 'weekly',
  report_date TEXT NOT NULL DEFAULT '',
  folder TEXT NOT NULL DEFAULT '待整理',
  pinned INTEGER NOT NULL DEFAULT 0,
  record_json TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_weekpane_reports_updated
  ON weekpane_reports(updated_at DESC);

CREATE TABLE IF NOT EXISTS weekpane_meta (
  key TEXT PRIMARY KEY,
  value TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS weekpane_schedule_docs (
  id TEXT PRIMARY KEY,
  created_at INTEGER NOT NULL,
  updated_at INTEGER NOT NULL,
  title TEXT NOT NULL DEFAULT '',
  source_kind TEXT NOT NULL DEFAULT 'text',
  file_name TEXT NOT NULL DEFAULT '',
  content_hash TEXT NOT NULL DEFAULT '',
  week_scope TEXT NOT NULL DEFAULT '',
  status TEXT NOT NULL DEFAULT 'active',
  raw_text TEXT NOT NULL DEFAULT '',
  stored_file TEXT NOT NULL DEFAULT ''
);
CREATE INDEX IF NOT EXISTS idx_weekpane_schedule_docs_updated
  ON weekpane_schedule_docs(updated_at DESC);

CREATE TABLE IF NOT EXISTS weekpane_schedule_items (
  id TEXT PRIMARY KEY,
  doc_id TEXT NOT NULL,
  created_at INTEGER NOT NULL,
  updated_at INTEGER NOT NULL,
  sort_order INTEGER NOT NULL DEFAULT 0,
  task TEXT NOT NULL DEFAULT '',
  project TEXT NOT NULL DEFAULT '',
  module TEXT NOT NULL DEFAULT '',
  owner TEXT NOT NULL DEFAULT '',
  week_start TEXT NOT NULL DEFAULT '',
  week_end TEXT NOT NULL DEFAULT '',
  week_label TEXT NOT NULL DEFAULT '',
  status TEXT NOT NULL DEFAULT 'candidate',
  mine INTEGER NOT NULL DEFAULT 0,
  mine_override INTEGER NOT NULL DEFAULT 0,
  source_ref TEXT NOT NULL DEFAULT '',
  raw_text TEXT NOT NULL DEFAULT '',
  note TEXT NOT NULL DEFAULT '',
  stage TEXT NOT NULL DEFAULT '',
  platform TEXT NOT NULL DEFAULT '',
  nature TEXT NOT NULL DEFAULT '',
  prerequisite TEXT NOT NULL DEFAULT '',
  wave TEXT NOT NULL DEFAULT '',
  complexity TEXT NOT NULL DEFAULT '',
  deadline TEXT NOT NULL DEFAULT '',
  estimated_days TEXT NOT NULL DEFAULT '',
  linked_items TEXT NOT NULL DEFAULT '',
  delivery_note TEXT NOT NULL DEFAULT '',
  checklist_json TEXT NOT NULL DEFAULT '[]'
);
CREATE INDEX IF NOT EXISTS idx_weekpane_schedule_items_doc
  ON weekpane_schedule_items(doc_id, sort_order);
"#;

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
    /// Projects the user picked in the workbench. `None` means an older
    /// `recent.json` that predates this field, so callers fall back to the
    /// most recent project exactly as before; `Some(vec![])` is a deliberate
    /// "no project selected" state and must survive restarts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    selection: Option<Vec<String>>,
    /// Persisted author filter from the workbench. `None` means the user has
    /// never saved one (or an older `recent.json`), so boot still follows the
    /// primary repo's git user.name; `Some("")` is an explicit all-authors
    /// choice and must survive restarts.
    #[serde(
        rename = "authorFilter",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    author_filter: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SelectionParams {
    #[serde(default)]
    paths: Vec<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SaveAuthorFilterParams {
    #[serde(default)]
    author: String,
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
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub report_date: String,
    #[serde(default)]
    pub daily_ids: Vec<String>,
    #[serde(default)]
    pub schedule_item_ids: Vec<String>,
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
    #[serde(default)]
    pub source_refs: Vec<String>,
    /// 官方排期条目的稳定引用（P1...）。计划条目只走这里，不与代码证据混用。
    #[serde(default)]
    pub plan_refs: Vec<String>,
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
    #[serde(default)]
    pub brief_body: String,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub report_date: String,
    #[serde(default)]
    pub daily_ids: Vec<String>,
    #[serde(default)]
    pub folder: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub pinned: bool,
    /// 生成这份周报时选中的排期条目快照；后续修改排期池不会改写历史报告。
    #[serde(default)]
    pub plan_items: Vec<ScheduleItem>,
}

impl ReportRecord {
    fn summary(&self) -> ReportSummary {
        let kind = normalize_report_kind(&self.kind);
        let excerpt: String = if !self.result.report.summary.trim().is_empty() {
            self.result
                .report
                .summary
                .trim()
                .chars()
                .take(140)
                .collect()
        } else {
            self.markdown
                .lines()
                .map(str::trim)
                .find(|line| !line.is_empty() && !line.starts_with('#'))
                .unwrap_or("")
                .chars()
                .take(140)
                .collect()
        };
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
            kind: kind.to_string(),
            report_date: self.report_date.clone(),
            daily_ids: self.daily_ids.clone(),
            folder: normalize_folder(&self.folder),
            tags: self.tags.clone(),
            pinned: self.pinned,
            excerpt,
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
    pub kind: String,
    pub report_date: String,
    pub daily_ids: Vec<String>,
    pub folder: String,
    pub tags: Vec<String>,
    pub pinned: bool,
    pub excerpt: String,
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
    markdown: Option<String>,
    #[serde(default)]
    brief_body: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct UpdateReportMetaParams {
    id: String,
    #[serde(default)]
    title: Option<String>,
    #[serde(default)]
    folder: Option<String>,
    #[serde(default)]
    tags: Option<Vec<String>>,
    #[serde(default)]
    pinned: Option<bool>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveArchiveParams {
    #[serde(default)]
    pub parent: String,
    pub title: String,
    #[serde(default)]
    pub format: String,
    #[serde(default)]
    pub kind: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScheduleDoc {
    pub id: String,
    pub created_at: i64,
    pub updated_at: i64,
    pub title: String,
    pub source_kind: String,
    pub file_name: String,
    pub content_hash: String,
    pub week_scope: String,
    pub status: String,
    #[serde(default)]
    pub raw_text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScheduleDocSummary {
    pub id: String,
    pub created_at: i64,
    pub updated_at: i64,
    pub title: String,
    pub source_kind: String,
    pub file_name: String,
    pub content_hash: String,
    pub week_scope: String,
    pub status: String,
    pub item_count: usize,
    pub mine_count: usize,
    pub excerpt: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ScheduleItem {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub doc_id: String,
    #[serde(default)]
    pub doc_title: String,
    #[serde(default)]
    pub created_at: i64,
    #[serde(default)]
    pub updated_at: i64,
    #[serde(default)]
    pub sort_order: i64,
    #[serde(default)]
    pub task: String,
    #[serde(default)]
    pub project: String,
    #[serde(default)]
    pub module: String,
    #[serde(default)]
    pub owner: String,
    #[serde(default)]
    pub week_start: String,
    #[serde(default)]
    pub week_end: String,
    #[serde(default)]
    pub week_label: String,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub mine: bool,
    #[serde(default)]
    pub mine_override: i64,
    #[serde(default)]
    pub source_ref: String,
    #[serde(default)]
    pub raw_text: String,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub stage: String,
    #[serde(default)]
    pub platform: String,
    #[serde(default)]
    pub nature: String,
    #[serde(default)]
    pub prerequisite: String,
    #[serde(default)]
    pub wave: String,
    #[serde(default)]
    pub complexity: String,
    #[serde(default)]
    pub deadline: String,
    #[serde(default)]
    pub estimated_days: String,
    #[serde(default)]
    pub linked_items: String,
    #[serde(default)]
    pub delivery_note: String,
    #[serde(default)]
    pub checklist: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ScheduleDraftItem {
    #[serde(default)]
    pub task: String,
    #[serde(default)]
    pub project: String,
    #[serde(default)]
    pub module: String,
    #[serde(default)]
    pub owner: String,
    #[serde(default)]
    pub week_start: String,
    #[serde(default)]
    pub week_end: String,
    #[serde(default)]
    pub week_label: String,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub mine: bool,
    #[serde(default)]
    pub mine_override: i64,
    #[serde(default)]
    pub source_ref: String,
    #[serde(default)]
    pub raw_text: String,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub stage: String,
    #[serde(default)]
    pub platform: String,
    #[serde(default)]
    pub nature: String,
    #[serde(default)]
    pub prerequisite: String,
    #[serde(default)]
    pub wave: String,
    #[serde(default)]
    pub complexity: String,
    #[serde(default)]
    pub deadline: String,
    #[serde(default)]
    pub estimated_days: String,
    #[serde(default)]
    pub linked_items: String,
    #[serde(default)]
    pub delivery_note: String,
    #[serde(default)]
    pub checklist: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScheduleDocDetail {
    pub doc: ScheduleDoc,
    pub items: Vec<ScheduleItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScheduleImportDoc {
    pub source_kind: String,
    pub file_name: String,
    pub title: String,
    pub raw_text: String,
    pub week_scope: String,
    pub content_hash: String,
    pub source_path: String,
    pub duplicate_of: String,
    pub warnings: Vec<String>,
    pub items: Vec<ScheduleDraftItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScheduleImportPreview {
    pub docs: Vec<ScheduleImportDoc>,
    pub errors: Vec<String>,
    pub author_terms: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanCandidates {
    pub target_start: String,
    pub target_end: String,
    pub matched: Vec<ScheduleItem>,
    pub pending: Vec<ScheduleItem>,
    pub author_terms: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PreviewScheduleParams {
    #[serde(default)]
    paths: Vec<String>,
    #[serde(default)]
    text: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    week_scope: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ScheduleIdParams {
    id: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SaveScheduleSourceParams {
    #[serde(default)]
    title: String,
    #[serde(default)]
    source_kind: String,
    #[serde(default)]
    file_name: String,
    #[serde(default)]
    content_hash: String,
    #[serde(default)]
    raw_text: String,
    #[serde(default)]
    week_scope: String,
    #[serde(default)]
    source_path: Option<String>,
    #[serde(default)]
    items: Vec<ScheduleDraftItem>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct UpdateScheduleSourceParams {
    id: String,
    #[serde(default)]
    title: Option<String>,
    #[serde(default)]
    week_scope: Option<String>,
    #[serde(default)]
    status: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CreateScheduleItemParams {
    doc_id: String,
    #[serde(default)]
    task: String,
    #[serde(default)]
    project: String,
    #[serde(default)]
    module: String,
    #[serde(default)]
    owner: String,
    #[serde(default)]
    week_start: String,
    #[serde(default)]
    week_end: String,
    #[serde(default)]
    week_label: String,
    #[serde(default)]
    status: String,
    #[serde(default)]
    mine_override: i64,
    #[serde(default)]
    note: String,
    #[serde(default)]
    stage: String,
    #[serde(default)]
    platform: String,
    #[serde(default)]
    nature: String,
    #[serde(default)]
    prerequisite: String,
    #[serde(default)]
    wave: String,
    #[serde(default)]
    complexity: String,
    #[serde(default)]
    deadline: String,
    #[serde(default)]
    estimated_days: String,
    #[serde(default)]
    linked_items: String,
    #[serde(default)]
    delivery_note: String,
    #[serde(default)]
    checklist: Vec<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct UpdateScheduleItemParams {
    id: String,
    #[serde(default)]
    task: Option<String>,
    #[serde(default)]
    project: Option<String>,
    #[serde(default)]
    module: Option<String>,
    #[serde(default)]
    owner: Option<String>,
    #[serde(default)]
    week_start: Option<String>,
    #[serde(default)]
    week_end: Option<String>,
    #[serde(default)]
    week_label: Option<String>,
    #[serde(default)]
    status: Option<String>,
    #[serde(default)]
    mine_override: Option<i64>,
    #[serde(default)]
    note: Option<String>,
    #[serde(default)]
    stage: Option<String>,
    #[serde(default)]
    platform: Option<String>,
    #[serde(default)]
    nature: Option<String>,
    #[serde(default)]
    prerequisite: Option<String>,
    #[serde(default)]
    wave: Option<String>,
    #[serde(default)]
    complexity: Option<String>,
    #[serde(default)]
    deadline: Option<String>,
    #[serde(default)]
    estimated_days: Option<String>,
    #[serde(default)]
    linked_items: Option<String>,
    #[serde(default)]
    delivery_note: Option<String>,
    #[serde(default)]
    checklist: Option<Vec<String>>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ListPlanCandidatesParams {
    #[serde(default)]
    since: String,
    #[serde(default)]
    until: String,
}

const MAX_ARCHIVE_BYTES: usize = 512 * 1024;

fn without_front_matter(content: &str) -> &str {
    let content = content.trim_start_matches('\u{feff}');
    let trimmed = content.trim_start_matches(['\r', '\n']);
    let Some(rest) = trimmed.strip_prefix("---") else {
        return content;
    };
    let Some(rest) = rest
        .strip_prefix('\n')
        .or_else(|| rest.strip_prefix("\r\n"))
    else {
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
#[cfg(test)]
pub fn archive_content(content: &str, format: &str) -> Result<(String, Vec<&'static str>), String> {
    archive_content_for(content, format, "weekly")
}

pub fn archive_content_for(
    content: &str,
    format: &str,
    kind: &str,
) -> Result<(String, Vec<&'static str>), String> {
    if content.len() > MAX_ARCHIVE_BYTES {
        return Err("归档内容超过 512 KiB".into());
    }
    let body = without_front_matter(content).trim_start();
    if body.trim().is_empty() {
        return Err("归档内容为空".into());
    }
    let kind_tag = if normalize_report_kind(kind) == "daily" {
        "日报"
    } else {
        "周报"
    };
    match format.trim().to_ascii_lowercase().as_str() {
        "html" | "html-note" => {
            if !body.to_ascii_lowercase().contains("<html") {
                return Err("HTML 归档缺少完整的 html 文档".into());
            }
            Ok((body.to_string(), vec!["格式/HTML", kind_tag]))
        }
        "" | "md" | "markdown" => Ok((body.to_string(), vec![kind_tag])),
        other => Err(format!("不支持的归档格式：{other}")),
    }
}

pub struct WeekPaneService {
    root: PathBuf,
    state: Mutex<Registry>,
    conn: Mutex<Connection>,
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
    pub fn open(root: PathBuf, db_path: &Path) -> Result<Self, String> {
        fs::create_dir_all(&root)
            .map_err(|error| format!("无法创建 WeekPane 目录：{error}"))?;
        let state = fs::read_to_string(root.join("recent.json"))
            .ok()
            .and_then(|text| serde_json::from_str::<Registry>(&text).ok())
            .unwrap_or_default();
        let conn = open_db(db_path)?;
        conn.execute_batch(SCHEMA)
            .map_err(|error| format!("无法初始化 WeekPane 数据库：{error}"))?;
        ensure_schedule_migrations(&conn)?;
        migrate_legacy_reports(&conn, &root)?;
        Ok(Self {
            root,
            state: Mutex::new(state),
            conn: Mutex::new(conn),
            cancels: Mutex::new(HashMap::new()),
        })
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
            "listSelected" => encode(Ok(self.selected())),
            "saveSelection" => {
                let input: SelectionParams = decode(params)?;
                encode(self.save_selection(input.paths))
            }
            "getAuthorFilter" => encode(Ok(self.author_filter())),
            "saveAuthorFilter" => {
                let input: SaveAuthorFilterParams = decode(params)?;
                encode(self.save_author_filter(&input.author))
            }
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
                encode(self.save_report_draft(
                    &input.id,
                    input.markdown.as_deref(),
                    input.brief_body.as_deref(),
                ))
            }
            "updateReportMeta" => {
                let input: UpdateReportMetaParams = decode(params)?;
                encode(self.update_report_meta(input))
            }
            "previewScheduleImport" => {
                let input: PreviewScheduleParams = decode(params)?;
                encode(Ok(self.preview_schedule_import(input)))
            }
            "saveScheduleSource" => {
                let input: SaveScheduleSourceParams = decode(params)?;
                encode(self.save_schedule_source(input))
            }
            "listScheduleSources" => encode(Ok(self.list_schedule_sources())),
            "getScheduleSource" => {
                let input: ScheduleIdParams = decode(params)?;
                encode(self.get_schedule_source(&input.id))
            }
            "updateScheduleSource" => {
                let input: UpdateScheduleSourceParams = decode(params)?;
                encode(self.update_schedule_source(input))
            }
            "deleteScheduleSource" => {
                let input: ScheduleIdParams = decode(params)?;
                encode(self.delete_schedule_source(&input.id))
            }
            "createScheduleItem" => {
                let input: CreateScheduleItemParams = decode(params)?;
                encode(self.create_schedule_item(input))
            }
            "updateScheduleItem" => {
                let input: UpdateScheduleItemParams = decode(params)?;
                encode(self.update_schedule_item(input))
            }
            "deleteScheduleItem" => {
                let input: ScheduleIdParams = decode(params)?;
                encode(self.delete_schedule_item(&input.id))
            }
            "listNextWeekPlanCandidates" => {
                let input: ListPlanCandidatesParams = decode(params)?;
                encode(Ok(self.list_plan_candidates(&input.since, &input.until)))
            }
            "pickRepo" => Err("请通过宿主选择目录".into()),
            "pickScheduleFiles" => Err("请通过宿主选择排期文件".into()),
            _ => Err(format!("不支持的 WeekPane 操作：{method}")),
        }
    }

    pub fn recent(&self) -> Vec<RecentRepo> {
        self.state
            .lock()
            .map(|state| state.repos.clone())
            .unwrap_or_default()
    }

    /// Returns the persisted project selection. Older `recent.json` files
    /// have no selection yet, so they keep the pre-selection behaviour of
    /// restoring only the most recently used project.
    pub fn selected(&self) -> Vec<String> {
        match self.state.lock() {
            Ok(state) => match &state.selection {
                Some(paths) => paths.clone(),
                None => state.repos.iter().take(1).map(|repo| repo.path.clone()).collect(),
            },
            Err(_) => Vec::new(),
        }
    }

    /// Persists the selected project paths (at most `MAX_REPOS`, trimmed,
    /// de-duplicated case-insensitively with slash direction normalised).
    pub fn save_selection(&self, raw_paths: Vec<String>) -> Result<Vec<String>, String> {
        let mut paths = Vec::new();
        let mut seen = BTreeSet::new();
        for raw in raw_paths {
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
        if paths.len() > MAX_REPOS {
            return Err(format!("最多同时选择 {MAX_REPOS} 个项目"));
        }
        let mut state = self.state.lock().map_err(|_| "最近项目锁损坏")?;
        state.selection = Some(paths.clone());
        let text = serde_json::to_string_pretty(&*state).map_err(|error| error.to_string())?;
        fs::create_dir_all(&self.root)
            .map_err(|error| format!("无法创建 WeekPane 目录：{error}"))?;
        fs::write(self.root.join("recent.json"), text)
            .map_err(|error| format!("无法保存项目选择：{error}"))?;
        Ok(paths)
    }

    /// Returns the persisted author filter, or `None` when the user has not
    /// saved one yet and the workbench should keep following the repo's
    /// git user.name.
    pub fn author_filter(&self) -> Option<String> {
        self.state
            .lock()
            .ok()
            .and_then(|state| state.author_filter.clone())
    }

    /// Persists the author filter. Multiple literal author names/emails can
    /// be separated by `、` `,` `，` `;` `；` or `|`; an empty value stores an
    /// explicit all-authors choice.
    pub fn save_author_filter(&self, raw: &str) -> Result<String, String> {
        let normalized = normalize_author_filter(raw)?;
        let mut state = self.state.lock().map_err(|_| "最近项目锁损坏")?;
        state.author_filter = Some(normalized.clone());
        let text = serde_json::to_string_pretty(&*state).map_err(|error| error.to_string())?;
        fs::create_dir_all(&self.root)
            .map_err(|error| format!("无法创建 WeekPane 目录：{error}"))?;
        fs::write(self.root.join("recent.json"), text)
            .map_err(|error| format!("无法保存作者筛选：{error}"))?;
        // 排期池的“我的部分”沿用同一份作者名单；名单变化后立即重算已入库条目。
        let terms = author_terms(&normalized).unwrap_or_default();
        if let Ok(conn) = self.lock_conn() {
            let _ = recompute_schedule_mine(&conn, &terms);
        }
        Ok(normalized)
    }

    pub fn list_reports(&self) -> Vec<ReportSummary> {
        let Ok(conn) = self.lock_conn() else {
            return Vec::new();
        };
        let mut reports = read_all_records(&conn)
            .into_iter()
            .map(|record| record.summary())
            .collect::<Vec<_>>();
        reports.sort_by(|left, right| {
            right
                .pinned
                .cmp(&left.pinned)
                .then_with(|| right.updated_at.cmp(&left.updated_at))
                .then_with(|| right.created_at.cmp(&left.created_at))
                .then_with(|| left.id.cmp(&right.id))
        });
        reports
    }

    pub fn load_report(&self, raw_id: &str) -> Result<ReportRecord, String> {
        let id = validate_report_id(raw_id)?;
        let conn = self.lock_conn()?;
        let mut record = read_record(&conn, id)?;
        sanitize_daily_record(&mut record);
        Ok(record)
    }

    pub fn delete_report(&self, raw_id: &str) -> Result<bool, String> {
        let id = validate_report_id(raw_id)?;
        let conn = self.lock_conn()?;
        let deleted = conn
            .execute("DELETE FROM weekpane_reports WHERE id = ?1", [id])
            .map_err(|error| format!("无法删除报告记录：{error}"))?;
        Ok(deleted > 0)
    }

    pub fn save_report_draft(
        &self,
        raw_id: &str,
        markdown: Option<&str>,
        brief_body: Option<&str>,
    ) -> Result<ReportSummary, String> {
        let id = validate_report_id(raw_id)?;
        if markdown.is_none() && brief_body.is_none() {
            return Err("没有可保存的草稿内容".into());
        }
        if markdown.is_some_and(|value| value.chars().count() > MAX_DRAFT_CHARS) {
            return Err("周报草稿过长，无法保存".into());
        }
        if brief_body.is_some_and(|value| value.chars().count() > MAX_DRAFT_CHARS) {
            return Err("周报短版过长，无法保存".into());
        }
        let conn = self.lock_conn()?;
        let mut record = read_record(&conn, id)?;
        let is_daily = normalize_report_kind(&record.kind) == "daily";
        if let Some(markdown) = markdown {
            record.markdown = if is_daily {
                strip_daily_plan_markdown(markdown)
            } else {
                markdown.to_string()
            };
        }
        if let Some(brief_body) = brief_body {
            record.brief_body = brief_body.to_string();
        }
        if is_daily {
            strip_daily_plan_fields(&mut record.result.report);
        }
        record.updated_at = now_seconds();
        record.result.saved_at = record.updated_at;
        let summary = record.summary();
        persist_record(&conn, &record)?;
        Ok(summary)
    }

    fn update_report_meta(&self, input: UpdateReportMetaParams) -> Result<ReportSummary, String> {
        let id = validate_report_id(&input.id)?;
        let conn = self.lock_conn()?;
        let mut record = read_record(&conn, id)?;
        if let Some(title) = input.title {
            let title = title.trim().chars().take(120).collect::<String>();
            if title.is_empty() {
                return Err("报告标题不能为空".into());
            }
            record.title = title;
        }
        if let Some(folder) = input.folder {
            record.folder = normalize_folder(&folder);
        }
        if let Some(tags) = input.tags {
            record.tags = normalize_tags(tags);
        }
        if let Some(pinned) = input.pinned {
            record.pinned = pinned;
        }
        record.updated_at = now_seconds();
        let summary = record.summary();
        persist_record(&conn, &record)?;
        Ok(summary)
    }

    fn save_report(
        &self,
        input: &GenerateParams,
        scan: &ScanResult,
        result: &GenerateResult,
        plan_items: &[ScheduleItem],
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
            brief_body: String::new(),
            kind: normalize_report_kind(&input.kind).to_string(),
            report_date: if normalize_report_kind(&input.kind) == "daily" {
                report_date_from_input(input)?
            } else {
                String::new()
            },
            daily_ids: if normalize_report_kind(&input.kind) == "daily" {
                Vec::new()
            } else {
                normalize_daily_ids(&input.daily_ids)
            },
            folder: "待整理".into(),
            tags: Vec::new(),
            pinned: false,
            plan_items: plan_items.to_vec(),
        };
        let summary = record.summary();
        let conn = self.lock_conn()?;
        persist_record(&conn, &record)?;
        Ok(summary)
    }

    fn lock_conn(&self) -> Result<std::sync::MutexGuard<'_, Connection>, String> {
        self.conn
            .lock()
            .map_err(|_| "报告库锁损坏".to_string())
    }

    fn load_daily_reports(&self, ids: &[String]) -> Result<Vec<ReportRecord>, String> {
        let mut records = Vec::new();
        for id in normalize_daily_ids(ids) {
            let record = self.load_report(&id)?;
            if normalize_report_kind(&record.kind) != "daily" {
                return Err(format!("所选记录不是日报：{id}"));
            }
            records.push(record);
        }
        Ok(records)
    }

    fn author_terms_now(&self) -> Vec<String> {
        self.author_filter()
            .as_deref()
            .and_then(|raw| author_terms(raw).ok())
            .unwrap_or_default()
    }

    fn preview_schedule_import(&self, input: PreviewScheduleParams) -> ScheduleImportPreview {
        let terms = self.author_terms_now();
        let mut docs = Vec::new();
        let mut errors = Vec::new();
        let duplicates: HashMap<String, String> = match self.lock_conn() {
            Ok(conn) => {
                let mut map = HashMap::new();
                if let Ok(mut statement) = conn.prepare(
                    "SELECT content_hash, title FROM weekpane_schedule_docs
                     WHERE content_hash <> '' ORDER BY updated_at DESC",
                ) {
                    if let Ok(rows) = statement.query_map([], |row| {
                        Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
                    }) {
                        for (hash, title) in rows.filter_map(Result::ok) {
                            map.entry(hash).or_insert(title);
                        }
                    }
                }
                map
            }
            Err(error) => {
                errors.push(error);
                HashMap::new()
            }
        };
        for raw_path in input.paths.iter().take(16) {
            let path = raw_path.trim();
            if path.is_empty() {
                continue;
            }
            match preview_schedule_file(Path::new(path), &terms, &input.week_scope, &duplicates) {
                Ok(doc) => docs.push(doc),
                Err(error) => errors.push(format!("{path}：{error}")),
            }
        }
        if !input.text.trim().is_empty() {
            docs.push(preview_schedule_text(
                &input.text,
                &input.title,
                &input.week_scope,
                &terms,
                &duplicates,
            ));
        }
        if docs.is_empty() && errors.is_empty() {
            errors.push("请选择排期文件，或粘贴排期文本".into());
        }
        ScheduleImportPreview {
            docs,
            errors,
            author_terms: terms,
        }
    }

    fn save_schedule_source(
        &self,
        input: SaveScheduleSourceParams,
    ) -> Result<ScheduleDocDetail, String> {
        let terms = self.author_terms_now();
        let title = clean_schedule_title(&input.title, &input.file_name, &input.raw_text);
        let file_name = schedule_file_name(&input.file_name);
        let source_kind = normalize_source_kind(&input.source_kind, &file_name);
        let week_scope = clean_week_scope(&input.week_scope);
        let raw_text: String = input.raw_text.chars().take(MAX_SCHEDULE_RAW_CHARS).collect();
        let content_hash = if input.content_hash.trim().is_empty() {
            sha256_hex(raw_text.as_bytes())
        } else {
            input
                .content_hash
                .trim()
                .chars()
                .filter(|ch| ch.is_ascii_hexdigit())
                .take(64)
                .collect::<String>()
                .to_lowercase()
        };
        let now = now_seconds();
        let doc_id = format!("sd-{}", uuid::Uuid::new_v4().simple());
        let items = normalize_schedule_drafts(&input.items, &terms, now);
        if items.is_empty() && raw_text.trim().is_empty() {
            return Err("排期内容为空，没有可保存的文档或任务".into());
        }

        let mut stored_file = String::new();
        if let Some(source_path) = input.source_path.as_deref().map(str::trim).filter(|p| !p.is_empty()) {
            let source = Path::new(source_path);
            let is_file = fs::metadata(source).map(|meta| meta.is_file()).unwrap_or(false);
            if is_file {
                let ext = schedule_extension(source);
                if !is_supported_schedule_extension(&ext) {
                    return Err("不支持的排期文件类型".into());
                }
                let schedules_dir = self.root.join("schedules");
                fs::create_dir_all(&schedules_dir)
                    .map_err(|error| format!("无法创建排期文件目录：{error}"))?;
                let relative = format!("schedules/{doc_id}.{ext}");
                let target = self.root.join(&relative);
                fs::copy(source, &target)
                    .map_err(|error| format!("无法保留原始排期文件：{error}"))?;
                stored_file = relative;
            }
        }

        let mut conn = self.lock_conn()?;
        let tx = conn
            .transaction()
            .map_err(|error| format!("无法写入排期池：{error}"))?;
        tx.execute(
            "INSERT INTO weekpane_schedule_docs
               (id, created_at, updated_at, title, source_kind, file_name, content_hash,
                week_scope, status, raw_text, stored_file)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 'active', ?9, ?10)",
            params![
                doc_id,
                now,
                now,
                title,
                source_kind,
                file_name,
                content_hash,
                week_scope,
                raw_text,
                stored_file,
            ],
        )
        .map_err(|error| format!("无法保存排期文档：{error}"))?;
        for (index, mut item) in items.into_iter().enumerate() {
            item.id = format!("si-{}", uuid::Uuid::new_v4().simple());
            item.doc_id = doc_id.clone();
            item.created_at = now;
            item.updated_at = now;
            item.sort_order = index as i64;
            insert_schedule_item(&tx, &item)?;
        }
        tx.commit()
            .map_err(|error| format!("无法保存排期池：{error}"))?;
        drop(conn);
        self.get_schedule_source(&doc_id)
    }

    fn list_schedule_sources(&self) -> Vec<ScheduleDocSummary> {
        let Ok(conn) = self.lock_conn() else {
            return Vec::new();
        };
        let Ok(mut statement) = conn.prepare(
            "SELECT d.id, d.created_at, d.updated_at, d.title, d.source_kind, d.file_name,
                    d.content_hash, d.week_scope, d.status, d.raw_text,
                    (SELECT COUNT(*) FROM weekpane_schedule_items i WHERE i.doc_id = d.id),
                    (SELECT COUNT(*) FROM weekpane_schedule_items i WHERE i.doc_id = d.id AND i.mine = 1)
             FROM weekpane_schedule_docs d
             ORDER BY (d.status = 'active') DESC, d.updated_at DESC, d.created_at DESC",
        ) else {
            return Vec::new();
        };
        let Ok(rows) = statement.query_map([], |row| {
            let raw: String = row.get(9)?;
            let excerpt: String = raw.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(90).collect();
            Ok(ScheduleDocSummary {
                id: row.get(0)?,
                created_at: row.get(1)?,
                updated_at: row.get(2)?,
                title: row.get(3)?,
                source_kind: row.get(4)?,
                file_name: row.get(5)?,
                content_hash: row.get(6)?,
                week_scope: row.get(7)?,
                status: row.get(8)?,
                excerpt,
                item_count: row.get::<_, i64>(10)? as usize,
                mine_count: row.get::<_, i64>(11)? as usize,
            })
        }) else {
            return Vec::new();
        };
        rows.filter_map(Result::ok).collect()
    }

    fn get_schedule_source(&self, raw_id: &str) -> Result<ScheduleDocDetail, String> {
        let id = validate_schedule_id(raw_id)?;
        let conn = self.lock_conn()?;
        let doc = read_schedule_doc(&conn, id)?;
        let items = read_schedule_items(&conn, Some(id), &self.author_terms_now())?;
        Ok(ScheduleDocDetail { doc, items })
    }

    fn update_schedule_source(
        &self,
        input: UpdateScheduleSourceParams,
    ) -> Result<ScheduleDocSummary, String> {
        let id = validate_schedule_id(&input.id)?;
        let conn = self.lock_conn()?;
        let mut doc = read_schedule_doc(&conn, id)?;
        if let Some(title) = input.title {
            let next = title.trim().chars().filter(|ch| !ch.is_control()).take(120).collect::<String>();
            if next.is_empty() {
                return Err("排期文档标题不能为空".into());
            }
            doc.title = next;
        }
        if let Some(scope) = input.week_scope {
            doc.week_scope = clean_week_scope(&scope);
        }
        if let Some(status) = input.status {
            doc.status = normalize_doc_status(&status);
        }
        doc.updated_at = now_seconds();
        conn.execute(
            "UPDATE weekpane_schedule_docs
             SET updated_at = ?1, title = ?2, week_scope = ?3, status = ?4
             WHERE id = ?5",
            params![doc.updated_at, doc.title, doc.week_scope, doc.status, id],
        )
        .map_err(|error| format!("无法更新排期文档：{error}"))?;
        read_schedule_doc_summary(&conn, id)
    }

    fn delete_schedule_source(&self, raw_id: &str) -> Result<bool, String> {
        let id = validate_schedule_id(raw_id)?;
        let mut conn = self.lock_conn()?;
        let stored: Option<String> = conn
            .query_row(
                "SELECT stored_file FROM weekpane_schedule_docs WHERE id = ?1",
                [id],
                |row| row.get(0),
            )
            .optional()
            .map_err(|error| format!("无法读取排期文档：{error}"))?;
        let Some(stored) = stored else {
            return Ok(false);
        };
        let tx = conn
            .transaction()
            .map_err(|error| format!("无法删除排期文档：{error}"))?;
        tx.execute("DELETE FROM weekpane_schedule_items WHERE doc_id = ?1", [id])
            .map_err(|error| format!("无法删除排期条目：{error}"))?;
        let deleted = tx
            .execute("DELETE FROM weekpane_schedule_docs WHERE id = ?1", [id])
            .map_err(|error| format!("无法删除排期文档：{error}"))?;
        tx.commit()
            .map_err(|error| format!("无法删除排期文档：{error}"))?;
        drop(conn);
        if stored.starts_with("schedules/") && !stored.contains("..") {
            let path = self.root.join(&stored);
            if path.starts_with(self.root.join("schedules")) {
                let _ = fs::remove_file(path);
            }
        }
        Ok(deleted > 0)
    }

    fn create_schedule_item(
        &self,
        input: CreateScheduleItemParams,
    ) -> Result<ScheduleItem, String> {
        let doc_id = validate_schedule_id(&input.doc_id)?;
        let conn = self.lock_conn()?;
        let doc = read_schedule_doc(&conn, doc_id)?;
        let terms = self.author_terms_now();
        let now = now_seconds();
        let task = clean_schedule_field(&input.task, 300);
        if task.is_empty() {
            return Err("任务内容不能为空".into());
        }
        let owner = clean_schedule_field(&input.owner, 120);
        let raw = task.clone();
        let mine_override = normalize_mine_override(input.mine_override);
        let (mut week_start, mut week_end) = normalize_week_pair(&input.week_start, &input.week_end);
        let mut week_label = clean_schedule_field(&input.week_label, 80);
        if week_start.is_empty() && week_end.is_empty() {
            let hint_year = extract_year_hint(&format!("{} {}", doc.title, doc.file_name));
            if let Some((start, end)) = parse_week_scope_from_text(&doc.week_scope, hint_year)
                .or_else(|| parse_week_scope_from_text(&raw, hint_year))
            {
                week_start = start;
                week_end = end;
                if week_label.is_empty() {
                    week_label = clean_week_scope(&doc.week_scope);
                }
            }
        }
        let sort_order: i64 = conn
            .query_row(
                "SELECT COALESCE(MAX(sort_order), -1) + 1 FROM weekpane_schedule_items WHERE doc_id = ?1",
                [doc_id],
                |row| row.get(0),
            )
            .unwrap_or(0);
        let item = ScheduleItem {
            id: format!("si-{}", uuid::Uuid::new_v4().simple()),
            doc_id: doc_id.to_string(),
            doc_title: doc.title.clone(),
            created_at: now,
            updated_at: now,
            sort_order,
            task: task.clone(),
            project: clean_schedule_field(&input.project, 120),
            module: clean_schedule_field(&input.module, 120),
            owner: owner.clone(),
            week_start,
            week_end,
            week_label,
            status: normalize_item_status(&input.status, "candidate"),
            mine: effective_mine(mine_override, &owner, &raw, &terms),
            mine_override,
            source_ref: "手动添加".into(),
            raw_text: raw,
            note: clean_schedule_field(&input.note, 500),
            stage: clean_schedule_inline(&input.stage, 120),
            platform: clean_schedule_inline(&input.platform, 80),
            nature: clean_schedule_inline(&input.nature, 80),
            prerequisite: clean_schedule_inline(&input.prerequisite, 300),
            wave: clean_schedule_inline(&input.wave, 80),
            complexity: clean_schedule_inline(&input.complexity, 40),
            deadline: clean_schedule_inline(&input.deadline, 40),
            estimated_days: clean_schedule_inline(&input.estimated_days, 40),
            linked_items: clean_schedule_inline(&input.linked_items, 160),
            delivery_note: clean_schedule_field(&input.delivery_note, 1_000),
            checklist: normalize_schedule_checklist(&input.checklist),
        };
        insert_schedule_item(&conn, &item)?;
        conn.execute(
            "UPDATE weekpane_schedule_docs SET updated_at = ?1 WHERE id = ?2",
            params![now, doc_id],
        )
        .map_err(|error| format!("无法更新排期文档：{error}"))?;
        Ok(item)
    }

    fn update_schedule_item(
        &self,
        input: UpdateScheduleItemParams,
    ) -> Result<ScheduleItem, String> {
        let id = validate_schedule_id(&input.id)?;
        let conn = self.lock_conn()?;
        let mut item = read_schedule_item(&conn, id)?;
        let terms = self.author_terms_now();
        if let Some(task) = input.task {
            let next = clean_schedule_field(&task, 300);
            if next.is_empty() {
                return Err("任务内容不能为空".into());
            }
            item.task = next;
        }
        if let Some(project) = input.project {
            item.project = clean_schedule_field(&project, 120);
        }
        if let Some(module) = input.module {
            item.module = clean_schedule_field(&module, 120);
        }
        if let Some(owner) = input.owner {
            item.owner = clean_schedule_field(&owner, 120);
        }
        if input.week_start.is_some() || input.week_end.is_some() {
            let start = input.week_start.unwrap_or_else(|| item.week_start.clone());
            let end = input.week_end.unwrap_or_else(|| item.week_end.clone());
            let (normalized_start, normalized_end) = normalize_week_pair(&start, &end);
            item.week_start = normalized_start;
            item.week_end = normalized_end;
        }
        if let Some(label) = input.week_label {
            item.week_label = clean_schedule_field(&label, 80);
        }
        if let Some(status) = input.status {
            item.status = normalize_item_status(&status, &item.status);
        }
        if let Some(note) = input.note {
            item.note = clean_schedule_field(&note, 500);
        }
        if let Some(stage) = input.stage {
            item.stage = clean_schedule_inline(&stage, 120);
        }
        if let Some(platform) = input.platform {
            item.platform = clean_schedule_inline(&platform, 80);
        }
        if let Some(nature) = input.nature {
            item.nature = clean_schedule_inline(&nature, 80);
        }
        if let Some(prerequisite) = input.prerequisite {
            item.prerequisite = clean_schedule_inline(&prerequisite, 300);
        }
        if let Some(wave) = input.wave {
            item.wave = clean_schedule_inline(&wave, 80);
        }
        if let Some(complexity) = input.complexity {
            item.complexity = clean_schedule_inline(&complexity, 40);
        }
        if let Some(deadline) = input.deadline {
            item.deadline = clean_schedule_inline(&deadline, 40);
        }
        if let Some(estimated_days) = input.estimated_days {
            item.estimated_days = clean_schedule_inline(&estimated_days, 40);
        }
        if let Some(linked_items) = input.linked_items {
            item.linked_items = clean_schedule_inline(&linked_items, 160);
        }
        if let Some(delivery_note) = input.delivery_note {
            item.delivery_note = clean_schedule_field(&delivery_note, 1_000);
        }
        if let Some(checklist) = input.checklist {
            item.checklist = normalize_schedule_checklist(&checklist);
        }
        if let Some(value) = input.mine_override {
            item.mine_override = normalize_mine_override(value);
        }
        item.mine = effective_mine(item.mine_override, &item.owner, &item.raw_text, &terms);
        item.updated_at = now_seconds();
        conn.execute(
            "UPDATE weekpane_schedule_items
             SET updated_at = ?1, task = ?2, project = ?3, module = ?4, owner = ?5,
                 week_start = ?6, week_end = ?7, week_label = ?8, status = ?9,
                 mine = ?10, mine_override = ?11, note = ?12,
                 stage = ?13, platform = ?14, nature = ?15, prerequisite = ?16,
                 wave = ?17, complexity = ?18, deadline = ?19, estimated_days = ?20,
                 linked_items = ?21, delivery_note = ?22, checklist_json = ?23
             WHERE id = ?24",
            params![
                item.updated_at,
                item.task,
                item.project,
                item.module,
                item.owner,
                item.week_start,
                item.week_end,
                item.week_label,
                item.status,
                i64::from(item.mine),
                item.mine_override,
                item.note,
                item.stage,
                item.platform,
                item.nature,
                item.prerequisite,
                item.wave,
                item.complexity,
                item.deadline,
                item.estimated_days,
                item.linked_items,
                item.delivery_note,
                schedule_checklist_json(&item.checklist),
                id,
            ],
        )
        .map_err(|error| format!("无法更新排期条目：{error}"))?;
        conn.execute(
            "UPDATE weekpane_schedule_docs SET updated_at = ?1 WHERE id = ?2",
            params![item.updated_at, item.doc_id],
        )
        .map_err(|error| format!("无法更新排期文档：{error}"))?;
        Ok(item)
    }

    fn delete_schedule_item(&self, raw_id: &str) -> Result<bool, String> {
        let id = validate_schedule_id(raw_id)?;
        let conn = self.lock_conn()?;
        let doc_id: Option<String> = conn
            .query_row(
                "SELECT doc_id FROM weekpane_schedule_items WHERE id = ?1",
                [id],
                |row| row.get(0),
            )
            .optional()
            .map_err(|error| format!("无法读取排期条目：{error}"))?;
        let Some(doc_id) = doc_id else {
            return Ok(false);
        };
        let deleted = conn
            .execute("DELETE FROM weekpane_schedule_items WHERE id = ?1", [id])
            .map_err(|error| format!("无法删除排期条目：{error}"))?;
        let _ = conn.execute(
            "UPDATE weekpane_schedule_docs SET updated_at = ?1 WHERE id = ?2",
            params![now_seconds(), doc_id],
        );
        Ok(deleted > 0)
    }

    fn load_plan_items(&self, ids: &[String]) -> Result<Vec<ScheduleItem>, String> {
        let mut seen = BTreeSet::new();
        let mut ordered = Vec::new();
        for raw in ids {
            let id = validate_schedule_id(raw)?;
            if seen.insert(id.to_string()) {
                ordered.push(id.to_string());
            }
        }
        if ordered.is_empty() {
            return Ok(Vec::new());
        }
        if ordered.len() > MAX_SCHEDULE_PLAN_ITEMS {
            return Err(format!("一次最多纳入 {MAX_SCHEDULE_PLAN_ITEMS} 条排期任务"));
        }
        let conn = self.lock_conn()?;
        let terms = self.author_terms_now();
        let mut items = Vec::with_capacity(ordered.len());
        for id in ordered {
            let mut item = read_schedule_item(&conn, &id)?;
            let status: String = conn
                .query_row(
                    "SELECT status FROM weekpane_schedule_docs WHERE id = ?1",
                    [&item.doc_id],
                    |row| row.get(0),
                )
                .optional()
                .map_err(|error| format!("无法读取排期文档：{error}"))?
                .unwrap_or_else(|| "archived".into());
            if status != "active" {
                return Err(format!("排期条目所在文档已归档：{}", item.task));
            }
            if item.status == "excluded" {
                return Err(format!("排期条目已被排除：{}", item.task));
            }
            item.mine = effective_mine(
                item.mine_override,
                &item.owner,
                &item.raw_text,
                &terms,
            );
            items.push(item);
        }
        Ok(items)
    }

    fn list_plan_candidates(&self, since: &str, until: &str) -> PlanCandidates {
        let (target_start, target_end) = next_week_range(since, until);
        let terms = self.author_terms_now();
        let mut matched = Vec::new();
        let mut pending = Vec::new();
        if let Ok(conn) = self.lock_conn() {
            let Ok(mut statement) = conn.prepare(
                "SELECT i.id, i.doc_id, d.title, i.created_at, i.updated_at, i.sort_order,
                        i.task, i.project, i.module, i.owner, i.week_start, i.week_end,
                        i.week_label, i.status, i.mine, i.mine_override, i.source_ref, i.raw_text, i.note,
                        i.stage, i.platform, i.nature, i.prerequisite, i.wave, i.complexity,
                        i.deadline, i.estimated_days, i.linked_items, i.delivery_note, i.checklist_json
                 FROM weekpane_schedule_items i
                 JOIN weekpane_schedule_docs d ON d.id = i.doc_id
                 WHERE d.status = 'active' AND i.status <> 'excluded'
                 ORDER BY i.week_start, d.updated_at DESC, i.sort_order, i.created_at",
            ) else {
                return PlanCandidates {
                    target_start,
                    target_end,
                    matched,
                    pending,
                    author_terms: terms,
                };
            };
            let Ok(rows) = statement.query_map([], schedule_item_from_row) else {
                return PlanCandidates {
                    target_start,
                    target_end,
                    matched,
                    pending,
                    author_terms: terms,
                };
            };
            for mut item in rows.filter_map(Result::ok) {
                item.mine = effective_mine(
                    item.mine_override,
                    &item.owner,
                    &item.raw_text,
                    &terms,
                );
                if !item.mine {
                    continue;
                }
                if item.week_start.is_empty() || item.week_end.is_empty() {
                    pending.push(item);
                } else if item.week_start.as_str() <= target_end.as_str()
                    && item.week_end.as_str() >= target_start.as_str()
                {
                    matched.push(item);
                }
            }
        }
        PlanCandidates {
            target_start,
            target_end,
            matched,
            pending,
            author_terms: terms,
        }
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
        let author_terms = author_terms(&input.author)?;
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
                    &author_terms,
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
        author_terms: &[String],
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
        if !author_terms.is_empty() {
            // Every term is matched literally against the author name/email;
            // multiple `--author` patterns are ORed by git log.
            args.push("--fixed-strings".into());
            for term in author_terms {
                args.push(format!("--author={term}"));
            }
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

fn author_terms(raw: &str) -> Result<Vec<String>, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(Vec::new());
    }
    if trimmed.chars().count() > MAX_AUTHOR_FILTER_CHARS
        || trimmed.chars().any(|ch| ch.is_control())
    {
        return Err("作者筛选条件无效".into());
    }
    let mut terms = Vec::new();
    let mut seen = BTreeSet::new();
    for part in trimmed.split(|ch: char| AUTHOR_FILTER_SEPARATORS.contains(&ch)) {
        let term = part.trim();
        if term.is_empty() {
            continue;
        }
        let key = term.to_lowercase();
        if seen.insert(key) {
            terms.push(term.to_string());
        }
    }
    if terms.is_empty() {
        return Err("作者筛选条件无效".into());
    }
    Ok(terms)
}

fn normalize_author_filter(raw: &str) -> Result<String, String> {
    let terms = author_terms(raw)?;
    Ok(terms.join("、"))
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

fn normalize_report_kind(value: &str) -> &'static str {
    if value.trim().eq_ignore_ascii_case("daily") {
        "daily"
    } else {
        "weekly"
    }
}

fn normalize_folder(value: &str) -> String {
    let folder: String = value
        .trim()
        .chars()
        .filter(|ch| !ch.is_control())
        .take(60)
        .collect();
    if folder.is_empty() {
        "待整理".into()
    } else {
        folder
    }
}

fn normalize_tags(values: Vec<String>) -> Vec<String> {
    let mut seen = BTreeSet::new();
    let mut tags = Vec::new();
    for raw in values {
        let tag: String = raw
            .trim()
            .trim_start_matches('#')
            .chars()
            .filter(|ch| !ch.is_control())
            .take(24)
            .collect();
        if tag.is_empty() || !seen.insert(tag.to_lowercase()) {
            continue;
        }
        tags.push(tag);
        if tags.len() >= 16 {
            break;
        }
    }
    tags
}

fn normalize_daily_ids(values: &[String]) -> Vec<String> {
    let mut seen = BTreeSet::new();
    let mut ids = Vec::new();
    for raw in values {
        let id = raw.trim();
        if id.is_empty() || !seen.insert(id.to_string()) {
            continue;
        }
        if validate_report_id(id).is_ok() {
            ids.push(id.to_string());
        }
        if ids.len() >= MAX_DAILY_REPORTS {
            break;
        }
    }
    ids
}

fn report_date_from_input(input: &GenerateParams) -> Result<String, String> {
    let raw = input.report_date.trim();
    let candidate = if !raw.is_empty() {
        raw.to_string()
    } else {
        input.since.trim().chars().take(10).collect::<String>()
    };
    let date = chrono::NaiveDate::parse_from_str(&candidate, "%Y-%m-%d")
        .map_err(|_| "日报日期需要 YYYY-MM-DD".to_string())?;
    Ok(date.format("%Y-%m-%d").to_string())
}

fn open_db(path: &Path) -> Result<Connection, String> {
    let conn =
        Connection::open(path).map_err(|error| format!("无法打开 WeekPane 数据库：{error}"))?;
    conn.execute_batch(
        "PRAGMA journal_mode = WAL;
         PRAGMA synchronous = NORMAL;
         PRAGMA busy_timeout = 30000;",
    )
    .map_err(|error| format!("无法配置 WeekPane 数据库：{error}"))?;
    Ok(conn)
}

fn ensure_schedule_migrations(conn: &Connection) -> Result<(), String> {
    let mut statement = conn
        .prepare("PRAGMA table_info(weekpane_schedule_items)")
        .map_err(|error| format!("无法检查排期池结构：{error}"))?;
    let columns: Vec<String> = statement
        .query_map([], |row| row.get::<_, String>(1))
        .map_err(|error| format!("无法检查排期池结构：{error}"))?
        .filter_map(Result::ok)
        .collect();
    let additions = [
        ("mine_override", "INTEGER NOT NULL DEFAULT 0"),
        ("stage", "TEXT NOT NULL DEFAULT ''"),
        ("platform", "TEXT NOT NULL DEFAULT ''"),
        ("nature", "TEXT NOT NULL DEFAULT ''"),
        ("prerequisite", "TEXT NOT NULL DEFAULT ''"),
        ("wave", "TEXT NOT NULL DEFAULT ''"),
        ("complexity", "TEXT NOT NULL DEFAULT ''"),
        ("deadline", "TEXT NOT NULL DEFAULT ''"),
        ("estimated_days", "TEXT NOT NULL DEFAULT ''"),
        ("linked_items", "TEXT NOT NULL DEFAULT ''"),
        ("delivery_note", "TEXT NOT NULL DEFAULT ''"),
        ("checklist_json", "TEXT NOT NULL DEFAULT '[]'"),
    ];
    for (name, definition) in additions {
        if columns.iter().any(|column| column == name) {
            continue;
        }
        conn.execute(
            &format!(
                "ALTER TABLE weekpane_schedule_items ADD COLUMN {name} {definition}"
            ),
            [],
        )
        .map_err(|error| format!("无法升级排期池结构：{error}"))?;
    }
    Ok(())
}

fn normalize_report_record(record: &mut ReportRecord) {
    record.kind = normalize_report_kind(&record.kind).to_string();
    record.folder = normalize_folder(&record.folder);
}

fn record_from_json(text: &str) -> Result<ReportRecord, String> {
    let mut record: ReportRecord =
        serde_json::from_str(text).map_err(|error| format!("报告记录损坏：{error}"))?;
    normalize_report_record(&mut record);
    Ok(record)
}

fn read_record(conn: &Connection, id: &str) -> Result<ReportRecord, String> {
    let text: Option<String> = conn
        .query_row(
            "SELECT record_json FROM weekpane_reports WHERE id = ?1",
            [id],
            |row| row.get(0),
        )
        .optional()
        .map_err(|error| format!("无法读取报告记录：{error}"))?;
    let text = text.ok_or_else(|| "这条报告记录不存在或已被删除".to_string())?;
    record_from_json(&text)
}

fn read_all_records(conn: &Connection) -> Vec<ReportRecord> {
    let Ok(mut statement) = conn.prepare("SELECT record_json FROM weekpane_reports") else {
        return Vec::new();
    };
    let Ok(rows) = statement.query_map([], |row| row.get::<_, String>(0)) else {
        return Vec::new();
    };
    rows.filter_map(Result::ok)
        .filter_map(|text| record_from_json(&text).ok())
        .collect()
}

fn persist_record(conn: &Connection, record: &ReportRecord) -> Result<(), String> {
    let id = validate_report_id(&record.id)?;
    let mut record = record.clone();
    normalize_report_record(&mut record);
    let text = serde_json::to_string(&record).map_err(|error| error.to_string())?;
    conn.execute(
        "INSERT INTO weekpane_reports
           (id, created_at, updated_at, title, kind, report_date, folder, pinned, record_json)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
         ON CONFLICT(id) DO UPDATE SET
           created_at = excluded.created_at,
           updated_at = excluded.updated_at,
           title = excluded.title,
           kind = excluded.kind,
           report_date = excluded.report_date,
           folder = excluded.folder,
           pinned = excluded.pinned,
           record_json = excluded.record_json",
        params![
            id,
            record.created_at,
            record.updated_at,
            record.title,
            record.kind,
            record.report_date,
            record.folder,
            i64::from(record.pinned),
            text,
        ],
    )
    .map_err(|error| format!("无法保存报告记录：{error}"))?;
    Ok(())
}

fn insert_legacy_record(conn: &Connection, record: &ReportRecord) -> Result<(), String> {
    let id = validate_report_id(&record.id)?;
    let mut record = record.clone();
    normalize_report_record(&mut record);
    let text = serde_json::to_string(&record).map_err(|error| error.to_string())?;
    conn.execute(
        "INSERT OR IGNORE INTO weekpane_reports
           (id, created_at, updated_at, title, kind, report_date, folder, pinned, record_json)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            id,
            record.created_at,
            record.updated_at,
            record.title,
            record.kind,
            record.report_date,
            record.folder,
            i64::from(record.pinned),
            text,
        ],
    )
    .map_err(|error| format!("迁移报告记录失败：{error}"))?;
    Ok(())
}

fn has_json_records(dir: &Path) -> bool {
    fs::read_dir(dir)
        .ok()
        .map(|mut entries| {
            entries.any(|entry| {
                entry.ok().is_some_and(|item| {
                    item.path().extension().and_then(|value| value.to_str()) == Some("json")
                })
            })
        })
        .unwrap_or(false)
}

fn archive_library_file(root: &Path, path: &Path) {
    let Some(name) = path.file_name() else {
        return;
    };
    let backup = root.join("library.migrated");
    if fs::create_dir_all(&backup).is_err() {
        return;
    }
    let target = backup.join(name);
    if target.exists() {
        let _ = fs::remove_file(path);
    } else {
        let _ = fs::rename(path, target);
    }
}

/// Imports the pre-SQLite report library exactly once. The marker lives in
/// `weekpane_meta` so deleted reports cannot be resurrected by leftover files
/// on a later launch; readable legacy files are kept under `library.migrated/`
/// or `reports.legacy.json` as backups.
fn migrate_legacy_reports(conn: &Connection, root: &Path) -> Result<(), String> {
    let done: Option<String> = conn
        .query_row(
            "SELECT value FROM weekpane_meta WHERE key = 'reports_migrated_v1'",
            [],
            |row| row.get(0),
        )
        .optional()
        .map_err(|error| error.to_string())?;
    if done.is_some() {
        return Ok(());
    }
    let library = root.join("library");
    let had_library = has_json_records(&library);
    if let Ok(entries) = fs::read_dir(&library) {
        for entry in entries.filter_map(Result::ok) {
            let path = entry.path();
            if path.extension().and_then(|value| value.to_str()) != Some("json") {
                continue;
            }
            let Ok(text) = fs::read_to_string(&path) else {
                continue;
            };
            let Ok(record) = record_from_json(&text) else {
                continue;
            };
            if validate_report_id(&record.id).is_ok() {
                insert_legacy_record(conn, &record)?;
                archive_library_file(root, &path);
            }
        }
    }
    let legacy = root.join("reports.json");
    if !had_library && legacy.is_file() {
        if let Ok(text) = fs::read_to_string(&legacy) {
            if let Ok(mut registry) = serde_json::from_str::<ReportRegistry>(&text) {
                let total = registry.reports.len();
                let mut migrated = 0usize;
                for record in registry.reports.drain(..) {
                    if validate_report_id(&record.id).is_err() {
                        continue;
                    }
                    insert_legacy_record(conn, &record)?;
                    migrated += 1;
                }
                if total == 0 || migrated == total {
                    let backup = root.join("reports.legacy.json");
                    if backup.exists() {
                        let _ = fs::remove_file(&backup);
                    }
                    let _ = fs::rename(&legacy, backup);
                }
            }
        }
    }
    conn.execute(
        "INSERT INTO weekpane_meta(key, value) VALUES ('reports_migrated_v1', '1')
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        [],
    )
    .map_err(|error| format!("无法记录 WeekPane 迁移状态：{error}"))?;
    Ok(())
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

fn validate_schedule_id(raw: &str) -> Result<&str, String> {
    let id = raw.trim();
    if id.is_empty() || id.chars().count() > MAX_REPORT_ID_CHARS {
        return Err("排期记录 id 无效".into());
    }
    if !id
        .chars()
        .all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_')
    {
        return Err("排期记录 id 无效".into());
    }
    Ok(id)
}

fn clean_schedule_field(raw: &str, limit: usize) -> String {
    raw.trim()
        .chars()
        .filter(|ch| !ch.is_control() || *ch == '\n')
        .take(limit)
        .collect::<String>()
        .trim()
        .to_string()
}

fn clean_schedule_inline(raw: &str, limit: usize) -> String {
    clean_schedule_field(raw, limit).replace(['\r', '\n'], " ")
}

fn normalize_schedule_checklist(items: &[String]) -> Vec<String> {
    let mut seen = BTreeSet::new();
    let mut cleaned = Vec::new();
    for item in items {
        let text = clean_schedule_inline(&strip_text_bullet(item), 300);
        if text.is_empty() {
            continue;
        }
        let key = text.to_lowercase();
        if seen.insert(key) {
            cleaned.push(text);
            if cleaned.len() >= 30 {
                break;
            }
        }
    }
    cleaned
}

fn schedule_checklist_json(items: &[String]) -> String {
    serde_json::to_string(&normalize_schedule_checklist(items)).unwrap_or_else(|_| "[]".into())
}

fn schedule_checklist_from_json(raw: &str) -> Vec<String> {
    serde_json::from_str::<Vec<String>>(raw)
        .map(|items| normalize_schedule_checklist(&items))
        .unwrap_or_default()
}

fn clean_week_scope(raw: &str) -> String {
    clean_schedule_field(raw, 120).replace(['\r', '\n'], " ")
}

fn clean_schedule_title(raw_title: &str, file_name: &str, raw_text: &str) -> String {
    let given = clean_schedule_field(raw_title, 120);
    if !given.is_empty() {
        return given;
    }
    let from_file = Path::new(file_name.trim())
        .file_stem()
        .and_then(|value| value.to_str())
        .map(|value| clean_schedule_field(value, 120))
        .unwrap_or_default();
    if !from_file.is_empty() {
        return from_file;
    }
    let first_line = raw_text
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .map(|line| clean_schedule_field(line.trim_start_matches('#'), 40))
        .unwrap_or_default();
    if first_line.is_empty() {
        "未命名排期".into()
    } else {
        first_line
    }
}

fn schedule_file_name(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    Path::new(trimmed)
        .file_name()
        .and_then(|value| value.to_str())
        .map(|value| clean_schedule_field(value, 200))
        .unwrap_or_default()
}

fn schedule_extension(path: &Path) -> String {
    path.extension()
        .and_then(|value| value.to_str())
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase()
}

fn is_supported_schedule_extension(ext: &str) -> bool {
    matches!(
        ext,
        "xlsx" | "xlsm" | "csv" | "tsv" | "pdf" | "txt" | "md" | "markdown" | "text"
    ) || SCHEDULE_IMAGE_EXTENSIONS.contains(&ext)
}

fn normalize_source_kind(kind: &str, file_name: &str) -> String {
    let given = kind.trim().to_ascii_lowercase();
    if matches!(
        given.as_str(),
        "excel" | "csv" | "image" | "text" | "pdf" | "markdown"
    ) {
        return given;
    }
    let ext = schedule_extension(Path::new(file_name));
    match ext.as_str() {
        "xlsx" | "xlsm" => "excel".into(),
        "csv" | "tsv" => "csv".into(),
        "pdf" => "pdf".into(),
        "md" | "markdown" => "markdown".into(),
        e if SCHEDULE_IMAGE_EXTENSIONS.contains(&e) => "image".into(),
        _ => "text".into(),
    }
}

fn normalize_doc_status(raw: &str) -> String {
    if matches!(raw.trim(), "archived" | "归档" | "已归档") {
        "archived".into()
    } else {
        "active".into()
    }
}

fn normalize_item_status(raw: &str, fallback: &str) -> String {
    match raw.trim() {
        "confirmed" | "已确认" => "confirmed".into(),
        "excluded" | "已排除" | "排除" => "excluded".into(),
        "candidate" | "候选" => "candidate".into(),
        "" => {
            if matches!(fallback, "confirmed" | "excluded") {
                fallback.to_string()
            } else {
                "candidate".into()
            }
        }
        _ => "candidate".into(),
    }
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hex::encode(hasher.finalize())
}

fn contains_self_phrase(text: &str) -> bool {
    [
        "我负责",
        "我参与",
        "我主导",
        "我跟进",
        "我来负责",
        "我这边负责",
        "我配合",
        "我推动",
        "我承接",
    ]
    .iter()
    .any(|keyword| text.contains(keyword))
}

fn auto_mine(owner: &str, raw_text: &str, terms: &[String]) -> bool {
    if contains_self_phrase(raw_text) || contains_self_phrase(owner) {
        return true;
    }
    if terms.is_empty() {
        return false;
    }
    let haystack = if owner.trim().is_empty() {
        raw_text
    } else {
        owner
    };
    let lower = haystack.to_lowercase();
    terms.iter().any(|term| {
        let needle = term.trim().to_lowercase();
        !needle.is_empty() && lower.contains(&needle)
    })
}

fn normalize_mine_override(value: i64) -> i64 {
    match value {
        1 => 1,
        -1 => -1,
        _ => 0,
    }
}

/// `mine_override` lets the user force a schedule item into or out of "my part"
/// when the author filter cannot decide it (for example OCR lost the owner).
fn effective_mine(override_value: i64, owner: &str, raw_text: &str, terms: &[String]) -> bool {
    match normalize_mine_override(override_value) {
        1 => true,
        -1 => false,
        _ => auto_mine(owner, raw_text, terms),
    }
}

fn parse_date_prefix(value: &str) -> Option<NaiveDate> {
    let text = value.trim();
    if text.len() < 10 {
        return None;
    }
    NaiveDate::parse_from_str(&text[..10], "%Y-%m-%d").ok()
}

fn normalize_week_pair(raw_start: &str, raw_end: &str) -> (String, String) {
    let start = parse_date_prefix(raw_start);
    let end = parse_date_prefix(raw_end);
    match (start, end) {
        (Some(left), Some(right)) => {
            let (first, second) = if left <= right { (left, right) } else { (right, left) };
            (
                first.format("%Y-%m-%d").to_string(),
                second.format("%Y-%m-%d").to_string(),
            )
        }
        (Some(day), None) | (None, Some(day)) => {
            let text = day.format("%Y-%m-%d").to_string();
            (text.clone(), text)
        }
        (None, None) => (String::new(), String::new()),
    }
}

fn next_week_range(since: &str, until: &str) -> (String, String) {
    let anchor = parse_date_prefix(until)
        .or_else(|| parse_date_prefix(since))
        .unwrap_or_else(|| Local::now().date_naive());
    let monday = anchor - ChronoDuration::days(anchor.weekday().num_days_from_monday() as i64);
    let start = monday + ChronoDuration::days(7);
    let end = start + ChronoDuration::days(6);
    (
        start.format("%Y-%m-%d").to_string(),
        end.format("%Y-%m-%d").to_string(),
    )
}

fn extract_year_hint(text: &str) -> Option<i32> {
    let bytes = text.as_bytes();
    let mut index = 0usize;
    while index + 4 <= bytes.len() {
        if bytes[index..index + 4].iter().all(u8::is_ascii_digit) {
            if let Ok(year) = text[index..index + 4].parse::<i32>() {
                if (1990..=2100).contains(&year) {
                    return Some(year);
                }
            }
        }
        index += 1;
    }
    None
}

fn parse_uint_at(bytes: &[u8], start: usize, min_digits: usize, max_digits: usize) -> Option<(u32, usize)> {
    let mut end = start;
    while end < bytes.len() && end - start < max_digits && bytes[end].is_ascii_digit() {
        end += 1;
    }
    if end - start < min_digits {
        return None;
    }
    let value = std::str::from_utf8(&bytes[start..end]).ok()?.parse::<u32>().ok()?;
    Some((value, end))
}

#[derive(Debug, Clone, Copy)]
struct DateToken {
    start: usize,
    end: usize,
    year: Option<i32>,
    month: u32,
    day: u32,
}

fn parse_date_tokens(text: &str) -> Vec<DateToken> {
    let bytes = text.as_bytes();
    let mut tokens = Vec::new();
    let mut index = 0usize;
    while index < bytes.len() {
        let previous_is_digit = index > 0 && bytes[index - 1].is_ascii_digit();
        if bytes[index].is_ascii_digit() && !previous_is_digit {
            // YYYY-MM-DD / YYYY/M/D / YYYY.M.D
            if let Some((year, after_year)) = parse_uint_at(bytes, index, 4, 4) {
                let sep = bytes.get(after_year).copied().unwrap_or(0);
                if (1990..=2100).contains(&year) && matches!(sep, b'-' | b'/' | b'.') {
                    if let Some((month, after_month)) = parse_uint_at(bytes, after_year + 1, 1, 2) {
                        if bytes.get(after_month) == Some(&sep) {
                            if let Some((day, after_day)) = parse_uint_at(bytes, after_month + 1, 1, 2) {
                                if (1..=12).contains(&month)
                                    && (1..=31).contains(&day)
                                    && !bytes.get(after_day).map(u8::is_ascii_digit).unwrap_or(false)
                                {
                                    tokens.push(DateToken {
                                        start: index,
                                        end: after_day,
                                        year: Some(year as i32),
                                        month,
                                        day,
                                    });
                                    index = after_day;
                                    continue;
                                }
                            }
                        }
                    }
                }
            }
            // M月D日
            if let Some((month, after_month)) = parse_uint_at(bytes, index, 1, 2) {
                if (1..=12).contains(&month) && text.get(after_month..).is_some_and(|rest| rest.starts_with('月')) {
                    let day_start = after_month + '月'.len_utf8();
                    if let Some((day, after_day)) = parse_uint_at(bytes, day_start, 1, 2) {
                        if (1..=31).contains(&day) {
                            let mut end = after_day;
                            if text.get(end..).is_some_and(|rest| rest.starts_with('日') || rest.starts_with('号')) {
                                end += '日'.len_utf8();
                            }
                            tokens.push(DateToken {
                                start: index,
                                end,
                                year: None,
                                month,
                                day,
                            });
                            index = end;
                            continue;
                        }
                    }
                }
            }
            // M/D or M.D
            if let Some((month, after_month)) = parse_uint_at(bytes, index, 1, 2) {
                let sep = bytes.get(after_month).copied().unwrap_or(0);
                if matches!(sep, b'/' | b'.') && (1..=12).contains(&month) {
                    if let Some((day, after_day)) = parse_uint_at(bytes, after_month + 1, 1, 2) {
                        let next = bytes.get(after_day).copied().unwrap_or(0);
                        let next_is_boundary = !next.is_ascii_digit()
                            && !(sep == b'.' && next == b'.')
                            && !(sep == b'/' && next == b'/');
                        if (1..=31).contains(&day) && next_is_boundary {
                            tokens.push(DateToken {
                                start: index,
                                end: after_day,
                                year: None,
                                month,
                                day,
                            });
                            index = after_day;
                            continue;
                        }
                    }
                }
            }
        }
        let step = text[index..].chars().next().map(char::len_utf8).unwrap_or(1);
        index += step;
    }
    tokens
}

fn token_date(token: DateToken, year: i32) -> Option<NaiveDate> {
    NaiveDate::from_ymd_opt(token.year.unwrap_or(year), token.month, token.day)
}

fn parse_week_scope_from_text(text: &str, hint_year: Option<i32>) -> Option<(String, String)> {
    let tokens = parse_date_tokens(text);
    let first = *tokens.first()?;
    let default_year = hint_year.unwrap_or_else(|| Local::now().year());
    let between = tokens.get(1).map(|second| {
        text.get(first.end..second.start)
            .unwrap_or("")
            .trim()
            .trim_matches(|ch: char| ch.is_whitespace())
            .to_string()
    });
    let is_range = tokens.len() >= 2
        && between.as_deref().is_some_and(|gap| {
            matches!(gap, "~" | "～" | "-" | "—" | "–" | "－" | "至" | "到" | "")
        });
    if is_range {
        let second = tokens[1];
        let start = token_date(first, default_year)?;
        let mut end_year = second.year.unwrap_or(default_year);
        if second.year.is_none() && (second.month, second.day) < (first.month, first.day) {
            end_year += 1;
        }
        let end = token_date(second, end_year)?;
        let (first_day, last_day) = if start <= end { (start, end) } else { (end, start) };
        return Some((
            first_day.format("%Y-%m-%d").to_string(),
            last_day.format("%Y-%m-%d").to_string(),
        ));
    }
    let day = token_date(first, default_year)?;
    let monday = day - ChronoDuration::days(day.weekday().num_days_from_monday() as i64);
    let sunday = monday + ChronoDuration::days(6);
    Some((
        monday.format("%Y-%m-%d").to_string(),
        sunday.format("%Y-%m-%d").to_string(),
    ))
}

fn normalize_schedule_drafts(
    drafts: &[ScheduleDraftItem],
    terms: &[String],
    now: i64,
) -> Vec<ScheduleItem> {
    let mut items = Vec::new();
    let mut seen = BTreeSet::new();
    for draft in drafts {
        if items.len() >= MAX_SCHEDULE_ITEMS_PER_DOC {
            break;
        }
        let task = clean_schedule_field(&draft.task, 300);
        if task.is_empty() {
            continue;
        }
        let owner = clean_schedule_field(&draft.owner, 120);
        let raw_text = clean_schedule_field(&draft.raw_text, 1_000);
        let (week_start, week_end) = normalize_week_pair(&draft.week_start, &draft.week_end);
        let key = format!(
            "{}\u{1f}{}\u{1f}{}",
            task.to_lowercase(),
            owner.to_lowercase(),
            week_start
        );
        if !seen.insert(key) {
            continue;
        }
        let mine_source = if raw_text.is_empty() { task.clone() } else { raw_text.clone() };
        let mine_override = normalize_mine_override(draft.mine_override);
        items.push(ScheduleItem {
            id: String::new(),
            doc_id: String::new(),
            doc_title: String::new(),
            created_at: now,
            updated_at: now,
            sort_order: 0,
            task,
            project: clean_schedule_field(&draft.project, 120),
            module: clean_schedule_field(&draft.module, 120),
            owner: owner.clone(),
            week_start,
            week_end,
            week_label: clean_schedule_field(&draft.week_label, 80).replace(['\r', '\n'], " "),
            status: normalize_item_status(&draft.status, "candidate"),
            mine: effective_mine(mine_override, &owner, &mine_source, terms),
            mine_override,
            source_ref: clean_schedule_field(&draft.source_ref, 120),
            raw_text,
            note: clean_schedule_field(&draft.note, 500),
            stage: clean_schedule_inline(&draft.stage, 120),
            platform: clean_schedule_inline(&draft.platform, 80),
            nature: clean_schedule_inline(&draft.nature, 80),
            prerequisite: clean_schedule_inline(&draft.prerequisite, 300),
            wave: clean_schedule_inline(&draft.wave, 80),
            complexity: clean_schedule_inline(&draft.complexity, 40),
            deadline: clean_schedule_inline(&draft.deadline, 40),
            estimated_days: clean_schedule_inline(&draft.estimated_days, 40),
            linked_items: clean_schedule_inline(&draft.linked_items, 160),
            delivery_note: clean_schedule_field(&draft.delivery_note, 1_000),
            checklist: normalize_schedule_checklist(&draft.checklist),
        });
    }
    items
}

fn insert_schedule_item(conn: &Connection, item: &ScheduleItem) -> Result<(), String> {
    conn.execute(
        "INSERT INTO weekpane_schedule_items
           (id, doc_id, created_at, updated_at, sort_order, task, project, module, owner,
            week_start, week_end, week_label, status, mine, mine_override, source_ref, raw_text, note,
            stage, platform, nature, prerequisite, wave, complexity, deadline, estimated_days,
            linked_items, delivery_note, checklist_json)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18,
                 ?19, ?20, ?21, ?22, ?23, ?24, ?25, ?26, ?27, ?28, ?29)
         ON CONFLICT(id) DO UPDATE SET
           updated_at = excluded.updated_at, sort_order = excluded.sort_order,
           task = excluded.task, project = excluded.project, module = excluded.module,
           owner = excluded.owner, week_start = excluded.week_start, week_end = excluded.week_end,
           week_label = excluded.week_label, status = excluded.status, mine = excluded.mine,
           mine_override = excluded.mine_override,
           source_ref = excluded.source_ref, raw_text = excluded.raw_text, note = excluded.note,
           stage = excluded.stage, platform = excluded.platform, nature = excluded.nature,
           prerequisite = excluded.prerequisite, wave = excluded.wave,
           complexity = excluded.complexity, deadline = excluded.deadline,
           estimated_days = excluded.estimated_days, linked_items = excluded.linked_items,
           delivery_note = excluded.delivery_note, checklist_json = excluded.checklist_json",
        params![
            item.id,
            item.doc_id,
            item.created_at,
            item.updated_at,
            item.sort_order,
            item.task,
            item.project,
            item.module,
            item.owner,
            item.week_start,
            item.week_end,
            item.week_label,
            item.status,
            i64::from(item.mine),
            item.mine_override,
            item.source_ref,
            item.raw_text,
            item.note,
            item.stage,
            item.platform,
            item.nature,
            item.prerequisite,
            item.wave,
            item.complexity,
            item.deadline,
            item.estimated_days,
            item.linked_items,
            item.delivery_note,
            schedule_checklist_json(&item.checklist),
        ],
    )
    .map_err(|error| format!("无法保存排期条目：{error}"))?;
    Ok(())
}

fn schedule_doc_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<ScheduleDoc> {
    Ok(ScheduleDoc {
        id: row.get(0)?,
        created_at: row.get(1)?,
        updated_at: row.get(2)?,
        title: row.get(3)?,
        source_kind: row.get(4)?,
        file_name: row.get(5)?,
        content_hash: row.get(6)?,
        week_scope: row.get(7)?,
        status: row.get(8)?,
        raw_text: row.get(9)?,
    })
}

fn read_schedule_doc(conn: &Connection, id: &str) -> Result<ScheduleDoc, String> {
    conn.query_row(
        "SELECT id, created_at, updated_at, title, source_kind, file_name, content_hash,
                week_scope, status, raw_text
         FROM weekpane_schedule_docs WHERE id = ?1",
        [id],
        schedule_doc_from_row,
    )
    .optional()
    .map_err(|error| format!("无法读取排期文档：{error}"))?
    .ok_or_else(|| "这条排期文档不存在或已被删除".to_string())
}

fn read_schedule_doc_summary(conn: &Connection, id: &str) -> Result<ScheduleDocSummary, String> {
    conn.query_row(
        "SELECT d.id, d.created_at, d.updated_at, d.title, d.source_kind, d.file_name,
                d.content_hash, d.week_scope, d.status, d.raw_text,
                (SELECT COUNT(*) FROM weekpane_schedule_items i WHERE i.doc_id = d.id),
                (SELECT COUNT(*) FROM weekpane_schedule_items i WHERE i.doc_id = d.id AND i.mine = 1)
         FROM weekpane_schedule_docs d WHERE d.id = ?1",
        [id],
        |row| {
            let raw: String = row.get(9)?;
            Ok(ScheduleDocSummary {
                id: row.get(0)?,
                created_at: row.get(1)?,
                updated_at: row.get(2)?,
                title: row.get(3)?,
                source_kind: row.get(4)?,
                file_name: row.get(5)?,
                content_hash: row.get(6)?,
                week_scope: row.get(7)?,
                status: row.get(8)?,
                excerpt: raw
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" ")
                    .chars()
                    .take(90)
                    .collect(),
                item_count: row.get::<_, i64>(10)? as usize,
                mine_count: row.get::<_, i64>(11)? as usize,
            })
        },
    )
    .optional()
    .map_err(|error| format!("无法读取排期文档：{error}"))?
    .ok_or_else(|| "这条排期文档不存在或已被删除".to_string())
}

fn schedule_item_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<ScheduleItem> {
    Ok(ScheduleItem {
        id: row.get(0)?,
        doc_id: row.get(1)?,
        doc_title: row.get(2)?,
        created_at: row.get(3)?,
        updated_at: row.get(4)?,
        sort_order: row.get(5)?,
        task: row.get(6)?,
        project: row.get(7)?,
        module: row.get(8)?,
        owner: row.get(9)?,
        week_start: row.get(10)?,
        week_end: row.get(11)?,
        week_label: row.get(12)?,
        status: row.get(13)?,
        mine: row.get::<_, i64>(14)? != 0,
        mine_override: row.get(15)?,
        source_ref: row.get(16)?,
        raw_text: row.get(17)?,
        note: row.get(18)?,
        stage: row.get(19)?,
        platform: row.get(20)?,
        nature: row.get(21)?,
        prerequisite: row.get(22)?,
        wave: row.get(23)?,
        complexity: row.get(24)?,
        deadline: row.get(25)?,
        estimated_days: row.get(26)?,
        linked_items: row.get(27)?,
        delivery_note: row.get(28)?,
        checklist: schedule_checklist_from_json(&row.get::<_, String>(29)?),
    })
}

fn read_schedule_items(
    conn: &Connection,
    doc_id: Option<&str>,
    terms: &[String],
) -> Result<Vec<ScheduleItem>, String> {
    let sql = "SELECT i.id, i.doc_id, d.title, i.created_at, i.updated_at, i.sort_order,
                      i.task, i.project, i.module, i.owner, i.week_start, i.week_end,
                      i.week_label, i.status, i.mine, i.mine_override, i.source_ref, i.raw_text, i.note,
                      i.stage, i.platform, i.nature, i.prerequisite, i.wave, i.complexity,
                      i.deadline, i.estimated_days, i.linked_items, i.delivery_note, i.checklist_json
               FROM weekpane_schedule_items i
               JOIN weekpane_schedule_docs d ON d.id = i.doc_id
               WHERE (?1 IS NULL OR i.doc_id = ?1)
               ORDER BY i.sort_order, i.created_at";
    let mut statement = conn
        .prepare(sql)
        .map_err(|error| format!("无法读取排期条目：{error}"))?;
    let rows = statement
        .query_map([doc_id], schedule_item_from_row)
        .map_err(|error| format!("无法读取排期条目：{error}"))?;
    let mut items = Vec::new();
    for item in rows.filter_map(Result::ok) {
        let mut item = item;
        item.mine = effective_mine(item.mine_override, &item.owner, &item.raw_text, terms);
        items.push(item);
    }
    Ok(items)
}

fn read_schedule_item(conn: &Connection, id: &str) -> Result<ScheduleItem, String> {
    conn.query_row(
        "SELECT i.id, i.doc_id, d.title, i.created_at, i.updated_at, i.sort_order,
                i.task, i.project, i.module, i.owner, i.week_start, i.week_end,
                i.week_label, i.status, i.mine, i.mine_override, i.source_ref, i.raw_text, i.note,
                i.stage, i.platform, i.nature, i.prerequisite, i.wave, i.complexity,
                i.deadline, i.estimated_days, i.linked_items, i.delivery_note, i.checklist_json
         FROM weekpane_schedule_items i
         JOIN weekpane_schedule_docs d ON d.id = i.doc_id
         WHERE i.id = ?1",
        [id],
        schedule_item_from_row,
    )
    .optional()
    .map_err(|error| format!("无法读取排期条目：{error}"))?
    .ok_or_else(|| "这条排期条目不存在或已被删除".to_string())
}

fn recompute_schedule_mine(conn: &Connection, terms: &[String]) -> Result<(), String> {
    let mut statement = conn
        .prepare("SELECT id, owner, raw_text, mine, mine_override FROM weekpane_schedule_items")
        .map_err(|error| format!("无法重算排期归属：{error}"))?;
    let rows: Vec<(String, String, String, i64, i64)> = statement
        .query_map([], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?))
        })
        .map_err(|error| format!("无法重算排期归属：{error}"))?
        .filter_map(Result::ok)
        .collect();
    for (id, owner, raw_text, stored, mine_override) in rows {
        let mine = effective_mine(mine_override, &owner, &raw_text, terms);
        if mine != (stored != 0) {
            conn.execute(
                "UPDATE weekpane_schedule_items SET mine = ?1 WHERE id = ?2",
                params![i64::from(mine), id],
            )
            .map_err(|error| format!("无法重算排期归属：{error}"))?;
        }
    }
    Ok(())
}

#[derive(Debug, Clone)]
struct GridRow {
    row_number: usize,
    cells: Vec<String>,
}

#[derive(Debug, Clone)]
struct ParsedGrid {
    sheet_name: String,
    rows: Vec<GridRow>,
}

fn truncate_chars(text: String, limit: usize) -> String {
    if text.chars().count() <= limit {
        text
    } else {
        text.chars().take(limit).collect()
    }
}

/// Finds `<tag ...>inner</tag>` or `<tag .../>` without pulling in an XML
/// parser crate. The files we read are local, bounded Office XML parts.
fn xml_elements<'a>(xml: &'a str, tag: &str) -> Vec<(&'a str, &'a str)> {
    let mut out = Vec::new();
    let open = format!("<{tag}");
    let close = format!("</{tag}>");
    let bytes = xml.as_bytes();
    let mut search = 0usize;
    while let Some(relative) = xml[search..].find(&open) {
        let start = search + relative;
        let after = start + open.len();
        let boundary = match bytes.get(after) {
            Some(byte) => byte.is_ascii_whitespace() || *byte == b'>' || *byte == b'/',
            None => false,
        };
        if !boundary {
            search = after;
            continue;
        }
        let Some(end) = find_tag_end(xml, start) else {
            break;
        };
        let opening = &xml[start + 1..end];
        if opening.trim_end().ends_with('/') {
            out.push((opening.trim_end().trim_end_matches('/').trim_end(), ""));
            search = end + 1;
            continue;
        }
        let content_start = end + 1;
        let Some(close_relative) = xml[content_start..].find(&close) else {
            break;
        };
        let content_end = content_start + close_relative;
        out.push((opening, &xml[content_start..content_end]));
        search = content_end + close.len();
    }
    out
}

fn find_tag_end(xml: &str, start: usize) -> Option<usize> {
    let mut quote: Option<char> = None;
    for (offset, ch) in xml[start..].char_indices() {
        match quote {
            Some(active) if ch == active => quote = None,
            Some(_) => {}
            None if ch == '"' || ch == '\'' => quote = Some(ch),
            None if ch == '>' => return Some(start + offset),
            None => {}
        }
    }
    None
}

fn xml_attr(tag: &str, name: &str) -> Option<String> {
    let mut search = 0usize;
    while let Some(relative) = tag[search..].find(name) {
        let index = search + relative;
        let before_ok = index == 0 || tag.as_bytes()[index - 1].is_ascii_whitespace();
        let after = index + name.len();
        let rest = tag[after..].trim_start();
        if before_ok && rest.starts_with('=') {
            let value_part = rest[1..].trim_start();
            let quote = value_part.chars().next()?;
            if quote == '"' || quote == '\'' {
                let body = &value_part[quote.len_utf8()..];
                let end = body.find(quote)?;
                return Some(xml_unescape(&body[..end]));
            }
        }
        search = index + name.len();
    }
    None
}

fn xml_unescape(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut rest = raw;
    while let Some(position) = rest.find('&') {
        out.push_str(&rest[..position]);
        let after = &rest[position..];
        let Some(semicolon) = after.find(';').filter(|index| *index <= 12) else {
            out.push('&');
            rest = &after[1..];
            continue;
        };
        let entity = &after[1..semicolon];
        let decoded = match entity {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            _ if entity.starts_with("#x") || entity.starts_with("#X") => {
                u32::from_str_radix(&entity[2..], 16).ok().and_then(char::from_u32)
            }
            _ if entity.starts_with('#') => {
                entity[1..].parse::<u32>().ok().and_then(char::from_u32)
            }
            _ => None,
        };
        if let Some(ch) = decoded {
            out.push(ch);
            rest = &after[semicolon + 1..];
        } else {
            out.push('&');
            rest = &after[1..];
        }
    }
    out.push_str(rest);
    out
}

fn read_zip_entry(archive: &mut zip::ZipArchive<Cursor<&[u8]>>, name: &str) -> Option<String> {
    let mut file = archive.by_name(name).ok()?;
    let mut bytes = Vec::new();
    if file.read_to_end(&mut bytes).is_err() {
        return None;
    }
    Some(String::from_utf8_lossy(&bytes).into_owned())
}

fn date_style_flags(styles_xml: &str) -> Vec<bool> {
    if styles_xml.is_empty() {
        return Vec::new();
    }
    let mut custom_date: HashMap<u32, bool> = HashMap::new();
    for (attrs, _) in xml_elements(styles_xml, "numFmt") {
        let Some(id) = xml_attr(attrs, "numFmtId").and_then(|value| value.parse::<u32>().ok()) else {
            continue;
        };
        let Some(code) = xml_attr(attrs, "formatCode") else {
            continue;
        };
        let lower = code.to_lowercase();
        let is_date = lower.contains('y')
            || lower.contains('d')
            || lower.contains('年')
            || (lower.contains('月') && lower.contains('日'))
            || lower.contains("m/d")
            || lower.contains("mm-dd");
        custom_date.insert(id, is_date);
    }
    let mut flags = Vec::new();
    let xfs = xml_elements(styles_xml, "cellXfs")
        .first()
        .map(|(_, inner)| *inner)
        .unwrap_or("");
    for (attrs, _) in xml_elements(xfs, "xf") {
        let id = xml_attr(attrs, "numFmtId")
            .and_then(|value| value.parse::<u32>().ok())
            .unwrap_or(0);
        let is_date = (14..=22).contains(&id)
            || (45..=47).contains(&id)
            || custom_date.get(&id).copied().unwrap_or(false);
        flags.push(is_date);
    }
    flags
}

fn cell_col_index(reference: &str) -> Option<usize> {
    let letters: Vec<char> = reference
        .trim()
        .chars()
        .take_while(|ch| ch.is_ascii_alphabetic())
        .collect();
    if letters.is_empty() {
        return None;
    }
    let mut column = 0usize;
    for ch in letters {
        column = column * 26 + (ch.to_ascii_uppercase() as u8 - b'A' as u8 + 1) as usize;
    }
    Some(column.saturating_sub(1))
}

fn parse_cell_reference(reference: &str) -> Option<(usize, usize)> {
    let trimmed = reference.trim();
    let letters: String = trimmed.chars().take_while(|ch| ch.is_ascii_alphabetic()).collect();
    let digits: String = trimmed.chars().skip_while(|ch| ch.is_ascii_alphabetic()).collect();
    if letters.is_empty() || digits.is_empty() {
        return None;
    }
    let column = cell_col_index(&letters)?;
    let row = digits.parse::<usize>().ok()?;
    Some((column, row))
}

fn excel_serial_to_date(serial: f64) -> Option<String> {
    if !serial.is_finite() || serial < 1.0 || serial > 2_958_465.0 {
        return None;
    }
    let base = NaiveDate::from_ymd_opt(1899, 12, 30)?;
    let date = base.checked_add_signed(ChronoDuration::days(serial.floor() as i64))?;
    Some(date.format("%Y-%m-%d").to_string())
}

fn parse_xlsx_sheet(
    xml: &str,
    sheet_name: &str,
    shared: &[String],
    date_styles: &[bool],
) -> ParsedGrid {
    let mut rows_map: HashMap<usize, Vec<String>> = HashMap::new();
    let sheet_data = xml_elements(xml, "sheetData")
        .first()
        .map(|(_, inner)| *inner)
        .unwrap_or(xml);
    for (position, (row_attrs, row_inner)) in xml_elements(sheet_data, "row").iter().enumerate() {
        let row_number = xml_attr(row_attrs, "r")
            .and_then(|value| value.parse::<usize>().ok())
            .unwrap_or(position + 1);
        if !rows_map.contains_key(&row_number) && rows_map.len() >= MAX_SCHEDULE_GRID_ROWS {
            continue;
        }
        let mut cells: Vec<String> = Vec::new();
        let mut next_col = 0usize;
        for (cell_attrs, cell_inner) in xml_elements(row_inner, "c") {
            let column = xml_attr(cell_attrs, "r")
                .and_then(|reference| cell_col_index(&reference))
                .unwrap_or(next_col);
            next_col = column + 1;
            if column >= MAX_SCHEDULE_GRID_COLS {
                continue;
            }
            let kind = xml_attr(cell_attrs, "t").unwrap_or_default();
            let style = xml_attr(cell_attrs, "s")
                .and_then(|value| value.parse::<usize>().ok())
                .unwrap_or(0);
            let value = if kind == "inlineStr" {
                xml_elements(cell_inner, "t")
                    .iter()
                    .map(|(_, text)| xml_unescape(text))
                    .collect::<String>()
            } else {
                let raw = xml_elements(cell_inner, "v")
                    .first()
                    .map(|(_, text)| xml_unescape(text))
                    .unwrap_or_default();
                match kind.as_str() {
                    "s" => raw
                        .trim()
                        .parse::<usize>()
                        .ok()
                        .and_then(|index| shared.get(index).cloned())
                        .unwrap_or_default(),
                    "b" => {
                        if raw.trim() == "1" {
                            "TRUE".into()
                        } else if raw.trim().is_empty() {
                            String::new()
                        } else {
                            "FALSE".into()
                        }
                    }
                    "" | "n" => {
                        if date_styles.get(style).copied().unwrap_or(false) {
                            raw.trim()
                                .parse::<f64>()
                                .ok()
                                .and_then(excel_serial_to_date)
                                .unwrap_or(raw)
                        } else {
                            raw
                        }
                    }
                    _ => raw,
                }
            };
            let value: String = value
                .replace("\r\n", "\n")
                .replace('\r', "\n")
                .trim()
                .chars()
                .take(2_000)
                .collect();
            if cells.len() <= column {
                cells.resize(column + 1, String::new());
            }
            cells[column] = value;
        }
        while cells.last().is_some_and(|cell| cell.is_empty()) {
            cells.pop();
        }
        if !cells.is_empty() {
            rows_map.insert(row_number, cells);
        }
    }
    let mut expanded = 0usize;
    for (attrs, _) in xml_elements(xml, "mergeCell") {
        let Some(reference) = xml_attr(attrs, "ref") else {
            continue;
        };
        let Some((start, end)) = reference.split_once(':') else {
            continue;
        };
        let (Some((first_col, first_row)), Some((last_col, last_row))) =
            (parse_cell_reference(start), parse_cell_reference(end))
        else {
            continue;
        };
        if last_row < first_row || last_col < first_col {
            continue;
        }
        if last_row - first_row > 500 || last_col >= MAX_SCHEDULE_GRID_COLS {
            continue;
        }
        let value = rows_map
            .get(&first_row)
            .and_then(|cells| cells.get(first_col))
            .cloned()
            .unwrap_or_default();
        if value.is_empty() {
            continue;
        }
        for row in first_row..=last_row {
            if expanded >= 6_000 {
                break;
            }
            if !rows_map.contains_key(&row) && rows_map.len() >= MAX_SCHEDULE_GRID_ROWS {
                break;
            }
            let cells = rows_map.entry(row).or_default();
            for column in first_col..=last_col {
                if column >= MAX_SCHEDULE_GRID_COLS {
                    break;
                }
                if cells.len() <= column {
                    cells.resize(column + 1, String::new());
                }
                if cells[column].is_empty() {
                    cells[column] = value.clone();
                    expanded += 1;
                }
            }
        }
    }
    let mut numbers: Vec<usize> = rows_map.keys().copied().collect();
    numbers.sort_unstable();
    let rows = numbers
        .into_iter()
        .map(|number| GridRow {
            row_number: number,
            cells: rows_map.remove(&number).unwrap_or_default(),
        })
        .collect();
    ParsedGrid {
        sheet_name: sheet_name.to_string(),
        rows,
    }
}

fn parse_xlsx_bytes(bytes: &[u8]) -> Result<Vec<ParsedGrid>, String> {
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes))
        .map_err(|_| "无法解析 Excel 文件（需要 .xlsx 格式）".to_string())?;
    let workbook = read_zip_entry(&mut archive, "xl/workbook.xml")
        .ok_or_else(|| "Excel 文件缺少 workbook.xml".to_string())?;
    let rels = read_zip_entry(&mut archive, "xl/_rels/workbook.xml.rels").unwrap_or_default();
    let mut targets: HashMap<String, String> = HashMap::new();
    for (attrs, _) in xml_elements(&rels, "Relationship") {
        let Some(id) = xml_attr(attrs, "Id") else {
            continue;
        };
        let Some(target) = xml_attr(attrs, "Target") else {
            continue;
        };
        if xml_attr(attrs, "TargetMode")
            .is_some_and(|mode| mode.eq_ignore_ascii_case("External"))
        {
            continue;
        }
        let path = if let Some(stripped) = target.strip_prefix('/') {
            stripped.to_string()
        } else if target.starts_with("xl/") {
            target.clone()
        } else {
            format!("xl/{}", target.trim_start_matches("./"))
        };
        targets.insert(id, path);
    }
    let shared_xml = read_zip_entry(&mut archive, "xl/sharedStrings.xml").unwrap_or_default();
    let shared: Vec<String> = xml_elements(&shared_xml, "si")
        .iter()
        .map(|(_, inner)| {
            xml_elements(inner, "t")
                .iter()
                .map(|(_, text)| xml_unescape(text))
                .collect::<String>()
        })
        .collect();
    let styles_xml = read_zip_entry(&mut archive, "xl/styles.xml").unwrap_or_default();
    let date_styles = date_style_flags(&styles_xml);
    let sheet_defs: Vec<(String, String)> = xml_elements(&workbook, "sheet")
        .iter()
        .filter_map(|(attrs, _)| {
            let name = xml_attr(attrs, "name")?;
            let rid = xml_attr(attrs, "r:id").or_else(|| xml_attr(attrs, "id"))?;
            Some((name, rid))
        })
        .collect();
    if sheet_defs.is_empty() {
        return Err("Excel 文件里没有工作表".into());
    }
    let mut grids = Vec::new();
    for (index, (name, rid)) in sheet_defs.iter().take(12).enumerate() {
        let fallback = format!("xl/worksheets/sheet{}.xml", index + 1);
        let path = targets.get(rid).cloned().unwrap_or_else(|| fallback.clone());
        let Some(xml) = read_zip_entry(&mut archive, &path).or_else(|| read_zip_entry(&mut archive, &fallback))
        else {
            continue;
        };
        let grid = parse_xlsx_sheet(&xml, name, &shared, &date_styles);
        if !grid.rows.is_empty() {
            grids.push(grid);
        }
    }
    Ok(grids)
}

fn render_grids_text(grids: &[ParsedGrid]) -> String {
    let mut out = String::new();
    for grid in grids {
        if grids.len() > 1 || !grid.sheet_name.is_empty() {
            out.push_str(&format!("## {}\n", grid.sheet_name));
        }
        for row in &grid.rows {
            let line = row
                .cells
                .iter()
                .map(|cell| cell.replace(['\t', '\r', '\n'], " "))
                .collect::<Vec<_>>()
                .join("\t");
            out.push_str(line.trim_end());
            out.push('\n');
        }
        out.push('\n');
    }
    truncate_chars(out, MAX_SCHEDULE_RAW_CHARS)
}

fn parse_delimited(text: &str, delimiter: char) -> Vec<Vec<String>> {
    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut row: Vec<String> = Vec::new();
    let mut cell = String::new();
    let mut in_quotes = false;
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        if in_quotes {
            if ch == '"' {
                if chars.peek() == Some(&'"') {
                    cell.push('"');
                    chars.next();
                } else {
                    in_quotes = false;
                }
            } else {
                cell.push(ch);
            }
        } else if ch == '"' && cell.trim().is_empty() {
            in_quotes = true;
            cell.clear();
        } else if ch == delimiter {
            row.push(cell.trim().to_string());
            cell.clear();
        } else if ch == '\n' {
            row.push(cell.trim().to_string());
            cell.clear();
            if row.iter().any(|value| !value.is_empty()) {
                rows.push(std::mem::take(&mut row));
            } else {
                row.clear();
            }
        } else if ch != '\r' {
            cell.push(ch);
        }
    }
    if !cell.trim().is_empty() || row.iter().any(|value| !value.is_empty()) {
        row.push(cell.trim().to_string());
        rows.push(row);
    }
    rows
}

fn detect_delimiter(text: &str) -> Option<char> {
    let mut tabs = 0usize;
    let mut commas = 0usize;
    let mut semicolons = 0usize;
    for line in text.lines().filter(|line| !line.trim().is_empty()).take(5) {
        tabs += line.chars().filter(|ch| *ch == '\t').count();
        commas += line.chars().filter(|ch| *ch == ',').count();
        semicolons += line.chars().filter(|ch| *ch == ';').count();
    }
    let max = tabs.max(commas).max(semicolons);
    if max == 0 {
        None
    } else if tabs >= commas && tabs >= semicolons {
        Some('\t')
    } else if commas >= semicolons {
        Some(',')
    } else {
        Some(';')
    }
}

fn is_separator_row(cells: &[String]) -> bool {
    let filled: Vec<&str> = cells
        .iter()
        .map(|cell| cell.trim())
        .filter(|cell| !cell.is_empty())
        .collect();
    !filled.is_empty()
        && filled.iter().all(|cell| {
            cell.chars()
                .all(|ch| matches!(ch, '-' | '—' | '–' | ':' | '_' | '=' | ' '))
        })
}

fn parse_delimited_grids(text: &str, forced: Option<char>) -> Vec<ParsedGrid> {
    let normalized = text.trim_start_matches('\u{feff}').replace("\r\n", "\n").replace('\r', "\n");
    let delimiter = forced.or_else(|| detect_delimiter(&normalized));
    let Some(delimiter) = delimiter else {
        let rows = normalized
            .lines()
            .enumerate()
            .filter(|(_, line)| !line.trim().is_empty())
            .map(|(index, line)| GridRow {
                row_number: index + 1,
                cells: vec![line.trim().to_string()],
            })
            .collect();
        return vec![ParsedGrid {
            sheet_name: String::new(),
            rows,
        }];
    };
    let rows = parse_delimited(&normalized, delimiter)
        .into_iter()
        .take(MAX_SCHEDULE_GRID_ROWS)
        .enumerate()
        .filter(|(_, cells)| !is_separator_row(cells) && cells.iter().any(|cell| !cell.is_empty()))
        .map(|(index, mut cells)| {
            cells.truncate(MAX_SCHEDULE_GRID_COLS);
            GridRow {
                row_number: index + 1,
                cells,
            }
        })
        .collect();
    vec![ParsedGrid {
        sheet_name: String::new(),
        rows,
    }]
}

fn parse_text_grids(text: &str) -> Vec<ParsedGrid> {
    let normalized = text
        .trim_start_matches('\u{feff}')
        .replace("\r\n", "\n")
        .replace('\r', "\n");
    let lines: Vec<&str> = normalized.lines().collect();
    let table_lines: Vec<(usize, &str)> = lines
        .iter()
        .enumerate()
        .filter(|(_, line)| line.trim_start().starts_with('|'))
        .map(|(index, line)| (index + 1, *line))
        .collect();
    if table_lines.len() >= 2 {
        let mut rows = Vec::new();
        for (line_number, line) in table_lines {
            let trimmed = line.trim();
            let inner = trimmed.trim_start_matches('|').trim_end_matches('|');
            let cells: Vec<String> = inner
                .split('|')
                .map(|cell| {
                    cell.trim()
                        .trim_matches('*')
                        .trim()
                        .to_string()
                })
                .collect();
            if is_separator_row(&cells) || cells.iter().all(|cell| cell.is_empty()) {
                continue;
            }
            rows.push(GridRow {
                row_number: line_number,
                cells,
            });
            if rows.len() >= MAX_SCHEDULE_GRID_ROWS {
                break;
            }
        }
        if !rows.is_empty() {
            return vec![ParsedGrid {
                sheet_name: String::new(),
                rows,
            }];
        }
    }
    let tab_lines = lines.iter().filter(|line| line.matches('\t').count() >= 1).count();
    if tab_lines >= 2 {
        let rows = lines
            .iter()
            .enumerate()
            .filter(|(_, line)| !line.trim().is_empty())
            .take(MAX_SCHEDULE_GRID_ROWS)
            .map(|(index, line)| GridRow {
                row_number: index + 1,
                cells: line
                    .split('\t')
                    .take(MAX_SCHEDULE_GRID_COLS)
                    .map(|cell| cell.trim().to_string())
                    .collect(),
            })
            .collect();
        return vec![ParsedGrid {
            sheet_name: String::new(),
            rows,
        }];
    }
    let rows = lines
        .iter()
        .enumerate()
        .filter(|(_, line)| !line.trim().is_empty())
        .take(MAX_SCHEDULE_GRID_ROWS)
        .map(|(index, line)| GridRow {
            row_number: index + 1,
            cells: vec![line.trim().to_string()],
        })
        .collect();
    vec![ParsedGrid {
        sheet_name: String::new(),
        rows,
    }]
}

fn header_kind(cell: &str) -> Option<&'static str> {
    let text = cell.trim().to_lowercase();
    if text.is_empty() || text.chars().count() > 24 {
        return None;
    }
    if text.contains("参会") || text.contains("抄送") || text.contains("列席") {
        return None;
    }
    let has = |keys: &[&str]| keys.iter().any(|key| text.contains(key));
    if has(&[
        "负责人", "执行人", "责任人", "参与人", "跟进人", "主责", "负责人员", "人员", "owner",
        "assignee",
    ]) {
        return Some("owner");
    }
    if has(&[
        "周次", "排期", "日期", "时间", "周期", "迭代", "版本", "开始", "结束", "截止", "上线",
        "week", "sprint", "deadline",
    ]) {
        return Some("week");
    }
    if has(&["状态", "进度", "status"]) {
        return Some("status");
    }
    if has(&["备注", "说明", "依赖", "note", "remark"]) {
        return Some("note");
    }
    if has(&["模块", "子项", "端别", "分类", "module", "component"]) {
        return Some("module");
    }
    if has(&["项目", "产品线", "业务线", "业务", "系统", "方向", "project", "product"]) {
        return Some("project");
    }
    if has(&[
        "任务", "事项", "工作内容", "内容", "需求", "计划", "目标", "交付", "描述", "标题", "工作",
        "task", "item", "description", "deliverable", "title",
    ]) {
        return Some("task");
    }
    None
}

#[derive(Debug, Default)]
struct ColumnMap {
    task: Vec<usize>,
    owner: Vec<usize>,
    project: Vec<usize>,
    module: Vec<usize>,
    week: Vec<usize>,
    status: Vec<usize>,
    note: Vec<usize>,
    mapped: BTreeSet<usize>,
}

fn join_columns(cells: &[String], columns: &[usize], separator: &str) -> String {
    let mut seen = BTreeSet::new();
    let mut parts = Vec::new();
    for column in columns {
        let value = cells.get(*column).map(|cell| cell.trim()).unwrap_or("");
        if value.is_empty() || !seen.insert(value.to_lowercase()) {
            continue;
        }
        parts.push(value.to_string());
    }
    parts.join(separator)
}

fn strip_text_bullet(line: &str) -> &str {
    let mut rest = line.trim();
    for prefix in ["- ", "* ", "• ", "· ", "·", "•", "-"] {
        if let Some(stripped) = rest.strip_prefix(prefix) {
            rest = stripped.trim_start();
            break;
        }
    }
    let bytes = rest.as_bytes();
    let mut digits = 0usize;
    while digits < bytes.len() && digits < 3 && bytes[digits].is_ascii_digit() {
        digits += 1;
    }
    if digits > 0 && digits < rest.len() {
        let after = &rest[digits..];
        for marker in [".", "、", ")", "）"] {
            if let Some(tail) = after.strip_prefix(marker) {
                rest = tail.trim_start();
                break;
            }
        }
    }
    rest
}

fn compact_header_label(cell: &str) -> String {
    cell.chars()
        .filter(|ch| !ch.is_whitespace())
        .collect::<String>()
        .to_lowercase()
}

fn is_empty_schedule_placeholder(value: &str) -> bool {
    let compact = compact_header_label(value);
    compact.is_empty()
        || matches!(
            compact.as_str(),
            "—" | "-" | "--" | "/" | "无" | "暂无" | "待定" | "n/a" | "na"
        )
}

fn schedule_sheet_priority(name: &str) -> i32 {
    let normalized = compact_header_label(name);
    if normalized.is_empty() {
        return 0;
    }
    let is_reference = [
        "总览",
        "甘特",
        "里程碑",
        "团队",
        "分工",
        "交付物",
        "待确认",
        "节假日",
        "版本排期计划",
    ]
    .iter()
    .any(|key| normalized.contains(key));
    if is_reference {
        return 10;
    }
    if normalized.contains("任务排期明细") {
        return 100;
    }
    if ["开发排期", "任务排期", "需求排期", "排期明细"]
        .iter()
        .any(|key| normalized.contains(key))
    {
        return 90;
    }
    if ["排期", "开发计划", "工作计划", "任务计划"]
        .iter()
        .any(|key| normalized.contains(key))
    {
        return 60;
    }
    0
}

fn select_schedule_workbook_grids(grids: &[ParsedGrid]) -> Vec<ParsedGrid> {
    if grids.len() <= 1 {
        return grids.to_vec();
    }
    let best = grids
        .iter()
        .map(|grid| schedule_sheet_priority(&grid.sheet_name))
        .max()
        .unwrap_or(0);
    if best < 60 {
        return grids.to_vec();
    }
    let selected: Vec<ParsedGrid> = grids
        .iter()
        .filter(|grid| schedule_sheet_priority(&grid.sheet_name) >= 60)
        .cloned()
        .collect();
    if selected.is_empty() {
        grids.to_vec()
    } else {
        selected
    }
}

fn looks_like_task_header(header: &str) -> bool {
    (header.contains("工作项") && !header.contains("总任务"))
        || header == "任务"
        || header.contains("任务名称")
        || header.contains("任务内容")
        || header.contains("工作内容")
        || header == "事项"
        || header == "需求事项"
}

fn looks_like_start_header(header: &str) -> bool {
    header.contains("计划开始")
        || header == "开始日期"
        || header == "开始时间"
        || header == "开始"
        || header == "start"
        || header == "startdate"
}

fn looks_like_end_header(header: &str) -> bool {
    header.contains("计划结束")
        || header == "结束日期"
        || header == "结束时间"
        || header == "结束"
        || header == "完成日期"
        || header == "enddate"
}

fn looks_like_deadline_header(header: &str) -> bool {
    header.contains("截止") || header.contains("deadline")
}

fn owner_header_role(header: &str) -> Option<String> {
    if !["负责人", "责任人", "参与人", "执行人"]
        .iter()
        .any(|key| header.contains(key))
    {
        return None;
    }
    let mut role = header.to_string();
    for key in ["负责人", "责任人", "参与人员", "参与人", "执行人"] {
        role = role.replace(key, "");
    }
    Some(role.trim_matches(['(', ')', '（', '）', '-', '_']).to_string())
}

fn note_header_label(header: &str) -> Option<String> {
    let label = if header.contains("排期说明") || header == "说明" {
        "说明"
    } else if header.contains("核心说明") || header.contains("对应原型") {
        "核心说明"
    } else if header.contains("交付物") {
        "交付物"
    } else if header.contains("备注") {
        "备注"
    } else {
        return None;
    };
    Some(label.to_string())
}

#[derive(Debug, Default)]
struct StructuredScheduleColumns {
    code: Option<usize>,
    task: usize,
    start: Option<usize>,
    end: Option<usize>,
    deadline: Option<usize>,
    project: Option<usize>,
    stage: Option<usize>,
    platform: Option<usize>,
    nature: Option<usize>,
    prerequisite: Option<usize>,
    wave: Option<usize>,
    complexity: Option<usize>,
    estimated_days: Option<usize>,
    linked_items: Option<usize>,
    delivery_note: Option<usize>,
    modules: Vec<usize>,
    status: Option<usize>,
    owners: Vec<(usize, String)>,
    notes: Vec<(usize, String)>,
    rank: i32,
}

fn structured_columns_from_header(row: &GridRow) -> Option<StructuredScheduleColumns> {
    let headers: Vec<String> = row
        .cells
        .iter()
        .map(|cell| compact_header_label(cell))
        .collect();
    let task = headers.iter().position(|header| looks_like_task_header(header))?;
    let mut columns = StructuredScheduleColumns {
        task,
        ..StructuredScheduleColumns::default()
    };
    for (index, header) in headers.iter().map(String::as_str).enumerate() {
        if index == task {
            continue;
        }
        if columns.code.is_none()
            && (header == "编号"
                || header.contains("需求编号")
                || header.contains("任务编号")
                || header == "id"
                || header == "序号")
        {
            columns.code = Some(index);
            continue;
        }
        if header.contains("状态") {
            columns.status = Some(index);
            continue;
        }
        if let Some(role) = owner_header_role(header) {
            columns.owners.push((index, role));
            continue;
        }
        if columns.start.is_none() && looks_like_start_header(header) {
            columns.start = Some(index);
            continue;
        }
        if columns.end.is_none() && looks_like_end_header(header) {
            columns.end = Some(index);
            continue;
        }
        if columns.deadline.is_none() && looks_like_deadline_header(header) {
            columns.deadline = Some(index);
            continue;
        }
        if columns.estimated_days.is_none()
            && ["预估工作日", "预计工作日", "预计工时", "预估工时", "预计工期", "预估工期", "工期"]
                .iter()
                .any(|key| header.contains(key))
        {
            columns.estimated_days = Some(index);
            continue;
        }
        if columns.linked_items.is_none()
            && (header.contains("关联q")
                || header.contains("关联需求")
                || header.contains("关联项")
                || header == "关联")
        {
            columns.linked_items = Some(index);
            continue;
        }
        if columns.prerequisite.is_none()
            && (header.contains("前置") || header.contains("依赖项") || header == "依赖")
        {
            columns.prerequisite = Some(index);
            continue;
        }
        if columns.wave.is_none() && (header.contains("波次") || header.contains("提测批次")) {
            columns.wave = Some(index);
            continue;
        }
        if columns.complexity.is_none() && (header.contains("复杂度") || header.contains("难度")) {
            columns.complexity = Some(index);
            continue;
        }
        if columns.nature.is_none()
            && (header.contains("性质")
                || header.contains("需求类型")
                || header.contains("处理方式"))
        {
            columns.nature = Some(index);
            continue;
        }
        if columns.stage.is_none()
            && (header.contains("子工作流") || header.contains("阶段") || header.contains("工作流"))
        {
            columns.stage = Some(index);
            continue;
        }
        if columns.platform.is_none()
            && (header.contains("所属端")
                || header.contains("端别")
                || header.contains("平台")
                || header == "端")
        {
            columns.platform = Some(index);
            continue;
        }
        if columns.delivery_note.is_none()
            && (header.contains("交付要点")
                || header.contains("交付说明")
                || header.contains("排期与交付")
                || header == "要点")
        {
            columns.delivery_note = Some(index);
            continue;
        }
        if columns.project.is_none()
            && (header.contains("版本号")
                || header == "版本"
                || header == "项目"
                || header.contains("项目名称")
                || header.contains("产品线")
                || header.contains("专线"))
        {
            columns.project = Some(index);
            continue;
        }
        if header.contains("业务模块") || header == "模块" || header.contains("所属模块") {
            columns.modules.push(index);
            continue;
        }
        if let Some(label) = note_header_label(header) {
            columns.notes.push((index, label));
        }
    }
    let has_dates =
        columns.start.is_some() || columns.end.is_some() || columns.deadline.is_some();
    let has_dimensions = columns.code.is_some()
        || columns.stage.is_some()
        || columns.platform.is_some()
        || columns.nature.is_some()
        || !columns.modules.is_empty()
        || columns.estimated_days.is_some()
        || columns.wave.is_some();
    if !has_dates && !(columns.code.is_some() && has_dimensions) {
        return None;
    }
    columns.rank = if columns.start.is_some() && columns.end.is_some() {
        100
    } else if columns.start.is_some() || columns.end.is_some() {
        85
    } else if columns.deadline.is_some() {
        65
    } else {
        45
    };
    if columns.code.is_some() {
        columns.rank += 15;
    }
    if !columns.owners.is_empty() {
        columns.rank += 20;
    }
    if headers[task].contains("工作项") {
        columns.rank += 5;
    }
    if columns.stage.is_some() || columns.nature.is_some() {
        columns.rank += 5;
    }
    if columns.platform.is_some() || columns.wave.is_some() {
        columns.rank += 5;
    }
    if columns.notes.len() >= 2 {
        columns.rank += 10;
    }
    Some(columns)
}

fn cell_at(cells: &[String], column: Option<usize>) -> &str {
    column
        .and_then(|index| cells.get(index))
        .map(|value| value.trim())
        .unwrap_or("")
}

fn structured_cell_at(cells: &[String], column: Option<usize>) -> &str {
    let value = cell_at(cells, column);
    if is_empty_schedule_placeholder(value) {
        ""
    } else {
        value
    }
}

fn parse_explicit_schedule_date(value: &str, hint_year: Option<i32>) -> String {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if let Some(date) = parse_date_prefix(trimmed) {
        return date.format("%Y-%m-%d").to_string();
    }
    if let Ok(serial) = trimmed.parse::<i64>() {
        if (20_000..=80_000).contains(&serial) {
            let base = NaiveDate::from_ymd_opt(1899, 12, 30).expect("excel epoch");
            return (base + ChronoDuration::days(serial))
                .format("%Y-%m-%d")
                .to_string();
        }
    }
    let Some(token) = parse_date_tokens(trimmed).into_iter().next() else {
        return String::new();
    };
    let year = hint_year.unwrap_or_else(|| Local::now().year());
    token_date(token, year)
        .map(|date| date.format("%Y-%m-%d").to_string())
        .unwrap_or_default()
}

fn summarize_task_cell(raw: &str) -> (String, Vec<String>) {
    let normalized = raw.replace("\r\n", "\n").replace('\r', "\n");
    let mut lines = normalized.lines();
    let first = lines.next().unwrap_or("").trim();
    let (title, remainder_first) = if let Some(rest) = first.strip_prefix('【') {
        if let Some(end) = rest.find('】') {
            (
                rest[..end].trim().to_string(),
                rest[end + '】'.len_utf8()..].trim().to_string(),
            )
        } else {
            (first.to_string(), String::new())
        }
    } else {
        (first.to_string(), String::new())
    };
    let title = clean_schedule_inline(&title, 120);
    let mut checklist: Vec<String> = Vec::new();
    if !remainder_first.is_empty() {
        checklist.push(remainder_first);
    }
    checklist.extend(
        lines
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(str::to_string),
    );
    (title, normalize_schedule_checklist(&checklist))
}

fn task_with_code(code: &str, title: &str) -> String {
    let code = code.trim();
    let title = title.trim();
    if code.is_empty() || title.to_lowercase().starts_with(&code.to_lowercase()) {
        title.to_string()
    } else {
        format!("{code} {title}")
    }
}

fn is_schedule_summary_row(cells: &[String], task_column: usize) -> bool {
    cells.iter().enumerate().any(|(index, cell)| {
        if index == task_column {
            return false;
        }
        let compact = compact_header_label(cell);
        matches!(compact.as_str(), "合计" | "总计" | "小计")
            || ["合计", "总计", "小计"]
                .iter()
                .any(|suffix| compact.ends_with(suffix))
    })
}

#[derive(Debug, Clone)]
struct StructuredScheduleRow {
    code: String,
    draft: ScheduleDraftItem,
}

fn parse_structured_schedule_grid(
    grid: &ParsedGrid,
    terms: &[String],
    hint_year: Option<i32>,
) -> Option<(i32, Vec<StructuredScheduleRow>)> {
    let mut header: Option<(usize, StructuredScheduleColumns)> = None;
    for (index, row) in grid.rows.iter().take(15).enumerate() {
        if let Some(columns) = structured_columns_from_header(row) {
            let replace = header
                .as_ref()
                .map(|(_, current)| columns.rank > current.rank)
                .unwrap_or(true);
            if replace {
                header = Some((index, columns));
            }
        }
    }
    let (header_index, columns) = header?;
    let mut rows = Vec::new();
    for row in grid.rows.iter().skip(header_index + 1) {
        if row.cells.iter().all(|cell| cell.trim().is_empty()) || is_separator_row(&row.cells) {
            continue;
        }
        let cells: Vec<String> = row.cells.iter().map(|cell| cell.trim().to_string()).collect();
        let raw_task = cell_at(&cells, Some(columns.task));
        if raw_task.is_empty() || raw_task.chars().count() < 2 {
            continue;
        }
        if is_schedule_summary_row(&cells, columns.task) {
            continue;
        }
        let lowered = raw_task.to_lowercase();
        if lowered == "工作项" || lowered == "任务" || lowered == "任务名称" {
            continue;
        }
        let code = cell_at(&cells, columns.code)
            .trim_matches('`')
            .trim()
            .to_string();
        let (title, checklist) = summarize_task_cell(raw_task);
        if title.is_empty() {
            continue;
        }
        let start =
            parse_explicit_schedule_date(structured_cell_at(&cells, columns.start), hint_year);
        let end = parse_explicit_schedule_date(structured_cell_at(&cells, columns.end), hint_year);
        let deadline =
            parse_explicit_schedule_date(structured_cell_at(&cells, columns.deadline), hint_year);
        let week_start = start;
        let week_end = end;
        let week_label = match (week_start.is_empty(), week_end.is_empty()) {
            (false, false) if week_start == week_end => week_start.clone(),
            (false, false) => format!("{week_start} ~ {week_end}"),
            (false, true) => week_start.clone(),
            (true, false) => week_end.clone(),
            _ => String::new(),
        };
        let mut owner_parts = Vec::new();
        for (column, role) in &columns.owners {
            let name = cell_at(&cells, Some(*column));
            if is_empty_schedule_placeholder(name) {
                continue;
            }
            owner_parts.push(if role.is_empty() {
                name.to_string()
            } else {
                format!("{role}：{name}")
            });
        }
        let owner = owner_parts.join("；");
        let mut note_parts = Vec::new();
        for (column, label) in &columns.notes {
            let value = cell_at(&cells, Some(*column));
            if is_empty_schedule_placeholder(value) {
                continue;
            }
            note_parts.push(if columns.notes.len() == 1 && label == "说明" {
                value.to_string()
            } else {
                format!("{label}：{value}")
            });
        }
        let raw_row = clean_schedule_field(
            &cells
                .iter()
                .filter(|cell| !cell.is_empty())
                .cloned()
                .collect::<Vec<_>>()
                .join(" | "),
            1_000,
        );
        let task = task_with_code(&code, &title);
        let status_raw = cell_at(&cells, columns.status);
        let source_ref = if grid.sheet_name.is_empty() {
            format!("第{}行", row.row_number)
        } else {
            format!("{}!第{}行", grid.sheet_name, row.row_number)
        };
        rows.push(StructuredScheduleRow {
            code: code.trim().to_string(),
            draft: ScheduleDraftItem {
                task,
                project: clean_schedule_field(cell_at(&cells, columns.project), 120),
                module: clean_schedule_field(
                    &join_columns(&cells, &columns.modules, " / "),
                    120,
                ),
                owner: owner.clone(),
                week_start,
                week_end,
                week_label,
                status: item_status_from_text(status_raw).into(),
                mine: auto_mine(&owner, &raw_row, terms),
                mine_override: 0,
                source_ref: clean_schedule_field(&source_ref, 120),
                raw_text: raw_row,
                note: clean_schedule_field(&note_parts.join("；"), 500),
                stage: clean_schedule_inline(structured_cell_at(&cells, columns.stage), 120),
                platform: clean_schedule_inline(structured_cell_at(&cells, columns.platform), 80),
                nature: clean_schedule_inline(structured_cell_at(&cells, columns.nature), 80),
                prerequisite: clean_schedule_inline(
                    structured_cell_at(&cells, columns.prerequisite),
                    300,
                ),
                wave: clean_schedule_inline(structured_cell_at(&cells, columns.wave), 80),
                complexity: clean_schedule_inline(structured_cell_at(&cells, columns.complexity), 40),
                deadline,
                estimated_days: clean_schedule_inline(
                    structured_cell_at(&cells, columns.estimated_days),
                    40,
                ),
                linked_items: clean_schedule_inline(
                    structured_cell_at(&cells, columns.linked_items),
                    160,
                ),
                delivery_note: clean_schedule_field(
                    structured_cell_at(&cells, columns.delivery_note),
                    1_000,
                ),
                checklist,
            },
        });
    }
    if rows.is_empty() {
        None
    } else {
        Some((columns.rank, rows))
    }
}

fn merge_structured_draft(
    existing: &mut ScheduleDraftItem,
    existing_rank: &mut i32,
    incoming: &ScheduleDraftItem,
    incoming_rank: i32,
) {
    let incoming_wins = incoming_rank > *existing_rank;
    let fill = |target: &mut String, value: &String, wins: bool| {
        let value = value.trim();
        if !value.is_empty() && (target.trim().is_empty() || wins) && target.trim() != value {
            *target = value.to_string();
        }
    };
    fill(&mut existing.task, &incoming.task, incoming_wins);
    fill(&mut existing.project, &incoming.project, incoming_wins);
    fill(&mut existing.module, &incoming.module, incoming_wins);
    fill(&mut existing.owner, &incoming.owner, incoming_wins);
    fill(&mut existing.week_start, &incoming.week_start, incoming_wins);
    fill(&mut existing.week_end, &incoming.week_end, incoming_wins);
    fill(&mut existing.week_label, &incoming.week_label, incoming_wins);
    fill(&mut existing.stage, &incoming.stage, incoming_wins);
    fill(&mut existing.platform, &incoming.platform, incoming_wins);
    fill(&mut existing.nature, &incoming.nature, incoming_wins);
    fill(&mut existing.prerequisite, &incoming.prerequisite, incoming_wins);
    fill(&mut existing.wave, &incoming.wave, incoming_wins);
    fill(&mut existing.complexity, &incoming.complexity, incoming_wins);
    fill(&mut existing.deadline, &incoming.deadline, incoming_wins);
    fill(&mut existing.estimated_days, &incoming.estimated_days, incoming_wins);
    fill(&mut existing.linked_items, &incoming.linked_items, incoming_wins);
    fill(&mut existing.delivery_note, &incoming.delivery_note, incoming_wins);
    let existing_note = existing.note.trim();
    let incoming_note = incoming.note.trim();
    if !incoming_note.is_empty() && existing_note != incoming_note {
        if existing_note.is_empty() || incoming_note.contains(existing_note) {
            existing.note = incoming_note.to_string();
        } else if !existing_note.contains(incoming_note) {
            let mut seen = BTreeSet::new();
            let merged = existing_note
                .lines()
                .chain(incoming_note.lines())
                .map(str::trim)
                .filter(|line| !line.is_empty() && seen.insert(line.to_lowercase()))
                .collect::<Vec<_>>()
                .join("\n");
            existing.note = clean_schedule_field(&merged, 500);
        }
    }
    if !incoming.checklist.is_empty() {
        let mut combined = existing.checklist.clone();
        combined.extend(incoming.checklist.iter().cloned());
        existing.checklist = normalize_schedule_checklist(&combined);
    }
    if !incoming.status.is_empty()
        && incoming.status != "candidate"
        && (existing.status == "candidate" || incoming_wins)
    {
        existing.status.clone_from(&incoming.status);
    }
    if !incoming.raw_text.is_empty() && (existing.raw_text.is_empty() || incoming_wins) {
        existing.raw_text.clone_from(&incoming.raw_text);
    }
    if incoming_wins {
        *existing_rank = incoming_rank;
    }
}

fn schedule_drafts_from_workbook(
    grids: &[ParsedGrid],
    terms: &[String],
    hint_year: Option<i32>,
) -> Option<Vec<ScheduleDraftItem>> {
    let mut parsed: Vec<(i32, Vec<StructuredScheduleRow>)> = grids
        .iter()
        .filter_map(|grid| parse_structured_schedule_grid(grid, terms, hint_year))
        .collect();
    if parsed.is_empty() {
        return None;
    }
    parsed.sort_by(|left, right| right.0.cmp(&left.0));
    let mut drafts: Vec<ScheduleDraftItem> = Vec::new();
    let mut ranks: Vec<i32> = Vec::new();
    let mut by_key: HashMap<String, usize> = HashMap::new();
    for (rank, rows) in parsed {
        for row in rows {
            let key = if row.code.trim().is_empty() {
                format!(
                    "task\u{1f}{}\u{1f}{}",
                    row.draft.task.to_lowercase(),
                    row.draft.week_start
                )
            } else {
                format!("code\u{1f}{}", row.code.to_lowercase())
            };
            if let Some(&index) = by_key.get(&key) {
                merge_structured_draft(&mut drafts[index], &mut ranks[index], &row.draft, rank);
            } else {
                by_key.insert(key, drafts.len());
                drafts.push(row.draft);
                ranks.push(rank);
            }
        }
    }
    for draft in &mut drafts {
        let mine_source = if draft.raw_text.trim().is_empty() {
            draft.task.clone()
        } else {
            draft.raw_text.clone()
        };
        draft.mine = auto_mine(&draft.owner, &mine_source, terms);
    }
    if drafts.is_empty() {
        None
    } else {
        Some(drafts)
    }
}

fn week_fields_for_row(
    week_raw: &str,
    row_text: &str,
    hint_year: Option<i32>,
    default_scope: &str,
    default_parsed: Option<(String, String)>,
) -> (String, String, String) {
    let parsed = parse_week_scope_from_text(week_raw, hint_year)
        .or_else(|| parse_week_scope_from_text(row_text, hint_year))
        .or(default_parsed);
    let label = if !week_raw.trim().is_empty() {
        clean_schedule_field(week_raw, 60).replace(['\r', '\n'], " ")
    } else if !default_scope.is_empty() {
        default_scope.to_string()
    } else if let Some((start, end)) = parsed.clone() {
        format!("{start} ~ {end}")
    } else {
        String::new()
    };
    match parsed {
        Some((start, end)) => (start, end, label),
        None => (String::new(), String::new(), label),
    }
}

fn item_status_from_text(raw: &str) -> &'static str {
    let text = raw.trim();
    if text.contains("取消") || text.contains("已完成") || text.contains("已上线") || text.contains("已关闭") {
        "excluded"
    } else if text.contains("已确认") {
        "confirmed"
    } else {
        "candidate"
    }
}

fn grids_to_drafts(
    grids: &[ParsedGrid],
    terms: &[String],
    default_scope: &str,
    hint_year: Option<i32>,
) -> Vec<ScheduleDraftItem> {
    let default_parsed = parse_week_scope_from_text(default_scope, hint_year);
    let mut drafts: Vec<ScheduleDraftItem> = Vec::new();
    let mut seen = BTreeSet::new();
    'grid: for grid in grids {
        let rows: Vec<&GridRow> = grid
            .rows
            .iter()
            .filter(|row| row.cells.iter().any(|cell| !cell.trim().is_empty()))
            .collect();
        if rows.is_empty() {
            continue;
        }
        let mut header_index: Option<usize> = None;
        for (index, row) in rows.iter().take(5).enumerate() {
            let kinds = row
                .cells
                .iter()
                .filter(|cell| header_kind(cell).is_some())
                .count();
            let non_empty = row.cells.iter().filter(|cell| !cell.trim().is_empty()).count();
            if kinds >= 2 && non_empty >= 2 {
                header_index = Some(index);
                break;
            }
        }
        if let Some(header_index) = header_index {
            let header = rows[header_index];
            let mut map = ColumnMap::default();
            for (column, cell) in header.cells.iter().enumerate() {
                let Some(kind) = header_kind(cell) else {
                    continue;
                };
                map.mapped.insert(column);
                match kind {
                    "task" => map.task.push(column),
                    "owner" => map.owner.push(column),
                    "project" => map.project.push(column),
                    "module" => map.module.push(column),
                    "week" => map.week.push(column),
                    "status" => map.status.push(column),
                    "note" => map.note.push(column),
                    _ => {}
                }
            }
            if map.task.is_empty() {
                let mut best: Option<(usize, usize)> = None;
                let data_rows = &rows[header_index + 1..];
                for column in 0..MAX_SCHEDULE_GRID_COLS {
                    if map.mapped.contains(&column) {
                        continue;
                    }
                    let mut total = 0usize;
                    let mut hits = 0usize;
                    for row in data_rows.iter().take(40) {
                        if let Some(cell) = row.cells.get(column) {
                            let len = cell.trim().chars().count();
                            if len > 0 {
                                hits += 1;
                                total += len;
                            }
                        }
                    }
                    if hits > 0 && best.map(|(_, best_total)| total > best_total).unwrap_or(true) {
                        best = Some((column, total));
                    }
                }
                if let Some((column, _)) = best {
                    map.task.push(column);
                    map.mapped.insert(column);
                }
            }
            let header_key: String = header
                .cells
                .iter()
                .map(|cell| cell.trim().to_lowercase())
                .collect::<Vec<_>>()
                .join("\u{1f}");
            let header_cells: Vec<String> = header.cells.iter().map(|cell| cell.trim().to_string()).collect();
            for row in &rows[header_index + 1..] {
                let cells: Vec<String> = row.cells.iter().map(|cell| cell.trim().to_string()).collect();
                if cells.iter().all(|cell| cell.is_empty()) || is_separator_row(&cells) {
                    continue;
                }
                let row_key: String = cells
                    .iter()
                    .map(|cell| cell.to_lowercase())
                    .collect::<Vec<_>>()
                    .join("\u{1f}");
                if row_key.trim_end_matches('\u{1f}') == header_key.trim_end_matches('\u{1f}') {
                    continue;
                }
                if cells.len() == header_cells.len()
                    && cells
                        .iter()
                        .zip(header_cells.iter())
                        .all(|(left, right)| left.eq_ignore_ascii_case(right))
                {
                    continue;
                }
                let mut task = join_columns(&cells, &map.task, "；");
                if task.is_empty() {
                    let others: Vec<usize> = (0..cells.len())
                        .filter(|column| {
                            !cells.get(*column).map(|cell| cell.trim().is_empty()).unwrap_or(true)
                                && !map.owner.contains(column)
                                && !map.week.contains(column)
                                && !map.status.contains(column)
                                && !map.note.contains(column)
                                && !map.task.contains(column)
                        })
                        .collect();
                    task = join_columns(&cells, &others, "；");
                }
                task = clean_schedule_field(&task, 300);
                if task.is_empty() {
                    continue;
                }
                let owner = join_columns(&cells, &map.owner, "、");
                let raw_row = cells
                    .iter()
                    .filter(|cell| !cell.is_empty())
                    .cloned()
                    .collect::<Vec<_>>()
                    .join(" | ");
                let raw_row = clean_schedule_field(&raw_row, 1_000);
                let week_raw = join_columns(&cells, &map.week, " ");
                let (week_start, week_end, week_label) = week_fields_for_row(
                    &week_raw,
                    &raw_row,
                    hint_year,
                    default_scope,
                    default_parsed.clone(),
                );
                let status_raw = join_columns(&cells, &map.status, " ");
                let mine_source = if map.owner.is_empty() || !owner.is_empty() { raw_row.clone() } else { task.clone() };
                let key = format!("{}\u{1f}{}\u{1f}{}", task.to_lowercase(), owner.to_lowercase(), week_start);
                if !seen.insert(key) {
                    continue;
                }
                let source_ref = if grid.sheet_name.is_empty() {
                    format!("第{}行", row.row_number)
                } else {
                    format!("{}!第{}行", grid.sheet_name, row.row_number)
                };
                drafts.push(ScheduleDraftItem {
                    task,
                    project: join_columns(&cells, &map.project, "；"),
                    module: join_columns(&cells, &map.module, "；"),
                    owner: owner.clone(),
                    week_start,
                    week_end,
                    week_label,
                    status: item_status_from_text(&status_raw).into(),
                    mine: auto_mine(&owner, &mine_source, terms),
                    mine_override: 0,
                    source_ref: clean_schedule_field(&source_ref, 120),
                    raw_text: raw_row,
                    note: clean_schedule_field(&join_columns(&cells, &map.note, "；"), 500),
                    ..ScheduleDraftItem::default()
                });
                if drafts.len() >= MAX_SCHEDULE_ITEMS_PER_DOC {
                    break 'grid;
                }
            }
            continue;
        }
        // No header row: treat every non-empty row/line as one candidate task.
        for row in rows {
            let cells: Vec<String> = row
                .cells
                .iter()
                .map(|cell| cell.trim().to_string())
                .filter(|cell| !cell.is_empty())
                .collect();
            if cells.is_empty() || is_separator_row(&cells) {
                continue;
            }
            let raw_row = cells.join(" | ");
            let owner = if cells.len() > 1 && !terms.is_empty() {
                cells
                    .iter()
                    .filter(|cell| terms.iter().any(|term| cell.to_lowercase().contains(&term.to_lowercase())))
                    .cloned()
                    .collect::<Vec<_>>()
                    .join("、")
            } else {
                String::new()
            };
            let task = if cells.len() == 1 {
                let line = cells[0].trim();
                let trimmed = line.trim_start();
                if trimmed.starts_with('#') || trimmed.ends_with('：') || trimmed.ends_with(':') {
                    continue;
                }
                clean_schedule_field(strip_text_bullet(trimmed), 300)
            } else {
                let mut parts: Vec<String> = Vec::new();
                for cell in &cells {
                    if owner.split('、').any(|name| name == cell) {
                        continue;
                    }
                    let looks_like_date = parse_date_tokens(cell).len() > 0 && cell.chars().count() <= 24;
                    let looks_like_status = matches!(
                        cell.as_str(),
                        "未开始" | "进行中" | "已完成" | "已取消" | "高风险" | "正常" | "延期"
                    );
                    if looks_like_date || looks_like_status {
                        continue;
                    }
                    parts.push(cell.clone());
                }
                if parts.is_empty() {
                    parts = cells.clone();
                }
                clean_schedule_field(&parts.join("；"), 300)
            };
            if task.chars().count() < 2 {
                continue;
            }
            let (week_start, week_end, week_label) = week_fields_for_row(
                "",
                &raw_row,
                hint_year,
                default_scope,
                default_parsed.clone(),
            );
            let key = format!("{}\u{1f}{}\u{1f}{}", task.to_lowercase(), owner.to_lowercase(), week_start);
            if !seen.insert(key) {
                continue;
            }
            let source_ref = if grid.sheet_name.is_empty() {
                format!("第{}行", row.row_number)
            } else {
                format!("{}!第{}行", grid.sheet_name, row.row_number)
            };
            drafts.push(ScheduleDraftItem {
                task,
                project: String::new(),
                module: String::new(),
                owner: owner.clone(),
                week_start,
                week_end,
                week_label,
                status: "candidate".into(),
                mine: auto_mine(&owner, &raw_row, terms),
                mine_override: 0,
                source_ref,
                raw_text: clean_schedule_field(&raw_row, 1_000),
                note: String::new(),
                ..ScheduleDraftItem::default()
            });
            if drafts.len() >= MAX_SCHEDULE_ITEMS_PER_DOC {
                break 'grid;
            }
        }
    }
    drafts
}

#[allow(clippy::too_many_arguments)]
fn build_import_doc(
    source_kind: &str,
    file_name: &str,
    title: &str,
    source_path: String,
    raw_text: String,
    grids: &[ParsedGrid],
    content_hash: String,
    terms: &[String],
    week_scope: &str,
    duplicates: &HashMap<String, String>,
) -> ScheduleImportDoc {
    let default_scope = clean_week_scope(week_scope);
    let hint_text = format!("{title} {file_name} {default_scope}");
    let hint_year = extract_year_hint(&hint_text);
    let items = schedule_drafts_from_workbook(grids, terms, hint_year)
        .unwrap_or_else(|| grids_to_drafts(grids, terms, &default_scope, hint_year));
    let mut warnings = Vec::new();
    if items.is_empty() {
        warnings.push("没有自动识别出结构化任务，可查看原文后手动添加条目。".to_string());
    }
    let duplicate_of = duplicates.get(&content_hash).cloned().unwrap_or_default();
    ScheduleImportDoc {
        source_kind: source_kind.to_string(),
        file_name: file_name.to_string(),
        title: clean_schedule_title(title, file_name, &raw_text),
        raw_text: truncate_chars(raw_text, MAX_SCHEDULE_RAW_CHARS),
        week_scope: default_scope,
        content_hash,
        source_path,
        duplicate_of,
        warnings,
        items,
    }
}

fn preview_schedule_text(
    text: &str,
    title: &str,
    week_scope: &str,
    terms: &[String],
    duplicates: &HashMap<String, String>,
) -> ScheduleImportDoc {
    let trimmed = text.trim();
    let raw = truncate_chars(trimmed.to_string(), MAX_SCHEDULE_RAW_CHARS);
    let grids = parse_text_grids(trimmed);
    let markdown = trimmed.lines().filter(|line| line.trim_start().starts_with('|')).count() >= 2;
    build_import_doc(
        if markdown { "markdown" } else { "text" },
        "",
        title,
        String::new(),
        raw.clone(),
        &grids,
        sha256_hex(raw.as_bytes()),
        terms,
        week_scope,
        duplicates,
    )
}

fn preview_schedule_file(
    path: &Path,
    terms: &[String],
    week_scope: &str,
    duplicates: &HashMap<String, String>,
) -> Result<ScheduleImportDoc, String> {
    let metadata = fs::metadata(path).map_err(|error| format!("无法读取文件：{error}"))?;
    if !metadata.is_file() {
        return Err("不是可读取的文件".into());
    }
    if metadata.len() > MAX_SCHEDULE_FILE_BYTES {
        return Err("文件超过 20 MB 上限".into());
    }
    let ext = schedule_extension(path);
    let file_name = path
        .file_name()
        .and_then(|value| value.to_str())
        .map(|value| clean_schedule_field(value, 200))
        .unwrap_or_default();
    let bytes = fs::read(path).map_err(|error| format!("无法读取文件：{error}"))?;
    let content_hash = sha256_hex(&bytes);
    let source_path = path.to_string_lossy().to_string();
    match ext.as_str() {
        "xlsx" | "xlsm" => {
            let grids = select_schedule_workbook_grids(&parse_xlsx_bytes(&bytes)?);
            let raw_text = render_grids_text(&grids);
            Ok(build_import_doc(
                "excel",
                &file_name,
                "",
                source_path,
                raw_text,
                &grids,
                content_hash,
                terms,
                week_scope,
                duplicates,
            ))
        }
        "csv" | "tsv" => {
            let text = String::from_utf8_lossy(&bytes).into_owned();
            let grids = parse_delimited_grids(&text, if ext == "tsv" { Some('\t') } else { None });
            let raw_text = if text.trim().is_empty() { render_grids_text(&grids) } else { text };
            Ok(build_import_doc(
                "csv",
                &file_name,
                "",
                source_path,
                raw_text,
                &grids,
                content_hash,
                terms,
                week_scope,
                duplicates,
            ))
        }
        "txt" | "md" | "markdown" | "text" => {
            let text = String::from_utf8_lossy(&bytes).into_owned();
            let grids = parse_text_grids(&text);
            Ok(build_import_doc(
                if matches!(ext.as_str(), "md" | "markdown") { "markdown" } else { "text" },
                &file_name,
                "",
                source_path,
                text,
                &grids,
                content_hash,
                terms,
                week_scope,
                duplicates,
            ))
        }
        "pdf" => {
            let text = pdf_extract::extract_text_from_mem(&bytes)
                .map_err(|error| format!("PDF 文本解析失败：{error}"))?;
            let grids = parse_text_grids(&text);
            Ok(build_import_doc(
                "pdf",
                &file_name,
                "",
                source_path,
                text,
                &grids,
                content_hash,
                terms,
                week_scope,
                duplicates,
            ))
        }
        "xls" => Err("旧版 .xls 暂不支持，请在 Excel 中另存为 .xlsx 后再导入".into()),
        image if SCHEDULE_IMAGE_EXTENSIONS.contains(&image) => {
            let text = production::local_ocr_frame(path)?;
            let grids = parse_text_grids(&text);
            Ok(build_import_doc(
                "image",
                &file_name,
                "",
                source_path,
                text,
                &grids,
                content_hash,
                terms,
                week_scope,
                duplicates,
            ))
        }
        _ => Err("不支持的排期文件类型".into()),
    }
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
    let kind = normalize_report_kind(&input.kind).to_string();
    let is_daily = kind == "daily";
    let report_date = if is_daily {
        report_date_from_input(&input)?
    } else {
        String::new()
    };
    let excluded: BTreeSet<String> = input
        .excluded
        .iter()
        .filter(|key| is_commit_ref(key))
        .cloned()
        .collect();
    let extra: String = input
        .extra_context
        .trim()
        .chars()
        .take(MAX_EXTRA_CHARS)
        .collect();
    let daily_records = if is_daily {
        Vec::new()
    } else {
        service.load_daily_reports(&input.daily_ids)?
    };
    let plan_items = if is_daily {
        Vec::new()
    } else {
        service.load_plan_items(&input.schedule_item_ids)?
    };
    let plan_points = build_plan_points(&plan_items);
    let required_points = build_required_points(&extra, &daily_records);
    let valid_refs: BTreeSet<String> = required_points
        .iter()
        .map(|point| point.id.clone())
        .collect();
    let daily_context = build_daily_context(&daily_records);
    if token.is_cancelled() {
        return Err("已取消".into());
    }
    let mut scan_params = input.scan_params();
    if is_daily {
        scan_params.since = normalize_rfc3339(&report_date, false)?;
        scan_params.until = normalize_rfc3339(&report_date, true)?;
    }
    let has_paths = scan_params.paths.iter().any(|path| !path.trim().is_empty())
        || !scan_params.path.trim().is_empty();
    let scan = if has_paths {
        progress("scan", 5, "正在读取 Git 提交…");
        // Dropping the scan future also drops the child git process
        // (`kill_on_drop`), so cancelling does not wait for a 60s git log.
        tokio::select! {
            _ = token.cancelled() => return Err("已取消".into()),
            scan = service.scan(scan_params.clone()) => scan?,
        }
    } else {
        empty_scan(
            if is_daily {
                "手动记录"
            } else {
                "日报整合"
            },
            &scan_params.since,
            &scan_params.until,
        )
    };
    if has_paths {
        progress("scan", 30, &format!("已读取 {} 条提交", scan.commits.len()));
    }
    let selected: Vec<&CommitEvidence> = scan
        .commits
        .iter()
        .filter(|commit| !excluded.contains(&commit.hash) && !excluded.contains(&commit.key))
        .collect();
    if selected.is_empty()
        && required_points.is_empty()
        && daily_records.is_empty()
    {
        return Err(if is_daily {
            "今天没有可分析的提交，也没有填写必须包含的信息".into()
        } else {
            "这段时间没有可分析的提交、日报或必须包含的信息".into()
        });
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
    let tone = match input.tone.trim() {
        "detailed" => "详细",
        "concise" => "精简",
        _ => "标准",
    };
    let system = if is_daily {
        "你是一名严谨的研发日报编辑。你只能依据用户提供的 Git 证据、必须包含信息和所选日报写作。禁止编造未提交的功能、上线、验收、百分比、业务指标或用户反馈；不要把打算做的事写成已完成事项。每条 Git 驱动的完成事项和风险必须引用真实 evidenceIds；会议、需求、遗留问题与方案等非代码信息必须用 sourceRefs 引用对应的 M1... 或 D1...。必须覆盖全部 M/D 引用，可合并同主题事项但不得遗漏。日报只记录今天已经发生的工作、会议、需求、遗留问题与方案，不要生成计划或未来安排字段，也不要写进 sections。输出必须是 JSON，不要 Markdown 代码围栏。"
    } else {
        "你是一名严谨的研发周报编辑。你只能依据用户提供的 Git 证据、必须包含信息和纳入的日报写作。禁止编造未提交的功能、上线、验收、百分比、业务指标或用户反馈；不要把手头计划写成已完成事项。每条 Git 驱动的完成事项和风险必须引用真实 evidenceIds；会议、决策、业务结果等非代码信息必须用 sourceRefs 引用对应的 M1... 或 D1...。必须覆盖全部 M/D 引用，可合并同主题事项但不得遗漏。只写本周已经发生的工作，不要生成下周计划。输出必须同时包含两层：title、summary、briefGroups 是给不负责前端技术的公司领导看的本周简报，sections 是保留模块、分支、集成过程与技术证据的研发档案。简报按业务成果归并同一目标的提交，优先说明哪项能力发生变化、解决了什么问题、谁受益，使用业务语言并省略实现细节；不要按代码量或提交数排序，关键的小范围修复可以比大量样式调整更重要。纯合并、把代码同步或发布到 develop、deploy_test 等集成或发布分支只是代码流转，不构成业务成果，一律不得写入简报，也不得概括成“完成多轮分支集成”“合并同步”；即使它们是本周唯一改动，也只能写入研发档案（属于必须包含信息时除外）。文案/单位/颜色/圆角/光效等样式微调、少量字段或列增删、提示重复/滚动/顺序等小修复、纯重构/改名/路由/组件拆分和依赖调整默认只写入研发档案；只有非合并类且构成本周唯一成果或属于必须包含信息时，才客观概括，不得拔高。简报 1-3 个业务栏目、总计不超过 6 条，并省略低价值事项及其 evidenceIds；简报不得虚构影响、上线、验收、业务指标或用户反馈，不出现分支名、提交 hash、组件名、CSS/样式属性或纯实现术语。sections 2-5 个栏目，完整保留实质技术工作、模块、分支与集成过程，不要只复述提交标题，风险仍写入 risks。输出必须是 JSON，不要 Markdown 代码围栏。"
    };
    progress("prompt", 35, "正在整理证据与提示词…");
    let user = build_report_prompt(
        &scan,
        &selected,
        &evidence,
        &required_points,
        &daily_context,
        tone,
        &input.author,
        &kind,
        &report_date,
    );
    let ai = report_ai_config(production)?;
    if token.is_cancelled() {
        return Err("已取消".into());
    }
    progress(
        "ai",
        40,
        if is_daily {
            "模型正在生成日报…"
        } else {
            "模型正在生成周报…"
        },
    );
    let chat = clients::chat(&ai, system, &user, token).await?;
    if token.is_cancelled() {
        return Err("已取消".into());
    }
    progress("validate", 85, "正在校验证据引用…");
    let default_title = if is_daily {
        format!("{report_date} 工作日报")
    } else {
        format!("{} 工作周报", scan.name)
    };
    let (mut report, engine, mut warning) = match parse_report(
        &chat.content,
        &valid_ids,
        &valid_refs,
        &default_title,
    ) {
            Ok(report) => (report, "ai".to_string(), String::new()),
            Err(error) => (
                fallback_report(
                    &scan,
                    &selected,
                    &evidence,
                    &required_points,
                    &kind,
                    &report_date,
                    &input.tone,
                ),
                "local".to_string(),
                format!(
                    "模型输出没有通过证据校验，已改用 Git 证据与必须包含信息生成保守草稿：{error}"
                ),
            ),
        };
    if is_daily {
        strip_daily_plan_fields(&mut report);
    } else {
        let integration_ids = integration_evidence_ids(&selected, &evidence);
        limit_weekly_brief(&mut report, &integration_ids);
    }
    if engine == "ai" {
        ensure_required_coverage(&mut report, &required_points, &kind);
    }
    let mut usage = production::Usage {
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
    if !is_daily {
        report.next_steps = Vec::new();
        if !plan_points.is_empty() {
            let valid_plan_refs: BTreeSet<String> = plan_points
                .iter()
                .map(|point| point.id.clone())
                .collect();
            progress("plan", 88, "正在整理下周计划…");
            let plan_user = build_plan_prompt(&plan_points);
            let plan_result = clients::chat(
                &ai,
                "你是周报里的下周计划编辑。你只负责把用户选中的排期条目整理成下周打算做的事，不分析、不改写本周完成内容，不补充任何未提供的任务。只能依据【下周排期】条目写作；每条计划必须用 planRefs 引用对应 P 编号，可合并且仅可合并同主题条目，不得遗漏任何 P 编号；不得把计划写成已经完成，不要在 summary 中出现 P 编号、分支名或提交 hash。只输出 JSON，不要 Markdown 代码围栏。",
                &plan_user,
                token,
            )
            .await;
            if token.is_cancelled() {
                return Err("已取消".into());
            }
            match plan_result {
                Ok(plan_chat) => {
                    add_chat_usage(&mut usage, &plan_chat);
                    match parse_next_steps(&plan_chat.content, &valid_plan_refs) {
                        Ok(items) => {
                            report.next_steps = normalize_next_steps(items, &plan_points);
                        }
                        Err(error) => {
                            report.next_steps = normalize_next_steps(Vec::new(), &plan_points);
                            if !warning.is_empty() {
                                warning.push(' ');
                            }
                            warning.push_str(&format!(
                                "下周计划模型输出没有通过校验，已按排期池条目整理：{error}"
                            ));
                        }
                    }
                }
                Err(error) => {
                    report.next_steps = normalize_next_steps(Vec::new(), &plan_points);
                    if !warning.is_empty() {
                        warning.push(' ');
                    }
                    warning.push_str(&format!(
                        "下周计划生成失败，已按排期池条目整理：{error}"
                    ));
                }
            }
        }
    }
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
    progress("save", 94, "正在保存到报告库…");
    if let Err(error) = service.save_report(&input, &scan, &result, &plan_items) {
        result.history_id.clear();
        result.saved_at = 0;
        if !result.warning.is_empty() {
            result.warning.push(' ');
        }
        result.warning.push_str(&format!(
            "{}已生成，但报告库保存失败：{error}",
            if is_daily { "日报" } else { "周报" }
        ));
    }
    progress(
        "done",
        100,
        if is_daily {
            "日报已生成"
        } else {
            "周报已生成"
        },
    );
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

fn add_chat_usage(usage: &mut production::Usage, chat: &clients::ChatResult) {
    usage.prompt_tokens += chat.prompt_tokens;
    usage.uncached_input_tokens += chat.uncached_input_tokens;
    usage.completion_tokens += chat.completion_tokens;
    usage.cached_tokens += chat.cached_tokens;
    usage.cache_write_tokens += chat.cache_write_tokens;
    usage.reasoning_tokens += chat.reasoning_tokens;
    let plan_currency = chat.provider_currency.as_deref().unwrap_or("").trim();
    if usage.provider_currency.is_empty() || usage.provider_currency.eq_ignore_ascii_case("CNY") {
        if !plan_currency.is_empty() {
            usage.provider_currency = plan_currency.to_string();
        }
        usage.provider_cost += chat.provider_cost.unwrap_or(0.0);
    } else if usage.provider_currency.eq_ignore_ascii_case(plan_currency) {
        usage.provider_cost += chat.provider_cost.unwrap_or(0.0);
    }
}

#[derive(Debug, Clone)]
struct RequiredPoint {
    id: String,
    text: String,
}

#[derive(Debug, Clone)]
struct PlanPoint {
    id: String,
    item: ScheduleItem,
}

impl ScheduleItem {
    fn prompt_line(&self) -> String {
        let mut parts = vec![self.task.trim().to_string()];
        if !self.project.trim().is_empty() {
            parts.push(format!("项目：{}", self.project.trim()));
        }
        if !self.module.trim().is_empty() {
            parts.push(format!("模块：{}", self.module.trim()));
        }
        if !self.stage.trim().is_empty() {
            parts.push(format!("阶段：{}", self.stage.trim()));
        }
        if !self.platform.trim().is_empty() {
            parts.push(format!("所属端：{}", self.platform.trim()));
        }
        if !self.nature.trim().is_empty() {
            parts.push(format!("性质：{}", self.nature.trim()));
        }
        if !self.owner.trim().is_empty() {
            parts.push(format!("负责人：{}", self.owner.trim()));
        }
        let when = if !self.week_label.trim().is_empty() {
            self.week_label.trim().to_string()
        } else if !self.week_start.is_empty() && !self.week_end.is_empty() {
            format!("{} 至 {}", self.week_start, self.week_end)
        } else {
            String::new()
        };
        if !when.is_empty() {
            parts.push(format!("时间：{when}"));
        }
        if !self.deadline.trim().is_empty() {
            parts.push(format!("截止：{}", self.deadline.trim()));
        }
        if !self.wave.trim().is_empty() {
            parts.push(format!("波次：{}", self.wave.trim()));
        }
        if !self.complexity.trim().is_empty() {
            parts.push(format!("复杂度：{}", self.complexity.trim()));
        }
        if !self.estimated_days.trim().is_empty() {
            parts.push(format!("预估工作日：{}", self.estimated_days.trim()));
        }
        if !self.prerequisite.trim().is_empty() {
            parts.push(format!("前置依赖：{}", self.prerequisite.trim()));
        }
        if !self.linked_items.trim().is_empty() {
            parts.push(format!("关联：{}", self.linked_items.trim()));
        }
        if !self.delivery_note.trim().is_empty() {
            parts.push(format!("交付要点：{}", self.delivery_note.trim()));
        }
        if !self.checklist.is_empty() {
            parts.push(format!("执行清单：{}", self.checklist.join("；")));
        }
        if !self.note.trim().is_empty() {
            parts.push(format!("备注：{}", self.note.trim()));
        }
        parts.join("；")
    }

    fn plan_summary(&self) -> String {
        let source = if !self.task.trim().is_empty() {
            self.task.trim()
        } else {
            self.raw_text.trim()
        };
        let cleaned = source
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .collect::<Vec<_>>()
            .join(" ");
        cleaned.chars().take(80).collect()
    }
}

fn build_plan_points(items: &[ScheduleItem]) -> Vec<PlanPoint> {
    items
        .iter()
        .take(MAX_SCHEDULE_PLAN_ITEMS)
        .enumerate()
        .map(|(index, item)| PlanPoint {
            id: format!("P{}", index + 1),
            item: item.clone(),
        })
        .collect()
}

/// Keeps only next steps backed by the independently selected schedule items.
/// Completion sections, brief groups and risks are never touched here.
fn normalize_next_steps(items: Vec<ReportItem>, plan_points: &[PlanPoint]) -> Vec<ReportItem> {
    if plan_points.is_empty() {
        return Vec::new();
    }
    let valid: BTreeSet<&str> = plan_points.iter().map(|point| point.id.as_str()).collect();
    let mut kept: Vec<ReportItem> = Vec::new();
    for mut item in items {
        item.plan_refs.retain(|id| valid.contains(id.as_str()));
        if item.plan_refs.is_empty() {
            let mut matched = Vec::new();
            for point in plan_points {
                if summary_matches(&item.summary, &point.item.plan_summary())
                    || summary_matches(&item.summary, &point.item.task)
                {
                    matched.push(point.id.clone());
                }
            }
            item.plan_refs = matched;
        }
        if item.plan_refs.is_empty() {
            continue;
        }
        item.evidence_ids.clear();
        item.source_refs.clear();
        let already = kept.iter().any(|existing| {
            existing.summary.trim() == item.summary.trim()
                || existing.plan_refs.iter().any(|id| item.plan_refs.contains(id))
        });
        if already {
            // Merge duplicate plan lines onto the existing kept item.
            if let Some(existing) = kept.iter_mut().find(|existing| {
                existing.summary.trim() == item.summary.trim()
                    || existing.plan_refs.iter().any(|id| item.plan_refs.contains(id))
            }) {
                for id in &item.plan_refs {
                    if !existing.plan_refs.contains(id) {
                        existing.plan_refs.push(id.clone());
                    }
                }
            }
            continue;
        }
        kept.push(item);
    }
    for point in plan_points {
        let covered = kept
            .iter()
            .any(|item| item.plan_refs.iter().any(|id| id == &point.id));
        if !covered {
            kept.push(ReportItem {
                summary: point.item.plan_summary(),
                evidence_ids: Vec::new(),
                source_refs: Vec::new(),
                plan_refs: vec![point.id.clone()],
            });
        }
    }
    kept
}

fn empty_scan(name: &str, since: &str, until: &str) -> ScanResult {
    ScanResult {
        path: String::new(),
        name: name.to_string(),
        branch: String::new(),
        head: String::new(),
        author: String::new(),
        email: String::new(),
        branches: Vec::new(),
        since: since.to_string(),
        until: until.to_string(),
        commits: Vec::new(),
        authors: Vec::new(),
        additions: 0,
        deletions: 0,
        active_days: Vec::new(),
        total: 0,
        truncated: false,
        scanned_branches: 0,
        repos: Vec::new(),
    }
}

fn strip_list_marker(line: &str) -> &str {
    for prefix in ["- ", "* ", "• "] {
        if let Some(rest) = line.strip_prefix(prefix) {
            return rest.trim_start();
        }
    }
    let mut digit_end = 0usize;
    for (index, ch) in line.char_indices() {
        if ch.is_ascii_digit() {
            digit_end = index + ch.len_utf8();
        } else {
            break;
        }
    }
    if digit_end > 0 {
        let rest = &line[digit_end..];
        if let Some(after) = rest.strip_prefix(". ").or_else(|| rest.strip_prefix(") ")) {
            return after.trim_start();
        }
        if let Some(after) = rest.strip_prefix('、') {
            return after.trim_start();
        }
    }
    line
}

fn trim_point_suffix(raw: &str) -> String {
    let mut text = raw.trim();
    loop {
        let Some(pos) = text.rfind('（') else {
            break;
        };
        if !text.ends_with('）') {
            break;
        }
        let inside = &text[pos + '（'.len_utf8()..text.len() - '）'.len_utf8()];
        let evidence_marker =
            inside.chars().any(|ch| ch == 'E') && inside.chars().any(|ch| ch.is_ascii_digit());
        if evidence_marker || matches!(inside.trim(), "补充" | "日报" | "日报整合") {
            text = text[..pos].trim_end();
            continue;
        }
        break;
    }
    text.to_string()
}

fn dedupe_key(text: &str) -> String {
    text.chars()
        .filter(|ch| ch.is_alphanumeric())
        .flat_map(|ch| ch.to_lowercase())
        .collect()
}

fn split_manual_points(extra: &str) -> Vec<String> {
    let mut seen = BTreeSet::new();
    let mut points = Vec::new();
    for raw in extra.lines() {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        let cleaned = strip_list_marker(line).trim();
        if cleaned.is_empty() {
            continue;
        }
        let text: String = cleaned.chars().take(240).collect();
        let key = dedupe_key(&text);
        if key.is_empty() || !seen.insert(key) {
            continue;
        }
        points.push(text);
        if points.len() >= MAX_REQUIRED_POINTS {
            break;
        }
    }
    points
}

fn markdown_list_points(markdown: &str) -> Vec<String> {
    let mut points = Vec::new();
    let mut seen = BTreeSet::new();
    let mut in_evidence = false;
    for raw in markdown.lines() {
        let line = raw.trim();
        if let Some(heading) = line.strip_prefix("## ") {
            in_evidence = heading.trim().contains("证据索引");
            continue;
        }
        if line.starts_with("# ") {
            in_evidence = false;
            continue;
        }
        if line.is_empty() || in_evidence {
            continue;
        }
        let marked = strip_list_marker(line);
        if marked.len() == line.len() {
            continue;
        }
        let candidate = marked.trim();
        if candidate.starts_with("日期：")
            || candidate.starts_with("项目：")
            || candidate.starts_with("统计周期：")
            || candidate.starts_with("范围：")
            || candidate.starts_with("提交：")
            || candidate.starts_with("变更：")
            || candidate.starts_with("生成：")
        {
            continue;
        }
        let text: String = trim_point_suffix(candidate).chars().take(240).collect();
        let key = dedupe_key(&text);
        if key.is_empty() || !seen.insert(key) {
            continue;
        }
        points.push(text);
        if points.len() >= 30 {
            break;
        }
    }
    points
}

fn daily_structured_digest(record: &ReportRecord) -> String {
    let report = &record.result.report;
    let mut lines = vec![format!("# {}", record.title)];
    if !record.report_date.is_empty() {
        lines.push(format!("- 日期：{}", record.report_date));
    }
    if !report.summary.trim().is_empty() {
        lines.push(format!("> {}", report.summary.trim()));
    }
    for section in &report.sections {
        lines.push(format!("## {}", section.heading));
        for item in &section.items {
            lines.push(format!("- {}", item.summary.trim()));
        }
    }
    if !report.risks.is_empty() {
        lines.push("## 风险与阻塞".into());
        for item in &report.risks {
            lines.push(format!("- {}", item.summary.trim()));
        }
    }
    for line in split_manual_points(&record.extra_context) {
        let line_key = dedupe_key(&line);
        if !lines
            .iter()
            .any(|existing| dedupe_key(existing).contains(&line_key))
        {
            lines.push(format!("- 补充：{line}"));
        }
    }
    lines.join("\n")
}

fn daily_digest(record: &ReportRecord) -> String {
    let text = if record.markdown.trim().is_empty() {
        daily_structured_digest(record)
    } else {
        record.markdown.trim().to_string()
    };
    text.chars().take(6_000).collect()
}

fn daily_required_texts(record: &ReportRecord) -> Vec<String> {
    if !record.markdown.trim().is_empty() {
        return markdown_list_points(&strip_daily_plan_markdown(&record.markdown));
    }
    let mut seen = BTreeSet::new();
    let mut points = Vec::new();
    let report = &record.result.report;
    let candidates = split_manual_points(&record.extra_context)
        .into_iter()
        .chain(
            report
                .brief_groups
                .iter()
                .flat_map(|s| s.items.iter().map(|i| i.summary.clone())),
        )
        .chain(
            report
                .sections
                .iter()
                .flat_map(|s| s.items.iter().map(|i| i.summary.clone())),
        )
        .chain(report.risks.iter().map(|i| i.summary.clone()));
    for raw in candidates {
        let text: String = raw.trim().chars().take(240).collect();
        let key = dedupe_key(&text);
        if key.is_empty() || !seen.insert(key) {
            continue;
        }
        points.push(text);
        if points.len() >= 30 {
            break;
        }
    }
    points
}

fn build_required_points(extra: &str, daily_records: &[ReportRecord]) -> Vec<RequiredPoint> {
    let mut points = Vec::new();
    let mut seen = BTreeSet::new();
    let mut manual_index = 0usize;
    for text in split_manual_points(extra) {
        let key = dedupe_key(&text);
        if key.is_empty() || !seen.insert(key) {
            continue;
        }
        manual_index += 1;
        points.push(RequiredPoint {
            id: format!("M{manual_index}"),
            text,
        });
        if points.len() >= MAX_REQUIRED_POINTS {
            return points;
        }
    }
    let mut daily_index = 0usize;
    'daily: for record in daily_records {
        for text in daily_required_texts(record) {
            let key = dedupe_key(&text);
            if key.is_empty() || !seen.insert(key) {
                continue;
            }
            if points.len() >= MAX_REQUIRED_POINTS {
                break 'daily;
            }
            daily_index += 1;
            points.push(RequiredPoint {
                id: format!("D{daily_index}"),
                text,
            });
        }
    }
    points
}

fn build_daily_context(records: &[ReportRecord]) -> String {
    let mut context = String::new();
    let mut used = 0usize;
    for record in records {
        let date = if record.report_date.is_empty() {
            record.since.chars().take(10).collect::<String>()
        } else {
            record.report_date.clone()
        };
        let block = format!(
            "=== 日报 {} · {} ===\n{}\n",
            date,
            record.title,
            daily_digest(record)
        );
        let count = block.chars().count();
        if used >= MAX_DAILY_DIGEST_CHARS {
            break;
        }
        if used + count <= MAX_DAILY_DIGEST_CHARS {
            context.push_str(&block);
            used += count;
        } else {
            let remaining = MAX_DAILY_DIGEST_CHARS - used;
            context.extend(block.chars().take(remaining));
            break;
        }
    }
    context
}

fn build_report_prompt(
    scan: &ScanResult,
    selected: &[&CommitEvidence],
    evidence: &[EvidenceRef],
    required_points: &[RequiredPoint],
    daily_context: &str,
    tone: &str,
    author_filter: &str,
    kind: &str,
    report_date: &str,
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
            repo = if commit.repo.is_empty() {
                &scan.name
            } else {
                &commit.repo
            },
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
    let evidence_text = if lines.is_empty() {
        "（无提交记录）".to_string()
    } else {
        format!("{}{}", lines.join(""), omitted_note)
    };
    let required_text = if required_points.is_empty() {
        "（无）".to_string()
    } else {
        required_points
            .iter()
            .map(|point| format!("[{}] {}", point.id, point.text))
            .collect::<Vec<_>>()
            .join("\n")
    };
    let daily_text = if daily_context.trim().is_empty() {
        "（无）"
    } else {
        daily_context.trim()
    };
    let is_daily = kind == "daily";
    let schema = if is_daily {
        r#"{"title":"2026-12-23 工作日报","summary":"一句话概括今天","briefGroups":[{"heading":"今日完成","items":[{"summary":"事项","evidenceIds":["E1"],"sourceRefs":[]},{"summary":"会议或方案","evidenceIds":[],"sourceRefs":["M1"]}]}],"sections":[{"heading":"今日完成","items":[{"summary":"事项","evidenceIds":["E1"],"sourceRefs":[]}]},{"heading":"会议、需求与方案","items":[{"summary":"会议或方案","evidenceIds":[],"sourceRefs":["M1"]}]}],"risks":[{"summary":"遗留问题","evidenceIds":["E2"],"sourceRefs":[]}]}"#
    } else {
        r#"{"title":"标题","summary":"一句话概括本周对业务最重要的进展","briefGroups":[{"heading":"业务成果栏目","items":[{"summary":"用业务语言说明能力变化、解决的问题和受益方","evidenceIds":["E1"],"sourceRefs":[]},{"summary":"会议结论或业务结果","evidenceIds":[],"sourceRefs":["M1","D1"]}]}],"sections":[{"heading":"研发档案栏目","items":[{"summary":"保留技术细节、模块或集成过程","evidenceIds":["E1"],"sourceRefs":[]}]}],"risks":[{"summary":"风险","evidenceIds":["E2"],"sourceRefs":[]}]}"#
    };
    let instruction = if is_daily {
        "briefGroups 1-4 个，可按“今日完成 / 会议与方案 / 遗留处理”等栏目归类，每条一句话、最多 120 个汉字，不写风险、计划和引用编号；sections 2-4 个，优先“今日完成 / 会议、需求与方案”，遗留问题与风险写入 risks，不要生成计划类栏目或计划字段，也不要重复放进 sections；每条 summary 一句话，最多 80 个汉字；必须覆盖每个 M/D 引用，并在包含该内容的条目 sourceRefs 中填写；Git 驱动事项必须填有效 evidenceIds；不要输出 JSON 之外的内容。"
    } else {
        "title、summary、briefGroups 是给不负责前端技术的公司领导看的本周简报；sections 是给研发留档和追溯的完整档案。简报规则：briefGroups 1-3 个，按业务领域或成果归类，标题不要使用仓库目录名、分支名或纯技术模块名；每组至少 1 条，所有组总计最多 6 条，优先保留对业务能力、稳定性、安全、合规或协作决策有实质影响的结果；每条一句话、最多 120 个汉字。把服务同一成果的多条提交合并成一条，写清“哪项能力发生变化、解决了什么问题、谁受益”，不要写提交流水账；用领导能理解的业务语言，不写分支、提交 hash、组件、路由、CSS、样式属性等实现细节，不写风险、计划和引用编号。不要按代码量或提交数排序：安全、权限、支付、数据一致性、登录可用性等关键小修复可以优先于大量视觉调整。纯合并、把代码同步或发布到 develop、deploy_test 等集成或发布分支只是代码流转，不构成业务成果，一律不得进入简报，也不要在简报中引用其 evidenceIds，也不得概括成“完成多轮分支集成”“合并同步”；即使它们是本周唯一改动，也只能留在 sections（属于必须包含信息时除外）。文案/单位/颜色/圆角/光效等样式微调、少量字段或列增删、提示重复/滚动/顺序等小修复、纯重构/改名/路由/组件拆分和依赖调整默认不进入简报，也不要在简报中引用其 evidenceIds；只有非合并类且构成本周唯一成果或属于必须包含信息时才保留，并须用客观业务语言表述，不得夸大为上线、验收、显著提升或产生业务收益。sections 2-5 个，完整保留本周实质研发工作、模块、分支与集成过程，不要只复述提交标题，也不要重复放入风险；每条 summary 一句话、最多 80 个汉字。简报和 sections 中的 Git 驱动事项都必须填 1-6 个最相关且真实有效的 evidenceIds；必须覆盖每个 M/D 引用，并在包含该内容的条目 sourceRefs 中填写；若 M/D 与简报筛选冲突，优先保留该 M/D，但不得编造影响；不要输出任何计划字段，也不要输出 JSON 之外的内容。"
    };
    let meta = format!(
        "报告类型：{report_type}\n项目：{repo}\n项目数：{repo_count}\n统计周期：{since} 至 {until}\n主项目当前分支：{branch}\n扫描分支数：{branches_count}\n作者：{author}\n提交数：{commits}\n活跃天数：{days}\n代码变更：+{additions} / -{deletions}\n提交涉及引用：{refs}\n写作语气：{tone}\n日报日期：{report_date}",
        report_type = if is_daily { "日报" } else { "周报" },
        repo = scan.name,
        repo_count = if scan.repos.is_empty() {
            0
        } else {
            scan.repos.len()
        },
        since = scan.since,
        until = scan.until,
        branch = if scan.branch.is_empty() {
            "detached HEAD"
        } else {
            &scan.branch
        },
        branches_count = scan.scanned_branches,
        author = if author_filter.trim().is_empty() {
            "全部作者"
        } else {
            author_filter.trim()
        },
        commits = selected.len(),
        days = scan.active_days.len(),
        additions = additions,
        deletions = deletions,
        refs = if branches.is_empty() {
            "无".into()
        } else {
            branches.into_iter().collect::<Vec<_>>().join(", ")
        },
        tone = tone,
        report_date = if report_date.is_empty() {
            "无"
        } else {
            report_date
        },
    );
    let limit = MAX_PROMPT_CHARS + 40_000;
    format!(
        "{meta}\n\n【Git 证据】\n{evidence}\n\n【必须包含引用】\n{required}\n\n【纳入日报】\n{daily}\n\n请输出 JSON：\n{schema}\n要求：{instruction}",
        evidence = evidence_text,
        required = required_text,
        daily = daily_text,
    )
    .chars()
    .take(limit)
    .collect()
}

fn build_plan_prompt(plan_points: &[PlanPoint]) -> String {
    let schedule = plan_points
        .iter()
        .map(|point| format!("[{}] {}", point.id, point.item.prompt_line()))
        .collect::<Vec<_>>()
        .join("\n");
    format!(
        "【下周排期】\n{schedule}\n\n请只输出下周计划的 JSON：\n{{\"nextSteps\":[{{\"summary\":\"下周打算做的事\",\"planRefs\":[\"P1\"]}}]}}\n要求：只生成 nextSteps；写成下周打算做的事，不能写成已经完成；每条 summary 最多 80 个汉字；只能依据上面的排期条目，可合并同主题条目但不得遗漏任何 P 编号；每条必须用 planRefs 引用对应编号；不要在 summary 中出现 P 编号；不要输出标题、摘要、本周完成、风险或 JSON 之外的内容。"
    )
    .chars()
    .take(MAX_PROMPT_CHARS)
    .collect()
}

fn parse_report(
    raw: &str,
    valid_ids: &BTreeSet<String>,
    valid_refs: &BTreeSet<String>,
    default_title: &str,
) -> Result<WeeklyReport, String> {
    parse_report_with_plan(
        raw,
        valid_ids,
        valid_refs,
        &BTreeSet::new(),
        default_title,
    )
}

fn parse_next_steps(
    raw: &str,
    valid_plan_refs: &BTreeSet<String>,
) -> Result<Vec<ReportItem>, String> {
    let candidate = extract_json(raw).ok_or_else(|| "没有找到 JSON 对象".to_string())?;
    let value: Value =
        serde_json::from_str(&candidate).map_err(|error| format!("JSON 无法解析：{error}"))?;
    let empty = BTreeSet::new();
    let items = parse_items(
        value.get("nextSteps"),
        &empty,
        &empty,
        valid_plan_refs,
        false,
        MAX_SCHEDULE_PLAN_ITEMS,
    );
    if items.is_empty() {
        return Err("没有可用的下周计划条目".into());
    }
    Ok(items)
}

fn parse_report_with_plan(
    raw: &str,
    valid_ids: &BTreeSet<String>,
    valid_refs: &BTreeSet<String>,
    valid_plan_refs: &BTreeSet<String>,
    default_title: &str,
) -> Result<WeeklyReport, String> {
    let candidate = extract_json(raw).ok_or_else(|| "没有找到 JSON 对象".to_string())?;
    let value: Value =
        serde_json::from_str(&candidate).map_err(|error| format!("JSON 无法解析：{error}"))?;
    let title = text_field(value.get("title"), 120).unwrap_or_else(|| default_title.to_string());
    let summary = text_field(value.get("summary"), 400).unwrap_or_default();
    let sections = parse_sections(value.get("sections"), valid_ids, valid_refs, valid_plan_refs)?;
    if sections.is_empty() {
        return Err("没有带有效证据或来源引用的段落".into());
    }
    let mut brief_groups =
        parse_sections(value.get("briefGroups"), valid_ids, valid_refs, valid_plan_refs)?;
    let brief = if !brief_groups.is_empty() {
        brief_groups
            .iter()
            .flat_map(|group| group.items.iter())
            .take(40)
            .cloned()
            .collect::<Vec<_>>()
    } else {
        let mut items = parse_items(
            value.get("brief"),
            valid_ids,
            valid_refs,
            valid_plan_refs,
            true,
            40,
        );
        if items.is_empty() {
            items = sections
                .iter()
                .flat_map(|section| section.items.iter())
                .take(40)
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
    let risks = parse_items(
        value.get("risks"),
        valid_ids,
        valid_refs,
        valid_plan_refs,
        true,
        12,
    );
    let next_steps = parse_items(
        value.get("nextSteps"),
        valid_ids,
        valid_refs,
        valid_plan_refs,
        false,
        MAX_SCHEDULE_PLAN_ITEMS,
    );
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
    valid_refs: &BTreeSet<String>,
    valid_plan_refs: &BTreeSet<String>,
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
        let parsed = parse_items(
            candidate.get("items"),
            valid_ids,
            valid_refs,
            valid_plan_refs,
            true,
            12,
        );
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
    valid_refs: &BTreeSet<String>,
    valid_plan_refs: &BTreeSet<String>,
    require_material: bool,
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
        let source_refs = candidate
            .get("sourceRefs")
            .and_then(Value::as_array)
            .map(|ids| {
                ids.iter()
                    .filter_map(Value::as_str)
                    .filter(|id| valid_refs.contains(*id))
                    .take(8)
                    .map(ToOwned::to_owned)
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        let plan_refs = candidate
            .get("planRefs")
            .and_then(Value::as_array)
            .map(|ids| {
                ids.iter()
                    .filter_map(Value::as_str)
                    .filter(|id| valid_plan_refs.contains(*id))
                    .take(MAX_SCHEDULE_PLAN_ITEMS)
                    .map(ToOwned::to_owned)
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        if require_material && evidence_ids.is_empty() && source_refs.is_empty() {
            continue;
        }
        result.push(ReportItem {
            summary,
            evidence_ids,
            source_refs,
            plan_refs,
        });
    }
    result
}

fn is_integration_commit(commit: &CommitEvidence) -> bool {
    commit.merge || is_integration_subject(&commit.subject)
}

fn is_integration_subject(subject: &str) -> bool {
    let normalized = subject.trim().to_ascii_lowercase();
    [
        "merge branch ",
        "merge remote-tracking branch ",
        "merge pull request ",
        "merge tag ",
        "merge commit ",
        "merged in ",
        "merged pr ",
    ]
    .iter()
    .any(|prefix| normalized.starts_with(prefix))
}

fn integration_evidence_ids(
    selected: &[&CommitEvidence],
    evidence: &[EvidenceRef],
) -> BTreeSet<String> {
    selected
        .iter()
        .zip(evidence.iter())
        .filter(|(commit, _)| is_integration_commit(commit))
        .map(|(_, evidence)| evidence.id.clone())
        .collect()
}

fn is_integration_only_brief_item(item: &ReportItem, integration_ids: &BTreeSet<String>) -> bool {
    item.source_refs.is_empty()
        && !item.evidence_ids.is_empty()
        && item
            .evidence_ids
            .iter()
            .all(|id| integration_ids.contains(id))
}

fn limit_weekly_brief(report: &mut WeeklyReport, integration_ids: &BTreeSet<String>) {
    let mut remaining = MAX_WEEKLY_BRIEF_ITEMS;
    let mut groups = Vec::new();
    for mut group in report.brief_groups.drain(..) {
        if remaining == 0 || groups.len() >= MAX_WEEKLY_BRIEF_GROUPS {
            break;
        }
        group
            .items
            .retain(|item| !is_integration_only_brief_item(item, integration_ids));
        if group.items.len() > remaining {
            group.items.truncate(remaining);
        }
        if group.items.is_empty() {
            continue;
        }
        remaining -= group.items.len();
        groups.push(group);
    }
    report.brief_groups = groups;
    report.brief = report
        .brief_groups
        .iter()
        .flat_map(|group| group.items.iter().cloned())
        .collect();
}

fn ensure_required_coverage(report: &mut WeeklyReport, required: &[RequiredPoint], kind: &str) {
    let mut covered_body = BTreeSet::new();
    let mut covered_brief = BTreeSet::new();
    for group in &report.brief_groups {
        for item in &group.items {
            covered_brief.extend(item.source_refs.iter().cloned());
        }
    }
    for section in &report.sections {
        for item in &section.items {
            covered_body.extend(item.source_refs.iter().cloned());
        }
    }
    for item in &report.risks {
        covered_body.extend(item.source_refs.iter().cloned());
    }
    for point in required {
        let item = ReportItem {
            summary: point.text.clone(),
            evidence_ids: Vec::new(),
            source_refs: vec![point.id.clone()],
            plan_refs: Vec::new(),
        };
        if !covered_body.contains(&point.id) {
            if !attach_in_body(report, point) {
                let section_heading = if point.id.starts_with('D') {
                    "日报整合"
                } else if kind == "daily" {
                    "会议、需求与方案"
                } else {
                    "会议、决策与补充"
                };
                push_to_section(&mut report.sections, section_heading, item.clone());
            }
            covered_body.insert(point.id.clone());
        }
        if !covered_brief.contains(&point.id) {
            if !attach_in_brief(report, point) {
                let brief_heading = if point.id.starts_with('D') {
                    "日报补充"
                } else {
                    "会议与方案"
                };
                push_to_section(&mut report.brief_groups, brief_heading, item);
            }
            covered_brief.insert(point.id.clone());
        }
    }
    report.brief = report
        .brief_groups
        .iter()
        .flat_map(|group| group.items.iter())
        .take(40)
        .cloned()
        .collect();
}

fn attach_in_brief(report: &mut WeeklyReport, point: &RequiredPoint) -> bool {
    for group in &mut report.brief_groups {
        for item in &mut group.items {
            if summary_matches(&item.summary, &point.text) {
                if !item.source_refs.contains(&point.id) {
                    item.source_refs.push(point.id.clone());
                }
                return true;
            }
        }
    }
    false
}

fn attach_in_body(report: &mut WeeklyReport, point: &RequiredPoint) -> bool {
    for section in &mut report.sections {
        for item in &mut section.items {
            if summary_matches(&item.summary, &point.text) {
                if !item.source_refs.contains(&point.id) {
                    item.source_refs.push(point.id.clone());
                }
                return true;
            }
        }
    }
    for item in &mut report.risks {
        if summary_matches(&item.summary, &point.text) {
            if !item.source_refs.contains(&point.id) {
                item.source_refs.push(point.id.clone());
            }
            return true;
        }
    }
    false
}

fn summary_matches(left: &str, right: &str) -> bool {
    let a = dedupe_key(left);
    let b = dedupe_key(right);
    if a.is_empty() || b.is_empty() {
        return false;
    }
    let a_len = a.chars().count();
    let b_len = b.chars().count();
    a == b || (b_len >= 8 && a.contains(&b)) || (a_len >= 8 && b.contains(&a))
}

fn push_to_section(sections: &mut Vec<ReportSection>, heading: &str, item: ReportItem) {
    if let Some(section) = sections
        .iter_mut()
        .find(|section| section.heading == heading)
    {
        section.items.push(item);
    } else {
        sections.push(ReportSection {
            heading: heading.to_string(),
            items: vec![item],
        });
    }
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

fn is_daily_plan_heading(heading: &str) -> bool {
    let text = heading.trim();
    text.contains("明日计划") || text.contains("次日计划")
}

fn strip_daily_plan_fields(report: &mut WeeklyReport) {
    report.next_steps.clear();
    report
        .sections
        .retain(|section| !is_daily_plan_heading(&section.heading));
    report
        .brief_groups
        .retain(|group| !is_daily_plan_heading(&group.heading));
    report.brief = report
        .brief_groups
        .iter()
        .flat_map(|group| group.items.iter())
        .take(40)
        .cloned()
        .collect();
}

fn strip_daily_plan_markdown(markdown: &str) -> String {
    let mut kept: Vec<&str> = Vec::new();
    let mut skipping = false;
    for line in markdown.lines() {
        let trimmed = line.trim();
        if let Some(heading) = trimmed.strip_prefix("## ") {
            skipping = is_daily_plan_heading(heading);
            if skipping {
                continue;
            }
        } else if trimmed.starts_with("# ") {
            skipping = false;
        }
        if !skipping {
            kept.push(line);
        }
    }
    let mut text = kept.join("\n");
    while text.contains("\n\n\n") {
        text = text.replace("\n\n\n", "\n\n");
    }
    text.trim_end().to_string()
}

fn sanitize_daily_record(record: &mut ReportRecord) {
    if normalize_report_kind(&record.kind) != "daily" {
        return;
    }
    strip_daily_plan_fields(&mut record.result.report);
    if !record.markdown.trim().is_empty() {
        let cleaned = strip_daily_plan_markdown(&record.markdown);
        if cleaned != record.markdown {
            record.markdown = cleaned;
        }
    }
}

fn fallback_report(
    scan: &ScanResult,
    selected: &[&CommitEvidence],
    evidence: &[EvidenceRef],
    required_points: &[RequiredPoint],
    kind: &str,
    report_date: &str,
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
            source_refs: Vec::new(),
            plan_refs: Vec::new(),
        })
        .collect::<Vec<_>>();
    let is_daily = kind == "daily";
    let items_heading = if is_daily {
        "今日完成"
    } else {
        "本周完成"
    };
    let mut sections = Vec::new();
    let mut brief_groups = Vec::new();
    let brief_limit = if is_daily { 12 } else { MAX_WEEKLY_BRIEF_ITEMS };
    let brief = if is_daily {
        items.iter().take(brief_limit).cloned().collect::<Vec<_>>()
    } else {
        selected
            .iter()
            .filter(|commit| !is_integration_commit(commit))
            .take(brief_limit)
            .map(|commit| ReportItem {
                summary: clean_subject(&commit.subject),
                evidence_ids: ids
                    .get(commit.hash.as_str())
                    .map(|id| vec![(*id).to_string()])
                    .unwrap_or_default(),
                source_refs: Vec::new(),
                plan_refs: Vec::new(),
            })
            .collect()
    };
    if !items.is_empty() {
        sections.push(ReportSection {
            heading: items_heading.into(),
            items: items.clone(),
        });
        brief_groups.push(ReportSection {
            heading: items_heading.into(),
            items: brief.clone(),
        });
    }
    let additions: u32 = selected.iter().map(|commit| commit.additions).sum();
    let deletions: u32 = selected.iter().map(|commit| commit.deletions).sum();
    let title = if is_daily {
        format!("{report_date} 工作日报")
    } else {
        format!("{} 工作周报", scan.name)
    };
    let summary = if is_daily {
        format!(
            "{report_date}：纳入 {} 条提交、{} 条必须包含信息，代码变更 +{} / -{}。",
            selected.len(),
            required_points.len(),
            additions,
            deletions
        )
    } else {
        format!(
            "统计周期 {} 至 {}，覆盖 {} 个分支引用，{} 条提交、{} 条必须包含信息，净变更 +{} / -{}。",
            short_date(&scan.since),
            short_date(&scan.until),
            scan.scanned_branches,
            selected.len(),
            required_points.len(),
            additions,
            deletions
        )
    };
    let mut report = WeeklyReport {
        title,
        summary,
        sections,
        brief,
        brief_groups,
        risks: Vec::new(),
        next_steps: Vec::new(),
    };
    ensure_required_coverage(&mut report, required_points, kind);
    report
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
        let db = base.join("yebian.sqlite");
        let service = WeekPaneService::open(base.join("state"), &db).unwrap();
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

        let (_, tags) = archive_content_for("# 日报\n\n正文", "markdown", "daily").unwrap();
        assert_eq!(tags, vec!["日报"]);
        let (_, tags) = archive_content_for("<html></html>", "html", "daily").unwrap();
        assert_eq!(tags, vec!["格式/HTML", "日报"]);
    }

    #[test]
    fn validates_brief_against_evidence_and_falls_back_to_sections() {
        let ids = BTreeSet::from(["E1".to_string()]);
        let refs = BTreeSet::new();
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
        let report = parse_report(raw, &ids, &refs, "默认标题").expect("parse report");
        assert_eq!(report.brief.len(), 1);
        assert_eq!(report.brief[0].summary, "kept");

        let without_brief = r#"{
            "title": "demo",
            "summary": "done",
            "sections": [
                {"heading": "本周重点", "items": [{"summary": "section item", "evidenceIds": ["E1"]}]}
            ]
        }"#;
        let report = parse_report(without_brief, &ids, &refs, "默认标题")
            .expect("parse report without brief");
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
        let report = parse_report(grouped, &ids, &refs, "默认标题").expect("parse grouped brief");
        assert_eq!(report.brief_groups.len(), 2);
        assert_eq!(report.brief_groups[0].heading, "算力后台");
        assert_eq!(report.brief_groups[1].heading, "算力前台");
        assert_eq!(report.brief.len(), 2);
    }

    #[test]
    fn weekly_prompt_selects_leadership_brief_and_keeps_technical_archive() {
        let scan = empty_scan(
            "demo",
            "2026-12-21T00:00:00+08:00",
            "2026-12-27T23:59:59+08:00",
        );
        let weekly_prompt = build_report_prompt(&scan, &[], &[], &[], "", "标准", "", "weekly", "");
        assert!(weekly_prompt.contains("给不负责前端技术的公司领导看的本周简报"));
        assert!(weekly_prompt.contains("所有组总计最多 6 条"));
        assert!(weekly_prompt.contains("不要写提交流水账"));
        assert!(weekly_prompt.contains("一律不得进入简报"));
        assert!(weekly_prompt.contains("完成多轮分支集成"));
        assert!(weekly_prompt.contains("合并同步"));
        assert!(weekly_prompt.contains("颜色/圆角/光效"));
        assert!(weekly_prompt.contains("不要按代码量或提交数排序"));
        assert!(weekly_prompt.contains("默认不进入简报"));
        assert!(weekly_prompt.contains("不得夸大为上线、验收"));
        assert!(weekly_prompt.contains("sections 2-5 个"));
        assert!(weekly_prompt.contains("1-6 个最相关且真实有效的 evidenceIds"));
        assert!(!weekly_prompt.contains("briefGroups 1-4 个"));

        let daily_prompt =
            build_report_prompt(&scan, &[], &[], &[], "", "标准", "", "daily", "2026-12-23");
        assert!(daily_prompt.contains("briefGroups 1-4 个"));
        assert!(!daily_prompt.contains("给不负责前端技术的公司领导"));
        assert!(!daily_prompt.contains("所有组总计最多 6 条"));
    }

    #[test]
    fn weekly_brief_limit_preserves_archive_and_required_coverage() {
        let ids = BTreeSet::from(["E1".to_string()]);
        let refs = BTreeSet::from(["M1".to_string()]);
        let raw = r#"{
            "title": "demo",
            "summary": "done",
            "briefGroups": [
                {"heading": "经营能力", "items": [
                    {"summary": "经营能力一", "evidenceIds": ["E1"]},
                    {"summary": "经营能力二", "evidenceIds": ["E1"]}
                ]},
                {"heading": "用户体验", "items": [
                    {"summary": "体验改进一", "evidenceIds": ["E1"]},
                    {"summary": "体验改进二", "evidenceIds": ["E1"]}
                ]},
                {"heading": "平台稳定性", "items": [
                    {"summary": "稳定性一", "evidenceIds": ["E1"]},
                    {"summary": "稳定性二", "evidenceIds": ["E1"]}
                ]},
                {"heading": "低价值细节", "items": [
                    {"summary": "独立合并记录", "evidenceIds": ["E1"]},
                    {"summary": "隐藏但必须的验收结论", "sourceRefs": ["M1"]}
                ]}
            ],
            "sections": [
                {"heading": "研发档案", "items": [
                    {"summary": "保留分支集成过程", "evidenceIds": ["E1"]},
                    {"summary": "隐藏但必须的验收结论", "sourceRefs": ["M1"]}
                ]}
            ],
            "risks": [{"summary": "保留风险", "evidenceIds": ["E1"]}]
        }"#;
        let mut report = parse_report(raw, &ids, &refs, "默认标题").expect("parse report");
        assert_eq!(report.brief_groups.len(), 4);
        assert_eq!(report.brief.len(), 8);
        let sections_before = serde_json::to_string(&report.sections).unwrap();
        let risks_before = serde_json::to_string(&report.risks).unwrap();

        limit_weekly_brief(&mut report, &BTreeSet::new());
        assert_eq!(report.brief_groups.len(), 3);
        assert_eq!(report.brief.len(), 6);
        assert_eq!(
            report
                .brief_groups
                .iter()
                .map(|group| group.heading.as_str())
                .collect::<Vec<_>>(),
            vec!["经营能力", "用户体验", "平台稳定性"]
        );
        assert!(
            report
                .brief
                .iter()
                .all(|item| !item.source_refs.iter().any(|id| id == "M1"))
        );
        assert_eq!(
            serde_json::to_string(&report.sections).unwrap(),
            sections_before
        );
        assert_eq!(serde_json::to_string(&report.risks).unwrap(), risks_before);

        let required = vec![RequiredPoint {
            id: "M1".into(),
            text: "隐藏但必须的验收结论".into(),
        }];
        ensure_required_coverage(&mut report, &required, "weekly");
        assert!(
            report
                .brief
                .iter()
                .any(|item| item.source_refs.iter().any(|id| id == "M1"))
        );
        assert_eq!(report.brief.len(), 7);
        assert_eq!(
            serde_json::to_string(&report.sections).unwrap(),
            sections_before
        );
        assert_eq!(serde_json::to_string(&report.risks).unwrap(), risks_before);
    }

    #[test]
    fn weekly_brief_drops_integration_only_items_and_keeps_real_evidence() {
        let ids = BTreeSet::from([
            "E1".to_string(),
            "E2".to_string(),
            "E3".to_string(),
            "E4".to_string(),
        ]);
        let refs = BTreeSet::from(["M1".to_string()]);
        let raw = r#"{
            "title": "demo",
            "summary": "done",
            "briefGroups": [
                {"heading": "集成流水账", "items": [
                    {"summary": "财务与路由改动完成多轮deploy_test分支集成。", "evidenceIds": ["E2", "E3"]},
                    {"summary": "完成datagroup/develop到datagroup/feature/clh的合并同步。", "evidenceIds": ["E4"]}
                ]},
                {"heading": "业务成果", "items": [
                    {"summary": "支付链路上线前修复金额校验", "evidenceIds": ["E1", "E2"]},
                    {"summary": "必须披露的合并窗口", "evidenceIds": ["E2"], "sourceRefs": ["M1"]},
                    {"summary": "经营数据可按权限导出", "evidenceIds": ["E1"]}
                ]},
                {"heading": "平台稳定性", "items": [
                    {"summary": "登录异常可自动恢复", "evidenceIds": ["E1"]},
                    {"summary": "任务失败重试不再重复入账", "evidenceIds": ["E1"]}
                ]},
                {"heading": "体验改进", "items": [
                    {"summary": "常用操作入口更易找到", "evidenceIds": ["E1"]}
                ]}
            ],
            "sections": [
                {"heading": "研发档案", "items": [
                    {"summary": "保留分支集成过程", "evidenceIds": ["E2", "E3"]},
                    {"summary": "保留实际功能改动", "evidenceIds": ["E1"]}
                ]}
            ],
            "risks": [{"summary": "保留合并引入的风险", "evidenceIds": ["E4"]}]
        }"#;
        let mut report = parse_report(raw, &ids, &refs, "默认标题").expect("parse report");
        let sections_before = serde_json::to_string(&report.sections).unwrap();
        let risks_before = serde_json::to_string(&report.risks).unwrap();
        let integration_ids = BTreeSet::from(["E2".to_string(), "E3".to_string(), "E4".to_string()]);

        limit_weekly_brief(&mut report, &integration_ids);

        assert_eq!(
            report
                .brief_groups
                .iter()
                .map(|group| group.heading.as_str())
                .collect::<Vec<_>>(),
            vec!["业务成果", "平台稳定性", "体验改进"]
        );
        assert_eq!(report.brief.len(), 6);
        assert!(report
            .brief
            .iter()
            .all(|item| !item.summary.contains("deploy_test") && !item.summary.contains("合并同步")));
        assert!(report
            .brief
            .iter()
            .any(|item| item.summary == "支付链路上线前修复金额校验"));
        assert!(report
            .brief
            .iter()
            .any(|item| item.source_refs == vec!["M1".to_string()]));
        assert_eq!(
            serde_json::to_string(&report.sections).unwrap(),
            sections_before
        );
        assert_eq!(serde_json::to_string(&report.risks).unwrap(), risks_before);
    }

    #[test]
    fn integration_evidence_recognizes_merge_flag_and_branch_merge_subjects() {
        let feature = sample_commit("a1", "feat: optimize report generation", false);
        let merge_flag = sample_commit("b2", "chore: integration snapshot", true);
        let branch_merge = sample_commit(
            "c3",
            "Merge branch 'datagroup/develop' into 'datagroup/deploy_test'",
            false,
        );
        let remote_merge = sample_commit(
            "d4",
            "Merge remote-tracking branch 'origin/datagroup/develop' into datagroup/feature/clh",
            false,
        );
        let pull_merge = sample_commit("e5", "Merge pull request #42 from team/feature", false);
        let selected = vec![
            &feature,
            &merge_flag,
            &branch_merge,
            &remote_merge,
            &pull_merge,
        ];
        let evidence = selected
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
            .collect::<Vec<_>>();

        assert_eq!(
            integration_evidence_ids(&selected, &evidence),
            BTreeSet::from([
                "E2".to_string(),
                "E3".to_string(),
                "E4".to_string(),
                "E5".to_string()
            ])
        );
        assert!(!is_integration_commit(&feature));
        assert!(!is_integration_subject("feat: merge duplicate billing records"));
    }

    #[test]
    fn weekly_fallback_uses_non_integration_commits_for_the_leadership_brief() {
        let scan = empty_scan(
            "demo",
            "2026-12-21T00:00:00+08:00",
            "2026-12-27T23:59:59+08:00",
        );
        let merge = sample_commit(
            "m1",
            "Merge branch 'datagroup/develop' into 'datagroup/deploy_test'",
            false,
        );
        let feature = sample_commit("f1", "feat: 修复支付金额校验", false);
        let selected = vec![&merge, &feature];
        let evidence = vec![
            EvidenceRef {
                id: "E1".into(),
                key: merge.key.clone(),
                repo: merge.repo.clone(),
                hash: merge.hash.clone(),
                short_hash: merge.short_hash.clone(),
                subject: merge.subject.clone(),
                source: merge.source.clone(),
                iso: merge.iso.clone(),
            },
            EvidenceRef {
                id: "E2".into(),
                key: feature.key.clone(),
                repo: feature.repo.clone(),
                hash: feature.hash.clone(),
                short_hash: feature.short_hash.clone(),
                subject: feature.subject.clone(),
                source: feature.source.clone(),
                iso: feature.iso.clone(),
            },
        ];

        let report = fallback_report(
            &scan,
            &selected,
            &evidence,
            &[],
            "weekly",
            "",
            "standard",
        );

        assert_eq!(report.sections[0].items.len(), 2);
        assert_eq!(report.brief.len(), 1);
        assert_eq!(report.brief[0].summary, "修复支付金额校验");
        assert_eq!(report.brief[0].evidence_ids, vec!["E2".to_string()]);
    }

    fn sample_commit(hash: &str, subject: &str, merge: bool) -> CommitEvidence {
        CommitEvidence {
            key: format!("repo::{hash}"),
            repo: "repo".into(),
            repo_path: "D:/repo".into(),
            hash: hash.into(),
            short_hash: hash.into(),
            author: "Ada".into(),
            email: "ada@example.com".into(),
            time: 0,
            iso: "2026-12-23T10:00:00+08:00".into(),
            source: "main".into(),
            subject: subject.into(),
            body: String::new(),
            files: Vec::new(),
            additions: 0,
            deletions: 0,
            merge,
            binary: false,
        }
    }

    #[test]
    fn unions_manual_and_daily_points_with_git_evidence() {
        let ids = BTreeSet::from(["E1".to_string()]);
        let refs = BTreeSet::from(["M1".to_string(), "M2".to_string(), "D1".to_string()]);
        let raw = r#"{
            "title": "demo 日报",
            "summary": "done",
            "briefGroups": [
                {"heading": "今日完成", "items": [
                    {"summary": "代码事项", "evidenceIds": ["E1"]},
                    {"summary": "会议确认了权限需求", "sourceRefs": ["M1"]},
                    {"summary": "无来源条目", "evidenceIds": [], "sourceRefs": ["M9"]}
                ]}
            ],
            "sections": [
                {"heading": "会议、需求与方案", "items": [
                    {"summary": "会议确认了权限需求", "sourceRefs": ["M1"]}
                ]}
            ]
        }"#;
        let mut report = parse_report(raw, &ids, &refs, "默认标题").expect("parse union report");
        assert_eq!(report.sections[0].items.len(), 1);
        assert_eq!(report.brief_groups[0].items.len(), 2);

        let required = vec![
            RequiredPoint {
                id: "M1".into(),
                text: "会议确认了权限需求".into(),
            },
            RequiredPoint {
                id: "M2".into(),
                text: "索引冲突按时间分片解决".into(),
            },
            RequiredPoint {
                id: "D1".into(),
                text: "日报确认验收完成".into(),
            },
        ];
        ensure_required_coverage(&mut report, &required, "daily");
        let all_text = format!("{:?}", report);
        assert!(all_text.contains("索引冲突按时间分片解决"));
        assert!(all_text.contains("日报确认验收完成"));
        assert_eq!(
            report
                .sections
                .iter()
                .flat_map(|section| section.items.iter())
                .filter(|item| item.source_refs.iter().any(|id| id == "M1"))
                .count(),
            1
        );
        for required_id in ["M2", "D1"] {
            assert!(
                report
                    .sections
                    .iter()
                    .flat_map(|section| section.items.iter())
                    .any(|item| item.source_refs.iter().any(|id| id == required_id))
            );
            assert!(
                report
                    .brief_groups
                    .iter()
                    .flat_map(|group| group.items.iter())
                    .any(|item| item.source_refs.iter().any(|id| id == required_id))
            );
        }
    }

    #[test]
    fn daily_fallback_works_with_only_required_points() {
        let scan = empty_scan(
            "手动记录",
            "2026-12-23T00:00:00+08:00",
            "2026-12-23T23:59:59+08:00",
        );
        let required = vec![RequiredPoint {
            id: "M1".into(),
            text: "开会确认了分期上线需求".into(),
        }];
        let report = fallback_report(
            &scan,
            &[],
            &[],
            &required,
            "daily",
            "2026-12-23",
            "standard",
        );
        assert_eq!(report.title, "2026-12-23 工作日报");
        assert!(
            report
                .sections
                .iter()
                .flat_map(|section| section.items.iter())
                .any(|item| item.summary == "开会确认了分期上线需求")
        );
        assert!(
            report
                .brief_groups
                .iter()
                .flat_map(|group| group.items.iter())
                .any(|item| item.source_refs == vec!["M1".to_string()])
        );
        assert!(report.next_steps.is_empty());
        assert!(!report
            .sections
            .iter()
            .any(|section| section.heading.contains("明日计划")));
    }

    #[test]
    fn daily_prompt_and_parse_drop_plan_sections() {
        let scan = empty_scan(
            "demo",
            "2026-12-23T00:00:00+08:00",
            "2026-12-23T23:59:59+08:00",
        );
        let daily_prompt = build_report_prompt(
            &scan,
            &[],
            &[],
            &[],
            "",
            "标准",
            "",
            "daily",
            "2026-12-23",
        );
        assert!(!daily_prompt.contains("明日计划"));
        assert!(!daily_prompt.contains("nextSteps"));
        let weekly_prompt = build_report_prompt(
            &scan,
            &[],
            &[],
            &[],
            "",
            "标准",
            "",
            "weekly",
            "",
        );
        assert!(!weekly_prompt.contains("下周计划"));
        assert!(!weekly_prompt.contains("nextSteps"));

        let ids = BTreeSet::from(["E1".to_string()]);
        let refs = BTreeSet::new();
        let raw = r#"{
            "title": "2026-12-23 工作日报",
            "summary": "done",
            "briefGroups": [
                {"heading": "今日完成", "items": [{"summary": "代码事项", "evidenceIds": ["E1"]}]},
                {"heading": "明日计划", "items": [{"summary": "明天继续", "evidenceIds": []}]}
            ],
            "sections": [
                {"heading": "今日完成", "items": [{"summary": "代码事项", "evidenceIds": ["E1"]}]},
                {"heading": "明日计划", "items": [{"summary": "明天继续", "evidenceIds": []}]}
            ],
            "risks": [],
            "nextSteps": [{"summary": "明天继续", "evidenceIds": []}]
        }"#;
        let mut report = parse_report(raw, &ids, &refs, "默认标题").expect("parse daily report");
        assert_eq!(report.next_steps.len(), 1);
        strip_daily_plan_fields(&mut report);
        assert!(report.next_steps.is_empty());
        assert_eq!(report.sections.len(), 1);
        assert_eq!(report.brief_groups.len(), 1);
        assert_eq!(report.brief.len(), 1);
        assert!(!report.sections.iter().any(|section| section.heading.contains("明日计划")));
        assert!(!report.brief_groups.iter().any(|group| group.heading.contains("明日计划")));

        let legacy = "# 2026-12-23 工作日报\n\n## 今日完成\n- 代码事项（E1）\n\n## 明日计划\n- 明天继续\n\n## 证据索引\n- [E1] main@abc — feat: x\n";
        let cleaned = strip_daily_plan_markdown(legacy);
        assert!(!cleaned.contains("明日计划"));
        assert!(!cleaned.contains("明天继续"));
        assert!(cleaned.contains("## 今日完成"));
        assert!(cleaned.contains("## 证据索引"));
    }

    #[test]
    fn sanitize_daily_record_clears_legacy_plan_data() {
        let scan = empty_scan(
            "demo",
            "2026-12-23T00:00:00+08:00",
            "2026-12-23T23:59:59+08:00",
        );
        let mut record = ReportRecord {
            id: "wr-daily".into(),
            created_at: 1,
            updated_at: 1,
            title: "2026-12-23 工作日报".into(),
            repo_path: scan.path.clone(),
            repo_name: scan.name.clone(),
            since: scan.since.clone(),
            until: scan.until.clone(),
            author: String::new(),
            exclude_merges: false,
            exclude_bots: true,
            tone: "standard".into(),
            extra_context: String::new(),
            excluded: Vec::new(),
            scan,
            result: GenerateResult {
                report: WeeklyReport {
                    title: "2026-12-23 工作日报".into(),
                    summary: String::new(),
                    brief: Vec::new(),
                    brief_groups: Vec::new(),
                    sections: vec![ReportSection {
                        heading: "今日完成".into(),
                        items: vec![ReportItem {
                            summary: "完成权限校验".into(),
                            evidence_ids: vec!["E1".into()],
                            source_refs: Vec::new(),
                            plan_refs: Vec::new(),
                        }],
                    }],
                    risks: Vec::new(),
                    next_steps: vec![ReportItem {
                        summary: "明天继续".into(),
                        evidence_ids: Vec::new(),
                        source_refs: Vec::new(),
                        plan_refs: Vec::new(),
                    }],
                },
                evidence: Vec::new(),
                engine: "local".into(),
                warning: String::new(),
                provider: "test".into(),
                model: "test".into(),
                usage: GenerateUsage::default(),
                history_id: "wr-daily".into(),
                saved_at: 1,
            },
            markdown: "# 2026-12-23 工作日报\n\n## 今日完成\n- 完成权限校验（E1）\n\n## 明日计划\n- 明天继续\n".into(),
            brief_body: String::new(),
            kind: "daily".into(),
            report_date: "2026-12-23".into(),
            daily_ids: Vec::new(),
            folder: "待整理".into(),
            tags: Vec::new(),
            pinned: false,
            plan_items: Vec::new(),
        };
        sanitize_daily_record(&mut record);
        assert!(record.result.report.next_steps.is_empty());
        assert!(!record.markdown.contains("明日计划"));
        assert!(!record.markdown.contains("明天继续"));
        assert!(record.markdown.contains("今日完成"));
    }

    #[test]
    fn extracts_daily_required_points_from_markdown_and_user_lines() {
        let scan = empty_scan(
            "demo",
            "2026-12-23T00:00:00+08:00",
            "2026-12-23T23:59:59+08:00",
        );
        let record = ReportRecord {
            id: "wr-daily".into(),
            created_at: 1,
            updated_at: 1,
            title: "2026-12-23 工作日报".into(),
            repo_path: scan.path.clone(),
            repo_name: scan.name.clone(),
            since: scan.since.clone(),
            until: scan.until.clone(),
            author: String::new(),
            exclude_merges: false,
            exclude_bots: true,
            tone: "standard".into(),
            extra_context: "开会确认了权限分级需求\n遗留索引冲突改用时间分片".into(),
            excluded: Vec::new(),
            scan,
            result: GenerateResult {
                report: WeeklyReport {
                    title: "2026-12-23 工作日报".into(),
                    summary: String::new(),
                    brief: Vec::new(),
                    brief_groups: Vec::new(),
                    sections: Vec::new(),
                    risks: Vec::new(),
                    next_steps: Vec::new(),
                },
                evidence: Vec::new(),
                engine: "local".into(),
                warning: String::new(),
                provider: "test".into(),
                model: "test".into(),
                usage: GenerateUsage::default(),
                history_id: "wr-daily".into(),
                saved_at: 1,
            },
            markdown: "# 2026-12-23 工作日报\n\n- 日期：2026-12-23\n- 项目：demo\n\n## 今日完成\n- 完成权限校验（E1）\n- 会议确认了权限分级需求（补充）\n\n## 明日计划\n- 明天不应进入必含项\n\n## 证据索引\n- 不应进入必含项\n".into(),
            brief_body: String::new(),
            kind: "daily".into(),
            report_date: "2026-12-23".into(),
            daily_ids: Vec::new(),
            folder: "待整理".into(),
            tags: Vec::new(),
            pinned: false,
            plan_items: Vec::new(),
        };
        let from_markdown = daily_required_texts(&record);
        assert_eq!(
            from_markdown,
            vec![
                "完成权限校验".to_string(),
                "会议确认了权限分级需求".to_string()
            ]
        );
        let required = build_required_points(&record.extra_context, &[]);
        assert_eq!(required.len(), 2);
        assert_eq!(required[0].id, "M1");
        assert_eq!(required[1].text, "遗留索引冲突改用时间分片");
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
    fn persists_selected_projects_across_reopen() {
        let base = std::env::temp_dir().join(format!(
            "yebian-weekpane-selection-{}",
            uuid::Uuid::new_v4()
        ));
        let state = base.join("state");
        let db = base.join("yebian.sqlite");
        let service = WeekPaneService::open(state.clone(), &db).unwrap();

        // Fresh state: nothing to restore yet.
        assert!(service.selected().is_empty());
        // A legacy recent.json has no selection field; it keeps restoring the
        // single most recently used project.
        service
            .touch_recent(r"D:\Develop\alpha", "alpha")
            .expect("remember recent");
        assert_eq!(service.selected(), vec![r"D:\Develop\alpha".to_string()]);

        let saved = service
            .save_selection(vec![
                r"D:\Develop\alpha".into(),
                "D:/Develop/beta".into(),
                r"d:\develop\ALPHA".into(),
                "   ".into(),
            ])
            .expect("save selection");
        assert_eq!(
            saved,
            vec![
                r"D:\Develop\alpha".to_string(),
                "D:/Develop/beta".to_string()
            ]
        );
        drop(service);

        let reopened = WeekPaneService::open(state.clone(), &db).unwrap();
        assert_eq!(reopened.selected(), saved);
        assert_eq!(
            reopened.recent()[0].path,
            r"D:\Develop\alpha",
            "saving a selection must not disturb the recent-project list"
        );
        let too_many: Vec<String> = (0..=MAX_REPOS).map(|i| format!(r"D:\repo-{i}")).collect();
        assert!(reopened.save_selection(too_many).is_err());
        assert!(reopened.selected().len() <= MAX_REPOS);

        // Clearing all projects is remembered instead of falling back to recent[0].
        assert!(reopened.save_selection(Vec::new()).unwrap().is_empty());
        drop(reopened);

        let reopened = WeekPaneService::open(state, &db).unwrap();
        assert!(reopened.selected().is_empty());
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn persists_author_filter_across_reopen() {
        let base = std::env::temp_dir().join(format!(
            "yebian-weekpane-author-{}",
            uuid::Uuid::new_v4()
        ));
        let state = base.join("state");
        let db = base.join("yebian.sqlite");
        let service = WeekPaneService::open(state.clone(), &db).unwrap();

        assert_eq!(service.author_filter(), None);
        assert_eq!(
            service
                .save_author_filter(" 阿达 、 小林 | 阿达 ")
                .expect("save author filter"),
            "阿达、小林"
        );
        assert!(service.save_author_filter(" 、 | ").is_err());
        assert!(service
            .save_author_filter(&"x".repeat(MAX_AUTHOR_FILTER_CHARS + 1))
            .is_err());
        assert_eq!(service.author_filter().as_deref(), Some("阿达、小林"));

        service
            .touch_recent(r"D:\Develop\alpha", "alpha")
            .expect("remember recent");
        assert_eq!(
            service.author_filter().as_deref(),
            Some("阿达、小林"),
            "saving a recent project must keep the saved author filter"
        );
        drop(service);

        let reopened = WeekPaneService::open(state.clone(), &db).unwrap();
        assert_eq!(reopened.author_filter().as_deref(), Some("阿达、小林"));
        // An explicit empty filter means all authors and must survive restarts.
        assert_eq!(reopened.save_author_filter("   ").unwrap(), "");
        drop(reopened);

        let reopened = WeekPaneService::open(state, &db).unwrap();
        assert_eq!(reopened.author_filter().as_deref(), Some(""));
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn parses_multiple_author_terms() {
        assert!(author_terms("  ").unwrap().is_empty());
        assert_eq!(
            author_terms(" 阿达 、 小林 | 阿达，阿达 ").unwrap(),
            vec!["阿达".to_string(), "小林".to_string()]
        );
        assert_eq!(
            normalize_author_filter(" 阿达 , 小林； 阿达 ").unwrap(),
            "阿达、小林"
        );
        assert!(author_terms(" 、 | ").is_err());
        assert!(author_terms(&"x".repeat(MAX_AUTHOR_FILTER_CHARS + 1)).is_err());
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
            kind: String::new(),
            report_date: String::new(),
            daily_ids: Vec::new(),
            schedule_item_ids: Vec::new(),
        };

        let db = base.join("yebian.sqlite");
        let service = WeekPaneService::open(state.clone(), &db).unwrap();
        let summary = service
            .save_report(&input, &scan, &result, &[])
            .expect("save report");
        assert_eq!(summary.id, "wr-test");
        assert_eq!(summary.commits, 1);
        assert_eq!(summary.kind, "weekly");
        let row_count: i64 = Connection::open(&db)
            .unwrap()
            .query_row(
                "SELECT COUNT(*) FROM weekpane_reports WHERE id = 'wr-test'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(row_count, 1);
        let summary = service
            .save_report_draft(
                "wr-test",
                Some("# demo 工作周报\n\n手改后的验收结论"),
                Some("本周完成\n1、验收通过"),
            )
            .expect("save draft");
        assert!(summary.has_markdown);
        let summary = service
            .update_report_meta(UpdateReportMetaParams {
                id: "wr-test".into(),
                title: Some("归档后的标题".into()),
                folder: Some("2026-Q4".into()),
                tags: Some(vec!["算力".into(), "#算力".into(), "复盘".into()]),
                pinned: Some(true),
            })
            .expect("update meta");
        assert_eq!(summary.title, "归档后的标题");
        assert_eq!(summary.folder, "2026-Q4");
        assert_eq!(summary.tags, vec!["算力", "复盘"]);
        assert!(summary.pinned);
        drop(service);

        let reopened = WeekPaneService::open(state.clone(), &db).unwrap();
        let loaded = reopened.load_report("wr-test").expect("load report");
        assert_eq!(loaded.scan.name, "demo");
        assert_eq!(loaded.markdown, "# demo 工作周报\n\n手改后的验收结论");
        assert_eq!(loaded.brief_body, "本周完成\n1、验收通过");
        assert_eq!(loaded.folder, "2026-Q4");
        assert!(loaded.pinned);
        assert_eq!(loaded.result.history_id, "wr-test");
        assert_eq!(loaded.excluded, vec![format!("{}::a1b2c3d4", scan.path)]);
        assert!(reopened.delete_report("wr-test").expect("delete report"));
        assert!(reopened.load_report("wr-test").is_err());
        drop(reopened);
        let reopened = WeekPaneService::open(state, &db).unwrap();
        assert!(reopened.load_report("wr-test").is_err());
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn migrates_legacy_reports_json_into_sqlite() {
        let base =
            std::env::temp_dir().join(format!("yebian-weekpane-migrate-{}", uuid::Uuid::new_v4()));
        let state = base.join("state");
        fs::create_dir_all(&state).unwrap();
        let scan = empty_scan(
            "demo",
            "2026-11-30T00:00:00+08:00",
            "2026-12-06T23:59:59+08:00",
        );
        let mut result = GenerateResult {
            report: WeeklyReport {
                title: "旧周报".into(),
                summary: "旧记录".into(),
                brief: Vec::new(),
                brief_groups: Vec::new(),
                sections: Vec::new(),
                risks: Vec::new(),
                next_steps: Vec::new(),
            },
            evidence: Vec::new(),
            engine: "local".into(),
            warning: String::new(),
            provider: "test".into(),
            model: "test".into(),
            usage: GenerateUsage::default(),
            history_id: "wr-legacy".into(),
            saved_at: 1,
        };
        result.history_id = "wr-legacy".into();
        let legacy = ReportRegistry {
            reports: vec![ReportRecord {
                id: "wr-legacy".into(),
                created_at: 1,
                updated_at: 1,
                title: "旧周报".into(),
                repo_path: scan.path.clone(),
                repo_name: scan.name.clone(),
                since: scan.since.clone(),
                until: scan.until.clone(),
                author: String::new(),
                exclude_merges: false,
                exclude_bots: true,
                tone: "standard".into(),
                extra_context: String::new(),
                excluded: Vec::new(),
                scan,
                result,
                markdown: String::new(),
                brief_body: String::new(),
                kind: String::new(),
                report_date: String::new(),
                daily_ids: Vec::new(),
                folder: String::new(),
                tags: Vec::new(),
                pinned: false,
                plan_items: Vec::new(),
            }],
        };
        fs::write(
            state.join("reports.json"),
            serde_json::to_string_pretty(&legacy).unwrap(),
        )
        .unwrap();

        let db = base.join("yebian.sqlite");
        let service = WeekPaneService::open(state.clone(), &db).unwrap();
        let reports = service.list_reports();
        assert_eq!(reports.len(), 1);
        assert_eq!(reports[0].kind, "weekly");
        assert_eq!(reports[0].folder, "待整理");
        assert!(state.join("reports.legacy.json").exists());
        let loaded = service.load_report("wr-legacy").expect("load migrated");
        assert_eq!(loaded.kind, "weekly");

        assert!(service.delete_report("wr-legacy").unwrap());
        drop(service);
        let reopened = WeekPaneService::open(state.clone(), &db).unwrap();
        assert!(reopened.list_reports().is_empty());
        let _ = fs::remove_dir_all(&base);
    }

    fn sample_record(id: &str, updated_at: i64) -> ReportRecord {
        let scan = empty_scan(
            "demo",
            "2026-11-30T00:00:00+08:00",
            "2026-12-06T23:59:59+08:00",
        );
        let result = GenerateResult {
            report: WeeklyReport {
                title: "旧周报".into(),
                summary: "旧记录".into(),
                brief: Vec::new(),
                brief_groups: Vec::new(),
                sections: Vec::new(),
                risks: Vec::new(),
                next_steps: Vec::new(),
            },
            evidence: Vec::new(),
            engine: "local".into(),
            warning: String::new(),
            provider: "test".into(),
            model: "test".into(),
            usage: GenerateUsage::default(),
            history_id: id.into(),
            saved_at: updated_at,
        };
        ReportRecord {
            id: id.into(),
            created_at: updated_at,
            updated_at,
            title: "旧周报".into(),
            repo_path: scan.path.clone(),
            repo_name: scan.name.clone(),
            since: scan.since.clone(),
            until: scan.until.clone(),
            author: String::new(),
            exclude_merges: false,
            exclude_bots: true,
            tone: "standard".into(),
            extra_context: String::new(),
            excluded: Vec::new(),
            scan,
            result,
            markdown: String::new(),
            brief_body: String::new(),
            kind: String::new(),
            report_date: String::new(),
            daily_ids: Vec::new(),
            folder: String::new(),
            tags: Vec::new(),
            pinned: false,
            plan_items: Vec::new(),
        }
    }

    #[test]
    fn migrates_library_files_once_and_keeps_deletion() {
        let base = std::env::temp_dir().join(format!(
            "yebian-weekpane-library-migrate-{}",
            uuid::Uuid::new_v4()
        ));
        let state = base.join("state");
        let library = state.join("library");
        fs::create_dir_all(&library).unwrap();
        let record = sample_record("wr-file", 7);
        fs::write(
            library.join("wr-file.json"),
            serde_json::to_string_pretty(&record).unwrap(),
        )
        .unwrap();
        let db = base.join("yebian.sqlite");

        let service = WeekPaneService::open(state.clone(), &db).unwrap();
        assert_eq!(service.list_reports().len(), 1);
        assert_eq!(service.load_report("wr-file").unwrap().kind, "weekly");
        assert!(state
            .join("library.migrated")
            .join("wr-file.json")
            .exists());
        assert!(!library.join("wr-file.json").exists());
        assert!(service.delete_report("wr-file").unwrap());
        drop(service);

        let reopened = WeekPaneService::open(state.clone(), &db).unwrap();
        assert!(reopened.list_reports().is_empty());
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

        let db = base.join("weekpane-test.sqlite");
        let service = WeekPaneService::open(base.join("state"), &db).unwrap();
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
        assert!(
            result
                .commits
                .iter()
                .any(|commit| commit.source == "feature/report")
        );
        assert!(
            !result
                .commits
                .iter()
                .any(|commit| commit.subject.contains("outside"))
        );
        assert!(
            !result
                .commits
                .iter()
                .any(|commit| commit.subject.contains("stash-only"))
        );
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

        let db = base.join("weekpane-test.sqlite");
        let service = WeekPaneService::open(base.join("state"), &db).unwrap();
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
        assert!(
            result
                .commits
                .iter()
                .all(|commit| commit.key == commit_key(&commit.repo_path, &commit.hash))
        );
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

    #[tokio::test]
    async fn scans_literal_author_terms_with_or_semantics() {
        let base = std::env::temp_dir().join(format!(
            "yebian-weekpane-authors-{}",
            uuid::Uuid::new_v4()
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
        };

        run(&["init", "-b", "main"], None);
        let commit = |name: &str, email: &str, file: &str, subject: &str, date: &str| {
            run(&["config", "user.name", name], None);
            run(&["config", "user.email", email], None);
            fs::write(repo.join(file), subject).expect("write file");
            run(&["add", file], None);
            run(&["commit", "-m", subject], Some(date));
        };
        commit(
            "Ada",
            "ada+weekly@example.test",
            "ada.txt",
            "feat: ada",
            "2026-12-01T10:00:00+08:00",
        );
        commit(
            "Lin",
            "lin@example.test",
            "lin.txt",
            "feat: lin",
            "2026-12-02T10:00:00+08:00",
        );
        commit(
            "Other",
            "other@example.test",
            "other.txt",
            "feat: other",
            "2026-12-03T10:00:00+08:00",
        );

        let db = base.join("weekpane-test.sqlite");
        let service = WeekPaneService::open(base.join("state"), &db).unwrap();
        let params = |author: &str| ScanParams {
            paths: Vec::new(),
            path: repo.to_string_lossy().to_string(),
            since: "2026-11-30T00:00:00+08:00".into(),
            until: "2026-12-06T23:59:59+08:00".into(),
            author: author.into(),
            exclude_merges: true,
            exclude_bots: true,
        };

        let multiple = service
            .scan(params("Ada、Lin"))
            .await
            .expect("scan multiple authors");
        assert_eq!(multiple.commits.len(), 2);
        assert_eq!(multiple.authors.len(), 2);
        assert!(multiple.commits.iter().any(|commit| commit.author == "Ada"));
        assert!(multiple.commits.iter().any(|commit| commit.author == "Lin"));
        assert!(!multiple
            .commits
            .iter()
            .any(|commit| commit.author == "Other"));

        let piped = service
            .scan(params("Ada|Other"))
            .await
            .expect("scan pipe-separated authors");
        assert_eq!(piped.commits.len(), 2);
        assert!(piped.commits.iter().any(|commit| commit.author == "Other"));
        assert!(!piped.commits.iter().any(|commit| commit.author == "Lin"));

        // `--author` patterns for email addresses must be matched literally,
        // otherwise regex metacharacters such as `+` would change the result.
        let literal = service
            .scan(params("ada+weekly@example.test"))
            .await
            .expect("scan literal email");
        assert_eq!(literal.commits.len(), 1);
        assert_eq!(literal.commits[0].author, "Ada");

        assert!(service.scan(params("、|")).await.is_err());
        let _ = fs::remove_dir_all(&base);
    }

    fn sample_plan_item(task: &str, project: &str) -> ScheduleItem {
        ScheduleItem {
            id: "si-test".into(),
            task: task.into(),
            project: project.into(),
            status: "candidate".into(),
            ..ScheduleItem::default()
        }
    }

    #[test]
    fn schedule_pool_marks_both_my_names_and_persists_candidates() {
        let base =
            std::env::temp_dir().join(format!("yebian-weekpane-schedule-{}", uuid::Uuid::new_v4()));
        let state = base.join("state");
        let db = base.join("yebian.sqlite");
        let service = WeekPaneService::open(state.clone(), &db).unwrap();
        service.save_author_filter("念前、陈亮衡").unwrap();

        let text = "负责人\t任务\t项目\t周次\n\
念前\t完成算力后台接口联调\t算力后台\t2026-12-28~2027-01-03\n\
陈亮衡\t补充周报页面交互\t算力前台\t2026-12-29\n\
张三\t无关任务\t其他\t2026-12-28~2027-01-03";
        let preview = service.preview_schedule_import(PreviewScheduleParams {
            paths: Vec::new(),
            text: text.into(),
            title: "下周排期".into(),
            week_scope: String::new(),
        });
        assert!(preview.errors.is_empty());
        assert_eq!(preview.author_terms, vec!["念前", "陈亮衡"]);
        assert_eq!(preview.docs.len(), 1);
        let doc = &preview.docs[0];
        assert_eq!(doc.items.len(), 3);
        assert!(doc.items[0].mine);
        assert!(doc.items[1].mine);
        assert!(!doc.items[2].mine);
        assert_eq!(doc.items[0].week_start, "2026-12-28");
        assert_eq!(doc.items[0].week_end, "2027-01-03");
        assert_eq!(doc.items[1].week_start, "2026-12-28");
        assert_eq!(doc.items[1].week_end, "2027-01-03");

        let detail = service
            .save_schedule_source(SaveScheduleSourceParams {
                title: doc.title.clone(),
                source_kind: doc.source_kind.clone(),
                file_name: doc.file_name.clone(),
                content_hash: doc.content_hash.clone(),
                raw_text: doc.raw_text.clone(),
                week_scope: doc.week_scope.clone(),
                source_path: None,
                items: doc.items.clone(),
            })
            .expect("save schedule source");
        assert_eq!(detail.items.len(), 3);
        assert_eq!(
            detail.items.iter().filter(|item| item.mine).count(),
            2,
            "念前 and 陈亮衡 must both count as the user"
        );
        let doc_id = detail.doc.id.clone();
        let chen_id = detail.items[1].id.clone();

        // Next week for a Mon-Sun report window is the following Mon-Sun.
        let candidates = service.list_plan_candidates(
            "2026-12-21T00:00:00+08:00",
            "2026-12-27T23:59:59+08:00",
        );
        assert_eq!(candidates.target_start, "2026-12-28");
        assert_eq!(candidates.target_end, "2027-01-03");
        assert_eq!(candidates.matched.len(), 2);
        assert!(candidates.matched.iter().any(|item| item.task.contains("接口联调")));
        assert!(candidates.matched.iter().any(|item| item.task.contains("页面交互")));
        assert!(candidates.pending.is_empty());

        // Changing the shared author list immediately changes schedule matching.
        service.save_author_filter("念前").unwrap();
        let narrowed = service.list_plan_candidates(
            "2026-12-21T00:00:00+08:00",
            "2026-12-27T23:59:59+08:00",
        );
        assert_eq!(narrowed.matched.len(), 1);
        assert!(!narrowed.matched[0].task.contains("页面交互"));

        // Re-adding a name to the owner field makes the item mine again.
        let updated = service
            .update_schedule_item(UpdateScheduleItemParams {
                id: chen_id.clone(),
                owner: Some("念前、陈亮衡".into()),
                ..UpdateScheduleItemParams::default()
            })
            .expect("update item");
        assert!(updated.mine);
        service.save_author_filter("念前、陈亮衡").unwrap();

        // An item without a week is a pending candidate, not auto-scheduled.
        let pending = service
            .create_schedule_item(CreateScheduleItemParams {
                doc_id: doc_id.clone(),
                task: "整理下周风险与依赖".into(),
                owner: "陈亮衡".into(),
                ..CreateScheduleItemParams::default()
            })
            .expect("create pending item");
        assert!(pending.week_start.is_empty());
        let candidates = service.list_plan_candidates(
            "2026-12-21T00:00:00+08:00",
            "2026-12-27T23:59:59+08:00",
        );
        assert_eq!(candidates.matched.len(), 2);
        assert_eq!(candidates.pending.len(), 1);
        assert_eq!(candidates.pending[0].task, "整理下周风险与依赖");

        let summaries = service.list_schedule_sources();
        assert_eq!(summaries.len(), 1);
        assert_eq!(summaries[0].item_count, 4);
        assert_eq!(summaries[0].mine_count, 3);

        // Manual override can pull a colleague's row into my part, then undo it.
        let detail = service.get_schedule_source(&doc_id).unwrap();
        let outsider = detail
            .items
            .iter()
            .find(|item| item.owner == "张三")
            .unwrap()
            .clone();
        assert!(!outsider.mine);
        let forced = service
            .update_schedule_item(UpdateScheduleItemParams {
                id: outsider.id.clone(),
                mine_override: Some(1),
                ..UpdateScheduleItemParams::default()
            })
            .unwrap();
        assert!(forced.mine);
        assert_eq!(service.list_schedule_sources()[0].mine_count, 4);
        let forced_candidates = service.list_plan_candidates(
            "2026-12-21T00:00:00+08:00",
            "2026-12-27T23:59:59+08:00",
        );
        assert!(forced_candidates.matched.iter().any(|item| item.id == outsider.id));
        let rejected = service
            .update_schedule_item(UpdateScheduleItemParams {
                id: outsider.id.clone(),
                mine_override: Some(-1),
                ..UpdateScheduleItemParams::default()
            })
            .unwrap();
        assert!(!rejected.mine);
        assert_eq!(service.list_schedule_sources()[0].mine_count, 3);
        drop(service);

        let reopened = WeekPaneService::open(state, &db).unwrap();
        let loaded = reopened.get_schedule_source(&doc_id).unwrap();
        assert_eq!(loaded.items.len(), 4);
        assert_eq!(reopened.list_schedule_sources().len(), 1);
        assert!(reopened.delete_schedule_source(&doc_id).unwrap());
        assert!(reopened.get_schedule_source(&doc_id).is_err());
        let leftover: i64 = reopened
            .lock_conn()
            .unwrap()
            .query_row(
                "SELECT COUNT(*) FROM weekpane_schedule_items WHERE doc_id = ?1",
                [&doc_id],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(leftover, 0);
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn parses_xlsx_shared_strings_dates_and_merged_owner_cells() {
        use std::io::Write;
        let serial = |year: i32, month: u32, day: u32| -> i64 {
            let base = NaiveDate::from_ymd_opt(1899, 12, 30).unwrap();
            let date = NaiveDate::from_ymd_opt(year, month, day).unwrap();
            (date - base).num_days()
        };
        let workbook = r#"<workbook xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><sheets><sheet name="排期" sheetId="1" r:id="rId1"/></sheets></workbook>"#;
        let rels = r#"<Relationships><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/></Relationships>"#;
        let shared = r#"<sst><si><t>负责人</t></si><si><t>任务</t></si><si><t>周次</t></si><si><t>念前</t></si><si><t>陈亮衡</t></si><si><t>完成接口联调</t></si><si><t>补充页面交互</t></si><si><t>联调验收</t></si></sst>"#;
        let styles = r#"<styleSheet><cellXfs count="2"><xf numFmtId="0"/><xf numFmtId="14"/></cellXfs></styleSheet>"#;
        let sheet = format!(
            r#"<worksheet><sheetData>
<row r="1"><c r="A1" t="s"><v>0</v></c><c r="B1" t="s"><v>1</v></c><c r="C1" t="s"><v>2</v></c></row>
<row r="2"><c r="A2" t="s"><v>3</v></c><c r="B2" t="s"><v>5</v></c><c r="C2" s="1"><v>{}</v></c></row>
<row r="3"><c r="A3" t="s"><v>4</v></c><c r="B3" t="s"><v>6</v></c><c r="C3" s="1"><v>{}</v></c></row>
<row r="4"><c r="B4" t="s"><v>7</v></c><c r="C4" s="1"><v>{}</v></c></row>
</sheetData><mergeCells count="1"><mergeCell ref="A3:A4"/></mergeCells></worksheet>"#,
            serial(2026, 12, 28),
            serial(2026, 12, 29),
            serial(2026, 12, 30)
        );
        let mut cursor = Cursor::new(Vec::new());
        {
            let mut writer = zip::ZipWriter::new(&mut cursor);
            let options = zip::write::SimpleFileOptions::default();
            for (name, body) in [
                ("xl/workbook.xml", workbook.to_string()),
                ("xl/_rels/workbook.xml.rels", rels.to_string()),
                ("xl/sharedStrings.xml", shared.to_string()),
                ("xl/styles.xml", styles.to_string()),
                ("xl/worksheets/sheet1.xml", sheet.clone()),
            ] {
                writer.start_file(name, options).unwrap();
                writer.write_all(body.as_bytes()).unwrap();
            }
            writer.finish().unwrap();
        }
        let bytes = cursor.into_inner();
        let grids = parse_xlsx_bytes(&bytes).expect("parse xlsx");
        assert_eq!(grids.len(), 1);
        assert_eq!(grids[0].sheet_name, "排期");
        assert_eq!(grids[0].rows.len(), 4);
        assert_eq!(grids[0].rows[1].cells, vec!["念前", "完成接口联调", "2026-12-28"]);
        assert_eq!(grids[0].rows[2].cells[0], "陈亮衡");
        assert_eq!(grids[0].rows[3].cells[0], "陈亮衡", "merged owner cell should expand");

        let drafts = grids_to_drafts(
            &grids,
            &["念前".to_string(), "陈亮衡".to_string()],
            "",
            Some(2026),
        );
        assert_eq!(drafts.len(), 3);
        assert!(drafts.iter().all(|item| item.mine));
        assert_eq!(drafts[0].task, "完成接口联调");
        assert_eq!(drafts[1].project, "");
        assert_eq!(drafts[1].week_start, "2026-12-28");
        assert_eq!(drafts[1].week_end, "2027-01-03");
        assert_eq!(drafts[2].task, "联调验收");
        assert!(drafts[2].owner.contains("陈亮衡"));
    }

    #[test]
    fn workbook_import_filters_reference_sheets_and_merges_roles_by_item_code() {
        let row = |row_number: usize, cells: &[&str]| GridRow {
            row_number,
            cells: cells.iter().map(|cell| (*cell).to_string()).collect(),
        };
        let overview = ParsedGrid {
            sheet_name: "排期总览与甘特图".into(),
            rows: vec![
                row(
                    1,
                    &["版本号/专线", "计划开始", "计划结束", "核心交付价值"],
                ),
                row(2, &["1.1", "2026-12-22", "2026-12-31", "版本总览不是任务"]),
            ],
        };
        let owners = ParsedGrid {
            sheet_name: "v1.1开发排期".into(),
            rows: vec![
                row(
                    7,
                    &[
                        "子工作流",
                        "编号",
                        "工作项及执行清单（1.1范围）",
                        "所属端",
                        "性质",
                        "必需前置",
                        "后端负责人",
                        "前端负责人",
                        "测试负责人",
                        "当前状态",
                        "提测波次",
                        "复杂度",
                        "提测截止",
                        "排期与交付要点",
                    ],
                ),
                row(
                    8,
                    &[
                        "1.数据与权限底座",
                        "J09",
                        "【联调环境与测试样例】\n准备教师账号",
                        "后端",
                        "联调验收",
                        "—",
                        "项凯昱",
                        "—",
                        "胡佳怡（陈佩悦把关）",
                        "未开始",
                        "前置契约",
                        "低",
                        "2026-12-23",
                        "当天就绪",
                    ],
                ),
                row(
                    9,
                    &[
                        "1.数据与权限底座",
                        "J01",
                        "【埋点底座建表与接口契约冻结】\n冻结接口",
                        "后端",
                        "功能扩展",
                        "—",
                        "项凯昱",
                        "—",
                        "陈佩悦",
                        "进行中",
                        "前置契约",
                        "高",
                        "2026-12-23",
                        "先核实作品归属",
                    ],
                ),
                row(
                    33,
                    &[
                        "v1.1 合计",
                        "25",
                        "25 项全部需在 12/29 提测冻结，12/31 回归上线",
                        "",
                        "",
                        "",
                        "",
                        "",
                        "",
                        "",
                        "两批滚动提测",
                        "高5/中13/低7",
                        "2026-12-31",
                    ],
                ),
            ],
        };
        let detail = ParsedGrid {
            sheet_name: "任务排期明细".into(),
            rows: vec![
                row(
                    4,
                    &[
                        "版本号/专线",
                        "子工作流",
                        "编号",
                        "业务模块",
                        "工作项",
                        "所属端",
                        "处理方式",
                        "必需前置",
                        "计划开始",
                        "预估工作日",
                        "计划结束(公式)",
                        "关联Q项",
                        "排期说明",
                    ],
                ),
                row(
                    5,
                    &[
                        "1.1 基础底座与空间重构",
                        "1.数据与权限底座",
                        "J09",
                        "数据基础",
                        "联调环境与测试样例",
                        "服务端",
                        "联调验收",
                        "—",
                        "2026-12-22",
                        "2",
                        "2026-12-23",
                        "Q01",
                        "供前后端联调与测试用",
                    ],
                ),
                row(
                    6,
                    &[
                        "1.1 基础底座与空间重构",
                        "1.数据与权限底座",
                        "J01",
                        "数据基础",
                        "埋点底座建表与接口契约冻结",
                        "服务端",
                        "功能扩展",
                        "—",
                        "2026-12-23",
                        "2",
                        "2026-12-29",
                        "Q02、Q03",
                        "冻结后供多个埋点复用",
                    ],
                ),
            ],
        };
        let grids = vec![overview, owners, detail];
        let selected = select_schedule_workbook_grids(&grids);
        assert_eq!(
            selected
                .iter()
                .map(|grid| grid.sheet_name.as_str())
                .collect::<Vec<_>>(),
            vec!["v1.1开发排期", "任务排期明细"]
        );
        let drafts = schedule_drafts_from_workbook(
            &selected,
            &["陈佩悦".to_string()],
            Some(2026),
        )
        .expect("structured workbook drafts");
        assert_eq!(drafts.len(), 2);
        assert_eq!(drafts[0].task, "J09 联调环境与测试样例");
        assert_eq!(drafts[0].project, "1.1 基础底座与空间重构");
        assert_eq!(drafts[0].module, "数据基础");
        assert_eq!(drafts[0].stage, "1.数据与权限底座");
        assert_eq!(drafts[0].platform, "服务端");
        assert_eq!(drafts[0].nature, "联调验收");
        assert_eq!(drafts[0].prerequisite, "");
        assert_eq!(drafts[0].wave, "前置契约");
        assert_eq!(drafts[0].complexity, "低");
        assert_eq!(drafts[0].deadline, "2026-12-23");
        assert_eq!(drafts[0].estimated_days, "2");
        assert_eq!(drafts[0].linked_items, "Q01");
        assert_eq!(drafts[0].delivery_note, "当天就绪");
        assert_eq!(drafts[0].checklist, vec!["准备教师账号"]);
        assert_eq!(drafts[0].note, "供前后端联调与测试用");
        assert_eq!(drafts[0].week_start, "2026-12-22");
        assert_eq!(drafts[0].week_end, "2026-12-23");
        assert!(drafts[0].owner.contains("后端：项凯昱"));
        assert!(drafts[0].owner.contains("测试：胡佳怡（陈佩悦把关）"));
        assert!(!drafts[0].owner.contains("前端："));
        assert!(drafts[0].mine, "roles merged from the other sheet drive ownership");
        assert_eq!(drafts[1].task, "J01 埋点底座建表与接口契约冻结");
        assert_eq!(drafts[1].nature, "功能扩展");
        assert_eq!(drafts[1].wave, "前置契约");
        assert_eq!(drafts[1].complexity, "高");
        assert_eq!(drafts[1].deadline, "2026-12-23");
        assert_eq!(drafts[1].estimated_days, "2");
        assert_eq!(drafts[1].linked_items, "Q02、Q03");
        assert_eq!(drafts[1].delivery_note, "先核实作品归属");
        assert_eq!(drafts[1].checklist, vec!["冻结接口"]);
        assert_eq!(drafts[1].note, "冻结后供多个埋点复用");
        assert_eq!(drafts[1].week_start, "2026-12-23");
        assert_eq!(drafts[1].week_end, "2026-12-29");
    }

    #[test]
    fn undated_markdown_overview_table_keeps_dimensions() {
        let markdown = "| 模块 | 编号 | 工作项 | 所属端 | 性质 | 核心说明 / 对应原型 |\n\
| :--- | :--- | :--- | :---: | :---: | :--- |\n\
| 平台基础调整 | `A01` | 产品名称统一 | 全端 | 局部调整 | 全平台产品称谓统一 |\n\
| 数据与权限底座 | `J09` | 联调环境与样例 | 后端 | 联调验收 | 准备测试账号（教师甲/乙/管理员） |";
        let doc = preview_schedule_text(markdown, "需求规格说明书", "", &[], &HashMap::new());
        assert_eq!(doc.items.len(), 2, "undated overview rows must not be dropped");
        let first = &doc.items[0];
        assert_eq!(first.task, "A01 产品名称统一");
        assert_eq!(first.module, "平台基础调整");
        assert_eq!(first.platform, "全端");
        assert_eq!(first.nature, "局部调整");
        assert_eq!(first.note, "核心说明：全平台产品称谓统一");
        assert!(first.week_start.is_empty());
        assert_eq!(doc.items[1].task, "J09 联调环境与样例");
        assert_eq!(doc.items[1].platform, "后端");
        assert_eq!(doc.items[1].nature, "联调验收");
    }

    #[test]
    fn next_week_range_follows_report_window() {
        assert_eq!(
            next_week_range(
                "2026-12-21T00:00:00+08:00",
                "2026-12-27T23:59:59+08:00"
            ),
            ("2026-12-28".into(), "2027-01-03".into())
        );
        assert_eq!(
            next_week_range(
                "2026-12-21T00:00:00+08:00",
                "2026-12-25T23:59:59+08:00"
            ),
            ("2026-12-28".into(), "2027-01-03".into())
        );
        assert_eq!(
            parse_week_scope_from_text("2026/12/28 - 2027/1/3", None),
            Some(("2026-12-28".into(), "2027-01-03".into()))
        );
        assert_eq!(
            parse_week_scope_from_text("1月5日", Some(2026)),
            Some(("2026-01-05".into(), "2026-01-11".into()))
        );
        assert!(parse_week_scope_from_text("待定", None).is_none());
    }

    #[test]
    fn weekly_report_prompt_stays_independent_from_schedule_pool() {
        let scan = empty_scan(
            "demo",
            "2026-12-21T00:00:00+08:00",
            "2026-12-27T23:59:59+08:00",
        );
        let plan_points = build_plan_points(&[
            sample_plan_item("完成权限模块联调", "算力后台"),
            sample_plan_item("补充排期池文档", "算力前台"),
        ]);
        let report_prompt = build_report_prompt(
            &scan,
            &[],
            &[],
            &[],
            "",
            "标准",
            "念前、陈亮衡",
            "weekly",
            "",
        );
        assert!(!report_prompt.contains("【下周排期"));
        assert!(!report_prompt.contains("planRefs"));
        assert!(!report_prompt.contains("nextSteps"));
        assert!(!report_prompt.contains("下周计划"));
        assert!(!report_prompt.contains("完成权限模块联调"));
        assert!(!report_prompt.contains("补充排期池文档"));

        let plan_prompt = build_plan_prompt(&plan_points);
        assert!(plan_prompt.contains("【下周排期】"));
        assert!(plan_prompt.contains("[P1] 完成权限模块联调"));
        assert!(plan_prompt.contains("[P2] 补充排期池文档"));
        assert!(plan_prompt.contains("planRefs"));
        assert!(plan_prompt.contains("只生成 nextSteps"));

        // The conservative main draft never injects or invents next-week items.
        let fallback = fallback_report(&scan, &[], &[], &[], "weekly", "", "standard");
        assert!(fallback.next_steps.is_empty());
    }

    #[test]
    fn independent_plan_stage_only_rewrites_next_steps() {
        let plan_points = build_plan_points(&[
            sample_plan_item("完成权限模块联调", "算力后台"),
            sample_plan_item("补充排期池文档", "算力前台"),
        ]);
        let ids = BTreeSet::from(["E1".to_string()]);
        let refs = BTreeSet::new();
        let plan_refs = BTreeSet::from(["P1".to_string(), "P2".to_string()]);
        let report_raw = r#"{
            "title": "demo 工作周报",
            "summary": "done",
            "briefGroups": [{"heading": "算力后台", "items": [{"summary": "完成接口", "evidenceIds": ["E1"]}]}],
            "sections": [{"heading": "本周重点", "items": [{"summary": "完成接口", "evidenceIds": ["E1"]}]}],
            "risks": [{"summary": "接口仍有风险", "evidenceIds": ["E1"]}],
            "nextSteps": [{"summary": "主模型自行写的计划", "evidenceIds": ["E1"]}]
        }"#;
        let mut report = parse_report(report_raw, &ids, &refs, "默认标题").expect("parse");
        let title_before = report.title.clone();
        let summary_before = report.summary.clone();
        let brief_before = serde_json::to_string(&report.brief).unwrap();
        let brief_groups_before = serde_json::to_string(&report.brief_groups).unwrap();
        let sections_before = serde_json::to_string(&report.sections).unwrap();
        let risks_before = serde_json::to_string(&report.risks).unwrap();
        assert_eq!(report.next_steps.len(), 1);
        assert!(report
            .sections
            .iter()
            .chain(report.brief_groups.iter())
            .flat_map(|section| section.items.iter())
            .all(|item| item.plan_refs.is_empty()));

        // The main report never contributes plan items; only the schedule-backed
        // stage below is allowed to fill nextSteps.
        report.next_steps.clear();
        let raw = r#"{
            "nextSteps": [
                {"summary": "推进权限模块联调", "evidenceIds": [], "sourceRefs": [], "planRefs": ["P1"]},
                {"summary": "模型凭空补的计划", "evidenceIds": [], "sourceRefs": []},
                {"summary": "引用不存在的排期", "evidenceIds": [], "sourceRefs": [], "planRefs": ["P9"]}
            ]
        }"#;
        let items = parse_next_steps(raw, &plan_refs).expect("parse plan");
        report.next_steps = normalize_next_steps(items.clone(), &plan_points);
        assert_eq!(report.next_steps.len(), 2);
        assert_eq!(report.next_steps[0].summary, "推进权限模块联调");
        assert_eq!(report.next_steps[0].plan_refs, vec!["P1".to_string()]);
        assert_eq!(report.next_steps[1].summary, "补充排期池文档");
        assert_eq!(report.next_steps[1].plan_refs, vec!["P2".to_string()]);
        assert!(report.next_steps.iter().all(|item| item.evidence_ids.is_empty()));
        assert!(report.next_steps.iter().all(|item| item.source_refs.is_empty()));
        assert!(!report
            .next_steps
            .iter()
            .any(|item| item.summary.contains("凭空") || item.summary.contains("不存在")));
        assert_eq!(report.title, title_before);
        assert_eq!(report.summary, summary_before);
        assert_eq!(serde_json::to_string(&report.brief).unwrap(), brief_before);
        assert_eq!(
            serde_json::to_string(&report.brief_groups).unwrap(),
            brief_groups_before
        );
        assert_eq!(
            serde_json::to_string(&report.sections).unwrap(),
            sections_before
        );
        assert_eq!(serde_json::to_string(&report.risks).unwrap(), risks_before);

        // No selected schedule => no plan at all, even if the model wrote one.
        assert!(normalize_next_steps(items, &[]).is_empty());

        // If the plan model fails, the schedule pool still yields its raw items.
        let fallback_plan = normalize_next_steps(Vec::new(), &plan_points);
        assert_eq!(fallback_plan.len(), 2);
        assert_eq!(fallback_plan[0].summary, "完成权限模块联调");
        assert_eq!(fallback_plan[0].plan_refs, vec!["P1".to_string()]);
        assert_eq!(fallback_plan[1].summary, "补充排期池文档");
        assert_eq!(fallback_plan[1].plan_refs, vec!["P2".to_string()]);
        assert!(parse_next_steps(r#"{"nextSteps":[]}"#, &plan_refs).is_err());
    }

}
