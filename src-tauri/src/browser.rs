//! In-app browser used by the note page rail.
//!
//! The browser is a real WebView2 child view, not an iframe: articles that set
//! `X-Frame-Options` or `frame-ancestors` still open. The Vue layer owns the
//! toolbar and reports the content rectangle; this module keeps the native view
//! glued to it, hides it when another rail tab is active, and forwards URL and
//! title changes back to the rail.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
#[cfg(windows)]
use std::sync::Arc;
use std::sync::{LazyLock, Mutex};
#[cfg(windows)]
use std::sync::OnceLock;
use std::time::Duration;
#[cfg(windows)]
use std::time::Instant;
use tauri::{
    AppHandle, Emitter, LogicalPosition, LogicalSize, Manager, WebviewBuilder, WebviewUrl,
};
use url::Url;

const DEFAULT_BROWSER_LABEL: &str = "note-browser";
const COMMON_BROWSER_PREFIX: &str = "common-browser-";
/// Dedicated WebView2 profile for embedded pages. Keeping it separate from the
/// app shell's profile gives arbitrary sites their own browser process, so a
/// page that crashes or exhausts resources cannot take down the host UI.
const BROWSER_PROFILE_DIR: &str = "embedded-browser";
#[cfg(windows)]
const BROWSER_COOKIE_MARKER: &str = "legacy-cookies-imported";
static COMMON_SYNC_SEQUENCE: AtomicU64 = AtomicU64::new(0);
static NEXT_BROWSER_INSTANCE: AtomicU64 = AtomicU64::new(1);
static BROWSER_INSTANCES: LazyLock<Mutex<HashMap<String, u64>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

/// WebView2 browser arguments for embedded pages. The first three preserve
/// wry's defaults (mini menu / PDF UI / SmartScreen off / autoplay); the V8
/// heap cap keeps a runaway script from consuming unbounded memory.
#[cfg(windows)]
const BROWSER_BROWSER_ARGS: &str = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection --autoplay-policy=no-user-gesture-required --js-flags=--max-old-space-size=768";

#[cfg(windows)]
const BROWSER_GUARD_INTERVAL: Duration = Duration::from_millis(100);
/// Renderers receive a tiny injected script every two seconds. If the main
/// thread does not run it within five seconds, the page is treated as hung
/// even when WebView2 itself never raises RENDER_PROCESS_UNRESPONSIVE.
#[cfg(windows)]
const BROWSER_PING_INTERVAL: Duration = Duration::from_secs(2);
#[cfg(windows)]
const BROWSER_PING_TIMEOUT: Duration = Duration::from_secs(5);
#[cfg(windows)]
const BROWSER_MEMORY_CHECK_INTERVAL: Duration = Duration::from_millis(500);
/// Per-renderer private memory cap. A tab that crosses this is terminated by
/// the resource guard; WebView2 reports the failure and the UI recovers it.
#[cfg(windows)]
const BROWSER_RENDERER_MEMORY_LIMIT: u64 = 1536 * 1024 * 1024;
/// Sum of all embedded-browser renderer private memory.
#[cfg(windows)]
const BROWSER_TOTAL_RENDERER_MEMORY_LIMIT: u64 = 4096 * 1024 * 1024;
/// The embedded browser's main process itself is normally well below this.
#[cfg(windows)]
const BROWSER_PROCESS_MEMORY_LIMIT: u64 = 1024 * 1024 * 1024;
#[cfg(windows)]
const BROWSER_DIALOG_NOTICE_INTERVAL: Duration = Duration::from_secs(2);

#[cfg(windows)]
static LAST_DIALOG_NOTICE: Mutex<Option<Instant>> = Mutex::new(None);

#[cfg(windows)]
struct BrowserHealth {
    instance: u64,
    pong: AtomicU64,
}

#[cfg(windows)]
static BROWSER_HEALTH: LazyLock<Mutex<HashMap<String, Arc<BrowserHealth>>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

/// GitLab only issues a long-lived remember token when the sign-in checkbox
/// is ticked. The persistent WebView2 profile already keeps cookies across
/// restarts; checking the box closes the remaining gap where a short-lived
/// `_gitlab_session` expires after a few hours. The script is scoped to
/// `/users/sign_in` and only flips the checkbox, it never reads credentials.
const GITLAB_REMEMBER_SCRIPT: &str = r#"
(() => {
  const path = location.pathname.replace(/\/+$/, '');
  if (!/\/users\/sign_in$/.test(path)) return;
  let applied = false;
  const apply = () => {
    const box = document.querySelector('input[type="checkbox"][name="user[remember_me]"]');
    if (!box) return;
    if (!box.checked) {
      box.checked = true;
      box.dispatchEvent(new Event('input', { bubbles: true }));
      box.dispatchEvent(new Event('change', { bubbles: true }));
    }
    applied = true;
  };
  apply();
  if (applied) return;
  const observer = new MutationObserver(() => {
    apply();
    if (applied) observer.disconnect();
  });
  observer.observe(document.documentElement || document, { childList: true, subtree: true });
  window.setTimeout(() => observer.disconnect(), 15000);
})();
"#;

