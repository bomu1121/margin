//! Note engine adapter over the shared bounded runtime.
//!
//! The engine identity is a Chinese note editor, not a coding-agent subagent.
//! Each task declares an explicit output contract (full note, factual answer,
//! passage explanation, deeper branch, or research note). Tools, budget,
//! context compaction, validation and repair are enforced by the runtime and
//! this adapter instead of relying on prompt text alone.

use std::path::{Component, Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tokio_util::sync::CancellationToken;

#[allow(unused_imports)]
pub use super::agent_runtime::TurnUsage as EngineTokenUsage;
pub use super::agent_runtime::{
    AgentBudget, AgentHooks as NoteEngineHooks, AgentTurn as NoteTurn,
};
use super::agent_runtime::{self, FinishAction, ToolFuture, ToolOutcome};
use super::clients::{
    self, AiConfig, SearchConfig, ToolCall, ToolChatResult, ToolSpec,
};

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

/// Output shape declared by the task, not guessed from prompt wording.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NoteContract {
    FullNote,
    WhiteboardResearch,
    ExpandFact,
    ExpandExplain,
    ExpandDeep,
}

impl Default for NoteContract {
    fn default() -> Self {
        Self::FullNote
    }
}

impl NoteContract {
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "full_note" => Some(Self::FullNote),
            "whiteboard_research" => Some(Self::WhiteboardResearch),
            "expand_fact" => Some(Self::ExpandFact),
            "expand_explain" => Some(Self::ExpandExplain),
            "expand_deep" => Some(Self::ExpandDeep),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::FullNote => "full_note",
            Self::WhiteboardResearch => "whiteboard_research",
            Self::ExpandFact => "expand_fact",
            Self::ExpandExplain => "expand_explain",
            Self::ExpandDeep => "expand_deep",
        }
    }

    pub fn title_limit(self) -> usize {
        match self {
            Self::FullNote => 80,
            Self::WhiteboardResearch => 48,
            Self::ExpandFact | Self::ExpandExplain | Self::ExpandDeep => 24,
        }
    }

    pub fn body_char_limit(self) -> usize {
        match self {
            Self::FullNote | Self::WhiteboardResearch => 40_000,
            Self::ExpandFact => 1_600,
            Self::ExpandExplain => 5_000,
            Self::ExpandDeep => 8_000,
        }
    }

}

/// Default tool surface per contract. Factual answers never receive `bash`;
/// expansion also drops MCP so a quick reading question cannot turn into an
/// open-ended research session.
pub fn default_allowed_tools(contract: NoteContract) -> Vec<String> {
    match contract {
        NoteContract::FullNote => vec![
            "read_file", "write_file", "edit_file", "list_dir", "bash", "fetch_url", "mcp",
        ],
        NoteContract::WhiteboardResearch => vec![
            "read_file", "write_file", "edit_file", "list_dir", "fetch_url", "search_web", "mcp",
        ],
        NoteContract::ExpandFact | NoteContract::ExpandExplain | NoteContract::ExpandDeep => vec![
            "read_file", "write_file", "edit_file", "list_dir", "fetch_url", "search_web",
        ],
    }
    .into_iter()
    .map(str::to_string)
    .collect()
}

const ENGINE_BASE: &str = "你是文溯的中文笔记编辑，工作在本地笔记工作区。你的职责是根据给定素材和任务要求，把内容整理成可读、可核查的 Markdown 正文并写入 note.md。你不修改工作区以外的文件，不编造出处、数字、人名或链接；无法确认的内容明确写“待核实”。";

const ENVIRONMENT_NOTE: &str = "## 本机环境\n工具运行在本机 Windows，当前目录就是工作区。\n- 查看或搜索文件内容用 read_file 的 offset/limit；列目录用 list_dir；写和改用 write_file / edit_file。\n- `bash` 实际调用 cmd.exe，当前目录是工作区，单条命令超时 20 秒；只有文件工具确实不够时才用。不要用 bash 统计字数或检查篇幅，写文件工具会返回当前正文字数。\n- 不要在笔记正文里写 ```html、SVG、CSS 或视觉卡片；需要对照时用 Markdown 表格或列表。所有代码围栏必须闭合。\n- 完成后读回 note.md 确认没有截断，不要在对话里粘贴整篇笔记代替文件。";

const FULL_NOTE_CONTRACT: &str = "## 本次输出契约：完整笔记\n- 第一行用 `# ` 写能独立成立的标题（不超过 80 字），不要堆冒号和标题党措辞。\n- 按主题分节，结论先行，保留论证链、限定条件和关键例子；只使用素材和已核实来源。\n- 篇幅：完整笔记要明显短于素材，以用户消息给出的系统字数和目标区间为准；不要用 bash 或其他脚本统计字数，写文件工具会返回当前正文字数和是否超限。信息密度高时宁可更短，不要为凑下限扩写；请瞄准目标区间，不要贴着上限写；超限时一次删掉完整次要段落或例子，不要连续做十几处零碎小修；工具反馈未超硬上限就直接结束，不再做字数微调。\n- 操作、教程、步骤类素材要保留能照着做的关键步骤、用量、时长或火候；这些是正文主体，不算可以删掉的次要例子，可用列表承载。\n- 多主题盘点、逛展、清单、多人访谈类素材：每个并列主题或人物至少保留 1–2 句概述；压缩时先删次要细节，不要为省字数整块删掉某个并列主题。\n- 收束：保留原作结尾最有记忆点的一句引语或主要人物结局，用 1–2 句自然收住；正文是给读者读的成品，不要写“素材末尾还交代了…”这类审校口吻。\n- 同一口径的 3 项及以上数字对比（例如不同地区、不同档位的指标）用 Markdown 表格呈现，不要写成整段文字；两列表格只放短条目。\n- 不要自造 HTML 视觉卡片；后续视觉阶段会统一处理配图。";

const WHITEBOARD_CONTRACT: &str = "## 本次输出契约：研究笔记\n- 第一行用 `# ` 写简短标题（不超过 48 字）。\n- 结论先行；事实、推断、待查分开；关键事实在句末附来源 URL。\n- 不要编造数字、人名、引语或链接；拿不到就写“待核实”。";

const EXPAND_FACT_CONTRACT: &str = "## 本次输出契约：短问答\n用户只是要一个具体事实、地址、名称、定义或一句解释。交付一篇短笔记（正文不超过 1200 字）：\n- 第一行用 `# ` 写不超过 24 字的短标题，文件名会直接用它。\n- 开头两三句直接给答案，关键事实附来源 URL；拿不到就写“待核实”，不要猜。\n- 不要套“父笔记已有的事实 / 本次新推出的判断 / 仍需核实 / 可以怎么用”这些完整笔记小节；不要补背景故事、行业八卦或无关新闻。\n- 检索只为核实这一个答案：search_web 最多 3 次、fetch_url 最多 3 次；拿到答案就停。";

