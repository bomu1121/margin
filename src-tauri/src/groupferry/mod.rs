//! GroupFerry (群渡) host service.
//!
//! The plugin panel is a static site; this module owns the console's data and
//! queue. The real WeChat adapter stays a separate Python runner, reachable
//! over a token-protected loopback HTTP API. The panel never gets the token or
//! a filesystem path unless it asks the `groupferry.runner` capability.

mod data;
mod group_sync;
mod http;
mod login;
mod media;
mod relay;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU16, Ordering};
use std::sync::Arc;
use std::time::Duration;

use chrono::{DateTime, SecondsFormat, Utc};
use rusqlite::Connection;
use serde_json::{json, Map, Value};
use uuid::Uuid;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const MAX_UPLOAD_BYTES: usize = 30 * 1024 * 1024;
pub const MAX_CLIP_TEXT: usize = 30_000;
pub const MAX_TITLE: usize = 120;
pub const MAX_NOTE: usize = 2_000;
pub const AGENT_OFFLINE_SECONDS: i64 = 40;
const MAX_IMAGE_BATCH: usize = 24;

const SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS assets (
    id TEXT PRIMARY KEY,
    filename TEXT NOT NULL,
    original_name TEXT NOT NULL,
    mime TEXT NOT NULL,
    size INTEGER NOT NULL,
    width INTEGER,
    height INTEGER,
    sha256 TEXT NOT NULL,
    content_hash TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS clips (
    id TEXT PRIMARY KEY,
    kind TEXT NOT NULL CHECK (kind IN ('text', 'image')),
    asset_id TEXT REFERENCES assets(id) ON DELETE SET NULL,
    text TEXT,
    source TEXT NOT NULL DEFAULT 'manual',
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS drafts (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    note TEXT NOT NULL DEFAULT '',
    items_json TEXT NOT NULL,
    settings_json TEXT NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS target_groups (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL UNIQUE,
    note TEXT NOT NULL DEFAULT '',
    enabled INTEGER NOT NULL DEFAULT 1,
    source TEXT NOT NULL DEFAULT 'manual',
    wechat_username TEXT NOT NULL DEFAULT '',
    avatar_filename TEXT NOT NULL DEFAULT '',
    avatar_md5 TEXT NOT NULL DEFAULT '',
    avatar_updated_at TEXT,
    created_at TEXT NOT NULL,
    last_seen_at TEXT
);

CREATE TABLE IF NOT EXISTS agents (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    mode TEXT NOT NULL,
    version TEXT NOT NULL DEFAULT '',
    capabilities_json TEXT NOT NULL DEFAULT '{}',
    status TEXT NOT NULL DEFAULT 'online',
    last_seen_at TEXT NOT NULL,
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS batches (
    id TEXT PRIMARY KEY,
    draft_id TEXT NOT NULL REFERENCES drafts(id),
    title TEXT NOT NULL,
    group_ids_json TEXT NOT NULL,
    settings_json TEXT NOT NULL,
    execution_mode TEXT NOT NULL DEFAULT 'simulated',
    status TEXT NOT NULL,
    created_at TEXT NOT NULL,
    started_at TEXT,
    completed_at TEXT
);

CREATE TABLE IF NOT EXISTS jobs (
    id TEXT PRIMARY KEY,
    batch_id TEXT NOT NULL REFERENCES batches(id) ON DELETE CASCADE,
    draft_id TEXT NOT NULL,
    group_id TEXT NOT NULL,
    group_name TEXT NOT NULL,
    payload_json TEXT NOT NULL,
    status TEXT NOT NULL,
    position INTEGER NOT NULL DEFAULT 0,
    scheduled_at TEXT,
    started_at TEXT,
    finished_at TEXT,
    agent_id TEXT,
    attempts INTEGER NOT NULL DEFAULT 0,
    error TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS events (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    batch_id TEXT,
    job_id TEXT,
    level TEXT NOT NULL DEFAULT 'info',
    type TEXT NOT NULL,
    message TEXT NOT NULL,
    payload_json TEXT,
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS watch_groups (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL UNIQUE,
    enabled INTEGER NOT NULL DEFAULT 1,
    interval_minutes INTEGER NOT NULL DEFAULT 8,
    last_scan_at TEXT,
    scan_requested_at TEXT,
    last_result TEXT NOT NULL DEFAULT '',
    last_error TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS harvested_images (
    id TEXT PRIMARY KEY,
    asset_id TEXT NOT NULL REFERENCES assets(id) ON DELETE CASCADE,
    content_hash TEXT NOT NULL DEFAULT '',
    first_group TEXT NOT NULL,
    sender TEXT NOT NULL DEFAULT '',
    groups_json TEXT NOT NULL DEFAULT '[]',
    seen_count INTEGER NOT NULL DEFAULT 1,
    status TEXT NOT NULL DEFAULT 'new',
    captured_at TEXT NOT NULL,
    last_seen_at TEXT NOT NULL,
    forwarded_at TEXT
);

CREATE TABLE IF NOT EXISTS app_settings (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_jobs_batch ON jobs(batch_id, position);
CREATE INDEX IF NOT EXISTS idx_jobs_claim ON jobs(status, scheduled_at);
CREATE INDEX IF NOT EXISTS idx_events_created ON events(created_at DESC);
CREATE INDEX IF NOT EXISTS idx_clips_created ON clips(created_at DESC);
CREATE INDEX IF NOT EXISTS idx_harvest_captured ON harvested_images(captured_at DESC);
CREATE INDEX IF NOT EXISTS idx_harvest_hash ON harvested_images(content_hash);
"#;

pub struct Store {
    pub(crate) root: PathBuf,
    pub(crate) db_path: PathBuf,
    pub(crate) asset_dir: PathBuf,
    pub(crate) thumb_dir: PathBuf,
    pub(crate) avatar_dir: PathBuf,
}

pub struct GroupFerryService {
    pub(crate) store: Arc<Store>,
    http_port: AtomicU16,
    pub(crate) groups_sync: group_sync::GroupSync,
    pub(crate) login: login::LoginSession,
    pub(crate) relay_runtime: relay::RelayRuntime,
}

impl Store {
    pub fn open(root: PathBuf) -> Result<Self, String> {
        fs::create_dir_all(&root).map_err(|error| error.to_string())?;
        let asset_dir = root.join("assets");
        let thumb_dir = root.join("thumbs");
        let avatar_dir = root.join("avatars");
        fs::create_dir_all(&asset_dir).map_err(|error| error.to_string())?;
        fs::create_dir_all(&thumb_dir).map_err(|error| error.to_string())?;
        fs::create_dir_all(&avatar_dir).map_err(|error| error.to_string())?;
        let store = Self {
            db_path: root.join("groupferry.sqlite"),
            root,
            asset_dir,
            thumb_dir,
            avatar_dir,
        };
        store.init()?;
        Ok(store)
    }

    pub fn init(&self) -> Result<(), String> {
        let connection = self.conn()?;
        connection
            .execute_batch(SCHEMA)
            .map_err(|error| error.to_string())?;
        connection
            .pragma_update(None, "journal_mode", "WAL")
            .map_err(|error| error.to_string())?;
        if self.get_setting("runner.token")?.trim().is_empty() {
            self.set_setting("runner.token", &new_token())?;
        }
        if self.get_setting("harvest.enabled")?.trim().is_empty() {
            self.set_setting("harvest.enabled", "1")?;
        }
        self.retire_legacy_simulated_batches()?;
        self.recover_stale_jobs(20)?;
        Ok(())
    }

    pub(crate) fn conn(&self) -> Result<Connection, String> {
        let connection = Connection::open(&self.db_path).map_err(|error| error.to_string())?;
        connection
            .busy_timeout(Duration::from_secs(20))
            .map_err(|error| error.to_string())?;
        connection
            .pragma_update(None, "foreign_keys", "ON")
            .map_err(|error| error.to_string())?;
        Ok(connection)
    }

    pub fn get_setting(&self, key: &str) -> Result<String, String> {
        let connection = self.conn()?;
        let value = connection
            .query_row(
                "SELECT value FROM app_settings WHERE key = ?1",
                [key],
                |row| row.get::<_, String>(0),
            )
            .ok();
        Ok(value.unwrap_or_default())
    }

    pub fn set_setting(&self, key: &str, value: &str) -> Result<(), String> {
        let connection = self.conn()?;
        connection
            .execute(
                "INSERT INTO app_settings (key, value) VALUES (?1, ?2)
                 ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                [key, value],
            )
            .map_err(|error| error.to_string())?;
        Ok(())
    }

    pub fn allow_live(&self) -> bool {
        self.get_setting("allow_live_send")
            .map(|value| value == "1" || value.eq_ignore_ascii_case("true"))
            .unwrap_or(false)
    }

    pub fn agent_token(&self) -> String {
        self.get_setting("runner.token").unwrap_or_default()
    }

    pub fn data_dir(&self) -> String {
        self.root.to_string_lossy().to_string()
    }
}

impl GroupFerryService {
    pub fn open(root: PathBuf) -> Result<Self, String> {
        Ok(Self {
            store: Arc::new(Store::open(root)?),
            http_port: AtomicU16::new(0),
            groups_sync: group_sync::GroupSync::default(),
            login: login::LoginSession::default(),
            relay_runtime: relay::RelayRuntime::default(),
        })
    }

    pub fn rpc(&self, method: &str, params: &Value) -> Result<Value, String> {
        match method {
            "health" => Ok(json!({
                "ok": true,
                "name": "群渡 GroupFerry",
                "version": VERSION,
                "allow_live_send": self.store.allow_live(),
            })),
            "systemStatus" => {
                let mut status = self
                    .store
                    .system_status(&self.runner_url(), self.http_port())?;
                if let Some(object) = status.as_object_mut() {
                    object.insert("wechat_local".into(), self.groups_sync.status());
                }
                Ok(status)
            }
            "runnerInfo" => {
                let mut info = self
                    .store
                    .runner_info(&self.runner_url(), self.http_port())?;
                if let Some(object) = info.as_object_mut() {
                    object.insert("relay".into(), self.relay_info());
                    object.insert("wechat_local".into(), self.groups_sync.status());
                }
                Ok(info)
            }
            "loginStatus" => Ok(self.login.status()),
            "loginStart" => Ok(self.login.start()),
            "loginCancel" => Ok(self.login.cancel()),
            "syncGroups" => Ok(self.groups_sync.request()),
            "wechatLocal" => Ok(self.groups_sync.status()),
            "relayInfo" => Ok(self.relay_info()),
            "configureRelay" => self.configure_relay(
                &p_str(params, "url"),
                p_bool(params, "enabled").unwrap_or(true),
            ),
            "createPairing" => self.create_pairing(&p_str(params, "name")),
            _ => self.store.rpc(method, params),
        }
    }

    pub fn start_http(self: &Arc<Self>) {
        http::start(self.clone());
    }

    pub fn http_port(&self) -> u16 {
        self.http_port.load(Ordering::SeqCst)
    }

    pub fn set_http_port(&self, port: u16) {
        self.http_port.store(port, Ordering::SeqCst);
    }

    pub fn runner_url(&self) -> String {
        let port = self.http_port();
        if port == 0 {
            "http://127.0.0.1:8788".into()
        } else {
            format!("http://127.0.0.1:{port}")
        }
    }

    pub fn pause_all(&self) -> Result<usize, String> {
        self.store.pause_all()
    }
}

pub fn now_iso() -> String {
    Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true)
}

pub fn to_iso(value: DateTime<Utc>) -> String {
    value.to_rfc3339_opts(SecondsFormat::Secs, true)
}

pub fn parse_iso(value: &str) -> Option<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(value)
        .ok()
        .map(|parsed| parsed.with_timezone(&Utc))
}

pub fn new_id(prefix: &str) -> String {
    format!("{prefix}_{}", &Uuid::new_v4().simple().to_string()[..16])
}

fn new_token() -> String {
    format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple())
}

pub fn json_dump(value: &Value) -> String {
    serde_json::to_string(value).unwrap_or_else(|_| "null".into())
}

pub fn json_load(value: Option<&str>, default: Value) -> Value {
    value
        .and_then(|text| serde_json::from_str::<Value>(text).ok())
        .unwrap_or(default)
}

pub fn text_excerpt(text: &str, length: usize) -> String {
    let clean = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if clean.chars().count() <= length {
        return clean;
    }
    let mut clipped: String = clean.chars().take(length).collect();
    clipped.push('…');
    clipped
}

pub fn clamp_pair(value: Option<&Value>, default: [i64; 2], low: i64, high: i64) -> Value {
    let parsed = value.and_then(|item| item.as_array()).and_then(|items| {
        if items.len() != 2 {
            return None;
        }
        let first = items[0].as_i64()?;
        let second = items[1].as_i64()?;
        Some([first.clamp(low, high), second.clamp(low, high)])
    });
    let pair = parsed.unwrap_or(default);
    json!([pair[0].min(pair[1]), pair[0].max(pair[1])])
}

pub fn rand_between(min: i64, max: i64) -> i64 {
    let top = min.max(max);
    let bottom = min.min(max);
    if top == bottom {
        return top;
    }
    let span = (top - bottom + 1) as u64;
    let seed = Uuid::new_v4().as_u128() as u64;
    bottom + (seed % span) as i64
}

pub fn p_object(params: &Value) -> Map<String, Value> {
    params.as_object().cloned().unwrap_or_default()
}

pub fn p_str(params: &Value, key: &str) -> String {
    params
        .get(key)
        .and_then(|value| value.as_str())
        .unwrap_or_default()
        .to_string()
}

pub fn p_opt_str(params: &Value, key: &str) -> Option<String> {
    params
        .get(key)
        .and_then(|value| value.as_str())
        .map(|value| value.to_string())
}

pub fn p_bool(params: &Value, key: &str) -> Option<bool> {
    params.get(key).and_then(|value| value.as_bool())
}

pub fn p_i64(params: &Value, key: &str, default: i64) -> i64 {
    params
        .get(key)
        .and_then(|value| value.as_i64().or_else(|| value.as_str()?.parse().ok()))
        .unwrap_or(default)
}

pub fn p_array(params: &Value, key: &str) -> Vec<Value> {
    params
        .get(key)
        .and_then(|value| value.as_array())
        .cloned()
        .unwrap_or_default()
}

pub fn p_strings(params: &Value, key: &str) -> Vec<String> {
    p_array(params, key)
        .into_iter()
        .filter_map(|value| value.as_str().map(|text| text.to_string()))
        .collect()
}

pub fn clean_name(value: &str, limit: usize) -> String {
    value.trim().chars().take(limit).collect()
}

pub fn file_exists(path: &Path) -> bool {
    path.is_file()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn excerpt_collapses_whitespace_and_clips() {
        assert_eq!(text_excerpt("a  b\n c", 10), "a b c");
        assert_eq!(text_excerpt("一二三四五", 3), "一二三…");
    }

    #[test]
    fn clamp_pair_orders_and_bounds() {
        assert_eq!(clamp_pair(Some(&json!([9, 2])), [1, 2], 1, 5), json!([2, 5]));
        assert_eq!(clamp_pair(Some(&json!(["x", 2])), [1, 2], 1, 5), json!([1, 2]));
    }

    #[test]
    fn ids_and_tokens_are_nonempty() {
        assert!(new_id("clip").starts_with("clip_"));
        assert!(new_token().len() >= 32);
    }
}
