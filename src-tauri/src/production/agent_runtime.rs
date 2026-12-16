//! Shared bounded agent runtime.
//!
//! One loop owns every model/tool turn: budget checks, tool allowlist and
//! per-tool limits, context compaction, cancellation, retry-friendly provider
//! calls, and a truthful event log. Task-specific behaviour lives in the
//! caller's tool handler, finish handler and output contract instead of being
//! copied into a new loop.

use std::future::Future;
use std::pin::Pin;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tokio_util::sync::CancellationToken;

use super::Usage;
use super::clients::{self, AiConfig, ChatMessage, ToolCall, ToolChatResult, ToolSpec};

pub type ToolFuture = Pin<Box<dyn Future<Output = ToolOutcome> + Send>>;
pub type ToolHandler<'a> = dyn Fn(ToolCall) -> ToolFuture + Send + Sync + 'a;

#[derive(Debug, Clone)]
pub struct ToolOutcome {
    pub observation: String,
    pub args: Option<Value>,
    /// True when the tool itself ends the task (for example an explicit
    /// `finish` tool in trace/cite agents).
    pub finish: bool,
}

impl ToolOutcome {
    pub fn new(observation: impl Into<String>, args: Option<Value>) -> Self {
        Self {
            observation: observation.into(),
            args,
            finish: false,
        }
    }

    pub fn finishing(observation: impl Into<String>, args: Option<Value>) -> Self {
        Self {
            observation: observation.into(),
            args,
            finish: true,
        }
    }
}

