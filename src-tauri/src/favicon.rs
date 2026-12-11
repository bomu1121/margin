//! Favicon lookup for plugin launchers.
//!
//! Plugins do not get a general network bridge. This module only accepts an
//! http/https page URL, reads the page's declared icon (falling back to
//! `/favicon.ico`), and returns a small `data:` URL. Both successes and misses
//! are cached briefly so a bookmark grid does not hammer the same origin.

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use base64::Engine;
use futures_util::StreamExt;
use scraper::{Html, Selector};
use url::Url;

const MAX_HTML_BYTES: usize = 512 * 1024;
const MAX_ICON_BYTES: usize = 512 * 1024;
const MAX_SVG_BYTES: usize = 128 * 1024;
const CACHE_TTL: Duration = Duration::from_secs(24 * 60 * 60);
const MISS_TTL: Duration = Duration::from_secs(10 * 60);
const MAX_CACHE_ENTRIES: usize = 256;
const REQUEST_TIMEOUT: Duration = Duration::from_secs(6);
const USER_AGENT: &str =
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0 Safari/537.36";

#[derive(Debug, Clone)]
struct CacheEntry {
    value: Option<String>,
    stored_at: Instant,
    ttl: Duration,
}

pub struct FaviconService {
    client: reqwest::Client,
    cache: Mutex<HashMap<String, CacheEntry>>,
}

impl Default for FaviconService {
    fn default() -> Self {
        Self::new()
    }
}

impl FaviconService {
    pub fn new() -> Self {
        let client = reqwest::Client::builder()
            .timeout(REQUEST_TIMEOUT)
            .redirect(reqwest::redirect::Policy::limited(5))
            .user_agent(USER_AGENT)
            .build()
            .unwrap_or_else(|_| reqwest::Client::new());
        Self {
            client,
            cache: Mutex::new(HashMap::new()),
        }
    }

    pub async fn fetch(&self, value: &str) -> Result<String, String> {
        let page = normalize_page_url(value)?;
        let key = cache_key(&page);
        if let Some(cached) = self.cached(&key) {
            return cached.ok_or_else(|| "没有找到站点图标".to_string());
        }

        let result = match tokio::time::timeout(Duration::from_secs(7), self.lookup(&page)).await {
            Ok(result) => result,
            Err(_) => Err("读取站点图标超时".to_string()),
        };
        self.store(&key, result.clone());
        result
    }

    fn cached(&self, key: &str) -> Option<Option<String>> {
        let cache = self.cache.lock().ok()?;
        let entry = cache.get(key)?;
        if entry.stored_at.elapsed() > entry.ttl {
            return None;
        }
        Some(entry.value.clone())
    }

    fn store(&self, key: &str, value: Result<String, String>) {
        let Ok(mut cache) = self.cache.lock() else {
            return;
        };
        if cache.len() >= MAX_CACHE_ENTRIES {
            cache.retain(|_, entry| entry.stored_at.elapsed() <= entry.ttl);
            if cache.len() >= MAX_CACHE_ENTRIES {
                cache.clear();
            }
        }
        let ttl = if value.is_ok() { CACHE_TTL } else { MISS_TTL };
        cache.insert(
            key.to_string(),
            CacheEntry {
                value: value.ok(),
                stored_at: Instant::now(),
                ttl,
            },
        );
    }

    async fn lookup(&self, page: &Url) -> Result<String, String> {
        let mut candidates = self.declared_icons(page).await;
        for fallback in fallback_icons(page) {
            if !candidates.contains(&fallback) {
                candidates.push(fallback);
            }
        }

        let mut last_error = "没有找到站点图标".to_string();
        for candidate in candidates.into_iter().take(5) {
            match self.fetch_icon(&candidate).await {
                Ok(icon) => return Ok(icon),
                Err(error) => last_error = error,
            }
        }
        Err(last_error)
    }

    async fn declared_icons(&self, page: &Url) -> Vec<Url> {
        let Ok(response) = self
            .client
            .get(page.clone())
            .header(reqwest::header::ACCEPT, "text/html,application/xhtml+xml")
            .send()
            .await
        else {
            return Vec::new();
        };
        if !response.status().is_success() {
            return Vec::new();
        }
        let final_url = response.url().clone();
        let content_type = response
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .unwrap_or_default()
            .to_ascii_lowercase();
        if !content_type.is_empty()
            && !content_type.contains("text/html")
            && !content_type.contains("application/xhtml")
        {
            return Vec::new();
        }
        // Large single-page apps can exceed the scan budget before the body
        // even starts (docs.qq.com is ~535 KiB). The icon lives in <head>, so
        // scan a prefix instead of discarding the whole document.
        let Some(bytes) = read_prefix(response, MAX_HTML_BYTES).await else {
            return Vec::new();
        };
        let html = String::from_utf8_lossy(&bytes);
        icon_links_from_html(&html, &final_url)
    }

