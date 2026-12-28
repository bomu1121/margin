//! Runtime plugin host metadata. Third-party plugin code is executed in a
//! sandboxed Web Worker on the frontend; this module only owns the manifest
//! contract, the local plugin directory and the per-device enabled/permission
//! state. It never exposes Tauri IPC or the vault to plugin code.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use futures_util::{StreamExt, future::join_all};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

pub const API_VERSION: u32 = 2;
pub const MAX_MANIFEST_BYTES: u64 = 64 * 1024;
pub const MAX_SOURCE_BYTES: u64 = 512 * 1024;
pub const MAX_COMMANDS: usize = 20;
pub const MAX_SETTINGS: usize = 20;
pub const MAX_PANELS: usize = 5;
pub const MAX_PANEL_FIELDS: usize = 6;
pub const MAX_FEATURES: usize = 8;
pub const MAX_SCREENSHOTS: usize = 3;
pub const MAX_STORAGE_KEY_BYTES: usize = 128;
pub const MAX_STORAGE_VALUE_BYTES: usize = 256 * 1024;
pub const MAX_STORAGE_TOTAL_BYTES: usize = 1024 * 1024;
const MAX_REGISTRY_BYTES: usize = 64 * 1024;
const MAX_CATALOG_BYTES: usize = 512 * 1024;
const MAX_CATALOG_SIGNATURE_BYTES: usize = 8 * 1024;
const MAX_CHECKSUM_BYTES: u64 = 4 * 1024;
const REGISTRY_TIMEOUT_SECS: u64 = 8;
const CATALOG_TIMEOUT_SECS: u64 = 8;
const UPDATE_DOWNLOAD_TIMEOUT_SECS: u64 = 180;
const MAX_UPDATE_ZIP_BYTES: u64 = 64 * 1024 * 1024;
const MAX_STORAGE_FILE_BYTES: u64 = 2 * 1024 * 1024;
/// Official index used by the plugin market. Debug builds can override it with
/// `WENSU_CATALOG_URL`; release builds always use this HTTPS address.
///
/// The GitHub raw host is the canonical source, but it is frequently reset on
/// mainland networks. jsDelivr mirrors the same repository and serves the
/// detached signature next to the index, so it is the default. The double
/// signature check still decides whether the bytes are ours.
const DEFAULT_CATALOG_URL: &str =
    "https://cdn.jsdelivr.net/gh/bomu1121/wensu-plugins@main/catalog.json";
const MAX_CATALOG_PLUGINS: usize = 500;
const MAX_CATALOG_CATEGORIES: usize = 8;
const MAX_CATALOG_KEYWORDS: usize = 10;
const MAX_CATALOG_SCREENSHOTS: usize = 5;
pub const ALLOWED_PERMISSIONS: &[&str] = &[
    "notes:read",
    "notes:read:current",
    "notes:read:all",
    "notes:write:week",
    "git:read",
    "git:write",
    "ai:use",
    "browser:open",
    "storage:readwrite",
    "favicon:read",
    "resources:read",
    "resources:write",
    "groupferry:read",
    "groupferry:write",
    "groupferry:runner",
    "pack:read",
    "pack:run",
    "vibefather:read",
    "vibefather:manage",
    "vibefather:run",
    "deploy:read",
    "deploy:run",
    "watch:read",
    "watch:write",
];
pub const MAX_PERMISSIONS: usize = 16;
pub const MAX_ZIP_ENTRIES: usize = 2_000;
pub const MAX_ZIP_TOTAL_BYTES: u64 = 64 * 1024 * 1024;
pub const MAX_ZIP_FILE_BYTES: u64 = 16 * 1024 * 1024;
pub const MAX_CAPABILITIES: usize = 8;
const AUDIT_HISTORY_LEN: usize = 200;
const MAX_AUDIT_ERROR_CHARS: usize = 500;
/// Host version used by `minAppVersion`. Kept in sync with tauri.conf.json.
pub const HOST_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Panel capabilities the host can serve. A panel declares only these names;
/// each one maps to the permissions the user must grant and to the host-side
/// method allowlist. Adding a panel that reuses these needs no host change.
pub const CAPABILITIES: &[(&str, &[&str])] = &[
    ("git.read", &["git:read"]),
    ("git.write", &["git:write"]),
    ("week.read", &["git:read"]),
    ("week.ai", &["git:read", "ai:use"]),
    ("week.archive", &["git:read", "notes:write:week"]),
    ("resource.read", &["resources:read"]),
    ("resource.write", &["resources:write"]),
    ("groupferry.read", &["groupferry:read"]),
    ("groupferry.write", &["groupferry:write"]),
    ("groupferry.runner", &["groupferry:runner"]),
    ("pack.read", &["pack:read"]),
    ("pack.run", &["pack:run"]),
    ("vibefather.read", &["vibefather:read"]),
    ("vibefather.manage", &["vibefather:manage"]),
    ("vibefather.run", &["vibefather:run"]),
    ("deploy.read", &["deploy:read"]),
    ("deploy.run", &["deploy:run"]),
    ("watch.read", &["watch:read"]),
    ("watch.write", &["watch:write"]),
];

/// Exact permissions plus `network:<host>` entries. `network:*` is the only
/// wildcard; host names are lowercase DNS names without scheme, port or path.
pub fn is_allowed_permission(permission: &str) -> bool {
    ALLOWED_PERMISSIONS.contains(&permission)
        || network_host(permission).is_some_and(valid_network_host)
}

pub fn network_host(permission: &str) -> Option<&str> {
    permission.strip_prefix("network:")
}

/// Rejects IP literals, localhost and single-label names. A wildcard must keep
/// at least three labels (`*.example.com`), so `*.com` cannot open a whole TLD.
pub fn valid_network_host(host: &str) -> bool {
    if host == "*" {
        return true;
    }
    if host.is_empty() || host.len() > 253 {
        return false;
    }
    let wildcard = host.starts_with("*.");
    let name = if wildcard { &host[2..] } else { host };
    if name.is_empty()
        || !name
            .chars()
            .all(|character| {
                character.is_ascii_lowercase()
                    || character.is_ascii_digit()
                    || character == '.'
                    || character == '-'
            })
    {
        return false;
    }
    let labels: Vec<&str> = name.split('.').collect();
    if labels.len() < 2 {
        return false;
    }
    if labels.iter().any(|label| {
        label.is_empty()
            || label.len() > 63
            || label.starts_with('-')
            || label.ends_with('-')
    }) {
        return false;
    }
    let tld = labels.last().copied().unwrap_or("");
    if tld.len() < 2
        || tld.chars().all(|character| character.is_ascii_digit())
        || labels
            .iter()
            .all(|label| label.chars().all(|character| character.is_ascii_digit()))
    {
        return false;
    }
    !matches!(tld, "local" | "internal" | "localhost")
}

const EXAMPLE_PLUGINS: &[(&str, &str, &str)] = &[
    (
        "jiangshan.atlas",
        include_str!("../plugins/examples/jiangshan-atlas/plugin.json"),
        include_str!("../plugins/examples/jiangshan-atlas/main.js"),
    ),
    (
        "vibefather.workbench",
        include_str!("../plugins/examples/vibefather.workbench/plugin.json"),
        include_str!("../plugins/examples/vibefather.workbench/main.js"),
    ),
];

const VIBEFATHER_SITE_FILES: &[(&str, &str)] = &[
    (
        "index.html",
        include_str!("../plugins/examples/vibefather.workbench/site/index.html"),
    ),
    (
        "app.css",
        include_str!("../plugins/examples/vibefather.workbench/site/app.css"),
    ),
    (
        "app.js",
        include_str!("../plugins/examples/vibefather.workbench/site/app.js"),
    ),
];

