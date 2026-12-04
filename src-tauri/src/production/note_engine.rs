//! Single-shot note engine.
//!
//! ZCode's note runs used a general-purpose subagent: a short system prompt, the
//! full file tool set, native tool calls, and a note written to a file. This
//! module reproduces that process in the desktop process instead of parking a
//! task for a webview worker.
//!
//! One job = one task. There is no chat layer and no follow-up message; the
//! model may use as many turns and tools as the task needs. If the user wants a
//! different note, the job is rerun from scratch.

use std::path::{Component, Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tokio_util::sync::CancellationToken;

use super::Usage;
use super::clients::{
    self, AiConfig, ChatMessage, SearchConfig, ToolCall, ToolChatResult, ToolSpec,
};

/// The built-in ZCode `general-purpose` subagent prompt, read from
/// `~/.zcode/cli/agents/<sess>/agent_*/metadata.json` on 2026-11-19.
/// See `docs/ZCODE_ENGINE_SPEC.md` §2.2.
///
/// Kept close to the original on purpose: this is the base posture the engine
/// must preserve (short system prompt, full tool set, native tool calls, many
/// turns). Mode differences belong in the user-message brief, never here.
pub const AGENT_BASE: &str = "You are an agent for ZCode CLI. Given the user's message, you should use the tools available to complete the task. Complete the task fully—don't gold-plate, but don't leave it half-done. When you complete the task, respond with a concise report covering what was done and any key findings — the caller will relay this to the user, so it only needs the essentials.

Your strengths:
- Searching for code, configurations, and patterns across large codebases
- Analyzing multiple files to understand system architecture
- Investigating complex questions that require exploring many files
- Performing multi-step research tasks

Guidelines:
- For file searches: search broadly when you don't know where something lives. Use Read when you know the specific file path.
- For analysis: Start broad and narrow down. Use multiple search strategies if the first doesn't yield results.
- Be thorough: Check multiple locations, consider different naming conventions, look for related files.
- NEVER create files unless they're absolutely necessary for achieving your goal. ALWAYS prefer editing an existing file to creating a new one.
- NEVER proactively create documentation files (*.md) or README files. Only create documentation files if explicitly requested.";

/// Output contract shared by every mode. The base prompt's "do not create
/// files" rule is resolved here: note.md is this task's required deliverable.
const NOTE_OUTPUT_CONTRACT: &str = r#"## 任务产出
本次任务的交付物是工作区里的 note.md。这条产出规则优先于基座里“不要主动创建文件”的通用建议：note.md 是本任务明确要求的例外。用 write_file/edit_file 写它；完成前读回确认没有截断、没有未闭合的代码块。不要在对话里粘贴整篇笔记代替文件。

## 输出格式
笔记是 Markdown，你只负责可阅读的正文。不要自己写 ```html、SVG、CSS 或视觉卡片；需要对照时用 Markdown 表格，需要列举时用列表，代码示例用普通代码围栏。
配图由后续独立的视觉编辑读取这篇成稿后统一生成。你写进正文的装饰性 HTML 会被移除，而且会浪费回合，所以不要尝试控制配色、字号、卡片列数或页面宽度。
所有代码围栏都必须有结尾 ```，不能留下未闭合代码块。
"#;

const ENVIRONMENT_NOTE: &str = r#"## 本机环境
工具运行在本机 Windows。`bash` 实际调用 cmd.exe，不是 bash、PowerShell 或 Unix shell。
- 当前目录已经是工作区；不要 `cd` 到绝对路径，也不要假设存在 `/tmp`、`/dev/null`。
- 不要用 `pwd`、`ls`、`cat`、`grep`、`rm`、`sed`、`awk`、`python -c` 或 heredoc。
- 查看或搜索文件内容用 read_file 的 offset/limit；列目录用 list_dir；写和改用 write_file / edit_file。
- 只有文件工具确实不够时才用 bash；命令必须是 cmd.exe 能直接执行的写法。
"#;

const MAX_REPAIR_ROUNDS: usize = 2;

pub const DEFAULT_TASK: &str =
    "把素材写成一份可直接阅读的笔记，保存到 note.md。只使用素材里的信息，不编造数字、书名、链接。";

/// Analogy, story and concrete example are part of the argument, not
/// decoration. Keep this rule outside custom prompts so a brief that says
/// "only conclusions and sections" cannot erase the author's persuasive moves.
pub(crate) const MATERIAL_COVERAGE_PROMPT: &str = r#"## 素材覆盖
作者用来建立问题意识、支撑判断或帮助说服的类比、故事、具体例子，都属于论证本身，必须保留其核心内容：写清例子/类比的对象、它要说明的判断，以及它与正文的关系。不要因为不是“判断句小节”就把它当作背景、寒暄、装饰或广告删掉；真正的广告、赞助和节目安排才可以省略。不要只摘抽象结论，也不要把作者的原话/关键概念只丢在导语之外。

## 数字可读性
正文里的年份统一写成阿拉伯数字（例如 1991年），不要写“一九九一年”；这样更适合快速阅读和检索。逐字引用、书名/篇名里的原始数字保持原文。"#;

/// Machine-readable source list for the provenance agent. Kept out of the
/// visible note by using an HTML comment; the note itself stays human-first.
pub(crate) const CLAIMS_PROMPT: &str = r#"## 史源清单
若正文有可核史实，在 note.md 末尾追加一个 HTML 注释块：
<!-- yebian-claims
[{"quote":"正文原句","kind":"史载","work":"书名","section":"篇名/卷次","original":"史书原文","url":""}]
-->
规则：quote 必须逐字来自正文；只列史载/转述，判断不要列；最多 8 条。quote 里不要带“（转写如此）”这类编辑括注，换一句干净的正文。不要检索、不要补写素材里没有的书名或原文。史载是正文直接引用史书原文，work 和 original 都要有；转述是正文明确写出“某书/某文献记载”的概括，work 用正文写出的书名，original 留空；正文没有写出书名的，一律 kind:"待查"，work/original 留空。original 只能是史书原文，不能填素材的现代转述。没有史实就写 []。史源清单不要写新的史实。"#;

#[derive(Clone)]
pub struct NoteEngineOptions {
    /// Safety cap, not a shaper. The model decides when it is done.
    pub max_rounds: usize,
    /// `None` leaves the provider default (ZCode's request body omitted it).
    pub max_tokens: Option<u32>,
    /// `None` leaves the provider default (ZCode's request body omitted it).
    pub temperature: Option<f32>,
    /// Hard cost guard. This is a guardrail, not a writing rule.
    pub max_prompt_tokens: u64,
    /// Search provider used by the optional `search_web` tool. `None` hides the
    /// tool instead of showing one that always fails.
    pub search: Option<SearchConfig>,
    /// Opt-in MCP servers. `None` keeps the original six local tools.
    pub mcp: Option<std::sync::Arc<crate::mcp::McpSession>>,
}

impl Default for NoteEngineOptions {
    fn default() -> Self {
        Self {
            max_rounds: 100,
            max_tokens: None,
            temperature: None,
            max_prompt_tokens: 2_000_000,
            search: None,
            mcp: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct EngineTokenUsage {
    pub prompt_tokens: u64,
    pub completion_tokens: u64,
    pub reasoning_tokens: u64,
    pub cached_tokens: u64,
    pub cache_write_tokens: u64,
}

impl EngineTokenUsage {
    fn from_response(response: &ToolChatResult) -> Self {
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
pub struct NoteTurn {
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
    pub usage: Option<EngineTokenUsage>,
    #[serde(default)]
    pub model_ms: u64,
    #[serde(default)]
    pub tool_ms: u64,
    #[serde(default)]
    pub started_at: i64,
    #[serde(default)]
    pub ended_at: i64,
}

#[derive(Debug, Clone, Copy, Default)]
struct EngineUsage {
    prompt_tokens: u64,
    uncached_input_tokens: u64,
    completion_tokens: u64,
    cached_tokens: u64,
    cache_write_tokens: u64,
    reasoning_tokens: u64,
}

impl EngineUsage {
    fn add(&mut self, response: &ToolChatResult) {
        self.prompt_tokens += response.prompt_tokens;
        self.uncached_input_tokens += response.uncached_input_tokens;
        self.completion_tokens += response.completion_tokens;
        self.cached_tokens += response.cached_tokens;
        self.cache_write_tokens += response.cache_write_tokens;
        self.reasoning_tokens += response.reasoning_tokens;
    }

    fn to_usage(self) -> Usage {
        Usage {
            prompt_tokens: self.prompt_tokens,
            uncached_input_tokens: self.uncached_input_tokens,
            completion_tokens: self.completion_tokens,
            cached_tokens: self.cached_tokens,
            cache_write_tokens: self.cache_write_tokens,
            reasoning_tokens: self.reasoning_tokens,
            ..Usage::default()
        }
    }
}

pub struct NoteEngineResult {
    pub note: String,
    pub turns: Vec<NoteTurn>,
    pub usage: Usage,
    pub workspace: PathBuf,
    pub rounds: usize,
    pub run_json: String,
    pub note_source: String,
}

pub struct NoteEngineFailure {
    pub error: String,
    pub run_json: String,
    pub usage: Usage,
    pub draft: String,
}

pub struct NoteEngineHooks<'a> {
    pub log: &'a (dyn Fn(&str) + Send + Sync + 'a),
    pub turn: &'a (dyn Fn(&NoteTurn) + Send + Sync + 'a),
}

fn noop_log(_: &str) {}
fn noop_turn(_: &NoteTurn) {}

impl NoteEngineHooks<'static> {
    pub fn noop() -> Self {
        Self {
            log: &noop_log,
            turn: &noop_turn,
        }
    }
}

pub fn workspace(root: &Path, job_id: &str) -> PathBuf {
    let safe: String = job_id
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || ch == '_' || ch == '-' {
                ch
            } else {
                '_'
            }
        })
        .collect();
    root.join(".yebian")
        .join("runs")
        .join(safe)
        .join("note-engine")
}

