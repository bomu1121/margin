use std::collections::HashMap;
use std::path::Path;

use chrono::{Datelike, Local, TimeZone};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{Connection, OptionalExtension, params};
use sha2::{Digest, Sha256};

use super::{
    CheckpointRow, Job, JobConfig, JobOptions, JobResult, JobStep, LogEntry, ModelPrice,
    ProductionSettings, PromptEntry, PromptVersion, RunArtifact, RunGraph, RunNode, SaveSettings,
    SeenVideo, SourceSpec, StartJobRequest, Subscription, SubscriptionFilters, SubscriptionInput,
    Usage,
};
use crate::production::checkpoint::PIPELINE_VERSION;
use crate::production::templates::{self, TemplateInfo};

#[derive(Clone)]
pub struct ProductionStore {
    conn: Arc<Mutex<Connection>>,
}

const DEFAULT_AI_BASE: &str = "https://api.deepseek.com/v1";
const DEFAULT_AI_MODEL: &str = "deepseek-v4-pro";
const DEFAULT_ASR_BASE: &str = "https://api.xiaomimimo.com/v1";
const DEFAULT_ASR_MODEL: &str = "mimo-v2.5-asr";

pub fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as i64)
        .unwrap_or(0)
}

fn db_err(error: rusqlite::Error) -> String {
    error.to_string()
}

