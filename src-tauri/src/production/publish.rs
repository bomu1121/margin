use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

use chrono::Utc;

use crate::artifact::{
    ArtifactExpand, ArtifactFile, ArtifactRun, ArtifactSource, ArtifactUsage, NoteLayoutMeta,
    OUTBOX_DIR, REGISTRY_DIR,
};
use crate::production::store::ProductionStore;
use crate::production::{Job, SourceSpec};
use crate::vault;

pub struct PublishInput<'a> {
    pub root: &'a Path,
    pub job: &'a Job,
    pub body: String,
    pub tags: Vec<String>,
    pub entities: HashMap<String, Vec<String>>,
    pub prompt_tokens: u64,
    pub completion_tokens: u64,
    pub estimated_cost: f64,
    pub currency: String,
    pub model: String,
    pub prompt: String,
    /// Resolved destination folder (relative); empty keeps the legacy
    /// manual→ScribeFlow / auto→待整理 behaviour.
    pub folder: String,
}

pub struct LayoutAttachment {
    pub html: String,
    pub body_hash: String,
    pub visual_count: usize,
    pub generated_at: String,
}

/// Render the deterministic whole-note reading layout from the canonical
/// publish body and the job's real metadata. Returns an error when the
/// rendered document cannot be attached safely; callers keep the Markdown.
pub(crate) fn layout_attachment_for_job(
    job: &Job,
    body: &str,
    tags: &[String],
    generated_at: &str,
) -> Result<LayoutAttachment, String> {
    let canonical = ensure_body(body, &job.title);
    let title = source_video_title(&job.source)
        .or_else(|| extract_h1(&canonical))
        .unwrap_or_else(|| job.title.clone());
    let source = source_meta(&job.template_id, &job.source);
    let rendered = crate::production::editorial_layout::render(
        &crate::production::editorial_layout::LayoutInput {
            title: &title,
            body: &canonical,
            tags,
            source_label: &source.label,
            source_author: &source.author,
            source_url: &source.url,
            published_at: &source.published_at,
            generated_at,
        },
    );
    let body_hash = crate::production::editorial_layout::body_hash(&canonical);
    validate_rendered_layout(&rendered, &canonical, &body_hash)?;
    Ok(LayoutAttachment {
        html: rendered.html,
        body_hash,
        visual_count: rendered.visual_count,
        generated_at: generated_at.to_string(),
    })
}

/// Shared safety checks for a freshly rendered whole-note layout. Any defect
/// keeps the Markdown note readable and drops the layout attachment.
pub(crate) fn validate_rendered_layout(
    rendered: &crate::production::editorial_layout::RenderedLayout,
    canonical_body: &str,
    body_hash: &str,
) -> Result<(), String> {
    if rendered.body_hash != body_hash
        || body_hash != crate::production::editorial_layout::body_hash(canonical_body)
    {
        return Err("布局正文摘要与发布正文不一致".into());
    }
    if rendered.html.trim().is_empty() {
        return Err("布局 HTML 为空".into());
    }
    if rendered.html.len() as u64 > crate::outbox::LAYOUT_HTML_LIMIT {
        return Err("布局 HTML 超过 4MB".into());
    }
    if rendered.html.to_ascii_lowercase().contains("<script") {
        return Err("布局 HTML 含脚本".into());
    }
    let counted = rendered.html.matches("class=\"plate\"").count()
        + rendered.html.matches("class=\"pull\"").count();
    if counted != rendered.visual_count {
        return Err("布局 visualCount 不一致".into());
    }
    Ok(())
}

pub fn publish(store: &ProductionStore, input: PublishInput<'_>) -> Result<String, String> {
    publish_with_layout(store, input, None)
}

