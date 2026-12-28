use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Instant;

use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::vault::{self, ParsedNote};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NoteMeta {
    pub id: String,
    pub path: String,
    pub rel_path: String,
    pub title: String,
    pub up: String,
    pub date: String,
    pub published: String,
    pub domain: String,
    pub tags: Vec<String>,
    pub people: Vec<String>,
    pub events: Vec<String>,
    pub periods: Vec<String>,
    pub run_id: String,
    pub mtime: i64,
    pub chars: usize,
    pub annotation_count: i64,
    pub is_new: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NoteDetail {
    pub meta: NoteMeta,
    pub body: String,
    /// Filled by the command layer from the local artifact sidecar/frontmatter.
    pub artifact: Option<crate::artifact::StudioArtifact>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AnnotationSegment {
    pub block_id: String,
    /// UTF-16 offsets, matching JavaScript string indices.
    pub start: usize,
    pub end: usize,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Annotation {
    pub id: String,
    pub note_id: String,
    pub block_id: String,
    pub segments: Vec<AnnotationSegment>,
    pub quote: String,
    pub body: String,
    pub kind: String,
    pub color: String,
    pub style: String,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CommonPage {
    pub id: String,
    pub url: String,
    pub title: String,
    pub group_name: String,
    pub sort_order: i64,
    pub created_at: i64,
    pub updated_at: i64,
    pub last_opened_at: i64,
    pub favicon: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CommonPageInput {
    pub id: Option<String>,
    pub url: String,
    pub title: String,
    pub group_name: String,
    pub sort_order: Option<i64>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IndexStats {
    pub notes: usize,
    pub added: usize,
    pub updated: usize,
    pub removed: usize,
    pub skipped: usize,
    pub unchanged: usize,
    pub elapsed_ms: u128,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnnotationRelocation {
    pub id: String,
    pub block_id: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppStats {
    pub notes: usize,
    pub annotations: usize,
    pub vault: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginMetricInput {
    pub plugin_id: String,
    pub command_id: String,
    #[serde(default)]
    pub note_id: String,
    pub started_at: i64,
    pub ok: bool,
    #[serde(default)]
    pub wall_ms: u64,
    #[serde(default)]
    pub source_ms: u64,
    #[serde(default)]
    pub worker_boot_ms: u64,
    #[serde(default)]
    pub run_ms: u64,
    #[serde(default)]
    pub host_ms: u64,
    #[serde(default)]
    pub cpu_ms: u64,
    #[serde(default)]
    pub renderer_cpu_ms: u64,
    #[serde(default)]
    pub read_bytes: u64,
    #[serde(default)]
    pub write_bytes: u64,
    #[serde(default)]
    pub memory_delta_bytes: i64,
    #[serde(default)]
    pub renderer_memory_delta_bytes: i64,
    #[serde(default)]
    pub worker_heap_bytes: Option<u64>,
    #[serde(default)]
    pub result_bytes: u64,
    #[serde(default)]
    pub error: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginMetricRecord {
    pub id: i64,
    pub plugin_id: String,
    pub command_id: String,
    pub note_id: String,
    pub started_at: i64,
    pub ok: bool,
    pub wall_ms: u64,
    pub source_ms: u64,
    pub worker_boot_ms: u64,
    pub run_ms: u64,
    pub host_ms: u64,
    pub cpu_ms: u64,
    pub renderer_cpu_ms: u64,
    pub read_bytes: u64,
    pub write_bytes: u64,
    pub memory_delta_bytes: i64,
    pub renderer_memory_delta_bytes: i64,
    pub worker_heap_bytes: Option<u64>,
    pub result_bytes: u64,
    pub error: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginMetricSummary {
    pub plugin_id: String,
    pub runs: usize,
    pub ok_runs: usize,
    pub failed_runs: usize,
    pub last_started_at: i64,
    pub last_error: String,
    pub wall_p50_ms: u64,
    pub wall_p95_ms: u64,
    pub wall_max_ms: u64,
    pub boot_p50_ms: u64,
    pub run_p50_ms: u64,
    pub run_p95_ms: u64,
    pub cpu_p50_ms: u64,
    pub cpu_p95_ms: u64,
    pub renderer_cpu_p50_ms: u64,
    pub renderer_cpu_p95_ms: u64,
    pub memory_delta_p50_bytes: i64,
    pub renderer_memory_delta_p50_bytes: i64,
    pub result_p50_bytes: u64,
    pub total_cpu_ms: u64,
    pub total_read_bytes: u64,
    pub total_write_bytes: u64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginPanelMetricInput {
    pub plugin_id: String,
    pub panel_id: String,
    #[serde(default)]
    pub note_id: String,
    pub opened_at: i64,
    #[serde(default)]
    pub duration_ms: u64,
    #[serde(default)]
    pub load_ms: u64,
    #[serde(default)]
    pub cpu_ms: u64,
    #[serde(default)]
    pub renderer_cpu_ms: u64,
    #[serde(default)]
    pub read_bytes: u64,
    #[serde(default)]
    pub write_bytes: u64,
    #[serde(default)]
    pub memory_delta_bytes: i64,
    #[serde(default)]
    pub renderer_memory_delta_bytes: i64,
    #[serde(default)]
    pub error: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginPanelMetricRecord {
    pub id: i64,
    pub plugin_id: String,
    pub panel_id: String,
    pub note_id: String,
    pub opened_at: i64,
    pub duration_ms: u64,
    pub load_ms: u64,
    pub cpu_ms: u64,
    pub renderer_cpu_ms: u64,
    pub read_bytes: u64,
    pub write_bytes: u64,
    pub memory_delta_bytes: i64,
    pub renderer_memory_delta_bytes: i64,
    pub error: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginPanelMetricSummary {
    pub plugin_id: String,
    pub panel_id: String,
    pub sessions: usize,
    pub rated_sessions: usize,
    pub total_open_ms: u64,
    pub total_cpu_ms: u64,
    pub total_renderer_cpu_ms: u64,
    pub cpu_per_min_ms: u64,
    pub renderer_cpu_per_min_ms: u64,
    pub load_p50_ms: u64,
    pub duration_p50_ms: u64,
    pub memory_delta_p50_bytes: i64,
    pub renderer_memory_delta_p50_bytes: i64,
    pub last_opened_at: i64,
    pub last_error: String,
}

pub struct Store {
    conn: Mutex<Option<Connection>>,
    user_path: PathBuf,
    index_path: PathBuf,
}

/// Bump when the FTS layout or note columns change. Existing index files are
/// rebuilt from the vault on startup instead of being patched in place; adding
/// a column with `ensure_column` alone leaves old rows empty (e.g. `published`
/// before v2).
pub(crate) const FTS_SCHEMA: &str = "contentless-detail-none-v2-published";

const NOTE_SELECT: &str = "
  SELECT n.id, n.path, n.rel_path, n.title, n.up, n.date, n.published, n.domain,
         n.tags, n.people, n.events, n.periods, n.run_id, n.mtime, n.chars,
         (SELECT COUNT(*) FROM user.annotations a WHERE a.note_id = n.id) AS annotation_count,
         EXISTS(SELECT 1 FROM user.note_new new WHERE new.note_id = n.id) AS is_new
  FROM notes n
";

fn ensure_column(
    conn: &Connection,
    table: &str,
    column: &str,
    definition: &str,
) -> Result<(), String> {
    let exists: bool = conn
        .prepare(&format!("PRAGMA table_info({table})"))
        .map_err(err)?
        .query_map([], |row| row.get::<_, String>(1))
        .map_err(err)?
        .filter_map(Result::ok)
        .any(|name| name == column);
    if exists {
        return Ok(());
    }
    conn.execute_batch(&format!(
        "ALTER TABLE {table} ADD COLUMN {column} {definition}"
    ))
    .map_err(err)
}

pub(crate) fn normalize_annotation_color(value: &str) -> String {
    match value.trim() {
        "gold" | "blue" | "rose" | "green" | "violet" | "teal" => value.trim().to_string(),
        _ => "gold".into(),
    }
}

pub(crate) fn normalize_annotation_style(value: &str) -> String {
    match value.trim() {
        "highlighter" => "highlighter".into(),
        _ => "underline".into(),
    }
}

impl Store {
    pub fn open(path: &Path) -> Result<Self, String> {
        let user_path = path.to_path_buf();
        let index_path = path.with_file_name("yebian-index.sqlite");
        let backup_path = index_path.with_file_name("yebian-index.old");

        // The user database owns annotations/settings. Older versions also
        // carried notes/FTS here; those tables are left untouched but ignored.
        let user = Connection::open(&user_path).map_err(err)?;
        user.execute_batch(
            "
            PRAGMA journal_mode = WAL;
            PRAGMA synchronous = NORMAL;
            PRAGMA busy_timeout = 30000;
            PRAGMA temp_store = MEMORY;

            CREATE TABLE IF NOT EXISTS settings (
              key TEXT PRIMARY KEY,
              value TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS annotations (
              id TEXT PRIMARY KEY,
              note_id TEXT NOT NULL,
              block_id TEXT NOT NULL,
              quote TEXT NOT NULL,
              body TEXT NOT NULL DEFAULT '',
              kind TEXT NOT NULL DEFAULT '标记',
              color TEXT NOT NULL DEFAULT 'gold',
              style TEXT NOT NULL DEFAULT 'underline',
              segments_json TEXT NOT NULL DEFAULT '[]',
              created_at INTEGER NOT NULL
            );

            CREATE INDEX IF NOT EXISTS idx_annotations_note ON annotations(note_id);

            -- Generated notes that have not been opened yet. Synced so the
            -- marker clears on every device once one of them opens the note.
            CREATE TABLE IF NOT EXISTS note_new (
              note_id TEXT PRIMARY KEY,
              created_at INTEGER NOT NULL
            );

            -- User-owned shortcuts. These are deliberately separate from the
            -- note index: saving a page never fetches its HTML or favicon.
            CREATE TABLE IF NOT EXISTS common_pages (
              id TEXT PRIMARY KEY,
              url TEXT NOT NULL,
              title TEXT NOT NULL,
              group_name TEXT NOT NULL DEFAULT '默认',
              sort_order INTEGER NOT NULL DEFAULT 0,
              created_at INTEGER NOT NULL,
              updated_at INTEGER NOT NULL,
              last_opened_at INTEGER NOT NULL DEFAULT 0,
              favicon TEXT NOT NULL DEFAULT ''
            );

            CREATE INDEX IF NOT EXISTS idx_common_pages_order
              ON common_pages(group_name, sort_order, updated_at DESC);
            CREATE INDEX IF NOT EXISTS idx_common_pages_last_opened
              ON common_pages(last_opened_at DESC);

            -- Per-device plugin impact samples. This is deliberately in the
            -- user database: it is diagnostics, not synced content.
            CREATE TABLE IF NOT EXISTS plugin_metrics (
              id INTEGER PRIMARY KEY AUTOINCREMENT,
              plugin_id TEXT NOT NULL,
              command_id TEXT NOT NULL,
              note_id TEXT NOT NULL DEFAULT '',
              started_at INTEGER NOT NULL,
              ok INTEGER NOT NULL,
              wall_ms INTEGER NOT NULL DEFAULT 0,
              source_ms INTEGER NOT NULL DEFAULT 0,
              worker_boot_ms INTEGER NOT NULL DEFAULT 0,
              run_ms INTEGER NOT NULL DEFAULT 0,
              host_ms INTEGER NOT NULL DEFAULT 0,
              cpu_ms INTEGER NOT NULL DEFAULT 0,
              renderer_cpu_ms INTEGER NOT NULL DEFAULT 0,
              read_bytes INTEGER NOT NULL DEFAULT 0,
              write_bytes INTEGER NOT NULL DEFAULT 0,
              memory_delta_bytes INTEGER NOT NULL DEFAULT 0,
              renderer_memory_delta_bytes INTEGER NOT NULL DEFAULT 0,
              worker_heap_bytes INTEGER,
              result_bytes INTEGER NOT NULL DEFAULT 0,
              error TEXT NOT NULL DEFAULT ''
            );

            CREATE INDEX IF NOT EXISTS idx_plugin_metrics_started
              ON plugin_metrics(started_at DESC);
            CREATE INDEX IF NOT EXISTS idx_plugin_metrics_plugin
              ON plugin_metrics(plugin_id, started_at DESC);

            -- Visible plugin-panel sessions (iframe / workbench). Duration is
            -- wall time the panel was open; CPU is a shared process-tree delta.
            CREATE TABLE IF NOT EXISTS plugin_panel_metrics (
              id INTEGER PRIMARY KEY AUTOINCREMENT,
              plugin_id TEXT NOT NULL,
              panel_id TEXT NOT NULL,
              note_id TEXT NOT NULL DEFAULT '',
              opened_at INTEGER NOT NULL,
              duration_ms INTEGER NOT NULL DEFAULT 0,
              load_ms INTEGER NOT NULL DEFAULT 0,
              cpu_ms INTEGER NOT NULL DEFAULT 0,
              renderer_cpu_ms INTEGER NOT NULL DEFAULT 0,
              read_bytes INTEGER NOT NULL DEFAULT 0,
              write_bytes INTEGER NOT NULL DEFAULT 0,
              memory_delta_bytes INTEGER NOT NULL DEFAULT 0,
              renderer_memory_delta_bytes INTEGER NOT NULL DEFAULT 0,
              error TEXT NOT NULL DEFAULT ''
            );

            CREATE INDEX IF NOT EXISTS idx_plugin_panel_metrics_opened
              ON plugin_panel_metrics(opened_at DESC);
            ",
        )
        .map_err(err)?;
        ensure_column(
            &user,
            "annotations",
            "color",
            "TEXT NOT NULL DEFAULT 'gold'",
        )?;
        ensure_column(
            &user,
            "annotations",
            "segments_json",
            "TEXT NOT NULL DEFAULT '[]'",
        )?;
        ensure_column(
            &user,
            "annotations",
            "style",
            "TEXT NOT NULL DEFAULT 'underline'",
        )?;
        ensure_column(
            &user,
            "plugin_metrics",
            "renderer_cpu_ms",
            "INTEGER NOT NULL DEFAULT 0",
        )?;
        ensure_column(
            &user,
            "plugin_metrics",
            "renderer_memory_delta_bytes",
            "INTEGER NOT NULL DEFAULT 0",
        )?;
        drop(user);

        // Crash recovery around the file-level index swap.
        if !index_path.exists() && backup_path.exists() {
            fs::rename(&backup_path, &index_path).map_err(|error| error.to_string())?;
        }
        if index_path.exists() && backup_path.exists() {
            let _ = fs::remove_file(&backup_path);
        }

        let conn = open_index_database(&index_path, &user_path)?;
        Ok(Self {
            conn: Mutex::new(Some(conn)),
            user_path,
            index_path,
        })
    }

    pub fn index_path(&self) -> &Path {
        &self.index_path
    }

    /// Replace the index database with a fully built staging file. The reader
    /// connection is closed for the duration of the rename (milliseconds), then
    /// reopened against the new file; annotations/settings never move.
    pub fn swap_index(&self, staging: &Path) -> Result<(), String> {
        let mut guard = self.conn.lock().map_err(lock_err)?;
        if let Some(conn) = guard.take() {
            let _ = conn.execute("DETACH DATABASE user", []);
            drop(conn);
        }

        let live = &self.index_path;
        let backup = live.with_file_name("yebian-index.old");
        let _ = fs::remove_file(&backup);
        for suffix in ["-wal", "-shm"] {
            let _ = fs::remove_file(format!("{}{suffix}", live.display()));
        }

        let had_live = live.exists();
        if had_live {
            fs::rename(live, &backup).map_err(|error| error.to_string())?;
        }
        if let Err(error) = fs::rename(staging, live) {
            if had_live {
                let _ = fs::rename(&backup, live);
            }
            *guard = Some(open_index_database(live, &self.user_path)?);
            return Err(error.to_string());
        }
        match open_index_database(live, &self.user_path) {
            Ok(conn) => {
                *guard = Some(conn);
                let _ = fs::remove_file(&backup);
                Ok(())
            }
            Err(error) => {
                if had_live {
                    let _ = fs::remove_file(live);
                    let _ = fs::rename(&backup, live);
                }
                *guard = Some(open_index_database(live, &self.user_path)?);
                Err(error)
            }
        }
    }

    pub fn index_vault(&self, root: &Path, force: bool) -> Result<IndexStats, String> {
        let started = Instant::now();
        let paths = vault::walk_notes(root);
        let mut guard = self.conn.lock().map_err(lock_err)?;
        let conn = guard.as_mut().ok_or_else(|| "索引正在切换".to_string())?;
        let tx = conn.transaction().map_err(err)?;

        let mut existing: HashMap<String, i64> = HashMap::new();
        {
            let mut stmt = tx
                .prepare("SELECT rel_path, mtime FROM notes")
                .map_err(err)?;
            let rows = stmt
                .query_map([], |row| {
                    Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
                })
                .map_err(err)?;
            for row in rows {
                let (rel_path, mtime) = row.map_err(err)?;
                existing.insert(rel_path, mtime);
            }
        }

        // An interrupted write, or the one-time FTS layout migration above, can
        // leave the two tables out of sync. Rebuild everything in that case.
        let note_count: i64 = tx
            .query_row("SELECT COUNT(*) FROM notes", [], |row| row.get(0))
            .map_err(err)?;
        let fts_count: i64 = tx
            .query_row("SELECT COUNT(*) FROM notes_fts", [], |row| row.get(0))
            .map_err(err)?;
        // mtime is only meaningful within the same vault. If the root changed
        // (e.g. the folder was moved), every stored absolute path is stale.
        let root_key = root.to_string_lossy().to_string();
        let indexed_root: Option<String> = tx
            .query_row(
                "SELECT value FROM settings WHERE key = 'index_root'",
                [],
                |row| row.get(0),
            )
            .optional()
            .map_err(err)?;
        let root_changed = indexed_root.as_deref() != Some(root_key.as_str());
        let rebuild_all = force || root_changed || (note_count > 0 && fts_count != note_count);

        let mut seen = HashSet::new();
        let mut parsed: Vec<ParsedNote> = Vec::new();
        let mut parsed_rels: HashSet<String> = HashSet::new();
        // Files that still exist but no longer produce an index row (hidden or
        // temporarily unreadable). Their old rows must be dropped too, not
        // just rows whose file disappeared.
        let mut unindexed_rels: HashSet<String> = HashSet::new();
        let mut added = 0usize;
        let mut updated = 0usize;
        let mut skipped = 0usize;
        let mut unchanged = 0usize;

        for path in paths {
            let rel = vault::rel_path(&path, root);
            if !seen.insert(rel.clone()) {
                continue;
            }
            let mtime = vault::mtime_ms(&path);
            if !rebuild_all && existing.get(&rel) == Some(&mtime) {
                unchanged += 1;
                continue;
            }
            let Some(note) = vault::parse_file_at(&path, root, mtime) else {
                skipped += 1;
                if existing.contains_key(&rel) {
                    unindexed_rels.insert(rel);
                }
                continue;
            };
            if existing.contains_key(&rel) {
                updated += 1;
            } else {
                added += 1;
            }
            parsed_rels.insert(rel);
            parsed.push(note);
        }

        // Ids owned by rows this pass is not rewriting. A duplicate front-matter
        // id must not silently take one of them over.
        let mut used_ids: HashSet<String> = {
            let mut stmt = tx.prepare("SELECT id, rel_path FROM notes").map_err(err)?;
            let rows = stmt
                .query_map([], |row| {
                    Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
                })
                .map_err(err)?;
            let mut out = HashSet::new();
            for row in rows {
                let (id, rel) = row.map_err(err)?;
                if seen.contains(&rel)
                    && !parsed_rels.contains(&rel)
                    && !unindexed_rels.contains(&rel)
                {
                    out.insert(id);
                }
            }
            out
        };

        // A file moved outside the app keeps its content but loses its
        // path-derived id. Pair vanished and appeared notes by body hash, and
        // only when the pairing is unambiguous in both directions.
        let missing: Vec<String> = existing
            .keys()
            .filter(|rel| !seen.contains(*rel))
            .cloned()
            .collect();
        let mut orphan_hashes: HashMap<String, Vec<String>> = HashMap::new();
        for rel in &missing {
            let row: Option<(String, String)> = tx
                .query_row(
                    "SELECT id, body FROM notes WHERE rel_path = ?1",
                    params![rel],
                    |row| Ok((row.get(0)?, row.get(1)?)),
                )
                .optional()
                .map_err(err)?;
            if let Some((id, body)) = row {
                orphan_hashes
                    .entry(vault::body_hash(&body))
                    .or_default()
                    .push(id);
            }
        }

        if !orphan_hashes.is_empty() {
            let mut added_hash_counts: HashMap<String, usize> = HashMap::new();
            for note in &parsed {
                if note.front_id.is_none() && !existing.contains_key(&note.rel_path) {
                    *added_hash_counts
                        .entry(vault::body_hash(&note.body))
                        .or_default() += 1;
                }
            }
            let mut claimed: HashSet<String> = HashSet::new();
            for note in parsed.iter_mut() {
                if note.front_id.is_some() || existing.contains_key(&note.rel_path) {
                    continue;
                }
                let hash = vault::body_hash(&note.body);
                let Some(candidates) = orphan_hashes.get(&hash) else {
                    continue;
                };
                if candidates.len() != 1
                    || claimed.contains(&candidates[0])
                    || added_hash_counts.get(&hash).copied().unwrap_or(0) != 1
                {
                    continue;
                }
                let id = candidates[0].clone();
                if vault::ensure_id(&root.join(&note.rel_path), &id).unwrap_or(false) {
                    note.id = id.clone();
                    note.front_id = Some(id.clone());
                    claimed.insert(id);
                }
            }
        }

        // Drop the old row first so an id that hops between files (swap,
        // duplicate) cannot trip the primary key or the unique rel_path index.
        let mut migrations: Vec<(String, String)> = Vec::new();
        for note in &parsed {
            let prior: Option<String> = tx
                .query_row(
                    "SELECT id FROM notes WHERE rel_path = ?1",
                    params![note.rel_path],
                    |row| row.get(0),
                )
                .optional()
                .map_err(err)?;
            if let Some(old) = prior {
                if old != note.id {
                    migrations.push((old.clone(), note.id.clone()));
                }
                delete_note_row(&tx, &old)?;
            }
        }
        // Route annotations through a temporary id: an X->Y / Y->X swap would
        // otherwise chain and merge two histories.
        for (old, new) in &migrations {
            let holder = format!("migrate-{}", Uuid::new_v4().simple());
            tx.execute(
                "UPDATE user.annotations SET note_id = ?1 WHERE note_id = ?2",
                params![holder, old],
            )
            .map_err(err)?;
            tx.execute(
                "UPDATE user.annotations SET note_id = ?1 WHERE note_id = ?2",
                params![new, holder],
            )
            .map_err(err)?;
        }

        for note in &mut parsed {
            if used_ids.contains(&note.id) {
                let fresh = Uuid::new_v4().to_string();
                if note.front_id.is_some() {
                    let _ = vault::write_id(&root.join(&note.rel_path), &fresh);
                }
                note.id = fresh;
            }
            used_ids.insert(note.id.clone());
            upsert_note(&tx, note)?;
        }

        let mut removed = 0usize;
        for rel in missing.iter().chain(unindexed_rels.iter()) {
            let rowid: Option<i64> = tx
                .query_row(
                    "SELECT rowid FROM notes WHERE rel_path = ?1",
                    params![rel],
                    |row| row.get(0),
                )
                .optional()
                .map_err(err)?;
            if let Some(rowid) = rowid {
                tx.execute("DELETE FROM notes_fts WHERE rowid = ?1", params![rowid])
                    .map_err(err)?;
                tx.execute("DELETE FROM notes WHERE rowid = ?1", params![rowid])
                    .map_err(err)?;
                removed += 1;
            }
        }
        tx.execute(
            "INSERT INTO settings (key, value) VALUES ('index_root', ?1)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![root_key],
        )
        .map_err(err)?;
        tx.commit().map_err(err)?;
        let notes: i64 = conn
            .query_row("SELECT COUNT(*) FROM notes", [], |row| row.get(0))
            .map_err(err)?;

        let stats = IndexStats {
            notes: notes.max(0) as usize,
            added,
            updated,
            removed,
            skipped,
            unchanged,
            elapsed_ms: started.elapsed().as_millis(),
        };
        log::info!(
            "indexed {} notes (added {}, updated {}, removed {}, skipped {}, unchanged {}) in {}ms",
            stats.notes,
            stats.added,
            stats.updated,
            stats.removed,
            stats.skipped,
            stats.unchanged,
            stats.elapsed_ms
        );
        Ok(stats)
    }

    /// Notes whose body or title mentions any of the needles. The link
    /// rewriter uses this to avoid reading the whole vault on every move.
    pub fn notes_containing(&self, needles: &[String]) -> Result<Vec<String>, String> {
        if needles.is_empty() {
            return Ok(Vec::new());
        }
        let guard = self.conn.lock().map_err(lock_err)?;
        let conn = guard.as_ref().ok_or_else(|| "索引正在切换".to_string())?;
        let mut stmt = conn
            .prepare("SELECT rel_path FROM notes WHERE body LIKE ?1 OR title LIKE ?1")
            .map_err(err)?;
        let mut out = HashSet::new();
        for needle in needles {
            let escaped = needle.replace('%', "").replace('_', "");
            let rows = stmt
                .query_map(params![format!("%{escaped}%")], |row| {
                    row.get::<_, String>(0)
                })
                .map_err(err)?;
            for row in rows {
                out.insert(row.map_err(err)?);
            }
        }
        Ok(out.into_iter().collect())
    }

    pub fn list_notes(&self) -> Result<Vec<NoteMeta>, String> {
        let guard = self.conn.lock().map_err(lock_err)?;
        let conn = guard.as_ref().ok_or_else(|| "索引正在切换".to_string())?;
        let sql = format!("{} ORDER BY n.date DESC, n.title ASC", NOTE_SELECT);
        let mut stmt = conn.prepare(&sql).map_err(err)?;
        let rows = stmt.query_map([], row_to_meta).map_err(err)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(err)
    }

    pub fn get_note(&self, id: &str) -> Result<Option<NoteDetail>, String> {
        let guard = self.conn.lock().map_err(lock_err)?;
        let conn = guard.as_ref().ok_or_else(|| "索引正在切换".to_string())?;
        let sql = format!("{} WHERE n.id = ?1", NOTE_SELECT);
        let note = conn
            .query_row(&sql, params![id], row_to_meta)
            .optional()
            .map_err(err)?;
        let Some(meta) = note else {
            return Ok(None);
        };
        let body: String = conn
            .query_row("SELECT body FROM notes WHERE id = ?1", params![id], |row| {
                row.get(0)
            })
            .map_err(err)?;
        Ok(Some(NoteDetail {
            meta,
            body,
            artifact: None,
        }))
    }

    pub fn search_notes(&self, query: &str) -> Result<Vec<NoteMeta>, String> {
        let trimmed = query.trim();
        if trimmed.is_empty() {
            return Ok(Vec::new());
        }
        let tokens = tokenize_query(trimmed);
        let guard = self.conn.lock().map_err(lock_err)?;
        let conn = guard.as_ref().ok_or_else(|| "索引正在切换".to_string())?;

        let mut rowids: Vec<i64> = Vec::new();
        if !tokens.is_empty() {
            let and_query = tokens
                .iter()
                .map(|token| format!("\"{}\"", token.replace('"', "")))
                .collect::<Vec<_>>()
                .join(" AND ");
            rowids = fts_rowids(&conn, &and_query)?;
            if rowids.is_empty() && tokens.len() > 1 {
                let or_query = tokens
                    .iter()
                    .map(|token| format!("\"{}\"", token.replace('"', "")))
                    .collect::<Vec<_>>()
                    .join(" OR ");
                rowids = fts_rowids(&conn, &or_query)?;
            }
        }

        if rowids.is_empty() {
            let like = format!("%{}%", trimmed);
            let needle = trimmed.to_lowercase();
            let mut stmt = conn
                .prepare(
                    "SELECT n.rowid, n.title, n.body FROM notes n
                     WHERE n.title LIKE ?1 OR n.body LIKE ?1
                     ORDER BY n.date DESC LIMIT 80",
                )
                .map_err(err)?;
            let rows = stmt
                .query_map(params![like], |row| {
                    Ok((
                        row.get::<_, i64>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, String>(2)?,
                    ))
                })
                .map_err(err)?;
            // The fallback scans raw files; HTML visual blocks contain CSS
            // words that are not note text. Filter candidates through the
            // same plain-text projection the FTS index uses.
            for row in rows {
                let (rowid, title, body) = row.map_err(err)?;
                if title.to_lowercase().contains(&needle)
                    || vault::plain_text(&body).to_lowercase().contains(&needle)
                {
                    rowids.push(rowid);
                    if rowids.len() >= 40 {
                        break;
                    }
                }
            }
        }

        let sql = format!("{} WHERE n.rowid = ?1", NOTE_SELECT);
        let mut out = Vec::new();
        for rowid in rowids {
            let note = conn
                .query_row(&sql, params![rowid], row_to_meta)
                .optional()
                .map_err(err)?;
            if let Some(note) = note {
                out.push(note);
            }
        }
        Ok(out)
    }

    pub fn list_annotations(&self, note_id: &str) -> Result<Vec<Annotation>, String> {
        let guard = self.conn.lock().map_err(lock_err)?;
        let conn = guard.as_ref().ok_or_else(|| "索引正在切换".to_string())?;
        let mut stmt = conn
            .prepare(
                "SELECT id, note_id, block_id, segments_json, quote, body, kind, color, style, created_at
                 FROM user.annotations WHERE note_id = ?1 ORDER BY created_at ASC",
            )
            .map_err(err)?;
        let rows = stmt
            .query_map(params![note_id], |row| {
                let segments_json: String = row.get(3)?;
                Ok(Annotation {
                    id: row.get(0)?,
                    note_id: row.get(1)?,
                    block_id: row.get(2)?,
                    segments: serde_json::from_str(&segments_json).unwrap_or_default(),
                    quote: row.get(4)?,
                    body: row.get(5)?,
                    kind: row.get(6)?,
                    color: normalize_annotation_color(&row.get::<_, String>(7)?),
                    style: normalize_annotation_style(&row.get::<_, String>(8)?),
                    created_at: row.get(9)?,
                })
            })
            .map_err(err)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(err)
    }

    pub fn add_annotation(
        &self,
        note_id: &str,
        block_id: &str,
        quote: &str,
        body: &str,
        kind: &str,
    ) -> Result<Annotation, String> {
        let segments = if block_id.trim().is_empty() {
            Vec::new()
        } else {
            vec![AnnotationSegment {
                block_id: block_id.to_string(),
                start: 0,
                end: quote.encode_utf16().count(),
            }]
        };
        self.add_annotation_with_segments(
            note_id,
            block_id,
            quote,
            body,
            kind,
            segments,
            "gold",
            "underline",
        )
    }

    pub fn add_annotation_with_segments(
        &self,
        note_id: &str,
        block_id: &str,
        quote: &str,
        body: &str,
        kind: &str,
        segments: Vec<AnnotationSegment>,
        color: &str,
        style: &str,
    ) -> Result<Annotation, String> {
        let guard = self.conn.lock().map_err(lock_err)?;
        let conn = guard.as_ref().ok_or_else(|| "索引正在切换".to_string())?;
        let exists: Option<String> = conn
            .query_row(
                "SELECT id FROM notes WHERE id = ?1",
                params![note_id],
                |row| row.get(0),
            )
            .optional()
            .map_err(err)?;
        if exists.is_none() {
            return Err("note not found".into());
        }
        let annotation = Annotation {
            id: format!("a{}", Uuid::new_v4().simple()),
            note_id: note_id.to_string(),
            block_id: block_id.to_string(),
            segments: segments.clone(),
            quote: quote.to_string(),
            body: body.to_string(),
            kind: if kind.is_empty() {
                "标记".into()
            } else {
                kind.to_string()
            },
            color: normalize_annotation_color(color),
            style: normalize_annotation_style(style),
            created_at: chrono::Utc::now().timestamp_millis(),
        };
        conn.execute(
            "INSERT INTO user.annotations
              (id, note_id, block_id, segments_json, quote, body, kind, color, style, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                annotation.id,
                annotation.note_id,
                annotation.block_id,
                serde_json::to_string(&annotation.segments).map_err(|error| error.to_string())?,
                annotation.quote,
                annotation.body,
                annotation.kind,
                annotation.color,
                annotation.style,
                annotation.created_at
            ],
        )
        .map_err(err)?;
        Ok(annotation)
    }

    pub fn relocate_annotations(
        &self,
        note_id: &str,
        mappings: &[AnnotationRelocation],
    ) -> Result<usize, String> {
        if mappings.is_empty() {
            return Ok(0);
        }
        let mut guard = self.conn.lock().map_err(lock_err)?;
        let conn = guard.as_mut().ok_or_else(|| "索引正在切换".to_string())?;
        let tx = conn.transaction().map_err(err)?;
        let mut updated = 0usize;
        for mapping in mappings {
            let id = mapping.id.trim();
            let block_id = mapping.block_id.trim();
            if id.is_empty() || block_id.is_empty() {
                return Err("标注 id 和块 id 不能为空".into());
            }
            let row: Option<(String, String)> = tx
                .query_row(
                    "SELECT block_id, segments_json FROM user.annotations WHERE id = ?1 AND note_id = ?2",
                    params![id, note_id],
                    |row| Ok((row.get(0)?, row.get(1)?)),
                )
                .optional()
                .map_err(err)?;
            let Some((old_block, segments_json)) = row else {
                continue;
            };
            let mut segments: Vec<AnnotationSegment> =
                serde_json::from_str(&segments_json).unwrap_or_default();
            for segment in &mut segments {
                if segment.block_id == old_block {
                    segment.block_id = block_id.to_string();
                }
            }
            updated += tx
                .execute(
                    "UPDATE user.annotations SET block_id = ?3, segments_json = ?4 WHERE id = ?1 AND note_id = ?2",
                    params![id, note_id, block_id, serde_json::to_string(&segments).map_err(|error| error.to_string())?],
                )
                .map_err(err)?;
        }
        tx.commit().map_err(err)?;
        Ok(updated)
    }

    pub fn update_annotation(
        &self,
        id: &str,
        body: &str,
        color: &str,
        style: Option<&str>,
    ) -> Result<Annotation, String> {
        let guard = self.conn.lock().map_err(lock_err)?;
        let conn = guard.as_ref().ok_or_else(|| "索引正在切换".to_string())?;
        let color = normalize_annotation_color(color);
        let updated = if let Some(style) = style {
            let style = normalize_annotation_style(style);
            conn.execute(
                "UPDATE user.annotations SET body = ?2, color = ?3, style = ?4 WHERE id = ?1",
                params![id, body, color, style],
            )
            .map_err(err)?
        } else {
            conn.execute(
                "UPDATE user.annotations SET body = ?2, color = ?3 WHERE id = ?1",
                params![id, body, color],
            )
            .map_err(err)?
        };
        if updated == 0 {
            return Err("annotation not found".into());
        }
        conn.query_row(
            "SELECT id, note_id, block_id, segments_json, quote, body, kind, color, style, created_at
             FROM user.annotations WHERE id = ?1",
            params![id],
            |row| {
                let segments_json: String = row.get(3)?;
                Ok(Annotation {
                    id: row.get(0)?,
                    note_id: row.get(1)?,
                    block_id: row.get(2)?,
                    segments: serde_json::from_str(&segments_json).unwrap_or_default(),
                    quote: row.get(4)?,
                    body: row.get(5)?,
                    kind: row.get(6)?,
                    color: normalize_annotation_color(&row.get::<_, String>(7)?),
                    style: normalize_annotation_style(&row.get::<_, String>(8)?),
                    created_at: row.get(9)?,
                })
            },
        )
        .map_err(err)
    }

    pub fn delete_annotation(&self, id: &str) -> Result<(), String> {
        let guard = self.conn.lock().map_err(lock_err)?;
        let conn = guard.as_ref().ok_or_else(|| "索引正在切换".to_string())?;
        conn.execute("DELETE FROM user.annotations WHERE id = ?1", params![id])
            .map_err(err)?;
        Ok(())
    }

    /// Opening a note clears its unseen marker on this device; the delete is
    /// also a sync tombstone, so it clears on the other devices too.
    pub fn mark_note_seen(&self, note_id: &str) -> Result<(), String> {
        let guard = self.conn.lock().map_err(lock_err)?;
        let conn = guard.as_ref().ok_or_else(|| "索引正在切换".to_string())?;
        conn.execute(
            "DELETE FROM user.note_new WHERE note_id = ?1",
            params![note_id],
        )
        .map_err(err)?;
        Ok(())
    }

    pub fn get_setting(&self, key: &str) -> Result<Option<String>, String> {
        let guard = self.conn.lock().map_err(lock_err)?;
        let conn = guard.as_ref().ok_or_else(|| "索引正在切换".to_string())?;
        conn.query_row(
            "SELECT value FROM user.settings WHERE key = ?1",
            params![key],
            |row| row.get(0),
        )
        .optional()
        .map_err(err)
    }

    pub fn set_setting(&self, key: &str, value: &str) -> Result<(), String> {
        let guard = self.conn.lock().map_err(lock_err)?;
        let conn = guard.as_ref().ok_or_else(|| "索引正在切换".to_string())?;
        conn.execute(
            "INSERT INTO user.settings (key, value) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![key, value],
        )
        .map_err(err)?;
        Ok(())
    }

    pub fn get_vault(&self) -> Result<Option<String>, String> {
        self.get_setting("vault_path")
    }

    pub fn set_vault(&self, path: &str) -> Result<(), String> {
        self.set_setting("vault_path", path)
    }

    pub fn list_common_pages(&self) -> Result<Vec<CommonPage>, String> {
        let guard = self.conn.lock().map_err(lock_err)?;
        let conn = guard.as_ref().ok_or_else(|| "索引正在切换".to_string())?;
        let mut stmt = conn
            .prepare(
                "SELECT id, url, title, group_name, sort_order, created_at, updated_at,
                        last_opened_at, favicon
                 FROM user.common_pages
                 ORDER BY group_name COLLATE NOCASE ASC, sort_order ASC, updated_at DESC",
            )
            .map_err(err)?;
        let rows = stmt.query_map([], row_to_common_page).map_err(err)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(err)
    }

    pub fn save_common_page(&self, input: &CommonPageInput) -> Result<CommonPage, String> {
        let url = validate_common_page_url(&input.url)?;
        let title = input.title.trim();
        let title = if title.is_empty() {
            url::Url::parse(&url)
                .ok()
                .and_then(|parsed| parsed.host_str().map(str::to_string))
                .filter(|host| !host.is_empty())
                .ok_or_else(|| "标题不能为空".to_string())?
        } else {
            title.to_string()
        };
        if title.chars().count() > 200 {
            return Err("标题不能超过 200 个字符".into());
        }
        let group_name = input.group_name.trim();
        let group_name = if group_name.is_empty() {
            "默认"
        } else {
            group_name
        };
        if group_name.chars().count() > 60 {
            return Err("分组名不能超过 60 个字符".into());
        }
        let sort_order = input.sort_order.unwrap_or(0);
        let id = input
            .id
            .as_deref()
            .map(str::trim)
            .filter(|id| !id.is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| format!("p{}", Uuid::new_v4().simple()));
        let now = chrono::Utc::now().timestamp_millis();

        let guard = self.conn.lock().map_err(lock_err)?;
        let conn = guard.as_ref().ok_or_else(|| "索引正在切换".to_string())?;
        conn.execute(
            "INSERT INTO user.common_pages
              (id, url, title, group_name, sort_order, created_at, updated_at, last_opened_at, favicon)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6, 0, '')
             ON CONFLICT(id) DO UPDATE SET
               url = excluded.url,
               title = excluded.title,
               group_name = excluded.group_name,
               sort_order = excluded.sort_order,
               updated_at = excluded.updated_at",
            params![id, url, title, group_name, sort_order, now],
        )
        .map_err(err)?;
        conn.query_row(
            "SELECT id, url, title, group_name, sort_order, created_at, updated_at,
                    last_opened_at, favicon
             FROM user.common_pages WHERE id = ?1",
            params![id],
            row_to_common_page,
        )
        .map_err(err)
    }

    pub fn delete_common_page(&self, id: &str) -> Result<(), String> {
        let guard = self.conn.lock().map_err(lock_err)?;
        let conn = guard.as_ref().ok_or_else(|| "索引正在切换".to_string())?;
        conn.execute("DELETE FROM user.common_pages WHERE id = ?1", params![id])
            .map_err(err)?;
        Ok(())
    }

    pub fn touch_common_page(&self, id: &str) -> Result<Option<CommonPage>, String> {
        let guard = self.conn.lock().map_err(lock_err)?;
        let conn = guard.as_ref().ok_or_else(|| "索引正在切换".to_string())?;
        conn.execute(
            "UPDATE user.common_pages SET last_opened_at = ?2 WHERE id = ?1",
            params![id, chrono::Utc::now().timestamp_millis()],
        )
        .map_err(err)?;
        conn.query_row(
            "SELECT id, url, title, group_name, sort_order, created_at, updated_at,
                    last_opened_at, favicon
             FROM user.common_pages WHERE id = ?1",
            params![id],
            row_to_common_page,
        )
        .optional()
        .map_err(err)
    }

    /// Rewrite legacy vault paths (`D:\a\b`) to the canonical key (`D:/a/b`).
    /// Rows are matched by exact string, so mixing separators used to hide a
    /// whole vault worth of jobs, subscriptions and seen videos.
    pub fn normalize_vault_paths(&self) -> Result<usize, String> {
        let guard = self.conn.lock().map_err(lock_err)?;
        let conn = guard.as_ref().ok_or_else(|| "索引正在切换".to_string())?;
        let mut changed = 0usize;
        for table in [
            "production_jobs",
            "production_subscriptions",
            "production_seen_videos",
        ] {
            let exists: bool = conn
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name=?1)",
                    params![table],
                    |row| row.get(0),
                )
                .unwrap_or(false);
            if !exists {
                continue;
            }
            let paths = {
                let mut statement = conn
                    .prepare(&format!("SELECT DISTINCT vault_path FROM {table}"))
                    .map_err(err)?;
                let rows = statement
                    .query_map([], |row| row.get::<_, String>(0))
                    .map_err(err)?;
                rows.collect::<Result<Vec<_>, _>>().map_err(err)?
            };
            for old in paths {
                let new = vault::vault_key(&old);
                if new == old {
                    continue;
                }
                changed += conn
                    .execute(
                        &format!("UPDATE {table} SET vault_path = ?1 WHERE vault_path = ?2"),
                        params![new, old],
                    )
                    .map_err(err)?;
            }
        }
        Ok(changed)
    }

    pub fn stats(&self, vault: Option<String>) -> Result<AppStats, String> {
        let guard = self.conn.lock().map_err(lock_err)?;
        let conn = guard.as_ref().ok_or_else(|| "索引正在切换".to_string())?;
        let notes: i64 = conn
            .query_row("SELECT COUNT(*) FROM notes", [], |row| row.get(0))
            .map_err(err)?;
        let annotations: i64 = conn
            .query_row("SELECT COUNT(*) FROM user.annotations", [], |row| {
                row.get(0)
            })
            .map_err(err)?;
        Ok(AppStats {
            notes: notes.max(0) as usize,
            annotations: annotations.max(0) as usize,
            vault,
        })
    }

    pub fn record_plugin_metric(&self, input: &PluginMetricInput) -> Result<(), String> {
        let plugin_id = clipped(input.plugin_id.trim(), 128);
        let command_id = clipped(input.command_id.trim(), 128);
        if plugin_id.is_empty() || command_id.is_empty() {
            return Err("pluginId 和 commandId 不能为空".into());
        }
        let note_id = clipped(input.note_id.trim(), 128);
        let error = clipped(input.error.trim(), 4000);
        let worker_heap = input
            .worker_heap_bytes
            .and_then(|value| i64::try_from(value).ok());
        let cutoff = input.started_at.saturating_sub(90 * 24 * 60 * 60 * 1000);

        let guard = self.conn.lock().map_err(lock_err)?;
        let conn = guard.as_ref().ok_or_else(|| "索引正在切换".to_string())?;
        conn.execute(
            "INSERT INTO user.plugin_metrics (
               plugin_id, command_id, note_id, started_at, ok, wall_ms, source_ms,
               worker_boot_ms, run_ms, host_ms, cpu_ms, renderer_cpu_ms, read_bytes,
               write_bytes, memory_delta_bytes, renderer_memory_delta_bytes,
               worker_heap_bytes, result_bytes, error
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14,
                       ?15, ?16, ?17, ?18, ?19)",
            params![
                plugin_id,
                command_id,
                note_id,
                input.started_at,
                i64::from(input.ok),
                input.wall_ms as i64,
                input.source_ms as i64,
                input.worker_boot_ms as i64,
                input.run_ms as i64,
                input.host_ms as i64,
                input.cpu_ms as i64,
                input.renderer_cpu_ms as i64,
                input.read_bytes as i64,
                input.write_bytes as i64,
                input.memory_delta_bytes,
                input.renderer_memory_delta_bytes,
                worker_heap,
                input.result_bytes as i64,
                error,
            ],
        )
        .map_err(err)?;
        // Diagnostics have a bounded lifetime; keep the table small without a
        // background job. The indexed cutoff makes this cheap on every insert.
        conn.execute(
            "DELETE FROM user.plugin_metrics WHERE started_at < ?1",
            params![cutoff],
        )
        .map_err(err)?;
        Ok(())
    }

    pub fn plugin_metrics_summary(
        &self,
        since: Option<i64>,
        limit: Option<usize>,
    ) -> Result<Vec<PluginMetricSummary>, String> {
        let cutoff = since
            .unwrap_or_else(|| chrono::Utc::now().timestamp_millis() - 30 * 24 * 60 * 60 * 1000);
        let limit = limit.unwrap_or(5000).clamp(1, 20_000);
        let records = self.plugin_metrics_since(cutoff, limit)?;
        let mut grouped: std::collections::BTreeMap<String, Vec<PluginMetricRecord>> =
            std::collections::BTreeMap::new();
        for record in records {
            grouped
                .entry(record.plugin_id.clone())
                .or_default()
                .push(record);
        }

        let mut out = Vec::with_capacity(grouped.len());
        for (plugin_id, records) in grouped {
            let runs = records.len();
            let ok_runs = records.iter().filter(|record| record.ok).count();
            let last = records.first();
            let last_started_at = last.map(|record| record.started_at).unwrap_or(0);
            let last_error = records
                .iter()
                .find(|record| !record.ok)
                .map(|record| record.error.clone())
                .unwrap_or_default();
            let mut wall = records
                .iter()
                .map(|record| record.wall_ms)
                .collect::<Vec<_>>();
            let mut boot = records
                .iter()
                .map(|record| record.worker_boot_ms)
                .collect::<Vec<_>>();
            let mut run = records
                .iter()
                .map(|record| record.run_ms)
                .collect::<Vec<_>>();
            let mut cpu = records
                .iter()
                .map(|record| record.cpu_ms)
                .collect::<Vec<_>>();
            let mut renderer_cpu = records
                .iter()
                .map(|record| record.renderer_cpu_ms)
                .collect::<Vec<_>>();
            let mut memory = records
                .iter()
                .map(|record| record.memory_delta_bytes)
                .collect::<Vec<_>>();
            let mut renderer_memory = records
                .iter()
                .map(|record| record.renderer_memory_delta_bytes)
                .collect::<Vec<_>>();
            let mut result = records
                .iter()
                .map(|record| record.result_bytes)
                .collect::<Vec<_>>();
            wall.sort_unstable();
            boot.sort_unstable();
            run.sort_unstable();
            cpu.sort_unstable();
            renderer_cpu.sort_unstable();
            memory.sort_unstable();
            renderer_memory.sort_unstable();
            result.sort_unstable();

            out.push(PluginMetricSummary {
                plugin_id,
                runs,
                ok_runs,
                failed_runs: runs.saturating_sub(ok_runs),
                last_started_at,
                last_error,
                wall_p50_ms: percentile_u64(&wall, 0.50),
                wall_p95_ms: percentile_u64(&wall, 0.95),
                wall_max_ms: wall.last().copied().unwrap_or(0),
                boot_p50_ms: percentile_u64(&boot, 0.50),
                run_p50_ms: percentile_u64(&run, 0.50),
                run_p95_ms: percentile_u64(&run, 0.95),
                cpu_p50_ms: percentile_u64(&cpu, 0.50),
                cpu_p95_ms: percentile_u64(&cpu, 0.95),
                renderer_cpu_p50_ms: percentile_u64(&renderer_cpu, 0.50),
                renderer_cpu_p95_ms: percentile_u64(&renderer_cpu, 0.95),
                memory_delta_p50_bytes: percentile_i64(&memory, 0.50),
                renderer_memory_delta_p50_bytes: percentile_i64(&renderer_memory, 0.50),
                result_p50_bytes: percentile_u64(&result, 0.50),
                total_cpu_ms: records.iter().map(|record| record.cpu_ms).sum(),
                total_read_bytes: records.iter().map(|record| record.read_bytes).sum(),
                total_write_bytes: records.iter().map(|record| record.write_bytes).sum(),
            });
        }
        out.sort_by(|left, right| {
            right
                .cpu_p95_ms
                .cmp(&left.cpu_p95_ms)
                .then_with(|| right.wall_p95_ms.cmp(&left.wall_p95_ms))
        });
        Ok(out)
    }

    pub fn plugin_metrics_recent(
        &self,
        limit: Option<usize>,
    ) -> Result<Vec<PluginMetricRecord>, String> {
        let limit = limit.unwrap_or(80).clamp(1, 500);
        let guard = self.conn.lock().map_err(lock_err)?;
        let conn = guard.as_ref().ok_or_else(|| "索引正在切换".to_string())?;
        let mut statement = conn
            .prepare(
                "SELECT id, plugin_id, command_id, note_id, started_at, ok, wall_ms,
                        source_ms, worker_boot_ms, run_ms, host_ms, cpu_ms, renderer_cpu_ms,
                        read_bytes, write_bytes, memory_delta_bytes,
                        renderer_memory_delta_bytes, worker_heap_bytes, result_bytes, error
                 FROM user.plugin_metrics
                 ORDER BY started_at DESC, id DESC
                 LIMIT ?1",
            )
            .map_err(err)?;
        let rows = statement
            .query_map(params![limit as i64], metric_from_row)
            .map_err(err)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(err)
    }

    pub fn clear_plugin_metrics(&self) -> Result<(), String> {
        let guard = self.conn.lock().map_err(lock_err)?;
        let conn = guard.as_ref().ok_or_else(|| "索引正在切换".to_string())?;
        conn.execute("DELETE FROM user.plugin_metrics", [])
            .map_err(err)?;
        conn.execute("DELETE FROM user.plugin_panel_metrics", [])
            .map_err(err)?;
        Ok(())
    }

    pub fn record_plugin_panel_metric(&self, input: &PluginPanelMetricInput) -> Result<(), String> {
        let plugin_id = clipped(input.plugin_id.trim(), 128);
        let panel_id = clipped(input.panel_id.trim(), 128);
        if plugin_id.is_empty() || panel_id.is_empty() {
            return Err("pluginId 和 panelId 不能为空".into());
        }
        let note_id = clipped(input.note_id.trim(), 128);
        let error = clipped(input.error.trim(), 4000);
        let cutoff = input.opened_at.saturating_sub(90 * 24 * 60 * 60 * 1000);
        let guard = self.conn.lock().map_err(lock_err)?;
        let conn = guard.as_ref().ok_or_else(|| "索引正在切换".to_string())?;
        conn.execute(
            "INSERT INTO user.plugin_panel_metrics (
               plugin_id, panel_id, note_id, opened_at, duration_ms, load_ms, cpu_ms,
               renderer_cpu_ms, read_bytes, write_bytes, memory_delta_bytes,
               renderer_memory_delta_bytes, error
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
            params![
                plugin_id,
                panel_id,
                note_id,
                input.opened_at,
                input.duration_ms as i64,
                input.load_ms as i64,
                input.cpu_ms as i64,
                input.renderer_cpu_ms as i64,
                input.read_bytes as i64,
                input.write_bytes as i64,
                input.memory_delta_bytes,
                input.renderer_memory_delta_bytes,
                error,
            ],
        )
        .map_err(err)?;
        conn.execute(
            "DELETE FROM user.plugin_panel_metrics WHERE opened_at < ?1",
            params![cutoff],
        )
        .map_err(err)?;
        Ok(())
    }

    pub fn plugin_panel_metrics_summary(
        &self,
        since: Option<i64>,
        limit: Option<usize>,
    ) -> Result<Vec<PluginPanelMetricSummary>, String> {
        let cutoff = since
            .unwrap_or_else(|| chrono::Utc::now().timestamp_millis() - 30 * 24 * 60 * 60 * 1000);
        let limit = limit.unwrap_or(5000).clamp(1, 20_000);
        let records = self.plugin_panel_metrics_since(cutoff, limit)?;
        let mut grouped: std::collections::BTreeMap<
            (String, String),
            Vec<PluginPanelMetricRecord>,
        > = std::collections::BTreeMap::new();
        for record in records {
            grouped
                .entry((record.plugin_id.clone(), record.panel_id.clone()))
                .or_default()
                .push(record);
        }

        let mut out = Vec::with_capacity(grouped.len());
        for ((plugin_id, panel_id), records) in grouped {
            let sessions = records.len();
            let total_open_ms: u64 = records.iter().map(|record| record.duration_ms).sum();
            let total_cpu_ms: u64 = records.iter().map(|record| record.cpu_ms).sum();
            let total_renderer_cpu_ms: u64 =
                records.iter().map(|record| record.renderer_cpu_ms).sum();
            let mut load = records
                .iter()
                .map(|record| record.load_ms)
                .collect::<Vec<_>>();
            let mut duration = records
                .iter()
                .map(|record| record.duration_ms)
                .collect::<Vec<_>>();
            let mut memory = records
                .iter()
                .map(|record| record.memory_delta_bytes)
                .collect::<Vec<_>>();
            let mut renderer_memory = records
                .iter()
                .map(|record| record.renderer_memory_delta_bytes)
                .collect::<Vec<_>>();
            load.sort_unstable();
            duration.sort_unstable();
            memory.sort_unstable();
            renderer_memory.sort_unstable();
            // Per-minute rates are normalized per session, then reduced with a
            // median. Sessions under two seconds are kept in totals but left
            // out of the rate: a dev HMR reload or a quick peek otherwise
            // dominates the aggregate with a noisy CPU spike.
            let rated = records
                .iter()
                .filter(|record| record.duration_ms >= 2_000)
                .collect::<Vec<_>>();
            let rated_sessions = rated.len();
            let per_min_p50 = |pick: fn(&PluginPanelMetricRecord) -> u64| -> u64 {
                if rated.is_empty() {
                    return 0;
                }
                let mut rates = rated
                    .iter()
                    .map(|record| {
                        let duration = record.duration_ms.max(1);
                        ((pick(record) as u128 * 60_000) / duration as u128).min(u64::MAX as u128)
                            as u64
                    })
                    .collect::<Vec<_>>();
                rates.sort_unstable();
                percentile_u64(&rates, 0.50)
            };
            let last = records.first();
            out.push(PluginPanelMetricSummary {
                plugin_id,
                panel_id,
                sessions,
                rated_sessions,
                total_open_ms,
                total_cpu_ms,
                total_renderer_cpu_ms,
                cpu_per_min_ms: per_min_p50(|record| record.cpu_ms),
                renderer_cpu_per_min_ms: per_min_p50(|record| record.renderer_cpu_ms),
                load_p50_ms: percentile_u64(&load, 0.50),
                duration_p50_ms: percentile_u64(&duration, 0.50),
                memory_delta_p50_bytes: percentile_i64(&memory, 0.50),
                renderer_memory_delta_p50_bytes: percentile_i64(&renderer_memory, 0.50),
                last_opened_at: last.map(|record| record.opened_at).unwrap_or(0),
                last_error: records
                    .iter()
                    .find(|record| !record.error.is_empty())
                    .map(|record| record.error.clone())
                    .unwrap_or_default(),
            });
        }
        out.sort_by(|left, right| {
            right
                .renderer_cpu_per_min_ms
                .cmp(&left.renderer_cpu_per_min_ms)
                .then_with(|| right.cpu_per_min_ms.cmp(&left.cpu_per_min_ms))
        });
        Ok(out)
    }

    pub fn plugin_panel_metrics_recent(
        &self,
        limit: Option<usize>,
    ) -> Result<Vec<PluginPanelMetricRecord>, String> {
        let limit = limit.unwrap_or(40).clamp(1, 200);
        let guard = self.conn.lock().map_err(lock_err)?;
        let conn = guard.as_ref().ok_or_else(|| "索引正在切换".to_string())?;
        let mut statement = conn
            .prepare(
                "SELECT id, plugin_id, panel_id, note_id, opened_at, duration_ms, load_ms,
                        cpu_ms, renderer_cpu_ms, read_bytes, write_bytes,
                        memory_delta_bytes, renderer_memory_delta_bytes, error
                 FROM user.plugin_panel_metrics
                 ORDER BY opened_at DESC, id DESC
                 LIMIT ?1",
            )
            .map_err(err)?;
        let rows = statement
            .query_map(params![limit as i64], panel_metric_from_row)
            .map_err(err)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(err)
    }

    fn plugin_panel_metrics_since(
        &self,
        cutoff: i64,
        limit: usize,
    ) -> Result<Vec<PluginPanelMetricRecord>, String> {
        let guard = self.conn.lock().map_err(lock_err)?;
        let conn = guard.as_ref().ok_or_else(|| "索引正在切换".to_string())?;
        let mut statement = conn
            .prepare(
                "SELECT id, plugin_id, panel_id, note_id, opened_at, duration_ms, load_ms,
                        cpu_ms, renderer_cpu_ms, read_bytes, write_bytes,
                        memory_delta_bytes, renderer_memory_delta_bytes, error
                 FROM user.plugin_panel_metrics
                 WHERE opened_at >= ?1
                 ORDER BY opened_at DESC, id DESC
                 LIMIT ?2",
            )
            .map_err(err)?;
        let rows = statement
            .query_map(params![cutoff, limit as i64], panel_metric_from_row)
            .map_err(err)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(err)
    }

    fn plugin_metrics_since(
        &self,
        cutoff: i64,
        limit: usize,
    ) -> Result<Vec<PluginMetricRecord>, String> {
        let guard = self.conn.lock().map_err(lock_err)?;
        let conn = guard.as_ref().ok_or_else(|| "索引正在切换".to_string())?;
        let mut statement = conn
            .prepare(
                "SELECT id, plugin_id, command_id, note_id, started_at, ok, wall_ms,
                        source_ms, worker_boot_ms, run_ms, host_ms, cpu_ms, renderer_cpu_ms,
                        read_bytes, write_bytes, memory_delta_bytes,
                        renderer_memory_delta_bytes, worker_heap_bytes, result_bytes, error
                 FROM user.plugin_metrics
                 WHERE started_at >= ?1
                 ORDER BY started_at DESC, id DESC
                 LIMIT ?2",
            )
            .map_err(err)?;
        let rows = statement
            .query_map(params![cutoff, limit as i64], metric_from_row)
            .map_err(err)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(err)
    }
}

fn clipped(value: &str, max_chars: usize) -> String {
    value.chars().take(max_chars).collect()
}

fn metric_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<PluginMetricRecord> {
    Ok(PluginMetricRecord {
        id: row.get(0)?,
        plugin_id: row.get(1)?,
        command_id: row.get(2)?,
        note_id: row.get(3)?,
        started_at: row.get(4)?,
        ok: row.get::<_, i64>(5)? != 0,
        wall_ms: row.get::<_, i64>(6)?.max(0) as u64,
        source_ms: row.get::<_, i64>(7)?.max(0) as u64,
        worker_boot_ms: row.get::<_, i64>(8)?.max(0) as u64,
        run_ms: row.get::<_, i64>(9)?.max(0) as u64,
        host_ms: row.get::<_, i64>(10)?.max(0) as u64,
        cpu_ms: row.get::<_, i64>(11)?.max(0) as u64,
        renderer_cpu_ms: row.get::<_, i64>(12)?.max(0) as u64,
        read_bytes: row.get::<_, i64>(13)?.max(0) as u64,
        write_bytes: row.get::<_, i64>(14)?.max(0) as u64,
        memory_delta_bytes: row.get(15)?,
        renderer_memory_delta_bytes: row.get(16)?,
        worker_heap_bytes: row
            .get::<_, Option<i64>>(17)?
            .and_then(|value| u64::try_from(value).ok()),
        result_bytes: row.get::<_, i64>(18)?.max(0) as u64,
        error: row.get(19)?,
    })
}

fn panel_metric_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<PluginPanelMetricRecord> {
    Ok(PluginPanelMetricRecord {
        id: row.get(0)?,
        plugin_id: row.get(1)?,
        panel_id: row.get(2)?,
        note_id: row.get(3)?,
        opened_at: row.get(4)?,
        duration_ms: row.get::<_, i64>(5)?.max(0) as u64,
        load_ms: row.get::<_, i64>(6)?.max(0) as u64,
        cpu_ms: row.get::<_, i64>(7)?.max(0) as u64,
        renderer_cpu_ms: row.get::<_, i64>(8)?.max(0) as u64,
        read_bytes: row.get::<_, i64>(9)?.max(0) as u64,
        write_bytes: row.get::<_, i64>(10)?.max(0) as u64,
        memory_delta_bytes: row.get(11)?,
        renderer_memory_delta_bytes: row.get(12)?,
        error: row.get(13)?,
    })
}

fn percentile_u64(sorted: &[u64], ratio: f64) -> u64 {
    if sorted.is_empty() {
        return 0;
    }
    let index = ((sorted.len() as f64 - 1.0) * ratio).round() as usize;
    sorted[index.min(sorted.len() - 1)]
}

fn percentile_i64(sorted: &[i64], ratio: f64) -> i64 {
    if sorted.is_empty() {
        return 0;
    }
    let index = ((sorted.len() as f64 - 1.0) * ratio).round() as usize;
    sorted[index.min(sorted.len() - 1)]
}

#[cfg(test)]
mod plugin_metrics_tests {
    use super::*;

    #[test]
    fn plugin_metrics_roundtrip_and_summary() {
        let root = std::env::temp_dir().join(format!("yebian-plugin-metrics-{}", Uuid::new_v4()));
        fs::create_dir_all(&root).unwrap();
        let store = Store::open(&root.join("yebian.sqlite")).unwrap();
        let now = chrono::Utc::now().timestamp_millis();
        for (index, cpu_ms) in [10_u64, 20, 30].into_iter().enumerate() {
            store
                .record_plugin_metric(&PluginMetricInput {
                    plugin_id: "demo.plugin".into(),
                    command_id: "run".into(),
                    note_id: "note-1".into(),
                    started_at: now + index as i64,
                    ok: index != 1,
                    wall_ms: cpu_ms + 50,
                    source_ms: 2,
                    worker_boot_ms: 4,
                    run_ms: cpu_ms,
                    host_ms: 1,
                    cpu_ms,
                    renderer_cpu_ms: cpu_ms / 2,
                    read_bytes: 100,
                    write_bytes: 200,
                    memory_delta_bytes: 1024,
                    renderer_memory_delta_bytes: 512,
                    worker_heap_bytes: Some(2048),
                    result_bytes: 16,
                    error: if index == 1 {
                        "boom".into()
                    } else {
                        String::new()
                    },
                })
                .unwrap();
        }

        let summary = store.plugin_metrics_summary(Some(now - 1), None).unwrap();
        assert_eq!(summary.len(), 1);
        assert_eq!(summary[0].runs, 3);
        assert_eq!(summary[0].ok_runs, 2);
        assert_eq!(summary[0].failed_runs, 1);
        assert_eq!(summary[0].cpu_p50_ms, 20);
        assert_eq!(summary[0].cpu_p95_ms, 30);
        assert_eq!(summary[0].last_error, "boom");
        assert_eq!(summary[0].total_cpu_ms, 60);
        assert_eq!(summary[0].total_read_bytes, 300);

        let recent = store.plugin_metrics_recent(Some(10)).unwrap();
        assert_eq!(recent.len(), 3);
        assert_eq!(recent[0].started_at, now + 2);

        store
            .record_plugin_panel_metric(&PluginPanelMetricInput {
                plugin_id: "demo.plugin".into(),
                panel_id: "panel".into(),
                note_id: "note-1".into(),
                opened_at: now,
                duration_ms: 60_000,
                load_ms: 120,
                cpu_ms: 3_000,
                renderer_cpu_ms: 1_200,
                read_bytes: 10,
                write_bytes: 20,
                memory_delta_bytes: 4096,
                renderer_memory_delta_bytes: 2048,
                error: String::new(),
            })
            .unwrap();
        // A short session must stay in totals but not distort the per-minute
        // median (dev HMR reloads create these regularly).
        store
            .record_plugin_panel_metric(&PluginPanelMetricInput {
                plugin_id: "demo.plugin".into(),
                panel_id: "panel".into(),
                note_id: "note-1".into(),
                opened_at: now + 1,
                duration_ms: 500,
                load_ms: 20,
                cpu_ms: 50_000,
                renderer_cpu_ms: 50_000,
                read_bytes: 10,
                write_bytes: 20,
                memory_delta_bytes: 4096,
                renderer_memory_delta_bytes: 2048,
                error: String::new(),
            })
            .unwrap();
        store
            .record_plugin_panel_metric(&PluginPanelMetricInput {
                plugin_id: "demo.plugin".into(),
                panel_id: "short-only".into(),
                note_id: "note-1".into(),
                opened_at: now + 2,
                duration_ms: 400,
                load_ms: 15,
                cpu_ms: 20_000,
                renderer_cpu_ms: 20_000,
                read_bytes: 10,
                write_bytes: 20,
                memory_delta_bytes: 4096,
                renderer_memory_delta_bytes: 2048,
                error: String::new(),
            })
            .unwrap();
        let panels = store
            .plugin_panel_metrics_summary(Some(now - 1), None)
            .unwrap();
        assert_eq!(panels.len(), 2);
        let demo = panels
            .iter()
            .find(|panel| panel.panel_id == "panel")
            .unwrap();
        assert_eq!(demo.sessions, 2);
        assert_eq!(demo.rated_sessions, 1);
        assert_eq!(demo.cpu_per_min_ms, 3_000);
        assert_eq!(demo.renderer_cpu_per_min_ms, 1_200);
        assert_eq!(demo.total_cpu_ms, 53_000);
        let short = panels
            .iter()
            .find(|panel| panel.panel_id == "short-only")
            .unwrap();
        assert_eq!(short.sessions, 1);
        assert_eq!(short.rated_sessions, 0);
        assert_eq!(short.cpu_per_min_ms, 0);
        assert_eq!(short.renderer_cpu_per_min_ms, 0);
        assert_eq!(short.total_cpu_ms, 20_000);
        assert_eq!(store.plugin_panel_metrics_recent(Some(5)).unwrap().len(), 3);

        store.clear_plugin_metrics().unwrap();
        assert!(store.plugin_metrics_recent(None).unwrap().is_empty());
        assert!(store.plugin_panel_metrics_recent(None).unwrap().is_empty());
        let _ = fs::remove_dir_all(root);
    }
}

pub(crate) fn open_index_database(
    index_path: &Path,
    user_path: &Path,
) -> Result<Connection, String> {
    let conn = Connection::open(index_path).map_err(err)?;
    let fts_existed: bool = conn
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'notes_fts')",
            [],
            |row| row.get(0),
        )
        .map_err(err)?;
    conn.execute_batch(
        "
        PRAGMA journal_mode = WAL;
        PRAGMA synchronous = NORMAL;
        PRAGMA busy_timeout = 30000;
        PRAGMA temp_store = MEMORY;

        CREATE TABLE IF NOT EXISTS notes (
          id TEXT PRIMARY KEY,
          path TEXT NOT NULL,
          rel_path TEXT NOT NULL,
          title TEXT NOT NULL,
          up TEXT NOT NULL DEFAULT '',
          date TEXT NOT NULL DEFAULT '',
          published TEXT NOT NULL DEFAULT '',
          domain TEXT NOT NULL DEFAULT '未分类',
          tags TEXT NOT NULL DEFAULT '[]',
          people TEXT NOT NULL DEFAULT '[]',
          events TEXT NOT NULL DEFAULT '[]',
          periods TEXT NOT NULL DEFAULT '[]',
          body TEXT NOT NULL DEFAULT '',
          run_id TEXT NOT NULL DEFAULT '',
          mtime INTEGER NOT NULL DEFAULT 0,
          chars INTEGER NOT NULL DEFAULT 0,
          mtime_ns INTEGER NOT NULL DEFAULT 0,
          size INTEGER NOT NULL DEFAULT 0,
          content_hash TEXT NOT NULL DEFAULT ''
        );

        CREATE TABLE IF NOT EXISTS index_meta (
          key TEXT PRIMARY KEY,
          value TEXT NOT NULL
        );

        CREATE VIRTUAL TABLE IF NOT EXISTS notes_fts USING fts5(
          id UNINDEXED,
          title,
          tokens,
          tokenize = 'unicode61',
          detail = none,
          content = '',
          contentless_delete = 1
        );

        CREATE INDEX IF NOT EXISTS idx_notes_date ON notes(date DESC);
        CREATE UNIQUE INDEX IF NOT EXISTS idx_notes_rel ON notes(rel_path);
        ",
    )
    .map_err(err)?;
    if !fts_existed {
        conn.execute(
            "INSERT INTO index_meta (key, value) VALUES ('fts_schema', ?1)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![FTS_SCHEMA],
        )
        .map_err(err)?;
    }
    ensure_column(&conn, "notes", "published", "TEXT NOT NULL DEFAULT ''")?;
    conn.execute(
        "ATTACH DATABASE ?1 AS user",
        params![user_path.to_string_lossy()],
    )
    .map_err(err)?;
    Ok(conn)
}

fn delete_note_row(tx: &rusqlite::Transaction<'_>, id: &str) -> Result<(), String> {
    let rowid: Option<i64> = tx
        .query_row(
            "SELECT rowid FROM notes WHERE id = ?1",
            params![id],
            |row| row.get(0),
        )
        .optional()
        .map_err(err)?;
    if let Some(rowid) = rowid {
        tx.execute("DELETE FROM notes_fts WHERE rowid = ?1", params![rowid])
            .map_err(err)?;
    }
    tx.execute("DELETE FROM notes WHERE id = ?1", params![id])
        .map_err(err)?;
    Ok(())
}

pub(crate) fn upsert_note(tx: &rusqlite::Transaction<'_>, note: &ParsedNote) -> Result<(), String> {
    let tags = serde_json::to_string(&note.tags).unwrap_or_else(|_| "[]".into());
    let people = serde_json::to_string(&note.people).unwrap_or_else(|_| "[]".into());
    let events = serde_json::to_string(&note.events).unwrap_or_else(|_| "[]".into());
    let periods = serde_json::to_string(&note.periods).unwrap_or_else(|_| "[]".into());

    tx.execute(
        "INSERT INTO notes (id, path, rel_path, title, up, date, published, domain, tags, people, events, periods, body, run_id, mtime, chars, mtime_ns, size, content_hash)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19)
         ON CONFLICT(id) DO UPDATE SET
           path = excluded.path,
           rel_path = excluded.rel_path,
           title = excluded.title,
           up = excluded.up,
           date = excluded.date,
           published = excluded.published,
           domain = excluded.domain,
           tags = excluded.tags,
           people = excluded.people,
           events = excluded.events,
           periods = excluded.periods,
           body = excluded.body,
           run_id = excluded.run_id,
           mtime = excluded.mtime,
           chars = excluded.chars,
           mtime_ns = excluded.mtime_ns,
           size = excluded.size,
           content_hash = excluded.content_hash",
        params![
            note.id,
            note.path,
            note.rel_path,
            note.title,
            note.up,
            note.date,
            note.published,
            note.domain,
            tags,
            people,
            events,
            periods,
            note.body,
            note.run_id,
            note.mtime,
            note.chars as i64,
            note.mtime_ns,
            note.size,
            note.content_hash
        ],
    )
    .map_err(err)?;

    let search_text = format!(
        "{} {} {} {} {} {}",
        note.title,
        note.tags.join(" "),
        note.people.join(" "),
        note.events.join(" "),
        note.periods.join(" "),
        vault::plain_text(&note.body)
    );
    let tokens = tokenize_text(&search_text);
    let rowid: i64 = tx
        .query_row(
            "SELECT rowid FROM notes WHERE id = ?1",
            params![note.id],
            |row| row.get(0),
        )
        .map_err(err)?;
    tx.execute("DELETE FROM notes_fts WHERE rowid = ?1", params![rowid])
        .map_err(err)?;
    tx.execute(
        "INSERT INTO notes_fts (rowid, id, title, tokens) VALUES (?1, ?2, ?3, ?4)",
        params![rowid, note.id, note.title, tokens],
    )
    .map_err(err)?;
    Ok(())
}

fn fts_rowids(conn: &Connection, query: &str) -> Result<Vec<i64>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT rowid FROM main.notes_fts
             WHERE notes_fts MATCH ?1
             ORDER BY bm25(notes_fts)
             LIMIT 40",
        )
        .map_err(err)?;
    let rows = stmt
        .query_map(params![query], |row| row.get::<_, i64>(0))
        .map_err(err)?;
    rows.collect::<Result<Vec<_>, _>>().map_err(err)
}

fn row_to_meta(row: &rusqlite::Row<'_>) -> rusqlite::Result<NoteMeta> {
    let tags: String = row.get("tags")?;
    let people: String = row.get("people")?;
    let events: String = row.get("events")?;
    let periods: String = row.get("periods")?;
    Ok(NoteMeta {
        id: row.get("id")?,
        path: row.get("path")?,
        rel_path: row.get("rel_path")?,
        title: row.get("title")?,
        up: row.get("up")?,
        date: row.get("date")?,
        published: row.get("published")?,
        domain: row.get("domain")?,
        tags: serde_json::from_str(&tags).unwrap_or_default(),
        people: serde_json::from_str(&people).unwrap_or_default(),
        events: serde_json::from_str(&events).unwrap_or_default(),
        periods: serde_json::from_str(&periods).unwrap_or_default(),
        run_id: row.get("run_id")?,
        mtime: row.get("mtime")?,
        chars: row.get::<_, i64>("chars")?.max(0) as usize,
        annotation_count: row.get("annotation_count")?,
        is_new: row.get::<_, i64>("is_new")? != 0,
    })
}

fn row_to_common_page(row: &rusqlite::Row<'_>) -> rusqlite::Result<CommonPage> {
    Ok(CommonPage {
        id: row.get(0)?,
        url: row.get(1)?,
        title: row.get(2)?,
        group_name: row.get(3)?,
        sort_order: row.get(4)?,
        created_at: row.get(5)?,
        updated_at: row.get(6)?,
        last_opened_at: row.get(7)?,
        favicon: row.get(8)?,
    })
}

fn validate_common_page_url(value: &str) -> Result<String, String> {
    let url = value.trim();
    if url.is_empty() {
        return Err("网址不能为空".into());
    }
    if url.chars().count() > 2048 {
        return Err("网址不能超过 2048 个字符".into());
    }
    let parsed = url::Url::parse(url).map_err(|_| "网址格式不正确".to_string())?;
    if !matches!(parsed.scheme(), "http" | "https") || parsed.host_str().is_none() {
        return Err("只支持 http/https 网址".into());
    }
    Ok(url.to_string())
}

fn is_cjk(ch: char) -> bool {
    ('\u{3400}'..='\u{4DBF}').contains(&ch)
        || ('\u{4E00}'..='\u{9FFF}').contains(&ch)
        || ('\u{F900}'..='\u{FAFF}').contains(&ch)
}

/// Dependency-free CJK search tokenizer.
///
/// FTS5's unicode61 treats a whole Chinese sentence as one token, so a query
/// like "养老" never matches "养老金". We index overlapping bigrams instead:
/// "养老金" -> "养老 老金". For Latin text we keep whole lowercased words.
/// This is a deliberately small, offline tokenizer; it trades a little
/// precision for zero dictionary/assets and predictable behavior.
fn tokenize_text(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len() * 2);
    let mut index = 0;
    while index < chars.len() {
        let ch = chars[index];
        if is_cjk(ch) {
            let start = index;
            while index < chars.len() && is_cjk(chars[index]) {
                index += 1;
            }
            let run = &chars[start..index];
            if run.len() == 1 {
                if !out.is_empty() {
                    out.push(' ');
                }
                out.push(run[0]);
            } else {
                for offset in 0..run.len() - 1 {
                    if !out.is_empty() {
                        out.push(' ');
                    }
                    out.push(run[offset]);
                    out.push(run[offset + 1]);
                }
            }
        } else if ch.is_alphanumeric() {
            let start = index;
            while index < chars.len()
                && !is_cjk(chars[index])
                && (chars[index].is_alphanumeric()
                    || chars[index] == '_'
                    || chars[index] == '-'
                    || chars[index] == '.')
            {
                index += 1;
            }
            if !out.is_empty() {
                out.push(' ');
            }
            for lower in chars[start..index]
                .iter()
                .flat_map(|value| value.to_lowercase())
            {
                out.push(lower);
            }
        } else {
            index += 1;
        }
    }
    out
}

fn tokenize_query(query: &str) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for token in tokenize_text(query).split_whitespace() {
        if seen.insert(token.to_string()) {
            out.push(token.to_string());
        }
    }
    out
}

fn err(error: rusqlite::Error) -> String {
    error.to_string()
}

fn lock_err<T>(_: T) -> String {
    "database lock poisoned".to_string()
}

#[cfg(test)]
mod bench {
    use super::*;
    use std::fs;
    use std::path::Path;
    use std::time::Instant;

    fn corpus(root: &Path, count: usize) {
        // Synthetic body with roughly the same Chinese volume as a real note;
        // tests must not depend on a personal file inside sample-vault.
        let base = "养老金与财政支出的关系，需要同时看缴费基数、人口结构和地方转移支付；\
                    单看某一年结余，容易把周期问题误判成制度问题。";
        let body = base.repeat(12);
        for index in 0..count {
            let id = format!("{index:05}");
            let content = format!(
                "---\n标题: 测试笔记 {id}\n作者: 测试UP\n创建日期: 2026-10-01\n\
                 tags:\n- 领域/财经\n- 类型/视频笔记\n- 主题/养老金\n\
                 人物:\n- 测试人物\n事件:\n- 测试事件\n时期:\n- 当代\n---\n\n\
                 # 测试笔记 {id}\n\n## 速览\n\n- 这是第 {id} 条测试判断，养老金与财政。\n\n\
                 ## 正文\n\n### 第 {id} 节\n\n{body}\n\n第 {id} 条唯一内容：养老金与财政。\n"
            );
            fs::write(root.join(format!("note-{id}.md")), content).expect("write note");
        }
    }

    fn percentile(values: &mut [u128], p: usize) -> u128 {
        values.sort_unstable();
        if values.is_empty() {
            return 0;
        }
        let index = ((values.len() - 1) * p) / 100;
        values[index]
    }

    fn time_search(store: &Store, query: &str, iterations: usize) -> (u128, u128, usize) {
        let mut samples = Vec::new();
        let mut hits = 0;
        for _ in 0..iterations {
            let started = Instant::now();
            hits = store.search_notes(query).expect("search").len();
            samples.push(started.elapsed().as_micros());
        }
        (
            percentile(&mut samples, 50),
            percentile(&mut samples, 95),
            hits,
        )
    }

    #[test]
    #[ignore = "run explicitly: cargo test --release bench_index -- --ignored --nocapture"]
    fn bench_index_search() {
        for count in [1_000usize, 10_000] {
            let root =
                std::env::temp_dir().join(format!("yebian-bench-{}-{}", count, std::process::id()));
            let _ = fs::remove_dir_all(&root);
            fs::create_dir_all(&root).expect("create corpus");

            let generate_started = Instant::now();
            corpus(&root, count);
            let generate_ms = generate_started.elapsed().as_millis();

            let db_path = root.join("bench.sqlite");
            let store = Store::open(&db_path).expect("open store");

            let first = store.index_vault(&root, false).expect("first index");
            let second = store.index_vault(&root, false).expect("second index");
            let forced = store.index_vault(&root, true).expect("forced index");

            let (p50, p95, hits) = time_search(&store, "养老金", 30);

            let list_started = Instant::now();
            let notes = store.list_notes().expect("list");
            let list_ms = list_started.elapsed().as_millis();

            let note_id = notes
                .first()
                .map(|note| note.id.clone())
                .unwrap_or_default();
            let open_started = Instant::now();
            let detail = store.get_note(&note_id).expect("get note");
            let open_ms = open_started.elapsed().as_micros();

            let (miss_p50, miss_p95, _) = time_search(&store, "不存在的词组", 10);

            let mut write_samples = Vec::new();
            for _ in 0..100 {
                let started = Instant::now();
                let annotation = store
                    .add_annotation(&note_id, "bench-block", "bench quote", "bench body", "标记")
                    .expect("add annotation");
                write_samples.push(started.elapsed().as_micros());
                store
                    .delete_annotation(&annotation.id)
                    .expect("delete annotation");
            }
            let write_p50 = percentile(&mut write_samples, 50);
            let write_p95 = percentile(&mut write_samples, 95);

            println!(
                "BENCH notes={count} generate_ms={generate_ms} first_index_ms={} second_index_ms={} \
                 second_unchanged={} forced_index_ms={} search_p50_us={p50} search_p95_us={p95} \
                 search_hits={hits} list_ms={list_ms} open_us={open_ms} like_p50_us={miss_p50} \
                 like_p95_us={miss_p95} anno_write_p50_us={write_p50} anno_write_p95_us={write_p95} \
                 body_chars={}",
                first.elapsed_ms,
                second.elapsed_ms,
                second.unchanged,
                forced.elapsed_ms,
                detail.map(|item| item.meta.chars).unwrap_or(0)
            );

            drop(store);
            let _ = fs::remove_dir_all(&root);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn common_pages_round_trip_order_touch_and_delete() {
        let dir =
            std::env::temp_dir().join(format!("yebian-common-{}", uuid::Uuid::new_v4().simple()));
        fs::create_dir_all(&dir).unwrap();
        let store = Store::open(&dir.join("yebian.sqlite")).unwrap();

        let first = store
            .save_common_page(&CommonPageInput {
                id: None,
                url: "https://example.com/docs".into(),
                title: String::new(),
                group_name: String::new(),
                sort_order: Some(20),
            })
            .unwrap();
        assert_eq!(first.title, "example.com");
        assert_eq!(first.group_name, "默认");
        assert_eq!(first.last_opened_at, 0);

        let second = store
            .save_common_page(&CommonPageInput {
                id: None,
                url: "https://example.org".into(),
                title: "资料".into(),
                group_name: "研究".into(),
                sort_order: Some(10),
            })
            .unwrap();

        let listed = store.list_common_pages().unwrap();
        assert_eq!(listed.len(), 2);
        assert_eq!(listed[0].group_name, "研究");

        let touched = store.touch_common_page(&second.id).unwrap().unwrap();
        assert!(touched.last_opened_at > 0);

        let updated = store
            .save_common_page(&CommonPageInput {
                id: Some(second.id.clone()),
                url: "https://example.org/updated".into(),
                title: "资料库".into(),
                group_name: "研究".into(),
                sort_order: Some(5),
            })
            .unwrap();
        assert_eq!(updated.id, second.id);
        assert_eq!(updated.created_at, second.created_at);
        assert_eq!(updated.last_opened_at, touched.last_opened_at);
        assert_eq!(updated.title, "资料库");
        assert_eq!(updated.sort_order, 5);

        assert!(
            store
                .save_common_page(&CommonPageInput {
                    id: None,
                    url: "file:///tmp/private.html".into(),
                    title: "本地文件".into(),
                    group_name: String::new(),
                    sort_order: None,
                })
                .is_err()
        );

        store.delete_common_page(&first.id).unwrap();
        assert_eq!(store.list_common_pages().unwrap().len(), 1);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn relocates_annotations_only_within_their_note() {
        let dir =
            std::env::temp_dir().join(format!("yebian-relocate-{}", uuid::Uuid::new_v4().simple()));
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("note.md"),
            "---\n标题: 标注重定位\n创建日期: 2026-11-07\n---\n\n# 标注重定位\n\n## 正文\n\n这是一段需要重新定位的正文。\n",
        )
        .unwrap();
        let store = Store::open(&dir.join("yebian.sqlite")).unwrap();
        store.index_vault(&dir, false).unwrap();
        let note = store
            .list_notes()
            .unwrap()
            .into_iter()
            .find(|item| item.title == "标注重定位")
            .unwrap();
        let annotation = store
            .add_annotation(
                &note.id,
                "old-block",
                "这是一段需要重新定位的正文。",
                "",
                "标记",
            )
            .unwrap();
        let updated = store
            .relocate_annotations(
                &note.id,
                &[AnnotationRelocation {
                    id: annotation.id.clone(),
                    block_id: "new-block".into(),
                }],
            )
            .unwrap();
        assert_eq!(updated, 1);
        assert_eq!(
            store.list_annotations(&note.id).unwrap()[0].block_id,
            "new-block"
        );
        assert_eq!(
            store
                .relocate_annotations(
                    "some-other-note",
                    &[AnnotationRelocation {
                        id: annotation.id,
                        block_id: "wrong".into()
                    }],
                )
                .unwrap(),
            0
        );
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn annotation_segments_color_and_relocation_round_trip() {
        let dir =
            std::env::temp_dir().join(format!("yebian-segments-{}", uuid::Uuid::new_v4().simple()));
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("note.md"),
            "---
标题: 片段标注
创建日期: 2026-11-10
---

# 片段标注

## 正文

这是一句需要精确标注的正文。
",
        )
        .unwrap();
        let store = Store::open(&dir.join("yebian.sqlite")).unwrap();
        store.index_vault(&dir, false).unwrap();
        let note = store
            .list_notes()
            .unwrap()
            .into_iter()
            .find(|item| item.title == "片段标注")
            .unwrap();
        let segments = vec![AnnotationSegment {
            block_id: "old-block".into(),
            start: 6,
            end: 12,
        }];
        let annotation = store
            .add_annotation_with_segments(
                &note.id,
                "old-block",
                "需要精确标注",
                "区间",
                "存疑",
                segments.clone(),
                "blue",
                "highlighter",
            )
            .unwrap();
        assert_eq!(annotation.segments, segments);
        assert_eq!(annotation.color, "blue");
        assert_eq!(annotation.style, "highlighter");
        let listed = store.list_annotations(&note.id).unwrap();
        assert_eq!(listed[0].segments, segments);
        assert_eq!(listed[0].color, "blue");
        assert_eq!(listed[0].style, "highlighter");
        store
            .relocate_annotations(
                &note.id,
                &[AnnotationRelocation {
                    id: annotation.id,
                    block_id: "new-block".into(),
                }],
            )
            .unwrap();
        let moved = store.list_annotations(&note.id).unwrap();
        assert_eq!(moved[0].segments[0].block_id, "new-block");
        assert_eq!(moved[0].segments[0].start, 6);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn updating_an_annotation_changes_body_and_color() {
        let dir = std::env::temp_dir().join(format!(
            "yebian-anno-update-{}",
            uuid::Uuid::new_v4().simple()
        ));
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("note.md"),
            "---\n标题: 标注更新\n创建日期: 2026-11-29\n---\n\n# 标注更新\n\n## 正文\n\n这句话需要写批注。\n",
        )
        .unwrap();
        let store = Store::open(&dir.join("yebian.sqlite")).unwrap();
        store.index_vault(&dir, false).unwrap();
        let note = store
            .list_notes()
            .unwrap()
            .into_iter()
            .find(|item| item.title == "标注更新")
            .unwrap();
        let annotation = store
            .add_annotation(&note.id, "block", "这句话需要写批注。", "", "标记")
            .unwrap();
        assert!(annotation.body.is_empty());
        assert_eq!(annotation.style, "underline");
        let updated = store
            .update_annotation(&annotation.id, "这是我的批注", "blue", Some("highlighter"))
            .unwrap();
        assert_eq!(updated.body, "这是我的批注");
        assert_eq!(updated.color, "blue");
        assert_eq!(updated.style, "highlighter");
        let listed = store.list_annotations(&note.id).unwrap();
        assert_eq!(listed[0].body, "这是我的批注");
        assert_eq!(listed[0].color, "blue");
        assert_eq!(listed[0].style, "highlighter");
        // Omitting style preserves the stored style, and unknown colors fall
        // back to the default ink instead of leaking into markup classes.
        let kept = store
            .update_annotation(&annotation.id, "只改内容", "neon", None)
            .unwrap();
        assert_eq!(kept.style, "highlighter");
        assert_eq!(kept.color, "gold");
        assert!(store
            .update_annotation("missing", "x", "gold", Some("underline"))
            .is_err());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn hiding_a_note_removes_its_existing_index_row() {
        let dir =
            std::env::temp_dir().join(format!("yebian-hidden-{}", uuid::Uuid::new_v4().simple()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("note.md");
        fs::write(
            &path,
            "---\n标题: 隐藏测试\n创建日期: 2026-11-26\n---\n\n# 隐藏测试\n\n正文。\n",
        )
        .unwrap();
        let store = Store::open(&dir.join("yebian.sqlite")).unwrap();
        store.index_vault(&dir, false).unwrap();
        assert_eq!(store.list_notes().unwrap().len(), 1);

        fs::write(
            &path,
            "---\n隐藏: true\n标题: 隐藏测试\n创建日期: 2026-11-26\n---\n\n# 隐藏测试\n\n正文。\n",
        )
        .unwrap();
        let hidden = store.index_vault(&dir, true).unwrap();
        assert_eq!(hidden.removed, 1);
        assert_eq!(hidden.skipped, 1);
        assert!(store.list_notes().unwrap().is_empty());

        fs::write(
            &path,
            "---\n标题: 隐藏测试\n创建日期: 2026-11-26\n---\n\n# 隐藏测试\n\n正文。\n",
        )
        .unwrap();
        store.index_vault(&dir, true).unwrap();
        assert_eq!(store.list_notes().unwrap().len(), 1);
        let _ = fs::remove_dir_all(dir);
    }
}
