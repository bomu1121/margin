mod artifact;
mod audio;
mod browser;
mod db;
mod deploy;
mod favicon;
mod gitpane;
mod groupferry;
mod image_lookup;
mod indexer;
mod links;
mod map_context;
mod mcp;
mod metrics;
mod note_asset;
mod ops;
mod outbox;
mod packrunner;
mod plugin_signing;
mod plugin_site;
mod plugins;
mod production;
mod rag_api;
mod research_chat;
mod sync;
mod vault;
mod vibefather;
mod watch;
mod weekpane;
mod whiteboard;
mod window;

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use db::{
    Annotation, AnnotationSegment, AppStats, CommonPage, CommonPageInput, IndexStats, NoteDetail,
    NoteMeta, Store,
};
use indexer::{IndexJob, IndexService, IndexStatus};
use notify::{RecommendedWatcher, RecursiveMode, Watcher};
use std::sync::mpsc::Sender;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, State, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut};
use tokio_util::sync::CancellationToken;

static BOOT: OnceLock<Instant> = OnceLock::new();

struct AppState {
    store: Arc<Store>,
    metrics: Arc<metrics::ResourceMonitor>,
    production: Arc<production::ProductionService>,
    index: Arc<IndexService>,
    sync: Arc<sync::SyncEngine>,
    whiteboard: Arc<whiteboard::WhiteboardStore>,
    plugins: Arc<plugins::PluginManager>,
    packrunner: Arc<packrunner::PackRunner>,
    vibefather: Arc<vibefather::VibeFatherLauncher>,
    watch: Arc<watch::WatchService>,
    deploy: Arc<deploy::DeployService>,
    favicon: Arc<favicon::FaviconService>,
    gitpane: Arc<gitpane::GitPaneService>,
    weekpane: Arc<weekpane::WeekPaneService>,
    groupferry: Arc<groupferry::GroupFerryService>,
    sites: Option<Arc<plugin_site::SiteServer>>,
    chat: Arc<research_chat::ResearchChatService>,
    vault: Mutex<Option<String>>,
    watcher: Mutex<Option<RecommendedWatcher>>,
    /// Keep the tray handle alive for the process lifetime; dropping the last
    /// TrayIcon removes the icon from the notification area.
    tray: Mutex<Option<tauri::tray::TrayIcon>>,
}

#[tauri::command(async)]
fn chat_threads(
    state: State<'_, AppState>,
    limit: Option<usize>,
) -> Result<Vec<research_chat::ChatThread>, String> {
    state.chat.list_threads(limit.unwrap_or(30))
}

#[tauri::command(async)]
fn chat_thread_get(
    state: State<'_, AppState>,
    id: String,
) -> Result<Option<research_chat::ChatThreadDetail>, String> {
    state.chat.get_thread(&id)
}

#[tauri::command(async)]
fn chat_thread_new(
    state: State<'_, AppState>,
    note_id: Option<String>,
    scope: Option<String>,
) -> Result<research_chat::ChatThread, String> {
    state.chat.create_thread(
        note_id.as_deref().unwrap_or_default(),
        scope.as_deref().unwrap_or("library"),
    )
}

#[tauri::command(async)]
fn chat_thread_delete(state: State<'_, AppState>, id: String) -> Result<(), String> {
    state.chat.delete_thread(&id)
}

#[tauri::command(async)]
async fn chat_ask(
    state: State<'_, AppState>,
    request_id: String,
    thread_id: String,
    question: String,
    scope: Option<String>,
    note_id: Option<String>,
) -> Result<research_chat::ChatAskResult, String> {
    state
        .chat
        .ask(
            request_id,
            thread_id,
            question,
            scope.unwrap_or_else(|| "library".into()),
            note_id.unwrap_or_default(),
        )
        .await
}

#[tauri::command]
fn chat_cancel(state: State<'_, AppState>, request_id: String) {
    state.chat.cancel(&request_id);
}

#[tauri::command(async)]
async fn chat_search(
    state: State<'_, AppState>,
    query: String,
    note_id: Option<String>,
    scope: Option<String>,
    limit: Option<usize>,
) -> Result<Vec<research_chat::ChatCitation>, String> {
    state
        .chat
        .search(
            &query,
            note_id.as_deref().unwrap_or_default(),
            scope.as_deref().unwrap_or("library"),
            limit.unwrap_or(8),
        )
        .await
}

#[tauri::command]
fn get_vault(state: State<'_, AppState>) -> Option<String> {
    state.vault.lock().ok().and_then(|vault| vault.clone())
}

#[tauri::command]
fn plugins_list(state: State<'_, AppState>) -> Vec<plugins::PluginInfo> {
    state.plugins.scan()
}

#[tauri::command]
fn plugins_set_enabled(
    state: State<'_, AppState>,
    id: String,
    enabled: bool,
    permissions: Vec<String>,
) -> Result<plugins::PluginInfo, String> {
    state.plugins.set_enabled(&id, enabled, permissions)
}

#[tauri::command]
fn plugins_save_settings(
    state: State<'_, AppState>,
    id: String,
    settings: serde_json::Value,
) -> Result<plugins::PluginInfo, String> {
    state.plugins.save_settings(&id, settings)
}

#[tauri::command]
fn plugins_source(state: State<'_, AppState>, id: String) -> Result<String, String> {
    state.plugins.source(&id)
}

#[tauri::command]
fn plugin_storage_get(
    state: State<'_, AppState>,
    id: String,
    key: String,
) -> Result<Option<String>, String> {
    state.plugins.storage_get(&id, &key)
}

#[tauri::command]
fn plugin_storage_set(
    state: State<'_, AppState>,
    id: String,
    key: String,
    value: String,
) -> Result<(), String> {
    state.plugins.storage_set(&id, &key, &value)
}

#[tauri::command(async)]
async fn plugin_favicon(
    state: State<'_, AppState>,
    id: String,
    url: String,
) -> Result<String, String> {
    state.plugins.ensure_permission(&id, "favicon:read")?;
    let service = state.favicon.clone();
    service.fetch(&url).await
}

#[tauri::command(async)]
async fn packrunner_rpc(
    state: State<'_, AppState>,
    method: String,
    params: serde_json::Value,
    request_id: Option<String>,
) -> Result<serde_json::Value, String> {
    state.packrunner.rpc(&method, params, request_id).await
}

#[tauri::command(async)]
async fn vibefather_rpc(
    state: State<'_, AppState>,
    method: String,
    params: serde_json::Value,
) -> Result<serde_json::Value, String> {
    state.vibefather.rpc(&method, params).await
}

#[tauri::command(async)]
async fn watch_rpc(
    state: State<'_, AppState>,
    method: String,
    params: serde_json::Value,
) -> Result<serde_json::Value, String> {
    state.watch.rpc(&method, &params).await
}

#[tauri::command(async)]
async fn deploy_rpc(
    state: State<'_, AppState>,
    method: String,
    params: serde_json::Value,
    request_id: Option<String>,
) -> Result<serde_json::Value, String> {
    state.deploy.rpc(&method, params, request_id).await
}

#[tauri::command]
fn deploy_cancel(state: State<'_, AppState>, request_id: String) -> Result<bool, String> {
    Ok(state.deploy.cancel(&request_id))
}

#[tauri::command]
fn packrunner_cancel(state: State<'_, AppState>, request_id: String) -> Result<bool, String> {
    Ok(state.packrunner.cancel(&request_id))
}

#[tauri::command]
fn plugins_open_dir(state: State<'_, AppState>) -> Result<String, String> {
    state.plugins.open_dir()
}

#[tauri::command]
fn plugins_install_examples(
    state: State<'_, AppState>,
) -> Result<Vec<plugins::PluginInfo>, String> {
    state.plugins.install_examples()
}

#[tauri::command]
fn plugins_install_zip(
    state: State<'_, AppState>,
    path: String,
    allow_downgrade: bool,
) -> Result<plugins::PluginInstallResult, String> {
    state
        .plugins
        .install_zip(std::path::Path::new(&path), allow_downgrade)
}

#[tauri::command(async)]
async fn plugins_check_updates(
    state: State<'_, AppState>,
) -> Result<Vec<plugins::PluginUpdateStatus>, String> {
    state.plugins.check_updates().await
}

#[tauri::command(async)]
async fn plugins_install_registry_update(
    state: State<'_, AppState>,
    id: String,
) -> Result<plugins::PluginInstallResult, String> {
    state.plugins.install_registry_update(&id).await
}

#[tauri::command(async)]
async fn plugins_catalog(state: State<'_, AppState>) -> Result<plugins::PluginCatalog, String> {
    state.plugins.fetch_catalog().await
}

#[tauri::command(async)]
async fn plugins_install_catalog(
    state: State<'_, AppState>,
    id: String,
) -> Result<plugins::PluginInstallResult, String> {
    state.plugins.install_catalog(&id).await
}

#[tauri::command]
fn plugins_rollback(state: State<'_, AppState>, id: String) -> Result<plugins::PluginInfo, String> {
    state.plugins.rollback(&id)
}

#[tauri::command]
fn plugins_uninstall(
    state: State<'_, AppState>,
    id: String,
    remove_storage: bool,
) -> Result<(), String> {
    state.plugins.uninstall(&id, remove_storage)
}

#[tauri::command]
fn plugins_site_url(state: State<'_, AppState>, id: String, local: String) -> Option<String> {
    state
        .sites
        .as_ref()
        .and_then(|sites| sites.url_for(&id, &local))
}

#[tauri::command]
fn plugin_audit_record(
    state: State<'_, AppState>,
    input: plugins::PluginAuditInput,
) -> Result<(), String> {
    state.plugins.record_audit(input)
}

#[tauri::command]
fn plugin_audit_recent(
    state: State<'_, AppState>,
    plugin_id: Option<String>,
    limit: Option<usize>,
) -> Vec<plugins::PluginAuditEvent> {
    state.plugins.audit_recent(plugin_id.as_deref(), limit)
}

#[tauri::command]
fn plugin_audit_clear(state: State<'_, AppState>, plugin_id: Option<String>) {
    state.plugins.clear_audit(plugin_id.as_deref());
}

#[tauri::command(async)]
async fn resource_snapshot(
    state: State<'_, AppState>,
    force: Option<bool>,
) -> Result<metrics::ResourceSnapshot, String> {
    let monitor = state.metrics.clone();
    tauri::async_runtime::spawn_blocking(move || monitor.snapshot(force.unwrap_or(false)))
        .await
        .map_err(|error| error.to_string())?
}

#[tauri::command(async)]
async fn plugin_metrics_record(
    state: State<'_, AppState>,
    input: db::PluginMetricInput,
) -> Result<(), String> {
    let store = state.store.clone();
    tauri::async_runtime::spawn_blocking(move || store.record_plugin_metric(&input))
        .await
        .map_err(|error| error.to_string())?
}

#[tauri::command(async)]
async fn plugin_metrics_summary(
    state: State<'_, AppState>,
    since: Option<i64>,
    limit: Option<usize>,
) -> Result<Vec<db::PluginMetricSummary>, String> {
    let store = state.store.clone();
    tauri::async_runtime::spawn_blocking(move || store.plugin_metrics_summary(since, limit))
        .await
        .map_err(|error| error.to_string())?
}

#[tauri::command(async)]
async fn plugin_metrics_recent(
    state: State<'_, AppState>,
    limit: Option<usize>,
) -> Result<Vec<db::PluginMetricRecord>, String> {
    let store = state.store.clone();
    tauri::async_runtime::spawn_blocking(move || store.plugin_metrics_recent(limit))
        .await
        .map_err(|error| error.to_string())?
}

#[tauri::command(async)]
async fn plugin_metrics_clear(state: State<'_, AppState>) -> Result<(), String> {
    let store = state.store.clone();
    tauri::async_runtime::spawn_blocking(move || store.clear_plugin_metrics())
        .await
        .map_err(|error| error.to_string())?
}

#[tauri::command(async)]
async fn plugin_panel_metrics_record(
    state: State<'_, AppState>,
    input: db::PluginPanelMetricInput,
) -> Result<(), String> {
    let store = state.store.clone();
    tauri::async_runtime::spawn_blocking(move || store.record_plugin_panel_metric(&input))
        .await
        .map_err(|error| error.to_string())?
}

#[tauri::command(async)]
async fn plugin_panel_metrics_summary(
    state: State<'_, AppState>,
    since: Option<i64>,
    limit: Option<usize>,
) -> Result<Vec<db::PluginPanelMetricSummary>, String> {
    let store = state.store.clone();
    tauri::async_runtime::spawn_blocking(move || store.plugin_panel_metrics_summary(since, limit))
        .await
        .map_err(|error| error.to_string())?
}

#[tauri::command(async)]
async fn plugin_panel_metrics_recent(
    state: State<'_, AppState>,
    limit: Option<usize>,
) -> Result<Vec<db::PluginPanelMetricRecord>, String> {
    let store = state.store.clone();
    tauri::async_runtime::spawn_blocking(move || store.plugin_panel_metrics_recent(limit))
        .await
        .map_err(|error| error.to_string())?
}

#[tauri::command(async)]
async fn gitpane_rpc(
    state: State<'_, AppState>,
    method: String,
    params: Option<serde_json::Value>,
) -> Result<serde_json::Value, String> {
    let service = state.gitpane.clone();
    service
        .call(&method, params.unwrap_or_else(|| serde_json::json!({})))
        .await
}

#[tauri::command(async)]
async fn groupferry_rpc(
    state: State<'_, AppState>,
    method: String,
    params: Option<serde_json::Value>,
) -> Result<serde_json::Value, String> {
    let service = state.groupferry.clone();
    let params = params.unwrap_or_else(|| serde_json::json!({}));
    tauri::async_runtime::spawn_blocking(move || service.rpc(&method, &params))
        .await
        .map_err(|error| error.to_string())?
}

#[tauri::command(async)]
async fn gitpane_pick_folder(app: AppHandle) -> Result<Option<String>, String> {
    use tauri_plugin_dialog::DialogExt;
    let picked = app
        .dialog()
        .file()
        .set_title("选择 Git 仓库目录")
        .blocking_pick_folder();
    match picked {
        Some(path) => {
            let path = path.into_path().map_err(|error| error.to_string())?;
            Ok(Some(path.to_string_lossy().to_string()))
        }
        None => Ok(None),
    }
}