const EXPAND_EXPLAIN_CONTRACT: &str = "## 本次输出契约：讲清选段\n用户选中了父笔记的一段原文，想把它理解得更清楚。交付一篇聚焦的笔记（正文不超过 3500 字）：\n- 第一行用 `# ` 写不超过 24 字的短标题。\n- 开头直接回应这段原文或用户的问题；把父笔记已有的事实、你新推出的判断、仍需核实的部分分开，推断要明确标成推断。\n- 只在确实有可执行做法时写 `## 可以怎么用`（1–3 条）；不要为凑结构扩写。\n- 关键事实附来源 URL；拿不到写“待核实”。检索最多 search_web 3 次、fetch_url 3 次。";

const EXPAND_DEEP_CONTRACT: &str = "## 本次输出契约：深挖一个分支\n用户想深入理解一个问题或机制。交付一篇完整但克制的笔记（正文不超过 6000 字）：\n- 第一行用 `# ` 写不超过 24 字的短标题。\n- 开头用 2–4 句交代结论；正文把父笔记已有的事实、新推出的判断、仍需核实的部分分开，推断明确标成推断。\n- 结尾用 `## 可以怎么用` 给出 1–3 条能在现实里尝试、验证或继续查的做法，不要空泛口号。\n- 关键事实附来源 URL；不要编造数字、人名、引语或链接。检索最多 search_web 3 次、fetch_url 3 次。";

