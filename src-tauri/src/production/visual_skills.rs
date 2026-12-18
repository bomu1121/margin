//! Isolated visual Skill runtime.
//!
//! Each Skill is its own adapter package. A run gets a dedicated workspace and
//! timeout, and returns self-contained HTML fragments that are inserted into
//! the finished note. A failed or unready Skill never falls back to the legacy
//! editorial director: its error is surfaced so the integration can be tested
//! and discarded on evidence instead of being hidden by a generic renderer.
//!
//! Supported runtimes:
//! - `prompt`  one skill-specific model call;
//! - `agent`   an isolated tool loop over a copied Agent Skill directory;
//! - `command` a deterministic executable/script in the isolated workspace.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use base64::Engine as _;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tokio_util::sync::CancellationToken;
use walkdir::WalkDir;

use super::agent_runtime::{
    self, AgentBudget, AgentHooks, FinishAction, ToolFuture, ToolOutcome,
};
use super::checkpoint::{self, CostModel};
use super::clients::{AiConfig, ToolCall, ToolChatResult, ToolSpec};
use super::store::ProductionStore;
use super::visual::{
    self, VisualOutcome, VisualPlacement, VisualPlan, VisualSpec,
};
use super::visual_judge::{self, JudgeReport};
use super::visual_qa;
use super::Usage;

const RUN_TIMEOUT_SECS: u64 = 300;
const COMMAND_TIMEOUT_SECS: u64 = 120;
const MAX_HTML_BYTES: usize = 500 * 1024;
const MAX_ASSET_BYTES: usize = 10 * 1024 * 1024;
const MAX_SKILL_FILES: usize = 800;
const MAX_SKILL_BYTES: usize = 30 * 1024 * 1024;

struct BuiltinSkill {
    manifest: &'static str,
    instructions: &'static str,
}

const BUILTIN_SKILLS: &[BuiltinSkill] = &[
    BuiltinSkill {
        manifest: include_str!("../../visual-skills/diagram-design/skill.json"),
        instructions: include_str!("../../visual-skills/diagram-design/instructions.md"),
    },
    BuiltinSkill {
        manifest: include_str!("../../visual-skills/excalidraw-diagram/skill.json"),
        instructions: include_str!("../../visual-skills/excalidraw-diagram/instructions.md"),
    },
    BuiltinSkill {
        manifest: include_str!("../../visual-skills/baoyu-infographic/skill.json"),
        instructions: include_str!("../../visual-skills/baoyu-infographic/instructions.md"),
    },
    BuiltinSkill {
        manifest: include_str!("../../visual-skills/canvas-design/skill.json"),
        instructions: include_str!("../../visual-skills/canvas-design/instructions.md"),
    },
    BuiltinSkill {
        manifest: include_str!("../../visual-skills/antv-chart/skill.json"),
        instructions: include_str!("../../visual-skills/antv-chart/instructions.md"),
    },
    BuiltinSkill {
        manifest: include_str!("../../visual-skills/html-diagram/skill.json"),
        instructions: include_str!("../../visual-skills/html-diagram/instructions.md"),
    },
];

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VisualSkillManifest {
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub runtime: String,
    #[serde(default)]
    pub output: String,
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub instructions: String,
    #[serde(default)]
    pub command: Vec<String>,
    #[serde(default)]
    pub max_visuals: usize,
    #[serde(default)]
    pub timeout_secs: u64,
    #[serde(default)]
    pub builtin: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct VisualSkillInfo {
    pub id: String,
    pub name: String,
    pub description: String,
    pub version: String,
    pub runtime: String,
    pub output: String,
    pub source: String,
    pub builtin: bool,
    pub installed: bool,
    pub ready: bool,
    pub issue: String,
    pub path: String,
    pub max_visuals: usize,
}

struct SkillPackage {
    manifest: VisualSkillManifest,
    instructions: String,
    dir: Option<PathBuf>,
    info: VisualSkillInfo,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct RawSkillVisual {
    #[serde(default)]
    anchor: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    note: String,
    #[serde(default)]
    html: String,
    #[serde(default)]
    asset: String,
    #[serde(default)]
    alt: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct AppliedSkillVisual {
    anchor: String,
    title: String,
    note: String,
    html: String,
    source: String,
}

pub fn valid_skill_id(value: &str) -> bool {
    let value = value.trim();
    !value.is_empty()
        && value != "."
        && value != ".."
        && value.len() <= 64
        && value
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.'))
}

pub fn effective_skill_id(job_option: &str, default_skill: &str) -> String {
    let requested = job_option.trim();
    if !requested.is_empty() {
        requested.to_string()
    } else {
        default_skill.trim().to_string()
    }
}

pub fn skills_root_for_cache(cache_dir: &Path) -> PathBuf {
    if let Some(value) = std::env::var_os("YEBIAN_VISUAL_SKILLS_DIR") {
        let value = PathBuf::from(value);
        if !value.as_os_str().is_empty() {
            return value;
        }
    }
    cache_dir
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join("visual-skills")
}

fn builtin_packages() -> Vec<SkillPackage> {
    BUILTIN_SKILLS
        .iter()
        .filter_map(|builtin| {
            let manifest: VisualSkillManifest = serde_json::from_str(builtin.manifest).ok()?;
            let mut info = info_from_manifest(&manifest, None);
            info.builtin = true;
            info.installed = true;
            info.ready = true;
            Some(SkillPackage {
                manifest,
                instructions: builtin.instructions.trim().to_string(),
                dir: None,
                info,
            })
        })
        .collect()
}

fn info_from_manifest(manifest: &VisualSkillManifest, dir: Option<&Path>) -> VisualSkillInfo {
    VisualSkillInfo {
        id: manifest.id.trim().to_string(),
        name: if manifest.name.trim().is_empty() {
            manifest.id.trim().to_string()
        } else {
            manifest.name.trim().to_string()
        },
        description: manifest.description.trim().to_string(),
        version: manifest.version.trim().to_string(),
        runtime: manifest.runtime.trim().to_ascii_lowercase(),
        output: if manifest.output.trim().is_empty() {
            "html".into()
        } else {
            manifest.output.trim().to_ascii_lowercase()
        },
        source: manifest.source.trim().to_string(),
        builtin: manifest.builtin,
        installed: true,
        ready: true,
        issue: String::new(),
        path: dir
            .map(|value| value.to_string_lossy().to_string())
            .unwrap_or_default(),
        max_visuals: manifest.max_visuals.clamp(1, 4),
    }
}

fn simplify_name(raw: &str, fallback: &str) -> String {
    let trimmed = raw.trim().trim_matches('"').trim_matches('\'');
    if trimmed.is_empty() {
        fallback.to_string()
    } else {
        trimmed.chars().take(80).collect()
    }
}

fn parse_front_matter(text: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    let trimmed = text.trim_start_matches('\u{feff}');
    let Some(rest) = trimmed.strip_prefix("---") else {
        return out;
    };
    let Some(end) = rest.find("\n---") else {
        return out;
    };
    for line in rest[..end].lines() {
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        let key = key.trim().to_ascii_lowercase();
        let value = value.trim();
        if matches!(key.as_str(), "name" | "description") {
            out.insert(key, simplify_name(value, ""));
        }
    }
    out
}

fn load_external_dir(dir: &Path) -> Option<SkillPackage> {
    let folder_id = dir.file_name()?.to_string_lossy().to_string();
    let manifest_path = dir.join("skill.json");
    if manifest_path.is_file() {
        let raw = match std::fs::read_to_string(&manifest_path) {
            Ok(value) => value,
            Err(error) => {
                return Some(invalid_package(
                    &folder_id,
                    &folder_id,
                    format!("无法读取 skill.json：{error}"),
                    dir,
                ));
            }
        };
        let mut manifest: VisualSkillManifest = match serde_json::from_str(&raw) {
            Ok(value) => value,
            Err(error) => {
                return Some(invalid_package(
                    &folder_id,
                    &folder_id,
                    format!("skill.json 不是合法 JSON：{error}"),
                    dir,
                ));
            }
        };
        manifest.id = manifest.id.trim().to_string();
        if !valid_skill_id(&manifest.id) {
            return Some(invalid_package(
                &folder_id,
                &folder_id,
                format!("Skill id 无效：{}", manifest.id),
                dir,
            ));
        }
        let runtime = manifest.runtime.trim().to_ascii_lowercase();
        manifest.runtime = runtime.clone();
        manifest.builtin = false;
        if !matches!(runtime.as_str(), "prompt" | "agent" | "command") {
            return Some(invalid_package(
                &manifest.id,
                &manifest.name,
                format!("未知 runtime：{}（可选 prompt / agent / command）", manifest.runtime),
                dir,
            ));
        }

        let mut instructions = String::new();
        if matches!(runtime.as_str(), "prompt" | "agent") {
            let requested = manifest.instructions.trim();
            let resolved = if !requested.is_empty() {
                resolve_skill_file(dir, requested)
            } else {
                ["instructions.md", "SKILL.md", "skill.md"]
                    .iter()
                    .map(|name| dir.join(name))
                    .find(|candidate| candidate.is_file())
            };
            let Some(instructions_path) = resolved else {
                return Some(invalid_package(
                    &manifest.id,
                    &manifest.name,
                    "找不到指令文件（instructions.md / SKILL.md）".into(),
                    dir,
                ));
            };
            match std::fs::read_to_string(&instructions_path) {
                Ok(value) if !value.trim().is_empty() => instructions = value,
                Ok(_) => {
                    return Some(invalid_package(
                        &manifest.id,
                        &manifest.name,
                        format!("指令文件为空：{}", instructions_path.display()),
                        dir,
                    ));
                }
                Err(error) => {
                    return Some(invalid_package(
                        &manifest.id,
                        &manifest.name,
                        format!("无法读取指令文件：{error}"),
                        dir,
                    ));
                }
            }
        } else if manifest.command.is_empty() || manifest.command[0].trim().is_empty() {
            return Some(invalid_package(
                &manifest.id,
                &manifest.name,
                "command runtime 必须提供非空 command 数组".into(),
                dir,
            ));
        }
        if runtime == "command" && !command_available(dir, &manifest.command[0]) {
            return Some(invalid_package(
                &manifest.id,
                &manifest.name,
                format!("找不到命令：{}", manifest.command[0]),
                dir,
            ));
        }
        let mut info = info_from_manifest(&manifest, Some(dir));
        info.builtin = false;
        info.installed = true;
        info.ready = true;
        return Some(SkillPackage {
            manifest,
            instructions,
            dir: Some(dir.to_path_buf()),
            info,
        });
    }

    let skill_md = dir.join("SKILL.md");
    if !skill_md.is_file() {
        return None;
    }
    let instructions = match std::fs::read_to_string(&skill_md) {
        Ok(value) if !value.trim().is_empty() => value,
        Ok(_) => {
            return Some(invalid_package(
                &folder_id,
                &folder_id,
                "SKILL.md 为空".into(),
                dir,
            ));
        }
        Err(error) => {
            return Some(invalid_package(
                &folder_id,
                &folder_id,
                format!("无法读取 SKILL.md：{error}"),
                dir,
            ));
        }
    };
    if !valid_skill_id(&folder_id) {
        return Some(invalid_package(
            &folder_id,
            &folder_id,
            "Skill 目录名只能包含字母、数字、点、短横线和下划线".into(),
            dir,
        ));
    }
    let front = parse_front_matter(&instructions);
    let manifest = VisualSkillManifest {
        id: folder_id.clone(),
        name: front
            .get("name")
            .cloned()
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| folder_id.clone()),
        description: front
            .get("description")
            .cloned()
            .unwrap_or_else(|| "本地 Agent Skill（在隔离工作区中运行）".into()),
        version: "local".into(),
        runtime: "agent".into(),
        output: "html".into(),
        source: String::new(),
        instructions: "SKILL.md".into(),
        command: Vec::new(),
        max_visuals: 2,
        timeout_secs: RUN_TIMEOUT_SECS,
        builtin: false,
    };
    let mut info = info_from_manifest(&manifest, Some(dir));
    info.builtin = false;
    info.installed = true;
    info.ready = true;
    Some(SkillPackage {
        manifest,
        instructions,
        dir: Some(dir.to_path_buf()),
        info,
    })
}

fn invalid_package(
    id: &str,
    name: &str,
    issue: String,
    dir: &Path,
) -> SkillPackage {
    let safe_id = if valid_skill_id(id) {
        id.trim().to_string()
    } else {
        "invalid-skill".into()
    };
    let manifest = VisualSkillManifest {
        id: safe_id.clone(),
        name: if name.trim().is_empty() {
            safe_id.clone()
        } else {
            name.trim().to_string()
        },
        description: "Skill 清单无效；修正后重新加载。".into(),
        version: String::new(),
        runtime: String::new(),
        output: "html".into(),
        source: String::new(),
        instructions: String::new(),
        command: Vec::new(),
        max_visuals: 1,
        timeout_secs: RUN_TIMEOUT_SECS,
        builtin: false,
    };
    let mut info = info_from_manifest(&manifest, Some(dir));
    info.installed = true;
    info.ready = false;
    info.issue = issue;
    SkillPackage {
        manifest,
        instructions: String::new(),
        dir: None,
        info,
    }
}

fn resolve_skill_file(dir: &Path, relative: &str) -> Option<PathBuf> {
    let relative = Path::new(relative);
    if relative.is_absolute()
        || relative
            .components()
            .any(|part| matches!(part, Component::ParentDir | Component::RootDir | Component::Prefix(_)))
    {
        return None;
    }
    let path = dir.join(relative);
    path.is_file().then_some(path)
}

fn command_available(dir: &Path, program: &str) -> bool {
    let program = program.trim();
    if program.is_empty() {
        return false;
    }
    if resolve_skill_file(dir, program).is_some() {
        return true;
    }
    let path = Path::new(program);
    if path.components().count() > 1 {
        return path.is_file();
    }
    let Some(paths) = std::env::var_os("PATH") else {
        return false;
    };
    let candidates: Vec<String> = if cfg!(windows) {
        ["exe", "cmd", "bat", "com"]
            .iter()
            .map(|ext| format!("{program}.{ext}"))
            .chain(std::iter::once(program.to_string()))
            .collect()
    } else {
        vec![program.to_string()]
    };
    std::env::split_paths(&paths).any(|entry| {
        candidates.iter().any(|name| entry.join(name).is_file())
    })
}

fn discovered_packages(skills_root: &Path) -> BTreeMap<String, SkillPackage> {
    let mut map = BTreeMap::new();
    for package in builtin_packages() {
        map.insert(package.manifest.id.clone(), package);
    }
    if let Ok(entries) = std::fs::read_dir(skills_root) {
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_dir() {
                continue;
            }
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with('.') {
                continue;
            }
            if let Some(package) = load_external_dir(&path) {
                map.insert(package.manifest.id.clone(), package);
            }
        }
    }
    map
}

pub fn list(skills_root: &Path) -> Vec<VisualSkillInfo> {
    discovered_packages(skills_root)
        .into_values()
        .map(|package| package.info)
        .collect()
}

fn load_package(skills_root: &Path, id: &str) -> Result<SkillPackage, String> {
    let id = id.trim();
    if !valid_skill_id(id) {
        return Err(format!("视觉 Skill id 无效：{id}"));
    }
    discovered_packages(skills_root)
        .remove(id)
        .ok_or_else(|| format!("没有找到视觉 Skill：{id}"))
}

fn copy_dir_limited(source: &Path, target: &Path) -> Result<(), String> {
    let mut files = 0usize;
    let mut bytes = 0usize;
    let walker = WalkDir::new(source)
        .follow_links(false)
        .into_iter()
        .filter_entry(|entry| {
            if entry.depth() == 0 {
                return true;
            }
            let name = entry.file_name().to_string_lossy();
            !(entry.file_type().is_dir()
                && matches!(name.as_ref(), ".git" | "node_modules" | "target" | "__pycache__"))
        });
    for entry in walker {
        let entry = entry.map_err(|error| format!("读取 Skill 目录失败：{error}"))?;
        let relative = entry
            .path()
            .strip_prefix(source)
            .map_err(|error| error.to_string())?;
        if relative.as_os_str().is_empty() {
            continue;
        }
        if entry.file_type().is_symlink() {
            continue;
        }
        let destination = target.join(relative);
        if entry.file_type().is_dir() {
            std::fs::create_dir_all(&destination)
                .map_err(|error| format!("创建 Skill 子目录失败：{error}"))?;
            continue;
        }
        let metadata = entry
            .metadata()
            .map_err(|error| format!("读取 Skill 文件信息失败：{error}"))?;
        files += 1;
        bytes += metadata.len() as usize;
        if files > MAX_SKILL_FILES {
            return Err(format!("Skill 文件超过 {MAX_SKILL_FILES} 个，拒绝复制"));
        }
        if bytes > MAX_SKILL_BYTES {
            return Err(format!(
                "Skill 总大小超过 {} MB，拒绝复制",
                MAX_SKILL_BYTES / 1024 / 1024
            ));
        }
        if let Some(parent) = destination.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|error| format!("创建 Skill 目录失败：{error}"))?;
        }
        std::fs::copy(entry.path(), &destination)
            .map_err(|error| format!("复制 Skill 文件失败：{error}"))?;
    }
    Ok(())
}