pub fn publish_with_layout(
    store: &ProductionStore,
    input: PublishInput<'_>,
    layout: Option<LayoutAttachment>,
) -> Result<String, String> {
    let body = ensure_body(&input.body, &input.job.title);
    let source_title = if input.job.template_id == "ai-note" {
        source_video_title(&input.job.source)
    } else {
        None
    };
    let body_sha = crate::production::checkpoint::sha256_bytes(body.as_bytes());
    if let Some(note) = claim_existing(&input.root, &input.job, &body_sha)? {
        return Ok(note);
    }
    let folder = if input.folder.trim().is_empty() {
        if input.job.options.auto {
            crate::artifact::STAGING_FOLDER.to_string()
        } else {
            String::new()
        }
    } else {
        safe_folder(&input.folder).unwrap_or_else(|| crate::artifact::STAGING_FOLDER.to_string())
    };
    let title = source_title
        .or_else(|| extract_h1(&body))
        .unwrap_or_else(|| input.job.title.clone());
    let note_type = note_type(input.job);
    let source = source_meta(&input.job.template_id, &input.job.source);
    let revision = next_revision(input.root, &input.job.note_id);
    let generated_at = Utc::now().to_rfc3339();
    let body_hash = crate::production::editorial_layout::body_hash(&body);
    // A layout attachment that fails validation is dropped; the Markdown note
    // still publishes normally.
    let mut layout_meta: Option<NoteLayoutMeta> = None;
    let mut layout_html: Option<String> = None;
    if let Some(attachment) = layout {
        if attachment.body_hash != body_hash {
            log::warn!("布局 bodyHash 与发布正文不一致，已忽略布局");
        } else {
            let layout_generated_at = if attachment.generated_at.trim().is_empty() {
                generated_at.clone()
            } else {
                attachment.generated_at.clone()
            };
            let meta = crate::outbox::layout_meta(
                &input.job.note_id,
                revision,
                &body_hash,
                attachment.visual_count,
                &layout_generated_at,
            );
            match crate::outbox::validate_layout_meta(
                &meta,
                revision,
                &body_hash,
                &attachment.html,
            ) {
                Ok(()) => {
                    layout_meta = Some(meta);
                    layout_html = Some(attachment.html);
                }
                Err(error) => {
                    log::warn!("布局附件未通过发布校验，已降级为正文：{error}");
                }
            }
        }
    }
    let package = input
        .root
        .join(OUTBOX_DIR)
        .join(&input.job.note_id)
        .join(revision.to_string());
    let temp = package.with_extension("tmp");
    let _ = fs::remove_dir_all(&temp);
    fs::create_dir_all(&temp).map_err(|error| error.to_string())?;
    fs::write(temp.join("note.md"), body.as_bytes()).map_err(|error| error.to_string())?;
    if let Some(html) = &layout_html {
        if let Some(meta) = &layout_meta {
            fs::write(
                temp.join("layout.json"),
                serde_json::to_string_pretty(meta).map_err(|error| error.to_string())?,
            )
            .map_err(|error| error.to_string())?;
            fs::write(temp.join("note.html"), html.as_bytes())
                .map_err(|error| error.to_string())?;
        }
    }
    let artifact = ArtifactFile {
        schema: "yebian.artifact.v2".into(),
        artifact_id: input.job.note_id.clone(),
        note_id: input.job.note_id.clone(),
        source_key: ProductionStore::source_key_for(&input.job.source),
        revision,
        status: "ready".into(),
        note: String::new(),
        // A rerun started from a specific note pins its exact path. Ordinary
        // jobs keep the old behavior and let the registry/front-matter id
        // decide where a moved note lives now.
        note_rel_path: if input.job.options.trace_note_id.trim().is_empty() {
            String::new()
        } else {
            input.job.note_rel_path.clone()
        },
        folder: folder.clone(),
        title: title.clone(),
        note_type,
        note_mode: input.job.options.note_mode.clone(),
        domain: String::new(),
        tags: input
            .tags
            .into_iter()
            .filter(|tag| tag != "自动制作")
            .collect(),
        entities: input.entities,
        source: Some(source),
        run: Some(ArtifactRun {
            project_id: "yebian-production".into(),
            project_name: input.job.template_id.clone(),
            run_id: input.job.id.clone(),
            node_id: "publish".into(),
            prompt: input.prompt,
            model: input.model,
        }),
        generated_at,
        usage: Some(ArtifactUsage {
            prompt_tokens: input.prompt_tokens as i64,
            completion_tokens: input.completion_tokens as i64,
            estimated_cost: input.estimated_cost,
            currency: input.currency,
        }),
        assets: Vec::new(),
        error: None,
        conflict_action: input.job.options.conflict_action.clone(),
        expand: if input.job.template_id == "expand-note" {
            Some(ArtifactExpand {
                parent_id: input.job.options.expand_parent_id.clone(),
                parent_title: input.job.options.expand_parent_title.clone(),
                root_id: input.job.options.expand_root_id.clone(),
                root_title: input.job.options.expand_root_title.clone(),
                question: input.job.options.expand_question.clone(),
                quote: input.job.options.expand_quote.clone(),
                block_id: input.job.options.expand_block_id.clone(),
                why: input.job.options.expand_why.clone(),
                depth: input.job.options.expand_depth,
                order: input.job.options.expand_order,
            })
        } else {
            None
        },
        layout: layout_meta,
    };
    fs::write(
        temp.join("artifact.json"),
        serde_json::to_string_pretty(&artifact).map_err(|error| error.to_string())?,
    )
    .map_err(|error| error.to_string())?;
    fs::write(temp.join("READY"), "").map_err(|error| error.to_string())?;
    let _ = fs::remove_dir_all(&package);
    fs::rename(&temp, &package).map_err(|error| error.to_string())?;

    let report = crate::outbox::drain(input.root);
    if let Some(error) = report.errors.first() {
        return Err(format!("入库失败：{error}"));
    }
    let published = crate::artifact::registry_for_note(input.root, &input.job.note_id)
        .map(|item| item.note_rel_path)
        .filter(|path| !path.is_empty());
    if let Some(path) = published {
        if let Err(error) = store.mark_note_new(&input.job.note_id) {
            log::warn!("could not mark published note as new: {error}");
        }
        Ok(path)
    } else {
        Err("入库完成但没有找到注册表记录".to_string())
    }
}

