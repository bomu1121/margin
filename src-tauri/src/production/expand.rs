//! Knowledge expansion: propose branches from a note and record a note tree.
//!
//! The parent note stays untouched and readable; a chosen branch becomes a new
//! standalone note. Lineage lives in front matter (`父笔记ID` / `根笔记ID` /
//! `分支问题` / `分支层级`), so moving a file or rebuilding the index never
//! breaks the tree. Proposal -> choose -> write mirrors STORM's outline-first
//! flow, while the "source stays immutable + derived pages carry provenance"
//! split follows the LLM Wiki / claude-obsidian pattern.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use tokio_util::sync::CancellationToken;

use super::clients::{self, AiConfig};
use super::{JobOptions, SourceSpec, StartJobRequest};

const MAX_PARENT_CHARS: usize = 36_000;
const PROPOSAL_CONTEXT_CHARS: usize = 14_000;
const DEFAULT_PROPOSAL_COUNT: u32 = 4;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct BranchProposal {
    pub title: String,
    pub question: String,
    #[serde(default)]
    pub why: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ExpandStartInput {
    pub parent_id: String,
    #[serde(default)]
    pub parent_path: String,
    pub title: String,
    pub question: String,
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

pub fn child_questions(root: &Path, parent_id: &str) -> Vec<String> {
    let mut questions = Vec::new();
    for path in crate::vault::walk_notes(root) {
        let Ok(raw) = fs::read_to_string(&path) else {
            continue;
        };
        if crate::vault::front_scalar_of(&raw, "父笔记ID").as_deref() != Some(parent_id) {
            continue;
        }
        if let Some(question) = crate::vault::front_scalar_of(&raw, "分支问题") {
            let question = question.trim().to_string();
            if !question.is_empty() && !questions.contains(&question) {
                questions.push(question);
            }
        }
    }
    questions
}

const PROPOSAL_SYSTEM: &str = "你是知识拓展助手。给定一篇父笔记，提出若干个彼此不同、值得继续深挖的分支方向。\n\
\
要求：\n\
- 每个分支都从一个具体问题出发，能独立写出一篇新笔记，不是泛泛的主题词。\n\
- 分支之间不要同义重复；已经有子分支的问题不要再提。\n\
- 优先给出能让父笔记的观点落到实践、检验边界、对照反例或追到来源的方向，不要只做同义复述。\n\
- 不要编造父笔记里没有出现的事实；可以使用“如何验证”“在什么条件下成立”这类提问。\n\
\
只输出 JSON 数组，不要 Markdown 围栏，不要解释。每项字段：\n\
{\"title\":\"分支标题（不超过20字，可独立成篇）\",\"question\":\"这个分支要回答的具体问题\",\"why\":\"为什么值得从这个父笔记分出来（不超过40字）\"}";

pub async fn propose(
    ai: &AiConfig,
    source: &NoteSource,
    existing: &[String],
    focus: &str,
    count: Option<u32>,
    token: &CancellationToken,
) -> Result<Vec<BranchProposal>, String> {
    let wanted = count.unwrap_or(DEFAULT_PROPOSAL_COUNT).clamp(2, 6) as usize;
    let focus = focus.trim();
    let mut user = format!("父笔记标题：{}\n", source.title);
    if !existing.is_empty() {
        user.push_str("\n已有的子分支（不要重复）：\n");
        for question in existing {
            user.push_str(&format!("- {question}\n"));
        }
    }
    if !focus.is_empty() {
        user.push_str(&format!("\n用户希望偏重的方向：{focus}\n"));
    }
    user.push_str(&format!(
        "\n父笔记正文：\n{}\n\n请给出 {wanted} 个分支，只输出 JSON 数组。",
        clip_chars(&source.body, PROPOSAL_CONTEXT_CHARS)
    ));
    let result = clients::chat(ai, PROPOSAL_SYSTEM, &user, token).await?;
    parse_proposals(&result.content, wanted)
}

pub fn parse_proposals(content: &str, count: usize) -> Result<Vec<BranchProposal>, String> {
    let cleaned = clients::strip_fence(content);
    let json_text = if let (Some(start), Some(end)) = (cleaned.find('['), cleaned.rfind(']')) {
        &cleaned[start..=end]
    } else if let (Some(start), Some(end)) = (cleaned.find('{'), cleaned.rfind('}')) {
        &cleaned[start..=end]
    } else {
        return Err("模型没有返回可用的分支，请重试".into());
    };
    let value: serde_json::Value = serde_json::from_str(json_text)
        .map_err(|_| "模型返回的分支不是有效 JSON，请重试".to_string())?;
    let items = value
        .as_array()
        .cloned()
        .or_else(|| {
            ["branches", "proposals", "items", "directions"]
                .iter()
                .find_map(|key| value.get(*key).and_then(|item| item.as_array()).cloned())
        })
        .unwrap_or_default();
    let mut proposals: Vec<BranchProposal> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for item in items {
        let title = clean_field(item.get("title"), 60);
        let question = clean_field(
            item.get("question").or_else(|| item.get("q")),
            400,
        );
        let why = clean_field(item.get("why").or_else(|| item.get("reason")), 200);
        if title.is_empty() || question.is_empty() {
            continue;
        }
        let key = question.replace(char::is_whitespace, "").to_lowercase();
        if key.is_empty() || !seen.insert(key) {
            continue;
        }
        proposals.push(BranchProposal {
            title,
            question,
            why,
        });
        if proposals.len() >= count.max(1) {
            break;
        }
    }
    if proposals.is_empty() {
        return Err("模型没有返回可用的分支，请重试".into());
    }
    Ok(proposals)
}

fn clean_field(value: Option<&serde_json::Value>, limit: usize) -> String {
    let Some(raw) = value.and_then(|item| item.as_str()) else {
        return String::new();
    };
    raw.trim()
        .trim_matches(|ch| matches!(ch, '"' | '\'' | '“' | '”'))
        .trim()
        .chars()
        .take(limit)
        .collect::<String>()
}

/// Build the job request for one chosen branch. The parent note is copied into
/// the job material (read-only) and its stable id is persisted first so later
/// renames cannot orphan the lineage.
pub fn build_request(root: &Path, input: &ExpandStartInput) -> Result<StartJobRequest, String> {
    let question = input.question.trim();
    if question.is_empty() {
        return Err("分支问题不能为空".into());
    }
    if question.chars().count() > 600 {
        return Err("分支问题最多 600 字".into());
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
    crate::vault::ensure_id(&parent.abs_path, &parent.id)
        .map_err(|error| format!("无法固定父笔记 id：{error}"))?;

    let title = {
        let raw = input.title.trim().trim_matches(|ch| matches!(ch, '"' | '\'' | '“' | '”'));
        if raw.is_empty() {
            question.chars().take(40).collect::<String>()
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

    let mut material = String::new();
    material.push_str("## 本次拓展任务\n");
    material.push_str(&format!("父笔记：《{}》\n", parent.title));
    material.push_str(&format!("分支问题：{question}\n"));
    if !why.is_empty() {
        material.push_str(&format!("分处理由：{why}\n"));
    }
    if !extra.is_empty() {
        material.push_str(&format!("用户补充要求：{extra}\n"));
    }
    material.push_str("\n## 父笔记正文\n\n");
    material.push_str(&clip_chars(&parent.body, MAX_PARENT_CHARS));

    let mut note_task = format!("本次只拓展一个分支。\n分支问题：{question}\n");
    if !why.is_empty() {
        note_task.push_str(&format!("分处理由：{why}\n"));
    }
    if !extra.is_empty() {
        note_task.push_str(&format!("用户补充要求：{extra}\n"));
    }
    note_task.push_str(
        "只回答这个分支，不重复父笔记已经讲清的内容；沿用父笔记的关键概念时先用一句话交代。\n\
把父笔记已有的事实、你新推出的判断、仍需核实的部分分开写，推断要明确标成推断。\n\
结尾给出「## 可以怎么用」：1–3 条能在现实里尝试或验证的做法，不要写空泛口号。",
    );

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
            expand_why: why.to_string(),
            expand_depth: depth,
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
    fn parses_branch_json_with_or_without_fences() {
        let raw = "```json\n[{\"title\":\"复利怎么落地\",\"question\":\"创新能力如何形成复利？\",\"why\":\"把判断变成可检验的路径\"},{\"title\":\"反例在哪\",\"question\":\"什么条件下创新不会带来竞争壁垒？\",\"why\":\"补上边界\"}]\n```";
        let items = parse_proposals(raw, 4).expect("proposals");
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].title, "复利怎么落地");
        assert_eq!(items[1].why, "补上边界");
    }

    #[test]
    fn parses_object_form_and_drops_duplicates() {
        let raw = r#"{"branches":[{"title":"A","question":"同一个问题？"},{"title":"B","question":"同一个 问题？"},{"title":"C","question":"另一个问题","reason":"因为"}]}"#;
        let items = parse_proposals(raw, 4).expect("proposals");
        assert_eq!(items.len(), 2);
        assert_eq!(items[1].why, "因为");
    }

    #[test]
    fn rejects_non_json_answers() {
        assert!(parse_proposals("我觉得可以拓展三个方向", 4).is_err());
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
            why: "把判断变成可观察指标".into(),
            extra: "给三个可执行的检验".into(),
        };
        let request = build_request(&root, &input).expect("request");
        assert_eq!(request.template_id, "expand-note");
        assert_eq!(request.options.expand_parent_id, "parent-1");
        assert_eq!(request.options.expand_root_id, "parent-1");
        assert_eq!(request.options.expand_depth, 1);
        assert_eq!(request.options.folder, "主题");
        assert_eq!(request.options.conflict_action, "");
        assert!(request.source.text.contains("父笔记正文"));
        assert!(request.source.text.contains("长期复利"));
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
}