fn browser_label(value: Option<String>) -> Result<String, String> {
    let label = value.unwrap_or_else(|| DEFAULT_BROWSER_LABEL.to_string());
    if label == DEFAULT_BROWSER_LABEL {
        return Ok(label);
    }
    let suffix = label
        .strip_prefix(COMMON_BROWSER_PREFIX)
        .ok_or_else(|| "不允许的浏览器标签名".to_string())?;
    if suffix.is_empty()
        || suffix.len() > 48
        || !suffix
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
    {
        return Err("不允许的浏览器标签名".into());
    }
    Ok(label)
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BrowserBounds {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl BrowserBounds {
    fn sane(self) -> Self {
        Self {
            x: self.x.max(0.0),
            y: self.y.max(0.0),
            width: self.width.max(1.0),
            height: self.height.max(1.0),
        }
    }
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct BrowserPageEvent {
    label: String,
    url: String,
    title: String,
    loading: bool,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct BrowserTitleEvent {
    label: String,
    title: String,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct BrowserNewWindowEvent {
    label: String,
    url: String,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct BrowserProcessFailedEvent {
    label: String,
    instance: u64,
    kind: String,
    reason: String,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct BrowserDialogEvent {
    label: String,
    instance: u64,
    kind: String,
}

fn is_browser_label(label: &str) -> bool {
    label == DEFAULT_BROWSER_LABEL || label.starts_with(COMMON_BROWSER_PREFIX)
}

fn browser_instance(label: &str) -> u64 {
    let mut map = BROWSER_INSTANCES
        .lock()
        .unwrap_or_else(|poison| poison.into_inner());
    *map.entry(label.to_string())
        .or_insert_with(|| NEXT_BROWSER_INSTANCE.fetch_add(1, Ordering::Relaxed))
}

fn forget_browser(label: &str) {
    BROWSER_INSTANCES
        .lock()
        .unwrap_or_else(|poison| poison.into_inner())
        .remove(label);
    #[cfg(windows)]
    BROWSER_HEALTH
        .lock()
        .unwrap_or_else(|poison| poison.into_inner())
        .remove(label);
}

fn browser_profile_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let base = app
        .path()
        .app_local_data_dir()
        .map_err(|cause| format!("无法解析内置浏览器数据目录：{cause}"))?;
    Ok(base.join(BROWSER_PROFILE_DIR))
}

/// One-time copy of the legacy shared-profile cookies into the isolated
/// embedded-browser profile. The WebView2 cookie API can export HttpOnly and
/// Secure cookies even while Chromium holds the on-disk SQLite file locked.
#[cfg(windows)]
fn migrate_legacy_cookies(
    app: &AppHandle,
    webview: &tauri::Webview,
    data_dir: &std::path::Path,
) -> Result<(), String> {
    let marker = data_dir.join(BROWSER_COOKIE_MARKER);
    if marker.exists() {
        return Ok(());
    }
    let Some(legacy) = app.get_webview("main") else {
        return Err("主窗口尚未就绪".into());
    };
    let cookies = legacy
        .cookies()
        .map_err(|cause| format!("读取旧 WebView2 Cookie 失败：{cause}"))?;
    let count = cookies.len();
    for cookie in cookies {
        webview
            .set_cookie(cookie)
            .map_err(|cause| format!("写入内置浏览器 Cookie 失败：{cause}"))?;
    }
    std::fs::create_dir_all(data_dir)
        .map_err(|cause| format!("创建内置浏览器配置目录失败：{cause}"))?;
    std::fs::write(&marker, format!("{count}\n"))
        .map_err(|cause| format!("写入 Cookie 导入标记失败：{cause}"))?;
    log::info!("已导入 {count} 条旧 WebView2 Cookie 到独立内置浏览器配置");
    Ok(())
}

#[cfg(windows)]
fn should_emit_dialog_notice() -> bool {
    let Ok(mut last) = LAST_DIALOG_NOTICE.lock() else {
        return false;
    };
    let now = Instant::now();
    if last.is_some_and(|at| now.duration_since(at) < BROWSER_DIALOG_NOTICE_INTERVAL) {
        return false;
    }
    *last = Some(now);
    true
}

fn close_external_browsers(app: &AppHandle) {
    for (label, webview) in app.webviews() {
        if !is_browser_label(&label) {
            continue;
        }
        forget_browser(&label);
        if let Err(cause) = webview.close() {
            log::warn!("关闭异常内置浏览器失败（{label}）：{cause}");
        }
    }
}

#[cfg(windows)]
fn process_private_memory(pid: u32) -> Option<(u64, u64)> {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::ProcessStatus::{
        GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS_EX,
    };
    use windows_sys::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if handle.is_null() {
            return None;
        }
        let mut counters: PROCESS_MEMORY_COUNTERS_EX = std::mem::zeroed();
        let ok = GetProcessMemoryInfo(
            handle,
            &mut counters as *mut PROCESS_MEMORY_COUNTERS_EX as *mut _,
            std::mem::size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32,
        );
        CloseHandle(handle);
        (ok != 0).then(|| (counters.PrivateUsage as u64, counters.WorkingSetSize as u64))
    }
}

#[cfg(windows)]
fn terminate_process(pid: u32) -> bool {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{OpenProcess, TerminateProcess, PROCESS_TERMINATE};
    unsafe {
        let handle = OpenProcess(PROCESS_TERMINATE, 0, pid);
        if handle.is_null() {
            return false;
        }
        let ok = TerminateProcess(handle, 1);
        CloseHandle(handle);
        ok != 0
    }
}

#[cfg(windows)]
fn environment_processes(webview: &tauri::Webview) -> Option<Vec<(u32, i32)>> {
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        COREWEBVIEW2_PROCESS_KIND, ICoreWebView2Environment8,
    };
    use windows_core::Interface;

    let (tx, rx) = std::sync::mpsc::channel();
    if let Err(cause) = webview.with_webview(move |platform| {
        let mut list = Vec::new();
        if let Ok(environment) = platform.environment().cast::<ICoreWebView2Environment8>() {
            if let Ok(infos) = unsafe { environment.GetProcessInfos() } {
                let mut count = 0u32;
                if unsafe { infos.Count(&mut count) }.is_ok() {
                    for index in 0..count {
                        let Ok(info) = (unsafe { infos.GetValueAtIndex(index) }) else {
                            continue;
                        };
                        let mut pid = 0i32;
                        let mut kind = COREWEBVIEW2_PROCESS_KIND::default();
                        if unsafe { info.ProcessId(&mut pid) }.is_ok()
                            && unsafe { info.Kind(&mut kind) }.is_ok()
                            && pid > 0
                        {
                            list.push((pid as u32, kind.0));
                        }
                    }
                }
            }
        }
        let _ = tx.send(list);
    }) {
        log::warn!("读取内置浏览器进程列表失败：{cause}");
        return None;
    }
    rx.recv_timeout(Duration::from_secs(2)).ok()
}

/// Last-resort guard for resource-exhausting pages. It asks WebView2 for the
/// exact process list of the embedded-browser environment, so it never touches
/// the app shell or other WebView2 apps.
#[cfg(windows)]
fn ensure_browser_guard(app: &AppHandle) {
    static STARTED: OnceLock<()> = OnceLock::new();
    if STARTED.set(()).is_err() {
        return;
    }
    let app = app.clone();
    if let Err(cause) = std::thread::Builder::new()
        .name("browser-memory-guard".into())
        .spawn(move || browser_guard_loop(app))
    {
        log::warn!("启动内置浏览器资源保护线程失败：{cause}");
    }
}

#[cfg(windows)]
fn send_browser_ping(webview: &tauri::Webview, health: Arc<BrowserHealth>) -> bool {
    use webview2_com::ExecuteScriptCompletedHandler;
    use windows_core::HSTRING;

    let (tx, rx) = std::sync::mpsc::channel();
    let script =
        HSTRING::from("globalThis.__yebian_watchdog = (globalThis.__yebian_watchdog || 0) + 1;");
    let hooked = webview.with_webview(move |platform| {
        let Ok(core) = (unsafe { platform.controller().CoreWebView2() }) else {
            let _ = tx.send(false);
            return;
        };
        let handler = ExecuteScriptCompletedHandler::create(Box::new(move |_error, _result| {
            health.pong.fetch_add(1, Ordering::Relaxed);
            Ok(())
        }));
        let sent = unsafe { core.ExecuteScript(&script, &handler) };
        let _ = tx.send(sent.is_ok());
    });
    if hooked.is_err() {
        return false;
    }
    matches!(rx.recv_timeout(Duration::from_secs(1)), Ok(true))
}

#[cfg(windows)]
fn browser_guard_loop(app: AppHandle) {
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        COREWEBVIEW2_PROCESS_KIND, COREWEBVIEW2_PROCESS_KIND_BROWSER,
        COREWEBVIEW2_PROCESS_KIND_RENDERER,
    };
    struct ProbeState {
        instance: u64,
        expected: u64,
        sent_at: Instant,
    }

    let mut probes: HashMap<String, ProbeState> = HashMap::new();
    let mut last_ping: HashMap<String, Instant> = HashMap::new();
    let mut last_memory_check = Instant::now() - BROWSER_MEMORY_CHECK_INTERVAL;
    loop {
        std::thread::sleep(BROWSER_GUARD_INTERVAL);
        let webviews: Vec<(String, tauri::Webview)> = app
            .webviews()
            .into_iter()
            .filter(|(label, _)| is_browser_label(label))
            .collect();
        if webviews.is_empty() {
            probes.clear();
            last_ping.clear();
            continue;
        }
        let now = Instant::now();
        probes.retain(|label, _| webviews.iter().any(|(open, _)| open == label));
        last_ping.retain(|label, _| webviews.iter().any(|(open, _)| open == label));

        // Main-thread liveness probes catch hung renderers even when WebView2
        // does not raise RENDER_PROCESS_UNRESPONSIVE.
        let mut closed_for_timeout = false;
        for (label, webview) in &webviews {
            let health = BROWSER_HEALTH
                .lock()
                .ok()
                .and_then(|map| map.get(label).cloned());
            let Some(health) = health else {
                continue;
            };
            if let Some(probe) = probes.get(label) {
                if probe.instance != health.instance {
                    probes.remove(label);
                } else if health.pong.load(Ordering::Relaxed) > probe.expected {
                    probes.remove(label);
                } else if now.duration_since(probe.sent_at) >= BROWSER_PING_TIMEOUT {
                    log::warn!(
                        "内置浏览器页面无响应：label={label} instance={}（脚本心跳超时），关闭后重建",
                        health.instance
                    );
                    let _ = app.emit(
                        "browser-process-failed",
                        BrowserProcessFailedEvent {
                            label: label.clone(),
                            instance: health.instance,
                            kind: "unresponsive".into(),
                            reason: "watchdog-timeout".into(),
                        },
                    );
                    probes.remove(label);
                    last_ping.remove(label);
                    forget_browser(label);
                    let _ = webview.close();
                    closed_for_timeout = true;
                    break;
                }
                continue;
            }
            let due = last_ping
                .get(label)
                .map_or(true, |at| now.duration_since(*at) >= BROWSER_PING_INTERVAL);
            if !due {
                continue;
            }
            let instance = health.instance;
            let expected = health.pong.load(Ordering::Relaxed);
            if send_browser_ping(webview, health) {
                probes.insert(
                    label.clone(),
                    ProbeState {
                        instance,
                        expected,
                        sent_at: now,
                    },
                );
                last_ping.insert(label.clone(), now);
            }
        }
        if closed_for_timeout {
            continue;
        }

        if now.duration_since(last_memory_check) < BROWSER_MEMORY_CHECK_INTERVAL {
            continue;
        }
        last_memory_check = now;
        let Some((_, webview)) = webviews.first() else {
            continue;
        };
        let Some(processes) = environment_processes(webview) else {
            continue;
        };
        let mut renderers: Vec<(u32, u64)> = Vec::new();
        let mut killed_browser = false;
        for (pid, raw_kind) in processes {
            let kind = COREWEBVIEW2_PROCESS_KIND(raw_kind);
            if kind == COREWEBVIEW2_PROCESS_KIND_BROWSER {
                if let Some((private, _)) = process_private_memory(pid) {
                    if private > BROWSER_PROCESS_MEMORY_LIMIT && terminate_process(pid) {
                        log::warn!(
                            "内置浏览器主进程内存占用过高（{} MiB），已终止以保护宿主",
                            private / 1048576
                        );
                        killed_browser = true;
                    }
                }
            } else if kind == COREWEBVIEW2_PROCESS_KIND_RENDERER {
                if let Some((private, _)) = process_private_memory(pid) {
                    renderers.push((pid, private));
                }
            }
        }
        if killed_browser || renderers.is_empty() {
            continue;
        }
        let total: u64 = renderers.iter().map(|(_, bytes)| *bytes).sum();
        let victim = if total > BROWSER_TOTAL_RENDERER_MEMORY_LIMIT {
            renderers.iter().copied().max_by_key(|(_, bytes)| *bytes)
        } else {
            renderers
                .iter()
                .copied()
                .find(|(_, bytes)| *bytes > BROWSER_RENDERER_MEMORY_LIMIT)
        };
        if let Some((pid, bytes)) = victim {
            if terminate_process(pid) {
                log::warn!(
                    "内置浏览器页面内存占用过高（{} MiB，合计 {} MiB），已终止渲染进程 {pid}",
                    bytes / 1048576,
                    total / 1048576
                );
            }
        }
    }
}

/// Replace WebView2's blocking script dialogs and watch for crashed or hung
/// renderers. Runs on the WebView2 UI thread through `with_webview` and waits
/// until both handlers are installed, so the initial page can never race the
/// dialog guard (or show a native alert before it is suppressed).
#[cfg(windows)]
fn install_browser_guards(app: &AppHandle, webview: &tauri::Webview, instance: u64) -> bool {
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        COREWEBVIEW2_PROCESS_FAILED_KIND, COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED,
        COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED,
        COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_UNRESPONSIVE,
        COREWEBVIEW2_PROCESS_FAILED_REASON, COREWEBVIEW2_PROCESS_FAILED_REASON_CRASHED,
        COREWEBVIEW2_PROCESS_FAILED_REASON_LAUNCH_FAILED,
        COREWEBVIEW2_PROCESS_FAILED_REASON_OUT_OF_MEMORY,
        COREWEBVIEW2_PROCESS_FAILED_REASON_TERMINATED,
        COREWEBVIEW2_PROCESS_FAILED_REASON_UNEXPECTED,
        COREWEBVIEW2_PROCESS_FAILED_REASON_UNRESPONSIVE, COREWEBVIEW2_SCRIPT_DIALOG_KIND,
        COREWEBVIEW2_SCRIPT_DIALOG_KIND_ALERT, COREWEBVIEW2_SCRIPT_DIALOG_KIND_BEFOREUNLOAD,
        COREWEBVIEW2_SCRIPT_DIALOG_KIND_CONFIRM, COREWEBVIEW2_SCRIPT_DIALOG_KIND_PROMPT,
        ICoreWebView2ProcessFailedEventArgs2,
    };
    use webview2_com::{ProcessFailedEventHandler, ScriptDialogOpeningEventHandler};
    use windows_core::Interface;

    let (ready_tx, ready_rx) = std::sync::mpsc::channel();
    let label = webview.label().to_string();
    let app_handle = app.clone();
    let hooked = webview.with_webview(move |platform| {
        let Ok(core) = (unsafe { platform.controller().CoreWebView2() }) else {
            let _ = ready_tx.send(false);
            return;
        };

        let process_label = label.clone();
        let process_app = app_handle.clone();
        let process_handler =
            ProcessFailedEventHandler::create(Box::new(move |_sender, args| {
                let Some(args) = args else {
                    return Ok(());
                };
                let mut failed = COREWEBVIEW2_PROCESS_FAILED_KIND::default();
                if unsafe { args.ProcessFailedKind(&mut failed) }.is_err() {
                    return Ok(());
                }
                let kind = if failed == COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_UNRESPONSIVE
                {
                    "unresponsive"
                } else if failed == COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED {
                    "renderer-exited"
                } else if failed == COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED {
                    "browser-exited"
                } else {
                    return Ok(());
                };
                let mut reason = "unknown".to_string();
                if let Ok(details) = args.cast::<ICoreWebView2ProcessFailedEventArgs2>() {
                    let mut raw = COREWEBVIEW2_PROCESS_FAILED_REASON::default();
                    if unsafe { details.Reason(&mut raw) }.is_ok() {
                        reason = match raw {
                            COREWEBVIEW2_PROCESS_FAILED_REASON_UNRESPONSIVE => "unresponsive",
                            COREWEBVIEW2_PROCESS_FAILED_REASON_TERMINATED => "terminated",
                            COREWEBVIEW2_PROCESS_FAILED_REASON_OUT_OF_MEMORY => "out-of-memory",
                            COREWEBVIEW2_PROCESS_FAILED_REASON_CRASHED => "crashed",
                            COREWEBVIEW2_PROCESS_FAILED_REASON_LAUNCH_FAILED => "launch-failed",
                            COREWEBVIEW2_PROCESS_FAILED_REASON_UNEXPECTED => "unexpected",
                            _ => "other",
                        }
                        .to_string();
                    }
                }
                log::warn!(
                    "内置浏览器进程异常：label={process_label} kind={kind} reason={reason}"
                );
                let _ = process_app.emit(
                    "browser-process-failed",
                    BrowserProcessFailedEvent {
                        label: process_label.clone(),
                        instance,
                        kind: kind.to_string(),
                        reason,
                    },
                );
                if kind == "browser-exited" {
                    let app = process_app.clone();
                    std::thread::spawn(move || {
                        std::thread::sleep(Duration::from_millis(120));
                        close_external_browsers(&app);
                    });
                }
                Ok(())
            }));
        let mut process_token = 0;
        let mut installed = true;
        if let Err(cause) = unsafe { core.add_ProcessFailed(&process_handler, &mut process_token) } {
            log::warn!("注册内置浏览器进程保护失败：{cause}");
            installed = false;
        }

        // WebView2 only raises ScriptDialogOpening when the built-in dialogs
        // are disabled first; otherwise alert()/confirm() would open native
        // modal dialogs before our handler could ever see them.
        match unsafe { core.Settings() } {
            Ok(settings) => {
                if let Err(cause) = unsafe { settings.SetAreDefaultScriptDialogsEnabled(false) } {
                    log::warn!("禁用内置浏览器默认弹窗失败：{cause}");
                    installed = false;
                }
            }
            Err(cause) => {
                log::warn!("读取内置浏览器设置失败：{cause}");
                installed = false;
            }
        }

        let dialog_label = label;
        let dialog_app = app_handle;
        let dialog_handler =
            ScriptDialogOpeningEventHandler::create(Box::new(move |_sender, args| {
                let Some(args) = args else {
                    return Ok(());
                };
                let mut kind = COREWEBVIEW2_SCRIPT_DIALOG_KIND::default();
                if unsafe { args.Kind(&mut kind) }.is_err() {
                    return Ok(());
                }
                if kind == COREWEBVIEW2_SCRIPT_DIALOG_KIND_BEFOREUNLOAD {
                    // Accept beforeunload so a page cannot trap navigation or
                    // closing behind a native confirmation dialog.
                    let _ = unsafe { args.Accept() };
                    return Ok(());
                }
                let kind_name = if kind == COREWEBVIEW2_SCRIPT_DIALOG_KIND_ALERT {
                    "alert"
                } else if kind == COREWEBVIEW2_SCRIPT_DIALOG_KIND_CONFIRM {
                    "confirm"
                } else if kind == COREWEBVIEW2_SCRIPT_DIALOG_KIND_PROMPT {
                    "prompt"
                } else {
                    "other"
                };
                // Never call Accept for alert/confirm/prompt: the dialog is
                // dismissed immediately and the page keeps running (confirm
                // evaluates to false, prompt to null). A dialog loop therefore
                // cannot lock up the app window.
                if should_emit_dialog_notice() {
                    log::info!("已拦截内置浏览器弹窗：label={dialog_label} kind={kind_name}");
                    let _ = dialog_app.emit(
                        "browser-dialog-blocked",
                        BrowserDialogEvent {
                            label: dialog_label.clone(),
                            instance,
                            kind: kind_name.to_string(),
                        },
                    );
                }
                Ok(())
            }));
        let mut dialog_token = 0;
        if let Err(cause) =
            unsafe { core.add_ScriptDialogOpening(&dialog_handler, &mut dialog_token) }
        {
            log::warn!("注册内置浏览器弹窗拦截失败：{cause}");
            installed = false;
        }
        let _ = ready_tx.send(installed);
    });
    if let Err(cause) = hooked {
        log::warn!("注册内置浏览器保护事件失败：{cause}");
        return false;
    }
    match ready_rx.recv_timeout(std::time::Duration::from_secs(3)) {
        Ok(installed) => installed,
        Err(_) => {
            log::warn!("注册内置浏览器保护事件超时");
            false
        }
    }
}

fn normalize_url(value: &str) -> Result<Url, String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err("链接为空".into());
    }
    let parsed = Url::parse(trimmed).map_err(|cause| format!("无效链接：{cause}"))?;
    match parsed.scheme() {
        "http" | "https" => Ok(parsed),
        _ => Err("内置浏览器只支持 http/https 链接".into()),
    }
}