/// Only relative, normal folders are accepted; `..`, absolute paths and
/// drive prefixes fall back to 待整理 at the call site.
fn safe_folder(value: &str) -> Option<String> {
    let cleaned = value.trim().trim_matches('/').replace('\\', "/");
    if cleaned.is_empty() {
        return None;
    }
    let path = Path::new(&cleaned);
    if path.is_absolute() {
        return None;
    }
    for component in path.components() {
        match component {
            std::path::Component::Normal(_) => {}
            std::path::Component::CurDir => {}
            _ => return None,
        }
    }
    Some(cleaned)
}

pub fn related_notes(
    root: &Path,
    job: &Job,
    fields: &[String],
    values: &HashMap<String, Vec<String>>,
) -> Vec<String> {
    if fields.is_empty() || values.is_empty() {
        return Vec::new();
    }
    let current_title = job.title.trim();
    let mut matches: Vec<(usize, String)> = Vec::new();
    for path in vault::walk_notes(root) {
        let Some(note) = vault::parse_file_at(&path, root, vault::mtime_ms(&path)) else {
            continue;
        };
        let staging_prefix = format!("{}/", crate::artifact::STAGING_FOLDER);
        if note.id == job.note_id
            || (!current_title.is_empty() && note.title.trim() == current_title)
            || note.rel_path.starts_with("ScribeFlow/")
            || note.rel_path.starts_with(&staging_prefix)
        {
            continue;
        }
        let mut score = 0usize;
        for field in fields {
            let Some(wanted) = values.get(field) else {
                continue;
            };
            if wanted.is_empty() {
                continue;
            }
            let Some(existing) = note.attributes.get(field) else {
                continue;
            };
            score += existing
                .iter()
                .filter(|value| wanted.iter().any(|item| item == *value))
                .count();
        }
        if score > 0 {
            matches.push((score, note.title));
        }
    }
    matches.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    let mut seen = HashSet::new();
    matches
        .into_iter()
        .filter_map(|(_, title)| seen.insert(title.clone()).then_some(title))
        .take(5)
        .collect()
}

