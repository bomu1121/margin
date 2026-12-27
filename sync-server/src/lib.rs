//! The relay half of Yebian sync.
//!
//! It never parses `payload`: an op is opaque bytes from the server's point of
//! view. That keeps the door open for end-to-end encryption later. The only
//! guarantees it adds are: a monotonic `seq` per store, op-id dedupe, token
//! auth and content-addressed blobs.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use axum::extract::{DefaultBodyLimit, Path as AxumPath, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::IntoResponse;
use axum::routing::{delete, get, post, put};
use axum::{Json, Router};
use rand::RngCore;
use rusqlite::{Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

pub mod groupferry_relay;

pub struct ServerStore {
    db: Mutex<Connection>,
    blobs: PathBuf,
    /// Serialises blob file replacement so two retries of the same upload
    /// cannot race on the temporary file or leave a half-written target.
    blob_writes: Mutex<()>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PushError {
    Invalid(String),
    Internal(String),
}

impl std::fmt::Display for PushError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PushError::Invalid(message) | PushError::Internal(message) => {
                formatter.write_str(message)
            }
        }
    }
}

impl std::error::Error for PushError {}

#[derive(Clone)]
pub struct AppState {
    pub store: std::sync::Arc<ServerStore>,
    pub admin_token: String,
    pub public_url: String,
    pub relay: std::sync::Arc<groupferry_relay::GroupFerryRelay>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CreatedPairing {
    pub code: String,
    pub expires_at: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PairedDevice {
    pub vault_id: String,
    pub device_id: String,
    pub device_name: String,
    pub device_token: String,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct DeviceInfo {
    pub id: String,
    pub name: String,
    pub created_at: i64,
    pub last_seen_at: i64,
}

const PAIRING_CODE_ALPHABET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
const PAIRING_CODE_LEN: usize = 12;
const DEFAULT_PAIRING_TTL_MS: i64 = 5 * 60 * 1000;

impl ServerStore {
    pub fn open(db: &Path, blobs: &Path) -> Result<Self, String> {
        if let Some(parent) = db.parent() {
            std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
        }
        std::fs::create_dir_all(blobs).map_err(|error| error.to_string())?;
        let conn = Connection::open(db).map_err(|error| error.to_string())?;
        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA synchronous = NORMAL;
             PRAGMA busy_timeout = 30000;
             CREATE TABLE IF NOT EXISTS vaults (
               id TEXT PRIMARY KEY,
               name TEXT NOT NULL DEFAULT '',
               token_hash TEXT NOT NULL UNIQUE,
               created_at INTEGER NOT NULL
             );
             CREATE TABLE IF NOT EXISTS ops (
               seq INTEGER PRIMARY KEY AUTOINCREMENT,
               vault_id TEXT NOT NULL,
               op_id TEXT NOT NULL,
               data TEXT NOT NULL,
               received_at INTEGER NOT NULL,
               UNIQUE(vault_id, op_id)
             );
             CREATE INDEX IF NOT EXISTS idx_ops_vault_seq ON ops(vault_id, seq);
             CREATE TABLE IF NOT EXISTS blobs (
               vault_id TEXT NOT NULL,
               hash TEXT NOT NULL,
               size INTEGER NOT NULL,
               PRIMARY KEY(vault_id, hash)
             );
             CREATE TABLE IF NOT EXISTS devices (
               id TEXT PRIMARY KEY,
               vault_id TEXT NOT NULL,
               name TEXT NOT NULL DEFAULT '',
               token_hash TEXT NOT NULL UNIQUE,
               created_at INTEGER NOT NULL,
               last_seen_at INTEGER NOT NULL DEFAULT 0,
               revoked_at INTEGER
             );
             CREATE INDEX IF NOT EXISTS idx_devices_vault
               ON devices(vault_id, revoked_at);
             CREATE TABLE IF NOT EXISTS pairing_codes (
               code_hash TEXT PRIMARY KEY,
               vault_id TEXT NOT NULL,
               created_at INTEGER NOT NULL,
               expires_at INTEGER NOT NULL,
               consumed_at INTEGER
             );
             CREATE INDEX IF NOT EXISTS idx_pairing_codes_vault
               ON pairing_codes(vault_id);
             ",
        )
        .map_err(|error| error.to_string())?;
        Ok(Self {
            db: Mutex::new(conn),
            blobs: blobs.to_path_buf(),
            blob_writes: Mutex::new(()),
        })
    }

    pub fn create_vault(&self, name: &str) -> Result<(String, String), String> {
        let id = uuid::Uuid::new_v4().to_string();
        let mut raw = [0u8; 32];
        rand::rngs::OsRng.fill_bytes(&mut raw);
        let token = hex::encode(raw);
        let hash = sha256_hex(token.as_bytes());
        let conn = self.db.lock().map_err(|error| error.to_string())?;
        conn.execute(
            "INSERT INTO vaults(id, name, token_hash, created_at) VALUES (?1, ?2, ?3, ?4)",
            rusqlite::params![id, name, hash, now_ms()],
        )
        .map_err(|error| error.to_string())?;
        Ok((id, token))
    }

    /// Authenticate either the original vault credential (desktop) or an
    /// active, non-revoked device credential (mobile).
    pub fn authenticate(&self, vault_id: &str, token: &str) -> Result<bool, String> {
        if !valid_vault_id(vault_id) || token.is_empty() {
            return Ok(false);
        }
        let conn = self.db.lock().map_err(|error| error.to_string())?;
        let token_hash = sha256_hex(token.as_bytes());
        let stored: Option<String> = conn
            .query_row(
                "SELECT token_hash FROM vaults WHERE id = ?1",
                [vault_id],
                |row| row.get(0),
            )
            .optional()
            .map_err(|error| error.to_string())?;
        if stored.as_deref() == Some(token_hash.as_str()) {
            return Ok(true);
        }
        let device: Option<(String, i64)> = conn
            .query_row(
                "SELECT id, last_seen_at FROM devices
                 WHERE vault_id = ?1 AND token_hash = ?2 AND revoked_at IS NULL",
                rusqlite::params![vault_id, token_hash],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()
            .map_err(|error| error.to_string())?;
        if let Some((device_id, last_seen_at)) = device {
            let now = now_ms();
            if now.saturating_sub(last_seen_at) >= 30_000 {
                conn.execute(
                    "UPDATE devices SET last_seen_at = ?1 WHERE id = ?2",
                    rusqlite::params![now, device_id],
                )
                .map_err(|error| error.to_string())?;
            }
            return Ok(true);
        }
        Ok(false)
    }

    /// Only the long-lived vault credential may create pairing codes or manage
    /// devices. A phone's device token cannot mint another device credential.
    pub fn authenticate_owner(&self, vault_id: &str, token: &str) -> Result<bool, String> {
        if !valid_vault_id(vault_id) || token.is_empty() {
            return Ok(false);
        }
        let conn = self.db.lock().map_err(|error| error.to_string())?;
        let stored: Option<String> = conn
            .query_row(
                "SELECT token_hash FROM vaults WHERE id = ?1",
                [vault_id],
                |row| row.get(0),
            )
            .optional()
            .map_err(|error| error.to_string())?;
        Ok(stored.as_deref() == Some(sha256_hex(token.as_bytes()).as_str()))
    }

    pub fn create_pairing_code(
        &self,
        vault_id: &str,
        ttl_ms: i64,
    ) -> Result<CreatedPairing, String> {
        let conn = self.db.lock().map_err(|error| error.to_string())?;
        let exists: Option<i64> = conn
            .query_row("SELECT 1 FROM vaults WHERE id = ?1", [vault_id], |row| {
                row.get(0)
            })
            .optional()
            .map_err(|error| error.to_string())?;
        if exists.is_none() {
            return Err("vault not found".to_string());
        }
        let now = now_ms();
        let ttl_ms = ttl_ms.clamp(1, 15 * 60 * 1000);
        let expires_at = now.saturating_add(ttl_ms);
        let code = generate_pairing_code();
        let normalized = normalize_pairing_code(&code)
            .ok_or_else(|| "failed to generate pairing code".to_string())?;
        let code_hash = sha256_hex(normalized.as_bytes());

        // Expired/unused codes have no ongoing value. Keep the table bounded
        // without touching a racing consumer transaction.
        conn.execute("DELETE FROM pairing_codes WHERE expires_at <= ?1", [now])
            .map_err(|error| error.to_string())?;
        conn.execute(
            "INSERT INTO pairing_codes(code_hash, vault_id, created_at, expires_at)
             VALUES (?1, ?2, ?3, ?4)",
            rusqlite::params![code_hash, vault_id, now, expires_at],
        )
        .map_err(|error| error.to_string())?;
        Ok(CreatedPairing { code, expires_at })
    }

    /// Atomically consume a one-time pairing code and mint an independent
    /// device token. The plaintext token is returned exactly once; the store
    /// persists only its SHA-256 hash.
    pub fn pair_device(&self, code: &str, device_name: &str) -> Result<PairedDevice, String> {
        let normalized = normalize_pairing_code(code)
            .ok_or_else(|| "pairing code is invalid or expired".to_string())?;
        let code_hash = sha256_hex(normalized.as_bytes());
        let mut conn = self.db.lock().map_err(|error| error.to_string())?;
        let transaction = conn.transaction().map_err(|error| error.to_string())?;
        let found: Option<(String, i64, Option<i64>)> = transaction
            .query_row(
                "SELECT vault_id, expires_at, consumed_at FROM pairing_codes WHERE code_hash = ?1",
                [&code_hash],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .optional()
            .map_err(|error| error.to_string())?;
        let now = now_ms();
        let vault_id = match found {
            Some((vault_id, expires_at, consumed_at))
                if expires_at > now && consumed_at.is_none() =>
            {
                vault_id
            }
            _ => return Err("pairing code is invalid or expired".to_string()),
        };
        let consumed = transaction
            .execute(
                "UPDATE pairing_codes SET consumed_at = ?1
                 WHERE code_hash = ?2 AND consumed_at IS NULL AND expires_at > ?1",
                rusqlite::params![now, code_hash],
            )
            .map_err(|error| error.to_string())?;
        if consumed != 1 {
            return Err("pairing code is invalid or expired".to_string());
        }

        let device_id = uuid::Uuid::new_v4().to_string();
        let mut raw = [0u8; 32];
        rand::rngs::OsRng.fill_bytes(&mut raw);
        let device_token = hex::encode(raw);
        let token_hash = sha256_hex(device_token.as_bytes());
        let clean_name = device_name.trim();
        let device_name = if clean_name.is_empty() {
            "手机".to_string()
        } else {
            clean_name.chars().take(64).collect::<String>()
        };
        transaction
            .execute(
                "INSERT INTO devices(id, vault_id, name, token_hash, created_at, last_seen_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?5)",
                rusqlite::params![device_id, vault_id, device_name, token_hash, now],
            )
            .map_err(|error| error.to_string())?;
        transaction.commit().map_err(|error| error.to_string())?;
        Ok(PairedDevice {
            vault_id,
            device_id,
            device_name,
            device_token,
        })
    }

    pub fn list_devices(&self, vault_id: &str) -> Result<Vec<DeviceInfo>, String> {
        let conn = self.db.lock().map_err(|error| error.to_string())?;
        let mut statement = conn
            .prepare(
                "SELECT id, name, created_at, last_seen_at FROM devices
                 WHERE vault_id = ?1 AND revoked_at IS NULL
                 ORDER BY created_at DESC",
            )
            .map_err(|error| error.to_string())?;
        let rows = statement
            .query_map([vault_id], |row| {
                Ok(DeviceInfo {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    created_at: row.get(2)?,
                    last_seen_at: row.get(3)?,
                })
            })
            .map_err(|error| error.to_string())?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|error| error.to_string())
    }

    pub fn revoke_device(&self, vault_id: &str, device_id: &str) -> Result<bool, String> {
        if device_id.is_empty() || device_id.len() > 64 {
            return Ok(false);
        }
        let conn = self.db.lock().map_err(|error| error.to_string())?;
        let changed = conn
            .execute(
                "UPDATE devices SET revoked_at = ?1
                 WHERE id = ?2 AND vault_id = ?3 AND revoked_at IS NULL",
                rusqlite::params![now_ms(), device_id, vault_id],
            )
            .map_err(|error| error.to_string())?;
        Ok(changed > 0)
    }

    /// Validate and store a whole batch of ops. Either every op in the batch
    /// is durable (fresh or an exact idempotent retry) or nothing is written.
    pub fn push(&self, vault_id: &str, ops: &[Value]) -> Result<Vec<String>, PushError> {
        let mut unique: Vec<(&str, &Value)> = Vec::new();
        let mut seen = std::collections::HashMap::<&str, &Value>::new();
        for (index, op) in ops.iter().enumerate() {
            validate_op(op, index)?;
            let op_id = op.get("op_id").and_then(Value::as_str).unwrap_or_default();
            match seen.get(op_id) {
                Some(previous) if *previous != op => {
                    return Err(PushError::Invalid(format!(
                        "op_id {op_id} appears twice in the batch with different content"
                    )));
                }
                Some(_) => {}
                None => {
                    seen.insert(op_id, op);
                    unique.push((op_id, op));
                }
            }
        }

        let conn = self
            .db
            .lock()
            .map_err(|error| PushError::Internal(error.to_string()))?;
        let mut to_insert: Vec<(&str, &Value)> = Vec::new();
        for (op_id, op) in unique.iter().copied() {
            let existing: Option<String> = conn
                .query_row(
                    "SELECT data FROM ops WHERE vault_id = ?1 AND op_id = ?2",
                    rusqlite::params![vault_id, op_id],
                    |row| row.get(0),
                )
                .optional()
                .map_err(|error| PushError::Internal(error.to_string()))?;
            match existing {
                Some(data) => {
                    let stored: Value = serde_json::from_str(&data)
                        .map_err(|error| PushError::Internal(error.to_string()))?;
                    if stored != *op {
                        return Err(PushError::Invalid(format!(
                            "op_id {op_id} already exists with different content"
                        )));
                    }
                }
                None => to_insert.push((op_id, op)),
            }
        }

        if !to_insert.is_empty() {
            let transaction = conn
                .unchecked_transaction()
                .map_err(|error| PushError::Internal(error.to_string()))?;
            let received_at = now_ms();
            for (op_id, op) in &to_insert {
                transaction
                    .execute(
                        "INSERT INTO ops(vault_id, op_id, data, received_at) VALUES (?1, ?2, ?3, ?4)",
                        rusqlite::params![vault_id, op_id, op.to_string(), received_at],
                    )
                    .map_err(|error| PushError::Internal(error.to_string()))?;
            }
            transaction
                .commit()
                .map_err(|error| PushError::Internal(error.to_string()))?;
        }
        Ok(unique
            .into_iter()
            .map(|(op_id, _)| op_id.to_string())
            .collect())
    }

    pub fn pull(
        &self,
        vault_id: &str,
        cursor: i64,
        limit: usize,
    ) -> Result<(Vec<Value>, i64, bool), String> {
        let limit = limit.clamp(1, 1000);
        let conn = self.db.lock().map_err(|error| error.to_string())?;
        let mut statement = conn
            .prepare(
                "SELECT seq, data FROM ops WHERE vault_id = ?1 AND seq > ?2 ORDER BY seq LIMIT ?3",
            )
            .map_err(|error| error.to_string())?;
        let rows = statement
            .query_map(
                rusqlite::params![vault_id, cursor, (limit + 1) as i64],
                |row| Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?)),
            )
            .map_err(|error| error.to_string())?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| error.to_string())?;
        let has_more = rows.len() > limit;
        let selected = &rows[..rows.len().min(limit)];
        let next = selected.last().map(|(seq, _)| *seq).unwrap_or(cursor);
        let mut out = Vec::with_capacity(selected.len());
        for (seq, data) in selected {
            let op: Value = serde_json::from_str(data).map_err(|error| error.to_string())?;
            out.push(json!({ "seq": seq, "op": op }));
        }
        Ok((out, next, has_more))
    }

