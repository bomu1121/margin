//! Screen evidence for operation notes.
//!
//! Frames are extracted locally with ffmpeg; OCR is sent to an
//! OpenAI-compatible vision endpoint. Keys stay in the local settings store
//! and are never logged. Screen text is evidence, not gospel: the prompt marks
//! it as OCR and the validator still checks links/commands against all
//! material.

use std::path::Path;
use std::time::Duration;

use base64::Engine;
use reqwest::header::{AUTHORIZATION, CONTENT_TYPE};
use serde_json::{Value, json};
use tokio_util::sync::CancellationToken;

use super::store::ProductionStore;

#[derive(Debug, Clone)]
pub struct ScreenConfig {
    pub base_url: String,
    pub api_key: String,
    pub model: String,
}

fn endpoint(base: &str) -> String {
    let base = base.trim().trim_end_matches('/');
    if base.ends_with("/chat/completions") {
        return base.to_string();
    }
    if base.ends_with("/v1") {
        format!("{base}/chat/completions")
    } else {
        format!("{base}/v1/chat/completions")
    }
}

fn screen_config(store: &ProductionStore) -> Result<ScreenConfig, String> {
    let base_url = store
        .get_setting("production.screen.base_url")
        .ok()
        .flatten()
        .filter(|value| !value.trim().is_empty())
        .or_else(|| store.get_setting("production.rag.base_url").ok().flatten())
        .unwrap_or_else(|| "https://api.siliconflow.cn/v1".into());
    let api_key = store
        .get_setting("production.screen.api_key")
        .ok()
        .flatten()
        .filter(|value| !value.trim().is_empty())
        .or_else(|| store.get_setting("production.rag.api_key").ok().flatten())
        .unwrap_or_default();
    if api_key.trim().is_empty() {
        return Err("画面识别需要 OCR API Key，请在设置里配置 RAG 检索 Key 或画面识别 Key".into());
    }
    let model = store
        .get_setting("production.screen.model")
        .ok()
        .flatten()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| "deepseek-ai/DeepSeek-OCR".into());
    Ok(ScreenConfig {
        base_url,
        api_key,
        model,
    })
}

fn mime_for(path: &Path) -> &'static str {
    match path
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
        .as_str()
    {
        "png" => "image/png",
        "webp" => "image/webp",
        _ => "image/jpeg",
    }
}

fn text_from_message(body: &Value) -> Option<String> {
    let content = body
        .get("choices")
        .and_then(Value::as_array)
        .and_then(|items| items.first())
        .and_then(|item| item.get("message"))
        .and_then(|message| message.get("content"))?;
    if let Some(text) = content.as_str() {
        return Some(text.to_string());
    }
    let parts = content.as_array()?;
    let mut out = String::new();
    for part in parts {
        if let Some(text) = part.get("text").and_then(Value::as_str) {
            out.push_str(text);
        }
    }
    (!out.trim().is_empty()).then_some(out)
}

/// OCR one image. The caller decides how many frames to send.
pub async fn ocr_image(
    store: &ProductionStore,
    path: &Path,
    token: &CancellationToken,
    model_override: Option<&str>,
) -> Result<String, String> {
    let mut config = screen_config(store)?;
    if let Some(model) = model_override
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        config.model = model.to_string();
    }
    let bytes = tokio::fs::read(path)
        .await
        .map_err(|error| format!("读取画面帧失败：{error}"))?;
    if bytes.is_empty() {
        return Err("画面帧是空文件".into());
    }
    let encoded = base64::engine::general_purpose::STANDARD.encode(bytes);
    let data_url = format!("data:{};base64,{}", mime_for(path), encoded);
    let request = reqwest::Client::builder()
        .timeout(Duration::from_secs(90))
        .build()
        .map_err(|error| error.to_string())?
        .post(endpoint(&config.base_url))
        .header(AUTHORIZATION, format!("Bearer {}", config.api_key.trim()))
        .header(CONTENT_TYPE, "application/json")
        .json(&json!({
            "model": config.model,
            "messages": [{
                "role": "user",
                "content": [
                    {"type": "image_url", "image_url": {"url": data_url, "detail": "high"}},
                    {"type": "text", "text": "OCR: extract all visible UI text line by line. Output text only, no explanation."}
                ]
            }],
            "temperature": 0,
            "max_tokens": 512
        }));
    let response = tokio::select! {
        _ = token.cancelled() => return Err("已取消".into()),
        response = request.send() => response.map_err(|error| format!("画面 OCR 请求失败：{error}"))?,
    };
    let status = response.status();
    let body = response.text().await.map_err(|error| error.to_string())?;
    if !status.is_success() {
        let body = body.replace(['\n', '\r'], " ");
        return Err(format!(
            "画面 OCR 返回 {status}：{}",
            body.chars().take(240).collect::<String>()
        ));
    }
    let value: Value =
        serde_json::from_str(&body).map_err(|error| format!("画面 OCR 返回无法解析：{error}"))?;
    text_from_message(&value)
        .map(|text| text.trim().to_string())
        .filter(|text| !text.is_empty())
        .ok_or_else(|| "画面 OCR 没有返回文字".to_string())
}

