//! Runtime plugin host metadata. Third-party plugin code is executed in a
//! sandboxed Web Worker on the frontend; this module only owns the manifest
//! contract, the local plugin directory and the per-device enabled/permission
//! state. It never exposes Tauri IPC or the vault to plugin code.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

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
const MAX_STORAGE_FILE_BYTES: u64 = 2 * 1024 * 1024;
pub const ALLOWED_PERMISSIONS: &[&str] = &[
    "notes:read",
    "git:read",
    "git:write",
    "ai:use",
    "browser:open",
    "storage:readwrite",
    "resources:read",
    "resources:write",
];
pub const MAX_ZIP_ENTRIES: usize = 2_000;
pub const MAX_ZIP_TOTAL_BYTES: u64 = 64 * 1024 * 1024;
pub const MAX_ZIP_FILE_BYTES: u64 = 16 * 1024 * 1024;
pub const MAX_CAPABILITIES: usize = 8;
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
    ("resource.read", &["resources:read"]),
    ("resource.write", &["resources:write"]),
];
const EXAMPLE_PLUGINS: &[(&str, &str, &str)] = &[(
    "jiangshan.atlas",
    include_str!("../plugins/examples/jiangshan-atlas/plugin.json"),
    include_str!("../plugins/examples/jiangshan-atlas/main.js"),
)];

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
    pub error: String,
    pub path: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginInstallResult {
    pub plugin: PluginInfo,
    pub replaced: bool,
    pub previous_version: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct PluginState {
    #[serde(default)]
    enabled: bool,
    #[serde(default)]
    permissions: Vec<String>,
    #[serde(default)]
    settings: Value,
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
}

impl PluginManager {
    pub fn open(root: PathBuf) -> Self {
        let _ = fs::create_dir_all(&root);
        let state = load_state(&root);
        Self { root, site_source: None, state: Mutex::new(state) }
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
        let state = self.state.lock().map(|guard| guard.clone()).unwrap_or_default();
        let mut out = Vec::new();
        let Ok(entries) = fs::read_dir(&self.root) else {
            return out;
        };
        for entry in entries.flatten() {
            let dir = entry.path();
            if !dir.is_dir() {
                continue;
            }
            let dir_id = dir.file_name().and_then(|name| name.to_str()).unwrap_or("").to_string();
            if dir_id.is_empty() || dir_id == "assets" || dir_id.starts_with('.') {
                continue;
            }
            let manifest_path = dir.join("plugin.json");
            let fallback = PluginInfo {
                id: dir_id.clone(),
                name: dir_id.clone(),
                version: String::new(),
                api_version: 0,
                description: String::new(),
                author: String::new(),
                homepage: String::new(),
                repository: String::new(),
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
                error: String::new(),
                path: dir.to_string_lossy().to_string(),
            };
            let manifest_bytes = match fs::metadata(&manifest_path) {
                Ok(meta) if meta.len() <= MAX_MANIFEST_BYTES => match fs::read_to_string(&manifest_path) {
                    Ok(text) => text,
                    Err(error) => {
                        out.push(PluginInfo { error: format!("读取 plugin.json 失败：{error}"), ..fallback });
                        continue;
                    }
                },
                Ok(meta) => {
                    out.push(PluginInfo {
                        error: format!("plugin.json 超过 {} KiB", MAX_MANIFEST_BYTES / 1024),
                        ..fallback
                    });
                    continue;
                }
                Err(_) => {
                    out.push(PluginInfo { error: "缺少 plugin.json".into(), ..fallback });
                    continue;
                }
            };
            let manifest: PluginManifest = match serde_json::from_str(&manifest_bytes) {
                Ok(manifest) => manifest,
                Err(error) => {
                    out.push(PluginInfo { error: format!("plugin.json 解析失败：{error}"), ..fallback });
                    continue;
                }
            };
            let mut info = info_from_manifest(&manifest, &dir);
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
            if !ALLOWED_PERMISSIONS.contains(&permission.as_str()) {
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
        entry.permissions = if enabled { permissions } else { entry.permissions.clone() };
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
            let site_missing = *id == "jiangshan.atlas" && !dir.join("site").join("index.html").is_file();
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
            }
        }
        Ok(self.scan())
    }

    pub fn uninstall(&self, id: &str) -> Result<(), String> {
        validate_id(id)?;
        let dir = self.root.join(id);
        if dir.exists() {
            fs::remove_dir_all(&dir).map_err(|error| format!("删除插件目录失败：{error}"))?;
        }
        let mut state = self.state.lock().map_err(|_| "插件状态锁损坏")?;
        state.plugins.remove(id);
        save_state(&self.root, &state)
    }

    /// Installs or replaces a plugin from a ZIP. The archive may keep
    /// `plugin.json` at its root or wrap everything in one top-level folder
    /// (normally the plugin id). Only the plugin directory is replaced, so
    /// `state.json` keeps enabled/permissions/settings.
    pub fn install_zip(&self, path: &Path) -> Result<PluginInstallResult, String> {
        if path.extension().and_then(|value| value.to_str()).map(|value| value.eq_ignore_ascii_case("zip")) != Some(true) {
            return Err("请选择 .zip 插件包".into());
        }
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
        if !root.is_empty() && !files.iter().any(|(_, name)| name == &format!("{root}/plugin.json")) {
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
                    fs::create_dir_all(parent)
                        .map_err(|error| format!("创建目录失败：{error}"))?;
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
                return Err(format!("plugin.json 超过 {} KiB", MAX_MANIFEST_BYTES / 1024));
            }
            let manifest: PluginManifest = serde_json::from_str(&manifest_text)
                .map_err(|error| format!("plugin.json 解析失败：{error}"))?;
            validate_id(&manifest.id)?;
            let info = info_from_manifest(&manifest, &staging);
            if !info.error.is_empty() {
                return Err(info.error);
            }

            let target = self.root.join(&manifest.id);
            let previous_version = fs::read_to_string(target.join("plugin.json"))
                .ok()
                .and_then(|text| serde_json::from_str::<PluginManifest>(&text).ok())
                .map(|value| value.version)
                .unwrap_or_default();
            let replaced = target.exists();
            if replaced {
                let backup = self
                    .root
                    .join(format!(".backup-{}", uuid::Uuid::new_v4().simple()));
                fs::rename(&target, &backup)
                    .map_err(|error| format!("备份旧插件失败：{error}"))?;
                if let Err(error) = fs::rename(&staging, &target) {
                    let _ = fs::rename(&backup, &target);
                    return Err(format!("替换插件目录失败：{error}"));
                }
                let _ = fs::remove_dir_all(&backup);
            } else {
                fs::rename(&staging, &target)
                    .map_err(|error| format!("安装插件目录失败：{error}"))?;
            }
            Ok(PluginInstallResult {
                plugin: self.find_info(&manifest.id)?,
                replaced,
                previous_version,
            })
        })();
        if result.is_err() {
            let _ = fs::remove_dir_all(&staging);
        }
        result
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
        let manifest: PluginManifest = serde_json::from_str(&text).map_err(|error| error.to_string())?;
        let info = info_from_manifest(&manifest, &self.root.join(id));
        if !info.error.is_empty() {
            return Err(info.error);
        }
        Ok(manifest)
    }

    fn ensure_storage_access(&self, id: &str) -> Result<(), String> {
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
            .any(|permission| permission == "storage:readwrite")
        {
            return Err("插件没有获得 storage:readwrite 权限".into());
        }
        Ok(())
    }

    fn storage_path(&self, id: &str) -> Result<PathBuf, String> {
        validate_id(id)?;
        Ok(self.root.join(".storage").join(format!("{id}.json")))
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
        let text = fs::read_to_string(&path).map_err(|error| format!("读取插件存储失败：{error}"))?;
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
        let parent = path.parent().ok_or_else(|| "插件存储路径无效".to_string())?;
        fs::create_dir_all(parent).map_err(|error| format!("创建插件存储目录失败：{error}"))?;
        let bytes = serde_json::to_vec(stored).map_err(|error| format!("序列化插件存储失败：{error}"))?;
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
    stored.iter().map(|(key, value)| key.len() + value.len()).sum()
}