    pub fn snapshot(
        &self,
        vault_id: &str,
    ) -> Result<(Vec<Value>, Vec<Value>, Vec<Value>, i64), String> {
        let conn = self.db.lock().map_err(|error| error.to_string())?;
        let mut statement = conn
            .prepare("SELECT seq, data FROM ops WHERE vault_id = ?1 ORDER BY seq")
            .map_err(|error| error.to_string())?;
        let rows = statement
            .query_map([vault_id], |row| {
                Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
            })
            .map_err(|error| error.to_string())?;
        let mut files = std::collections::HashMap::<String, Value>::new();
        let mut annotations = std::collections::HashMap::<String, Value>::new();
        let mut dirs = std::collections::HashMap::<String, Value>::new();
        let mut cursor = 0i64;
        for row in rows {
            let (seq, data) = row.map_err(|error| error.to_string())?;
            cursor = cursor.max(seq);
            let op: Value = serde_json::from_str(&data).map_err(|error| error.to_string())?;
            let entity = op.get("entity").and_then(Value::as_str).unwrap_or("");
            let pk = op.get("pk").and_then(Value::as_str).unwrap_or("");
            if pk.is_empty() {
                continue;
            }
            let target = if entity == "file" {
                &mut files
            } else if entity == "table:annotations" {
                &mut annotations
            } else if entity == "dir" {
                &mut dirs
            } else {
                continue;
            };
            let should_replace = target
                .get(pk)
                .and_then(|previous| previous.get("hlc").and_then(Value::as_str))
                .map(|previous| {
                    op.get("hlc")
                        .and_then(Value::as_str)
                        .map(|next| next >= previous)
                        .unwrap_or(false)
                })
                .unwrap_or(true);
            if should_replace {
                target.insert(pk.to_string(), op);
            }
        }
        Ok((
            files.into_values().collect(),
            annotations.into_values().collect(),
            dirs.into_values().collect(),
            cursor,
        ))
    }