#[tauri::command(async)]
async fn weekpane_rpc(
    app: AppHandle,
    state: State<'_, AppState>,
    method: String,
    params: Option<serde_json::Value>,
    request_id: Option<String>,
) -> Result<serde_json::Value, String> {
    let params = params.unwrap_or_else(|| serde_json::json!({}));
    if method == "listFolders" {
        let root = vault_root(&state)?;
        let folders = vault::walk_note_folders(&root);
        return serde_json::to_value(folders).map_err(|error| error.to_string());
    }
    if method == "saveArchive" {
        let input: weekpane::SaveArchiveParams =
            serde_json::from_value(params).map_err(|error| format!("参数无效：{error}"))?;
        let (body, tags) =
            weekpane::archive_content_for(&input.content, &input.format, &input.kind)?;
        let root = vault_root(&state)?;
        let created = ops::create_note_with_content(
            &root,
            &input.parent,
            &input.title,
            &body,
            &tags,
        )?;
        let abs = root.join(created.rel_path.replace('/', std::path::MAIN_SEPARATOR_STR));
        if let Err(error) = state.index.delta_wait(&root, vec![abs]) {
            log::warn!("index after archive save failed: {error}");
        }
        return serde_json::to_value(created).map_err(|error| error.to_string());
    }
    if method == "generate" {
        // Older WeekPane builds call generate without requestId. Keep them
        // working; they simply cannot be cancelled from the new UI.
        let run_id = request_id
            .filter(|id| !id.trim().is_empty())
            .unwrap_or_else(|| format!("legacy-{}", uuid::Uuid::new_v4().simple()));
        let input: weekpane::GenerateParams =
            serde_json::from_value(params).map_err(|error| format!("参数无效：{error}"))?;
        let token = state.weekpane.begin_run(&run_id)?;
        let progress_app = app.clone();
        let progress_run = run_id.clone();
        let result = weekpane::generate(
            &state.weekpane,
            &state.production,
            input,
            &token,
            move |stage, percent, message| {
                let _ = progress_app.emit(
                    "weekpane-progress",
                    serde_json::json!({
                        "requestId": progress_run,
                        "stage": stage,
                        "percent": percent,
                        "message": message,
                    }),
                );
            },
        )
        .await;
        state.weekpane.end_run(&run_id);
        return serde_json::to_value(result?).map_err(|error| error.to_string());
    }
    state.weekpane.call(&method, params).await
}

#[tauri::command]
fn weekpane_cancel(state: State<'_, AppState>, request_id: String) -> bool {
    state.weekpane.cancel_run(&request_id)
}

#[tauri::command(async)]
async fn weekpane_pick_repo(app: AppHandle) -> Result<Option<String>, String> {
    use tauri_plugin_dialog::DialogExt;
    let picked = app
        .dialog()
        .file()
        .set_title("选择本地 Git 项目")
        .blocking_pick_folder();
    match picked {
        Some(path) => {
            let path = path.into_path().map_err(|error| error.to_string())?;
            Ok(Some(path.to_string_lossy().to_string()))
        }
        None => Ok(None),
    }
}

#[tauri::command(async)]
async fn weekpane_pick_repos(app: AppHandle) -> Result<Vec<String>, String> {
    use tauri_plugin_dialog::DialogExt;
    let picked = app
        .dialog()
        .file()
        .set_title("选择本地 Git 项目（可多选）")
        .blocking_pick_folders();
    match picked {
        Some(paths) => {
            let mut result = Vec::with_capacity(paths.len());
            for path in paths {
                let path = path.into_path().map_err(|error| error.to_string())?;
                result.push(path.to_string_lossy().to_string());
            }
            Ok(result)
        }
        None => Ok(Vec::new()),
    }
}

#[tauri::command(async)]
async fn weekpane_pick_schedule_files(app: AppHandle) -> Result<Vec<String>, String> {
    use tauri_plugin_dialog::DialogExt;
    let picked = app
        .dialog()
        .file()
        .set_title("选择排期文档（Excel / CSV / 文本 / 图片 / PDF，可多选）")
        .add_filter(
            "排期文档",
            &[
                "xlsx", "xlsm", "csv", "tsv", "txt", "md", "pdf", "png", "jpg", "jpeg", "webp",
                "bmp",
            ],
        )
        .blocking_pick_files();
    match picked {
        Some(paths) => {
            let mut result = Vec::with_capacity(paths.len());
            for path in paths {
                let path = path.into_path().map_err(|error| error.to_string())?;
                result.push(path.to_string_lossy().to_string());
            }
            Ok(result)
        }
        None => Ok(Vec::new()),
    }
}

#[tauri::command]
fn mcp_config_read(app: AppHandle) -> Result<mcp::McpConfigView, String> {
    mcp::config_view(&app)
}

#[tauri::command]
fn mcp_config_save(app: AppHandle, text: String) -> Result<mcp::McpConfigView, String> {
    mcp::save_config_text(&app, &text)
}

#[tauri::command(async)]
async fn mcp_config_test(text: String) -> Vec<mcp::McpTestResult> {
    mcp::test_config_text(&text).await
}

/// A tiny marker lets ScribeFlow know this vault wants yebian artifact
/// sidecars. It is metadata only; no note content is touched.
fn ensure_vault_marker(root: &Path) {
    let marker = root.join(".yebian-vault");
    let body =
        r#"{"schema":"yebian-vault-v2","outbox":".yebian/outbox","artifacts":".yebian/artifacts"}"#;
    if std::fs::read_to_string(&marker).ok().as_deref() == Some(body) {
        return;
    }
    if let Err(error) = std::fs::write(&marker, body) {
        log::warn!("could not write vault marker {}: {error}", marker.display());
    }
}

#[tauri::command(async)]
fn set_vault(
    app: AppHandle,
    state: State<'_, AppState>,
    path: String,
) -> Result<IndexStats, String> {
    let path = vault::vault_key(&path);
    let path_buf = PathBuf::from(&path);
    if !path_buf.is_dir() {
        return Err(format!("不是目录：{path}"));
    }
    ensure_vault_marker(&path_buf);
    let stats = state.index.rebuild_wait(&path_buf)?;
    state.store.set_vault(&path)?;
    {
        let mut vault = state.vault.lock().map_err(|_| "vault lock poisoned")?;
        *vault = Some(path.clone());
    }
    if let Err(error) = start_watcher(
        state.index.sender(),
        path_buf,
        &state.watcher,
        state.sync.clone(),
    ) {
        log::warn!("file watcher unavailable: {error}");
    }
    if let Err(error) = state.sync.bump_dirty() {
        log::warn!("could not mark sync dirty after vault change: {error}");
    }
    let _ = app.emit("vault-changed", &stats);
    Ok(stats)
}

#[tauri::command(async)]
fn reindex(state: State<'_, AppState>) -> Result<IndexStats, String> {
    let vault = state
        .vault
        .lock()
        .map_err(|_| "vault lock poisoned")?
        .clone()
        .ok_or_else(|| "还没有选择笔记库".to_string())?;
    state.index.rebuild_wait(Path::new(&vault))
}

#[tauri::command]
fn app_ready() {
    if let Some(start) = BOOT.get() {
        log::info!("app ready in {}ms", start.elapsed().as_millis());
    }
}

#[tauri::command(async)]
fn list_notes(state: State<'_, AppState>) -> Result<Vec<NoteMeta>, String> {
    state.store.list_notes()
}

#[tauri::command(async)]
fn common_pages_list(state: State<'_, AppState>) -> Result<Vec<CommonPage>, String> {
    state.store.list_common_pages()
}

#[tauri::command(async)]
fn common_page_save(
    state: State<'_, AppState>,
    input: CommonPageInput,
) -> Result<CommonPage, String> {
    state.store.save_common_page(&input)
}

#[tauri::command(async)]
fn common_page_delete(state: State<'_, AppState>, id: String) -> Result<(), String> {
    state.store.delete_common_page(&id)
}

#[tauri::command(async)]
fn common_page_touch(state: State<'_, AppState>, id: String) -> Result<Option<CommonPage>, String> {
    state.store.touch_common_page(&id)
}

#[tauri::command(async)]
fn get_note(state: State<'_, AppState>, id: String) -> Result<Option<NoteDetail>, String> {
    let mut detail = state.store.get_note(&id)?;
    if let Some(item) = &mut detail {
        if let Ok(root) = vault_root(&state) {
            item.artifact = artifact::for_note(&root, Path::new(&item.meta.path), &item.meta);
        }
    }
    Ok(detail)
}

#[tauri::command(async)]
fn note_asset_data(
    state: State<'_, AppState>,
    note_rel_path: String,
    src: String,
) -> Result<String, String> {
    let root = vault_root(&state)?;
    note_asset::note_asset_data(Path::new(&root), &note_rel_path, &src)
}

#[tauri::command(async)]
fn list_artifacts(state: State<'_, AppState>) -> Result<Vec<artifact::StudioArtifact>, String> {
    let root = vault_root(&state)?;
    let notes = state.store.list_notes()?;
    Ok(artifact::scan(&root, &notes))
}

/// Whole-note reading layout for a note's current revision. Returns `None`
/// whenever the registry has no layout, the revision does not match, the
/// live note body changed since the layout was rendered, or the installed
/// attachment fails validation; readers then fall back to the Markdown body.
#[tauri::command(async)]
fn get_note_layout(
    state: State<'_, AppState>,
    note_id: String,
    revision: Option<i64>,
) -> Result<Option<artifact::NoteLayoutPayload>, String> {
    let root = vault_root(&state)?;
    let Some(artifact) = artifact::registry_for_note(&root, &note_id) else {
        return Ok(None);
    };
    let Some(meta) = artifact.layout else {
        return Ok(None);
    };
    if let Some(requested) = revision {
        if requested != meta.revision {
            return Ok(None);
        }
    }
    if meta.revision < 1 || meta.revision != artifact.revision {
        return Ok(None);
    }
    let Ok(raw) = std::fs::read_to_string(root.join(&artifact.note_rel_path)) else {
        return Ok(None);
    };
    let expected_hash = production::editorial_layout::body_hash(outbox::body_only(&raw));
    Ok(outbox::read_installed_layout(
        &root,
        &artifact.note_id,
        meta.revision,
        &expected_hash,
        &meta,
    ))
}

#[tauri::command(async)]
fn drain_outbox(state: State<'_, AppState>) -> Result<outbox::OutboxReport, String> {
    let root = vault_root(&state)?;
    Ok(outbox::drain(&root))
}