fn prepare(workspace: &Path, material: &str) -> Result<(), String> {
    std::fs::create_dir_all(workspace).map_err(|error| format!("创建引擎工作区失败：{error}"))?;
    std::fs::write(workspace.join("material.md"), material.as_bytes())
        .map_err(|error| format!("写入素材失败：{error}"))?;
    let note = workspace.join("note.md");
    if note.exists() {
        std::fs::remove_file(&note).map_err(|error| format!("清理旧笔记失败：{error}"))?;
    }
    Ok(())
}

fn tool_specs(include_search: bool, mut extra: Vec<ToolSpec>) -> Vec<ToolSpec> {
    let mut tools = vec![
        ToolSpec {
            name: "read_file".into(),
            description: "读取工作区里的文本文件。offset/limit 按字符计数；文件上限 512 KB。".into(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "path": {"type": "string", "description": "工作区内的相对路径，例如 material.md"},
                    "offset": {"type": "integer", "minimum": 0},
                    "limit": {"type": "integer", "minimum": 1}
                },
                "required": ["path"]
            }),
        },
        ToolSpec {
            name: "write_file".into(),
            description: "写入工作区里的文本文件（新建或覆盖）。写最终笔记用 note.md。".into(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "path": {"type": "string"},
                    "content": {"type": "string"}
                },
                "required": ["path", "content"]
            }),
        },
        ToolSpec {
            name: "edit_file".into(),
            description: "按唯一片段替换工作区文件的内容；old 必须在文件里恰好出现一次。".into(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "path": {"type": "string"},
                    "old": {"type": "string"},
                    "new": {"type": "string"}
                },
                "required": ["path", "old", "new"]
            }),
        },
        ToolSpec {
            name: "list_dir".into(),
            description: "列出工作区某个目录的条目。".into(),
            parameters: json!({
                "type": "object",
                "properties": {"path": {"type": "string"}},
                "required": []
            }),
        },
        ToolSpec {
            name: "bash".into(),
            description: if cfg!(windows) {
                "在本机 Windows 的 cmd.exe 中执行一条命令，返回 exit code、stdout 和 stderr。当前目录就是工作区。不要用 pwd/ls/cat/grep/rm、/tmp、heredoc 或 python -c；查内容优先 read_file，列目录优先 list_dir。"
            } else {
                "在工作区执行一条命令，返回 exit code、stdout 和 stderr。用它可以查找文件、跑脚本或做文本处理。"
            }
            .into(),
            parameters: json!({
                "type": "object",
                "properties": {"command": {"type": "string", "description": "要执行的命令"}},
                "required": ["command"]
            }),
        },
        ToolSpec {
            name: "fetch_url".into(),
            description: "抓取一个公开网页的文本内容，返回 HTTP 状态和正文（截断）。只用于只读检索。".into(),
            parameters: json!({
                "type": "object",
                "properties": {"url": {"type": "string"}},
                "required": ["url"]
            }),
        },
    ];
    if include_search {
        tools.push(ToolSpec {
            name: "search_web".into(),
            description:
                "联网检索公开网页，返回标题、URL 和摘要。用于核实事实或补充资料；引用时保留 URL。"
                    .into(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "query": {"type": "string", "description": "检索词"},
                    "max": {"type": "integer", "minimum": 1, "maximum": 10}
                },
                "required": ["query"]
            }),
        });
    }
    tools.append(&mut extra);
    tools
}

