//! Native production engine: video/text -> transcript -> note -> yebian inbox.
//!
//! The engine lives in the desktop process. It owns jobs and progress, talks to
//! OpenAI-compatible AI/ASR endpoints and Bilibili, and publishes through the
//! existing artifact outbox so the note/frontmatter/index rules stay identical
//! to every other producer.

mod agent_runtime;
mod checkpoint;
pub(crate) mod cite_agent;
mod classify;
pub(crate) mod clients;
pub(crate) mod editorial_layout;
mod engine_mode;
pub mod expand;
mod facts;
mod history;
mod history_ingest;
mod history_search;
mod media;
mod note_engine;
mod operation;
mod pipeline;
mod prompts;
mod providers;
pub(crate) mod publish;
mod retry;
mod screen;
pub(crate) mod source_search;
mod store;
pub(crate) mod subscriptions;
mod templates;
mod terms;
mod trace;
pub(crate) mod trace_agent;
mod video_classify;
mod visual;
mod visual_judge;
mod visual_qa;
mod visual_render;
mod visual_rerun;
mod visual_skills;
mod visual_style;
pub(crate) mod web_fetch;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tauri::{AppHandle, Emitter};
use tokio::sync::Semaphore;
use tokio_util::sync::CancellationToken;

use crate::indexer::IndexService;
pub use cite_agent::{CiteReport, FillOriginalReport};
use facts::FactStore;
pub use facts::{
    ConflictResolutionInput, Fact, FactCheck, FactConflictResolution, FactMerge, FactReview,
    FactSplit,
};
use history::HistoryStore;
pub use history::NoteCitation;
pub use history::NoteCitationInput;
pub use history::{
    CitationInput, EventDetail, EventInput, FactCitation, HistoryCandidate, HistoryEvent,
    LocalCorpusInput, LocalCorpusReport, PassageInput, Source, SourceChapter, SourceInput,
    SourcePage, SourcePassage, SourceReaderPage,
};
pub use history_ingest::HistoryIngestReport;
use providers::PriceCatalog;
pub use source_search::{SourceSearchHit, SourceSearchLink, SourceSearchResult};
use store::ProductionStore;