/// A resume may reach publish after the package was already written, or even
/// after drain ACKed it. Claim that package instead of creating revision N+1.
fn claim_existing(root: &Path, job: &Job, body_sha: &str) -> Result<Option<String>, String> {
    let artifact_dir = root.join(OUTBOX_DIR).join(&job.note_id);
    let Ok(entries) = fs::read_dir(&artifact_dir) else {
        return Ok(None);
    };
    let mut revisions: Vec<_> = entries
        .flatten()
        .filter(|entry| entry.file_type().map(|kind| kind.is_dir()).unwrap_or(false))
        .map(|entry| entry.path())
        .collect();
    revisions.sort();
    for package in revisions.iter().rev() {
        let manifest_path = package.join("artifact.json");
        let note_path = package.join("note.md");
        let Ok(manifest) = fs::read_to_string(&manifest_path) else {
            continue;
        };
        let Ok(file) = serde_json::from_str::<ArtifactFile>(&manifest) else {
            continue;
        };
        if file.run.as_ref().map(|run| run.run_id.as_str()) != Some(job.id.as_str()) {
            continue;
        }
        let Ok(note) = fs::read_to_string(&note_path) else {
            continue;
        };
        if crate::production::checkpoint::sha256_bytes(note.as_bytes()) != body_sha {
            continue;
        }
        if !package.join("READY").exists() {
            continue;
        }
        let report = crate::outbox::drain(root);
        if let Some(error) = report.errors.first() {
            return Err(format!("继续入库失败：{error}"));
        }
        let published = crate::artifact::registry_for_note(root, &job.note_id)
            .map(|item| item.note_rel_path)
            .filter(|path| !path.is_empty() && root.join(path).is_file());
        return published
            .map(Some)
            .ok_or_else(|| "入库完成但没有找到注册表记录".to_string());
    }
    Ok(None)
}

pub(crate) fn next_revision(root: &Path, note_id: &str) -> i64 {
    let mut max = 0i64;
    if let Ok(entries) = fs::read_dir(root.join(OUTBOX_DIR).join(note_id)) {
        for entry in entries.flatten() {
            if let Some(name) = entry.file_name().to_str() {
                if let Ok(value) = name.parse::<i64>() {
                    max = max.max(value);
                }
            }
        }
    }
    let registry = root.join(REGISTRY_DIR).join(format!("{note_id}.json"));
    if let Ok(raw) = fs::read_to_string(registry) {
        if let Ok(value) = serde_json::from_str::<serde_json::Value>(&raw) {
            if let Some(revision) = value.get("revision").and_then(serde_json::Value::as_i64) {
                max = max.max(revision);
            }
        }
    }
    max + 1
}

pub(crate) fn ensure_body(body: &str, title: &str) -> String {
    let body = body.trim();
    if body.starts_with("# ") {
        body.to_string()
    } else {
        format!("# {title}\n\n{body}")
    }
}

pub(crate) fn extract_h1(body: &str) -> Option<String> {
    body.lines()
        .find_map(|line| {
            line.strip_prefix("# ")
                .map(|value| value.trim().to_string())
        })
        .filter(|value| !value.is_empty())
}

fn source_video_title(source: &SourceSpec) -> Option<String> {
    if !matches!(source.kind.as_str(), "bili" | "favorites" | "collection") {
        return None;
    }
    source.videos.iter().find_map(|video| {
        let title = video.title.trim().replace('\r', " ").replace('\n', " ");
        (!title.is_empty()).then_some(title)
    })
}

fn note_type(job: &Job) -> String {
    match job.template_id.as_str() {
        "text-note" => "学习笔记".into(),
        "tech-note" => "技术笔记".into(),
        "gameguide" => "攻略笔记".into(),
        "expand-note" => "拓展笔记".into(),
        _ if job.source_kind == "text" => "学习笔记".into(),
        _ => "视频笔记".into(),
    }
}