fn url_encode(value: &str) -> String {
    let mut out = String::new();
    for byte in value.as_bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~' | b'/' | b':') {
            out.push(*byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

#[tauri::command(async)]
fn studio_info() -> artifact::StudioInfo {
    artifact::studio_info()
}

fn scribeflow_new_url(base: &str, vault: &Path) -> String {
    format!(
        "{}/?new=1&yebianVault={}",
        base.trim_end_matches('/'),
        url_encode(&vault.to_string_lossy())
    )
}

#[tauri::command(async)]
fn open_scribeflow(state: State<'_, AppState>, new_project: Option<bool>) -> Result<(), String> {
    // Deliberately fixed to the local ScribeFlow endpoint: this command must
    // not become a general "open any URL" primitive.
    let base = artifact::scribeflow_url();
    let url = if new_project.unwrap_or(false) {
        let vault = vault_root(&state)?;
        scribeflow_new_url(&base, &vault)
    } else {
        base
    };
    let url = url.as_str();
    #[cfg(target_os = "windows")]
    {
        // 不要走 `cmd /C start`：`Command` 只在参数含空格时才加引号，而带 `&` 的
        // deep link 会被 cmd 当成命令分隔符截断（实测地址栏只剩 ?new=1）。
        // rundll32 直接交给 ShellExecute，参数原样保留。
        std::process::Command::new("rundll32.exe")
            .args(["url.dll,FileProtocolHandler", url])
            .spawn()
            .map_err(|error| error.to_string())?;
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(url)
            .spawn()
            .map_err(|error| error.to_string())?;
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        std::process::Command::new("xdg-open")
            .arg(url)
            .spawn()
            .map_err(|error| error.to_string())?;
    }
    Ok(())
}

#[tauri::command(async)]
fn search_notes(state: State<'_, AppState>, query: String) -> Result<Vec<NoteMeta>, String> {
    state.store.search_notes(&query)
}

#[tauri::command(async)]
fn list_annotations(
    state: State<'_, AppState>,
    note_id: String,
) -> Result<Vec<Annotation>, String> {
    state.store.list_annotations(&note_id)
}

#[tauri::command(async)]
fn add_annotation(
    state: State<'_, AppState>,
    note_id: String,
    block_id: String,
    quote: String,
    body: String,
    kind: String,
    segments: Option<Vec<AnnotationSegment>>,
    color: Option<String>,
    style: Option<String>,
) -> Result<Annotation, String> {
    match segments.filter(|items| !items.is_empty()) {
        Some(items) => state.store.add_annotation_with_segments(
            &note_id,
            &block_id,
            &quote,
            &body,
            &kind,
            items,
            color.as_deref().unwrap_or("gold"),
            style.as_deref().unwrap_or("underline"),
        ),
        None => state
            .store
            .add_annotation(&note_id, &block_id, &quote, &body, &kind),
    }
}

#[tauri::command(async)]
fn update_annotation(
    state: State<'_, AppState>,
    id: String,
    body: String,
    color: String,
    style: Option<String>,
) -> Result<Annotation, String> {
    state
        .store
        .update_annotation(&id, &body, &color, style.as_deref())
}

#[tauri::command(async)]
fn set_app_audio_volume(volume: f32) -> Result<(), String> {
    audio::set_app_volume(volume)
}

#[tauri::command(async)]
fn delete_annotation(state: State<'_, AppState>, id: String) -> Result<(), String> {
    state.store.delete_annotation(&id)
}

#[tauri::command(async)]
fn mark_note_seen(state: State<'_, AppState>, note_id: String) -> Result<(), String> {
    state.store.mark_note_seen(&note_id)
}

#[tauri::command(async)]
fn relocate_annotations(
    state: State<'_, AppState>,
    note_id: String,
    mappings: Vec<db::AnnotationRelocation>,
) -> Result<usize, String> {
    state.store.relocate_annotations(&note_id, &mappings)
}

fn vault_root(state: &State<'_, AppState>) -> Result<PathBuf, String> {
    state
        .vault
        .lock()
        .map_err(|_| "vault lock poisoned")?
        .clone()
        .map(PathBuf::from)
        .ok_or_else(|| "还没有选择笔记库".to_string())
}

#[tauri::command(async)]
fn list_folders(state: State<'_, AppState>) -> Result<Vec<String>, String> {
    let root = vault_root(&state)?;
    Ok(vault::walk_note_folders(&root))
}

#[tauri::command(async)]
fn create_note(
    state: State<'_, AppState>,
    parent: String,
    title: String,
) -> Result<ops::CreatedNote, String> {
    let root = vault_root(&state)?;
    let created = ops::create_note(&root, &parent, &title)?;
    let abs = root.join(created.rel_path.replace('/', std::path::MAIN_SEPARATOR_STR));
    if let Err(error) = state.index.delta_wait(&root, vec![abs]) {
        log::warn!("index after create failed: {error}");
    }
    Ok(created)
}

#[tauri::command(async)]
fn create_folder(
    state: State<'_, AppState>,
    parent: String,
    name: String,
) -> Result<String, String> {
    let root = vault_root(&state)?;
    ops::create_folder(&root, &parent, &name)
}

#[tauri::command(async)]
fn rename_entry(
    state: State<'_, AppState>,
    rel_path: String,
    new_name: String,
) -> Result<ops::MoveReport, String> {
    let root = vault_root(&state)?;
    let report = ops::rename_entry(&root, &state.store, &rel_path, &new_name)?;
    if let Err(error) = state.index.move_wait(&root, report.moved.clone()) {
        log::warn!("index after rename failed: {error}");
    }
    let rewritten: Vec<PathBuf> = report
        .rewritten
        .iter()
        .map(|rel| root.join(rel.replace('/', std::path::MAIN_SEPARATOR_STR)))
        .collect();
    if !rewritten.is_empty() {
        if let Err(error) = state.index.delta_wait(&root, rewritten) {
            log::warn!("index after link rewrite failed: {error}");
        }
    }
    Ok(report)
}

#[tauri::command(async)]
fn move_entry(
    state: State<'_, AppState>,
    rel_path: String,
    new_parent: String,
) -> Result<ops::MoveReport, String> {
    let root = vault_root(&state)?;
    let report = ops::move_entry(&root, &state.store, &rel_path, &new_parent)?;
    if let Err(error) = state.index.move_wait(&root, report.moved.clone()) {
        log::warn!("index after move failed: {error}");
    }
    let rewritten: Vec<PathBuf> = report
        .rewritten
        .iter()
        .map(|rel| root.join(rel.replace('/', std::path::MAIN_SEPARATOR_STR)))
        .collect();
    if !rewritten.is_empty() {
        if let Err(error) = state.index.delta_wait(&root, rewritten) {
            log::warn!("index after link rewrite failed: {error}");
        }
    }
    Ok(report)
}

#[tauri::command(async)]
fn delete_entry(state: State<'_, AppState>, rel_path: String) -> Result<ops::DeletedEntry, String> {
    let root = vault_root(&state)?;
    let target = root.join(rel_path.replace('/', std::path::MAIN_SEPARATOR_STR));
    let affected: Vec<String> = if target.is_dir() {
        vault::walk_notes(&target)
            .iter()
            .map(|path| vault::rel_path(path, &root))
            .collect()
    } else {
        vec![rel_path.clone()]
    };
    let deleted = ops::delete_entry(&root, &rel_path)?;
    if let Err(error) = state.index.remove_wait(&root, affected) {
        log::warn!("index after delete failed: {error}");
    }
    Ok(deleted)
}

#[tauri::command(async)]
fn restore_entry(
    state: State<'_, AppState>,
    trash_path: String,
    rel_path: String,
) -> Result<String, String> {
    let root = vault_root(&state)?;
    let restored = ops::restore_entry(&root, &trash_path, &rel_path)?;
    let target = root.join(restored.replace('/', std::path::MAIN_SEPARATOR_STR));
    let restored_paths: Vec<PathBuf> = if target.is_dir() {
        vault::walk_notes(&target)
    } else {
        vec![target]
    };
    if let Err(error) = state.index.delta_wait(&root, restored_paths) {
        log::warn!("index after restore failed: {error}");
    }
    Ok(restored)
}

#[tauri::command(async)]
fn duplicate_entry(
    state: State<'_, AppState>,
    rel_path: String,
    new_parent: String,
) -> Result<ops::CopyReport, String> {
    let root = vault_root(&state)?;
    let report = ops::duplicate_entry(&root, &rel_path, &new_parent)?;
    if !report.files.is_empty() {
        let copied: Vec<PathBuf> = report
            .files
            .iter()
            .map(|rel| root.join(rel.replace('/', std::path::MAIN_SEPARATOR_STR)))
            .collect();
        if let Err(error) = state.index.delta_wait(&root, copied) {
            log::warn!("index after duplicate failed: {error}");
        }
    }
    Ok(report)
}

#[tauri::command(async)]
fn copy_entry(
    state: State<'_, AppState>,
    rel_path: String,
    new_parent: String,
) -> Result<ops::CopyReport, String> {
    let root = vault_root(&state)?;
    let report = ops::copy_entry(&root, &rel_path, &new_parent)?;
    if !report.files.is_empty() {
        let copied: Vec<PathBuf> = report
            .files
            .iter()
            .map(|rel| root.join(rel.replace('/', std::path::MAIN_SEPARATOR_STR)))
            .collect();
        if let Err(error) = state.index.delta_wait(&root, copied) {
            log::warn!("index after copy failed: {error}");
        }
    }
    Ok(report)
}

fn reveal_in_file_manager(path: &Path) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("explorer.exe")
            // Explorer treats `/select,` and the path as one switch, so keep
            // them in a single argument; this survives spaces in the path.
            .arg(format!("/select,{}", path.display()))
            .spawn()
            .map(|_| ())
            .map_err(|error| format!("无法打开资源管理器：{error}"))
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg("-R")
            .arg(path)
            .spawn()
            .map(|_| ())
            .map_err(|error| format!("无法打开访达：{error}"))
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let parent = path.parent().unwrap_or(path);
        std::process::Command::new("xdg-open")
            .arg(parent)
            .spawn()
            .map(|_| ())
            .map_err(|error| format!("无法打开文件管理器：{error}"))
    }
}

#[tauri::command(async)]
fn reveal_entry(state: State<'_, AppState>, rel_path: String) -> Result<(), String> {
    let root = vault_root(&state)?;
    let target = ops::resolve_rel(&root, &rel_path)?;
    if !target.exists() {
        return Err("找不到这个条目".into());
    }
    reveal_in_file_manager(&target)
}

#[tauri::command]
fn get_index_status(state: State<'_, AppState>) -> IndexStatus {
    state.index.status()
}

/// Background sync. Local writes bump `sync_dirty.seq`, so a change is pushed
/// within a couple of seconds without any user action. The configured interval
/// is only the remote pull cadence.
fn spawn_auto_sync(engine: Arc<sync::SyncEngine>, store: Arc<Store>) {
    std::thread::spawn(move || {
        let mut last_dirty = -1i64;
        // A failed sync leaves `last_sync_at` untouched, so the interval stays
        // "due" forever. Without a backoff the loop would retry every 2s and
        // flood the log; probe the transport at most every 30s while it is down.
        let mut next_attempt = std::time::Instant::now();
        loop {
            std::thread::sleep(Duration::from_secs(2));
            let Ok(state) = engine.state() else { continue };
            if !state.configured || !state.auto_enabled {
                continue;
            }
            let Ok(dirty) = engine.dirty_seq() else {
                continue;
            };
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|duration| duration.as_millis() as i64)
                .unwrap_or(0);
            let interval_due = state.last_sync_at == 0
                || now - state.last_sync_at >= state.auto_minutes * 60 * 1000;
            let dirty_due = dirty != last_dirty;
            if (!dirty_due && !interval_due) || std::time::Instant::now() < next_attempt {
                continue;
            }
            // A retired tunnel leaves a dead loopback address behind. If the
            // known server answers, move to it and keep syncing without the
            // user re-entering anything.
            sync::health::heal_loopback(&engine);
            let Ok(Some(vault)) = store.get_vault() else {
                continue;
            };
            let Ok((server, token)) = engine.credentials() else {
                continue;
            };
            let Ok(transport) = sync::HttpTransport::new(&server, &token) else {
                continue;
            };
            // Only retire the dirty marker after a successful cycle. On failure
            // `last_dirty` stays behind so the change is retried once the
            // backoff expires, instead of waiting for the poll interval.
            match engine.sync_once(&transport, Path::new(&vault)) {
                Ok(_) => last_dirty = dirty,
                Err(error) => {
                    log::warn!("auto sync failed: {error}");
                    next_attempt = std::time::Instant::now() + Duration::from_secs(30);
                }
            }
        }
    });
}

#[tauri::command]
fn sync_status(state: State<'_, AppState>) -> Result<sync::SyncState, String> {
    state.sync.state()
}

/// Probe the configured server and the known fallback. Read-only: unlike
/// `heal_loopback`, this never changes the address, so the settings page can
/// show what is wrong before anything moves.
#[tauri::command]
async fn sync_health(state: State<'_, AppState>) -> Result<sync::HealthReport, String> {
    let engine = state.sync.clone();
    tauri::async_runtime::spawn_blocking(move || sync::health::diagnose(&engine))
        .await
        .map_err(|error| error.to_string())?
}

#[tauri::command]
fn sync_configure(
    state: State<'_, AppState>,
    server_url: String,
    token: String,
    vault_id: String,
) -> Result<(), String> {
    state.sync.configure(&server_url, &token, &vault_id)
}

#[tauri::command]
fn sync_set_auto(state: State<'_, AppState>, enabled: bool, minutes: i64) -> Result<(), String> {
    state.sync.set_auto(enabled, minutes)
}

#[tauri::command]
async fn sync_now(state: State<'_, AppState>) -> Result<sync::SyncReport, String> {
    let engine = state.sync.clone();
    let root = vault_root(&state)?;
    let current = engine.state()?;
    if !current.configured {
        return Err("同步未配置".to_string());
    }
    tauri::async_runtime::spawn_blocking(move || {
        sync::health::heal_loopback(&engine);
        let (server, token) = engine.credentials()?;
        let transport = sync::HttpTransport::new(&server, &token)?;
        engine.sync_once(&transport, &root)
    })
    .await
    .map_err(|error| error.to_string())?
}

#[tauri::command]
async fn sync_create_pairing(
    state: State<'_, AppState>,
    ttl_seconds: Option<i64>,
) -> Result<sync::PairingSession, String> {
    let engine = state.sync.clone();
    tauri::async_runtime::spawn_blocking(move || {
        sync::health::heal_loopback(&engine);
        let current = engine.state()?;
        if !current.configured {
            return Err("同步尚未配置，无法生成手机连接码".to_string());
        }
        let (server, token) = engine.credentials()?;
        sync::pairing::create_pairing_code(&server, &current.vault_id, &token, ttl_seconds)
    })
    .await
    .map_err(|error| error.to_string())?
}

#[tauri::command]
async fn sync_list_devices(state: State<'_, AppState>) -> Result<Vec<sync::PairingDevice>, String> {
    let engine = state.sync.clone();
    tauri::async_runtime::spawn_blocking(move || {
        sync::health::heal_loopback(&engine);
        let current = engine.state()?;
        if !current.configured {
            return Ok(Vec::new());
        }
        let (server, token) = engine.credentials()?;
        sync::pairing::list_devices(&server, &current.vault_id, &token)
    })
    .await
    .map_err(|error| error.to_string())?
}

#[tauri::command]
async fn sync_revoke_device(
    state: State<'_, AppState>,
    device_id: String,
) -> Result<(), String> {
    let engine = state.sync.clone();
    tauri::async_runtime::spawn_blocking(move || {
        sync::health::heal_loopback(&engine);
        let current = engine.state()?;
        if !current.configured {
            return Err("同步尚未配置".to_string());
        }
        let (server, token) = engine.credentials()?;
        sync::pairing::revoke_device(&server, &current.vault_id, &token, &device_id)
    })
    .await
    .map_err(|error| error.to_string())?
}

fn open_whiteboard_window(app: &AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("whiteboard") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
        return Ok(());
    }
    // In dev the page is served by Vite; `WebviewUrl::App` resolves against the
    // bundled dist and leaves a blank webview. Release builds use the bundled
    // whiteboard.html.
    let target = if cfg!(debug_assertions) {
        let url = "http://localhost:1420/whiteboard.html"
            .parse::<url::Url>()
            .map_err(|error| error.to_string())?;
        WebviewUrl::External(url)
    } else {
        WebviewUrl::App("whiteboard.html".into())
    };
    let window = WebviewWindowBuilder::new(app, "whiteboard", target)
        .title("白板")
        .inner_size(1040.0, 760.0)
        .min_inner_size(360.0, 480.0)
        .decorations(false)
        .resizable(true)
        .always_on_top(false)
        .center()
        .build()
        .map_err(|error| error.to_string())?;
    log::info!("whiteboard window created");
    if let Ok(url) = window.url() {
        log::info!("whiteboard url: {url}");
    }
    let _ = window.set_focus();
    Ok(())
}

#[tauri::command]
async fn open_whiteboard(app: AppHandle) -> Result<(), String> {
    // Sync commands run on the event-loop thread; queueing another main-thread
    // task from there deadlocks. An async command runs on a worker, so it can
    // hand webview creation to the event loop safely.
    let handle = app.clone();
    app.run_on_main_thread(move || {
        if let Err(error) = open_whiteboard_window(&handle) {
            log::warn!("whiteboard window unavailable: {error}");
        }
    })
    .map_err(|error| error.to_string())
}

#[tauri::command]
fn whiteboard_board(state: State<'_, AppState>) -> Result<whiteboard::WhiteboardBoard, String> {
    state.whiteboard.board()
}

#[tauri::command]
fn whiteboard_boards(
    state: State<'_, AppState>,
) -> Result<Vec<whiteboard::WhiteboardBoard>, String> {
    state.whiteboard.boards()
}

#[tauri::command]
fn whiteboard_board_create(
    state: State<'_, AppState>,
    name: String,
) -> Result<whiteboard::WhiteboardBoard, String> {
    state.whiteboard.create_board(&name)
}

#[tauri::command]
fn whiteboard_board_rename(
    state: State<'_, AppState>,
    id: String,
    name: String,
) -> Result<whiteboard::WhiteboardBoard, String> {
    state.whiteboard.rename_board(&id, &name)
}

#[tauri::command]
fn whiteboard_board_delete(state: State<'_, AppState>, id: String) -> Result<bool, String> {
    state.whiteboard.delete_board(&id)
}

