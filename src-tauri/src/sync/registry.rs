//! The set of tables that travel between devices.
//!
//! Anything derived from the vault (the whole index database), device-local
//! runtime state (logs, checkpoints, page cache) and secrets are deliberately
//! left out. See `docs/SYNC_DESIGN.md` §1.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TableKind {
    /// One row per entity, primary key columns are listed in `pk`.
    Plain,
    /// Same as `Plain`, but `vault_path` is a device-local absolute path. It is
    /// normalised to [`VAULT_PLACEHOLDER`] before it leaves the machine and is
    /// rewritten to the local path when a remote row is applied.
    VaultScoped,
    /// The `settings` key/value table. Device paths and credentials stay local.
    Settings,
}

pub struct TableSpec {
    pub table: &'static str,
    pub pk: &'static [&'static str],
    pub kind: TableKind,
}

pub const VAULT_PLACEHOLDER: &str = "__VAULT__";

pub const SYNCED_TABLES: &[TableSpec] = &[
    TableSpec {
        table: "annotations",
        pk: &["id"],
        kind: TableKind::Plain,
    },
    TableSpec {
        table: "chat_threads",
        pk: &["id"],
        kind: TableKind::Plain,
    },
    TableSpec {
        table: "chat_messages",
        pk: &["id"],
        kind: TableKind::Plain,
    },
    TableSpec {
        table: "settings",
        pk: &["key"],
        kind: TableKind::Settings,
    },
    TableSpec {
        table: "facts",
        pk: &["id"],
        kind: TableKind::Plain,
    },
    TableSpec {
        table: "note_new",
        pk: &["note_id"],
        kind: TableKind::Plain,
    },
    TableSpec {
        table: "note_fact_mentions",
        pk: &["id"],
        kind: TableKind::Plain,
    },
    TableSpec {
        table: "fact_sources",
        pk: &["id"],
        kind: TableKind::Plain,
    },
    TableSpec {
        table: "fact_evidence",
        pk: &["id"],
        kind: TableKind::Plain,
    },
    TableSpec {
        table: "fact_checks",
        pk: &["id"],
        kind: TableKind::Plain,
    },
    TableSpec {
        table: "fact_relations",
        pk: &["id"],
        kind: TableKind::Plain,
    },
    TableSpec {
        table: "fact_merges",
        pk: &["id"],
        kind: TableKind::Plain,
    },
    TableSpec {
        table: "fact_splits",
        pk: &["id"],
        kind: TableKind::Plain,
    },
    TableSpec {
        table: "fact_conflict_resolutions",
        pk: &["id"],
        kind: TableKind::Plain,
    },
    TableSpec {
        table: "fact_reviews",
        pk: &["fact_id"],
        kind: TableKind::Plain,
    },
    TableSpec {
        table: "fact_meta",
        pk: &["key"],
        kind: TableKind::Plain,
    },
    TableSpec {
        table: "history_events",
        pk: &["id"],
        kind: TableKind::Plain,
    },
    TableSpec {
        table: "sources",
        pk: &["id"],
        kind: TableKind::Plain,
    },
    // Local full-text passages are a derived, re-importable corpus. Syncing
    // hundreds of thousands of rows builds multi-hundred-MB payloads and
    // exhausts memory before the request leaves the device.
    TableSpec {
        table: "citations",
        pk: &["id"],
        kind: TableKind::Plain,
    },
    TableSpec {
        table: "history_meta",
        pk: &["key"],
        kind: TableKind::Plain,
    },
    TableSpec {
        table: "history_search_candidates",
        pk: &["id"],
        kind: TableKind::Plain,
    },
    TableSpec {
        table: "production_jobs",
        pk: &["id"],
        kind: TableKind::VaultScoped,
    },
    TableSpec {
        table: "production_prompts",
        pk: &["id"],
        kind: TableKind::Plain,
    },
    TableSpec {
        table: "production_prompt_versions",
        pk: &["prompt_id", "version"],
        kind: TableKind::Plain,
    },
    TableSpec {
        table: "production_model_prices",
        pk: &["provider", "model"],
        kind: TableKind::Plain,
    },
    TableSpec {
        table: "production_subscriptions",
        pk: &["id"],
        kind: TableKind::VaultScoped,
    },
    // One-off AI calls (map localization) are part of the shared monthly
    // budget; syncing the ledger keeps both devices on the same spend number.
    TableSpec {
        table: "production_usage_events",
        pk: &["id"],
        kind: TableKind::Plain,
    },
    TableSpec {
        table: "production_seen_videos",
        pk: &["vault_path", "mid", "bvid"],
        kind: TableKind::VaultScoped,
    },
    TableSpec {
        table: "whiteboard_boards",
        pk: &["id"],
        kind: TableKind::Plain,
    },
    TableSpec {
        table: "whiteboard_items",
        pk: &["id"],
        kind: TableKind::Plain,
    },
    // Bilibili watch-later shelf. Folders and videos are user content and
    // should follow the same sync path as notes and whiteboard items.
    TableSpec {
        table: "watch_folders",
        pk: &["id"],
        kind: TableKind::Plain,
    },
    TableSpec {
        table: "watch_videos",
        pk: &["video_key"],
        kind: TableKind::Plain,
    },
    // WeekPane's report library (weekly/daily records, hand edits, folder,
    // tags and pin state). Recent projects and the selected project paths are
    // machine-local filesystem paths and stay in weekpane/recent.json.
    TableSpec {
        table: "weekpane_reports",
        pk: &["id"],
        kind: TableKind::Plain,
    },
    // Official schedule pool: documents and the tasks extracted from them.
    // The original xlsx/image binaries stay in the local weekpane/schedules
    // folder; the parsed text, tasks and edit state sync with the rest.
    TableSpec {
        table: "weekpane_schedule_docs",
        pk: &["id"],
        kind: TableKind::Plain,
    },
    TableSpec {
        table: "weekpane_schedule_items",
        pk: &["id"],
        kind: TableKind::Plain,
    },
];