    pub fn put_blob(&self, vault_id: &str, hash: &str, bytes: &[u8]) -> Result<(), String> {
        if !valid_hash(hash) {
            return Err("bad blob hash".to_string());
        }
        if sha256_hex(bytes) != hash {
            return Err("blob hash mismatch".to_string());
        }
        let _guard = self.blob_writes.lock().map_err(|error| error.to_string())?;
        let dir = self.blobs.join(vault_id);
        std::fs::create_dir_all(&dir).map_err(|error| error.to_string())?;
        let path = dir.join(hash);
        let already_valid = match std::fs::read(&path) {
            Ok(existing) => sha256_hex(&existing) == hash,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => false,
            Err(error) => return Err(error.to_string()),
        };
        if !already_valid {
            let temporary = dir.join(format!(".{hash}.{}.tmp", uuid::Uuid::new_v4()));
            let result = (|| -> Result<(), String> {
                let mut file =
                    std::fs::File::create(&temporary).map_err(|error| error.to_string())?;
                file.write_all(bytes).map_err(|error| error.to_string())?;
                file.sync_all().map_err(|error| error.to_string())?;
                drop(file);
                std::fs::rename(&temporary, &path).map_err(|error| error.to_string())?;
                Ok(())
            })();
            if result.is_err() {
                let _ = std::fs::remove_file(&temporary);
            }
            result?;
        }
        let conn = self.db.lock().map_err(|error| error.to_string())?;
        conn.execute(
            "INSERT INTO blobs(vault_id, hash, size) VALUES (?1, ?2, ?3)
             ON CONFLICT(vault_id, hash) DO UPDATE SET size = excluded.size",
            rusqlite::params![vault_id, hash, bytes.len() as i64],
        )
        .map_err(|error| error.to_string())?;
        Ok(())
    }