/// Old built-in demos removed from the bundled set. They stay behind in
/// existing installs, so drop only these exact IDs instead of every
/// `example.*` directory a user may have created.
const LEGACY_EXAMPLE_PLUGIN_IDS: &[&str] = &[
    "example.word-count",
    "example.heading-audit",
    "example.link-audit",
];
/// Plugins temporarily hidden on every client without uninstalling them or
/// touching their private data/server routes. Remove an id here to restore it.
const HIDDEN_PLUGIN_IDS: &[&str] = &["groupferry.pane"];

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginManifest {
    pub id: String,
    pub name: String,
    pub version: String,
    #[serde(default)]
    pub api_version: u32,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub author: String,
    /// 展示用元数据：官网/仓库只允许 https；icon/screenshots 是 site/ 下
    /// 的相对路径，由 loopback 站点服务器提供，保证离线可用。
    #[serde(default)]
    pub homepage: String,
    #[serde(default)]
    pub repository: String,
    /// Optional HTTPS registry used by the plugin page's update check.
    #[serde(default)]
    pub registry: String,
    #[serde(default)]
    pub license: String,
    /// Minimum Wensu version, `x.y.z`. Empty means no requirement.
    #[serde(default)]
    pub min_app_version: String,
    #[serde(default)]
    pub features: Vec<String>,
    #[serde(default)]
    pub icon: String,
    #[serde(default)]
    pub screenshots: Vec<String>,
    pub main: String,
    #[serde(default)]
    pub permissions: Vec<String>,
    #[serde(default)]
    pub settings: Vec<PluginSetting>,
    #[serde(default)]
    pub commands: Vec<PluginCommand>,
    #[serde(default)]
    pub panels: Vec<PluginPanel>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginSetting {
    pub key: String,
    pub label: String,
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(default)]
    pub default: Value,
    #[serde(default)]
    pub options: Vec<String>,
    #[serde(default)]
    pub option_labels: BTreeMap<String, String>,
    #[serde(default)]
    pub placeholder: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginCommand {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub description: String,
    #[serde(default = "default_context")]
    pub context: String,
    /// Primary commands get a direct button in the note action bar; all other
    /// commands stay in the overflow menu.
    #[serde(default)]
    pub primary: bool,
    /// Host icon token; unknown values fall back to a puzzle piece.
    #[serde(default = "default_icon")]
    pub icon: String,
    /// `always` or `history`; the host hides history-only actions on other notes.
    #[serde(default = "default_when")]
    pub when: String,
}

fn default_context() -> String {
    "note".into()
}

fn default_icon() -> String {
    "puzzle".into()
}

fn default_when() -> String {
    "always".into()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginPanelField {
    pub key: String,
    pub label: String,
    #[serde(rename = "type", default = "default_field_kind")]
    pub kind: String,
    #[serde(default)]
    pub placeholder: String,
}

fn default_field_kind() -> String {
    "text".into()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginPanel {
    pub id: String,
    pub title: String,
    /// HTTPS URL template. Placeholders are `{key}` and are filled by the host
    /// from the plugin's settings, command params and panel fields.
    pub url: String,
    /// Optional relative entry inside the plugin's `site/` directory. When the
    /// site is installed, the host prefers this offline copy over `url`.
    #[serde(default)]
    pub local: String,
    #[serde(default = "default_panel_width")]
    pub width: u32,
    #[serde(default = "default_panel_height")]
    pub height: u32,
    #[serde(default)]
    pub fields: Vec<PluginPanelField>,
    /// Optional host context resolver. `historical-map` enables the AI locate
    /// action in the panel header; empty panels get no host-specific behavior.
    #[serde(default)]
    pub context: String,
    /// Host capabilities this panel may call over `pane:rpc`. Only valid with
    /// `context: "workbench"`.
    #[serde(default)]
    pub capabilities: Vec<String>,
    /// Debug-only Vite/dev server origin (`http://127.0.0.1:<port>`). Honored
    /// only in debug builds; release builds always load the bundled site.
    #[serde(default)]
    pub dev_pane_url: String,
}

fn default_panel_width() -> u32 {
    1120
}

fn default_panel_height() -> u32 {
    780
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginInfo {
    pub id: String,
    pub name: String,
    pub version: String,
    pub api_version: u32,
    pub description: String,
    pub author: String,
    pub homepage: String,
    pub repository: String,
    pub registry: String,
    pub license: String,
    pub min_app_version: String,
    pub features: Vec<String>,
    pub icon: String,
    pub screenshots: Vec<String>,
    pub main: String,
    pub permissions: Vec<String>,
    pub granted_permissions: Vec<String>,
    pub enabled: bool,
    pub needs_permission: bool,
    pub settings: Vec<PluginSetting>,
    pub settings_values: Value,
    pub commands: Vec<PluginCommand>,
    #[serde(default)]
    pub panels: Vec<PluginPanel>,
    /// Version kept in the hidden `.previous-<id>` directory, if any.
    #[serde(default)]
    pub previous_version: String,
    /// Recursive size of the installed plugin directory, in bytes.
    #[serde(default)]
    pub size_bytes: u64,
    /// Size of `.storage/<id>.json`, in bytes. Zero means no private storage.
    #[serde(default)]
    pub storage_bytes: u64,
    /// How the current files were installed: builtin / zip / registry /
    /// catalog / rollback. Empty means the state predates provenance tracking.
    #[serde(default)]
    pub install_source: String,
    #[serde(default)]
    pub signature_key_id: String,
    #[serde(default)]
    pub signature_verified: bool,
    pub error: String,
    pub path: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginInstallResult {
    pub plugin: PluginInfo,
    pub replaced: bool,
    pub previous_version: String,
    /// Permissions declared by the new manifest but not by the installed one.
    pub added_permissions: Vec<String>,
    /// Permissions declared by the installed manifest but not by the new one.
    pub removed_permissions: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginUpdateStatus {
    pub id: String,
    pub name: String,
    pub current_version: String,
    pub latest_version: String,
    pub update_available: bool,
    pub compatible: bool,
    pub min_app_version: String,
    pub zip: String,
    pub sha256: String,
    pub source: String,
    pub error: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginAuditInput {
    pub plugin_id: String,
    pub capability: String,
    pub method: String,
    pub duration_ms: u64,
    pub ok: bool,
    #[serde(default)]
    pub error: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginAuditEvent {
    pub timestamp: i64,
    pub plugin_id: String,
    pub capability: String,
    pub method: String,
    pub duration_ms: u64,
    pub ok: bool,
    pub error: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginCatalog {
    pub schema_version: u32,
    pub generated_at: String,
    /// Host version used by the market to label `minAppVersion` compatibility.
    #[serde(default)]
    pub host_version: String,
    /// True only after the index signature has been verified (M4-02).
    #[serde(default, skip_deserializing)]
    pub verified: bool,
    pub plugins: Vec<CatalogPlugin>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogPlugin {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub license: String,
    #[serde(default)]
    pub repository: String,
    #[serde(default)]
    pub categories: Vec<String>,
    #[serde(default)]
    pub keywords: Vec<String>,
    pub latest: CatalogRelease,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogRelease {
    pub version: String,
    #[serde(default)]
    pub min_app_version: String,
    pub zip: String,
    pub sha256: String,
    #[serde(default)]
    pub size: u64,
    #[serde(default)]
    pub published_at: String,
    #[serde(default)]
    pub permissions: Vec<String>,
    #[serde(default)]
    pub capabilities: Vec<String>,
    #[serde(default)]
    pub changelog: String,
    #[serde(default)]
    pub screenshots: Vec<String>,
    #[serde(default)]
    pub signature: Option<PluginSignature>,
    /// Set by the host after checking the release signature payload. Never
    /// accepted from the catalog itself.
    #[serde(default, skip_deserializing)]
    pub signature_verified: bool,
    #[serde(default, skip_deserializing)]
    pub signature_error: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginSignature {
    pub key_id: String,
    pub value: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PluginRegistryEntry {
    id: String,
    version: String,
    zip: String,
    sha256: String,
    #[serde(default)]
    min_app_version: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct PluginState {
    #[serde(default)]
    enabled: bool,
    #[serde(default)]
    permissions: Vec<String>,
    #[serde(default)]
    settings: Value,
    #[serde(default)]
    install_source: String,
    #[serde(default)]
    signature_key_id: String,
    #[serde(default)]
    signature_verified: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct StateFile {
    #[serde(default)]
    plugins: BTreeMap<String, PluginState>,
}

pub struct PluginManager {
    root: PathBuf,
    /// Read-only bundled site used when installing the built-in atlas plugin.
    site_source: Option<PathBuf>,
    state: Mutex<StateFile>,
    /// One in-flight registry update per plugin id. The lease is released on
    /// every exit path, including download/hash/install failures.
    updating: Mutex<BTreeSet<String>>,
    /// In-memory capability audit ring. It intentionally does not persist:
    /// the audit is a debugging aid, not user data or a security log.
    audit: Mutex<VecDeque<PluginAuditEvent>>,
}

struct UpdateLease<'a> {
    updating: &'a Mutex<BTreeSet<String>>,
    id: String,
}

impl Drop for UpdateLease<'_> {
    fn drop(&mut self) {
        if let Ok(mut updating) = self.updating.lock() {
            updating.remove(&self.id);
        }
    }
}

impl PluginManager {
    pub fn open(root: PathBuf) -> Self {
        let _ = fs::create_dir_all(&root);
        let mut state = load_state(&root);
        if remove_legacy_example_plugins(&root, &mut state) {
            let _ = save_state(&root, &state);
        }
        Self {
            root,
            site_source: None,
            state: Mutex::new(state),
            updating: Mutex::new(BTreeSet::new()),
            audit: Mutex::new(VecDeque::with_capacity(AUDIT_HISTORY_LEN)),
        }
    }

    pub fn record_audit(&self, input: PluginAuditInput) -> Result<(), String> {
        let plugin_id = input.plugin_id.trim();
        if validate_id(plugin_id).is_err() {
            return Err("插件 ID 无效".into());
        }
        let capability = input.capability.trim();
        if capability.is_empty() || capability.chars().count() > 64 {
            return Err("能力 ID 必须是 1–64 个字符".into());
        }
        let method = input.method.trim();
        if method.is_empty() || method.chars().count() > 64 {
            return Err("方法名必须是 1–64 个字符".into());
        }
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|elapsed| elapsed.as_millis().min(i64::MAX as u128) as i64)
            .unwrap_or(0);
        let event = PluginAuditEvent {
            timestamp,
            plugin_id: plugin_id.to_string(),
            capability: capability.to_string(),
            method: method.to_string(),
            duration_ms: input.duration_ms.min(3_600_000),
            ok: input.ok,
            error: input
                .error
                .trim()
                .chars()
                .take(MAX_AUDIT_ERROR_CHARS)
                .collect(),
        };
        let mut audit = self.audit.lock().map_err(|error| error.to_string())?;
        if audit.len() >= AUDIT_HISTORY_LEN {
            audit.pop_front();
        }
        audit.push_back(event);
        Ok(())
    }

    pub fn audit_recent(&self, plugin_id: Option<&str>, limit: Option<usize>) -> Vec<PluginAuditEvent> {
        let plugin_id = plugin_id.map(str::trim).filter(|value| !value.is_empty());
        let limit = limit.unwrap_or(50).clamp(1, AUDIT_HISTORY_LEN);
        self.audit
            .lock()
            .map(|audit| {
                audit
                    .iter()
                    .rev()
                    .filter(|event| plugin_id.is_none_or(|id| event.plugin_id == id))
                    .take(limit)
                    .cloned()
                    .collect()
            })
            .unwrap_or_default()
    }

    pub fn clear_audit(&self, plugin_id: Option<&str>) {
        let plugin_id = plugin_id.map(str::trim).filter(|value| !value.is_empty());
        if let Ok(mut audit) = self.audit.lock() {
            if let Some(id) = plugin_id {
                audit.retain(|event| event.plugin_id != id);
            } else {
                audit.clear();
            }
        }
    }

    pub fn with_site_source(mut self, path: PathBuf) -> Self {
        self.site_source = Some(path);
        self
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Absolute path to an installed offline plugin site entry, if present.
    pub fn site_entry(&self, id: &str, local: &str) -> Option<String> {
        if validate_id(id).is_err()
            || local.trim().is_empty()
            || local.starts_with('/')
            || local.contains('\\')
            || local.split('/').any(|part| part == ".." || part == ".")
        {
            return None;
        }
        let path = self.root.join(id).join("site").join(local);
        path.is_file().then(|| path.to_string_lossy().to_string())
    }

    /// Read every plugin directory and merge it with the local enabled state.
    /// Invalid manifests stay in the list with an `error` so the manager can
    /// explain what failed instead of hiding the folder.
    pub fn scan(&self) -> Vec<PluginInfo> {
        let state = self
            .state
            .lock()
            .map(|guard| guard.clone())
            .unwrap_or_default();
        let mut out = Vec::new();
        let Ok(entries) = fs::read_dir(&self.root) else {
            return out;
        };
        for entry in entries.flatten() {
            let dir = entry.path();
            if !dir.is_dir() {
                continue;
            }
            let dir_id = dir
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("")
                .to_string();
            if dir_id.is_empty()
                || dir_id == "assets"
                || dir_id.starts_with('.')
                || is_legacy_example_id(&dir_id)
                || is_hidden_plugin_id(&dir_id)
            {
                continue;
            }
            let manifest_path = dir.join("plugin.json");
            let fallback_state = state.plugins.get(&dir_id).cloned().unwrap_or_default();
            let fallback = PluginInfo {
                id: dir_id.clone(),
                name: dir_id.clone(),
                version: String::new(),
                api_version: 0,
                description: String::new(),
                author: String::new(),
                homepage: String::new(),
                repository: String::new(),
                registry: String::new(),
                license: String::new(),
                min_app_version: String::new(),
                features: Vec::new(),
                icon: String::new(),
                screenshots: Vec::new(),
                main: String::new(),
                permissions: Vec::new(),
                granted_permissions: Vec::new(),
                enabled: false,
                needs_permission: false,
                settings: Vec::new(),
                settings_values: json!({}),
                commands: Vec::new(),
                panels: Vec::new(),
                previous_version: previous_plugin_version(&self.root, &dir_id),
                size_bytes: path_size(&dir),
                storage_bytes: self.storage_size(&dir_id),
                install_source: fallback_state.install_source,
                signature_key_id: fallback_state.signature_key_id,
                signature_verified: fallback_state.signature_verified,
                error: String::new(),
                path: dir.to_string_lossy().to_string(),
            };
            let manifest_bytes = match fs::metadata(&manifest_path) {
                Ok(meta) if meta.len() <= MAX_MANIFEST_BYTES => {
                    match fs::read_to_string(&manifest_path) {
                        Ok(text) => text,
                        Err(error) => {
                            out.push(PluginInfo {
                                error: format!("读取 plugin.json 失败：{error}"),
                                ..fallback
                            });
                            continue;
                        }
                    }
                }
                Ok(meta) => {
                    out.push(PluginInfo {
                        error: format!("plugin.json 超过 {} KiB", MAX_MANIFEST_BYTES / 1024),
                        ..fallback
                    });
                    continue;
                }
                Err(_) => {
                    out.push(PluginInfo {
                        error: "缺少 plugin.json".into(),
                        ..fallback
                    });
                    continue;
                }
            };
            let manifest: PluginManifest = match serde_json::from_str(&manifest_bytes) {
                Ok(manifest) => manifest,
                Err(error) => {
                    out.push(PluginInfo {
                        error: format!("plugin.json 解析失败：{error}"),
                        ..fallback
                    });
                    continue;
                }
            };
            if is_hidden_plugin_id(&manifest.id) {
                continue;
            }
            let mut info = info_from_manifest(&manifest, &dir);
            if manifest.id == dir_id {
                info.previous_version = previous_plugin_version(&self.root, &manifest.id);
            }
            info.size_bytes = path_size(&dir);
            info.storage_bytes = self.storage_size(&manifest.id);
            if info.error.is_empty() && manifest.id != dir_id {
                info.error = format!("manifest id「{}」与目录名「{dir_id}」不一致", manifest.id);
            }
            if info.error.is_empty() {
                let saved = state.plugins.get(&manifest.id).cloned().unwrap_or_default();
                let granted = saved.permissions.clone();
                let missing = manifest
                    .permissions
                    .iter()
                    .any(|permission| !granted.contains(permission));
                info.enabled = saved.enabled;
                info.granted_permissions = granted;
                info.needs_permission = saved.enabled && missing;
                info.settings_values = normalize_settings(&manifest.settings, saved.settings);
                info.install_source = saved.install_source;
                info.signature_key_id = saved.signature_key_id;
                info.signature_verified = saved.signature_verified;
            }
            out.push(info);
        }
        out.sort_by(|left, right| left.name.to_lowercase().cmp(&right.name.to_lowercase()));
        out
    }

    pub fn set_enabled(
        &self,
        id: &str,
        enabled: bool,
        permissions: Vec<String>,
    ) -> Result<PluginInfo, String> {
        let manifest = self.load_manifest(id)?;
        for permission in &permissions {
            if !is_allowed_permission(permission) {
                return Err(format!("不支持的权限：{permission}"));
            }
            if !manifest.permissions.contains(permission) {
                return Err(format!("插件没有声明权限：{permission}"));
            }
        }
        if enabled {
            for permission in &manifest.permissions {
                if !permissions.contains(permission) {
                    return Err(format!("启用前需要授予权限：{permission}"));
                }
            }
        }
        let mut state = self.state.lock().map_err(|_| "插件状态锁损坏")?;
        let entry = state.plugins.entry(id.to_string()).or_default();
        entry.enabled = enabled;
        entry.permissions = if enabled {
            permissions
        } else {
            entry.permissions.clone()
        };
        save_state(&self.root, &state)?;
        drop(state);
        self.find_info(id)
    }

    pub fn save_settings(&self, id: &str, settings: Value) -> Result<PluginInfo, String> {
        let manifest = self.load_manifest(id)?;
        validate_settings(&manifest.settings, &settings)?;
        let mut state = self.state.lock().map_err(|_| "插件状态锁损坏")?;
        let entry = state.plugins.entry(id.to_string()).or_default();
        entry.settings = settings;
        save_state(&self.root, &state)?;
        drop(state);
        self.find_info(id)
    }

    fn set_install_provenance(
        &self,
        id: &str,
        install_source: &str,
        signature_key_id: &str,
        signature_verified: bool,
    ) -> Result<(), String> {
        let mut state = self.state.lock().map_err(|_| "插件状态锁损坏")?;
        let entry = state.plugins.entry(id.to_string()).or_default();
        entry.install_source = install_source.to_string();
        entry.signature_key_id = signature_key_id.to_string();
        entry.signature_verified = signature_verified;
        save_state(&self.root, &state)
    }

    pub fn source(&self, id: &str) -> Result<String, String> {
        let manifest = self.load_manifest(id)?;
        let info = self.find_info(id)?;
        if info.error.is_empty() && !info.enabled {
            return Err("插件未启用".into());
        }
        if info.needs_permission {
            return Err("插件缺少已授权的权限，请在插件页重新授权".into());
        }
        let path = self.root.join(id).join(&manifest.main);
        let meta = fs::metadata(&path).map_err(|_| "插件入口文件不存在".to_string())?;
        if meta.len() > MAX_SOURCE_BYTES {
            return Err(format!("插件入口超过 {} KiB", MAX_SOURCE_BYTES / 1024));
        }
        fs::read_to_string(&path).map_err(|error| format!("读取插件入口失败：{error}"))
    }

    pub fn storage_get(&self, id: &str, key: &str) -> Result<Option<String>, String> {
        self.ensure_storage_access(id)?;
        validate_storage_key(key)?;
        Ok(self.read_storage(id)?.get(key).cloned())
    }

    pub fn storage_set(&self, id: &str, key: &str, value: &str) -> Result<(), String> {
        self.ensure_storage_access(id)?;
        validate_storage_key(key)?;
        if value.len() > MAX_STORAGE_VALUE_BYTES {
            return Err(format!(
                "单个存储值不能超过 {} KiB",
                MAX_STORAGE_VALUE_BYTES / 1024
            ));
        }
        let mut stored = self.read_storage(id)?;
        stored.insert(key.to_string(), value.to_string());
        if storage_bytes(&stored) > MAX_STORAGE_TOTAL_BYTES {
            return Err(format!(
                "插件存储总量不能超过 {} KiB",
                MAX_STORAGE_TOTAL_BYTES / 1024
            ));
        }
        self.write_storage(id, &stored)
    }

    /// Installs bundled plugins once, and upgrades them when the bundled
    /// manifest version is newer. User state (enabled/permissions/settings) is
    /// kept because only the plugin files are replaced.
    pub fn install_examples(&self) -> Result<Vec<PluginInfo>, String> {
        for (id, manifest, main) in EXAMPLE_PLUGINS {
            let dir = self.root.join(id);
            let site_missing = if *id == "jiangshan.atlas" {
                !dir.join("site").join("index.html").is_file()
            } else if *id == "vibefather.workbench" {
                VIBEFATHER_SITE_FILES
                    .iter()
                    .any(|(name, _)| !dir.join("site").join(name).is_file())
            } else {
                false
            };
            if dir.exists() {
                let existing = fs::read_to_string(dir.join("plugin.json"))
                    .ok()
                    .and_then(|text| serde_json::from_str::<PluginManifest>(&text).ok())
                    .map(|value| value.version)
                    .unwrap_or_default();
                let bundled = serde_json::from_str::<PluginManifest>(manifest)
                    .map(|value| value.version)
                    .unwrap_or_default();
                if version_cmp(&bundled, &existing) <= 0 && !site_missing {
                    continue;
                }
            }
            fs::create_dir_all(&dir).map_err(|error| error.to_string())?;
            fs::write(dir.join("plugin.json"), manifest).map_err(|error| error.to_string())?;
            fs::write(dir.join("main.js"), main).map_err(|error| error.to_string())?;
            if *id == "jiangshan.atlas" {
                if let Some(source) = &self.site_source {
                    if source.is_dir() {
                        copy_dir(source, &dir.join("site"))?;
                    }
                }
            } else if *id == "vibefather.workbench" {
                let site_dir = dir.join("site");
                fs::create_dir_all(&site_dir).map_err(|error| error.to_string())?;
                for (name, content) in VIBEFATHER_SITE_FILES {
                    fs::write(site_dir.join(name), content).map_err(|error| error.to_string())?;
                }
            }
            self.set_install_provenance(id, "builtin", "", false)?;
        }
        Ok(self.scan())
    }

    /// Removes the installed plugin and its `.previous-<id>` copy. Private
    /// storage is preserved by default because it may be the only copy of
    /// user-created data; `remove_storage` is an explicit opt-in.
    pub fn uninstall(&self, id: &str, remove_storage: bool) -> Result<(), String> {
        validate_id(id)?;
        let previous = previous_plugin_dir(&self.root, id);
        if previous.exists() {
            fs::remove_dir_all(&previous)
                .map_err(|error| format!("删除上一版目录失败：{error}"))?;
        }
        let dir = self.root.join(id);
        if dir.exists() {
            fs::remove_dir_all(&dir).map_err(|error| format!("删除插件目录失败：{error}"))?;
        }
        let mut state = self.state.lock().map_err(|_| "插件状态锁损坏")?;
        state.plugins.remove(id);
        save_state(&self.root, &state)?;
        if remove_storage {
            let storage = self.storage_path(id)?;
            if storage.is_file() {
                fs::remove_file(&storage).map_err(|error| {
                    format!(
                        "插件已卸载，但私有存储清理失败：{error}；可手动删除 {}",
                        storage.display()
                    )
                })?;
            }
        }
        Ok(())
    }

    /// Installs or replaces a plugin from a ZIP. The archive may keep
    /// `plugin.json` at its root or wrap everything in one top-level folder
    /// (normally the plugin id). Only the plugin directory is replaced, so
    /// `state.json` keeps enabled/permissions/settings. The replaced version is
    /// kept in `.previous-<id>` for rollback; downgrades require an explicit
    /// `allow_downgrade` so a test build cannot silently replace a newer one.
    pub fn install_zip(
        &self,
        path: &Path,
        allow_downgrade: bool,
    ) -> Result<PluginInstallResult, String> {
        self.install_zip_with_provenance(path, allow_downgrade, "manual-zip", "", false)
    }

    fn install_zip_with_provenance(
        &self,
        path: &Path,
        allow_downgrade: bool,
        install_source: &str,
        signature_key_id: &str,
        signature_verified: bool,
    ) -> Result<PluginInstallResult, String> {
        if path
            .extension()
            .and_then(|value| value.to_str())
            .map(|value| value.eq_ignore_ascii_case("zip"))
            != Some(true)
        {
            return Err("请选择 .zip 插件包".into());
        }
        verify_zip_checksum(path)?;
        let file = fs::File::open(path).map_err(|error| format!("打开 ZIP 失败：{error}"))?;
        let mut archive =
            zip::ZipArchive::new(file).map_err(|error| format!("不是有效的 ZIP：{error}"))?;
        if archive.len() > MAX_ZIP_ENTRIES {
            return Err(format!("ZIP 最多 {MAX_ZIP_ENTRIES} 个条目"));
        }
        let mut files: Vec<(usize, String)> = Vec::new();
        let mut total = 0u64;
        for index in 0..archive.len() {
            let entry = archive
                .by_index(index)
                .map_err(|error| format!("读取 ZIP 条目失败：{error}"))?;
            let name = entry.name().to_string();
            if is_ignored_zip_entry(&name) {
                continue;
            }
            validate_zip_entry(&name, entry.is_dir(), entry.unix_mode())?;
            if entry.is_dir() {
                continue;
            }
            let size = entry.size();
            if size > MAX_ZIP_FILE_BYTES {
                return Err(format!(
                    "ZIP 内单个文件超过 {} MiB：{name}",
                    MAX_ZIP_FILE_BYTES / 1024 / 1024
                ));
            }
            total = total
                .checked_add(size)
                .ok_or_else(|| "ZIP 解压后大小溢出".to_string())?;
            if total > MAX_ZIP_TOTAL_BYTES {
                return Err(format!(
                    "ZIP 解压后超过 {} MiB",
                    MAX_ZIP_TOTAL_BYTES / 1024 / 1024
                ));
            }
            files.push((index, name));
        }
        if files.is_empty() {
            return Err("ZIP 是空的".into());
        }
        let root = zip_root_folder(&files)?;
        if !root.is_empty()
            && !files
                .iter()
                .any(|(_, name)| name == &format!("{root}/plugin.json"))
        {
            return Err("ZIP 的顶层目录里没有 plugin.json".into());
        }

        let staging = self
            .root
            .join(format!(".install-{}", uuid::Uuid::new_v4().simple()));
        let result = (|| -> Result<PluginInstallResult, String> {
            fs::create_dir_all(&staging).map_err(|error| format!("创建临时目录失败：{error}"))?;
            let prefix = format!("{root}/");
            for (index, name) in &files {
                let relative = if root.is_empty() {
                    name.as_str()
                } else {
                    name.strip_prefix(&prefix)
                        .ok_or_else(|| format!("ZIP 条目不在顶层目录内：{name}"))?
                };
                if relative.is_empty() {
                    continue;
                }
                let target = staging.join(relative);
                if let Some(parent) = target.parent() {
                    fs::create_dir_all(parent).map_err(|error| format!("创建目录失败：{error}"))?;
                }
                let mut entry = archive
                    .by_index(*index)
                    .map_err(|error| format!("读取 ZIP 条目失败：{error}"))?;
                let mut output =
                    fs::File::create(&target).map_err(|error| format!("写入文件失败：{error}"))?;
                std::io::copy(&mut entry, &mut output)
                    .map_err(|error| format!("解压文件失败：{error}"))?;
            }

            let manifest_text = fs::read_to_string(staging.join("plugin.json"))
                .map_err(|_| "ZIP 缺少 plugin.json".to_string())?;
            if manifest_text.len() as u64 > MAX_MANIFEST_BYTES {
                return Err(format!(
                    "plugin.json 超过 {} KiB",
                    MAX_MANIFEST_BYTES / 1024
                ));
            }
            let manifest: PluginManifest = serde_json::from_str(&manifest_text)
                .map_err(|error| format!("plugin.json 解析失败：{error}"))?;
            validate_id(&manifest.id)?;
            let info = info_from_manifest(&manifest, &staging);
            if !info.error.is_empty() {
                return Err(info.error);
            }

            let target = self.root.join(&manifest.id);
            let previous_version = read_plugin_version(&target).unwrap_or_default();
            let previous_permissions = read_plugin_permissions(&target).unwrap_or_default();
            let added_permissions = manifest
                .permissions
                .iter()
                .filter(|permission| !previous_permissions.contains(permission))
                .cloned()
                .collect();
            let removed_permissions = previous_permissions
                .iter()
                .filter(|permission| !manifest.permissions.contains(permission))
                .cloned()
                .collect();
            if !previous_version.is_empty()
                && version_cmp(&manifest.version, &previous_version) < 0
                && !allow_downgrade
            {
                return Err(format!(
                    "检测到降级：{previous_version} → {}；当前版本已保留。确认允许降级后再安装。",
                    manifest.version
                ));
            }
            let replaced = target.exists();
            if replaced {
                let backup = self
                    .root
                    .join(format!(".backup-{}", uuid::Uuid::new_v4().simple()));
                let previous = previous_plugin_dir(&self.root, &manifest.id);
                let stale = if previous.exists() {
                    let trash = self
                        .root
                        .join(format!(".trash-{}", uuid::Uuid::new_v4().simple()));
                    fs::rename(&previous, &trash)
                        .map_err(|error| format!("备份上一版失败：{error}"))?;
                    Some(trash)
                } else {
                    None
                };
                if let Err(error) = fs::rename(&target, &backup) {
                    if let Some(trash) = &stale {
                        let _ = fs::rename(trash, &previous);
                    }
                    return Err(format!("备份旧插件失败：{error}"));
                }
                if let Err(error) = fs::rename(&staging, &target) {
                    let _ = fs::rename(&backup, &target);
                    if let Some(trash) = &stale {
                        let _ = fs::rename(trash, &previous);
                    }
                    return Err(format!("替换插件目录失败：{error}"));
                }
                // The replaced version becomes the rollback target. If this
                // move fails, restore the older previous copy rather than
                // leaving the user with no rollback at all.
                if fs::rename(&backup, &previous).is_err() {
                    if let Some(trash) = &stale {
                        let _ = fs::rename(trash, &previous);
                    }
                }
                if let Some(trash) = stale {
                    let _ = fs::remove_dir_all(trash);
                }
            } else {
                fs::rename(&staging, &target)
                    .map_err(|error| format!("安装插件目录失败：{error}"))?;
            }
            self.set_install_provenance(
                &manifest.id,
                install_source,
                signature_key_id,
                signature_verified,
            )?;
            Ok(PluginInstallResult {
                plugin: self.find_info(&manifest.id)?,
                replaced,
                previous_version,
                added_permissions,
                removed_permissions,
            })
        })();
        if result.is_err() {
            let _ = fs::remove_dir_all(&staging);
        }
        result
    }

    /// Downloads the registry ZIP for `id`, verifies its SHA256 while streaming,
    /// then installs it through `install_zip`. The installed plugin is only
    /// swapped after the whole archive is downloaded and verified, so network,
    /// hash, or disk failures leave the current version untouched. Enabled
    /// state, permissions, settings and `.previous-<id>` follow the same path
    /// as a manual ZIP update.
    pub async fn install_registry_update(&self, id: &str) -> Result<PluginInstallResult, String> {
        validate_id(id)?;
        let _lease = {
            let mut updating = self.updating.lock().map_err(|_| "插件更新锁损坏")?;
            if !updating.insert(id.to_string()) {
                return Err("该插件正在更新，请等待当前任务结束".into());
            }
            UpdateLease {
                updating: &self.updating,
                id: id.to_string(),
            }
        };
        let info = self.find_info(id)?;
        if !info.error.is_empty() {
            return Err(info.error);
        }
        if info.registry.is_empty() {
            return Err("这个插件没有声明更新源".into());
        }
        if !valid_registry_url(&info.registry) {
            return Err("registry 必须是 https:// 地址".into());
        }
        let client = update_client()?;
        let entry = fetch_registry_entry(&client, &info).await?;
        self.install_registry_entry(&info, entry).await
    }

    /// Fetches and validates the unified plugin index. The index only supplies
    /// display metadata and release pointers; it never installs anything.
    pub async fn fetch_catalog(&self) -> Result<PluginCatalog, String> {
        let url = catalog_url()?;
        let client = catalog_client()?;
        fetch_catalog_from(&client, &url).await
    }

    /// Installs or updates one plugin from the unified catalog. The whole
    /// archive is downloaded and SHA256-verified before `install_zip` swaps the
    /// plugin directory, so failures leave the current version and rollback
    /// copy untouched.
    pub async fn install_catalog(&self, id: &str) -> Result<PluginInstallResult, String> {
        validate_id(id)?;
        let _lease = {
            let mut updating = self.updating.lock().map_err(|_| "插件更新锁损坏")?;
            if !updating.insert(id.to_string()) {
                return Err("该插件正在更新，请等待当前任务结束".into());
            }
            UpdateLease {
                updating: &self.updating,
                id: id.to_string(),
            }
        };
        let catalog = self.fetch_catalog().await?;
        let entry = catalog
            .plugins
            .into_iter()
            .find(|plugin| plugin.id == id)
            .ok_or_else(|| format!("插件索引里没有这个插件：{id}"))?;
        self.install_catalog_release(id, entry.latest).await
    }

    async fn install_catalog_release(
        &self,
        id: &str,
        release: CatalogRelease,
    ) -> Result<PluginInstallResult, String> {
        if !release.min_app_version.is_empty()
            && version_cmp(HOST_VERSION, &release.min_app_version) < 0
        {
            return Err(format!(
                "这个插件需要文溯 {} 或更高；当前 {}",
                release.min_app_version, HOST_VERSION
            ));
        }
        if let Some(current) = read_plugin_version(&self.root.join(id)) {
            if version_cmp(&release.version, &current) <= 0 {
                return Err(format!("当前已是 {current}，索引没有更高版本"));
            }
        }
        let client = update_client()?;
        let temp = self
            .root
            .join(format!(".catalog-{}.zip", uuid::Uuid::new_v4().simple()));
        if let Err(error) =
            download_verified_zip(&client, &release.zip, &release.sha256, &temp).await
        {
            let _ = fs::remove_file(&temp);
            return Err(error);
        }
        let actual_size = fs::metadata(&temp).map(|meta| meta.len()).unwrap_or(0);
        if release.size > 0 && actual_size != release.size {
            let _ = fs::remove_file(&temp);
            return Err(format!(
                "插件包大小与索引不一致：期望 {} 字节，实际 {} 字节",
                release.size, actual_size
            ));
        }
        if let Err(error) = crate::plugin_signing::verify_release_signature(
            id,
            &release.version,
            &release.sha256,
            &release.min_app_version,
            release.signature.as_ref(),
        ) {
            let _ = fs::remove_file(&temp);
            return Err(error);
        }
        let signature_key_id = release
            .signature
            .as_ref()
            .map(|signature| signature.key_id.as_str())
            .unwrap_or_default();
        let result = match read_zip_manifest_identity(&temp) {
            Ok((zip_id, _)) if zip_id != id => {
                Err(format!("插件包 ID/版本与索引不匹配：{zip_id} != {id}"))
            }
            Ok((_, zip_version)) if zip_version != release.version => Err(format!(
                "插件包 ID/版本与索引不匹配：{zip_version} != {}",
                release.version
            )),
            Ok(_) => {
                self.install_zip_with_provenance(&temp, false, "catalog", signature_key_id, true)
            }
            Err(error) => Err(error),
        };
        let _ = fs::remove_file(&temp);
        result
    }

    async fn install_registry_entry(
        &self,
        info: &PluginInfo,
        entry: PluginRegistryEntry,
    ) -> Result<PluginInstallResult, String> {
        if entry.id != info.id {
            return Err(format!("更新源插件 ID 不匹配：{} != {}", entry.id, info.id));
        }
        if version_cmp(&entry.version, &info.version) <= 0 {
            return Err(format!("当前已是 {}，更新源没有更高版本", info.version));
        }
        if !entry.min_app_version.is_empty()
            && version_cmp(HOST_VERSION, &entry.min_app_version) < 0
        {
            return Err(format!(
                "新版要求文溯 {} 或更高；当前 {}",
                entry.min_app_version, HOST_VERSION
            ));
        }
        if !valid_sha256(&entry.sha256) {
            return Err("registry sha256 必须是 64 位十六进制".into());
        }
        if !allowed_update_zip_url(&entry.zip) {
            return Err("插件包地址必须是 https://".into());
        }
        let client = update_client()?;
        let temp = self
            .root
            .join(format!(".update-{}.zip", uuid::Uuid::new_v4().simple()));
        if let Err(error) = download_verified_zip(&client, &entry.zip, &entry.sha256, &temp).await {
            let _ = fs::remove_file(&temp);
            return Err(error);
        }
        let result = match read_zip_manifest_identity(&temp) {
            Ok((zip_id, _)) if zip_id != info.id => {
                Err(format!("插件包 ID 与更新源不匹配：{zip_id} != {}", info.id))
            }
            Ok((_, zip_version)) if zip_version != entry.version => Err(format!(
                "插件包版本与更新源不匹配：{zip_version} != {}",
                entry.version
            )),
            Ok(_) => self.install_zip_with_provenance(&temp, false, "registry", "", false),
            Err(error) => Err(error),
        };
        let _ = fs::remove_file(&temp);
        result
    }

    /// Swaps the installed plugin with `.previous-<id>`. User state lives in
    /// `state.json`, so enabled/permissions/settings survive the swap. The
    /// replaced current version becomes the next previous version, which lets
    /// users switch back without downloading the ZIP again.
    pub fn rollback(&self, id: &str) -> Result<PluginInfo, String> {
        validate_id(id)?;
        let target = self.root.join(id);
        if !target.is_dir() {
            return Err("插件不存在".into());
        }
        let previous = previous_plugin_dir(&self.root, id);
        if !previous.is_dir() {
            return Err("没有可回滚的上一版".into());
        }
        let manifest = fs::read_to_string(previous.join("plugin.json"))
            .ok()
            .and_then(|text| serde_json::from_str::<PluginManifest>(&text).ok())
            .ok_or_else(|| "上一版插件清单损坏，无法回滚".to_string())?;
        if manifest.id != id {
            return Err("上一版目录与插件 ID 不一致，无法回滚".into());
        }
        let info = info_from_manifest(&manifest, &previous);
        if !info.error.is_empty() {
            return Err(format!("上一版插件不可用：{}", info.error));
        }
        let swap = self
            .root
            .join(format!(".rollback-{}", uuid::Uuid::new_v4().simple()));
        fs::rename(&target, &swap).map_err(|error| format!("准备回滚失败：{error}"))?;
        if let Err(error) = fs::rename(&previous, &target) {
            let _ = fs::rename(&swap, &target);
            return Err(format!("回滚插件目录失败：{error}"));
        }
        if fs::rename(&swap, &previous).is_err() {
            let _ = fs::remove_dir_all(&swap);
        }
        self.set_install_provenance(id, "rollback", "", false)?;
        self.find_info(id)
    }

    /// Fetches each installed plugin's optional registry entry. This never
    /// installs anything and never turns a network/404 failure into a command
    /// error: the plugin page renders per-plugin status instead.
    pub async fn check_updates(&self) -> Result<Vec<PluginUpdateStatus>, String> {
        let plugins: Vec<PluginInfo> = self
            .scan()
            .into_iter()
            .filter(|info| info.error.is_empty() && !info.registry.is_empty())
            .collect();
        if plugins.is_empty() {
            return Ok(Vec::new());
        }
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(REGISTRY_TIMEOUT_SECS))
            .user_agent(format!("Wensu/{}", HOST_VERSION))
            .build()
            .map_err(|error| format!("创建更新检查客户端失败：{error}"))?;
        let checks = plugins.into_iter().map(|info| {
            let client = client.clone();
            async move { check_plugin_update(&client, &info).await }
        });
        Ok(join_all(checks).await)
    }

    pub fn open_dir(&self) -> Result<String, String> {
        fs::create_dir_all(&self.root).map_err(|error| error.to_string())?;
        #[cfg(target_os = "windows")]
        {
            std::process::Command::new("explorer.exe")
                .arg(&self.root)
                .spawn()
                .map_err(|error| error.to_string())?;
        }
        #[cfg(target_os = "macos")]
        {
            std::process::Command::new("open")
                .arg(&self.root)
                .spawn()
                .map_err(|error| error.to_string())?;
        }
        #[cfg(all(unix, not(target_os = "macos")))]
        {
            std::process::Command::new("xdg-open")
                .arg(&self.root)
                .spawn()
                .map_err(|error| error.to_string())?;
        }
        Ok(self.root.to_string_lossy().to_string())
    }

    fn find_info(&self, id: &str) -> Result<PluginInfo, String> {
        self.scan()
            .into_iter()
            .find(|item| item.id == id)
            .ok_or_else(|| "插件不存在".to_string())
    }

    fn load_manifest(&self, id: &str) -> Result<PluginManifest, String> {
        validate_id(id)?;
        let path = self.root.join(id).join("plugin.json");
        let text = fs::read_to_string(path).map_err(|_| "插件不存在".to_string())?;
        let manifest: PluginManifest =
            serde_json::from_str(&text).map_err(|error| error.to_string())?;
        let info = info_from_manifest(&manifest, &self.root.join(id));
        if !info.error.is_empty() {
            return Err(info.error);
        }
        Ok(manifest)
    }

    fn ensure_storage_access(&self, id: &str) -> Result<(), String> {
        self.ensure_permission(id, "storage:readwrite")
    }

    pub fn ensure_permission(&self, id: &str, permission: &str) -> Result<(), String> {
        self.load_manifest(id)?;
        let info = self.find_info(id)?;
        if !info.error.is_empty() {
            return Err(info.error);
        }
        if !info.enabled {
            return Err("插件未启用".into());
        }
        if !info
            .granted_permissions
            .iter()
            .any(|granted| granted == permission)
        {
            return Err(format!("插件没有获得 {permission} 权限"));
        }
        Ok(())
    }

    fn storage_path(&self, id: &str) -> Result<PathBuf, String> {
        validate_id(id)?;
        Ok(self.root.join(".storage").join(format!("{id}.json")))
    }

    fn storage_size(&self, id: &str) -> u64 {
        if validate_id(id).is_err() {
            return 0;
        }
        fs::metadata(self.root.join(".storage").join(format!("{id}.json")))
            .map(|meta| meta.len())
            .unwrap_or(0)
    }

    fn read_storage(&self, id: &str) -> Result<BTreeMap<String, String>, String> {
        let path = self.storage_path(id)?;
        if !path.exists() {
            return Ok(BTreeMap::new());
        }
        let meta = fs::metadata(&path).map_err(|error| format!("读取插件存储失败：{error}"))?;
        if meta.len() > MAX_STORAGE_FILE_BYTES {
            return Err("插件存储文件过大".into());
        }
        let text =
            fs::read_to_string(&path).map_err(|error| format!("读取插件存储失败：{error}"))?;
        let stored: BTreeMap<String, String> =
            serde_json::from_str(&text).map_err(|_| "插件存储文件损坏".to_string())?;
        for (key, value) in &stored {
            validate_storage_key(key)?;
            if value.len() > MAX_STORAGE_VALUE_BYTES {
                return Err("插件存储中存在超过上限的值".into());
            }
        }
        if storage_bytes(&stored) > MAX_STORAGE_TOTAL_BYTES {
            return Err("插件存储总量超过上限".into());
        }
        Ok(stored)
    }

    fn write_storage(&self, id: &str, stored: &BTreeMap<String, String>) -> Result<(), String> {
        let path = self.storage_path(id)?;
        let parent = path
            .parent()
            .ok_or_else(|| "插件存储路径无效".to_string())?;
        fs::create_dir_all(parent).map_err(|error| format!("创建插件存储目录失败：{error}"))?;
        let bytes =
            serde_json::to_vec(stored).map_err(|error| format!("序列化插件存储失败：{error}"))?;
        if bytes.len() as u64 > MAX_STORAGE_FILE_BYTES {
            return Err("插件存储文件过大".into());
        }
        let temp = parent.join(format!(".{}.{}.tmp", id, uuid::Uuid::new_v4().simple()));
        fs::write(&temp, bytes).map_err(|error| format!("写入插件存储失败：{error}"))?;
        if let Err(error) = fs::rename(&temp, &path) {
            let _ = fs::remove_file(&temp);
            return Err(format!("保存插件存储失败：{error}"));
        }
        Ok(())
    }
}

fn storage_bytes(stored: &BTreeMap<String, String>) -> usize {
    stored
        .iter()
        .map(|(key, value)| key.len() + value.len())
        .sum()
}

fn validate_storage_key(key: &str) -> Result<(), String> {
    if key.is_empty() || key.len() > MAX_STORAGE_KEY_BYTES {
        return Err(format!("存储 key 必须是 1–{} 字节", MAX_STORAGE_KEY_BYTES));
    }
    Ok(())
}

fn info_from_manifest(manifest: &PluginManifest, dir: &Path) -> PluginInfo {
    let mut error = validate_manifest(manifest);
    let main_path = dir.join(&manifest.main);
    if error.is_empty() {
        match fs::metadata(&main_path) {
            Ok(meta) if meta.len() <= MAX_SOURCE_BYTES => {}
            Ok(_) => error = format!("入口文件超过 {} KiB", MAX_SOURCE_BYTES / 1024),
            Err(_) => error = format!("入口文件不存在：{}", manifest.main),
        }
    }
    PluginInfo {
        id: manifest.id.clone(),
        name: manifest.name.clone(),
        version: manifest.version.clone(),
        api_version: manifest.api_version,
        description: manifest.description.clone(),
        author: manifest.author.clone(),
        homepage: manifest.homepage.clone(),
        repository: manifest.repository.clone(),
        registry: manifest.registry.clone(),
        license: manifest.license.clone(),
        min_app_version: manifest.min_app_version.clone(),
        features: manifest.features.clone(),
        icon: manifest.icon.clone(),
        screenshots: manifest.screenshots.clone(),
        main: manifest.main.clone(),
        permissions: manifest.permissions.clone(),
        granted_permissions: Vec::new(),
        enabled: false,
        needs_permission: false,
        settings: manifest.settings.clone(),
        settings_values: normalize_settings(&manifest.settings, Value::Null),
        commands: manifest.commands.clone(),
        panels: manifest
            .panels
            .iter()
            .cloned()
            .map(|mut panel| {
                panel.dev_pane_url = dev_pane_url_for_runtime(&panel.dev_pane_url);
                panel
            })
            .collect(),
        previous_version: String::new(),
        size_bytes: path_size(dir),
        storage_bytes: 0,
        install_source: String::new(),
        signature_key_id: String::new(),
        signature_verified: false,
        error,
        path: dir.to_string_lossy().to_string(),
    }
}

/// Recursive byte count for a plugin directory. Hidden previous/install
/// staging folders live beside the plugin, not inside it, so they are excluded.
fn path_size(path: &Path) -> u64 {
    let Ok(meta) = fs::symlink_metadata(path) else {
        return 0;
    };
    if meta.file_type().is_symlink() {
        return 0;
    }
    if meta.is_file() {
        return meta.len();
    }
    if !meta.is_dir() {
        return 0;
    }
    let Ok(entries) = fs::read_dir(path) else {
        return 0;
    };
    entries
        .flatten()
        .map(|entry| path_size(&entry.path()))
        .fold(0u64, u64::saturating_add)
}

/// Debug-only dev entry. Validated in every build so a malformed manifest is
/// still rejected, but `scan()` clears it outside debug builds.
fn valid_dev_pane_url(value: &str) -> bool {
    if value.is_empty() {
        return true;
    }
    if value.len() > 300 {
        return false;
    }
    let Ok(url) = url::Url::parse(value) else {
        return false;
    };
    if url.scheme() != "http" {
        return false;
    }
    if !url.username().is_empty() || url.password().is_some() {
        return false;
    }
    matches!(url.host_str(), Some("127.0.0.1") | Some("localhost")) && url.port().is_some()
}

fn dev_pane_url_for_runtime(value: &str) -> String {
    if cfg!(debug_assertions) {
        value.to_string()
    } else {
        String::new()
    }
}

fn validate_manifest(manifest: &PluginManifest) -> String {
    if let Err(error) = validate_id(&manifest.id) {
        return error;
    }
    if manifest.name.trim().is_empty() || manifest.name.chars().count() > 60 {
        return "name 必须是 1–60 个字符".into();
    }
    if !valid_version(&manifest.version) {
        return "version 必须是 x.y.z".into();
    }
    if !matches!(manifest.api_version, 1 | 2) {
        return format!("不支持的 apiVersion：{}（支持 1、2）", manifest.api_version);
    }
    if !manifest.panels.is_empty() && manifest.api_version < 2 {
        return "panels 需要 apiVersion 2".into();
    }
    let main = Path::new(&manifest.main);
    if main.file_name().and_then(|name| name.to_str()) != Some(manifest.main.as_str())
        || !manifest.main.to_ascii_lowercase().ends_with(".js")
    {
        return "main 必须是插件目录下的单个 .js 文件".into();
    }
    if manifest.permissions.len() > MAX_PERMISSIONS {
        return format!("permissions 最多 {MAX_PERMISSIONS} 项");
    }
    for permission in &manifest.permissions {
        if !is_allowed_permission(permission) {
            return format!("不支持的权限：{permission}");
        }
    }
    if !manifest.homepage.is_empty() && !valid_https_url(&manifest.homepage, 500) {
        return "homepage 必须是 https:// 地址".into();
    }
    if !manifest.repository.is_empty() && !valid_https_url(&manifest.repository, 500) {
        return "repository 必须是 https:// 地址".into();
    }
    if !manifest.registry.is_empty() && !valid_registry_url(&manifest.registry) {
        return "registry 必须是 https:// 地址".into();
    }
    if manifest.license.chars().count() > 40 || manifest.license.contains('\n') {
        return "license 最多 40 个字符且不能换行".into();
    }
    if !manifest.min_app_version.is_empty() {
        if !valid_version(&manifest.min_app_version) {
            return "minAppVersion 必须是 x.y.z".into();
        }
        if version_cmp(HOST_VERSION, &manifest.min_app_version) < 0 {
            return format!(
                "需要文溯 {} 或更高版本，当前是 {}",
                manifest.min_app_version, HOST_VERSION
            );
        }
    }
    if manifest.features.len() > MAX_FEATURES {
        return format!("features 最多 {MAX_FEATURES} 条");
    }
    for feature in &manifest.features {
        let text = feature.trim();
        if text.is_empty() || text.chars().count() > 120 {
            return "feature 必须是 1–120 个字符".into();
        }
    }
    if !manifest.icon.is_empty() && !valid_asset_path(&manifest.icon) {
        return "icon 必须是 site/ 下的相对路径".into();
    }
    if manifest.screenshots.len() > MAX_SCREENSHOTS {
        return format!("screenshots 最多 {MAX_SCREENSHOTS} 个");
    }
    for screenshot in &manifest.screenshots {
        if !valid_asset_path(screenshot) {
            return "screenshot 必须是 site/ 下的相对路径".into();
        }
    }
    if manifest.commands.len() > MAX_COMMANDS {
        return format!("commands 最多 {MAX_COMMANDS} 个");
    }
    let mut command_ids = std::collections::HashSet::new();
    for command in &manifest.commands {
        if !valid_key(&command.id) {
            return format!("command id 不合法：{}", command.id);
        }
        if !command_ids.insert(command.id.clone()) {
            return format!("command id 重复：{}", command.id);
        }
        if command.title.trim().is_empty() {
            return format!("command「{}」缺少 title", command.id);
        }
        if command.context != "note" {
            return format!("command「{}」的 context 目前只支持 note", command.id);
        }
        if !matches!(command.when.as_str(), "always" | "history") {
            return format!("command「{}」的 when 不支持：{}", command.id, command.when);
        }
        if !valid_key(&command.icon) || command.icon.len() > 32 {
            return format!("command「{}」的 icon 不合法", command.id);
        }
    }
    if manifest.settings.len() > MAX_SETTINGS {
        return format!("settings 最多 {MAX_SETTINGS} 个");
    }
    let mut setting_keys = std::collections::HashSet::new();
    for setting in &manifest.settings {
        if !valid_key(&setting.key) {
            return format!("setting key 不合法：{}", setting.key);
        }
        if !setting_keys.insert(setting.key.clone()) {
            return format!("setting key 重复：{}", setting.key);
        }
        if !matches!(
            setting.kind.as_str(),
            "boolean" | "text" | "select" | "number"
        ) {
            return format!("setting「{}」的 type 不支持：{}", setting.key, setting.kind);
        }
        if !setting.default.is_null() && !setting_type_matches(&setting.kind, &setting.default) {
            return format!("setting「{}」的 default 类型不匹配", setting.key);
        }
        if !setting.option_labels.is_empty() {
            if setting.kind != "select" {
                return format!(
                    "setting「{}」只有 select 可以使用 optionLabels",
                    setting.key
                );
            }
            for key in setting.option_labels.keys() {
                if !setting.options.contains(key) {
                    return format!(
                        "setting「{}」的 optionLabel 没有对应选项：{key}",
                        setting.key
                    );
                }
            }
        }
    }
    if manifest.panels.len() > MAX_PANELS {
        return format!("panels 最多 {MAX_PANELS} 个");
    }
    let mut panel_ids = std::collections::HashSet::new();
    for panel in &manifest.panels {
        if !valid_key(&panel.id) {
            return format!("panel id 不合法：{}", panel.id);
        }
        if !panel_ids.insert(panel.id.clone()) {
            return format!("panel id 重复：{}", panel.id);
        }
        if panel.title.trim().is_empty() || panel.title.chars().count() > 60 {
            return format!("panel「{}」的 title 必须是 1–60 个字符", panel.id);
        }
        if !valid_dev_pane_url(&panel.dev_pane_url) {
            return format!(
                "panel「{}」的 devPaneUrl 必须是 http://127.0.0.1:<port> 或 http://localhost:<port>",
                panel.id
            );
        }
        if !valid_panel_url(&panel.url) {
            return format!(
                "panel「{}」的 url 必须是不带未知占位符的 https 地址",
                panel.id
            );
        }
        if !panel.local.is_empty()
            && (panel.local.starts_with('/')
                || panel.local.contains('\\')
                || panel
                    .local
                    .split('/')
                    .any(|part| part == ".." || part == "."))
        {
            return format!("panel「{}」的 local 必须是 site/ 下的相对路径", panel.id);
        }
        if !(480..=1800).contains(&panel.width) || !(320..=1200).contains(&panel.height) {
            return format!("panel「{}」的尺寸超出范围", panel.id);
        }
        if !matches!(
            panel.context.as_str(),
            "" | "workbench"
                | "historical-map"
                | "git-workbench"
                | "weekly-workbench"
                | "resource-workbench"
                | "commonpages-workbench"
        ) {
            return format!("panel「{}」的 context 不支持：{}", panel.id, panel.context);
        }
        if panel.capabilities.len() > MAX_CAPABILITIES {
            return format!("panel「{}」最多声明 {MAX_CAPABILITIES} 个能力", panel.id);
        }
        if panel.context != "workbench" && !panel.capabilities.is_empty() {
            return format!(
                "panel「{}」声明 capabilities 时 context 必须是 workbench",
                panel.id
            );
        }
        let mut capabilities = std::collections::HashSet::new();
        for capability in &panel.capabilities {
            let Some((_, required)) = CAPABILITIES.iter().find(|(id, _)| id == capability) else {
                return format!("panel「{}」声明了未知能力：{}", panel.id, capability);
            };
            if !capabilities.insert(capability.clone()) {
                return format!("panel「{}」的能力重复：{}", panel.id, capability);
            }
            for permission in *required {
                if !manifest.permissions.iter().any(|item| item == permission) {
                    return format!(
                        "panel「{}」的能力 {} 需要声明权限 {}",
                        panel.id, capability, permission
                    );
                }
            }
        }
        if panel.fields.len() > MAX_PANEL_FIELDS {
            return format!("panel「{}」最多 {MAX_PANEL_FIELDS} 个字段", panel.id);
        }
        let mut field_keys = std::collections::HashSet::new();
        for field in &panel.fields {
            if !valid_key(&field.key) {
                return format!("panel「{}」的字段 key 不合法：{}", panel.id, field.key);
            }
            if !field_keys.insert(field.key.clone()) {
                return format!("panel「{}」的字段 key 重复：{}", panel.id, field.key);
            }
            if field.label.trim().is_empty() {
                return format!("panel「{}」的字段缺少 label", panel.id);
            }
            if !matches!(field.kind.as_str(), "text" | "number") {
                return format!("panel「{}」的字段类型不支持：{}", panel.id, field.kind);
            }
        }
    }
    String::new()
}

/// Panel URLs are templates like `https://host/?year={year}`. Replace known
/// placeholders with a benign value before parsing so braces don't hide a
/// malformed URL, and reject anything that is not HTTPS.
fn valid_panel_url(template: &str) -> bool {
    let trimmed = template.trim();
    if !trimmed.starts_with("https://") {
        return false;
    }
    let mut parsed = String::with_capacity(trimmed.len());
    let mut rest = trimmed;
    while let Some(start) = rest.find('{') {
        parsed.push_str(&rest[..start]);
        let Some(end) = rest[start..].find('}') else {
            return false;
        };
        let key = &rest[start + 1..start + end];
        if !valid_key(key) {
            return false;
        }
        parsed.push('x');
        rest = &rest[start + end + 1..];
    }
    parsed.push_str(rest);
    url::Url::parse(&parsed).is_ok()
}

fn validate_settings(schema: &[PluginSetting], values: &Value) -> Result<(), String> {
    let Some(object) = values.as_object() else {
        return Err("settings 必须是对象".into());
    };
    for (key, value) in object {
        let Some(setting) = schema.iter().find(|item| &item.key == key) else {
            return Err(format!("未知设置项：{key}"));
        };
        if !setting_type_matches(&setting.kind, value) {
            return Err(format!("设置「{key}」类型不匹配"));
        }
        if setting.kind == "select"
            && !setting.options.is_empty()
            && value
                .as_str()
                .map(|text| setting.options.iter().any(|option| option == text))
                != Some(true)
        {
            return Err(format!("设置「{key}」不在可选值里"));
        }
    }
    Ok(())
}

fn setting_type_matches(kind: &str, value: &Value) -> bool {
    match kind {
        "boolean" => value.is_boolean(),
        "text" | "select" => value.is_string(),
        "number" => value.is_number(),
        _ => false,
    }
}

fn normalize_settings(schema: &[PluginSetting], saved: Value) -> Value {
    let mut out = serde_json::Map::new();
    let saved = saved.as_object().cloned().unwrap_or_default();
    for setting in schema {
        if let Some(value) = saved.get(&setting.key) {
            if setting_type_matches(&setting.kind, value) {
                out.insert(setting.key.clone(), value.clone());
                continue;
            }
        }
        out.insert(setting.key.clone(), setting.default.clone());
    }
    Value::Object(out)
}

fn validate_id(id: &str) -> Result<(), String> {
    if id.len() < 2 || id.len() > 64 {
        return Err("插件 id 长度必须是 2–64".into());
    }
    let mut chars = id.chars();
    let Some(first) = chars.next() else {
        return Err("插件 id 不能为空".into());
    };
    if !first.is_ascii_lowercase() && !first.is_ascii_digit() {
        return Err("插件 id 必须以小写字母或数字开头".into());
    }
    if !chars
        .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || matches!(ch, '.' | '_' | '-'))
    {
        return Err("插件 id 只能包含小写字母、数字、. _ -".into());
    }
    Ok(())
}

fn valid_key(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 64
        && value
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | '-'))
}

fn valid_version(value: &str) -> bool {
    let parts: Vec<&str> = value.split('.').collect();
    parts.len() == 3
        && parts
            .iter()
            .all(|part| !part.is_empty() && part.chars().all(|ch| ch.is_ascii_digit()))
}

fn valid_https_url(value: &str, max: usize) -> bool {
    value.len() <= max
        && value.len() > "https://".len()
        && value.starts_with("https://")
        && !value.chars().any(|ch| ch.is_whitespace())
}

fn valid_registry_url(value: &str) -> bool {
    valid_https_url(value, 2000)
}

fn valid_sha256(value: &str) -> bool {
    value.len() == 64 && value.chars().all(|ch| ch.is_ascii_hexdigit())
}

fn checksum_path(path: &Path) -> PathBuf {
    let mut value = path.as_os_str().to_os_string();
    value.push(".sha256");
    PathBuf::from(value)
}

fn file_sha256(path: &Path) -> Result<String, String> {
    let mut file = fs::File::open(path).map_err(|error| format!("读取 ZIP 失败：{error}"))?;
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 64 * 1024];
    loop {
        let read = file
            .read(&mut buffer)
            .map_err(|error| format!("读取 ZIP 失败：{error}"))?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(hex::encode(hasher.finalize()))
}

fn verify_zip_checksum(path: &Path) -> Result<(), String> {
    let sidecar = checksum_path(path);
    if !sidecar.exists() {
        return Ok(());
    }
    let metadata =
        fs::metadata(&sidecar).map_err(|error| format!("读取 SHA256 文件失败：{error}"))?;
    if !metadata.is_file() {
        return Err("SHA256 校验路径不是普通文件".into());
    }
    if metadata.len() > MAX_CHECKSUM_BYTES {
        return Err(format!("SHA256 文件超过 {} KiB", MAX_CHECKSUM_BYTES / 1024));
    }
    let text =
        fs::read_to_string(&sidecar).map_err(|error| format!("读取 SHA256 文件失败：{error}"))?;
    let expected = text
        .split_whitespace()
        .find(|token| valid_sha256(token))
        .ok_or_else(|| "SHA256 文件里没有 64 位十六进制校验值".to_string())?
        .to_ascii_lowercase();
    let actual = file_sha256(path)?;
    if actual != expected {
        return Err(format!(
            "ZIP SHA256 校验失败：期望 {expected}，实际 {actual}。请重新下载；当前插件未改动。"
        ));
    }
    Ok(())
}

fn valid_asset_path(value: &str) -> bool {
    let value = value.trim();
    !value.is_empty()
        && value.len() <= 300
        && !value.starts_with('/')
        && !value.contains('\\')
        && value
            .split('/')
            .all(|part| !part.is_empty() && part != "." && part != "..")
}

/// Finder/Explorer metadata is common in zips and never part of a plugin.
fn is_ignored_zip_entry(name: &str) -> bool {
    name.starts_with("__MACOSX/") || name.ends_with(".DS_Store")
}

fn validate_zip_entry(name: &str, is_dir: bool, mode: Option<u32>) -> Result<(), String> {
    if name.is_empty() || name.len() > 512 {
        return Err("ZIP 条目名长度不合法".into());
    }
    if let Some(mode) = mode {
        if mode & 0o170000 == 0o120000 {
            return Err(format!("ZIP 不允许符号链接：{name}"));
        }
    }
    if name.contains('\\') {
        return Err(format!("ZIP 条目不能使用反斜杠：{name}"));
    }
    let trimmed = if is_dir {
        name.trim_end_matches('/')
    } else {
        name
    };
    if trimmed.is_empty() {
        return Err("ZIP 条目名为空".into());
    }
    if trimmed.starts_with('/') {
        return Err(format!("ZIP 不允许绝对路径：{name}"));
    }
    let parts: Vec<&str> = trimmed.split('/').collect();
    if parts
        .iter()
        .any(|part| part.is_empty() || *part == "." || *part == "..")
    {
        return Err(format!("ZIP 条目路径不合法：{name}"));
    }
    if parts.first().is_some_and(|first| first.contains(':')) {
        return Err(format!("ZIP 不允许盘符或数据流：{name}"));
    }
    Ok(())
}

/// Accepts a manifest at the zip root or a single top-level wrapper folder.
fn zip_root_folder(files: &[(usize, String)]) -> Result<String, String> {
    if files.iter().any(|(_, name)| name == "plugin.json") {
        return Ok(String::new());
    }
    let mut roots = std::collections::HashSet::new();
    for (_, name) in files {
        let Some((first, rest)) = name.split_once('/') else {
            return Err("ZIP 必须在根目录或单一顶层目录中包含 plugin.json".into());
        };
        if first.is_empty() || rest.is_empty() {
            return Err("ZIP 必须在根目录或单一顶层目录中包含 plugin.json".into());
        }
        roots.insert(first.to_string());
    }
    if roots.len() != 1 {
        return Err("ZIP 必须只有一个顶层插件目录".into());
    }
    Ok(roots.into_iter().next().unwrap_or_default())
}

async fn check_plugin_update(client: &reqwest::Client, info: &PluginInfo) -> PluginUpdateStatus {
    let mut status = PluginUpdateStatus {
        id: info.id.clone(),
        name: info.name.clone(),
        current_version: info.version.clone(),
        latest_version: String::new(),
        update_available: false,
        compatible: true,
        min_app_version: String::new(),
        zip: String::new(),
        sha256: String::new(),
        source: info.registry.clone(),
        error: String::new(),
    };
    let entry = match fetch_registry_entry(client, info).await {
        Ok(entry) => entry,
        Err(error) => {
            status.error = error;
            return status;
        }
    };
    status.latest_version = entry.version.clone();
    status.update_available = version_cmp(&entry.version, &info.version) > 0;
    status.min_app_version = entry.min_app_version.clone();
    status.compatible =
        entry.min_app_version.is_empty() || version_cmp(HOST_VERSION, &entry.min_app_version) >= 0;
    status.zip = entry.zip;
    status.sha256 = entry.sha256;
    status
}

async fn fetch_registry_entry(
    client: &reqwest::Client,
    info: &PluginInfo,
) -> Result<PluginRegistryEntry, String> {
    let response = client
        .get(&info.registry)
        .send()
        .await
        .map_err(|error| format!("无法连接更新源：{error}"))?;
    if !response.status().is_success() {
        return Err(format!("更新源返回 HTTP {}", response.status().as_u16()));
    }
    let text = read_registry_body(response).await?;
    let value: Value =
        serde_json::from_str(&text).map_err(|error| format!("更新源不是有效 JSON：{error}"))?;
    select_registry_entry(value, &info.id)
}

fn catalog_url() -> Result<String, String> {
    let value = if cfg!(debug_assertions) {
        std::env::var("WENSU_CATALOG_URL")
            .ok()
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| DEFAULT_CATALOG_URL.to_string())
    } else {
        DEFAULT_CATALOG_URL.to_string()
    };
    if valid_https_url(&value, 2000)
        || (cfg!(debug_assertions)
            && !value.chars().any(char::is_whitespace)
            && reqwest::Url::parse(&value)
                .ok()
                .is_some_and(|url| is_loopback_http(&url) && url.port().is_some()))
    {
        Ok(value)
    } else {
        Err("插件索引地址必须是 https://".into())
    }
}

fn catalog_client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(CATALOG_TIMEOUT_SECS))
        .user_agent(format!("Wensu/{}", HOST_VERSION))
        .redirect(reqwest::redirect::Policy::custom(|attempt| {
            if attempt.url().scheme() == "https"
                || (cfg!(debug_assertions) && is_loopback_http(attempt.url()))
            {
                attempt.follow()
            } else {
                attempt.error(std::io::Error::new(
                    std::io::ErrorKind::Other,
                    "插件索引不允许重定向到非 HTTPS 地址",
                ))
            }
        }))
        .build()
        .map_err(|error| format!("创建插件索引客户端失败：{error}"))
}

async fn fetch_catalog_from(client: &reqwest::Client, url: &str) -> Result<PluginCatalog, String> {
    let response = client
        .get(url)
        .send()
        .await
        .map_err(|error| format!("无法连接插件市场：{error}"))?;
    if !response.status().is_success() {
        return Err(format!("插件市场返回 HTTP {}", response.status().as_u16()));
    }
    let bytes = read_catalog_body(response).await?;
    let signature = fetch_catalog_signature(client, url).await?;
    let verified = match signature {
        Some(signature) => {
            crate::plugin_signing::verify_catalog_signature(&bytes, &signature)?;
            true
        }
        None if cfg!(debug_assertions) => false,
        None => {
            return Err("插件索引缺少 catalog.json.sig；发布构建要求索引签名".into());
        }
    };
    let mut catalog = parse_catalog_bytes(&bytes, verified)?;
    catalog.host_version = HOST_VERSION.to_string();
    hide_unavailable_catalog_plugins(&mut catalog);
    Ok(catalog)
}

fn hide_unavailable_catalog_plugins(catalog: &mut PluginCatalog) {
    catalog
        .plugins
        .retain(|plugin| !is_hidden_plugin_id(&plugin.id));
}

#[cfg(test)]
fn parse_catalog(text: &str) -> Result<PluginCatalog, String> {
    parse_catalog_bytes(text.as_bytes(), false)
}

fn parse_catalog_bytes(bytes: &[u8], verified: bool) -> Result<PluginCatalog, String> {
    let text = std::str::from_utf8(bytes).map_err(|_| "插件索引不是 UTF-8 文本")?;
    let mut catalog: PluginCatalog =
        serde_json::from_str(text).map_err(|error| format!("插件索引格式错误：{error}"))?;
    // The payload cannot vouch for itself; only the caller's signature check
    // can set this flag.
    catalog.verified = verified;
    validate_catalog(&catalog)?;
    for plugin in &mut catalog.plugins {
        match crate::plugin_signing::verify_release_signature(
            &plugin.id,
            &plugin.latest.version,
            &plugin.latest.sha256,
            &plugin.latest.min_app_version,
            plugin.latest.signature.as_ref(),
        ) {
            Ok(()) => {
                plugin.latest.signature_verified = true;
                plugin.latest.signature_error.clear();
            }
            Err(error) => {
                plugin.latest.signature_verified = false;
                plugin.latest.signature_error = error;
            }
        }
    }
    Ok(catalog)
}

async fn fetch_catalog_signature(
    client: &reqwest::Client,
    catalog_url: &str,
) -> Result<Option<PluginSignature>, String> {
    let signature_url = catalog_signature_url(catalog_url)?;
    let response = client
        .get(signature_url)
        .send()
        .await
        .map_err(|error| format!("无法连接插件索引签名：{error}"))?;
    if response.status() == reqwest::StatusCode::NOT_FOUND {
        return Ok(None);
    }
    if !response.status().is_success() {
        return Err(format!(
            "插件索引签名返回 HTTP {}",
            response.status().as_u16()
        ));
    }
    let bytes = read_limited_body(response, MAX_CATALOG_SIGNATURE_BYTES, "插件索引签名").await?;
    let signature: PluginSignature =
        serde_json::from_slice(&bytes).map_err(|error| format!("插件索引签名格式错误：{error}"))?;
    if !valid_key(&signature.key_id) || signature.value.is_empty() || signature.value.len() > 2048 {
        return Err("插件索引签名格式不合法".into());
    }
    Ok(Some(signature))
}

fn catalog_signature_url(catalog_url: &str) -> Result<String, String> {
    let mut url =
        reqwest::Url::parse(catalog_url).map_err(|error| format!("插件索引地址不合法：{error}"))?;
    let path = format!("{}.sig", url.path());
    url.set_path(&path);
    Ok(url.to_string())
}

fn validate_catalog(catalog: &PluginCatalog) -> Result<(), String> {
    if catalog.schema_version != 1 {
        return Err(format!(
            "插件索引格式错误：不支持 schemaVersion {}",
            catalog.schema_version
        ));
    }
    if catalog.plugins.len() > MAX_CATALOG_PLUGINS {
        return Err(format!("插件索引最多 {MAX_CATALOG_PLUGINS} 个插件"));
    }
    if catalog.generated_at.chars().count() > 40 {
        return Err("插件索引 generatedAt 不合法".into());
    }
    let mut seen = BTreeSet::new();
    for plugin in &catalog.plugins {
        if !seen.insert(plugin.id.clone()) {
            return Err(format!("插件索引包含重复 id：{}", plugin.id));
        }
        validate_catalog_entry(plugin)?;
    }
    Ok(())
}

fn validate_catalog_entry(plugin: &CatalogPlugin) -> Result<(), String> {
    validate_id(&plugin.id)?;
    if plugin.name.trim().is_empty() || plugin.name.chars().count() > 60 {
        return Err(format!("插件 {} 的 name 必须是 1–60 个字符", plugin.id));
    }
    if plugin.summary.chars().count() > 200 || plugin.description.chars().count() > 4000 {
        return Err(format!("插件 {} 的描述过长", plugin.id));
    }
    if plugin.author.chars().count() > 80 || plugin.license.chars().count() > 40 {
        return Err(format!("插件 {} 的作者或许可证过长", plugin.id));
    }
    if !plugin.repository.is_empty() && !valid_https_url(&plugin.repository, 500) {
        return Err(format!(
            "插件 {} 的 repository 必须是 https:// 地址",
            plugin.id
        ));
    }
    if plugin.categories.len() > MAX_CATALOG_CATEGORIES {
        return Err(format!(
            "插件 {} 的分类最多 {MAX_CATALOG_CATEGORIES} 个",
            plugin.id
        ));
    }
    for category in &plugin.categories {
        if category.trim().is_empty() || category.chars().count() > 40 {
            return Err(format!("插件 {} 的分类名不合法", plugin.id));
        }
    }
    if plugin.keywords.len() > MAX_CATALOG_KEYWORDS {
        return Err(format!(
            "插件 {} 的关键词最多 {MAX_CATALOG_KEYWORDS} 个",
            plugin.id
        ));
    }
    for keyword in &plugin.keywords {
        if keyword.trim().is_empty() || keyword.chars().count() > 40 {
            return Err(format!("插件 {} 的关键词不合法", plugin.id));
        }
    }
    let release = &plugin.latest;
    if !valid_version(&release.version) {
        return Err(format!("插件 {} 的版本必须是 x.y.z", plugin.id));
    }
    if !release.min_app_version.is_empty() && !valid_version(&release.min_app_version) {
        return Err(format!("插件 {} 的 minAppVersion 必须是 x.y.z", plugin.id));
    }
    if !allowed_update_zip_url(&release.zip) {
        return Err(format!("插件 {} 的 zip 必须是 https:// 地址", plugin.id));
    }
    if !valid_sha256(&release.sha256) {
        return Err(format!("插件 {} 的 sha256 必须是 64 位十六进制", plugin.id));
    }
    if release.size == 0 || release.size > MAX_UPDATE_ZIP_BYTES {
        return Err(format!("插件 {} 的 size 不合法", plugin.id));
    }
    if release.published_at.chars().count() > 40 || release.changelog.chars().count() > 4000 {
        return Err(format!("插件 {} 的发布信息过长", plugin.id));
    }
    for permission in &release.permissions {
        if !is_allowed_permission(permission) {
            return Err(format!(
                "插件 {} 声明了不支持的权限：{permission}",
                plugin.id
            ));
        }
    }
    for capability in &release.capabilities {
        if !CAPABILITIES.iter().any(|(name, _)| *name == capability) {
            return Err(format!("插件 {} 声明了未知能力：{capability}", plugin.id));
        }
    }
    if release.screenshots.len() > MAX_CATALOG_SCREENSHOTS {
        return Err(format!(
            "插件 {} 的截图最多 {MAX_CATALOG_SCREENSHOTS} 个",
            plugin.id
        ));
    }
    for screenshot in &release.screenshots {
        if !valid_https_url(screenshot, 2000) {
            return Err(format!("插件 {} 的截图必须是 https:// 地址", plugin.id));
        }
    }
    if let Some(signature) = &release.signature {
        if !valid_key(&signature.key_id)
            || signature.value.is_empty()
            || signature.value.len() > 2048
        {
            return Err(format!("插件 {} 的签名格式不合法", plugin.id));
        }
    }
    Ok(())
}

async fn read_catalog_body(response: reqwest::Response) -> Result<Vec<u8>, String> {
    read_limited_body(response, MAX_CATALOG_BYTES, "插件索引").await
}

async fn read_limited_body(
    response: reqwest::Response,
    max_bytes: usize,
    label: &str,
) -> Result<Vec<u8>, String> {
    if response
        .content_length()
        .is_some_and(|length| length > max_bytes as u64)
    {
        return Err(format!("{label}超过 {} KiB", max_bytes / 1024));
    }
    let mut body = Vec::new();
    let mut stream = response.bytes_stream();
    while let Some(chunk) = stream.next().await {
        let chunk = chunk.map_err(|error| format!("读取{label}失败：{error}"))?;
        if body.len() + chunk.len() > max_bytes {
            return Err(format!("{label}超过 {} KiB", max_bytes / 1024));
        }
        body.extend_from_slice(&chunk);
    }
    Ok(body)
}

fn update_client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(UPDATE_DOWNLOAD_TIMEOUT_SECS))
        .user_agent(format!("Wensu/{}", HOST_VERSION))
        .redirect(reqwest::redirect::Policy::custom(|attempt| {
            if attempt.url().scheme() == "https"
                || (cfg!(any(test, debug_assertions)) && is_loopback_http(attempt.url()))
            {
                attempt.follow()
            } else {
                attempt.error(std::io::Error::new(
                    std::io::ErrorKind::Other,
                    "插件更新不允许重定向到非 HTTPS 地址",
                ))
            }
        }))
        .build()
        .map_err(|error| format!("创建下载客户端失败：{error}"))
}

fn is_loopback_http(url: &reqwest::Url) -> bool {
    url.scheme() == "http"
        && matches!(
            url.host_str(),
            Some("127.0.0.1") | Some("localhost") | Some("::1")
        )
}

fn allowed_update_zip_url(value: &str) -> bool {
    valid_https_url(value, 2000)
        || (cfg!(any(test, debug_assertions))
            && !value.chars().any(char::is_whitespace)
            && reqwest::Url::parse(value)
                .ok()
                .is_some_and(|url| is_loopback_http(&url) && url.port().is_some()))
}

/// Streams the archive to `destination`, hashing as it writes. A size cap is
/// enforced both from `Content-Length` (early reject) and from actual bytes
/// (missing or lying header). The caller removes the partial file on error.
async fn download_verified_zip(
    client: &reqwest::Client,
    url: &str,
    expected_sha256: &str,
    destination: &Path,
) -> Result<(), String> {
    if !allowed_update_zip_url(url) {
        return Err("插件包地址必须是 https://".into());
    }
    let expected = expected_sha256.to_ascii_lowercase();
    let response = client
        .get(url)
        .send()
        .await
        .map_err(|error| format!("下载插件包失败：{error}"))?;
    if !response.status().is_success() {
        return Err(format!(
            "下载插件包返回 HTTP {}",
            response.status().as_u16()
        ));
    }
    if response
        .content_length()
        .is_some_and(|length| length > MAX_UPDATE_ZIP_BYTES)
    {
        return Err(format!(
            "插件包超过 {} MiB",
            MAX_UPDATE_ZIP_BYTES / 1024 / 1024
        ));
    }
    let mut file =
        fs::File::create(destination).map_err(|error| format!("创建临时文件失败：{error}"))?;
    let mut hasher = Sha256::new();
    let mut total = 0u64;
    let mut stream = response.bytes_stream();
    while let Some(chunk) = stream.next().await {
        let chunk = chunk.map_err(|error| format!("下载插件包中断：{error}"))?;
        total = total
            .checked_add(chunk.len() as u64)
            .ok_or_else(|| "插件包大小溢出".to_string())?;
        if total > MAX_UPDATE_ZIP_BYTES {
            return Err(format!(
                "插件包超过 {} MiB",
                MAX_UPDATE_ZIP_BYTES / 1024 / 1024
            ));
        }
        hasher.update(&chunk);
        file.write_all(&chunk)
            .map_err(|error| format!("写入插件包失败：{error}"))?;
    }
    if total == 0 {
        return Err("插件包是空的".into());
    }
    file.flush()
        .map_err(|error| format!("写入插件包失败：{error}"))?;
    let actual = hex::encode(hasher.finalize());
    if actual != expected {
        return Err(format!(
            "插件包 SHA256 校验失败：期望 {expected}，实际 {actual}。当前插件未改动。"
        ));
    }
    Ok(())
}

/// Reads only `plugin.json` to confirm the archive really is the advertised
/// id/version before handing it to `install_zip`.
fn read_zip_manifest_identity(path: &Path) -> Result<(String, String), String> {
    let file = fs::File::open(path).map_err(|error| format!("打开插件包失败：{error}"))?;
    let mut archive =
        zip::ZipArchive::new(file).map_err(|error| format!("插件包不是有效 ZIP：{error}"))?;
    if archive.len() > MAX_ZIP_ENTRIES {
        return Err(format!("ZIP 最多 {MAX_ZIP_ENTRIES} 个条目"));
    }
    let mut files: Vec<(usize, String)> = Vec::new();
    for index in 0..archive.len() {
        let entry = archive
            .by_index(index)
            .map_err(|error| format!("读取插件包条目失败：{error}"))?;
        let name = entry.name().to_string();
        if is_ignored_zip_entry(&name) {
            continue;
        }
        validate_zip_entry(&name, entry.is_dir(), entry.unix_mode())?;
        if !entry.is_dir() {
            files.push((index, name));
        }
    }
    let root = zip_root_folder(&files)?;
    let manifest_name = if root.is_empty() {
        "plugin.json".to_string()
    } else {
        format!("{root}/plugin.json")
    };
    let index = files
        .iter()
        .find(|(_, name)| name == &manifest_name)
        .map(|(index, _)| *index)
        .ok_or_else(|| "插件包里没有 plugin.json".to_string())?;
    let entry = archive
        .by_index(index)
        .map_err(|error| format!("读取插件清单失败：{error}"))?;
    if entry.size() > MAX_MANIFEST_BYTES {
        return Err(format!(
            "plugin.json 超过 {} KiB",
            MAX_MANIFEST_BYTES / 1024
        ));
    }
    let mut text = String::new();
    entry
        .take(MAX_MANIFEST_BYTES + 1)
        .read_to_string(&mut text)
        .map_err(|_| "plugin.json 不是 UTF-8 文本".to_string())?;
    if text.len() as u64 > MAX_MANIFEST_BYTES {
        return Err(format!(
            "plugin.json 超过 {} KiB",
            MAX_MANIFEST_BYTES / 1024
        ));
    }
    let manifest: PluginManifest =
        serde_json::from_str(&text).map_err(|error| format!("plugin.json 解析失败：{error}"))?;
    Ok((manifest.id, manifest.version))
}

async fn read_registry_body(response: reqwest::Response) -> Result<String, String> {
    if response
        .content_length()
        .is_some_and(|length| length > MAX_REGISTRY_BYTES as u64)
    {
        return Err(format!("更新源超过 {} KiB", MAX_REGISTRY_BYTES / 1024));
    }
    let mut body = Vec::new();
    let mut stream = response.bytes_stream();
    while let Some(chunk) = stream.next().await {
        let chunk = chunk.map_err(|error| format!("读取更新源失败：{error}"))?;
        if body.len() + chunk.len() > MAX_REGISTRY_BYTES {
            return Err(format!("更新源超过 {} KiB", MAX_REGISTRY_BYTES / 1024));
        }
        body.extend_from_slice(&chunk);
    }
    String::from_utf8(body).map_err(|_| "更新源不是 UTF-8 文本".into())
}

fn select_registry_entry(value: Value, id: &str) -> Result<PluginRegistryEntry, String> {
    let candidate = if let Some(items) = value.get("plugins").and_then(Value::as_array) {
        items
            .iter()
            .find(|item| item.get("id").and_then(Value::as_str) == Some(id))
            .cloned()
            .ok_or_else(|| format!("更新源里没有插件 {id}"))?
    } else if let Some(items) = value.as_array() {
        items
            .iter()
            .find(|item| item.get("id").and_then(Value::as_str) == Some(id))
            .cloned()
            .ok_or_else(|| format!("更新源里没有插件 {id}"))?
    } else {
        value
    };
    let entry: PluginRegistryEntry = serde_json::from_value(candidate)
        .map_err(|error| format!("registry 字段不完整：{error}"))?;
    validate_registry_entry(&entry, id)?;
    Ok(entry)
}

fn validate_registry_entry(entry: &PluginRegistryEntry, id: &str) -> Result<(), String> {
    if entry.id != id {
        return Err(format!("registry id 不匹配：{} != {id}", entry.id));
    }
    if !valid_version(&entry.version) {
        return Err("registry version 必须是 x.y.z".into());
    }
    if !valid_https_url(&entry.zip, 2000) {
        return Err("registry zip 必须是 https:// 地址".into());
    }
    if !valid_sha256(&entry.sha256) {
        return Err("registry sha256 必须是 64 位十六进制".into());
    }
    if !entry.min_app_version.is_empty() && !valid_version(&entry.min_app_version) {
        return Err("registry minAppVersion 必须是 x.y.z".into());
    }
    Ok(())
}

fn read_plugin_version(dir: &Path) -> Option<String> {
    let text = fs::read_to_string(dir.join("plugin.json")).ok()?;
    let manifest: PluginManifest = serde_json::from_str(&text).ok()?;
    (!manifest.version.is_empty()).then_some(manifest.version)
}

fn read_plugin_permissions(dir: &Path) -> Option<Vec<String>> {
    let text = fs::read_to_string(dir.join("plugin.json")).ok()?;
    let manifest: PluginManifest = serde_json::from_str(&text).ok()?;
    Some(manifest.permissions)
}

fn previous_plugin_dir(root: &Path, id: &str) -> PathBuf {
    root.join(format!(".previous-{id}"))
}

fn previous_plugin_version(root: &Path, id: &str) -> String {
    read_plugin_version(&previous_plugin_dir(root, id)).unwrap_or_default()
}

fn is_legacy_example_id(id: &str) -> bool {
    LEGACY_EXAMPLE_PLUGIN_IDS.contains(&id)
}

fn is_hidden_plugin_id(id: &str) -> bool {
    HIDDEN_PLUGIN_IDS.contains(&id)
}

fn remove_legacy_example_plugins(root: &Path, state: &mut StateFile) -> bool {
    let mut changed = false;
    for id in LEGACY_EXAMPLE_PLUGIN_IDS {
        let dir = root.join(id);
        if dir.exists() && fs::remove_dir_all(&dir).is_ok() {
            changed = true;
        }
        let previous = previous_plugin_dir(root, id);
        if previous.exists() {
            let _ = fs::remove_dir_all(&previous);
        }
        if state.plugins.remove(*id).is_some() {
            changed = true;
        }
    }
    changed
}

fn version_cmp(left: &str, right: &str) -> i32 {
    let parse = |value: &str| -> Vec<u64> {
        value
            .split('.')
            .map(|part| part.parse::<u64>().unwrap_or(0))
            .collect()
    };
    let a = parse(left);
    let b = parse(right);
    for index in 0..3 {
        let x = a.get(index).copied().unwrap_or(0);
        let y = b.get(index).copied().unwrap_or(0);
        if x != y {
            return if x > y { 1 } else { -1 };
        }
    }
    0
}

fn load_state(root: &Path) -> StateFile {
    fs::read_to_string(root.join("state.json"))
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

fn save_state(root: &Path, state: &StateFile) -> Result<(), String> {
    let text = serde_json::to_string_pretty(state).map_err(|error| error.to_string())?;
    let temp = root.join("state.json.tmp");
    fs::write(&temp, text).map_err(|error| error.to_string())?;
    let target = root.join("state.json");
    if target.exists() {
        fs::remove_file(&target).map_err(|error| error.to_string())?;
    }
    fs::rename(&temp, target).map_err(|error| error.to_string())
}

fn copy_dir(from: &Path, to: &Path) -> Result<(), String> {
    fs::create_dir_all(to).map_err(|error| format!("创建插件站点目录失败：{error}"))?;
    for entry in fs::read_dir(from).map_err(|error| error.to_string())? {
        let entry = entry.map_err(|error| error.to_string())?;
        let source = entry.path();
        let target = to.join(entry.file_name());
        if source.is_dir() {
            copy_dir(&source, &target)?;
        } else {
            fs::copy(&source, &target)
                .map_err(|error| format!("复制插件站点文件 {} 失败：{error}", source.display()))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dev_pane_url_is_loopback_only_and_kept_in_debug_builds() {
        assert!(valid_dev_pane_url(""));
        assert!(valid_dev_pane_url("http://127.0.0.1:5173"));
        assert!(valid_dev_pane_url("http://localhost:5173/index.html?x=1"));
        assert!(!valid_dev_pane_url("https://127.0.0.1:5173"));
        assert!(!valid_dev_pane_url("http://127.0.0.1"));
        assert!(!valid_dev_pane_url("http://example.com:5173"));
        assert!(!valid_dev_pane_url("http://user:pass@127.0.0.1:5173"));
        let manifest: PluginManifest = serde_json::from_str(
            r#"{
  "id":"test.dev-pane","name":"Dev","version":"1.0.0","apiVersion":2,
  "description":"","author":"","main":"main.js","permissions":["git:read"],
  "panels":[{"id":"workbench","title":"Dev","url":"https://example.com/","local":"index.html",
    "context":"workbench","capabilities":["git.read"],"devPaneUrl":"http://127.0.0.1:5173"}]
}"#,
        )
        .unwrap();
        assert_eq!(validate_manifest(&manifest), "");
        let info = info_from_manifest(&manifest, Path::new("D:/Develop/test.dev-pane"));
        assert_eq!(info.panels[0].dev_pane_url, "http://127.0.0.1:5173");
    }

    fn temp_root() -> PathBuf {
        let root =
            std::env::temp_dir().join(format!("yebian-plugins-{}", uuid::Uuid::new_v4().simple()));
        fs::create_dir_all(&root).unwrap();
        root
    }

    #[test]
    fn capability_audit_keeps_a_bounded_newest_first_ring() {
        let root = temp_root();
        let manager = PluginManager::open(root.clone());
        for index in 0..(AUDIT_HISTORY_LEN + 5) {
            manager
                .record_audit(PluginAuditInput {
                    plugin_id: if index % 2 == 0 {
                        "test.audit-a".into()
                    } else {
                        "test.audit-b".into()
                    },
                    capability: "git.read".into(),
                    method: format!("method-{index}"),
                    duration_ms: index as u64,
                    ok: index % 3 != 0,
                    error: if index % 3 == 0 {
                        "failed".into()
                    } else {
                        String::new()
                    },
                })
                .unwrap();
        }
        let recent = manager.audit_recent(None, Some(AUDIT_HISTORY_LEN));
        assert_eq!(recent.len(), AUDIT_HISTORY_LEN);
        assert_eq!(recent[0].method, format!("method-{}", AUDIT_HISTORY_LEN + 4));
        assert_eq!(
            recent.last().map(|event| event.method.as_str()),
            Some("method-5")
        );
        assert!(recent.iter().all(|event| event.capability == "git.read"));

        let filtered = manager.audit_recent(Some("test.audit-a"), Some(3));
        assert_eq!(filtered.len(), 3);
        assert!(filtered.iter().all(|event| event.plugin_id == "test.audit-a"));
        assert_eq!(filtered[0].method, format!("method-{}", AUDIT_HISTORY_LEN + 4));

        manager.clear_audit(Some("test.audit-a"));
        assert!(manager.audit_recent(Some("test.audit-a"), None).is_empty());
        assert!(!manager.audit_recent(Some("test.audit-b"), None).is_empty());
        manager.clear_audit(None);
        assert!(manager.audit_recent(None, None).is_empty());
        let _ = fs::remove_dir_all(root);
    }

    fn plugin(root: &Path, id: &str, permissions: &str) {
        let dir = root.join(id);
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("plugin.json"),
            format!(
                r#"{{
  "id": "{id}",
  "name": "测试插件",
  "version": "1.0.0",
  "apiVersion": 1,
  "main": "main.js",
  "permissions": [{permissions}],
  "commands": [{{ "id": "run", "title": "运行", "context": "note" }}]
}}"#
            ),
        )
        .unwrap();
        fs::write(
            dir.join("main.js"),
            "margin.commands.run = async () => ({ message: 'ok' })",
        )
        .unwrap();
    }

    #[test]
    fn scan_requires_permission_before_enable() {
        let root = temp_root();
        plugin(&root, "test.plugin", "\"notes:read\"");
        let manager = PluginManager::open(root.clone());
        let list = manager.scan();
        assert_eq!(list.len(), 1);
        assert!(list[0].error.is_empty());
        assert!(manager.set_enabled("test.plugin", true, vec![]).is_err());
        let enabled = manager
            .set_enabled("test.plugin", true, vec!["notes:read".into()])
            .unwrap();
        assert!(enabled.enabled);
        assert!(
            manager
                .source("test.plugin")
                .unwrap()
                .contains("margin.commands")
        );
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn legacy_example_plugins_are_removed_without_touching_user_plugins() {
        let root = temp_root();
        for id in LEGACY_EXAMPLE_PLUGIN_IDS {
            plugin(&root, id, "");
        }
        plugin(&root, "example.user-kept", "");
        let mut state = StateFile::default();
        state.plugins.insert(
            "example.word-count".into(),
            PluginState {
                enabled: true,
                ..Default::default()
            },
        );
        save_state(&root, &state).unwrap();

        let manager = PluginManager::open(root.clone());
        for id in LEGACY_EXAMPLE_PLUGIN_IDS {
            assert!(!root.join(id).exists(), "legacy example {id} still exists");
        }
        assert!(root.join("example.user-kept").exists());
        let list = manager.scan();
        assert!(list.iter().all(|item| !is_legacy_example_id(&item.id)));
        assert!(list.iter().any(|item| item.id == "example.user-kept"));
        assert!(!load_state(&root).plugins.contains_key("example.word-count"));
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn hidden_plugin_is_not_scanned_and_keeps_files_state_and_data() {
        let root = temp_root();
        let id = "groupferry.pane";
        plugin(&root, id, "\"storage:readwrite\"");
        let mut state = StateFile::default();
        state.plugins.insert(
            id.into(),
            PluginState {
                enabled: true,
                permissions: vec!["storage:readwrite".into()],
                install_source: "catalog".into(),
                ..Default::default()
            },
        );
        save_state(&root, &state).unwrap();

        let manager = PluginManager::open(root.clone());
        assert!(is_hidden_plugin_id(id));
        assert!(manager.scan().iter().all(|item| item.id != id));
        assert!(root.join(id).join("plugin.json").is_file());
        assert!(manager.source(id).is_err());
        let kept = load_state(&root).plugins.get(id).cloned().unwrap();
        assert!(kept.enabled);
        assert_eq!(kept.permissions, vec!["storage:readwrite"]);
        assert_eq!(kept.install_source, "catalog");
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn rich_metadata_is_exposed() {
        let root = temp_root();
        let dir = root.join("test.rich");
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("plugin.json"),
            r#"{
  "id":"test.rich","name":"富元数据","version":"1.0.0","apiVersion":1,"main":"main.js",
  "description":"一句话介绍","author":"作者","homepage":"https://example.com/plugin",
  "repository":"https://github.com/example/plugin","license":"GPL-3.0",
  "features":["功能一","功能二"],"icon":"assets/icon.svg",
  "screenshots":["assets/shot.jpg"]
}"#,
        )
        .unwrap();
        fs::write(dir.join("main.js"), "margin.commands.run = () => ({})").unwrap();
        let manager = PluginManager::open(root.clone());
        let info = manager.scan().pop().unwrap();
        assert!(info.error.is_empty(), "{}", info.error);
        assert_eq!(info.homepage, "https://example.com/plugin");
        assert_eq!(info.repository, "https://github.com/example/plugin");
        assert_eq!(info.license, "GPL-3.0");
        assert_eq!(info.features, vec!["功能一", "功能二"]);
        assert_eq!(info.icon, "assets/icon.svg");
        assert_eq!(info.screenshots, vec!["assets/shot.jpg"]);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn rejects_unsafe_metadata_links_and_paths() {
        let root = temp_root();
        let cases = [
            (
                "test.http",
                r#""homepage":"http://example.com""#,
                "homepage",
            ),
            ("test.icon", r#""icon":"../icon.svg""#, "icon"),
            ("test.shot", r#""screenshots":["/abs.png"]"#, "screenshot"),
        ];
        for (id, field, expected) in cases {
            let dir = root.join(id);
            fs::create_dir_all(&dir).unwrap();
            fs::write(
                dir.join("plugin.json"),
                format!(
                    r#"{{"id":"{id}","name":"坏元数据","version":"1.0.0","apiVersion":1,"main":"main.js",{field}}}"#
                ),
            )
            .unwrap();
            fs::write(dir.join("main.js"), "margin.commands.run = () => ({})").unwrap();
        }
        let manager = PluginManager::open(root.clone());
        let list = manager.scan();
        for (id, _, expected) in cases {
            let info = list.iter().find(|item| item.id == id).unwrap();
            assert!(info.error.contains(expected), "{id}: {}", info.error);
        }
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn rejects_path_traversal_and_unknown_permissions() {
        let root = temp_root();
        plugin(&root, "test.plugin", "\"notes:read\"");
        let manager = PluginManager::open(root.clone());
        assert!(
            manager
                .set_enabled("test.plugin", true, vec!["net:all".into()])
                .is_err()
        );

        let dir = root.join("bad.plugin");
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("plugin.json"),
            r#"{"id":"bad.plugin","name":"坏插件","version":"1.0.0","apiVersion":1,"main":"../x.js"}"#,
        )
        .unwrap();
        let list = manager.scan();
        let bad = list.iter().find(|item| item.id == "bad.plugin").unwrap();
        assert!(bad.error.contains("单个 .js"), "{}", bad.error);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn network_permissions_are_domain_scoped_and_reject_local_hosts() {
        for allowed in [
            "network:api.example.com",
            "network:*.example.com",
            "network:*",
            "notes:read:current",
            "notes:read:all",
        ] {
            assert!(is_allowed_permission(allowed), "{allowed}");
        }
        for rejected in [
            "network:",
            "network:localhost",
            "network:127.0.0.1",
            "network:*.com",
            "network:Example.com",
            "network:https://example.com",
            "network:api.example.com:443",
            "network:api.example.com/path",
            "network:example.local",
            "network:*.example.local",
            "network:api..example.com",
            "network:-api.example.com",
            "net:all",
        ] {
            assert!(!is_allowed_permission(rejected), "{rejected}");
        }

        let root = temp_root();
        plugin(&root, "test.network", "\"network:api.example.com\"");
        let manager = PluginManager::open(root.clone());
        let list = manager.scan();
        assert!(list[0].error.is_empty(), "{}", list[0].error);
        assert!(manager
            .set_enabled("test.network", true, vec!["network:api.example.com".into()])
            .is_ok());
        assert!(manager
            .set_enabled("test.network", true, vec!["network:localhost".into()])
            .is_err());
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn browser_open_permission_is_granted_explicitly() {
        let root = temp_root();
        plugin(&root, "test.browser", "\"browser:open\"");
        let manager = PluginManager::open(root.clone());
        let list = manager.scan();
        assert!(list[0].error.is_empty(), "{}", list[0].error);
        let enabled = manager
            .set_enabled("test.browser", true, vec!["browser:open".into()])
            .unwrap();
        assert!(
            enabled
                .granted_permissions
                .contains(&"browser:open".to_string())
        );
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn plugin_storage_is_opt_in_and_persists_across_manager_reopen() {
        let root = temp_root();
        plugin(&root, "test.storage", "\"storage:readwrite\"");
        let manager = PluginManager::open(root.clone());
        assert!(manager.storage_get("test.storage", "bookmarks.v1").is_err());
        manager
            .set_enabled("test.storage", true, vec!["storage:readwrite".into()])
            .unwrap();
        assert_eq!(
            manager.storage_get("test.storage", "bookmarks.v1").unwrap(),
            None
        );
        manager
            .storage_set(
                "test.storage",
                "bookmarks.v1",
                r#"[{"url":"https://example.com"}]"#,
            )
            .unwrap();
        assert!(manager.storage_set("test.storage", "", "x").is_err());
        assert!(
            manager
                .storage_set(
                    "test.storage",
                    "too-large",
                    &"x".repeat(MAX_STORAGE_VALUE_BYTES + 1)
                )
                .is_err()
        );
        let storage_file = root.join(".storage").join("test.storage.json");
        assert!(storage_file.is_file());
        let info = manager
            .scan()
            .into_iter()
            .find(|item| item.id == "test.storage")
            .unwrap();
        assert!(info.size_bytes > 0);
        assert!(info.storage_bytes >= 20, "{}", info.storage_bytes);
        assert!(!manager.scan().iter().any(|item| item.id.starts_with('.')));

        let reopened = PluginManager::open(root.clone());
        assert_eq!(
            reopened
                .storage_get("test.storage", "bookmarks.v1")
                .unwrap()
                .as_deref(),
            Some(r#"[{"url":"https://example.com"}]"#)
        );
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn settings_are_normalized_and_validated() {
        let root = temp_root();
        let dir = root.join("test.settings");
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("plugin.json"),
            r#"{
  "id":"test.settings","name":"设置","version":"1.0.0","apiVersion":1,"main":"main.js",
  "settings":[{"key":"includeCode","label":"包含代码","type":"boolean","default":true}],
  "commands":[{"id":"run","title":"运行"}]
}"#,
        )
        .unwrap();
        fs::write(dir.join("main.js"), "margin.commands.run = () => ({})").unwrap();
        let manager = PluginManager::open(root.clone());
        let info = manager.scan().pop().unwrap();
        assert_eq!(info.settings_values["includeCode"], json!(true));
        assert!(
            manager
                .save_settings("test.settings", json!({"includeCode":"yes"}))
                .is_err()
        );
        assert!(
            manager
                .save_settings("test.settings", json!({"unknown":true}))
                .is_err()
        );
        let saved = manager
            .save_settings("test.settings", json!({"includeCode":false}))
            .unwrap();
        assert_eq!(saved.settings_values["includeCode"], json!(false));
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn panel_manifests_require_https_and_api_v2() {
        let root = temp_root();
        let dir = root.join("test.panel");
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("plugin.json"),
            r#"{
  "id":"test.panel","name":"面板","version":"1.0.0","apiVersion":2,"main":"main.js",
  "panels":[{"id":"view","title":"预览","url":"https://example.com/?year={year}","fields":[{"key":"year","label":"年份","type":"number"}]}],
  "commands":[{"id":"open","title":"打开"}]
}"#,
        )
        .unwrap();
        fs::write(
            dir.join("main.js"),
            "margin.commands.open = () => ({ panel: { id: 'view', params: {} } })",
        )
        .unwrap();
        let manager = PluginManager::open(root.clone());
        let list = manager.scan();
        assert!(list[0].error.is_empty(), "{}", list[0].error);
        assert_eq!(list[0].panels.len(), 1);
        assert_eq!(list[0].panels[0].fields[0].kind, "number");

        fs::write(
            dir.join("plugin.json"),
            r#"{
  "id":"test.panel","name":"面板","version":"1.0.0","apiVersion":2,"main":"main.js",
  "panels":[{"id":"view","title":"预览","url":"http://example.com/?year={year}"}]
}"#,
        )
        .unwrap();
        let list = manager.scan();
        assert!(list[0].error.contains("https"));
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn site_entry_stays_inside_the_plugin_site() {
        let root =
            std::env::temp_dir().join(format!("yebian-plugin-site-{}", uuid::Uuid::new_v4()));
        let site = root.join("jiangshan.atlas").join("site");
        fs::create_dir_all(&site).unwrap();
        fs::write(site.join("index.html"), "<html></html>").unwrap();
        let manager = PluginManager::open(root.clone());
        assert!(
            manager
                .site_entry("jiangshan.atlas", "index.html")
                .is_some()
        );
        assert!(
            manager
                .site_entry("jiangshan.atlas", "../plugin.json")
                .is_none()
        );
        assert!(manager.site_entry("jiangshan.atlas", "C:\\x").is_none());
        assert!(manager.site_entry("other", "index.html").is_none());
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn builtin_plugin_installs_once_without_overwriting() {
        let root = temp_root();
        let manager = PluginManager::open(root.clone());
        let first = manager.install_examples().unwrap();
        assert!(first.iter().any(|item| item.id == "jiangshan.atlas"));
        fs::write(root.join("jiangshan.atlas/main.js"), "custom").unwrap();
        fs::create_dir_all(root.join("jiangshan.atlas/site")).unwrap();
        fs::write(
            root.join("jiangshan.atlas/site/index.html"),
            "<html></html>",
        )
        .unwrap();
        manager.install_examples().unwrap();
        assert_eq!(
            fs::read_to_string(root.join("jiangshan.atlas/main.js")).unwrap(),
            "custom"
        );
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn builtin_plugin_upgrade_replaces_files_and_keeps_state() {
        let root = temp_root();
        let manager = PluginManager::open(root.clone());
        manager.install_examples().unwrap();
        fs::create_dir_all(root.join("jiangshan.atlas/site")).unwrap();
        fs::write(
            root.join("jiangshan.atlas/site/index.html"),
            "<html></html>",
        )
        .unwrap();
        let manifest_path = root.join("jiangshan.atlas/plugin.json");
        let mut manifest: Value =
            serde_json::from_str(&fs::read_to_string(&manifest_path).unwrap()).unwrap();
        manifest["version"] = json!("0.9.0");
        fs::write(&manifest_path, serde_json::to_string(&manifest).unwrap()).unwrap();
        fs::write(root.join("jiangshan.atlas/main.js"), "old").unwrap();
        manager
            .set_enabled("jiangshan.atlas", true, vec!["notes:read:current".into()])
            .unwrap();

        let list = manager.install_examples().unwrap();
        let atlas = list
            .iter()
            .find(|item| item.id == "jiangshan.atlas")
            .unwrap();
        assert_ne!(atlas.version, "0.9.0");
        assert!(atlas.enabled);
        assert!(
            fs::read_to_string(root.join("jiangshan.atlas/main.js"))
                .unwrap()
                .contains("margin.commands")
        );
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn builtin_vibefather_plugin_installs_its_site_and_narrow_capabilities() {
        let root = temp_root();
        let manager = PluginManager::open(root.clone());
        let list = manager.install_examples().unwrap();
        let plugin = list
            .iter()
            .find(|item| item.id == "vibefather.workbench")
            .unwrap();
        assert!(plugin.error.is_empty());
        assert_eq!(
            plugin.permissions.iter().map(String::as_str).collect::<Vec<_>>(),
            vec!["vibefather:read", "vibefather:manage", "vibefather:run"]
        );
        assert_eq!(
            plugin.panels[0]
                .capabilities
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>(),
            vec!["vibefather.read", "vibefather.manage", "vibefather.run"]
        );
        for name in ["index.html", "app.css", "app.js"] {
            assert!(root.join("vibefather.workbench/site").join(name).is_file());
        }
        assert!(manager.site_entry("vibefather.workbench", "app.js").is_some());
        let _ = fs::remove_dir_all(root);
    }

    fn write_zip(path: &Path, entries: &[(&str, &str)]) {
        use std::io::Write;
        let file = fs::File::create(path).unwrap();
        let mut writer = zip::ZipWriter::new(file);
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        for (name, content) in entries {
            writer.start_file(*name, options).unwrap();
            writer.write_all(content.as_bytes()).unwrap();
        }
        writer.finish().unwrap();
    }

    fn write_version_zip(path: &Path, id: &str, version: &str, marker: &str, permissions: &[&str]) {
        let permissions = permissions
            .iter()
            .map(|permission| format!("\"{permission}\""))
            .collect::<Vec<_>>()
            .join(",");
        let manifest = format!(
            r#"{{"id":"{id}","name":"ZIP 插件","version":"{version}","apiVersion":1,"main":"main.js","permissions":[{permissions}]}}"#
        );
        let main = format!("margin.commands.run = async () => ({{ message: '{marker}' }})");
        write_zip(
            path,
            &[
                ("plugin.json", manifest.as_str()),
                ("main.js", main.as_str()),
            ],
        );
    }

    fn write_registry_update_zip(path: &Path, id: &str, version: &str, marker: &str) {
        let manifest = format!(
            r#"{{"id":"{id}","name":"更新测试","version":"{version}","apiVersion":1,"main":"main.js",
  "permissions":["notes:read"],
  "settings":[{{"key":"threshold","label":"阈值","type":"number","default":3}}],
  "commands":[{{"id":"run","title":"运行"}}]}}"#
        );
        let main = format!("margin.commands.run = async () => ({{ message: '{marker}' }})");
        write_zip(
            path,
            &[
                ("plugin.json", manifest.as_str()),
                ("main.js", main.as_str()),
            ],
        );
    }

    #[test]
    fn panel_capabilities_must_be_known_and_declare_permissions() {
        let root = temp_root();
        let cases = [
            (
                "test.missing",
                r#"["git.read","git.write"]"#,
                r#"["git:read"]"#,
                "git.write",
            ),
            (
                "test.unknown",
                r#"["git.read","nope.read"]"#,
                r#"["git:read"]"#,
                "未知能力",
            ),
        ];
        for (id, capabilities, permissions, expected) in cases {
            let dir = root.join(id);
            fs::create_dir_all(&dir).unwrap();
            fs::write(
                dir.join("plugin.json"),
                format!(
                    r#"{{"id":"{id}","name":"能力","version":"1.0.0","apiVersion":2,"main":"main.js",
  "permissions":{permissions},
  "panels":[{{"id":"p","title":"P","url":"https://example.com/","context":"workbench","capabilities":{capabilities}}}]}}"#
                ),
            )
            .unwrap();
            fs::write(dir.join("main.js"), "").unwrap();
        }
        let manager = PluginManager::open(root.clone());
        let list = manager.scan();
        for (id, _, _, expected) in cases {
            let info = list.iter().find(|item| item.id == id).unwrap();
            assert!(info.error.contains(expected), "{id}: {}", info.error);
        }
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn min_app_version_rejects_a_newer_requirement() {
        let root = temp_root();
        let dir = root.join("test.future");
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("plugin.json"),
            r#"{"id":"test.future","name":"未来","version":"1.0.0","apiVersion":1,"main":"main.js","minAppVersion":"99.0.0"}"#,
        )
        .unwrap();
        fs::write(dir.join("main.js"), "").unwrap();
        let manager = PluginManager::open(root.clone());
        let info = manager.scan().pop().unwrap();
        assert!(info.error.contains("99.0.0"), "{}", info.error);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn installs_zip_from_a_top_level_folder_and_keeps_state() {
        let root = temp_root();
        plugin(&root, "test.zip", "\"notes:read\"");
        let manager = PluginManager::open(root.clone());
        manager
            .set_enabled("test.zip", true, vec!["notes:read".into()])
            .unwrap();
        let manifest = r#"{"id":"test.zip","name":"ZIP 插件","version":"2.0.0","apiVersion":1,"main":"main.js","permissions":["notes:read"]}"#;
        let zip_path = root.join("package.zip");
        write_zip(
            &zip_path,
            &[
                ("test.zip/plugin.json", manifest),
                (
                    "test.zip/main.js",
                    "margin.commands.run = () => ({ message: 'v2' })",
                ),
                ("test.zip/site/index.html", "<html></html>"),
            ],
        );

        let result = manager.install_zip(&zip_path, false).unwrap();
        assert_eq!(result.plugin.version, "2.0.0");
        assert_eq!(result.previous_version, "1.0.0");
        assert!(result.replaced);
        assert!(result.plugin.enabled);
        assert_eq!(result.plugin.install_source, "manual-zip");
        assert_eq!(result.plugin.signature_key_id, "");
        assert!(!result.plugin.signature_verified);
        assert!(
            result
                .plugin
                .granted_permissions
                .contains(&"notes:read".to_string())
        );
        assert!(manager.source("test.zip").unwrap().contains("v2"));
        assert!(root.join("test.zip/site/index.html").is_file());
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn installs_zip_with_manifest_at_the_root() {
        let root = temp_root();
        let manager = PluginManager::open(root.clone());
        let zip_path = root.join("root.zip");
        write_zip(
            &zip_path,
            &[
                (
                    "plugin.json",
                    r#"{"id":"test.flat","name":"扁平","version":"1.0.0","apiVersion":1,"main":"main.js"}"#,
                ),
                ("main.js", ""),
            ],
        );
        let result = manager.install_zip(&zip_path, false).unwrap();
        assert_eq!(result.plugin.id, "test.flat");
        assert!(!result.replaced);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn zip_install_accepts_matching_sidecar_checksum() {
        let root = temp_root();
        let manager = PluginManager::open(root.clone());
        let zip_path = root.join("checked.zip");
        write_zip(
            &zip_path,
            &[
                (
                    "plugin.json",
                    r#"{"id":"test.checked","name":"校验包","version":"1.0.0","apiVersion":1,"main":"main.js"}"#,
                ),
                ("main.js", ""),
            ],
        );
        let digest = file_sha256(&zip_path).unwrap();
        fs::write(checksum_path(&zip_path), format!("{digest}  checked.zip\n")).unwrap();
        let result = manager.install_zip(&zip_path, false).unwrap();
        assert_eq!(result.plugin.id, "test.checked");
        assert!(!result.replaced);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn zip_install_rejects_mismatched_sidecar_and_keeps_current_version() {
        let root = temp_root();
        plugin(&root, "test.zip", "\"notes:read\"");
        let manager = PluginManager::open(root.clone());
        let zip_path = root.join("update.zip");
        write_version_zip(&zip_path, "test.zip", "2.0.0", "v2", &["notes:read"]);
        fs::write(
            checksum_path(&zip_path),
            format!("{}  update.zip\n", "0".repeat(64)),
        )
        .unwrap();
        let error = manager.install_zip(&zip_path, false).unwrap_err();
        assert!(error.contains("SHA256 校验失败"), "{error}");
        let current = manager.scan().pop().unwrap();
        assert_eq!(current.version, "1.0.0");
        assert!(
            fs::read_to_string(root.join("test.zip/main.js"))
                .unwrap()
                .contains("'ok'")
        );
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn zip_install_rejects_traversal_and_multiple_roots() {
        let root = temp_root();
        let manager = PluginManager::open(root.clone());
        let traversal = root.join("traversal.zip");
        write_zip(
            &traversal,
            &[
                (
                    "plugin.json",
                    r#"{"id":"test.evil","name":"坏","version":"1.0.0","apiVersion":1,"main":"main.js"}"#,
                ),
                ("../escaped.txt", "x"),
            ],
        );
        assert!(manager.install_zip(&traversal, false).is_err());

        let two_roots = root.join("two-roots.zip");
        write_zip(
            &two_roots,
            &[
                (
                    "one/plugin.json",
                    r#"{"id":"test.right","name":"错位","version":"1.0.0","apiVersion":1,"main":"main.js"}"#,
                ),
                ("two/main.js", ""),
            ],
        );
        assert!(manager.install_zip(&two_roots, false).is_err());
        assert!(!root.join("test.right").exists());
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn zip_upgrade_keeps_the_previous_version_for_rollback() {
        let root = temp_root();
        plugin(&root, "test.zip", "\"notes:read\"");
        let manager = PluginManager::open(root.clone());
        manager
            .set_enabled("test.zip", true, vec!["notes:read".into()])
            .unwrap();
        let zip_path = root.join("v2.zip");
        write_version_zip(&zip_path, "test.zip", "2.0.0", "v2", &["notes:read"]);

        let result = manager.install_zip(&zip_path, false).unwrap();
        assert!(result.replaced);
        assert_eq!(result.previous_version, "1.0.0");
        assert_eq!(result.plugin.version, "2.0.0");
        assert_eq!(result.plugin.previous_version, "1.0.0");
        assert!(result.plugin.enabled);
        assert!(manager.source("test.zip").unwrap().contains("'v2'"));
        let previous_main = fs::read_to_string(root.join(".previous-test.zip/main.js")).unwrap();
        assert!(previous_main.contains("'ok'"));
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn zip_upgrade_reports_permission_changes_and_pauses_an_enabled_plugin() {
        let root = temp_root();
        plugin(&root, "test.zip", "\"notes:read\"");
        let manager = PluginManager::open(root.clone());
        manager
            .set_enabled("test.zip", true, vec!["notes:read".into()])
            .unwrap();
        let zip_path = root.join("v2.zip");
        write_version_zip(&zip_path, "test.zip", "2.0.0", "v2", &["ai:use"]);

        let result = manager.install_zip(&zip_path, false).unwrap();
        assert!(result.replaced);
        assert_eq!(result.added_permissions, vec!["ai:use"]);
        assert_eq!(result.removed_permissions, vec!["notes:read"]);
        assert!(result.plugin.enabled);
        assert!(result.plugin.needs_permission);
        assert_eq!(result.plugin.granted_permissions, vec!["notes:read"]);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn rollback_restores_the_previous_version_and_keeps_user_state() {
        let root = temp_root();
        plugin(&root, "test.zip", "\"notes:read\"");
        let manifest_path = root.join("test.zip/plugin.json");
        let mut manifest: Value =
            serde_json::from_str(&fs::read_to_string(&manifest_path).unwrap()).unwrap();
        manifest["settings"] = json!([
            { "key": "mode", "label": "模式", "type": "text", "default": "a" }
        ]);
        fs::write(&manifest_path, serde_json::to_string(&manifest).unwrap()).unwrap();
        let manager = PluginManager::open(root.clone());
        manager
            .set_enabled("test.zip", true, vec!["notes:read".into()])
            .unwrap();
        manager
            .save_settings("test.zip", json!({ "mode": "x" }))
            .unwrap();
        let zip_path = root.join("v2.zip");
        write_version_zip(&zip_path, "test.zip", "2.0.0", "v2", &["notes:read"]);
        manager.install_zip(&zip_path, false).unwrap();

        let rolled = manager.rollback("test.zip").unwrap();
        assert_eq!(rolled.version, "1.0.0");
        assert_eq!(rolled.previous_version, "2.0.0");
        assert!(rolled.enabled);
        assert_eq!(rolled.install_source, "rollback");
        assert_eq!(rolled.signature_key_id, "");
        assert!(!rolled.signature_verified);
        assert_eq!(rolled.granted_permissions, vec!["notes:read"]);
        assert_eq!(rolled.settings_values["mode"], "x");
        assert!(manager.source("test.zip").unwrap().contains("'ok'"));

        let switched = manager.rollback("test.zip").unwrap();
        assert_eq!(switched.version, "2.0.0");
        assert_eq!(switched.previous_version, "1.0.0");
        assert!(manager.source("test.zip").unwrap().contains("'v2'"));
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn downgrade_requires_explicit_confirmation_and_keeps_the_current_version() {
        let root = temp_root();
        plugin(&root, "test.zip", "\"notes:read\"");
        let manager = PluginManager::open(root.clone());
        manager
            .set_enabled("test.zip", true, vec!["notes:read".into()])
            .unwrap();
        let v2 = root.join("v2.zip");
        write_version_zip(&v2, "test.zip", "2.0.0", "v2", &["notes:read"]);
        manager.install_zip(&v2, false).unwrap();
        let v1 = root.join("v1.zip");
        write_version_zip(&v1, "test.zip", "1.0.0", "v1", &["notes:read"]);

        let error = manager.install_zip(&v1, false).unwrap_err();
        assert!(error.contains("检测到降级"), "{error}");
        assert!(error.contains("2.0.0"), "{error}");
        let current = manager.scan().pop().unwrap();
        assert_eq!(current.version, "2.0.0");
        assert_eq!(current.previous_version, "1.0.0");
        assert!(manager.source("test.zip").unwrap().contains("'v2'"));

        let result = manager.install_zip(&v1, true).unwrap();
        assert_eq!(result.plugin.version, "1.0.0");
        assert_eq!(result.previous_version, "2.0.0");
        assert!(result.plugin.enabled);
        assert!(manager.source("test.zip").unwrap().contains("'v1'"));
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn rollback_without_a_previous_version_is_a_clear_error() {
        let root = temp_root();
        plugin(&root, "test.zip", "\"notes:read\"");
        let manager = PluginManager::open(root.clone());
        let error = manager.rollback("test.zip").unwrap_err();
        assert!(error.contains("上一版"), "{error}");
        assert_eq!(manager.scan().pop().unwrap().version, "1.0.0");
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn uninstall_removes_the_current_and_previous_versions() {
        let root = temp_root();
        plugin(&root, "test.zip", "\"notes:read\"");
        let manager = PluginManager::open(root.clone());
        let v2 = root.join("v2.zip");
        write_version_zip(&v2, "test.zip", "2.0.0", "v2", &["notes:read"]);
        manager.install_zip(&v2, false).unwrap();
        assert!(root.join(".previous-test.zip").is_dir());

        manager.uninstall("test.zip", false).unwrap();
        assert!(!root.join("test.zip").exists());
        assert!(!root.join(".previous-test.zip").exists());
        assert!(manager.scan().is_empty());
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn uninstall_clears_storage_only_when_requested() {
        let root = temp_root();
        plugin(&root, "test.storage-keep", "\"storage:readwrite\"");
        plugin(&root, "test.storage-clear", "\"storage:readwrite\"");
        let manager = PluginManager::open(root.clone());
        for id in ["test.storage-keep", "test.storage-clear"] {
            manager
                .set_enabled(id, true, vec!["storage:readwrite".into()])
                .unwrap();
            manager
                .storage_set(id, "settings", "{\"kept\":true}")
                .unwrap();
        }
        let keep = root.join(".storage").join("test.storage-keep.json");
        let clear = root.join(".storage").join("test.storage-clear.json");
        assert!(keep.is_file());
        assert!(clear.is_file());

        manager.uninstall("test.storage-keep", false).unwrap();
        assert!(keep.is_file());
        manager.uninstall("test.storage-clear", true).unwrap();
        assert!(!clear.is_file());
        assert!(!root.join("test.storage-clear").exists());
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn failed_zip_install_keeps_the_current_and_previous_versions() {
        let root = temp_root();
        plugin(&root, "test.zip", "\"notes:read\"");
        let manager = PluginManager::open(root.clone());
        let v2 = root.join("v2.zip");
        write_version_zip(&v2, "test.zip", "2.0.0", "v2", &["notes:read"]);
        manager.install_zip(&v2, false).unwrap();

        let bad = root.join("bad.zip");
        write_zip(
            &bad,
            &[(
                "plugin.json",
                r#"{"id":"test.zip","name":"坏包","version":"3.0.0","apiVersion":1,"main":"main.js"}"#,
            )],
        );
        let error = manager.install_zip(&bad, false).unwrap_err();
        assert!(error.contains("入口文件不存在"), "{error}");
        let current = manager.scan().pop().unwrap();
        assert_eq!(current.version, "2.0.0");
        assert_eq!(current.previous_version, "1.0.0");
        assert!(
            fs::read_to_string(root.join("test.zip/main.js"))
                .unwrap()
                .contains("'v2'")
        );
        assert!(root.join(".previous-test.zip/plugin.json").is_file());
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn manifest_registry_requires_https_and_is_exposed() {
        let root = temp_root();
        let dir = root.join("test.update");
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("plugin.json"),
            r#"{"id":"test.update","name":"更新","version":"1.0.0","apiVersion":1,"main":"main.js","registry":"http://example.com/registry.json"}"#,
        )
        .unwrap();
        fs::write(dir.join("main.js"), "margin.commands.run = () => ({})").unwrap();
        let manager = PluginManager::open(root.clone());
        assert!(manager.scan()[0].error.contains("registry"));

        fs::write(
            dir.join("plugin.json"),
            r#"{"id":"test.update","name":"更新","version":"1.0.0","apiVersion":1,"main":"main.js","registry":"https://example.com/registry.json"}"#,
        )
        .unwrap();
        let info = manager.scan().pop().unwrap();
        assert!(info.error.is_empty(), "{}", info.error);
        assert_eq!(info.registry, "https://example.com/registry.json");
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn registry_entries_accept_supported_shapes_and_reject_unsafe_values() {
        let sha = "a".repeat(64);
        let entry = json!({
            "id": "test.update",
            "version": "1.1.0",
            "zip": "https://example.com/test.update-1.1.0.zip",
            "sha256": sha,
            "minAppVersion": "0.1.0"
        });
        for shape in [
            entry.clone(),
            json!([entry.clone()]),
            json!({ "plugins": [entry.clone()] }),
        ] {
            let selected = select_registry_entry(shape, "test.update").unwrap();
            assert_eq!(selected.version, "1.1.0");
            assert_eq!(selected.min_app_version, "0.1.0");
        }

        let cases = [
            (
                json!({"id":"other","version":"1.1.0","zip":"https://example.com/a.zip","sha256":"a".repeat(64)}),
                "不匹配",
            ),
            (
                json!({"id":"test.update","version":"1.1","zip":"https://example.com/a.zip","sha256":"a".repeat(64)}),
                "version",
            ),
            (
                json!({"id":"test.update","version":"1.1.0","zip":"http://example.com/a.zip","sha256":"a".repeat(64)}),
                "https",
            ),
            (
                json!({"id":"test.update","version":"1.1.0","zip":"https://example.com/a.zip","sha256":"abc"}),
                "sha256",
            ),
            (
                json!({"id":"test.update","version":"1.1.0","zip":"https://example.com/a.zip","sha256":"a".repeat(64),"minAppVersion":"next"}),
                "minAppVersion",
            ),
        ];
        for (value, expected) in cases {
            let error = select_registry_entry(value, "test.update").unwrap_err();
            assert!(error.contains(expected), "{error}");
        }
    }

    #[tokio::test]
    async fn update_check_reads_registry_and_reports_failures_per_plugin() {
        use axum::{Json, Router, routing::get};

        async fn latest() -> Json<Value> {
            Json(json!({
                "plugins": [{
                    "id": "test.update",
                    "version": "1.1.0",
                    "zip": "https://example.com/test.update-1.1.0.zip",
                    "sha256": "b".repeat(64),
                    "minAppVersion": "0.1.0"
                }]
            }))
        }

        async fn future() -> Json<Value> {
            Json(json!({
                "id": "test.update",
                "version": "2.0.0",
                "zip": "https://example.com/test.update-2.0.0.zip",
                "sha256": "c".repeat(64),
                "minAppVersion": "99.0.0"
            }))
        }

        async fn large() -> String {
            "x".repeat(MAX_REGISTRY_BYTES + 1)
        }

        let app = Router::new()
            .route("/latest.json", get(latest))
            .route("/future.json", get(future))
            .route("/large.json", get(large));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        tokio::spawn(async move {
            axum::serve(listener, app).await.unwrap();
        });

        let root = temp_root();
        plugin(&root, "test.update", "");
        let manager = PluginManager::open(root.clone());
        let mut info = manager.scan().pop().unwrap();
        let client = reqwest::Client::new();

        info.registry = format!("http://{address}/latest.json");
        let latest = check_plugin_update(&client, &info).await;
        assert!(latest.error.is_empty(), "{}", latest.error);
        assert_eq!(latest.latest_version, "1.1.0");
        assert!(latest.update_available);
        assert!(latest.compatible);

        info.registry = format!("http://{address}/future.json");
        let future = check_plugin_update(&client, &info).await;
        assert!(future.update_available);
        assert!(!future.compatible);
        assert_eq!(future.min_app_version, "99.0.0");

        info.registry = format!("http://{address}/large.json");
        let large = check_plugin_update(&client, &info).await;
        assert!(large.error.contains("超过"), "{}", large.error);
        assert!(!large.update_available);

        info.registry = format!("http://{address}/missing.json");
        let missing = check_plugin_update(&client, &info).await;
        assert!(missing.error.contains("HTTP 404"), "{}", missing.error);

        info.registry.clear();
        assert!(manager.check_updates().await.unwrap().is_empty());
        let _ = fs::remove_dir_all(root);
    }

    #[tokio::test]
    async fn registry_update_downloads_verifies_and_preserves_user_state() {
        use axum::{Router, routing::get};

        let root = temp_root();
        let id = "test.registry-update";
        let dir = root.join(id);
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("plugin.json"),
            format!(
                r#"{{"id":"{id}","name":"更新测试","version":"1.0.0","apiVersion":1,"main":"main.js",
  "permissions":["notes:read"],
  "settings":[{{"key":"threshold","label":"阈值","type":"number","default":3}}],
  "commands":[{{"id":"run","title":"运行"}}]}}"#
            ),
        )
        .unwrap();
        fs::write(
            dir.join("main.js"),
            "margin.commands.run = async () => ({ message: 'v1' })",
        )
        .unwrap();
        let manager = PluginManager::open(root.clone());
        manager
            .set_enabled(id, true, vec!["notes:read".into()])
            .unwrap();
        manager.save_settings(id, json!({"threshold": 7})).unwrap();

        let zip_path = root.join("v2.zip");
        write_registry_update_zip(&zip_path, id, "1.1.0", "v2");
        let sha = file_sha256(&zip_path).unwrap();
        let bytes = fs::read(&zip_path).unwrap();
        let app = Router::new().route(
            "/update.zip",
            get(move || {
                let bytes = bytes.clone();
                async move { bytes }
            }),
        );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        tokio::spawn(async move {
            axum::serve(listener, app).await.unwrap();
        });

        let info = manager.find_info(id).unwrap();
        let entry = PluginRegistryEntry {
            id: id.into(),
            version: "1.1.0".into(),
            zip: format!("http://{address}/update.zip"),
            sha256: sha,
            min_app_version: String::new(),
        };
        let result = manager.install_registry_entry(&info, entry).await.unwrap();
        assert!(result.replaced);
        assert_eq!(result.previous_version, "1.0.0");
        assert_eq!(result.plugin.version, "1.1.0");
        assert!(result.plugin.enabled);
        assert_eq!(result.plugin.install_source, "registry");
        assert_eq!(result.plugin.signature_key_id, "");
        assert!(!result.plugin.signature_verified);
        assert_eq!(result.plugin.granted_permissions, vec!["notes:read"]);
        assert_eq!(result.plugin.settings_values["threshold"], json!(7));
        assert!(
            fs::read_to_string(root.join(id).join("main.js"))
                .unwrap()
                .contains("v2")
        );
        assert_eq!(
            read_plugin_version(&previous_plugin_dir(&root, id)).unwrap(),
            "1.0.0"
        );
        let leftovers: Vec<String> = fs::read_dir(&root)
            .unwrap()
            .filter_map(|entry| entry.ok())
            .map(|entry| entry.file_name().to_string_lossy().to_string())
            .filter(|name| name.starts_with(".update-"))
            .collect();
        assert!(leftovers.is_empty(), "{leftovers:?}");

        let rolled = manager.rollback(id).unwrap();
        assert_eq!(rolled.version, "1.0.0");
        assert!(rolled.enabled);
        assert_eq!(rolled.settings_values["threshold"], json!(7));
        assert!(
            fs::read_to_string(root.join(id).join("main.js"))
                .unwrap()
                .contains("v1")
        );
        let _ = fs::remove_dir_all(root);
    }

    #[tokio::test]
    async fn registry_update_failures_leave_current_version_untouched() {
        use axum::{Router, http::StatusCode, routing::get};

        let root = temp_root();
        let id = "test.registry-failure";
        let dir = root.join(id);
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("plugin.json"),
            format!(
                r#"{{"id":"{id}","name":"更新测试","version":"1.0.0","apiVersion":1,"main":"main.js",
  "permissions":["notes:read"],
  "commands":[{{"id":"run","title":"运行"}}]}}"#
            ),
        )
        .unwrap();
        fs::write(
            dir.join("main.js"),
            "margin.commands.run = async () => ({ message: 'v1' })",
        )
        .unwrap();
        let manager = PluginManager::open(root.clone());

        let zip_path = root.join("v2.zip");
        write_registry_update_zip(&zip_path, id, "1.1.0", "v2");
        let sha = file_sha256(&zip_path).unwrap();
        let bytes = fs::read(&zip_path).unwrap();
        let app = Router::new()
            .route(
                "/update.zip",
                get(move || {
                    let bytes = bytes.clone();
                    async move { bytes }
                }),
            )
            .route("/missing.zip", get(|| async { StatusCode::NOT_FOUND }));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        tokio::spawn(async move {
            axum::serve(listener, app).await.unwrap();
        });

        let info = manager.find_info(id).unwrap();
        let make_entry = |version: &str, sha: String, zip: String| PluginRegistryEntry {
            id: id.into(),
            version: version.into(),
            zip,
            sha256: sha,
            min_app_version: String::new(),
        };

        let bad_sha = manager
            .install_registry_entry(
                &info,
                make_entry(
                    "1.1.0",
                    "0".repeat(64),
                    format!("http://{address}/update.zip"),
                ),
            )
            .await
            .unwrap_err();
        assert!(bad_sha.contains("SHA256"), "{bad_sha}");

        let not_found = manager
            .install_registry_entry(
                &info,
                make_entry(
                    "1.1.0",
                    sha.clone(),
                    format!("http://{address}/missing.zip"),
                ),
            )
            .await
            .unwrap_err();
        assert!(not_found.contains("HTTP 404"), "{not_found}");

        let mismatched = manager
            .install_registry_entry(
                &info,
                make_entry("1.2.0", sha, format!("http://{address}/update.zip")),
            )
            .await
            .unwrap_err();
        assert!(mismatched.contains("版本与更新源不匹配"), "{mismatched}");

        assert_eq!(manager.find_info(id).unwrap().version, "1.0.0");
        assert!(
            fs::read_to_string(root.join(id).join("main.js"))
                .unwrap()
                .contains("v1")
        );
        assert!(!previous_plugin_dir(&root, id).exists());
        let leftovers: Vec<String> = fs::read_dir(&root)
            .unwrap()
            .filter_map(|entry| entry.ok())
            .map(|entry| entry.file_name().to_string_lossy().to_string())
            .filter(|name| name.starts_with(".update-"))
            .collect();
        assert!(leftovers.is_empty(), "{leftovers:?}");
        let _ = fs::remove_dir_all(root);
    }

    #[tokio::test]
    async fn registry_update_requires_newer_compatible_https_archive() {
        let root = temp_root();
        let id = "test.registry-guard";
        let dir = root.join(id);
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("plugin.json"),
            format!(
                r#"{{"id":"{id}","name":"更新测试","version":"1.0.0","apiVersion":1,"main":"main.js","permissions":[]}}"#
            ),
        )
        .unwrap();
        fs::write(
            dir.join("main.js"),
            "margin.commands.run = async () => ({})",
        )
        .unwrap();
        let manager = PluginManager::open(root.clone());
        let info = manager.find_info(id).unwrap();
        let make_entry = |version: &str, min_app: &str, zip: &str| PluginRegistryEntry {
            id: id.into(),
            version: version.into(),
            zip: zip.into(),
            sha256: "a".repeat(64),
            min_app_version: min_app.into(),
        };

        let current = manager
            .install_registry_entry(
                &info,
                make_entry("1.0.0", "", "https://example.com/update.zip"),
            )
            .await
            .unwrap_err();
        assert!(current.contains("更高版本"), "{current}");

        let incompatible = manager
            .install_registry_entry(
                &info,
                make_entry("1.1.0", "99.0.0", "https://example.com/update.zip"),
            )
            .await
            .unwrap_err();
        assert!(incompatible.contains("要求文溯"), "{incompatible}");

        let insecure = manager
            .install_registry_entry(
                &info,
                make_entry("1.1.0", "", "http://example.com/update.zip"),
            )
            .await
            .unwrap_err();
        assert!(insecure.contains("https"), "{insecure}");

        assert_eq!(manager.find_info(id).unwrap().version, "1.0.0");
        let _ = fs::remove_dir_all(root);
    }

    fn catalog_plugin_value(id: &str, version: &str, zip: &str, sha: &str, size: u64) -> Value {
        json!({
            "id": id,
            "name": "索引插件",
            "summary": "摘要",
            "description": "描述",
            "author": "yebian",
            "license": "MIT",
            "repository": "https://github.com/bomu1121/wensu-plugins",
            "categories": ["developer"],
            "keywords": ["test"],
            "latest": {
                "version": version,
                "minAppVersion": "",
                "zip": zip,
                "sha256": sha,
                "size": size,
                "publishedAt": "2026-12-10T08:00:00Z",
                "permissions": ["notes:read"],
                "capabilities": [],
                "changelog": "测试更新",
                "screenshots": [],
                "signature": null
            }
        })
    }

    fn catalog_text(plugins: Vec<Value>) -> String {
        json!({
            "schemaVersion": 1,
            "generatedAt": "2026-12-10T09:00:00Z",
            "plugins": plugins
        })
        .to_string()
    }

    #[test]
    fn catalog_rejects_duplicate_ids_and_unsupported_schema() {
        let sha = "a".repeat(64);
        let duplicate = catalog_text(vec![
            catalog_plugin_value("test.dup", "1.0.0", "https://example.com/a.zip", &sha, 10),
            catalog_plugin_value("test.dup", "1.0.1", "https://example.com/b.zip", &sha, 10),
        ]);
        assert!(parse_catalog(&duplicate).unwrap_err().contains("重复 id"));

        let unsupported = json!({
            "schemaVersion": 2,
            "generatedAt": "2026-12-10T09:00:00Z",
            "plugins": []
        })
        .to_string();
        assert!(
            parse_catalog(&unsupported)
                .unwrap_err()
                .contains("schemaVersion")
        );
    }

    #[test]
    fn catalog_rejects_unsafe_or_unknown_release_fields() {
        let sha = "a".repeat(64);
        let cases = [
            ("permissions", json!(["root:everything"]), "不支持的权限"),
            ("capabilities", json!(["nope.read"]), "未知能力"),
            ("sha256", json!("abc"), "sha256"),
            ("zip", json!("http://example.com/plugin.zip"), "https"),
            ("repository", json!("http://example.com/repo"), "repository"),
        ];
        for (field, value, expected) in cases {
            let mut plugin = catalog_plugin_value(
                "test.bad",
                "1.0.0",
                "https://example.com/plugin.zip",
                &sha,
                10,
            );
            if matches!(field, "permissions" | "capabilities" | "sha256" | "zip") {
                plugin["latest"][field] = value;
            } else {
                plugin[field] = value;
            }
            let error = parse_catalog(&catalog_text(vec![plugin])).unwrap_err();
            assert!(error.contains(expected), "{field}: {error}");
        }
    }

    #[test]
    fn catalog_hides_temporarily_hidden_plugins_but_keeps_others() {
        let sha = "a".repeat(64);
        let mut catalog = parse_catalog(&catalog_text(vec![
            catalog_plugin_value(
                "groupferry.pane",
                "0.3.0",
                "https://example.com/groupferry.zip",
                &sha,
                10,
            ),
            catalog_plugin_value(
                "test.visible",
                "1.0.0",
                "https://example.com/visible.zip",
                &sha,
                10,
            ),
        ]))
        .unwrap();
        hide_unavailable_catalog_plugins(&mut catalog);
        assert_eq!(catalog.plugins.len(), 1);
        assert_eq!(catalog.plugins[0].id, "test.visible");
    }

    #[tokio::test]
    async fn catalog_fetch_parses_entries_and_never_trusts_self_reported_verification() {
        use axum::{Router, routing::get};

        let sha = "a".repeat(64);
        let body = json!({
            "schemaVersion": 1,
            "generatedAt": "2026-12-10T09:00:00Z",
            "verified": true,
            "plugins": [{
                "id": "test.market",
                "name": "索引插件",
                "latest": {
                    "version": "1.2.3",
                    "zip": "https://example.com/plugin.zip",
                    "sha256": sha,
                    "size": 42,
                    "signatureVerified": true
                }
            }]
        })
        .to_string();
        let app = Router::new().route(
            "/catalog.json",
            get(move || {
                let body = body.clone();
                async move { body }
            }),
        );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        tokio::spawn(async move {
            axum::serve(listener, app).await.unwrap();
        });

        let client = catalog_client().unwrap();
        let catalog = fetch_catalog_from(&client, &format!("http://{address}/catalog.json"))
            .await
            .unwrap();
        assert_eq!(catalog.schema_version, 1);
        assert!(
            !catalog.verified,
            "self-reported verification must be ignored"
        );
        assert_eq!(catalog.host_version, HOST_VERSION);
        assert_eq!(catalog.plugins[0].id, "test.market");
        assert_eq!(catalog.plugins[0].latest.size, 42);
        assert!(!catalog.plugins[0].latest.signature_verified);
    }

    #[tokio::test]
    async fn catalog_fetch_verifies_index_and_release_signatures() {
        use axum::{Router, routing::get};

        let sha = "a".repeat(64);
        let mut plugin = catalog_plugin_value(
            "test.market",
            "1.2.3",
            "https://example.com/plugin.zip",
            &sha,
            42,
        );
        plugin["latest"]["signature"] = serde_json::to_value(
            crate::plugin_signing::test_release_signature("test.market", "1.2.3", &sha, ""),
        )
        .unwrap();
        let body = catalog_text(vec![plugin]);
        let signature = crate::plugin_signing::test_catalog_signature(body.as_bytes());
        let signature_body = serde_json::to_string(&signature).unwrap();
        let app = Router::new()
            .route(
                "/catalog.json",
                get(move || {
                    let body = body.clone();
                    async move { body }
                }),
            )
            .route(
                "/catalog.json.sig",
                get(move || {
                    let signature_body = signature_body.clone();
                    async move { signature_body }
                }),
            );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        tokio::spawn(async move {
            axum::serve(listener, app).await.unwrap();
        });

        let client = catalog_client().unwrap();
        let catalog = fetch_catalog_from(&client, &format!("http://{address}/catalog.json"))
            .await
            .unwrap();
        assert!(catalog.verified);
        assert!(catalog.plugins[0].latest.signature_verified);
        assert!(catalog.plugins[0].latest.signature_error.is_empty());
    }

    #[tokio::test]
    async fn catalog_fetch_rejects_tampered_index_bytes() {
        use axum::{Router, routing::get};

        let body = catalog_text(Vec::new());
        let signature = crate::plugin_signing::test_catalog_signature(body.as_bytes());
        let signature_body = serde_json::to_string(&signature).unwrap();
        let tampered_body = format!("{body}\n");
        let app = Router::new()
            .route(
                "/catalog.json",
                get(move || {
                    let body = tampered_body.clone();
                    async move { body }
                }),
            )
            .route(
                "/catalog.json.sig",
                get(move || {
                    let signature_body = signature_body.clone();
                    async move { signature_body }
                }),
            );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        tokio::spawn(async move {
            axum::serve(listener, app).await.unwrap();
        });

        let client = catalog_client().unwrap();
        let error = fetch_catalog_from(&client, &format!("http://{address}/catalog.json"))
            .await
            .unwrap_err();
        assert!(error.contains("索引签名无效"), "{error}");
    }

    #[tokio::test]
    async fn catalog_install_downloads_verifies_and_preserves_user_state() {
        use axum::{Router, routing::get};

        let root = temp_root();
        let id = "test.catalog-update";
        let dir = root.join(id);
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("plugin.json"),
            format!(
                r#"{{"id":"{id}","name":"索引更新","version":"1.0.0","apiVersion":1,"main":"main.js",
  "permissions":["notes:read"],
  "settings":[{{"key":"threshold","label":"阈值","type":"number","default":3}}],
  "commands":[{{"id":"run","title":"运行"}}]}}"#
            ),
        )
        .unwrap();
        fs::write(
            dir.join("main.js"),
            "margin.commands.run = async () => ({ message: 'v1' })",
        )
        .unwrap();
        let manager = PluginManager::open(root.clone());
        manager
            .set_enabled(id, true, vec!["notes:read".into()])
            .unwrap();
        manager.save_settings(id, json!({"threshold": 7})).unwrap();

        let zip_path = root.join("v2.zip");
        write_registry_update_zip(&zip_path, id, "1.1.0", "v2");
        let sha = file_sha256(&zip_path).unwrap();
        let bytes = fs::read(&zip_path).unwrap();
        let size = bytes.len() as u64;
        let app = Router::new().route(
            "/plugin.zip",
            get(move || {
                let bytes = bytes.clone();
                async move { bytes }
            }),
        );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        tokio::spawn(async move {
            axum::serve(listener, app).await.unwrap();
        });

        let signature = crate::plugin_signing::test_release_signature(id, "1.1.0", &sha, "");
        let release = CatalogRelease {
            version: "1.1.0".into(),
            min_app_version: String::new(),
            zip: format!("http://{address}/plugin.zip"),
            sha256: sha,
            size,
            published_at: String::new(),
            permissions: vec!["notes:read".into()],
            capabilities: Vec::new(),
            changelog: String::new(),
            screenshots: Vec::new(),
            signature: Some(signature),
            signature_verified: false,
            signature_error: String::new(),
        };
        let result = manager.install_catalog_release(id, release).await.unwrap();
        assert!(result.replaced);
        assert_eq!(result.previous_version, "1.0.0");
        assert_eq!(result.plugin.version, "1.1.0");
        assert!(result.plugin.enabled);
        assert_eq!(result.plugin.install_source, "catalog");
        assert_eq!(result.plugin.signature_key_id, "test-rfc8032");
        assert!(result.plugin.signature_verified);
        assert_eq!(result.plugin.granted_permissions, vec!["notes:read"]);
        assert_eq!(result.plugin.settings_values["threshold"], json!(7));
        assert!(manager.source(id).unwrap().contains("v2"));
        assert_eq!(
            read_plugin_version(&previous_plugin_dir(&root, id)).unwrap(),
            "1.0.0"
        );
        let leftovers: Vec<String> = fs::read_dir(&root)
            .unwrap()
            .filter_map(|entry| entry.ok())
            .map(|entry| entry.file_name().to_string_lossy().to_string())
            .filter(|name| name.starts_with(".catalog-"))
            .collect();
        assert!(leftovers.is_empty(), "{leftovers:?}");
        let _ = fs::remove_dir_all(root);
    }

    #[tokio::test]
    async fn catalog_install_rejects_unsigned_or_misbound_signatures_without_replacing() {
        use axum::{Router, routing::get};

        let root = temp_root();
        let id = "test.catalog-signature";
        plugin(&root, id, "\"notes:read\"");
        let manager = PluginManager::open(root.clone());
        let zip_path = root.join("v2.zip");
        write_version_zip(&zip_path, id, "1.1.0", "v2", &["notes:read"]);
        let sha = file_sha256(&zip_path).unwrap();
        let bytes = fs::read(&zip_path).unwrap();
        let size = bytes.len() as u64;
        let app = Router::new().route(
            "/plugin.zip",
            get(move || {
                let bytes = bytes.clone();
                async move { bytes }
            }),
        );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        tokio::spawn(async move {
            axum::serve(listener, app).await.unwrap();
        });

        let make_release = |signature: Option<PluginSignature>| CatalogRelease {
            version: "1.1.0".into(),
            min_app_version: String::new(),
            zip: format!("http://{address}/plugin.zip"),
            sha256: sha.clone(),
            size,
            published_at: String::new(),
            permissions: vec!["notes:read".into()],
            capabilities: Vec::new(),
            changelog: String::new(),
            screenshots: Vec::new(),
            signature,
            signature_verified: false,
            signature_error: String::new(),
        };

        let unsigned = manager
            .install_catalog_release(id, make_release(None))
            .await
            .unwrap_err();
        assert!(unsigned.contains("缺少发布者签名"), "{unsigned}");

        let misbound = crate::plugin_signing::test_release_signature(id, "1.0.9", &sha, "");
        let error = manager
            .install_catalog_release(id, make_release(Some(misbound)))
            .await
            .unwrap_err();
        assert!(error.contains("签名无效"), "{error}");

        let mut unknown = crate::plugin_signing::test_release_signature(id, "1.1.0", &sha, "");
        unknown.key_id = "not-trusted".into();
        let error = manager
            .install_catalog_release(id, make_release(Some(unknown)))
            .await
            .unwrap_err();
        assert!(error.contains("未知密钥"), "{error}");

        assert_eq!(manager.find_info(id).unwrap().version, "1.0.0");
        assert!(
            fs::read_to_string(root.join(id).join("main.js"))
                .unwrap()
                .contains("'ok'")
        );
        let leftovers: Vec<String> = fs::read_dir(&root)
            .unwrap()
            .filter_map(|entry| entry.ok())
            .map(|entry| entry.file_name().to_string_lossy().to_string())
            .filter(|name| name.starts_with(".catalog-"))
            .collect();
        assert!(leftovers.is_empty(), "{leftovers:?}");
        let _ = fs::remove_dir_all(root);
    }

    #[tokio::test]
    async fn catalog_install_rejects_size_mismatch_without_replacing() {
        use axum::{Router, routing::get};

        let root = temp_root();
        let id = "test.catalog-size";
        plugin(&root, id, "\"notes:read\"");
        let manager = PluginManager::open(root.clone());
        let zip_path = root.join("v2.zip");
        write_version_zip(&zip_path, id, "2.0.0", "v2", &["notes:read"]);
        let sha = file_sha256(&zip_path).unwrap();
        let bytes = fs::read(&zip_path).unwrap();
        let app = Router::new().route(
            "/plugin.zip",
            get(move || {
                let bytes = bytes.clone();
                async move { bytes }
            }),
        );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        tokio::spawn(async move {
            axum::serve(listener, app).await.unwrap();
        });

        let release = CatalogRelease {
            version: "2.0.0".into(),
            min_app_version: String::new(),
            zip: format!("http://{address}/plugin.zip"),
            sha256: sha,
            size: 1,
            published_at: String::new(),
            permissions: vec!["notes:read".into()],
            capabilities: Vec::new(),
            changelog: String::new(),
            screenshots: Vec::new(),
            signature: None,
            signature_verified: false,
            signature_error: String::new(),
        };
        let error = manager
            .install_catalog_release(id, release)
            .await
            .unwrap_err();
        assert!(error.contains("大小与索引不一致"), "{error}");
        assert_eq!(manager.find_info(id).unwrap().version, "1.0.0");
        assert!(
            fs::read_to_string(root.join(id).join("main.js"))
                .unwrap()
                .contains("'ok'")
        );
        let _ = fs::remove_dir_all(root);
    }
}
