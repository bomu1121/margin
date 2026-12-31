use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use rusqlite::Connection;
use uuid::Uuid;

use super::engine::{MAX_FILE_BYTES, SyncEngine};
use super::transport::MemoryTransport;

struct Device {
    db: PathBuf,
    vault: PathBuf,
    engine: SyncEngine,
}

impl Device {
    fn new(root: &Path, name: &str) -> Self {
        let dir = root.join(name);
        std::fs::create_dir_all(&dir).unwrap();
        let vault = dir.join("vault");
        std::fs::create_dir_all(&vault).unwrap();
        let db = dir.join("yebian.sqlite");
        init_db(&db);
        let engine = SyncEngine::open(&db).unwrap();
        engine
            .configure("http://sync.test", "token", "vault-1")
            .unwrap();
        Self { db, vault, engine }
    }

    fn sync(&self, transport: &MemoryTransport) -> super::engine::SyncReport {
        self.engine.sync_once(transport, &self.vault).unwrap()
    }

    fn annotations(&self) -> Vec<(String, String)> {
        let conn = Connection::open(&self.db).unwrap();
        let mut statement = conn
            .prepare("SELECT id, body FROM annotations ORDER BY id")
            .unwrap();
        let rows = statement
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        rows
    }

    fn chat_threads(&self) -> Vec<(String, String, String)> {
        let conn = Connection::open(&self.db).unwrap();
        let mut statement = conn
            .prepare("SELECT id, title, note_id FROM chat_threads ORDER BY id")
            .unwrap();
        let rows = statement
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        rows
    }

    fn chat_messages(&self) -> Vec<(String, String, String)> {
        let conn = Connection::open(&self.db).unwrap();
        let mut statement = conn
            .prepare("SELECT id, thread_id, content FROM chat_messages ORDER BY id")
            .unwrap();
        let rows = statement
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        rows
    }

    fn facts(&self) -> Vec<(String, String)> {
        let conn = Connection::open(&self.db).unwrap();
        let mut statement = conn
            .prepare("SELECT id, text FROM facts ORDER BY id")
            .unwrap();
        let rows = statement
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        rows
    }

    fn fact_body(&self, id: &str) -> Option<String> {
        let conn = Connection::open(&self.db).unwrap();
        conn.query_row("SELECT text FROM facts WHERE id = ?1", [id], |row| {
            row.get(0)
        })
        .ok()
    }

    fn conflicts(&self) -> Vec<(String, String, String)> {
        let conn = Connection::open(&self.db).unwrap();
        let mut statement = conn
            .prepare(
                "SELECT entity, local_json, remote_json FROM sync_conflicts ORDER BY created_at",
            )
            .unwrap();
        let rows = statement
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        rows
    }

    fn setting(&self, key: &str) -> Option<String> {
        let conn = Connection::open(&self.db).unwrap();
        conn.query_row("SELECT value FROM settings WHERE key = ?1", [key], |row| {
            row.get(0)
        })
        .ok()
    }