    pub fn get_blob(&self, vault_id: &str, hash: &str) -> Result<Option<Vec<u8>>, String> {
        if !valid_hash(hash) {
            return Ok(None);
        }
        let path = self.blobs.join(vault_id).join(hash);
        match std::fs::read(path) {
            Ok(bytes) => {
                if sha256_hex(&bytes) != hash {
                    return Err(format!("stored blob {hash} failed checksum"));
                }
                Ok(Some(bytes))
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error.to_string()),
        }
    }
}

fn validate_op(op: &Value, index: usize) -> Result<(), PushError> {
    let Some(object) = op.as_object() else {
        return Err(PushError::Invalid(format!("op #{index} is not an object")));
    };
    for field in ["op_id", "entity", "pk", "hlc"] {
        match object.get(field).and_then(Value::as_str) {
            Some(value) if !value.is_empty() => {}
            _ => {
                return Err(PushError::Invalid(format!(
                    "op #{index} is missing a non-empty {field}"
                )));
            }
        }
    }
    let kind = object.get("kind").and_then(Value::as_str).unwrap_or("");
    if kind != "upsert" && kind != "delete" {
        return Err(PushError::Invalid(format!(
            "op #{index} has unsupported kind {kind:?}"
        )));
    }
    if !object.contains_key("payload") {
        return Err(PushError::Invalid(format!(
            "op #{index} is missing payload"
        )));
    }
    for field in ["device_id", "codec"] {
        if let Some(value) = object.get(field) {
            if !value.is_string() {
                return Err(PushError::Invalid(format!(
                    "op #{index} field {field} must be a string"
                )));
            }
        }
    }
    Ok(())
}

fn valid_vault_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 64
        && value
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || character == '-')
}

fn generate_pairing_code() -> String {
    let mut random = [0u8; PAIRING_CODE_LEN];
    rand::rngs::OsRng.fill_bytes(&mut random);
    let compact = random
        .iter()
        .map(|byte| PAIRING_CODE_ALPHABET[(*byte & 31) as usize] as char)
        .collect::<String>();
    compact
        .as_bytes()
        .chunks(4)
        .map(|chunk| std::str::from_utf8(chunk).unwrap_or(""))
        .collect::<Vec<_>>()
        .join("-")
}

