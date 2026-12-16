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
use std::path::{Path, PathBuf};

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
}

/// Rebuild the virtual tree from note front matter. It never writes files and
/// works after a note is moved (the stable id travels with the file).
pub fn tree(root: &Path, note_id: &str, note_path: &str) -> Result<ExpandTree, String> {
    let note_path = note_path.trim().replace('\\', "/");
    let mut scanned: Vec<ScannedNode> = Vec::new();
    let mut current_source: Option<NoteSource> = None;
    for path in crate::vault::walk_notes(root) {
        let Ok(raw) = fs::read_to_string(&path) else {
            continue;
        };
        let rel = crate::vault::rel_path(&path, root);
        let id = crate::vault::front_id_of(&raw).unwrap_or_else(|| crate::vault::note_id(&rel));
        let parent_id = crate::vault::front_scalar_of(&raw, "父笔记ID").unwrap_or_default();
        let declared_root = crate::vault::front_scalar_of(&raw, "根笔记ID").unwrap_or_default();
        let question = crate::vault::front_scalar_of(&raw, "分支问题").unwrap_or_default();
        let quote = crate::vault::front_scalar_of(&raw, "分支引用").unwrap_or_default();
        let block_id = crate::vault::front_scalar_of(&raw, "分支引用块").unwrap_or_default();
        let why = crate::vault::front_scalar_of(&raw, "分支理由").unwrap_or_default();
        let depth = crate::vault::front_scalar_of(&raw, "分支层级")
            .and_then(|value| value.parse::<u32>().ok())
            .unwrap_or(0);
        let job_id = crate::vault::front_scalar_of(&raw, "来源任务").unwrap_or_default();
        let is_current = (!note_path.is_empty() && rel == note_path)
            || (note_path.is_empty() && !note_id.trim().is_empty() && id == note_id.trim());
        let title = crate::vault::front_scalar_of(&raw, "标题")
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| {
                path.file_stem()
                    .map(|value| value.to_string_lossy().to_string())
                    .unwrap_or_else(|| "未命名".to_string())
            });
        if is_current && current_source.is_none() {
            current_source = NoteSource::from_raw(root, &path, rel.clone(), &raw);
        }
        scanned.push(ScannedNode {
            id,
            rel_path: rel,
            title,
            parent_id,
            root_id: declared_root,
            question,
            quote,
            block_id,
            why,
            depth,
            created_at: crate::vault::mtime_ms(&path),
            job_id,
        });
    }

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
        if let Some(source) = current_source {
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
                is_current: node.id == current_id,
            }
        })
        .collect();
    nodes.sort_by(|left, right| {
        left.depth
            .cmp(&right.depth)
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
}