fn source_meta(template_id: &str, source: &SourceSpec) -> ArtifactSource {
    if template_id == "expand-note" {
        return ArtifactSource {
            kind: "text".into(),
            label: "知识拓展".into(),
            ..Default::default()
        };
    }
    match source.kind.as_str() {
        "bili" => {
            let video = source.videos.first();
            ArtifactSource {
                kind: "bili".into(),
                label: "B站".into(),
                url: source.url.clone(),
                author: video.map(|item| item.author.clone()).unwrap_or_default(),
                published_at: video
                    .and_then(|item| {
                        if item.pubdate > 0 {
                            chrono::DateTime::from_timestamp(item.pubdate, 0)
                                .map(|date| date.format("%Y-%m-%d").to_string())
                        } else {
                            None
                        }
                    })
                    .unwrap_or_default(),
            }
        }
        "favorites" => ArtifactSource {
            kind: "bili".into(),
            label: "B站".into(),
            url: source
                .videos
                .first()
                .map(|item| format!("https://www.bilibili.com/video/{}", item.bvid))
                .unwrap_or_default(),
            author: source
                .videos
                .first()
                .map(|item| item.author.clone())
                .unwrap_or_default(),
            published_at: source
                .videos
                .first()
                .and_then(|item| {
                    if item.pubdate > 0 {
                        chrono::DateTime::from_timestamp(item.pubdate, 0)
                            .map(|date| date.format("%Y-%m-%d").to_string())
                    } else {
                        None
                    }
                })
                .unwrap_or_default(),
        },
        "file" => ArtifactSource {
            kind: "file".into(),
            label: "本地文件".into(),
            url: String::new(),
            author: String::new(),
            published_at: String::new(),
        },
        _ => ArtifactSource {
            kind: "text".into(),
            label: "文本".into(),
            url: String::new(),
            author: String::new(),
            published_at: String::new(),
        },
    }
}