fn emit_page(app: &AppHandle, label: &str, url: &Url, title: Option<&str>, loading: bool) {
    let _ = app.emit(
        "browser-page",
        BrowserPageEvent {
            label: label.to_string(),
            url: url.to_string(),
            title: title.unwrap_or_default().to_string(),
            loading,
        },
    );
}

fn apply_bounds(webview: &tauri::Webview, bounds: BrowserBounds) -> Result<(), String> {
    let bounds = bounds.sane();
    webview
        .set_position(LogicalPosition::new(bounds.x, bounds.y))
        .map_err(|cause| format!("设置浏览器位置失败：{cause}"))?;
    webview
        .set_size(LogicalSize::new(bounds.width, bounds.height))
        .map_err(|cause| format!("设置浏览器尺寸失败：{cause}"))?;
    Ok(())
}

/// Create the child webview on first use, navigate it afterwards.
#[tauri::command]
pub async fn browser_open(
    app: AppHandle,
    url: String,
    bounds: BrowserBounds,
    visible: bool,
    label: Option<String>,
) -> Result<u64, String> {
    let label = browser_label(label)?;
    let parsed = normalize_url(&url)?;
    let bounds = bounds.sane();
    let profile_dir = browser_profile_dir(&app)?;

    if let Some(webview) = app.get_webview(&label) {
        let instance = browser_instance(&label);
        webview
            .navigate(parsed)
            .map_err(|cause| format!("打开链接失败：{cause}"))?;
        apply_bounds(&webview, bounds)?;
        if visible {
            let _ = webview.show();
        } else {
            let _ = webview.hide();
        }
        return Ok(instance);
    }

    let instance = NEXT_BROWSER_INSTANCE.fetch_add(1, Ordering::Relaxed);
    // `add_child` waits for the main thread. Running it on a blocking worker
    // avoids the Windows deadlock documented for synchronous commands.
    tauri::async_runtime::spawn_blocking(move || {
        let window = app
            .get_window("main")
            .ok_or_else(|| "主窗口不存在".to_string())?;
        let app_for_page = app.clone();
        let app_for_title = app.clone();
        let app_for_window = app.clone();
        let label_for_new_window = label.clone();
        #[cfg(windows)]
        let needs_cookie_import = !profile_dir.join(BROWSER_COOKIE_MARKER).exists();
        let initial_url = Url::parse("about:blank")
            .map_err(|cause| format!("初始化内置浏览器空白页失败：{cause}"))?;
        let builder = WebviewBuilder::new(&label, WebviewUrl::External(initial_url))
            .data_directory(profile_dir.clone())
            .initialization_script(GITLAB_REMEMBER_SCRIPT)
            .on_page_load(move |webview, payload| {
                if payload.url().as_str() == "about:blank" {
                    return;
                }
                emit_page(
                    &app_for_page,
                    webview.label(),
                    payload.url(),
                    None,
                    payload.event() == tauri::webview::PageLoadEvent::Started,
                );
            })
            .on_document_title_changed(move |webview, title| {
                if webview
                    .url()
                    .map(|url| url.as_str() == "about:blank")
                    .unwrap_or(false)
                {
                    return;
                }
                let _ = app_for_title.emit(
                    "browser-title",
                    BrowserTitleEvent {
                        label: webview.label().to_string(),
                        title,
                    },
                );
            })
            .on_new_window(move |url, _features| {
                let _ = app_for_window.emit(
                    "browser-new-window",
                    BrowserNewWindowEvent {
                        label: label_for_new_window.clone(),
                        url: url.to_string(),
                    },
                );
                tauri::webview::NewWindowResponse::Deny
            })
            .on_navigation(|url| matches!(url.scheme(), "http" | "https"));
        #[cfg(windows)]
        let builder = builder.additional_browser_args(BROWSER_BROWSER_ARGS);

        let webview = window
            .add_child(
                builder,
                LogicalPosition::new(bounds.x, bounds.y),
                LogicalSize::new(bounds.width, bounds.height),
            )
            .map_err(|cause| format!("创建内置浏览器失败：{cause}"))?;
        if !visible {
            let _ = webview.hide();
        }
        BROWSER_INSTANCES
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .insert(label.clone(), instance);
        #[cfg(windows)]
        BROWSER_HEALTH
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .insert(
                label.clone(),
                Arc::new(BrowserHealth {
                    instance,
                    pong: AtomicU64::new(0),
                }),
            );
        #[cfg(windows)]
        {
            install_browser_guards(&app, &webview, instance);
            ensure_browser_guard(&app);
            if needs_cookie_import {
                if let Err(cause) = migrate_legacy_cookies(&app, &webview, &profile_dir) {
                    log::warn!("导入旧内置浏览器登录态失败：{cause}");
                }
            }
        }
        if let Err(cause) = webview.navigate(parsed) {
            let _ = webview.close();
            forget_browser(&label);
            return Err(format!("打开链接失败：{cause}"));
        }
        Ok::<u64, String>(instance)
    })
    .await
    .map_err(|cause| format!("内置浏览器任务失败：{cause}"))?
}