#[tauri::command]
async fn map_context(
    app: AppHandle,
    state: State<'_, AppState>,
    note_id: String,
    cached_only: Option<bool>,
) -> Result<map_context::MapContext, String> {
    let note = state
        .store
        .get_note(&note_id)?
        .ok_or_else(|| "笔记不存在".to_string())?;
    let settings = state.production.settings();
    let api_key = state.production.store().ai_key(&settings.ai_provider);
    let ai = if api_key.trim().is_empty() {
        None
    } else {
        Some(production::clients::AiConfig {
            provider: settings.ai_provider.clone(),
            protocol: settings.ai_protocol.clone(),
            base_url: settings.ai_base_url.clone(),
            model: settings.ai_model.clone(),
            api_key,
            retries: settings.retries.min(3),
        })
    };
    let data_dir = app
        .path()
        .app_data_dir()
        .map_err(|error| error.to_string())?;
    let mut context =
        map_context::resolve(&data_dir, &note, ai.as_ref(), cached_only.unwrap_or(false)).await?;
    if context.prompt_tokens + context.completion_tokens > 0 {
        let usage = production::Usage {
            prompt_tokens: context.prompt_tokens,
            uncached_input_tokens: context.uncached_input_tokens,
            completion_tokens: context.completion_tokens,
            cached_tokens: context.cached_tokens,
            cache_write_tokens: context.cache_write_tokens,
            reasoning_tokens: context.reasoning_tokens,
            provider_cost: context.provider_cost.unwrap_or(0.0),
            provider_currency: context.provider_currency.clone(),
            currency: "CNY".into(),
            ..production::Usage::default()
        };
        match state
            .production
            .record_ai_usage(
                "map_context",
                &note.meta.title,
                &settings.ai_provider,
                &settings.ai_model,
                &usage,
            )
            .await
        {
            Ok(priced) => {
                context.estimated_cost = priced.estimated_cost;
                context.currency = priced.currency;
                context.priced = priced.priced;
            }
            Err(error) => log::warn!("map context usage was not recorded: {error}"),
        }
    }
    Ok(context)
}

#[tauri::command]
fn map_context_save(
    state: State<'_, AppState>,
    note_id: String,
    context: map_context::MapContextInput,
) -> Result<map_context::MapContext, String> {
    let note = state
        .store
        .get_note(&note_id)?
        .ok_or_else(|| "笔记不存在".to_string())?;
    map_context::save_note(&note, context)
}

#[tauri::command]
fn whiteboard_items(
    state: State<'_, AppState>,
    board_id: String,
) -> Result<Vec<whiteboard::WhiteboardItem>, String> {
    state.whiteboard.items(&board_id)
}

#[tauri::command]
fn whiteboard_item_save(
    state: State<'_, AppState>,
    input: whiteboard::WhiteboardItemInput,
) -> Result<whiteboard::WhiteboardItem, String> {
    state.whiteboard.save(input)
}

#[tauri::command]
fn whiteboard_item_delete(state: State<'_, AppState>, id: String) -> Result<bool, String> {
    state.whiteboard.delete(&id)
}

#[tauri::command(async)]
fn whiteboard_import_image(
    state: State<'_, AppState>,
    path: String,
) -> Result<whiteboard::ImportedImage, String> {
    let root = vault_root(&state)?;
    whiteboard::import_image(Path::new(&root), &path)
}

#[tauri::command(async)]
fn whiteboard_save_image(
    state: State<'_, AppState>,
    data: String,
    ext: String,
) -> Result<whiteboard::ImportedImage, String> {
    let root = vault_root(&state)?;
    whiteboard::save_image_base64(Path::new(&root), &data, &ext)
}

#[tauri::command(async)]
fn whiteboard_asset_data(state: State<'_, AppState>, path: String) -> Result<String, String> {
    let root = vault_root(&state)?;
    whiteboard::asset_data(Path::new(&root), &path)
}

#[tauri::command]
async fn whiteboard_link_preview(url: String) -> whiteboard::LinkPreview {
    whiteboard::link_preview(&url).await
}

#[tauri::command]
async fn whiteboard_image_investigate(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
    mode: String,
    request_id: String,
) -> Result<image_lookup::ImageInvestigation, String> {
    let root = vault_root(&state)?;
    let item = state
        .whiteboard
        .item(&id)?
        .ok_or_else(|| "白板卡片不存在".to_string())?;
    if item.kind != "image" || item.asset_path.trim().is_empty() {
        return Err("这张卡片不是图片".to_string());
    }
    let (bytes, mime) = whiteboard::asset_bytes(Path::new(&root), &item.asset_path)?;
    let settings = state.production.settings();
    let api_key = state.production.store().ai_key(&settings.ai_provider);
    if api_key.trim().is_empty() {
        return Err("还没有配置 AI API Key".to_string());
    }
    let ai = production::clients::AiConfig {
        provider: settings.ai_provider.clone(),
        protocol: settings.ai_protocol.clone(),
        base_url: settings.ai_base_url.clone(),
        model: settings.ai_model.clone(),
        api_key,
        retries: settings.retries.min(3),
    };
    let mut search_key = state
        .production
        .store()
        .get_setting("production.search.api_key")
        .ok()
        .flatten()
        .unwrap_or_default();
    if search_key.trim().is_empty() && settings.search_provider == "deepseek" {
        search_key = state.production.store().ai_key("deepseek");
    }
    let search = if search_key.trim().is_empty() {
        None
    } else {
        Some(production::clients::SearchConfig {
            provider: settings.search_provider.clone(),
            api_key: search_key,
        })
    };
    let progress_app = app.clone();
    image_lookup::investigate(&ai, search.as_ref(), &bytes, mime, &mode, move |step| {
        let payload = serde_json::json!({
            "requestId": request_id,
            "step": step.step,
            "status": step.status,
            "detail": step.detail,
            "count": step.count,
            "ms": step.ms,
        });
        let _ = progress_app.emit_to("whiteboard", "image-investigation-progress", payload);
    })
    .await
}

#[tauri::command(async)]
fn whiteboard_research(
    state: State<'_, AppState>,
    board_id: String,
    item_ids: Vec<String>,
    prompt: String,
) -> Result<whiteboard::ResearchStart, String> {
    let root = vault_root(&state)?;
    let mut items = Vec::new();
    for id in item_ids {
        if let Some(item) = state.whiteboard.item(&id)? {
            if item.kind != "agent" {
                items.push(item);
            }
        }
    }
    if items.is_empty() {
        return Err("先选一张便签、链接或图片".to_string());
    }
    let prompt = if prompt.trim().is_empty() {
        "把选中的内容整理成一份研究笔记：先确认事实，再补充背景和争议，最后给出可继续查的线索。"
    } else {
        prompt.trim()
    };
    let material = whiteboard::research_material(&items);
    let min_x = items
        .iter()
        .map(|item| item.x)
        .fold(f64::INFINITY, f64::min);
    let max_y = items.iter().map(|item| item.y + item.h).fold(0.0, f64::max);
    let board_id = if board_id.trim().is_empty() {
        whiteboard::DEFAULT_BOARD_ID.to_string()
    } else {
        board_id
    };
    let source_ids = items.iter().map(|item| item.id.clone()).collect::<Vec<_>>();
    let agent_data = serde_json::json!({ "sourceItemIds": source_ids }).to_string();
    let agent_item = state.whiteboard.save(whiteboard::WhiteboardItemInput {
        id: String::new(),
        board_id: board_id.clone(),
        kind: "agent".to_string(),
        x: min_x,
        y: max_y + 24.0,
        w: 300.0,
        h: 190.0,
        z: 1_000_000,
        text: prompt.to_string(),
        title: "白板研究".to_string(),
        url: String::new(),
        asset_path: String::new(),
        color: String::new(),
        checked: false,
        note_id: String::new(),
        job_id: String::new(),
        data_json: agent_data.clone(),
    })?;
    let task = prompt.to_string();
    let request = production::StartJobRequest {
        template_id: "whiteboard-research".to_string(),
        title: "白板研究".to_string(),
        source: production::SourceSpec {
            kind: "text".to_string(),
            text: material,
            path: String::new(),
            url: String::new(),
            videos: Vec::new(),
            pages: Vec::new(),
            description: String::new(),
        },
        options: production::JobOptions {
            note_task: task,
            prompt: "白板研究".to_string(),
            destination: "folder".to_string(),
            folder: "待整理".to_string(),
            ..Default::default()
        },
    };
    match state.production.start(Path::new(&root), request) {
        Ok(job) => {
            let item = state
                .whiteboard
                .attach_job(&agent_item.id, &job.id, &agent_data)?;
            Ok(whiteboard::ResearchStart {
                item,
                job_id: job.id,
            })
        }
        Err(error) => {
            let failed = serde_json::json!({
                "sourceItemIds": source_ids,
                "status": "failed",
                "error": error
            })
            .to_string();
            let _ = state.whiteboard.attach_job(&agent_item.id, "", &failed);
            Err(error)
        }
    }
}

#[tauri::command]
fn whiteboard_open_note(app: AppHandle, note_id: String) -> Result<(), String> {
    if note_id.trim().is_empty() {
        return Err("笔记 id 为空".to_string());
    }
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
    app.emit_to("main", "open-note", note_id)
        .map_err(|error| error.to_string())
}

#[tauri::command(async)]
fn get_stats(state: State<'_, AppState>) -> Result<AppStats, String> {
    let vault = state
        .vault
        .lock()
        .map_err(|_| "vault lock poisoned")?
        .clone();
    state.store.stats(vault)
}

fn start_watcher(
    sender: Sender<IndexJob>,
    vault: PathBuf,
    holder: &Mutex<Option<RecommendedWatcher>>,
    sync_engine: Arc<sync::SyncEngine>,
) -> Result<(), String> {
    struct WatchMessage {
        path: PathBuf,
        indexable: bool,
        sync_relevant: bool,
    }

    let (tx, rx) = std::sync::mpsc::channel::<WatchMessage>();
    let watch_root = vault.clone();
    let mut watcher = notify::recommended_watcher(move |result: notify::Result<notify::Event>| {
        if let Ok(event) = result {
            let notify::Event { kind, paths, .. } = event;
            for path in paths {
                // Production writes audio/video frames under `.yebian/production-tmp`.
                // Forwarding those paths made the indexer run a full scan every
                // 450ms, toggling the sidebar's index banner and making the note
                // tree jump. Only forward paths the index can actually own.
                let indexable = watch_path_is_indexable(&watch_root, &path);
                let sync_relevant = watch_path_may_change_sync(&watch_root, &path, &kind);
                if indexable || sync_relevant {
                    let _ = tx.send(WatchMessage {
                        path,
                        indexable,
                        sync_relevant,
                    });
                }
            }
        }
    })
    .map_err(|error| error.to_string())?;

    watcher
        .watch(&vault, RecursiveMode::Recursive)
        .map_err(|error| error.to_string())?;

    let vault = vault.clone();
    std::thread::spawn(move || {
        loop {
            let first = match rx.recv() {
                Ok(message) => message,
                Err(_) => break,
            };
            let mut messages = vec![first];
            loop {
                match rx.recv_timeout(Duration::from_millis(450)) {
                    Ok(message) => messages.push(message),
                    Err(std::sync::mpsc::RecvTimeoutError::Timeout) => break,
                    Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => return,
                }
            }
            let mut paths = Vec::new();
            let mut sync_relevant = false;
            for message in messages {
                if message.indexable {
                    paths.push(message.path);
                }
                sync_relevant |= message.sync_relevant;
            }
            if sync_relevant {
                if let Err(error) = sync_engine.bump_dirty() {
                    log::warn!("could not mark sync dirty: {error}");
                }
            }
            if paths.is_empty() {
                continue;
            }
            paths.sort();
            paths.dedup();
            if sender
                .send(IndexJob::Delta {
                    root: vault.clone(),
                    paths,
                    reply: None,
                })
                .is_err()
            {
                break;
            }
        }
    });

    *holder.lock().map_err(|_| "watcher lock poisoned")? = Some(watcher);
    Ok(())
}

/// True when a filesystem event can change the note index. Runtime folders
/// such as `.yebian` and `.trash` are ignored by the indexer itself, so feeding
/// their paths into an index job only causes redundant full scans.
fn watch_path_is_indexable(root: &Path, path: &Path) -> bool {
    let rel = vault::rel_path(path, root);
    !rel.split('/').any(|part| {
        matches!(
            part,
            ".trash"
                | ".yebian"
                | ".git"
                | ".obsidian"
                | "node_modules"
                | "target"
                | "Attachments"
                | "90-Templates"
        )
    })
}

/// True when a filesystem event can change anything the sync engine mirrors.
/// Unlike the indexer, sync owns Markdown/JSON/images anywhere in the vault
/// (including `Attachments` and `90-Templates`), and it also tracks folders.
fn watch_path_may_change_sync(root: &Path, path: &Path, kind: &notify::EventKind) -> bool {
    use notify::event::{EventKind, ModifyKind};

    let rel = vault::rel_path(path, root);
    let parts: Vec<&str> = rel
        .split('/')
        .filter(|part| !part.is_empty() && *part != ".")
        .collect();
    if parts.is_empty() {
        // An event on the vault root itself can mean a child was replaced.
        return true;
    }
    if parts
        .iter()
        .any(|part| part.starts_with('.') || matches!(*part, "node_modules" | "target"))
    {
        return false;
    }
    let extension = path.extension().and_then(|value| value.to_str());
    if extension.is_some_and(sync::engine::syncable_extension) {
        return true;
    }
    match kind {
        EventKind::Access(_) => false,
        // Structural events may target folders, whose names carry no reliable
        // extension, and removed/renamed paths may already be gone.
        EventKind::Create(_) | EventKind::Remove(_) | EventKind::Modify(ModifyKind::Name(_)) => {
            true
        }
        // Content/metadata changes on unsyncable attachments (PDF, audio) are
        // ignored; a directory modification has no extension or is on disk.
        EventKind::Modify(_) => match extension {
            None => true,
            Some(_) => path.is_dir(),
        },
        EventKind::Any | EventKind::Other => true,
    }
}