pub fn import_dir(skills_root: &Path, source: &Path) -> Result<VisualSkillInfo, String> {
    if !source.is_dir() {
        return Err("请选择一个 Skill 目录".into());
    }
    let probe = load_external_dir(source)
        .ok_or_else(|| "目录里没有 skill.json、instructions.md 或 SKILL.md".to_string())?;
    if !valid_skill_id(&probe.manifest.id) {
        return Err(format!("Skill id 无效：{}", probe.manifest.id));
    }
    let id = probe.manifest.id.clone();
    let target = skills_root.join(&id);
    if target.exists() {
        return Err(format!("已存在同名视觉 Skill：{id}，请先删除旧目录"));
    }
    std::fs::create_dir_all(skills_root).map_err(|error| error.to_string())?;
    copy_dir_limited(source, &target)?;
    let listed = list(skills_root);
    Ok(listed
        .into_iter()
        .find(|item| item.id == id)
        .unwrap_or(probe.info))
}

pub fn ensure_root(skills_root: &Path) -> Result<PathBuf, String> {
    std::fs::create_dir_all(skills_root).map_err(|error| error.to_string())?;
    Ok(skills_root.to_path_buf())
}

const OUTPUT_CONTRACT: &str = r###"## 宿主要求（优先遵循）
只输出一个合法 JSON 对象，不要 Markdown 围栏，不要解释。结构：
{"visuals":[{"anchor":"逐字复制的 ## 标题或完整段落","title":"可选，最多 40 字","note":"可选读法","html":"自包含 HTML 片段"}]}
规则：
- 每个 anchor 必须逐字出现在正文中；可用 `__top__` 把开篇主视觉放在文章首个标题之后，或用 `__end__` 放在正文末尾、出处注释之前。
- 一张图只表达一个结构或判断；没有值得画的结构时输出 {"visuals":[]}，宁缺毋滥。
- `html` 必须自包含：内联 `<style>` 必须写在片段内，每个 CSS 选择器尽量以 `.ybv-skill-root` 作用域开头；不要写 `<html>`、`<body>`、`<script>`、`<iframe>`、表单、外部字体、外部图片、外部 URL 或 `@import`。
- 需要图片或图标时用 inline SVG 或 CSS 图形；文字必须保持为 HTML 文本，不要画进位图。
- 你可以自由使用色彩、构图、HTML/CSS/SVG，不受文溯原有 8 种图型限制；但仍然必须适配约 1120px、575px、350px 宽度，不溢出、不重叠、不裁字。
- 不引入正文没有的事实、数字、人物、引语、因果或链接。保留关键限定和口径。
- 正文与关键标签在 575px 阅读栏下保持可读；不要在片段里重复整段正文。"###;

const AGENT_RUNTIME_CONTRACT: &str = r###"## 隔离运行规则
- 当前工作区就是你的唯一交付目录。`note.md`、`brief.md`、`task.md` 是输入，`skill/` 是该 Skill 的原始文件，保持只读。
- 你可以用 `read_file`、`write_file`、`edit_file`、`list_dir`、`bash` 在隔离工作区里执行 Skill 自带的方法和脚本。
- 不要修改 `note.md`，不要访问工作区外的项目文件，不要依赖外部网络或未安装的服务。
- 最终必须写出工作区根目录的 `result.json`，结构：
  {"visuals":[{"anchor":"逐字复制的 ## 标题或完整段落，或 __top__ / __end__","title":"可选","note":"可选","html":"自包含 HTML 片段"}]}
- 也可以把生成好的 PNG/JPEG/WebP/SVG 文件放在工作区里，并在 visual 条目写 `"asset":"output.png","alt":"..."` 代替 `html`。
- 没有值得画的结构时写 {"visuals":[]}。写完 result.json 后直接结束，不要继续调用工具。"###;