pub use clients::{
    BiliAccount, BiliFolder, BiliFollowing, BiliFollowingPage, BiliLoginPoll, BiliLoginStart,
    BiliUpProfile, BiliVideoPage, BiliVideoPreview,
};
pub use prompts::{PromptEntry, PromptVersion, builtin_prompts};
pub use providers::{
    AsrUsageSummary, BalanceResult, ModelList, ModelOption, PriceQuote, ProviderPreset,
};
pub use templates::{TemplateInfo, builtin_templates};
pub use visual_rerun::{VisualRerunInput, VisualRerunResult};
pub use visual_skills::VisualSkillInfo;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct BiliVideoRef {
    pub bvid: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub duration: i64,
    #[serde(default)]
    pub pubdate: i64,
    #[serde(default)]
    pub cover: String,
    #[serde(default)]
    pub cid: i64,
    /// 收藏时间（秒）。普通投稿/稍后再看为 0；收藏夹订阅用它判断
    /// “最近加入收藏夹”的顺序，而不是视频发布时间。
    #[serde(default)]
    pub fav_time: i64,
    /// B 站充电专属视频。普通播放接口无法稳定取得完整音轨，
    /// 自动制作应直接跳过，不能落入 ASR 截断重试。
    #[serde(default)]
    pub is_charge_exclusive: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct SourceSpec {
    pub kind: String,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub path: String,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub videos: Vec<BiliVideoRef>,
    #[serde(default)]
    pub pages: Vec<u32>,
    /// Video description / author-provided links. Kept separate from the
    /// transcript so operation notes can cite links that were never spoken.
    #[serde(default)]
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JobOptions {
    #[serde(default)]
    pub prompt: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub fields: Vec<String>,
    #[serde(default = "default_true")]
    pub split: bool,
    #[serde(default)]
    pub export_markdown: bool,
    #[serde(default)]
    pub chapter: String,
    #[serde(default = "default_max_chapters")]
    pub max_chapters: u32,
    #[serde(default)]
    pub trace_provider: String,
    #[serde(default = "default_trace_max")]
    pub trace_max: u32,
    #[serde(default = "default_trace_claims")]
    pub trace_claims: u32,
    #[serde(default = "default_drill_count")]
    pub drill_count: u32,
    #[serde(default = "default_mind_depth")]
    pub mind_depth: u32,
    #[serde(default)]
    pub styles: Vec<String>,
    #[serde(default)]
    pub conflict_action: String,
    /// 入库位置：空 = 旧行为（手动 ScribeFlow/、自动 待整理）；auto = 模型归类；folder = 指定目录。
    #[serde(default)]
    pub destination: String,
    #[serde(default)]
    pub folder: String,
    /// 自动任务由 UP 订阅创建；界面用这个标记区分，不让用户误以为是手动任务。
    #[serde(default)]
    pub auto: bool,
    #[serde(default)]
    pub subscription_id: String,
    /// Bind the job to an existing note instead of deriving one from the
    /// source. Used by trace-only jobs and by reruns started from a specific
    /// note (including one of several same-id copies).
    #[serde(default)]
    pub trace_note_id: String,
    /// Exact relative file the job should publish back to. Only honored when
    /// the file still exists and carries the same front-matter id.
    #[serde(default)]
    pub trace_note_path: String,
    /// Single-shot note engine: optional writing brief. Empty = the default
    /// one-sentence request. This is the "喂法" the engine passes to the model.
    #[serde(default)]
    pub note_task: String,
    /// Output shape. Empty is treated as analysis for old jobs.
    /// `operation` selects the built-in step-by-step prompt and validator;
    /// it is deliberately not a per-topic template.
    #[serde(default)]
    pub note_mode: String,
    /// Per-job terminology hints, one per line: `canonical|alias`.
    #[serde(default)]
    pub extra_terms: Vec<String>,
    /// User-supplied links/commands/UI copy. Marked as user supplement in the
    /// prompt; never described as the video's own words.
    #[serde(default)]
    pub source_notes: String,
    /// Screen evidence is opt-in. P0 supports `off` only.
    #[serde(default)]
    pub screen_reader: String,
    /// Knowledge expansion lineage. Empty for ordinary production jobs; a
    /// child note carries the parent/root ids and the branch question so the
    /// tree can be rebuilt from front matter after a move or reindex.
    #[serde(default)]
    pub expand_parent_id: String,
    #[serde(default)]
    pub expand_parent_title: String,
    #[serde(default)]
    pub expand_root_id: String,
    #[serde(default)]
    pub expand_root_title: String,
    #[serde(default)]
    pub expand_question: String,
    /// Excerpt the reader selected in the parent note, if the branch started
    /// from a passage instead of a free-form question.
    #[serde(default)]
    pub expand_quote: String,
    /// Block id of the first selected segment, for future anchor validation.
    #[serde(default)]
    pub expand_block_id: String,
    #[serde(default)]
    pub expand_why: String,
    #[serde(default)]
    pub expand_depth: u32,
    /// Stable sibling order inside one parent. Zero means an older node that
    /// predates ordering; those sort before explicitly ordered siblings.
    #[serde(default)]
    pub expand_order: i64,
    /// Explicit output contract for expansion (`expand_fact` / `expand_explain`
    /// / `expand_deep`). Empty falls back to the mode default.
    #[serde(default)]
    pub expand_contract: String,
    /// Optional isolated visual Skill for this job. Empty uses the workspace
    /// default; if that is also empty the legacy editorial director runs.
    #[serde(default)]
    pub visual_skill: String,
}

fn default_true() -> bool {
    true
}
fn default_max_chapters() -> u32 {
    20
}
fn default_trace_max() -> u32 {
    5
}
fn default_trace_claims() -> u32 {
    10
}
fn default_drill_count() -> u32 {
    6
}
fn default_mind_depth() -> u32 {
    3
}

impl Default for JobOptions {
    fn default() -> Self {
        Self {
            prompt: "成文版".into(),
            tags: Vec::new(),
            fields: vec!["人物".into(), "事件".into()],
            split: true,
            export_markdown: false,
            chapter: "medium".into(),
            max_chapters: default_max_chapters(),
            trace_provider: String::new(),
            trace_max: default_trace_max(),
            trace_claims: default_trace_claims(),
            drill_count: default_drill_count(),
            mind_depth: default_mind_depth(),
            styles: Vec::new(),
            conflict_action: String::new(),
            destination: String::new(),
            folder: String::new(),
            auto: false,
            subscription_id: String::new(),
            trace_note_id: String::new(),
            trace_note_path: String::new(),
            note_task: String::new(),
            note_mode: "analysis".into(),
            extra_terms: Vec::new(),
            source_notes: String::new(),
            screen_reader: "off".into(),
            expand_parent_id: String::new(),
            expand_parent_title: String::new(),
            expand_root_id: String::new(),
            expand_root_title: String::new(),
            expand_question: String::new(),
            expand_quote: String::new(),
            expand_block_id: String::new(),
            expand_why: String::new(),
            expand_depth: 0,
            expand_order: 0,
            expand_contract: String::new(),
            visual_skill: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelPrice {
    pub provider: String,
    pub model: String,
    pub input_cny: f64,
    pub output_cny: f64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct JobConfig {
    pub pipeline_version: u32,
    pub provider: String,
    pub protocol: String,
    pub base_url: String,
    pub model: String,
    pub asr_engine: String,
    pub asr_base_url: String,
    pub asr_model: String,
    #[serde(default)]
    pub asr_fallback_base_url: String,
    #[serde(default)]
    pub asr_fallback_model: String,
    pub asr_price_per_minute: f64,
    pub ffmpeg_path: String,
    pub search_provider: String,
    pub default_prompt: String,
    pub exchange_rate: f64,
    pub retries: u32,
    pub price: Option<PriceQuote>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CheckpointRow {
    pub job_id: String,
    pub unit_key: String,
    pub step_key: String,
    pub kind: String,
    pub input_hash: String,
    pub payload_json: String,
    pub usage_json: String,
    pub payload_bytes: i64,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClearTempResult {
    pub cleared_bytes: u64,
    pub kept_jobs: usize,
    pub kept_bytes: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResumeStepInfo {
    pub key: String,
    pub label: String,
    pub units: usize,
    pub tokens: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResumeInfo {
    pub can_resume: bool,
    pub reason: String,
    pub checkpoint_count: usize,
    pub checkpoint_bytes: i64,
    pub saved_tokens: u64,
    pub steps: Vec<ResumeStepInfo>,
    pub checkpoint_at: i64,
    pub published: bool,
    pub vault_matches: bool,
    pub config_ready: bool,
    pub config_changed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Usage {
    pub prompt_tokens: u64,
    #[serde(default)]
    pub uncached_input_tokens: u64,
    pub completion_tokens: u64,
    #[serde(default)]
    pub cached_tokens: u64,
    #[serde(default)]
    pub cache_write_tokens: u64,
    #[serde(default)]
    pub reasoning_tokens: u64,
    pub audio_seconds: f64,
    pub estimated_cost: f64,
    pub currency: String,
    #[serde(default)]
    pub priced: bool,
    #[serde(default)]
    pub provider_cost: f64,
    #[serde(default)]
    pub provider_currency: String,
}

impl Usage {
    /// Provider-reported cost converted to CNY. OpenRouter returns USD; an
    /// empty currency is treated as CNY because that is the app's ledger unit.
    pub fn actual_cost_cny(&self, exchange_rate: f64) -> Option<f64> {
        if self.provider_cost <= 0.0 {
            return None;
        }
        if self.provider_currency.eq_ignore_ascii_case("CNY")
            || self.provider_currency.trim().is_empty()
        {
            Some(self.provider_cost)
        } else {
            Some(self.provider_cost * exchange_rate)
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JobStep {
    pub index: usize,
    pub key: String,
    pub label: String,
    pub status: String,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct JobVariant {
    pub name: String,
    pub body: String,
    pub summary: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct DrillItem {
    pub id: String,
    pub question: String,
    pub kind: String,
    pub options: Vec<String>,
    pub answer: String,
    pub note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct TraceItem {
    pub claim: String,
    pub verdict: String,
    /// supports / contradicts / context. Older model outputs default to "".
    #[serde(default)]
    pub relation: String,
    pub source: String,
    pub quote: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct JobResult {
    pub body: String,
    pub summary: String,
    pub variants: Vec<JobVariant>,
    pub mindmap: Option<String>,
    pub drill: Vec<DrillItem>,
    pub trace: Vec<TraceItem>,
    pub related: Vec<String>,
    pub note_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RunNode {
    pub key: String,
    pub label: String,
    pub status: String,
    pub attempt: i64,
    pub started_at: i64,
    pub ended_at: i64,
    pub tokens: i64,
    pub cost: f64,
    pub summary: String,
    pub error: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RunArtifact {
    #[serde(default)]
    pub id: i64,
    #[serde(default)]
    pub job_id: String,
    pub node_key: String,
    pub kind: String,
    pub name: String,
    pub path: String,
    pub bytes: i64,
    pub sha256: String,
    #[serde(default)]
    pub meta: String,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct RunGraph {
    pub nodes: Vec<RunNode>,
    pub artifacts: Vec<RunArtifact>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Job {
    pub id: String,
    pub title: String,
    pub template_id: String,
    pub source_kind: String,
    pub provider: String,
    pub model: String,
    #[serde(default)]
    pub vault_path: String,
    /// True for jobs created by an UP subscription. The flag is duplicated in
    /// options for backwards compatibility, but stored in its own column so
    /// the retry scheduler can query it without parsing JSON.
    #[serde(default)]
    pub auto: bool,
    #[serde(default)]
    pub retry_count: u32,
    #[serde(default)]
    pub next_retry_at: i64,
    #[serde(default)]
    pub last_error_kind: String,
    pub source: SourceSpec,
    pub options: JobOptions,
    pub status: String,
    pub progress: i64,
    pub current_step: String,
    pub error: String,
    pub note_id: String,
    pub note_rel_path: String,
    pub result: Option<JobResult>,
    pub usage: Usage,
    pub created_at: i64,
    pub updated_at: i64,
    pub started_at: i64,
    pub finished_at: i64,
    pub steps: Vec<JobStep>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JobCost {
    pub audio_seconds: f64,
    pub asr_price_per_minute: f64,
    pub asr_cost: f64,
    pub ai_cost: f64,
    pub ai_cost_source: String,
    pub total_cost: f64,
    pub currency: String,
    pub asr_price_source: String,
    pub asr_priced: bool,
    pub ai_priced: bool,
    pub fully_priced: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JobDetail {
    pub job: Job,
    pub logs: Vec<LogEntry>,
    pub cost: JobCost,
}

fn job_cost(
    job: &Job,
    config: Option<&JobConfig>,
    fallback_asr_price: f64,
    fallback_asr_engine: &str,
) -> JobCost {
    let configured_price = config.map(|item| item.asr_price_per_minute).unwrap_or(0.0);
    let applicable = job.usage.audio_seconds > 0.0;
    let same_engine = config
        .map(|item| item.asr_engine == fallback_asr_engine)
        .unwrap_or(true);
    let use_fallback =
        applicable && configured_price <= 0.0 && fallback_asr_price > 0.0 && same_engine;
    let (price, stored_includes_asr, source) = if configured_price > 0.0 {
        (configured_price, true, "job")
    } else if use_fallback {
        (fallback_asr_price, false, "current")
    } else {
        (0.0, false, "none")
    };
    let exchange_rate = config
        .map(|item| item.exchange_rate)
        .filter(|value| *value > 0.0)
        .unwrap_or(7.2);
    cost_from_usage(
        &job.usage,
        price,
        stored_includes_asr,
        source,
        exchange_rate,
    )
}

fn cost_from_usage(
    usage: &Usage,
    asr_price_per_minute: f64,
    stored_includes_asr: bool,
    asr_price_source: &str,
    exchange_rate: f64,
) -> JobCost {
    let asr_cost = usage.audio_seconds / 60.0 * asr_price_per_minute;
    let stored_ai_cost = if stored_includes_asr {
        (usage.estimated_cost - asr_cost).max(0.0)
    } else {
        usage.estimated_cost
    };
    let provider_ai_cost = usage.actual_cost_cny(exchange_rate);
    let ai_cost = provider_ai_cost.unwrap_or(stored_ai_cost);
    let ai_cost_source = if provider_ai_cost.is_some() {
        "provider"
    } else if usage.priced {
        "catalog"
    } else {
        "none"
    };
    let asr_applicable = usage.audio_seconds > 0.0;
    let asr_priced = !asr_applicable || asr_price_per_minute > 0.0;
    let ai_priced = provider_ai_cost.is_some() || usage.priced;
    JobCost {
        audio_seconds: usage.audio_seconds,
        asr_price_per_minute,
        asr_cost,
        ai_cost,
        ai_cost_source: ai_cost_source.into(),
        total_cost: ai_cost + asr_cost,
        currency: if usage.currency.trim().is_empty() {
            "CNY".into()
        } else {
            usage.currency.clone()
        },
        asr_price_source: asr_price_source.into(),
        asr_priced,
        ai_priced,
        fully_priced: asr_priced && ai_priced,
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LogEntry {
    pub id: i64,
    pub step_index: Option<usize>,
    pub level: String,
    pub message: String,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StartJobRequest {
    pub template_id: String,
    #[serde(default)]
    pub title: String,
    pub source: SourceSpec,
    #[serde(default)]
    pub options: JobOptions,
}

impl StartJobRequest {
    pub fn target_note_id(&self) -> Option<&str> {
        let id = self.options.trace_note_id.trim();
        (!id.is_empty()).then_some(id)
    }

    pub fn target_note_path(&self) -> Option<&str> {
        let raw = self.options.trace_note_path.trim();
        let raw = raw.strip_prefix("./").unwrap_or(raw);
        if raw.is_empty() {
            return None;
        }
        let path = std::path::Path::new(raw);
        if path.is_absolute() {
            return None;
        }
        path.components()
            .all(|part| matches!(part, std::path::Component::Normal(_)))
            .then_some(raw)
    }

    /// Resolve an explicit note binding. A path is authoritative because the
    /// frontend may only know an index-disambiguated id for a duplicate file;
    /// reading front matter from that exact file recovers the stable id.
    pub fn explicit_target(&self, root: &Path) -> (Option<String>, Option<String>) {
        let path = self
            .target_note_path()
            .filter(|rel| root.join(rel).is_file())
            .map(str::to_string);
        let id = self.target_note_id().map(str::to_string).or_else(|| {
            let raw = std::fs::read_to_string(root.join(path.as_deref()?)).ok()?;
            crate::vault::front_id_of(&raw)
        });
        (id, path)
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConflictInfo {
    pub note_id: String,
    pub title: String,
    pub note_path: String,
    pub current_chars: usize,
    pub generated_chars: usize,
    pub generated_revision: i64,
    /// True when the file on disk no longer matches the last generated body,
    /// i.e. the user may have edited it after publishing.
    pub edited: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TestModelResult {
    pub provider: String,
    pub model: String,
    pub latency_ms: u64,
    pub reply: String,
    pub prompt_tokens: u64,
    pub completion_tokens: u64,
    pub provider_cost: f64,
    pub provider_currency: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VersionEntry {
    pub id: String,
    pub kind: String,
    pub label: String,
    /// True when the revision belongs to the note being read. False means it
    /// came from an old same-source duplicate and can still be previewed or
    /// restored into the current note.
    pub is_current: bool,
    /// True only for the generated revision that produced the note file the
    /// reader is looking at. Historical backups stay in the same note but are
    /// not labelled “当前”.
    pub is_active: bool,
    /// Human-readable origin: production recipe + model, or the automatic
    /// snapshot reason for manual backups.
    pub reason: String,
    /// User-authored memo explaining why this version was produced.
    pub note: String,
    pub revision: Option<i64>,
    pub chars: usize,
    pub bytes: u64,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DuplicateNote {
    pub note_id: String,
    pub rel_path: String,
    pub title: String,
    pub chars: usize,
    pub modified_at: i64,
    /// Filled by the Tauri command from the annotation database. The
    /// filesystem scanner deliberately does not depend on the user database.
    pub annotation_count: usize,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct VersionConsolidationReport {
    pub merged: usize,
    pub snapshots: Vec<String>,
    pub trashed: Vec<String>,
    pub skipped: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ProductionSettings {
    pub ai_provider: String,
    pub ai_protocol: String,
    pub ai_base_url: String,
    pub ai_model: String,
    pub has_ai_key: bool,
    pub ai_exchange_rate: f64,
    pub monthly_budget_cny: f64,
    pub asr_engine: String,
    pub asr_base_url: String,
    pub asr_model: String,
    pub has_asr_key: bool,
    pub asr_fallback_base_url: String,
    pub asr_fallback_model: String,
    pub has_asr_fallback_key: bool,
    pub asr_price_per_minute: f64,
    pub search_provider: String,
    pub has_search_key: bool,
    pub has_ctext_key: bool,
    pub search_max_results: u32,
    #[serde(default)]
    pub rag_enabled: bool,
    #[serde(default)]
    pub rag_base_url: String,
    #[serde(default)]
    pub rag_embedding_model: String,
    #[serde(default)]
    pub rag_rerank_model: String,
    #[serde(default)]
    pub has_rag_key: bool,
    #[serde(default)]
    pub visual_enabled: bool,
    #[serde(default)]
    pub visual_base_url: String,
    #[serde(default)]
    pub visual_model: String,
    #[serde(default)]
    pub has_visual_key: bool,
    #[serde(default)]
    pub visual_skill: String,
    #[serde(default)]
    pub visual_layout: bool,
    pub bili_logged_in: bool,
    pub bili_name: String,
    pub bili_mid: i64,
    pub default_template: String,
    pub retries: u32,
    pub notify: bool,
    pub sound: bool,
    pub ffmpeg_path: String,
    pub default_prompt: String,
    pub default_fields: Vec<String>,
    #[serde(default)]
    pub glossary: Vec<terms::GlossaryTerm>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct SaveSettings {
    pub ai_provider: Option<String>,
    pub ai_protocol: Option<String>,
    pub ai_base_url: Option<String>,
    pub ai_model: Option<String>,
    pub ai_key: Option<String>,
    pub ai_exchange_rate: Option<f64>,
    pub monthly_budget_cny: Option<f64>,
    pub asr_engine: Option<String>,
    pub asr_base_url: Option<String>,
    pub asr_model: Option<String>,
    pub asr_key: Option<String>,
    pub asr_fallback_base_url: Option<String>,
    pub asr_fallback_model: Option<String>,
    pub asr_fallback_key: Option<String>,
    pub asr_price_per_minute: Option<f64>,
    pub search_provider: Option<String>,
    pub search_key: Option<String>,
    pub ctext_key: Option<String>,
    pub search_max_results: Option<u32>,
    pub rag_enabled: Option<bool>,
    pub rag_base_url: Option<String>,
    pub rag_embedding_model: Option<String>,
    pub rag_rerank_model: Option<String>,
    pub rag_key: Option<String>,
    pub visual_enabled: Option<bool>,
    pub visual_base_url: Option<String>,
    pub visual_model: Option<String>,
    pub visual_key: Option<String>,
    #[serde(default)]
    pub visual_skill: Option<String>,
    #[serde(default)]
    pub visual_layout: Option<bool>,
    pub default_template: Option<String>,
    pub retries: Option<u32>,
    pub notify: Option<bool>,
    pub sound: Option<bool>,
    pub ffmpeg_path: Option<String>,
    pub default_prompt: Option<String>,
    pub default_fields: Option<Vec<String>>,
    pub glossary: Option<Vec<terms::GlossaryTerm>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct TraceNoteInput {
    pub note_id: String,
    pub note_path: String,
    pub title: String,
    pub body: String,
    #[serde(default)]
    pub trace_claims: Option<u32>,
    #[serde(default)]
    pub trace_max: Option<u32>,
}

/// Experimental entry: run the isolated trace agent on one note.
/// It reads the passed body, writes facts/evidence only, and returns the
/// full trajectory for the probe; it never creates a job or touches note.md.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct TraceAgentInput {
    pub note_id: String,
    #[serde(default)]
    pub note_path: String,
    #[serde(default)]
    pub title: String,
    pub body: String,
    /// Optional fixed claim inventory (hybrid mode). Empty = the agent picks claims.
    #[serde(default)]
    pub claims: Vec<String>,
    /// Comparison runs can ignore existing facts so they investigate independently.
    #[serde(default)]
    pub ignore_facts: bool,
    #[serde(default)]
    pub max_claims: Option<u32>,
    #[serde(default)]
    pub max_rounds: Option<u32>,
}

/// Minimal provenance entry: one note, already published; find citations.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct CiteNoteInput {
    pub note_id: String,
    #[serde(default)]
    pub title: String,
    pub body: String,
    #[serde(default)]
    pub max_citations: Option<u32>,
}

pub struct ProductionService {
    app: AppHandle,
    store: ProductionStore,
    facts: FactStore,
    history: HistoryStore,
    index: Arc<IndexService>,
    cache_dir: std::path::PathBuf,
    jobs: Mutex<HashMap<String, CancellationToken>>,
    gate: Arc<Semaphore>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct SubscriptionFilters {
    #[serde(default)]
    pub min_duration_sec: i64,
    #[serde(default)]
    pub max_duration_sec: i64,
    #[serde(default)]
    pub include_keywords: String,
    #[serde(default)]
    pub exclude_keywords: String,
}

impl SubscriptionFilters {
    pub fn allows(&self, title: &str, duration: i64) -> bool {
        if duration > 0 {
            if self.min_duration_sec > 0 && duration < self.min_duration_sec {
                return false;
            }
            if self.max_duration_sec > 0 && duration > self.max_duration_sec {
                return false;
            }
        }
        let title = title.to_lowercase();
        let include = self
            .include_keywords
            .split([',', '，', ' ', '\n'])
            .map(str::trim)
            .filter(|item| !item.is_empty())
            .map(str::to_lowercase)
            .collect::<Vec<_>>();
        if !include.is_empty() && !include.iter().any(|keyword| title.contains(keyword)) {
            return false;
        }
        let exclude = self
            .exclude_keywords
            .split([',', '，', ' ', '\n'])
            .map(str::trim)
            .filter(|item| !item.is_empty())
            .map(str::to_lowercase)
            .collect::<Vec<_>>();
        !exclude.iter().any(|keyword| title.contains(keyword))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Subscription {
    pub id: String,
    #[serde(skip)]
    pub vault_path: String,
    /// `up` = UP 主投稿订阅；`favorites` = B 站收藏夹订阅。
    #[serde(default)]
    pub kind: String,
    /// 收藏夹 id；UP 订阅为 0。
    #[serde(default)]
    pub media_id: i64,
    pub mid: i64,
    pub name: String,
    pub avatar: String,
    pub enabled: bool,
    pub interval_minutes: u32,
    pub template_id: String,
    pub prompt: String,
    pub filters: SubscriptionFilters,
    pub baseline_at: i64,
    pub last_checked_at: i64,
    pub next_check_at: i64,
    pub last_error: String,
    pub last_message: String,
    pub consecutive_failures: u32,
    pub created_at: i64,
    pub updated_at: i64,
    pub latest_title: String,
    pub latest_bvid: String,
    pub latest_pubdate: i64,
    pub latest_cover: String,
    pub queued_count: i64,
    pub seen_count: i64,
    /// 用大模型在 AI 成稿 / 技术笔记之间自动选择。
    #[serde(default)]
    pub auto_classify: bool,
    /// 自动任务的固定入库目录（笔记库相对路径）。空 = 沿用 `待整理/`。
    #[serde(default)]
    pub target_folder: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct SubscriptionInput {
    #[serde(default)]
    pub id: String,
    /// 空字符串按 `up` 处理；收藏夹订阅传 `favorites`。
    #[serde(default)]
    pub kind: String,
    /// 收藏夹 id；UP 订阅不传。
    #[serde(default)]
    pub media_id: i64,
    #[serde(default)]
    pub mid: i64,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub avatar: String,
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default = "default_interval")]
    pub interval_minutes: u32,
    #[serde(default = "default_subscription_template")]
    pub template_id: String,
    #[serde(default = "default_subscription_prompt")]
    pub prompt: String,
    #[serde(default)]
    pub filters: SubscriptionFilters,
    /// 只在首次添加时使用；不会写进订阅记录。
    #[serde(default)]
    pub backfill: u32,
    /// 缺省时沿用已有订阅的值；新建时默认关闭。
    #[serde(default)]
    pub auto_classify: Option<bool>,
    /// 缺省时沿用已有订阅的值；新建时为空（`待整理/`）。
    /// 空字符串表示显式清除映射。
    #[serde(default)]
    pub target_folder: Option<String>,
}

fn default_interval() -> u32 {
    30
}
fn default_subscription_template() -> String {
    "ai-note".into()
}
fn default_subscription_prompt() -> String {
    "速览版".into()
}

/// Normalize a user-facing vault-relative folder. Each segment uses the same
/// rules as the sidebar's folder creation, so typos are reported at save time.
pub(crate) fn normalize_target_folder(raw: &str) -> Result<String, String> {
    let cleaned = raw.trim().replace('\\', "/");
    if cleaned.is_empty() {
        return Ok(String::new());
    }
    if cleaned.starts_with('/') || cleaned.contains(':') {
        return Err("入库文件夹只接受笔记库内的相对路径".into());
    }
    let mut segments = Vec::new();
    for segment in cleaned.split('/') {
        if segment.is_empty() || segment == "." {
            continue;
        }
        if segment == ".." {
            return Err("入库文件夹不能越出笔记库".into());
        }
        segments.push(crate::ops::sanitize_name(segment)?);
    }
    Ok(segments.join("/"))
}

/// Create the mapped folder now so a typo or permission problem is caught
/// before any expensive transcription/model work starts.
pub(crate) fn ensure_target_folder(root: &Path, folder: &str) -> Result<(), String> {
    if folder.trim().is_empty() {
        return Ok(());
    }
    let path = crate::ops::resolve_rel(root, folder)?;
    std::fs::create_dir_all(&path).map_err(|error| format!("创建入库文件夹失败：{error}"))
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct SeenVideo {
    #[serde(default)]
    pub mid: i64,
    pub bvid: String,
    #[serde(default)]
    pub author: String,
    pub title: String,
    pub pubdate: i64,
    pub duration: i64,
    pub cover: String,
    pub status: String,
    pub job_id: String,
    pub note_id: String,
    #[serde(default)]
    pub attempts: u32,
    #[serde(default)]
    pub last_error: String,
    #[serde(default)]
    pub next_attempt_at: i64,
    #[serde(default)]
    pub finished_at: i64,
    pub first_seen_at: i64,
    pub updated_at: i64,
    #[serde(default)]
    pub fav_time: i64,
    /// 自动判断后实际使用的模板；空 = 未判断或沿用订阅默认。
    #[serde(default)]
    pub classified_template: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct AutoSettings {
    pub enabled: bool,
    pub pause_on_budget: bool,
    pub max_per_check: u32,
    pub max_per_day: u32,
    pub default_interval_minutes: u32,
    pub close_to_tray: bool,
    pub autostart: bool,
    pub monthly_spend_cny: f64,
    pub monthly_budget_cny: f64,
    pub bili_logged_in: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct SaveAutoSettings {
    pub enabled: Option<bool>,
    pub pause_on_budget: Option<bool>,
    pub max_per_check: Option<u32>,
    pub max_per_day: Option<u32>,
    pub default_interval_minutes: Option<u32>,
    pub close_to_tray: Option<bool>,
    pub autostart: Option<bool>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SubscriptionCheckResult {
    pub checked_at: i64,
    pub baseline: bool,
    pub new_tasks: usize,
    pub skipped_existing: usize,
    pub skipped_filter: usize,
    pub skipped_charge: usize,
    pub remaining: usize,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct AutoBlocker {
    pub kind: String,
    pub message: String,
    pub action: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct AutoHealth {
    pub enabled: bool,
    pub ready: bool,
    pub discovery_ready: bool,
    pub blockers: Vec<AutoBlocker>,
    pub ffmpeg_path: String,
    /// Durable backlog buckets. `pending` is waiting for quota, `queued` has a
    /// live job, `retrying` waits for backoff, `blocked` waits for a dependency.
    pub pending: u32,
    pub queued: u32,
    pub retrying: u32,
    pub blocked: u32,
    pub today_done: u32,
    pub today_failed: u32,
    pub last_success_at: i64,
    pub next_retry_at: i64,
    pub checked_at: i64,
    pub today_start: i64,
}

/// Price comes from the provider response when available, otherwise from the
/// public catalog. There is no user-maintained override: a missing catalog
/// price stays unpriced instead of asking the user to invent one.
pub async fn resolve_price(
    store: &ProductionStore,
    cache_dir: &Path,
    provider_id: &str,
    model: &str,
) -> Option<PriceQuote> {
    let settings = store.settings();
    let preset = providers::preset_by_id(provider_id)?;
    if preset.catalog_id.is_empty() {
        return None;
    }
    let catalog = PriceCatalog::load(cache_dir, false).await.ok()?;
    catalog.price(&preset.catalog_id, model, settings.ai_exchange_rate)
}

/// Local Windows OCR without any API key. Used by WeekPane's schedule image
/// import so reading a schedule screenshot never silently calls a paid model.
pub fn local_ocr_frame(path: &Path) -> Result<String, String> {
    screen::ocr_frame(path)
}

impl ProductionService {
    pub fn open(app: AppHandle, db_path: &Path, index: Arc<IndexService>) -> Result<Self, String> {
        let store = ProductionStore::open(db_path)?;
        let cache_dir = db_path
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join("production");
        std::fs::create_dir_all(&cache_dir).map_err(|error| error.to_string())?;
        let interrupted = store.recover_interrupted()?;
        for job in interrupted {
            let _ = app.emit("production-update", &job);
        }
        let facts = FactStore::open(db_path)?;
        let history = HistoryStore::open(db_path)?;
        Ok(Self {
            app,
            store,
            facts,
            history,
            index,
            cache_dir,
            jobs: Mutex::new(HashMap::new()),
            gate: Arc::new(Semaphore::new(1)),
        })
    }

    pub fn templates(&self) -> Vec<TemplateInfo> {
        builtin_templates()
    }

    fn visual_skills_root(&self) -> PathBuf {
        visual_skills::skills_root_for_cache(&self.cache_dir)
    }

    pub fn visual_skills(&self) -> Vec<VisualSkillInfo> {
        visual_skills::list(&self.visual_skills_root())
    }

    pub fn import_visual_skill(&self, source: &Path) -> Result<VisualSkillInfo, String> {
        visual_skills::import_dir(&self.visual_skills_root(), source)
    }

    pub fn open_visual_skills_dir(&self) -> Result<String, String> {
        let root = visual_skills::ensure_root(&self.visual_skills_root())?;
        #[cfg(target_os = "windows")]
        {
            std::process::Command::new("explorer.exe")
                .arg(&root)
                .spawn()
                .map_err(|error| error.to_string())?;
        }
        #[cfg(target_os = "macos")]
        {
            std::process::Command::new("open")
                .arg(&root)
                .spawn()
                .map_err(|error| error.to_string())?;
        }
        #[cfg(all(unix, not(target_os = "macos")))]
        {
            std::process::Command::new("xdg-open")
                .arg(&root)
                .spawn()
                .map_err(|error| error.to_string())?;
        }
        Ok(root.to_string_lossy().to_string())
    }

    /// Visual-only rerun for an existing note: prose is preserved, old visual
    /// blocks are replaced, and the previous file is backed up as a version.
    pub async fn rerun_visual(
        &self,
        root: &Path,
        input: VisualRerunInput,
    ) -> Result<VisualRerunResult, String> {
        let mode = visual_rerun::resolve_mode(&self.store, &input)?;
        let result = match mode {
            visual_rerun::VisualMode::Layout => {
                visual_rerun::run_layout(&self.store, root, &input).await?
            }
            visual_rerun::VisualMode::Legacy => {
                let ai = self.ai_config()?;
                let price =
                    resolve_price(&self.store, &self.cache_dir, &ai.provider, &ai.model).await;
                let cost = checkpoint::CostModel {
                    price,
                    asr_price_per_minute: 0.0,
                };
                visual_rerun::run(&self.store, &self.cache_dir, root, &input, &ai, &cost).await?
            }
        };
        let target = root.join(&result.note_rel_path);
        if let Err(error) = self.index.delta_wait(root, vec![target]) {
            log::warn!("index after visual rerun failed: {error}");
        }
        Ok(result)
    }

    /// Refresh embedded visual CSS without re-planning the note.
    pub fn refresh_visual_style(
        &self,
        root: &Path,
        input: VisualRerunInput,
    ) -> Result<VisualRerunResult, String> {
        let result = visual_rerun::refresh_style(root, &input)?;
        if result.changed {
            let target = root.join(&result.note_rel_path);
            if let Err(error) = self.index.delta_wait(root, vec![target]) {
                log::warn!("index after visual style refresh failed: {error}");
            }
        }
        Ok(result)
    }

    pub fn prompts(&self) -> Result<Vec<PromptEntry>, String> {
        let mut items = builtin_prompts();
        items.extend(self.store.list_prompts()?);
        Ok(items)
    }

    pub fn save_prompt(&self, entry: PromptEntry) -> Result<PromptEntry, String> {
        self.store.save_prompt(&entry)
    }

    pub fn delete_prompt(&self, id: &str) -> Result<(), String> {
        self.store.delete_prompt(id)
    }

    pub fn prompt_versions(&self, prompt_id: &str) -> Result<Vec<PromptVersion>, String> {
        self.store.list_prompt_versions(prompt_id)
    }

    pub fn prompt_version(&self, prompt_id: &str, version: i64) -> Result<PromptVersion, String> {
        self.store.prompt_version(prompt_id, version)
    }

    pub fn restore_prompt_version(
        &self,
        prompt_id: &str,
        version: i64,
    ) -> Result<PromptEntry, String> {
        self.store.restore_prompt_version(prompt_id, version)
    }

    pub fn model_prices(&self) -> Result<Vec<ModelPrice>, String> {
        self.store.list_model_prices(None)
    }

    pub fn set_model_price(
        &self,
        provider: &str,
        model: &str,
        input_cny: f64,
        output_cny: f64,
    ) -> Result<ModelPrice, String> {
        self.store
            .set_model_price(provider, model, input_cny, output_cny)
    }

    pub fn delete_model_price(&self, provider: &str, model: &str) -> Result<(), String> {
        self.store.delete_model_price(provider, model)
    }

    pub fn settings(&self) -> ProductionSettings {
        self.store.settings()
    }

    /// OCR one screen frame with the configured vision endpoint. Exposed as a
    /// command for diagnostics and reused by the operation `screen` step.
    pub async fn screen_ocr(&self, path: &Path, model: Option<&str>) -> Result<String, String> {
        screen::ocr_image(&self.store, path, &CancellationToken::new(), model).await
    }

    /// AI config for interactive features (note chat). Unlike the production
    /// pipeline this does not create a job, cost ledger or checkpoint; callers
    /// get the user's current provider/model and are responsible for their own
    /// small usage accounting.
    pub fn chat_ai_config(&self) -> Result<clients::AiConfig, String> {
        let settings = self.store.settings();
        let key = self.store.ai_key(&settings.ai_provider);
        if key.trim().is_empty()
            && settings.ai_provider != "ollama"
            && settings.ai_provider != "lmstudio"
        {
            return Err("还没有配置 AI API Key".into());
        }
        if settings.ai_protocol != "openai" {
            return Err(format!(
                "问笔记需要 OpenAI 兼容协议（DeepSeek 属于这一类），当前协议是 {}；请在设置里切回 DeepSeek/OpenAI 兼容模型",
                settings.ai_protocol
            ));
        }
        Ok(clients::AiConfig {
            provider: settings.ai_provider.clone(),
            protocol: settings.ai_protocol,
            base_url: settings.ai_base_url,
            model: settings.ai_model,
            api_key: if key.is_empty() { "local".into() } else { key },
            retries: settings.retries,
        })
    }

    /// The configured production model, without the interactive-chat
    /// OpenAI-only restriction. Used by small pre-job classifiers that must
    /// work with the same provider/protocol as the production pipeline.
    pub(crate) fn ai_config(&self) -> Result<clients::AiConfig, String> {
        let settings = self.store.settings();
        let key = self.store.ai_key(&settings.ai_provider);
        if key.trim().is_empty()
            && settings.ai_provider != "ollama"
            && settings.ai_provider != "lmstudio"
        {
            return Err("还没有配置 AI API Key".into());
        }
        Ok(clients::AiConfig {
            provider: settings.ai_provider.clone(),
            protocol: settings.ai_protocol.clone(),
            base_url: settings.ai_base_url.clone(),
            model: settings.ai_model.clone(),
            api_key: if key.is_empty() { "local".into() } else { key },
            retries: settings.retries,
        })
    }

    /// API key for the optional note-chat hybrid retrieval channel. It is
    /// separate from the chat model key: embeddings/rerank providers (for
    /// example SiliconFlow) do not share DeepSeek's credentials.
    pub fn rag_api_key(&self) -> String {
        self.store
            .get_setting("production.rag.api_key")
            .ok()
            .flatten()
            .unwrap_or_default()
    }

    pub(crate) fn store(&self) -> &ProductionStore {
        &self.store
    }

    pub fn facts_for_note(&self, note_id: &str, run_id: &str) -> Result<Vec<Fact>, String> {
        let mut facts = self.facts.facts_for_note(note_id, run_id)?;
        self.history.attach_citation_counts(&mut facts)?;
        Ok(facts)
    }

    pub fn fact_count_for_note(&self, note_id: &str) -> Result<usize, String> {
        self.facts.fact_count_for_note(note_id)
    }

    pub fn list_facts(&self, status: &str, query: &str, limit: usize) -> Result<Vec<Fact>, String> {
        let mut facts = self.facts.list_facts(status, query, limit)?;
        self.history.attach_citation_counts(&mut facts)?;
        Ok(facts)
    }

    pub fn get_fact(&self, id: &str) -> Result<Option<Fact>, String> {
        self.facts.get_fact(id)
    }

    pub fn history(&self) -> &HistoryStore {
        &self.history
    }

    pub fn merge_fact(&self, target_id: &str, source_id: &str) -> Result<Fact, String> {
        self.facts.merge(target_id, source_id)
    }

    pub fn split_fact(&self, id: &str, children: &[String]) -> Result<FactSplit, String> {
        self.facts.split(id, children)
    }

    pub fn fact_split(&self, id: &str) -> Result<Option<FactSplit>, String> {
        self.facts.split_for_fact(id)
    }

    pub fn undo_fact_split(&self, split_id: &str) -> Result<FactSplit, String> {
        self.facts.undo_split(split_id)
    }

    pub fn get_fact_required(&self, id: &str) -> Result<Fact, String> {
        let mut fact = self
            .facts
            .get_fact(id)?
            .ok_or_else(|| "事实不存在".to_string())?;
        let mut one = vec![fact];
        self.history.attach_citation_counts(&mut one)?;
        fact = one.remove(0);
        Ok(fact)
    }

    pub fn set_fact_domain(&self, id: &str, domain: &str) -> Result<Fact, String> {
        let mut fact = self.facts.set_domain(id, domain)?;
        let mut one = vec![fact];
        self.history.attach_citation_counts(&mut one)?;
        fact = one.remove(0);
        Ok(fact)
    }

    pub fn fact_checks(&self, id: &str, limit: usize) -> Result<Vec<FactCheck>, String> {
        self.facts.checks_for_fact(id, limit)
    }

    pub fn list_fact_merges(&self, limit: usize) -> Result<Vec<FactMerge>, String> {
        self.facts.list_merges(limit)
    }

    pub fn undo_fact_merge(&self, id: &str) -> Result<Fact, String> {
        self.facts.undo_merge(id)
    }

    pub fn conflict_resolutions(&self) -> Result<Vec<FactConflictResolution>, String> {
        self.facts.list_conflict_resolutions()
    }

    pub fn save_conflict_resolution(
        &self,
        input: &ConflictResolutionInput,
    ) -> Result<FactConflictResolution, String> {
        self.facts.save_conflict_resolution(input)
    }

    pub fn fact_reviews(&self) -> Result<Vec<FactReview>, String> {
        self.facts.list_reviews()
    }

    pub fn set_fact_review(
        &self,
        fact_id: &str,
        status: &str,
        note: &str,
    ) -> Result<Option<FactReview>, String> {
        self.facts.set_review(fact_id, status, note)
    }

    pub async fn verify_fact(&self, id: &str) -> Result<Fact, String> {
        let fact = self
            .facts
            .get_fact(id)?
            .ok_or_else(|| "事实不存在".to_string())?;
        let settings = self.store.settings();
        let key = self.store.ai_key(&settings.ai_provider);
        if key.is_empty() && settings.ai_provider != "ollama" && settings.ai_provider != "lmstudio"
        {
            return Err("还没有配置 AI API Key".into());
        }
        let search_key = self
            .store
            .get_setting("production.search.api_key")
            .ok()
            .flatten()
            .unwrap_or_default();
        let search_key = if search_key.trim().is_empty() && settings.search_provider == "deepseek" {
            self.store.ai_key("deepseek")
        } else {
            search_key
        };
        if search_key.trim().is_empty() {
            return Err("还没有配置联网检索 Key".into());
        }
        let ai = clients::AiConfig {
            provider: settings.ai_provider.clone(),
            protocol: settings.ai_protocol.clone(),
            base_url: settings.ai_base_url.clone(),
            model: settings.ai_model.clone(),
            api_key: if key.is_empty() { "local".into() } else { key },
            retries: settings.retries,
        };
        let search = clients::SearchConfig {
            provider: settings.search_provider.clone(),
            api_key: search_key,
        };
        let price = resolve_price(
            &self.store,
            &self.cache_dir,
            &settings.ai_provider,
            &settings.ai_model,
        )
        .await;
        let cost = checkpoint::CostModel {
            price,
            asr_price_per_minute: 0.0,
        };
        let mut usage = Usage {
            currency: "CNY".into(),
            provider_currency: "USD".into(),
            ..Usage::default()
        };
        let token = CancellationToken::new();
        trace::verify_fact(
            &self.store,
            &self.facts,
            &fact.id,
            &fact.text,
            &fact.queries,
            &ai,
            &search,
            5,
            &mut usage,
            &cost,
            &token,
        )
        .await?;
        self.facts
            .get_fact(&fact.id)?
            .ok_or_else(|| "事实核验后读取失败".to_string())
    }

    /// Experimental: run the isolated trace agent on one note and return the
    /// full trajectory. It writes facts/evidence only; the note body is never
    /// touched and no production job is created.
    pub async fn trace_agent_probe(
        &self,
        input: TraceAgentInput,
    ) -> Result<trace_agent::TraceAgentReport, String> {
        let note_id = input.note_id.trim();
        if note_id.is_empty() {
            return Err("缺少笔记 id".into());
        }
        let body = input.body.trim();
        if body.is_empty() {
            return Err("笔记正文为空，无法溯源".into());
        }
        let title = if input.title.trim().is_empty() {
            "笔记溯源".to_string()
        } else {
            input.title.trim().to_string()
        };
        let settings = self.store.settings();
        let key = self.store.ai_key(&settings.ai_provider);
        if key.is_empty() && settings.ai_provider != "ollama" && settings.ai_provider != "lmstudio"
        {
            return Err("还没有配置 AI API Key".into());
        }
        let search_key = self
            .store
            .get_setting("production.search.api_key")
            .ok()
            .flatten()
            .unwrap_or_default();
        let search_key = if search_key.trim().is_empty() && settings.search_provider == "deepseek" {
            self.store.ai_key("deepseek")
        } else {
            search_key
        };
        if search_key.trim().is_empty() {
            return Err("还没有配置联网检索 Key".into());
        }
        let ai = clients::AiConfig {
            provider: settings.ai_provider.clone(),
            protocol: settings.ai_protocol.clone(),
            base_url: settings.ai_base_url.clone(),
            model: settings.ai_model.clone(),
            api_key: if key.is_empty() { "local".into() } else { key },
            retries: settings.retries,
        };
        let search = clients::SearchConfig {
            provider: settings.search_provider.clone(),
            api_key: search_key,
        };
        let price = resolve_price(
            &self.store,
            &self.cache_dir,
            &settings.ai_provider,
            &settings.ai_model,
        )
        .await;
        let cost = checkpoint::CostModel {
            price,
            asr_price_per_minute: 0.0,
        };
        let mut usage = Usage {
            currency: "CNY".into(),
            provider_currency: "USD".into(),
            ..Usage::default()
        };
        let token = CancellationToken::new();
        let fixed_claims: Vec<String> = input
            .claims
            .iter()
            .map(|claim| claim.trim().to_string())
            .filter(|claim| !claim.is_empty())
            .collect();
        let options = if fixed_claims.is_empty() {
            trace_agent::TraceAgentOptions {
                max_rounds: input.max_rounds.unwrap_or(14).clamp(4, 30) as usize,
                max_claims: input.max_claims.unwrap_or(8).clamp(1, 12) as usize,
                ..trace_agent::TraceAgentOptions::default()
            }
        } else {
            let count = fixed_claims.len();
            trace_agent::TraceAgentOptions {
                max_rounds: (count * 3).clamp(8, 60),
                max_claims: count.clamp(1, 30),
                max_searches: (count * 2).clamp(6, 30),
                max_fetches: count.clamp(4, 16),
            }
        };
        let run_id = format!("trace-agent-{}", store::now_ms());
        trace_agent::run(
            &self.facts,
            note_id,
            &run_id,
            &title,
            body,
            &ai,
            &search,
            &options,
            if fixed_claims.is_empty() {
                None
            } else {
                Some(fixed_claims.as_slice())
            },
            input.ignore_facts,
            &mut usage,
            &cost,
            &token,
        )
        .await
    }

    /// Minimal provenance: find where note sentences come from. Writes only
    /// note_citations; never facts, verdicts or note text.
    pub async fn cite_note(&self, input: CiteNoteInput) -> Result<CiteReport, String> {
        let note_id = input.note_id.trim();
        if note_id.is_empty() {
            return Err("缺少笔记 id".into());
        }
        let body = input.body.trim();
        if body.is_empty() {
            return Err("笔记正文为空".into());
        }
        let title = if input.title.trim().is_empty() {
            "笔记出处".to_string()
        } else {
            input.title.trim().to_string()
        };
        let options = cite_agent::CiteAgentOptions {
            max_rounds: 12,
            max_citations: input.max_citations.unwrap_or(6).clamp(1, 12) as usize,
        };
        // AI-note output carries a machine-readable claims block. Attach it
        // deterministically and skip the model/tool loop (and the API key).
        if let Some(report) = cite_agent::run_claims_block(&self.history, note_id, body, &options)?
        {
            return Ok(report);
        }
        let settings = self.store.settings();
        let key = self.store.ai_key(&settings.ai_provider);
        if key.is_empty() && settings.ai_provider != "ollama" && settings.ai_provider != "lmstudio"
        {
            return Err("还没有配置 AI API Key".into());
        }
        let ai = clients::AiConfig {
            provider: settings.ai_provider.clone(),
            protocol: settings.ai_protocol.clone(),
            base_url: settings.ai_base_url.clone(),
            model: settings.ai_model.clone(),
            api_key: if key.is_empty() { "local".into() } else { key },
            retries: settings.retries,
        };
        let price = resolve_price(
            &self.store,
            &self.cache_dir,
            &settings.ai_provider,
            &settings.ai_model,
        )
        .await;
        let cost = checkpoint::CostModel {
            price,
            asr_price_per_minute: 0.0,
        };
        let mut usage = Usage {
            currency: "CNY".into(),
            provider_currency: "USD".into(),
            ..Usage::default()
        };
        let token = CancellationToken::new();
        cite_agent::run(
            &self.history,
            note_id,
            &title,
            body,
            &ai,
            &options,
            &mut usage,
            &cost,
            &token,
        )
        .await
    }

    pub fn note_citations(&self, note_id: &str) -> Result<Vec<NoteCitation>, String> {
        self.history.note_citations(note_id)
    }

    pub fn all_note_citations(&self, limit: usize) -> Result<Vec<NoteCitation>, String> {
        self.history.all_note_citations(limit)
    }

    /// Fetch a candidate URL and extract the matching passage with the model.
    /// The quote is only written after a verbatim substring check.
    pub async fn fill_citation_original(&self, id: &str) -> Result<FillOriginalReport, String> {
        let settings = self.store.settings();
        let key = self.store.ai_key(&settings.ai_provider);
        if key.is_empty() && settings.ai_provider != "ollama" && settings.ai_provider != "lmstudio"
        {
            return Err("还没有配置 AI API Key".into());
        }
        let ai = clients::AiConfig {
            provider: settings.ai_provider.clone(),
            protocol: settings.ai_protocol.clone(),
            base_url: settings.ai_base_url.clone(),
            model: settings.ai_model.clone(),
            api_key: if key.is_empty() { "local".into() } else { key },
            retries: settings.retries,
        };
        let mut search_key = self
            .store
            .get_setting("production.search.api_key")
            .ok()
            .flatten()
            .unwrap_or_default();
        if search_key.trim().is_empty() && settings.search_provider == "deepseek" {
            search_key = self.store.ai_key("deepseek");
        }
        let search = if search_key.trim().is_empty() {
            None
        } else {
            Some(clients::SearchConfig {
                provider: settings.search_provider.clone(),
                api_key: search_key,
            })
        };
        let price = resolve_price(
            &self.store,
            &self.cache_dir,
            &settings.ai_provider,
            &settings.ai_model,
        )
        .await;
        let cost = checkpoint::CostModel {
            price,
            asr_price_per_minute: 0.0,
        };
        let token = CancellationToken::new();
        cite_agent::fill_original(&self.history, id, &ai, search.as_ref(), &cost, &token).await
    }

    pub fn delete_note_citation(&self, id: &str) -> Result<(), String> {
        self.history.delete_note_citation(id)
    }

    pub fn set_note_citation_original(
        &self,
        id: &str,
        text: &str,
        url: Option<&str>,
    ) -> Result<NoteCitation, String> {
        self.history.set_note_citation_original(id, text, url)
    }

    pub fn add_note_citation(&self, input: NoteCitationInput) -> Result<NoteCitation, String> {
        self.history.add_note_citation(input)
    }

    /// 历史事实的按需自动史料入库。AI 可选：没有 Key 时仍可用逐字重合兜底。
    pub async fn ingest_fact_history(
        &self,
        id: &str,
        force: bool,
    ) -> Result<HistoryIngestReport, String> {
        let fact = self.get_fact_required(id)?;
        if fact.domain != "history" {
            return Err("只有历史事实才走史料溯源；请先把事实归到历史事实".into());
        }
        let settings = self.store.settings();
        let key = self.store.ai_key(&settings.ai_provider);
        let ai = if key.is_empty()
            && settings.ai_provider != "ollama"
            && settings.ai_provider != "lmstudio"
        {
            None
        } else {
            Some(clients::AiConfig {
                provider: settings.ai_provider.clone(),
                protocol: settings.ai_protocol.clone(),
                base_url: settings.ai_base_url.clone(),
                model: settings.ai_model.clone(),
                api_key: if key.is_empty() { "local".into() } else { key },
                retries: settings.retries,
            })
        };
        let price = resolve_price(
            &self.store,
            &self.cache_dir,
            &settings.ai_provider,
            &settings.ai_model,
        )
        .await;
        let cost = checkpoint::CostModel {
            price,
            asr_price_per_minute: 0.0,
        };
        let mut usage = Usage {
            currency: "CNY".into(),
            provider_currency: "USD".into(),
            ..Usage::default()
        };
        let token = CancellationToken::new();
        let context = if fact.mentions.is_empty() {
            fact.text.clone()
        } else {
            format!(
                "{}\n{}",
                fact.text,
                fact.mentions
                    .iter()
                    .take(3)
                    .map(|mention| mention.quote.clone())
                    .collect::<Vec<_>>()
                    .join("\n")
            )
        };
        let ctext_key = self
            .store
            .get_setting("production.history.ctext_api_key")
            .ok()
            .flatten()
            .unwrap_or_default();
        history_ingest::ingest_fact_history(
            &self.store,
            &self.facts,
            &self.history,
            &fact.id,
            &fact.text,
            &fact.queries,
            &context,
            &ctext_key,
            ai.as_ref(),
            &mut usage,
            &cost,
            &token,
            force,
            2,
        )
        .await
    }

    /// 用户从候选页面复制原文后补录。候选元数据预填，用户只粘贴原文。
    pub async fn import_history_candidate(
        &self,
        candidate_id: &str,
        text: &str,
    ) -> Result<HistoryCandidate, String> {
        let candidate = self
            .history
            .candidate_by_id(candidate_id)?
            .ok_or_else(|| "候选不存在".to_string())?;
        let fact = self.get_fact_required(&candidate.fact_id)?;
        if fact.domain != "history" {
            return Err("这条事实不是历史事实，不能补录史料".into());
        }
        let settings = self.store.settings();
        let key = self.store.ai_key(&settings.ai_provider);
        let ai = if key.is_empty()
            && settings.ai_provider != "ollama"
            && settings.ai_provider != "lmstudio"
        {
            None
        } else {
            Some(clients::AiConfig {
                provider: settings.ai_provider.clone(),
                protocol: settings.ai_protocol.clone(),
                base_url: settings.ai_base_url.clone(),
                model: settings.ai_model.clone(),
                api_key: if key.is_empty() { "local".into() } else { key },
                retries: settings.retries,
            })
        };
        let price = resolve_price(
            &self.store,
            &self.cache_dir,
            &settings.ai_provider,
            &settings.ai_model,
        )
        .await;
        let cost = checkpoint::CostModel {
            price,
            asr_price_per_minute: 0.0,
        };
        let mut usage = Usage {
            currency: "CNY".into(),
            provider_currency: "USD".into(),
            ..Usage::default()
        };
        let token = CancellationToken::new();
        history_ingest::import_pasted_candidate(
            &self.store,
            &self.facts,
            &self.history,
            &fact.id,
            &fact.text,
            &candidate,
            text,
            ai.as_ref(),
            &mut usage,
            &cost,
            &token,
        )
        .await
    }

    pub fn auto_settings(&self) -> AutoSettings {
        let settings = self.store.settings();
        let summary = self.store.usage_summary().unwrap_or_default();
        AutoSettings {
            enabled: self
                .store
                .get_setting("production.auto.enabled")
                .ok()
                .flatten()
                .map(|value| value == "1" || value.eq_ignore_ascii_case("true"))
                .unwrap_or(true),
            pause_on_budget: self
                .store
                .get_setting("production.auto.pause_on_budget")
                .ok()
                .flatten()
                .map(|value| value == "1" || value.eq_ignore_ascii_case("true"))
                .unwrap_or(true),
            max_per_check: self
                .store
                .get_setting("production.auto.max_per_check")
                .ok()
                .flatten()
                .and_then(|value| value.parse::<u32>().ok())
                .unwrap_or(3)
                .clamp(1, 10),
            max_per_day: self
                .store
                .get_setting("production.auto.max_per_day")
                .ok()
                .flatten()
                .and_then(|value| value.parse::<u32>().ok())
                .unwrap_or(50)
                .clamp(1, 50),
            default_interval_minutes: self
                .store
                .get_setting("production.auto.default_interval")
                .ok()
                .flatten()
                .and_then(|value| value.parse::<u32>().ok())
                .unwrap_or(30)
                .clamp(10, 24 * 60),
            close_to_tray: self
                .store
                .get_setting("production.auto.close_to_tray")
                .ok()
                .flatten()
                .map(|value| value == "1")
                .unwrap_or(false),
            autostart: self
                .store
                .get_setting("production.auto.autostart")
                .ok()
                .flatten()
                .map(|value| value == "1")
                .unwrap_or(false),
            monthly_spend_cny: summary
                .get("spendCny")
                .and_then(serde_json::Value::as_f64)
                .unwrap_or(0.0),
            monthly_budget_cny: settings.monthly_budget_cny,
            bili_logged_in: settings.bili_logged_in,
        }
    }

    /// Dependencies that must be healthy before starting audio jobs. Returning
    /// them once — instead of letting every video fail in the pipeline — is
    /// what turns a burst of eleven errors into one actionable blocker.
    pub(crate) fn processing_blockers(&self) -> (String, Vec<AutoBlocker>) {
        let settings = self.store.settings();
        let auto = self.auto_settings();
        let mut blockers = Vec::new();
        let ffmpeg_path = match media::resolve_and_store(&self.store) {
            Ok(path) => path,
            Err(error) => {
                blockers.push(AutoBlocker {
                    kind: "ffmpeg".into(),
                    message: error,
                    action: "安装 ffmpeg，或在「设置 → 制作」填写 ffmpeg.exe 路径".into(),
                });
                String::new()
            }
        };
        let provider_local = providers::preset_by_id(&settings.ai_provider)
            .map(|preset| preset.local)
            .unwrap_or(false);
        if !settings.has_ai_key && !provider_local {
            blockers.push(AutoBlocker {
                kind: "ai".into(),
                message: "还没有配置 AI API Key，自动制作会在生成笔记时失败".into(),
                action: "在「设置 → 制作 → AI 模型」填写 Key".into(),
            });
        }
        if !settings.has_asr_key {
            blockers.push(AutoBlocker {
                kind: "asr".into(),
                message: "还没有配置语音识别 API Key，B站视频无法转写".into(),
                action: "在「设置 → 制作 → 语音识别」填写 Key".into(),
            });
        }
        if !settings.bili_logged_in {
            blockers.push(AutoBlocker {
                kind: "bili".into(),
                message: "B站还没有登录，无法读取 UP 更新或下载音频".into(),
                action: "在「UP 订阅」页扫码登录".into(),
            });
        }
        if auto.pause_on_budget
            && auto.monthly_budget_cny > 0.0
            && auto.monthly_spend_cny >= auto.monthly_budget_cny
        {
            blockers.push(AutoBlocker {
                kind: "budget".into(),
                message: format!(
                    "本月预算已用完（已花 ¥{:.2} / 预算 ¥{:.2}）",
                    auto.monthly_spend_cny, auto.monthly_budget_cny
                ),
                action: "提高预算，或关闭「预算用完时暂停」".into(),
            });
        }
        (ffmpeg_path, blockers)
    }

    pub fn auto_health(&self, root: &Path) -> Result<AutoHealth, String> {
        let vault = root.to_string_lossy().to_string();
        let (ffmpeg_path, blockers) = self.processing_blockers();
        let auto = self.auto_settings();
        let today_start = store::start_of_today_ms();
        let (today_done, today_failed, last_success_at) =
            self.store.auto_stats(&vault, today_start)?;
        Ok(AutoHealth {
            enabled: auto.enabled,
            ready: blockers.is_empty(),
            discovery_ready: auto.bili_logged_in,
            blockers,
            ffmpeg_path,
            pending: self.store.count_seen(&vault, &["pending"])?,
            queued: self.store.count_seen(&vault, &["queued"])?,
            retrying: self.store.count_seen(&vault, &["failed"])?,
            blocked: self.store.count_seen(&vault, &["blocked"])?,
            today_done,
            today_failed,
            last_success_at,
            next_retry_at: self.store.min_auto_retry_at(&vault)?,
            checked_at: store::now_ms(),
            today_start,
        })
    }

    pub fn save_auto_settings(&self, input: &SaveAutoSettings) -> Result<AutoSettings, String> {
        let pairs = [
            (
                "production.auto.enabled",
                input.enabled.map(|value| {
                    if value {
                        "1".to_string()
                    } else {
                        "0".to_string()
                    }
                }),
            ),
            (
                "production.auto.pause_on_budget",
                input.pause_on_budget.map(|value| {
                    if value {
                        "1".to_string()
                    } else {
                        "0".to_string()
                    }
                }),
            ),
            (
                "production.auto.max_per_check",
                input
                    .max_per_check
                    .map(|value| value.clamp(1, 10).to_string()),
            ),
            (
                "production.auto.max_per_day",
                input
                    .max_per_day
                    .map(|value| value.clamp(1, 50).to_string()),
            ),
            (
                "production.auto.default_interval",
                input
                    .default_interval_minutes
                    .map(|value| value.clamp(10, 24 * 60).to_string()),
            ),
            (
                "production.auto.close_to_tray",
                input.close_to_tray.map(|value| {
                    if value {
                        "1".to_string()
                    } else {
                        "0".to_string()
                    }
                }),
            ),
            (
                "production.auto.autostart",
                input.autostart.map(|value| {
                    if value {
                        "1".to_string()
                    } else {
                        "0".to_string()
                    }
                }),
            ),
        ];
        for (key, value) in pairs {
            if let Some(value) = value {
                self.store.set_setting(key, &value)?;
            }
        }
        Ok(self.auto_settings())
    }

    pub fn save_settings(&self, input: &SaveSettings) -> Result<ProductionSettings, String> {
        self.store.save_settings(input)?;
        Ok(self.store.settings())
    }

    pub fn bind_legacy_vault(&self, root: &Path) -> Result<usize, String> {
        self.store.bind_legacy_jobs(&root.to_string_lossy())
    }

    pub fn list(&self, root: &Path) -> Result<Vec<Job>, String> {
        self.store
            .list_jobs_for_vault(100, Some(&root.to_string_lossy()))
    }

    pub fn detail(&self, id: &str) -> Result<Option<JobDetail>, String> {
        let Some(job) = self.store.get_job(id)? else {
            return Ok(None);
        };
        let logs = self.store.logs(id)?;
        let config = self.store.job_config(id).ok().flatten();
        let settings = self.store.settings();
        let cost = job_cost(
            &job,
            config.as_ref(),
            settings.asr_price_per_minute,
            &settings.asr_engine,
        );
        Ok(Some(JobDetail { job, logs, cost }))
    }

    pub fn run_graph(&self, id: &str) -> Result<RunGraph, String> {
        self.store.run_graph(id)
    }

    /// One poll for the live run page: job + graph + only the logs newer than
    /// the caller's cursor. Keeps the 800ms refresh from re-sending history.
    pub fn run_snapshot(&self, id: &str, after_log_id: i64) -> Result<serde_json::Value, String> {
        let job = self
            .store
            .get_job(id)?
            .ok_or_else(|| "任务不存在".to_string())?;
        let graph = self.store.run_graph(id)?;
        let logs = self.store.logs_after(id, after_log_id, 500)?;
        let last_log_id = logs.last().map(|log| log.id).unwrap_or(after_log_id);
        Ok(serde_json::json!({
            "job": job,
            "graph": graph,
            "logs": logs,
            "lastLogId": last_log_id,
        }))
    }

    /// Read a text artifact for the run inspector. Binary artifacts are
    /// reported by size only; the UI offers the path instead.
    pub fn artifact_text(&self, id: i64) -> Result<String, String> {
        let Some(path) = self.store.artifact_path(id)? else {
            return Err("产物不存在".into());
        };
        let metadata = std::fs::metadata(&path).map_err(|error| error.to_string())?;
        if metadata.len() > 4 * 1024 * 1024 {
            return Err(format!(
                "产物 {:.1} MB，超过预览上限",
                metadata.len() as f64 / 1024.0 / 1024.0
            ));
        }
        let bytes = std::fs::read(&path).map_err(|error| error.to_string())?;
        Ok(String::from_utf8_lossy(&bytes).into_owned())
    }

    /// Trace an existing note without re-generating or publishing its body.
    /// The synthetic text source carries the current Markdown; the job is
    /// explicitly bound to the existing note id/path for facts and the UI.
    pub fn start_trace_note(&self, root: &Path, input: TraceNoteInput) -> Result<Job, String> {
        let note_id = input.note_id.trim();
        if note_id.is_empty() {
            return Err("缺少笔记 id".into());
        }
        let body = input.body.trim();
        if body.is_empty() {
            return Err("笔记正文为空，无法溯源".into());
        }
        let title = if input.title.trim().is_empty() {
            "笔记溯源".into()
        } else {
            input.title.trim().to_string()
        };
        let request = StartJobRequest {
            template_id: "note-trace".into(),
            title,
            source: SourceSpec {
                kind: "text".into(),
                text: body.to_string(),
                ..SourceSpec::default()
            },
            options: JobOptions {
                trace_note_id: note_id.to_string(),
                trace_note_path: input.note_path.trim().to_string(),
                trace_claims: input.trace_claims.unwrap_or(10).clamp(3, 20),
                trace_max: input.trace_max.unwrap_or(5).clamp(1, 10),
                fields: Vec::new(),
                ..JobOptions::default()
            },
        };
        self.start(root, request)
    }

    pub fn start(&self, root: &Path, mut request: StartJobRequest) -> Result<Job, String> {
        let mode = request.options.note_mode.trim().to_ascii_lowercase();
        request.options.note_mode = match mode.as_str() {
            "" | "analysis" => "analysis".into(),
            "operation" => "operation".into(),
            other => return Err(format!("未知笔记形态：{other}")),
        };
        if request.options.note_mode == "operation"
            && !matches!(request.template_id.as_str(), "video-note" | "text-note")
        {
            return Err("操作稿目前只支持视频笔记和文稿笔记".into());
        }
        if let Some(defaults) = engine_mode::resolve(&request.template_id).map(|mode| mode.defaults)
        {
            if let Some(note_mode) = defaults.note_mode {
                request.options.note_mode = note_mode.into();
            }
            if let Some(prompt) = defaults.prompt {
                request.options.prompt = prompt.into();
            }
            if let Some(screen_reader) = defaults.screen_reader {
                // A text source has no frames; let it skip the mode's vision
                // default instead of failing the whole request.
                if request.source.kind != "text" {
                    request.options.screen_reader = screen_reader.into();
                }
            }
        }
        let screen_reader = request.options.screen_reader.trim().to_ascii_lowercase();
        request.options.screen_reader = match screen_reader.as_str() {
            "" | "off" => "off".into(),
            "vision" => {
                if request.source.kind == "text" {
                    return Err("文本来源没有画面，不能启用画面识别".into());
                }
                "vision".into()
            }
            other => return Err(format!("未知画面识别方式：{other}")),
        };
        request.options.extra_terms = request
            .options
            .extra_terms
            .into_iter()
            .map(|item| item.trim().to_string())
            .filter(|item| !item.is_empty())
            .collect();
        if request.options.extra_terms.len() > 50 {
            return Err("补充术语最多 50 条".into());
        }
        if request
            .options
            .extra_terms
            .iter()
            .any(|item| item.chars().count() > 120)
        {
            return Err("每条补充术语最多 120 字".into());
        }
        if request.options.source_notes.chars().count() > 20_000 {
            return Err("补充链接/文案最多 20,000 字".into());
        }
        request.options.visual_skill = request.options.visual_skill.trim().to_string();
        if !request.options.visual_skill.is_empty()
            && !visual_skills::valid_skill_id(&request.options.visual_skill)
        {
            return Err("视觉 Skill id 无效".into());
        }
        let template = templates::template(&request.template_id)
            .ok_or_else(|| format!("未知模板：{}", request.template_id))?;
        if !template
            .sources
            .iter()
            .any(|source| source == &request.source.kind)
        {
            return Err(format!("模板「{}」不支持这个来源", template.name));
        }
        if request.source.kind == "text" && request.source.text.trim().is_empty() {
            return Err("文稿为空".into());
        }
        if request.source.kind == "file" && request.source.path.trim().is_empty() {
            return Err("还没有选择本地文件".into());
        }
        if request.source.kind == "bili" && request.source.url.trim().is_empty() {
            return Err("还没有粘贴 B 站链接".into());
        }
        if request.source.kind == "favorites" && request.source.videos.is_empty() {
            return Err("还没有选择收藏视频".into());
        }

        let job = self.store.create_job(root, request, &template)?;
        let token = CancellationToken::new();
        if let Ok(mut jobs) = self.jobs.lock() {
            jobs.insert(job.id.clone(), token.clone());
        }
        let service = ProductionServiceHandle {
            app: self.app.clone(),
            store: self.store.clone(),
            facts: self.facts.clone(),
            history: self.history.clone(),
            index: self.index.clone(),
            cache_dir: self.cache_dir.clone(),
            gate: self.gate.clone(),
        };
        let root = root.to_path_buf();
        let id = job.id.clone();
        tauri::async_runtime::spawn(async move {
            service.run(root, id, token).await;
        });
        Ok(job)
    }

    pub fn cancel(&self, id: &str) -> Result<(), String> {
        if let Ok(jobs) = self.jobs.lock() {
            if let Some(token) = jobs.get(id) {
                token.cancel();
            }
        }
        self.store.request_cancel(id)
    }

    pub fn resume_info(&self, root: &Path, id: &str) -> Result<ResumeInfo, String> {
        let Some(job) = self.store.get_job(id)? else {
            return Err("任务不存在".into());
        };
        let checkpoints = self.store.list_checkpoints(id)?;
        let config = self.store.job_config(id)?;
        let config_ready = config.is_some();
        let current = self.store.settings();
        let config_changed = config
            .as_ref()
            .map(|item| {
                item.provider != current.ai_provider
                    || item.model != current.ai_model
                    || item.base_url != current.ai_base_url
                    || item.default_prompt != current.default_prompt
            })
            .unwrap_or(false);
        let vault_matches = !job.vault_path.is_empty() && same_vault(&job.vault_path, root);
        let published = crate::artifact::registry_for_note(root, &job.note_id)
            .map(|item| !item.note_rel_path.is_empty() && root.join(&item.note_rel_path).is_file())
            .unwrap_or(false);
        let mut saved_tokens = 0u64;
        let mut checkpoint_bytes = 0i64;
        let mut checkpoint_at = 0i64;
        let mut groups: std::collections::BTreeMap<String, (usize, u64)> =
            std::collections::BTreeMap::new();
        for row in &checkpoints {
            checkpoint_bytes += row.payload_bytes;
            checkpoint_at = checkpoint_at.max(row.updated_at);
            let usage: Usage = serde_json::from_str(&row.usage_json).unwrap_or_default();
            let tokens = usage.prompt_tokens + usage.completion_tokens;
            saved_tokens += tokens;
            let entry = groups.entry(row.step_key.clone()).or_insert((0, 0));
            entry.0 += 1;
            entry.1 += tokens;
        }
        let steps = groups
            .into_iter()
            .map(|(key, (units, tokens))| ResumeStepInfo {
                label: job
                    .steps
                    .iter()
                    .find(|step| step.key == key)
                    .map(|step| step.label.clone())
                    .unwrap_or_else(|| key.clone()),
                key,
                units,
                tokens,
            })
            .collect::<Vec<_>>();
        let status_ok = matches!(job.status.as_str(), "error" | "interrupted" | "cancelled");
        let reason = if !status_ok {
            "任务不是失败、中断或取消状态".to_string()
        } else if checkpoints.is_empty() {
            "还没有可复用的中间结果；只能重跑全部".to_string()
        } else if job.vault_path.is_empty() {
            "旧任务没有绑定笔记库，不能继续；可以重跑全部".to_string()
        } else if !vault_matches {
            "这个任务属于另一个笔记库，切换回原库后才能继续".to_string()
        } else if !config_ready {
            "旧任务没有执行配置快照；可以重跑全部".to_string()
        } else {
            "可以继续".to_string()
        };
        Ok(ResumeInfo {
            can_resume: status_ok && !checkpoints.is_empty() && vault_matches && config_ready,
            reason,
            checkpoint_count: checkpoints.len(),
            checkpoint_bytes,
            saved_tokens,
            steps,
            checkpoint_at,
            published,
            vault_matches,
            config_ready,
            config_changed,
        })
    }

    pub fn resume(&self, root: &Path, id: &str) -> Result<Job, String> {
        let info = self.resume_info(root, id)?;
        if !info.can_resume {
            return Err(info.reason);
        }
        let job = self.store.prepare_resume(id)?;
        let token = CancellationToken::new();
        if let Ok(mut jobs) = self.jobs.lock() {
            jobs.insert(job.id.clone(), token.clone());
        }
        self.spawn_run(root.to_path_buf(), job.id.clone(), token);
        Ok(job)
    }

    fn spawn_run(&self, root: std::path::PathBuf, job_id: String, token: CancellationToken) {
        let service = ProductionServiceHandle {
            app: self.app.clone(),
            store: self.store.clone(),
            facts: self.facts.clone(),
            history: self.history.clone(),
            index: self.index.clone(),
            cache_dir: self.cache_dir.clone(),
            gate: self.gate.clone(),
        };
        tauri::async_runtime::spawn(async move {
            service.run(root, job_id, token).await;
        });
    }

    pub fn retry(&self, root: &Path, id: &str) -> Result<Job, String> {
        self.retry_with_prompt(root, id, None)
    }

    /// Rerun a finished job, optionally replacing its stored prompt first so an
    /// old recipe can be reprocessed with the current default.
    pub fn retry_with_prompt(
        &self,
        root: &Path,
        id: &str,
        prompt: Option<&str>,
    ) -> Result<Job, String> {
        let Some(existing) = self.store.get_job(id)? else {
            return Err("任务不存在".into());
        };
        if !existing.vault_path.is_empty() && !same_vault(&existing.vault_path, root) {
            return Err("这个任务属于另一个笔记库，切换回原库后才能重跑".into());
        }
        if !matches!(
            existing.status.as_str(),
            "error" | "cancelled" | "interrupted" | "success"
        ) {
            return Err("任务当前状态不能重跑（可能正在运行）".into());
        }
        if let Some(prompt) = prompt.map(str::trim).filter(|value| !value.is_empty()) {
            let mut options = existing.options.clone();
            options.prompt = prompt.to_string();
            if engine_mode::resolve(&existing.template_id)
                .map(|mode| mode.capabilities.writing_recipe)
                .unwrap_or(false)
            {
                // `note_task` is the resolved writing brief, not the prompt name;
                // without refreshing it the rerun would keep the old recipe.
                let custom = self
                    .prompts()
                    .unwrap_or_default()
                    .into_iter()
                    .filter(|item| !item.builtin)
                    .collect::<Vec<_>>();
                options.note_task = prompts::prompt_system(prompt, &custom);
            }
            self.store.set_job_options(id, &options)?;
        }
        self.store.clear_checkpoints(id)?;
        publish::cleanup_temp(root, id);
        let job = self.store.reset_for_retry(root, id)?;
        let token = CancellationToken::new();
        if let Ok(mut jobs) = self.jobs.lock() {
            jobs.insert(job.id.clone(), token.clone());
        }
        self.spawn_run(root.to_path_buf(), job.id.clone(), token);
        Ok(job)
    }

    /// Retry an automatic job without user interaction. Resume from the
    /// checkpoint when possible; otherwise fall back to a full rerun. The
    /// note publisher is idempotent, so a duplicate run updates the same note.
    pub fn auto_retry(&self, root: &Path, id: &str) -> Result<Job, String> {
        let Some(existing) = self.store.get_job(id)? else {
            return Err("任务不存在".into());
        };
        if !existing.auto {
            return Err("不是自动任务".into());
        }
        if !matches!(existing.status.as_str(), "error" | "interrupted") {
            return Err(format!("自动任务当前状态不能重试：{}", existing.status));
        }
        if let Some(item) = crate::artifact::registry_for_note(root, &existing.note_id) {
            if !item.note_rel_path.is_empty() && root.join(&item.note_rel_path).is_file() {
                self.store.mark_job_published(id, &item.note_rel_path)?;
                self.store.mark_seen_result(id, "success", "", 0, false)?;
                return self.store.get_job(id)?.ok_or_else(|| "任务不存在".into());
            }
        }
        let info = self.resume_info(root, id)?;
        let job = if info.can_resume {
            let job = self.store.prepare_resume(id)?;
            let token = CancellationToken::new();
            if let Ok(mut jobs) = self.jobs.lock() {
                jobs.insert(job.id.clone(), token.clone());
            }
            self.spawn_run(root.to_path_buf(), job.id.clone(), token);
            job
        } else {
            self.store.clear_checkpoints(id)?;
            publish::cleanup_temp(root, id);
            let job = self.store.reset_for_retry(root, id)?;
            let token = CancellationToken::new();
            if let Ok(mut jobs) = self.jobs.lock() {
                jobs.insert(job.id.clone(), token.clone());
            }
            self.spawn_run(root.to_path_buf(), job.id.clone(), token);
            job
        };
        self.store.clear_retry_schedule(id)?;
        self.store.mark_seen_result(id, "queued", "", 0, false)?;
        Ok(job)
    }

    pub fn rename(&self, id: &str, title: &str) -> Result<Job, String> {
        let title = title.trim();
        if title.is_empty() {
            return Err("任务标题不能为空".into());
        }
        self.store.set_title(id, title)?;
        self.store.get_job(id)?.ok_or_else(|| "任务不存在".into())
    }

    pub async fn test_model(
        &self,
        provider_id: &str,
        base_url: &str,
        model: &str,
        api_key: &str,
    ) -> Result<TestModelResult, String> {
        let preset = providers::preset_by_id(provider_id)
            .ok_or_else(|| format!("未知 provider：{provider_id}"))?;
        let model = model.trim();
        if model.is_empty() {
            return Err("还没有选择模型".into());
        }
        let settings = self.store.settings();
        let key = if api_key.trim().is_empty() {
            self.store.ai_key(provider_id)
        } else {
            api_key.trim().to_string()
        };
        if key.is_empty() && !preset.local {
            return Err("还没有配置 API Key".into());
        }
        let base = if base_url.trim().is_empty() {
            if provider_id == settings.ai_provider && !settings.ai_base_url.trim().is_empty() {
                settings.ai_base_url.clone()
            } else {
                preset.base_url.clone()
            }
        } else {
            base_url.trim().to_string()
        };
        if base.trim().is_empty() {
            return Err("接口地址为空".into());
        }
        let config = clients::AiConfig {
            provider: provider_id.into(),
            protocol: preset.protocol.clone(),
            base_url: base,
            model: model.into(),
            api_key: if key.is_empty() { "local".into() } else { key },
            retries: 0,
        };
        let started = std::time::Instant::now();
        let token = CancellationToken::new();
        let reply = tokio::time::timeout(
            std::time::Duration::from_secs(20),
            clients::chat(
                &config,
                "你是连接测试助手，只回复 OK。",
                "只回复 OK，不要解释。",
                &token,
            ),
        )
        .await
        .map_err(|_| "连接超时（20s），请检查地址、网络或模型".to_string())?
        .map_err(classify_model_error)?;
        let content = reply.content.trim().to_string();
        if content.is_empty() {
            return Err("模型返回了空内容".into());
        }
        Ok(TestModelResult {
            provider: provider_id.into(),
            model: model.into(),
            latency_ms: started.elapsed().as_millis() as u64,
            reply: content.chars().take(120).collect(),
            prompt_tokens: reply.prompt_tokens,
            completion_tokens: reply.completion_tokens,
            provider_cost: reply.provider_cost.unwrap_or(0.0),
            provider_currency: reply.provider_currency.unwrap_or_default(),
        })
    }

    pub fn versions(&self, root: &Path, note_id: &str) -> Result<Vec<VersionEntry>, String> {
        let current_artifact = crate::artifact::registry_for_note(root, note_id)
            .ok_or_else(|| "没有找到这篇笔记的生成记录".to_string())?;
        let active_revision = current_artifact.revision;
        let notes = read_version_notes(root, note_id);
        let mut entries = Vec::new();
        for source_note_id in self.store.source_note_ids(root, note_id) {
            let is_current = source_note_id == note_id;
            let outbox = root.join(crate::artifact::OUTBOX_DIR).join(&source_note_id);
            if let Ok(dirs) = std::fs::read_dir(&outbox) {
                for entry in dirs.flatten() {
                    let Some(revision) = entry
                        .file_name()
                        .to_str()
                        .and_then(|value| value.parse::<i64>().ok())
                    else {
                        continue;
                    };
                    let note = entry.path().join("note.md");
                    if !entry.path().join("ACK").exists() {
                        continue;
                    }
                    let Ok(body) = std::fs::read_to_string(&note) else {
                        continue;
                    };
                    let mut created_at = note
                        .metadata()
                        .ok()
                        .and_then(|meta| meta.modified().ok())
                        .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
                        .map(|duration| duration.as_millis() as i64)
                        .unwrap_or(0);
                    let mut reason = String::new();
                    if let Ok(raw) = std::fs::read_to_string(entry.path().join("artifact.json")) {
                        if let Ok(value) = serde_json::from_str::<serde_json::Value>(&raw) {
                            if let Some(text) =
                                value.get("generatedAt").and_then(serde_json::Value::as_str)
                            {
                                if let Ok(date) = chrono::DateTime::parse_from_rfc3339(text) {
                                    created_at = date.timestamp_millis();
                                }
                            }
                            reason = version_reason(&value);
                        }
                    }
                    let id = if is_current {
                        format!("gen:{revision}")
                    } else {
                        format!("gen:{source_note_id}:{revision}")
                    };
                    entries.push(VersionEntry {
                        note: notes.get(&id).cloned().unwrap_or_default(),
                        id,
                        kind: "generated".into(),
                        label: if is_current {
                            format!("生成 v{revision}")
                        } else {
                            format!("同源 v{revision}")
                        },
                        is_current,
                        is_active: is_current && revision == active_revision,
                        reason: if is_current {
                            if reason.is_empty() {
                                "生成稿".into()
                            } else {
                                reason
                            }
                        } else if reason.is_empty() {
                            "同源旧笔记 · 生成稿".into()
                        } else {
                            format!("同源旧笔记 · {reason}")
                        },
                        revision: Some(revision),
                        chars: body.chars().count(),
                        bytes: note.metadata().map(|meta| meta.len()).unwrap_or(0),
                        created_at,
                    });
                }
            }
            let manual_dir = root.join(".yebian").join("versions").join(&source_note_id);
            if let Ok(files) = std::fs::read_dir(&manual_dir) {
                for entry in files.flatten() {
                    let Some(name) = entry.file_name().to_str().map(str::to_string) else {
                        continue;
                    };
                    let is_visual_backup = name.starts_with("visual-");
                    if !(name.starts_with("manual-") || is_visual_backup)
                        || !name.ends_with(".md")
                    {
                        continue;
                    }
                    let path = entry.path();
                    let Ok(body) = std::fs::read_to_string(&path) else {
                        continue;
                    };
                    let created_at = path
                        .metadata()
                        .ok()
                        .and_then(|meta| meta.modified().ok())
                        .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
                        .map(|duration| duration.as_millis() as i64)
                        .unwrap_or(0);
                    let prefix = if is_visual_backup { "visual" } else { "manual" };
                    let id = if is_current {
                        format!("{prefix}:{name}")
                    } else {
                        format!("{prefix}:{source_note_id}:{name}")
                    };
                    let consolidated = name.starts_with("manual-consolidated-");
                    entries.push(VersionEntry {
                        note: notes.get(&id).cloned().unwrap_or_default(),
                        id,
                        kind: "manual".into(),
                        label: if is_visual_backup {
                            if is_current {
                                "配图重跑前备份".into()
                            } else {
                                "同源配图备份".into()
                            }
                        } else if consolidated {
                            if is_current {
                                "旧稿备份".into()
                            } else {
                                "同源旧稿".into()
                            }
                        } else if is_current {
                            "手改备份".into()
                        } else {
                            "同源备份".into()
                        },
                        is_current,
                        is_active: false,
                        reason: if is_visual_backup {
                            if is_current {
                                "只重跑配图前自动备份".into()
                            } else {
                                "同源旧笔记 · 只重跑配图前自动备份".into()
                            }
                        } else if consolidated {
                            if is_current {
                                "同源旧稿收敛".into()
                            } else {
                                "同源旧笔记 · 收敛备份".into()
                            }
                        } else if is_current {
                            "覆盖或恢复前自动备份".into()
                        } else {
                            "同源旧笔记 · 覆盖或恢复前自动备份".into()
                        },
                        revision: None,
                        chars: crate::outbox::body_only(&body).chars().count(),
                        bytes: path.metadata().map(|meta| meta.len()).unwrap_or(0),
                        created_at,
                    });
                }
            }
        }
        entries.sort_by(|a, b| {
            b.is_active
                .cmp(&a.is_active)
                .then_with(|| b.is_current.cmp(&a.is_current))
                .then_with(|| b.created_at.cmp(&a.created_at))
        });
        Ok(entries)
    }

    pub fn duplicate_notes(
        &self,
        root: &Path,
        note_id: &str,
    ) -> Result<Vec<DuplicateNote>, String> {
        duplicate_note_files(root, note_id)
    }

    /// Path-aware duplicate lookup for index-disambiguated ids. The reading
    /// pane may know a path-derived id when two files reuse one front-matter
    /// id; the exact path recovers the stable id and makes the open file the
    /// canonical one.
    pub fn duplicate_notes_at(
        &self,
        root: &Path,
        note_id: &str,
        note_path: Option<&str>,
    ) -> Result<Vec<DuplicateNote>, String> {
        duplicate_note_files_at(root, note_id, note_path)
    }

    /// Move same-source duplicate files into the version history. `blocked`
    /// contains note ids that still own annotations and must not be retired
    /// automatically. A blocked file is reported, not touched.
    pub fn consolidate_versions(
        &self,
        root: &Path,
        note_id: &str,
        blocked: &[String],
    ) -> Result<VersionConsolidationReport, String> {
        self.consolidate_versions_at(root, note_id, None, blocked)
    }

    pub fn consolidate_versions_at(
        &self,
        root: &Path,
        note_id: &str,
        note_path: Option<&str>,
        blocked: &[String],
    ) -> Result<VersionConsolidationReport, String> {
        let report = consolidate_note_versions_at(root, note_id, note_path, blocked)?;
        if !report.trashed.is_empty() {
            if let Err(error) = self.index.remove_wait(root, report.trashed.clone()) {
                log::warn!("index after version consolidation failed: {error}");
            }
        }
        Ok(report)
    }

    pub fn annotate_version(
        &self,
        root: &Path,
        note_id: &str,
        version_id: &str,
        note: &str,
    ) -> Result<(), String> {
        let entries = self.versions(root, note_id)?;
        if !entries.iter().any(|entry| entry.id == version_id) {
            return Err("版本不存在".into());
        }
        write_version_note(root, note_id, version_id, note)
    }

    pub fn version_content(
        &self,
        root: &Path,
        note_id: &str,
        version_id: &str,
    ) -> Result<String, String> {
        crate::artifact::registry_for_note(root, note_id)
            .ok_or_else(|| "没有找到这篇笔记的生成记录".to_string())?;
        if let Some(rest) = version_id.strip_prefix("gen:") {
            if let Some((source_note, revision)) = rest.rsplit_once(':') {
                if source_note.starts_with("yn-")
                    && !source_note.contains('/')
                    && !source_note.contains('\\')
                {
                    if let Ok(revision) = revision.parse::<i64>() {
                        return crate::outbox::generated_note(root, source_note, revision);
                    }
                }
            }
            if let Ok(revision) = rest.parse::<i64>() {
                return crate::outbox::generated_note(root, note_id, revision);
            }
        }
        for (version_prefix, file_prefix) in
            [("manual:", "manual-"), ("visual:", "visual-")]
        {
            if let Some(rest) = version_id.strip_prefix(version_prefix) {
                let (source_note, name) = rest
                    .rsplit_once(':')
                    .filter(|(source_note, _)| {
                        source_note.starts_with("yn-")
                            && !source_note.contains('/')
                            && !source_note.contains('\\')
                    })
                    .unwrap_or((note_id, rest));
                if name.starts_with(file_prefix)
                    && name.ends_with(".md")
                    && std::path::Path::new(name)
                        .file_name()
                        .map(|value| value.to_string_lossy() == name)
                        .unwrap_or(false)
                {
                    return std::fs::read_to_string(
                        root.join(".yebian")
                            .join("versions")
                            .join(source_note)
                            .join(name),
                    )
                    .map_err(|error| error.to_string());
                }
            }
        }
        Err("版本不存在".into())
    }

    pub fn restore_version(
        &self,
        root: &Path,
        note_id: &str,
        version_id: &str,
    ) -> Result<String, String> {
        let artifact = crate::artifact::registry_for_note(root, note_id)
            .ok_or_else(|| "没有找到这篇笔记的生成记录".to_string())?;
        let target = root.join(&artifact.note_rel_path);
        let content = self.version_content(root, note_id, version_id)?;
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
        }
        let next = if target.is_file() {
            let current = std::fs::read_to_string(&target).map_err(|error| error.to_string())?;
            crate::outbox::snapshot_note(root, &target, note_id)?;
            restore_body_into_current(&current, &content)
        } else {
            content
        };
        crate::vault::write_atomic(&target, &next)?;
        self.index.delta_wait(root, vec![target])?;
        Ok(artifact.note_rel_path)
    }

    pub fn conflict_check(
        &self,
        root: &Path,
        request: &StartJobRequest,
    ) -> Result<Option<ConflictInfo>, String> {
        let (target_id, target_path) = request.explicit_target(root);
        let note_id = match target_id {
            Some(target) => target,
            None => self
                .store
                .resolve_note_id(root, &request.template_id, &request.source),
        };
        let Some(artifact) = crate::artifact::registry_for_note(root, &note_id) else {
            return Ok(None);
        };
        let note_rel_path = target_path.unwrap_or_else(|| artifact.note_rel_path.clone());
        let path = root.join(&note_rel_path);
        if !path.is_file() {
            return Ok(None);
        }
        let generated_revision = artifact.revision;
        let generated_body = std::fs::read_to_string(
            root.join(crate::artifact::OUTBOX_DIR)
                .join(&note_id)
                .join(generated_revision.to_string())
                .join("note.md"),
        )
        .ok()
        .or_else(|| crate::outbox::latest_generated(root, &note_id).map(|(_, body)| body));
        let Some(generated_body) = generated_body else {
            return Ok(None);
        };
        let current = std::fs::read_to_string(&path).map_err(|error| error.to_string())?;
        let current_body = crate::outbox::body_only(&current);
        let normalize = |value: &str| value.replace("\r\n", "\n").trim().to_string();
        let edited = normalize(&current_body) != normalize(&generated_body);
        // A clean rerun is a new revision, not a conflict. Only ask when the
        // user changed the published note after generation.
        if !edited {
            return Ok(None);
        }
        Ok(Some(ConflictInfo {
            note_id,
            title: artifact.title,
            note_path: note_rel_path,
            current_chars: current_body.chars().count(),
            generated_chars: generated_body.chars().count(),
            generated_revision,
            edited,
        }))
    }

    pub fn delete(&self, root: Option<&Path>, id: &str) -> Result<(), String> {
        if let Ok(jobs) = self.jobs.lock() {
            if let Some(token) = jobs.get(id) {
                token.cancel();
            }
        }
        let result = self.store.delete_job(id);
        if let Some(root) = root {
            publish::cleanup_temp(root, id);
        }
        result
    }

    pub fn data_usage(&self, root: &Path) -> Result<serde_json::Value, String> {
        self.store.data_usage(root)
    }

    pub fn clear_temp(&self, root: &Path) -> Result<ClearTempResult, String> {
        let dir = root.join(".yebian").join("production-tmp");
        let protected = self.store.protected_temp_jobs().unwrap_or_default();
        let mut cleared_bytes = 0u64;
        let mut kept_jobs = 0usize;
        let mut kept_bytes = 0u64;
        if let Ok(entries) = std::fs::read_dir(&dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                let id = entry.file_name().to_string_lossy().to_string();
                if protected.iter().any(|item| item == &id) {
                    kept_jobs += 1;
                    kept_bytes += path_size(&path);
                    continue;
                }
                cleared_bytes += path_size(&path);
                let _ = if path.is_dir() {
                    std::fs::remove_dir_all(&path)
                } else {
                    std::fs::remove_file(&path)
                };
            }
        }
        Ok(ClearTempResult {
            cleared_bytes,
            kept_jobs,
            kept_bytes,
        })
    }

    pub fn clear_finished(&self, root: &Path) -> Result<usize, String> {
        self.store.clear_finished(&root.to_string_lossy())
    }

    pub fn clear_resumable(&self, root: &Path) -> Result<usize, String> {
        let ids = self.store.job_ids_with_status(
            &["error", "cancelled", "interrupted"],
            Some(&root.to_string_lossy()),
        )?;
        for id in &ids {
            publish::cleanup_temp(root, id);
        }
        self.store.delete_jobs(&ids)
    }

    pub fn providers(&self) -> Vec<ProviderPreset> {
        providers::presets()
    }

    pub async fn models(
        &self,
        provider_id: &str,
        base_url: &str,
        api_key: &str,
    ) -> Result<ModelList, String> {
        let preset = providers::preset_by_id(provider_id)
            .ok_or_else(|| format!("未知 provider：{provider_id}"))?;
        let settings = self.store.settings();
        let key = if api_key.trim().is_empty() {
            self.store.ai_key(provider_id)
        } else {
            api_key.to_string()
        };
        let catalog = PriceCatalog::load(&self.cache_dir, false)
            .await
            .unwrap_or_else(|_| PriceCatalog::empty());
        let mut list = providers::fetch_models(
            &preset,
            base_url,
            &key,
            settings.ai_exchange_rate,
            &catalog,
            false,
        )
        .await?;
        if catalog.is_empty() {
            let note = "价目目录暂时不可用：只记录 token，不显示金额";
            list.warning = if list.warning.is_empty() {
                note.into()
            } else {
                format!("{}；{note}", list.warning)
            };
        }
        Ok(list)
    }

    pub async fn price(&self, provider_id: &str, model: &str) -> Option<PriceQuote> {
        resolve_price(&self.store, &self.cache_dir, provider_id, model).await
    }

    /// Price and persist a one-off AI call that is not a production job.
    /// The returned usage carries the CNY estimate used by the monthly ledger.
    pub async fn record_ai_usage(
        &self,
        kind: &str,
        label: &str,
        provider: &str,
        model: &str,
        usage: &Usage,
    ) -> Result<Usage, String> {
        let mut priced = usage.clone();
        if let Some(price) = self.price(provider, model).await {
            checkpoint::CostModel {
                price: Some(price),
                asr_price_per_minute: 0.0,
            }
            .apply(&mut priced);
        }
        self.store
            .record_usage_event(kind, label, provider, model, &priced)?;
        Ok(priced)
    }

    pub async fn balance(
        &self,
        provider_id: &str,
        base_url: &str,
        api_key: &str,
    ) -> Result<BalanceResult, String> {
        let preset = providers::preset_by_id(provider_id)
            .ok_or_else(|| format!("未知 provider：{provider_id}"))?;
        let key = if api_key.trim().is_empty() {
            self.store.ai_key(provider_id)
        } else {
            api_key.to_string()
        };
        providers::fetch_balance(&preset, base_url, &key).await
    }

    pub fn usage_summary(&self) -> Result<serde_json::Value, String> {
        self.store.usage_summary()
    }

    pub async fn asr_usage(&self, days: u32) -> Result<AsrUsageSummary, String> {
        let settings = self.store.settings();
        if settings.asr_engine != "mimo" {
            return Err("官方用量查询目前只支持 MiMo ASR".into());
        }
        let key = self
            .store
            .get_setting("production.asr.api_key")?
            .unwrap_or_default();
        providers::fetch_mimo_asr_usage(&settings.asr_base_url, &key, days).await
    }

    pub async fn bili_login_start(&self) -> Result<BiliLoginStart, String> {
        clients::bili_login_start().await
    }

    pub async fn bili_login_poll(&self, key: &str) -> Result<BiliLoginPoll, String> {
        let result = clients::bili_login_poll(key).await?;
        if result.status == "success" {
            if let Some(cookies) = &result.cookies {
                self.store.set_setting("production.bili.cookies", cookies)?;
            }
            if let Some(account) = &result.account {
                self.store.set_setting(
                    "production.bili.account",
                    &serde_json::to_string(account).map_err(|e| e.to_string())?,
                )?;
            }
            // 登录恢复后，不要等 6 小时的 auth backoff。
            let _ = self.store.wake_subscriptions_after_login();
        }
        Ok(result)
    }

    pub fn bili_logout(&self) -> Result<(), String> {
        self.store.set_setting("production.bili.cookies", "")?;
        self.store.set_setting("production.bili.account", "")?;
        Ok(())
    }

    pub fn bili_account(&self) -> Option<BiliAccount> {
        self.store
            .get_setting("production.bili.account")
            .ok()
            .flatten()
            .and_then(|raw| serde_json::from_str(&raw).ok())
    }

    pub async fn bili_favorites(&self) -> Result<Vec<BiliFolder>, String> {
        let cookies = self
            .store
            .get_setting("production.bili.cookies")
            .ok()
            .flatten()
            .unwrap_or_default();
        clients::fetch_bili_folders(&cookies).await
    }

    pub async fn bili_followings(&self, page: u32) -> Result<BiliFollowingPage, String> {
        let cookies = self
            .store
            .get_setting("production.bili.cookies")
            .ok()
            .flatten()
            .unwrap_or_default();
        let account = self
            .bili_account()
            .ok_or_else(|| "B站还没有登录".to_string())?;
        clients::fetch_bili_followings(&cookies, account.mid, page).await
    }

    pub async fn bili_folder_videos(
        &self,
        media_id: i64,
        page: u32,
    ) -> Result<BiliVideoPage, String> {
        let cookies = self
            .store
            .get_setting("production.bili.cookies")
            .ok()
            .flatten()
            .unwrap_or_default();
        clients::fetch_bili_folder_videos(&cookies, media_id, page).await
    }

    pub async fn bili_watch_later(&self) -> Result<Vec<BiliVideoRef>, String> {
        let cookies = self
            .store
            .get_setting("production.bili.cookies")
            .ok()
            .flatten()
            .unwrap_or_default();
        clients::fetch_bili_watch_later(&cookies).await
    }

    pub async fn bili_history(&self) -> Result<Vec<BiliVideoRef>, String> {
        let cookies = self
            .store
            .get_setting("production.bili.cookies")
            .ok()
            .flatten()
            .unwrap_or_default();
        clients::fetch_bili_history(&cookies).await
    }

    pub async fn bili_preview(&self, url: &str) -> Result<BiliVideoPreview, String> {
        clients::fetch_bili_preview(url).await
    }
}

fn same_vault(stored: &str, current: &Path) -> bool {
    let left = stored
        .replace('\\', "/")
        .trim_end_matches('/')
        .to_lowercase();
    let right = current
        .to_string_lossy()
        .replace('\\', "/")
        .trim_end_matches('/')
        .to_lowercase();
    left == right
}

fn path_size(path: &Path) -> u64 {
    if path.is_file() {
        return path.metadata().map(|meta| meta.len()).unwrap_or(0);
    }
    let mut total = 0;
    if let Ok(entries) = std::fs::read_dir(path) {
        for entry in entries.flatten() {
            total += path_size(&entry.path());
        }
    }
    total
}

fn classify_model_error(error: String) -> String {
    let lower = error.to_ascii_lowercase();
    if lower.contains("401") || lower.contains("403") {
        return "Key 无效，或这个 Key 没有该模型权限".into();
    }
    if lower.contains("404") {
        return "模型 ID 或接口地址不对（HTTP 404）".into();
    }
    if lower.contains("429") {
        return "触发限流或配额不足（HTTP 429）".into();
    }
    if lower.contains("ai 请求失败") || lower.contains("error sending request") {
        return "连接失败，请检查接口地址、网络或代理".into();
    }
    if lower.contains("返回了空内容") {
        return "模型返回了空内容".into();
    }
    if lower.contains("400") {
        return format!("请求被服务商拒绝：{error}");
    }
    error
}

#[derive(Clone)]
struct ProductionServiceHandle {
    app: AppHandle,
    store: ProductionStore,
    facts: FactStore,
    history: HistoryStore,
    index: Arc<IndexService>,
    cache_dir: std::path::PathBuf,
    gate: Arc<Semaphore>,
}

impl ProductionServiceHandle {
    async fn run(self, root: std::path::PathBuf, id: String, token: CancellationToken) {
        let permit = match self.gate.clone().acquire_owned().await {
            Ok(permit) => permit,
            Err(_) => return,
        };
        let result = pipeline::run(
            &self.app,
            &self.store,
            &self.facts,
            &self.history,
            &self.cache_dir,
            &root,
            &id,
            &token,
        )
        .await;
        drop(permit);
        let mut auto_failed = false;
        match result {
            Ok(note) => {
                if !note.is_empty() {
                    if let Ok(Some(job)) = self.store.get_job(&id) {
                        match consolidate_after_publish(&self.store, &root, &job.note_id, &note) {
                            Ok(report) => {
                                if !report.trashed.is_empty() {
                                    if let Err(error) =
                                        self.index.remove_wait(&root, report.trashed.clone())
                                    {
                                        log::warn!(
                                            "index after publish consolidation failed: {error}"
                                        );
                                    }
                                    for path in &report.trashed {
                                        let _ = self.store.log(
                                            &id,
                                            None,
                                            "info",
                                            &format!("同源旧稿已收敛：{path}"),
                                        );
                                    }
                                }
                                for skipped in &report.skipped {
                                    let _ = self.store.log(
                                        &id,
                                        None,
                                        "info",
                                        &format!("同源旧稿未收敛：{skipped}"),
                                    );
                                }
                            }
                            Err(error) => {
                                let _ = self.store.log(
                                    &id,
                                    None,
                                    "warn",
                                    &format!("同源旧稿自动收敛失败：{error}"),
                                );
                            }
                        }
                    }
                    let abs = root.join(note.replace('/', std::path::MAIN_SEPARATOR_STR));
                    let _ = self.index.delta_wait(&root, vec![abs]);
                }
                if let Ok(Some(job)) = self.store.get_job(&id) {
                    if job.auto && job.status == "success" {
                        let _ = self.store.mark_seen_result(&id, "success", "", 0, false);
                        auto_failed = true;
                    }
                }
            }
            Err(error) => {
                let _ = self.store.fail(&id, &error);
                if let Ok(Some(job)) = self.store.get_job(&id) {
                    if job.auto {
                        auto_failed = true;
                        if job.status == "error" {
                            let kind = retry::classify(&error);
                            if kind.retryable() {
                                let delay =
                                    retry::delay_ms(kind, job.retry_count.saturating_add(1));
                                let next = store::now_ms().saturating_add(delay);
                                let _ = self.store.schedule_retry(&id, kind.as_str(), next);
                                let _ = self.store.mark_seen_result(
                                    &id,
                                    kind.seen_status(),
                                    &error,
                                    next,
                                    true,
                                );
                            } else {
                                let _ = self.store.mark_seen_result(
                                    &id,
                                    kind.seen_status(),
                                    &error,
                                    0,
                                    false,
                                );
                            }
                        } else if job.status == "cancelled" {
                            let _ =
                                self.store
                                    .mark_seen_result(&id, "cancelled", "用户取消", 0, false);
                        }
                    }
                }
            }
        }
        if let Ok(Some(job)) = self.store.get_job(&id) {
            let _ = self.app.emit("production-update", &job);
        }
        if auto_failed {
            let _ = self.app.emit("production-subscriptions-changed", ());
        }
    }
}

/// Canonical-note preference when the registry path went stale: formal topic
/// folders first, then `待整理`, then `更新待审`. Numbered copies such as
/// `标题 (2).md` lose to the original filename, and the newest edit wins
/// inside one tier.
fn canonical_note_rank(rel_path: &str) -> u8 {
    const TOPICS: &[&str] = &["历史/", "时事/", "科技/", "社会/", "游戏/"];
    if TOPICS.iter().any(|prefix| rel_path.starts_with(prefix)) {
        0
    } else if rel_path.starts_with("待整理/") {
        1
    } else if rel_path.starts_with("更新待审/") {
        2
    } else if rel_path.starts_with("开发测试/") {
        3
    } else {
        4
    }
}

fn is_numbered_copy(rel_path: &str) -> bool {
    let file = rel_path.rsplit('/').next().unwrap_or(rel_path);
    let stem = file.strip_suffix(".md").unwrap_or(file);
    let Some(open) = stem.rfind(|c: char| c == '(' || c == '（') else {
        return false;
    };
    let tail = &stem[open + 1..];
    let tail = tail
        .strip_suffix(')')
        .or_else(|| tail.strip_suffix('）'))
        .unwrap_or(tail);
    !tail.is_empty() && tail.chars().all(|c| c.is_ascii_digit())
}

fn is_transcript_note(path: &Path, raw: &str) -> bool {
    let file_type = crate::vault::front_scalar_of(raw, "类型")
        .map(|value| value.trim().to_string())
        .unwrap_or_default();
    let file_title = crate::vault::front_scalar_of(raw, "标题")
        .map(|value| value.trim().to_string())
        .unwrap_or_default();
    file_type.contains("转写")
        || file_title.contains("转写")
        || path
            .file_stem()
            .map(|value| value.to_string_lossy().contains("转写"))
            .unwrap_or(false)
}

/// Front matter copied from Bilibili often carries the pasted title before the
/// URL, adds a trailing slash, or keeps different share tokens. Compare the BV
/// id when possible; otherwise ignore case and a trailing slash.
fn normalize_source_url(url: &str) -> String {
    let trimmed = url.trim();
    let from_http = trimmed
        .find("http")
        .map(|index| &trimmed[index..])
        .unwrap_or(trimmed);
    if let Some(index) = from_http.find("BV") {
        let id = from_http[index..]
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric())
            .collect::<String>();
        if id.len() >= 8 {
            return id;
        }
    }
    from_http.trim_end_matches('/').to_lowercase()
}

fn same_source_url(left: &str, right: &str) -> bool {
    let left = normalize_source_url(left);
    let right = normalize_source_url(right);
    !left.is_empty() && left == right
}

fn note_rel_argument(root: &Path, raw: &str) -> Option<String> {
    let raw = raw.trim().replace('\\', "/");
    let raw = raw.strip_prefix("./").unwrap_or(&raw);
    let path = Path::new(raw);
    if raw.is_empty()
        || path.is_absolute()
        || path
            .components()
            .any(|part| !matches!(part, std::path::Component::Normal(_)))
    {
        return None;
    }
    root.join(path).is_file().then(|| raw.to_string())
}

/// Resolve the stable identity of the note the reader is looking at. When the
/// index disambiguates a duplicate front-matter id by path, the path is the
/// only reliable way back to the shared stable id.
fn note_identity(root: &Path, note_id: &str, note_path: Option<&str>) -> (String, Option<String>) {
    let rel = note_path.and_then(|raw| note_rel_argument(root, raw));
    let stable_id = rel
        .as_ref()
        .and_then(|rel| std::fs::read_to_string(root.join(rel)).ok())
        .and_then(|raw| crate::vault::front_id_of(&raw))
        .map(|id| id.trim().to_string())
        .filter(|id| !id.is_empty())
        .unwrap_or_else(|| note_id.trim().to_string());
    (stable_id, rel)
}

fn select_canonical_note_file(root: &Path, note_id: &str) -> Result<String, String> {
    let mut candidates = crate::vault::walk_notes(root)
        .into_iter()
        .filter(|path| {
            std::fs::read_to_string(path)
                .ok()
                .and_then(|raw| crate::vault::front_id_of(&raw))
                .as_deref()
                == Some(note_id)
        })
        .collect::<Vec<_>>();
    candidates.sort_by(|left, right| {
        let left_rel = crate::vault::rel_path(left, root);
        let right_rel = crate::vault::rel_path(right, root);
        canonical_note_rank(&left_rel)
            .cmp(&canonical_note_rank(&right_rel))
            .then_with(|| is_numbered_copy(&left_rel).cmp(&is_numbered_copy(&right_rel)))
            .then_with(|| crate::vault::mtime_ms(right).cmp(&crate::vault::mtime_ms(left)))
            .then_with(|| left_rel.cmp(&right_rel))
    });
    candidates
        .first()
        .map(|path| crate::vault::rel_path(path, root))
        .ok_or_else(|| "当前笔记文件不存在，无法确定要保留的版本".to_string())
}

/// Legacy notes predate the artifact registry. When such a note still has
/// same-source copies, give it a minimal published artifact so the normal
/// version history can own the consolidated snapshots.
fn ensure_legacy_artifact(
    root: &Path,
    note_id: &str,
    note_path: Option<&str>,
) -> Result<crate::artifact::StudioArtifact, String> {
    if let Some(existing) = crate::artifact::registry_for_note(root, note_id) {
        return Ok(existing);
    }
    let note_rel_path = note_path
        .map(str::to_string)
        .or_else(|| select_canonical_note_file(root, note_id).ok())
        .ok_or_else(|| "当前笔记文件不存在，无法确定要保留的版本".to_string())?;
    let raw = std::fs::read_to_string(root.join(&note_rel_path)).unwrap_or_default();
    let scalar = |key: &str| {
        crate::vault::front_scalar_of(&raw, key)
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty())
    };
    let title = scalar("标题").unwrap_or_else(|| {
        std::path::Path::new(&note_rel_path)
            .file_stem()
            .map(|value| value.to_string_lossy().to_string())
            .unwrap_or_else(|| "未命名".into())
    });
    let source_label = scalar("来源").unwrap_or_default();
    let source_url = scalar("原始链接").unwrap_or_default();
    let source_author = scalar("作者").unwrap_or_default();
    let source = if source_label.is_empty() && source_url.is_empty() && source_author.is_empty() {
        None
    } else {
        Some(crate::artifact::ArtifactSource {
            kind: if source_label == "B站" {
                "bili".into()
            } else {
                source_label.to_lowercase()
            },
            label: source_label,
            url: source_url,
            author: source_author,
            published_at: scalar("发布日期").unwrap_or_default(),
        })
    };
    let artifact = crate::artifact::StudioArtifact {
        artifact_id: note_id.to_string(),
        note_id: note_id.to_string(),
        source_key: String::new(),
        note_rel_path,
        title,
        status: "published".into(),
        revision: 0,
        generated_at: chrono::Utc::now().to_rfc3339(),
        source,
        run: None,
        usage: None,
        assets: Vec::new(),
        note_exists: true,
        annotation_count: 0,
        derived: false,
        error: None,
        layout: None,
    };
    crate::outbox::write_registry(root, &artifact)?;
    Ok(artifact)
}

/// Find files that are the same source as `note_id` but are not the canonical
/// note. This includes legacy artifacts (matched by source key or URL) and
/// older copies that reused the same front-matter id in another folder.
pub fn duplicate_note_files(root: &Path, note_id: &str) -> Result<Vec<DuplicateNote>, String> {
    duplicate_note_files_at(root, note_id, None)
}

pub fn duplicate_note_files_at(
    root: &Path,
    note_id: &str,
    note_path: Option<&str>,
) -> Result<Vec<DuplicateNote>, String> {
    let (stable_id, current_rel) = note_identity(root, note_id, note_path);
    let artifact = crate::artifact::registry_for_note(root, &stable_id);
    let canonical_rel = match current_rel.or_else(|| {
        artifact
            .as_ref()
            .map(|artifact| artifact.note_rel_path.clone())
            .filter(|rel| !rel.trim().is_empty() && root.join(rel).is_file())
    }) {
        Some(rel) => rel,
        None => select_canonical_note_file(root, &stable_id)?,
    };
    let source_key = artifact
        .as_ref()
        .map(|artifact| artifact.source_key.clone())
        .unwrap_or_default();
    let artifact_url = artifact
        .as_ref()
        .and_then(|artifact| artifact.source.as_ref())
        .map(|source| source.url.clone())
        .unwrap_or_default();
    let canonical_raw = std::fs::read_to_string(root.join(&canonical_rel)).unwrap_or_default();
    let source_url = crate::vault::front_scalar_of(&canonical_raw, "原始链接")
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .unwrap_or(artifact_url);
    let canonical_title = crate::vault::front_scalar_of(&canonical_raw, "标题")
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .or_else(|| {
            artifact
                .as_ref()
                .map(|artifact| artifact.title.trim().to_string())
                .filter(|title| !title.is_empty())
        })
        .unwrap_or_default();
    let canonical_type = crate::vault::front_scalar_of(&canonical_raw, "类型")
        .map(|value| value.trim().to_string())
        .unwrap_or_default();
    let canonical_author = crate::vault::front_scalar_of(&canonical_raw, "作者")
        .map(|value| value.trim().to_string())
        .unwrap_or_default();
    let registry = crate::artifact::read_registry(root);
    let mut found: HashMap<String, DuplicateNote> = HashMap::new();

    for item in &registry {
        if item.note_rel_path.is_empty() || item.note_rel_path == canonical_rel {
            continue;
        }
        let path = root.join(&item.note_rel_path);
        if !path.is_file() {
            continue;
        }
        let same_id = item.note_id == stable_id;
        let same_key = !source_key.is_empty() && item.source_key == source_key;
        let same_url = item
            .source
            .as_ref()
            .is_some_and(|source| same_source_url(&source.url, &source_url));
        if !(same_id || same_key || same_url) {
            continue;
        }
        let raw = std::fs::read_to_string(&path).unwrap_or_default();
        if !same_id && is_transcript_note(&path, &raw) {
            continue;
        }
        let reason = if same_id {
            "同 ID 旧文件"
        } else if same_key {
            "同源旧稿"
        } else {
            "同 URL 旧稿"
        };
        let file_id = crate::vault::front_id_of(&raw).unwrap_or_else(|| item.note_id.clone());
        insert_duplicate(&mut found, root, &path, &file_id, reason);
    }

    for path in crate::vault::walk_notes(root) {
        let rel = crate::vault::rel_path(&path, root);
        if rel == canonical_rel {
            continue;
        }
        let Ok(raw) = std::fs::read_to_string(&path) else {
            continue;
        };
        let front_id = crate::vault::front_id_of(&raw);
        if front_id.as_deref() == Some(stable_id.as_str()) {
            insert_duplicate(&mut found, root, &path, &stable_id, "同 ID 旧文件");
            continue;
        }
        if source_url.is_empty() {
            continue;
        }
        let same_url = crate::vault::front_scalar_of(&raw, "原始链接")
            .is_some_and(|value| same_source_url(&value, &source_url));
        if !same_url {
            continue;
        }
        let file_title = crate::vault::front_scalar_of(&raw, "标题")
            .map(|value| value.trim().to_string())
            .unwrap_or_default();
        let file_author = crate::vault::front_scalar_of(&raw, "作者")
            .map(|value| value.trim().to_string())
            .unwrap_or_default();
        if is_transcript_note(&path, &raw) {
            continue;
        }
        let file_type = crate::vault::front_scalar_of(&raw, "类型")
            .map(|value| value.trim().to_string())
            .unwrap_or_default();
        let same_title = crate::vault::front_scalar_of(&raw, "标题")
            .is_some_and(|value| value.trim() == canonical_title);
        let same_type = !canonical_type.is_empty() && file_type == canonical_type;
        let same_author = !canonical_author.is_empty() && file_author == canonical_author;
        if same_title || same_type || same_author {
            let reason = if same_title {
                "同标题旧稿"
            } else {
                "同源旧稿"
            };
            let file_id = front_id.unwrap_or_default();
            insert_duplicate(&mut found, root, &path, &file_id, reason);
        }
    }

    let mut entries = found.into_values().collect::<Vec<_>>();
    entries.sort_by(|left, right| {
        left.modified_at
            .cmp(&right.modified_at)
            .then_with(|| left.rel_path.cmp(&right.rel_path))
    });
    Ok(entries)
}

fn insert_duplicate(
    found: &mut HashMap<String, DuplicateNote>,
    root: &Path,
    path: &Path,
    note_id: &str,
    reason: &str,
) {
    let rel_path = crate::vault::rel_path(path, root);
    if found.contains_key(&rel_path) {
        return;
    }
    let raw = std::fs::read_to_string(path).unwrap_or_default();
    let title = path
        .file_stem()
        .map(|value| value.to_string_lossy().to_string())
        .unwrap_or_else(|| rel_path.clone());
    let modified_at = path
        .metadata()
        .ok()
        .and_then(|meta| meta.modified().ok())
        .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|duration| duration.as_millis() as i64)
        .unwrap_or(0);
    found.insert(
        rel_path.clone(),
        DuplicateNote {
            note_id: note_id.to_string(),
            rel_path,
            title,
            chars: crate::outbox::body_only(&raw).chars().count(),
            modified_at,
            annotation_count: 0,
            reason: reason.to_string(),
        },
    );
}

fn consolidate_note_versions(
    root: &Path,
    note_id: &str,
    blocked: &[String],
) -> Result<VersionConsolidationReport, String> {
    consolidate_note_versions_at(root, note_id, None, blocked)
}

fn consolidate_note_versions_at(
    root: &Path,
    note_id: &str,
    note_path: Option<&str>,
    blocked: &[String],
) -> Result<VersionConsolidationReport, String> {
    let duplicates = duplicate_note_files_at(root, note_id, note_path)?;
    consolidate_note_duplicates_at(root, note_id, note_path, duplicates, blocked)
}

fn consolidate_note_duplicates_at(
    root: &Path,
    note_id: &str,
    note_path: Option<&str>,
    duplicates: Vec<DuplicateNote>,
    blocked: &[String],
) -> Result<VersionConsolidationReport, String> {
    let (stable_id, current_rel) = note_identity(root, note_id, note_path);
    if !duplicates.is_empty() {
        let mut artifact = ensure_legacy_artifact(root, &stable_id, current_rel.as_deref())?;
        // Convergence keeps the file the reader acted on. Registry may still
        // point at a sibling copy when duplicate front-matter ids were
        // disambiguated by path in the index.
        if let Some(rel) = current_rel.as_deref() {
            if artifact.note_rel_path != rel {
                artifact.note_rel_path = rel.to_string();
                artifact.note_exists = true;
                crate::outbox::write_registry(root, &artifact)?;
            }
        }
    }
    let mut report = VersionConsolidationReport::default();
    for duplicate in &duplicates {
        if blocked.iter().any(|id| id == &duplicate.note_id) {
            report
                .skipped
                .push(format!("{}（有标注，未自动收敛）", duplicate.rel_path));
            continue;
        }
        let source = root.join(
            duplicate
                .rel_path
                .replace('/', std::path::MAIN_SEPARATOR_STR),
        );
        let raw = match std::fs::read_to_string(&source) {
            Ok(raw) => raw,
            Err(error) => {
                report
                    .skipped
                    .push(format!("{}（读取失败：{error}）", duplicate.rel_path));
                continue;
            }
        };
        let name = format!(
            "manual-consolidated-{}-{}.md",
            chrono::Utc::now().format("%Y%m%d-%H%M%S"),
            &uuid::Uuid::new_v4().simple().to_string()[..6]
        );
        let snapshot_dir = root.join(".yebian").join("versions").join(&stable_id);
        std::fs::create_dir_all(&snapshot_dir).map_err(|error| error.to_string())?;
        let snapshot = snapshot_dir.join(&name);
        crate::vault::write_atomic(&snapshot, &raw)?;
        let version_id = format!("manual:{name}");
        if let Err(error) = write_version_note(
            root,
            &stable_id,
            &version_id,
            &format!("同源旧稿收敛：{}", duplicate.rel_path),
        ) {
            let _ = std::fs::remove_file(&snapshot);
            return Err(error);
        }
        match crate::ops::delete_entry(root, &duplicate.rel_path) {
            Ok(_) => {
                report.merged += 1;
                report.snapshots.push(version_id);
                report.trashed.push(duplicate.rel_path.clone());
                if let Err(error) =
                    crate::artifact::set_artifact_status(root, &duplicate.rel_path, "archived")
                {
                    log::warn!("failed to archive artifact registry: {error}");
                }
            }
            Err(error) => {
                let _ = std::fs::remove_file(&snapshot);
                let _ = write_version_note(root, &stable_id, &version_id, "");
                report
                    .skipped
                    .push(format!("{}（移入回收站失败：{error}）", duplicate.rel_path));
            }
        }
    }
    Ok(report)
}

/// After a publish, keep the one-note-per-source invariant without making the
/// reader click "收敛到版本". Duplicates that own other annotations are still
/// left alone and reported as skipped by the normal consolidation path.
pub(crate) fn consolidate_after_publish(
    store: &ProductionStore,
    root: &Path,
    note_id: &str,
    note_rel: &str,
) -> Result<VersionConsolidationReport, String> {
    // Only collapse files that reuse the same front-matter id. A user who
    // explicitly chose "另存为新笔记" gets a different id and must keep both.
    let duplicates = duplicate_note_files_at(root, note_id, Some(note_rel))?
        .into_iter()
        .filter(|duplicate| duplicate.reason == "同 ID 旧文件")
        .collect::<Vec<_>>();
    if duplicates.is_empty() {
        return Ok(VersionConsolidationReport::default());
    }
    let mut blocked = Vec::new();
    for duplicate in &duplicates {
        if duplicate.note_id == note_id || duplicate.note_id.is_empty() {
            continue;
        }
        let has_annotations = store
            .annotation_count(&duplicate.note_id)
            .map(|count| count > 0)
            .unwrap_or(true);
        if has_annotations && !blocked.contains(&duplicate.note_id) {
            blocked.push(duplicate.note_id.clone());
        }
    }
    consolidate_note_duplicates_at(root, note_id, Some(note_rel), duplicates, &blocked)
}

fn version_notes_path(root: &Path, note_id: &str) -> PathBuf {
    root.join(".yebian")
        .join("versions")
        .join(note_id)
        .join("version-notes.json")
}

fn read_version_notes(root: &Path, note_id: &str) -> HashMap<String, String> {
    std::fs::read_to_string(version_notes_path(root, note_id))
        .ok()
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default()
}

fn restore_body_into_current(current: &str, version: &str) -> String {
    let current_body = crate::outbox::body_only(current);
    let prefix_len = current.len().saturating_sub(current_body.len());
    let version_body = crate::outbox::body_only(version);
    format!("{}{}", &current[..prefix_len], version_body)
}

fn write_version_note(
    root: &Path,
    note_id: &str,
    version_id: &str,
    note: &str,
) -> Result<(), String> {
    let mut notes = read_version_notes(root, note_id);
    let note: String = note.trim().chars().take(500).collect();
    if note.is_empty() {
        notes.remove(version_id);
    } else {
        notes.insert(version_id.to_string(), note);
    }
    let path = version_notes_path(root, note_id);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let raw = serde_json::to_string_pretty(&notes).map_err(|error| error.to_string())?;
    crate::vault::write_atomic(&path, &raw)
}

fn version_reason(value: &serde_json::Value) -> String {
    let prompt = value
        .pointer("/run/prompt")
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default()
        .trim();
    let project = value
        .pointer("/run/projectName")
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default()
        .trim();
    let model = value
        .pointer("/run/model")
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default()
        .trim();
    let mode = match project {
        "ai-note" => "AI 成稿",
        "tech-note" => "技术笔记",
        "video-note" => "视频笔记",
        "" => "",
        other => other,
    };
    let recipe = if !prompt.is_empty() { prompt } else { mode };
    let mut parts: Vec<&str> = Vec::new();
    if !recipe.is_empty() {
        parts.push(recipe);
    }
    if !model.is_empty() {
        parts.push(model);
    }
    parts.join(" · ")
}

#[cfg(test)]
mod tests {
    use super::classify_model_error;

    #[test]
    fn classifies_model_connection_errors() {
        assert!(
            classify_model_error("AI 接口 401 Unauthorized：bad key".into()).contains("Key 无效")
        );
        assert!(
            classify_model_error("AI 接口 403 Forbidden：no access".into())
                .contains("没有该模型权限")
        );
        assert!(classify_model_error("AI 接口 404 Not Found：no model".into()).contains("模型 ID"));
        assert!(classify_model_error("AI 接口 429 Too Many Requests".into()).contains("限流"));
        assert!(
            classify_model_error("AI 请求失败：connection refused".into()).contains("连接失败")
        );
        assert!(
            classify_model_error("AI 接口 400 Bad Request：bad".into())
                .contains("请求被服务商拒绝")
        );
    }

    #[test]
    fn version_notes_round_trip_and_clear() {
        let dir = std::env::temp_dir().join(format!(
            "yebian-version-notes-{}",
            uuid::Uuid::new_v4().simple()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        assert!(super::read_version_notes(&dir, "yn-note").is_empty());

        super::write_version_note(&dir, "yn-note", "gen:2", "  第三轮调整标题  ").unwrap();
        let notes = super::read_version_notes(&dir, "yn-note");
        assert_eq!(
            notes.get("gen:2").map(String::as_str),
            Some("第三轮调整标题")
        );

        super::write_version_note(&dir, "yn-note", "gen:2", "   ").unwrap();
        assert!(!super::read_version_notes(&dir, "yn-note").contains_key("gen:2"));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn restoring_a_sibling_version_keeps_the_current_note_identity() {
        let current =
            "---\nid: \"yn-current\"\n标题: \"现在的标题\"\n标签: \"当前\"\n---\n\n现在正文";
        let sibling = "---\nid: \"yn-old\"\n标题: \"旧标题\"\n标签: \"旧\"\n---\n\n旧正文";
        let merged = super::restore_body_into_current(current, sibling);
        assert!(merged.contains("id: \"yn-current\""));
        assert!(merged.contains("标题: \"现在的标题\""));
        assert!(!merged.contains("yn-old"));
        assert!(!merged.contains("旧标题"));
        assert!(merged.ends_with("旧正文"));
    }

    #[test]
    fn consolidates_same_source_duplicates_into_versions_and_trash() {
        let root = std::env::temp_dir().join(format!(
            "yebian-consolidate-{}",
            uuid::Uuid::new_v4().simple()
        ));
        std::fs::create_dir_all(root.join("待整理")).unwrap();
        std::fs::create_dir_all(root.join("更新待审")).unwrap();
        std::fs::create_dir_all(root.join(crate::artifact::REGISTRY_DIR)).unwrap();
        let canonical_id = "yn-canonical";
        let old_id = "yn-old";
        let canonical_rel = "待整理/当前稿.md";
        let old_rel = "更新待审/旧测试稿.md";
        std::fs::write(
            root.join(canonical_rel),
            "---\nid: \"yn-canonical\"\n---\n\n当前正文",
        )
        .unwrap();
        std::fs::write(root.join(old_rel), "---\nid: \"yn-old\"\n---\n\n旧测试正文").unwrap();
        let artifact = |note_id: &str, rel: &str, revision: i64| crate::artifact::StudioArtifact {
            artifact_id: note_id.into(),
            note_id: note_id.into(),
            source_key: "same-source".into(),
            note_rel_path: rel.into(),
            title: "同源".into(),
            status: "published".into(),
            revision,
            generated_at: "2026-01-01T00:00:00Z".into(),
            source: Some(crate::artifact::ArtifactSource {
                kind: "bili".into(),
                label: "B站".into(),
                url: "https://www.bilibili.com/video/BVtest".into(),
                ..Default::default()
            }),
            run: None,
            usage: None,
            assets: Vec::new(),
            note_exists: true,
            annotation_count: 0,
            derived: false,
            error: None,
            layout: None,
        };
        for item in [
            artifact(canonical_id, canonical_rel, 2),
            artifact(old_id, old_rel, 1),
        ] {
            std::fs::write(
                root.join(crate::artifact::REGISTRY_DIR)
                    .join(format!("{}.json", item.note_id)),
                serde_json::to_string(&item).unwrap(),
            )
            .unwrap();
        }

        let duplicates = super::duplicate_note_files(&root, canonical_id).unwrap();
        assert_eq!(duplicates.len(), 1);
        assert_eq!(duplicates[0].rel_path, old_rel);

        let report = super::consolidate_note_versions(&root, canonical_id, &[]).unwrap();
        assert_eq!(report.merged, 1);
        assert!(!root.join(old_rel).exists());
        assert!(root.join(canonical_rel).is_file());
        let snapshot = std::fs::read_dir(root.join(".yebian/versions").join(canonical_id))
            .unwrap()
            .flatten()
            .find(|entry| {
                entry
                    .file_name()
                    .to_string_lossy()
                    .starts_with("manual-consolidated-")
            })
            .expect("consolidated snapshot");
        let body = std::fs::read_to_string(snapshot.path()).unwrap();
        assert!(body.contains("旧测试正文"));
        let notes = super::read_version_notes(&root, canonical_id);
        assert!(notes.values().any(|note| note.contains(old_rel)));
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn consolidation_skips_duplicates_that_still_have_annotations() {
        let root = std::env::temp_dir().join(format!(
            "yebian-consolidate-blocked-{}",
            uuid::Uuid::new_v4().simple()
        ));
        std::fs::create_dir_all(root.join("待整理")).unwrap();
        std::fs::create_dir_all(root.join(crate::artifact::REGISTRY_DIR)).unwrap();
        let canonical_id = "yn-canonical";
        let old_id = "yn-annotated-old";
        let canonical_rel = "待整理/当前稿.md";
        let old_rel = "待整理/有标注旧稿.md";
        std::fs::write(root.join(canonical_rel), "当前正文").unwrap();
        std::fs::write(root.join(old_rel), "旧正文").unwrap();
        let artifact = |note_id: &str, rel: &str| crate::artifact::StudioArtifact {
            artifact_id: note_id.into(),
            note_id: note_id.into(),
            source_key: "same-source".into(),
            note_rel_path: rel.into(),
            title: "同源".into(),
            status: "published".into(),
            revision: 1,
            generated_at: "2026-01-01T00:00:00Z".into(),
            source: None,
            run: None,
            usage: None,
            assets: Vec::new(),
            note_exists: true,
            annotation_count: 0,
            derived: false,
            error: None,
            layout: None,
        };
        for item in [
            artifact(canonical_id, canonical_rel),
            artifact(old_id, old_rel),
        ] {
            std::fs::write(
                root.join(crate::artifact::REGISTRY_DIR)
                    .join(format!("{}.json", item.note_id)),
                serde_json::to_string(&item).unwrap(),
            )
            .unwrap();
        }

        let report =
            super::consolidate_note_versions(&root, canonical_id, &[old_id.to_string()]).unwrap();
        assert_eq!(report.merged, 0);
        assert_eq!(report.skipped.len(), 1);
        assert!(root.join(old_rel).is_file());
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn detects_same_id_copy_outside_the_registry() {
        let root = std::env::temp_dir().join(format!(
            "yebian-same-id-copy-{}",
            uuid::Uuid::new_v4().simple()
        ));
        std::fs::create_dir_all(root.join("待整理")).unwrap();
        std::fs::create_dir_all(root.join("时事")).unwrap();
        std::fs::create_dir_all(root.join(crate::artifact::REGISTRY_DIR)).unwrap();
        let note_id = "yn-current";
        let canonical_rel = "待整理/当前稿.md";
        let copy_rel = "时事/旧复制稿.md";
        std::fs::write(
            root.join(canonical_rel),
            "---\nid: \"yn-current\"\n---\n\n当前正文",
        )
        .unwrap();
        std::fs::write(
            root.join(copy_rel),
            "---\nid: \"yn-current\"\n---\n\n旧复制正文",
        )
        .unwrap();
        let artifact = crate::artifact::StudioArtifact {
            artifact_id: note_id.into(),
            note_id: note_id.into(),
            source_key: "source".into(),
            note_rel_path: canonical_rel.into(),
            title: "当前稿".into(),
            status: "published".into(),
            revision: 1,
            generated_at: "2026-01-01T00:00:00Z".into(),
            source: None,
            run: None,
            usage: None,
            assets: Vec::new(),
            note_exists: true,
            annotation_count: 0,
            derived: false,
            error: None,
            layout: None,
        };
        std::fs::write(
            root.join(crate::artifact::REGISTRY_DIR)
                .join(format!("{note_id}.json")),
            serde_json::to_string(&artifact).unwrap(),
        )
        .unwrap();

        let duplicates = super::duplicate_note_files(&root, note_id).unwrap();
        assert_eq!(duplicates.len(), 1);
        assert_eq!(duplicates[0].rel_path, copy_rel);
        assert_eq!(duplicates[0].reason, "同 ID 旧文件");
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn path_identity_keeps_the_open_copy_when_registry_points_at_a_sibling() {
        let root = std::env::temp_dir().join(format!(
            "yebian-path-identity-{}",
            uuid::Uuid::new_v4().simple()
        ));
        std::fs::create_dir_all(root.join("待整理")).unwrap();
        std::fs::create_dir_all(root.join("时事")).unwrap();
        std::fs::create_dir_all(root.join(crate::artifact::REGISTRY_DIR)).unwrap();
        let stable_id = "yn-shared";
        let registry_rel = "待整理/当前稿.md";
        let open_rel = "时事/当前稿.md";
        let body =
            |label: &str| format!("---\nid: \"{stable_id}\"\n标题: \"当前稿\"\n---\n\n{label}");
        std::fs::write(root.join(registry_rel), body("旧稿")).unwrap();
        std::fs::write(root.join(open_rel), body("新稿")).unwrap();
        let artifact = crate::artifact::StudioArtifact {
            artifact_id: stable_id.into(),
            note_id: stable_id.into(),
            source_key: "source".into(),
            note_rel_path: registry_rel.into(),
            title: "当前稿".into(),
            status: "published".into(),
            revision: 2,
            generated_at: "2026-01-01T00:00:00Z".into(),
            source: None,
            run: None,
            usage: None,
            assets: Vec::new(),
            note_exists: true,
            annotation_count: 0,
            derived: false,
            error: None,
            layout: None,
        };
        std::fs::write(
            root.join(crate::artifact::REGISTRY_DIR)
                .join(format!("{stable_id}.json")),
            serde_json::to_string(&artifact).unwrap(),
        )
        .unwrap();

        // The index may hand the frontend a path-derived id for the second
        // file. The exact path must recover the shared id and treat the open
        // copy as canonical, not list the open file as its own duplicate.
        let path_id = "c7973cab5bdf1ac4";
        let duplicates = super::duplicate_note_files_at(&root, path_id, Some(open_rel)).unwrap();
        assert_eq!(duplicates.len(), 1);
        assert_eq!(duplicates[0].rel_path, registry_rel);

        let report =
            super::consolidate_note_versions_at(&root, path_id, Some(open_rel), &[]).unwrap();
        assert_eq!(report.merged, 1);
        assert!(root.join(open_rel).is_file());
        assert!(!root.join(registry_rel).exists());
        let registry = crate::artifact::registry_for_note(&root, stable_id).unwrap();
        assert_eq!(registry.note_rel_path, open_rel);
        assert!(
            std::fs::read_dir(root.join(".yebian/versions").join(stable_id))
                .unwrap()
                .flatten()
                .any(|entry| entry
                    .file_name()
                    .to_string_lossy()
                    .starts_with("manual-consolidated-"))
        );
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn publish_consolidation_only_takes_same_id_copies() {
        let root = std::env::temp_dir().join(format!(
            "yebian-auto-consolidate-{}",
            uuid::Uuid::new_v4().simple()
        ));
        std::fs::create_dir_all(root.join("待整理")).unwrap();
        std::fs::create_dir_all(root.join("时事")).unwrap();
        std::fs::create_dir_all(root.join(crate::artifact::REGISTRY_DIR)).unwrap();
        let stable_id = "yn-current";
        let kept_id = "yn-kept";
        let canonical_rel = "待整理/当前稿.md";
        let same_id_rel = "时事/同 ID 副本.md";
        let kept_rel = "时事/另存稿.md";
        let body = |id: &str, label: &str| {
            format!(
                "---\nid: \"{id}\"\n标题: \"来源标题\"\n作者: \"同一个 UP 主\"\n原始链接: \"https://www.bilibili.com/video/BVtest\"\n---\n\n{label}"
            )
        };
        std::fs::write(root.join(canonical_rel), body(stable_id, "当前正文")).unwrap();
        std::fs::write(root.join(same_id_rel), body(stable_id, "同 ID 旧正文")).unwrap();
        std::fs::write(root.join(kept_rel), body(kept_id, "用户另存的正文")).unwrap();
        let artifact = |note_id: &str, rel: &str| crate::artifact::StudioArtifact {
            artifact_id: note_id.into(),
            note_id: note_id.into(),
            source_key: "same-source".into(),
            note_rel_path: rel.into(),
            title: "来源标题".into(),
            status: "published".into(),
            revision: 1,
            generated_at: "2026-01-01T00:00:00Z".into(),
            source: Some(crate::artifact::ArtifactSource {
                kind: "bili".into(),
                label: "B站".into(),
                url: "https://www.bilibili.com/video/BVtest".into(),
                ..Default::default()
            }),
            run: None,
            usage: None,
            assets: Vec::new(),
            note_exists: true,
            annotation_count: 0,
            derived: false,
            error: None,
            layout: None,
        };
        for item in [
            artifact(stable_id, canonical_rel),
            artifact(kept_id, kept_rel),
        ] {
            std::fs::write(
                root.join(crate::artifact::REGISTRY_DIR)
                    .join(format!("{}.json", item.note_id)),
                serde_json::to_string(&item).unwrap(),
            )
            .unwrap();
        }
        let store = super::ProductionStore::open(&root.join("production.sqlite")).unwrap();

        let report =
            super::consolidate_after_publish(&store, &root, stable_id, canonical_rel).unwrap();
        assert_eq!(report.merged, 1);
        assert_eq!(report.trashed, vec![same_id_rel.to_string()]);
        assert!(!root.join(same_id_rel).exists());
        assert!(root.join(canonical_rel).is_file());
        // A note the user explicitly saved with a different id keeps its own life.
        assert!(root.join(kept_rel).is_file());
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn stale_registry_path_prefers_formal_topic_and_unnumbered_source() {
        let root = std::env::temp_dir().join(format!(
            "yebian-canonical-rank-{}",
            uuid::Uuid::new_v4().simple()
        ));
        for folder in ["待整理", "更新待审", "历史"] {
            std::fs::create_dir_all(root.join(folder)).unwrap();
        }
        std::fs::create_dir_all(root.join(crate::artifact::REGISTRY_DIR)).unwrap();
        let note_id = "yn-current";
        let body = |label: &str| format!("---\nid: \"{note_id}\"\n---\n\n{label}");
        std::fs::write(root.join("待整理/当前稿.md"), body("待整理")).unwrap();
        std::fs::write(root.join("更新待审/当前稿.md"), body("更新待审")).unwrap();
        std::fs::write(root.join("历史/当前稿.md"), body("正式话题")).unwrap();
        std::fs::write(root.join("历史/当前稿 (2).md"), body("编号副本")).unwrap();
        let artifact = crate::artifact::StudioArtifact {
            artifact_id: note_id.into(),
            note_id: note_id.into(),
            source_key: "source".into(),
            note_rel_path: "待整理/已失效.md".into(),
            title: "当前稿".into(),
            status: "published".into(),
            revision: 1,
            generated_at: "2026-01-01T00:00:00Z".into(),
            source: None,
            run: None,
            usage: None,
            assets: Vec::new(),
            note_exists: true,
            annotation_count: 0,
            derived: false,
            error: None,
            layout: None,
        };
        std::fs::write(
            root.join(crate::artifact::REGISTRY_DIR)
                .join(format!("{note_id}.json")),
            serde_json::to_string(&artifact).unwrap(),
        )
        .unwrap();

        let canonical = super::select_canonical_note_file(&root, note_id).unwrap();
        assert_eq!(canonical, "历史/当前稿.md");
        let duplicates = super::duplicate_note_files(&root, note_id).unwrap();
        assert_eq!(duplicates.len(), 3);
        assert!(
            duplicates
                .iter()
                .all(|entry| entry.rel_path != "历史/当前稿.md")
        );
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn note_without_front_id_is_not_treated_as_a_same_id_copy() {
        let root = std::env::temp_dir().join(format!(
            "yebian-idless-copy-{}",
            uuid::Uuid::new_v4().simple()
        ));
        std::fs::create_dir_all(root.join("待整理")).unwrap();
        std::fs::create_dir_all(root.join("开发测试")).unwrap();
        std::fs::create_dir_all(root.join(crate::artifact::REGISTRY_DIR)).unwrap();
        let note_id = "yn-current";
        std::fs::write(
            root.join("待整理/当前稿.md"),
            "---\nid: \"yn-current\"\n---\n\n当前正文",
        )
        .unwrap();
        std::fs::write(
            root.join("开发测试/无id开发稿.md"),
            "没有 front matter 的开发记录",
        )
        .unwrap();
        let artifact = crate::artifact::StudioArtifact {
            artifact_id: note_id.into(),
            note_id: note_id.into(),
            source_key: "source".into(),
            note_rel_path: "待整理/当前稿.md".into(),
            title: "当前稿".into(),
            status: "published".into(),
            revision: 1,
            generated_at: "2026-01-01T00:00:00Z".into(),
            source: None,
            run: None,
            usage: None,
            assets: Vec::new(),
            note_exists: true,
            annotation_count: 0,
            derived: false,
            error: None,
            layout: None,
        };
        std::fs::write(
            root.join(crate::artifact::REGISTRY_DIR)
                .join(format!("{note_id}.json")),
            serde_json::to_string(&artifact).unwrap(),
        )
        .unwrap();

        let duplicates = super::duplicate_note_files(&root, note_id).unwrap();
        assert!(duplicates.is_empty());
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn same_source_url_ignores_slash_prefix_and_share_tokens() {
        assert!(super::same_source_url(
            "https://www.bilibili.com/video/BV1abcDEF123/",
            "https://www.bilibili.com/video/BV1abcDEF123",
        ));
        assert!(super::same_source_url(
            "【视频标题】 https://www.bilibili.com/video/BV1abcDEF123/?share_source=copy_web",
            "https://www.bilibili.com/video/BV1abcDEF123/?vd_source=other",
        ));
        assert!(!super::same_source_url(
            "https://www.bilibili.com/video/BV1abcDEF123",
            "https://www.bilibili.com/video/BV1xyzABC789",
        ));
        assert!(!super::same_source_url("", ""));
    }

    #[test]
    fn consolidating_a_legacy_note_adopts_it_into_the_registry() {
        let root = std::env::temp_dir().join(format!(
            "yebian-legacy-adopt-{}",
            uuid::Uuid::new_v4().simple()
        ));
        std::fs::create_dir_all(root.join("待整理")).unwrap();
        std::fs::create_dir_all(root.join("更新待审")).unwrap();
        let canonical = "待整理/旧稿.md";
        let copy = "更新待审/旧稿 (2).md";
        std::fs::write(
            root.join(canonical),
            "---\nid: \"yn-legacy\"\n标题: \"同一题\"\n类型: \"视频笔记\"\n来源: \"B站\"\n作者: \"频道\"\n原始链接: \"https://www.bilibili.com/video/BVlegacy\"\n---\n\n保留正文",
        )
        .unwrap();
        std::fs::write(
            root.join(copy),
            "---\nid: \"yn-legacy-copy\"\n标题: \"同一题\"\n类型: \"视频笔记\"\n来源: \"B站\"\n作者: \"频道\"\n原始链接: \"https://www.bilibili.com/video/BVlegacy\"\n---\n\n旧稿正文",
        )
        .unwrap();

        assert!(crate::artifact::registry_for_note(&root, "yn-legacy").is_none());
        let duplicates = super::duplicate_note_files(&root, "yn-legacy").unwrap();
        assert_eq!(duplicates.len(), 1);
        assert_eq!(duplicates[0].rel_path, copy);

        let report = super::consolidate_note_versions(&root, "yn-legacy", &[]).unwrap();
        assert_eq!(report.merged, 1);
        let artifact =
            crate::artifact::registry_for_note(&root, "yn-legacy").expect("adopted artifact");
        assert_eq!(artifact.note_rel_path, canonical);
        assert_eq!(artifact.revision, 0);
        assert!(!root.join(copy).exists());
        let snapshots = std::fs::read_dir(root.join(".yebian/versions/yn-legacy"))
            .unwrap()
            .flatten()
            .filter(|entry| {
                entry
                    .file_name()
                    .to_string_lossy()
                    .starts_with("manual-consolidated-")
            })
            .count();
        assert_eq!(snapshots, 1);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn detects_same_title_and_url_copy_without_a_registry_entry() {
        let root = std::env::temp_dir().join(format!(
            "yebian-same-title-copy-{}",
            uuid::Uuid::new_v4().simple()
        ));
        std::fs::create_dir_all(root.join("待整理")).unwrap();
        std::fs::create_dir_all(root.join("历史")).unwrap();
        std::fs::create_dir_all(root.join(crate::artifact::REGISTRY_DIR)).unwrap();
        let note_id = "yn-current";
        let canonical_rel = "待整理/当前稿.md";
        let copy_rel = "历史/当前稿.md";
        std::fs::write(
            root.join(canonical_rel),
            "---\nid: \"yn-current\"\n---\n\n当前正文",
        )
        .unwrap();
        std::fs::write(
            root.join(copy_rel),
            "---\nid: \"yn-legacy\"\n标题: \"当前稿\"\n原始链接: \"https://www.bilibili.com/video/BV1test\"\n---\n\n旧正文",
        )
        .unwrap();
        let artifact = crate::artifact::StudioArtifact {
            artifact_id: note_id.into(),
            note_id: note_id.into(),
            source_key: "source".into(),
            note_rel_path: canonical_rel.into(),
            title: "当前稿".into(),
            status: "published".into(),
            revision: 1,
            generated_at: "2026-01-01T00:00:00Z".into(),
            source: Some(crate::artifact::ArtifactSource {
                kind: "bili".into(),
                label: "B站".into(),
                url: "https://www.bilibili.com/video/BV1test".into(),
                ..Default::default()
            }),
            run: None,
            usage: None,
            assets: Vec::new(),
            note_exists: true,
            annotation_count: 0,
            derived: false,
            error: None,
            layout: None,
        };
        std::fs::write(
            root.join(crate::artifact::REGISTRY_DIR)
                .join(format!("{note_id}.json")),
            serde_json::to_string(&artifact).unwrap(),
        )
        .unwrap();

        let duplicates = super::duplicate_note_files(&root, note_id).unwrap();
        assert_eq!(duplicates.len(), 1);
        assert_eq!(duplicates[0].rel_path, copy_rel);
        assert_eq!(duplicates[0].reason, "同标题旧稿");
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn cost_breakdown_marks_asr_unpriced_until_a_price_is_set() {
        let usage = super::Usage {
            prompt_tokens: 100,
            completion_tokens: 50,
            audio_seconds: 120.0,
            estimated_cost: 0.50,
            currency: "CNY".into(),
            priced: true,
            ..Default::default()
        };
        let unpriced = super::cost_from_usage(&usage, 0.0, false, "none", 7.2);
        assert_eq!(unpriced.ai_cost, 0.50);
        assert_eq!(unpriced.ai_cost_source, "catalog");
        assert_eq!(unpriced.asr_cost, 0.0);
        assert!(!unpriced.asr_priced);
        assert!(!unpriced.fully_priced);

        let current = super::cost_from_usage(&usage, 1.0, false, "current", 7.2);
        assert!((current.asr_cost - 2.0).abs() < 1e-9);
        assert!((current.ai_cost - 0.50).abs() < 1e-9);
        assert!((current.total_cost - 2.50).abs() < 1e-9);
        assert!(current.fully_priced);

        let priced = super::cost_from_usage(
            &super::Usage {
                estimated_cost: 2.50,
                ..usage.clone()
            },
            1.0,
            true,
            "job",
            7.2,
        );
        assert!((priced.asr_cost - 2.0).abs() < 1e-9);
        assert!((priced.ai_cost - 0.50).abs() < 1e-9);
        assert!((priced.total_cost - 2.50).abs() < 1e-9);
        assert!(priced.fully_priced);

        let actual = super::cost_from_usage(
            &super::Usage {
                provider_cost: 0.01,
                provider_currency: "USD".into(),
                ..usage.clone()
            },
            1.0,
            false,
            "current",
            7.2,
        );
        assert!((actual.ai_cost - 0.072).abs() < 1e-9);
        assert_eq!(actual.ai_cost_source, "provider");
    }
}