fn text_arg(args: &Value, key: &str) -> String {
    args.get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string()
}

fn int_arg(args: &Value, key: &str) -> Option<usize> {
    args.get(key)
        .and_then(Value::as_u64)
        .map(|value| value as usize)
}

fn resolve_path(root: &Path, input: &str) -> Result<PathBuf, String> {
    let trimmed = input.trim();
    let relative = if trimmed.is_empty() {
        PathBuf::new()
    } else {
        Path::new(trimmed).to_path_buf()
    };
    for component in relative.components() {
        match component {
            Component::Normal(_) | Component::CurDir => {}
            _ => return Err("只允许工作区内的相对路径，不能使用绝对路径或 ..".into()),
        }
    }
    Ok(root.join(relative))
}

fn tool_read_file(root: &Path, args: &Value) -> String {
    let path = text_arg(args, "path");
    if path.is_empty() {
        return "缺少 path".into();
    }
    let resolved = match resolve_path(root, &path) {
        Ok(value) => value,
        Err(error) => return error,
    };
    let bytes = match std::fs::read(&resolved) {
        Ok(value) => value,
        Err(error) => return format!("读取失败：{error}"),
    };
    if bytes.len() > 512 * 1024 {
        return format!("文件 {} B，超过 512 KB", bytes.len());
    }
    let text = String::from_utf8_lossy(&bytes).to_string();
    let total = text.chars().count();
    let offset = int_arg(args, "offset").unwrap_or(0).min(total);
    let limit = int_arg(args, "limit").unwrap_or(12_000).clamp(500, 40_000);
    let slice: String = text.chars().skip(offset).take(limit).collect();
    let end = offset + slice.chars().count();
    let suffix = if end < total {
        format!("\n…（{end}/{total}，继续用 offset={end} 读）")
    } else {
        String::new()
    };
    format!("{} · {} B\n{}{}", path, bytes.len(), slice, suffix)
}

fn tool_write_file(root: &Path, args: &Value) -> String {
    let path = text_arg(args, "path");
    if path.is_empty() {
        return "缺少 path".into();
    }
    let content = text_arg(args, "content");
    let resolved = match resolve_path(root, &path) {
        Ok(value) => value,
        Err(error) => return error,
    };
    if let Some(parent) = resolved.parent() {
        if let Err(error) = std::fs::create_dir_all(parent) {
            return format!("创建目录失败：{error}");
        }
    }
    let base = match std::fs::write(&resolved, content.as_bytes()) {
        Ok(()) => format!("已写 {}（{} B）", path, content.len()),
        Err(error) => format!("写入失败：{error}"),
    };
    base
}