#[tauri::command]
pub fn browser_set_bounds(
    app: AppHandle,
    bounds: BrowserBounds,
    label: Option<String>,
) -> Result<(), String> {
    let label = browser_label(label)?;
    let Some(webview) = app.get_webview(&label) else {
        return Ok(());
    };
    apply_bounds(&webview, bounds)
}

#[tauri::command]
pub fn browser_set_visible(
    app: AppHandle,
    visible: bool,
    label: Option<String>,
) -> Result<(), String> {
    let label = browser_label(label)?;
    let Some(webview) = app.get_webview(&label) else {
        return Ok(());
    };
    if visible {
        webview
            .show()
            .map_err(|cause| format!("显示浏览器失败：{cause}"))
    } else {
        webview
            .hide()
            .map_err(|cause| format!("隐藏浏览器失败：{cause}"))
    }
}

/// Keep at most one CommonPages browser visible.
///
/// The tabs live in a kept-alive Vue view, but each tab owns a native child
/// WebView. If the main document reloads (Vite HMR) or a tab component is
/// replaced, an older child can outlive the component that created it and keep
/// painting over other routes. The Vue `active` flag only knows the current
/// component instance, so reconcile every CommonPages child at the native
/// layer.
///
/// Order matters: show the requested label first, wait ~120ms for the incoming
/// WebView2 surface to paint, then hide the rest. Hiding the outgoing view
/// first leaves the compositor with nothing to draw for a few frames, which
/// reads as a white flash.
#[tauri::command]
pub fn browser_sync_common(app: AppHandle, active: Option<String>) -> Result<(), String> {
    if let Some(label) = active.as_deref() {
        browser_label(Some(label.to_string()))?;
    }

    let sequence = COMMON_SYNC_SEQUENCE.fetch_add(1, Ordering::SeqCst) + 1;
    if let Some(label) = active.as_deref() {
        let Some(webview) = app.get_webview(label) else {
            // The target tab is still being created. Leave the outgoing tab in
            // place until there is something new to paint.
            return Ok(());
        };
        webview
            .show()
            .map_err(|cause| format!("显示浏览器失败：{cause}"))?;
        let app = app.clone();
        let label = label.to_string();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(120));
            if COMMON_SYNC_SEQUENCE.load(Ordering::SeqCst) != sequence {
                return;
            }
            if let Err(cause) = hide_other_common(&app, Some(&label)) {
                log::warn!("{cause}");
            }
        });
        return Ok(());
    }

    hide_other_common(&app, None)
}