fn validate_storage_key(key: &str) -> Result<(), String> {
    if key.is_empty() || key.len() > MAX_STORAGE_KEY_BYTES {
        return Err(format!(
            "存储 key 必须是 1–{} 字节",
            MAX_STORAGE_KEY_BYTES
        ));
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
        panels: manifest.panels.clone(),
        error,
        path: dir.to_string_lossy().to_string(),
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
    for permission in &manifest.permissions {
        if !ALLOWED_PERMISSIONS.contains(&permission.as_str()) {
            return format!("不支持的权限：{permission}");
        }
    }
    if !manifest.homepage.is_empty() && !valid_https_url(&manifest.homepage, 500) {
        return "homepage 必须是 https:// 地址".into();
    }
    if !manifest.repository.is_empty() && !valid_https_url(&manifest.repository, 500) {
        return "repository 必须是 https:// 地址".into();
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
        if !matches!(setting.kind.as_str(), "boolean" | "text" | "select" | "number") {
            return format!("setting「{}」的 type 不支持：{}", setting.key, setting.kind);
        }
        if !setting.default.is_null() && !setting_type_matches(&setting.kind, &setting.default) {
            return format!("setting「{}」的 default 类型不匹配", setting.key);
        }
        if !setting.option_labels.is_empty() {
            if setting.kind != "select" {
                return format!("setting「{}」只有 select 可以使用 optionLabels", setting.key);
            }
            for key in setting.option_labels.keys() {
                if !setting.options.contains(key) {
                    return format!("setting「{}」的 optionLabel 没有对应选项：{key}", setting.key);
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
        if !valid_panel_url(&panel.url) {
            return format!("panel「{}」的 url 必须是不带未知占位符的 https 地址", panel.id);
        }
        if !panel.local.is_empty()
            && (panel.local.starts_with('/')
                || panel.local.contains('\\')
                || panel.local.split('/').any(|part| part == ".." || part == "."))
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
            && value.as_str().map(|text| setting.options.iter().any(|option| option == text)) != Some(true)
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
    if !chars.all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || matches!(ch, '.' | '_' | '-')) {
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
    parts.len() == 3 && parts.iter().all(|part| !part.is_empty() && part.chars().all(|ch| ch.is_ascii_digit()))
}

fn valid_https_url(value: &str, max: usize) -> bool {
    value.len() <= max
        && value.len() > "https://".len()
        && value.starts_with("https://")
        && !value.chars().any(|ch| ch.is_whitespace())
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
    let trimmed = if is_dir { name.trim_end_matches('/') } else { name };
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

    fn temp_root() -> PathBuf {
        let root = std::env::temp_dir().join(format!("yebian-plugins-{}", uuid::Uuid::new_v4().simple()));
        fs::create_dir_all(&root).unwrap();
        root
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
        fs::write(dir.join("main.js"), "margin.commands.run = async () => ({ message: 'ok' })").unwrap();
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
        let enabled = manager.set_enabled("test.plugin", true, vec!["notes:read".into()]).unwrap();
        assert!(enabled.enabled);
        assert!(manager.source("test.plugin").unwrap().contains("margin.commands"));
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
            ("test.http", r#""homepage":"http://example.com""#, "homepage"),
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
        assert!(manager.set_enabled("test.plugin", true, vec!["net:all".into()]).is_err());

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
    fn browser_open_permission_is_granted_explicitly() {
        let root = temp_root();
        plugin(&root, "test.browser", "\"browser:open\"");
        let manager = PluginManager::open(root.clone());
        let list = manager.scan();
        assert!(list[0].error.is_empty(), "{}", list[0].error);
        let enabled = manager
            .set_enabled("test.browser", true, vec!["browser:open".into()])
            .unwrap();
        assert!(enabled
            .granted_permissions
            .contains(&"browser:open".to_string()));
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
        assert_eq!(manager.storage_get("test.storage", "bookmarks.v1").unwrap(), None);
        manager
            .storage_set("test.storage", "bookmarks.v1", r#"[{"url":"https://example.com"}]"#)
            .unwrap();
        assert!(manager.storage_set("test.storage", "", "x").is_err());
        assert!(manager
            .storage_set("test.storage", "too-large", &"x".repeat(MAX_STORAGE_VALUE_BYTES + 1))
            .is_err());
        let storage_file = root.join(".storage").join("test.storage.json");
        assert!(storage_file.is_file());
        assert!(!manager.scan().iter().any(|item| item.id.starts_with('.')));

        let reopened = PluginManager::open(root.clone());
        assert_eq!(
            reopened.storage_get("test.storage", "bookmarks.v1").unwrap().as_deref(),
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
        assert!(manager.save_settings("test.settings", json!({"includeCode":"yes"})).is_err());
        assert!(manager.save_settings("test.settings", json!({"unknown":true})).is_err());
        let saved = manager.save_settings("test.settings", json!({"includeCode":false})).unwrap();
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
        fs::write(dir.join("main.js"), "margin.commands.open = () => ({ panel: { id: 'view', params: {} } })").unwrap();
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
        let root = std::env::temp_dir().join(format!("yebian-plugin-site-{}", uuid::Uuid::new_v4()));
        let site = root.join("jiangshan.atlas").join("site");
        fs::create_dir_all(&site).unwrap();
        fs::write(site.join("index.html"), "<html></html>").unwrap();
        let manager = PluginManager::open(root.clone());
        assert!(manager.site_entry("jiangshan.atlas", "index.html").is_some());
        assert!(manager.site_entry("jiangshan.atlas", "../plugin.json").is_none());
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
        fs::write(root.join("jiangshan.atlas/site/index.html"), "<html></html>").unwrap();
        manager.install_examples().unwrap();
        assert_eq!(fs::read_to_string(root.join("jiangshan.atlas/main.js")).unwrap(), "custom");
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn builtin_plugin_upgrade_replaces_files_and_keeps_state() {
        let root = temp_root();
        let manager = PluginManager::open(root.clone());
        manager.install_examples().unwrap();
        fs::create_dir_all(root.join("jiangshan.atlas/site")).unwrap();
        fs::write(root.join("jiangshan.atlas/site/index.html"), "<html></html>").unwrap();
        let manifest_path = root.join("jiangshan.atlas/plugin.json");
        let mut manifest: Value = serde_json::from_str(&fs::read_to_string(&manifest_path).unwrap()).unwrap();
        manifest["version"] = json!("0.9.0");
        fs::write(&manifest_path, serde_json::to_string(&manifest).unwrap()).unwrap();
        fs::write(root.join("jiangshan.atlas/main.js"), "old").unwrap();
        manager
            .set_enabled("jiangshan.atlas", true, vec!["notes:read".into()])
            .unwrap();

        let list = manager.install_examples().unwrap();
        let atlas = list.iter().find(|item| item.id == "jiangshan.atlas").unwrap();
        assert_ne!(atlas.version, "0.9.0");
        assert!(atlas.enabled);
        assert!(fs::read_to_string(root.join("jiangshan.atlas/main.js")).unwrap().contains("margin.commands"));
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

    #[test]
    fn panel_capabilities_must_be_known_and_declare_permissions() {
        let root = temp_root();
        let cases = [
            ("test.missing", r#"["git.read","git.write"]"#, r#"["git:read"]"#, "git.write"),
            ("test.unknown", r#"["git.read","nope.read"]"#, r#"["git:read"]"#, "未知能力"),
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
                ("test.zip/main.js", "margin.commands.run = () => ({ message: 'v2' })"),
                ("test.zip/site/index.html", "<html></html>"),
            ],
        );

        let result = manager.install_zip(&zip_path).unwrap();
        assert_eq!(result.plugin.version, "2.0.0");
        assert_eq!(result.previous_version, "1.0.0");
        assert!(result.replaced);
        assert!(result.plugin.enabled);
        assert!(result.plugin.granted_permissions.contains(&"notes:read".to_string()));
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
        let result = manager.install_zip(&zip_path).unwrap();
        assert_eq!(result.plugin.id, "test.flat");
        assert!(!result.replaced);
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
        assert!(manager.install_zip(&traversal).is_err());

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
        assert!(manager.install_zip(&two_roots).is_err());
        assert!(!root.join("test.right").exists());
        let _ = fs::remove_dir_all(root);
    }
}