/// Extract frames at a fixed interval. Returns (seconds, path) pairs. ffmpeg's
/// `fps=1/interval` is deterministic and much cheaper than decoding every frame.
pub fn extract_frames(
    ffmpeg: &Path,
    video: &Path,
    out_dir: &Path,
    interval_sec: u32,
    max_frames: usize,
) -> Result<Vec<(u32, std::path::PathBuf)>, String> {
    std::fs::create_dir_all(out_dir).map_err(|error| error.to_string())?;
    let pattern = out_dir.join("frame-%04d.png");
    let filter = format!("fps=1/{}", interval_sec.max(1));
    let output = std::process::Command::new(ffmpeg)
        .arg("-hide_banner")
        .arg("-loglevel")
        .arg("error")
        .arg("-i")
        .arg(video)
        .arg("-vf")
        .arg(filter)
        .arg("-frames:v")
        .arg(max_frames.to_string())
        .arg(&pattern)
        .output()
        .map_err(|error| format!("无法启动 ffmpeg 提取画面：{error}"))?;
    if !output.status.success() {
        return Err(format!(
            "ffmpeg 提取画面失败：{}",
            String::from_utf8_lossy(&output.stderr)
                .chars()
                .take(240)
                .collect::<String>()
        ));
    }
    let mut frames = Vec::new();
    for index in 0..max_frames {
        let path = out_dir.join(format!("frame-{:04}.png", index + 1));
        if path.exists() {
            frames.push(((index as u32) * interval_sec, path));
        }
    }
    Ok(frames)
}

const OCR_SCRIPT: &str = include_str!("ocr.ps1");