fn clip_chars(text: &str, limit: usize) -> String {
    if text.chars().count() <= limit {
        return text.to_string();
    }
    let mut out: String = text.chars().take(limit).collect();
    out.push('…');
    out
}

fn esc_attr(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn is_tag_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b':' | b'_')
}

fn strip_block(html: &str, tag: &str) -> String {
    let lower = html.to_ascii_lowercase();
    let open = format!("<{tag}");
    let close = format!("</{tag}");
    let mut out = String::with_capacity(html.len());
    let mut cursor = 0usize;
    while let Some(found) = lower[cursor..].find(&open) {
        let start = cursor + found;
        let after = start + open.len();
        if lower
            .as_bytes()
            .get(after)
            .copied()
            .map(is_tag_byte)
            .unwrap_or(false)
        {
            out.push_str(&html[cursor..after]);
            cursor = after;
            continue;
        }
        out.push_str(&html[cursor..start]);
        let Some(open_end) = lower[after..].find('>') else {
            cursor = html.len();
            break;
        };
        let open_tag_end = after + open_end;
        if html[after..open_tag_end].trim_end().ends_with('/') {
            cursor = open_tag_end + 1;
            continue;
        }
        let body_start = open_tag_end + 1;
        let Some(close_rel) = lower[body_start..].find(&close) else {
            cursor = html.len();
            break;
        };
        let close_start = body_start + close_rel;
        let Some(close_end) = lower[close_start..].find('>') else {
            cursor = html.len();
            break;
        };
        cursor = close_start + close_end + 1;
    }
    if cursor < html.len() {
        out.push_str(&html[cursor..]);
    }
    out
}

fn strip_void_tags(html: &str, tags: &[&str]) -> String {
    let lower = html.to_ascii_lowercase();
    let mut out = String::with_capacity(html.len());
    let bytes = html.as_bytes();
    let mut cursor = 0usize;
    while cursor < html.len() {
        let Some(rel) = lower[cursor..].find('<') else {
            out.push_str(&html[cursor..]);
            break;
        };
        let start = cursor + rel;
        out.push_str(&html[cursor..start]);
        let name_start = start + 1;
        let mut name_end = name_start;
        while name_end < html.len() && is_tag_byte(bytes[name_end]) {
            name_end += 1;
        }
        let name = &lower[name_start..name_end];
        let mut quote: Option<u8> = None;
        let mut end = name_end;
        while end < html.len() {
            let byte = bytes[end];
            if let Some(active) = quote {
                if byte == active {
                    quote = None;
                }
            } else if byte == b'"' || byte == b'\'' {
                quote = Some(byte);
            } else if byte == b'>' {
                end += 1;
                break;
            }
            end += 1;
        }
        if tags.iter().any(|tag| name == *tag) {
            cursor = end;
        } else {
            out.push_str(&html[start..end.min(html.len())]);
            cursor = end.min(html.len()).max(name_start);
        }
    }
    out
}

fn sanitize_tag(tag: &str) -> String {
    let trimmed = tag.trim();
    if !trimmed.starts_with('<') {
        return tag.to_string();
    }
    let lower = trimmed.to_ascii_lowercase();
    if lower.starts_with("<!--") {
        return String::new();
    }
    let forbidden = |name: &str| {
        matches!(
            name,
            "script"
                | "iframe"
                | "object"
                | "embed"
                | "form"
                | "input"
                | "button"
                | "textarea"
                | "select"
                | "option"
                | "link"
                | "meta"
                | "base"
                | "audio"
                | "video"
                | "source"
                | "track"
        )
    };
    if trimmed.starts_with("</") {
        let mut name_end = 2usize;
        let bytes = trimmed.as_bytes();
        while name_end < bytes.len() && is_tag_byte(bytes[name_end]) {
            name_end += 1;
        }
        let name = lower[2..name_end].to_string();
        if forbidden(&name) {
            return String::new();
        }
        return format!("</{name}>");
    }
    let mut name_end = 1usize;
    let bytes = trimmed.as_bytes();
    while name_end < bytes.len() && is_tag_byte(bytes[name_end]) {
        name_end += 1;
    }
    let name = lower[1..name_end].to_string();
    if name.is_empty() || forbidden(&name) {
        return String::new();
    }
    let mut out = String::new();
    out.push_str(&trimmed[..name_end]);
    let mut cursor = name_end;
    let mut self_closing = false;
    while cursor < trimmed.len() {
        while cursor < trimmed.len()
            && trimmed[cursor..]
                .chars()
                .next()
                .map(char::is_whitespace)
                .unwrap_or(false)
        {
            cursor += trimmed[cursor..].chars().next().unwrap().len_utf8();
        }
        if cursor >= trimmed.len() {
            break;
        }
        let ch = trimmed[cursor..].chars().next().unwrap_or(' ');
        if ch == '>' {
            break;
        }
        if ch == '/' {
            self_closing = true;
            cursor += 1;
            continue;
        }
        let attr_start = cursor;
        let mut attr_end = cursor;
        while attr_end < trimmed.len() {
            let c = trimmed[attr_end..].chars().next().unwrap_or(' ');
            if c.is_whitespace() || matches!(c, '=' | '>' | '/') {
                break;
            }
            attr_end += c.len_utf8();
        }
        let attr_name = lower[attr_start..attr_end].to_string();
        cursor = attr_end;
        while cursor < trimmed.len() {
            let c = trimmed[cursor..].chars().next().unwrap_or(' ');
            if c.is_whitespace() {
                cursor += c.len_utf8();
            } else {
                break;
            }
        }
        let mut attr_value = String::new();
        let mut has_value = false;
        if cursor < trimmed.len() && trimmed.as_bytes()[cursor] == b'=' {
            has_value = true;
            cursor += 1;
            while cursor < trimmed.len() {
                let c = trimmed[cursor..].chars().next().unwrap_or(' ');
                if c.is_whitespace() {
                    cursor += c.len_utf8();
                } else {
                    break;
                }
            }
            if cursor < trimmed.len() {
                let quote = trimmed.as_bytes()[cursor];
                if quote == b'"' || quote == b'\'' {
                    cursor += 1;
                    let value_start = cursor;
                    while cursor < trimmed.len() && trimmed.as_bytes()[cursor] != quote {
                        cursor += 1;
                    }
                    attr_value = trimmed[value_start..cursor].to_string();
                    if cursor < trimmed.len() {
                        cursor += 1;
                    }
                } else {
                    let value_start = cursor;
                    while cursor < trimmed.len() {
                        let c = trimmed[cursor..].chars().next().unwrap_or(' ');
                        if c.is_whitespace() || c == '>' {
                            break;
                        }
                        cursor += c.len_utf8();
                    }
                    attr_value = trimmed[value_start..cursor].to_string();
                }
            }
        }
        let drop_attr = attr_name.starts_with("on")
            || attr_name == "srcdoc"
            || (matches!(attr_name.as_str(), "href" | "xlink:href" | "action" | "formaction")
                && !attr_value.trim().starts_with('#'))
            || (matches!(attr_name.as_str(), "src" | "poster")
                && !attr_value.trim().to_ascii_lowercase().starts_with("data:"));
        if drop_attr || attr_name.is_empty() {
            continue;
        }
        out.push(' ');
        out.push_str(&trimmed[attr_start..attr_end]);
        if has_value {
            out.push_str("=\"");
            out.push_str(&esc_attr(&attr_value));
            out.push('"');
        }
    }
    if self_closing {
        out.push_str(" />");
    } else {
        out.push('>');
    }
    out
}

fn sanitize_markup(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let bytes = html.as_bytes();
    let mut cursor = 0usize;
    while cursor < html.len() {
        let Some(rel) = html[cursor..].find('<') else {
            out.push_str(&html[cursor..]);
            break;
        };
        let start = cursor + rel;
        out.push_str(&html[cursor..start]);
        if html[start..].starts_with("<!--") {
            if let Some(end) = html[start + 4..].find("-->") {
                cursor = start + 4 + end + 3;
                continue;
            }
            break;
        }
        let mut quote: Option<u8> = None;
        let mut end = start + 1;
        while end < html.len() {
            let byte = bytes[end];
            if let Some(active) = quote {
                if byte == active {
                    quote = None;
                }
            } else if byte == b'"' || byte == b'\'' {
                quote = Some(byte);
            } else if byte == b'>' {
                end += 1;
                break;
            }
            end += 1;
        }
        let tag = &html[start..end.min(html.len())];
        out.push_str(&sanitize_tag(tag));
        cursor = end.min(html.len()).max(start + 1);
    }
    out.replace("javascript:", "")
}

fn scope_selector(selector: &str) -> String {
    let mut out = String::with_capacity(selector.len());
    let mut cursor = 0usize;
    let bytes = selector.as_bytes();
    while cursor < selector.len() {
        if selector[cursor..].starts_with(":root") {
            out.push_str(".ybv-skill-root");
            cursor += 5;
            continue;
        }
        let mut end = cursor;
        while end < selector.len() && is_tag_byte(bytes[end]) {
            end += 1;
        }
        if end > cursor {
            let token = &selector[cursor..end];
            let before_ok = cursor == 0
                || !matches!(bytes[cursor - 1], b'-' | b'_' | b'.' | b'#');
            let after_ok = end == selector.len()
                || !matches!(bytes[end], b'-' | b'_');
            if before_ok
                && after_ok
                && (token.eq_ignore_ascii_case("body") || token.eq_ignore_ascii_case("html"))
            {
                out.push_str(".ybv-skill-root");
            } else {
                out.push_str(token);
            }
            cursor = end;
        } else {
            let ch = selector[cursor..].chars().next().unwrap_or(' ');
            out.push(ch);
            cursor += ch.len_utf8();
        }
    }
    out
}

fn scope_css(css: &str) -> String {
    let mut out = String::with_capacity(css.len());
    let mut buffer = String::new();
    let chars: Vec<char> = css.chars().collect();
    let mut quote: Option<char> = None;
    let mut cursor = 0usize;
    while cursor < chars.len() {
        let ch = chars[cursor];
        if let Some(active) = quote {
            buffer.push(ch);
            if ch == active && chars.get(cursor.wrapping_sub(1)) != Some(&'\\') {
                quote = None;
            }
            cursor += 1;
            continue;
        }
        if ch == '"' || ch == '\'' {
            quote = Some(ch);
            buffer.push(ch);
            cursor += 1;
            continue;
        }
        if ch == '{' {
            let selector = buffer.trim();
            if !selector.is_empty() && !selector.starts_with('@') {
                out.push_str(&scope_selector(selector));
            } else {
                out.push_str(selector);
            }
            out.push('{');
            buffer.clear();
            cursor += 1;
            continue;
        }
        if ch == '}' {
            out.push_str(&buffer);
            buffer.clear();
            out.push('}');
            cursor += 1;
            continue;
        }
        buffer.push(ch);
        cursor += 1;
    }
    out.push_str(&buffer);
    out
}