impl ProductionStore {
    pub fn annotation_count(&self, note_id: &str) -> Result<usize, String> {
        let conn = self.conn.lock().map_err(|_| "数据库繁忙".to_string())?;
        let count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM annotations WHERE note_id = ?1",
                params![note_id],
                |row| row.get(0),
            )
            .map_err(db_err)?;
        Ok(count.max(0) as usize)
    }

    pub fn open(path: &Path) -> Result<Self, String> {
        let conn = Connection::open(path).map_err(db_err)?;
        conn.execute_batch(
            "
            PRAGMA journal_mode = WAL;
            PRAGMA synchronous = NORMAL;
            PRAGMA busy_timeout = 30000;

            CREATE TABLE IF NOT EXISTS settings (
              key TEXT PRIMARY KEY,
              value TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS production_jobs (
              id TEXT PRIMARY KEY,
              title TEXT NOT NULL,
              template_id TEXT NOT NULL,
              source_kind TEXT NOT NULL,
              provider TEXT NOT NULL DEFAULT '',
              model TEXT NOT NULL DEFAULT '',
              source_json TEXT NOT NULL,
              options_json TEXT NOT NULL,
              status TEXT NOT NULL,
              progress INTEGER NOT NULL DEFAULT 0,
              current_step TEXT NOT NULL DEFAULT '',
              error TEXT NOT NULL DEFAULT '',
              note_id TEXT NOT NULL DEFAULT '',
              note_rel_path TEXT NOT NULL DEFAULT '',
              result_json TEXT NOT NULL DEFAULT '',
              usage_json TEXT NOT NULL DEFAULT '{}',
              created_at INTEGER NOT NULL,
              updated_at INTEGER NOT NULL,
              started_at INTEGER NOT NULL DEFAULT 0,
              finished_at INTEGER NOT NULL DEFAULT 0
            );
            CREATE INDEX IF NOT EXISTS idx_production_jobs_created
              ON production_jobs(created_at DESC);

            -- One-off AI calls that are not production jobs (today: the
            -- Jiangshan map context). Keeping them in a separate ledger means
            -- the monthly budget includes them without inventing fake jobs.
            CREATE TABLE IF NOT EXISTS production_usage_events (
              id TEXT PRIMARY KEY,
              kind TEXT NOT NULL,
              label TEXT NOT NULL DEFAULT '',
              provider TEXT NOT NULL DEFAULT '',
              model TEXT NOT NULL DEFAULT '',
              prompt_tokens INTEGER NOT NULL DEFAULT 0,
              completion_tokens INTEGER NOT NULL DEFAULT 0,
              estimated_cost REAL NOT NULL DEFAULT 0,
              currency TEXT NOT NULL DEFAULT '',
              priced INTEGER NOT NULL DEFAULT 0,
              created_at INTEGER NOT NULL
            );
            CREATE INDEX IF NOT EXISTS idx_production_usage_created
              ON production_usage_events(created_at DESC);

            CREATE TABLE IF NOT EXISTS production_steps (
              job_id TEXT NOT NULL,
              idx INTEGER NOT NULL,
              key TEXT NOT NULL,
              label TEXT NOT NULL,
              status TEXT NOT NULL,
              detail TEXT NOT NULL DEFAULT '',
              PRIMARY KEY (job_id, idx)
            );

            CREATE TABLE IF NOT EXISTS production_run_nodes (
              job_id TEXT NOT NULL,
              node_key TEXT NOT NULL,
              label TEXT NOT NULL DEFAULT '',
              status TEXT NOT NULL DEFAULT 'queued',
              attempt INTEGER NOT NULL DEFAULT 1,
              started_at INTEGER NOT NULL DEFAULT 0,
              ended_at INTEGER NOT NULL DEFAULT 0,
              base_tokens INTEGER NOT NULL DEFAULT 0,
              base_cost REAL NOT NULL DEFAULT 0,
              tokens INTEGER NOT NULL DEFAULT 0,
              cost REAL NOT NULL DEFAULT 0,
              summary TEXT NOT NULL DEFAULT '',
              error TEXT NOT NULL DEFAULT '',
              PRIMARY KEY (job_id, node_key)
            );

            CREATE TABLE IF NOT EXISTS production_run_artifacts (
              id INTEGER PRIMARY KEY AUTOINCREMENT,
              job_id TEXT NOT NULL,
              node_key TEXT NOT NULL,
              kind TEXT NOT NULL,
              name TEXT NOT NULL,
              path TEXT NOT NULL,
              bytes INTEGER NOT NULL DEFAULT 0,
              sha256 TEXT NOT NULL DEFAULT '',
              meta TEXT NOT NULL DEFAULT '{}',
              created_at INTEGER NOT NULL
            );
            CREATE INDEX IF NOT EXISTS idx_run_artifacts_job
              ON production_run_artifacts(job_id, id);

            CREATE TABLE IF NOT EXISTS production_logs (
              id INTEGER PRIMARY KEY AUTOINCREMENT,
              job_id TEXT NOT NULL,
              step_index INTEGER,
              level TEXT NOT NULL,
              message TEXT NOT NULL,
              created_at INTEGER NOT NULL
            );
            CREATE INDEX IF NOT EXISTS idx_production_logs_job
              ON production_logs(job_id, id);

            CREATE TABLE IF NOT EXISTS production_prompts (
              id TEXT PRIMARY KEY,
              name TEXT NOT NULL,
              description TEXT NOT NULL DEFAULT '',
              system TEXT NOT NULL,
              created_at INTEGER NOT NULL,
              updated_at INTEGER NOT NULL
            );

            CREATE TABLE IF NOT EXISTS production_prompt_versions (
              id INTEGER PRIMARY KEY AUTOINCREMENT,
              prompt_id TEXT NOT NULL,
              version INTEGER NOT NULL,
              name TEXT NOT NULL,
              description TEXT NOT NULL DEFAULT '',
              system TEXT NOT NULL,
              created_at INTEGER NOT NULL,
              UNIQUE(prompt_id, version)
            );
            CREATE INDEX IF NOT EXISTS idx_prompt_versions_prompt
              ON production_prompt_versions(prompt_id, version DESC);

            CREATE TABLE IF NOT EXISTS production_model_prices (
              provider TEXT NOT NULL,
              model TEXT NOT NULL,
              input_cny REAL NOT NULL,
              output_cny REAL NOT NULL,
              updated_at INTEGER NOT NULL,
              PRIMARY KEY (provider, model)
            );

            CREATE TABLE IF NOT EXISTS production_checkpoints (
              job_id TEXT NOT NULL,
              unit_key TEXT NOT NULL,
              step_key TEXT NOT NULL,
              kind TEXT NOT NULL,
              input_hash TEXT NOT NULL,
              payload_json TEXT NOT NULL,
              usage_json TEXT NOT NULL DEFAULT '{}',
              payload_bytes INTEGER NOT NULL DEFAULT 0,
              created_at INTEGER NOT NULL,
              updated_at INTEGER NOT NULL,
              PRIMARY KEY (job_id, unit_key)
            );
            CREATE INDEX IF NOT EXISTS idx_production_checkpoints_step
              ON production_checkpoints(job_id, step_key, created_at);

            CREATE TABLE IF NOT EXISTS production_subscriptions (
              id TEXT PRIMARY KEY,
              vault_path TEXT NOT NULL,
              kind TEXT NOT NULL DEFAULT 'up',
              media_id INTEGER NOT NULL DEFAULT 0,
              mid INTEGER NOT NULL,
              name TEXT NOT NULL,
              avatar TEXT NOT NULL DEFAULT '',
              enabled INTEGER NOT NULL DEFAULT 1,
              interval_minutes INTEGER NOT NULL DEFAULT 30,
              template_id TEXT NOT NULL DEFAULT 'video-note',
              prompt TEXT NOT NULL DEFAULT '速览版',
              filters_json TEXT NOT NULL DEFAULT '{}',
              auto_classify INTEGER NOT NULL DEFAULT 0,
              target_folder TEXT NOT NULL DEFAULT '',
              baseline_at INTEGER NOT NULL DEFAULT 0,
              last_checked_at INTEGER NOT NULL DEFAULT 0,
              next_check_at INTEGER NOT NULL DEFAULT 0,
              last_error TEXT NOT NULL DEFAULT '',
              last_message TEXT NOT NULL DEFAULT '',
              consecutive_failures INTEGER NOT NULL DEFAULT 0,
              created_at INTEGER NOT NULL,
              updated_at INTEGER NOT NULL,
              UNIQUE(vault_path, mid)
            );
            CREATE INDEX IF NOT EXISTS idx_production_subscriptions_due
              ON production_subscriptions(vault_path, enabled, next_check_at);

            CREATE TABLE IF NOT EXISTS production_seen_videos (
              vault_path TEXT NOT NULL,
              mid INTEGER NOT NULL,
              bvid TEXT NOT NULL,
              title TEXT NOT NULL DEFAULT '',
              author TEXT NOT NULL DEFAULT '',
              pubdate INTEGER NOT NULL DEFAULT 0,
              duration INTEGER NOT NULL DEFAULT 0,
              cover TEXT NOT NULL DEFAULT '',
              status TEXT NOT NULL,
              job_id TEXT NOT NULL DEFAULT '',
              note_id TEXT NOT NULL DEFAULT '',
              first_seen_at INTEGER NOT NULL,
              updated_at INTEGER NOT NULL,
              fav_time INTEGER NOT NULL DEFAULT 0,
              classified_template TEXT NOT NULL DEFAULT '',
              PRIMARY KEY(vault_path, mid, bvid)
            );
            CREATE INDEX IF NOT EXISTS idx_production_seen_latest
              ON production_seen_videos(vault_path, mid, pubdate DESC);
            CREATE INDEX IF NOT EXISTS idx_production_seen_day
              ON production_seen_videos(vault_path, status, first_seen_at);

            CREATE TABLE IF NOT EXISTS note_new (
              note_id TEXT PRIMARY KEY,
              created_at INTEGER NOT NULL
            );
            ",
        )
        .map_err(db_err)?;
        ensure_column(
            &conn,
            "production_jobs",
            "provider",
            "TEXT NOT NULL DEFAULT ''",
        )?;
        ensure_column(
            &conn,
            "production_jobs",
            "model",
            "TEXT NOT NULL DEFAULT ''",
        )?;
        ensure_column(
            &conn,
            "production_jobs",
            "vault_path",
            "TEXT NOT NULL DEFAULT ''",
        )?;
        ensure_column(
            &conn,
            "production_jobs",
            "config_json",
            "TEXT NOT NULL DEFAULT ''",
        )?;
        ensure_column(
            &conn,
            "production_jobs",
            "checkpoint_at",
            "INTEGER NOT NULL DEFAULT 0",
        )?;
        ensure_column(
            &conn,
            "production_jobs",
            "auto",
            "INTEGER NOT NULL DEFAULT 0",
        )?;
        ensure_column(
            &conn,
            "production_jobs",
            "retry_count",
            "INTEGER NOT NULL DEFAULT 0",
        )?;
        ensure_column(
            &conn,
            "production_jobs",
            "next_retry_at",
            "INTEGER NOT NULL DEFAULT 0",
        )?;
        ensure_column(
            &conn,
            "production_jobs",
            "last_error_kind",
            "TEXT NOT NULL DEFAULT ''",
        )?;
        // The note engine replaced the webview pending-task handoff.
        let _ = conn.execute("DROP TABLE IF EXISTS production_agent_tasks", []);
        ensure_column(
            &conn,
            "production_subscriptions",
            "last_message",
            "TEXT NOT NULL DEFAULT ''",
        )?;
        ensure_column(
            &conn,
            "production_subscriptions",
            "kind",
            "TEXT NOT NULL DEFAULT 'up'",
        )?;
        ensure_column(
            &conn,
            "production_subscriptions",
            "media_id",
            "INTEGER NOT NULL DEFAULT 0",
        )?;
        ensure_column(
            &conn,
            "production_subscriptions",
            "auto_classify",
            "INTEGER NOT NULL DEFAULT 0",
        )?;
        ensure_column(
            &conn,
            "production_subscriptions",
            "target_folder",
            "TEXT NOT NULL DEFAULT ''",
        )?;
        ensure_column(
            &conn,
            "production_seen_videos",
            "attempts",
            "INTEGER NOT NULL DEFAULT 0",
        )?;
        ensure_column(
            &conn,
            "production_seen_videos",
            "last_error",
            "TEXT NOT NULL DEFAULT ''",
        )?;
        ensure_column(
            &conn,
            "production_seen_videos",
            "next_attempt_at",
            "INTEGER NOT NULL DEFAULT 0",
        )?;
        ensure_column(
            &conn,
            "production_seen_videos",
            "finished_at",
            "INTEGER NOT NULL DEFAULT 0",
        )?;
        ensure_column(
            &conn,
            "production_seen_videos",
            "fav_time",
            "INTEGER NOT NULL DEFAULT 0",
        )?;
        ensure_column(
            &conn,
            "production_seen_videos",
            "classified_template",
            "TEXT NOT NULL DEFAULT ''",
        )?;
        ensure_column(
            &conn,
            "production_seen_videos",
            "author",
            "TEXT NOT NULL DEFAULT ''",
        )?;
        migrate_auto_daily_cap(&conn)?;
        // Existing auto jobs were created before the dedicated column existed.
        // Their options_json still carries the flag, so backfill once instead
        // of teaching every query to parse JSON.
        conn.execute(
            "UPDATE production_jobs SET auto = 1
             WHERE auto = 0 AND options_json LIKE '%\"auto\":true%'",
            [],
        )
        .map_err(db_err)?;
        conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_production_jobs_retry
             ON production_jobs(auto, status, next_retry_at)",
            [],
        )
        .map_err(db_err)?;
        conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_production_seen_retry
             ON production_seen_videos(vault_path, status, next_attempt_at)",
            [],
        )
        .map_err(db_err)?;
        migrate_ai_key(&conn)?;
        migrate_default_template(&conn)?;
        migrate_visual_layout_default(&conn)?;
        migrate_subscription_chain(&conn)?;
        conn.execute(
            "INSERT INTO production_prompt_versions (prompt_id, version, name, description, system, created_at)
             SELECT id, 1, name, description, system, updated_at FROM production_prompts
             WHERE NOT EXISTS (SELECT 1 FROM production_prompt_versions WHERE prompt_id = production_prompts.id)",
            [],
        )
        .map_err(db_err)?;
        Ok(Self {
            conn: Arc::new(Mutex::new(conn)),
        })
    }

    fn lock(&self) -> Result<std::sync::MutexGuard<'_, Connection>, String> {
        self.conn
            .lock()
            .map_err(|_| "production database lock poisoned".to_string())
    }

    pub fn get_setting(&self, key: &str) -> Result<Option<String>, String> {
        let conn = self.lock()?;
        conn.query_row(
            "SELECT value FROM settings WHERE key = ?1",
            params![key],
            |row| row.get(0),
        )
        .optional()
        .map_err(db_err)
    }

    pub fn set_setting(&self, key: &str, value: &str) -> Result<(), String> {
        let conn = self.lock()?;
        conn.execute(
            "INSERT INTO settings (key, value) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![key, value],
        )
        .map_err(db_err)?;
        Ok(())
    }

    pub fn ai_key(&self, provider: &str) -> String {
        self.get_setting(&format!("production.ai.api_key.{provider}"))
            .ok()
            .flatten()
            .unwrap_or_default()
    }

    fn setting_or(&self, key: &str, fallback: &str) -> String {
        self.get_setting(key)
            .ok()
            .flatten()
            .unwrap_or_else(|| fallback.to_string())
    }

    fn setting_number(&self, key: &str, fallback: f64) -> f64 {
        self.get_setting(key)
            .ok()
            .flatten()
            .and_then(|value| value.parse::<f64>().ok())
            .unwrap_or(fallback)
    }

    fn setting_bool(&self, key: &str, fallback: bool) -> bool {
        self.get_setting(key)
            .ok()
            .flatten()
            .map(|value| value == "1" || value.eq_ignore_ascii_case("true"))
            .unwrap_or(fallback)
    }

    pub fn settings(&self) -> ProductionSettings {
        let account: Option<super::BiliAccount> = self
            .get_setting("production.bili.account")
            .ok()
            .flatten()
            .and_then(|raw| serde_json::from_str(&raw).ok());
        let cookies = self
            .get_setting("production.bili.cookies")
            .ok()
            .flatten()
            .unwrap_or_default();
        let ai_provider = self.setting_or("production.ai.provider", "deepseek");
        let asr_engine = self.setting_or("production.asr.engine", "mimo");
        let asr_model = self.setting_or("production.asr.model", DEFAULT_ASR_MODEL);
        let asr_price_per_minute =
            crate::production::providers::known_asr_price_per_minute(&asr_engine, &asr_model)
                .unwrap_or(0.0);
        ProductionSettings {
            has_ai_key: !self.ai_key(&ai_provider).is_empty(),
            ai_provider,
            ai_protocol: self.setting_or("production.ai.protocol", "openai"),
            ai_base_url: self.setting_or("production.ai.base_url", DEFAULT_AI_BASE),
            ai_model: self.setting_or("production.ai.model", DEFAULT_AI_MODEL),
            ai_exchange_rate: self
                .setting_number("production.ai.exchange_rate", 7.2)
                .max(0.01),
            monthly_budget_cny: self.setting_number("production.monthly_budget_cny", 0.0),
            asr_engine,
            asr_base_url: self.setting_or("production.asr.base_url", DEFAULT_ASR_BASE),
            asr_model,
            has_asr_key: !self
                .get_setting("production.asr.api_key")
                .ok()
                .flatten()
                .unwrap_or_default()
                .is_empty(),
            asr_fallback_base_url: self.setting_or("production.asr.fallback.base_url", ""),
            asr_fallback_model: self.setting_or("production.asr.fallback.model", "whisper-small"),
            has_asr_fallback_key: !self
                .get_setting("production.asr.fallback.api_key")
                .ok()
                .flatten()
                .unwrap_or_default()
                .is_empty(),
            asr_price_per_minute,
            search_provider: self.setting_or("production.search.provider", "deepseek"),
            has_search_key: !self
                .get_setting("production.search.api_key")
                .ok()
                .flatten()
                .unwrap_or_default()
                .is_empty(),
            has_ctext_key: !self
                .get_setting("production.history.ctext_api_key")
                .ok()
                .flatten()
                .unwrap_or_default()
                .is_empty(),
            search_max_results: self
                .setting_number("production.search.max_results", 5.0)
                .max(1.0) as u32,
            rag_enabled: self.setting_bool("production.rag.enabled", true),
            rag_base_url: self
                .setting_or("production.rag.base_url", "https://api.siliconflow.cn/v1"),
            rag_embedding_model: self.setting_or("production.rag.embedding_model", "BAAI/bge-m3"),
            rag_rerank_model: self
                .setting_or("production.rag.rerank_model", "BAAI/bge-reranker-v2-m3"),
            has_rag_key: !self
                .get_setting("production.rag.api_key")
                .ok()
                .flatten()
                .unwrap_or_default()
                .is_empty(),
            visual_enabled: self.setting_bool("production.visual.judge.enabled", true),
            visual_base_url: self.setting_or("production.visual.judge.base_url", ""),
            visual_model: self.setting_or("production.visual.judge.model", ""),
            has_visual_key: [
                "production.visual.judge.api_key",
                "production.screen.api_key",
                "production.rag.api_key",
            ]
            .iter()
            .any(|key| {
                !self
                    .get_setting(key)
                    .ok()
                    .flatten()
                    .unwrap_or_default()
                    .is_empty()
            }),
            visual_skill: self.setting_or("production.visual.skill", ""),
            visual_layout: self.setting_bool("production.visual.layout", false),
            bili_logged_in: !cookies.is_empty(),
            bili_name: account
                .as_ref()
                .map(|item| item.name.clone())
                .unwrap_or_default(),
            bili_mid: account.as_ref().map(|item| item.mid).unwrap_or(0),
            default_template: self.setting_or("production.default_template", "ai-note"),
            retries: self.setting_number("production.retries", 2.0).max(0.0) as u32,
            notify: self.setting_bool("production.notify", true),
            sound: self.setting_bool("production.sound", true),
            ffmpeg_path: self.setting_or("production.ffmpeg_path", ""),
            default_prompt: self.setting_or("production.default_prompt", "速览版"),
            default_fields: self
                .get_setting("production.default_fields")
                .ok()
                .flatten()
                .and_then(|raw| serde_json::from_str(&raw).ok())
                .unwrap_or_else(|| vec!["人物".into(), "事件".into()]),
            glossary: super::terms::load_glossary(self, &[]).terms,
        }
    }

    pub fn save_settings(&self, input: &SaveSettings) -> Result<(), String> {
        let pairs: Vec<(&str, Option<String>)> = vec![
            ("production.ai.provider", input.ai_provider.clone()),
            ("production.ai.protocol", input.ai_protocol.clone()),
            ("production.ai.base_url", input.ai_base_url.clone()),
            ("production.ai.model", input.ai_model.clone()),
            ("production.asr.engine", input.asr_engine.clone()),
            ("production.asr.base_url", input.asr_base_url.clone()),
            ("production.asr.model", input.asr_model.clone()),
            (
                "production.asr.fallback.base_url",
                input.asr_fallback_base_url.clone(),
            ),
            (
                "production.asr.fallback.model",
                input.asr_fallback_model.clone(),
            ),
            (
                "production.asr.fallback.api_key",
                input
                    .asr_fallback_key
                    .clone()
                    .filter(|value| !value.trim().is_empty()),
            ),
            ("production.search.provider", input.search_provider.clone()),
            (
                "production.default_template",
                input.default_template.clone(),
            ),
            ("production.default_prompt", input.default_prompt.clone()),
            ("production.ffmpeg_path", input.ffmpeg_path.clone()),
            (
                "production.asr.api_key",
                input
                    .asr_key
                    .clone()
                    .filter(|value| !value.trim().is_empty()),
            ),
            (
                "production.search.api_key",
                input
                    .search_key
                    .clone()
                    .filter(|value| !value.trim().is_empty()),
            ),
            (
                "production.history.ctext_api_key",
                input
                    .ctext_key
                    .clone()
                    .filter(|value| !value.trim().is_empty()),
            ),
            (
                "production.ai.exchange_rate",
                input.ai_exchange_rate.map(|value| value.to_string()),
            ),
            (
                "production.monthly_budget_cny",
                input.monthly_budget_cny.map(|value| value.to_string()),
            ),
            (
                "production.asr.price_per_minute",
                input.asr_price_per_minute.map(|value| value.to_string()),
            ),
            ("production.rag.base_url", input.rag_base_url.clone()),
            (
                "production.rag.embedding_model",
                input.rag_embedding_model.clone(),
            ),
            (
                "production.rag.rerank_model",
                input.rag_rerank_model.clone(),
            ),
            (
                "production.visual.judge.base_url",
                input.visual_base_url.clone(),
            ),
            ("production.visual.judge.model", input.visual_model.clone()),
        ];
        for (key, value) in pairs {
            if let Some(value) = value {
                self.set_setting(key, value.trim())?;
            }
        }
        if let Some(key) = input
            .ai_key
            .as_ref()
            .filter(|value| !value.trim().is_empty())
        {
            let provider = input
                .ai_provider
                .clone()
                .unwrap_or_else(|| self.setting_or("production.ai.provider", "deepseek"));
            self.set_setting(&format!("production.ai.api_key.{provider}"), key.trim())?;
        }
        if let Some(value) = input.search_max_results {
            self.set_setting("production.search.max_results", &value.max(1).to_string())?;
        }
        if let Some(value) = input.retries {
            self.set_setting("production.retries", &value.to_string())?;
        }
        if let Some(value) = input.notify {
            self.set_setting("production.notify", if value { "1" } else { "0" })?;
        }
        if let Some(value) = input.sound {
            self.set_setting("production.sound", if value { "1" } else { "0" })?;
        }
        if let Some(value) = input.rag_enabled {
            self.set_setting("production.rag.enabled", if value { "1" } else { "0" })?;
        }
        if let Some(key) = input
            .rag_key
            .as_ref()
            .filter(|value| !value.trim().is_empty())
        {
            self.set_setting("production.rag.api_key", key.trim())?;
        }
        if let Some(value) = input.visual_enabled {
            self.set_setting(
                "production.visual.judge.enabled",
                if value { "1" } else { "0" },
            )?;
        }
        if let Some(value) = &input.visual_skill {
            let value = value.trim();
            if !value.is_empty() && !super::visual_skills::valid_skill_id(value) {
                return Err("视觉 Skill id 无效".into());
            }
            self.set_setting("production.visual.skill", value)?;
        }
        if let Some(value) = input.visual_layout {
            self.set_setting("production.visual.layout", if value { "1" } else { "0" })?;
        }
        if let Some(key) = input
            .visual_key
            .as_ref()
            .filter(|value| !value.trim().is_empty())
        {
            self.set_setting("production.visual.judge.api_key", key.trim())?;
        }
        if let Some(fields) = &input.default_fields {
            self.set_setting(
                "production.default_fields",
                &serde_json::to_string(fields).map_err(|e| e.to_string())?,
            )?;
        }
        if let Some(items) = &input.glossary {
            if items.len() > 100 {
                return Err("术语表最多 100 条".into());
            }
            let mut terms = Vec::with_capacity(items.len());
            for item in items {
                let canonical = item.canonical.trim();
                if canonical.is_empty() {
                    return Err("术语规范名不能为空".into());
                }
                if canonical.chars().count() > 80 {
                    return Err(format!("术语规范名最多 80 字：{canonical}"));
                }
                let aliases: Vec<String> = item
                    .aliases
                    .iter()
                    .map(|value| value.trim().to_string())
                    .filter(|value| !value.is_empty())
                    .collect();
                if aliases.len() > 20 || aliases.iter().any(|value| value.chars().count() > 80) {
                    return Err(format!(
                        "术语「{canonical}」的别名最多 20 个、每个最多 80 字"
                    ));
                }
                let context: Vec<String> = item
                    .context
                    .iter()
                    .map(|value| value.trim().to_string())
                    .filter(|value| !value.is_empty())
                    .collect();
                if context.len() > 20 || context.iter().any(|value| value.chars().count() > 80) {
                    return Err(format!(
                        "术语「{canonical}」的上下文词最多 20 个、每个最多 80 字"
                    ));
                }
                terms.push(super::terms::GlossaryTerm {
                    canonical: canonical.to_string(),
                    aliases,
                    context,
                    ambiguous: item.ambiguous,
                });
            }
            self.set_setting(
                "production.glossary",
                &serde_json::to_string(&super::terms::Glossary { terms })
                    .map_err(|e| e.to_string())?,
            )?;
        }
        Ok(())
    }

    pub fn note_id_for(template_id: &str, source: &SourceSpec) -> String {
        let _ = template_id;
        stable_note_id(&source_key(source))
    }

    pub fn source_key_for(source: &SourceSpec) -> String {
        source_key(source)
    }

    /// Resolve the note that should receive the next revision for this source.
    /// The template is deliberately not part of the identity: AI 成稿、技术笔记
    /// 和旧式流水线读同一段素材时，都应该落在同一篇笔记的历史里。
    pub fn resolve_note_id(&self, root: &Path, template_id: &str, source: &SourceSpec) -> String {
        let key = source_key(source);
        if let Some(note_id) = self.existing_note_for_source(root, &source.kind, &key) {
            return note_id;
        }
        let legacy = legacy_note_id(template_id, &key);
        if crate::artifact::registry_for_note(root, &legacy).is_some() {
            return legacy;
        }
        // Notes produced by an older build have a template-derived id and no
        // registry entry. Adopt the same-source file instead of creating a
        // second note with the new stable id.
        if let Some(note_id) = existing_note_in_vault(root, &source.kind, &key) {
            if let Err(error) = super::ensure_legacy_artifact(root, &note_id, None) {
                log::warn!("failed to adopt legacy note {note_id}: {error}");
            }
            return note_id;
        }
        stable_note_id(&key)
    }

    /// A job resolves its note identity before it reaches the front of the
    /// production gate. If a same-source note is restored or moved into the
    /// vault while the job is waiting, or a retry runs long after its first
    /// attempt, publishing would only see the stale note id and create a
    /// numbered copy. Re-resolve before the job starts and again right before
    /// publishing, so a delayed task writes into the note that now exists.
    pub fn reconcile_note_binding(&self, root: &Path, job: &mut Job) -> Result<bool, String> {
        if job.note_id.trim().is_empty() {
            return Ok(false);
        }
        // Knowledge-expansion jobs always create a new child note; adopting a
        // note with the same material would overwrite an earlier branch.
        if job.template_id == "expand-note" {
            return Ok(false);
        }
        if note_file_for_id(root, &job.note_id).is_some() {
            return Ok(false);
        }
        let resolved = self.resolve_note_id(root, &job.template_id, &job.source);
        if resolved == job.note_id {
            return Ok(false);
        }
        let Some(path) = note_file_for_id(root, &resolved) else {
            return Ok(false);
        };
        let rel_path = crate::vault::rel_path(&path, root);
        let changed = self
            .lock()?
            .execute(
                "UPDATE production_jobs
                 SET note_id = ?2, note_rel_path = ?3, updated_at = ?4
                 WHERE id = ?1 AND status IN ('queued', 'running')",
                params![job.id, resolved, rel_path, now_ms()],
            )
            .map_err(db_err)?;
        if changed == 0 {
            return Ok(false);
        }
        job.note_id = resolved;
        job.note_rel_path = rel_path;
        Ok(true)
    }

    fn existing_note_for_source(&self, root: &Path, kind: &str, key: &str) -> Option<String> {
        let registry: HashMap<String, crate::artifact::StudioArtifact> =
            crate::artifact::read_registry(root)
                .into_iter()
                .map(|artifact| (artifact.note_id.clone(), artifact))
                .collect();
        let mut matches: Vec<&crate::artifact::StudioArtifact> = registry
            .values()
            .filter(|artifact| {
                let same_key = artifact.source_key == key && !key.is_empty();
                let same_url = kind == "bili"
                    && artifact.source.as_ref().is_some_and(|source| {
                        super::same_source_url(&source.url, source_url_from_key(key))
                    });
                let has_note = !artifact.note_rel_path.is_empty()
                    && root.join(&artifact.note_rel_path).is_file();
                (same_key || same_url) && has_note
            })
            .collect();
        matches.sort_by(|left, right| left.generated_at.cmp(&right.generated_at));
        if let Some(artifact) = matches.first() {
            return Some(artifact.note_id.clone());
        }
        let conn = self.lock().ok()?;
        let mut statement = conn
            .prepare(
                "SELECT note_id, source_json FROM production_jobs
                 WHERE vault_path = ?1 AND source_kind = ?2 ORDER BY created_at ASC",
            )
            .ok()?;
        let rows = statement
            .query_map(params![root.to_string_lossy().to_string(), kind], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })
            .ok()?;
        for row in rows.flatten() {
            let (note_id, raw) = row;
            if note_id.trim().is_empty() || !registry.contains_key(&note_id) {
                continue;
            }
            if let Ok(existing) = serde_json::from_str::<SourceSpec>(&raw) {
                if source_key(&existing) == key {
                    return Some(note_id);
                }
            }
        }
        None
    }

    /// All note ids that read the same source, including duplicates created
    /// before the source-only identity. Old files stay where they are; the
    /// reading pane uses this list to show their revisions together.
    pub fn source_note_ids(&self, root: &Path, note_id: &str) -> Vec<String> {
        let registry = crate::artifact::read_registry(root);
        let current = registry.iter().find(|artifact| artifact.note_id == note_id);
        let mut key = current
            .map(|artifact| artifact.source_key.clone())
            .unwrap_or_default();
        let kind = current
            .and_then(|artifact| artifact.source.as_ref())
            .map(|source| source.kind.clone())
            .unwrap_or_default();
        let url = current
            .and_then(|artifact| artifact.source.as_ref())
            .map(|source| source.url.clone())
            .unwrap_or_default();
        if key.is_empty() {
            if let Ok(Some(job_id)) = self.latest_job_for_note(note_id) {
                if let Ok(Some(job)) = self.get_job(&job_id) {
                    key = source_key(&job.source);
                }
            }
        }

        let mut found: HashMap<String, i64> = HashMap::new();
        for artifact in &registry {
            if artifact.note_id == note_id {
                continue;
            }
            let same_key = !key.is_empty() && artifact.source_key == key;
            let same_url = !url.is_empty()
                && artifact
                    .source
                    .as_ref()
                    .is_some_and(|source| source.url == url);
            if !(same_key || same_url) {
                continue;
            }
            // Archived duplicates keep their outbox/manual revisions after the
            // visible file moves to the trash. Identity is the registry entry,
            // not whether the Markdown file still exists.
            if artifact.note_rel_path.is_empty() {
                continue;
            }
            let at = chrono::DateTime::parse_from_rfc3339(&artifact.generated_at)
                .map(|date| date.timestamp_millis())
                .unwrap_or(0);
            found
                .entry(artifact.note_id.clone())
                .and_modify(|current| *current = (*current).min(at))
                .or_insert(at);
        }

        if !key.is_empty() {
            if let Ok(conn) = self.lock() {
                let query = if kind.is_empty() {
                    "SELECT note_id, source_json, created_at FROM production_jobs WHERE vault_path = ?1"
                } else {
                    "SELECT note_id, source_json, created_at FROM production_jobs WHERE vault_path = ?1 AND source_kind = ?2"
                };
                if let Ok(mut statement) = conn.prepare(query) {
                    let vault = root.to_string_lossy().to_string();
                    let map_row = |row: &rusqlite::Row<'_>| {
                        Ok((
                            row.get::<_, String>(0)?,
                            row.get::<_, String>(1)?,
                            row.get::<_, i64>(2)?,
                        ))
                    };
                    let rows = if kind.is_empty() {
                        statement.query_map(params![vault], map_row)
                    } else {
                        statement.query_map(params![vault, kind], map_row)
                    };
                    if let Ok(rows) = rows {
                        for (existing_id, raw, created_at) in rows.flatten() {
                            if existing_id.is_empty() || existing_id == note_id {
                                continue;
                            }
                            let Some(artifact) =
                                registry.iter().find(|item| item.note_id == existing_id)
                            else {
                                continue;
                            };
                            if artifact.note_rel_path.is_empty() {
                                continue;
                            }
                            let Ok(existing) = serde_json::from_str::<SourceSpec>(&raw) else {
                                continue;
                            };
                            if source_key(&existing) == key {
                                found
                                    .entry(existing_id)
                                    .and_modify(|current| *current = (*current).min(created_at))
                                    .or_insert(created_at);
                            }
                        }
                    }
                }
            }
        }

        let mut siblings: Vec<(i64, String)> = found.into_iter().map(|(id, at)| (at, id)).collect();
        siblings.sort_by(|left, right| left.0.cmp(&right.0).then_with(|| left.1.cmp(&right.1)));
        let mut ids = vec![note_id.to_string()];
        ids.extend(siblings.into_iter().map(|(_, id)| id));
        ids
    }

    pub fn create_job(
        &self,
        root: &Path,
        mut request: StartJobRequest,
        template: &TemplateInfo,
    ) -> Result<Job, String> {
        let id = format!("run_{}", uuid::Uuid::new_v4().simple());
        let timestamp = now_ms();
        let source_key = source_key(&request.source);
        let keep_both = request.options.conflict_action == "keep_both";
        let (target_id, target_path) = if keep_both {
            request.options.trace_note_id.clear();
            (None, None)
        } else {
            request.explicit_target(root)
        };
        if let Some(target) = target_id.as_ref() {
            // Persist the derived id: publish() uses a non-empty trace_note_id
            // as the signal that this job owns an explicit file target.
            request.options.trace_note_id = target.clone();
        }
        let expand_note = request.template_id == "expand-note";
        let note_id = if expand_note {
            // Every chosen branch is its own node, even if the same branch is
            // generated again later.
            stable_note_id(&format!(
                "{source_key}|expand|{}",
                uuid::Uuid::new_v4().simple()
            ))
        } else if let Some(target) = target_id {
            target
        } else if keep_both {
            stable_note_id(&format!("{source_key}|keep_both|{timestamp}"))
        } else {
            self.resolve_note_id(root, &request.template_id, &request.source)
        };
        let note_rel_path = target_path.unwrap_or_default();
        let title = if request.title.trim().is_empty() {
            match request.source.kind.as_str() {
                "bili" => "B站视频笔记".to_string(),
                "favorites" => format!("B站收藏 · {} 个视频", request.source.videos.len()),
                "file" => Path::new(&request.source.path)
                    .file_stem()
                    .map(|value| value.to_string_lossy().to_string())
                    .unwrap_or_else(|| "本地音视频".into()),
                _ => "粘贴文稿".to_string(),
            }
        } else {
            request.title.trim().to_string()
        };
        let steps = steps_for(template, &request.source, &request.options);
        let settings = self.settings();
        let config = JobConfig {
            pipeline_version: PIPELINE_VERSION,
            provider: settings.ai_provider.clone(),
            protocol: settings.ai_protocol.clone(),
            base_url: settings.ai_base_url.clone(),
            model: settings.ai_model.clone(),
            asr_engine: settings.asr_engine.clone(),
            asr_base_url: settings.asr_base_url.clone(),
            asr_model: settings.asr_model.clone(),
            asr_fallback_base_url: settings.asr_fallback_base_url.clone(),
            asr_fallback_model: settings.asr_fallback_model.clone(),
            asr_price_per_minute: settings.asr_price_per_minute,
            ffmpeg_path: settings.ffmpeg_path.clone(),
            search_provider: settings.search_provider.clone(),
            default_prompt: settings.default_prompt.clone(),
            exchange_rate: settings.ai_exchange_rate,
            retries: settings.retries,
            price: None,
        };
        let vault_path = root.to_string_lossy().to_string();
        let job = Job {
            id: id.clone(),
            title,
            template_id: request.template_id,
            source_kind: request.source.kind.clone(),
            provider: settings.ai_provider,
            model: settings.ai_model,
            vault_path: vault_path.clone(),
            auto: request.options.auto,
            retry_count: 0,
            next_retry_at: 0,
            last_error_kind: String::new(),
            source: request.source.clone(),
            options: request.options.clone(),
            status: "queued".into(),
            progress: 0,
            current_step: String::new(),
            error: String::new(),
            note_id,
            note_rel_path,
            result: None,
            usage: Usage {
                currency: "CNY".into(),
                ..Usage::default()
            },
            created_at: timestamp,
            updated_at: timestamp,
            started_at: 0,
            finished_at: 0,
            steps,
        };
        let conn = self.lock()?;
        conn.execute(
            "INSERT INTO production_jobs
              (id, title, template_id, source_kind, provider, model, source_json, options_json,
               status, progress, current_step, error, note_id, note_rel_path, result_json,
               usage_json, created_at, updated_at, vault_path, config_json, auto)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 'queued', 0, '', '', ?9, ?10, '', ?11, ?12, ?12, ?13, ?14, ?15)",
            params![
                job.id,
                job.title,
                job.template_id,
                job.source_kind,
                job.provider,
                job.model,
                serde_json::to_string(&job.source).map_err(|e| e.to_string())?,
                serde_json::to_string(&job.options).map_err(|e| e.to_string())?,
                job.note_id,
                job.note_rel_path,
                serde_json::to_string(&job.usage).map_err(|e| e.to_string())?,
                timestamp,
                vault_path,
                serde_json::to_string(&config).map_err(|e| e.to_string())?,
                if job.auto { 1 } else { 0 },
            ],
        )
        .map_err(db_err)?;
        for (index, step) in job.steps.iter().enumerate() {
            conn.execute(
                "INSERT INTO production_steps (job_id, idx, key, label, status, detail)
                 VALUES (?1, ?2, ?3, ?4, 'pending', '')",
                params![job.id, index as i64, step.key, step.label],
            )
            .map_err(db_err)?;
        }
        Ok(job)
    }

    pub fn bind_legacy_jobs(&self, vault: &str) -> Result<usize, String> {
        let conn = self.lock()?;
        let changed = conn
            .execute(
                "UPDATE production_jobs SET vault_path = ?1, updated_at = ?2 WHERE vault_path = ''",
                params![vault, now_ms()],
            )
            .map_err(db_err)?;
        Ok(changed)
    }

    pub fn list_jobs(&self, limit: usize) -> Result<Vec<Job>, String> {
        self.list_jobs_for_vault(limit, None)
    }

    pub fn list_jobs_for_vault(
        &self,
        limit: usize,
        vault: Option<&str>,
    ) -> Result<Vec<Job>, String> {
        let conn = self.lock()?;
        let mut statement = conn
            .prepare(
                "SELECT id, title, template_id, source_kind, provider, model, source_json,
                        options_json, status, progress, current_step, error, note_id,
                        note_rel_path, result_json, usage_json, created_at, updated_at,
                        started_at, finished_at, vault_path, auto, retry_count,
                        next_retry_at, last_error_kind
                 FROM production_jobs
                 WHERE (?2 IS NULL OR vault_path = ?2)
                 ORDER BY created_at DESC LIMIT ?1",
            )
            .map_err(db_err)?;
        let rows = statement
            .query_map(params![limit as i64, vault], row_to_job)
            .map_err(db_err)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(db_err)?;
        drop(statement);
        drop(conn);
        let mut jobs = rows;
        for job in &mut jobs {
            job.steps = self.steps(&job.id)?;
        }
        Ok(jobs)
    }

    fn list_jobs_since(&self, since: i64) -> Result<Vec<Job>, String> {
        let conn = self.lock()?;
        let mut statement = conn
            .prepare(
                "SELECT id, title, template_id, source_kind, provider, model, source_json,
                        options_json, status, progress, current_step, error, note_id,
                        note_rel_path, result_json, usage_json, created_at, updated_at,
                        started_at, finished_at, vault_path, auto, retry_count,
                        next_retry_at, last_error_kind
                 FROM production_jobs WHERE created_at >= ?1 ORDER BY created_at DESC",
            )
            .map_err(db_err)?;
        let rows = statement
            .query_map(params![since], row_to_job)
            .map_err(db_err)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(db_err)
    }

    pub fn get_job(&self, id: &str) -> Result<Option<Job>, String> {
        let job = {
            let conn = self.lock()?;
            conn.query_row(
                "SELECT id, title, template_id, source_kind, provider, model, source_json,
                        options_json, status, progress, current_step, error, note_id,
                        note_rel_path, result_json, usage_json, created_at, updated_at,
                        started_at, finished_at, vault_path, auto, retry_count,
                        next_retry_at, last_error_kind
                 FROM production_jobs WHERE id = ?1",
                params![id],
                row_to_job,
            )
            .optional()
            .map_err(db_err)?
        };
        let Some(mut job) = job else { return Ok(None) };
        job.steps = self.steps(id)?;
        Ok(Some(job))
    }

    fn steps(&self, id: &str) -> Result<Vec<JobStep>, String> {
        let conn = self.lock()?;
        let mut statement = conn
            .prepare(
                "SELECT idx, key, label, status, detail FROM production_steps
                 WHERE job_id = ?1 ORDER BY idx",
            )
            .map_err(db_err)?;
        let rows = statement
            .query_map(params![id], |row| {
                Ok(JobStep {
                    index: row.get::<_, i64>(0)? as usize,
                    key: row.get(1)?,
                    label: row.get(2)?,
                    status: row.get(3)?,
                    detail: row.get(4)?,
                })
            })
            .map_err(db_err)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(db_err)?;
        Ok(rows)
    }

    /// Recreate task steps when they are missing (for example a job synced
    /// from another device: jobs sync, but `production_steps` deliberately do
    /// not). Without this the pipeline has no step keys to match, skips the
    /// whole run, and fails immediately with "模型没有返回笔记正文".
    pub fn ensure_steps(
        &self,
        job_id: &str,
        template_id: &str,
        source: &SourceSpec,
        options: &JobOptions,
    ) -> Result<Vec<JobStep>, String> {
        let count: i64 = {
            let conn = self.lock()?;
            conn.query_row(
                "SELECT COUNT(*) FROM production_steps WHERE job_id = ?1",
                params![job_id],
                |row| row.get(0),
            )
            .map_err(db_err)?
        };
        if count == 0 {
            let template = templates::template(template_id)
                .ok_or_else(|| format!("任务模板不存在：{template_id}"))?;
            let steps = steps_for(&template, source, options);
            let conn = self.lock()?;
            for step in &steps {
                conn.execute(
                    "INSERT OR IGNORE INTO production_steps (job_id, idx, key, label, status, detail)
                     VALUES (?1, ?2, ?3, ?4, 'pending', '')",
                    params![job_id, step.index as i64, step.key, step.label],
                )
                .map_err(db_err)?;
            }
        }
        self.steps(job_id)
    }

    pub fn set_source(&self, id: &str, source: &SourceSpec) -> Result<(), String> {
        let conn = self.lock()?;
        conn.execute(
            "UPDATE production_jobs SET source_json = ?2, updated_at = ?3 WHERE id = ?1",
            params![
                id,
                serde_json::to_string(source).map_err(|e| e.to_string())?,
                now_ms()
            ],
        )
        .map_err(db_err)?;
        Ok(())
    }

    pub fn set_title(&self, id: &str, title: &str) -> Result<(), String> {
        let title = title.trim();
        if title.is_empty() {
            return Ok(());
        }
        let conn = self.lock()?;
        conn.execute(
            "UPDATE production_jobs SET title = ?2, updated_at = ?3 WHERE id = ?1",
            params![id, title, now_ms()],
        )
        .map_err(db_err)?;
        Ok(())
    }

    pub fn start_job(&self, id: &str) -> Result<(), String> {
        let timestamp = now_ms();
        let conn = self.lock()?;
        conn.execute(
            "UPDATE production_jobs SET status = 'running', started_at = ?2, updated_at = ?2
             WHERE id = ?1 AND status = 'queued'",
            params![id, timestamp],
        )
        .map_err(db_err)?;
        Ok(())
    }

    pub fn set_step(
        &self,
        job_id: &str,
        index: usize,
        status: &str,
        detail: &str,
    ) -> Result<(), String> {
        let conn = self.lock()?;
        conn.execute(
            "UPDATE production_steps SET status = ?3, detail = ?4 WHERE job_id = ?1 AND idx = ?2",
            params![job_id, index as i64, status, detail],
        )
        .map_err(db_err)?;
        let total: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM production_steps WHERE job_id = ?1",
                params![job_id],
                |row| row.get(0),
            )
            .map_err(db_err)?;
        let done: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM production_steps WHERE job_id = ?1 AND status IN ('done','skipped')",
                params![job_id],
                |row| row.get(0),
            )
            .map_err(db_err)?;
        let current: String = conn
            .query_row(
                "SELECT label FROM production_steps WHERE job_id = ?1 AND idx = ?2",
                params![job_id, index as i64],
                |row| row.get(0),
            )
            .optional()
            .map_err(db_err)?
            .unwrap_or_default();
        let percent = if total > 0 {
            (done * 100 / total).min(99)
        } else {
            0
        };
        conn.execute(
            "UPDATE production_jobs SET progress = ?2, current_step = ?3, updated_at = ?4 WHERE id = ?1",
            params![job_id, percent, current, now_ms()],
        )
        .map_err(db_err)?;
        Ok(())
    }

    pub fn progress(&self, job_id: &str, percent: i64, detail: &str) -> Result<(), String> {
        let conn = self.lock()?;
        conn.execute(
            "UPDATE production_jobs SET progress = ?2, current_step = ?3, updated_at = ?4 WHERE id = ?1",
            params![job_id, percent.clamp(0, 99), detail, now_ms()],
        )
        .map_err(db_err)?;
        Ok(())
    }

    pub fn finish(
        &self,
        job_id: &str,
        result: &JobResult,
        usage: &Usage,
        note_rel_path: &str,
    ) -> Result<(), String> {
        let conn = self.lock()?;
        let timestamp = now_ms();
        conn.execute(
            "UPDATE production_jobs SET status = 'success', progress = 100, current_step = '完成',
                    error = '', result_json = ?2, usage_json = ?3, note_rel_path = ?4,
                    updated_at = ?5, finished_at = ?5 WHERE id = ?1 AND status = 'running'",
            params![
                job_id,
                serde_json::to_string(result).map_err(|e| e.to_string())?,
                serde_json::to_string(usage).map_err(|e| e.to_string())?,
                note_rel_path,
                timestamp,
            ],
        )
        .map_err(db_err)?;
        conn.execute(
            "UPDATE production_steps SET status = 'done' WHERE job_id = ?1 AND status IN ('pending','running')",
            params![job_id],
        )
        .map_err(db_err)?;
        Ok(())
    }

    pub fn fail(&self, job_id: &str, error: &str) -> Result<(), String> {
        let conn = self.lock()?;
        let current: String = conn
            .query_row(
                "SELECT status FROM production_jobs WHERE id = ?1",
                params![job_id],
                |row| row.get(0),
            )
            .optional()
            .map_err(db_err)?
            .unwrap_or_default();
        if current == "cancelled" {
            return Ok(());
        }
        conn.execute(
            "UPDATE production_jobs SET status = 'error', error = ?2, updated_at = ?3, finished_at = ?3 WHERE id = ?1",
            params![job_id, truncate(error, 2000), now_ms()],
        )
        .map_err(db_err)?;
        conn.execute(
            "UPDATE production_steps SET status = 'error', detail = ?2 WHERE job_id = ?1 AND status = 'running'",
            params![job_id, truncate(error, 300)],
        )
        .map_err(db_err)?;
        Ok(())
    }

    pub fn request_cancel(&self, id: &str) -> Result<(), String> {
        let conn = self.lock()?;
        conn.execute(
            "UPDATE production_jobs SET status = 'cancelled', error = '用户取消', updated_at = ?2, finished_at = ?2
             WHERE id = ?1 AND status IN ('queued','running')",
            params![id, now_ms()],
        )
        .map_err(db_err)?;
        conn.execute(
            "UPDATE production_steps SET status = 'cancelled' WHERE job_id = ?1 AND status IN ('pending','running')",
            params![id],
        )
        .map_err(db_err)?;
        Ok(())
    }

    /// Replace a job's stored options before a retry. The rerun path uses this
    /// to move an old job onto the current prompt and its resolved brief.
    pub fn set_job_options(&self, id: &str, options: &JobOptions) -> Result<(), String> {
        let conn = self.lock()?;
        let raw = serde_json::to_string(options).map_err(|error| error.to_string())?;
        let changed = conn
            .execute(
                "UPDATE production_jobs SET options_json = ?2, updated_at = ?3 WHERE id = ?1",
                params![id, raw, now_ms()],
            )
            .map_err(db_err)?;
        if changed == 0 {
            return Err("任务不存在".into());
        }
        Ok(())
    }

    pub fn reset_for_retry(&self, root: &Path, id: &str) -> Result<Job, String> {
        let settings = self.settings();
        let mut conn = self.lock()?;
        let tx = conn.transaction().map_err(db_err)?;
        let timestamp = now_ms();
        let changed = tx
            .execute(
                "UPDATE production_jobs SET status = 'queued', progress = 0, current_step = '',
                    error = '', result_json = '', usage_json = '{}', started_at = 0,
                    finished_at = 0, updated_at = ?2, provider = ?3, model = ?4,
                    config_json = '', checkpoint_at = 0, next_retry_at = 0,
                    last_error_kind = '',
                    vault_path = CASE WHEN vault_path = '' THEN ?5 ELSE vault_path END
             WHERE id = ?1 AND status IN ('error','cancelled','interrupted','success')",
                params![
                    id,
                    timestamp,
                    settings.ai_provider,
                    settings.ai_model,
                    root.to_string_lossy().to_string()
                ],
            )
            .map_err(db_err)?;
        if changed == 0 {
            return Err("任务当前状态不能重跑（可能正在运行或已完成）".into());
        }
        tx.execute(
            "UPDATE production_steps SET status = 'pending', detail = '' WHERE job_id = ?1",
            params![id],
        )
        .map_err(db_err)?;
        tx.commit().map_err(db_err)?;
        drop(conn);
        self.get_job(id)?.ok_or_else(|| "任务不存在".into())
    }

    /// Record a failure that should be retried automatically. The attempt
    /// counter is stored with the job, so the backoff grows even if the app is
    /// restarted between attempts.
    pub fn schedule_retry(&self, id: &str, kind: &str, next_retry_at: i64) -> Result<u32, String> {
        let conn = self.lock()?;
        conn.execute(
            "UPDATE production_jobs
             SET retry_count = retry_count + 1, next_retry_at = ?2,
                 last_error_kind = ?3, updated_at = ?4
             WHERE id = ?1",
            params![id, next_retry_at, kind, now_ms()],
        )
        .map_err(db_err)?;
        let count: i64 = conn
            .query_row(
                "SELECT retry_count FROM production_jobs WHERE id = ?1",
                params![id],
                |row| row.get(0),
            )
            .map_err(db_err)?;
        Ok(count.max(0) as u32)
    }

    pub fn clear_retry_schedule(&self, id: &str) -> Result<(), String> {
        let conn = self.lock()?;
        conn.execute(
            "UPDATE production_jobs SET next_retry_at = 0, last_error_kind = '',
                    updated_at = ?2
             WHERE id = ?1",
            params![id, now_ms()],
        )
        .map_err(db_err)?;
        Ok(())
    }

    pub fn retry_candidates(
        &self,
        vault: &str,
        now: i64,
        limit: usize,
    ) -> Result<Vec<String>, String> {
        let conn = self.lock()?;
        let mut statement = conn
            .prepare(
                "SELECT id FROM production_jobs
                 WHERE vault_path = ?1 AND auto = 1
                   AND status IN ('error','interrupted')
                   AND next_retry_at <= ?2
                 ORDER BY next_retry_at ASC, created_at ASC
                 LIMIT ?3",
            )
            .map_err(db_err)?;
        let rows = statement
            .query_map(params![vault, now, limit as i64], |row| row.get(0))
            .map_err(db_err)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(db_err)?;
        Ok(rows)
    }

    pub fn auto_stats(&self, vault: &str, since: i64) -> Result<(u32, u32, i64), String> {
        let conn = self.lock()?;
        let row = conn
            .query_row(
                "SELECT
                   COALESCE(SUM(CASE WHEN status = 'success' AND finished_at >= ?2 THEN 1 ELSE 0 END), 0),
                   COALESCE(SUM(CASE WHEN status IN ('error','interrupted') AND finished_at >= ?2 THEN 1 ELSE 0 END), 0),
                   COALESCE(MAX(CASE WHEN status = 'success' THEN finished_at ELSE 0 END), 0)
                 FROM production_jobs
                 WHERE vault_path = ?1 AND auto = 1",
                params![vault, since],
                |row| Ok((row.get::<_, i64>(0)?, row.get::<_, i64>(1)?, row.get::<_, i64>(2)?)),
            )
            .map_err(db_err)?;
        Ok((row.0.max(0) as u32, row.1.max(0) as u32, row.2))
    }

    pub fn min_auto_retry_at(&self, vault: &str) -> Result<i64, String> {
        let conn = self.lock()?;
        let value: i64 = conn
            .query_row(
                "SELECT COALESCE(MIN(next_retry_at), 0) FROM production_jobs
                 WHERE vault_path = ?1 AND auto = 1
                   AND status IN ('error','interrupted') AND next_retry_at > 0",
                params![vault],
                |row| row.get(0),
            )
            .map_err(db_err)?;
        Ok(value)
    }

    /// Mark a job whose note already exists as successful without re-running
    /// the model. This closes the crash window between publish and finish.
    pub fn mark_job_published(&self, id: &str, note_rel_path: &str) -> Result<(), String> {
        let conn = self.lock()?;
        let timestamp = now_ms();
        conn.execute(
            "UPDATE production_jobs SET status = 'success', progress = 100,
                    current_step = '完成', error = '', note_rel_path = ?2,
                    updated_at = ?3, finished_at = ?3, next_retry_at = 0,
                    last_error_kind = ''
             WHERE id = ?1",
            params![id, note_rel_path, timestamp],
        )
        .map_err(db_err)?;
        conn.execute(
            "UPDATE production_steps SET status = 'done' WHERE job_id = ?1 AND status IN ('pending','running')",
            params![id],
        )
        .map_err(db_err)?;
        Ok(())
    }

    pub fn delete_job(&self, id: &str) -> Result<(), String> {
        let conn = self.lock()?;
        conn.execute(
            "DELETE FROM production_checkpoints WHERE job_id = ?1",
            params![id],
        )
        .map_err(db_err)?;
        conn.execute(
            "DELETE FROM production_steps WHERE job_id = ?1",
            params![id],
        )
        .map_err(db_err)?;
        conn.execute("DELETE FROM production_logs WHERE job_id = ?1", params![id])
            .map_err(db_err)?;
        conn.execute("DELETE FROM production_jobs WHERE id = ?1", params![id])
            .map_err(db_err)?;
        Ok(())
    }

    pub fn job_ids_with_status(
        &self,
        statuses: &[&str],
        vault: Option<&str>,
    ) -> Result<Vec<String>, String> {
        if statuses.is_empty() {
            return Ok(Vec::new());
        }
        let placeholders = vec!["?"; statuses.len()].join(",");
        let vault_clause = if vault.is_some() {
            " AND vault_path = ?"
        } else {
            ""
        };
        let sql = format!(
            "SELECT id FROM production_jobs WHERE status IN ({placeholders}){vault_clause} ORDER BY created_at"
        );
        let conn = self.lock()?;
        let mut statement = conn.prepare(&sql).map_err(db_err)?;
        let mut bind: Vec<&str> = statuses.to_vec();
        if let Some(vault) = vault {
            bind.push(vault);
        }
        let params = rusqlite::params_from_iter(bind);
        let ids = statement
            .query_map(params, |row| row.get::<_, String>(0))
            .map_err(db_err)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(db_err)?;
        Ok(ids)
    }

    pub fn delete_jobs(&self, ids: &[String]) -> Result<usize, String> {
        let mut conn = self.lock()?;
        let tx = conn.transaction().map_err(db_err)?;
        for id in ids {
            tx.execute(
                "DELETE FROM production_checkpoints WHERE job_id = ?1",
                params![id],
            )
            .map_err(db_err)?;
            tx.execute(
                "DELETE FROM production_steps WHERE job_id = ?1",
                params![id],
            )
            .map_err(db_err)?;
            tx.execute("DELETE FROM production_logs WHERE job_id = ?1", params![id])
                .map_err(db_err)?;
            tx.execute("DELETE FROM production_jobs WHERE id = ?1", params![id])
                .map_err(db_err)?;
        }
        tx.commit().map_err(db_err)?;
        Ok(ids.len())
    }

    pub fn clear_finished(&self, vault: &str) -> Result<usize, String> {
        // Only successful jobs are "finished". Failed/interrupted jobs may
        // still hold checkpoints and must be cleared explicitly.
        let ids = self.job_ids_with_status(&["success"], Some(vault))?;
        self.delete_jobs(&ids)
    }

    pub fn protected_temp_jobs(&self) -> Result<Vec<String>, String> {
        let conn = self.lock()?;
        let mut statement = conn
            .prepare(
                "SELECT DISTINCT job_id FROM production_checkpoints
                 UNION
                 SELECT id FROM production_jobs WHERE status IN ('queued','running')",
            )
            .map_err(db_err)?;
        let ids = statement
            .query_map([], |row| row.get::<_, String>(0))
            .map_err(db_err)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(db_err)?;
        Ok(ids)
    }

    pub fn recover_interrupted(&self) -> Result<Vec<Job>, String> {
        let ids = {
            let conn = self.lock()?;
            let mut statement = conn
                .prepare("SELECT id FROM production_jobs WHERE status IN ('running','queued')")
                .map_err(db_err)?;
            let ids = statement
                .query_map([], |row| row.get::<_, String>(0))
                .map_err(db_err)?
                .collect::<Result<Vec<_>, _>>()
                .map_err(db_err)?;
            conn.execute(
                "UPDATE production_jobs SET status = 'interrupted', error = '应用在制作过程中退出',
                        updated_at = ?1, finished_at = ?1 WHERE status IN ('running','queued')",
                params![now_ms()],
            )
            .map_err(db_err)?;
            conn.execute(
                "UPDATE production_steps SET status = 'cancelled' WHERE status IN ('pending','running')",
                [],
            )
            .map_err(db_err)?;
            ids
        };
        let mut jobs = Vec::new();
        for id in ids {
            if let Some(job) = self.get_job(&id)? {
                jobs.push(job);
            }
        }
        Ok(jobs)
    }

    /// Mark a freshly published note as unseen. The row is local user data and
    /// also participates in sync, so another device sees it until opened.
    pub fn mark_note_new(&self, note_id: &str) -> Result<(), String> {
        let conn = self.lock()?;
        conn.execute(
            "INSERT INTO note_new(note_id, created_at) VALUES (?1, ?2)
             ON CONFLICT(note_id) DO UPDATE SET created_at = excluded.created_at",
            params![note_id, now_ms()],
        )
        .map_err(db_err)?;
        Ok(())
    }

    pub fn logs(&self, id: &str) -> Result<Vec<LogEntry>, String> {
        let conn = self.lock()?;
        let mut statement = conn
            .prepare(
                "SELECT id, step_index, level, message, created_at FROM production_logs
                 WHERE job_id = ?1 ORDER BY id DESC LIMIT 500",
            )
            .map_err(db_err)?;
        let mut rows = statement
            .query_map(params![id], |row| {
                Ok(LogEntry {
                    id: row.get(0)?,
                    step_index: row.get::<_, Option<i64>>(1)?.map(|value| value as usize),
                    level: row.get(2)?,
                    message: row.get(3)?,
                    created_at: row.get(4)?,
                })
            })
            .map_err(db_err)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(db_err)?;
        rows.reverse();
        Ok(rows)
    }

    /// Incremental log fetch for the live run page: only rows newer than
    /// `after_id`, oldest first.
    pub fn logs_after(
        &self,
        job_id: &str,
        after_id: i64,
        limit: usize,
    ) -> Result<Vec<LogEntry>, String> {
        let conn = self.lock()?;
        let mut statement = conn
            .prepare(
                "SELECT id, step_index, level, message, created_at FROM production_logs
                 WHERE job_id = ?1 AND id > ?2 ORDER BY id ASC LIMIT ?3",
            )
            .map_err(db_err)?;
        statement
            .query_map(params![job_id, after_id, limit as i64], |row| {
                Ok(LogEntry {
                    id: row.get(0)?,
                    step_index: row.get::<_, Option<i64>>(1)?.map(|value| value as usize),
                    level: row.get(2)?,
                    message: row.get(3)?,
                    created_at: row.get(4)?,
                })
            })
            .map_err(db_err)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(db_err)
    }

    pub fn log(
        &self,
        job_id: &str,
        step_index: Option<usize>,
        level: &str,
        message: &str,
    ) -> Result<(), String> {
        let conn = self.lock()?;
        conn.execute(
            "INSERT INTO production_logs (job_id, step_index, level, message, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                job_id,
                step_index.map(|value| value as i64),
                level,
                truncate(message, 8000),
                now_ms()
            ],
        )
        .map_err(db_err)?;
        Ok(())
    }

    /// Run graph: one row per executed node plus the artifacts it produced.
    /// Kept separate from `production_steps` so the legacy step list can stay a
    /// compatibility view while the graph grows richer.
    pub fn node_start(&self, job_id: &str, key: &str, label: &str) -> Result<(), String> {
        let conn = self.lock()?;
        let (tokens, cost) = self.usage_totals(&conn, job_id)?;
        conn.execute(
            "INSERT INTO production_run_nodes
               (job_id, node_key, label, status, attempt, started_at, ended_at, base_tokens, base_cost, tokens, cost, summary, error)
             VALUES (?1, ?2, ?3, 'running', 1, ?4, 0, ?5, ?6, 0, 0, '', '')
             ON CONFLICT(job_id, node_key) DO UPDATE SET
               label = excluded.label,
               status = 'running',
               started_at = excluded.started_at,
               ended_at = 0,
               base_tokens = excluded.base_tokens,
               base_cost = excluded.base_cost,
               summary = '',
               error = ''",
            params![job_id, key, label, now_ms(), tokens, cost],
        )
        .map_err(db_err)?;
        Ok(())
    }

    pub fn node_finish(
        &self,
        job_id: &str,
        key: &str,
        status: &str,
        summary: &str,
        error: &str,
    ) -> Result<(), String> {
        let conn = self.lock()?;
        let (tokens, cost) = self.usage_totals(&conn, job_id)?;
        conn.execute(
            "UPDATE production_run_nodes SET
               status = ?3, ended_at = ?4,
               tokens = MAX(0, ?5 - base_tokens),
               cost = MAX(0, ?6 - base_cost),
               summary = ?7, error = ?8
             WHERE job_id = ?1 AND node_key = ?2",
            params![
                job_id,
                key,
                status,
                now_ms(),
                tokens,
                cost,
                truncate(summary, 400),
                truncate(error, 800)
            ],
        )
        .map_err(db_err)?;
        Ok(())
    }

    fn usage_totals(&self, conn: &Connection, job_id: &str) -> Result<(i64, f64), String> {
        let raw: Option<String> = conn
            .query_row(
                "SELECT usage_json FROM production_jobs WHERE id = ?1",
                params![job_id],
                |row| row.get(0),
            )
            .optional()
            .map_err(db_err)?;
        let Some(raw) = raw else { return Ok((0, 0.0)) };
        let value: serde_json::Value = serde_json::from_str(&raw).unwrap_or_default();
        let prompt = value
            .get("promptTokens")
            .and_then(|v| v.as_i64())
            .unwrap_or(0);
        let completion = value
            .get("completionTokens")
            .and_then(|v| v.as_i64())
            .unwrap_or(0);
        let cost = value
            .get("estimatedCost")
            .and_then(|v| v.as_f64())
            .unwrap_or(0.0);
        Ok((prompt + completion, cost))
    }

    pub fn add_artifact(&self, artifact: &RunArtifact) -> Result<i64, String> {
        let conn = self.lock()?;
        // A node may run several times (re-export, retry); keep one row per
        // logical artifact name so the inspector shows the latest copy.
        conn.execute(
            "DELETE FROM production_run_artifacts WHERE job_id = ?1 AND node_key = ?2 AND name = ?3",
            params![artifact.job_id, artifact.node_key, artifact.name],
        )
        .map_err(db_err)?;
        conn.execute(
            "INSERT INTO production_run_artifacts
               (job_id, node_key, kind, name, path, bytes, sha256, meta, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                artifact.job_id,
                artifact.node_key,
                artifact.kind,
                artifact.name,
                artifact.path,
                artifact.bytes,
                artifact.sha256,
                artifact.meta,
                artifact.created_at
            ],
        )
        .map_err(db_err)?;
        Ok(conn.last_insert_rowid())
    }

    pub fn clear_artifacts(&self, job_id: &str, node_key: &str) -> Result<(), String> {
        let conn = self.lock()?;
        conn.execute(
            "DELETE FROM production_run_artifacts WHERE job_id = ?1 AND node_key = ?2",
            params![job_id, node_key],
        )
        .map_err(db_err)?;
        Ok(())
    }

    pub fn run_graph(&self, job_id: &str) -> Result<RunGraph, String> {
        let conn = self.lock()?;
        let mut statement = conn
            .prepare(
                "SELECT node_key, label, status, attempt, started_at, ended_at, tokens, cost, summary, error
                 FROM production_run_nodes WHERE job_id = ?1 ORDER BY started_at ASC, node_key ASC",
            )
            .map_err(db_err)?;
        let nodes = statement
            .query_map(params![job_id], |row| {
                Ok(RunNode {
                    key: row.get(0)?,
                    label: row.get(1)?,
                    status: row.get(2)?,
                    attempt: row.get(3)?,
                    started_at: row.get(4)?,
                    ended_at: row.get(5)?,
                    tokens: row.get(6)?,
                    cost: row.get(7)?,
                    summary: row.get(8)?,
                    error: row.get(9)?,
                })
            })
            .map_err(db_err)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(db_err)?;
        let mut statement = conn
            .prepare(
                "SELECT id, node_key, kind, name, path, bytes, sha256, meta, created_at
                 FROM production_run_artifacts WHERE job_id = ?1 ORDER BY id ASC",
            )
            .map_err(db_err)?;
        let artifacts = statement
            .query_map(params![job_id], |row| {
                Ok(RunArtifact {
                    id: row.get(0)?,
                    job_id: job_id.to_string(),
                    node_key: row.get(1)?,
                    kind: row.get(2)?,
                    name: row.get(3)?,
                    path: row.get(4)?,
                    bytes: row.get(5)?,
                    sha256: row.get(6)?,
                    meta: row.get(7)?,
                    created_at: row.get(8)?,
                })
            })
            .map_err(db_err)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(db_err)?;
        Ok(RunGraph { nodes, artifacts })
    }

    pub fn artifact_path(&self, id: i64) -> Result<Option<String>, String> {
        let conn = self.lock()?;
        conn.query_row(
            "SELECT path FROM production_run_artifacts WHERE id = ?1",
            params![id],
            |row| row.get(0),
        )
        .optional()
        .map_err(db_err)
    }

    /// Latest production job that published this note; used to attach later
    /// steps (build/measure/print) to the same run graph.
    pub fn latest_job_for_note(&self, note_id: &str) -> Result<Option<String>, String> {
        let conn = self.lock()?;
        conn.query_row(
            "SELECT id FROM production_jobs WHERE note_id = ?1 ORDER BY created_at DESC LIMIT 1",
            params![note_id],
            |row| row.get(0),
        )
        .optional()
        .map_err(db_err)
    }

    pub fn list_prompts(&self) -> Result<Vec<PromptEntry>, String> {
        let conn = self.lock()?;
        let mut statement = conn
            .prepare("SELECT id, name, description, system, created_at, updated_at FROM production_prompts ORDER BY updated_at DESC")
            .map_err(db_err)?;
        let rows = statement
            .query_map([], |row| {
                Ok(PromptEntry {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    description: row.get(2)?,
                    system: row.get(3)?,
                    builtin: false,
                    created_at: row.get(4)?,
                    updated_at: row.get(5)?,
                })
            })
            .map_err(db_err)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(db_err)?;
        Ok(rows)
    }

    pub fn list_model_prices(&self, provider: Option<&str>) -> Result<Vec<ModelPrice>, String> {
        let conn = self.lock()?;
        let mut statement = conn
            .prepare(
                "SELECT provider, model, input_cny, output_cny, updated_at
                 FROM production_model_prices
                 WHERE (?1 IS NULL OR provider = ?1)
                 ORDER BY provider, model",
            )
            .map_err(db_err)?;
        let rows = statement
            .query_map(params![provider], |row| {
                Ok(ModelPrice {
                    provider: row.get(0)?,
                    model: row.get(1)?,
                    input_cny: row.get(2)?,
                    output_cny: row.get(3)?,
                    updated_at: row.get(4)?,
                })
            })
            .map_err(db_err)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(db_err)?;
        Ok(rows)
    }

    pub fn model_price(&self, provider: &str, model: &str) -> Result<Option<ModelPrice>, String> {
        let conn = self.lock()?;
        conn.query_row(
            "SELECT provider, model, input_cny, output_cny, updated_at
             FROM production_model_prices WHERE provider = ?1 AND model = ?2",
            params![provider, model],
            |row| {
                Ok(ModelPrice {
                    provider: row.get(0)?,
                    model: row.get(1)?,
                    input_cny: row.get(2)?,
                    output_cny: row.get(3)?,
                    updated_at: row.get(4)?,
                })
            },
        )
        .optional()
        .map_err(db_err)
    }

    pub fn set_model_price(
        &self,
        provider: &str,
        model: &str,
        input_cny: f64,
        output_cny: f64,
    ) -> Result<ModelPrice, String> {
        let provider = provider.trim();
        let model = model.trim();
        if provider.is_empty() || model.is_empty() {
            return Err("服务商和模型 ID 不能为空".into());
        }
        if !input_cny.is_finite() || !output_cny.is_finite() || input_cny < 0.0 || output_cny < 0.0
        {
            return Err("手动价目必须是 0 或正数".into());
        }
        let updated_at = now_ms();
        let conn = self.lock()?;
        conn.execute(
            "INSERT INTO production_model_prices (provider, model, input_cny, output_cny, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(provider, model) DO UPDATE SET
               input_cny = excluded.input_cny,
               output_cny = excluded.output_cny,
               updated_at = excluded.updated_at",
            params![provider, model, input_cny, output_cny, updated_at],
        )
        .map_err(db_err)?;
        Ok(ModelPrice {
            provider: provider.into(),
            model: model.into(),
            input_cny,
            output_cny,
            updated_at,
        })
    }

    pub fn delete_model_price(&self, provider: &str, model: &str) -> Result<(), String> {
        let conn = self.lock()?;
        conn.execute(
            "DELETE FROM production_model_prices WHERE provider = ?1 AND model = ?2",
            params![provider, model],
        )
        .map_err(db_err)?;
        Ok(())
    }

    pub fn job_config(&self, job_id: &str) -> Result<Option<JobConfig>, String> {
        let conn = self.lock()?;
        let raw: Option<String> = conn
            .query_row(
                "SELECT config_json FROM production_jobs WHERE id = ?1",
                params![job_id],
                |row| row.get(0),
            )
            .optional()
            .map_err(db_err)?;
        let Some(raw) = raw.filter(|value| !value.trim().is_empty()) else {
            return Ok(None);
        };
        serde_json::from_str(&raw)
            .map(Some)
            .map_err(|error| format!("任务配置无法解析：{error}"))
    }

    pub fn set_job_config(&self, job_id: &str, config: &JobConfig) -> Result<(), String> {
        let conn = self.lock()?;
        conn.execute(
            "UPDATE production_jobs SET config_json = ?2, updated_at = ?3 WHERE id = ?1",
            params![
                job_id,
                serde_json::to_string(config).map_err(|e| e.to_string())?,
                now_ms()
            ],
        )
        .map_err(db_err)?;
        Ok(())
    }

    pub fn checkpoint(
        &self,
        job_id: &str,
        unit_key: &str,
    ) -> Result<Option<CheckpointRow>, String> {
        let conn = self.lock()?;
        conn.query_row(
            "SELECT job_id, unit_key, step_key, kind, input_hash, payload_json, usage_json,
                    payload_bytes, created_at, updated_at
             FROM production_checkpoints WHERE job_id = ?1 AND unit_key = ?2",
            params![job_id, unit_key],
            row_to_checkpoint,
        )
        .optional()
        .map_err(db_err)
    }

    pub fn save_checkpoint(
        &self,
        job_id: &str,
        unit_key: &str,
        step_key: &str,
        kind: &str,
        input_hash: &str,
        payload_json: &str,
        usage_json: &str,
        payload_bytes: i64,
    ) -> Result<(), String> {
        if payload_json.len() > 1024 * 1024 {
            return Err(format!("检查点 {unit_key} 超过 1MB，拒绝写入"));
        }
        let timestamp = now_ms();
        let mut conn = self.lock()?;
        let tx = conn.transaction().map_err(db_err)?;
        tx.execute(
            "INSERT INTO production_checkpoints
              (job_id, unit_key, step_key, kind, input_hash, payload_json, usage_json,
               payload_bytes, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?9)
             ON CONFLICT(job_id, unit_key) DO UPDATE SET
               step_key = excluded.step_key,
               kind = excluded.kind,
               input_hash = excluded.input_hash,
               payload_json = excluded.payload_json,
               usage_json = excluded.usage_json,
               payload_bytes = excluded.payload_bytes,
               updated_at = excluded.updated_at",
            params![
                job_id,
                unit_key,
                step_key,
                kind,
                input_hash,
                payload_json,
                usage_json,
                payload_bytes,
                timestamp
            ],
        )
        .map_err(db_err)?;
        tx.execute(
            "UPDATE production_jobs SET checkpoint_at = ?2, updated_at = ?2 WHERE id = ?1",
            params![job_id, timestamp],
        )
        .map_err(db_err)?;
        tx.commit().map_err(db_err)?;
        Ok(())
    }

    pub fn list_checkpoints(&self, job_id: &str) -> Result<Vec<CheckpointRow>, String> {
        let conn = self.lock()?;
        let mut statement = conn
            .prepare(
                "SELECT job_id, unit_key, step_key, kind, input_hash, payload_json, usage_json,
                        payload_bytes, created_at, updated_at
                 FROM production_checkpoints WHERE job_id = ?1 ORDER BY step_key, created_at, unit_key",
            )
            .map_err(db_err)?;
        let rows = statement
            .query_map(params![job_id], row_to_checkpoint)
            .map_err(db_err)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(db_err)?;
        Ok(rows)
    }

    pub fn clear_checkpoints(&self, job_id: &str) -> Result<(), String> {
        let conn = self.lock()?;
        conn.execute(
            "DELETE FROM production_checkpoints WHERE job_id = ?1",
            params![job_id],
        )
        .map_err(db_err)?;
        conn.execute(
            "UPDATE production_jobs SET checkpoint_at = 0 WHERE id = ?1",
            params![job_id],
        )
        .map_err(db_err)?;
        Ok(())
    }

    pub fn jobs_with_checkpoints(&self) -> Result<Vec<String>, String> {
        let conn = self.lock()?;
        let mut statement = conn
            .prepare("SELECT DISTINCT job_id FROM production_checkpoints")
            .map_err(db_err)?;
        let ids = statement
            .query_map([], |row| row.get::<_, String>(0))
            .map_err(db_err)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(db_err)?;
        Ok(ids)
    }

    pub fn set_usage(&self, job_id: &str, usage: &Usage) -> Result<(), String> {
        let conn = self.lock()?;
        conn.execute(
            "UPDATE production_jobs SET usage_json = ?2, updated_at = ?3 WHERE id = ?1",
            params![
                job_id,
                serde_json::to_string(usage).map_err(|e| e.to_string())?,
                now_ms()
            ],
        )
        .map_err(db_err)?;
        Ok(())
    }

    pub fn prepare_resume(&self, id: &str) -> Result<Job, String> {
        let timestamp = now_ms();
        let mut conn = self.lock()?;
        let changed = conn
            .execute(
                "UPDATE production_jobs SET status = 'queued', progress = 0, current_step = '',
                        error = '', result_json = '', usage_json = '{}', started_at = 0,
                        finished_at = 0, updated_at = ?2, next_retry_at = 0,
                        last_error_kind = ''
                 WHERE id = ?1 AND status IN ('error','cancelled','interrupted','success')",
                params![id, timestamp],
            )
            .map_err(db_err)?;
        if changed == 0 {
            return Err("任务当前状态不能继续（可能已经在运行或已完成）".into());
        }
        conn.execute(
            "UPDATE production_steps SET status = 'pending', detail = ''
             WHERE job_id = ?1 AND status NOT IN ('done','skipped')",
            params![id],
        )
        .map_err(db_err)?;
        drop(conn);
        self.get_job(id)?.ok_or_else(|| "任务不存在".into())
    }

    pub fn save_prompt(&self, entry: &PromptEntry) -> Result<PromptEntry, String> {
        let id = if entry.id.trim().is_empty() {
            format!("custom_{}", uuid::Uuid::new_v4().simple())
        } else {
            entry.id.trim().to_string()
        };
        let timestamp = now_ms();
        let name = entry.name.trim().to_string();
        let description = entry.description.trim().to_string();
        let mut conn = self.lock()?;
        let tx = conn.transaction().map_err(db_err)?;
        let existing: Option<(String, String, String, i64)> = tx
            .query_row(
                "SELECT name, description, system, created_at FROM production_prompts WHERE id = ?1",
                params![id],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
            )
            .optional()
            .map_err(db_err)?;
        if let Some((old_name, old_description, old_system, old_created)) = existing {
            if old_name == name && old_description == description && old_system == entry.system {
                return Ok(PromptEntry {
                    id,
                    name,
                    description,
                    system: entry.system.clone(),
                    builtin: false,
                    created_at: old_created,
                    updated_at: timestamp,
                });
            }
            let version_count: i64 = tx
                .query_row(
                    "SELECT COUNT(*) FROM production_prompt_versions WHERE prompt_id = ?1",
                    params![id],
                    |row| row.get(0),
                )
                .map_err(db_err)?;
            if version_count == 0 {
                tx.execute(
                    "INSERT INTO production_prompt_versions (prompt_id, version, name, description, system, created_at)
                     VALUES (?1, 1, ?2, ?3, ?4, ?5)",
                    params![id, old_name, old_description, old_system, old_created],
                )
                .map_err(db_err)?;
            }
            let next_version: i64 = tx
                .query_row("SELECT COALESCE(MAX(version), 0) + 1 FROM production_prompt_versions WHERE prompt_id = ?1", params![id], |row| row.get(0))
                .map_err(db_err)?;
            tx.execute(
                "UPDATE production_prompts SET name = ?2, description = ?3, system = ?4, updated_at = ?5 WHERE id = ?1",
                params![id, name, description, entry.system, timestamp],
            )
            .map_err(db_err)?;
            tx.execute(
                "INSERT INTO production_prompt_versions (prompt_id, version, name, description, system, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![id, next_version, name, description, entry.system, timestamp],
            )
            .map_err(db_err)?;
            tx.commit().map_err(db_err)?;
            Ok(PromptEntry {
                id,
                name,
                description,
                system: entry.system.clone(),
                builtin: false,
                created_at: old_created,
                updated_at: timestamp,
            })
        } else {
            tx.execute(
                "INSERT INTO production_prompts (id, name, description, system, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?5)",
                params![id, name, description, entry.system, timestamp],
            )
            .map_err(db_err)?;
            tx.execute(
                "INSERT INTO production_prompt_versions (prompt_id, version, name, description, system, created_at)
                 VALUES (?1, 1, ?2, ?3, ?4, ?5)",
                params![id, name, description, entry.system, timestamp],
            )
            .map_err(db_err)?;
            tx.commit().map_err(db_err)?;
            Ok(PromptEntry {
                id,
                name,
                description,
                system: entry.system.clone(),
                builtin: false,
                created_at: timestamp,
                updated_at: timestamp,
            })
        }
    }

    pub fn list_prompt_versions(&self, prompt_id: &str) -> Result<Vec<PromptVersion>, String> {
        let conn = self.lock()?;
        let mut statement = conn
            .prepare(
                "SELECT version, name, description, system, created_at FROM production_prompt_versions
                 WHERE prompt_id = ?1 ORDER BY version DESC",
            )
            .map_err(db_err)?;
        let rows = statement
            .query_map(params![prompt_id], |row| {
                let system: String = row.get(3)?;
                Ok(PromptVersion {
                    version: row.get(0)?,
                    name: row.get(1)?,
                    description: row.get(2)?,
                    system,
                    chars: 0,
                    created_at: row.get(4)?,
                })
            })
            .map_err(db_err)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(db_err)?;
        Ok(rows
            .into_iter()
            .map(|mut item| {
                item.chars = item.system.chars().count();
                item.system.clear();
                item
            })
            .collect())
    }

    pub fn prompt_version(&self, prompt_id: &str, version: i64) -> Result<PromptVersion, String> {
        let conn = self.lock()?;
        let (name, description, system, created_at): (String, String, String, i64) = conn
            .query_row(
                "SELECT name, description, system, created_at FROM production_prompt_versions WHERE prompt_id = ?1 AND version = ?2",
                params![prompt_id, version],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
            )
            .optional()
            .map_err(db_err)?
            .ok_or_else(|| "提示词版本不存在".to_string())?;
        let chars = system.chars().count();
        Ok(PromptVersion {
            version,
            name,
            description,
            system,
            chars,
            created_at,
        })
    }

    pub fn restore_prompt_version(
        &self,
        prompt_id: &str,
        version: i64,
    ) -> Result<PromptEntry, String> {
        let saved = self.prompt_version(prompt_id, version)?;
        let timestamp = now_ms();
        let mut conn = self.lock()?;
        let tx = conn.transaction().map_err(db_err)?;
        let created_at: i64 = tx
            .query_row(
                "SELECT created_at FROM production_prompts WHERE id = ?1",
                params![prompt_id],
                |row| row.get(0),
            )
            .optional()
            .map_err(db_err)?
            .ok_or_else(|| "提示词不存在".to_string())?;
        let next_version: i64 = tx
            .query_row("SELECT COALESCE(MAX(version), 0) + 1 FROM production_prompt_versions WHERE prompt_id = ?1", params![prompt_id], |row| row.get(0))
            .map_err(db_err)?;
        tx.execute(
            "UPDATE production_prompts SET name = ?2, description = ?3, system = ?4, updated_at = ?5 WHERE id = ?1",
            params![prompt_id, saved.name, saved.description, saved.system, timestamp],
        )
        .map_err(db_err)?;
        tx.execute(
            "INSERT INTO production_prompt_versions (prompt_id, version, name, description, system, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![prompt_id, next_version, saved.name, saved.description, saved.system, timestamp],
        )
        .map_err(db_err)?;
        tx.commit().map_err(db_err)?;
        Ok(PromptEntry {
            id: prompt_id.into(),
            name: saved.name,
            description: saved.description,
            system: saved.system,
            builtin: false,
            created_at,
            updated_at: timestamp,
        })
    }

    pub fn delete_prompt(&self, id: &str) -> Result<(), String> {
        let mut conn = self.lock()?;
        let tx = conn.transaction().map_err(db_err)?;
        tx.execute(
            "DELETE FROM production_prompt_versions WHERE prompt_id = ?1",
            params![id],
        )
        .map_err(db_err)?;
        tx.execute("DELETE FROM production_prompts WHERE id = ?1", params![id])
            .map_err(db_err)?;
        tx.commit().map_err(db_err)?;
        Ok(())
    }

    pub fn record_usage_event(
        &self,
        kind: &str,
        label: &str,
        provider: &str,
        model: &str,
        usage: &Usage,
    ) -> Result<(), String> {
        let conn = self.lock()?;
        let id = format!("usage_{}", uuid::Uuid::new_v4().simple());
        conn.execute(
            "INSERT INTO production_usage_events
             (id, kind, label, provider, model, prompt_tokens, completion_tokens,
              estimated_cost, currency, priced, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![
                id,
                kind,
                truncate(label, 200),
                provider,
                model,
                usage.prompt_tokens as i64,
                usage.completion_tokens as i64,
                usage.estimated_cost,
                usage.currency,
                if usage.priced { 1i64 } else { 0i64 },
                now_ms(),
            ],
        )
        .map_err(db_err)?;
        Ok(())
    }

    pub fn usage_summary(&self) -> Result<serde_json::Value, String> {
        let now = Local::now();
        let month_start = Local
            .with_ymd_and_hms(now.year(), now.month(), 1, 0, 0, 0)
            .single()
            .map(|date| date.timestamp_millis())
            .unwrap_or(0);
        let jobs = self.list_jobs_since(month_start)?;
        let budget = self.setting_number("production.monthly_budget_cny", 0.0);
        let exchange_rate = self
            .setting_number("production.ai.exchange_rate", 7.2)
            .max(0.01);
        let asr_price_per_minute = self.settings().asr_price_per_minute;
        let mut spend = 0.0;
        let mut tokens = 0u64;
        let mut priced_jobs = 0usize;
        let mut actual_jobs = 0usize;
        let mut count = 0usize;
        let mut by_model: HashMap<String, (f64, u64, usize)> = HashMap::new();
        for job in jobs {
            count += 1;
            let job_tokens = job.usage.prompt_tokens + job.usage.completion_tokens;
            tokens += job_tokens;
            let actual = job.usage.actual_cost_cny(exchange_rate);
            if job.usage.priced || actual.is_some() {
                priced_jobs += 1;
            }
            if actual.is_some() {
                actual_jobs += 1;
            }
            let job_spend = match actual {
                Some(ai_cost) => ai_cost + job.usage.audio_seconds / 60.0 * asr_price_per_minute,
                None => job.usage.estimated_cost,
            };
            spend += job_spend;
            if job_tokens == 0 && job.usage.estimated_cost <= 0.0 && job.usage.provider_cost <= 0.0
            {
                continue;
            }
            let key = if job.model.is_empty() {
                "未知模型".to_string()
            } else {
                job.model.clone()
            };
            let entry = by_model.entry(key).or_insert((0.0, 0, 0));
            entry.0 += job_spend;
            entry.1 += job_tokens;
            entry.2 += 1;
        }
        let mut usage_events = 0usize;
        {
            let conn = self.lock()?;
            let mut stmt = conn
                .prepare(
                    "SELECT model, prompt_tokens, completion_tokens, estimated_cost
                     FROM production_usage_events WHERE created_at >= ?1",
                )
                .map_err(db_err)?;
            let rows = stmt
                .query_map(params![month_start], |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, i64>(1)?.max(0) as u64,
                        row.get::<_, i64>(2)?.max(0) as u64,
                        row.get::<_, f64>(3)?,
                    ))
                })
                .map_err(db_err)?;
            for row in rows {
                let (model, prompt_tokens, completion_tokens, cost) = row.map_err(db_err)?;
                usage_events += 1;
                let event_tokens = prompt_tokens + completion_tokens;
                tokens += event_tokens;
                spend += cost;
                if event_tokens == 0 && cost <= 0.0 {
                    continue;
                }
                let key = if model.is_empty() {
                    "未知模型".to_string()
                } else {
                    model
                };
                let entry = by_model.entry(key).or_insert((0.0, 0, 0));
                entry.0 += cost;
                entry.1 += event_tokens;
                entry.2 += 1;
            }
        }
        let recent_events: Vec<serde_json::Value> = {
            let conn = self.lock()?;
            let mut stmt = conn
                .prepare(
                    "SELECT id, kind, label, model, prompt_tokens, completion_tokens,
                            estimated_cost, currency, priced, created_at
                     FROM production_usage_events
                     ORDER BY created_at DESC LIMIT 8",
                )
                .map_err(db_err)?;
            let rows = stmt
                .query_map([], |row| {
                    Ok(serde_json::json!({
                        "id": row.get::<_, String>(0)?,
                        "kind": row.get::<_, String>(1)?,
                        "label": row.get::<_, String>(2)?,
                        "model": row.get::<_, String>(3)?,
                        "promptTokens": row.get::<_, i64>(4)?.max(0) as u64,
                        "completionTokens": row.get::<_, i64>(5)?.max(0) as u64,
                        "estimatedCost": row.get::<_, f64>(6)?,
                        "currency": row.get::<_, String>(7)?,
                        "priced": row.get::<_, i64>(8)? != 0,
                        "createdAt": row.get::<_, i64>(9)?,
                    }))
                })
                .map_err(db_err)?;
            rows.collect::<Result<Vec<_>, _>>().map_err(db_err)?
        };

        let mut models = by_model
            .into_iter()
            .map(|(model, (spend, tokens, jobs))| {
                serde_json::json!({
                    "model": model,
                    "spendCny": round_money(spend),
                    "tokens": tokens,
                    "jobs": jobs
                })
            })
            .collect::<Vec<_>>();
        models.sort_by(|a, b| {
            b.get("spendCny")
                .and_then(serde_json::Value::as_f64)
                .unwrap_or(0.0)
                .partial_cmp(
                    &a.get("spendCny")
                        .and_then(serde_json::Value::as_f64)
                        .unwrap_or(0.0),
                )
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        Ok(serde_json::json!({
            "month": now.format("%Y-%m").to_string(),
            "spendCny": round_money(spend),
            "budgetCny": round_money(budget),
            "percent": if budget > 0.0 { ((spend / budget) * 100.0).min(999.0) } else { 0.0 },
            "jobs": count,
            "pricedJobs": priced_jobs,
            "actualJobs": actual_jobs,
            "usageEvents": usage_events,
            "recentEvents": recent_events,
            "tokens": tokens,
            "byModel": models
        }))
    }

    pub fn list_subscriptions(&self, vault: &str) -> Result<Vec<Subscription>, String> {
        let conn = self.lock()?;
        let mut statement = conn
            .prepare(&subscription_select(
                "WHERE s.vault_path = ?1 ORDER BY s.created_at DESC",
            ))
            .map_err(db_err)?;
        let rows = statement
            .query_map(params![vault], subscription_from_row)
            .map_err(db_err)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(db_err)?;
        Ok(rows)
    }

    pub fn get_subscription(&self, id: &str) -> Result<Option<Subscription>, String> {
        let conn = self.lock()?;
        conn.query_row(
            &subscription_select("WHERE s.id = ?1"),
            params![id],
            subscription_from_row,
        )
        .optional()
        .map_err(db_err)
    }

    pub fn subscription_by_mid(
        &self,
        vault: &str,
        mid: i64,
    ) -> Result<Option<Subscription>, String> {
        let conn = self.lock()?;
        conn.query_row(
            &subscription_select("WHERE s.vault_path = ?1 AND s.mid = ?2"),
            params![vault, mid],
            subscription_from_row,
        )
        .optional()
        .map_err(db_err)
    }

    pub fn save_subscription(
        &self,
        vault: &str,
        input: &SubscriptionInput,
    ) -> Result<Subscription, String> {
        let now = now_ms();
        let id = if input.id.trim().is_empty() {
            format!("sub_{}", uuid::Uuid::new_v4().simple())
        } else {
            input.id.trim().to_string()
        };
        let filters_json =
            serde_json::to_string(&input.filters).map_err(|error| error.to_string())?;
        let interval = input.interval_minutes.clamp(10, 24 * 60) as i64;
        let existing: Option<(i64, i64, i64, String, i64, i64, i64, String)> = {
            let conn = self.lock()?;
            conn.query_row(
                "SELECT baseline_at, next_check_at, enabled, kind, media_id,
                        auto_classify, mid, target_folder FROM production_subscriptions
                 WHERE vault_path = ?1 AND id = ?2",
                params![vault, id],
                |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                        row.get(5)?,
                        row.get(6)?,
                        row.get(7)?,
                    ))
                },
            )
            .optional()
            .map_err(db_err)?
        };
        let kind = if input.kind.trim().is_empty() {
            existing
                .as_ref()
                .map(|item| item.3.as_str())
                .unwrap_or("up")
                .to_string()
        } else {
            input.kind.trim().to_ascii_lowercase()
        };
        let kind = if kind == "favorites" {
            "favorites"
        } else {
            "up"
        };
        let media_id = if input.media_id > 0 {
            input.media_id
        } else {
            existing.as_ref().map(|item| item.4).unwrap_or(0)
        };
        let auto_classify = input
            .auto_classify
            .unwrap_or_else(|| existing.as_ref().map(|item| item.5 != 0).unwrap_or(false));
        let target_folder = match input.target_folder.as_deref() {
            Some(raw) => super::normalize_target_folder(raw)?,
            None => existing
                .as_ref()
                .map(|item| item.7.clone())
                .unwrap_or_default(),
        };
        let mid = if kind == "favorites" {
            if media_id <= 0 {
                return Err("没有识别到收藏夹".into());
            }
            -media_id
        } else if input.mid > 0 {
            input.mid
        } else {
            existing
                .as_ref()
                .map(|item| item.6)
                .filter(|mid| *mid > 0)
                .unwrap_or(0)
        };
        if kind == "up" && mid <= 0 {
            return Err("没有识别到 UP 主 UID".into());
        }
        let existing_by_mid: Option<String> = {
            let conn = self.lock()?;
            conn.query_row(
                "SELECT id FROM production_subscriptions WHERE vault_path = ?1 AND mid = ?2",
                params![vault, mid],
                |row| row.get(0),
            )
            .optional()
            .map_err(db_err)?
        };
        if let Some(existing) = existing_by_mid {
            if existing != id {
                return Err(if kind == "favorites" {
                    "这个收藏夹已经在订阅列表里".into()
                } else {
                    "这个 UP 已经在订阅列表里".into()
                });
            }
        }
        let conn = self.lock()?;
        if let Some((baseline_at, next_check, was_enabled, _, _, _, _, _)) = existing {
            let next_check = if input.enabled && (was_enabled == 0 || next_check == 0) {
                now
            } else {
                next_check
            };
            conn.execute(
                "UPDATE production_subscriptions
                 SET mid = ?3, name = ?4, avatar = ?5, enabled = ?6, interval_minutes = ?7,
                     template_id = ?8, prompt = ?9, filters_json = ?10, baseline_at = ?11,
                     next_check_at = ?12, updated_at = ?13, kind = ?14, media_id = ?15,
                     auto_classify = ?16, target_folder = ?17
                 WHERE vault_path = ?1 AND id = ?2",
                params![
                    vault,
                    id,
                    mid,
                    input.name.trim(),
                    input.avatar.trim(),
                    if input.enabled { 1 } else { 0 },
                    interval,
                    input.template_id.trim(),
                    input.prompt.trim(),
                    filters_json,
                    baseline_at,
                    next_check,
                    now,
                    kind,
                    media_id,
                    if auto_classify { 1 } else { 0 },
                    target_folder,
                ],
            )
            .map_err(db_err)?;
        } else {
            conn.execute(
                "INSERT INTO production_subscriptions
                  (id, vault_path, kind, media_id, mid, name, avatar, enabled, interval_minutes, template_id,
                   prompt, filters_json, baseline_at, last_checked_at, next_check_at,
                   last_error, consecutive_failures, created_at, updated_at, auto_classify, target_folder)
                 VALUES (?1, ?2, ?13, ?14, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, 0, 0, ?11, '', 0, ?12, ?12, ?15, ?16)",
                params![
                    id,
                    vault,
                    mid,
                    input.name.trim(),
                    input.avatar.trim(),
                    if input.enabled { 1 } else { 0 },
                    interval,
                    input.template_id.trim(),
                    input.prompt.trim(),
                    filters_json,
                    now,
                    now,
                    kind,
                    media_id,
                    if auto_classify { 1 } else { 0 },
                    target_folder,
                ],
            )
            .map_err(db_err)?;
        }
        drop(conn);
        self.get_subscription(&id)?
            .ok_or_else(|| "订阅保存后读取失败".to_string())
    }

    pub fn set_subscription_enabled(
        &self,
        vault: &str,
        id: &str,
        enabled: bool,
    ) -> Result<(), String> {
        let conn = self.lock()?;
        let changed = conn
            .execute(
                "UPDATE production_subscriptions
                 SET enabled = ?3, next_check_at = CASE WHEN ?3 = 1 AND enabled = 0 THEN ?4 ELSE next_check_at END,
                     last_error = CASE WHEN ?3 = 1 THEN '' ELSE last_error END,
                     updated_at = ?4
                 WHERE vault_path = ?1 AND id = ?2",
                params![vault, id, if enabled { 1 } else { 0 }, now_ms()],
            )
            .map_err(db_err)?;
        if changed == 0 {
            return Err("订阅不存在".into());
        }
        Ok(())
    }

    pub fn delete_subscription(&self, vault: &str, id: &str) -> Result<(), String> {
        let mut conn = self.lock()?;
        let tx = conn.transaction().map_err(db_err)?;
        let mid: Option<i64> = tx
            .query_row(
                "SELECT mid FROM production_subscriptions WHERE vault_path = ?1 AND id = ?2",
                params![vault, id],
                |row| row.get(0),
            )
            .optional()
            .map_err(db_err)?;
        let Some(mid) = mid else {
            return Err("订阅不存在".into());
        };
        tx.execute(
            "DELETE FROM production_seen_videos WHERE vault_path = ?1 AND mid = ?2",
            params![vault, mid],
        )
        .map_err(db_err)?;
        tx.execute(
            "DELETE FROM production_subscriptions WHERE vault_path = ?1 AND id = ?2",
            params![vault, id],
        )
        .map_err(db_err)?;
        tx.commit().map_err(db_err)?;
        Ok(())
    }

    pub fn due_subscriptions(&self, vault: &str, now: i64) -> Result<Vec<Subscription>, String> {
        let conn = self.lock()?;
        let mut statement = conn
            .prepare(&subscription_select(
                "WHERE s.vault_path = ?1 AND s.enabled = 1 AND s.next_check_at <= ?2
             ORDER BY s.next_check_at ASC LIMIT 8",
            ))
            .map_err(db_err)?;
        let rows = statement
            .query_map(params![vault, now], subscription_from_row)
            .map_err(db_err)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(db_err)?;
        Ok(rows)
    }

    pub fn record_subscription_check(
        &self,
        id: &str,
        checked_at: i64,
        next_check_at: i64,
        error: &str,
        message: &str,
        failures: u32,
    ) -> Result<(), String> {
        let conn = self.lock()?;
        conn.execute(
            "UPDATE production_subscriptions
             SET last_checked_at = ?2, next_check_at = ?3, last_error = ?4,
                 last_message = ?5, consecutive_failures = ?6, updated_at = ?2
             WHERE id = ?1",
            params![
                id,
                checked_at,
                next_check_at,
                truncate(error, 500),
                truncate(message, 500),
                failures
            ],
        )
        .map_err(db_err)?;
        Ok(())
    }

    pub fn set_subscription_baseline(&self, id: &str, baseline_at: i64) -> Result<(), String> {
        let conn = self.lock()?;
        conn.execute(
            "UPDATE production_subscriptions SET baseline_at = ?2, updated_at = ?3 WHERE id = ?1",
            params![id, baseline_at, now_ms()],
        )
        .map_err(db_err)?;
        Ok(())
    }

    pub fn seen_exists(&self, vault: &str, mid: i64, bvid: &str) -> Result<bool, String> {
        let conn = self.lock()?;
        let count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM production_seen_videos
                 WHERE vault_path = ?1 AND mid = ?2 AND bvid = ?3",
                params![vault, mid, bvid],
                |row| row.get(0),
            )
            .map_err(db_err)?;
        Ok(count > 0)
    }

    pub fn insert_seen(
        &self,
        vault: &str,
        mid: i64,
        video: &super::BiliVideoRef,
        status: &str,
        job_id: &str,
        note_id: &str,
    ) -> Result<bool, String> {
        let now = now_ms();
        let conn = self.lock()?;
        let changed = conn
            .execute(
                "INSERT OR IGNORE INTO production_seen_videos
                  (vault_path, mid, bvid, title, author, pubdate, duration, cover, status,
                   job_id, note_id, first_seen_at, updated_at, fav_time)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?12, ?13)",
                params![
                    vault,
                    mid,
                    video.bvid,
                    video.title,
                    video.author,
                    video.pubdate,
                    video.duration,
                    video.cover,
                    status,
                    job_id,
                    note_id,
                    now,
                    video.fav_time,
                ],
            )
            .map_err(db_err)?;
        Ok(changed > 0)
    }

    pub fn mark_seen(
        &self,
        vault: &str,
        mid: i64,
        bvid: &str,
        status: &str,
        job_id: &str,
        note_id: &str,
    ) -> Result<(), String> {
        let conn = self.lock()?;
        conn.execute(
            "UPDATE production_seen_videos
             SET status = ?4, job_id = ?5, note_id = ?6, updated_at = ?7
             WHERE vault_path = ?1 AND mid = ?2 AND bvid = ?3",
            params![vault, mid, bvid, status, job_id, note_id, now_ms()],
        )
        .map_err(db_err)?;
        Ok(())
    }

    pub fn set_seen_template(
        &self,
        vault: &str,
        mid: i64,
        bvid: &str,
        template_id: &str,
    ) -> Result<(), String> {
        let conn = self.lock()?;
        conn.execute(
            "UPDATE production_seen_videos
             SET classified_template = ?4, updated_at = ?5
             WHERE vault_path = ?1 AND mid = ?2 AND bvid = ?3",
            params![vault, mid, bvid, template_id, now_ms()],
        )
        .map_err(db_err)?;
        Ok(())
    }

    /// Update the durable ledger from the job outcome. `attempted` increments
    /// the attempt counter only for real runs, not for "already published"
    /// reconciliation.
    pub fn mark_seen_result(
        &self,
        job_id: &str,
        status: &str,
        error: &str,
        next_attempt_at: i64,
        attempted: bool,
    ) -> Result<(), String> {
        let now = now_ms();
        let conn = self.lock()?;
        conn.execute(
            "UPDATE production_seen_videos
             SET status = ?2, last_error = ?3, next_attempt_at = ?4,
                 attempts = attempts + ?5,
                 finished_at = CASE WHEN ?2 = 'success' THEN ?6 ELSE 0 END,
                 updated_at = ?6
             WHERE job_id = ?1",
            params![
                job_id,
                status,
                truncate(error, 500),
                next_attempt_at,
                if attempted { 1 } else { 0 },
                now,
            ],
        )
        .map_err(db_err)?;
        Ok(())
    }

    /// Failure before a job row exists (for example the template rejected the
    /// source): keep the video in the durable backlog with a backoff.
    pub fn mark_seen_failure(
        &self,
        vault: &str,
        mid: i64,
        bvid: &str,
        status: &str,
        error: &str,
        next_attempt_at: i64,
    ) -> Result<(), String> {
        let conn = self.lock()?;
        conn.execute(
            "UPDATE production_seen_videos
             SET status = ?4, last_error = ?5, next_attempt_at = ?6,
                 attempts = attempts + 1, job_id = '', updated_at = ?7
             WHERE vault_path = ?1 AND mid = ?2 AND bvid = ?3",
            params![
                vault,
                mid,
                bvid,
                status,
                truncate(error, 500),
                next_attempt_at,
                now_ms(),
            ],
        )
        .map_err(db_err)?;
        Ok(())
    }

    /// Bring the seen ledger back in sync with the job table. This is the
    /// crash-recovery seam: a job that finished (or died) while the app was off
    /// must not leave its video permanently "queued".
    pub fn reconcile_seen(&self, vault: &str) -> Result<usize, String> {
        let rows = {
            let conn = self.lock()?;
            let mut statement = conn
                .prepare(
                    "SELECT v.mid, v.bvid, v.status, v.job_id, v.attempts,
                            j.status, j.error, j.next_retry_at
                     FROM production_seen_videos v
                     LEFT JOIN production_jobs j ON j.id = v.job_id
                     WHERE v.vault_path = ?1 AND v.status IN ('queued','pending','failed','blocked')",
                )
                .map_err(db_err)?;
            let rows = statement
                .query_map(params![vault], |row| {
                    Ok((
                        row.get::<_, i64>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, String>(2)?,
                        row.get::<_, String>(3)?,
                        row.get::<_, i64>(4)?,
                        row.get::<_, Option<String>>(5)?,
                        row.get::<_, Option<String>>(6)?,
                        row.get::<_, Option<i64>>(7)?,
                    ))
                })
                .map_err(db_err)?
                .collect::<Result<Vec<_>, _>>()
                .map_err(db_err)?;
            rows
        };
        let now = now_ms();
        let mut changed = 0usize;
        for (mid, bvid, seen_status, job_id, _attempts, job_status, error, next_retry) in rows {
            if job_id.is_empty() {
                // A video marked "queued" before start() but left without a job
                // (crash between the two writes) goes back to pending. Rows
                // with their own backoff/error must keep it; they have no job
                // row to reconcile against.
                if seen_status != "queued" {
                    continue;
                }
                let conn = self.lock()?;
                conn.execute(
                    "UPDATE production_seen_videos
                     SET status = 'pending', next_attempt_at = ?4, updated_at = ?4
                     WHERE vault_path = ?1 AND mid = ?2 AND bvid = ?3",
                    params![vault, mid, bvid, now],
                )
                .map_err(db_err)?;
                changed += 1;
                continue;
            }
            let job_status = job_status.unwrap_or_default();
            let target = match job_status.as_str() {
                "success" => Some(("success", String::new(), 0i64)),
                "error" | "interrupted" => Some((
                    if seen_status == "blocked" {
                        "blocked"
                    } else {
                        "failed"
                    },
                    error.unwrap_or_default(),
                    next_retry.unwrap_or(now).max(now),
                )),
                "cancelled" => Some(("cancelled", "用户取消".into(), 0)),
                "queued" | "running" => None,
                // The job row was deleted (clear history) or the seen row was
                // queued before the job was written: put it back in the queue.
                _ => Some(("pending", String::new(), now)),
            };
            let Some((status, message, next_at)) = target else {
                continue;
            };
            if status == seen_status && status != "pending" {
                continue;
            }
            let conn = self.lock()?;
            conn.execute(
                "UPDATE production_seen_videos
                 SET status = ?4, last_error = ?5, next_attempt_at = ?6,
                     job_id = CASE WHEN ?4 = 'pending' THEN '' ELSE job_id END,
                     finished_at = CASE WHEN ?4 = 'success' THEN ?7 ELSE finished_at END,
                     updated_at = ?7
                 WHERE vault_path = ?1 AND mid = ?2 AND bvid = ?3",
                params![
                    vault,
                    mid,
                    bvid,
                    status,
                    truncate(&message, 500),
                    next_at,
                    now,
                ],
            )
            .map_err(db_err)?;
            changed += 1;
        }
        Ok(changed)
    }

    /// Videos that are ready to be handed to the production pipeline, oldest
    /// discovery first so a backlog cannot starve.
    pub fn pending_videos(
        &self,
        vault: &str,
        now: i64,
        limit: usize,
    ) -> Result<Vec<SeenVideo>, String> {
        let conn = self.lock()?;
        let mut statement = conn
            .prepare(
                "SELECT mid, bvid, title, pubdate, duration, cover, status, job_id, note_id,
                        attempts, last_error, next_attempt_at, finished_at, first_seen_at, updated_at,
                        fav_time, classified_template, author
                 FROM production_seen_videos v
                 WHERE v.vault_path = ?1
                   AND v.status IN ('pending','failed','blocked')
                   AND v.next_attempt_at <= ?2
                   AND NOT EXISTS (
                     SELECT 1 FROM production_jobs j
                     WHERE j.id = v.job_id
                       AND j.status IN ('queued','running','success','error','interrupted')
                   )
                 ORDER BY v.first_seen_at ASC, v.pubdate ASC
                 LIMIT ?3",
            )
            .map_err(db_err)?;
        let rows = statement
            .query_map(params![vault, now, limit as i64], row_to_seen)
            .map_err(db_err)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(db_err)?;
        Ok(rows)
    }

    pub fn count_seen(&self, vault: &str, statuses: &[&str]) -> Result<u32, String> {
        if statuses.is_empty() {
            return Ok(0);
        }
        let placeholders = vec!["?"; statuses.len()].join(",");
        let sql = format!(
            "SELECT COUNT(*) FROM production_seen_videos
             WHERE vault_path = ? AND status IN ({placeholders})"
        );
        let conn = self.lock()?;
        let mut statement = conn.prepare(&sql).map_err(db_err)?;
        let mut params: Vec<&dyn rusqlite::ToSql> = vec![&vault];
        for status in statuses {
            params.push(status);
        }
        let count: i64 = statement
            .query_row(params.as_slice(), |row| row.get(0))
            .map_err(db_err)?;
        Ok(count as u32)
    }

    pub fn recent_seen(
        &self,
        vault: &str,
        mid: i64,
        limit: usize,
    ) -> Result<Vec<SeenVideo>, String> {
        let conn = self.lock()?;
        let mut statement = conn
            .prepare(
                "SELECT mid, bvid, title, pubdate, duration, cover, status, job_id, note_id,
                        attempts, last_error, next_attempt_at, finished_at, first_seen_at, updated_at,
                        fav_time, classified_template, author
                 FROM production_seen_videos
                 WHERE vault_path = ?1 AND mid = ?2
                 ORDER BY CASE WHEN fav_time > 0 THEN fav_time ELSE pubdate END DESC,
                          first_seen_at DESC LIMIT ?3",
            )
            .map_err(db_err)?;
        let rows = statement
            .query_map(params![vault, mid, limit as i64], row_to_seen)
            .map_err(db_err)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(db_err)?;
        Ok(rows)
    }

    pub fn queued_auto_today(&self, vault: &str) -> Result<u32, String> {
        let start = start_of_today_ms();
        let conn = self.lock()?;
        let count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM production_jobs
                 WHERE vault_path = ?1 AND auto = 1 AND created_at >= ?2
                   AND status != 'cancelled'",
                params![vault, start],
                |row| row.get(0),
            )
            .map_err(db_err)?;
        Ok(count as u32)
    }

    pub fn wake_subscriptions_after_login(&self) -> Result<usize, String> {
        let conn = self.lock()?;
        let changed = conn
            .execute(
                "UPDATE production_subscriptions
                 SET next_check_at = 0, last_error = '', updated_at = ?1
                 WHERE enabled = 1 AND (last_error LIKE '%登录%' OR last_error LIKE '%扫码%')",
                params![now_ms()],
            )
            .map_err(db_err)?;
        Ok(changed)
    }

    pub fn data_usage(&self, root: &Path) -> Result<serde_json::Value, String> {
        let conn = self.lock()?;
        let total: i64 = conn
            .query_row("SELECT COUNT(*) FROM production_jobs", [], |row| row.get(0))
            .map_err(db_err)?;
        let finished: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM production_jobs WHERE status = 'success'",
                [],
                |row| row.get(0),
            )
            .map_err(db_err)?;
        drop(conn);
        let temp = dir_bytes(&root.join(".yebian").join("production-tmp"));
        let outbox = dir_bytes(&root.join(".yebian").join("outbox"));
        let checkpoint_bytes: i64 = {
            let conn = self.lock()?;
            conn.query_row(
                "SELECT COALESCE(SUM(payload_bytes), 0) FROM production_checkpoints",
                [],
                |row| row.get(0),
            )
            .map_err(db_err)?
        };
        Ok(serde_json::json!({
            "jobs": total,
            "finished": finished,
            "tempBytes": temp,
            "outboxBytes": outbox,
            "checkpointBytes": checkpoint_bytes,
        }))
    }
}

