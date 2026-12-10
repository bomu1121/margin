//! In-app browser used by the note page rail.
//!
//! The browser is a real WebView2 child view, not an iframe: articles that set
//! `X-Frame-Options` or `frame-ancestors` still open. The Vue layer owns the
//! toolbar and reports the content rectangle; this module keeps the native view
//! glued to it, hides it when another rail tab is active, and forwards URL and
//! title changes back to the rail.

use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;
use tauri::{
    AppHandle, Emitter, LogicalPosition, LogicalSize, Manager, WebviewBuilder, WebviewUrl,
};
use url::Url;

const DEFAULT_BROWSER_LABEL: &str = "note-browser";
const COMMON_BROWSER_PREFIX: &str = "common-browser-";
static COMMON_SYNC_SEQUENCE: AtomicU64 = AtomicU64::new(0);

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
) -> Result<(), String> {
    let label = browser_label(label)?;
    let parsed = normalize_url(&url)?;
    let bounds = bounds.sane();

    if let Some(webview) = app.get_webview(&label) {
        webview
            .navigate(parsed)
            .map_err(|cause| format!("打开链接失败：{cause}"))?;
        apply_bounds(&webview, bounds)?;
        if visible {
            let _ = webview.show();
        } else {
            let _ = webview.hide();
        }
        return Ok(());
    }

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
        let builder = WebviewBuilder::new(&label, WebviewUrl::External(parsed))
            .initialization_script(GITLAB_REMEMBER_SCRIPT)
            .on_page_load(move |webview, payload| {
                emit_page(
                    &app_for_page,
                    webview.label(),
                    payload.url(),
                    None,
                    payload.event() == tauri::webview::PageLoadEvent::Started,
                );
            })
            .on_document_title_changed(move |webview, title| {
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
        Ok::<(), String>(())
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
    let Some(webview) = app.get_webview(&label) else {
        return Ok(());
    };
    webview
        .close()
        .map_err(|cause| format!("关闭内置浏览器失败：{cause}"))
}