fn tool_edit_file(root: &Path, args: &Value) -> String {
    let path = text_arg(args, "path");
    let old = text_arg(args, "old");
    let new = text_arg(args, "new");
    if path.is_empty() || old.is_empty() {
        return "参数不完整：需要 path 和 old".into();
    }
    let resolved = match resolve_path(root, &path) {
        Ok(value) => value,
        Err(error) => return error,
    };
    let text = match std::fs::read_to_string(&resolved) {
        Ok(value) => value,
        Err(error) => return format!("读取失败：{error}"),
    };
    let count = text.matches(&old).count();
    if count != 1 {
        return format!("old 在文件里出现 {count} 次，必须恰好 1 次");
    }
    let next = text.replacen(&old, &new, 1);
    let base = match std::fs::write(&resolved, next.as_bytes()) {
        Ok(()) => format!("已改 {}（{} B）", path, next.len()),
        Err(error) => format!("写入失败：{error}"),
    };
    base
}

fn tool_list_dir(root: &Path, args: &Value) -> String {
    let path = text_arg(args, "path");
    let resolved = match resolve_path(root, &path) {
        Ok(value) => value,
        Err(error) => return error,
    };
    let entries = match std::fs::read_dir(&resolved) {
        Ok(value) => value,
        Err(error) => return format!("列目录失败：{error}"),
    };
    let mut items = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        let meta = entry.metadata();
        let label = match meta {
            Ok(meta) if meta.is_dir() => "[d]".to_string(),
            Ok(meta) => format!("[{}B]", meta.len()),
            Err(_) => "[?]".to_string(),
        };
        items.push(format!("{label} {name}"));
    }
    items.sort();
    if items.len() > 200 {
        items.truncate(200);
        items.push("…（超过 200 条，已截断）".into());
    }
    let shown = if path.trim().is_empty() {
        ".".to_string()
    } else {
        path
    };
    format!("{}\n{}", shown, items.join("\n"))
}

fn decode_process_output(bytes: &[u8]) -> String {
    if bytes.is_empty() {
        return String::new();
    }
    if let Some(rest) = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]) {
        return String::from_utf8_lossy(rest).into_owned();
    }
    if let Some(rest) = bytes.strip_prefix(&[0xFF, 0xFE]) {
        let (text, _, _) = encoding_rs::UTF_16LE.decode(rest);
        return text.into_owned();
    }
    if let Some(rest) = bytes.strip_prefix(&[0xFE, 0xFF]) {
        let (text, _, _) = encoding_rs::UTF_16BE.decode(rest);
        return text.into_owned();
    }
    // Windows 中文环境的 cmd/Python 错误输出通常是 GBK/CP936，不是 UTF-8。
    // 先按 UTF-8 解，失败再退到 GB18030（GBK 的超集），避免整段变成“���”。
    match std::str::from_utf8(bytes) {
        Ok(text) => text.to_string(),
        Err(_) => {
            let (text, _, _) = encoding_rs::GB18030.decode(bytes);
            text.into_owned()
        }
    }
}

fn tool_bash(root: &Path, args: &Value) -> String {
    let command = text_arg(args, "command");
    if command.trim().is_empty() {
        return "缺少 command".into();
    }
    #[cfg(windows)]
    let mut process = {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let mut cmd = Command::new("cmd");
        cmd.args(["/C", &command]);
        cmd.creation_flags(CREATE_NO_WINDOW);
        cmd
    };
    #[cfg(not(windows))]
    let mut process = {
        let mut cmd = Command::new("sh");
        cmd.args(["-c", &command]);
        cmd
    };
    let output = match process.current_dir(root).output() {
        Ok(value) => value,
        Err(error) => return format!("命令启动失败：{error}"),
    };
    let mut text = decode_process_output(&output.stdout);
    if !output.stderr.is_empty() {
        if !text.is_empty() {
            text.push('\n');
        }
        text.push_str(&decode_process_output(&output.stderr));
    }
    let code = output
        .status
        .code()
        .map(|value| value.to_string())
        .unwrap_or_else(|| "?".into());
    let clipped: String = text.chars().take(20_000).collect();
    format!(
        "exit {code}
{clipped}"
    )
}

async fn tool_fetch_url(args: &Value) -> String {
    let url = text_arg(args, "url");
    if !url.starts_with("http://") && !url.starts_with("https://") {
        return "url 必须以 http:// 或 https:// 开头".into();
    }
    let client = match reqwest::Client::builder()
        .timeout(Duration::from_secs(20))
        .build()
    {
        Ok(value) => value,
        Err(error) => return format!("HTTP 客户端失败：{error}"),
    };
    let response = match client
        .get(&url)
        .header("User-Agent", "Mozilla/5.0 (compatible; yebian-notes/0.1)")
        .send()
        .await
    {
        Ok(value) => value,
        Err(error) => return format!("抓取失败：{error}"),
    };
    let status = response.status();
    let text = match response.text().await {
        Ok(value) => value,
        Err(error) => return format!("读取网页失败：{error}"),
    };
    let clipped: String = text.chars().take(20_000).collect();
    format!(
        "{status}
{clipped}"
    )
}