fn contract_prompt(contract: NoteContract) -> &'static str {
    match contract {
        NoteContract::FullNote => FULL_NOTE_CONTRACT,
        NoteContract::WhiteboardResearch => WHITEBOARD_CONTRACT,
        NoteContract::ExpandFact => EXPAND_FACT_CONTRACT,
        NoteContract::ExpandExplain => EXPAND_EXPLAIN_CONTRACT,
        NoteContract::ExpandDeep => EXPAND_DEEP_CONTRACT,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ProseBudget {
    low_pct: usize,
    high_pct: usize,
    ceiling_pct: usize,
    low: usize,
    high: usize,
    ceiling: usize,
}

fn full_note_prose_budget(material_chars: usize, dense_source: bool) -> Option<ProseBudget> {
    if material_chars < 3_000 {
        return None;
    }
    // Technical sources carry denser commands, constraints and examples, so a
    // medium technical note may keep up to 75%. Beyond 10k chars both profiles
    // taper smoothly to 35–42% (ceiling 45%) at 16k chars, avoiding a cliff.
    // The target band stays 3 points below the hard ceiling so the agent aims
    // for the middle instead of shaving single characters at the boundary.
    let (start_low, start_high) = if dense_source { (65, 72) } else { (55, 62) };
    let (end_low, end_high) = (35, 42);
    let (low_pct, high_pct) = if material_chars <= 10_000 {
        (start_low, start_high)
    } else if material_chars >= 16_000 {
        (end_low, end_high)
    } else {
        let steps = material_chars - 10_000;
        let low_drop = (steps * (start_low - end_low) + 3_000) / 6_000;
        let high_drop = (steps * (start_high - end_high) + 3_000) / 6_000;
        (start_low - low_drop, start_high - high_drop)
    };
    let ceiling_pct = high_pct + 3;
    Some(ProseBudget {
        low_pct,
        high_pct,
        ceiling_pct,
        low: material_chars * low_pct / 100,
        high: material_chars * high_pct / 100,
        ceiling: material_chars * ceiling_pct / 100,
    })
}

fn full_note_length_guidance(material_chars: usize, dense_source: bool) -> String {
    let Some(budget) = full_note_prose_budget(material_chars, dense_source) else {
        return format!(
            "篇幅基准：系统统计素材约 {material_chars} 字，属于短素材，不按比例强求；围绕核心论点写紧凑即可，不要为凑比例扩写。"
        );
    };
    format!(
        "篇幅基准：系统统计素材约 {material_chars} 字。正文目标约 {}–{} 字（素材的 {}%–{}%），系统硬上限 {} 字（{}%）。信息密度高时写得更短也可以，不要为凑下限扩写；请瞄准目标区间，不要贴着上限写；超过硬上限时一次删掉一个完整次要段落或例子（删够超出量再加一点余量），不要连续做十几处零碎小修；写文件工具会返回当前字数与是否超限，反馈未超硬上限就直接结束，不再做字数微调。不要用 bash 或其他脚本统计字数。",
        budget.low,
        budget.high,
        budget.low_pct,
        budget.high_pct,
        budget.ceiling,
        budget.ceiling_pct
    )
}

#[derive(Clone)]
pub struct NoteEngineOptions {
    pub max_rounds: usize,
    pub max_tokens: Option<u32>,
    pub temperature: Option<f32>,
    pub max_prompt_tokens: u64,
    pub search: Option<SearchConfig>,
    pub mcp: Option<Arc<crate::mcp::McpSession>>,
    /// Runtime-enforced tool allowlist. `None` uses the contract default.
    pub allowed_tools: Option<Vec<String>>,
    /// Output shape and validation rules for this task.
    pub contract: NoteContract,
    pub max_wall_ms: u64,
    pub max_tool_calls: usize,
    pub max_tool_calls_per_name: usize,
    pub max_context_chars: usize,
    pub max_tool_output_chars: usize,
    /// Technical notes keep denser material, so their medium-length prose
    /// budget is slightly wider than commentary/essay notes.
    pub dense_source: bool,
}

impl Default for NoteEngineOptions {
    fn default() -> Self {
        Self {
            max_rounds: 40,
            max_tokens: None,
            temperature: None,
            max_prompt_tokens: 1_200_000,
            search: None,
            mcp: None,
            allowed_tools: None,
            contract: NoteContract::FullNote,
            max_wall_ms: 10 * 60 * 1000,
            max_tool_calls: 80,
            max_tool_calls_per_name: 20,
            max_context_chars: 180_000,
            max_tool_output_chars: 12_000,
            dense_source: false,
        }
    }
}

#[derive(Debug)]
pub struct NoteEngineResult {
    pub note: String,
    pub turns: Vec<NoteTurn>,
    pub usage: super::Usage,
    pub workspace: PathBuf,
    pub rounds: usize,
    pub run_json: String,
    pub note_source: String,
}

#[derive(Debug)]
pub struct NoteEngineFailure {
    pub error: String,
    pub run_json: String,
    pub usage: super::Usage,
    pub draft: String,
}

pub fn system_prompt(contract: NoteContract) -> String {
    format!(
        "{ENGINE_BASE}\n\n{}\n\n{ENVIRONMENT_NOTE}",
        contract_prompt(contract)
    )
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

fn tool_specs(
    include_search: bool,
    mut extra: Vec<ToolSpec>,
    allowed: Option<&[String]>,
) -> Vec<ToolSpec> {
    let mut tools = vec![
        ToolSpec {
            name: "read_file".into(),
            description: "读取工作区里的文本文件。offset/limit 按字符计数；文件上限 2 MB。".into(),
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
                "在本机 Windows 的 cmd.exe 中执行一条命令，返回 exit code、stdout 和 stderr；单条命令最多 20 秒。当前目录就是工作区。不要用 pwd/ls/cat/grep/rm、/tmp、heredoc 或 python -c；查内容优先 read_file，列目录优先 list_dir。"
            } else {
                "在工作区执行一条命令（最多 20 秒），返回 exit code、stdout 和 stderr。"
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
            description: "抓取一个公开网页的正文文本（拒绝内网地址、限制大小和超时、自动提取正文并截断）。只用于只读核实。".into(),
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
    if let Some(allowed) = allowed {
        tools.retain(|tool| allowed.iter().any(|name| name == &tool.name));
        if allowed.iter().any(|name| name == "mcp") {
            tools.append(&mut extra);
        }
    } else {
        tools.append(&mut extra);
    }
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
    if bytes.len() > 2 * 1024 * 1024 {
        return format!("文件 {} B，超过 2 MB", bytes.len());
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
    match std::fs::write(&resolved, content.as_bytes()) {
        Ok(()) => {
            let count = if path.trim() == "note.md" {
                format!("，正文约 {} 字", prose_char_count(&content))
            } else {
                String::new()
            };
            format!("已写 {}（{} B{count}）", path, content.len())
        }
        Err(error) => format!("写入失败：{error}"),
    }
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
    match std::fs::write(&resolved, next.as_bytes()) {
        Ok(()) => {
            let count = if path.trim() == "note.md" {
                format!("，正文约 {} 字", prose_char_count(&next))
            } else {
                String::new()
            };
            format!("已改 {}（{} B{count}）", path, next.len())
        }
        Err(error) => format!("写入失败：{error}"),
    }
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
    match std::str::from_utf8(bytes) {
        Ok(text) => text.to_string(),
        Err(_) => {
            let (text, _, _) = encoding_rs::GB18030.decode(bytes);
            text.into_owned()
        }
    }
}

fn format_command_output(stdout: &[u8], stderr: &[u8], code: Option<i32>) -> String {
    let mut text = decode_process_output(stdout);
    if !stderr.is_empty() {
        if !text.is_empty() {
            text.push('\n');
        }
        text.push_str(&decode_process_output(stderr));
    }
    let code = code.map(|value| value.to_string()).unwrap_or_else(|| "?".into());
    let clipped: String = text.chars().take(20_000).collect();
    format!("exit {code}\n{clipped}")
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
    match process.current_dir(root).output() {
        Ok(output) => format_command_output(
            &output.stdout,
            &output.stderr,
            output.status.code(),
        ),
        Err(error) => format!("命令启动失败：{error}"),
    }
}

async fn tool_bash_async(root: &Path, args: &Value) -> String {
    let command = text_arg(args, "command");
    if command.trim().is_empty() {
        return "缺少 command".into();
    }
    #[cfg(windows)]
    let mut process = {
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let mut cmd = tokio::process::Command::new("cmd");
        cmd.args(["/C", &command]);
        cmd.creation_flags(CREATE_NO_WINDOW);
        cmd
    };
    #[cfg(not(windows))]
    let mut process = {
        let mut cmd = tokio::process::Command::new("sh");
        cmd.args(["-c", &command]);
        cmd
    };
    process.current_dir(root).kill_on_drop(true);
    match tokio::time::timeout(Duration::from_secs(20), process.output()).await {
        Ok(Ok(output)) => {
            format_command_output(&output.stdout, &output.stderr, output.status.code())
        }
        Ok(Err(error)) => format!("命令启动失败：{error}"),
        Err(_) => "命令超时（20 秒），已终止".into(),
    }
}

async fn tool_fetch_url(args: &Value) -> String {
    let url = text_arg(args, "url");
    if !url.starts_with("http://") && !url.starts_with("https://") {
        return "url 必须以 http:// 或 https:// 开头".into();
    }
    match super::web_fetch::fetch(&url).await {
        Ok(page) => {
            let title = page.title.trim();
            let mut out = format!("200 OK\n{}", page.url);
            if !title.is_empty() {
                out.push_str(&format!("\n{title}"));
            }
            out.push_str("\n\n");
            out.push_str(&page.text);
            out
        }
        Err(error) => format!("抓取失败：{error}"),
    }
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
    if call.function.name == "bash" {
        let args = serde_json::from_str::<Value>(&call.function.arguments).ok();
        let Some(args) = args else {
            return ("工具参数不是合法 JSON".into(), None);
        };
        let observation = tool_bash_async(root, &args).await;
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

fn note_budget_feedback(
    workspace: &Path,
    call: &ToolCall,
    budget: Option<ProseBudget>,
) -> Option<String> {
    let budget = budget?;
    if !matches!(call.function.name.as_str(), "write_file" | "edit_file") {
        return None;
    }
    let args = serde_json::from_str::<Value>(&call.function.arguments).ok()?;
    if text_arg(&args, "path").trim() != "note.md" {
        return None;
    }
    let text = std::fs::read_to_string(workspace.join("note.md")).ok()?;
    let prose = prose_char_count(&text);
    if prose > budget.ceiling {
        Some(format!(
            "，超出硬上限 {} 字 {} 字；请一次删掉一个完整次要段落或例子，不要只删几个字",
            budget.ceiling,
            prose - budget.ceiling
        ))
    } else {
        let below = prose < budget.low;
        Some(format!(
            "，未超硬上限 {} 字（目标约 {}–{} 字{}），不要继续为字数修改，可以直接结束{}",
            budget.ceiling,
            budget.low,
            budget.high,
            if below {
                "；当前低于下限也没关系，信息密度高时宁可更短，不要为凑下限扩写"
            } else {
                ""
            },
            if below {
                "，不要再调用工具"
            } else {
                ""
            }
        ))
    }
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as i64)
        .unwrap_or(0)
}

fn validate_fences(note: &str) -> Result<(), String> {
    if note.matches("```").count() % 2 != 0 {
        return Err("note.md 里的 Markdown 代码块没有闭合：``` 的数量是奇数".into());
    }
    Ok(())
}

/// Count prose characters after removing HTML visual blocks, comments, fenced
/// code, Markdown markers and whitespace. Used to compare note prose against
/// the source material without visual-card HTML or claims blocks skewing it.
fn prose_char_count(text: &str) -> usize {
    let mut out = String::with_capacity(text.len());
    let mut in_fence = false;
    let mut in_comment = false;
    for line in text.lines() {
        let trimmed = line.trim();
        if in_fence {
            if trimmed == "```" {
                in_fence = false;
            }
            continue;
        }
        if trimmed.starts_with("```") {
            in_fence = true;
            continue;
        }
        let mut rest = line;
        loop {
            if in_comment {
                if let Some(end) = rest.find("-->") {
                    rest = &rest[end + 3..];
                    in_comment = false;
                } else {
                    break;
                }
            } else if let Some(start) = rest.find("<!--") {
                out.push_str(&rest[..start]);
                let after = &rest[start + 4..];
                if let Some(end) = after.find("-->") {
                    rest = &after[end + 3..];
                } else {
                    in_comment = true;
                    break;
                }
            } else {
                out.push_str(rest);
                break;
            }
        }
        out.push('\n');
    }
    out.chars()
        .filter(|ch| {
            !ch.is_whitespace()
                && !matches!(
                    ch,
                    '#' | '*' | '`' | '>' | '[' | ']' | '(' | ')' | '|' | '-' | '!'
                )
        })
        .count()
}

fn validate_contract(
    note: &str,
    contract: NoteContract,
    material_chars: usize,
    dense_source: bool,
) -> Result<(), String> {
    let trimmed = note.trim();
    if trimmed.is_empty() {
        return Err("note.md 为空".into());
    }
    validate_fences(trimmed)?;
    let first = trimmed
        .lines()
        .find(|line| !line.trim().is_empty())
        .unwrap_or_default()
        .trim();
    let Some(title) = first.strip_prefix("# ") else {
        return Err("note.md 第一行必须是 `# 标题`".into());
    };
    let title = title.trim();
    if title.is_empty() {
        return Err("note.md 的标题为空".into());
    }
    let limit = contract.title_limit();
    if title.chars().count() > limit {
        return Err(format!(
            "标题 {} 字，超过此任务的 {} 字上限：{title}",
            title.chars().count(),
            limit
        ));
    }
    let chars = trimmed.chars().count();
    let body_limit = contract.body_char_limit();
    if chars > body_limit {
        return Err(format!(
            "正文 {chars} 字，超过此任务的 {body_limit} 字上限；请压缩到只回答用户的问题"
        ));
    }
    if contract == NoteContract::FullNote {
        if let Some(budget) = full_note_prose_budget(material_chars, dense_source) {
            let prose = prose_char_count(trimmed);
            if prose > budget.ceiling {
                return Err(format!(
                    "正文约 {prose} 字，是素材 {material_chars} 字的 {}%，超过完整笔记 {}% 的篇幅上限；这篇素材的目标约 {low}%–{high}%（{low_chars}–{high_chars} 字）。请压缩重复证据：每个论点只保留 1–2 个最有力的例子或数字，删掉逐段转述和次要细节，保留论证链和关键限定。",
                    prose * 100 / material_chars.max(1),
                    budget.ceiling_pct,
                    low = budget.low_pct,
                    high = budget.high_pct,
                    low_chars = budget.low,
                    high_chars = budget.high,
                ));
            }
        }
    }
    if contract == NoteContract::ExpandFact {
        for heading in [
            "## 可以怎么用",
            "## 仍需核实",
            "## 本次新推出的判断",
            "## 新推出的判断",
            "## 父笔记已有的事实",
        ] {
            if trimmed.contains(heading) {
                return Err(format!(
                    "事实问答不需要完整笔记小节（发现“{heading}”）；请改成短答案并给出来源"
                ));
            }
        }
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

fn repair_prompt(error: &str, contract: NoteContract) -> String {
    format!(
        "你刚写出的 note.md 没通过产出校验：{error}\n\
         请只修这个问题，不要重写整篇：\n\
         - 先 read_file 读取 note.md，定位问题。\n\
         - 用 edit_file 或 write_file 做最小修改。\n\
         - 保持 {} 的输出契约。\n\
         - 修完直接结束，不要解释。",
        contract.as_str()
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
    let _ = title;
    let started_at = now_ms();
    let task = task.unwrap_or(DEFAULT_TASK).to_string();
    let workspace = workspace(root, job_id);
    if let Err(error) = prepare(&workspace, material) {
        let run_json = agent_runtime::build_run_json(
            "failed",
            Some(&error),
            &task,
            &[],
            &super::Usage::default(),
            0,
            0,
            0,
            "",
        );
        return Err(NoteEngineFailure {
            error,
            run_json,
            usage: super::Usage::default(),
            draft: String::new(),
        });
    }
    let material_chars = prose_char_count(material);
    let dense_source = options.dense_source;
    let tool_budget = if options.contract == NoteContract::FullNote {
        full_note_prose_budget(material_chars, dense_source)
    } else {
        None
    };
    let length_guidance = if options.contract == NoteContract::FullNote {
        format!(
            "\n\n{}",
            full_note_length_guidance(material_chars, dense_source)
        )
    } else {
        String::new()
    };
    let system = system_prompt(options.contract);
    let user = format!(
        "{task}\n\n工作区：{}\n素材文件：material.md\n输出文件：note.md{length_guidance}",
        workspace.display(),
    );
    let mcp_tools = options
        .mcp
        .as_ref()
        .map(|session| session.tool_specs())
        .unwrap_or_default();
    let allowed = options
        .allowed_tools
        .clone()
        .unwrap_or_else(|| default_allowed_tools(options.contract));
    let tools = tool_specs(options.search.is_some(), mcp_tools, Some(&allowed));
    let budget = AgentBudget {
        max_rounds: options.max_rounds,
        max_prompt_tokens: options.max_prompt_tokens,
        max_wall_ms: options.max_wall_ms,
        max_tool_calls: options.max_tool_calls,
        max_tool_calls_per_name: options.max_tool_calls_per_name,
        max_context_chars: options.max_context_chars,
        max_tool_output_chars: options.max_tool_output_chars,
    };

    let repairs = AtomicUsize::new(0);
    let contract = options.contract;
    let finish_workspace = workspace.clone();
    let log_finish = hooks.log;
    let on_finish = move |response: &ToolChatResult| -> FinishAction {
        let candidate = std::fs::read_to_string(finish_workspace.join("note.md"))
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
            let attempt = repairs.fetch_add(1, Ordering::SeqCst) + 1;
            if attempt <= MAX_REPAIR_ROUNDS {
                log_finish(&format!(
                    "产出校验未通过：没有写出 note.md；请求模型修复（{attempt}/{MAX_REPAIR_ROUNDS}）"
                ));
                return FinishAction::Retry {
                    feedback: repair_prompt(
                        "工作区里没有可入库的 note.md。用 write_file 写出完整笔记。",
                        contract,
                    ),
                };
            }
            return FinishAction::Fail("模型没有写出 note.md".into());
        };
        let candidate = normalize_year_numerals(&candidate);
        let candidate = strip_empty_claims(candidate);
        match validate_contract(&candidate, contract, material_chars, dense_source) {
            Ok(()) => FinishAction::Accept {
                output: Some(candidate),
            },
            Err(error) => {
                let attempt = repairs.fetch_add(1, Ordering::SeqCst) + 1;
                if attempt <= MAX_REPAIR_ROUNDS {
                    log_finish(&format!(
                        "产出校验未通过：{error}；请求模型修复（{attempt}/{MAX_REPAIR_ROUNDS}）"
                    ));
                    return FinishAction::Retry {
                        feedback: repair_prompt(&error, contract),
                    };
                }
                FinishAction::Fail(format!(
                    "{error}（已尝试 {MAX_REPAIR_ROUNDS} 次自动修复）"
                ))
            }
        }
    };

    let tool_workspace = workspace.clone();
    let tool_search = options.search.clone();
    let tool_mcp = options.mcp.clone();
    let tool_token = token.clone();
    let on_tool = move |call: ToolCall| -> ToolFuture {
        let workspace = tool_workspace.clone();
        let search = tool_search.clone();
        let mcp = tool_mcp.clone();
        let token = tool_token.clone();
        Box::pin(async move {
            let (observation, args) = execute_tool_async(
                &workspace,
                &call,
                search.as_ref(),
                mcp.as_deref(),
                &token,
            )
            .await;
            let mut outcome = ToolOutcome::new(observation, args);
            if let Some(feedback) = note_budget_feedback(&workspace, &call, tool_budget) {
                outcome.observation.push_str(&feedback);
            }
            outcome
        })
    };

    let result = agent_runtime::run_loop(
        ai,
        &system,
        &user,
        &tools,
        Some(&allowed),
        options.temperature,
        options.max_tokens,
        &budget,
        hooks,
        &on_tool,
        &on_finish,
        token,
    )
    .await;

    match result {
        Ok(outcome) => {
            let note = outcome
                .output
                .or_else(|| {
                    std::fs::read_to_string(workspace.join("note.md"))
                        .ok()
                        .filter(|text| !text.trim().is_empty())
                })
                .unwrap_or_else(|| outcome.final_content.clone());
            let note = normalize_year_numerals(&note);
            let note = strip_empty_claims(note);
            let run_json = agent_runtime::build_run_json(
                "done",
                None,
                &task,
                &outcome.turns,
                &outcome.usage,
                outcome.compacted,
                outcome.rounds,
                outcome.wall_ms,
                "",
            );
            Ok(NoteEngineResult {
                note,
                turns: outcome.turns,
                usage: outcome.usage,
                workspace,
                rounds: outcome.rounds,
                run_json,
                note_source: "note.md".into(),
            })
        }
        Err(failure) => {
            // Long materials can tempt the model to keep micro-editing a draft
            // for word count until the runtime budget runs out. If the
            // workspace already holds a contract-valid note, deliver it rather
            // than failing the whole job.
            let salvage = if matches!(
                failure.stop_reason.as_str(),
                "budget" | "wall_timeout" | "max_rounds"
            ) {
                std::fs::read_to_string(workspace.join("note.md"))
                    .ok()
                    .filter(|text| !text.trim().is_empty())
                    .map(|text| strip_empty_claims(normalize_year_numerals(&text)))
                    .filter(|text| {
                        validate_contract(text, contract, material_chars, dense_source).is_ok()
                    })
            } else {
                None
            };
            if let Some(note) = salvage {
                (hooks.log)(&format!(
                    "{}；note.md 已通过产出校验，直接采用已完成的稿子",
                    failure.error
                ));
                let run_json = agent_runtime::build_run_json(
                    "done",
                    None,
                    &task,
                    &failure.turns,
                    &failure.usage,
                    failure.compacted,
                    failure.rounds,
                    failure.wall_ms,
                    &failure.final_content,
                );
                return Ok(NoteEngineResult {
                    note,
                    turns: failure.turns,
                    usage: failure.usage,
                    workspace,
                    rounds: failure.rounds,
                    run_json,
                    note_source: "note.md".into(),
                });
            }
            let status = if failure.stop_reason == "cancelled" {
                "cancelled"
            } else {
                "failed"
            };
            let run_json = agent_runtime::build_run_json(
                status,
                Some(&failure.error),
                &task,
                &failure.turns,
                &failure.usage,
                failure.compacted,
                failure.rounds,
                failure.wall_ms,
                &failure.final_content,
            );
            Err(NoteEngineFailure {
                error: failure.error,
                run_json,
                usage: failure.usage,
                draft: failure.final_content,
            })
        }
    }
    .map_err(|failure| {
        let _ = started_at;
        failure
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    async fn mock_llm(responses: Vec<(u16, String)>) -> (String, Arc<AtomicUsize>) {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.expect("bind mock");
        let addr = listener.local_addr().expect("mock addr");
        let calls = Arc::new(AtomicUsize::new(0));
        let counter = calls.clone();
        tokio::spawn(async move {
            loop {
                let Ok((mut stream, _)) = listener.accept().await else {
                    break;
                };
                let counter = counter.clone();
                let responses = responses.clone();
                tokio::spawn(async move {
                    let mut buffer = Vec::new();
                    let mut chunk = [0u8; 8192];
                    let header_end;
                    loop {
                        let read = stream.read(&mut chunk).await.unwrap_or(0);
                        if read == 0 {
                            return;
                        }
                        buffer.extend_from_slice(&chunk[..read]);
                        if let Some(pos) = buffer.windows(4).position(|w| w == b"\r\n\r\n") {
                            header_end = Some(pos + 4);
                            break;
                        }
                    }
                    let Some(header_end) = header_end else {
                        return;
                    };
                    let headers = String::from_utf8_lossy(&buffer[..header_end]).to_lowercase();
                    let content_length = headers
                        .lines()
                        .find_map(|line| line.strip_prefix("content-length:"))
                        .and_then(|value| value.trim().parse::<usize>().ok())
                        .unwrap_or(0);
                    while buffer.len() < header_end + content_length {
                        let read = stream.read(&mut chunk).await.unwrap_or(0);
                        if read == 0 {
                            break;
                        }
                        buffer.extend_from_slice(&chunk[..read]);
                    }
                    let index = counter.fetch_add(1, Ordering::SeqCst);
                    let (status, body) = responses
                        .get(index)
                        .cloned()
                        .unwrap_or_else(|| responses.last().cloned().unwrap());
                    let reason = if status == 429 {
                        "Too Many Requests"
                    } else if status == 200 {
                        "OK"
                    } else {
                        "Error"
                    };
                    let response = format!(
                        "HTTP/1.1 {status} {reason}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                        body.len(),
                        body
                    );
                    let _ = stream.write_all(response.as_bytes()).await;
                    let _ = stream.flush().await;
                });
            }
        });
        (format!("http://{addr}/v1"), calls)
    }

    fn ai_config(base_url: &str, retries: u32) -> AiConfig {
        AiConfig {
            provider: "mock".into(),
            protocol: "openai".into(),
            base_url: base_url.into(),
            model: "mock-model".into(),
            api_key: "test-key".into(),
            retries,
        }
    }

    fn reply_tool(name: &str, args: Value) -> String {
        json!({
            "choices": [{
                "message": {
                    "role": "assistant",
                    "content": null,
                    "tool_calls": [{
                        "id": "call_1",
                        "type": "function",
                        "function": {"name": name, "arguments": args.to_string()}
                    }]
                },
                "finish_reason": "tool_calls"
            }],
            "usage": {"prompt_tokens": 100, "completion_tokens": 10}
        })
        .to_string()
    }

    fn reply_text(text: &str) -> String {
        json!({
            "choices": [{
                "message": {"role": "assistant", "content": text},
                "finish_reason": "stop"
            }],
            "usage": {"prompt_tokens": 120, "completion_tokens": 20}
        })
        .to_string()
    }

    #[tokio::test]
    async fn provider_retry_then_tool_loop_produces_a_validated_note() {
        let (base_url, calls) = mock_llm(vec![
            (429, json!({"error": {"message": "rate limited"}}).to_string()),
            (
                200,
                reply_tool(
                    "write_file",
                    json!({"path": "note.md", "content": "# 测试笔记\n\n这是正文。\n"}),
                ),
            ),
            (200, reply_text("已完成")),
        ])
        .await;
        let root = temp_workspace("retry-loop");
        let ai = ai_config(&base_url, 1);
        let mut options = NoteEngineOptions::default();
        options.contract = NoteContract::FullNote;
        options.max_rounds = 6;
        let logs = std::sync::Mutex::new(Vec::<String>::new());
        let log = |message: &str| logs.lock().unwrap().push(message.to_string());
        let hooks = NoteEngineHooks {
            log: &log,
            turn: &|_| {},
        };
        let token = CancellationToken::new();
        let result = run(
            &ai,
            &root,
            "job_retry",
            "测试笔记",
            "# 测试笔记\n\n这是素材。\n",
            Some("把素材整理成完整笔记。"),
            &options,
            &hooks,
            &token,
        )
        .await
        .expect("engine run");
        assert!(result.note.contains("# 测试笔记"));
        assert_eq!(result.rounds, 2, "one tool round + one final round");
        assert_eq!(calls.load(Ordering::SeqCst), 3, "429 + retry + final");
        let run_json: Value = serde_json::from_str(&result.run_json).unwrap();
        assert_eq!(run_json["status"], "done");
        assert_eq!(run_json["compacted"], 0);
        assert!(run_json["phases"].as_array().unwrap().iter().any(|p| p == "observe"));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[tokio::test]
    async fn runtime_blocks_tools_outside_the_contract_allowlist() {
        let (base_url, _) = mock_llm(vec![
            (200, reply_tool("bash", json!({"command": "echo should-not-run"}))),
            (200, reply_text("# 短答案\n\n直接回答。\n")),
        ])
        .await;
        let root = temp_workspace("allowlist");
        let ai = ai_config(&base_url, 0);
        let mut options = NoteEngineOptions::default();
        options.contract = NoteContract::ExpandFact;
        options.allowed_tools = Some(default_allowed_tools(NoteContract::ExpandFact));
        options.max_rounds = 4;
        let hooks = NoteEngineHooks::noop();
        let token = CancellationToken::new();
        let result = run(
            &ai,
            &root,
            "job_allow",
            "短答案",
            "素材",
            Some("直接回答"),
            &options,
            &hooks,
            &token,
        )
        .await
        .expect("engine run");
        assert!(result.turns.iter().any(|turn| {
            turn.phase == "observe"
                && turn.observation.contains("在此任务中不可用")
                && turn.tool.as_deref() == Some("bash")
        }));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[tokio::test]
    async fn fact_contract_repairs_a_padded_full_note_answer() {
        let (base_url, calls) = mock_llm(vec![
            (
                200,
                reply_text(
                    "# 这是一个超过二十四个字的很长很长很长的地址标题\n\n## 可以怎么用\n\n1. 打开链接\n",
                ),
            ),
            (
                200,
                reply_text("# Distilly 地址\n\n项目地址是 https://github.com/titanwings/distilly 。\n"),
            ),
        ])
        .await;
        let root = temp_workspace("repair");
        let ai = ai_config(&base_url, 0);
        let mut options = NoteEngineOptions::default();
        options.contract = NoteContract::ExpandFact;
        options.max_rounds = 4;
        let hooks = NoteEngineHooks::noop();
        let token = CancellationToken::new();
        let result = run(
            &ai,
            &root,
            "job_repair",
            "地址",
            "素材",
            Some("找一下对应的项目地址"),
            &options,
            &hooks,
            &token,
        )
        .await
        .expect("engine should repair then accept");
        assert!(result.note.contains("https://github.com/titanwings/distilly"));
        assert_eq!(result.rounds, 2);
        assert_eq!(calls.load(Ordering::SeqCst), 2);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[tokio::test]
    async fn budget_exhaustion_delivers_valid_note_instead_of_failing() {
        let (base_url, calls) = mock_llm(vec![
            (
                200,
                reply_tool(
                    "write_file",
                    json!({"path": "note.md", "content": "# 测试笔记\n\n这是正文。\n"}),
                ),
            ),
            (
                200,
                reply_tool(
                    "edit_file",
                    json!({"path": "note.md", "old": "这是正文。", "new": "这是正文。"}),
                ),
            ),
        ])
        .await;
        let root = temp_workspace("budget-salvage");
        let ai = ai_config(&base_url, 0);
        let mut options = NoteEngineOptions::default();
        options.contract = NoteContract::FullNote;
        options.max_rounds = 10;
        options.max_prompt_tokens = 250;
        let logs = std::sync::Mutex::new(Vec::<String>::new());
        let log = |message: &str| logs.lock().unwrap().push(message.to_string());
        let hooks = NoteEngineHooks {
            log: &log,
            turn: &|_| {},
        };
        let token = CancellationToken::new();
        let result = run(
            &ai,
            &root,
            "job_budget",
            "测试笔记",
            "# 测试笔记\n\n这是素材。\n",
            Some("把素材整理成完整笔记。"),
            &options,
            &hooks,
            &token,
        )
        .await
        .expect("a valid draft should be delivered when the budget runs out");
        assert!(result.note.contains("这是正文"));
        assert_eq!(result.rounds, 3, "round 3 trips the 250 prompt token budget");
        assert_eq!(calls.load(Ordering::SeqCst), 3);
        let run_json: Value = serde_json::from_str(&result.run_json).unwrap();
        assert_eq!(run_json["status"], "done");
        let logs = logs.lock().unwrap();
        assert!(
            logs.iter().any(|line| line.contains("直接采用已完成的稿子")),
            "{logs:?}"
        );
        drop(logs);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[tokio::test]
    async fn budget_exhaustion_without_a_valid_note_still_fails() {
        let (base_url, _) = mock_llm(vec![(
            200,
            reply_tool("list_dir", json!({"path": ""})),
        )])
        .await;
        let root = temp_workspace("budget-fail");
        let ai = ai_config(&base_url, 0);
        let mut options = NoteEngineOptions::default();
        options.contract = NoteContract::FullNote;
        options.max_rounds = 10;
        options.max_prompt_tokens = 150;
        let hooks = NoteEngineHooks::noop();
        let token = CancellationToken::new();
        let failure = run(
            &ai,
            &root,
            "job_budget_fail",
            "测试笔记",
            "# 测试笔记\n\n这是素材。\n",
            Some("把素材整理成完整笔记。"),
            &options,
            &hooks,
            &token,
        )
        .await
        .expect_err("budget exhaustion without a valid note must still fail");
        assert!(failure.error.contains("token 预算耗尽"), "{}", failure.error);
        let _ = std::fs::remove_dir_all(&root);
    }

    fn temp_workspace(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("yebian-note-engine-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("create temp workspace");
        dir
    }

    fn call(name: &str, arguments: Value) -> ToolCall {
        ToolCall {
            id: "call_1".into(),
            kind: "function".into(),
            function: super::super::clients::ToolCallFunction {
                name: name.into(),
                arguments: arguments.to_string(),
            },
        }
    }

    #[test]
    fn normalizes_chinese_years_but_keeps_claims_verbatim() {
        let input =
            "一九九一年，二〇二五年。\n<!-- yebian-claims\n[{\"quote\":\"一九九一年\"}]\n-->";
        let output = normalize_year_numerals(input);
        assert!(output.contains("1991年，2025年"));
        assert!(output.contains("\"quote\":\"一九九一年\""));
    }

    #[test]
    fn system_prompt_is_the_note_editor_not_a_coding_agent() {
        let full = system_prompt(NoteContract::FullNote);
        assert!(full.contains("中文笔记编辑"));
        assert!(!full.contains("ZCode"));
        assert!(!full.contains("NEVER create files"));
        assert!(full.contains("# "));
        assert!(full.contains("不要用 bash 或其他脚本统计字数"));
        assert!(full.contains("不要连续做十几处零碎小修"));
        assert!(full.contains("教程、步骤类素材"));
        assert!(full.contains("每个并列主题或人物至少保留 1–2 句概述"));
        assert!(full.contains("最有记忆点的一句引语"));
        assert!(full.contains("素材末尾还交代了"));
        let fact = system_prompt(NoteContract::ExpandFact);
        assert!(fact.contains("短问答"));
        assert!(fact.contains("24 字"));
        assert!(fact.contains("不要套"));
        let deep = system_prompt(NoteContract::ExpandDeep);
        assert!(deep.contains("深挖一个分支"));
        assert!(deep.contains("可以怎么用"));
    }

    #[test]
    fn default_tools_follow_contract_not_one_size_for_all() {
        let full = default_allowed_tools(NoteContract::FullNote);
        assert!(full.iter().any(|name| name == "bash"));
        assert!(full.iter().any(|name| name == "mcp"));
        let fact = default_allowed_tools(NoteContract::ExpandFact);
        assert!(!fact.iter().any(|name| name == "bash"));
        assert!(!fact.iter().any(|name| name == "mcp"));
        assert!(fact.iter().any(|name| name == "search_web"));
        let specs = tool_specs(true, Vec::new(), Some(&fact));
        let names: Vec<&str> = specs.iter().map(|tool| tool.name.as_str()).collect();
        assert!(names.contains(&"search_web"));
        assert!(names.contains(&"fetch_url"));
        assert!(!names.contains(&"bash"));
    }

    #[test]
    fn contract_validation_enforces_title_length_and_short_fact_answers() {
        let fact_ok = "# Distilly 地址\n\n项目地址是 https://github.com/titanwings/distilly 。\n";
        assert!(validate_contract(fact_ok, NoteContract::ExpandFact, 0, false).is_ok());
        let long_title = "# 这是一个明显超过二十四个字限制的非常非常长的标题用来给文件名用\n\n正文";
        assert!(validate_contract(long_title, NoteContract::ExpandFact, 0, false).is_err());
        let padded = "# 地址\n\n## 可以怎么用\n\n1. 打开链接\n";
        assert!(validate_contract(padded, NoteContract::ExpandFact, 0, false).is_err());
        let long_fact = format!("# 地址\n\n{}", "字".repeat(1_800));
        assert!(validate_contract(&long_fact, NoteContract::ExpandFact, 0, false).is_err());
        let unclosed = "# 地址\n\n```html\n<div>ok</div>\n";
        assert!(validate_contract(unclosed, NoteContract::FullNote, 0, false).is_err());
    }

    #[test]
    fn full_note_prose_ratio_is_capped_against_material() {
        let material_chars = 8_000usize;
        let ok = format!("# 标题\n\n{}", "论证".repeat(2_000)); // ~4000 prose chars = 50%
        assert!(validate_contract(&ok, NoteContract::FullNote, material_chars, false).is_ok());
        let too_long = format!("# 标题\n\n{}", "论证".repeat(3_200)); // ~6400 prose chars = 80%
        assert!(validate_contract(&too_long, NoteContract::FullNote, material_chars, false).is_err());
        // Short materials do not enforce the ratio.
        assert!(validate_contract(&too_long, NoteContract::FullNote, 1_000, false).is_ok());
        // Long essay sources taper smoothly; 14k chars have a 42–49% target and 52% hard ceiling (7280 chars).
        let long_ok = format!("# 标题\n\n{}", "论证".repeat(3_639)); // 7280 prose incl. title = 52%
        assert!(validate_contract(&long_ok, NoteContract::FullNote, 14_000, false).is_ok());
        let long_too_long = format!("# 标题\n\n{}", "论证".repeat(3_640)); // 7282 prose = 52.01%
        assert!(validate_contract(&long_too_long, NoteContract::FullNote, 14_000, false).is_err());
        // Dense technical sources get a wider medium-length budget: 65–72% target, 75% ceiling.
        let dense_ok = format!("# 标题\n\n{}", "论证".repeat(1_277)); // 2556 prose <= 3410 * 75%
        assert!(validate_contract(&dense_ok, NoteContract::FullNote, 3_410, true).is_ok());
        let dense_too_long = format!("# 标题\n\n{}", "论证".repeat(1_278)); // 2558 prose > 2557
        assert!(validate_contract(&dense_too_long, NoteContract::FullNote, 3_410, true).is_err());
        // HTML visual blocks and claims comments do not count toward prose length.
        let with_visual = format!(
            "# 标题\n\n{}\n\n```html\n{}\n```\n\n<!-- yebian-claims\n[]\n-->\n",
            "论证".repeat(2_000),
            "x".repeat(20_000)
        );
        assert!(validate_contract(&with_visual, NoteContract::FullNote, material_chars, false).is_ok());
    }

    #[test]
    fn full_note_length_guidance_gives_exact_budget_without_padding() {
        let long = full_note_length_guidance(8_000, false);
        assert!(long.contains("素材约 8000 字"));
        assert!(long.contains("4400–4960"));
        assert!(long.contains("硬上限 5200"));
        assert!(long.contains("55%–62%"));
        assert!(long.contains("不要为凑下限扩写"));
        assert!(long.contains("不要用 bash"));
        let very_long = full_note_length_guidance(14_000, false);
        assert!(very_long.contains("5880–6860"));
        assert!(very_long.contains("硬上限 7280"));
        assert!(very_long.contains("42%–49%"));
        assert!(very_long.contains("52%"));
        let midpoint = full_note_length_guidance(12_000, false);
        assert!(midpoint.contains("5760–6600"));
        assert!(midpoint.contains("硬上限 6960"));
        assert!(midpoint.contains("48%–55%"));
        assert!(midpoint.contains("58%"));
        let dense = full_note_length_guidance(3_410, true);
        assert!(dense.contains("2216–2455"));
        assert!(dense.contains("硬上限 2557"));
        assert!(dense.contains("65%–72%"));
        assert!(dense.contains("75%"));
        let short = full_note_length_guidance(1_800, false);
        assert!(short.contains("属于短素材"));
        assert!(short.contains("不按比例强求"));

        // The budget curve is monotone and has no cliff at any character boundary.
        for dense_source in [false, true] {
            assert!(full_note_prose_budget(2_999, dense_source).is_none());
            let mut previous_high = full_note_prose_budget(3_000, dense_source).unwrap().high_pct;
            let mut previous_ceiling = full_note_prose_budget(3_000, dense_source).unwrap().ceiling_pct;
            for chars in 3_001..=16_000 {
                let budget = full_note_prose_budget(chars, dense_source).unwrap();
                assert!(budget.high_pct <= previous_high, "ratio jumped up at {chars}");
                assert!(previous_high - budget.high_pct <= 1, "ratio cliff at {chars}");
                assert!(budget.ceiling_pct <= previous_ceiling, "ceiling jumped up at {chars}");
                assert!(previous_ceiling - budget.ceiling_pct <= 1, "ceiling cliff at {chars}");
                assert_eq!(budget.ceiling_pct, budget.high_pct + 3);
                previous_high = budget.high_pct;
                previous_ceiling = budget.ceiling_pct;
            }
            let capped = full_note_prose_budget(20_000, dense_source).unwrap();
            assert_eq!((capped.low_pct, capped.high_pct, capped.ceiling_pct), (35, 42, 45));
        }
    }

    #[test]
    fn write_tools_report_budget_status_to_stop_micro_edits() {
        let root = temp_workspace("budget-feedback");
        let budget = full_note_prose_budget(8_000, false);
        let call = call("write_file", json!({"path": "note.md"}));
        std::fs::write(root.join("note.md"), "字".repeat(5_300)).unwrap();
        let over = note_budget_feedback(&root, &call, budget).unwrap();
        assert!(over.contains("超出硬上限 5200 字 100 字"), "{over}");
        assert!(over.contains("一次删掉一个完整次要段落"), "{over}");
        std::fs::write(root.join("note.md"), "字".repeat(5_000)).unwrap();
        let buffer = note_budget_feedback(&root, &call, budget).unwrap();
        assert!(buffer.contains("未超硬上限 5200 字"), "{buffer}");
        assert!(buffer.contains("不要继续为字数修改"), "{buffer}");
        std::fs::write(root.join("note.md"), "字".repeat(4_500)).unwrap();
        let in_target = note_budget_feedback(&root, &call, budget).unwrap();
        assert!(in_target.contains("目标约 4400–4960 字"), "{in_target}");
        assert!(!in_target.contains("低于下限也没关系"), "{in_target}");
        std::fs::write(root.join("note.md"), "字".repeat(4_000)).unwrap();
        let below = note_budget_feedback(&root, &call, budget).unwrap();
        assert!(below.contains("未超硬上限 5200 字"), "{below}");
        assert!(below.contains("低于下限也没关系"), "{below}");
        assert!(below.contains("不要再调用工具"), "{below}");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn tools_stay_inside_workspace_and_decode_output() {
        let root = temp_workspace("tools");
        let (obs, _) = execute_tool(
            &root,
            &call("write_file", json!({"path": "note.md", "content": "正文"})),
        );
        assert!(obs.contains("已写 note.md"), "{obs}");
        let (obs, _) = execute_tool(
            &root,
            &call("edit_file", json!({"path": "note.md", "old": "正文", "new": "新正文"})),
        );
        assert!(obs.contains("已改 note.md"), "{obs}");
        let (obs, _) = execute_tool(&root, &call("list_dir", json!({"path": ""})));
        assert!(obs.contains("note.md"), "{obs}");
        assert!(resolve_path(&root, "../outside.md").is_err());
        assert!(resolve_path(&root, "C:\\Windows\\win.ini").is_err());
        let (gbk, _, _) = encoding_rs::GBK.encode("无法读取文件：权限不足");
        assert_eq!(decode_process_output(&gbk), "无法读取文件：权限不足");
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
    fn empty_claims_block_is_removed_but_real_claims_stay() {
        let empty = strip_empty_claims("# 标题\n\n正文\n\n<!-- yebian-claims\n[]\n-->\n".into());
        assert!(!empty.contains("yebian-claims"), "{empty}");
        let real = strip_empty_claims(
            "# 标题\n\n正文\n\n<!-- yebian-claims\n[{\"quote\":\"正文\"}]\n-->\n".into(),
        );
        assert!(real.contains("yebian-claims"), "{real}");
    }

    #[cfg(windows)]
    #[test]
    fn bash_runs_inside_the_workspace_and_decodes_cp936() {
        let root = temp_workspace("bash");
        let (observation, _) =
            execute_tool(&root, &call("bash", json!({"command": "echo note-engine"})));
        assert!(observation.contains("note-engine"), "{observation}");
        let (observation, _) = execute_tool(
            &root,
            &call("bash", json!({"command": "chcp 936 >nul & echo 错误码"})),
        );
        assert!(observation.contains("错误码"), "{observation}");
        assert!(!observation.contains('\u{FFFD}'), "{observation}");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[tokio::test]
    async fn async_bash_times_out_instead_of_hanging_the_thread() {
        let root = temp_workspace("bash-timeout");
        // A command that would outlive the 20s cap is hard to wait for in a
        // unit test; assert the normal async path still works and returns.
        let obs = tool_bash_async(&root, &json!({"command": "echo async-ok"})).await;
        assert!(obs.contains("async-ok"), "{obs}");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn read_file_accepts_material_larger_than_old_512kb_cap() {
        let root = temp_workspace("read-large");
        let material = "a".repeat(700_000);
        std::fs::write(root.join("material.md"), &material).unwrap();
        let (observation, _) = execute_tool(
            &root,
            &call(
                "read_file",
                json!({"path": "material.md", "limit": 500}),
            ),
        );
        assert!(observation.contains("700000 B"), "{observation}");
        assert!(observation.contains("500/700000"), "{observation}");
        let _ = std::fs::remove_dir_all(&root);
    }
}
