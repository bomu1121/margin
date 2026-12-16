//! Registry of note-engine modes.
//!
//! The ZCode agent base (`note_engine::system_prompt`) is identical for every
//! mode. A mode only contributes:
//! - a task brief placed in the user message (never the system prompt);
//! - capability switches that gate optional protocol blocks and tools;
//! - preprocessing defaults and a material plan for the UI/docs.
//!
//! Preprocessing may use deterministic tools (ASR, OCR, glossary matching),
//! but it must never run another LLM pass before the agent. The agent is the
//! only writer and reads the raw transcript plus evidence from material.md.
//!
//! Keeping these in one registry stops template-id string checks from growing
//! in the pipeline and keeps technical/research specializations honest.

use std::sync::OnceLock;

use serde::Serialize;

use super::note_engine::{CLAIMS_PROMPT, MATERIAL_COVERAGE_PROMPT};
use super::prompts;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EngineCapabilities {
    /// Emit the `yebian-claims` block and run the provenance step.
    pub claims: bool,
    /// Keep analogies, stories and concrete examples in an editorial note.
    pub material_coverage: bool,
    /// Run the deterministic glossary pass after ASR/source and before the agent.
    pub terms: bool,
    /// Allow `search_web` when a search provider is configured.
    pub search: bool,
    /// Attach configured MCP tools.
    pub mcp: bool,
    /// The job carries a user-selected writing recipe in `note_task`.
    pub writing_recipe: bool,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct EngineModeDefaults {
    pub note_mode: Option<&'static str>,
    pub prompt: Option<&'static str>,
    pub screen_reader: Option<&'static str>,
}

#[derive(Debug, Clone, Copy)]
pub struct EngineBudget {
    pub max_rounds: usize,
    pub max_prompt_tokens: u64,
}

const DEFAULT_BUDGET: EngineBudget = EngineBudget {
    max_rounds: 100,
    max_prompt_tokens: 2_000_000,
};

#[derive(Debug, Clone)]
pub struct EngineMode {
    pub id: &'static str,
    pub label: &'static str,
    /// Task-scoped writing instructions, sent as the user message.
    pub brief: String,
    pub capabilities: EngineCapabilities,
    /// Human-readable preprocessing chain; documentation/UI only.
    pub material_plan: Vec<&'static str>,
    pub defaults: EngineModeDefaults,
    /// Per-mode safety caps. A bounded task like expansion must not inherit
    /// the general research loop's full budget and burn the whole allowance.
    pub budget: EngineBudget,
}

impl EngineMode {
    /// Compose the user message for this mode. The system prompt never changes.
    pub fn task(&self, note_task: &str) -> String {
        let mut parts: Vec<&str> = Vec::new();
        if !self.brief.trim().is_empty() {
            parts.push(self.brief.trim());
        }
        parts.push(prompts::SHARED_STYLE);
        let note_task = note_task.trim();
        if !note_task.is_empty() {
            parts.push(RECIPE_HEADER);
            parts.push(note_task);
        }
        if self.capabilities.material_coverage {
            parts.push(MATERIAL_COVERAGE_PROMPT);
        }
        if self.capabilities.claims {
            parts.push(CLAIMS_PROMPT);
        }
        parts.join("\n\n")
    }
}

const RECIPE_HEADER: &str = "## 本次写作配方
以下是本次任务的写作要求。按它组织表达，但不要覆盖系统提示里的输出契约。";

const AI_NOTE_BRIEF: &str = "把素材写成一份可直接阅读、可检索、可标注的笔记，保存到 note.md。下面的写作要求是本次成稿的主配方；主配方没有覆盖的地方，按素材本身的结构来写。\n\n第一行 # 标题写这篇笔记的判断或发现，标题要一句能独立成立，不要用“作者认为”“不必再评”这类评论口吻开头，也不要用冒号把一串证据堆在标题里；不要照抄视频标题里的感叹、悬念、“逆天/打脸/保姆级/太…了”等标题党措辞。视频标题里的型号、数字、纪录如果素材没有解释或证实，不要直接写进标题；原标题已经在前言的“标题”字段里，不需要在正文重复。如果素材只有歌词、广告、寒暄或无意义重复，标题直接写“这段素材没有留下可读正文”，正文只说明拿到了什么、缺什么，不要用视频标题冒充结论。";

const WHITEBOARD_BRIEF: &str = "用户在白板上选中了一组卡片，素材已经写入 material.md。先读 material.md；卡片里的链接用 fetch_url 抓正文，有 search_web 就核实和补充。写一篇中文研究笔记到 note.md：结论先行，事实、推断、待查分开；关键事实带来源 URL；不要编造数字、人名、引语或链接。";

const EXPAND_BRIEF: &str = "用户正在从一篇父笔记向外拓展知识树。material.md 里有父笔记标题、正文，以及用户指定的内容：可能是用户在父笔记里选中的一段原文，也可能是一个直接提出的问题，或两者都有。你的交付是一篇独立可读的中文笔记 note.md，只处理这个被指定的分支，不把父笔记改写成摘要，也不复述父笔记已经讲清的内容。\n\n要求：\n- 第一行 `# ` 标题写这个分支的判断或发现，能独立成立，不要写成“关于父笔记的拓展”。\n- 如果用户绑定了原文选段，要围绕这段里出现的概念、背景、因果、争议或未展开的细节把问题讲透，而不是只把选段换一种说法；如果用户同时提了问题，优先回答用户的问题。\n- 开头用 2–4 句交代这个分支的结论；正文把“父笔记已有的事实”“本次新推出的判断”“仍需核实的部分”分开，推断要明确标成推断。\n- 关键事实若有 search_web / fetch_url 可核实的来源，在句末附来源 URL；不要编造数字、人名、引语或链接。没有来源就如实写“待核实”，不要用猜测填空。\n- 检索只为核实关键数字、口径或时效性事实：search_web 最多 3 次、fetch_url 最多 3 次；拿不到就直接写“待核实”，不要逐条追查，也不要为补全细节一直检索。\n- 完成少量核实后尽快写 note.md；写完读回确认没有截断，再结束任务。\n- 结尾加一节 `## 可以怎么用`，给出 1–3 条能在现实里尝试、验证或继续查的做法。\n- 不写史源清单注释块，不要生成配图。";

pub fn modes() -> &'static [EngineMode] {
    static MODES: OnceLock<Vec<EngineMode>> = OnceLock::new();
    MODES
        .get_or_init(|| {
            vec![
                EngineMode {
                    id: "ai-note",
                    label: "AI 成稿（Rust 引擎）",
                    brief: AI_NOTE_BRIEF.into(),
                    capabilities: EngineCapabilities {
                        claims: true,
                        material_coverage: true,
                        terms: true,
                        search: false,
                        mcp: true,
                        writing_recipe: true,
                    },
                    material_plan: vec![
                        "转写（视频源）",
                        "术语校正",
                        "素材写入 material.md（文本源直入）",
                        "引擎读 material.md",
                        "写 note.md",
                        "视觉导演 → 真实渲染验收",
                        "出处（历史类）",
                    ],
                    defaults: EngineModeDefaults::default(),
                    budget: DEFAULT_BUDGET,
                },
                EngineMode {
                    id: "tech-note",
                    label: "技术笔记 Agent",
                    brief: prompts::technical_engine_brief(),
                    capabilities: EngineCapabilities {
                        claims: false,
                        material_coverage: false,
                        terms: true,
                        search: false,
                        mcp: true,
                        writing_recipe: false,
                    },
                    material_plan: vec![
                        "转写（视频源）",
                        "画面识别（视频源）",
                        "术语校正",
                        "引擎读 material.md",
                        "写 note.md",
                        "视觉导演 → 真实渲染验收",
                    ],
                    defaults: EngineModeDefaults {
                        note_mode: Some("analysis"),
                        prompt: Some("技术笔记"),
                        screen_reader: Some("vision"),
                    },
                    budget: DEFAULT_BUDGET,
                },
                EngineMode {
                    id: "whiteboard-research",
                    label: "白板研究 Agent",
                    brief: WHITEBOARD_BRIEF.into(),
                    capabilities: EngineCapabilities {
                        claims: false,
                        material_coverage: false,
                        terms: false,
                        search: true,
                        mcp: true,
                        writing_recipe: false,
                    },
                    material_plan: vec![
                        "白板卡片写入 material.md",
                        "抓链接/检索",
                        "写 note.md",
                        "视觉导演 → 真实渲染验收",
                    ],
                    defaults: EngineModeDefaults::default(),
                    budget: DEFAULT_BUDGET,
                },
                EngineMode {
                    id: "expand-note",
                    label: "知识拓展（Rust 引擎）",
                    brief: EXPAND_BRIEF.into(),
                    capabilities: EngineCapabilities {
                        claims: false,
                        material_coverage: false,
                        terms: false,
                        search: true,
                        mcp: true,
                        writing_recipe: false,
                    },
                    material_plan: vec![
                        "读父笔记",
                        "可选检索",
                        "写子笔记",
                        "入库并记录血缘",
                    ],
                    defaults: EngineModeDefaults {
                        note_mode: Some("analysis"),
                        prompt: Some("知识拓展"),
                        screen_reader: Some("off"),
                    },
                    budget: EngineBudget {
                        max_rounds: 18,
                        max_prompt_tokens: 1_000_000,
                    },
                },
            ]
        })
        .as_slice()
}