fn execute_tool(root: &Path, call: &ToolCall) -> (String, Option<Value>) {
    let args = serde_json::from_str::<Value>(&call.function.arguments).ok();
    let Some(args) = args else {
        return ("工具参数不是合法 JSON".into(), None);
    };
    let observation = match call.function.name.as_str() {
        "read_file" => tool_read_file(root, &args),
        "write_file" => tool_write_file(root, &args),
        "edit_file" => tool_edit_file(root, &args),
        "list_dir" => tool_list_dir(root, &args),
        "bash" => tool_bash(root, &args),
        other => format!("未知工具：{other}"),
    };
    (observation, Some(args))
}

async fn execute_tool_async(
    root: &Path,
    call: &ToolCall,
    search: Option<&SearchConfig>,
    mcp: Option<&crate::mcp::McpSession>,
    token: &CancellationToken,
) -> (String, Option<Value>) {
    if call.function.name.starts_with("mcp__") {
        let args = serde_json::from_str::<Value>(&call.function.arguments).ok();
        let Some(args) = args else {
            return ("工具参数不是合法 JSON".into(), None);
        };
        let Some(session) = mcp else {
            return ("没有可用的 MCP server".into(), Some(args));
        };
        return (
            session.call(&call.function.name, args.clone(), token).await,
            Some(args),
        );
    }
    if call.function.name == "fetch_url" {
        let args = serde_json::from_str::<Value>(&call.function.arguments).ok();
        let Some(args) = args else {
            return ("工具参数不是合法 JSON".into(), None);
        };
        let observation = tool_fetch_url(&args).await;
        return (observation, Some(args));
    }
    if call.function.name != "search_web" {
        return execute_tool(root, call);
    }
    let args = serde_json::from_str::<Value>(&call.function.arguments).ok();
    let Some(args) = args else {
        return ("工具参数不是合法 JSON".into(), None);
    };
    let Some(config) = search else {
        return (
            "没有配置联网检索 Key；只抓取素材里的链接。".into(),
            Some(args),
        );
    };
    let query = text_arg(&args, "query");
    if query.trim().is_empty() {
        return ("缺少 query".into(), Some(args));
    }
    let max = int_arg(&args, "max").unwrap_or(5).clamp(1, 10) as u32;
    match clients::search(config, query.trim(), max, token).await {
        Ok(hits) if hits.is_empty() => ("没有检索到结果".into(), Some(args)),
        Ok(hits) => {
            let mut out = String::new();
            for (index, hit) in hits.iter().enumerate() {
                out.push_str(&format!(
                    "{}. {}\n{}\n{}\n",
                    index + 1,
                    hit.title.trim(),
                    hit.url.trim(),
                    hit.content.trim().chars().take(500).collect::<String>()
                ));
            }
            (out, Some(args))
        }
        Err(error) => (format!("检索失败：{error}"), Some(args)),
    }
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as i64)
        .unwrap_or(0)
}

fn build_run_json(
    status: &str,
    error: Option<&str>,
    task: &str,
    turns: &[NoteTurn],
    usage: &EngineUsage,
    draft: &str,
    started_at: i64,
    rounds: usize,
) -> String {
    let phases = if status == "done" {
        vec!["idle", "model", "done"]
    } else {
        vec!["idle", "model", "failed"]
    };
    json!({
        "id": format!("engine_{started_at}"),
        "status": status,
        "goal": task,
        "phases": phases,
        "turns": turns,
        "compacted": 0,
        "todos": [],
        "startedAt": started_at,
        "endedAt": now_ms(),
        "usage": {
            "promptTokens": usage.prompt_tokens,
            "completionTokens": usage.completion_tokens,
            "reasoningTokens": usage.reasoning_tokens
        },
        "draft": draft,
        "rounds": rounds,
        "error": error,
    })
    .to_string()
}

fn failure(
    message: impl Into<String>,
    task: &str,
    turns: &[NoteTurn],
    usage: &EngineUsage,
    draft: &str,
    started_at: i64,
    rounds: usize,
) -> NoteEngineFailure {
    let error = message.into();
    NoteEngineFailure {
        error: error.clone(),
        run_json: build_run_json(
            "failed",
            Some(&error),
            task,
            turns,
            usage,
            draft,
            started_at,
            rounds,
        ),
        usage: usage.to_usage(),
        draft: draft.to_string(),
    }
}

/// The system prompt is the same for every mode. Only the user-message task
/// changes, so a mode can never replace the ZCode agent posture.
fn system_prompt() -> String {
    format!("{AGENT_BASE}\n\n{NOTE_OUTPUT_CONTRACT}\n\n{ENVIRONMENT_NOTE}")
}

