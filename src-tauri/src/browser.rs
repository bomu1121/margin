//! In-app browser used by the note page rail.
//!
//! The browser is a real WebView2 child view, not an iframe: articles that set
//! `X-Frame-Options` or `frame-ancestors` still open. The Vue layer owns the
//! toolbar and reports the content rectangle; this module keeps the native view
//! glued to it, hides it when another rail tab is active, and forwards URL and
//! title changes back to the rail.

use serde::{Deserialize, Serialize};
use tauri::{
    AppHandle, Emitter, LogicalPosition, LogicalSize, Manager, WebviewBuilder, WebviewUrl,
};
use url::Url;

const BROWSER_LABEL: &str = "note-browser";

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
    url: String,
    title: String,
    loading: bool,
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

fn emit_page(app: &AppHandle, url: &Url, title: Option<&str>, loading: bool) {
    let _ = app.emit(
        "browser-page",
        BrowserPageEvent {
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
) -> Result<(), String> {
    let parsed = normalize_url(&url)?;
    let bounds = bounds.sane();

    if let Some(webview) = app.get_webview(BROWSER_LABEL) {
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
        let builder = WebviewBuilder::new(BROWSER_LABEL, WebviewUrl::External(parsed))
            .on_page_load(move |_webview, payload| {
                emit_page(
                    &app_for_page,
                    payload.url(),
                    None,
                    payload.event() == tauri::webview::PageLoadEvent::Started,
                );
            })
            .on_document_title_changed(move |_webview, title| {
                let _ = app_for_title.emit("browser-title", title);
            })
            .on_new_window(move |url, _features| {
                let _ = app_for_window.emit("browser-new-window", url.to_string());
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
pub fn browser_set_bounds(app: AppHandle, bounds: BrowserBounds) -> Result<(), String> {
    let Some(webview) = app.get_webview(BROWSER_LABEL) else {
        return Ok(());
    };
    apply_bounds(&webview, bounds)
}

#[tauri::command]
pub fn browser_set_visible(app: AppHandle, visible: bool) -> Result<(), String> {
    let Some(webview) = app.get_webview(BROWSER_LABEL) else {
        return Ok(());
    };
    if visible {
        webview.show().map_err(|cause| format!("显示浏览器失败：{cause}"))
    } else {
        webview.hide().map_err(|cause| format!("隐藏浏览器失败：{cause}"))
    }
}

#[tauri::command]
pub fn browser_navigate(app: AppHandle, url: String) -> Result<(), String> {
    let parsed = normalize_url(&url)?;
    let Some(webview) = app.get_webview(BROWSER_LABEL) else {
        return Err("内置浏览器还没有打开".into());
    };
    webview
        .navigate(parsed)
        .map_err(|cause| format!("打开链接失败：{cause}"))
}

#[tauri::command]
pub fn browser_reload(app: AppHandle) -> Result<(), String> {
    let Some(webview) = app.get_webview(BROWSER_LABEL) else {
        return Ok(());
    };
    webview
        .reload()
        .map_err(|cause| format!("刷新失败：{cause}"))
}

#[tauri::command]
pub fn browser_go(app: AppHandle, delta: i32) -> Result<(), String> {
    let Some(webview) = app.get_webview(BROWSER_LABEL) else {
        return Ok(());
    };
    webview
        .eval(format!("history.go({delta})"))
        .map_err(|cause| format!("浏览器前进/后退失败：{cause}"))
}

#[tauri::command]
pub fn browser_url(app: AppHandle) -> Option<String> {
    app.get_webview(BROWSER_LABEL)
        .and_then(|webview| webview.url().ok())
        .map(|url| url.to_string())
}

#[tauri::command]
pub fn browser_close(app: AppHandle) -> Result<(), String> {
    let Some(webview) = app.get_webview(BROWSER_LABEL) else {
        return Ok(());
    };
    webview
        .close()
        .map_err(|cause| format!("关闭内置浏览器失败：{cause}"))
}