fn extract_style_blocks(html: &str) -> Vec<(usize, usize, String)> {
    let lower = html.to_ascii_lowercase();
    let mut blocks = Vec::new();
    let mut cursor = 0usize;
    while let Some(rel) = lower[cursor..].find("<style") {
        let start = cursor + rel;
        let Some(open_end) = lower[start..].find('>') else {
            break;
        };
        let content_start = start + open_end + 1;
        let Some(close_rel) = lower[content_start..].find("</style>") else {
            break;
        };
        let close_start = content_start + close_rel;
        let content = html[content_start..close_start].to_string();
        let end = close_start + "</style>".len();
        blocks.push((content_start, close_start, content));
        cursor = end;
    }
    blocks
}

fn sanitize_css_text(css: &str) -> String {
    let lower = css.to_ascii_lowercase();
    let mut out = String::with_capacity(css.len());
    let mut cursor = 0usize;
    while cursor < css.len() {
        if lower[cursor..].starts_with("@import") {
            cursor += "@import".len();
            while cursor < css.len() && css.as_bytes()[cursor] != b';' {
                cursor += 1;
            }
            if cursor < css.len() {
                cursor += 1;
            }
            continue;
        }
        if lower[cursor..].starts_with("url(") {
            out.push_str("none");
            cursor += "url(".len();
            let mut depth = 1usize;
            let mut quote: Option<u8> = None;
            while cursor < css.len() && depth > 0 {
                let byte = css.as_bytes()[cursor];
                if let Some(active) = quote {
                    if byte == active && css.as_bytes().get(cursor.wrapping_sub(1)) != Some(&b'\\')
                    {
                        quote = None;
                    }
                } else if byte == b'"' || byte == b'\'' {
                    quote = Some(byte);
                } else if byte == b'(' {
                    depth += 1;
                } else if byte == b')' {
                    depth -= 1;
                }
                cursor += 1;
            }
            continue;
        }
        if lower[cursor..].starts_with("expression(") {
            cursor += "expression(".len();
            let mut depth = 1usize;
            while cursor < css.len() && depth > 0 {
                let byte = css.as_bytes()[cursor];
                if byte == b'(' {
                    depth += 1;
                } else if byte == b')' {
                    depth -= 1;
                }
                cursor += 1;
            }
            continue;
        }
        if lower[cursor..].starts_with("javascript:") {
            cursor += "javascript:".len();
            continue;
        }
        let ch = css[cursor..].chars().next().unwrap_or(' ');
        out.push(ch);
        cursor += ch.len_utf8();
    }
    out
}

fn normalize_fragment(raw: &str) -> String {
    let trimmed = raw.trim().trim_start_matches('\u{feff}').trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let lower = trimmed.to_ascii_lowercase();
    let mut body = trimmed.to_string();
    let mut styles = Vec::new();
    if lower.contains("<html") || lower.contains("<body") || lower.starts_with("<!doctype") {
        for (_, _, content) in extract_style_blocks(trimmed) {
            styles.push(content);
        }
        if let Some(body_start) = lower.find("<body") {
            if let Some(open_end) = lower[body_start..].find('>') {
                let inner_start = body_start + open_end + 1;
                if let Some(close_rel) = lower[inner_start..].find("</body>") {
                    body = trimmed[inner_start..inner_start + close_rel].to_string();
                } else {
                    body = trimmed[inner_start..].to_string();
                }
            }
        } else if lower.contains("<html") {
            if let Some(open_end) = lower.find('>') {
                let inner_start = open_end + 1;
                if let Some(close_rel) = lower[inner_start..].find("</html>") {
                    body = trimmed[inner_start..inner_start + close_rel].to_string();
                }
            }
        }
    }
    let mut without_style = body;
    let body_styles = extract_style_blocks(&without_style);
    for (_, _, content) in &body_styles {
        if !styles.iter().any(|item| item == content) {
            styles.push(content.clone());
        }
    }
    for (start, end, _) in body_styles.into_iter().rev() {
        let mut next = String::new();
        next.push_str(&without_style[..start]);
        next.push_str(&without_style[end..]);
        without_style = next;
    }
    let mut safe = String::new();
    for style in styles {
        let css = sanitize_css_text(&style);
        safe.push_str("<style>");
        safe.push_str(&scope_css(&css));
        safe.push_str("</style>");
    }
    for tag in ["script", "iframe", "object", "embed", "style"] {
        without_style = strip_block(&without_style, tag);
    }
    without_style = strip_void_tags(
        &without_style,
        &[
            "input", "button", "textarea", "select", "option", "link", "meta", "base",
            "audio", "video", "source", "track", "form",
        ],
    );
    without_style = sanitize_markup(&without_style);
    safe.push_str(without_style.trim());
    safe
}

fn wrap_skill_html(skill_id: &str, fragment: &str) -> String {
    format!(
        "<div class=\"ybv ybv-skill-root\" data-ybv-skill=\"{}\"><style>.ybv-skill-root{{padding:4px}}.ybv-skill-root img,.ybv-skill-root svg{{max-width:100%;height:auto}}</style>{}</div>",
        esc_attr(skill_id),
        fragment
    )
}

fn resolve_workspace_path(root: &Path, raw: &str) -> Result<PathBuf, String> {
    let trimmed = raw.trim().replace('\\', "/");
    if trimmed.contains('\0') {
        return Err("路径包含非法字符".into());
    }
    if trimmed.starts_with('/') {
        return Err("只允许工作区内的相对路径，不能使用绝对路径".into());
    }
    let relative = Path::new(&trimmed);
    for part in relative.components() {
        match part {
            Component::Normal(_) | Component::CurDir => {}
            _ => return Err("只允许工作区内的相对路径，不能使用 ..".into()),
        }
    }
    Ok(root.join(relative))
}

fn embed_asset(workspace: &Path, relative: &str, alt: &str) -> Result<String, String> {
    let path = resolve_workspace_path(workspace, relative)?;
    if !path.is_file() {
        return Err(format!("找不到资产文件：{relative}"));
    }
    let canonical_root = workspace
        .canonicalize()
        .map_err(|error| error.to_string())?;
    let canonical = path.canonicalize().map_err(|error| error.to_string())?;
    if !canonical.starts_with(&canonical_root) {
        return Err("资产路径越出隔离工作区".into());
    }
    let metadata = std::fs::metadata(&canonical).map_err(|error| error.to_string())?;
    if metadata.len() as usize > MAX_ASSET_BYTES {
        return Err(format!(
            "资产 {relative} 超过 {} MB",
            MAX_ASSET_BYTES / 1024 / 1024
        ));
    }
    let ext = canonical
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let mime = match ext.as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "gif" => "image/gif",
        "svg" => "image/svg+xml",
        _ => return Err(format!("不支持的资产类型：.{ext}")),
    };
    let bytes = std::fs::read(&canonical).map_err(|error| error.to_string())?;
    let encoded = base64::engine::general_purpose::STANDARD.encode(bytes);
    Ok(format!(
        "<figure class=\"ybv-skill-asset\" style=\"margin:0\"><img src=\"data:{mime};base64,{encoded}\" alt=\"{}\" style=\"display:block;max-width:100%;height:auto\" /></figure>",
        esc_attr(if alt.trim().is_empty() { relative } else { alt.trim() })
    ))
}

fn parse_raw_result(value: &Value) -> Result<Vec<RawSkillVisual>, String> {
    let items = if let Some(items) = value.get("visuals").and_then(Value::as_array) {
        items
    } else if let Some(items) = value.as_array() {
        items
    } else if value.get("html").is_some() || value.get("asset").is_some() {
        return serde_json::from_value::<RawSkillVisual>(value.clone())
            .map(|item| vec![item])
            .map_err(|error| format!("视觉条目格式错误：{error}"));
    } else {
        return Err("结果里没有 visuals 数组".into());
    };
    let mut visuals = Vec::new();
    for item in items {
        let visual: RawSkillVisual = serde_json::from_value(item.clone())
            .map_err(|error| format!("视觉条目格式错误：{error}"))?;
        visuals.push(visual);
    }
    Ok(visuals)
}

fn extract_json(text: &str) -> Result<Value, String> {
    let trimmed = text.trim();
    let start = trimmed
        .find(['{', '['])
        .ok_or_else(|| "输出中没有 JSON".to_string())?;
    let open = trimmed.as_bytes()[start];
    let close = if open == b'{' { '}' } else { ']' };
    let end = trimmed
        .rfind(close)
        .ok_or_else(|| "输出 JSON 不完整".to_string())?;
    if end <= start {
        return Err("输出 JSON 范围无效".into());
    }
    serde_json::from_str(&trimmed[start..=end]).map_err(|error| format!("JSON 解析失败：{error}"))
}

fn collect_skill_visuals(
    workspace: &Path,
    skill_id: &str,
    note: &str,
    raw: Vec<RawSkillVisual>,
    max_visuals: usize,
) -> Result<(Vec<AppliedSkillVisual>, Vec<String>), String> {
    let mut applied = Vec::new();
    let mut warnings = Vec::new();
    for (index, item) in raw.into_iter().take(max_visuals.max(1)).enumerate() {
        let anchor = item.anchor.trim().to_string();
        let valid_anchor = matches!(anchor.as_str(), "__top__" | "__end__")
            || visual::find_anchor(note, &anchor).is_some();
        if !valid_anchor {
            warnings.push(format!(
                "第 {} 张图锚点不在正文中，已跳过：{}",
                index + 1,
                clip_chars(&anchor, 40)
            ));
            continue;
        }
        let mut source = "html";
        let fragment = if !item.html.trim().is_empty() {
            if item.html.len() > MAX_HTML_BYTES {
                warnings.push(format!(
                    "第 {} 张图 HTML 超过 {} KB，已跳过",
                    index + 1,
                    MAX_HTML_BYTES / 1024
                ));
                continue;
            }
            normalize_fragment(&item.html)
        } else if !item.asset.trim().is_empty() {
            source = "asset";
            match embed_asset(workspace, &item.asset, &item.alt) {
                Ok(value) => value,
                Err(error) => {
                    warnings.push(format!("第 {} 张图资产无效：{error}", index + 1));
                    continue;
                }
            }
        } else {
            warnings.push(format!("第 {} 张图没有 html 或 asset，已跳过", index + 1));
            continue;
        };
        if fragment.trim().is_empty() {
            warnings.push(format!("第 {} 张图 HTML 清理后为空，已跳过", index + 1));
            continue;
        }
        let fragment = if source == "asset" {
            normalize_fragment(&fragment)
        } else {
            fragment
        };
        let wrapped = wrap_skill_html(skill_id, &fragment);
        applied.push(AppliedSkillVisual {
            anchor: if anchor.is_empty() {
                "__end__".into()
            } else {
                anchor
            },
            title: clip_chars(item.title.trim(), 40),
            note: clip_chars(item.note.trim(), 120),
            html: wrapped,
            source: source.into(),
        });
    }
    Ok((applied, warnings))
}