fn subscription_select(where_clause: &str) -> String {
    format!(
        "SELECT s.id, s.vault_path, s.mid, s.name, s.avatar, s.enabled, s.interval_minutes,
                s.template_id, s.prompt, s.filters_json, s.baseline_at, s.last_checked_at,
                s.next_check_at, s.last_error, s.last_message, s.consecutive_failures,
                s.created_at, s.updated_at,
                COALESCE((SELECT v.title FROM production_seen_videos v
                          WHERE v.vault_path = s.vault_path AND v.mid = s.mid
                          ORDER BY CASE WHEN v.fav_time > 0 THEN v.fav_time ELSE v.pubdate END DESC,
                                   v.first_seen_at DESC LIMIT 1), ''),
                COALESCE((SELECT v.bvid FROM production_seen_videos v
                          WHERE v.vault_path = s.vault_path AND v.mid = s.mid
                          ORDER BY CASE WHEN v.fav_time > 0 THEN v.fav_time ELSE v.pubdate END DESC,
                                   v.first_seen_at DESC LIMIT 1), ''),
                COALESCE((SELECT CASE WHEN v.fav_time > 0 THEN v.fav_time ELSE v.pubdate END
                          FROM production_seen_videos v
                          WHERE v.vault_path = s.vault_path AND v.mid = s.mid
                          ORDER BY CASE WHEN v.fav_time > 0 THEN v.fav_time ELSE v.pubdate END DESC,
                                   v.first_seen_at DESC LIMIT 1), 0),
                COALESCE((SELECT v.cover FROM production_seen_videos v
                          WHERE v.vault_path = s.vault_path AND v.mid = s.mid
                          ORDER BY CASE WHEN v.fav_time > 0 THEN v.fav_time ELSE v.pubdate END DESC,
                                   v.first_seen_at DESC LIMIT 1), ''),
                (SELECT COUNT(*) FROM production_seen_videos v
                 WHERE v.vault_path = s.vault_path AND v.mid = s.mid
                   AND v.status IN ('pending','queued','failed','blocked')),
                (SELECT COUNT(*) FROM production_seen_videos v
                 WHERE v.vault_path = s.vault_path AND v.mid = s.mid)
                , s.kind, s.media_id, s.auto_classify, s.target_folder
         FROM production_subscriptions s {where_clause}"
    )
}