fn hide_other_common(app: &AppHandle, active: Option<&str>) -> Result<(), String> {
    let mut first_error = None;
    for (label, webview) in app.webviews() {
        if !label.starts_with(COMMON_BROWSER_PREFIX) || active == Some(label.as_str()) {
            continue;
        }
        if let Err(cause) = webview
            .hide()
            .map_err(|cause| format!("隐藏浏览器失败：{cause}"))
        {
            first_error.get_or_insert(cause);
        }
    }
    first_error.map_or(Ok(()), Err)
}

#[tauri::command]
pub fn browser_navigate(
    app: AppHandle,
    url: String,
    label: Option<String>,
) -> Result<(), String> {
    let label = browser_label(label)?;
    let parsed = normalize_url(&url)?;
    let Some(webview) = app.get_webview(&label) else {
        return Err("内置浏览器还没有打开".into());
    };
    webview
        .navigate(parsed)
        .map_err(|cause| format!("打开链接失败：{cause}"))
}

#[tauri::command]
pub fn browser_reload(app: AppHandle, label: Option<String>) -> Result<(), String> {
    let label = browser_label(label)?;
    let Some(webview) = app.get_webview(&label) else {
        return Ok(());
    };
    webview
        .reload()
        .map_err(|cause| format!("刷新失败：{cause}"))
}

#[tauri::command]
pub fn browser_go(app: AppHandle, delta: i32, label: Option<String>) -> Result<(), String> {
    let label = browser_label(label)?;
    let Some(webview) = app.get_webview(&label) else {
        return Ok(());
    };
    webview
        .eval(format!("history.go({delta})"))
        .map_err(|cause| format!("浏览器前进/后退失败：{cause}"))
}

#[tauri::command]
pub fn browser_url(app: AppHandle, label: Option<String>) -> Option<String> {
    browser_label(label)
        .ok()
        .and_then(|label| app.get_webview(&label))
        .and_then(|webview| webview.url().ok())
        .map(|url| url.to_string())
}

#[tauri::command]
pub fn browser_close(app: AppHandle, label: Option<String>) -> Result<(), String> {
    let label = browser_label(label)?;
    forget_browser(&label);
    let Some(webview) = app.get_webview(&label) else {
        return Ok(());
    };
    webview
        .close()
        .map_err(|cause| format!("关闭内置浏览器失败：{cause}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn browser_labels_are_scoped() {
        assert!(is_browser_label(DEFAULT_BROWSER_LABEL));
        assert!(is_browser_label("common-browser-test-1"));
        assert!(!is_browser_label("main"));
    }
}