pub async fn run(
    ai: &AiConfig,
    root: &Path,
    job_id: &str,
    title: &str,
    material: &str,
    task: Option<&str>,
    options: &NoteEngineOptions,
    hooks: &NoteEngineHooks<'_>,
    token: &CancellationToken,
) -> Result<NoteEngineResult, NoteEngineFailure> {
    let started_at = now_ms();
    let task = task.unwrap_or(DEFAULT_TASK).to_string();
    let workspace = workspace(root, job_id);
    if let Err(error) = prepare(&workspace, material) {
        return Err(failure(
            error,
            &task,
            &[],
            &EngineUsage::default(),
            "",
            started_at,
            0,
        ));
    }
    let system = system_prompt();
    let user = format!(
        "{task}\n\n工作区：{}\n素材文件：material.md\n输出文件：note.md",
        workspace.display()
    );
    let mut messages = vec![ChatMessage::system(system), ChatMessage::user(user)];
    let mcp_tools = options
        .mcp
        .as_ref()
        .map(|session| session.tool_specs())
        .unwrap_or_default();
    let tools = tool_specs(options.search.is_some(), mcp_tools);
    let mut turns: Vec<NoteTurn> = Vec::new();
    let mut total = EngineUsage::default();
    let mut last_content = String::new();
    let mut rounds = 0usize;
    let mut repairs = 0usize;
    let mut finished = false;
    let mut final_note: Option<String> = None;

    for round in 0..options.max_rounds {
        if token.is_cancelled() {
            return Err(failure(
                "已取消",
                &task,
                &turns,
                &total,
                &last_content,
                started_at,
                rounds,
            ));
        }
        rounds = round + 1;
        (hooks.log)(&format!("引擎第 {} 回合：请求模型", rounds));
        let model_start = Instant::now();
        let turn_started = now_ms();
        let response = match clients::chat_tools(
            ai,
            &messages,
            &tools,
            options.temperature,
            options.max_tokens,
            token,
        )
        .await
        {
            Ok(value) => value,
            Err(error) => {
                return Err(failure(
                    format!("第 {} 回合模型失败：{error}", rounds),
                    &task,
                    &turns,
                    &total,
                    &last_content,
                    started_at,
                    rounds,
                ));
            }
        };
        let model_ms = model_start.elapsed().as_millis() as u64;
        total.add(&response);
        if total.prompt_tokens > options.max_prompt_tokens {
            return Err(failure(
                format!(
                    "token 预算耗尽：{} / {}",
                    total.prompt_tokens, options.max_prompt_tokens
                ),
                &task,
                &turns,
                &total,
                &last_content,
                started_at,
                rounds,
            ));
        }
        let turn_usage = EngineTokenUsage::from_response(&response);
        if !response.content.is_empty() {
            last_content = response.content.clone();
        }
        let model_turn = NoteTurn {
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
            let candidate = std::fs::read_to_string(workspace.join("note.md"))
                .ok()
                .filter(|text| !text.trim().is_empty())
                .or_else(|| {
                    if response.content.trim().starts_with("# ") {
                        Some(response.content.clone())
                    } else {
                        None
                    }
                });
            let Some(candidate) = candidate else {
                if repairs < MAX_REPAIR_ROUNDS {
                    repairs += 1;
                    (hooks.log)(&format!(
                        "产出校验未通过：没有写出 note.md；请求模型修复（{repairs}/{MAX_REPAIR_ROUNDS}）"
                    ));
                    if !response.content.trim().is_empty() {
                        messages.push(ChatMessage::assistant(
                            Some(response.content.clone()),
                            Vec::new(),
                        ));
                    }
                    messages.push(ChatMessage::user(repair_prompt(
                        "工作区里没有可入库的 note.md。用 write_file 写出完整笔记。",
                    )));
                    continue;
                }
                return Err(failure(
                    "模型没有写出 note.md",
                    &task,
                    &turns,
                    &total,
                    &last_content,
                    started_at,
                    rounds,
                ));
            };
            let candidate = normalize_year_numerals(&candidate);
            let candidate = strip_empty_claims(candidate);
            if let Err(error) = validate_note(&candidate) {
                if repairs < MAX_REPAIR_ROUNDS {
                    repairs += 1;
                    (hooks.log)(&format!(
                        "产出校验未通过：{error} 请求模型修复（{repairs}/{MAX_REPAIR_ROUNDS}）"
                    ));
                    if !response.content.trim().is_empty() {
                        messages.push(ChatMessage::assistant(
                            Some(response.content.clone()),
                            Vec::new(),
                        ));
                    }
                    messages.push(ChatMessage::user(repair_prompt(&error)));
                    continue;
                }
                return Err(failure(
                    format!("{error}（已尝试 {repairs} 次自动修复）"),
                    &task,
                    &turns,
                    &total,
                    &last_content,
                    started_at,
                    rounds,
                ));
            }
            final_note = Some(candidate);
            finished = true;
            break;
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
        for call in calls {
            if token.is_cancelled() {
                return Err(failure(
                    "已取消",
                    &task,
                    &turns,
                    &total,
                    &last_content,
                    started_at,
                    rounds,
                ));
            }
            let tool_start = Instant::now();
            let turn_started = now_ms();
            let (observation, args) = execute_tool_async(
                &workspace,
                &call,
                options.search.as_ref(),
                options.mcp.as_deref(),
                token,
            )
            .await;
            let tool_ms = tool_start.elapsed().as_millis() as u64;
            if token.is_cancelled() {
                return Err(failure(
                    "已取消",
                    &task,
                    &turns,
                    &total,
                    &last_content,
                    started_at,
                    rounds,
                ));
            }
            messages.push(ChatMessage::tool(call.id.clone(), observation.clone()));
            let tool_turn = NoteTurn {
                index: turns.len(),
                phase: "observe".into(),
                tool: Some(call.function.name.clone()),
                args,
                observation: observation.clone(),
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
        }
    }

    if !finished {
        return Err(failure(
            format!("达到最大回合 {}，模型没有结束", options.max_rounds),
            &task,
            &turns,
            &total,
            &last_content,
            started_at,
            rounds,
        ));
    }

    let (note, note_source) = if let Some(note) = final_note {
        (note, "note.md".to_string())
    } else {
        match std::fs::read_to_string(workspace.join("note.md")) {
            Ok(text) if !text.trim().is_empty() => (text, "note.md".to_string()),
            _ if last_content.trim().starts_with("# ") => {
                (last_content.clone(), "final-content".to_string())
            }
            _ => {
                return Err(failure(
                    "模型没有写出 note.md",
                    &task,
                    &turns,
                    &total,
                    &last_content,
                    started_at,
                    rounds,
                ));
            }
        }
    };
    let note = normalize_year_numerals(&note);
    if note.matches("```").count() % 2 != 0 {
        return Err(failure(
            "模型输出的 Markdown 代码块未闭合；已拒绝入库，请重试",
            &task,
            &turns,
            &total,
            &last_content,
            started_at,
            rounds,
        ));
    }
    let usage = total.to_usage();
    let run_json = build_run_json(
        "done", None, &task, &turns, &total, &note, started_at, rounds,
    );
    Ok(NoteEngineResult {
        note,
        turns,
        usage,
        workspace,
        rounds,
        run_json,
        note_source,
    })
}

fn validate_note(note: &str) -> Result<(), String> {
    if note.matches("```").count() % 2 != 0 {
        return Err("note.md 里的 Markdown 代码块没有闭合：``` 的数量是奇数".into());
    }
    Ok(())
}

fn strip_empty_claims(note: String) -> String {
    const MARKER: &str = "<!-- yebian-claims";
    let Some(start) = note.find(MARKER) else {
        return note;
    };
    let Some(offset) = note[start..].find("-->") else {
        return note;
    };
    let end = start + offset + 3;
    let body = note[start + MARKER.len()..start + offset].trim();
    if !body.is_empty() && body != "[]" {
        return note;
    }
    let before = note[..start].trim_end();
    let after = note[end..].trim_start();
    if after.is_empty() {
        format!("{before}\n")
    } else {
        format!("{before}\n\n{after}")
    }
}

fn repair_prompt(error: &str) -> String {
    format!(
        "你刚写出的 note.md 没通过产出校验：{error}\n\
         请只修这个问题，不要重写整篇：\n\
         - 先 read_file 读取 note.md，定位问题。\n\
         - 用 edit_file 做最小修改。\n\
         - 如果是代码块未闭合，把单独一行 ``` 补在对应 HTML 块的结束标签之后。\n\
         - 修完直接结束，不要解释。"
    )
}

fn year_digit(ch: char) -> Option<char> {
    Some(match ch {
        '零' | '〇' | '○' => '0',
        '一' => '1',
        '二' => '2',
        '三' => '3',
        '四' => '4',
        '五' => '5',
        '六' => '6',
        '七' => '7',
        '八' => '8',
        '九' => '9',
        _ => return None,
    })
}

/// Notes are prose, not a transcript. Years read much faster in Arabic
/// numerals, but the machine-readable claims block must stay verbatim so its
/// quotes can still be checked against the source.
fn normalize_year_numerals(text: &str) -> String {
    let marker = "<!-- yebian-claims";
    let split = text.find(marker).unwrap_or(text.len());
    let mut out = String::with_capacity(text.len());
    let chars: Vec<char> = text[..split].chars().collect();
    let mut i = 0usize;
    while i < chars.len() {
        if i + 4 < chars.len()
            && chars[i + 4] == '年'
            && chars[i..i + 4].iter().all(|ch| year_digit(*ch).is_some())
        {
            for ch in &chars[i..i + 4] {
                out.push(year_digit(*ch).unwrap());
            }
            out.push('年');
            i += 5;
        } else {
            out.push(chars[i]);
            i += 1;
        }
    }
    out.push_str(&text[split..]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_chinese_years_but_keeps_claims_verbatim() {
        let input =
            "一九九一年，二〇二五年。\n<!-- yebian-claims\n[{\"quote\":\"一九九一年\"}]\n-->";
        let output = normalize_year_numerals(input);
        assert!(output.contains("1991年，2025年"));
        assert!(output.contains("\"quote\":\"一九九一年\""));
    }

    fn temp_workspace(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("yebian-note-engine-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("workspace");
        dir
    }

    fn call(name: &str, args: Value) -> ToolCall {
        ToolCall {
            id: format!("call_{name}"),
            kind: "function".into(),
            function: clients::ToolCallFunction {
                name: name.into(),
                arguments: args.to_string(),
            },
        }
    }

    #[test]
    fn file_tools_stay_inside_the_workspace() {
        let root = temp_workspace("files");
        let (observation, _) = execute_tool(
            &root,
            &call(
                "write_file",
                json!({"path": "note.md", "content": "# 标题\n\n正文"}),
            ),
        );
        assert!(observation.contains("已写 note.md"), "{observation}");
        let (observation, _) = execute_tool(&root, &call("read_file", json!({"path": "note.md"})));
        assert!(observation.contains("# 标题"), "{observation}");
        let (observation, _) = execute_tool(
            &root,
            &call(
                "edit_file",
                json!({"path": "note.md", "old": "正文", "new": "新正文"}),
            ),
        );
        assert!(observation.contains("已改 note.md"), "{observation}");
        let (observation, _) = execute_tool(&root, &call("list_dir", json!({"path": ""})));
        assert!(observation.contains("note.md"), "{observation}");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn rejects_absolute_and_parent_paths() {
        let root = temp_workspace("escape");
        assert!(resolve_path(&root, "../outside.md").is_err());
        assert!(resolve_path(&root, "C:\\Windows\\win.ini").is_err());
        assert!(resolve_path(&root, "sub/note.md").is_ok());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn edit_requires_a_single_occurrence() {
        let root = temp_workspace("edit");
        std::fs::write(root.join("note.md"), "同名 同名").expect("write");
        let (observation, _) = execute_tool(
            &root,
            &call(
                "edit_file",
                json!({"path": "note.md", "old": "同名", "new": "新名"}),
            ),
        );
        assert!(observation.contains("出现 2 次"), "{observation}");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn bash_runs_inside_the_workspace() {
        let root = temp_workspace("bash");
        let (observation, _) =
            execute_tool(&root, &call("bash", json!({"command": "echo note-engine"})));
        assert!(observation.contains("note-engine"), "{observation}");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn bash_output_decodes_windows_gbk_and_utf8() {
        let (gbk, _, _) = encoding_rs::GBK.encode("无法读取文件：权限不足");
        assert_eq!(decode_process_output(&gbk), "无法读取文件：权限不足");
        assert_eq!(decode_process_output("正常 UTF-8".as_bytes()), "正常 UTF-8");
        let mut with_bom = vec![0xFF, 0xFE];
        with_bom.extend(
            "PowerShell 错误"
                .encode_utf16()
                .flat_map(|unit| unit.to_le_bytes()),
        );
        assert_eq!(decode_process_output(&with_bom), "PowerShell 错误");
    }

    #[cfg(windows)]
    #[test]
    fn bash_tool_decodes_cp936_output() {
        let root = temp_workspace("bash-gbk");
        let (observation, _) = execute_tool(
            &root,
            &call("bash", json!({"command": "chcp 936 >nul & echo 错误码"})),
        );
        assert!(observation.contains("错误码"), "{observation}");
        assert!(!observation.contains('\u{FFFD}'), "{observation}");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn turn_json_uses_the_frontend_field_names() {
        let turn = NoteTurn {
            index: 0,
            phase: "model".into(),
            model_ms: 12,
            tool_ms: 3,
            started_at: 1,
            ended_at: 2,
            ..Default::default()
        };
        let value = serde_json::to_value(&turn).expect("json");
        assert_eq!(value["modelMs"], 12);
        assert_eq!(value["toolMs"], 3);
        assert_eq!(value["startedAt"], 1);
    }

    #[test]
    fn system_prompt_is_the_shared_agent_base() {
        let system = system_prompt();
        assert!(system.starts_with(AGENT_BASE));
        assert!(system.contains("本次任务的交付物是工作区里的 note.md"));
        assert!(!system.contains("技术笔记"));
        assert!(!system.contains("素材覆盖"));
        assert!(!system.contains("yebian-claims"));
        assert!(system.contains("不要自己写"));
        assert!(!system.contains("575px"));
    }

    #[test]
    fn default_tool_set_is_complete() {
        let tools = tool_specs(false, Vec::new());
        let names: Vec<&str> = tools.iter().map(|tool| tool.name.as_str()).collect();
        for expected in [
            "read_file",
            "write_file",
            "edit_file",
            "list_dir",
            "bash",
            "fetch_url",
        ] {
            assert!(names.contains(&expected), "missing {expected}");
        }
        assert!(!names.contains(&"search_web"));
        let with_search = tool_specs(true, Vec::new());
        assert!(with_search.iter().any(|tool| tool.name == "search_web"));
    }

    #[test]
    fn note_validation_catches_unclosed_fences() {
        assert!(validate_note("# 标题\n\n```html\n<div>ok</div>\n").is_err());
        assert!(validate_note("# 标题\n\n```html\n<div>ok</div>\n```\n").is_ok());
        assert!(validate_note("# 标题\n\n正文\n").is_ok());
        assert!(repair_prompt("代码块没闭合").contains("edit_file"));
    }

    #[test]
    fn empty_claims_block_is_removed_but_real_claims_stay() {
        let empty = strip_empty_claims("# 标题\n\n正文\n\n<!-- yebian-claims\n[]\n-->\n".into());
        assert_eq!(empty, "# 标题\n\n正文\n");

        let real = "# 标题\n\n正文\n\n<!-- yebian-claims\n[{\"quote\":\"正文\"}]\n-->\n";
        assert_eq!(strip_empty_claims(real.into()), real);

        let blank = strip_empty_claims("# 标题\n\n正文\n\n<!-- yebian-claims\n\n-->\n".into());
        assert_eq!(blank, "# 标题\n\n正文\n");
    }
}