fn subscription_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Subscription> {
    let filters_json: String = row.get(9)?;
    Ok(Subscription {
        id: row.get(0)?,
        vault_path: row.get(1)?,
        mid: row.get(2)?,
        name: row.get(3)?,
        avatar: row.get(4)?,
        enabled: row.get::<_, i64>(5)? != 0,
        interval_minutes: row.get::<_, i64>(6)?.max(10) as u32,
        template_id: row.get(7)?,
        prompt: row.get(8)?,
        filters: serde_json::from_str::<SubscriptionFilters>(&filters_json).unwrap_or_default(),
        baseline_at: row.get(10)?,
        last_checked_at: row.get(11)?,
        next_check_at: row.get(12)?,
        last_error: row.get(13)?,
        last_message: row.get(14)?,
        consecutive_failures: row.get::<_, i64>(15)?.max(0) as u32,
        created_at: row.get(16)?,
        updated_at: row.get(17)?,
        latest_title: row.get(18)?,
        latest_bvid: row.get(19)?,
        latest_pubdate: row.get(20)?,
        latest_cover: row.get(21)?,
        queued_count: row.get(22)?,
        seen_count: row.get(23)?,
        kind: row.get(24)?,
        media_id: row.get(25)?,
        auto_classify: row.get::<_, i64>(26)? != 0,
        target_folder: row.get(27)?,
    })
}