fn find_sample_vault(app: &tauri::App) -> Option<String> {
    let mut candidates = Vec::new();
    if let Ok(resource_dir) = app.path().resource_dir() {
        candidates.push(resource_dir.join("sample-vault"));
    }
    candidates.push(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../sample-vault"));
    candidates
        .into_iter()
        .find(|path| path.is_dir())
        .map(|path| vault::display_path(&path))
}

#[tauri::command(async)]
fn open_external_url(url: String) -> Result<(), String> {
    let lower = url.trim().to_ascii_lowercase();
    if !(lower.starts_with("http://") || lower.starts_with("https://")) {
        return Err("只允许打开 http/https 链接".into());
    }
    #[cfg(target_os = "windows")]
    {
        // `explorer.exe <url>` falls back to the Documents folder for URLs that
        // carry a query string (the `?` makes explorer treat it as a bad path),
        // which is exactly what bilibili share links look like. ShellExecuteW is
        // the API explorer itself is supposed to reach.
        use windows_sys::Win32::UI::Shell::ShellExecuteW;

        let wide =
            |value: &str| -> Vec<u16> { value.encode_utf16().chain(std::iter::once(0)).collect() };
        let operation = wide("open");
        let target = wide(url.trim());
        let result = unsafe {
            ShellExecuteW(
                std::ptr::null_mut(),
                operation.as_ptr(),
                target.as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                1, // SW_SHOWNORMAL
            )
        };
        // ShellExecuteW returns a value <= 32 on failure; the low codes are documented errors.
        if result as isize <= 32 {
            return Err(format!(
                "无法打开链接（ShellExecute 返回 {}）",
                result as isize
            ));
        }
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(url.trim())
            .spawn()
            .map_err(|error| error.to_string())?;
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        std::process::Command::new("xdg-open")
            .arg(url.trim())
            .spawn()
            .map_err(|error| error.to_string())?;
    }
    Ok(())
}

#[tauri::command]
fn production_providers(state: State<'_, AppState>) -> Vec<production::ProviderPreset> {
    state.production.providers()
}

#[tauri::command]
async fn production_models(
    state: State<'_, AppState>,
    provider: String,
    base_url: String,
    api_key: String,
) -> Result<production::ModelList, String> {
    state
        .production
        .models(&provider, &base_url, &api_key)
        .await
}

#[tauri::command]
async fn production_price(
    state: State<'_, AppState>,
    provider: String,
    model: String,
) -> Result<Option<production::PriceQuote>, String> {
    Ok(state.production.price(&provider, &model).await)
}

#[tauri::command]
async fn production_balance(
    state: State<'_, AppState>,
    provider: String,
    base_url: String,
    api_key: String,
) -> Result<production::BalanceResult, String> {
    state
        .production
        .balance(&provider, &base_url, &api_key)
        .await
}

#[tauri::command]
async fn production_usage_summary(state: State<'_, AppState>) -> Result<serde_json::Value, String> {
    state.production.usage_summary()
}

#[tauri::command]
async fn production_asr_usage(
    state: State<'_, AppState>,
    days: u32,
) -> Result<production::AsrUsageSummary, String> {
    state.production.asr_usage(days).await
}

#[tauri::command]
fn production_templates(state: State<'_, AppState>) -> Vec<production::TemplateInfo> {
    state.production.templates()
}

#[tauri::command]
fn production_settings(state: State<'_, AppState>) -> production::ProductionSettings {
    state.production.settings()
}

#[tauri::command]
fn production_visual_skills(state: State<'_, AppState>) -> Vec<production::VisualSkillInfo> {
    state.production.visual_skills()
}

#[tauri::command]
fn production_import_visual_skill(
    state: State<'_, AppState>,
    path: String,
) -> Result<production::VisualSkillInfo, String> {
    state.production.import_visual_skill(Path::new(&path))
}

#[tauri::command]
fn production_open_visual_skills_dir(state: State<'_, AppState>) -> Result<String, String> {
    state.production.open_visual_skills_dir()
}

#[tauri::command]
async fn production_rerun_visual(
    state: State<'_, AppState>,
    input: production::VisualRerunInput,
) -> Result<production::VisualRerunResult, String> {
    let root = vault_root(&state)?;
    state.production.rerun_visual(&root, input).await
}

#[tauri::command]
fn production_refresh_visual_style(
    state: State<'_, AppState>,
    input: production::VisualRerunInput,
) -> Result<production::VisualRerunResult, String> {
    let root = vault_root(&state)?;
    state.production.refresh_visual_style(&root, input)
}

#[tauri::command(async)]
fn production_save_settings(
    state: State<'_, AppState>,
    input: production::SaveSettings,
) -> Result<production::ProductionSettings, String> {
    state.production.save_settings(&input)
}

#[tauri::command]
async fn production_screen_ocr(
    state: State<'_, AppState>,
    path: String,
    model: Option<String>,
) -> Result<String, String> {
    state
        .production
        .screen_ocr(Path::new(&path), model.as_deref())
        .await
}

#[tauri::command(async)]
fn production_list(state: State<'_, AppState>) -> Result<Vec<production::Job>, String> {
    let root = vault_root(&state)?;
    state.production.list(&root)
}

#[tauri::command(async)]
fn production_get(
    state: State<'_, AppState>,
    id: String,
) -> Result<Option<production::JobDetail>, String> {
    state.production.detail(&id)
}

#[tauri::command(async)]
fn production_run_graph(
    state: State<'_, AppState>,
    id: String,
) -> Result<production::RunGraph, String> {
    state.production.run_graph(&id)
}

#[tauri::command(async)]
fn production_run_snapshot(
    state: State<'_, AppState>,
    id: String,
    after_log_id: i64,
) -> Result<serde_json::Value, String> {
    state.production.run_snapshot(&id, after_log_id)
}

#[tauri::command(async)]
fn production_artifact_text(state: State<'_, AppState>, id: i64) -> Result<String, String> {
    state.production.artifact_text(id)
}

#[tauri::command]
async fn production_test_model(
    state: State<'_, AppState>,
    provider: String,
    base_url: String,
    model: String,
    api_key: String,
) -> Result<production::TestModelResult, String> {
    state
        .production
        .test_model(&provider, &base_url, &model, &api_key)
        .await
}

#[tauri::command]
fn production_versions(
    state: State<'_, AppState>,
    note_id: String,
) -> Result<Vec<production::VersionEntry>, String> {
    let root = vault_root(&state)?;
    state.production.versions(&root, &note_id)
}

#[tauri::command(async)]
fn production_duplicate_notes(
    state: State<'_, AppState>,
    note_id: String,
    note_path: Option<String>,
) -> Result<Vec<production::DuplicateNote>, String> {
    let root = vault_root(&state)?;
    let mut notes = state
        .production
        .duplicate_notes_at(&root, &note_id, note_path.as_deref())?;
    for note in &mut notes {
        note.annotation_count = state
            .store
            .list_annotations(&note.note_id)
            .map(|items| items.len())
            .unwrap_or(0);
    }
    Ok(notes)
}

#[tauri::command(async)]
fn production_consolidate_versions(
    state: State<'_, AppState>,
    note_id: String,
    note_path: Option<String>,
) -> Result<production::VersionConsolidationReport, String> {
    let root = vault_root(&state)?;
    let duplicates = state
        .production
        .duplicate_notes_at(&root, &note_id, note_path.as_deref())?;
    let mut blocked = Vec::new();
    for duplicate in duplicates {
        if duplicate.note_id == note_id {
            continue;
        }
        let has_annotations = state
            .store
            .list_annotations(&duplicate.note_id)
            .map(|items| !items.is_empty())
            .unwrap_or(true);
        if has_annotations && !blocked.contains(&duplicate.note_id) {
            blocked.push(duplicate.note_id);
        }
    }
    state
        .production
        .consolidate_versions_at(&root, &note_id, note_path.as_deref(), &blocked)
}

#[tauri::command]
fn production_version_content(
    state: State<'_, AppState>,
    note_id: String,
    version_id: String,
) -> Result<String, String> {
    let root = vault_root(&state)?;
    state
        .production
        .version_content(&root, &note_id, &version_id)
}

#[tauri::command(async)]
fn production_version_annotate(
    state: State<'_, AppState>,
    note_id: String,
    version_id: String,
    note: String,
) -> Result<(), String> {
    let root = vault_root(&state)?;
    state
        .production
        .annotate_version(&root, &note_id, &version_id, &note)
}

#[tauri::command(async)]
fn production_restore_version(
    state: State<'_, AppState>,
    note_id: String,
    version_id: String,
) -> Result<String, String> {
    let root = vault_root(&state)?;
    state
        .production
        .restore_version(&root, &note_id, &version_id)
}

#[tauri::command(async)]
fn production_conflict_check(
    state: State<'_, AppState>,
    request: production::StartJobRequest,
) -> Result<Option<production::ConflictInfo>, String> {
    let root = vault_root(&state)?;
    state.production.conflict_check(&root, &request)
}

#[tauri::command(async)]
fn production_start(
    state: State<'_, AppState>,
    request: production::StartJobRequest,
) -> Result<production::Job, String> {
    let root = vault_root(&state)?;
    state.production.start(&root, request)
}

#[tauri::command(async)]
fn production_expand_start(
    state: State<'_, AppState>,
    input: production::expand::ExpandStartInput,
) -> Result<production::Job, String> {
    let root = vault_root(&state)?;
    let request = production::expand::build_request(Path::new(&root), &input)?;
    state.production.start(Path::new(&root), request)
}

#[tauri::command(async)]
fn production_expand_tree(
    state: State<'_, AppState>,
    note_id: String,
    note_path: Option<String>,
) -> Result<production::expand::ExpandTree, String> {
    let root = vault_root(&state)?;
    production::expand::tree(
        Path::new(&root),
        &note_id,
        note_path.as_deref().unwrap_or(""),
    )
}

#[tauri::command(async)]
fn production_expand_create(
    state: State<'_, AppState>,
    input: production::expand::ExpandCreateInput,
) -> Result<production::expand::ExpandCreated, String> {
    let root = vault_root(&state)?;
    let root_path = Path::new(&root);
    let created = production::expand::create_child(root_path, &input)?;
    let abs = root_path.join(created.rel_path.replace('/', std::path::MAIN_SEPARATOR_STR));
    if let Err(error) = state.index.delta_wait(root_path, vec![abs]) {
        log::warn!("index after expand create failed: {error}");
    }
    Ok(created)
}

#[tauri::command(async)]
fn production_expand_rename(
    state: State<'_, AppState>,
    note_id: String,
    note_path: String,
    title: String,
) -> Result<String, String> {
    let root = vault_root(&state)?;
    let root_path = Path::new(&root);
    let renamed = production::expand::rename_title(root_path, &note_id, &note_path, &title)?;
    if !note_path.trim().is_empty() {
        let abs = root_path.join(note_path.replace('/', std::path::MAIN_SEPARATOR_STR));
        if let Err(error) = state.index.delta_wait(root_path, vec![abs]) {
            log::warn!("index after expand rename failed: {error}");
        }
    }
    Ok(renamed)
}

#[tauri::command(async)]
fn production_expand_search(
    state: State<'_, AppState>,
    note_id: String,
    note_path: String,
    query: String,
) -> Result<Vec<production::expand::ExpandSearchHit>, String> {
    let root = vault_root(&state)?;
    production::expand::search(Path::new(&root), &note_id, &note_path, &query)
}

#[tauri::command(async)]
fn production_expand_set_status(
    state: State<'_, AppState>,
    note_id: String,
    note_path: String,
    resolved: bool,
) -> Result<(), String> {
    let root = vault_root(&state)?;
    production::expand::set_status(Path::new(&root), &note_id, &note_path, resolved)
}

#[tauri::command(async)]
fn production_expand_reorder(
    state: State<'_, AppState>,
    parent_id: String,
    note_ids: Vec<String>,
) -> Result<(), String> {
    let root = vault_root(&state)?;
    production::expand::reorder_children(Path::new(&root), &parent_id, &note_ids)
}

#[tauri::command(async)]
fn production_expand_reparent(
    state: State<'_, AppState>,
    note_id: String,
    note_path: String,
    new_parent_id: String,
    new_parent_path: String,
) -> Result<(), String> {
    let root = vault_root(&state)?;
    production::expand::reparent(
        Path::new(&root),
        &note_id,
        &note_path,
        &new_parent_id,
        &new_parent_path,
    )
}

#[tauri::command(async)]
fn production_expand_delete(
    state: State<'_, AppState>,
    note_id: String,
    note_path: String,
    cascade: bool,
) -> Result<production::expand::ExpandDeleteResult, String> {
    let root = vault_root(&state)?;
    let root_path = Path::new(&root);
    let result = production::expand::delete(root_path, &note_id, &note_path, cascade)?;
    if !result.deleted.is_empty() {
        let affected: Vec<String> = result
            .deleted
            .iter()
            .map(|entry| entry.rel_path.clone())
            .collect();
        if let Err(error) = state.index.remove_wait(root_path, affected) {
            log::warn!("index after expand delete failed: {error}");
        }
    }
    if !result.promoted.is_empty() {
        let promoted: Vec<std::path::PathBuf> = result
            .promoted
            .iter()
            .map(|child| root_path.join(child.rel_path.replace('/', std::path::MAIN_SEPARATOR_STR)))
            .collect();
        if let Err(error) = state.index.delta_wait(root_path, promoted) {
            log::warn!("index after expand promote failed: {error}");
        }
    }
    Ok(result)
}

#[tauri::command(async)]
fn production_cancel(state: State<'_, AppState>, id: String) -> Result<(), String> {
    state.production.cancel(&id)
}

#[tauri::command(async)]
fn production_resume_info(
    state: State<'_, AppState>,
    id: String,
) -> Result<production::ResumeInfo, String> {
    let root = vault_root(&state)?;
    state.production.resume_info(&root, &id)
}

#[tauri::command(async)]
fn production_resume(state: State<'_, AppState>, id: String) -> Result<production::Job, String> {
    let root = vault_root(&state)?;
    state.production.resume(&root, &id)
}

#[tauri::command(async)]
fn production_retry(state: State<'_, AppState>, id: String) -> Result<production::Job, String> {
    let root = vault_root(&state)?;
    state.production.retry(&root, &id)
}

#[tauri::command(async)]
fn production_retry_prompt(
    state: State<'_, AppState>,
    id: String,
    prompt: String,
) -> Result<production::Job, String> {
    let root = vault_root(&state)?;
    state
        .production
        .retry_with_prompt(&root, &id, Some(&prompt))
}

#[tauri::command(async)]
fn production_rename(
    state: State<'_, AppState>,
    id: String,
    title: String,
) -> Result<production::Job, String> {
    state.production.rename(&id, &title)
}

#[tauri::command(async)]
fn production_delete(state: State<'_, AppState>, id: String) -> Result<(), String> {
    let root = state
        .vault
        .lock()
        .ok()
        .and_then(|vault| vault.clone())
        .map(std::path::PathBuf::from);
    state.production.delete(root.as_deref(), &id)
}

#[tauri::command(async)]
fn production_prompts(state: State<'_, AppState>) -> Result<Vec<production::PromptEntry>, String> {
    state.production.prompts()
}

#[tauri::command(async)]
fn production_save_prompt(
    state: State<'_, AppState>,
    prompt: production::PromptEntry,
) -> Result<production::PromptEntry, String> {
    state.production.save_prompt(prompt)
}

#[tauri::command(async)]
fn production_delete_prompt(state: State<'_, AppState>, id: String) -> Result<(), String> {
    state.production.delete_prompt(&id)
}

#[tauri::command]
fn production_prompt_versions(
    state: State<'_, AppState>,
    prompt_id: String,
) -> Result<Vec<production::PromptVersion>, String> {
    state.production.prompt_versions(&prompt_id)
}

#[tauri::command]
fn production_prompt_version(
    state: State<'_, AppState>,
    prompt_id: String,
    version: i64,
) -> Result<production::PromptVersion, String> {
    state.production.prompt_version(&prompt_id, version)
}

#[tauri::command]
fn production_restore_prompt_version(
    state: State<'_, AppState>,
    prompt_id: String,
    version: i64,
) -> Result<production::PromptEntry, String> {
    state.production.restore_prompt_version(&prompt_id, version)
}

#[tauri::command]
fn production_model_prices(
    state: State<'_, AppState>,
) -> Result<Vec<production::ModelPrice>, String> {
    state.production.model_prices()
}

#[tauri::command]
fn production_set_model_price(
    state: State<'_, AppState>,
    provider: String,
    model: String,
    input_cny: f64,
    output_cny: f64,
) -> Result<production::ModelPrice, String> {
    state
        .production
        .set_model_price(&provider, &model, input_cny, output_cny)
}

#[tauri::command]
fn production_delete_model_price(
    state: State<'_, AppState>,
    provider: String,
    model: String,
) -> Result<(), String> {
    state.production.delete_model_price(&provider, &model)
}

#[tauri::command]
async fn production_bili_login_start(
    state: State<'_, AppState>,
) -> Result<production::BiliLoginStart, String> {
    state.production.bili_login_start().await
}

#[tauri::command]
async fn production_bili_login_poll(
    state: State<'_, AppState>,
    key: String,
) -> Result<production::BiliLoginPoll, String> {
    state.production.bili_login_poll(&key).await
}

#[tauri::command(async)]
fn production_bili_logout(state: State<'_, AppState>) -> Result<(), String> {
    state.production.bili_logout()
}

#[tauri::command]
fn production_bili_account(state: State<'_, AppState>) -> Option<production::BiliAccount> {
    state.production.bili_account()
}

#[tauri::command]
async fn production_bili_favorites(
    state: State<'_, AppState>,
) -> Result<Vec<production::BiliFolder>, String> {
    state.production.bili_favorites().await
}

#[tauri::command]
async fn production_bili_followings(
    state: State<'_, AppState>,
    page: Option<u32>,
) -> Result<production::BiliFollowingPage, String> {
    state.production.bili_followings(page.unwrap_or(1)).await
}

#[tauri::command]
async fn production_bili_folder_videos(
    state: State<'_, AppState>,
    media_id: i64,
    page: Option<u32>,
) -> Result<production::BiliVideoPage, String> {
    state
        .production
        .bili_folder_videos(media_id, page.unwrap_or(1))
        .await
}

#[tauri::command]
async fn production_bili_watch_later(
    state: State<'_, AppState>,
) -> Result<Vec<production::BiliVideoRef>, String> {
    state.production.bili_watch_later().await
}

#[tauri::command]
async fn production_bili_history(
    state: State<'_, AppState>,
) -> Result<Vec<production::BiliVideoRef>, String> {
    state.production.bili_history().await
}

#[tauri::command]
async fn production_bili_preview(
    state: State<'_, AppState>,
    url: String,
) -> Result<production::BiliVideoPreview, String> {
    state.production.bili_preview(&url).await
}

#[tauri::command(async)]
async fn production_up_lookup(query: String) -> Result<production::BiliUpProfile, String> {
    let mid = production::subscriptions::parse_mid(&query)?;
    production::clients::fetch_bili_up_profile(mid).await
}

#[tauri::command(async)]
fn production_subscriptions(
    state: State<'_, AppState>,
) -> Result<Vec<production::Subscription>, String> {
    let root = vault_root(&state)?;
    state
        .production
        .store()
        .list_subscriptions(&root.to_string_lossy())
}

#[tauri::command]
async fn production_subscription_save(
    state: State<'_, AppState>,
    input: production::SubscriptionInput,
) -> Result<production::Subscription, String> {
    let root = vault_root(&state)?;
    let service = state.production.clone();
    drop(state);
    let mut input = input;
    if let Some(raw) = input.target_folder.as_deref() {
        let folder = production::normalize_target_folder(raw)?;
        production::ensure_target_folder(&root, &folder)?;
        input.target_folder = Some(folder);
    }
    if input.id.trim().is_empty() {
        return production::subscriptions::create(&service, &root, input).await;
    }
    let existing = service
        .store()
        .get_subscription(&input.id)?
        .ok_or_else(|| "订阅不存在".to_string())?;
    if !existing.vault_path.is_empty() && existing.vault_path != root.to_string_lossy() {
        return Err("这个订阅属于另一个笔记库".into());
    }
    if input.mid <= 0 {
        input.mid = existing.mid;
    }
    if input.name.trim().is_empty() {
        input.name = existing.name;
    }
    if input.avatar.trim().is_empty() {
        input.avatar = existing.avatar;
    }
    if input.template_id.trim().is_empty() {
        input.template_id = existing.template_id;
    }
    if input.prompt.trim().is_empty() {
        input.prompt = existing.prompt;
    }
    service
        .store()
        .save_subscription(&root.to_string_lossy(), &input)
}

#[tauri::command(async)]
fn production_subscription_delete(state: State<'_, AppState>, id: String) -> Result<(), String> {
    let root = vault_root(&state)?;
    state
        .production
        .store()
        .delete_subscription(&root.to_string_lossy(), &id)
}

#[tauri::command(async)]
fn production_subscription_seen(
    state: State<'_, AppState>,
    id: String,
) -> Result<Vec<production::SeenVideo>, String> {
    let root = vault_root(&state)?;
    let sub = state
        .production
        .store()
        .get_subscription(&id)?
        .ok_or_else(|| "订阅不存在".to_string())?;
    if !sub.vault_path.is_empty() && sub.vault_path != root.to_string_lossy() {
        return Err("这个订阅属于另一个笔记库".into());
    }
    state
        .production
        .store()
        .recent_seen(&root.to_string_lossy(), sub.mid, 50)
}

#[tauri::command]
async fn production_subscription_check(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> Result<production::SubscriptionCheckResult, String> {
    let root = vault_root(&state)?;
    let service = state.production.clone();
    drop(state);
    production::subscriptions::check_now(&app, &service, &root, &id).await
}

#[tauri::command(async)]
fn production_auto_settings(state: State<'_, AppState>) -> production::AutoSettings {
    state.production.auto_settings()
}

#[tauri::command(async)]
fn production_auto_health(state: State<'_, AppState>) -> Result<production::AutoHealth, String> {
    let root = vault_root(&state)?;
    state.production.auto_health(&root)
}

#[tauri::command(async)]
fn production_save_auto_settings(
    state: State<'_, AppState>,
    input: production::SaveAutoSettings,
) -> Result<production::AutoSettings, String> {
    state.production.save_auto_settings(&input)
}

#[tauri::command(async)]
fn production_facts(
    state: State<'_, AppState>,
    status: Option<String>,
    query: Option<String>,
    limit: Option<usize>,
) -> Result<Vec<production::Fact>, String> {
    state.production.list_facts(
        status.as_deref().unwrap_or(""),
        query.as_deref().unwrap_or(""),
        limit.unwrap_or(100),
    )
}

#[tauri::command(async)]
fn production_trace_note(
    state: State<'_, AppState>,
    input: production::TraceNoteInput,
) -> Result<production::Job, String> {
    let root = vault_root(&state)?;
    state.production.start_trace_note(&root, input)
}

#[tauri::command(async)]
async fn production_trace_agent_probe(
    state: State<'_, AppState>,
    input: production::TraceAgentInput,
) -> Result<production::trace_agent::TraceAgentReport, String> {
    state.production.trace_agent_probe(input).await
}

#[tauri::command(async)]
async fn production_cite_note(
    state: State<'_, AppState>,
    input: production::CiteNoteInput,
) -> Result<production::CiteReport, String> {
    state.production.cite_note(input).await
}

#[tauri::command(async)]
fn production_note_citations(
    state: State<'_, AppState>,
    note_id: String,
) -> Result<Vec<production::NoteCitation>, String> {
    state.production.note_citations(&note_id)
}

#[tauri::command(async)]
fn production_all_note_citations(
    state: State<'_, AppState>,
    limit: Option<u32>,
) -> Result<Vec<production::NoteCitation>, String> {
    state
        .production
        .all_note_citations(limit.unwrap_or(500) as usize)
}

#[tauri::command(async)]
fn production_note_citation_delete(state: State<'_, AppState>, id: String) -> Result<(), String> {
    state.production.delete_note_citation(&id)
}

#[tauri::command(async)]
fn production_note_citation_add(
    state: State<'_, AppState>,
    input: production::NoteCitationInput,
) -> Result<production::NoteCitation, String> {
    state.production.add_note_citation(input)
}

#[tauri::command(async)]
fn production_note_citation_set_original(
    state: State<'_, AppState>,
    id: String,
    text: String,
    url: Option<String>,
) -> Result<production::NoteCitation, String> {
    state
        .production
        .set_note_citation_original(&id, &text, url.as_deref())
}

#[tauri::command(async)]
async fn production_cite_fill_original(
    state: State<'_, AppState>,
    id: String,
) -> Result<production::FillOriginalReport, String> {
    state.production.fill_citation_original(&id).await
}

#[tauri::command]
async fn production_history_search(
    query: String,
) -> Result<production::SourceSearchResult, String> {
    Ok(production::source_search::search(&query).await)
}

#[tauri::command(async)]
fn production_sources(
    state: State<'_, AppState>,
    query: Option<String>,
    source_type: Option<String>,
    limit: Option<usize>,
) -> Result<Vec<production::Source>, String> {
    state.production.history().list_sources(
        query.as_deref().unwrap_or(""),
        source_type.as_deref().unwrap_or(""),
        limit.unwrap_or(100),
    )
}

#[tauri::command(async)]
fn production_source(
    state: State<'_, AppState>,
    id: String,
    query: Option<String>,
    limit: Option<usize>,
    offset: Option<usize>,
) -> Result<production::SourcePage, String> {
    state
        .production
        .history()
        .get_source_page(
            &id,
            query.as_deref().unwrap_or(""),
            limit.unwrap_or(50),
            offset.unwrap_or(0),
        )?
        .ok_or_else(|| "史料不存在".to_string())
}

#[tauri::command(async)]
fn production_source_reader(
    state: State<'_, AppState>,
    id: String,
    query: Option<String>,
    page: Option<usize>,
    page_size: Option<usize>,
) -> Result<production::SourceReaderPage, String> {
    state
        .production
        .history()
        .get_source_reader(
            &id,
            query.as_deref().unwrap_or(""),
            page.unwrap_or(1),
            page_size.unwrap_or(200),
        )?
        .ok_or_else(|| "史料不存在".to_string())
}

#[tauri::command(async)]
fn production_source_chapters(
    state: State<'_, AppState>,
    id: String,
) -> Result<Vec<production::SourceChapter>, String> {
    state.production.history().source_chapters(&id)
}

#[tauri::command(async)]
fn production_source_save(
    state: State<'_, AppState>,
    input: production::SourceInput,
) -> Result<production::Source, String> {
    state.production.history().save_source(input)
}

#[tauri::command(async)]
fn production_local_corpus_import(
    state: State<'_, AppState>,
    input: production::LocalCorpusInput,
) -> Result<production::LocalCorpusReport, String> {
    state.production.history().import_local_work(
        &input.work_title,
        &input.section_title,
        &input.chapter,
        &input.author,
        &input.era,
        &input.text,
    )
}

#[tauri::command(async)]
fn production_source_passage_save(
    state: State<'_, AppState>,
    input: production::PassageInput,
) -> Result<production::SourcePassage, String> {
    state.production.history().save_passage(input)
}

#[tauri::command(async)]
fn production_source_passage_delete(state: State<'_, AppState>, id: String) -> Result<(), String> {
    state.production.history().delete_passage(&id)
}

#[tauri::command(async)]
fn production_source_delete(state: State<'_, AppState>, id: String) -> Result<(), String> {
    state.production.history().delete_source(&id)
}

#[tauri::command(async)]
fn production_fact_citations(
    state: State<'_, AppState>,
    fact_id: String,
) -> Result<Vec<production::FactCitation>, String> {
    state.production.history().fact_citations(&fact_id)
}

#[tauri::command(async)]
fn production_citation_save(
    state: State<'_, AppState>,
    input: production::CitationInput,
) -> Result<production::FactCitation, String> {
    state.production.history().save_citation(input)
}

#[tauri::command(async)]
fn production_citation_delete(state: State<'_, AppState>, id: String) -> Result<(), String> {
    state.production.history().delete_citation(&id)
}

#[tauri::command(async)]
fn production_events(
    state: State<'_, AppState>,
    query: Option<String>,
    limit: Option<usize>,
) -> Result<Vec<production::HistoryEvent>, String> {
    state
        .production
        .history()
        .list_events(query.as_deref().unwrap_or(""), limit.unwrap_or(100))
}

#[tauri::command(async)]
fn production_event(
    state: State<'_, AppState>,
    id: String,
) -> Result<production::EventDetail, String> {
    state
        .production
        .history()
        .get_event(&id)?
        .ok_or_else(|| "事件不存在".to_string())
}

#[tauri::command(async)]
fn production_event_save(
    state: State<'_, AppState>,
    input: production::EventInput,
) -> Result<production::HistoryEvent, String> {
    state.production.history().save_event(input)
}

#[tauri::command(async)]
fn production_fact_event_set(
    state: State<'_, AppState>,
    fact_id: String,
    event_id: String,
) -> Result<(), String> {
    state
        .production
        .history()
        .set_fact_event(&fact_id, &event_id)
}

#[tauri::command(async)]
fn production_fact_history_set(
    state: State<'_, AppState>,
    fact_id: String,
    historical_status: String,
    claim_kind: Option<String>,
) -> Result<(), String> {
    state.production.history().set_fact_history(
        &fact_id,
        &historical_status,
        claim_kind.as_deref().unwrap_or(""),
    )
}

#[tauri::command(async)]
fn production_fact(state: State<'_, AppState>, id: String) -> Result<production::Fact, String> {
    state.production.get_fact_required(&id)
}

#[tauri::command(async)]
fn production_fact_domain_set(
    state: State<'_, AppState>,
    fact_id: String,
    domain: String,
) -> Result<production::Fact, String> {
    state.production.set_fact_domain(&fact_id, &domain)
}

#[tauri::command]
async fn production_fact_history_ingest(
    state: State<'_, AppState>,
    id: String,
    force: Option<bool>,
) -> Result<production::HistoryIngestReport, String> {
    let service = state.production.clone();
    drop(state);
    service
        .ingest_fact_history(&id, force.unwrap_or(false))
        .await
}

#[tauri::command(async)]
fn production_fact_history_candidates(
    state: State<'_, AppState>,
    fact_id: String,
) -> Result<Vec<production::HistoryCandidate>, String> {
    state.production.history().candidates_for_fact(&fact_id)
}

#[tauri::command(async)]
fn production_history_candidate_search(
    state: State<'_, AppState>,
    query: String,
    limit: Option<usize>,
) -> Result<Vec<production::HistoryCandidate>, String> {
    state
        .production
        .history()
        .search_candidates(&query, limit.unwrap_or(20))
}

#[tauri::command(async)]
fn production_history_candidates_all(
    state: State<'_, AppState>,
    status: Option<String>,
    limit: Option<usize>,
) -> Result<Vec<production::HistoryCandidate>, String> {
    state.production.history().list_candidates(
        status.as_deref().unwrap_or("candidate"),
        limit.unwrap_or(500),
    )
}

#[tauri::command]
async fn production_fact_history_candidate_import(
    state: State<'_, AppState>,
    candidate_id: String,
    text: String,
) -> Result<production::HistoryCandidate, String> {
    let service = state.production.clone();
    drop(state);
    service.import_history_candidate(&candidate_id, &text).await
}

#[tauri::command(async)]
fn production_fact_checks(
    state: State<'_, AppState>,
    id: String,
    limit: Option<usize>,
) -> Result<Vec<production::FactCheck>, String> {
    state.production.fact_checks(&id, limit.unwrap_or(30))
}

#[tauri::command(async)]
fn production_merge_fact(
    state: State<'_, AppState>,
    target_id: String,
    source_id: String,
) -> Result<production::Fact, String> {
    state.production.merge_fact(&target_id, &source_id)
}

#[tauri::command(async)]
fn production_fact_merges(
    state: State<'_, AppState>,
    limit: Option<usize>,
) -> Result<Vec<production::FactMerge>, String> {
    state.production.list_fact_merges(limit.unwrap_or(20))
}

#[tauri::command(async)]
fn production_fact_split(
    state: State<'_, AppState>,
    id: String,
    children: Vec<String>,
) -> Result<production::FactSplit, String> {
    state.production.split_fact(&id, &children)
}

#[tauri::command(async)]
fn production_fact_split_info(
    state: State<'_, AppState>,
    id: String,
) -> Result<Option<production::FactSplit>, String> {
    state.production.fact_split(&id)
}

#[tauri::command(async)]
fn production_fact_split_undo(
    state: State<'_, AppState>,
    split_id: String,
) -> Result<production::FactSplit, String> {
    state.production.undo_fact_split(&split_id)
}

#[tauri::command(async)]
fn production_undo_fact_merge(
    state: State<'_, AppState>,
    id: String,
) -> Result<production::Fact, String> {
    state.production.undo_fact_merge(&id)
}

#[tauri::command(async)]
fn production_fact_conflict_resolutions(
    state: State<'_, AppState>,
) -> Result<Vec<production::FactConflictResolution>, String> {
    state.production.conflict_resolutions()
}

#[tauri::command(async)]
fn production_fact_conflict_resolve(
    state: State<'_, AppState>,
    input: production::ConflictResolutionInput,
) -> Result<production::FactConflictResolution, String> {
    state.production.save_conflict_resolution(&input)
}

#[tauri::command(async)]
fn production_fact_reviews(
    state: State<'_, AppState>,
) -> Result<Vec<production::FactReview>, String> {
    state.production.fact_reviews()
}

#[tauri::command(async)]
fn production_fact_review_set(
    state: State<'_, AppState>,
    fact_id: String,
    status: String,
    note: Option<String>,
) -> Result<Option<production::FactReview>, String> {
    state
        .production
        .set_fact_review(&fact_id, &status, note.as_deref().unwrap_or(""))
}

#[tauri::command]
async fn production_verify_fact(
    state: State<'_, AppState>,
    id: String,
) -> Result<production::Fact, String> {
    let service = state.production.clone();
    drop(state);
    service.verify_fact(&id).await
}

#[tauri::command(async)]
fn production_note_facts(
    state: State<'_, AppState>,
    note_id: String,
    run_id: Option<String>,
) -> Result<Vec<production::Fact>, String> {
    state
        .production
        .facts_for_note(&note_id, run_id.as_deref().unwrap_or(""))
}

#[tauri::command(async)]
fn production_data_usage(state: State<'_, AppState>) -> Result<serde_json::Value, String> {
    let root = vault_root(&state)?;
    state.production.data_usage(&root)
}

#[tauri::command(async)]
fn production_clear_temp(
    state: State<'_, AppState>,
) -> Result<production::ClearTempResult, String> {
    let root = vault_root(&state)?;
    state.production.clear_temp(&root)
}

#[tauri::command(async)]
fn production_clear_finished(state: State<'_, AppState>) -> Result<usize, String> {
    let root = vault_root(&state)?;
    state.production.clear_finished(&root)
}

#[tauri::command(async)]
fn production_clear_resumable(state: State<'_, AppState>) -> Result<usize, String> {
    let root = vault_root(&state)?;
    state.production.clear_resumable(&root)
}

/// 进程内调度器：只在这个桌面应用运行时工作，不注册 Windows 服务。
/// 每 60 秒做一次维护：对齐 seen 账本、自动重试到期失败任务、清空积压，
/// 然后串行检查到期订阅（检查之间至少间隔 2 秒）。
fn start_subscription_monitor(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        // 先让窗口、索引和 vault 完成初始化，避免启动瞬间和用户操作抢资源。
        // 8 秒足够让启动时的索引迁移完成，同时让“上次退出留下的失败任务”
        // 尽早进入自动重试。
        tokio::time::sleep(Duration::from_secs(8)).await;
        loop {
            let (root, service) = {
                let state = app.state::<AppState>();
                let root = state
                    .vault
                    .lock()
                    .ok()
                    .and_then(|vault| vault.clone())
                    .map(PathBuf::from);
                (root, state.production.clone())
            };
            if let Some(root) = root {
                match production::subscriptions::maintain(&app, &service, &root).await {
                    Ok(report) => {
                        if report.reconciled > 0
                            || report.retried > 0
                            || report.created > 0
                            || report.checked > 0
                        {
                            log::info!(
                                "subscription maintain: reconciled={} retried={} created={} checked={}",
                                report.reconciled,
                                report.retried,
                                report.created,
                                report.checked
                            );
                        }
                    }
                    Err(error) => log::warn!("subscription monitor: {error}"),
                }
            }
            tokio::time::sleep(Duration::from_secs(60)).await;
        }
    });
}