    fn subscription(&self, id: &str) -> Option<(String, String)> {
        let conn = Connection::open(&self.db).unwrap();
        conn.query_row(
            "SELECT vault_path, name FROM production_subscriptions WHERE id = ?1",
            [id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .ok()
    }
}

fn init_db(path: &Path) {
    let conn = Connection::open(path).unwrap();
    conn.execute_batch(
        "
        PRAGMA journal_mode = WAL;
        CREATE TABLE annotations (
          id TEXT PRIMARY KEY,
          note_id TEXT NOT NULL,
          block_id TEXT NOT NULL,
          quote TEXT NOT NULL,
          body TEXT NOT NULL DEFAULT '',
          kind TEXT NOT NULL DEFAULT '标记',
          created_at INTEGER NOT NULL
        );
        CREATE TABLE chat_threads (
          id TEXT PRIMARY KEY,
          title TEXT NOT NULL DEFAULT '',
          note_id TEXT NOT NULL DEFAULT '',
          scope TEXT NOT NULL DEFAULT 'library',
          created_at INTEGER NOT NULL,
          updated_at INTEGER NOT NULL
        );
        CREATE TABLE chat_messages (
          id TEXT PRIMARY KEY,
          thread_id TEXT NOT NULL,
          role TEXT NOT NULL,
          content TEXT NOT NULL,
          citations TEXT NOT NULL DEFAULT '[]',
          trace TEXT NOT NULL DEFAULT '[]',
          created_at INTEGER NOT NULL
        );
        CREATE TABLE settings (key TEXT PRIMARY KEY, value TEXT NOT NULL);
        CREATE TABLE facts (
          id TEXT PRIMARY KEY,
          text TEXT NOT NULL,
          normalized TEXT NOT NULL UNIQUE,
          status TEXT NOT NULL DEFAULT 'candidate',
          queries_json TEXT NOT NULL DEFAULT '[]',
          created_at INTEGER NOT NULL,
          updated_at INTEGER NOT NULL,
          last_checked_at INTEGER NOT NULL DEFAULT 0
        );
        CREATE TABLE production_subscriptions (
          id TEXT PRIMARY KEY,
          vault_path TEXT NOT NULL,
          mid INTEGER NOT NULL,
          name TEXT NOT NULL,
          enabled INTEGER NOT NULL DEFAULT 1,
          interval_minutes INTEGER NOT NULL DEFAULT 30,
          template_id TEXT NOT NULL DEFAULT '',
          prompt TEXT NOT NULL DEFAULT '',
          filters_json TEXT NOT NULL DEFAULT '{}',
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
        CREATE TABLE weekpane_reports (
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
        ",
    )
    .unwrap();
}

fn add_annotation(db: &Path, id: &str, body: &str) {
    let conn = Connection::open(db).unwrap();
    conn.execute(
        "INSERT INTO annotations(id, note_id, block_id, quote, body, kind, created_at)
         VALUES (?1, 'note-1', 'block-1', 'quote', ?2, '标记', 1)",
        rusqlite::params![id, body],
    )
    .unwrap();
}

fn add_chat_thread(db: &Path, id: &str, title: &str, updated_at: i64) {
    let conn = Connection::open(db).unwrap();
    conn.execute(
        "INSERT INTO chat_threads(id, title, note_id, scope, created_at, updated_at)
         VALUES (?1, ?2, 'note-1', 'library', ?3, ?3)",
        rusqlite::params![id, title, updated_at],
    )
    .unwrap();
}

fn add_chat_message(db: &Path, id: &str, thread_id: &str, content: &str, created_at: i64) {
    let conn = Connection::open(db).unwrap();
    conn.execute(
        "INSERT INTO chat_messages(id, thread_id, role, content, citations, trace, created_at)
         VALUES (?1, ?2, 'user', ?3, '[]', '[]', ?4)",
        rusqlite::params![id, thread_id, content, created_at],
    )
    .unwrap();
}

fn delete_chat_thread(db: &Path, id: &str) {
    let conn = Connection::open(db).unwrap();
    conn.execute("DELETE FROM chat_messages WHERE thread_id = ?1", [id])
        .unwrap();
    conn.execute("DELETE FROM chat_threads WHERE id = ?1", [id])
        .unwrap();
}

fn update_annotation(db: &Path, id: &str, body: &str) {
    let conn = Connection::open(db).unwrap();
    conn.execute(
        "UPDATE annotations SET body = ?1 WHERE id = ?2",
        rusqlite::params![body, id],
    )
    .unwrap();
}

fn delete_annotation(db: &Path, id: &str) {
    let conn = Connection::open(db).unwrap();
    conn.execute("DELETE FROM annotations WHERE id = ?1", [id])
        .unwrap();
}

fn set_setting(db: &Path, key: &str, value: &str) {
    let conn = Connection::open(db).unwrap();
    conn.execute(
        "INSERT INTO settings(key, value) VALUES (?1, ?2)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        rusqlite::params![key, value],
    )
    .unwrap();
}

fn add_fact(db: &Path, id: &str, text: &str, normalized: &str, updated_at: i64) {
    let conn = Connection::open(db).unwrap();
    conn.execute(
        "INSERT INTO facts(id, text, normalized, status, queries_json, created_at, updated_at, last_checked_at)
         VALUES (?1, ?2, ?3, 'candidate', '[]', ?4, ?4, 0)",
        rusqlite::params![id, text, normalized, updated_at],
    )
    .unwrap();
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis() as i64
}

fn set_mtime(path: &Path, ms: i64) {
    use std::fs::FileTimes;
    let modified = UNIX_EPOCH + Duration::from_millis(ms.max(0) as u64);
    let file = std::fs::OpenOptions::new().write(true).open(path).unwrap();
    file.set_times(FileTimes::new().set_modified(modified))
        .unwrap();
}

fn conflict_files(vault: &Path) -> Vec<(String, String)> {
    let root = vault.join(".yebian").join("conflicts");
    let mut out = Vec::new();
    for entry in walkdir::WalkDir::new(&root)
        .into_iter()
        .filter_map(Result::ok)
    {
        if !entry.file_type().is_file() {
            continue;
        }
        let rel = entry
            .path()
            .strip_prefix(&root)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        let content = std::fs::read_to_string(entry.path()).unwrap();
        out.push((rel, content));
    }
    out
}

fn temp_root(label: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("yebian-sync-{label}-{}", Uuid::new_v4()));
    std::fs::create_dir_all(&root).unwrap();
    root
}

#[test]
fn records_converge_after_offline_edits_on_both_sides() {
    let root = temp_root("records");
    let a = Device::new(&root, "a");
    let b = Device::new(&root, "b");
    let transport = MemoryTransport::new();

    add_annotation(&a.db, "a1", "A original");
    a.sync(&transport);
    b.sync(&transport);
    assert_eq!(b.annotations(), vec![("a1".into(), "A original".into())]);

    // Independent adds while offline.
    add_annotation(&a.db, "a2", "from A");
    add_annotation(&b.db, "a3", "from B");
    a.sync(&transport);
    b.sync(&transport);
    a.sync(&transport);
    assert_eq!(a.annotations().len(), 3);
    assert_eq!(a.annotations(), b.annotations());

    // The same row edited on both sides: no manual step, one deterministic win.
    update_annotation(&a.db, "a1", "A edit");
    update_annotation(&b.db, "a1", "B edit");
    a.sync(&transport);
    b.sync(&transport);
    a.sync(&transport);
    b.sync(&transport);
    assert_eq!(a.annotations(), b.annotations());
    let winner = &a.annotations()[0].1;
    assert!(
        winner == "A edit" || winner == "B edit",
        "unexpected winner {winner}"
    );

    // Delete on one side, edit on the other: converge without losing the row.
    delete_annotation(&a.db, "a2");
    update_annotation(&b.db, "a2", "B kept editing");
    a.sync(&transport);
    b.sync(&transport);
    a.sync(&transport);
    b.sync(&transport);
    assert_eq!(a.annotations(), b.annotations());
}

#[test]
fn chat_threads_and_messages_converge_and_delete() {
    let root = temp_root("chat");
    let a = Device::new(&root, "a");
    let b = Device::new(&root, "b");
    let transport = MemoryTransport::new();

    add_chat_thread(&a.db, "t1", "你好", 10);
    add_chat_message(&a.db, "m1", "t1", "第一篇问", 11);
    add_chat_message(&a.db, "m2", "t1", "第一篇答", 12);
    a.sync(&transport);
    b.sync(&transport);
    assert_eq!(a.chat_threads(), b.chat_threads());
    assert_eq!(a.chat_messages(), b.chat_messages());

    // A message appended on the other device is additive, not a conflict.
    add_chat_message(&b.db, "m3", "t1", "第二篇问", 13);
    b.sync(&transport);
    a.sync(&transport);
    assert_eq!(a.chat_threads(), b.chat_threads());
    assert_eq!(a.chat_messages(), b.chat_messages());

    // Deleting the thread must delete its messages on both devices; shadow
    // tombstones keep the next pull from resurrecting them.
    delete_chat_thread(&a.db, "t1");
    a.sync(&transport);
    b.sync(&transport);
    assert!(a.chat_threads().is_empty(), "local thread should be gone");
    assert!(
        a.chat_messages().is_empty(),
        "local messages should be gone"
    );
    assert!(b.chat_threads().is_empty(), "remote thread should be gone");
    assert!(
        b.chat_messages().is_empty(),
        "remote messages should be gone"
    );
}

#[test]
fn settings_use_lww_and_secrets_stay_local() {
    let root = temp_root("settings");
    let a = Device::new(&root, "a");
    let b = Device::new(&root, "b");
    let transport = MemoryTransport::new();

    set_setting(&a.db, "production.retries", "3");
    set_setting(&a.db, "production.ai.api_key.deepseek", "sk-secret");
    set_setting(&a.db, "vault_path", "D:/somewhere");
    a.sync(&transport);
    b.sync(&transport);
    assert_eq!(b.setting("production.retries").as_deref(), Some("3"));
    assert_eq!(b.setting("production.ai.api_key.deepseek"), None);
    assert_eq!(b.setting("vault_path"), None);

    set_setting(&b.db, "production.retries", "9");
    b.sync(&transport);
    a.sync(&transport);
    assert_eq!(a.setting("production.retries").as_deref(), Some("9"));
}

#[test]
fn device_local_setting_shadow_does_not_delete_other_devices_value() {
    let root = temp_root("device-setting");
    let a = Device::new(&root, "a");
    let b = Device::new(&root, "b");
    let transport = MemoryTransport::new();

    // The ffmpeg path used to be synced. A stale shadow row on one device must
    // not become a delete op after the key is reclassified as device-local.
    set_setting(&a.db, "production.ffmpeg_path", "Z:/broken/ffmpeg.exe");
    set_setting(&b.db, "production.ffmpeg_path", "C:/working/ffmpeg.exe");
    {
        let conn = Connection::open(&a.db).unwrap();
        conn.execute(
            "INSERT OR REPLACE INTO sync_shadow(entity, pk, row_hash, hlc, deleted)
             VALUES ('table:settings', 'production.ffmpeg_path', 'stale-hash', '0', 0)",
            [],
        )
        .unwrap();
    }
    a.sync(&transport);
    b.sync(&transport);

    assert_eq!(
        a.setting("production.ffmpeg_path").as_deref(),
        Some("Z:/broken/ffmpeg.exe")
    );
    assert_eq!(
        b.setting("production.ffmpeg_path").as_deref(),
        Some("C:/working/ffmpeg.exe")
    );
    assert!(
        b.conflicts().is_empty(),
        "device-local setting must not create a conflict"
    );
}

#[test]
fn opening_sync_removes_stale_device_local_shadow_rows() {
    let root = temp_root("shadow-cleanup");
    let device = Device::new(&root, "a");
    {
        let conn = Connection::open(&device.db).unwrap();
        conn.execute(
            "INSERT OR REPLACE INTO sync_shadow(entity, pk, row_hash, hlc, deleted)
             VALUES ('table:settings', 'production.ffmpeg_path', 'stale', '0', 0)",
            [],
        )
        .unwrap();
    }
    drop(device.engine);
    let _reopened = SyncEngine::open(&device.db).unwrap();
    let conn = Connection::open(&device.db).unwrap();
    let count: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM sync_shadow WHERE entity = 'table:settings' AND pk = 'production.ffmpeg_path'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(count, 0);
}

#[test]
fn files_and_deletes_converge() {
    let root = temp_root("files");
    let a = Device::new(&root, "a");
    let b = Device::new(&root, "b");
    let transport = MemoryTransport::new();

    std::fs::create_dir_all(a.vault.join("notes")).unwrap();
    std::fs::write(a.vault.join("notes/one.md"), "# one\n\nfirst").unwrap();
    a.sync(&transport);
    b.sync(&transport);
    assert_eq!(
        std::fs::read_to_string(b.vault.join("notes/one.md")).unwrap(),
        "# one\n\nfirst"
    );

    // Concurrent edits of the same path: both sides end on the same bytes and
    // the losing version is kept in sync_conflicts, not silently dropped.
    std::fs::write(a.vault.join("notes/one.md"), "# one\n\nA version").unwrap();
    std::fs::write(b.vault.join("notes/one.md"), "# one\n\nB version").unwrap();
    a.sync(&transport);
    b.sync(&transport);
    a.sync(&transport);
    b.sync(&transport);
    let left = std::fs::read_to_string(a.vault.join("notes/one.md")).unwrap();
    let right = std::fs::read_to_string(b.vault.join("notes/one.md")).unwrap();
    assert_eq!(left, right);

    std::fs::remove_file(a.vault.join("notes/one.md")).unwrap();
    a.sync(&transport);
    b.sync(&transport);
    assert!(!b.vault.join("notes/one.md").exists());
}

#[test]
fn device_identity_and_cursor_survive_reopen() {
    let root = temp_root("reopen");
    let a = Device::new(&root, "a");
    let before = a.engine.state().unwrap();
    drop(a.engine);
    let reopened = SyncEngine::open(&a.db).unwrap();
    let after = reopened.state().unwrap();
    assert_eq!(before.device_id, after.device_id);
    assert!(!after.device_id.is_empty());
}

#[test]
fn configuring_twice_keeps_one_vault() {
    let root = temp_root("configure");
    let device = Device::new(&root, "a");
    device
        .engine
        .configure("http://one.test/", "t1", "v1")
        .unwrap();
    device
        .engine
        .configure("http://two.test", "t2", "v2")
        .unwrap();
    let state = device.engine.state().unwrap();
    assert_eq!(state.server_url, "http://two.test");
    assert_eq!(state.vault_id, "v2");
}

#[test]
fn two_devices_converge_over_real_http() {
    use std::sync::Arc;

    use super::transport::HttpTransport;
    use yebian_sync_server::{AppState, ServerStore};

    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .unwrap();
    let server_root = temp_root("http-server");
    let store = Arc::new(
        ServerStore::open(
            &server_root.join("server.sqlite"),
            &server_root.join("blobs"),
        )
        .unwrap(),
    );
    let (vault_id, token) = store.create_vault("test").unwrap();
    let listener =
        runtime.block_on(async { tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap() });
    let address = listener.local_addr().unwrap();
    runtime.spawn(async move {
        let state = AppState {
            store,
            admin_token: String::new(),
            public_url: String::new(),
            relay: std::sync::Arc::new(
                yebian_sync_server::groupferry_relay::GroupFerryRelay::default(),
            ),
        };
        let _ = axum::serve(listener, yebian_sync_server::router(state)).await;
    });

    let base = format!("http://{address}");
    let root = temp_root("http-clients");
    let a = Device::new(&root, "a");
    let b = Device::new(&root, "b");
    a.engine.configure(&base, &token, &vault_id).unwrap();
    b.engine.configure(&base, &token, &vault_id).unwrap();
    let transport_a = HttpTransport::new(&base, &token).unwrap();
    let transport_b = HttpTransport::new(&base, &token).unwrap();

    add_annotation(&a.db, "h1", "over http");
    a.engine.sync_once(&transport_a, &a.vault).unwrap();
    b.engine.sync_once(&transport_b, &b.vault).unwrap();
    assert_eq!(
        b.annotations(),
        vec![("h1".to_string(), "over http".to_string())]
    );

    std::fs::write(a.vault.join("http.md"), "# http\n").unwrap();
    a.engine.sync_once(&transport_a, &a.vault).unwrap();
    b.engine.sync_once(&transport_b, &b.vault).unwrap();
    assert_eq!(
        std::fs::read_to_string(b.vault.join("http.md")).unwrap(),
        "# http\n"
    );

    // Folders and images travel as real blobs/ops over HTTP too.
    let png = b"\x89PNG\r\n\x1a\nhttp-image";
    std::fs::create_dir_all(a.vault.join("空目录")).unwrap();
    std::fs::create_dir_all(a.vault.join("相册")).unwrap();
    std::fs::write(a.vault.join("相册/pic.png"), png).unwrap();
    a.engine.sync_once(&transport_a, &a.vault).unwrap();
    b.engine.sync_once(&transport_b, &b.vault).unwrap();
    assert!(b.vault.join("空目录").is_dir());
    assert_eq!(std::fs::read(b.vault.join("相册/pic.png")).unwrap(), png);

    std::fs::remove_file(b.vault.join("相册/pic.png")).unwrap();
    std::fs::remove_dir(b.vault.join("相册")).unwrap();
    std::fs::remove_dir(b.vault.join("空目录")).unwrap();
    b.engine.sync_once(&transport_b, &b.vault).unwrap();
    a.engine.sync_once(&transport_a, &a.vault).unwrap();
    assert!(!a.vault.join("相册/pic.png").exists());
    assert!(!a.vault.join("相册").exists());
    assert!(!a.vault.join("空目录").exists());
}

#[test]
fn local_writes_bump_the_dirty_counter() {
    let root = temp_root("dirty");
    let a = Device::new(&root, "a");
    let before = a.engine.dirty_seq().unwrap();
    add_annotation(&a.db, "d1", "auto sync trigger");
    let after = a.engine.dirty_seq().unwrap();
    assert!(
        after > before,
        "expected a trigger bump: {before} -> {after}"
    );

    set_setting(&a.db, "production.retries", "4");
    let after_setting = a.engine.dirty_seq().unwrap();
    assert!(after_setting > after, "settings writes should also bump");
}

#[test]
fn first_sync_keeps_newer_local_row_and_archives_remote() {
    let root = temp_root("first-local-newer");
    let a = Device::new(&root, "a");
    let b = Device::new(&root, "b");
    let transport = MemoryTransport::new();

    add_fact(&a.db, "f1", "from A", "norm-a", 1_000);
    a.sync(&transport);

    add_fact(&b.db, "f1", "from B", "norm-b", 2_000);
    let report = b.sync(&transport);
    assert_eq!(report.conflicts, 1);
    assert_eq!(b.fact_body("f1").as_deref(), Some("from B"));
    let conflicts = b.conflicts();
    assert_eq!(conflicts.len(), 1);
    assert!(
        conflicts[0].1.contains("from B"),
        "local version should be archived"
    );
    assert!(
        conflicts[0].2.contains("from A"),
        "remote version should be archived"
    );

    // The same conflict must not be recorded again on the next cycle.
    b.sync(&transport);
    assert_eq!(b.conflicts().len(), 1);

    a.sync(&transport);
    assert_eq!(a.fact_body("f1").as_deref(), Some("from B"));
}

#[test]
fn first_sync_takes_newer_server_row_and_archives_local() {
    let root = temp_root("first-remote-newer");
    let a = Device::new(&root, "a");
    let b = Device::new(&root, "b");
    let transport = MemoryTransport::new();

    add_fact(&a.db, "f1", "from A", "norm-a", 2_000);
    a.sync(&transport);

    add_fact(&b.db, "f1", "from B", "norm-b", 1_000);
    let report = b.sync(&transport);
    assert_eq!(report.conflicts, 1);
    assert_eq!(b.fact_body("f1").as_deref(), Some("from A"));
    let conflicts = b.conflicts();
    assert!(conflicts[0].1.contains("from B"));
    assert!(conflicts[0].2.contains("from A"));

    b.sync(&transport);
    assert_eq!(b.conflicts().len(), 1);
}

#[test]
fn first_sync_unions_rows_and_files_from_both_sides() {
    let root = temp_root("first-union");
    let a = Device::new(&root, "a");
    let b = Device::new(&root, "b");
    let transport = MemoryTransport::new();

    add_fact(&a.db, "f1", "from A", "norm-a", 1_000);
    std::fs::write(a.vault.join("a.md"), "# from A\n").unwrap();
    a.sync(&transport);

    add_fact(&b.db, "f2", "from B", "norm-b", 1_000);
    std::fs::write(b.vault.join("b.md"), "# from B\n").unwrap();
    let report = b.sync(&transport);
    assert_eq!(report.conflicts, 0);

    assert_eq!(
        b.facts(),
        vec![
            ("f1".into(), "from A".into()),
            ("f2".into(), "from B".into())
        ]
    );
    assert_eq!(
        std::fs::read_to_string(b.vault.join("a.md")).unwrap(),
        "# from A\n"
    );
    assert_eq!(
        std::fs::read_to_string(b.vault.join("b.md")).unwrap(),
        "# from B\n"
    );

    a.sync(&transport);
    assert_eq!(a.facts(), b.facts());
    assert_eq!(
        std::fs::read_to_string(a.vault.join("b.md")).unwrap(),
        "# from B\n"
    );
}

#[test]
fn first_sync_file_conflicts_keep_the_newer_mtime_and_archive_the_loser() {
    let root = temp_root("first-file");
    let a = Device::new(&root, "a");
    let transport = MemoryTransport::new();

    std::fs::create_dir_all(a.vault.join("notes")).unwrap();
    std::fs::write(a.vault.join("notes/x.md"), "A version").unwrap();
    a.sync(&transport);

    // The local file is newer than the remote op: keep it and archive the
    // remote bytes under .yebian/conflicts/.
    let b = Device::new(&root, "b");
    std::fs::create_dir_all(b.vault.join("notes")).unwrap();
    std::fs::write(b.vault.join("notes/x.md"), "B version").unwrap();
    set_mtime(&b.vault.join("notes/x.md"), now_ms() + 60_000);
    let report = b.sync(&transport);
    assert_eq!(report.conflicts, 1);
    assert_eq!(
        std::fs::read_to_string(b.vault.join("notes/x.md")).unwrap(),
        "B version"
    );
    assert!(
        conflict_files(&b.vault)
            .iter()
            .any(|(rel, content)| rel.ends_with("notes/x.md") && content == "A version")
    );

    a.sync(&transport);
    assert_eq!(
        std::fs::read_to_string(a.vault.join("notes/x.md")).unwrap(),
        "B version"
    );

    // A fresh device with an older local file loses to the server version; its
    // own bytes are preserved in .yebian/conflicts/.
    std::fs::write(a.vault.join("notes/y.md"), "A second").unwrap();
    a.sync(&transport);
    let c = Device::new(&root, "c");
    std::fs::create_dir_all(c.vault.join("notes")).unwrap();
    std::fs::write(c.vault.join("notes/y.md"), "C second").unwrap();
    set_mtime(&c.vault.join("notes/y.md"), now_ms() - 600_000);
    let report = c.sync(&transport);
    assert_eq!(report.conflicts, 1);
    assert_eq!(
        std::fs::read_to_string(c.vault.join("notes/y.md")).unwrap(),
        "A second"
    );
    assert!(
        conflict_files(&c.vault)
            .iter()
            .any(|(rel, content)| rel.ends_with("notes/y.md") && content == "C second")
    );
}

#[test]
fn empty_token_on_save_keeps_the_stored_one() {
    let root = temp_root("token");
    let device = Device::new(&root, "a");
    device
        .engine
        .configure("http://new.test", "", "vault-1")
        .unwrap();
    let (url, token) = device.engine.credentials().unwrap();
    assert_eq!(url, "http://new.test");
    assert_eq!(token, "token");
}

fn add_subscription(db: &Path, vault: &Path, id: &str, name: &str) {
    let conn = Connection::open(db).unwrap();
    let path = vault.to_string_lossy().to_string();
    conn.execute(
        "INSERT INTO production_subscriptions(id, vault_path, mid, name, created_at, updated_at)
         VALUES (?1, ?2, 100, ?3, 1, 1)",
        rusqlite::params![id, path, name],
    )
    .unwrap();
}

#[test]
fn vault_scoped_rows_do_not_loop_on_every_sync() {
    let root = temp_root("vault-scoped");
    let a = Device::new(&root, "a");
    let b = Device::new(&root, "b");
    let transport = MemoryTransport::new();

    add_subscription(&a.db, &a.vault, "sub-1", "UP one");
    a.sync(&transport);
    b.sync(&transport);

    let row = b.subscription("sub-1").expect("subscription should sync");
    assert_eq!(row.0, b.vault.to_string_lossy());
    assert_eq!(row.1, "UP one");

    let report = b.sync(&transport);
    assert_eq!(report.pushed, 0, "second sync re-pushed: {report:?}");
    assert_eq!(report.conflicts, 0, "second sync conflicted: {report:?}");
    let report = a.sync(&transport);
    assert_eq!(report.pushed, 0, "A re-pushed: {report:?}");
    assert_eq!(report.conflicts, 0, "A conflicted: {report:?}");
    assert!(a.conflicts().is_empty());
    assert!(b.conflicts().is_empty());
}

#[test]
fn images_sync_in_attachments_and_whiteboard_and_delete() {
    let root = temp_root("images");
    let a = Device::new(&root, "a");
    let b = Device::new(&root, "b");
    let transport = MemoryTransport::new();

    std::fs::create_dir_all(a.vault.join("Attachments")).unwrap();
    std::fs::create_dir_all(a.vault.join("whiteboard/assets")).unwrap();
    let png = b"\x89PNG\r\n\x1a\nfirst-image";
    std::fs::write(a.vault.join("Attachments/photo.png"), png).unwrap();
    let svg = b"<svg xmlns=\"http://www.w3.org/2000/svg\"><rect width=\"1\" height=\"1\"/></svg>";
    std::fs::write(a.vault.join("whiteboard/assets/logo.svg"), svg).unwrap();
    // Unsupported and hidden files stay local.
    std::fs::write(a.vault.join("Attachments/paper.pdf"), b"%PDF-1.7").unwrap();
    std::fs::write(a.vault.join("Attachments/.secret.png"), b"hidden").unwrap();
    std::fs::create_dir_all(a.vault.join(".hidden")).unwrap();
    std::fs::write(a.vault.join(".hidden/private.png"), b"hidden").unwrap();

    a.sync(&transport);
    b.sync(&transport);
    assert_eq!(
        std::fs::read(b.vault.join("Attachments/photo.png")).unwrap(),
        png
    );
    assert_eq!(
        std::fs::read(b.vault.join("whiteboard/assets/logo.svg")).unwrap(),
        svg
    );
    assert!(!b.vault.join("Attachments/paper.pdf").exists());
    assert!(!b.vault.join("Attachments/.secret.png").exists());
    assert!(!b.vault.join(".hidden/private.png").exists());

    let updated = b"\x89PNG\r\n\x1a\nsecond-image";
    std::fs::write(a.vault.join("Attachments/photo.png"), updated).unwrap();
    a.sync(&transport);
    b.sync(&transport);
    assert_eq!(
        std::fs::read(b.vault.join("Attachments/photo.png")).unwrap(),
        updated
    );

    std::fs::remove_file(b.vault.join("whiteboard/assets/logo.svg")).unwrap();
    b.sync(&transport);
    a.sync(&transport);
    assert!(!a.vault.join("whiteboard/assets/logo.svg").exists());

    std::fs::remove_file(a.vault.join("Attachments/photo.png")).unwrap();
    a.sync(&transport);
    b.sync(&transport);
    assert!(!b.vault.join("Attachments/photo.png").exists());
    assert_eq!(a.conflicts().len(), 0);
    assert_eq!(b.conflicts().len(), 0);
}

#[test]
fn vibefather_note_images_inside_the_vault_sync_with_their_notes() {
    let root = temp_root("vibefather-media");
    let a = Device::new(&root, "a");
    let b = Device::new(&root, "b");
    let transport = MemoryTransport::new();

    let note_dir = a.vault.join("VibeFather学习/教程/01-基础与思维");
    let media_dir = a.vault.join("VibeFather学习/媒体");
    std::fs::create_dir_all(&note_dir).unwrap();
    std::fs::create_dir_all(&media_dir).unwrap();
    let webp = b"RIFF\x1c\x00\x00\x00WEBPVP8 ";
    std::fs::write(media_dir.join("compare-zh-v3.webp"), webp).unwrap();
    let note = "![对比图](../../媒体/compare-zh-v3.webp)\n";
    std::fs::write(note_dir.join("01 什么是 Vibe Coding-.md"), note).unwrap();

    a.sync(&transport);
    b.sync(&transport);
    assert_eq!(
        std::fs::read(b.vault.join("VibeFather学习/媒体/compare-zh-v3.webp")).unwrap(),
        webp
    );
    assert_eq!(
        std::fs::read_to_string(
            b.vault
                .join("VibeFather学习/教程/01-基础与思维/01 什么是 Vibe Coding-.md")
        )
        .unwrap(),
        note
    );
    assert_eq!(a.conflicts().len(), 0);
    assert_eq!(b.conflicts().len(), 0);
}

#[test]
fn directories_sync_create_rename_move_and_delete() {
    let root = temp_root("dirs");
    let a = Device::new(&root, "a");
    let b = Device::new(&root, "b");
    let transport = MemoryTransport::new();

    std::fs::create_dir_all(a.vault.join("空目录")).unwrap();
    std::fs::create_dir_all(a.vault.join("项目/子目录")).unwrap();
    std::fs::write(a.vault.join("项目/子目录/note.md"), "# moved note\n").unwrap();
    a.sync(&transport);
    b.sync(&transport);
    assert!(b.vault.join("空目录").is_dir());
    assert!(b.vault.join("项目/子目录").is_dir());
    assert_eq!(
        std::fs::read_to_string(b.vault.join("项目/子目录/note.md")).unwrap(),
        "# moved note\n"
    );

    std::fs::rename(a.vault.join("空目录"), a.vault.join("改名目录")).unwrap();
    a.sync(&transport);
    b.sync(&transport);
    assert!(!b.vault.join("空目录").exists());
    assert!(b.vault.join("改名目录").is_dir());

    std::fs::create_dir_all(a.vault.join("归档")).unwrap();
    std::fs::rename(a.vault.join("项目/子目录"), a.vault.join("归档/子目录")).unwrap();
    a.sync(&transport);
    b.sync(&transport);
    assert!(b.vault.join("项目").is_dir());
    assert!(!b.vault.join("项目/子目录").exists());
    assert_eq!(
        std::fs::read_to_string(b.vault.join("归档/子目录/note.md")).unwrap(),
        "# moved note\n"
    );

    std::fs::remove_dir_all(a.vault.join("归档")).unwrap();
    a.sync(&transport);
    b.sync(&transport);
    assert!(!b.vault.join("归档").exists());
    assert!(!b.vault.join("归档/子目录").exists());
    assert_eq!(a.conflicts().len(), 0);
    assert_eq!(b.conflicts().len(), 0);

    assert_eq!(a.sync(&transport).pushed, 0);
    assert_eq!(b.sync(&transport).pushed, 0);
}

#[test]
fn deleting_and_recreating_a_note_at_the_same_path_converges() {
    let root = temp_root("recreate");
    let a = Device::new(&root, "a");
    let b = Device::new(&root, "b");
    let transport = MemoryTransport::new();

    std::fs::write(a.vault.join("note.md"), "# v1\n").unwrap();
    a.sync(&transport);
    b.sync(&transport);
    std::fs::remove_file(a.vault.join("note.md")).unwrap();
    a.sync(&transport);
    b.sync(&transport);
    assert!(!b.vault.join("note.md").exists());

    std::fs::write(a.vault.join("note.md"), "# v2\n").unwrap();
    a.sync(&transport);
    b.sync(&transport);
    assert_eq!(
        std::fs::read_to_string(b.vault.join("note.md")).unwrap(),
        "# v2\n"
    );

    // Delete and recreate between two syncs: the final bytes win, no delete op
    // for the path may overwrite the freshly recreated note on the peer.
    std::fs::remove_file(b.vault.join("note.md")).unwrap();
    std::fs::write(b.vault.join("note.md"), "# v3\n").unwrap();
    b.sync(&transport);
    a.sync(&transport);
    assert_eq!(
        std::fs::read_to_string(a.vault.join("note.md")).unwrap(),
        "# v3\n"
    );
}

#[test]
fn over_limit_file_is_not_mistaken_for_a_deletion() {
    let root = temp_root("over-limit");
    let a = Device::new(&root, "a");
    let b = Device::new(&root, "b");
    let transport = MemoryTransport::new();

    std::fs::write(a.vault.join("big.md"), "# small\n").unwrap();
    a.sync(&transport);
    b.sync(&transport);

    let oversized = std::fs::OpenOptions::new()
        .write(true)
        .open(a.vault.join("big.md"))
        .unwrap();
    oversized.set_len(MAX_FILE_BYTES + 1).unwrap();
    drop(oversized);

    let report = a.sync(&transport);
    assert_eq!(report.pushed, 0, "oversized file must not emit a delete");
    b.sync(&transport);
    assert_eq!(
        std::fs::read_to_string(b.vault.join("big.md")).unwrap(),
        "# small\n"
    );

    // Once the user actually deletes it, the deletion still propagates.
    std::fs::remove_file(a.vault.join("big.md")).unwrap();
    a.sync(&transport);
    b.sync(&transport);
    assert!(!b.vault.join("big.md").exists());
}

#[test]
fn configure_resets_sync_state_only_when_the_target_changes() {
    let root = temp_root("configure-reset");
    let device = Device::new(&root, "a");
    let transport = MemoryTransport::new();
    std::fs::write(device.vault.join("a.md"), "# a\n").unwrap();
    device.sync(&transport);

    let before = device.engine.state().unwrap();
    let device_id = before.device_id.clone();
    assert!(before.cursor > 0);
    assert!(before.known_entities > 0);
    assert!(before.last_sync_at > 0);

    // Changing only the token (or trailing slash) keeps the merged state.
    device
        .engine
        .configure("http://sync.test/", "token-2", "vault-1")
        .unwrap();
    let after_token = device.engine.state().unwrap();
    assert_eq!(after_token.device_id, device_id);
    assert_eq!(after_token.cursor, before.cursor);
    assert_eq!(after_token.known_entities, before.known_entities);
    assert_eq!(after_token.last_sync_at, before.last_sync_at);
    assert_eq!(device.engine.credentials().unwrap().1, "token-2");

    // Switching vault or server must drop shadows/blobs/cursor so one vault's
    // manifest is never diffed against another vault's history.
    device
        .engine
        .configure("http://sync.test", "token-2", "vault-2")
        .unwrap();
    let after_vault = device.engine.state().unwrap();
    assert_eq!(after_vault.vault_id, "vault-2");
    assert_eq!(after_vault.device_id, device_id);
    assert_eq!(after_vault.cursor, 0);
    assert_eq!(after_vault.known_entities, 0);
    assert_eq!(after_vault.last_sync_at, 0);
    let conn = Connection::open(&device.db).unwrap();
    let blobs: i64 = conn
        .query_row("SELECT COUNT(*) FROM sync_shadow", [], |row| row.get(0))
        .unwrap();
    assert_eq!(blobs, 0);

    device.sync(&transport);
    assert!(device.engine.state().unwrap().cursor > 0);
    device
        .engine
        .configure("http://other.test", "token-2", "vault-2")
        .unwrap();
    let after_server = device.engine.state().unwrap();
    assert_eq!(after_server.server_url, "http://other.test");
    assert_eq!(after_server.cursor, 0);
    assert_eq!(after_server.known_entities, 0);
}

#[test]
fn first_sync_merges_directories_from_both_sides() {
    let root = temp_root("first-dirs");
    let a = Device::new(&root, "a");
    let transport = MemoryTransport::new();

    std::fs::create_dir_all(a.vault.join("远端目录/sub")).unwrap();
    std::fs::write(a.vault.join("远端目录/sub/r.md"), "# remote\n").unwrap();
    a.sync(&transport);

    let b = Device::new(&root, "b");
    std::fs::create_dir_all(b.vault.join("本地空目录")).unwrap();
    let report = b.sync(&transport);
    assert_eq!(report.conflicts, 0);
    assert!(b.vault.join("本地空目录").is_dir());
    assert!(b.vault.join("远端目录/sub").is_dir());
    assert_eq!(
        std::fs::read_to_string(b.vault.join("远端目录/sub/r.md")).unwrap(),
        "# remote\n"
    );
    assert_eq!(b.conflicts().len(), 0);

    let report = a.sync(&transport);
    assert_eq!(report.conflicts, 0);
    assert!(a.vault.join("本地空目录").is_dir());
}

#[test]
fn file_and_directory_type_conflicts_keep_both_versions_without_ping_pong() {
    let root = temp_root("type-conflict-file-local");
    let a = Device::new(&root, "a");
    let b = Device::new(&root, "b");
    let transport = MemoryTransport::new();

    std::fs::write(a.vault.join("shared.md"), "file version").unwrap();
    std::fs::create_dir_all(b.vault.join("shared.md")).unwrap();
    std::fs::write(b.vault.join("shared.md/inside.md"), "inside version").unwrap();
    a.sync(&transport);
    b.sync(&transport);
    a.sync(&transport);
    assert_eq!(
        std::fs::read_to_string(a.vault.join("shared.md")).unwrap(),
        "file version"
    );
    assert_eq!(
        std::fs::read_to_string(b.vault.join("shared.md/inside.md")).unwrap(),
        "inside version"
    );
    let a_conflicts = a.conflicts().len();
    let b_conflicts = b.conflicts().len();
    assert!(a_conflicts + b_conflicts > 0);
    for _ in 0..2 {
        assert_eq!(a.sync(&transport).pushed, 0);
        assert_eq!(b.sync(&transport).pushed, 0);
    }
    assert_eq!(a.conflicts().len(), a_conflicts);
    assert_eq!(b.conflicts().len(), b_conflicts);

    let root = temp_root("type-conflict-dir-local");
    let c = Device::new(&root, "c");
    let d = Device::new(&root, "d");
    let transport = MemoryTransport::new();

    std::fs::create_dir_all(c.vault.join("folder.md")).unwrap();
    std::fs::write(d.vault.join("folder.md"), "file version").unwrap();
    d.sync(&transport);
    c.sync(&transport);
    d.sync(&transport);
    assert!(c.vault.join("folder.md").is_dir());
    assert_eq!(
        std::fs::read_to_string(d.vault.join("folder.md")).unwrap(),
        "file version"
    );
    let c_conflicts = c.conflicts().len();
    let d_conflicts = d.conflicts().len();
    assert!(c_conflicts + d_conflicts > 0);
    for _ in 0..2 {
        assert_eq!(c.sync(&transport).pushed, 0);
        assert_eq!(d.sync(&transport).pushed, 0);
    }
    assert_eq!(c.conflicts().len(), c_conflicts);
    assert_eq!(d.conflicts().len(), d_conflicts);
}

#[test]
fn remote_directory_delete_keeps_a_non_empty_local_folder_and_resurrects_it() {
    let root = temp_root("non-empty-dir-delete");
    let a = Device::new(&root, "a");
    let b = Device::new(&root, "b");
    let transport = MemoryTransport::new();

    std::fs::create_dir_all(a.vault.join("folder")).unwrap();
    std::fs::write(a.vault.join("folder/a.md"), "# a\n").unwrap();
    a.sync(&transport);
    b.sync(&transport);

    // B has a note that A never saw, then A deletes the whole folder.
    std::fs::write(b.vault.join("folder/b.md"), "# b from B\n").unwrap();
    std::fs::remove_dir_all(a.vault.join("folder")).unwrap();
    a.sync(&transport);
    let report = b.sync(&transport);
    assert!(report.conflicts > 0);
    assert_eq!(
        std::fs::read_to_string(b.vault.join("folder/b.md")).unwrap(),
        "# b from B\n"
    );
    assert!(!b.vault.join("folder/a.md").exists());

    a.sync(&transport);
    assert_eq!(
        std::fs::read_to_string(a.vault.join("folder/b.md")).unwrap(),
        "# b from B\n"
    );
    let a_conflicts = a.conflicts().len();
    let b_conflicts = b.conflicts().len();

    // Pulling `folder/b.md` recreated `folder/` on A while its dir shadow was
    // still a tombstone, and B kept its non-empty folder with a deleted dir
    // shadow. Both sides therefore re-publish the folder once; after that the
    // system must settle with no further pushes and no new conflicts.
    let mut settled = false;
    for round in 0..4 {
        let ra = a.sync(&transport);
        let rb = b.sync(&transport);
        if round > 0 && ra.pushed == 0 && rb.pushed == 0 {
            settled = true;
            break;
        }
    }
    assert!(settled, "directory and file changes did not converge");
    assert_eq!(a.conflicts().len(), a_conflicts);
    assert_eq!(b.conflicts().len(), b_conflicts);
    assert_eq!(
        std::fs::read_to_string(a.vault.join("folder/b.md")).unwrap(),
        "# b from B\n"
    );
    assert_eq!(
        std::fs::read_to_string(b.vault.join("folder/b.md")).unwrap(),
        "# b from B\n"
    );
    assert!(a.vault.join("folder").is_dir());
    assert!(b.vault.join("folder").is_dir());
}

#[test]
fn weekpane_reports_converge_edit_and_delete() {
    let root = temp_root("weekpane-reports");
    let a = Device::new(&root, "a");
    let b = Device::new(&root, "b");
    let transport = MemoryTransport::new();

    let insert = |db: &Path, updated_at: i64, folder: &str, pinned: i64, body: &str| {
        let conn = Connection::open(db).unwrap();
        conn.execute(
            "INSERT INTO weekpane_reports
               (id, created_at, updated_at, title, kind, report_date, folder, pinned, record_json)
             VALUES ('wr-1', 10, ?1, '第一周', 'weekly', '', ?2, ?3, ?4)",
            rusqlite::params![updated_at, folder, pinned, body],
        )
        .unwrap();
    };
    let read = |db: &Path| -> Option<(i64, String, i64, String)> {
        Connection::open(db)
            .unwrap()
            .query_row(
                "SELECT updated_at, folder, pinned, record_json
                 FROM weekpane_reports WHERE id = 'wr-1'",
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
            )
            .ok()
    };

    insert(&a.db, 10, "待整理", 0, r#"{"id":"wr-1","markdown":"first"}"#);
    a.sync(&transport);
    b.sync(&transport);
    assert_eq!(
        read(&b.db),
        Some((
            10,
            "待整理".into(),
            0,
            r#"{"id":"wr-1","markdown":"first"}"#.into()
        ))
    );

    let conn = Connection::open(&b.db).unwrap();
    conn.execute(
        "UPDATE weekpane_reports
         SET updated_at = 20, folder = '归档', pinned = 1,
             record_json = '{\"id\":\"wr-1\",\"markdown\":\"edited on b\"}'
         WHERE id = 'wr-1'",
        [],
    )
    .unwrap();
    drop(conn);
    b.sync(&transport);
    a.sync(&transport);
    assert_eq!(
        read(&a.db),
        Some((
            20,
            "归档".into(),
            1,
            r#"{"id":"wr-1","markdown":"edited on b"}"#.into()
        ))
    );

    Connection::open(&a.db)
        .unwrap()
        .execute("DELETE FROM weekpane_reports WHERE id = 'wr-1'", [])
        .unwrap();
    a.sync(&transport);
    b.sync(&transport);
    assert_eq!(read(&a.db), None);
    assert_eq!(read(&b.db), None);
}