/// The first subscription release shipped a 10-video/day cap. With nine
/// subscriptions that left a permanent 3+ video backlog (observed on
/// 2026-11-14). Raise it once to 50; the monthly budget remains the real cost
/// guard, and the cap is still user-adjustable. The marker is device-local so
/// each machine migrates its own copy exactly once.
fn migrate_auto_daily_cap(conn: &Connection) -> Result<(), String> {
    let migrated: Option<String> = conn
        .query_row(
            "SELECT value FROM settings WHERE key = 'production.auto.daily_cap_v2'",
            [],
            |row| row.get(0),
        )
        .optional()
        .map_err(db_err)?;
    if migrated.is_some() {
        return Ok(());
    }
    let current: Option<String> = conn
        .query_row(
            "SELECT value FROM settings WHERE key = 'production.auto.max_per_day'",
            [],
            |row| row.get(0),
        )
        .optional()
        .map_err(db_err)?;
    if current.as_deref().map(str::trim) == Some("10") || current.is_none() {
        conn.execute(
            "INSERT INTO settings (key, value) VALUES ('production.auto.max_per_day', '50')
             ON CONFLICT(key) DO UPDATE SET value = '50'",
            [],
        )
        .map_err(db_err)?;
    }
    conn.execute(
        "INSERT INTO settings (key, value) VALUES ('production.auto.daily_cap_v2', '1')
         ON CONFLICT(key) DO UPDATE SET value = '1'",
        [],
    )
    .map_err(db_err)?;
    Ok(())
}

