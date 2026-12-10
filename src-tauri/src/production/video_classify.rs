//! Pick a production template for a newly discovered video.
//!
//! This is a pre-job, metadata-only classifier: it sees the title, author,
//! duration and the subscription/folder name, never the transcript. It only
//! chooses between the two engine modes that make sense for automatic Bilibili
//! production (`ai-note` and `tech-note`). Anything uncertain falls back to the
//! subscription's configured template so discovery never blocks on a model.

use serde_json::Value;
use tokio_util::sync::CancellationToken;

use super::BiliVideoRef;
use super::clients::{self, AiConfig};

pub const AI_NOTE: &str = "ai-note";
pub const TECH_NOTE: &str = "tech-note";

const MAX_REASON_CHARS: usize = 60;

pub struct VideoDecision {
    pub template_id: String,
    pub confidence: String,
    pub reason: String,
    pub prompt_tokens: u64,
    pub completion_tokens: u64,
}

pub async fn classify(
    ai: &AiConfig,
    video: &BiliVideoRef,
    default_template: &str,
    folder_hint: &str,
    token: &CancellationToken,
) -> Result<VideoDecision, String> {
    if ai.api_key.trim().is_empty() {
        return Err("还没有配置 AI API Key".into());
    }
    let system = "你是视频类型判断器。只根据标题、作者、收藏夹名和时长，判断这条视频更适合哪种自动制作方式：\n\
- ai-note：观点、历史、时事、访谈、叙事、科普、评论，适合直接写成可读笔记。\n\
- tech-note：技术教程、编程、工具或硬件评测、产品拆解，需要看画面里的代码、界面、参数。\n\
只输出 JSON：{\"template\":\"ai-note|tech-note\",\"confidence\":\"high|medium|low\",\"reason\":\"不超过30字\"}。\n\
不要输出 Markdown，不要解释。拿不准就选 low。";
    let minutes = if video.duration > 0 {
        format!("{} 分钟", (video.duration + 59) / 60)
    } else {
        "未知".to_string()
    };
    let user = format!(
        "标题：{}\n作者：{}\n收藏夹/订阅：{}\n时长：{}\n\n只输出 JSON。",
        video.title.trim(),
        if video.author.trim().is_empty() {
            "未知"
        } else {
            video.author.trim()
        },
        if folder_hint.trim().is_empty() {
            "未知"
        } else {
            folder_hint.trim()
        },
        minutes
    );
    let result = clients::chat(ai, system, &user, token).await?;
    let (template_id, confidence, reason) = parse_decision(&result.content, default_template);
    Ok(VideoDecision {
        template_id,
        confidence,
        reason,
        prompt_tokens: result.prompt_tokens,
        completion_tokens: result.completion_tokens,
    })
}

fn normalize_template(value: &str) -> Option<&'static str> {
    let lower = value.trim().to_ascii_lowercase();
    if lower.is_empty() {
        return None;
    }
    if lower.contains("tech")
        || lower.contains("技术")
        || lower.contains("教程")
        || lower.contains("编程")
        || lower.contains("评测")
        || lower.contains("拆解")
    {
        return Some(TECH_NOTE);
    }
    if lower == "ai"
        || lower == "ai-note"
        || lower.contains("ai 成稿")
        || lower.contains("ai成稿")
        || lower.contains("成稿")
        || lower.contains("观点")
        || lower.contains("叙事")
        || lower.contains("访谈")
    {
        return Some(AI_NOTE);
    }
    None
}

/// Returns the chosen template, confidence and a short reason. Invalid,
/// low-confidence or missing answers fall back to the subscription template.
pub fn parse_decision(content: &str, default_template: &str) -> (String, String, String) {
    let fallback = || {
        (
            default_template.to_string(),
            "low".to_string(),
            "模型没有给出可用判断".to_string(),
        )
    };
    let Some(json) = extract_json(content) else {
        return fallback();
    };
    let raw = json
        .get("template")
        .or_else(|| json.get("mode"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    let confidence = json
        .get("confidence")
        .and_then(Value::as_str)
        .unwrap_or("low")
        .trim()
        .to_ascii_lowercase();
    let reason: String = json
        .get("reason")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .chars()
        .take(MAX_REASON_CHARS)
        .collect();
    let Some(template) = normalize_template(raw) else {
        return (default_template.to_string(), confidence, reason);
    };
    if confidence != "high" && confidence != "medium" {
        return (default_template.to_string(), confidence, reason);
    }
    (template.to_string(), confidence, reason)
}

fn extract_json(content: &str) -> Option<Value> {
    let start = content.find('{')?;
    let end = content.rfind('}')?;
    if end <= start {
        return None;
    }
    serde_json::from_str(&content[start..=end]).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_technical_note_for_a_technology_video() {
        let (template, confidence, reason) = parse_decision(
            r#"{"template":"tech-note","confidence":"high","reason":"编程教程，需要看代码画面"}"#,
            AI_NOTE,
        );
        assert_eq!(template, TECH_NOTE);
        assert_eq!(confidence, "high");
        assert!(reason.contains("代码"));
    }

    #[test]
    fn picks_ai_note_inside_a_code_fence() {
        let content = "```json\n{\"template\":\"ai-note\",\"confidence\":\"medium\",\"reason\":\"历史评论\"}\n```";
        assert_eq!(parse_decision(content, TECH_NOTE).0, AI_NOTE);
    }

    #[test]
    fn falls_back_when_confidence_is_low() {
        let (template, confidence, _) = parse_decision(
            r#"{"template":"tech-note","confidence":"low","reason":"拿不准"}"#,
            AI_NOTE,
        );
        assert_eq!(template, AI_NOTE);
        assert_eq!(confidence, "low");
    }

    #[test]
    fn falls_back_for_an_unknown_template() {
        let (template, _, _) = parse_decision(
            r#"{"template":"long-note","confidence":"high","reason":"长文"}"#,
            TECH_NOTE,
        );
        assert_eq!(template, TECH_NOTE);
    }

    #[test]
    fn accepts_chinese_labels() {
        assert_eq!(
            parse_decision(
                r#"{"template":"技术笔记","confidence":"high","reason":"教程"}"#,
                AI_NOTE
            )
            .0,
            TECH_NOTE
        );
        assert_eq!(
            parse_decision(
                r#"{"template":"AI 成稿","confidence":"medium","reason":"访谈"}"#,
                TECH_NOTE
            )
            .0,
            AI_NOTE
        );
    }

    #[test]
    fn falls_back_for_non_json() {
        assert_eq!(parse_decision("我觉得是技术教程", TECH_NOTE).0, TECH_NOTE);
    }
}