fn first_heading_end(note: &str) -> usize {
    let mut offset = 0usize;
    for line in note.split_inclusive('\n') {
        offset += line.len();
        if line.trim_start().starts_with("# ") {
            return offset;
        }
    }
    0
}

fn insertion_offset(note: &str, anchor: &str) -> Option<usize> {
    let claims = note.find("<!-- yebian-claims").unwrap_or(note.len());
    match anchor.trim() {
        "__top__" => Some(first_heading_end(note).min(claims)),
        "__end__" => Some(claims),
        value => visual::find_anchor(note, value).map(|offset| offset.min(claims)),
    }
}

fn insert_skill_visuals(note: &str, visuals: &[AppliedSkillVisual]) -> String {
    let mut inserts: Vec<(usize, usize, String)> = Vec::new();
    for (index, visual) in visuals.iter().enumerate() {
        let Some(offset) = insertion_offset(note, &visual.anchor) else {
            continue;
        };
        inserts.push((
            offset,
            index,
            format!("```html\n{}\n```", visual.html.trim()),
        ));
    }
    inserts.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| b.1.cmp(&a.1)));
    let mut out = note.to_string();
    for (offset, _, block) in inserts {
        if offset > out.len() {
            continue;
        }
        let (before, after) = out.split_at(offset);
        let before = before.trim_end();
        let after = after.trim_start();
        out = if after.is_empty() {
            format!("{before}\n\n{block}\n")
        } else {
            format!("{before}\n\n{block}\n\n{after}")
        };
    }
    out
}

fn prepare_workspace(
    workspace: &Path,
    package: &SkillPackage,
    note: &str,
    brief: &str,
    max_visuals: usize,
) -> Result<(), String> {
    let skill_dir = workspace.join("skill");
    std::fs::create_dir_all(&skill_dir).map_err(|error| format!("创建工作区失败：{error}"))?;
    if let Some(source) = &package.dir {
        copy_dir_limited(source, &skill_dir)?;
    } else {
        std::fs::write(
            skill_dir.join("skill.json"),
            serde_json::to_string_pretty(&package.manifest).unwrap_or_default(),
        )
        .map_err(|error| format!("写入 Skill 清单失败：{error}"))?;
        std::fs::write(skill_dir.join("instructions.md"), &package.instructions)
            .map_err(|error| format!("写入 Skill 指令失败：{error}"))?;
    }
    std::fs::write(workspace.join("note.md"), note)
        .map_err(|error| format!("写入 note.md 失败：{error}"))?;
    std::fs::write(
        workspace.join("brief.md"),
        if brief.trim().is_empty() {
            "无"
        } else {
            brief.trim()
        },
    )
    .map_err(|error| format!("写入 brief.md 失败：{error}"))?;
    std::fs::write(
        workspace.join("task.md"),
        format!(
            "# 视觉 Skill 任务\n\nSkill：{}（{}）\n最多出 {max_visuals} 张图。\n\n{}\n",
            package.info.name, package.manifest.id, OUTPUT_CONTRACT
        ),
    )
    .map_err(|error| format!("写入 task.md 失败：{error}"))?;
    Ok(())
}

fn workspace_dir(cache_dir: &Path, job_id: &str, skill_id: &str) -> PathBuf {
    let job = job_id
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_'))
        .take(64)
        .collect::<String>();
    let job = if job.is_empty() { "job".into() } else { job };
    let root = cache_dir.join("skill-runs").join(job);
    let _ = std::fs::remove_dir_all(&root);
    let short = uuid::Uuid::new_v4().simple().to_string();
    root.join(format!("{}-{}", skill_id, &short[..8]))
}

fn add_agent_usage(
    store: &ProductionStore,
    job_id: &str,
    usage: &mut Usage,
    delta: &Usage,
    cost: &CostModel,
) -> Result<(), String> {
    checkpoint::add_usage(usage, delta);
    cost.apply(usage);
    store.set_usage(job_id, usage)
}

async fn run_prompt(
    store: &ProductionStore,
    job_id: &str,
    note: &str,
    brief: &str,
    package: &SkillPackage,
    ai: &AiConfig,
    usage: &mut Usage,
    cost: &CostModel,
    token: &CancellationToken,
    log: &(dyn Fn(&str) + Send + Sync),
) -> Result<String, String> {
    let max_visuals = package.manifest.max_visuals.clamp(1, 4);
    let system = format!("{}\n\n{}", package.instructions.trim(), OUTPUT_CONTRACT);
    let user = format!(
        "用户写作要求（可为空）：\n{}\n\n最多出 {max_visuals} 张图。\n\n笔记正文：\n{note}",
        if brief.trim().is_empty() { "无" } else { brief.trim() }
    );
    let step = format!("visual-skill:{}", package.manifest.id);
    let first = checkpoint::cached_chat(
        store,
        job_id,
        &step,
        &format!("{step}:plan"),
        &system,
        &user,
        ai,
        usage,
        cost,
        token,
    )
    .await?;
    let content = match extract_json(&first.content) {
        Ok(value) => serde_json::to_string(&value).map_err(|error| error.to_string())?,
        Err(error) => {
            log(&format!("视觉 Skill「{}」输出不是合法 JSON：{error}；重试一次", package.info.name));
            let retry_user = format!(
                "{user}\n\n上一次输出无法解析为 JSON（{error}）。请严格只输出一个合法 JSON 对象，不要 Markdown、不要解释。"
            );
            let retry = checkpoint::cached_chat(
                store,
                job_id,
                &step,
                &format!("{step}:plan:retry"),
                &system,
                &retry_user,
                ai,
                usage,
                cost,
                token,
            )
            .await?;
            serde_json::to_string(&extract_json(&retry.content)?)
                .map_err(|error| error.to_string())?
        }
    };
    Ok(content)
}

fn workspace_tools() -> Vec<ToolSpec> {
    vec![
        ToolSpec {
            name: "read_file".into(),
            description: "读取隔离工作区里的文本文件。offset/limit 按字符计数；文件上限 512 KB。".into(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "path": {"type": "string"},
                    "offset": {"type": "integer", "minimum": 0},
                    "limit": {"type": "integer", "minimum": 1}
                },
                "required": ["path"]
            }),
        },
        ToolSpec {
            name: "write_file".into(),
            description: "写入隔离工作区里的文本文件（新建或覆盖）。最终结果写到 result.json。".into(),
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
            description: "按唯一片段替换工作区文件内容；old 必须在文件里恰好出现一次。".into(),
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
            description: "列出隔离工作区某个目录的条目。".into(),
            parameters: json!({
                "type": "object",
                "properties": {"path": {"type": "string"}},
                "required": []
            }),
        },
        ToolSpec {
            name: "bash".into(),
            description: "在隔离工作区内执行命令，返回 exit code、stdout、stderr；单条命令最多 60 秒。".into(),
            parameters: json!({
                "type": "object",
                "properties": {"command": {"type": "string"}},
                "required": ["command"]
            }),
        },
    ]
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