/// Settings that describe this machine, not the user's content, stay local.
/// Credentials never leave the device either; a synced API key would turn the
/// sync server into a secret store we did not design for.
pub fn syncable_setting(key: &str) -> bool {
    let key = key.to_ascii_lowercase();
    const DEVICE_LOCAL: &[&str] = &[
        "vault_path",
        "index_root",
        // An ffmpeg path is only meaningful on the machine that installed it.
        // Syncing it made a working subscription pipeline fail on the other
        // device with "找不到 ffmpeg".
        "production.ffmpeg_path",
        // Autostart registers a concrete executable path in HKCU; it must not
        // be copied to another Windows account.
        "production.auto.autostart",
        // One-shot local migration marker; each device migrates its own cap.
        "production.auto.daily_cap_v2",
    ];
    if DEVICE_LOCAL.contains(&key.as_str()) {
        return false;
    }
    const SECRET_MARKERS: &[&str] = &[
        "api_key",
        "apikey",
        "cookie",
        "account",
        "token",
        "secret",
        "password",
        "credential",
    ];
    !SECRET_MARKERS.iter().any(|marker| key.contains(marker))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn device_paths_and_secrets_are_not_synced() {
        assert!(!syncable_setting("vault_path"));
        assert!(!syncable_setting("index_root"));
        assert!(!syncable_setting("production.ffmpeg_path"));
        assert!(!syncable_setting("production.auto.autostart"));
        assert!(!syncable_setting("production.auto.daily_cap_v2"));
        assert!(!syncable_setting("production.ai.api_key.deepseek"));
        assert!(!syncable_setting("production.bili.cookies"));
        assert!(syncable_setting("production.ai.provider"));
        assert!(syncable_setting("production.retries"));
        assert!(syncable_setting("production.default_fields"));
    }

    #[test]
    fn registry_has_unique_tables_and_pk_columns() {
        let mut names = std::collections::HashSet::new();
        for spec in SYNCED_TABLES {
            assert!(names.insert(spec.table), "duplicate table {}", spec.table);
            assert!(!spec.pk.is_empty(), "{} has no pk", spec.table);
        }
    }

    #[test]
    fn local_corpus_passages_are_not_synced() {
        assert!(
            SYNCED_TABLES
                .iter()
                .all(|spec| spec.table != "source_passages")
        );
        assert!(SYNCED_TABLES.iter().any(|spec| spec.table == "sources"));
    }

    #[test]
    fn whiteboard_tables_are_synced() {
        assert!(
            SYNCED_TABLES
                .iter()
                .any(|spec| spec.table == "whiteboard_boards")
        );
        assert!(
            SYNCED_TABLES
                .iter()
                .any(|spec| spec.table == "whiteboard_items")
        );
    }

    #[test]
    fn one_off_usage_events_join_the_monthly_ledger() {
        let spec = SYNCED_TABLES
            .iter()
            .find(|spec| spec.table == "production_usage_events")
            .expect("usage events should sync");
        assert_eq!(spec.pk, &["id"]);
    }

    #[test]
    fn watch_tables_are_synced() {
        let videos = SYNCED_TABLES
            .iter()
            .find(|spec| spec.table == "watch_videos")
            .expect("watch videos should sync");
        assert_eq!(videos.pk, &["video_key"]);
        assert!(
            SYNCED_TABLES
                .iter()
                .any(|spec| spec.table == "watch_folders")
        );
    }

    #[test]
    fn weekpane_reports_are_synced() {
        let reports = SYNCED_TABLES
            .iter()
            .find(|spec| spec.table == "weekpane_reports")
            .expect("weekpane reports should sync");
        assert_eq!(reports.pk, &["id"]);
    }

    #[test]
    fn weekpane_schedule_tables_are_synced() {
        for table in ["weekpane_schedule_docs", "weekpane_schedule_items"] {
            let spec = SYNCED_TABLES
                .iter()
                .find(|spec| spec.table == table)
                .unwrap_or_else(|| panic!("{table} should sync"));
            assert_eq!(spec.pk, &["id"]);
        }
    }
}