    async fn fetch_icon(&self, url: &Url) -> Result<String, String> {
        let response = self
            .client
            .get(url.clone())
            .header(reqwest::header::ACCEPT, "image/avif,image/webp,image/*,*/*;q=0.8")
            .send()
            .await
            .map_err(|error| format!("读取站点图标失败：{error}"))?;
        if !response.status().is_success() {
            return Err(format!("读取站点图标失败：HTTP {}", response.status()));
        }
        if response
            .content_length()
            .is_some_and(|length| length as usize > MAX_ICON_BYTES)
        {
            return Err("站点图标超过 512 KiB".into());
        }
        let content_type = response
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .unwrap_or_default()
            .to_ascii_lowercase();
        let Some(bytes) = read_limited(response, MAX_ICON_BYTES).await else {
            return Err("站点图标超过 512 KiB".into());
        };
        let mime = image_mime(&content_type, &bytes)
            .ok_or_else(|| "响应不是受支持的图片".to_string())?;
        if mime == "image/svg+xml" && bytes.len() > MAX_SVG_BYTES {
            return Err("SVG 图标超过 128 KiB".into());
        }
        let encoded = base64::engine::general_purpose::STANDARD.encode(bytes);
        Ok(format!("data:{mime};base64,{encoded}"))
    }
}

fn normalize_page_url(value: &str) -> Result<Url, String> {
    let raw = value.trim();
    if raw.is_empty() {
        return Err("网址不能为空".into());
    }
    if raw.len() > 2048 {
        return Err("网址不能超过 2048 个字符".into());
    }
    let parsed = Url::parse(raw).map_err(|error| format!("网址格式无效：{error}"))?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return Err("只支持 http/https 网址".into());
    }
    if parsed.host_str().is_none() {
        return Err("网址缺少主机名".into());
    }
    if !parsed.username().is_empty() || parsed.password().is_some() {
        return Err("网址不能包含用户名或密码".into());
    }
    Ok(parsed)
}

fn cache_key(page: &Url) -> String {
    let host = page.host_str().unwrap_or_default();
    match page.port() {
        Some(port) => format!("{}://{host}:{port}", page.scheme()),
        None => format!("{}://{host}", page.scheme()),
    }
}

fn fallback_icons(page: &Url) -> Vec<Url> {
    let mut icons = Vec::new();
    for path in ["/favicon.ico", "/favicon.png"] {
        if let Ok(mut icon) = page.join(path) {
            icon.set_query(None);
            icon.set_fragment(None);
            icons.push(icon);
        }
    }
    icons
}

fn icon_links_from_html(html: &str, base: &Url) -> Vec<Url> {
    let document = Html::parse_document(html);
    let Ok(selector) = Selector::parse("link[rel]") else {
        return Vec::new();
    };
    let mut ranked: Vec<(u8, usize, Url)> = Vec::new();
    for element in document.select(&selector) {
        let rel = element.value().attr("rel").unwrap_or_default().to_ascii_lowercase();
        if !rel
            .split_whitespace()
            .any(|token| token == "icon" || token.starts_with("apple-touch-icon"))
        {
            continue;
        }
        let Some(href) = element
            .value()
            .attr("href")
            .map(str::trim)
            .filter(|href| !href.is_empty())
        else {
            continue;
        };
        if href.starts_with("data:") {
            continue;
        }
        let Ok(icon) = base.join(href) else {
            continue;
        };
        if !matches!(icon.scheme(), "http" | "https") {
            continue;
        }
        let sizes = element.value().attr("sizes").unwrap_or_default();
        let area = largest_icon_area(sizes);
        // Touch icons are home-screen assets and commonly bake in a solid
        // background. Prefer the ordinary icon the tab strip uses, and keep
        // touch icons only as a fallback when the page declares nothing else.
        let score = if rel.contains("shortcut") {
            3
        } else if rel.contains("apple-touch-icon") {
            1
        } else {
            2
        };
        ranked.push((score, area, icon));
    }
    ranked.sort_by(|left, right| right.0.cmp(&left.0).then(right.1.cmp(&left.1)));
    let mut seen = Vec::new();
    let mut out = Vec::new();
    for (_, _, icon) in ranked {
        let key = icon.as_str().to_string();
        if seen.contains(&key) {
            continue;
        }
        seen.push(key);
        out.push(icon);
    }
    out
}

fn largest_icon_area(sizes: &str) -> usize {
    sizes
        .split_whitespace()
        .filter_map(|size| {
            let (width, height) = size.split_once('x')?;
            if width.eq_ignore_ascii_case("any") || height.eq_ignore_ascii_case("any") {
                return Some(256 * 256);
            }
            Some(width.parse::<usize>().ok()? * height.parse::<usize>().ok()?)
        })
        .max()
        .unwrap_or(0)
}