/// Path of the dev-only "parked" marker. It survives process restarts so a
/// window parked by another session does not pop back after a Rust rebuild.
fn dev_park_flag(app: &AppHandle) -> Option<PathBuf> {
    app.path()
        .app_local_data_dir()
        .ok()
        .map(|dir| dir.join("dev-parked"))
}

fn set_dev_parked(app: &AppHandle, parked: bool) {
    if !cfg!(debug_assertions) {
        return;
    }
    let Some(path) = dev_park_flag(app) else {
        return;
    };
    if parked {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::write(path, b"parked\n");
    } else {
        let _ = std::fs::remove_file(path);
    }
}

fn show_main_window(app: &AppHandle) {
    set_dev_parked(app, false);
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

/// Dev-only entry point for tools/activate.ps1. Going through `show()` keeps
/// tao's cached visibility in sync; a raw ShowWindow would leave it false and
/// the next minimize would hide the taskbar button.
#[tauri::command]
fn dev_show_main(app: AppHandle) {
    if cfg!(debug_assertions) {
        show_main_window(&app);
    }
}

/// Dev-only counterpart to dev_show_main: hide the window and persist the
/// parked state so later launches and Rust restarts stay quiet.
#[tauri::command]
fn dev_park_main(app: AppHandle) {
    if cfg!(debug_assertions) {
        // Quiet mode keeps the window hidden; tao's visibility state stays in
        // sync so a later dev_show_main can restore it normally.
        set_dev_parked(&app, true);
        if let Some(window) = app.get_webview_window("main") {
            let _ = window.hide();
        }
    }
}

/// Keep the native window surface in step with the active theme. Windows
/// repaints that surface before WebView2 finishes restoring its compositor,
/// so leaving it unset shows the window class default (black) for a frame or
/// two after minimize/restore.
#[tauri::command]
fn set_window_background(
    app: AppHandle,
    color: String,
    label: Option<String>,
) -> Result<(), String> {
    let hex = color.trim().trim_start_matches('#');
    if hex.len() != 6 {
        return Err(format!("invalid color: {color}"));
    }
    let channel = |offset: usize| {
        u8::from_str_radix(&hex[offset..offset + 2], 16)
            .map_err(|_| format!("invalid color: {color}"))
    };
    let color = tauri::window::Color(channel(0)?, channel(2)?, channel(4)?, 255);
    let label = label.as_deref().unwrap_or("main");
    let window = app
        .get_webview_window(label)
        .ok_or_else(|| format!("window not found: {label}"))?;
    window
        .set_background_color(Some(color))
        .map_err(|error| error.to_string())
}

/// Dev-only background mode: the window renders for CDP screenshots but never
/// activates. Enabled by WENSU_DEV_NO_ACTIVATE=1, --no-activate, or a persisted
/// park from `npm run dev:park` / another session. WENSU_DEV_SHOW=1 / --show
/// wins, so `npm run dev:app` can still present the window for hands-on work.
fn dev_background(app: &AppHandle) -> bool {
    if !cfg!(debug_assertions) {
        return false;
    }
    let force_show = std::env::var("WENSU_DEV_SHOW").is_ok_and(|value| value != "0")
        || std::env::args().any(|arg| arg == "--show");
    if force_show {
        return false;
    }
    std::env::var("WENSU_DEV_NO_ACTIVATE").is_ok_and(|value| value != "0")
        || std::env::args().any(|arg| arg == "--no-activate")
        || dev_park_flag(app).is_some_and(|path| path.exists())
}

/// 托盘是“关掉窗口后自动检查还能继续”的前提；不注册系统服务。
fn install_tray(app: &tauri::App) -> tauri::Result<tauri::tray::TrayIcon> {
    let show = MenuItem::with_id(app, "show", "打开文溯", true, None::<&str>)?;
    let whiteboard = MenuItem::with_id(app, "whiteboard", "打开白板", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "退出", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&show, &whiteboard, &quit])?;
    let mut builder = TrayIconBuilder::new()
        .tooltip("文溯 · UP更新自动制作")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "show" => show_main_window(app),
            "whiteboard" => {
                let _ = open_whiteboard_window(app);
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_main_window(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    BOOT.get_or_init(Instant::now);

    tauri::Builder::default()
        // The single-instance plugin must be registered first so a second
        // launch is routed to the existing instance.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if dev_background(app) {
                return;
            }
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.show();
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        }))
        // Never restore "was visible": dev background mode needs the window to
        // stay hidden until setup decides how to present it.
        .plugin(
            tauri_plugin_window_state::Builder::default()
                .with_state_flags(
                    tauri_plugin_window_state::StateFlags::all()
                        & !tauri_plugin_window_state::StateFlags::VISIBLE,
                )
                .build(),
        )
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec!["--hidden"]),
        ))
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _shortcut, event| {
                    if event.state() == tauri_plugin_global_shortcut::ShortcutState::Pressed {
                        let _ = open_whiteboard_window(app);
                    }
                })
                .build(),
        )
        .plugin(
            tauri_plugin_log::Builder::default()
                .level(log::LevelFilter::Info)
                .targets([
                    tauri_plugin_log::Target::new(tauri_plugin_log::TargetKind::Stdout),
                    tauri_plugin_log::Target::new(tauri_plugin_log::TargetKind::LogDir {
                        file_name: Some("yebian".into()),
                    }),
                ])
                .build(),
        )
        .plugin(tauri_plugin_dialog::init())
        .on_window_event(|window, event| {
            if window.label() != "main" {
                return;
            }
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                let close_to_tray = window
                    .app_handle()
                    .state::<AppState>()
                    .production
                    .auto_settings()
                    .close_to_tray;
                if close_to_tray {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .setup(|app| {
            // Keep the main window frameless even when Tauri dev reuses a
            // previously generated context after a config-only change.
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.set_decorations(false);
            }
            let data_dir = app
                .path()
                .app_data_dir()
                .map_err(|error| std::io::Error::other(error.to_string()))?;
            std::fs::create_dir_all(&data_dir)?;
            let db_path = data_dir.join("yebian.sqlite");
            let index_path = data_dir.join("yebian-index.sqlite");
            let store = Arc::new(Store::open(&db_path).map_err(std::io::Error::other)?);
            let _ = store.normalize_vault_paths();
            let sink_handle = app.handle().clone();
            let status_sink: indexer::StatusSink = Arc::new(move |status| {
                let _ = sink_handle.emit("index-status", status);
            });
            let index = Arc::new(
                IndexService::open(index_path, Some(status_sink), Some(store.clone()))
                    .map_err(std::io::Error::other)?,
            );

            let stored_vault = store
                .get_vault()
                .unwrap_or(None)
                .map(|path| vault::vault_key(&path));
            if let Some(path) = &stored_vault {
                if !Path::new(path).is_dir() {
                    log::warn!("saved vault is missing, falling back: {path}");
                }
            }
            let saved_vault = stored_vault.filter(|path| Path::new(path).is_dir());
            let sample_vault = find_sample_vault(app);
            let vault_path = saved_vault.or(sample_vault);

            if let Some(path) = &vault_path {
                ensure_vault_marker(Path::new(path));
                index.start(Path::new(path));
                if store.get_vault().unwrap_or(None).as_deref() != Some(path.as_str()) {
                    let _ = store.set_vault(path);
                }
            }

            let production = Arc::new(
                production::ProductionService::open(app.handle().clone(), &db_path, index.clone())
                    .map_err(std::io::Error::other)?,
            );
            if let Some(path) = &vault_path {
                let _ = production.bind_legacy_vault(Path::new(path));
            }
            let whiteboard = Arc::new(
                whiteboard::WhiteboardStore::open(&db_path).map_err(std::io::Error::other)?,
            );
            let site_source = if cfg!(debug_assertions) {
                PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                    .join("plugins/examples/jiangshan-atlas/site")
            } else {
                app.path()
                    .resource_dir()
                    .map(|path| path.join("plugins/jiangshan-atlas/site"))
                    .unwrap_or_default()
            };
            let plugins = Arc::new(
                plugins::PluginManager::open(data_dir.join("plugins"))
                    .with_site_source(site_source),
            );
            let gitpane = Arc::new(gitpane::GitPaneService::open(data_dir.join("gitpane")));
            let weekpane = Arc::new(
                weekpane::WeekPaneService::open(data_dir.join("weekpane"), &db_path)
                    .map_err(std::io::Error::other)?,
            );
            let groupferry = Arc::new(
                groupferry::GroupFerryService::open(data_dir.join("groupferry"))
                    .map_err(std::io::Error::other)?,
            );
            groupferry.start_http();
            let sites = plugin_site::SiteServer::start(data_dir.join("plugins")).ok();
            let packrunner = packrunner::PackRunner::new(
                data_dir.join("packrunner"),
                Some(app.handle().clone()),
            );
            let artifact_lock = packrunner.artifact_lock();
            let packrunner = Arc::new(packrunner);
            let vibefather = Arc::new(vibefather::VibeFatherLauncher::new(
                data_dir.join("vibefather"),
            ));
            let deploy = Arc::new(deploy::DeployService::new_with_artifact_lock(
                data_dir.join("deploy"),
                data_dir.join("packrunner"),
                Some(app.handle().clone()),
                artifact_lock,
            ));
            let chat = Arc::new(
                research_chat::ResearchChatService::open(
                    &db_path,
                    store.clone(),
                    production.clone(),
                    app.handle().clone(),
                )
                .map_err(std::io::Error::other)?,
            );
            let watch = Arc::new(
                watch::WatchService::open(&db_path).map_err(std::io::Error::other)?,
            );
            let sync_engine =
                Arc::new(sync::SyncEngine::open(&db_path).map_err(std::io::Error::other)?);
            let metrics = Arc::new(metrics::ResourceMonitor::new());
            app.manage(AppState {
                store: store.clone(),
                metrics,
                production,
                index: index.clone(),
                sync: sync_engine.clone(),
                whiteboard,
                plugins,
                gitpane,
                weekpane,
                groupferry,
                sites,
                packrunner,
                vibefather,
                watch,
                deploy,
                favicon: Arc::new(favicon::FaviconService::new()),
                chat,
                vault: Mutex::new(vault_path.clone()),
                watcher: Mutex::new(None),
                tray: Mutex::new(None),
            });
            if let Err(error) = app.global_shortcut().register(Shortcut::new(
                Some(Modifiers::CONTROL | Modifiers::ALT),
                Code::KeyB,
            )) {
                log::warn!("whiteboard shortcut unavailable: {error}");
            }
            spawn_auto_sync(sync_engine.clone(), store.clone());
            match install_tray(app) {
                Ok(tray) => {
                    if let Ok(mut slot) = app.state::<AppState>().tray.lock() {
                        *slot = Some(tray);
                    }
                }
                Err(error) => log::warn!("tray unavailable: {error}"),
            }
            start_subscription_monitor(app.handle().clone());

            if let Some(path) = &vault_path {
                if let Err(error) = start_watcher(
                    index.sender(),
                    PathBuf::from(path),
                    &app.state::<AppState>().watcher,
                    app.state::<AppState>().sync.clone(),
                ) {
                    log::warn!("startup watcher unavailable: {error}");
                }
            }

            window::clamp_main_window(app.handle());
            window::install_scale_guard(app.handle());

            let start_hidden = std::env::args().any(|arg| arg == "--hidden")
                && app
                    .state::<AppState>()
                    .production
                    .auto_settings()
                    .close_to_tray;

            // The window-state plugin restores geometry during its own setup;
            // re-check once more after the window has been shown.
            let handle = app.handle().clone();
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(300));
                let handle_for_main = handle.clone();
                let _ = handle.run_on_main_thread(move || {
                    window::clamp_main_window(&handle_for_main);
                    if start_hidden {
                        if let Some(window) = handle_for_main.get_webview_window("main") {
                            let _ = window.hide();
                        }
                    }
                });
            });

            // Background dev stays hidden: CDP still renders and screenshots,
            // while tao's visibility state stays false until an explicit show.
            if !start_hidden && !dev_background(app.handle()) {
                show_main_window(app.handle());
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            dev_show_main,
            dev_park_main,
            set_window_background,
            get_vault,
            chat_threads,
            chat_thread_get,
            chat_thread_new,
            chat_thread_delete,
            chat_ask,
            chat_cancel,
            chat_search,
            plugins_list,
            plugins_set_enabled,
            plugins_save_settings,
            plugins_source,
            plugin_storage_get,
            plugin_storage_set,
            plugin_favicon,
            packrunner_rpc,
            vibefather_rpc,
            watch_rpc,
            packrunner_cancel,
            deploy_rpc,
            deploy_cancel,
            plugins_open_dir,
            plugins_install_examples,
            plugins_install_zip,
            plugins_check_updates,
            plugins_install_registry_update,
            plugins_catalog,
            plugins_install_catalog,
            plugins_rollback,
            plugins_uninstall,
            plugins_site_url,
            plugin_audit_record,
            plugin_audit_recent,
            plugin_audit_clear,
            resource_snapshot,
            plugin_metrics_record,
            plugin_metrics_summary,
            plugin_metrics_recent,
            plugin_metrics_clear,
            plugin_panel_metrics_record,
            plugin_panel_metrics_summary,
            plugin_panel_metrics_recent,
            gitpane_rpc,
            gitpane_pick_folder,
            weekpane_rpc,
            weekpane_pick_repo,
            weekpane_pick_repos,
            weekpane_pick_schedule_files,
            weekpane_cancel,
            groupferry_rpc,
            mcp_config_read,
            mcp_config_save,
            mcp_config_test,
            map_context,
            map_context_save,
            set_vault,
            reindex,
            list_notes,
            common_pages_list,
            common_page_save,
            common_page_delete,
            common_page_touch,
            get_note,
            note_asset_data,
            list_artifacts,
            get_note_layout,
            drain_outbox,
            studio_info,
            open_scribeflow,
            search_notes,
            list_annotations,
            add_annotation,
            update_annotation,
            delete_annotation,
            set_app_audio_volume,
            mark_note_seen,
            relocate_annotations,
            list_folders,
            create_note,
            create_folder,
            rename_entry,
            move_entry,
            delete_entry,
            restore_entry,
            duplicate_entry,
            copy_entry,
            reveal_entry,
            sync_status,
            sync_health,
            sync_configure,
            sync_set_auto,
            sync_now,
            sync_create_pairing,
            sync_list_devices,
            sync_revoke_device,
            open_whiteboard,
            whiteboard_board,
            whiteboard_boards,
            whiteboard_board_create,
            whiteboard_board_rename,
            whiteboard_board_delete,
            whiteboard_items,
            whiteboard_item_save,
            whiteboard_item_delete,
            whiteboard_import_image,
            whiteboard_save_image,
            whiteboard_asset_data,
            whiteboard_link_preview,
            whiteboard_image_investigate,
            whiteboard_research,
            whiteboard_open_note,
            get_stats,
            get_index_status,
            open_external_url,
            browser::browser_open,
            browser::browser_set_bounds,
            browser::browser_set_visible,
            browser::browser_sync_common,
            browser::browser_navigate,
            browser::browser_reload,
            browser::browser_go,
            browser::browser_url,
            browser::browser_close,
            production_providers,
            production_models,
            production_price,
            production_balance,
            production_usage_summary,
            production_asr_usage,
            production_templates,
            production_settings,
            production_visual_skills,
            production_import_visual_skill,
            production_open_visual_skills_dir,
            production_rerun_visual,
            production_refresh_visual_style,
            production_save_settings,
            production_screen_ocr,
            production_list,
            production_get,
            production_run_graph,
            production_run_snapshot,
            production_artifact_text,
            production_test_model,
            production_versions,
            production_duplicate_notes,
            production_consolidate_versions,
            production_version_content,
            production_version_annotate,
            production_restore_version,
            production_conflict_check,
            production_start,
            production_expand_start,
            production_expand_tree,
            production_expand_create,
            production_expand_rename,
            production_expand_search,
            production_expand_set_status,
            production_expand_reorder,
            production_expand_reparent,
            production_expand_delete,
            production_cancel,
            production_resume_info,
            production_resume,
            production_retry,
            production_retry_prompt,
            production_rename,
            production_delete,
            production_prompts,
            production_save_prompt,
            production_delete_prompt,
            production_prompt_versions,
            production_prompt_version,
            production_restore_prompt_version,
            production_model_prices,
            production_set_model_price,
            production_delete_model_price,
            production_bili_login_start,
            production_bili_login_poll,
            production_bili_logout,
            production_bili_account,
            production_bili_favorites,
            production_bili_followings,
            production_bili_folder_videos,
            production_bili_watch_later,
            production_bili_history,
            production_bili_preview,
            production_up_lookup,
            production_subscriptions,
            production_subscription_save,
            production_subscription_delete,
            production_subscription_seen,
            production_subscription_check,
            production_auto_settings,
            production_auto_health,
            production_save_auto_settings,
            production_note_facts,
            production_facts,
            production_trace_note,
            production_trace_agent_probe,
            production_cite_note,
            production_note_citations,
            production_all_note_citations,
            production_note_citation_delete,
            production_note_citation_set_original,
            production_note_citation_add,
            production_cite_fill_original,
            production_verify_fact,
            production_merge_fact,
            production_fact,
            production_fact_domain_set,
            production_fact_history_ingest,
            production_fact_history_candidates,
            production_history_candidates_all,
            production_history_candidate_search,
            production_fact_history_candidate_import,
            production_fact_checks,
            production_history_search,
            production_sources,
            production_source,
            production_source_reader,
            production_source_chapters,
            production_source_save,
            production_local_corpus_import,
            production_source_passage_save,
            production_source_passage_delete,
            production_source_delete,
            production_fact_citations,
            production_citation_save,
            production_citation_delete,
            production_events,
            production_event,
            production_event_save,
            production_fact_event_set,
            production_fact_history_set,
            production_fact_merges,
            production_undo_fact_merge,
            production_fact_split,
            production_fact_split_info,
            production_fact_split_undo,
            production_fact_conflict_resolutions,
            production_fact_conflict_resolve,
            production_fact_reviews,
            production_fact_review_set,
            production_data_usage,
            production_clear_temp,
            production_clear_finished,
            production_clear_resumable,
            app_ready
        ])
        .run(tauri::generate_context!())
        .expect("error while running Yebian");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_project_url_keeps_both_query_params() {
        let url = scribeflow_new_url("http://127.0.0.1:5173/", Path::new("D:/笔记"));
        assert!(url.starts_with("http://127.0.0.1:5173/?new=1&yebianVault="));
        assert_eq!(url.matches('&').count(), 1);
        assert!(url.contains("D:/"));
        assert!(url.contains('%'));
    }

    #[test]
    fn watcher_skips_runtime_and_trash_folders() {
        let root = Path::new("D:/notes");
        assert!(!watch_path_is_indexable(
            root,
            Path::new("D:/notes/.yebian/production-tmp/run_1/audio-0.m4s")
        ));
        assert!(!watch_path_is_indexable(
            root,
            Path::new("D:/notes/.trash/20261206/old.md")
        ));
        assert!(watch_path_is_indexable(
            root,
            Path::new("D:/notes/时事/聚焦核心问题.md")
        ));
    }

    #[test]
    fn watcher_marks_syncable_files_and_folders_but_not_runtime_artifacts() {
        use notify::event::{CreateKind, EventKind, ModifyKind, RemoveKind, RenameMode};

        let root = Path::new("D:/notes");
        let modify = EventKind::Modify(ModifyKind::Any);
        assert!(watch_path_may_change_sync(
            root,
            Path::new("D:/notes/笔记/聚焦.md"),
            &modify
        ));
        assert!(watch_path_may_change_sync(
            root,
            Path::new("D:/notes/Attachments/photo.PNG"),
            &EventKind::Create(CreateKind::File)
        ));
        assert!(watch_path_may_change_sync(
            root,
            Path::new("D:/notes/Attachments/diagram.svg"),
            &modify
        ));
        assert!(watch_path_may_change_sync(
            root,
            Path::new("D:/notes/新文件夹"),
            &EventKind::Create(CreateKind::Folder)
        ));
        assert!(watch_path_may_change_sync(
            root,
            Path::new("D:/notes/旧文件夹"),
            &EventKind::Remove(RemoveKind::Folder)
        ));
        assert!(watch_path_may_change_sync(
            root,
            Path::new("D:/notes/改名前"),
            &EventKind::Modify(ModifyKind::Name(RenameMode::From))
        ));
        assert!(!watch_path_may_change_sync(
            root,
            Path::new("D:/notes/.yebian/production-tmp/run/a.md"),
            &EventKind::Create(CreateKind::File)
        ));
        assert!(!watch_path_may_change_sync(
            root,
            Path::new("D:/notes/.trash/old.md"),
            &EventKind::Remove(RemoveKind::File)
        ));
        assert!(!watch_path_may_change_sync(
            root,
            Path::new("D:/notes/node_modules/pkg/a.md"),
            &modify
        ));
        assert!(!watch_path_may_change_sync(
            root,
            Path::new("D:/notes/Attachments/voice.m4a"),
            &modify
        ));
        assert!(!watch_path_may_change_sync(
            root,
            Path::new("D:/notes/笔记/.git/HEAD"),
            &EventKind::Any
        ));
    }
}