fn normalize_pairing_code(value: &str) -> Option<String> {
    let normalized = value
        .chars()
        .filter(|character| character.is_ascii_alphanumeric())
        .collect::<String>()
        .to_ascii_uppercase();
    if normalized.len() != PAIRING_CODE_LEN {
        return None;
    }
    if !normalized
        .bytes()
        .all(|byte| PAIRING_CODE_ALPHABET.contains(&byte))
    {
        return None;
    }
    Some(normalized)
}

fn valid_hash(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

fn sha256_hex(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_millis() as i64)
        .unwrap_or(0)
}

fn authorize(
    state: &AppState,
    headers: &HeaderMap,
    vault: &str,
) -> Result<(), (StatusCode, String)> {
    let token = bearer_token(headers);
    match state.store.authenticate(vault, token) {
        Ok(true) => Ok(()),
        Ok(false) => Err((
            StatusCode::UNAUTHORIZED,
            "invalid vault or device token".to_string(),
        )),
        Err(error) => Err((StatusCode::INTERNAL_SERVER_ERROR, error)),
    }
}

fn authorize_owner(
    state: &AppState,
    headers: &HeaderMap,
    vault: &str,
) -> Result<(), (StatusCode, String)> {
    let token = bearer_token(headers);
    match state.store.authenticate_owner(vault, token) {
        Ok(true) => Ok(()),
        Ok(false) => Err((StatusCode::UNAUTHORIZED, "invalid vault token".to_string())),
        Err(error) => Err((StatusCode::INTERNAL_SERVER_ERROR, error)),
    }
}

fn bearer_token(headers: &HeaderMap) -> &str {
    headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
        .unwrap_or("")
}

async fn health() -> impl IntoResponse {
    Json(json!({
        "ok": true,
        "features": { "groupferry_relay": 1, "device_pairing": 1 }
    }))
}

#[derive(Deserialize)]
struct CreatePairingBody {
    ttl_seconds: Option<i64>,
}

async fn create_pairing_code(
    State(state): State<AppState>,
    AxumPath(vault): AxumPath<String>,
    headers: HeaderMap,
    body: Option<Json<CreatePairingBody>>,
) -> Result<Json<Value>, (StatusCode, String)> {
    authorize_owner(&state, &headers, &vault)?;
    let ttl_ms = body
        .and_then(|Json(body)| body.ttl_seconds)
        .map(|seconds| seconds.clamp(60, 900) * 1000)
        .unwrap_or(DEFAULT_PAIRING_TTL_MS);
    let created = state
        .store
        .create_pairing_code(&vault, ttl_ms)
        .map_err(|error| {
            let status = if error.contains("not found") {
                StatusCode::NOT_FOUND
            } else {
                StatusCode::INTERNAL_SERVER_ERROR
            };
            (status, error)
        })?;
    let server_url = state.public_url.trim().trim_end_matches('/').to_string();
    let payload = json!({
        "v": 1,
        "type": "wensu-pair",
        "server": server_url,
        "code": created.code,
    })
    .to_string();
    Ok(Json(json!({
        "code": created.code,
        "expires_at": created.expires_at,
        "server_url": server_url,
        "payload": payload,
    })))
}

#[derive(Deserialize)]
struct PairBody {
    code: String,
    device_name: Option<String>,
}

async fn pair_device(
    State(state): State<AppState>,
    Json(body): Json<PairBody>,
) -> Result<Json<Value>, (StatusCode, String)> {
    let paired = state
        .store
        .pair_device(&body.code, body.device_name.as_deref().unwrap_or(""))
        .map_err(|error| {
            let status = if error.contains("invalid or expired") {
                StatusCode::BAD_REQUEST
            } else {
                StatusCode::INTERNAL_SERVER_ERROR
            };
            (status, error)
        })?;
    Ok(Json(json!({
        "vault_id": paired.vault_id,
        "device_id": paired.device_id,
        "device_name": paired.device_name,
        "device_token": paired.device_token,
    })))
}

async fn list_devices(
    State(state): State<AppState>,
    AxumPath(vault): AxumPath<String>,
    headers: HeaderMap,
) -> Result<Json<Value>, (StatusCode, String)> {
    authorize_owner(&state, &headers, &vault)?;
    let devices = state
        .store
        .list_devices(&vault)
        .map_err(|error| (StatusCode::INTERNAL_SERVER_ERROR, error))?;
    Ok(Json(json!({ "devices": devices })))
}

async fn revoke_device(
    State(state): State<AppState>,
    AxumPath((vault, device)): AxumPath<(String, String)>,
    headers: HeaderMap,
) -> Result<Json<Value>, (StatusCode, String)> {
    authorize_owner(&state, &headers, &vault)?;
    let revoked = state
        .store
        .revoke_device(&vault, &device)
        .map_err(|error| (StatusCode::INTERNAL_SERVER_ERROR, error))?;
    if !revoked {
        return Err((StatusCode::NOT_FOUND, "device not found".to_string()));
    }
    Ok(Json(json!({ "ok": true })))
}