pub enum FinishAction {
    /// Accept the current response; `output` is the validated artifact.
    Accept { output: Option<String> },
    /// Do not accept yet; append this user feedback and request another turn.
    Retry { feedback: String },
    /// Stop and fail with this error.
    Fail(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentBudget {
    pub max_rounds: usize,
    pub max_prompt_tokens: u64,
    pub max_wall_ms: u64,
    pub max_tool_calls: usize,
    pub max_tool_calls_per_name: usize,
    pub max_context_chars: usize,
    pub max_tool_output_chars: usize,
}

impl Default for AgentBudget {
    fn default() -> Self {
        Self {
            max_rounds: 40,
            max_prompt_tokens: 1_200_000,
            max_wall_ms: 10 * 60 * 1000,
            max_tool_calls: 80,
            max_tool_calls_per_name: 20,
            max_context_chars: 180_000,
            max_tool_output_chars: 12_000,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct TurnUsage {
    pub prompt_tokens: u64,
    pub completion_tokens: u64,
    pub reasoning_tokens: u64,
    pub cached_tokens: u64,
    pub cache_write_tokens: u64,
}

impl TurnUsage {
    pub fn from_response(response: &ToolChatResult) -> Self {
        Self {
            prompt_tokens: response.prompt_tokens,
            completion_tokens: response.completion_tokens,
            reasoning_tokens: response.reasoning_tokens,
            cached_tokens: response.cached_tokens,
            cache_write_tokens: response.cache_write_tokens,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct AgentTurn {
    pub index: usize,
    pub phase: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub args: Option<Value>,
    #[serde(default)]
    pub observation: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reasoning: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usage: Option<TurnUsage>,
    #[serde(default)]
    pub model_ms: u64,
    #[serde(default)]
    pub tool_ms: u64,
    #[serde(default)]
    pub started_at: i64,
    #[serde(default)]
    pub ended_at: i64,
}

pub struct AgentHooks<'a> {
    pub log: &'a (dyn Fn(&str) + Send + Sync + 'a),
    pub turn: &'a (dyn Fn(&AgentTurn) + Send + Sync + 'a),
}

fn noop_log(_: &str) {}
fn noop_turn(_: &AgentTurn) {}

impl AgentHooks<'static> {
    pub fn noop() -> Self {
        Self {
            log: &noop_log,
            turn: &noop_turn,
        }
    }
}

pub struct AgentOutcome {
    pub turns: Vec<AgentTurn>,
    pub usage: Usage,
    pub rounds: usize,
    pub compacted: usize,
    pub wall_ms: u64,
    pub stop_reason: String,
    pub final_content: String,
    pub output: Option<String>,
}

pub struct AgentFailure {
    pub error: String,
    pub turns: Vec<AgentTurn>,
    pub usage: Usage,
    pub rounds: usize,
    pub compacted: usize,
    pub wall_ms: u64,
    pub stop_reason: String,
    pub final_content: String,
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as i64)
        .unwrap_or(0)
}

fn estimated_message_chars(message: &ChatMessage) -> usize {
    let content = message.content.as_deref().map(str::len).unwrap_or(0);
    let tool_args = message
        .tool_calls
        .as_ref()
        .map(|calls| {
            calls
                .iter()
                .map(|call| call.function.name.len() + call.function.arguments.len())
                .sum::<usize>()
        })
        .unwrap_or(0);
    content + tool_args
}

pub fn estimate_context_chars(messages: &[ChatMessage]) -> usize {
    messages.iter().map(estimated_message_chars).sum()
}

fn clip_chars(text: &str, limit: usize) -> String {
    if text.chars().count() <= limit {
        return text.to_string();
    }
    let clipped: String = text.chars().take(limit).collect();
    format!("{clipped}…（已截断，原长 {} 字）", text.chars().count())
}

/// Deterministic, provider-independent context compaction. It first shrinks
/// old tool observations, then drops the oldest complete assistant/tool groups
/// while keeping the system prompt, the original task and the latest group.
/// Returns the number of compacted messages/groups for the run ledger.
pub fn compact_messages(messages: &mut Vec<ChatMessage>, max_chars: usize) -> usize {
    if estimate_context_chars(messages) <= max_chars {
        return 0;
    }
    let mut changed = 0usize;
    let len = messages.len();
    // Keep the last two messages untouched: they are what the model is about
    // to reason over. Older tool observations keep a short head.
    for index in 2..len.saturating_sub(2) {
        if messages[index].role != "tool" {
            continue;
        }
        let Some(content) = messages[index].content.as_deref() else {
            continue;
        };
        if content.chars().count() > 320 {
            let head: String = content.chars().take(320).collect();
            messages[index].content = Some(format!(
                "{head}…（上下文已压缩，原 {} 字；需要时重新读取）",
                content.chars().count()
            ));
            changed += 1;
        }
    }
    // If that is not enough, drop the oldest complete groups (an assistant
    // message and all immediately following tool results). Never touch the
    // system/user prefix and keep at least the latest group.
    while estimate_context_chars(messages) > max_chars && messages.len() > 4 {
        let mut cursor = 2usize;
        let mut last_valid_cut = 2usize;
        while cursor < messages.len() {
            if messages[cursor].role == "tool" {
                cursor += 1;
                continue;
            }
            let group_start = cursor;
            cursor += 1;
            while cursor < messages.len() && messages[cursor].role == "tool" {
                cursor += 1;
            }
            if messages.len() - cursor >= 3 {
                last_valid_cut = cursor;
            } else {
                let _ = group_start;
                break;
            }
        }
        if last_valid_cut <= 2 {
            break;
        }
        messages.drain(2..last_valid_cut);
        changed += 1;
    }
    changed
}

fn tool_allowed(name: &str, allowed: Option<&[String]>) -> bool {
    let Some(allowed) = allowed else {
        return true;
    };
    if allowed.iter().any(|item| item == name) {
        return true;
    }
    name.starts_with("mcp__") && allowed.iter().any(|item| item == "mcp")
}

fn clip_tool_observation(observation: String, limit: usize) -> String {
    if limit == 0 || observation.chars().count() <= limit {
        return observation;
    }
    clip_chars(&observation, limit)
}

fn usage_from_response(response: &ToolChatResult) -> Usage {
    Usage {
        prompt_tokens: response.prompt_tokens,
        uncached_input_tokens: response.uncached_input_tokens,
        completion_tokens: response.completion_tokens,
        cached_tokens: response.cached_tokens,
        cache_write_tokens: response.cache_write_tokens,
        reasoning_tokens: response.reasoning_tokens,
        provider_cost: response.provider_cost.unwrap_or(0.0),
        provider_currency: response.provider_currency.clone().unwrap_or_default(),
        ..Usage::default()
    }
}

fn add_usage(total: &mut Usage, delta: &Usage) {
    total.prompt_tokens += delta.prompt_tokens;
    total.uncached_input_tokens += delta.uncached_input_tokens;
    total.completion_tokens += delta.completion_tokens;
    total.cached_tokens += delta.cached_tokens;
    total.cache_write_tokens += delta.cache_write_tokens;
    total.reasoning_tokens += delta.reasoning_tokens;
    if delta.provider_cost > 0.0 {
        total.provider_cost = delta.provider_cost;
        total.provider_currency = delta.provider_currency.clone();
    }
}

#[allow(clippy::too_many_arguments)]
pub async fn run_loop(
    ai: &AiConfig,
    system: &str,
    user: &str,
    tools: &[ToolSpec],
    allowed_tools: Option<&[String]>,
    temperature: Option<f32>,
    max_tokens: Option<u32>,
    budget: &AgentBudget,
    hooks: &AgentHooks<'_>,
    on_tool: &ToolHandler<'_>,
    on_finish: &(dyn Fn(&ToolChatResult) -> FinishAction + Send + Sync),
    token: &CancellationToken,
) -> Result<AgentOutcome, AgentFailure> {
    let started = std::time::Instant::now();
    let mut messages = vec![ChatMessage::system(system), ChatMessage::user(user)];
    let mut turns: Vec<AgentTurn> = Vec::new();
    let mut total = Usage::default();
    let mut last_content = String::new();
    let mut rounds = 0usize;
    let mut compacted = 0usize;
    let mut tool_calls_total = 0usize;
    let mut per_tool: std::collections::HashMap<String, usize> = std::collections::HashMap::new();

    let fail = |error: String,
                stop_reason: &str,
                turns: Vec<AgentTurn>,
                total: Usage,
                rounds: usize,
                compacted: usize,
                last_content: String| AgentFailure {
        error,
        turns,
        usage: total,
        rounds,
        compacted,
        wall_ms: started.elapsed().as_millis() as u64,
        stop_reason: stop_reason.to_string(),
        final_content: last_content,
    };

    for round in 0..budget.max_rounds {
        if token.is_cancelled() {
            return Err(fail(
                "已取消".into(),
                "cancelled",
                turns,
                total,
                rounds,
                compacted,
                last_content,
            ));
        }
        if budget.max_wall_ms > 0 && started.elapsed().as_millis() as u64 > budget.max_wall_ms {
            return Err(fail(
                format!(
                    "任务超过壁钟上限（{} 秒）",
                    budget.max_wall_ms / 1000
                ),
                "wall_timeout",
                turns,
                total,
                rounds,
                compacted,
                last_content,
            ));
        }

        if budget.max_context_chars > 0 && estimate_context_chars(&messages) > budget.max_context_chars {
            let before = estimate_context_chars(&messages);
            let count = compact_messages(&mut messages, budget.max_context_chars);
            if count > 0 {
                let after = estimate_context_chars(&messages);
                compacted += count;
                let message = format!(
                    "上下文压缩：{} → {} 字符（{} 处）",
                    before, after, count
                );
                (hooks.log)(&message);
                let turn = AgentTurn {
                    index: turns.len(),
                    phase: "compact".into(),
                    observation: message,
                    started_at: now_ms(),
                    ended_at: now_ms(),
                    ..Default::default()
                };
                turns.push(turn.clone());
                (hooks.turn)(&turn);
            }
        }

        rounds = round + 1;
        (hooks.log)(&format!("引擎第 {} 回合：请求模型", rounds));
        let model_start = std::time::Instant::now();
        let turn_started = now_ms();
        let response = match clients::chat_tools(
            ai,
            &messages,
            tools,
            temperature,
            max_tokens,
            token,
        )
        .await
        {
            Ok(value) => value,
            Err(error) => {
                return Err(fail(
                    format!("第 {} 回合模型失败：{error}", rounds),
                    "model_error",
                    turns,
                    total,
                    rounds,
                    compacted,
                    last_content,
                ));
            }
        };
        let model_ms = model_start.elapsed().as_millis() as u64;
        add_usage(&mut total, &usage_from_response(&response));
        if budget.max_prompt_tokens > 0 && total.prompt_tokens > budget.max_prompt_tokens {
            return Err(fail(
                format!(
                    "token 预算耗尽：{} / {}",
                    total.prompt_tokens, budget.max_prompt_tokens
                ),
                "budget",
                turns,
                total,
                rounds,
                compacted,
                last_content,
            ));
        }
        let turn_usage = TurnUsage::from_response(&response);
        if !response.content.is_empty() {
            last_content = response.content.clone();
        }
        let model_turn = AgentTurn {
            index: turns.len(),
            phase: "model".into(),
            tool: None,
            args: None,
            observation: String::new(),
            note: None,
            content: if response.content.is_empty() {
                None
            } else {
                Some(response.content.clone())
            },
            reasoning: response.reasoning_content.clone(),
            usage: Some(turn_usage),
            model_ms,
            tool_ms: 0,
            started_at: turn_started,
            ended_at: now_ms(),
        };
        turns.push(model_turn.clone());
        (hooks.turn)(&model_turn);

        if response.tool_calls.is_empty() {
            match on_finish(&response) {
                FinishAction::Accept { output } => {
                    return Ok(AgentOutcome {
                        turns,
                        usage: total,
                        rounds,
                        compacted,
                        wall_ms: started.elapsed().as_millis() as u64,
                        stop_reason: "accepted".into(),
                        final_content: last_content,
                        output,
                    });
                }
                FinishAction::Retry { feedback } => {
                    if !response.content.trim().is_empty() {
                        messages.push(ChatMessage::assistant(
                            Some(response.content.clone()),
                            Vec::new(),
                        ));
                    }
                    messages.push(ChatMessage::user(feedback));
                    continue;
                }
                FinishAction::Fail(error) => {
                    return Err(fail(
                        error,
                        "output_rejected",
                        turns,
                        total,
                        rounds,
                        compacted,
                        last_content,
                    ));
                }
            }
        }

        let calls = response.tool_calls.clone();
        messages.push(ChatMessage::assistant(
            if response.content.is_empty() {
                None
            } else {
                Some(response.content.clone())
            },
            calls.clone(),
        ));
        let mut ended_by_tool = false;
        for call in calls {
            if token.is_cancelled() {
                return Err(fail(
                    "已取消".into(),
                    "cancelled",
                    turns,
                    total,
                    rounds,
                    compacted,
                    last_content,
                ));
            }
            let tool_name = call.function.name.clone();
            let tool_start = std::time::Instant::now();
            let turn_started = now_ms();
            let count_for_tool = per_tool.get(&tool_name).copied().unwrap_or(0);
            let outcome = if !tool_allowed(&tool_name, allowed_tools) {
                ToolOutcome::new(
                    format!("工具 {tool_name} 在此任务中不可用；请使用已授权的工具或直接作答。"),
                    serde_json::from_str(&call.function.arguments).ok(),
                )
            } else if budget.max_tool_calls > 0 && tool_calls_total >= budget.max_tool_calls {
                ToolOutcome::new(
                    format!(
                        "本任务的工具调用总次数已达上限（{} 次）；不要再调用工具，请基于已有信息完成产出。",
                        budget.max_tool_calls
                    ),
                    serde_json::from_str(&call.function.arguments).ok(),
                )
            } else if budget.max_tool_calls_per_name > 0
                && count_for_tool >= budget.max_tool_calls_per_name
            {
                ToolOutcome::new(
                    format!(
                        "工具 {tool_name} 的调用次数已达上限（{} 次）；不要再调用它，请基于已有信息继续。",
                        budget.max_tool_calls_per_name
                    ),
                    serde_json::from_str(&call.function.arguments).ok(),
                )
            } else {
                tool_calls_total += 1;
                *per_tool.entry(tool_name.clone()).or_insert(0) += 1;
                on_tool(call.clone()).await
            };
            let tool_ms = tool_start.elapsed().as_millis() as u64;
            let observation = clip_tool_observation(outcome.observation, budget.max_tool_output_chars);
            messages.push(ChatMessage::tool(call.id.clone(), observation.clone()));
            let tool_turn = AgentTurn {
                index: turns.len(),
                phase: "observe".into(),
                tool: Some(tool_name),
                args: outcome.args,
                observation,
                note: None,
                content: None,
                reasoning: None,
                usage: None,
                model_ms: 0,
                tool_ms,
                started_at: turn_started,
                ended_at: now_ms(),
            };
            turns.push(tool_turn.clone());
            (hooks.turn)(&tool_turn);
            if outcome.finish {
                ended_by_tool = true;
                break;
            }
        }
        if ended_by_tool {
            return Ok(AgentOutcome {
                turns,
                usage: total,
                rounds,
                compacted,
                wall_ms: started.elapsed().as_millis() as u64,
                stop_reason: "finish".into(),
                final_content: last_content,
                output: None,
            });
        }
    }

    Err(fail(
        format!("达到最大回合 {}，模型没有结束", budget.max_rounds),
        "max_rounds",
        turns,
        total,
        rounds,
        compacted,
        last_content,
    ))
}

pub fn phases_from_turns(turns: &[AgentTurn]) -> Vec<String> {
    let mut phases: Vec<String> = vec!["idle".into()];
    for turn in turns {
        if phases.last().map(String::as_str) != Some(turn.phase.as_str()) {
            phases.push(turn.phase.clone());
        }
    }
    phases
}

pub fn build_run_json(
    status: &str,
    error: Option<&str>,
    goal: &str,
    turns: &[AgentTurn],
    usage: &Usage,
    compacted: usize,
    rounds: usize,
    wall_ms: u64,
    draft: &str,
) -> String {
    json!({
        "id": format!("engine_{}", now_ms()),
        "status": status,
        "goal": goal,
        "phases": phases_from_turns(turns),
        "turns": turns,
        "compacted": compacted,
        "todos": [],
        "usage": {
            "promptTokens": usage.prompt_tokens,
            "completionTokens": usage.completion_tokens,
            "reasoningTokens": usage.reasoning_tokens,
            "cachedTokens": usage.cached_tokens
        },
        "durationMs": wall_ms,
        "draft": draft,
        "rounds": rounds,
        "error": error
    })
    .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn message(role: &str, body: &str) -> ChatMessage {
        ChatMessage {
            role: role.into(),
            content: Some(body.into()),
            ..Default::default()
        }
    }

    #[test]
    fn context_compaction_shrinks_old_tool_outputs_first() {
        let mut messages = vec![
            ChatMessage::system("system"),
            ChatMessage::user("task"),
            ChatMessage::assistant(None, vec![ToolCall {
                id: "call_1".into(),
                kind: "function".into(),
                function: super::super::clients::ToolCallFunction {
                    name: "read_file".into(),
                    arguments: "{}".into(),
                },
            }]),
            ChatMessage::tool("call_1", "旧内容".repeat(4_000)),
            ChatMessage::assistant(None, vec![]),
            ChatMessage::tool("call_2", "最近内容"),
        ];
        let before = estimate_context_chars(&messages);
        let changed = compact_messages(&mut messages, before / 3);
        assert!(changed > 0, "compaction must trigger");
        assert!(estimate_context_chars(&messages) <= before / 3);
        assert_eq!(messages[0].role, "system");
        assert_eq!(messages[1].role, "user");
        // The newest tool observation stays intact.
        assert_eq!(messages.last().unwrap().content.as_deref(), Some("最近内容"));
    }

    #[test]
    fn context_compaction_is_noop_when_under_budget() {
        let mut messages = vec![ChatMessage::system("system"), ChatMessage::user("task")];
        assert_eq!(compact_messages(&mut messages, 10_000), 0);
        assert_eq!(messages.len(), 2);
    }

    #[test]
    fn phases_reflect_real_turns() {
        let turns = vec![
            AgentTurn { phase: "model".into(), ..Default::default() },
            AgentTurn { phase: "observe".into(), ..Default::default() },
            AgentTurn { phase: "model".into(), ..Default::default() },
        ];
        assert_eq!(phases_from_turns(&turns), vec!["idle", "model", "observe", "model"]);
    }

    #[test]
    fn tool_allowlist_covers_mcp_opt_in() {
        let allowed = vec!["read_file".to_string(), "mcp".to_string()];
        assert!(tool_allowed("read_file", Some(&allowed)));
        assert!(tool_allowed("mcp__demo__search", Some(&allowed)));
        assert!(!tool_allowed("bash", Some(&allowed)));
        assert!(tool_allowed("bash", None));
    }

    #[test]
    fn run_json_uses_real_compaction_and_phases() {
        let turns = vec![AgentTurn { phase: "model".into(), ..Default::default() }];
        let value: Value = serde_json::from_str(&build_run_json(
            "done",
            None,
            "task",
            &turns,
            &Usage::default(),
            2,
            3,
            1234,
            "draft",
        ))
        .unwrap();
        assert_eq!(value["compacted"], json!(2));
        assert_eq!(value["durationMs"], json!(1234));
        assert_eq!(value["phases"], json!(["idle", "model"]));
    }
}