fn tool_read_file(root: &Path, args: &Value) -> String {
    let path = text_arg(args, "path");
    if path.trim().is_empty() {
        return "缺少 path".into();
    }
    let resolved = match resolve_workspace_path(root, &path) {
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
    if path.trim().is_empty() {
        return "缺少 path".into();
    }
    let content = text_arg(args, "content");
    if content.len() > 600 * 1024 {
        return format!("内容 {} B，超过 600 KB", content.len());
    }
    let resolved = match resolve_workspace_path(root, &path) {
        Ok(value) => value,
        Err(error) => return error,
    };
    if let Some(parent) = resolved.parent() {
        if let Err(error) = std::fs::create_dir_all(parent) {
            return format!("创建目录失败：{error}");
        }
    }
    match std::fs::write(&resolved, content.as_bytes()) {
        Ok(()) => format!("已写 {}（{} B）", path, content.len()),
        Err(error) => format!("写入失败：{error}"),
    }
}

fn tool_edit_file(root: &Path, args: &Value) -> String {
    let path = text_arg(args, "path");
    let old = text_arg(args, "old");
    let new = text_arg(args, "new");
    if path.trim().is_empty() || old.is_empty() {
        return "参数不完整：需要 path 和 old".into();
    }
    let resolved = match resolve_workspace_path(root, &path) {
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
        Ok(()) => format!("已改 {}（{} B）", path, next.len()),
        Err(error) => format!("写入失败：{error}"),
    }
}

fn tool_list_dir(root: &Path, args: &Value) -> String {
    let path = text_arg(args, "path");
    let resolved = match resolve_workspace_path(root, &path) {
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
        let label = match entry.metadata() {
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
    let shown = if path.trim().is_empty() { ".".to_string() } else { path };
    format!("{}\n{}", shown, items.join("\n"))
}

fn command_output(stdout: &[u8], stderr: &[u8], code: Option<i32>) -> String {
    let mut text = String::from_utf8_lossy(stdout).into_owned();
    if !stderr.is_empty() {
        if !text.is_empty() {
            text.push('\n');
        }
        text.push_str(&String::from_utf8_lossy(stderr));
    }
    let code = code
        .map(|value| value.to_string())
        .unwrap_or_else(|| "?".into());
    format!("exit {code}\n{}", clip_chars(&text, 24_000))
}

async fn tool_bash(root: &Path, args: &Value, token: &CancellationToken) -> String {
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
    process
        .current_dir(root)
        .env("YEBIAN_WORKSPACE", root)
        .env("YEBIAN_SKILL_DIR", root.join("skill"))
        .kill_on_drop(true);
    let future = process.output();
    tokio::select! {
        _ = token.cancelled() => "已取消".into(),
        result = tokio::time::timeout(Duration::from_secs(60), future) => match result {
            Ok(Ok(output)) => command_output(&output.stdout, &output.stderr, output.status.code()),
            Ok(Err(error)) => format!("命令启动失败：{error}"),
            Err(_) => "命令超时（60 秒），已终止".into(),
        }
    }
}

async fn execute_workspace_tool(
    root: &Path,
    call: &ToolCall,
    token: &CancellationToken,
) -> (String, Option<Value>) {
    let Some(args) = serde_json::from_str::<Value>(&call.function.arguments).ok() else {
        return ("工具参数不是合法 JSON".into(), None);
    };
    let observation = match call.function.name.as_str() {
        "read_file" => tool_read_file(root, &args),
        "write_file" => tool_write_file(root, &args),
        "edit_file" => tool_edit_file(root, &args),
        "list_dir" => tool_list_dir(root, &args),
        "bash" => tool_bash(root, &args, token).await,
        other => format!("未知工具：{other}"),
    };
    (observation, Some(args))
}

fn validate_result_file(workspace: &Path, text: &str) -> Result<(), String> {
    let value = extract_json(text)?;
    let visuals = parse_raw_result(&value)?;
    if visuals.len() > 4 {
        return Err("单次最多允许 4 张图".into());
    }
    if !visuals.is_empty()
        && visuals
            .iter()
            .all(|item| item.html.trim().is_empty() && item.asset.trim().is_empty())
    {
        return Err("result.json 的 visuals 里每个条目至少需要 html 或 asset".into());
    }
    let _ = workspace;
    Ok(())
}

async fn run_agent(
    store: &ProductionStore,
    job_id: &str,
    workspace: &Path,
    note: &str,
    brief: &str,
    package: &SkillPackage,
    ai: &AiConfig,
    usage: &mut Usage,
    cost: &CostModel,
    token: &CancellationToken,
    log: &(dyn Fn(&str) + Send + Sync),
) -> Result<(Value, u64, usize), String> {
    let max_visuals = package.manifest.max_visuals.clamp(1, 4);
    prepare_workspace(workspace, package, note, brief, max_visuals)?;
    let system = format!(
        "你是《文溯》的视觉 Skill 执行器。当前 Skill：{}（{}）。\n\n必须遵循以下 Skill 指令：\n{}\n\n{}",
        package.info.name,
        package.manifest.id,
        package.instructions.trim(),
        AGENT_RUNTIME_CONTRACT
    );
    let user = format!(
        "工作区：{}\n请读取 note.md、brief.md、task.md 和 skill/ 目录，执行该 Skill，把最终结果写到工作区根目录 result.json。\n用户写作要求：\n{}",
        workspace.display(),
        if brief.trim().is_empty() { "无" } else { brief.trim() }
    );
    let tools = workspace_tools();
    let timeout_secs = if package.manifest.timeout_secs == 0 {
        RUN_TIMEOUT_SECS
    } else {
        package.manifest.timeout_secs.clamp(30, 900)
    };
    let budget = AgentBudget {
        max_rounds: 24,
        max_prompt_tokens: 800_000,
        max_wall_ms: timeout_secs * 1000,
        max_tool_calls: 60,
        max_tool_calls_per_name: 30,
        max_context_chars: 160_000,
        max_tool_output_chars: 12_000,
    };
    let repairs = AtomicUsize::new(0);
    let finish_workspace = workspace.to_path_buf();
    let on_finish = move |_response: &ToolChatResult| -> FinishAction {
        let result_path = finish_workspace.join("result.json");
        let candidate = std::fs::read_to_string(&result_path).ok();
        let outcome = match candidate.as_deref() {
            Some(text) => validate_result_file(&finish_workspace, text)
                .map(|_| text.to_string()),
            None => Err("工作区里没有 result.json".to_string()),
        };
        match outcome {
            Ok(text) => FinishAction::Accept {
                output: Some(text),
            },
            Err(error) => {
                let attempt = repairs.fetch_add(1, Ordering::SeqCst) + 1;
                if attempt <= 2 {
                    FinishAction::Retry {
                        feedback: format!(
                            "产出校验未通过：{error}。请立即修复并写出工作区根目录的 result.json。格式为 {{\"visuals\":[{{\"anchor\":\"...\",\"html\":\"...\"}}]}}；没有值得画的内容时写 {{\"visuals\":[]}}。写完后不要再调用工具，直接结束。"
                        ),
                    }
                } else {
                    FinishAction::Fail(format!("{error}（已尝试 2 次自动修复）"))
                }
            }
        }
    };
    let on_tool = {
        let workspace = workspace.to_path_buf();
        let token = token.clone();
        move |call: ToolCall| -> ToolFuture {
            let workspace = workspace.clone();
            let token = token.clone();
            Box::pin(async move {
                let (observation, args) = execute_workspace_tool(&workspace, &call, &token).await;
                ToolOutcome::new(observation, args)
            })
        }
    };
    let hooks = AgentHooks {
        log,
        turn: &|_| {},
    };
    match agent_runtime::run_loop(
        ai,
        &system,
        &user,
        &tools,
        None,
        Some(0.2),
        None,
        &budget,
        &hooks,
        &on_tool,
        &on_finish,
        token,
    )
    .await
    {
        Ok(outcome) => {
            add_agent_usage(store, job_id, usage, &outcome.usage, cost)?;
            let text = outcome
                .output
                .or_else(|| std::fs::read_to_string(workspace.join("result.json")).ok())
                .ok_or_else(|| "Skill agent 没有写出 result.json".to_string())?;
            let value = extract_json(&text)?;
            Ok((value, outcome.rounds as u64, outcome.turns.len()))
        }
        Err(failure) => {
            let _ = add_agent_usage(store, job_id, usage, &failure.usage, cost);
            Err(format!("Skill agent 失败：{}", failure.error))
        }
    }
}

async fn run_command(
    workspace: &Path,
    note: &str,
    brief: &str,
    package: &SkillPackage,
    token: &CancellationToken,
) -> Result<Value, String> {
    let max_visuals = package.manifest.max_visuals.clamp(1, 4);
    prepare_workspace(workspace, package, note, brief, max_visuals)?;
    let input_path = workspace.join("input.json");
    let input = json!({
        "skill": package.manifest.id,
        "note": note,
        "brief": brief,
        "maxVisuals": max_visuals,
        "workspace": workspace.to_string_lossy(),
        "skillDir": workspace.join("skill").to_string_lossy(),
        "output": workspace.join("result.json").to_string_lossy(),
        "contract": OUTPUT_CONTRACT,
    });
    std::fs::write(
        &input_path,
        serde_json::to_string_pretty(&input).unwrap_or_default(),
    )
    .map_err(|error| format!("写入 input.json 失败：{error}"))?;
    let command = &package.manifest.command;
    let program = command
        .first()
        .map(|value| value.trim())
        .filter(|value| !value.is_empty())
        .ok_or_else(|| "Skill 没有配置 command".to_string())?;
    let program = if let Some(relative) = resolve_skill_file(
        package.dir.as_deref().unwrap_or(workspace),
        program,
    ) {
        let copied_relative = relative
            .strip_prefix(package.dir.as_deref().unwrap_or(workspace))
            .unwrap_or(Path::new(program));
        workspace.join("skill").join(copied_relative)
    } else {
        PathBuf::from(program)
    };
    let mut process = tokio::process::Command::new(program);
    for arg in command.iter().skip(1) {
        let arg = arg
            .replace("{workspace}", &workspace.to_string_lossy())
            .replace("{skill}", &workspace.join("skill").to_string_lossy())
            .replace("{input}", &input_path.to_string_lossy())
            .replace("{output}", &workspace.join("result.json").to_string_lossy());
        process.arg(arg);
    }
    process
        .current_dir(workspace)
        .env("YEBIAN_WORKSPACE", workspace)
        .env("YEBIAN_SKILL_DIR", workspace.join("skill"))
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .kill_on_drop(true);
    #[cfg(windows)]
    {
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        process.creation_flags(CREATE_NO_WINDOW);
    }
    let timeout_secs = if package.manifest.timeout_secs == 0 {
        COMMAND_TIMEOUT_SECS
    } else {
        package.manifest.timeout_secs.clamp(10, 600)
    };
    let output = tokio::select! {
        _ = token.cancelled() => return Err("已取消".into()),
        result = tokio::time::timeout(Duration::from_secs(timeout_secs), process.output()) => {
            match result {
                Ok(Ok(output)) => output,
                Ok(Err(error)) => return Err(format!("Skill 命令启动失败：{error}")),
                Err(_) => return Err(format!("Skill 命令超时（{timeout_secs} 秒）")),
            }
        }
    };
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        let detail = if !stderr.trim().is_empty() {
            stderr
        } else {
            stdout
        };
        return Err(format!(
            "Skill 命令退出失败（{}）：{}",
            output.status.code().unwrap_or(-1),
            clip_chars(detail.trim(), 500)
        ));
    }
    let text = std::fs::read_to_string(workspace.join("result.json"))
        .map_err(|error| format!("Skill 没有写出可读的 result.json：{error}"))?;
    let value = extract_json(&text)?;
    validate_result_file(workspace, &serde_json::to_string(&value).unwrap_or_default())?;
    Ok(value)
}

#[allow(clippy::too_many_arguments)]
pub async fn apply(
    store: &ProductionStore,
    job_id: &str,
    cache_dir: &Path,
    skills_root: &Path,
    note: &str,
    brief: &str,
    skill_id: &str,
    ai: &AiConfig,
    usage: &mut Usage,
    cost: &CostModel,
    token: &CancellationToken,
    log: &(dyn Fn(&str) + Send + Sync),
) -> Result<VisualOutcome, String> {
    let package = load_package(skills_root, skill_id)?;
    if !package.info.ready {
        return Err(format!(
            "视觉 Skill「{}」未就绪：{}",
            package.info.name, package.info.issue
        ));
    }
    let cleaned = visual::strip_legacy_visuals(note);
    let max_visuals = package.manifest.max_visuals.clamp(1, 4);
    let workspace = workspace_dir(cache_dir, job_id, &package.manifest.id);
    std::fs::create_dir_all(&workspace)
        .map_err(|error| format!("创建 Skill 工作区失败：{error}"))?;
    log(&format!(
        "视觉 Skill：{}（{}，隔离工作区 {}）",
        package.info.name,
        package.manifest.id,
        workspace.display()
    ));

    let (value, rounds, turns) = match package.manifest.runtime.as_str() {
        "prompt" => {
            let content = run_prompt(
                store, job_id, &cleaned, brief, &package, ai, usage, cost, token, log,
            )
            .await?;
            let value = extract_json(&content)?;
            (value, 1u64, 1usize)
        }
        "agent" => {
            run_agent(
                store, job_id, &workspace, &cleaned, brief, &package, ai, usage, cost, token,
                log,
            )
            .await?
        }
        "command" => {
            let value = run_command(&workspace, &cleaned, brief, &package, token).await?;
            (value, 0u64, 0usize)
        }
        other => return Err(format!("未知视觉 Skill runtime：{other}")),
    };
    let raw = parse_raw_result(&value)?;
    let (visuals, mut warnings) =
        collect_skill_visuals(&workspace, &package.manifest.id, &cleaned, raw, max_visuals)?;
    for warning in &warnings {
        log(warning);
    }
    if visuals.is_empty() {
        let mut outcome = VisualOutcome::skipped(
            &cleaned,
            if warnings.is_empty() {
                "视觉 Skill 判断这篇笔记不需要图"
            } else {
                "视觉 Skill 的图没有通过锚点或内容检查"
            },
        );
        outcome.skill_id = package.manifest.id.clone();
        outcome.skill_report = Some(json!({
            "skillId": package.manifest.id,
            "skillName": package.info.name,
            "runtime": package.manifest.runtime,
            "source": package.info.source,
            "workspace": workspace.to_string_lossy(),
            "visuals": [],
            "warnings": warnings,
        }));
        return Ok(outcome);
    }

    let rendered: Vec<String> = visuals.iter().map(|item| item.html.clone()).collect();
    let mut checks = Vec::new();
    match visual_qa::measure_isolated(&rendered, token).await {
        Ok(value) => checks = value,
        Err(error) => {
            warnings.push(format!("真实渲染验收不可用：{error}"));
            log(&format!("真实渲染验收不可用：{error}"));
        }
    }
    let failed: BTreeSet<usize> = checks
        .iter()
        .filter(|check| !check.pass())
        .map(|check| check.index)
        .collect();
    if !failed.is_empty() {
        for check in checks.iter().filter(|check| !check.pass()) {
            let message = format!(
                "第 {} 张图真实渲染验收未通过（{}）：{}",
                check.index + 1,
                check.label(),
                check.errors.join("；")
            );
            warnings.push(message.clone());
            log(&message);
        }
    }
    let mut kept_visuals = Vec::new();
    let mut kept_html = Vec::new();
    for (index, visual) in visuals.into_iter().enumerate() {
        if failed.contains(&index) {
            continue;
        }
        kept_html.push(visual.html.clone());
        kept_visuals.push(visual);
    }
    checks.retain(|check| !failed.contains(&check.index));
    if kept_visuals.is_empty() {
        let mut outcome = VisualOutcome::skipped(
            &cleaned,
            "视觉 Skill 的图未通过真实渲染验收，保留正文",
        );
        outcome.skill_id = package.manifest.id.clone();
        outcome.skill_report = Some(json!({
            "skillId": package.manifest.id,
            "skillName": package.info.name,
            "runtime": package.manifest.runtime,
            "source": package.info.source,
            "workspace": workspace.to_string_lossy(),
            "visuals": [],
            "warnings": warnings,
        }));
        return Ok(outcome);
    }

    let mut plan = VisualPlan {
        visuals: kept_visuals
            .iter()
            .map(|visual| VisualPlacement {
                anchor: visual.anchor.clone(),
                spec: VisualSpec {
                    kind: format!("skill:{}", package.manifest.id),
                    eyebrow: package.manifest.id.clone(),
                    title: if visual.title.is_empty() {
                        package.info.name.clone()
                    } else {
                        visual.title.clone()
                    },
                    note: visual.note.clone(),
                    ..VisualSpec::default()
                },
            })
            .collect(),
    };

    let mut judge_report: Option<JudgeReport> = None;
    match visual_judge::configure(store, cache_dir).await {
        Ok((config, judge_cost)) => {
            let indices: Vec<usize> = (0..kept_html.len()).collect();
            log(&format!(
                "审美评审（Skill {}）：{}",
                package.info.name, config.model
            ));
            match visual_judge::review(
                store,
                job_id,
                &cleaned,
                &plan,
                &kept_html,
                &indices,
                &config,
                &judge_cost,
                usage,
                token,
                0,
                log,
            )
            .await
            {
                Ok(review) => {
                    judge_report = Some(review.report);
                }
                Err(error) => {
                    warnings.push(format!("审美评审不可用：{error}"));
                    log(&format!("审美评审不可用：{error}"));
                }
            }
        }
        Err(error) => {
            warnings.push(format!("审美评审未启用：{error}"));
        }
    }

    if judge_report.is_none() {
        for visual in &mut plan.visuals {
            if visual.spec.note.trim().is_empty() {
                visual.spec.note = "由视觉 Skill 生成".into();
            }
        }
    }
    let body = insert_skill_visuals(&cleaned, &kept_visuals);
    let report = json!({
        "skillId": package.manifest.id,
        "skillName": package.info.name,
        "runtime": package.manifest.runtime,
        "source": package.info.source,
        "workspace": workspace.to_string_lossy(),
        "rounds": rounds,
        "turns": turns,
        "warnings": warnings,
        "visuals": kept_visuals
            .iter()
            .map(|visual| json!({
                "anchor": visual.anchor,
                "title": visual.title,
                "note": visual.note,
                "source": visual.source,
                "html": visual.html,
            }))
            .collect::<Vec<_>>(),
    });
    Ok(VisualOutcome {
        body,
        plan,
        checks,
        render_html: kept_html.join("\n"),
        judge: judge_report,
        skipped_reason: String::new(),
        warning: warnings.join("；"),
        skill_id: package.manifest.id,
        skill_report: Some(report),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    fn temp_dir(label: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "yebian-visual-skill-{label}-{}",
            uuid::Uuid::new_v4().simple()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    async fn mock_llm(responses: Vec<(u16, String)>) -> (String, Arc<AtomicUsize>) {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind mock");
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
                    loop {
                        let read = stream.read(&mut chunk).await.unwrap_or(0);
                        if read == 0 {
                            return;
                        }
                        buffer.extend_from_slice(&chunk[..read]);
                        if let Some(pos) = buffer.windows(4).position(|w| w == b"\r\n\r\n") {
                            let header_end = pos + 4;
                            let headers =
                                String::from_utf8_lossy(&buffer[..header_end]).to_lowercase();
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
                            let reason = if status == 200 { "OK" } else { "Error" };
                            let response = format!(
                                "HTTP/1.1 {status} {reason}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                                body.len(),
                                body
                            );
                            let _ = stream.write_all(response.as_bytes()).await;
                            let _ = stream.flush().await;
                            return;
                        }
                    }
                });
            }
        });
        (format!("http://{addr}/v1"), calls)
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

    #[test]
    fn builtin_skills_are_discoverable_and_ready() {
        let root = temp_dir("builtins");
        let listed = list(&root);
        assert!(listed.len() >= 6);
        for id in [
            "diagram-design",
            "excalidraw-diagram",
            "baoyu-infographic",
            "canvas-design",
            "antv-chart",
            "html-diagram",
        ] {
            let item = listed
                .iter()
                .find(|item| item.id == id)
                .unwrap_or_else(|| panic!("missing builtin {id}"));
            assert!(item.ready, "{id}: {}", item.issue);
            assert!(item.builtin);
            assert_eq!(item.runtime, "prompt");
        }
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn external_manifest_and_raw_skill_are_isolated_options() {
        let root = temp_dir("external");
        let command_dir = root.join("local-render");
        std::fs::create_dir_all(&command_dir).unwrap();
        std::fs::write(
            command_dir.join("skill.json"),
            r#"{
              "id":"local-render",
              "name":"Local Render",
              "runtime":"command",
              "command":["node","skill/render.mjs","{input}"],
              "maxVisuals":1
            }"#,
        )
        .unwrap();
        let raw_dir = root.join("raw-agent");
        std::fs::create_dir_all(&raw_dir).unwrap();
        std::fs::write(
            raw_dir.join("SKILL.md"),
            "---\nname: Raw Agent\ndescription: Drop-in Agent Skill\n---\n\n# Raw\n",
        )
        .unwrap();
        let invalid_dir = root.join("broken");
        std::fs::create_dir_all(&invalid_dir).unwrap();
        std::fs::write(invalid_dir.join("skill.json"), "{oops").unwrap();

        let listed = list(&root);
        let command = listed.iter().find(|item| item.id == "local-render").unwrap();
        assert_eq!(command.runtime, "command");
        assert!(command.ready, "{}", command.issue);
        assert!(!command.builtin);
        let raw = listed.iter().find(|item| item.id == "raw-agent").unwrap();
        assert_eq!(raw.runtime, "agent");
        assert_eq!(raw.name, "Raw Agent");
        assert!(raw.ready);
        let broken = listed.iter().find(|item| item.id == "broken").unwrap();
        assert!(!broken.ready);
        assert!(broken.issue.contains("skill.json"));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn import_copies_skill_and_external_directory_overrides_builtin() {
        let root = temp_dir("import");
        let source = root.join("source").join("imported-skill");
        std::fs::create_dir_all(&source).unwrap();
        std::fs::write(
            source.join("SKILL.md"),
            "---\nname: Imported Skill\ndescription: Copied for isolated testing\n---\n\n# Imported\n",
        )
        .unwrap();
        let skills_root = root.join("skills");
        let imported = import_dir(&skills_root, &source).expect("import raw skill");
        assert_eq!(imported.id, "imported-skill");
        assert!(imported.ready);
        assert_eq!(imported.runtime, "agent");
        assert!(skills_root.join("imported-skill").join("SKILL.md").is_file());
        assert!(import_dir(&skills_root, &source).is_err());

        let override_dir = skills_root.join("diagram-design");
        std::fs::create_dir_all(&override_dir).unwrap();
        std::fs::write(
            override_dir.join("skill.json"),
            r#"{"id":"diagram-design","name":"My Diagram Specialization","runtime":"prompt","maxVisuals":1}"#,
        )
        .unwrap();
        std::fs::write(override_dir.join("instructions.md"), "# Custom\n").unwrap();
        let listed = list(&skills_root);
        let custom = listed
            .iter()
            .find(|item| item.id == "diagram-design")
            .unwrap();
        assert_eq!(custom.name, "My Diagram Specialization");
        assert!(!custom.builtin);
        assert!(custom.ready);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn sanitizer_strips_scripts_and_scopes_body_selectors() {
        let html = r#"<html><head><style>body{color:#111} .hero{margin:0;background:url(https://evil.test/bg.png)} :root{--x:1}</style></head><body><h2 class="hero">标题</h2><script>alert(1)</script><div onclick="x()">正文</div><img src="https://evil.test/a.png"></body></html>"#;
        let clean = normalize_fragment(html);
        assert!(!clean.to_ascii_lowercase().contains("<script"));
        assert!(!clean.contains("onclick"));
        assert!(!clean.contains("evil.test"));
        assert!(clean.contains(".ybv-skill-root{color:#111}"));
        assert!(clean.contains(".hero{margin:0;background:none}"));
        assert!(clean.contains(".ybv-skill-root{--x:1}"));
        assert!(clean.contains("标题"));
        assert!(!clean.contains("<html"));
        assert!(!clean.contains("<body"));
    }

    #[test]
    fn anchors_can_be_sections_top_or_end_but_fake_anchors_are_dropped() {
        let note = "# 标题\n\n引言。\n\n## 一节\n\n正文一。\n\n## 二节\n\n正文二。\n\n<!-- yebian-claims\n[]\n-->";
        let raw: Vec<RawSkillVisual> = serde_json::from_value(json!([
            {"anchor":"## 一节","title":"一","html":"<div class='a'>A</div>"},
            {"anchor":"__top__","title":"封面","html":"<div class='b'>B</div>"},
            {"anchor":"不存在的标题","html":"<div class='c'>C</div>"},
            {"anchor":"__end__","title":"收尾","html":"<div class='d'>D</div>"}
        ]))
        .unwrap();
        let root = temp_dir("anchor");
        let (visuals, warnings) =
            collect_skill_visuals(&root, "test-skill", note, raw, 4).unwrap();
        assert_eq!(visuals.len(), 3);
        assert!(warnings.iter().any(|item| item.contains("锚点不在正文中")));
        let body = insert_skill_visuals(note, &visuals);
        assert!(body.find("class=\"b\"").unwrap() < body.find("正文一").unwrap());
        assert!(body.find("正文一").unwrap() < body.find("class=\"a\"").unwrap());
        assert!(body.find("正文二").unwrap() < body.find("class=\"d\"").unwrap());
        assert!(body.find("class=\"d\"").unwrap() < body.find("<!-- yebian-claims").unwrap());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn path_confinement_rejects_parent_and_absolute_paths() {
        let root = temp_dir("paths");
        assert!(resolve_workspace_path(&root, "assets/a.png").is_ok());
        assert!(resolve_workspace_path(&root, "../secret.txt").is_err());
        assert!(resolve_workspace_path(&root, "/etc/passwd").is_err());
        assert!(resolve_workspace_path(&root, "C:/Windows/win.ini").is_err());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[tokio::test]
    async fn command_skill_runs_in_its_own_workspace_and_produces_free_html() {
        if std::process::Command::new("node")
            .arg("--version")
            .output()
            .is_err()
        {
            return;
        }
        let root = temp_dir("command-run");
        let skill_dir = root.join("skills").join("free-html");
        std::fs::create_dir_all(&skill_dir).unwrap();
        std::fs::write(
            skill_dir.join("skill.json"),
            r#"{
              "id":"free-html",
              "name":"Free HTML",
              "runtime":"command",
              "command":["node","skill/render.mjs","{input}"],
              "maxVisuals":1
            }"#,
        )
        .unwrap();
        std::fs::write(
            skill_dir.join("render.mjs"),
            r#"import fs from 'node:fs';
const input = JSON.parse(fs.readFileSync(process.argv[2], 'utf8'));
const firstHeading = input.note.split('\n').find((line) => line.startsWith('## '));
fs.writeFileSync('result.json', JSON.stringify({
  visuals: [{
    anchor: firstHeading,
    title: '自由输出',
    html: '<style>.box{padding:18px;border:1px solid #123;border-radius:0}</style><div class="box"><b>自由 HTML</b><p>不是原来的八种图型</p></div>'
  }]
}));
"#,
        )
        .unwrap();
        let cache_dir = root.join("production");
        std::fs::create_dir_all(&cache_dir).unwrap();
        let store = ProductionStore::open(&root.join("test.sqlite")).unwrap();
        let note = "## 一节\n\n正文内容。";
        let ai = AiConfig {
            provider: "mock".into(),
            protocol: "openai".into(),
            base_url: "http://127.0.0.1:1".into(),
            model: "mock".into(),
            api_key: "x".into(),
            retries: 0,
        };
        let mut usage = Usage::default();
        let cost = CostModel {
            price: None,
            asr_price_per_minute: 0.0,
        };
        let token = CancellationToken::new();
        let logs = std::sync::Mutex::new(Vec::<String>::new());
        let log = |message: &str| logs.lock().unwrap().push(message.to_string());
        let outcome = apply(
            &store,
            "job-command",
            &cache_dir,
            &root.join("skills"),
            note,
            "",
            "free-html",
            &ai,
            &mut usage,
            &cost,
            &token,
            &log,
        )
        .await
        .expect("command skill");
        assert_eq!(outcome.skill_id, "free-html");
        assert_eq!(
            outcome.plan.visuals.len(),
            1,
            "skipped={} warning={} logs={:?}",
            outcome.skipped_reason,
            outcome.warning,
            logs.lock().unwrap()
        );
        assert!(outcome.body.contains("自由 HTML"));
        assert!(outcome.body.contains("ybv-skill-root"));
        assert!(!outcome.body.contains("ybv-timeline"));
        assert!(outcome.skill_report.as_ref().unwrap()["workspace"]
            .as_str()
            .unwrap()
            .contains("skill-runs"));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[tokio::test]
    async fn agent_skill_uses_isolated_tools_and_result_contract() {
        let root = temp_dir("agent-run");
        let skill_dir = root.join("skills").join("raw-agent");
        std::fs::create_dir_all(&skill_dir).unwrap();
        std::fs::write(
            skill_dir.join("SKILL.md"),
            "---\nname: Raw Agent\ndescription: Test agent skill\n---\n\n# Raw Agent\n\nRead note.md, write result.json.\n",
        )
        .unwrap();
        let result = json!({
            "visuals": [{
                "anchor": "## 一节",
                "title": "Agent 图",
                "html": "<style>.agent-card{padding:16px;border:1px solid #345}</style><div class=\"agent-card\"><h3>Agent 输出</h3><p>来自隔离工作区</p></div>"
            }]
        })
        .to_string();
        let (base_url, calls) = mock_llm(vec![
            (
                200,
                reply_tool(
                    "write_file",
                    json!({"path": "result.json", "content": result}),
                ),
            ),
            (200, reply_text("完成")),
        ])
        .await;
        let cache_dir = root.join("production");
        std::fs::create_dir_all(&cache_dir).unwrap();
        let store = ProductionStore::open(&root.join("test.sqlite")).unwrap();
        let ai = AiConfig {
            provider: "mock".into(),
            protocol: "openai".into(),
            base_url,
            model: "mock".into(),
            api_key: "x".into(),
            retries: 0,
        };
        let mut usage = Usage::default();
        let cost = CostModel {
            price: None,
            asr_price_per_minute: 0.0,
        };
        let token = CancellationToken::new();
        let logs = std::sync::Mutex::new(Vec::<String>::new());
        let log = |message: &str| logs.lock().unwrap().push(message.to_string());
        let outcome = apply(
            &store,
            "job-agent",
            &cache_dir,
            &root.join("skills"),
            "## 一节\n\n正文内容。",
            "",
            "raw-agent",
            &ai,
            &mut usage,
            &cost,
            &token,
            &log,
        )
        .await
        .expect("agent skill");
        assert_eq!(
            outcome.plan.visuals.len(),
            1,
            "skipped={} warning={} logs={:?}",
            outcome.skipped_reason,
            outcome.warning,
            logs.lock().unwrap()
        );
        assert!(calls.load(Ordering::SeqCst) >= 2);
        assert!(outcome.body.contains("Agent 输出"));
        assert_eq!(
            outcome.skill_report.as_ref().unwrap()["runtime"],
            "agent"
        );
        assert!(usage.prompt_tokens >= 220);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[tokio::test]
    async fn prompt_skill_keeps_its_own_html_instead_of_force_mapping_to_spec() {
        let root = temp_dir("prompt-run");
        let skill_dir = root.join("skills").join("poster-prompt");
        std::fs::create_dir_all(&skill_dir).unwrap();
        std::fs::write(
            skill_dir.join("skill.json"),
            r#"{"id":"poster-prompt","name":"Poster Prompt","runtime":"prompt","maxVisuals":1}"#,
        )
        .unwrap();
        std::fs::write(
            skill_dir.join("instructions.md"),
            "# Poster\n\nDesign a poster with a strong composition.\n",
        )
        .unwrap();
        let answer = json!({
            "visuals": [{
                "anchor": "## 一节",
                "title": "海报",
                "html": "<style>.poster{margin:0;padding:24px;background:#101418;color:#fff}</style><div class=\"poster\"><b>不是旧图型</b></div>"
            }]
        })
        .to_string();
        let (base_url, calls) = mock_llm(vec![(200, reply_text(&answer))]).await;
        let cache_dir = root.join("production");
        std::fs::create_dir_all(&cache_dir).unwrap();
        let store = ProductionStore::open(&root.join("test.sqlite")).unwrap();
        let ai = AiConfig {
            provider: "mock".into(),
            protocol: "openai".into(),
            base_url,
            model: "mock".into(),
            api_key: "x".into(),
            retries: 0,
        };
        let mut usage = Usage::default();
        let cost = CostModel {
            price: None,
            asr_price_per_minute: 0.0,
        };
        let token = CancellationToken::new();
        let logs = std::sync::Mutex::new(Vec::<String>::new());
        let log = |message: &str| logs.lock().unwrap().push(message.to_string());
        let outcome = apply(
            &store,
            "job-prompt",
            &cache_dir,
            &root.join("skills"),
            "## 一节\n\n正文内容。",
            "",
            "poster-prompt",
            &ai,
            &mut usage,
            &cost,
            &token,
            &log,
        )
        .await
        .expect("prompt skill");
        assert_eq!(
            outcome.plan.visuals.len(),
            1,
            "skipped={} warning={} logs={:?}",
            outcome.skipped_reason,
            outcome.warning,
            logs.lock().unwrap()
        );
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        assert!(outcome.body.contains("不是旧图型"));
        assert!(outcome.body.contains(".poster{margin:0;padding:24px;background:#101418;color:#fff}"));
        assert!(outcome.plan.visuals[0].spec.kind.starts_with("skill:"));
        let _ = std::fs::remove_dir_all(&root);
    }
}