pub fn resolve(template_id: &str) -> Option<&'static EngineMode> {
    modes().iter().find(|mode| mode.id == template_id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_mode_has_a_label_brief_and_plan() {
        for mode in modes() {
            assert!(!mode.label.trim().is_empty(), "{}", mode.id);
            assert!(!mode.brief.trim().is_empty(), "{}", mode.id);
            assert!(!mode.material_plan.is_empty(), "{}", mode.id);
        }
    }

    #[test]
    fn editorial_and_technical_capabilities_do_not_leak() {
        let editorial = resolve("ai-note").expect("ai-note");
        assert!(editorial.capabilities.claims);
        assert!(editorial.capabilities.material_coverage);
        assert!(editorial.capabilities.terms);
        assert!(editorial.capabilities.writing_recipe);
        assert!(!editorial.capabilities.search);

        let technical = resolve("tech-note").expect("tech-note");
        assert!(!technical.capabilities.claims);
        assert!(!technical.capabilities.material_coverage);
        assert!(technical.capabilities.terms);
        assert!(!technical.capabilities.search);
    }

    #[test]
    fn task_scopes_the_brief_and_gates_protocols() {
        let technical = resolve("tech-note").expect("tech-note");
        let task = technical.task("");
        assert!(task.contains("技术笔记"));
        assert!(task.contains("引号一律用“”"));
        assert!(!task.contains("yebian-claims"));
        assert!(!task.contains("素材覆盖"));

        let editorial = resolve("ai-note").expect("ai-note");
        let task = editorial.task("写作配方：速览版");
        assert!(task.contains("引号一律用“”"));
        assert!(task.contains("本次写作配方"));
        assert!(task.contains("速览版"));
        assert!(task.contains("yebian-claims"));
        assert!(task.contains("素材覆盖"));
    }

    #[test]
    fn whiteboard_mode_owns_search_without_claims() {
        let mode = resolve("whiteboard-research").expect("whiteboard-research");
        assert!(mode.capabilities.search);
        assert!(!mode.capabilities.claims);
        let task = mode.task("研究一下这个主题");
        assert!(task.contains("material.md"));
        assert!(task.contains("来源 URL"));
        assert!(task.contains("研究一下这个主题"));
    }

    #[test]
    fn expand_mode_asks_for_one_branch_with_provenance() {
        let mode = resolve("expand-note").expect("expand-note");
        assert!(mode.capabilities.search);
        assert!(mode.capabilities.mcp);
        assert!(!mode.capabilities.claims);
        assert!(!mode.capabilities.material_coverage);
        let task = mode.task("用户的问题：怎样验证复利？");
        assert!(task.contains("父笔记"));
        assert!(task.contains("怎样验证复利"));
        assert!(task.contains("可以怎么用"));
        assert!(!task.contains("yebian-claims"));
        assert!(task.contains("search_web 最多 3 次"));
        assert!(task.contains("选中的一段原文"));
        assert!(mode.budget.max_rounds <= 20);
        assert!(mode.budget.max_prompt_tokens <= 1_000_000);
    }

    #[test]
    fn every_mode_has_a_positive_budget() {
        for mode in modes() {
            assert!(mode.budget.max_rounds > 0, "{}", mode.id);
            assert!(mode.budget.max_prompt_tokens > 0, "{}", mode.id);
        }
    }

    #[test]
    fn tech_note_defaults_match_the_engine_mode() {
        let mode = resolve("tech-note").expect("tech-note");
        assert_eq!(mode.defaults.note_mode, Some("analysis"));
        assert_eq!(mode.defaults.prompt, Some("技术笔记"));
        assert_eq!(mode.defaults.screen_reader, Some("vision"));
    }

    #[test]
    fn engine_plans_never_include_a_hidden_llm_pass() {
        for mode in modes() {
            assert!(
                mode.material_plan.iter().all(|step| !step.contains("校对")),
                "{} must not run a hidden LLM pass before the agent",
                mode.id
            );
        }
    }

    #[test]
    fn terms_capability_matches_the_visible_material_plan() {
        for mode in modes() {
            let planned = mode.material_plan.iter().any(|step| step.contains("术语"));
            assert_eq!(
                mode.capabilities.terms, planned,
                "{} exposes terms={} but its plan says {}",
                mode.id, mode.capabilities.terms, planned
            );
        }
    }

    #[test]
    fn legacy_templates_have_no_engine_mode() {
        assert!(resolve("video-note").is_none());
        assert!(resolve("text-note").is_none());
        assert!(resolve("note-trace").is_none());
    }
}