/// The first engine release still shipped `video-note` as the factory
/// production default. Existing devices therefore keep opening the wizard on a
/// legacy pipeline even though the engine is now the product. Migrate that
/// factory value once; a later deliberate choice is left alone.
fn migrate_default_template(conn: &Connection) -> Result<(), String> {
    let migrated: Option<String> = conn
        .query_row(
            "SELECT value FROM settings WHERE key = 'production.default_template_v2'",
            [],
            |row| row.get(0),
        )
        .optional()
        .map_err(db_err)?;
    if migrated.is_some() {
        return Ok(());
    }
    let current: Option<String> = conn
        .query_row(
            "SELECT value FROM settings WHERE key = 'production.default_template'",
            [],
            |row| row.get(0),
        )
        .optional()
        .map_err(db_err)?;
    if matches!(current.as_deref(), Some("video-note") | Some("text-note")) {
        conn.execute(
            "INSERT INTO settings (key, value) VALUES ('production.default_template', 'ai-note')
             ON CONFLICT(key) DO UPDATE SET value = 'ai-note'",
            [],
        )
        .map_err(db_err)?;
    }
    conn.execute(
        "INSERT INTO settings (key, value) VALUES ('production.default_template_v2', '1')
         ON CONFLICT(key) DO UPDATE SET value = '1'",
        [],
    )
    .map_err(db_err)?;
    Ok(())
}

/// The first whole-note layout release shipped `production.visual.layout`
/// defaulting to on, and saving any settings persisted that default. Restore
/// the Markdown/legacy visual default once for existing devices; a later
/// deliberate opt-in is kept because the marker stops this from running again.
fn migrate_visual_layout_default(conn: &Connection) -> Result<(), String> {
    let migrated: Option<String> = conn
        .query_row(
            "SELECT value FROM settings WHERE key = 'production.visual.layout_default_v2'",
            [],
            |row| row.get(0),
        )
        .optional()
        .map_err(db_err)?;
    if migrated.is_some() {
        return Ok(());
    }
    conn.execute(
        "DELETE FROM settings WHERE key = 'production.visual.layout'",
        [],
    )
    .map_err(db_err)?;
    conn.execute(
        "INSERT INTO settings (key, value) VALUES ('production.visual.layout_default_v2', '1')
         ON CONFLICT(key) DO UPDATE SET value = '1'",
        [],
    )
    .map_err(db_err)?;
    Ok(())
}

fn migrate_subscription_chain(conn: &Connection) -> Result<(), String> {
    let migrated: Option<String> = conn
        .query_row(
            "SELECT value FROM settings WHERE key = 'production.subscription_chain'",
            [],
            |row| row.get(0),
        )
        .optional()
        .map_err(db_err)?;
    if migrated.as_deref() == Some("ai-note-citations-3") {
        return Ok(());
    }
    conn.execute(
        "UPDATE production_subscriptions SET template_id = 'ai-note'
         WHERE template_id IN ('video-note', 'text-note')",
        [],
    )
    .map_err(db_err)?;
    // Do not rewrite prompts here. P195 forced every ai-note subscription onto
    // 「视频笔记·结构版」, which later overrode the production default prompt
    // (速览版) and made auto notes look like the old chain. The subscription
    // form now follows production.settings.defaultPrompt.
    conn.execute(
        "INSERT INTO settings (key, value) VALUES ('production.subscription_chain', 'ai-note-citations-3')
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        [],
    )
    .map_err(db_err)?;
    Ok(())
}

fn migrate_ai_key(conn: &Connection) -> Result<(), String> {
    let legacy: Option<String> = conn
        .query_row(
            "SELECT value FROM settings WHERE key = 'production.ai.api_key'",
            [],
            |row| row.get(0),
        )
        .optional()
        .map_err(db_err)?;
    let Some(legacy) = legacy.filter(|value| !value.trim().is_empty()) else {
        return Ok(());
    };
    let provider: String = conn
        .query_row(
            "SELECT value FROM settings WHERE key = 'production.ai.provider'",
            [],
            |row| row.get(0),
        )
        .optional()
        .map_err(db_err)?
        .unwrap_or_else(|| "deepseek".to_string());
    let key = format!("production.ai.api_key.{provider}");
    conn.execute(
        "INSERT INTO settings (key, value) VALUES (?1, ?2)
         ON CONFLICT(key) DO NOTHING",
        params![key, legacy],
    )
    .map_err(db_err)?;
    conn.execute(
        "DELETE FROM settings WHERE key = 'production.ai.api_key'",
        [],
    )
    .map_err(db_err)?;
    Ok(())
}

fn row_to_seen(row: &rusqlite::Row<'_>) -> rusqlite::Result<SeenVideo> {
    Ok(SeenVideo {
        mid: row.get(0)?,
        bvid: row.get(1)?,
        title: row.get(2)?,
        pubdate: row.get(3)?,
        duration: row.get(4)?,
        cover: row.get(5)?,
        status: row.get(6)?,
        job_id: row.get(7)?,
        note_id: row.get(8)?,
        attempts: row.get::<_, i64>(9)?.max(0) as u32,
        last_error: row.get(10)?,
        next_attempt_at: row.get(11)?,
        finished_at: row.get(12)?,
        first_seen_at: row.get(13)?,
        updated_at: row.get(14)?,
        fav_time: row.get(15)?,
        classified_template: row.get(16)?,
        author: row.get(17)?,
    })
}

pub(crate) fn start_of_today_ms() -> i64 {
    Local::now()
        .date_naive()
        .and_hms_opt(0, 0, 0)
        .and_then(|date| Local.from_local_datetime(&date).single())
        .map(|date| date.timestamp_millis())
        .unwrap_or(0)
}

fn row_to_job(row: &rusqlite::Row<'_>) -> rusqlite::Result<Job> {
    let source_json: String = row.get(6)?;
    let options_json: String = row.get(7)?;
    let result_json: String = row.get(14)?;
    let usage_json: String = row.get(15)?;
    Ok(Job {
        id: row.get(0)?,
        title: row.get(1)?,
        template_id: row.get(2)?,
        source_kind: row.get(3)?,
        provider: row.get(4)?,
        model: row.get(5)?,
        source: serde_json::from_str(&source_json).unwrap_or_default(),
        options: serde_json::from_str(&options_json).unwrap_or_default(),
        status: row.get(8)?,
        progress: row.get(9)?,
        current_step: row.get(10)?,
        error: row.get(11)?,
        note_id: row.get(12)?,
        note_rel_path: row.get(13)?,
        result: serde_json::from_str(&result_json).ok(),
        usage: serde_json::from_str(&usage_json).unwrap_or_default(),
        created_at: row.get(16)?,
        updated_at: row.get(17)?,
        started_at: row.get(18)?,
        finished_at: row.get(19)?,
        vault_path: row.get(20)?,
        auto: row.get::<_, i64>(21)? != 0,
        retry_count: row.get::<_, i64>(22)?.max(0) as u32,
        next_retry_at: row.get(23)?,
        last_error_kind: row.get(24)?,
        steps: Vec::new(),
    })
}

fn row_to_checkpoint(row: &rusqlite::Row<'_>) -> rusqlite::Result<CheckpointRow> {
    Ok(CheckpointRow {
        job_id: row.get(0)?,
        unit_key: row.get(1)?,
        step_key: row.get(2)?,
        kind: row.get(3)?,
        input_hash: row.get(4)?,
        payload_json: row.get(5)?,
        usage_json: row.get(6)?,
        payload_bytes: row.get(7)?,
        created_at: row.get(8)?,
        updated_at: row.get(9)?,
    })
}

fn steps_for(template: &TemplateInfo, source: &SourceSpec, options: &JobOptions) -> Vec<JobStep> {
    let multiple = source.kind == "favorites" || source.videos.len() > 1 || source.pages.len() > 1;
    let operation = options.note_mode.trim() == "operation";
    let engine_terms =
        super::engine_mode::resolve(&template.id).is_some_and(|mode| mode.capabilities.terms);
    let mut seeds = templates::steps_for(&template.id, &source.kind, multiple);
    let mut at = seeds
        .iter()
        .position(|step| step.key == "transcribe")
        .map(|index| index + 1)
        .or_else(|| {
            seeds
                .iter()
                .position(|step| step.key == "source")
                .map(|index| index + 1)
        })
        .unwrap_or(0);
    if options.screen_reader.trim() == "vision"
        && !matches!(source.kind.as_str(), "text")
        && !seeds.iter().any(|step| step.key == "screen")
    {
        seeds.insert(
            at.min(seeds.len()),
            templates::JobStepSeed {
                key: "screen".into(),
                label: "画面识别".into(),
            },
        );
        at += 1;
    }
    if operation || engine_terms {
        // The terms pass must happen after ASR (or after the source for text
        // templates) and before the model sees the material.
        if !seeds.iter().any(|step| step.key == "terms") {
            seeds.insert(
                at.min(seeds.len()),
                templates::JobStepSeed {
                    key: "terms".into(),
                    label: "术语校正".into(),
                },
            );
        }
    }
    seeds
        .into_iter()
        .enumerate()
        .map(|(index, step)| JobStep {
            index,
            key: step.key,
            label: step.label,
            status: "pending".into(),
            detail: String::new(),
        })
        .collect()
}

fn source_key(source: &SourceSpec) -> String {
    match source.kind.as_str() {
        "text" => {
            let mut hasher = Sha256::new();
            hasher.update(source.text.as_bytes());
            hex::encode(&hasher.finalize()[..12])
        }
        "file" => source.path.clone(),
        "bili" => format!("{}|{:?}", source.url, source.pages),
        "favorites" => source
            .videos
            .iter()
            .map(|item| item.bvid.clone())
            .collect::<Vec<_>>()
            .join(","),
        _ => source.kind.clone(),
    }
}

fn legacy_note_id(template_id: &str, source_key: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(template_id.as_bytes());
    hasher.update(b"\0");
    hasher.update(source_key.as_bytes());
    format!("yn-{}", hex::encode(&hasher.finalize()[..12]))
}

fn stable_note_id(source_key: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(source_key.as_bytes());
    format!("yn-{}", hex::encode(&hasher.finalize()[..12]))
}

fn source_url_from_key(key: &str) -> &str {
    key.split('|').next().unwrap_or("")
}

/// Old builds wrote a template-derived note id and did not always leave a
/// registry entry. Match those files by source URL so switching to the
/// source-only identity updates them instead of creating a second note.
fn existing_note_in_vault(root: &Path, kind: &str, key: &str) -> Option<String> {
    if kind != "bili" {
        return None;
    }
    let url = source_url_from_key(key);
    if url.is_empty() {
        return None;
    }
    let mut candidates = Vec::new();
    for path in crate::vault::walk_notes(root) {
        let Ok(raw) = std::fs::read_to_string(&path) else {
            continue;
        };
        let Some(note_url) = crate::vault::front_scalar_of(&raw, "原始链接") else {
            continue;
        };
        if !super::same_source_url(&note_url, url) || super::is_transcript_note(&path, &raw) {
            continue;
        }
        let Some(note_id) = crate::vault::front_id_of(&raw) else {
            continue;
        };
        if note_id.is_empty() {
            continue;
        }
        let rel_path = crate::vault::rel_path(&path, root);
        candidates.push((
            super::canonical_note_rank(&rel_path),
            super::is_numbered_copy(&rel_path),
            crate::vault::mtime_ms(&path),
            note_id,
        ));
    }
    candidates.sort_by(|left, right| {
        left.0
            .cmp(&right.0)
            .then_with(|| left.1.cmp(&right.1))
            .then_with(|| right.2.cmp(&left.2))
            .then_with(|| left.3.cmp(&right.3))
    });
    candidates
        .into_iter()
        .next()
        .map(|(_, _, _, note_id)| note_id)
}

fn note_file_for_id(root: &Path, note_id: &str) -> Option<std::path::PathBuf> {
    crate::vault::walk_notes(root).into_iter().find(|path| {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|raw| crate::vault::front_id_of(&raw))
            .as_deref()
            == Some(note_id)
    })
}

fn truncate(value: &str, limit: usize) -> String {
    if value.chars().count() <= limit {
        value.to_string()
    } else {
        value.chars().take(limit).collect::<String>() + "…"
    }
}

fn round_money(value: f64) -> f64 {
    (value * 10000.0).round() / 10000.0
}

fn dir_bytes(path: &Path) -> u64 {
    let mut total = 0u64;
    let Ok(entries) = std::fs::read_dir(path) else {
        return 0;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if let Ok(meta) = entry.metadata() {
            if meta.is_file() {
                total += meta.len();
            } else if meta.is_dir() {
                total += dir_bytes(&path);
            }
        }
    }
    total
}

