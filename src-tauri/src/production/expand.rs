//! Knowledge expansion: grow a note tree from a selected excerpt or a question.
//!
//! The parent note stays untouched and readable; a branch becomes a new
//! standalone note. The reader either selects a passage in the article or asks
//! a free-form question. Lineage lives in front matter (`父笔记ID` / `根笔记ID` /
//! `分支问题` / `分支引用` / `分支层级`), so moving a file or rebuilding the index
//! never breaks the tree. This follows the "source stays immutable + derived
//! pages carry provenance" split from the LLM Wiki / claude-obsidian pattern.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use super::{JobOptions, SourceSpec, StartJobRequest};
use super::note_engine::NoteContract;

const MAX_PARENT_CHARS: usize = 36_000;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ExpandStartInput {
    pub parent_id: String,
    #[serde(default)]
    pub parent_path: String,
    #[serde(default)]
    pub title: String,
    /// Free-form question typed by the reader; may be empty when the branch is
    /// anchored to a selected excerpt instead.
    #[serde(default)]
    pub question: String,
    /// The exact excerpt selected in the parent note, when the reader asked to
    /// go deeper on a specific part of the article.
    #[serde(default)]
    pub quote: String,
    /// Block id of the first selected segment, kept for future anchor checks.
    #[serde(default)]
    pub block_id: String,
    #[serde(default)]
    pub why: String,
    #[serde(default)]
    pub extra: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ExpandNode {
    pub id: String,
    pub rel_path: String,
    pub title: String,
    pub parent_id: String,
    pub question: String,
    #[serde(default)]
    pub quote: String,
    #[serde(default)]
    pub block_id: String,
    #[serde(default)]
    pub why: String,
    pub depth: u32,
    pub created_at: i64,
    #[serde(default)]
    pub job_id: String,
    /// `open` (empty body), `progress` (has body, not resolved), or `resolved`.
    #[serde(default)]
    pub state: String,
    /// Stable sibling position. Zero marks an older node that predates order.
    #[serde(default)]
    pub order: i64,
    pub is_current: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ExpandTree {
    pub root_id: String,
    pub root_title: String,
    pub current_id: String,
    pub nodes: Vec<ExpandNode>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ExpandPromotedChild {
    pub id: String,
    pub rel_path: String,
    pub previous_parent_id: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExpandDeleteResult {
    pub deleted: Vec<crate::ops::DeletedEntry>,
    pub promoted: Vec<ExpandPromotedChild>,
}

/// Input for creating a blank child-question note immediately (no model call).
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ExpandCreateInput {
    pub parent_id: String,
    #[serde(default)]
    pub parent_path: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub question: String,
    #[serde(default)]
    pub quote: String,
    #[serde(default)]
    pub block_id: String,
    /// One submission uses one key; retries with the same key return the same
    /// note instead of creating a duplicate when a response was lost.
    #[serde(default)]
    pub request_key: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ExpandCreated {
    pub id: String,
    pub rel_path: String,
    pub title: String,
    pub parent_id: String,
    pub depth: u32,
    pub order: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ExpandSearchHit {
    pub id: String,
    pub rel_path: String,
    pub title: String,
    pub question: String,
    pub state: String,
    pub snippet: String,
    pub matched_in: String,
    pub is_current: bool,
    pub depth: u32,
}

pub struct NoteSource {
    pub id: String,
    pub rel_path: String,
    pub abs_path: PathBuf,
    pub title: String,
    pub folder: String,
    pub body: String,
    pub root_id: String,
    pub root_title: String,
    pub depth: u32,
}

impl NoteSource {
    fn from_raw(root: &Path, path: &Path, rel_path: String, raw: &str) -> Option<Self> {
        let mtime = crate::vault::mtime_ms(path);
        let parsed = crate::vault::parse_file_at(path, root, mtime)?;
        let id = parsed.front_id.clone().unwrap_or_else(|| parsed.id.clone());
        if id.trim().is_empty() {
            return None;
        }
        let scalar = |key: &str| {
            crate::vault::front_scalar_of(raw, key)
                .map(|value| value.trim().to_string())
                .filter(|value| !value.is_empty())
        };
        let title = if parsed.title.trim().is_empty() {
            path.file_stem()
                .map(|value| value.to_string_lossy().to_string())
                .unwrap_or_else(|| "未命名".to_string())
        } else {
            parsed.title.clone()
        };
        let root_id = scalar("根笔记ID").unwrap_or_else(|| id.clone());
        let root_title = scalar("根笔记标题").unwrap_or_else(|| title.clone());
        let depth = scalar("分支层级")
            .and_then(|value| value.parse::<u32>().ok())
            .unwrap_or(0);
        let folder = rel_path
            .rsplit_once('/')
            .map(|(folder, _)| folder.to_string())
            .unwrap_or_default();
        Some(Self {
            id,
            rel_path,
            abs_path: path.to_path_buf(),
            title,
            folder,
            body: parsed.body,
            root_id,
            root_title,
            depth,
        })
    }
}

/// Load the note a command was issued from. A relative path is authoritative
/// when supplied (it disambiguates duplicate front-matter ids); otherwise we
/// fall back to a vault scan by id.
pub fn load_note(root: &Path, note_id: &str, note_path: &str) -> Result<NoteSource, String> {
    let note_path = note_path.trim().replace('\\', "/");
    if !note_path.is_empty() {
        let path = crate::ops::resolve_rel(root, &note_path)?;
        if path.is_file() {
            if let Ok(raw) = fs::read_to_string(&path) {
                let rel = crate::vault::rel_path(&path, root);
                if let Some(source) = NoteSource::from_raw(root, &path, rel, &raw) {
                    return Ok(source);
                }
            }
        }
    }
    let wanted = note_id.trim();
    if wanted.is_empty() {
        return Err("缺少笔记 id".into());
    }
    for path in crate::vault::walk_notes(root) {
        let Ok(raw) = fs::read_to_string(&path) else {
            continue;
        };
        let rel = crate::vault::rel_path(&path, root);
        let id = crate::vault::front_id_of(&raw).unwrap_or_else(|| crate::vault::note_id(&rel));
        if id != wanted {
            continue;
        }
        if let Some(source) = NoteSource::from_raw(root, &path, rel, &raw) {
            return Ok(source);
        }
    }
    Err("找不到这篇笔记，可能已被移动或删除".into())
}

fn clip_chars(text: &str, limit: usize) -> String {
    if text.chars().count() <= limit {
        return text.to_string();
    }
    let clipped: String = text.chars().take(limit).collect();
    format!("{clipped}\n\n（原文较长，以上为前 {limit} 字。）")
}

/// Pick the output contract from what the reader actually asked for. A short
/// factual lookup ("find the project address") must not inherit the full-note
/// template; a passage-bound question or a "how/why" question gets a focused
/// note; only clearly open-ended questions become a deep branch.
pub fn classify_contract(question: &str, quote: &str) -> NoteContract {
    let question = question.trim();
    let lower = question.to_lowercase();
    if question.is_empty() {
        return if quote.trim().is_empty() {
            NoteContract::ExpandDeep
        } else {
            NoteContract::ExpandExplain
        };
    }
    let fact_words = [
        "地址", "链接", "网址", "官网", "github", "仓库", "repo", "项目名", "叫什么", "英文名",
        "全称", "缩写", "定义", "是什么", "是谁", "哪里", "哪儿", "哪一年", "什么时候",
        "多少钱", "多大", "多少", "作者", "谁写", "发布", "版本",
    ];
    let deep_words = [
        "为什么", "如何", "怎么", "怎样", "机制", "原理", "区别", "对比", "哪些", "分析", "评价",
        "影响", "意义", "是否", "能否", "能不能", "是不是", "推导", "论证", "体系", "取舍",
    ];
    let deep = deep_words.iter().any(|word| question.contains(word));
    let fact = fact_words.iter().any(|word| lower.contains(word));
    if fact && !deep && question.chars().count() <= 48 {
        return NoteContract::ExpandFact;
    }
    if !deep && !quote.trim().is_empty() && question.chars().count() <= 48 {
        return NoteContract::ExpandExplain;
    }
    if !deep && !fact && question.chars().count() <= 24 {
        return NoteContract::ExpandFact;
    }
    NoteContract::ExpandDeep
}

/// Build the job request for one branch. The parent note is copied into
/// the job material (read-only) and its stable id is persisted first so later
/// renames cannot orphan the lineage.
pub fn build_request(root: &Path, input: &ExpandStartInput) -> Result<StartJobRequest, String> {
    let question = input.question.trim();
    let quote = input.quote.trim();
    if question.is_empty() && quote.is_empty() {
        return Err("请先在原文里选中一段，或者写下你想了解的问题".into());
    }
    if question.chars().count() > 600 {
        return Err("分支问题最多 600 字".into());
    }
    if quote.chars().count() > 2_000 {
        return Err("选中的原文太长，请缩小范围后再拓展".into());
    }
    let block_id = input.block_id.trim();
    if block_id.chars().count() > 120 {
        return Err("原文锚点格式不正确".into());
    }
    let why = input.why.trim();
    let extra = input.extra.trim();
    if extra.chars().count() > 4000 {
        return Err("补充要求最多 4000 字".into());
    }
    let parent = load_note(root, &input.parent_id, &input.parent_path)?;
    if parent.body.trim().is_empty() {
        return Err("父笔记正文为空，无法拓展".into());
    }
    let sibling_order = next_child_order(root, &parent.id);
    // The reader's excerpt is taken directly from the rendered note in the UI.
    // Do not re-find it in raw Markdown: rendering strips bold/italic markers,
    // link syntax and adds list markers, so substring checks reject valid
    // selections. Length/shape checks above are the only validation needed.
    crate::vault::ensure_id(&parent.abs_path, &parent.id)
        .map_err(|error| format!("无法固定父笔记 id：{error}"))?;

    let title = {
        let raw = input.title.trim().trim_matches(|ch| matches!(ch, '"' | '\'' | '“' | '”'));
        if raw.is_empty() {
            if !question.is_empty() {
                question.chars().take(40).collect::<String>()
            } else {
                let stem: String = quote
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" ")
                    .chars()
                    .take(32)
                    .collect();
                format!("延伸：{stem}")
            }
        } else {
            raw.chars().take(80).collect::<String>()
        }
    };
    let root_id = if parent.root_id.trim().is_empty() || parent.root_id == parent.id {
        parent.id.clone()
    } else {
        parent.root_id.clone()
    };
    let root_title = if root_id == parent.id {
        parent.title.clone()
    } else {
        parent.root_title.clone()
    };
    let depth = parent.depth.saturating_add(1).clamp(1, 32);
    let contract = classify_contract(question, quote);

    let mut material = String::new();
    material.push_str("## 本次拓展任务\n");
    material.push_str(&format!("父笔记：《{}》\n", parent.title));
    if !quote.is_empty() {
        material.push_str("用户在父笔记中选中的原文：\n> ");
        material.push_str(&quote.replace('\n', "\n> "));
        material.push('\n');
    }
    if !question.is_empty() {
        material.push_str(&format!("用户的问题：{question}\n"));
    } else {
        material.push_str("用户没有另写问题，只想把上面这段原文讲得更透彻。\n");
    }
    if !why.is_empty() {
        material.push_str(&format!("分处理由：{why}\n"));
    }
    if !extra.is_empty() {
        material.push_str(&format!("用户补充要求：{extra}\n"));
    }
    material.push_str("\n## 父笔记正文\n\n");
    material.push_str(&clip_chars(&parent.body, MAX_PARENT_CHARS));

    let mut note_task = String::from("本次只拓展一个分支。\n");
    if !quote.is_empty() {
        note_task.push_str(&format!(
            "用户在父笔记中选中了下面这段原文，希望更充分地理解它：\n「{}」\n",
            quote.replace('\n', " ")
        ));
    }
    if !question.is_empty() {
        note_task.push_str(&format!("用户的问题：{question}\n"));
    } else {
        note_task.push_str(
            "用户没有额外限定问题：请围绕这段原文里出现的概念、背景、因果或没有展开的细节，挑最值得补充的部分讲透，不要泛泛复述父笔记。\n",
        );
    }
    if !why.is_empty() {
        note_task.push_str(&format!("分处理由：{why}\n"));
    }
    if !extra.is_empty() {
        note_task.push_str(&format!("用户补充要求：{extra}\n"));
    }
    note_task.push_str(
        "只回答这个分支（或把选中的这一段讲透），不重复父笔记已经讲清的内容。\n\
篇幅跟着问题走：用户只是要一个具体事实、地址、名称或一句解释时，用短笔记直接回答并给出来源，不要套完整结构；只有在追问需要展开的观点、机制、取舍或做法时，才按“事实 / 判断 / 待核实”展开，并加「## 可以怎么用」。不要为了凑结构或凑字数扩写。\n\
标题保持简短（不超过 24 字），文件名会直接用它。",
    );
    match contract {
        NoteContract::ExpandFact => note_task.push_str(
            "\n这是一次事实类短问答：只写不超过 1200 字的短笔记，开头直接给答案和来源，不要套“事实 / 判断 / 仍待核实 / 可以怎么用”的完整笔记结构。",
        ),
        NoteContract::ExpandExplain => note_task.push_str(
            "\n这是解释选段：聚焦把选中的原文或用户问题讲清楚，不超过 3500 字；只有确实可执行时才写“可以怎么用”。",
        ),
        NoteContract::ExpandDeep => note_task.push_str(
            "\n这是深入分支：可以展开成完整笔记，但保持克制，不把父笔记改写成摘要。",
        ),
        _ => {}
    }

    Ok(StartJobRequest {
        template_id: "expand-note".into(),
        title,
        source: SourceSpec {
            kind: "text".into(),
            text: material,
            ..SourceSpec::default()
        },
        options: JobOptions {
            prompt: "知识拓展".into(),
            note_task,
            destination: "folder".into(),
            // A parent at the vault root has no folder string; "." keeps the
            // child beside it instead of falling into the legacy ScribeFlow/.
            folder: if parent.folder.trim().is_empty() {
                ".".into()
            } else {
                parent.folder.clone()
            },
            expand_parent_id: parent.id.clone(),
            expand_parent_title: parent.title.clone(),
            expand_root_id: root_id,
            expand_root_title: root_title,
            expand_question: question.to_string(),
            expand_quote: quote.to_string(),
            expand_block_id: block_id.to_string(),
            expand_why: why.to_string(),
            expand_depth: depth,
            expand_order: sibling_order,
            expand_contract: contract.as_str().into(),
            ..JobOptions::default()
        },
    })
}

struct ScannedNode {
    id: String,
    rel_path: String,
    title: String,
    parent_id: String,
    root_id: String,
    question: String,
    quote: String,
    block_id: String,
    why: String,
    depth: u32,
    created_at: i64,
    job_id: String,
    state: String,
    order: i64,
}

fn yaml_string(value: &str) -> String {
    serde_json::to_string(value).unwrap_or_else(|_| "\"\"".into())
}

fn body_has_content(body: &str) -> bool {
    let mut skip_title = true;
    for line in body.lines() {
        let text = line.trim();
        if text.is_empty() {
            continue;
        }
        if skip_title && text.starts_with("# ") {
            skip_title = false;
            continue;
        }
        return true;
    }
    false
}

fn node_state(raw: &str, body: &str) -> String {
    let stored = crate::vault::front_scalar_of(raw, "分支状态").unwrap_or_default();
    if stored.trim() == "已解决" || stored.trim().eq_ignore_ascii_case("resolved") {
        return "resolved".into();
    }
    if body_has_content(body) {
        "progress".into()
    } else {
        "open".into()
    }
}

fn scan_nodes(root: &Path) -> Vec<ScannedNode> {
    let mut scanned = Vec::new();
    for path in crate::vault::walk_notes(root) {
        let Ok(raw) = fs::read_to_string(&path) else {
            continue;
        };
        let rel = crate::vault::rel_path(&path, root);
        let id = crate::vault::front_id_of(&raw).unwrap_or_else(|| crate::vault::note_id(&rel));
        let title = crate::vault::front_scalar_of(&raw, "标题")
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| {
                path.file_stem()
                    .map(|value| value.to_string_lossy().to_string())
                    .unwrap_or_else(|| "未命名".to_string())
            });
        let body = crate::outbox::body_only(&raw);
        scanned.push(ScannedNode {
            id,
            rel_path: rel,
            title,
            parent_id: crate::vault::front_scalar_of(&raw, "父笔记ID").unwrap_or_default(),
            root_id: crate::vault::front_scalar_of(&raw, "根笔记ID").unwrap_or_default(),
            question: crate::vault::front_scalar_of(&raw, "分支问题").unwrap_or_default(),
            quote: crate::vault::front_scalar_of(&raw, "分支引用").unwrap_or_default(),
            block_id: crate::vault::front_scalar_of(&raw, "分支引用块").unwrap_or_default(),
            why: crate::vault::front_scalar_of(&raw, "分支理由").unwrap_or_default(),
            depth: crate::vault::front_scalar_of(&raw, "分支层级")
                .and_then(|value| value.parse::<u32>().ok())
                .unwrap_or(0),
            created_at: crate::vault::mtime_ms(&path),
            job_id: crate::vault::front_scalar_of(&raw, "来源任务").unwrap_or_default(),
            state: node_state(&raw, body),
            order: crate::vault::front_scalar_of(&raw, "分支顺序")
                .and_then(|value| value.parse::<i64>().ok())
                .unwrap_or(0),
        });
    }
    scanned
}

/// New siblings always go to the end. Older nodes without an explicit order
/// sort before explicitly ordered ones, so their zero never collides with a
/// freshly allocated positive position.
fn next_child_order(root: &Path, parent_id: &str) -> i64 {
    let scanned = scan_nodes(root);
    let siblings: Vec<&ScannedNode> = scanned
        .iter()
        .filter(|node| node.parent_id == parent_id && !parent_id.trim().is_empty())
        .collect();
    let max_order = siblings.iter().map(|node| node.order).max().unwrap_or(0);
    if max_order > 0 {
        max_order + 1
    } else {
        siblings.len() as i64 + 1
    }
}

/// Rebuild the virtual tree from note front matter. It never writes files and
/// works after a note is moved (the stable id travels with the file).
pub fn tree(root: &Path, note_id: &str, note_path: &str) -> Result<ExpandTree, String> {
    let note_path = note_path.trim().replace('\\', "/");
    let scanned = scan_nodes(root);

    // Prefer the explicit path: duplicate copies share front-matter ids.
    let current_index = scanned
        .iter()
        .position(|node| !note_path.is_empty() && node.rel_path == note_path)
        .or_else(|| {
            (!note_id.trim().is_empty())
                .then(|| scanned.iter().position(|node| node.id == note_id.trim()))
                .flatten()
        });
    let Some(current_index) = current_index else {
        if let Ok(source) = load_note(root, note_id, &note_path) {
            return Ok(ExpandTree {
                root_id: source.root_id.clone(),
                root_title: source.root_title.clone(),
                current_id: source.id.clone(),
                nodes: vec![ExpandNode {
                    id: source.id,
                    rel_path: source.rel_path,
                    title: source.title,
                    parent_id: String::new(),
                    question: String::new(),
                    quote: String::new(),
                    block_id: String::new(),
                    why: String::new(),
                    depth: 0,
                    created_at: 0,
                    job_id: String::new(),
                    state: "open".into(),
                    order: 0,
                    is_current: true,
                }],
            });
        }
        return Err("找不到这篇笔记，可能已被移动或删除".into());
    };
    let current_id = scanned[current_index].id.clone();
    let by_id: HashMap<&str, usize> = scanned
        .iter()
        .enumerate()
        .map(|(index, node)| (node.id.as_str(), index))
        .collect();

    // Find the top-most ancestor by declared root first, then by parent links.
    let mut root_id = {
        let declared = scanned[current_index].root_id.trim();
        if !declared.is_empty() {
            declared.to_string()
        } else {
            current_id.clone()
        }
    };
    if scanned[current_index].root_id.trim().is_empty() {
        let mut cursor = current_index;
        let mut seen: HashSet<&str> = HashSet::new();
        while let Some(parent_id) = Some(scanned[cursor].parent_id.as_str()).filter(|value| !value.is_empty()) {
            if !seen.insert(parent_id) {
                break;
            }
            match by_id.get(parent_id) {
                Some(index) => {
                    root_id = scanned[*index].id.clone();
                    cursor = *index;
                    if root_id == parent_id && scanned[cursor].parent_id.is_empty() {
                        break;
                    }
                }
                None => {
                    root_id = parent_id.to_string();
                    break;
                }
            }
        }
    }
    let mut selected: HashSet<usize> = HashSet::new();
    for (index, node) in scanned.iter().enumerate() {
        if node.id == root_id
            || node.root_id == root_id
            || node.id == current_id
            || node.parent_id == root_id
        {
            selected.insert(index);
        }
    }
    // Include any descendant whose parent chain reaches a selected node even
    // when an older node lacks 根笔记ID.
    loop {
        let before = selected.len();
        for (index, node) in scanned.iter().enumerate() {
            if selected.contains(&index) || node.parent_id.is_empty() {
                continue;
            }
            if by_id
                .get(node.parent_id.as_str())
                .is_some_and(|parent| selected.contains(parent))
            {
                selected.insert(index);
            }
        }
        if selected.len() == before {
            break;
        }
    }

    let mut nodes: Vec<ExpandNode> = selected
        .into_iter()
        .map(|index| {
            let node = &scanned[index];
            let mut depth = node.depth;
            if depth == 0 && node.parent_id != node.id {
                let mut cursor = by_id.get(node.parent_id.as_str()).copied();
                let mut hops = 0u32;
                while let Some(parent) = cursor {
                    hops += 1;
                    if scanned[parent].parent_id.is_empty() || hops >= 32 {
                        break;
                    }
                    cursor = by_id.get(scanned[parent].parent_id.as_str()).copied();
                }
                if hops > 0 {
                    depth = hops;
                }
            }
            ExpandNode {
                id: node.id.clone(),
                rel_path: node.rel_path.clone(),
                title: node.title.clone(),
                parent_id: node.parent_id.clone(),
                question: node.question.clone(),
                quote: node.quote.clone(),
                block_id: node.block_id.clone(),
                why: node.why.clone(),
                depth,
                created_at: node.created_at,
                job_id: node.job_id.clone(),
                state: node.state.clone(),
                order: node.order,
                is_current: node.id == current_id
                    && (note_path.is_empty() || node.rel_path == scanned[current_index].rel_path),
            }
        })
        .collect();
    nodes.sort_by(|left, right| {
        let left_rank = i64::from(left.order > 0);
        let right_rank = i64::from(right.order > 0);
        left.depth
            .cmp(&right.depth)
            .then(left_rank.cmp(&right_rank))
            .then(left.order.cmp(&right.order))
            .then(left.created_at.cmp(&right.created_at))
            .then(left.title.cmp(&right.title))
    });
    let root_title = scanned
        .iter()
        .find(|node| node.id == root_id)
        .map(|node| node.title.clone())
        .or_else(|| {
            nodes
                .iter()
                .find(|node| node.id == root_id)
                .map(|node| node.title.clone())
        })
        .unwrap_or_else(|| "知识树".to_string());
    Ok(ExpandTree {
        root_id,
        root_title,
        current_id,
        nodes,
    })
}

#[derive(Debug, Clone)]
struct FrontUpdate {
    key: String,
    value: Option<String>,
}

fn front_string(key: &str, value: &str) -> FrontUpdate {
    FrontUpdate {
        key: key.into(),
        value: Some(yaml_string(value)),
    }
}

fn front_raw(key: &str, value: impl ToString) -> FrontUpdate {
    FrontUpdate {
        key: key.into(),
        value: Some(value.to_string()),
    }
}

fn front_remove(key: &str) -> FrontUpdate {
    FrontUpdate {
        key: key.into(),
        value: None,
    }
}

/// Rewrites only top-level scalar fields in the opening front-matter block.
/// The body is copied byte-for-byte; existing unrelated fields and their order
/// are preserved so hand-written metadata survives a tree operation.
fn rewrite_front_matter(raw: &str, updates: &[FrontUpdate]) -> String {
    let bom = if raw.starts_with('\u{feff}') { "\u{feff}" } else { "" };
    let content = raw.strip_prefix('\u{feff}').unwrap_or(raw);
    let lines: Vec<&str> = content.split_inclusive('\n').collect();
    let is_delimiter = |line: &str| line.trim_end_matches(['\r', '\n']).trim() == "---";
    let has_front = lines.first().map(|line| is_delimiter(line)).unwrap_or(false);
    let close = has_front
        .then(|| lines.iter().enumerate().skip(1).find(|(_, line)| is_delimiter(line)).map(|(index, _)| index))
        .flatten();
    let Some(close) = close else {
        let eol = if content.contains("\r\n") { "\r\n" } else { "\n" };
        let mut fields: Vec<String> = Vec::new();
        for update in updates {
            if let Some(value) = &update.value {
                fields.push(format!("{}: {value}", update.key));
            }
        }
        return format!(
            "{bom}---{eol}{}{eol}---{eol}{eol}{content}",
            fields.join(eol)
        );
    };
    let eol = if lines.first().is_some_and(|line| line.ends_with("\r\n")) {
        "\r\n"
    } else {
        "\n"
    };
    let mut front: Vec<String> = lines[1..close]
        .iter()
        .map(|line| line.trim_end_matches('\n').trim_end_matches('\r').to_string())
        .collect();
    for update in updates {
        let index = front.iter().position(|line| {
            line.split_once(':')
                .is_some_and(|(key, _)| key.trim() == update.key)
        });
        match (index, &update.value) {
            (Some(index), Some(value)) => front[index] = format!("{}: {value}", update.key),
            (Some(index), None) => {
                front.remove(index);
            }
            (None, Some(value)) => front.push(format!("{}: {value}", update.key)),
            (None, None) => {}
        }
    }
    let closing = lines[close];
    let body = lines[close + 1..].concat();
    format!(
        "{bom}---{eol}{}{eol}{closing}{body}",
        front.join(eol)
    )
}

fn abs_note_path(root: &Path, rel_path: &str) -> PathBuf {
    root.join(rel_path.replace('/', std::path::MAIN_SEPARATOR_STR))
}

fn find_node_index(scanned: &[ScannedNode], note_id: &str, note_path: &str) -> Option<usize> {
    let wanted_path = note_path.trim().replace('\\', "/");
    if !wanted_path.is_empty() {
        if let Some(index) = scanned.iter().position(|node| node.rel_path == wanted_path) {
            return Some(index);
        }
    }
    let wanted_id = note_id.trim();
    (!wanted_id.is_empty())
        .then(|| scanned.iter().position(|node| node.id == wanted_id))
        .flatten()
}

fn node_map(scanned: &[ScannedNode]) -> HashMap<&str, usize> {
    scanned
        .iter()
        .enumerate()
        .map(|(index, node)| (node.id.as_str(), index))
        .collect()
}

fn canonical_lineage(
    scanned: &[ScannedNode],
    by_id: &HashMap<&str, usize>,
    index: usize,
) -> (usize, u32) {
    let mut current = index;
    let mut depth = 0u32;
    let mut seen: HashSet<usize> = HashSet::new();
    seen.insert(current);
    while let Some(parent_index) = by_id.get(scanned[current].parent_id.trim()).copied() {
        if !seen.insert(parent_index) {
            break;
        }
        current = parent_index;
        depth += 1;
    }
    (current, depth)
}

/// The selected node followed by all of its descendants, paired with distance
/// from the selected node. A visited set also stops malformed self-cycles.
fn subtree_with_depth(scanned: &[ScannedNode], root_index: usize) -> Vec<(usize, u32)> {
    let mut children: HashMap<&str, Vec<usize>> = HashMap::new();
    for (index, node) in scanned.iter().enumerate() {
        if !node.parent_id.trim().is_empty() {
            children.entry(node.parent_id.as_str()).or_default().push(index);
        }
    }
    let mut rows = vec![(root_index, 0u32)];
    let mut seen: HashSet<usize> = HashSet::new();
    seen.insert(root_index);
    let mut cursor = 0usize;
    while cursor < rows.len() {
        let (index, depth) = rows[cursor];
        cursor += 1;
        let Some(kids) = children.get(scanned[index].id.as_str()) else {
            continue;
        };
        for &kid in kids {
            if seen.insert(kid) {
                rows.push((kid, depth + 1));
            }
        }
    }
    rows
}

fn apply_changes(
    root: &Path,
    changes: &[(String, String)],
) -> Result<Vec<(String, String)>, String> {
    let mut originals: Vec<(String, String)> = Vec::with_capacity(changes.len());
    for (rel_path, _) in changes {
        let raw = fs::read_to_string(abs_note_path(root, rel_path))
            .map_err(|error| format!("读取《{rel_path}》失败：{error}"))?;
        originals.push((rel_path.clone(), raw));
    }
    for (index, (rel_path, updated)) in changes.iter().enumerate() {
        if let Err(error) = crate::vault::write_atomic(&abs_note_path(root, rel_path), updated) {
            for (old_rel, old_raw) in originals.iter().take(index) {
                let _ = crate::vault::write_atomic(&abs_note_path(root, old_rel), old_raw);
            }
            return Err(format!("写入《{rel_path}》失败：{error}"));
        }
    }
    Ok(originals)
}

fn restore_originals(root: &Path, originals: &[(String, String)]) {
    for (rel_path, raw) in originals {
        let _ = crate::vault::write_atomic(&abs_note_path(root, rel_path), raw);
    }
}

fn detach_changes(
    root: &Path,
    scanned: &[ScannedNode],
    root_index: usize,
) -> Result<Vec<(String, String)>, String> {
    let subtree = subtree_with_depth(scanned, root_index);
    let root_node = &scanned[root_index];
    let mut changes = Vec::with_capacity(subtree.len());
    for (index, distance) in subtree {
        let node = &scanned[index];
        let raw = fs::read_to_string(abs_note_path(root, &node.rel_path))
            .map_err(|error| format!("读取《{}》失败：{error}", node.rel_path))?;
        let mut updates = vec![
            front_string("id", &node.id),
            front_string("根笔记ID", &root_node.id),
            front_string("根笔记标题", &root_node.title),
        ];
        if distance == 0 {
            updates.push(front_remove("父笔记ID"));
            updates.push(front_remove("父笔记"));
            updates.push(front_remove("分支顺序"));
            updates.push(front_remove("分支层级"));
        } else {
            updates.push(front_raw("分支层级", distance));
        }
        changes.push((node.rel_path.clone(), rewrite_front_matter(&raw, &updates)));
    }
    Ok(changes)
}

/// Mark one branch solved or reopen it. Solving is explicit; clearing the
/// marker derives `progress` or `open` from whether the body has content.
pub fn set_status(
    root: &Path,
    note_id: &str,
    note_path: &str,
    resolved: bool,
) -> Result<(), String> {
    let scanned = scan_nodes(root);
    let index =
        find_node_index(&scanned, note_id, note_path).ok_or_else(|| "找不到这条子问题".to_string())?;
    let node = &scanned[index];
    let path = abs_note_path(root, &node.rel_path);
    let raw = fs::read_to_string(&path).map_err(|error| error.to_string())?;
    let update = if resolved {
        front_string("分支状态", "已解决")
    } else {
        front_remove("分支状态")
    };
    crate::vault::write_atomic(&path, &rewrite_front_matter(&raw, &[update]))
}

/// Persist one complete sibling order. The caller sends every sibling so a
/// stale panel cannot silently produce a partial permutation.
pub fn reorder_children(root: &Path, parent_id: &str, note_ids: &[String]) -> Result<(), String> {
    let parent_id = parent_id.trim();
    if parent_id.is_empty() {
        return Err("缺少父笔记".into());
    }
    let scanned = scan_nodes(root);
    let siblings: Vec<&ScannedNode> = scanned
        .iter()
        .filter(|node| node.parent_id == parent_id)
        .collect();
    if siblings.len() != note_ids.len() {
        return Err("知识树刚刚发生变化，请刷新后再试".into());
    }
    let mut unique: HashSet<&str> = HashSet::new();
    for id in note_ids {
        if !unique.insert(id.as_str()) {
            return Err("排序列表里有重复的问题".into());
        }
    }
    let mut ordered: Vec<&ScannedNode> = Vec::with_capacity(note_ids.len());
    for id in note_ids {
        let node = siblings
            .iter()
            .find(|node| node.id == *id)
            .ok_or_else(|| "知识树刚刚发生变化，请刷新后再试".to_string())?;
        ordered.push(node);
    }
    let mut changes = Vec::with_capacity(ordered.len());
    for (index, node) in ordered.iter().enumerate() {
        let raw = fs::read_to_string(abs_note_path(root, &node.rel_path))
            .map_err(|error| format!("读取《{}》失败：{error}", node.rel_path))?;
        changes.push((
            node.rel_path.clone(),
            rewrite_front_matter(&raw, &[front_raw("分支顺序", index + 1)]),
        ));
    }
    apply_changes(root, &changes).map(|_| ())
}

/// Change a node's parent (or detach it), updating root ids and depths for the
/// whole moved subtree in one rollback-capable write transaction.
pub fn reparent(
    root: &Path,
    note_id: &str,
    note_path: &str,
    new_parent_id: &str,
    new_parent_path: &str,
) -> Result<(), String> {
    let scanned = scan_nodes(root);
    let Some(target_index) = find_node_index(&scanned, note_id, note_path) else {
        return Err("找不到要移动的子问题".into());
    };
    let by_id = node_map(&scanned);
    let subtree = subtree_with_depth(&scanned, target_index);
    let new_parent_id = new_parent_id.trim();
    let parent_index = if new_parent_id.is_empty() && new_parent_path.trim().is_empty() {
        None
    } else {
        let index = find_node_index(&scanned, new_parent_id, new_parent_path)
            .ok_or_else(|| "找不到新的父笔记，可能已被移动或删除".to_string())?;
        if subtree.iter().any(|(node_index, _)| *node_index == index) {
            return Err("不能把笔记移动到自己或它的子问题下面".into());
        }
        Some(index)
    };
    let (root_index, target_depth, parent_title, parent_order) =
        if let Some(parent_index) = parent_index {
            let (root_index, parent_depth) = canonical_lineage(&scanned, &by_id, parent_index);
            let siblings = scanned.iter().enumerate().filter(|(index, node)| {
                node.parent_id == scanned[parent_index].id
                    && !subtree.iter().any(|(sub_index, _)| sub_index == index)
            });
            let sibling_count = siblings.clone().count();
            let max_order = siblings.map(|(_, node)| node.order).max().unwrap_or(0);
            let order = if max_order > 0 {
                max_order + 1
            } else {
                sibling_count as i64 + 1
            };
            (
                root_index,
                parent_depth + 1,
                Some(scanned[parent_index].title.clone()),
                Some(order),
            )
        } else {
            (target_index, 0, None, None)
        };
    let root_node = &scanned[root_index];
    let mut changes: Vec<(String, String)> = Vec::with_capacity(subtree.len() + 1);
    for (index, distance) in &subtree {
        let node = &scanned[*index];
        let raw = fs::read_to_string(abs_note_path(root, &node.rel_path))
            .map_err(|error| format!("读取《{}》失败：{error}", node.rel_path))?;
        let depth = target_depth + *distance;
        let mut updates = vec![
            front_string("id", &node.id),
            front_string("根笔记ID", &root_node.id),
            front_string("根笔记标题", &root_node.title),
        ];
        if depth == 0 {
            updates.push(front_remove("分支层级"));
        } else {
            updates.push(front_raw("分支层级", depth));
        }
        if *index == target_index {
            if let Some(parent_index) = parent_index {
                updates.push(front_string("父笔记ID", &scanned[parent_index].id));
                updates.push(front_string(
                    "父笔记",
                    parent_title.as_deref().unwrap_or_default(),
                ));
                if let Some(order) = parent_order {
                    updates.push(front_raw("分支顺序", order));
                }
            } else {
                updates.push(front_remove("父笔记ID"));
                updates.push(front_remove("父笔记"));
                updates.push(front_remove("分支顺序"));
            }
        }
        changes.push((node.rel_path.clone(), rewrite_front_matter(&raw, &updates)));
    }
    if let Some(parent_index) = parent_index {
        let parent = &scanned[parent_index];
        let parent_abs = abs_note_path(root, &parent.rel_path);
        let raw = fs::read_to_string(&parent_abs).map_err(|error| error.to_string())?;
        if crate::vault::front_id_of(&raw).as_deref() != Some(parent.id.as_str()) {
            changes.push((
                parent.rel_path.clone(),
                rewrite_front_matter(&raw, &[front_string("id", &parent.id)]),
            ));
        }
    }
    apply_changes(root, &changes).map(|_| ())
}

/// Remove a branch from the vault. With `cascade = false`, direct children are
/// promoted to independent trees first; with `cascade = true`, the whole
/// subtree goes to the trash and keeps its front matter for exact restoration.
pub fn delete(
    root: &Path,
    note_id: &str,
    note_path: &str,
    cascade: bool,
) -> Result<ExpandDeleteResult, String> {
    let scanned = scan_nodes(root);
    let Some(target_index) = find_node_index(&scanned, note_id, note_path) else {
        return Err("找不到要移入回收站的子问题".into());
    };
    let target = &scanned[target_index];
    let subtree = subtree_with_depth(&scanned, target_index);
    if cascade {
        let mut indices: Vec<(usize, u32)> = subtree;
        indices.sort_by(|left, right| right.1.cmp(&left.1));
        let mut deleted = Vec::with_capacity(indices.len());
        for (index, _) in indices {
            match crate::ops::delete_entry(root, &scanned[index].rel_path) {
                Ok(entry) => deleted.push(entry),
                Err(error) => {
                    for entry in deleted.iter().rev() {
                        let _ = crate::ops::restore_entry(root, &entry.trash_path, &entry.rel_path);
                    }
                    return Err(error);
                }
            }
        }
        return Ok(ExpandDeleteResult {
            deleted,
            promoted: Vec::new(),
        });
    }

    let direct_children: Vec<usize> = subtree
        .iter()
        .filter_map(|(index, distance)| (*distance == 1).then_some(*index))
        .collect();
    let mut changes = Vec::new();
    for &child_index in &direct_children {
        changes.extend(detach_changes(root, &scanned, child_index)?);
    }
    let originals = apply_changes(root, &changes)?;
    match crate::ops::delete_entry(root, &target.rel_path) {
        Ok(entry) => Ok(ExpandDeleteResult {
            deleted: vec![entry],
            promoted: direct_children
                .iter()
                .map(|&index| ExpandPromotedChild {
                    id: scanned[index].id.clone(),
                    rel_path: scanned[index].rel_path.clone(),
                    previous_parent_id: target.id.clone(),
                })
                .collect(),
        }),
        Err(error) => {
            restore_originals(root, &originals);
            Err(error)
        }
    }
}

fn collapse_spaces(value: &str) -> String {
    value.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Windows refuses to create files whose base name (before the first dot) is a
/// reserved device name, even with an extension such as `.md`.
fn is_reserved_windows_stem(stem: &str) -> bool {
    let base = stem
        .split('.')
        .next()
        .unwrap_or(stem)
        .trim_end_matches(|ch| ch == '.' || ch == ' ');
    let upper = base.to_ascii_uppercase();
    if matches!(upper.as_str(), "CON" | "PRN" | "AUX" | "NUL") {
        return true;
    }
    let bytes = upper.as_bytes();
    bytes.len() == 4
        && (upper.starts_with("COM") || upper.starts_with("LPT"))
        && matches!(bytes[3], b'1'..=b'9')
}

/// Safe file stem for a question. Unlike `ops::sanitize_name`, a question may
/// legitimately contain `?`, `:` or `/`; those are folded into spaces for the
/// file name while the note title keeps the original wording.
fn question_file_stem(title: &str) -> String {
    let cleaned: String = title
        .chars()
        .map(|ch| {
            if ch.is_control() || matches!(ch, '/' | '\\' | '<' | '>' | ':' | '"' | '|' | '?' | '*') {
                ' '
            } else {
                ch
            }
        })
        .collect();
    let collapsed = collapse_spaces(&cleaned);
    let trimmed = collapsed.trim_matches(|ch| ch == '.' || ch == ' ');
    let stem: String = trimmed.chars().take(48).collect();
    let stem = stem.trim_end_matches(|ch| ch == '.' || ch == ' ');
    if stem.is_empty() {
        "子问题".to_string()
    } else if is_reserved_windows_stem(stem) {
        format!("问题-{stem}")
    } else {
        stem.to_string()
    }
}

fn create_cache() -> &'static Mutex<HashMap<String, (Instant, ExpandCreated)>> {
    static CACHE: OnceLock<Mutex<HashMap<String, (Instant, ExpandCreated)>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Create a standalone child-question note right away, without calling a
/// model. The note starts blank (H1 only), so the tree reports it as `open`.
/// The parent body is never touched; only a missing stable id may be added to
/// the parent's front matter so the lineage can never be orphaned.
pub fn create_child(root: &Path, input: &ExpandCreateInput) -> Result<ExpandCreated, String> {
    let title = collapse_spaces(&input.title);
    let question = collapse_spaces(&input.question);
    let title = if title.is_empty() { question.clone() } else { title };
    if title.is_empty() {
        return Err("先写下一个具体的问题".into());
    }
    if title.chars().count() > 120 {
        return Err("问题标题最多 120 字；更长的说明可以写进正文".into());
    }
    let quote = input.quote.trim().to_string();
    if quote.chars().count() > 2_000 {
        return Err("选中的原文太长，请缩小范围后再拓展".into());
    }
    let block_id = input.block_id.trim().to_string();
    if block_id.chars().count() > 120 {
        return Err("原文锚点格式不正确".into());
    }
    let request_key = input.request_key.trim();
    let cache_key = (!request_key.is_empty())
        .then(|| format!("{}\u{1f}{request_key}", root.display()));
    if let Some(key) = &cache_key {
        let now = Instant::now();
        if let Ok(mut cache) = create_cache().lock() {
            cache.retain(|_, (at, _)| now.duration_since(*at) < Duration::from_secs(600));
            if let Some((_, created)) = cache.get(key) {
                if abs_note_path(root, &created.rel_path).is_file() {
                    return Ok(created.clone());
                }
            }
        }
    }

    let parent = load_note(root, &input.parent_id, &input.parent_path)?;
    crate::vault::ensure_id(&parent.abs_path, &parent.id)
        .map_err(|error| format!("无法固定父笔记 id：{error}"))?;
    let root_id = if parent.root_id.trim().is_empty() || parent.root_id == parent.id {
        parent.id.clone()
    } else {
        parent.root_id.clone()
    };
    let root_title = if root_id == parent.id {
        parent.title.clone()
    } else {
        parent.root_title.clone()
    };
    let depth = parent.depth.saturating_add(1).clamp(1, 32);
    let order = next_child_order(root, &parent.id);
    let folder = parent
        .rel_path
        .rsplit_once('/')
        .map(|(folder, _)| folder.to_string())
        .unwrap_or_default();
    let folder_abs = if folder.is_empty() {
        root.to_path_buf()
    } else {
        abs_note_path(root, &folder)
    };
    if !folder_abs.is_dir() {
        return Err("父笔记所在的文件夹不存在".into());
    }
    let stem = question_file_stem(&title);
    let mut file_name = String::new();
    let mut abs = PathBuf::new();
    for n in 1..10_000u32 {
        let candidate = if n == 1 {
            format!("{stem}.md")
        } else {
            format!("{stem} {n}.md")
        };
        let candidate_abs = folder_abs.join(&candidate);
        if !candidate_abs.exists() {
            file_name = candidate;
            abs = candidate_abs;
            break;
        }
    }
    if file_name.is_empty() {
        return Err("同名文件太多，请换一个更具体的问题".into());
    }
    let rel_path = if folder.is_empty() {
        file_name.clone()
    } else {
        format!("{folder}/{file_name}")
    };
    let id = uuid::Uuid::new_v4().to_string();
    let today = chrono::Local::now().format("%Y-%m-%d").to_string();
    let branch_question = if question.is_empty() { title.clone() } else { question };
    let mut content = String::new();
    content.push_str("---\n");
    content.push_str(&format!("id: {id}\n"));
    content.push_str(&format!("标题: {}\n", yaml_string(&title)));
    content.push_str(&format!("创建日期: {today}\n"));
    content.push_str("类型: \"拓展笔记\"\n");
    content.push_str("来源: \"知识拓展\"\n");
    content.push_str(&format!("父笔记ID: {}\n", yaml_string(parent.id.trim())));
    content.push_str(&format!("父笔记: {}\n", yaml_string(parent.title.trim())));
    content.push_str(&format!("根笔记ID: {}\n", yaml_string(root_id.trim())));
    content.push_str(&format!("根笔记标题: {}\n", yaml_string(root_title.trim())));
    content.push_str(&format!("分支问题: {}\n", yaml_string(&branch_question)));
    if !quote.is_empty() {
        content.push_str(&format!("分支引用: {}\n", yaml_string(&quote)));
    }
    if !block_id.is_empty() {
        content.push_str(&format!("分支引用块: {}\n", yaml_string(&block_id)));
    }
    content.push_str(&format!("分支层级: {depth}\n"));
    content.push_str(&format!("分支顺序: {order}\n"));
    content.push_str("---\n\n");
    content.push_str(&format!("# {title}\n"));

    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&abs)
        .map_err(|error| format!("创建失败：{error}"))?;
    if let Err(error) = file.write_all(content.as_bytes()) {
        drop(file);
        let _ = fs::remove_file(&abs);
        return Err(format!("写入失败：{error}"));
    }
    drop(file);

    let created = ExpandCreated {
        id,
        rel_path,
        title,
        parent_id: parent.id,
        depth,
        order,
    };
    if let Some(key) = cache_key {
        if let Ok(mut cache) = create_cache().lock() {
            cache.insert(key, (Instant::now(), created.clone()));
        }
    }
    Ok(created)
}

/// Replace the first level-one heading inside the body (never inside front
/// matter), keeping indentation and the original line ending.
fn replace_first_h1(raw: &str, title: &str) -> String {
    let mut out = String::with_capacity(raw.len() + title.len());
    let (bom, content) = match raw.strip_prefix('\u{feff}') {
        Some(rest) => ("\u{feff}", rest),
        None => ("", raw),
    };
    out.push_str(bom);
    let mut in_front = false;
    let mut front_done = !content.starts_with("---");
    let mut seen_open = false;
    let mut replaced = false;
    for line in content.split_inclusive('\n') {
        let trimmed_start = line.trim_start_matches([' ', '\t']);
        let trimmed_end = line.trim_end_matches(['\r', '\n']);
        if !front_done {
            if trimmed_end == "---" || trimmed_start.starts_with("---") {
                if !seen_open {
                    seen_open = true;
                    in_front = true;
                } else {
                    in_front = false;
                    front_done = true;
                }
            }
            out.push_str(line);
            continue;
        }
        if in_front {
            out.push_str(line);
            continue;
        }
        if !replaced && trimmed_start.starts_with("# ") {
            let indent = &line[..line.len() - trimmed_start.len()];
            let eol = if line.ends_with("\r\n") {
                "\r\n"
            } else if line.ends_with('\n') {
                "\n"
            } else {
                ""
            };
            out.push_str(indent);
            out.push_str("# ");
            out.push_str(title);
            out.push_str(eol);
            replaced = true;
            continue;
        }
        out.push_str(line);
    }
    out
}

/// Rename the displayed question of a node. Only the note's own title (front
/// matter `标题` + first H1) and cached titles on children move; file names and
/// the body below the heading stay untouched.
pub fn rename_title(
    root: &Path,
    note_id: &str,
    note_path: &str,
    new_title: &str,
) -> Result<String, String> {
    let title = collapse_spaces(new_title);
    if title.is_empty() {
        return Err("标题不能为空".into());
    }
    if title.chars().count() > 120 {
        return Err("标题最多 120 字".into());
    }
    let scanned = scan_nodes(root);
    let Some(index) = find_node_index(&scanned, note_id, note_path) else {
        return Err("找不到这条子问题".into());
    };
    let node = &scanned[index];
    if node.title == title {
        return Ok(title);
    }
    let by_id = node_map(&scanned);
    let (root_index, _) = canonical_lineage(&scanned, &by_id, index);
    let subtree = subtree_with_depth(&scanned, index);
    let mut changes: Vec<(String, String)> = Vec::new();
    {
        let raw = fs::read_to_string(abs_note_path(root, &node.rel_path))
            .map_err(|error| format!("读取《{}》失败：{error}", node.rel_path))?;
        let updated = rewrite_front_matter(
            &raw,
            &[front_string("标题", &title), front_string("id", &node.id)],
        );
        changes.push((node.rel_path.clone(), replace_first_h1(&updated, &title)));
    }
    for (sub_index, distance) in &subtree {
        if *sub_index == index {
            continue;
        }
        let child = &scanned[*sub_index];
        let mut updates = Vec::new();
        if *distance == 1 {
            updates.push(front_string("父笔记", &title));
        }
        if root_index == index || child.root_id == node.id {
            updates.push(front_string("根笔记标题", &title));
        }
        if updates.is_empty() {
            continue;
        }
        let raw = fs::read_to_string(abs_note_path(root, &child.rel_path))
            .map_err(|error| format!("读取《{}》失败：{error}", child.rel_path))?;
        changes.push((
            child.rel_path.clone(),
            rewrite_front_matter(&raw, &updates),
        ));
    }
    apply_changes(root, &changes)?;
    Ok(title)
}

fn plain_body_text(body: &str) -> String {
    let mut text = String::new();
    let mut skipped_title = false;
    for line in body.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if !skipped_title && trimmed.starts_with("# ") {
            skipped_title = true;
            continue;
        }
        let cleaned: String = trimmed
            .trim_start_matches(|ch: char| matches!(ch, '#' | '>' | '-' | '*' | '+' | ' ' | '\t'))
            .chars()
            .map(|ch| match ch {
                '`' | '*' | '_' | '[' | ']' | '|' => ' ',
                other => other,
            })
            .collect();
        let cleaned = collapse_spaces(&cleaned);
        if cleaned.is_empty() {
            continue;
        }
        if !text.is_empty() {
            text.push(' ');
        }
        text.push_str(&cleaned);
    }
    text
}

fn snippet_around(text: &str, lowered: &str, token: &str, before: usize, after: usize) -> String {
    let Some(byte_index) = lowered.find(token) else {
        let short: String = text.chars().take(before + after).collect();
        return short;
    };
    let chars: Vec<char> = text.chars().collect();
    let start_char = lowered[..byte_index].chars().count();
    let token_chars = token.chars().count();
    let start = start_char.saturating_sub(before);
    let end = (start_char + token_chars + after).min(chars.len());
    let mut snippet = String::new();
    if start > 0 {
        snippet.push('…');
    }
    snippet.extend(chars[start..end].iter());
    if end < chars.len() {
        snippet.push('…');
    }
    snippet
}

/// Title/question text is short, so a title hit keeps it from the start instead
/// of cutting around the keyword; only very long wordings are shortened.
fn title_snippet(text: &str, max_chars: usize) -> String {
    let count = text.chars().count();
    if count <= max_chars {
        return text.to_string();
    }
    let mut out: String = text.chars().take(max_chars.saturating_sub(1)).collect();
    out.push('…');
    out
}

/// Search the tree the note belongs to. Matches question/title text first and
/// note bodies second; every whitespace-separated term must appear somewhere.
pub fn search(
    root: &Path,
    note_id: &str,
    note_path: &str,
    query: &str,
) -> Result<Vec<ExpandSearchHit>, String> {
    let lowered_query = query.trim().to_lowercase();
    if lowered_query.is_empty() {
        return Ok(Vec::new());
    }
    let tokens: Vec<&str> = lowered_query.split_whitespace().collect();
    if tokens.is_empty() {
        return Ok(Vec::new());
    }
    let outline = tree(root, note_id, note_path)?;
    let scanned = scan_nodes(root);
    let by_id: HashMap<&str, &ScannedNode> = scanned
        .iter()
        .map(|node| (node.id.as_str(), node))
        .collect();
    let mut hits = Vec::new();
    for node in &outline.nodes {
        let Some(source) = by_id.get(node.id.as_str()) else {
            continue;
        };
        let raw = fs::read_to_string(abs_note_path(root, &source.rel_path)).unwrap_or_default();
        let body = plain_body_text(&crate::outbox::body_only(&raw));
        let title_l = source.title.to_lowercase();
        let question_l = source.question.to_lowercase();
        let body_l = body.to_lowercase();
        let title_hit = tokens
            .iter()
            .all(|token| title_l.contains(token) || question_l.contains(token));
        let all_hit = tokens.iter().all(|token| {
            title_l.contains(token) || question_l.contains(token) || body_l.contains(token)
        });
        if !all_hit {
            continue;
        }
        let (matched_in, snippet) = if title_hit {
            let title = source.title.trim();
            let question = source.question.trim();
            let inline = if question.is_empty() || question == title {
                title.to_string()
            } else {
                format!("{title} · {question}")
            };
            ("title".to_string(), title_snippet(&inline, 96))
        } else if body_l.is_empty() {
            (
                "question".to_string(),
                snippet_around(
                    &source.question,
                    &question_l,
                    tokens[0],
                    12,
                    70,
                ),
            )
        } else {
            let token = tokens
                .iter()
                .find(|token| body_l.contains(*token))
                .copied()
                .unwrap_or(tokens[0]);
            (
                "body".to_string(),
                snippet_around(&body, &body_l, token, 22, 54),
            )
        };
        hits.push(ExpandSearchHit {
            id: node.id.clone(),
            rel_path: node.rel_path.clone(),
            title: node.title.clone(),
            question: node.question.clone(),
            state: node.state.clone(),
            snippet,
            matched_in,
            is_current: node.is_current,
            depth: node.depth,
        });
        if hits.len() >= 60 {
            break;
        }
    }
    Ok(hits)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quote_only_branch_binds_the_selected_excerpt() {
        let root = std::env::temp_dir().join(format!("yebian-expand-quote-{}", uuid::Uuid::new_v4().simple()));
        let folder = root.join("主题");
        fs::create_dir_all(&folder).unwrap();
        fs::write(
            folder.join("复利.md"),
            "---\nid: parent-1\n标题: \"创新复利\"\n---\n\n# 创新复利\n\n真正决定化工竞争胜负的是创新能力带来的长期复利。\n",
        )
        .unwrap();
        let input = ExpandStartInput {
            parent_id: "parent-1".into(),
            parent_path: "主题/复利.md".into(),
            title: String::new(),
            question: String::new(),
            quote: "创新能力带来的长期复利".into(),
            block_id: "block-3".into(),
            why: String::new(),
            extra: String::new(),
        };
        let request = build_request(&root, &input).expect("quote branch");
        assert_eq!(request.options.expand_quote, "创新能力带来的长期复利");
        assert_eq!(request.options.expand_block_id, "block-3");
        assert_eq!(request.options.expand_question, "");
        assert_eq!(request.options.expand_contract, "expand_explain");
        assert!(request.title.starts_with("延伸："), "{}", request.title);
        assert!(request.source.text.contains("用户在父笔记中选中的原文"));
        assert!(request.source.text.contains("创新能力带来的长期复利"));
        assert!(request.options.note_task.contains("创新能力带来的长期复利"));
        assert!(request.options.note_task.contains("没有额外限定问题"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn reject_empty_branch_and_accept_rendered_quote_with_markdown_markers() {
        let root = std::env::temp_dir().join(format!("yebian-expand-reject-{}", uuid::Uuid::new_v4().simple()));
        fs::create_dir_all(root.join("主题")).unwrap();
        fs::write(
            root.join("主题/父笔记.md"),
            "---\nid: parent-1\n标题: \"父笔记\"\n---\n\n# 父笔记\n\n1. **同事 Skill（软件名，转写如此）**，素材称它有两万七千多颗星。\n",
        )
        .unwrap();
        let empty = ExpandStartInput {
            parent_id: "parent-1".into(),
            parent_path: "主题/父笔记.md".into(),
            ..Default::default()
        };
        assert!(build_request(&root, &empty).is_err());
        // The editor renders bold markers away and adds a list marker; the
        // quote copied from the rendered note is therefore not a raw substring.
        let rendered = ExpandStartInput {
            parent_id: "parent-1".into(),
            parent_path: "主题/父笔记.md".into(),
            quote: "同事 Skill（软件名，转写如此），素材称它有两万七千多颗星。".into(),
            block_id: "b-test".into(),
            ..Default::default()
        };
        let request = build_request(&root, &rendered).expect("rendered quote must be accepted");
        assert_eq!(
            request.options.expand_quote,
            "同事 Skill（软件名，转写如此），素材称它有两万七千多颗星。"
        );
        let too_long = ExpandStartInput {
            parent_id: "parent-1".into(),
            parent_path: "主题/父笔记.md".into(),
            quote: "字".repeat(2_001),
            ..Default::default()
        };
        assert!(build_request(&root, &too_long).is_err());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn build_request_keeps_parent_lineage_and_never_targets_parent() {
        let root = std::env::temp_dir().join(format!("yebian-expand-{}", uuid::Uuid::new_v4().simple()));
        let folder = root.join("主题");
        fs::create_dir_all(&folder).unwrap();
        let parent = folder.join("复利.md");
        fs::write(
            &parent,
            "---\nid: parent-1\n标题: \"创新复利\"\n类型: \"学习笔记\"\n---\n\n# 创新复利\n\n正文里说创新能力带来长期复利。\n",
        )
        .unwrap();
        let input = ExpandStartInput {
            parent_id: "parent-1".into(),
            parent_path: "主题/复利.md".into(),
            title: "如何验证复利".into(),
            question: "怎样判断创新投入真的形成了复利？".into(),
            quote: "创新能力带来长期复利".into(),
            block_id: "block-2".into(),
            why: "把判断变成可观察指标".into(),
            extra: "给三个可执行的检验".into(),
        };
        let request = build_request(&root, &input).expect("request");
        assert_eq!(request.template_id, "expand-note");
        assert_eq!(request.options.expand_parent_id, "parent-1");
        assert_eq!(request.options.expand_root_id, "parent-1");
        assert_eq!(request.options.expand_depth, 1);
        assert_eq!(request.options.expand_contract, "expand_deep");
        assert_eq!(request.options.folder, "主题");
        assert_eq!(request.options.conflict_action, "");
        assert!(request.source.text.contains("父笔记正文"));
        assert!(request.source.text.contains("长期复利"));
        assert!(request.source.text.contains("用户的问题：怎样判断创新投入真的形成了复利？"));
        assert_eq!(request.options.expand_quote, "创新能力带来长期复利");
        assert_eq!(request.options.expand_block_id, "block-2");
        assert!(request.options.note_task.contains("可观察指标"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn tree_groups_children_and_grandchildren_by_lineage() {
        let root = std::env::temp_dir().join(format!("yebian-tree-{}", uuid::Uuid::new_v4().simple()));
        fs::create_dir_all(&root).unwrap();
        fs::write(
            root.join("root.md"),
            "---\nid: root-1\n标题: \"根笔记\"\n---\n\n# 根笔记\n\n正文\n",
        )
        .unwrap();
        fs::write(
            root.join("child-a.md"),
            "---\nid: child-a\n标题: \"子分支 A\"\n父笔记ID: \"root-1\"\n根笔记ID: \"root-1\"\n分支问题: \"问题 A\"\n分支层级: 1\n---\n\n# 子分支 A\n\n正文\n",
        )
        .unwrap();
        fs::write(
            root.join("child-b.md"),
            "---\nid: child-b\n标题: \"子分支 B\"\n父笔记ID: \"child-a\"\n根笔记ID: \"root-1\"\n分支问题: \"问题 B\"\n分支层级: 2\n---\n\n# 子分支 B\n\n正文\n",
        )
        .unwrap();
        fs::write(
            root.join("other-tree.md"),
            "---\nid: other\n标题: \"另一棵树\"\n父笔记ID: \"root-x\"\n根笔记ID: \"root-x\"\n分支层级: 1\n---\n\n# 另一棵树\n\n正文\n",
        )
        .unwrap();
        let result = tree(&root, "child-a", "child-a.md").expect("tree");
        assert_eq!(result.root_id, "root-1");
        assert_eq!(result.current_id, "child-a");
        let ids: Vec<&str> = result.nodes.iter().map(|node| node.id.as_str()).collect();
        assert!(ids.contains(&"root-1"));
        assert!(ids.contains(&"child-a"));
        assert!(ids.contains(&"child-b"));
        assert!(!ids.contains(&"other"));
        let current = result.nodes.iter().find(|node| node.is_current).unwrap();
        assert_eq!(current.id, "child-a");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn published_expansions_are_distinct_child_notes_with_lineage() {
        let root =
            std::env::temp_dir().join(format!("yebian-expand-publish-{}", uuid::Uuid::new_v4().simple()));
        fs::create_dir_all(root.join("主题")).unwrap();
        let parent_text =
            "---\nid: parent-1\n标题: \"父笔记\"\n---\n\n# 父笔记\n\n父笔记正文\n";
        fs::write(root.join("主题/父笔记.md"), parent_text).unwrap();
        let store = super::super::ProductionStore::open(&root.join("production.sqlite")).unwrap();
        let input = ExpandStartInput {
            parent_id: "parent-1".into(),
            parent_path: "主题/父笔记.md".into(),
            title: "如何验证复利".into(),
            question: "怎样验证复利？".into(),
            quote: String::new(),
            block_id: String::new(),
            why: "把判断变成可检验的指标".into(),
            extra: String::new(),
        };
        let template = super::super::templates::template("expand-note").expect("template");
        let mut paths = Vec::new();
        for _ in 0..2 {
            let request = build_request(&root, &input).unwrap();
            let job = store.create_job(&root, request, &template).unwrap();
            assert_eq!(job.template_id, "expand-note");
            assert_eq!(job.options.expand_parent_id, "parent-1");
            let published = super::super::publish::publish(
                &store,
                super::super::publish::PublishInput {
                    root: &root,
                    job: &job,
                    body: "# 如何验证复利\n\n正文".into(),
                    tags: Vec::new(),
                    entities: HashMap::new(),
                    prompt_tokens: 1,
                    completion_tokens: 1,
                    estimated_cost: 0.0,
                    currency: "CNY".into(),
                    model: "test".into(),
                    prompt: "知识拓展".into(),
                    folder: job.options.folder.clone(),
                },
            )
            .expect("publish");
            paths.push(published);
        }
        assert_ne!(paths[0], paths[1]);
        for rel in &paths {
            let raw = fs::read_to_string(root.join(rel)).unwrap();
            assert!(raw.contains("类型: \"拓展笔记\""), "{raw}");
            assert!(raw.contains("来源: \"知识拓展\""), "{raw}");
            assert!(raw.contains("父笔记ID: \"parent-1\""), "{raw}");
            assert!(raw.contains("根笔记ID: \"parent-1\""), "{raw}");
            assert!(raw.contains("分支问题: \"怎样验证复利？\""), "{raw}");
            assert!(raw.contains("分支层级: 1"), "{raw}");
            assert!(raw.contains("来源任务: \"run_"), "{raw}");
        }
        assert_eq!(
            fs::read_to_string(root.join("主题/父笔记.md")).unwrap(),
            parent_text
        );
        let result = tree(&root, "parent-1", "主题/父笔记.md").unwrap();
        assert_eq!(result.root_id, "parent-1");
        assert_eq!(result.nodes.len(), 3);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn root_level_parent_keeps_child_beside_it() {
        let root = std::env::temp_dir().join(format!(
            "yebian-expand-root-{}",
            uuid::Uuid::new_v4().simple()
        ));
        fs::create_dir_all(&root).unwrap();
        let parent_text = "---\n标题: \"根目录父笔记\"\n---\n\n# 根目录父笔记\n\n正文\n";
        fs::write(root.join("根目录父笔记.md"), parent_text).unwrap();
        let store = super::super::ProductionStore::open(&root.join("production.sqlite")).unwrap();
        let input = ExpandStartInput {
            parent_id: String::new(),
            parent_path: "根目录父笔记.md".into(),
            title: "根目录子笔记".into(),
            question: "怎样从根目录继续？".into(),
            quote: String::new(),
            block_id: String::new(),
            why: String::new(),
            extra: String::new(),
        };
        let request = build_request(&root, &input).unwrap();
        assert_eq!(request.options.folder, ".");
        let parent_id = request.options.expand_parent_id.clone();
        assert!(!parent_id.is_empty());
        let template = super::super::templates::template("expand-note").expect("template");
        let job = store.create_job(&root, request, &template).unwrap();
        let published = super::super::publish::publish(
            &store,
            super::super::publish::PublishInput {
                root: &root,
                job: &job,
                body: "# 根目录子笔记\n\n正文".into(),
                tags: Vec::new(),
                entities: HashMap::new(),
                prompt_tokens: 1,
                completion_tokens: 1,
                estimated_cost: 0.0,
                currency: "CNY".into(),
                model: "test".into(),
                prompt: "知识拓展".into(),
                folder: job.options.folder.clone(),
            },
        )
        .expect("publish");
        assert_eq!(published, "根目录子笔记.md");
        let raw = fs::read_to_string(root.join(&published)).unwrap();
        assert!(raw.contains(&format!("父笔记ID: \"{parent_id}\"")), "{raw}");
        // The parent gained a stable front-matter id but its body is intact.
        let parent = fs::read_to_string(root.join("根目录父笔记.md")).unwrap();
        assert!(parent.contains(&format!("id: {parent_id}")), "{parent}");
        assert!(parent.contains("正文"), "{parent}");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn contract_follows_the_question_size() {
        assert_eq!(
            classify_contract("找一下对应的项目地址", "同事 Skill 的片段"),
            NoteContract::ExpandFact
        );
        assert_eq!(
            classify_contract("能查到这个提及的地址么？", "同事 Skill 的片段"),
            NoteContract::ExpandFact
        );
        assert_eq!(
            classify_contract("这里说的反复调用具体指什么？", "真正决定长期差距的是理解能否被反复调用。"),
            NoteContract::ExpandExplain
        );
        assert_eq!(
            classify_contract("怎样判断创新投入真的形成了复利？", "创新能力带来长期复利"),
            NoteContract::ExpandDeep
        );
        assert_eq!(classify_contract("", "选中的一段"), NoteContract::ExpandExplain);
    }

    fn test_root(tag: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!(
            "yebian-expand-{tag}-{}",
            uuid::Uuid::new_v4().simple()
        ));
        fs::create_dir_all(root.join("主题")).unwrap();
        root
    }

    fn write_note(root: &Path, rel: &str, raw: &str) {
        let path = root.join(rel);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(path, raw).unwrap();
    }

    fn read_note(root: &Path, rel: &str) -> String {
        fs::read_to_string(root.join(rel)).unwrap()
    }

    fn parent_fixture(root: &Path) -> String {
        let raw = "---\nid: parent-1\n标题: \"父笔记\"\n自定义: \"保留\"\n---\n\n# 父笔记\n\n缓存能降低数据库压力。\n";
        write_note(root, "主题/父笔记.md", raw);
        raw.to_string()
    }

    fn create_input(title: &str, key: &str) -> ExpandCreateInput {
        ExpandCreateInput {
            parent_id: "parent-1".into(),
            parent_path: "主题/父笔记.md".into(),
            title: title.into(),
            question: title.into(),
            quote: String::new(),
            block_id: String::new(),
            request_key: key.into(),
        }
    }

    #[test]
    fn question_file_stem_avoids_windows_reserved_names() {
        assert_eq!(question_file_stem("CON"), "问题-CON");
        assert_eq!(question_file_stem("con.txt"), "问题-con.txt");
        assert_eq!(question_file_stem("Lpt1"), "问题-Lpt1");
        assert_eq!(question_file_stem("NUL"), "问题-NUL");
        // Only the reserved device names are rewritten; ordinary questions that
        // merely start with those letters stay untouched.
        assert_eq!(question_file_stem("Console 是什么"), "Console 是什么");
        assert_eq!(question_file_stem("COM10 端口"), "COM10 端口");
        assert_eq!(question_file_stem("为什么需要缓存？"), "为什么需要缓存？");
    }

    #[test]
    fn create_child_writes_lineage_is_idempotent_and_keeps_parent_intact() {
        let root = test_root("create");
        let parent_raw = parent_fixture(&root);
        let input = ExpandCreateInput {
            parent_id: "parent-1".into(),
            parent_path: "主题/父笔记.md".into(),
            title: "为什么需要缓存？".into(),
            question: "为什么需要缓存？".into(),
            quote: "缓存能降低数据库压力".into(),
            block_id: "b-1".into(),
            request_key: "submit-1".into(),
        };
        let first = create_child(&root, &input).expect("first create");
        let replay = create_child(&root, &input).expect("replay create");
        assert_eq!(first.id, replay.id);
        assert_eq!(first.rel_path, replay.rel_path);
        assert_eq!(first.parent_id, "parent-1");
        assert_eq!(first.depth, 1);
        assert_eq!(first.order, 1);
        let created_files: Vec<_> = fs::read_dir(root.join("主题"))
            .unwrap()
            .filter_map(|entry| entry.ok())
            .filter(|entry| entry.file_name() != "父笔记.md")
            .collect();
        assert_eq!(created_files.len(), 1, "a replayed submit must not create a second note");
        let raw = read_note(&root, &first.rel_path);
        assert!(raw.contains("标题: \"为什么需要缓存？\""), "{raw}");
        assert!(raw.contains(&format!("id: {}", first.id)), "{raw}");
        assert!(raw.contains("父笔记ID: \"parent-1\""), "{raw}");
        assert!(raw.contains("父笔记: \"父笔记\""), "{raw}");
        assert!(raw.contains("根笔记ID: \"parent-1\""), "{raw}");
        assert!(raw.contains("根笔记标题: \"父笔记\""), "{raw}");
        assert!(raw.contains("分支问题: \"为什么需要缓存？\""), "{raw}");
        assert!(raw.contains("分支引用: \"缓存能降低数据库压力\""), "{raw}");
        assert!(raw.contains("分支引用块: \"b-1\""), "{raw}");
        assert!(raw.contains("分支层级: 1"), "{raw}");
        assert!(raw.contains("分支顺序: 1"), "{raw}");
        assert!(raw.ends_with("# 为什么需要缓存？\n"), "{raw}");
        assert_eq!(read_note(&root, "主题/父笔记.md"), parent_raw);

        // Characters that are illegal in Windows file names stay in the title
        // but never reach the file name.
        let odd = create_child(&root, &create_input("如何/验证: \"复利\"?", "submit-2")).expect("odd title");
        assert!(!odd.rel_path.contains([':', '?', '"']), "{}", odd.rel_path);
        assert_eq!(odd.order, 2);
        assert_eq!(odd.depth, 1);
        assert!(read_note(&root, &odd.rel_path).contains("标题: \"如何/验证: \\\"复利\\\"?\""));

        let outline = tree(&root, "parent-1", "主题/父笔记.md").unwrap();
        assert_eq!(outline.nodes.len(), 3);
        let child = outline.nodes.iter().find(|node| node.id == first.id).unwrap();
        assert_eq!(child.state, "open");
        assert_eq!(child.order, 1);
        assert_eq!(child.quote, "缓存能降低数据库压力");
        assert_eq!(child.block_id, "b-1");
        assert!(create_child(&root, &create_input("", "submit-3")).is_err());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn status_tracks_body_then_explicit_resolution_and_rename_keeps_body() {
        let root = test_root("status");
        let _ = parent_fixture(&root);
        let first = create_child(&root, &create_input("子问题甲", "k1")).unwrap();
        let second = create_child(&root, &create_input("子问题乙", "k2")).unwrap();
        let blank_body = "# 子问题甲\n";

        set_status(&root, &first.id, &first.rel_path, true).unwrap();
        let outline = tree(&root, "parent-1", "主题/父笔记.md").unwrap();
        let node = outline.nodes.iter().find(|node| node.id == first.id).unwrap();
        assert_eq!(node.state, "resolved");
        let raw = read_note(&root, &first.rel_path);
        assert!(raw.contains("分支状态: \"已解决\""));
        assert!(raw.ends_with(blank_body), "status must not touch the body: {raw}");

        set_status(&root, &first.id, &first.rel_path, false).unwrap();
        assert!(!read_note(&root, &first.rel_path).contains("分支状态"));
        let outline = tree(&root, "parent-1", "主题/父笔记.md").unwrap();
        assert_eq!(
            outline.nodes.iter().find(|node| node.id == first.id).unwrap().state,
            "open"
        );

        let with_answer = read_note(&root, &first.rel_path).replace(blank_body, "# 子问题甲\n\n这是回答。\n");
        write_note(&root, &first.rel_path, &with_answer);
        let outline = tree(&root, "parent-1", "主题/父笔记.md").unwrap();
        assert_eq!(
            outline.nodes.iter().find(|node| node.id == first.id).unwrap().state,
            "progress"
        );
        set_status(&root, &first.id, &first.rel_path, true).unwrap();
        let outline = tree(&root, "parent-1", "主题/父笔记.md").unwrap();
        assert_eq!(
            outline.nodes.iter().find(|node| node.id == first.id).unwrap().state,
            "resolved"
        );

        let renamed = rename_title(&root, &first.id, &first.rel_path, "改过的 标题").unwrap();
        assert_eq!(renamed, "改过的 标题");
        let raw = read_note(&root, &first.rel_path);
        assert!(raw.contains("标题: \"改过的 标题\""), "{raw}");
        assert!(raw.contains("# 改过的 标题\n\n这是回答。\n"), "{raw}");
        assert!(raw.contains("分支问题: \"子问题甲\""), "the original branch question stays as provenance");
        assert!(raw.contains("分支状态: \"已解决\""), "renaming keeps the explicit state");
        assert_eq!(first.rel_path.contains("子问题甲"), true, "file path is stable across rename");
        let outline = tree(&root, "parent-1", "主题/父笔记.md").unwrap();
        assert_eq!(
            outline.nodes.iter().find(|node| node.id == first.id).unwrap().title,
            "改过的 标题"
        );
        let renamed_root = rename_title(&root, "parent-1", "主题/父笔记.md", "父笔记新名").unwrap();
        assert_eq!(renamed_root, "父笔记新名");
        assert!(read_note(&root, "主题/父笔记.md").contains("# 父笔记新名"));
        assert!(read_note(&root, &first.rel_path).contains("父笔记: \"父笔记新名\""));
        assert!(read_note(&root, &first.rel_path).contains("根笔记标题: \"父笔记新名\""));

        reorder_children(
            &root,
            "parent-1",
            &[second.id.clone(), first.id.clone()],
        )
        .unwrap();
        let outline = tree(&root, "parent-1", "主题/父笔记.md").unwrap();
        let ordered: Vec<&str> = outline
            .nodes
            .iter()
            .filter(|node| node.parent_id == "parent-1")
            .map(|node| node.id.as_str())
            .collect();
        assert_eq!(ordered, vec![second.id.as_str(), first.id.as_str()]);
        assert_eq!(
            outline.nodes.iter().find(|node| node.id == second.id).unwrap().order,
            1
        );
        assert_eq!(
            outline.nodes.iter().find(|node| node.id == first.id).unwrap().order,
            2
        );
        assert!(reorder_children(&root, "parent-1", &[second.id.clone()]).is_err());
        assert!(reorder_children(&root, "parent-1", &[second.id.clone(), second.id.clone()]).is_err());
        assert_eq!(
            read_note(&root, &first.rel_path).contains("这是回答。"),
            true,
            "reordering must not drop body content"
        );
        // The next sibling continues after the explicit order.
        let third = create_child(&root, &create_input("子问题丙", "k3")).unwrap();
        assert_eq!(third.order, 3);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn reparent_rejects_cycles_and_rewrites_the_whole_subtree() {
        let root = test_root("reparent");
        let _ = parent_fixture(&root);
        let a = create_child(&root, &create_input("A", "a")).unwrap();
        let b = ExpandCreateInput {
            parent_id: a.id.clone(),
            parent_path: a.rel_path.clone(),
            title: "B".into(),
            question: "B".into(),
            quote: String::new(),
            block_id: String::new(),
            request_key: "b".into(),
        };
        let b = create_child(&root, &b).unwrap();
        let c = create_child(&root, &create_input("C", "c")).unwrap();
        assert_eq!(b.depth, 2);
        assert!(reparent(&root, &a.id, &a.rel_path, &b.id, &b.rel_path).is_err());
        assert!(reparent(&root, &a.id, &a.rel_path, &a.id, &a.rel_path).is_err());

        reparent(&root, &a.id, &a.rel_path, &c.id, &c.rel_path).unwrap();
        let outline = tree(&root, "parent-1", "主题/父笔记.md").unwrap();
        let a_node = outline.nodes.iter().find(|node| node.id == a.id).unwrap();
        let b_node = outline.nodes.iter().find(|node| node.id == b.id).unwrap();
        let c_node = outline.nodes.iter().find(|node| node.id == c.id).unwrap();
        assert_eq!(a_node.parent_id, c.id);
        assert_eq!(c_node.depth, 1);
        assert_eq!(a_node.depth, 2);
        assert_eq!(b_node.depth, 3);
        assert_eq!(b_node.parent_id, a.id);
        assert!(read_note(&root, &a.rel_path).contains("父笔记: \"C\""));
        assert!(read_note(&root, &a.rel_path).contains("根笔记ID: \"parent-1\""));
        assert!(read_note(&root, &b.rel_path).contains("分支层级: 3"));
        assert!(read_note(&root, &b.rel_path).contains("根笔记标题: \"父笔记\""));

        // Detach the middle of the chain: it becomes the root of its own tree.
        reparent(&root, &a.id, &a.rel_path, "", "").unwrap();
        let raw_a = read_note(&root, &a.rel_path);
        assert!(!raw_a.contains("父笔记ID"), "{raw_a}");
        assert!(!raw_a.contains("分支顺序"), "{raw_a}");
        assert!(!raw_a.contains("分支层级"), "{raw_a}");
        assert!(raw_a.contains(&format!("根笔记ID: \"{}\"", a.id)), "{raw_a}");
        let raw_b = read_note(&root, &b.rel_path);
        assert!(raw_b.contains(&format!("根笔记ID: \"{}\"", a.id)), "{raw_b}");
        assert!(raw_b.contains("分支层级: 1"), "{raw_b}");
        let detached = tree(&root, &a.id, &a.rel_path).unwrap();
        assert_eq!(detached.root_id, a.id);
        let ids: Vec<&str> = detached.nodes.iter().map(|node| node.id.as_str()).collect();
        assert!(ids.contains(&a.id.as_str()));
        assert!(ids.contains(&b.id.as_str()));
        assert!(!ids.contains(&c.id.as_str()));
        assert!(!ids.contains(&"parent-1"));
        let original = tree(&root, "parent-1", "主题/父笔记.md").unwrap();
        let original_ids: Vec<&str> = original.nodes.iter().map(|node| node.id.as_str()).collect();
        assert!(!original_ids.contains(&a.id.as_str()));
        assert!(!original_ids.contains(&b.id.as_str()));
        assert!(original_ids.contains(&c.id.as_str()));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn delete_promotes_children_by_default_and_cascade_can_be_restored() {
        let root = test_root("delete");
        let _ = parent_fixture(&root);
        let a = create_child(&root, &create_input("A", "a")).unwrap();
        let b = create_child(
            &root,
            &ExpandCreateInput {
                parent_id: a.id.clone(),
                parent_path: a.rel_path.clone(),
                title: "B".into(),
                question: "B".into(),
                ..Default::default()
            },
        )
        .unwrap();
        let c = create_child(
            &root,
            &ExpandCreateInput {
                parent_id: a.id.clone(),
                parent_path: a.rel_path.clone(),
                title: "C".into(),
                question: "C".into(),
                ..Default::default()
            },
        )
        .unwrap();
        let d = create_child(
            &root,
            &ExpandCreateInput {
                parent_id: b.id.clone(),
                parent_path: b.rel_path.clone(),
                title: "D".into(),
                question: "D".into(),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(d.depth, 3);

        let result = delete(&root, &a.id, &a.rel_path, false).unwrap();
        assert_eq!(result.deleted.len(), 1);
        assert_eq!(result.promoted.len(), 2);
        assert!(!root.join(&a.rel_path).exists());
        assert!(root.join(&result.deleted[0].trash_path).exists());
        let raw_b = read_note(&root, &b.rel_path);
        assert!(!raw_b.contains("父笔记ID"), "{raw_b}");
        assert!(!raw_b.contains("分支顺序"), "{raw_b}");
        assert!(!raw_b.contains("分支层级"), "{raw_b}");
        assert!(raw_b.contains(&format!("根笔记ID: \"{}\"", b.id)), "{raw_b}");
        assert!(raw_b.contains(&format!("根笔记标题: \"B\"")), "{raw_b}");
        let raw_d = read_note(&root, &d.rel_path);
        assert!(raw_d.contains("父笔记ID: \""), "{raw_d}");
        assert!(raw_d.contains(&format!("根笔记ID: \"{}\"", b.id)), "{raw_d}");
        assert!(raw_d.contains("分支层级: 1"), "{raw_d}");
        let raw_c = read_note(&root, &c.rel_path);
        assert!(raw_c.contains(&format!("根笔记ID: \"{}\"", c.id)), "{raw_c}");
        let outline = tree(&root, "parent-1", "主题/父笔记.md").unwrap();
        let ids: Vec<&str> = outline.nodes.iter().map(|node| node.id.as_str()).collect();
        assert!(!ids.contains(&a.id.as_str()));
        assert!(!ids.contains(&b.id.as_str()), "B is promoted to its own tree");
        assert!(!ids.contains(&c.id.as_str()), "C is promoted to its own tree");
        assert!(!ids.contains(&d.id.as_str()), "D stays under B's independent tree");
        let b_tree = tree(&root, &b.id, &b.rel_path).unwrap();
        assert_eq!(b_tree.root_id, b.id);
        let b_ids: Vec<&str> = b_tree.nodes.iter().map(|node| node.id.as_str()).collect();
        assert_eq!(b_ids.len(), 2);
        assert!(b_ids.contains(&b.id.as_str()));
        assert!(b_ids.contains(&d.id.as_str()));
        assert_eq!(
            b_tree.nodes.iter().find(|node| node.id == d.id).unwrap().parent_id,
            b.id
        );
        let c_tree = tree(&root, &c.id, &c.rel_path).unwrap();
        assert_eq!(c_tree.root_id, c.id);
        assert_eq!(c_tree.nodes.len(), 1);

        // Exact undo: restore A, then hang B and C back under it.
        let entry = &result.deleted[0];
        crate::ops::restore_entry(&root, &entry.trash_path, &entry.rel_path).unwrap();
        for child in &result.promoted {
            reparent(&root, &child.id, &child.rel_path, &child.previous_parent_id, &entry.rel_path).unwrap();
        }
        let outline = tree(&root, "parent-1", "主题/父笔记.md").unwrap();
        let ids: Vec<&str> = outline.nodes.iter().map(|node| node.id.as_str()).collect();
        for id in [&a.id, &b.id, &c.id, &d.id] {
            assert!(ids.contains(&id.as_str()), "undo should restore {id}");
        }
        assert_eq!(
            outline.nodes.iter().find(|node| node.id == b.id).unwrap().parent_id,
            a.id
        );
        assert_eq!(
            outline.nodes.iter().find(|node| node.id == d.id).unwrap().depth,
            3
        );

        // Cascade: A, B, C and D all go to the trash in one confirmation.
        let cascade = delete(&root, &a.id, &a.rel_path, true).unwrap();
        assert_eq!(cascade.deleted.len(), 4);
        assert!(cascade.promoted.is_empty());
        for entry in &cascade.deleted {
            assert!(!root.join(&entry.rel_path).exists());
            assert!(root.join(&entry.trash_path).exists());
        }
        let outline = tree(&root, "parent-1", "主题/父笔记.md").unwrap();
        assert_eq!(outline.nodes.len(), 1);
        for entry in cascade.deleted.iter().rev() {
            crate::ops::restore_entry(&root, &entry.trash_path, &entry.rel_path).unwrap();
        }
        let restored = tree(&root, "parent-1", "主题/父笔记.md").unwrap();
        assert_eq!(restored.nodes.len(), 5, "restoring keeps the original lineage front matter");
        assert!(delete(&root, "missing-id", "", false).is_err());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn search_covers_titles_questions_and_bodies_within_the_tree_only() {
        let root = test_root("search");
        let _ = parent_fixture(&root);
        let open = create_child(&root, &create_input("为什么需要缓存？", "s1")).unwrap();
        let answered = create_child(&root, &create_input("缓存穿透", "s2")).unwrap();
        let raw = read_note(&root, &answered.rel_path)
            .replace("# 缓存穿透\n", "# 缓存穿透\n\n布隆过滤器可以挡住不存在的键。\n");
        write_note(&root, &answered.rel_path, &raw);
        write_note(
            &root,
            "主题/另一棵树.md",
            "---\nid: other-root\n标题: \"缓存无关\"\n---\n\n# 缓存无关\n\n这篇缓存笔记属于别的树。\n",
        );

        let hits = search(&root, "parent-1", "主题/父笔记.md", "缓存").unwrap();
        let ids: Vec<&str> = hits.iter().map(|hit| hit.id.as_str()).collect();
        assert!(ids.contains(&"parent-1"));
        assert!(ids.contains(&open.id.as_str()));
        assert!(ids.contains(&answered.id.as_str()));
        assert!(!ids.contains(&"other-root"));
        let parent_hit = hits.iter().find(|hit| hit.id == "parent-1").unwrap();
        assert_eq!(parent_hit.matched_in, "body");
        assert!(parent_hit.snippet.contains("缓存"), "{}", parent_hit.snippet);
        let title_hit = hits.iter().find(|hit| hit.id == open.id).unwrap();
        assert_eq!(title_hit.matched_in, "title");
        assert_eq!(title_hit.snippet, "为什么需要缓存？", "a question equal to the title must not be repeated");
        // A title hit keeps the beginning of the wording even when the keyword
        // sits later in the sentence.
        let timed = create_child(
            &root,
            &ExpandCreateInput {
                parent_id: "parent-1".into(),
                parent_path: "主题/父笔记.md".into(),
                title: "Redis 缓存预热怎么做？".into(),
                question: "上线前怎么把热点数据加载进 Redis？".into(),
                quote: String::new(),
                block_id: String::new(),
                request_key: "s3".into(),
            },
        )
        .unwrap();
        let timed_hit = search(&root, "parent-1", "主题/父笔记.md", "预热")
            .unwrap()
            .into_iter()
            .find(|hit| hit.id == timed.id)
            .unwrap();
        assert_eq!(timed_hit.snippet, "Redis 缓存预热怎么做？ · 上线前怎么把热点数据加载进 Redis？");

        let scoped = search(&root, "parent-1", "主题/父笔记.md", "布隆 不存在的键").unwrap();
        assert_eq!(scoped.len(), 1);
        assert_eq!(scoped[0].id, answered.id);
        assert!(scoped[0].snippet.contains("布隆"), "{}", scoped[0].snippet);
        assert!(search(&root, "parent-1", "主题/父笔记.md", "完全不存在的词").unwrap().is_empty());
        assert!(search(&root, "parent-1", "主题/父笔记.md", "   ").unwrap().is_empty());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn front_matter_rewrite_keeps_unrelated_fields_bom_crlf_and_body_bytes() {
        let raw = "\u{feff}---\r\nid: x\r\n标题: 旧标题\r\n自定义:\r\n  - 保留\r\n---\r\n正文  两空格\r\n末行无换行";
        let out = rewrite_front_matter(raw, &[front_string("标题", "新标题"), front_raw("分支顺序", 2)]);
        assert!(out.starts_with('\u{feff}'));
        assert!(out.contains("id: x\r\n"));
        assert!(out.contains("标题: \"新标题\"\r\n"), "{out:?}");
        assert!(out.contains("自定义:\r\n  - 保留\r\n"));
        assert!(out.contains("分支顺序: 2\r\n"));
        assert!(out.ends_with("---\r\n正文  两空格\r\n末行无换行"), "{out:?}");
        assert_eq!(out.matches("标题:").count(), 1);
        let removed = rewrite_front_matter(&out, &[front_remove("分支顺序")]);
        assert!(!removed.contains("分支顺序"));
        assert!(removed.ends_with("正文  两空格\r\n末行无换行"));
        let created = rewrite_front_matter("只有正文", &[front_string("父笔记ID", "p-1")]);
        assert_eq!(created, "---\n父笔记ID: \"p-1\"\n---\n\n只有正文");
    }
}