async fn push_ops(
    State(state): State<AppState>,
    AxumPath(vault): AxumPath<String>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Result<Json<Value>, (StatusCode, String)> {
    authorize(&state, &headers, &vault)?;
    let ops = body.get("ops").and_then(Value::as_array).ok_or_else(|| {
        (
            StatusCode::BAD_REQUEST,
            "request body must contain an ops array".to_string(),
        )
    })?;
    let accepted = state.store.push(&vault, ops).map_err(|error| match error {
        PushError::Invalid(message) => (StatusCode::BAD_REQUEST, message),
        PushError::Internal(message) => (StatusCode::INTERNAL_SERVER_ERROR, message),
    })?;
    Ok(Json(json!({ "accepted": accepted })))
}

async fn pull_ops(
    State(state): State<AppState>,
    AxumPath(vault): AxumPath<String>,
    headers: HeaderMap,
    axum::extract::Query(query): axum::extract::Query<std::collections::HashMap<String, String>>,
) -> Result<Json<Value>, (StatusCode, String)> {
    authorize(&state, &headers, &vault)?;
    let cursor = query
        .get("cursor")
        .and_then(|value| value.parse::<i64>().ok())
        .unwrap_or(0);
    let limit = query
        .get("limit")
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(200);
    let (ops, next, has_more) = state
        .store
        .pull(&vault, cursor, limit)
        .map_err(|error| (StatusCode::INTERNAL_SERVER_ERROR, error))?;
    Ok(Json(
        json!({ "ops": ops, "cursor": next, "has_more": has_more }),
    ))
}

async fn snapshot(
    State(state): State<AppState>,
    AxumPath(vault): AxumPath<String>,
    headers: HeaderMap,
) -> Result<Json<Value>, (StatusCode, String)> {
    authorize(&state, &headers, &vault)?;
    let (files, annotations, dirs, cursor) = state
        .store
        .snapshot(&vault)
        .map_err(|error| (StatusCode::INTERNAL_SERVER_ERROR, error))?;
    Ok(Json(json!({
        "files": files,
        "annotations": annotations,
        "dirs": dirs,
        "cursor": cursor,
    })))
}

async fn put_blob(
    State(state): State<AppState>,
    AxumPath((vault, hash)): AxumPath<(String, String)>,
    headers: HeaderMap,
    body: axum::body::Bytes,
) -> Result<Json<Value>, (StatusCode, String)> {
    authorize(&state, &headers, &vault)?;
    if body.len() > 64 * 1024 * 1024 {
        return Err((StatusCode::PAYLOAD_TOO_LARGE, "blob too large".to_string()));
    }
    state
        .store
        .put_blob(&vault, &hash, &body)
        .map_err(|error| (StatusCode::BAD_REQUEST, error))?;
    Ok(Json(json!({ "ok": true })))
}

async fn get_blob(
    State(state): State<AppState>,
    AxumPath((vault, hash)): AxumPath<(String, String)>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, (StatusCode, String)> {
    authorize(&state, &headers, &vault)?;
    match state
        .store
        .get_blob(&vault, &hash)
        .map_err(|error| (StatusCode::INTERNAL_SERVER_ERROR, error))?
    {
        Some(bytes) => Ok((
            [(axum::http::header::CONTENT_TYPE, "application/octet-stream")],
            bytes,
        )),
        None => Err((StatusCode::NOT_FOUND, "blob not found".to_string())),
    }
}

#[derive(Deserialize)]
struct CreateVaultBody {
    name: Option<String>,
}

async fn admin_create_vault(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<CreateVaultBody>,
) -> Result<Json<Value>, (StatusCode, String)> {
    let token = headers
        .get("x-admin-token")
        .and_then(|value| value.to_str().ok())
        .unwrap_or("");
    if state.admin_token.is_empty() || token != state.admin_token {
        return Err((StatusCode::UNAUTHORIZED, "invalid admin token".to_string()));
    }
    let (vault_id, token) = state
        .store
        .create_vault(body.name.as_deref().unwrap_or(""))
        .map_err(|error| (StatusCode::INTERNAL_SERVER_ERROR, error))?;
    Ok(Json(json!({ "vault_id": vault_id, "token": token })))
}

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/v1/health", get(health))
        .route("/v1/vaults/{vault}/ops", post(push_ops).get(pull_ops))
        .route("/v1/vaults/{vault}/snapshot", get(snapshot))
        .route(
            "/v1/vaults/{vault}/blobs/{hash}",
            put(put_blob).get(get_blob),
        )
        .route(
            "/v1/vaults/{vault}/pairing-codes",
            post(create_pairing_code),
        )
        .route("/v1/vaults/{vault}/devices", get(list_devices))
        .route("/v1/vaults/{vault}/devices/{device}", delete(revoke_device))
        .route("/v1/pair", post(pair_device))
        .route("/v1/admin/vaults", post(admin_create_vault))
        .route("/v1/groupferry/rooms", post(groupferry_relay::create_room))
        .route(
            "/v1/groupferry/rooms/{room}/poll",
            post(groupferry_relay::host_poll),
        )
        .route(
            "/v1/groupferry/rooms/{room}/reply",
            post(groupferry_relay::host_reply),
        )
        .route(
            "/v1/groupferry/rooms/{room}/call",
            post(groupferry_relay::runner_call),
        )
        // Axum's default JSON limit is 2 MB. A device that has been offline for
        // a while pushes its whole pending set in one request; production job
        // results alone can exceed 2 MB once encoded. Blob uploads have their
        // own 64 MB check in `put_blob`.
        .layer(DefaultBodyLimit::max(64 * 1024 * 1024))
        .with_state(state)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn store(label: &str) -> ServerStore {
        let root = std::env::temp_dir().join(format!(
            "yebian-sync-server-{label}-{}",
            uuid::Uuid::new_v4()
        ));
        ServerStore::open(&root.join("server.sqlite"), &root.join("blobs")).unwrap()
    }

    #[test]
    fn vault_tokens_are_hashed_and_enforced() {
        let store = store("auth");
        let (vault, token) = store.create_vault("test").unwrap();
        assert!(store.authenticate(&vault, &token).unwrap());
        assert!(store.authenticate_owner(&vault, &token).unwrap());
        assert!(!store.authenticate(&vault, "wrong").unwrap());
        assert!(!store.authenticate("other", &token).unwrap());
    }

    #[test]
    fn pairing_codes_are_one_time_and_mint_independent_device_tokens() {
        let store = store("pairing");
        let (vault, owner_token) = store.create_vault("test").unwrap();
        let created = store.create_pairing_code(&vault, 60_000).unwrap();
        assert!(created.code.len() >= PAIRING_CODE_LEN);
        let paired = store.pair_device(&created.code, "Mate 60 Pro").unwrap();
        assert_eq!(paired.vault_id, vault);
        assert_eq!(paired.device_name, "Mate 60 Pro");
        assert_ne!(paired.device_token, owner_token);
        assert!(store.authenticate(&vault, &paired.device_token).unwrap());
        assert!(!store
            .authenticate_owner(&vault, &paired.device_token)
            .unwrap());
        assert!(store.pair_device(&created.code, "second").is_err());
    }

    #[test]
    fn expired_pairing_codes_are_rejected() {
        let store = store("pairing-expired");
        let (vault, _) = store.create_vault("test").unwrap();
        let created = store.create_pairing_code(&vault, 1).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(5));
        assert!(store.pair_device(&created.code, "phone").is_err());
    }

    #[test]
    fn pairing_code_accepts_display_formatting_variants() {
        let store = store("pairing-format");
        let (vault, _) = store.create_vault("test").unwrap();
        let created = store.create_pairing_code(&vault, 60_000).unwrap();
        let loose = created.code.replace('-', " ").to_ascii_lowercase();
        assert!(store.pair_device(&loose, "phone").is_ok());
    }

    #[test]
    fn devices_can_be_listed_and_revoked() {
        let store = store("device-revoke");
        let (vault, _) = store.create_vault("test").unwrap();
        let created = store.create_pairing_code(&vault, 60_000).unwrap();
        let paired = store.pair_device(&created.code, "Mate 60 Pro").unwrap();
        let devices = store.list_devices(&vault).unwrap();
        assert_eq!(devices.len(), 1);
        assert_eq!(devices[0].name, "Mate 60 Pro");
        assert!(store.revoke_device(&vault, &paired.device_id).unwrap());
        assert!(!store.authenticate(&vault, &paired.device_token).unwrap());
        assert!(store.list_devices(&vault).unwrap().is_empty());
        assert!(!store.revoke_device(&vault, &paired.device_id).unwrap());
    }

    #[test]
    fn push_dedupes_and_pull_uses_a_cursor() {
        let store = store("ops");
        let (vault, _) = store.create_vault("test").unwrap();
        let op = json!({ "op_id": "op-1", "entity": "table:annotations", "pk": "a", "kind": "upsert", "hlc": "1", "payload": {} });
        assert_eq!(
            store.push(&vault, &[op.clone()]).unwrap(),
            vec!["op-1".to_string()]
        );
        // A retry is idempotent: no second row is written, but the op is still
        // acknowledged so the sender can retire its local shadow.
        assert_eq!(store.push(&vault, &[op]).unwrap(), vec!["op-1".to_string()]);
        let (first, cursor, more) = store.pull(&vault, 0, 10).unwrap();
        assert_eq!(first.len(), 1);
        assert!(!more);
        assert!(store.pull(&vault, cursor, 10).unwrap().0.is_empty());
    }

    #[test]
    fn push_rejects_the_whole_batch_when_any_op_is_invalid() {
        let store = store("push-invalid");
        let (vault, _) = store.create_vault("test").unwrap();
        let good = json!({
            "op_id": "ok-1", "entity": "file", "pk": "a.md",
            "kind": "upsert", "hlc": "1", "payload": {}
        });
        let bad_kind = json!({
            "op_id": "bad-1", "entity": "file", "pk": "b.md",
            "kind": "replace", "hlc": "1", "payload": {}
        });
        let error = store.push(&vault, &[good.clone(), bad_kind]).unwrap_err();
        assert!(matches!(error, PushError::Invalid(_)), "{error:?}");
        assert!(store.pull(&vault, 0, 10).unwrap().0.is_empty());

        let missing_payload = json!({
            "op_id": "bad-2", "entity": "file", "pk": "c.md",
            "kind": "upsert", "hlc": "1"
        });
        let error = store
            .push(&vault, &[good.clone(), missing_payload])
            .unwrap_err();
        assert!(matches!(error, PushError::Invalid(_)), "{error:?}");
        assert!(store.pull(&vault, 0, 10).unwrap().0.is_empty());

        let empty_pk = json!({
            "op_id": "bad-3", "entity": "file", "pk": "",
            "kind": "upsert", "hlc": "1", "payload": {}
        });
        let error = store.push(&vault, &[empty_pk]).unwrap_err();
        assert!(matches!(error, PushError::Invalid(_)), "{error:?}");

        let non_string_device = json!({
            "op_id": "bad-4", "entity": "file", "pk": "d.md",
            "kind": "upsert", "hlc": "1", "device_id": 7, "payload": {}
        });
        let error = store.push(&vault, &[non_string_device]).unwrap_err();
        assert!(matches!(error, PushError::Invalid(_)), "{error:?}");
        assert!(store.pull(&vault, 0, 10).unwrap().0.is_empty());

        assert_eq!(
            store.push(&vault, &[good]).unwrap(),
            vec!["ok-1".to_string()]
        );
    }

    #[test]
    fn push_rejects_op_id_reuse_with_different_content() {
        let store = store("push-reuse");
        let (vault, _) = store.create_vault("test").unwrap();
        let first = json!({
            "op_id": "op-1", "entity": "file", "pk": "a.md",
            "kind": "upsert", "hlc": "1", "payload": { "v": 1 }
        });
        let changed = json!({
            "op_id": "op-1", "entity": "file", "pk": "a.md",
            "kind": "upsert", "hlc": "1", "payload": { "v": 2 }
        });
        assert_eq!(
            store.push(&vault, &[first.clone()]).unwrap(),
            vec!["op-1".to_string()]
        );
        let error = store.push(&vault, &[changed]).unwrap_err();
        assert!(matches!(error, PushError::Invalid(_)), "{error:?}");

        let batch_a = json!({
            "op_id": "dup", "entity": "file", "pk": "b.md",
            "kind": "upsert", "hlc": "2", "payload": { "v": 1 }
        });
        let batch_b = json!({
            "op_id": "dup", "entity": "file", "pk": "b.md",
            "kind": "upsert", "hlc": "2", "payload": { "v": 2 }
        });
        let error = store.push(&vault, &[batch_a, batch_b]).unwrap_err();
        assert!(matches!(error, PushError::Invalid(_)), "{error:?}");
        assert_eq!(store.pull(&vault, 0, 10).unwrap().0.len(), 1);

        // Identical retries (including duplicates inside one batch) are accepted
        // once and acknowledged in full.
        assert_eq!(
            store.push(&vault, &[first.clone(), first]).unwrap(),
            vec!["op-1".to_string()]
        );
        assert_eq!(store.pull(&vault, 0, 10).unwrap().0.len(), 1);
    }

    #[test]
    fn blobs_are_content_addressed() {
        let store = store("blobs");
        let (vault, _) = store.create_vault("test").unwrap();
        let bytes = b"# note\n";
        let hash = sha256_hex(bytes);
        store.put_blob(&vault, &hash, bytes).unwrap();
        assert_eq!(store.get_blob(&vault, &hash).unwrap().unwrap(), bytes);
        assert!(store.put_blob(&vault, &hash, b"tampered").is_err());
        assert!(store.get_blob(&vault, &"0".repeat(64)).unwrap().is_none());
    }

    #[test]
    fn blobs_are_repaired_after_corruption_and_hashes_are_lowercase() {
        let store = store("blob-repair");
        let (vault, _) = store.create_vault("test").unwrap();
        let bytes = b"# note\n";
        let hash = sha256_hex(bytes);
        store.put_blob(&vault, &hash, bytes).unwrap();
        // Idempotent retry does not rewrite or fail.
        store.put_blob(&vault, &hash, bytes).unwrap();
        assert_eq!(store.get_blob(&vault, &hash).unwrap().unwrap(), bytes);

        // Corrupt the file on disk: reads refuse it and a retry repairs it.
        let path = store.blobs.join(&vault).join(&hash);
        std::fs::write(&path, b"corrupt").unwrap();
        assert!(store.get_blob(&vault, &hash).is_err());
        store.put_blob(&vault, &hash, bytes).unwrap();
        assert_eq!(store.get_blob(&vault, &hash).unwrap().unwrap(), bytes);

        assert!(store
            .put_blob(&vault, &hash.to_ascii_uppercase(), bytes)
            .is_err());
    }

    #[test]
    fn snapshot_returns_only_the_latest_row_versions() {
        let store = store("snapshot");
        let (vault, _) = store.create_vault("test").unwrap();
        let file_v1 = json!({ "op_id": "f1", "entity": "file", "pk": "note.md", "kind": "upsert", "hlc": "1", "payload": { "hash": "a" } });
        let file_v2 = json!({ "op_id": "f2", "entity": "file", "pk": "note.md", "kind": "upsert", "hlc": "2", "payload": { "hash": "b" } });
        let annotation = json!({ "op_id": "a1", "entity": "table:annotations", "pk": "a", "kind": "upsert", "hlc": "2", "payload": {} });
        let dir = json!({ "op_id": "d1", "entity": "dir", "pk": "notes", "kind": "upsert", "hlc": "1", "payload": { "path": "notes" } });
        store
            .push(&vault, &[file_v1, file_v2, annotation, dir])
            .unwrap();
        let (files, annotations, dirs, cursor) = store.snapshot(&vault).unwrap();
        assert_eq!(files.len(), 1);
        assert_eq!(files[0]["payload"]["hash"], "b");
        assert_eq!(annotations.len(), 1);
        assert_eq!(dirs.len(), 1);
        assert_eq!(dirs[0]["pk"], "notes");
        assert_eq!(cursor, 4);
    }

    #[test]
    fn invalid_ids_and_hashes_are_rejected() {
        assert!(!valid_vault_id("../escape"));
        assert!(!valid_vault_id(""));
        assert!(valid_vault_id("vault-1"));
        assert!(!valid_hash("abc"));
        assert!(valid_hash(&"a".repeat(64)));
        assert!(!valid_hash(&"A".repeat(64)));
        assert!(!valid_hash(&format!("{}g", "a".repeat(63))));
    }
}