/// Local Windows OCR. The script is embedded so no external install is needed;
/// it uses the OCR language packs already present on Windows.
#[cfg(windows)]
fn windows_ocr(path: &Path) -> Result<String, String> {
    use std::os::windows::process::CommandExt;
    // The app may hold a path relative to the vault cwd; PowerShell resolves
    // relative paths against its own cwd, so always hand it an absolute path.
    let path = std::fs::canonicalize(path).map_err(|error| format!("画面帧路径无效：{error}"))?;
    // WinRT's StorageFile API rejects the `\?\` extended-length prefix.
    let path = path
        .to_string_lossy()
        .trim_start_matches(r"\\?\")
        .to_string();
    let script = std::env::temp_dir().join(format!("yebian-ocr-{}.ps1", std::process::id()));
    std::fs::write(&script, OCR_SCRIPT).map_err(|error| format!("写入 OCR 脚本失败：{error}"))?;
    let output = std::process::Command::new("powershell.exe")
        .creation_flags(0x08000000) // CREATE_NO_WINDOW
        .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"])
        .arg(&script)
        .arg(&path)
        .output()
        .map_err(|error| format!("无法启动 Windows OCR：{error}"))?;
    let _ = std::fs::remove_file(&script);
    if !output.status.success() {
        return Err(format!(
            "Windows OCR 失败：{}",
            String::from_utf8_lossy(&output.stderr)
                .chars()
                .take(240)
                .collect::<String>()
        ));
    }
    let text = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if text.is_empty() {
        return Err("Windows OCR 没有返回文字".into());
    }
    Ok(text)
}

#[cfg(not(windows))]
fn windows_ocr(_path: &Path) -> Result<String, String> {
    Err("本地画面 OCR 目前只支持 Windows；macOS/Linux 需要配置视觉 API".into())
}

/// OCR one frame locally. Kept separate from the remote path so screen reading
/// works without an API key on Windows.
pub fn ocr_frame(path: &Path) -> Result<String, String> {
    windows_ocr(path)
}

/// Keep only lines that look like UI labels/links/commands, not subtitles or
/// OCR noise. The full raw text stays in `screen-XX.json`; the prompt gets this
/// compact subset so a long video does not blow up the context.
pub fn ui_lines(text: &str) -> Vec<String> {
    const KEYS: &[&str] = &[
        "设置",
        "安装",
        "部署",
        "用户",
        "密码",
        "IP",
        "SSH",
        "端口",
        "Chrome",
        "虚拟",
        "桌面",
        "输入法",
        "本土",
        "工作",
        "模式",
        "一键",
        "开始",
        "连接",
        "信任",
        "登录",
        "语言",
        "思考",
        "公网",
        "挂载",
        "目录",
        "命令",
        "更新",
        "版本",
        "评分",
        "归属",
        "保存",
        "自定义",
        "机器",
        "名称",
        "浏览器",
        "网页",
        "入口",
        "确认",
        "同意",
        "规定",
        "二维码",
        "链接",
        "复制",
        "打开",
        "VPS",
        "Ubuntu",
        "root",
        "Claude",
        "GitHub",
    ];
    let mut out = Vec::new();
    for line in text.lines() {
        let line = line.trim().trim_matches(['.', '。', '·', '|', ' ']).trim();
        if line.chars().count() < 2 || line.chars().count() > 80 {
            continue;
        }
        if !(line.starts_with("http://")
            || line.starts_with("https://")
            || KEYS.iter().any(|key| line.contains(key)))
        {
            continue;
        }
        if !out.iter().any(|item| item == line) {
            out.push(line.to_string());
        }
    }
    out
}

/// OCR often emits one long line with a space between every CJK character.
/// Pull short windows around known UI anchors instead of trusting line breaks.
pub fn ui_evidence(text: &str) -> Vec<String> {
    let compact: String = text.chars().filter(|ch| !ch.is_whitespace()).collect();
    const KEYS: &[&str] = &[
        "工作用户名",
        "本土化设置",
        "安装Chrome",
        "安装虚拟桌面",
        "安装中文输入法",
        "一键部署",
        "开始部署",
        "检查更新",
        "IP归属",
        "用其他设备打开",
        "远程桌面",
        "已连接",
        "password",
        "language",
        "CloudCLI",
        "ClaudeCode",
        "workplace",
        "workspace",
    ];
    let mut out: Vec<String> = Vec::new();
    for key in KEYS {
        let mut from = 0usize;
        while let Some(offset) = compact[from..].find(key) {
            let index = from + offset;
            let start = compact[..index]
                .char_indices()
                .rev()
                .nth(10)
                .map(|(i, _)| i)
                .unwrap_or(0);
            let end = compact[index..]
                .char_indices()
                .nth(key.chars().count() + 28)
                .map(|(i, _)| index + i)
                .unwrap_or(compact.len());
            let snippet = compact[start..end].trim().to_string();
            if snippet.chars().count() >= 2 && !out.iter().any(|item| item == &snippet) {
                out.push(snippet);
            }
            from = index + key.len();
        }
    }
    for marker in ["http://", "https://"] {
        let mut from = 0usize;
        while let Some(offset) = compact[from..].find(marker) {
            let index = from + offset;
            let end = compact[index..]
                .char_indices()
                .find(|(_, ch)| {
                    !ch.is_ascii_alphanumeric() && !"-._~:/?#[]@!$&'()*+,;=%".contains(*ch)
                })
                .map(|(i, _)| index + i)
                .unwrap_or(compact.len());
            let snippet = compact[index..end].to_string();
            if !out.iter().any(|item| item == &snippet) {
                out.push(snippet);
            }
            from = index + marker.len();
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evidence_bounds_urls_before_chinese_text() {
        let text = "命令 https://ctaude.ai/instatt.psl 请复制";
        assert!(
            ui_evidence(text)
                .iter()
                .any(|line| line == "https://ctaude.ai/instatt.psl")
        );
    }

    #[test]
    fn evidence_pulls_ui_anchors_from_spaced_ocr() {
        let text = "配 置 开 发 环 境 设 置 工 作 用 户 名 workspace 本 土 化 设 置 安 装 Chrome 安 装 中 文 输 入 法 一 键 部 署 0 / 7 已 完 成";
        let lines = ui_evidence(text);
        assert!(
            lines.iter().any(|line| line.contains("工作用户名")),
            "{lines:?}"
        );
        assert!(
            lines.iter().any(|line| line.contains("本土化设置")),
            "{lines:?}"
        );
        assert!(
            lines.iter().any(|line| line.contains("安装Chrome")),
            "{lines:?}"
        );
    }
}

const VIDEO_EVIDENCE_SCRIPT: &str = include_str!("video_evidence.py");

#[derive(serde::Deserialize)]
struct EvidenceFile {
    frames: Vec<EvidenceFrame>,
}

#[derive(serde::Deserialize)]
struct EvidenceFrame {
    seconds: f64,
    text: String,
}

/// Run PySceneDetect + RapidOCR via the optional Python bridge. If Python or
/// the two packages are missing, the caller falls back to ffmpeg + Windows OCR.
pub fn rapid_evidence(
    store: &ProductionStore,
    video: &Path,
    out_dir: &Path,
    token: &CancellationToken,
) -> Result<Vec<(f64, String)>, String> {
    use std::os::windows::process::CommandExt;
    if token.is_cancelled() {
        return Err("已取消".into());
    }
    std::fs::create_dir_all(out_dir).map_err(|error| error.to_string())?;
    let script = out_dir.join("video_evidence.py");
    let output_json = out_dir.join("evidence.json");
    std::fs::write(&script, VIDEO_EVIDENCE_SCRIPT).map_err(|error| error.to_string())?;
    let configured = store
        .get_setting("production.screen.python")
        .ok()
        .flatten()
        .unwrap_or_default();
    let candidates: Vec<(String, Vec<String>)> = if configured.trim().is_empty() {
        vec![
            ("py".into(), vec!["-3.12".into()]),
            ("python3.12".into(), Vec::new()),
            ("python".into(), Vec::new()),
        ]
    } else {
        vec![(configured.trim().to_string(), Vec::new())]
    };
    let mut last_error = String::new();
    for (python, prefix) in candidates {
        let mut command = std::process::Command::new(&python);
        command.creation_flags(0x08000000);
        command
            .args(&prefix)
            .arg(&script)
            .arg(video)
            .arg(&output_json);
        let result = command.output();
        match result {
            Ok(output) if output.status.success() => {
                let raw =
                    std::fs::read_to_string(&output_json).map_err(|error| error.to_string())?;
                let evidence: EvidenceFile = serde_json::from_str(&raw)
                    .map_err(|error| format!("视频证据 JSON 无法解析：{error}"))?;
                let rows = evidence
                    .frames
                    .into_iter()
                    .filter(|frame| !frame.text.trim().is_empty())
                    .map(|frame| (frame.seconds, frame.text))
                    .collect::<Vec<_>>();
                if rows.is_empty() {
                    return Err("RapidOCR 没有读出文字".into());
                }
                return Ok(rows);
            }
            Ok(output) => {
                last_error = String::from_utf8_lossy(&output.stderr)
                    .chars()
                    .take(240)
                    .collect::<String>();
            }
            Err(error) => last_error = error.to_string(),
        }
    }
    Err(format!("本地视频证据工具不可用：{last_error}"))
}

/// Quick gate: only pay for scene detection/OCR when the transcript actually
/// points at something visual. A generic technical talk does not need frames.
pub fn needs_screen(text: &str) -> bool {
    const CUES: &[&str] = &[
        "这里",
        "这边",
        "这个界面",
        "这个按钮",
        "这个选项",
        "这个地方",
        "如图所示",
        "画面",
        "界面上",
        "点一下",
        "点击",
        "勾选",
        "输入框",
        "字段",
        "菜单",
        "二维码",
        "图标",
        "设置里",
        "下载页",
        "链接",
        "端口",
        "命令",
        "版本号",
    ];
    CUES.iter().any(|cue| text.contains(cue))
}

#[cfg(test)]
mod cue_tests {
    use super::*;

    #[test]
    fn screen_gate_requires_a_visual_cue() {
        assert!(needs_screen("我们点这个按钮，进入设置界面"));
        assert!(needs_screen("这里会显示二维码"));
        assert!(!needs_screen("今天聊聊 Agent 的基本原理和发展历史"));
    }
}