pub fn cleanup_temp(root: &Path, job_id: &str) {
    let _ = fs::remove_dir_all(root.join(".yebian").join("production-tmp").join(job_id));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::production::store::ProductionStore;
    use crate::production::{JobOptions, SourceSpec, Usage};
    use serde_json::json;

    fn test_job(root: &Path, id: &str, note_id: &str) -> Job {
        Job {
            id: id.into(),
            title: "续跑测试".into(),
            template_id: "text-note".into(),
            source_kind: "text".into(),
            provider: "deepseek".into(),
            model: "deepseek-chat".into(),
            vault_path: root.to_string_lossy().to_string(),
            auto: false,
            retry_count: 0,
            next_retry_at: 0,
            last_error_kind: String::new(),
            source: SourceSpec {
                kind: "text".into(),
                text: "素材".into(),
                ..SourceSpec::default()
            },
            options: JobOptions::default(),
            status: "error".into(),
            progress: 0,
            current_step: String::new(),
            error: String::new(),
            note_id: note_id.into(),
            note_rel_path: String::new(),
            result: None,
            usage: Usage::default(),
            created_at: 0,
            updated_at: 0,
            started_at: 0,
            finished_at: 0,
            steps: Vec::new(),
        }
    }

    fn write_package(root: &Path, job_id: &str, note_id: &str, body: &str, revision: i64) {
        let dir = root
            .join(OUTBOX_DIR)
            .join(note_id)
            .join(revision.to_string());
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("artifact.json"),
            serde_json::to_string(&json!({
                "schema": "yebian.artifact.v2",
                "artifactId": note_id,
                "noteId": note_id,
                "revision": revision,
                "status": "ready",
                "title": "续跑测试",
                "noteType": "学习笔记",
                "tags": [],
                "entities": {},
                "source": {"kind": "text", "label": "文本"},
                "run": {"runId": job_id, "projectName": "test"},
                "generatedAt": "2026-11-07T00:00:00Z"
            }))
            .unwrap(),
        )
        .unwrap();
        std::fs::write(dir.join("note.md"), body).unwrap();
        std::fs::write(dir.join("READY"), "").unwrap();
    }

    fn write_note(root: &Path, name: &str, front: &str, body: &str) {
        std::fs::write(
            root.join(name),
            format!(
                "---
{front}
---

{body}
"
            ),
        )
        .unwrap();
    }

    #[test]
    fn related_notes_dedupe_same_titles_and_skip_current_title() {
        let root = std::env::temp_dir().join(format!(
            "yebian-related-dedupe-{}",
            uuid::Uuid::new_v4().simple()
        ));
        std::fs::create_dir_all(&root).unwrap();
        write_note(&root, "old.md", "标题: 同名旧稿\n人物:\n  - 张三", "old");
        write_note(&root, "copy.md", "标题: 同名旧稿\n人物:\n  - 张三", "copy");
        write_note(
            &root,
            "other.md",
            "标题: 正常笔记\n人物:\n  - 张三",
            "other",
        );
        write_note(
            &root,
            "current.md",
            "标题: 续跑测试\n人物:\n  - 张三",
            "current",
        );
        let job = test_job(&root, "run-related-dedupe", "new-note");
        let fields = vec!["人物".into()];
        let values = HashMap::from([("人物".to_string(), vec!["张三".to_string()])]);
        let related = related_notes(&root, &job, &fields, &values);
        assert_eq!(
            related
                .iter()
                .filter(|title| title.as_str() == "同名旧稿")
                .count(),
            1
        );
        assert!(related.iter().any(|title| title == "正常笔记"));
        assert!(!related.iter().any(|title| title == "续跑测试"));
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn related_notes_match_company_and_concept_fields() {
        let root =
            std::env::temp_dir().join(format!("yebian-related-{}", uuid::Uuid::new_v4().simple()));
        std::fs::create_dir_all(&root).unwrap();
        write_note(
            &root,
            "a.md",
            "标题: 公司与概念
公司:
  - 字节跳动
概念:
  - Agent",
            "A",
        );
        write_note(
            &root,
            "b.md",
            "标题: 只有公司
公司:
  - 字节跳动",
            "B",
        );
        write_note(
            &root,
            "c.md",
            "标题: 人物笔记
人物:
  - 张三",
            "C",
        );
        write_note(
            &root,
            "d.md",
            "标题: 事件笔记
事件:
  - 发布会",
            "D",
        );
        write_note(
            &root,
            "e.md",
            "标题: 时期笔记
时期:
  - 2024",
            "E",
        );
        let job = test_job(&root, "run-related", "new-note");
        let fields = vec![
            "人物".into(),
            "事件".into(),
            "时期".into(),
            "公司".into(),
            "概念".into(),
        ];
        let values = HashMap::from([
            ("人物".to_string(), vec!["张三".to_string()]),
            ("事件".to_string(), vec!["发布会".to_string()]),
            ("时期".to_string(), vec!["2024".to_string()]),
            ("公司".to_string(), vec!["字节跳动".to_string()]),
            ("概念".to_string(), vec!["Agent".to_string()]),
        ]);
        let related = related_notes(&root, &job, &fields, &values);
        assert_eq!(related.first().map(String::as_str), Some("公司与概念"));
        for title in ["只有公司", "人物笔记", "事件笔记", "时期笔记"] {
            assert!(
                related.iter().any(|item| item == title),
                "missing {title}: {related:?}"
            );
        }
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn related_notes_ignore_unknown_fields_without_panicking() {
        let root = std::env::temp_dir().join(format!(
            "yebian-related-unknown-{}",
            uuid::Uuid::new_v4().simple()
        ));
        std::fs::create_dir_all(&root).unwrap();
        write_note(
            &root,
            "a.md",
            "标题: 普通笔记
公司:
  - 字节跳动",
            "A",
        );
        let job = test_job(&root, "run-unknown", "new-note");
        let fields = vec!["不存在字段".into()];
        let values = HashMap::from([("不存在字段".to_string(), vec!["任意".to_string()])]);
        assert!(related_notes(&root, &job, &fields, &values).is_empty());
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn related_notes_skip_self_and_scribeflow_outputs() {
        let root = std::env::temp_dir().join(format!(
            "yebian-related-skip-{}",
            uuid::Uuid::new_v4().simple()
        ));
        std::fs::create_dir_all(root.join("ScribeFlow")).unwrap();
        std::fs::create_dir_all(root.join("待整理")).unwrap();
        write_note(
            &root,
            "self.md",
            "id: new-note
标题: 当前笔记
公司:
  - 字节跳动",
            "self",
        );
        write_note(
            &root,
            "ScribeFlow/old.md",
            "标题: 生成产物
公司:
  - 字节跳动",
            "old",
        );
        write_note(
            &root,
            "待整理/auto.md",
            "标题: 自动产物
公司:
  - 字节跳动",
            "auto",
        );
        write_note(
            &root,
            "keep.md",
            "标题: 保留笔记
公司:
  - 字节跳动",
            "keep",
        );
        let job = test_job(&root, "run-skip", "new-note");
        let fields = vec!["公司".into()];
        let values = HashMap::from([("公司".to_string(), vec!["字节跳动".to_string()])]);
        assert_eq!(
            related_notes(&root, &job, &fields, &values),
            vec!["保留笔记"]
        );
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn related_notes_cap_at_five_titles() {
        let root = std::env::temp_dir().join(format!(
            "yebian-related-cap-{}",
            uuid::Uuid::new_v4().simple()
        ));
        std::fs::create_dir_all(&root).unwrap();
        for index in 0..6 {
            write_note(
                &root,
                &format!("n{index}.md"),
                &format!(
                    "标题: 笔记{index}
公司:
  - 字节跳动"
                ),
                "body",
            );
        }
        let job = test_job(&root, "run-cap", "new-note");
        let fields = vec!["公司".into()];
        let values = HashMap::from([("公司".to_string(), vec!["字节跳动".to_string()])]);
        assert_eq!(related_notes(&root, &job, &fields, &values).len(), 5);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn publish_claims_existing_ready_package_without_new_revision() {
        let root = std::env::temp_dir().join(format!(
            "yebian-publish-claim-{}",
            uuid::Uuid::new_v4().simple()
        ));
        std::fs::create_dir_all(&root).unwrap();
        let body = "# 续跑测试\n\n正文";
        write_package(&root, "run-claim", "note-claim", body, 1);
        let store = ProductionStore::open(&root.join("yebian.sqlite")).unwrap();
        let job = test_job(&root, "run-claim", "note-claim");
        let path = publish(
            &store,
            PublishInput {
                root: &root,
                job: &job,
                body: body.into(),
                tags: Vec::new(),
                entities: HashMap::new(),
                prompt_tokens: 0,
                completion_tokens: 0,
                estimated_cost: 0.0,
                currency: "CNY".into(),
                model: "deepseek-chat".into(),
                prompt: "成文版".into(),
                folder: String::new(),
            },
        )
        .unwrap();
        assert!(!path.is_empty());
        assert!(!root.join(OUTBOX_DIR).join("note-claim").join("2").exists());
        assert!(
            root.join(OUTBOX_DIR)
                .join("note-claim")
                .join("1")
                .join("ACK")
                .exists()
        );
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn auto_job_publishes_into_staging_folder() {
        let root = std::env::temp_dir().join(format!(
            "yebian-publish-auto-{}",
            uuid::Uuid::new_v4().simple()
        ));
        std::fs::create_dir_all(&root).unwrap();
        let store = ProductionStore::open(&root.join("yebian.sqlite")).unwrap();
        let mut job = test_job(&root, "run-auto", "note-auto");
        job.options.auto = true;
        let path = publish(
            &store,
            PublishInput {
                root: &root,
                job: &job,
                body: "# 自动笔记\n\n正文".into(),
                tags: Vec::new(),
                entities: HashMap::new(),
                prompt_tokens: 0,
                completion_tokens: 0,
                estimated_cost: 0.0,
                currency: "CNY".into(),
                model: "deepseek-chat".into(),
                prompt: "速览版".into(),
                folder: String::new(),
            },
        )
        .unwrap();
        assert!(path.starts_with("待整理/"), "{path}");
        assert!(root.join(&path).is_file());
        let registry = crate::artifact::registry_for_note(&root, "note-auto").unwrap();
        assert_eq!(registry.note_rel_path, path);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn manual_job_can_publish_into_a_chosen_folder() {
        let root = std::env::temp_dir().join(format!(
            "yebian-publish-folder-{}",
            uuid::Uuid::new_v4().simple()
        ));
        std::fs::create_dir_all(&root).unwrap();
        let store = ProductionStore::open(&root.join("yebian.sqlite")).unwrap();
        let job = test_job(&root, "run-folder", "note-folder");
        let path = publish(
            &store,
            PublishInput {
                root: &root,
                job: &job,
                body: "# 历史笔记\n\n正文".into(),
                tags: Vec::new(),
                entities: HashMap::new(),
                prompt_tokens: 0,
                completion_tokens: 0,
                estimated_cost: 0.0,
                currency: "CNY".into(),
                model: "deepseek-chat".into(),
                prompt: "成文版".into(),
                folder: "历史".into(),
            },
        )
        .unwrap();
        assert!(path.starts_with("历史/"), "{path}");
        assert!(root.join(&path).is_file());
        let conn = rusqlite::Connection::open(root.join("yebian.sqlite")).unwrap();
        let marked: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM note_new WHERE note_id = 'note-folder'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(marked, 1);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn publish_claims_acked_package_after_drain() {
        let root = std::env::temp_dir().join(format!(
            "yebian-publish-ack-{}",
            uuid::Uuid::new_v4().simple()
        ));
        std::fs::create_dir_all(&root).unwrap();
        let body = "# 续跑测试\n\n正文";
        write_package(&root, "run-ack", "note-ack", body, 1);
        let store = ProductionStore::open(&root.join("yebian.sqlite")).unwrap();
        let first = publish(
            &store,
            PublishInput {
                root: &root,
                job: &test_job(&root, "run-ack", "note-ack"),
                body: body.into(),
                tags: Vec::new(),
                entities: HashMap::new(),
                prompt_tokens: 0,
                completion_tokens: 0,
                estimated_cost: 0.0,
                currency: "CNY".into(),
                model: "deepseek-chat".into(),
                prompt: "成文版".into(),
                folder: String::new(),
            },
        )
        .unwrap();
        let second = publish(
            &store,
            PublishInput {
                root: &root,
                job: &test_job(&root, "run-ack", "note-ack"),
                body: body.into(),
                tags: Vec::new(),
                entities: HashMap::new(),
                prompt_tokens: 0,
                completion_tokens: 0,
                estimated_cost: 0.0,
                currency: "CNY".into(),
                model: "deepseek-chat".into(),
                prompt: "成文版".into(),
                folder: String::new(),
            },
        )
        .unwrap();
        assert_eq!(first, second);
        assert!(!root.join(OUTBOX_DIR).join("note-ack").join("2").exists());
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn ai_note_keeps_the_agents_judgment_h1() {
        let source = SourceSpec {
            kind: "bili".into(),
            videos: vec![crate::production::BiliVideoRef {
                title: "视频原始标题".into(),
                ..crate::production::BiliVideoRef::default()
            }],
            ..SourceSpec::default()
        };
        assert_eq!(source_video_title(&source).as_deref(), Some("视频原始标题"));
        assert_eq!(
            extract_h1("# AI 自己写的标题\n\n正文").as_deref(),
            Some("AI 自己写的标题")
        );
    }
}