fn ensure_column(
    conn: &Connection,
    table: &str,
    column: &str,
    definition: &str,
) -> Result<(), String> {
    let exists: bool = conn
        .prepare(&format!("PRAGMA table_info({table})"))
        .map_err(db_err)?
        .query_map([], |row| row.get::<_, String>(1))
        .map_err(db_err)?
        .filter_map(Result::ok)
        .any(|name| name == column);
    if !exists {
        conn.execute(
            &format!("ALTER TABLE {table} ADD COLUMN {column} {definition}"),
            [],
        )
        .map_err(db_err)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::production::{JobOptions, StartJobRequest, templates};

    fn temp_db() -> (std::path::PathBuf, ProductionStore) {
        let dir = std::env::temp_dir().join(format!(
            "yebian-production-{}",
            uuid::Uuid::new_v4().simple()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let store = ProductionStore::open(&dir.join("yebian.sqlite")).unwrap();
        (dir, store)
    }

    fn request() -> StartJobRequest {
        StartJobRequest {
            template_id: "text-note".into(),
            title: "测试笔记".into(),
            source: SourceSpec {
                kind: "text".into(),
                text: "一篇测试文稿".into(),
                ..SourceSpec::default()
            },
            options: JobOptions::default(),
        }
    }

    #[test]
    fn creates_lists_and_finishes_job() {
        let (dir, store) = temp_db();
        let template = templates::template("text-note").unwrap();
        let job = store.create_job(&dir, request(), &template).unwrap();
        assert_eq!(
            job.steps.first().map(|step| step.key.as_str()),
            Some("source")
        );
        assert!(job.steps.iter().all(|step| step.key != "transcribe"));
        let listed = store.list_jobs(10).unwrap();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].title, "测试笔记");
        store.start_job(&job.id).unwrap();
        store.set_step(&job.id, 0, "done", "ok").unwrap();
        let result = JobResult {
            body: "# 测试笔记\n\n正文".into(),
            summary: "测试".into(),
            ..JobResult::default()
        };
        store
            .finish(
                &job.id,
                &result,
                &Usage {
                    currency: "CNY".into(),
                    ..Usage::default()
                },
                "ScribeFlow/测试笔记.md",
            )
            .unwrap();
        let saved = store.get_job(&job.id).unwrap().unwrap();
        assert_eq!(saved.status, "success");
        assert_eq!(saved.note_rel_path, "ScribeFlow/测试笔记.md");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn saves_settings_defaults_and_prompt() {
        let (dir, store) = temp_db();
        let settings = store.settings();
        assert_eq!(settings.ai_model, DEFAULT_AI_MODEL);
        assert_eq!(settings.default_fields, vec!["人物", "事件"]);
        assert!(settings.visual_enabled);
        assert!(!settings.visual_layout);
        assert!(!settings.has_visual_key);
        store
            .save_settings(&SaveSettings {
                ai_key: Some("sk-test".into()),
                default_fields: Some(vec!["人物".into(), "公司".into()]),
                visual_enabled: Some(false),
                visual_layout: Some(true),
                visual_base_url: Some("https://vision.example/v1".into()),
                visual_model: Some("Qwen/Qwen3-VL-32B-Instruct".into()),
                visual_key: Some("vk-test".into()),
                ..SaveSettings::default()
            })
            .unwrap();
        let updated = store.settings();
        assert!(updated.has_ai_key);
        assert_eq!(updated.default_fields, vec!["人物", "公司"]);
        assert!(!updated.visual_enabled);
        assert!(updated.visual_layout);
        assert_eq!(updated.visual_base_url, "https://vision.example/v1");
        assert_eq!(updated.visual_model, "Qwen/Qwen3-VL-32B-Instruct");
        assert!(updated.has_visual_key);
        let saved = store
            .save_prompt(&PromptEntry {
                id: String::new(),
                name: "自定义".into(),
                description: "测试".into(),
                system: "你是测试".into(),
                builtin: false,
                created_at: 0,
                updated_at: 0,
            })
            .unwrap();
        assert_eq!(store.list_prompts().unwrap().len(), 1);
        store.delete_prompt(&saved.id).unwrap();
        assert!(store.list_prompts().unwrap().is_empty());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn glossary_round_trips_and_rejects_empty_names() {
        let (dir, store) = temp_db();
        let term = super::super::terms::GlossaryTerm {
            canonical: "Claude Code UI".into(),
            aliases: vec!["Cloud C O I".into()],
            context: vec!["界面".into()],
            ambiguous: false,
        };
        store
            .save_settings(&SaveSettings {
                glossary: Some(vec![term]),
                ..SaveSettings::default()
            })
            .unwrap();
        let saved = store
            .settings()
            .glossary
            .into_iter()
            .find(|item| item.canonical == "Claude Code UI")
            .expect("saved glossary term");
        assert_eq!(saved.aliases, vec!["Cloud C O I"]);
        assert_eq!(saved.context, vec!["界面"]);

        let empty = super::super::terms::GlossaryTerm {
            canonical: "  ".into(),
            aliases: Vec::new(),
            context: Vec::new(),
            ambiguous: false,
        };
        let error = store
            .save_settings(&SaveSettings {
                glossary: Some(vec![empty]),
                ..SaveSettings::default()
            })
            .unwrap_err();
        assert!(error.contains("规范名"), "{error}");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn ai_key_is_scoped_to_its_provider() {
        let (dir, store) = temp_db();
        store
            .save_settings(&SaveSettings {
                ai_provider: Some("deepseek".into()),
                ai_key: Some("sk-deepseek".into()),
                ..SaveSettings::default()
            })
            .unwrap();
        assert_eq!(store.ai_key("deepseek"), "sk-deepseek");
        assert!(store.settings().has_ai_key);
        store
            .save_settings(&SaveSettings {
                ai_provider: Some("openai".into()),
                ..SaveSettings::default()
            })
            .unwrap();
        assert_eq!(store.ai_key("deepseek"), "sk-deepseek");
        assert_eq!(store.ai_key("openai"), "");
        assert!(!store.settings().has_ai_key);
        store
            .save_settings(&SaveSettings {
                ai_key: Some("sk-openai".into()),
                ..SaveSettings::default()
            })
            .unwrap();
        assert_eq!(store.ai_key("openai"), "sk-openai");
        assert!(store.settings().has_ai_key);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn migrates_legacy_ai_key_to_the_saved_provider() {
        let (dir, store) = temp_db();
        store
            .set_setting("production.ai.provider", "deepseek")
            .unwrap();
        store
            .set_setting("production.ai.api_key", "sk-legacy")
            .unwrap();
        drop(store);
        let reopened = ProductionStore::open(&dir.join("yebian.sqlite")).unwrap();
        assert_eq!(reopened.ai_key("deepseek"), "sk-legacy");
        assert_eq!(reopened.get_setting("production.ai.api_key").unwrap(), None);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn keep_both_gets_a_new_note_id() {
        let (dir, store) = temp_db();
        let template = templates::template("text-note").unwrap();
        let normal = store.create_job(&dir, request(), &template).unwrap();
        let mut copy_request = request();
        copy_request.options.conflict_action = "keep_both".into();
        let copy = store.create_job(&dir, copy_request, &template).unwrap();
        assert_ne!(normal.note_id, copy.note_id);
        assert!(copy.note_id.starts_with("yn-"));
        assert_eq!(copy.options.conflict_action, "keep_both");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn explicit_note_path_binds_same_id_copy_instead_of_source_winner() {
        let (dir, store) = temp_db();
        let template = templates::template("text-note").unwrap();
        std::fs::create_dir_all(dir.join("时事")).unwrap();
        std::fs::write(
            dir.join("时事/当前稿.md"),
            "---\nid: \"yn-shared\"\n---\n\n当前副本",
        )
        .unwrap();
        let mut req = request();
        req.options.trace_note_path = "时事/当前稿.md".into();
        let job = store.create_job(&dir, req, &template).unwrap();
        assert_eq!(job.note_id, "yn-shared");
        assert_eq!(job.note_rel_path, "时事/当前稿.md");
        assert_eq!(job.options.trace_note_id, "yn-shared");

        let mut copy_req = request();
        copy_req.options.trace_note_path = "时事/当前稿.md".into();
        copy_req.options.conflict_action = "keep_both".into();
        let copy = store.create_job(&dir, copy_req, &template).unwrap();
        assert_ne!(copy.note_id, "yn-shared");
        assert!(copy.note_rel_path.is_empty());
        assert!(copy.options.trace_note_id.is_empty());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn templates_share_one_note_and_legacy_registry_is_reused() {
        let (dir, store) = temp_db();
        let source = SourceSpec {
            kind: "bili".into(),
            url: "same-video".into(),
            ..SourceSpec::default()
        };
        let key = ProductionStore::source_key_for(&source);
        assert_eq!(
            ProductionStore::note_id_for("ai-note", &source),
            ProductionStore::note_id_for("tech-note", &source)
        );

        let legacy = legacy_note_id("ai-note", &key);
        let note_rel = "待整理/同源笔记.md";
        std::fs::create_dir_all(dir.join("待整理")).unwrap();
        std::fs::write(dir.join(note_rel), "# 同源笔记\n\n正文").unwrap();
        let registry = dir.join(crate::artifact::REGISTRY_DIR);
        std::fs::create_dir_all(&registry).unwrap();
        let artifact = crate::artifact::StudioArtifact {
            artifact_id: legacy.clone(),
            note_id: legacy.clone(),
            source_key: key.clone(),
            note_rel_path: note_rel.into(),
            title: "同源笔记".into(),
            status: "published".into(),
            revision: 1,
            generated_at: "2026-01-01T00:00:00Z".into(),
            source: Some(crate::artifact::ArtifactSource {
                kind: "bili".into(),
                label: "B站".into(),
                url: source.url.clone(),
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
            registry.join(format!("{legacy}.json")),
            serde_json::to_string(&artifact).unwrap(),
        )
        .unwrap();

        assert_eq!(store.resolve_note_id(&dir, "tech-note", &source), legacy);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn resolve_note_id_adopts_a_legacy_note_without_registry() {
        let (dir, store) = temp_db();
        let source = SourceSpec {
            kind: "bili".into(),
            url: "https://www.bilibili.com/video/BVlegacy/".into(),
            ..SourceSpec::default()
        };
        let note_rel = "待整理/旧版成稿.md";
        std::fs::create_dir_all(dir.join("待整理")).unwrap();
        std::fs::write(
            dir.join(note_rel),
            "---\nid: \"yn-legacy-note\"\n标题: \"旧版成稿\"\n类型: \"视频笔记\"\n来源: \"B站\"\n作者: \"频道\"\n原始链接: \"https://www.bilibili.com/video/BVlegacy\"\n---\n\n正文",
        )
        .unwrap();

        assert_eq!(
            store.resolve_note_id(&dir, "ai-note", &source),
            "yn-legacy-note"
        );
        let artifact =
            crate::artifact::registry_for_note(&dir, "yn-legacy-note").expect("adopted artifact");
        assert_eq!(artifact.note_rel_path, note_rel);
        assert_eq!(artifact.revision, 0);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn delayed_retry_job_adopts_a_same_source_note() {
        let (dir, store) = temp_db();
        let source = SourceSpec {
            kind: "bili".into(),
            url: "https://www.bilibili.com/video/BVdelayed/".into(),
            ..SourceSpec::default()
        };
        let template = templates::template("ai-note").unwrap();
        let mut job = store
            .create_job(
                &dir,
                StartJobRequest {
                    template_id: "ai-note".into(),
                    title: "延迟任务".into(),
                    source: source.clone(),
                    options: JobOptions::default(),
                },
                &template,
            )
            .unwrap();
        let stale_id = job.note_id.clone();

        // Simulate an old task that already started, failed many times, and
        // left packages under the stale identity.
        store.start_job(&job.id).unwrap();
        {
            let conn = store.lock().unwrap();
            conn.execute(
                "UPDATE production_jobs SET retry_count = 44 WHERE id = ?1",
                params![job.id],
            )
            .unwrap();
        }
        std::fs::create_dir_all(dir.join(crate::artifact::OUTBOX_DIR).join(&stale_id)).unwrap();

        let note_rel = "待整理/排队期间恢复的同源稿.md";
        std::fs::create_dir_all(dir.join("待整理")).unwrap();
        std::fs::write(
            dir.join(note_rel),
            "---\nid: \"yn-restored\"\n标题: \"延迟任务\"\n类型: \"视频笔记\"\n来源: \"B站\"\n作者: \"频道\"\n原始链接: \"https://www.bilibili.com/video/BVdelayed\"\n---\n\n旧正文",
        )
        .unwrap();

        job = store.get_job(&job.id).unwrap().unwrap();
        assert_eq!(job.retry_count, 44);
        assert_eq!(job.status, "running");
        assert!(store.reconcile_note_binding(&dir, &mut job).unwrap());
        assert_ne!(job.note_id, stale_id);
        assert_eq!(job.note_id, "yn-restored");
        assert_eq!(job.note_rel_path, note_rel);
        let saved = store.get_job(&job.id).unwrap().unwrap();
        assert_eq!(saved.note_id, "yn-restored");
        assert_eq!(saved.note_rel_path, note_rel);

        // The binding is stable after the first reconciliation.
        assert!(!store.reconcile_note_binding(&dir, &mut job).unwrap());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn same_source_duplicates_are_grouped_without_merging_files() {
        let (dir, store) = temp_db();
        let current = "yn-current";
        let same_url_old = "yn-same-url";
        let same_key_old = "yn-same-key";
        let unrelated = "yn-unrelated";
        let url = "https://www.bilibili.com/video/BV1dup";
        let key = "https://www.bilibili.com/video/BV1dup|dup-video";
        std::fs::create_dir_all(dir.join("待整理")).unwrap();
        let registry = dir.join(crate::artifact::REGISTRY_DIR);
        std::fs::create_dir_all(&registry).unwrap();

        let make_artifact = |note_id: &str, source_key: &str, url: &str| {
            let note_rel = format!("待整理/{note_id}.md");
            std::fs::write(dir.join(&note_rel), format!("# {note_id}\n\n正文")).unwrap();
            crate::artifact::StudioArtifact {
                artifact_id: note_id.into(),
                note_id: note_id.into(),
                source_key: source_key.into(),
                note_rel_path: note_rel,
                title: note_id.into(),
                status: "published".into(),
                revision: 1,
                generated_at: "2026-01-01T00:00:00Z".into(),
                source: Some(crate::artifact::ArtifactSource {
                    kind: "bili".into(),
                    label: "B站".into(),
                    url: url.into(),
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
            }
        };

        for artifact in [
            make_artifact(current, key, url),
            make_artifact(same_url_old, "", url),
            make_artifact(same_key_old, key, ""),
            make_artifact(unrelated, "other-key", "https://example.com/other"),
        ] {
            std::fs::write(
                registry.join(format!("{}.json", artifact.note_id)),
                serde_json::to_string(&artifact).unwrap(),
            )
            .unwrap();
        }

        let ids = store.source_note_ids(&dir, current);
        assert_eq!(ids.first().map(String::as_str), Some(current));
        assert!(ids.iter().any(|id| id == same_url_old));
        assert!(ids.iter().any(|id| id == same_key_old));
        assert!(!ids.iter().any(|id| id == unrelated));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn usage_summary_groups_current_month_and_marks_unpriced_jobs() {
        let (dir, store) = temp_db();
        let template = templates::template("text-note").unwrap();
        store
            .save_settings(&SaveSettings {
                monthly_budget_cny: Some(4.0),
                ..SaveSettings::default()
            })
            .unwrap();
        for (index, cost, priced) in [(1, 1.5, true), (2, 0.5, false)] {
            let mut req = request();
            req.title = format!("用量测试 {index}");
            let job = store.create_job(&dir, req, &template).unwrap();
            store.start_job(&job.id).unwrap();
            store
                .finish(
                    &job.id,
                    &JobResult {
                        body: "# 测试".into(),
                        ..JobResult::default()
                    },
                    &Usage {
                        prompt_tokens: 600,
                        completion_tokens: 400,
                        estimated_cost: cost,
                        currency: "CNY".into(),
                        priced,
                        ..Usage::default()
                    },
                    "ScribeFlow/测试.md",
                )
                .unwrap();
        }
        let summary = store.usage_summary().unwrap();
        assert_eq!(
            summary.get("jobs").and_then(|value| value.as_u64()),
            Some(2)
        );
        assert_eq!(
            summary.get("pricedJobs").and_then(|value| value.as_u64()),
            Some(1)
        );
        assert_eq!(
            summary.get("tokens").and_then(|value| value.as_u64()),
            Some(2000)
        );
        assert!(
            (summary
                .get("spendCny")
                .and_then(|value| value.as_f64())
                .unwrap()
                - 2.0)
                .abs()
                < 0.001
        );
        assert!(
            (summary
                .get("percent")
                .and_then(|value| value.as_f64())
                .unwrap()
                - 50.0)
                .abs()
                < 0.001
        );

        store
            .record_usage_event(
                "map_context",
                "地图定位",
                "deepseek",
                "deepseek-v4-flash",
                &Usage {
                    prompt_tokens: 500,
                    completion_tokens: 300,
                    estimated_cost: 0.2,
                    currency: "CNY".into(),
                    priced: true,
                    ..Usage::default()
                },
            )
            .unwrap();
        let summary = store.usage_summary().unwrap();
        assert_eq!(
            summary.get("usageEvents").and_then(|value| value.as_u64()),
            Some(1)
        );
        let recent = summary
            .get("recentEvents")
            .and_then(|value| value.as_array())
            .expect("recentEvents");
        assert_eq!(recent.len(), 1);
        assert_eq!(
            recent[0].get("label").and_then(|value| value.as_str()),
            Some("地图定位")
        );
        assert_eq!(
            recent[0]
                .get("promptTokens")
                .and_then(|value| value.as_u64()),
            Some(500)
        );
        assert_eq!(
            summary.get("tokens").and_then(|value| value.as_u64()),
            Some(2800)
        );
        assert!(
            (summary
                .get("spendCny")
                .and_then(|value| value.as_f64())
                .unwrap()
                - 2.2)
                .abs()
                < 0.001
        );
        assert!(
            (summary
                .get("percent")
                .and_then(|value| value.as_f64())
                .unwrap()
                - 55.0)
                .abs()
                < 0.001
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn usage_summary_prefers_provider_actual_cost() {
        let (dir, store) = temp_db();
        let template = templates::template("text-note").unwrap();
        let job = store.create_job(&dir, request(), &template).unwrap();
        store.start_job(&job.id).unwrap();
        store
            .finish(
                &job.id,
                &JobResult {
                    body: "# 测试".into(),
                    ..JobResult::default()
                },
                &Usage {
                    prompt_tokens: 600,
                    completion_tokens: 400,
                    estimated_cost: 1.00,
                    currency: "CNY".into(),
                    priced: true,
                    audio_seconds: 60.0,
                    provider_cost: 0.01,
                    provider_currency: "USD".into(),
                    ..Usage::default()
                },
                "ScribeFlow/测试.md",
            )
            .unwrap();
        let summary = store.usage_summary().unwrap();
        assert_eq!(
            summary.get("actualJobs").and_then(|value| value.as_u64()),
            Some(1)
        );
        assert_eq!(
            summary.get("pricedJobs").and_then(|value| value.as_u64()),
            Some(1)
        );
        assert!(
            (summary
                .get("spendCny")
                .and_then(|value| value.as_f64())
                .unwrap()
                - 0.0803)
                .abs()
                < 0.001
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn keeps_prompt_versions_and_restores_as_a_new_version() {
        let (dir, store) = temp_db();
        let first = store
            .save_prompt(&PromptEntry {
                id: String::new(),
                name: "版本测试".into(),
                description: "v1".into(),
                system: "你是第一版".into(),
                builtin: false,
                created_at: 0,
                updated_at: 0,
            })
            .unwrap();
        let second = store
            .save_prompt(&PromptEntry {
                id: first.id.clone(),
                name: "版本测试".into(),
                description: "v2".into(),
                system: "你是第二版".into(),
                builtin: false,
                created_at: 0,
                updated_at: 0,
            })
            .unwrap();
        assert_eq!(first.id, second.id);
        let versions = store.list_prompt_versions(&first.id).unwrap();
        assert_eq!(versions.len(), 2);
        assert_eq!(versions[0].version, 2);
        assert_eq!(versions[0].chars, "你是第二版".chars().count());
        let restored = store.restore_prompt_version(&first.id, 1).unwrap();
        assert_eq!(restored.system, "你是第一版");
        let after = store.list_prompt_versions(&first.id).unwrap();
        assert_eq!(after.len(), 3);
        assert_eq!(after[0].version, 3);
        store.delete_prompt(&first.id).unwrap();
        assert!(store.list_prompt_versions(&first.id).unwrap().is_empty());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn cleanup_keeps_failed_accessories_until_explicitly_deleted() {
        let (dir, store) = temp_db();
        let template = templates::template("text-note").unwrap();

        let done = store.create_job(&dir, request(), &template).unwrap();
        store.start_job(&done.id).unwrap();
        store
            .finish(
                &done.id,
                &JobResult::default(),
                &Usage {
                    currency: "CNY".into(),
                    ..Usage::default()
                },
                "",
            )
            .unwrap();

        let failed = store.create_job(&dir, request(), &template).unwrap();
        store.start_job(&failed.id).unwrap();
        store.fail(&failed.id, "injected").unwrap();
        store
            .save_checkpoint(
                &failed.id,
                "refine:item:0:part:0",
                "refine",
                "text",
                "hash",
                r#"ok"#,
                "{}",
                4,
            )
            .unwrap();

        assert_eq!(store.clear_finished(&dir.to_string_lossy()).unwrap(), 1);
        assert!(store.get_job(&done.id).unwrap().is_none());
        assert!(store.get_job(&failed.id).unwrap().is_some());
        assert_eq!(store.list_checkpoints(&failed.id).unwrap().len(), 1);

        let queued = store.create_job(&dir, request(), &template).unwrap();
        let protected = store.protected_temp_jobs().unwrap();
        assert!(protected.contains(&failed.id));
        assert!(protected.contains(&queued.id));
        let ids = store
            .job_ids_with_status(&["error"], Some(&dir.to_string_lossy()))
            .unwrap();
        assert_eq!(ids, vec![failed.id.clone()]);
        assert_eq!(store.delete_jobs(&ids).unwrap(), 1);
        assert!(store.get_job(&failed.id).unwrap().is_none());
        assert!(store.list_checkpoints(&failed.id).unwrap().is_empty());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn keeps_manual_model_prices_and_overwrites_by_provider_and_model() {
        let (dir, store) = temp_db();
        assert!(store.list_model_prices(None).unwrap().is_empty());
        let first = store
            .set_model_price("custom", "my-model", 10.0, 30.0)
            .unwrap();
        assert_eq!(first.input_cny, 10.0);
        store
            .set_model_price("custom", "my-model", 12.5, 40.0)
            .unwrap();
        store
            .set_model_price("openai", "my-model", 1.0, 2.0)
            .unwrap();
        let custom = store.list_model_prices(Some("custom")).unwrap();
        assert_eq!(custom.len(), 1);
        assert_eq!(custom[0].input_cny, 12.5);
        assert_eq!(custom[0].output_cny, 40.0);
        assert_eq!(
            store
                .model_price("openai", "my-model")
                .unwrap()
                .unwrap()
                .input_cny,
            1.0
        );
        assert!(store.set_model_price("custom", "bad", -1.0, 2.0).is_err());
        assert!(store.set_model_price("", "bad", 1.0, 2.0).is_err());
        store.delete_model_price("custom", "my-model").unwrap();
        assert!(store.model_price("custom", "my-model").unwrap().is_none());
        assert_eq!(store.list_model_prices(None).unwrap().len(), 1);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn keeps_checkpoints_and_prepares_resume() {
        let (dir, store) = temp_db();
        let template = templates::template("text-note").unwrap();
        let job = store.create_job(&dir, request(), &template).unwrap();
        assert_eq!(job.vault_path, dir.to_string_lossy());
        assert!(store.job_config(&job.id).unwrap().is_some());
        store
            .save_checkpoint(
                &job.id,
                "refine:item:0:part:0",
                "refine",
                "text",
                "hash",
                r#"ok"#,
                "{}",
                4,
            )
            .unwrap();
        assert_eq!(store.list_checkpoints(&job.id).unwrap().len(), 1);
        store.start_job(&job.id).unwrap();
        store.fail(&job.id, "injected").unwrap();
        let resumed = store.prepare_resume(&job.id).unwrap();
        assert_eq!(resumed.status, "queued");
        assert_eq!(resumed.usage.prompt_tokens, 0);
        assert_eq!(store.list_checkpoints(&job.id).unwrap().len(), 1);
        assert!(resumed.steps.iter().all(|step| step.status == "pending"));
        store.clear_checkpoints(&job.id).unwrap();
        assert!(store.list_checkpoints(&job.id).unwrap().is_empty());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn reset_for_retry_accepts_success_and_keeps_note_binding() {
        let (dir, store) = temp_db();
        let template = templates::template("text-note").unwrap();
        let job = store.create_job(&dir, request(), &template).unwrap();
        let note_id = job.note_id.clone();
        store.start_job(&job.id).unwrap();
        store
            .finish(
                &job.id,
                &JobResult::default(),
                &Usage {
                    currency: "CNY".into(),
                    ..Usage::default()
                },
                "待整理/旧笔记.md",
            )
            .unwrap();
        let reset = store.reset_for_retry(&dir, &job.id).unwrap();
        assert_eq!(reset.status, "queued");
        assert_eq!(reset.note_id, note_id);
        assert_eq!(reset.note_rel_path, "待整理/旧笔记.md");
        assert!(reset.steps.iter().all(|step| step.status == "pending"));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn recovers_running_jobs_as_interrupted() {
        let (dir, store) = temp_db();
        let template = templates::template("text-note").unwrap();
        let job = store.create_job(&dir, request(), &template).unwrap();
        store.start_job(&job.id).unwrap();
        let reopened = ProductionStore::open(&dir.join("yebian.sqlite")).unwrap();
        let recovered = reopened.recover_interrupted().unwrap();
        assert_eq!(recovered.len(), 1);
        assert_eq!(recovered[0].status, "interrupted");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn operation_inserts_terms_after_transcribe_or_source() {
        let video = templates::template("video-note").unwrap();
        let mut options = JobOptions::default();
        options.note_mode = "operation".into();
        let video_source = SourceSpec {
            kind: "bili".into(),
            ..SourceSpec::default()
        };
        let keys: Vec<String> = steps_for(&video, &video_source, &options)
            .into_iter()
            .map(|step| step.key)
            .collect();
        assert_eq!(
            keys,
            [
                "source",
                "transcribe",
                "terms",
                "refine",
                "prompt",
                "publish"
            ]
        );

        let text = templates::template("text-note").unwrap();
        let text_source = SourceSpec {
            kind: "text".into(),
            ..SourceSpec::default()
        };
        let keys: Vec<String> = steps_for(&text, &text_source, &options)
            .into_iter()
            .map(|step| step.key)
            .collect();
        assert_eq!(keys, ["source", "terms", "refine", "prompt", "publish"]);

        options.note_mode = "analysis".into();
        let keys: Vec<String> = steps_for(&video, &video_source, &options)
            .into_iter()
            .map(|step| step.key)
            .collect();
        assert!(!keys.contains(&"terms".to_string()));
    }

    #[test]
    fn tech_note_steps_include_screen_and_terms() {
        let template = templates::template("tech-note").unwrap();
        let source = SourceSpec {
            kind: "bili".into(),
            ..SourceSpec::default()
        };
        let keys: Vec<String> = steps_for(&template, &source, &JobOptions::default())
            .into_iter()
            .map(|step| step.key)
            .collect();
        assert_eq!(
            keys,
            [
                "source",
                "transcribe",
                "screen",
                "terms",
                "agent_note",
                "visual",
                "publish"
            ]
        );
    }

    #[test]
    fn ai_note_steps_include_terms_before_the_agent() {
        let template = templates::template("ai-note").unwrap();
        let video = SourceSpec {
            kind: "bili".into(),
            ..SourceSpec::default()
        };
        let keys: Vec<String> = steps_for(&template, &video, &JobOptions::default())
            .into_iter()
            .map(|step| step.key)
            .collect();
        assert_eq!(
            keys,
            [
                "source",
                "transcribe",
                "terms",
                "agent_note",
                "visual",
                "publish",
                "cites"
            ]
        );

        let text = SourceSpec {
            kind: "text".into(),
            ..SourceSpec::default()
        };
        let keys: Vec<String> = steps_for(&template, &text, &JobOptions::default())
            .into_iter()
            .map(|step| step.key)
            .collect();
        assert_eq!(
            keys,
            [
                "source",
                "terms",
                "agent_note",
                "visual",
                "publish",
                "cites"
            ]
        );
    }

    #[test]
    fn ensure_steps_rebuilds_steps_missing_from_synced_job() {
        let (dir, store) = temp_db();
        let template = templates::template("text-note").unwrap();
        let job = store.create_job(&dir, request(), &template).unwrap();
        assert!(!job.steps.is_empty());
        {
            let conn = Connection::open(dir.join("yebian.sqlite")).unwrap();
            conn.execute(
                "DELETE FROM production_steps WHERE job_id = ?1",
                params![job.id],
            )
            .unwrap();
        }
        let rebuilt = store
            .ensure_steps(&job.id, &job.template_id, &job.source, &job.options)
            .unwrap();
        assert_eq!(
            rebuilt
                .iter()
                .map(|step| step.key.as_str())
                .collect::<Vec<_>>(),
            job.steps
                .iter()
                .map(|step| step.key.as_str())
                .collect::<Vec<_>>()
        );
        assert!(rebuilt.iter().all(|step| step.status == "pending"));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn retry_schedule_survives_reopen_and_respects_due_time() {
        let (dir, store) = temp_db();
        let vault = dir.to_string_lossy().to_string();
        let template = templates::template("text-note").unwrap();
        let mut auto_request = request();
        auto_request.options.auto = true;
        let job = store.create_job(&dir, auto_request, &template).unwrap();
        store.fail(&job.id, "B站空间请求失败：请求超时").unwrap();
        let due = now_ms() + 60_000;
        assert_eq!(store.schedule_retry(&job.id, "transient", due).unwrap(), 1);
        drop(store);

        // A restart must not lose the attempt counter or the next-attempt time.
        let reopened = ProductionStore::open(&dir.join("yebian.sqlite")).unwrap();
        let stored = reopened.get_job(&job.id).unwrap().unwrap();
        assert_eq!(stored.retry_count, 1);
        assert_eq!(stored.next_retry_at, due);
        assert_eq!(stored.last_error_kind, "transient");
        assert!(
            reopened
                .retry_candidates(&vault, due - 1, 10)
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            reopened.retry_candidates(&vault, due, 10).unwrap(),
            vec![job.id.clone()]
        );
        assert_eq!(reopened.min_auto_retry_at(&vault).unwrap(), due);
        let (done, failed, _last_success) = reopened.auto_stats(&vault, 0).unwrap();
        assert_eq!(done, 0);
        assert_eq!(failed, 1);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn seen_ledger_reconciles_failed_job_and_marks_success() {
        let (dir, store) = temp_db();
        let vault = dir.to_string_lossy().to_string();
        let input = SubscriptionInput {
            mid: 946974,
            name: "测试 UP".into(),
            template_id: "video-note".into(),
            prompt: "速览版".into(),
            enabled: true,
            ..SubscriptionInput::default()
        };
        let sub = store.save_subscription(&vault, &input).unwrap();
        let video = crate::production::BiliVideoRef {
            bvid: "BV1retry0001".into(),
            title: "超时视频".into(),
            author: "测试作者".into(),
            duration: 600,
            pubdate: 1_700_000_000,
            ..Default::default()
        };
        let mut auto_request = request();
        auto_request.options.auto = true;
        let job = store
            .create_job(
                &dir,
                auto_request,
                &templates::template("text-note").unwrap(),
            )
            .unwrap();
        assert!(
            store
                .insert_seen(&vault, sub.mid, &video, "queued", &job.id, &job.note_id)
                .unwrap()
        );
        store.fail(&job.id, "找不到可用的 ffmpeg").unwrap();
        assert!(store.reconcile_seen(&vault).unwrap() >= 1);

        // A failed job with a job row belongs to the retry worker, not the
        // pending-video drain. Draining it again would create a duplicate job.
        let pending = store.pending_videos(&vault, now_ms() + 1, 10).unwrap();
        assert!(pending.iter().all(|item| item.bvid != video.bvid));
        let candidates = store.retry_candidates(&vault, now_ms() + 1, 10).unwrap();
        assert!(candidates.contains(&job.id));
        let seen = store
            .recent_seen(&vault, sub.mid, 10)
            .unwrap()
            .into_iter()
            .find(|item| item.bvid == video.bvid)
            .expect("failed video must stay in the ledger");
        assert_eq!(seen.status, "failed");
        assert_eq!(seen.author, "测试作者");
        assert!(seen.last_error.contains("ffmpeg"));

        store
            .mark_seen_result(&job.id, "success", "", 0, true)
            .unwrap();
        let refreshed = store.recent_seen(&vault, sub.mid, 10).unwrap();
        let seen = refreshed
            .iter()
            .find(|item| item.bvid == video.bvid)
            .unwrap();
        assert_eq!(seen.status, "success");
        assert_eq!(seen.attempts, 1);
        assert!(seen.finished_at > 0);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn failed_video_waits_for_its_backoff_before_reappearing() {
        let (dir, store) = temp_db();
        let vault = dir.to_string_lossy().to_string();
        let video = crate::production::BiliVideoRef {
            bvid: "BV1backoff01".into(),
            title: "待重试".into(),
            duration: 60,
            ..Default::default()
        };
        assert!(
            store
                .insert_seen(&vault, 1, &video, "pending", "", "")
                .unwrap()
        );
        let due = now_ms() + 10 * 60_000;
        store
            .mark_seen_failure(
                &vault,
                1,
                &video.bvid,
                "blocked",
                "还没有配置 AI API Key",
                due,
            )
            .unwrap();
        // A dependency backoff has no job row; reconciliation must not reset it
        // to "pending now" on every maintenance tick.
        assert_eq!(store.reconcile_seen(&vault).unwrap(), 0);
        assert!(
            store
                .pending_videos(&vault, due - 1, 10)
                .unwrap()
                .is_empty()
        );
        let due_now = store.pending_videos(&vault, due + 1, 10).unwrap();
        assert_eq!(due_now.len(), 1);
        assert_eq!(due_now[0].status, "blocked");
        assert_eq!(due_now[0].attempts, 1);
        assert!(due_now[0].last_error.contains("API Key"));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn raises_legacy_daily_cap_once_then_respects_user_choice() {
        let dir =
            std::env::temp_dir().join(format!("yebian-cap-{}", uuid::Uuid::new_v4().simple()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("yebian.sqlite");
        {
            let conn = Connection::open(&path).unwrap();
            conn.execute_batch(
                "CREATE TABLE settings (key TEXT PRIMARY KEY, value TEXT NOT NULL);
                 INSERT INTO settings (key, value) VALUES ('production.auto.max_per_day', '10');",
            )
            .unwrap();
        }
        let store = ProductionStore::open(&path).unwrap();
        assert_eq!(
            store
                .get_setting("production.auto.max_per_day")
                .unwrap()
                .as_deref(),
            Some("50")
        );
        // If the user explicitly goes back to 10, the one-shot marker keeps it.
        store
            .set_setting("production.auto.max_per_day", "10")
            .unwrap();
        drop(store);
        let reopened = ProductionStore::open(&path).unwrap();
        assert_eq!(
            reopened
                .get_setting("production.auto.max_per_day")
                .unwrap()
                .as_deref(),
            Some("10")
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn subscription_chain_migrates_legacy_templates_once() {
        let (dir, store) = temp_db();
        let vault = dir.to_string_lossy().to_string();
        let sub = store
            .save_subscription(
                &vault,
                &SubscriptionInput {
                    mid: 946975,
                    name: "迁移测试".into(),
                    template_id: "video-note".into(),
                    prompt: "速览版".into(),
                    enabled: true,
                    ..SubscriptionInput::default()
                },
            )
            .unwrap();
        let conn = store.lock().unwrap();
        conn.execute(
            "DELETE FROM settings WHERE key = 'production.subscription_chain'",
            [],
        )
        .unwrap();
        conn.execute(
            "UPDATE production_subscriptions SET template_id = 'video-note'",
            [],
        )
        .unwrap();
        migrate_subscription_chain(&conn).unwrap();
        let template: String = conn
            .query_row(
                "SELECT template_id FROM production_subscriptions WHERE id = ?1",
                params![sub.id],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(template, "ai-note");
        let prompt: String = conn
            .query_row(
                "SELECT prompt FROM production_subscriptions WHERE id = ?1",
                params![sub.id],
                |row| row.get(0),
            )
            .unwrap();
        // Only the template is migrated; the chosen prompt must survive so the
        // subscription follows the production default instead of the old recipe.
        assert_eq!(prompt, "速览版");
        // The marker makes the migration one-shot; a later deliberate choice
        // of video-note must not be overwritten on the next startup.
        conn.execute(
            "UPDATE production_subscriptions SET template_id = 'video-note'",
            [],
        )
        .unwrap();
        migrate_subscription_chain(&conn).unwrap();
        let kept: String = conn
            .query_row(
                "SELECT template_id FROM production_subscriptions WHERE id = ?1",
                params![sub.id],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(kept, "video-note");
        drop(conn);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn default_template_migrates_legacy_factory_value_once() {
        let (dir, store) = temp_db();
        {
            let conn = store.lock().unwrap();
            conn.execute(
                "DELETE FROM settings WHERE key = 'production.default_template_v2'",
                [],
            )
            .unwrap();
            conn.execute(
                "INSERT INTO settings (key, value) VALUES ('production.default_template', 'video-note')
                 ON CONFLICT(key) DO UPDATE SET value = 'video-note'",
                [],
            )
            .unwrap();
            migrate_default_template(&conn).unwrap();
            let value: String = conn
                .query_row(
                    "SELECT value FROM settings WHERE key = 'production.default_template'",
                    [],
                    |row| row.get(0),
                )
                .unwrap();
            assert_eq!(value, "ai-note");

            // The marker makes this one-shot: a later deliberate choice of a
            // legacy pipeline must survive the next startup.
            conn.execute(
                "UPDATE settings SET value = 'video-note' WHERE key = 'production.default_template'",
                [],
            )
            .unwrap();
            migrate_default_template(&conn).unwrap();
            let kept: String = conn
                .query_row(
                    "SELECT value FROM settings WHERE key = 'production.default_template'",
                    [],
                    |row| row.get(0),
                )
                .unwrap();
            assert_eq!(kept, "video-note");
        }
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn visual_layout_migrates_old_factory_on_default_to_markdown_once() {
        let (dir, store) = temp_db();
        {
            let conn = store.lock().unwrap();
            conn.execute(
                "DELETE FROM settings WHERE key = 'production.visual.layout_default_v2'",
                [],
            )
            .unwrap();
            conn.execute(
                "INSERT INTO settings (key, value) VALUES ('production.visual.layout', '1')
                 ON CONFLICT(key) DO UPDATE SET value = '1'",
                [],
            )
            .unwrap();
            migrate_visual_layout_default(&conn).unwrap();
            let value: Option<String> = conn
                .query_row(
                    "SELECT value FROM settings WHERE key = 'production.visual.layout'",
                    [],
                    |row| row.get(0),
                )
                .optional()
                .unwrap();
            assert_eq!(value, None);

            // The marker makes this one-shot: a later explicit opt-in survives.
            conn.execute(
                "INSERT INTO settings (key, value) VALUES ('production.visual.layout', '1')
                 ON CONFLICT(key) DO UPDATE SET value = '1'",
                [],
            )
            .unwrap();
            migrate_visual_layout_default(&conn).unwrap();
            let kept: String = conn
                .query_row(
                    "SELECT value FROM settings WHERE key = 'production.visual.layout'",
                    [],
                    |row| row.get(0),
                )
                .unwrap();
            assert_eq!(kept, "1");
        }
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn subscriptions_keep_baseline_seen_dedupe_and_stats() {
        let (dir, store) = temp_db();
        let vault = dir.to_string_lossy().to_string();
        let input = SubscriptionInput {
            mid: 946974,
            name: "测试 UP".into(),
            avatar: "https://example.com/avatar.png".into(),
            template_id: "video-note".into(),
            prompt: "速览版".into(),
            enabled: true,
            filters: SubscriptionFilters {
                min_duration_sec: 60,
                max_duration_sec: 3600,
                include_keywords: "AI".into(),
                exclude_keywords: "直播".into(),
            },
            ..SubscriptionInput::default()
        };
        let sub = store.save_subscription(&vault, &input).unwrap();
        assert_eq!(sub.seen_count, 0);
        assert_eq!(store.list_subscriptions(&vault).unwrap().len(), 1);
        assert!(store.save_subscription(&vault, &input).is_err());

        let video = crate::production::BiliVideoRef {
            bvid: "BV1test00001".into(),
            title: "AI 新进展".into(),
            duration: 600,
            pubdate: 1_700_000_000,
            ..Default::default()
        };
        assert!(
            store
                .insert_seen(&vault, sub.mid, &video, "baseline", "", "")
                .unwrap()
        );
        assert!(
            !store
                .insert_seen(&vault, sub.mid, &video, "queued", "run-1", "note-1")
                .unwrap()
        );
        assert!(store.seen_exists(&vault, sub.mid, &video.bvid).unwrap());
        let queued = crate::production::BiliVideoRef {
            bvid: "BV1test00002".into(),
            title: "AI 第二条".into(),
            duration: 900,
            pubdate: 1_700_000_100,
            ..Default::default()
        };
        assert!(
            store
                .insert_seen(&vault, sub.mid, &queued, "queued", "run-2", "note-2")
                .unwrap()
        );
        let refreshed = store.get_subscription(&sub.id).unwrap().unwrap();
        assert_eq!(refreshed.seen_count, 2);
        assert_eq!(refreshed.queued_count, 1);
        assert_eq!(refreshed.latest_bvid, queued.bvid);
        assert_eq!(refreshed.filters.min_duration_sec, 60);
        // The daily quota counts real auto jobs created today, not every
        // historical "queued" ledger row.
        let mut auto_request = request();
        auto_request.options.auto = true;
        let auto_job = store
            .create_job(
                &dir,
                auto_request,
                &templates::template("text-note").unwrap(),
            )
            .unwrap();
        assert!(auto_job.auto);
        assert_eq!(store.queued_auto_today(&vault).unwrap(), 1);
        assert_eq!(
            store.due_subscriptions(&vault, now_ms() + 1).unwrap().len(),
            1
        );

        store
            .record_subscription_check(&sub.id, 123, 456, "错误", "没有新视频", 2)
            .unwrap();
        let checked = store.get_subscription(&sub.id).unwrap().unwrap();
        assert_eq!(checked.last_checked_at, 123);
        assert_eq!(checked.last_message, "没有新视频");
        assert_eq!(checked.consecutive_failures, 2);

        store.delete_subscription(&vault, &sub.id).unwrap();
        assert!(store.list_subscriptions(&vault).unwrap().is_empty());
        assert!(!store.seen_exists(&vault, sub.mid, &queued.bvid).unwrap());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn favorites_subscription_persists_media_id_and_auto_classify() {
        let (dir, store) = temp_db();
        let vault = dir.to_string_lossy().to_string();
        let input = SubscriptionInput {
            kind: "favorites".into(),
            media_id: 123456,
            mid: 0,
            name: "技术收藏".into(),
            template_id: "ai-note".into(),
            prompt: "速览版".into(),
            auto_classify: Some(true),
            target_folder: Some("生活/做菜".into()),
            enabled: true,
            ..SubscriptionInput::default()
        };
        let sub = store.save_subscription(&vault, &input).unwrap();
        assert_eq!(sub.kind, "favorites");
        assert_eq!(sub.media_id, 123456);
        assert_eq!(sub.mid, -123456);
        assert!(sub.auto_classify);
        assert_eq!(sub.target_folder, "生活/做菜");

        // A second subscription for the same folder must be rejected even
        // though it uses a different generated id.
        assert!(store.save_subscription(&vault, &input).is_err());

        // Editing by id without repeating kind/media_id must preserve both.
        let edited = store
            .save_subscription(
                &vault,
                &SubscriptionInput {
                    id: sub.id.clone(),
                    name: "技术收藏改名".into(),
                    template_id: "tech-note".into(),
                    prompt: "速览版".into(),
                    enabled: false,
                    ..SubscriptionInput::default()
                },
            )
            .unwrap();
        assert_eq!(edited.kind, "favorites");
        assert_eq!(edited.media_id, 123456);
        assert_eq!(edited.mid, -123456);
        assert!(edited.auto_classify);
        assert_eq!(edited.target_folder, "生活/做菜");
        assert_eq!(edited.template_id, "tech-note");

        let retargeted = store
            .save_subscription(
                &vault,
                &SubscriptionInput {
                    id: sub.id.clone(),
                    target_folder: Some("生活\\做菜\\减脂".into()),
                    ..SubscriptionInput::default()
                },
            )
            .unwrap();
        assert_eq!(retargeted.target_folder, "生活/做菜/减脂");

        let invalid = SubscriptionInput {
            id: sub.id.clone(),
            target_folder: Some("../逃出笔记库".into()),
            ..SubscriptionInput::default()
        };
        assert!(store.save_subscription(&vault, &invalid).is_err());
        let _ = std::fs::remove_dir_all(dir);
    }
}