async fn read_limited(response: reqwest::Response, limit: usize) -> Option<Vec<u8>> {
    let mut stream = response.bytes_stream();
    let mut out = Vec::new();
    while let Some(chunk) = stream.next().await {
        let chunk = chunk.ok()?;
        if out.len().saturating_add(chunk.len()) > limit {
            return None;
        }
        out.extend_from_slice(&chunk);
    }
    Some(out)
}

async fn read_prefix(response: reqwest::Response, limit: usize) -> Option<Vec<u8>> {
    let mut stream = response.bytes_stream();
    let mut out = Vec::new();
    while out.len() < limit {
        let Some(chunk) = stream.next().await else {
            break;
        };
        let chunk = chunk.ok()?;
        let remaining = limit - out.len();
        if chunk.len() > remaining {
            out.extend_from_slice(&chunk[..remaining]);
            break;
        }
        out.extend_from_slice(&chunk);
    }
    Some(out)
}

fn image_mime(content_type: &str, bytes: &[u8]) -> Option<&'static str> {
    if let Some(mime) = sniff_image(bytes) {
        return Some(mime);
    }
    let declared = content_type.split(';').next().unwrap_or_default().trim();
    match declared {
        "image/svg+xml" => Some("image/svg+xml"),
        "image/x-icon" | "image/vnd.microsoft.icon" => Some("image/x-icon"),
        "image/avif" => Some("image/avif"),
        _ => None,
    }
}

fn sniff_image(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Some("image/png");
    }
    if bytes.starts_with(b"\xff\xd8\xff") {
        return Some("image/jpeg");
    }
    if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        return Some("image/gif");
    }
    if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return Some("image/webp");
    }
    if bytes.len() >= 4 && &bytes[0..4] == b"\x00\x00\x01\x00" {
        return Some("image/x-icon");
    }
    let text = String::from_utf8_lossy(&bytes[0..bytes.len().min(512)]);
    let trimmed = text.trim_start_matches('\u{feff}').trim_start();
    if trimmed.starts_with("<svg") || (trimmed.starts_with("<?xml") && trimmed.contains("<svg")) {
        return Some("image/svg+xml");
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_declared_icons_and_resolves_relative_urls() {
        let base = Url::parse("https://example.com/news/today").unwrap();
        let html = r#"
          <html><head>
            <link rel="shortcut icon" href="/legacy.ico">
            <link rel="icon" sizes="32x32" href="small.png">
            <link rel="apple-touch-icon" sizes="180x180" href="/touch.png">
            <link rel="mask-icon" href="/mask.svg">
          </head></html>
        "#;
        let icons = icon_links_from_html(html, &base);
        assert_eq!(icons[0].as_str(), "https://example.com/legacy.ico");
        assert_eq!(icons[1].as_str(), "https://example.com/news/small.png");
        assert_eq!(icons[2].as_str(), "https://example.com/touch.png");
        assert!(icons.iter().any(|icon| icon.as_str() == "https://example.com/news/small.png"));
        assert!(icons.iter().any(|icon| icon.as_str() == "https://example.com/legacy.ico"));
        assert!(!icons.iter().any(|icon| icon.as_str().ends_with("mask.svg")));
    }

    #[test]
    fn fallback_lives_at_the_origin_root() {
        let page = Url::parse("http://10.10.49.187:8081/#/dashboard").unwrap();
        let icons = fallback_icons(&page);
        assert_eq!(icons[0].as_str(), "http://10.10.49.187:8081/favicon.ico");
        assert_eq!(icons[1].as_str(), "http://10.10.49.187:8081/favicon.png");
    }

    #[test]
    fn rejects_non_http_and_credentialed_pages() {
        assert!(normalize_page_url("file:///tmp/x").is_err());
        assert!(normalize_page_url("https://user:pass@example.com/").is_err());
        assert!(normalize_page_url("https://example.com/").is_ok());
    }

    #[test]
    fn sniffs_common_icon_formats() {
        assert_eq!(sniff_image(b"\x89PNG\r\n\x1a\nrest"), Some("image/png"));
        assert_eq!(
            sniff_image(b"<svg xmlns=\"http://www.w3.org/2000/svg\"></svg>"),
            Some("image/svg+xml")
        );
        assert_eq!(sniff_image(b"not an image"), None);
    }

    #[test]
    fn finds_declared_icon_in_oversized_documents() {
        let base = Url::parse("https://docs.qq.com/sheet/DY2FodXJRa1JnTUdv").unwrap();
        let mut html = String::from(
            r#"<html><head>
              <link rel="shortcut icon" href="https://docs.gtimg.com/sheet.png">
            </head><body>"#,
        );
        html.push_str(&"x".repeat(600 * 1024));
        html.push_str("</body></html>");
        let icons = icon_links_from_html(&html, &base);
        assert_eq!(icons[0].as_str(), "https://docs.gtimg.com/sheet.png");
    }
}
