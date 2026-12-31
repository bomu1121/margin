//! Durable local delivery for ScribeFlow artifacts.
//!
//! ScribeFlow writes an immutable package under `.yebian/outbox/`. This module
//! validates it, serializes the note (front matter belongs to yebian), writes
//! the note atomically, records the artifact in `.yebian/artifacts/`, and marks
//! the package ACKed. A package that was never ACKed is retried on the next
//! drain; there is no direct writer into the user's note folders.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::artifact::{
    ArtifactFile, ArtifactSource, NoteLayoutMeta, NoteLayoutPayload, OUTBOX_DIR, REGISTRY_DIR,
    STUDIO_FOLDER, StudioArtifact, registry_for_note,
};
use crate::vault;

pub(crate) const LAYOUT_JSON_LIMIT: u64 = 512 * 1024;
pub(crate) const LAYOUT_HTML_LIMIT: u64 = 4 * 1024 * 1024;

#[derive(Debug, Clone, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct OutboxReport {
    pub published: usize,
    pub skipped: usize,
    pub errors: Vec<String>,
    pub notes: Vec<String>,
}

pub fn drain(root: &Path) -> OutboxReport {
    let mut report = OutboxReport::default();
    let outbox = root.join(OUTBOX_DIR);
    let Ok(artifacts) = fs::read_dir(&outbox) else {
        return report;
    };
    for artifact_entry in artifacts.filter_map(Result::ok) {
        if !artifact_entry
            .file_type()
            .map(|kind| kind.is_dir())
            .unwrap_or(false)
        {
            continue;
        }
        let Ok(revisions) = fs::read_dir(artifact_entry.path()) else {
            continue;
        };
        for revision_entry in revisions.filter_map(Result::ok) {
            if !revision_entry
                .file_type()
                .map(|kind| kind.is_dir())
                .unwrap_or(false)
            {
                continue;
            }
            let package = revision_entry.path();
            if package.join("ACK").exists() {
                report.skipped += 1;
                continue;
            }
            if !package.join("READY").exists() {
                report.skipped += 1;
                continue;
            }
            match publish_package(root, &package) {
                Ok(Some(note)) => {
                    report.published += 1;
                    report.notes.push(note);
                }
                Ok(None) => report.skipped += 1,
                Err(error) => report
                    .errors
                    .push(format!("{}: {error}", package.display())),
            }
        }
    }
    report
}

fn publish_package(root: &Path, package: &Path) -> Result<Option<String>, String> {
    let manifest_path = package.join("artifact.json");
    let body_path = package.join("note.md");
    if !manifest_path.is_file() || !body_path.is_file() {
        return Err("package 缺少 artifact.json 或 note.md".into());
    }
    if fs::metadata(&manifest_path)
        .map(|meta| meta.len() > 2 * 1024 * 1024)
        .unwrap_or(true)
    {
        return Err("artifact.json 超过 2MB".into());
    }
    if fs::metadata(&body_path)
        .map(|meta| meta.len() > 20 * 1024 * 1024)
        .unwrap_or(true)
    {
        return Err("note.md 超过 20MB".into());
    }
    let text = fs::read_to_string(&manifest_path).map_err(|error| error.to_string())?;
    let file: ArtifactFile = serde_json::from_str(&text).map_err(|error| error.to_string())?;
    if !file.schema.starts_with("yebian.artifact") {
        return Err(format!("不认识的 artifact schema：{}", file.schema));
    }
    if file.note_id.trim().is_empty() {
        return Err("artifact 缺少 noteId".into());
    }
    if file.revision < 1 {
        return Err("artifact revision 必须 >= 1".into());
    }
    let body = fs::read_to_string(&body_path).map_err(|error| error.to_string())?;

    // A previous drain may have written the note but failed before ACK. If the
    // registry already has this revision and the note is still there, only ACK.
    // A same-revision retry can still install (or clear) its layout attachment.
    if let Some(mut previous) = registry_for_note(root, &file.note_id) {
        if previous.revision > file.revision && root.join(&previous.note_rel_path).is_file() {
            write_ack(package, &previous.note_rel_path, file.revision)?;
            return Ok(None);
        }
        if previous.revision == file.revision && root.join(&previous.note_rel_path).is_file() {
            let live = fs::read_to_string(root.join(&previous.note_rel_path)).unwrap_or_default();
            let expected_hash =
                crate::production::editorial_layout::body_hash(body_only(&live));
            let installed = install_layout_from_package(
                root,
                package,
                &file.note_id,
                file.revision,
                &expected_hash,
                file.layout.as_ref(),
            );
            if previous.layout != installed {
                previous.layout = installed;
                write_registry(root, &previous)?;
            }
            write_ack(package, &previous.note_rel_path, file.revision)?;
            return Ok(None);
        }
    }

    let target = target_path(root, &file)?;
    let rel = target
        .strip_prefix(root)
        .unwrap_or(&target)
        .to_string_lossy()
        .replace('\\', "/");
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let markdown = render_note(&file, &body);
    let expected_hash = crate::production::editorial_layout::body_hash(body_only(&markdown));
    if file.conflict_action == "overwrite" && target.is_file() {
        snapshot_note(root, &target, &file.note_id)?;
    }
    vault::write_atomic(&target, &markdown)?;

    let installed_layout = install_layout_from_package(
        root,
        package,
        &file.note_id,
        file.revision,
        &expected_hash,
        file.layout.as_ref(),
    );
    let artifact = StudioArtifact {
        artifact_id: if file.artifact_id.is_empty() {
            file.note_id.clone()
        } else {
            file.artifact_id.clone()
        },
        note_id: file.note_id.clone(),
        source_key: file.source_key.clone(),
        note_rel_path: rel.clone(),
        title: title_of(&file),
        status: "published".into(),
        revision: file.revision,
        generated_at: file.generated_at.clone(),
        source: file.source.clone(),
        run: file.run.clone(),
        usage: file.usage.clone(),
        assets: file.assets.clone(),
        note_exists: true,
        annotation_count: 0,
        derived: false,
        error: None,
        layout: installed_layout,
    };
    write_registry(root, &artifact)?;
    write_ack(package, &rel, file.revision)?;
    Ok(Some(rel))
}

pub(crate) fn snapshot_note(root: &Path, target: &Path, note_id: &str) -> Result<(), String> {
    snapshot_note_labeled(root, target, note_id, "manual")
}

pub(crate) fn snapshot_note_labeled(
    root: &Path,
    target: &Path,
    note_id: &str,
    prefix: &str,
) -> Result<(), String> {
    let dir = root
        .join(".yebian")
        .join("versions")
        .join(safe_component(note_id));
    fs::create_dir_all(&dir).map_err(|error| error.to_string())?;
    let stamp = chrono::Utc::now().format("%Y%m%d-%H%M%S-%3f").to_string();
    let prefix = if prefix.trim().is_empty() {
        "manual"
    } else {
        prefix.trim()
    };
    fs::copy(target, dir.join(format!("{prefix}-{stamp}.md"))).map_err(|error| error.to_string())?;
    Ok(())
}

/// Write an already-authored revision package and ACK it immediately so the
/// watcher never re-renders/publishes it from scratch. Used for visual-only
/// reruns: the live note keeps its current front matter while version history
/// gains a normal generated revision with the same body.
pub(crate) fn write_acked_revision(
    root: &Path,
    note_id: &str,
    revision: i64,
    file: &ArtifactFile,
    body: &str,
    note_rel_path: &str,
) -> Result<PathBuf, String> {
    write_acked_revision_with_layout(root, note_id, revision, file, body, note_rel_path, None)
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn write_acked_revision_with_layout(
    root: &Path,
    note_id: &str,
    revision: i64,
    file: &ArtifactFile,
    body: &str,
    note_rel_path: &str,
    layout: Option<(&NoteLayoutMeta, &str)>,
) -> Result<PathBuf, String> {
    let package = root
        .join(OUTBOX_DIR)
        .join(note_id)
        .join(revision.to_string());
    let temp = package.with_extension("tmp");
    let _ = fs::remove_dir_all(&temp);
    fs::create_dir_all(&temp).map_err(|error| error.to_string())?;
    fs::write(temp.join("note.md"), body.as_bytes()).map_err(|error| error.to_string())?;
    fs::write(
        temp.join("artifact.json"),
        serde_json::to_string_pretty(file).map_err(|error| error.to_string())?,
    )
    .map_err(|error| error.to_string())?;
    if let Some((meta, html)) = layout {
        fs::write(
            temp.join("layout.json"),
            serde_json::to_string_pretty(meta).map_err(|error| error.to_string())?,
        )
        .map_err(|error| error.to_string())?;
        fs::write(temp.join("note.html"), html.as_bytes()).map_err(|error| error.to_string())?;
    }
    fs::write(temp.join("READY"), "").map_err(|error| error.to_string())?;
    write_ack(&temp, note_rel_path, revision)?;
    let _ = fs::remove_dir_all(&package);
    fs::rename(&temp, &package).map_err(|error| error.to_string())?;
    if layout.is_some() {
        let expected_hash =
            crate::production::editorial_layout::body_hash(body_only(&render_note(file, body)));
        let _ = install_layout_from_package(
            root,
            &package,
            note_id,
            revision,
            &expected_hash,
            file.layout.as_ref(),
        );
    }
    Ok(package)
}

pub(crate) fn layout_rel_paths(note_id: &str, revision: i64) -> (String, String) {
    let base = format!(
        ".yebian/layouts/{}/{}",
        safe_component(note_id),
        revision
    );
    (format!("{base}/layout.json"), format!("{base}/note.html"))
}

pub(crate) fn layout_meta(
    note_id: &str,
    revision: i64,
    body_hash: &str,
    visual_count: usize,
    generated_at: &str,
) -> NoteLayoutMeta {
    let (json_path, html_path) = layout_rel_paths(note_id, revision);
    NoteLayoutMeta {
        renderer: crate::production::editorial_layout::RENDERER.to_string(),
        template: crate::production::editorial_layout::TEMPLATE.to_string(),
        revision,
        body_hash: body_hash.to_string(),
        visual_count,
        generated_at: generated_at.to_string(),
        json_path,
        html_path,
    }
}

pub(crate) fn validate_layout_meta(
    meta: &NoteLayoutMeta,
    revision: i64,
    expected_body_hash: &str,
    html: &str,
) -> Result<(), String> {
    if revision < 1 || meta.revision != revision {
        return Err(format!(
            "布局 revision 不匹配：{} != {revision}",
            meta.revision
        ));
    }
    if meta.renderer != crate::production::editorial_layout::RENDERER {
        return Err(format!("不认识的布局 renderer：{}", meta.renderer));
    }
    if meta.template != crate::production::editorial_layout::TEMPLATE {
        return Err(format!("不认识的布局 template：{}", meta.template));
    }
    if meta.generated_at.trim().is_empty() {
        return Err("布局缺少 generatedAt".into());
    }
    if meta.body_hash.trim().is_empty() || meta.body_hash != expected_body_hash {
        return Err("布局 bodyHash 与正文不一致".into());
    }
    if html.trim().is_empty() {
        return Err("布局 note.html 为空".into());
    }
    if html.len() as u64 > LAYOUT_HTML_LIMIT {
        return Err("布局 note.html 超过 4MB".into());
    }
    if html.to_ascii_lowercase().contains("<script") {
        return Err("布局 note.html 含脚本".into());
    }
    let counted =
        html.matches("class=\"plate\"").count() + html.matches("class=\"pull\"").count();
    if meta.visual_count != counted {
        return Err(format!(
            "布局 visualCount 不一致：{} != {counted}",
            meta.visual_count
        ));
    }
    Ok(())
}

fn layout_meta_matches(a: &NoteLayoutMeta, b: &NoteLayoutMeta) -> bool {
    a.renderer == b.renderer
        && a.template == b.template
        && a.revision == b.revision
        && a.body_hash == b.body_hash
        && a.visual_count == b.visual_count
        && a.generated_at == b.generated_at
}

/// Validate a package's layout attachment and install it under
/// `.yebian/layouts/<safe_note_id>/<revision>/`. Any defect degrades to `None`
/// so the Markdown note still publishes.
pub(crate) fn install_layout_from_package(
    root: &Path,
    package: &Path,
    note_id: &str,
    revision: i64,
    expected_body_hash: &str,
    hint: Option<&NoteLayoutMeta>,
) -> Option<NoteLayoutMeta> {
    let json_path = package.join("layout.json");
    let html_path = package.join("note.html");
    if !json_path.is_file() || !html_path.is_file() {
        return None;
    }
    if fs::metadata(&json_path)
        .map(|meta| meta.len() > LAYOUT_JSON_LIMIT)
        .unwrap_or(true)
        || fs::metadata(&html_path)
            .map(|meta| meta.len() > LAYOUT_HTML_LIMIT)
            .unwrap_or(true)
    {
        log::warn!("布局附件超过大小限制，已忽略");
        return None;
    }
    let Ok(json) = fs::read_to_string(&json_path) else {
        return None;
    };
    let Ok(mut meta) = serde_json::from_str::<NoteLayoutMeta>(&json) else {
        log::warn!("layout.json 无法解析，已忽略");
        return None;
    };
    if let Some(hint) = hint {
        if !layout_meta_matches(hint, &meta) {
            log::warn!("artifact.json 布局元数据与 layout.json 不一致，已忽略");
            return None;
        }
    }
    let Ok(html) = fs::read_to_string(&html_path) else {
        return None;
    };
    if let Err(error) = validate_layout_meta(&meta, revision, expected_body_hash, &html) {
        log::warn!("布局附件无效，已降级为正文：{error}");
        return None;
    }
    let (json_rel, html_rel) = layout_rel_paths(note_id, revision);
    meta.json_path = json_rel;
    meta.html_path = html_rel;
    let dir = root
        .join(".yebian")
        .join("layouts")
        .join(safe_component(note_id))
        .join(revision.to_string());
    if let Err(error) = fs::create_dir_all(&dir) {
        log::warn!("创建布局目录失败：{error}");
        return None;
    }
    let Ok(json_out) = serde_json::to_string_pretty(&meta) else {
        return None;
    };
    if let Err(error) = vault::write_atomic(&dir.join("layout.json"), &json_out) {
        log::warn!("写入 layout.json 失败：{error}");
        return None;
    }
    if let Err(error) = vault::write_atomic(&dir.join("note.html"), &html) {
        log::warn!("写入 note.html 失败：{error}");
        return None;
    }
    Some(meta)
}

/// Read and validate the installed whole-note layout for a revision. Only the
/// canonical `.yebian/layouts/<safe_note_id>/<revision>/` paths are trusted;
/// paths carried in the manifest are never followed. Any mismatch returns
/// `None` so the reader falls back to the Markdown body.
pub(crate) fn read_installed_layout(
    root: &Path,
    note_id: &str,
    revision: i64,
    expected_body_hash: &str,
    hint: &NoteLayoutMeta,
) -> Option<NoteLayoutPayload> {
    if revision < 1 || hint.revision != revision || hint.body_hash != expected_body_hash {
        return None;
    }
    let (json_rel, html_rel) = layout_rel_paths(note_id, revision);
    let json_path = root.join(&json_rel);
    let html_path = root.join(&html_rel);
    if fs::metadata(&json_path)
        .map(|meta| meta.len() > LAYOUT_JSON_LIMIT)
        .unwrap_or(true)
        || fs::metadata(&html_path)
            .map(|meta| meta.len() > LAYOUT_HTML_LIMIT)
            .unwrap_or(true)
    {
        log::warn!("布局附件缺失或超过大小限制");
        return None;
    }
    let Ok(json) = fs::read_to_string(&json_path) else {
        return None;
    };
    let Ok(mut manifest) = serde_json::from_str::<NoteLayoutMeta>(&json) else {
        log::warn!("layout.json 无法解析");
        return None;
    };
    if !layout_meta_matches(hint, &manifest) {
        log::warn!("layout.json 与注册表布局元数据不一致");
        return None;
    }
    let Ok(html) = fs::read_to_string(&html_path) else {
        return None;
    };
    if let Err(error) = validate_layout_meta(&manifest, revision, expected_body_hash, &html) {
        log::warn!("已安装布局校验失败：{error}");
        return None;
    }
    manifest.json_path = json_rel;
    manifest.html_path = html_rel;
    Some(NoteLayoutPayload {
        meta: manifest,
        html,
    })
}

fn existing_note_for_id(root: &Path, note_id: &str) -> Option<PathBuf> {
    for path in vault::walk_notes(root) {
        if let Ok(text) = fs::read_to_string(&path) {
            if vault::front_id_of(&text).as_deref() == Some(note_id) {
                return Some(path);
            }
        }
    }
    None
}

fn target_path(root: &Path, file: &ArtifactFile) -> Result<PathBuf, String> {
    // A run started from a specific note pins that file. This is what lets a
    // reader rerun one of several same-id copies without the registry sending
    // the new body to a different copy.
    let explicit = file.note_rel_path.trim();
    if !explicit.is_empty() {
        let path = root.join(explicit);
        if path.is_file() {
            let raw = fs::read_to_string(&path).unwrap_or_default();
            if vault::front_id_of(&raw).as_deref() == Some(file.note_id.as_str()) {
                return Ok(path);
            }
        }
    }
    if let Some(previous) = registry_for_note(root, &file.note_id) {
        if !previous.note_rel_path.is_empty() {
            let path = root.join(&previous.note_rel_path);
            if path.is_file() {
                return Ok(path);
            }
        }
    }
    // Notes are often moved into topic folders after publishing. The registry
    // can still point at the old ScribeFlow/待整理 path; find the current file
    // by its stable front-matter id before falling back to a folder + title.
    if let Some(path) = existing_note_for_id(root, &file.note_id) {
        return Ok(path);
    }
    let folder_rel = if file.folder.trim().is_empty() {
        STUDIO_FOLDER.to_string()
    } else {
        file.folder.trim_matches('/').to_string()
    };
    let folder = root.join(&folder_rel);
    fs::create_dir_all(&folder).map_err(|error| error.to_string())?;
    let stem = safe_file_stem(&title_of(file));
    let mut path = folder.join(format!("{stem}.md"));
    if !path.exists() {
        return Ok(path);
    }
    if vault::front_id_of(&fs::read_to_string(&path).unwrap_or_default()).as_deref()
        == Some(file.note_id.as_str())
    {
        return Ok(path);
    }
    for suffix in 2..=99 {
        path = folder.join(format!("{stem} ({suffix}).md"));
        if !path.exists() {
            return Ok(path);
        }
        if vault::front_id_of(&fs::read_to_string(&path).unwrap_or_default()).as_deref()
            == Some(file.note_id.as_str())
        {
            return Ok(path);
        }
    }
    Err(format!(
        "同名笔记已排到「{stem} (99).md」，请先整理 {STUDIO_FOLDER}/"
    ))
}

pub(crate) fn generated_note(root: &Path, note_id: &str, revision: i64) -> Result<String, String> {
    let package = root
        .join(OUTBOX_DIR)
        .join(note_id)
        .join(revision.to_string());
    let manifest =
        fs::read_to_string(package.join("artifact.json")).map_err(|error| error.to_string())?;
    let file: ArtifactFile = serde_json::from_str(&manifest).map_err(|error| error.to_string())?;
    let body = fs::read_to_string(package.join("note.md")).map_err(|error| error.to_string())?;
    Ok(render_note(&file, &body))
}

fn render_note(file: &ArtifactFile, raw_body: &str) -> String {
    let source = file.source.clone().unwrap_or_default();
    let title = title_of(file);
    let note_type = if file.note_type.is_empty() {
        match source.label.as_str() {
            "文本" => "学习笔记",
            "B站" | "本地文件" => "视频笔记",
            _ => "笔记",
        }
    } else {
        file.note_type.as_str()
    };
    let created = file
        .generated_at
        .get(..10)
        .filter(|value| value.len() == 10)
        .unwrap_or("");
    let mut lines = vec![
        "---".to_string(),
        format!("id: {}", yaml(&file.note_id)),
        format!("标题: {}", yaml(&title)),
    ];
    lines.push(format!("类型: {}", yaml(note_type)));
    if !file.note_mode.trim().is_empty() && file.note_mode.trim() != "analysis" {
        let label = if file.note_mode.trim() == "operation" {
            "操作稿"
        } else {
            file.note_mode.trim()
        };
        lines.push(format!("笔记形态: {}", yaml(label)));
    }
    if !source.label.is_empty() {
        lines.push(format!("来源: {}", yaml(&source.label)));
    }
    if !source.author.is_empty() {
        lines.push(format!("作者: {}", yaml(&source.author)));
    }
    if !source.url.is_empty() {
        lines.push(format!("原始链接: {}", yaml(&source.url)));
    }
    if !source.published_at.is_empty() {
        lines.push(format!("发布日期: {}", yaml(&source.published_at)));
    }
    if !created.is_empty() {
        lines.push(format!("创建日期: {}", yaml(created)));
    }
    if !file.domain.is_empty() {
        lines.push(format!("领域: {}", yaml(&file.domain)));
    }
    let tags: Vec<&String> = file
        .tags
        .iter()
        .filter(|tag| {
            tag.as_str() != "自动制作"
                && !tag.starts_with("来源/")
                && !tag.starts_with("UP主")
                && !tag.starts_with("UP：")
        })
        .collect();
    if !tags.is_empty() {
        lines.push("tags:".into());
        for tag in tags {
            lines.push(format!("  - {}", yaml(tag)));
        }
    }
    let mut entities: Vec<_> = file.entities.iter().collect();
    entities.sort_by(|a, b| a.0.cmp(b.0));
    for (field, values) in entities {
        if values.is_empty() || field.trim().is_empty() {
            continue;
        }
        lines.push(format!("{}:", field.trim()));
        for value in values {
            lines.push(format!("  - {}", yaml(value)));
        }
    }
    if let Some(expand) = &file.expand {
        if !expand.parent_id.trim().is_empty() {
            lines.push(format!("父笔记ID: {}", yaml(expand.parent_id.trim())));
        }
        if !expand.parent_title.trim().is_empty() {
            lines.push(format!("父笔记: {}", yaml(expand.parent_title.trim())));
        }
        if !expand.root_id.trim().is_empty() {
            lines.push(format!("根笔记ID: {}", yaml(expand.root_id.trim())));
        }
        if !expand.root_title.trim().is_empty() {
            lines.push(format!("根笔记标题: {}", yaml(expand.root_title.trim())));
        }
        if !expand.question.trim().is_empty() {
            lines.push(format!("分支问题: {}", yaml(expand.question.trim())));
        }
        if !expand.quote.trim().is_empty() {
            lines.push(format!("分支引用: {}", yaml(expand.quote.trim())));
        }
        if !expand.block_id.trim().is_empty() {
            lines.push(format!("分支引用块: {}", yaml(expand.block_id.trim())));
        }
        if !expand.why.trim().is_empty() {
            lines.push(format!("分支理由: {}", yaml(expand.why.trim())));
        }
        if expand.depth > 0 {
            lines.push(format!("分支层级: {}", expand.depth));
        }
        if expand.order > 0 {
            lines.push(format!("分支顺序: {}", expand.order));
        }
        if let Some(run_id) = file
            .run
            .as_ref()
            .map(|run| run.run_id.trim())
            .filter(|value| !value.is_empty())
        {
            lines.push(format!("来源任务: {}", yaml(run_id)));
        }
    }
    lines.push("---".into());
    let body = strip_front_matter(raw_body).trim();
    let body = if body.starts_with("# ") {
        body.to_string()
    } else {
        format!("# {title}\n\n{body}")
    };
    format!("{}\n\n{}\n", lines.join("\n"), body)
}

pub(crate) fn write_registry(root: &Path, artifact: &StudioArtifact) -> Result<(), String> {
    let dir = root.join(REGISTRY_DIR);
    fs::create_dir_all(&dir).map_err(|error| error.to_string())?;
    let name = safe_component(if artifact.artifact_id.is_empty() {
        &artifact.note_id
    } else {
        &artifact.artifact_id
    });
    let path = dir.join(format!("{name}.json"));
    let text = serde_json::to_string_pretty(artifact).map_err(|error| error.to_string())?;
    vault::write_atomic(&path, &text)
}

fn write_ack(package: &Path, note: &str, revision: i64) -> Result<(), String> {
    let payload = serde_json::json!({ "note": note, "revision": revision, "publishedAt": chrono::Utc::now().to_rfc3339() });
    fs::write(
        package.join("ACK"),
        serde_json::to_string_pretty(&payload).map_err(|error| error.to_string())?,
    )
    .map_err(|error| error.to_string())
}

pub(crate) fn title_of(file: &ArtifactFile) -> String {
    if !file.title.trim().is_empty() {
        return file.title.trim().to_string();
    }
    let stem = file
        .note
        .rsplit('/')
        .next()
        .unwrap_or("未命名")
        .trim_end_matches(".md");
    if stem.is_empty() {
        "未命名".into()
    } else {
        stem.to_string()
    }
}

fn safe_file_stem(value: &str) -> String {
    // Windows forbids ASCII quotes in file names, but note titles quote speech
    // often enough that turning them into underscores leaves `_好心办坏事_` in
    // the explorer. Pair them into the Chinese quotes the title already reads
    // like instead.
    let mut open = true;
    let cleaned: String = value
        .chars()
        .map(|ch| match ch {
            '"' => {
                let quote = if open { '“' } else { '”' };
                open = !open;
                quote
            }
            '\\' | '/' | ':' | '*' | '?' | '<' | '>' | '|' => '_',
            _ => ch,
        })
        .collect();
    let cleaned = cleaned.trim().trim_matches('.').trim();
    if cleaned.is_empty() {
        "笔记".into()
    } else {
        cleaned.chars().take(80).collect()
    }
}

pub(crate) fn safe_component(value: &str) -> String {
    let cleaned: String = value
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' || ch == '.' {
                ch
            } else {
                '_'
            }
        })
        .collect();
    if cleaned.is_empty() {
        "artifact".into()
    } else {
        cleaned
    }
}

fn yaml(value: &str) -> String {
    serde_json::to_string(value).unwrap_or_else(|_| "\"\"".into())
}

pub(crate) fn body_only(markdown: &str) -> &str {
    strip_front_matter(markdown)
}

pub(crate) fn latest_generated(root: &Path, note_id: &str) -> Option<(i64, String)> {
    let dir = root.join(OUTBOX_DIR).join(note_id);
    let entries = fs::read_dir(dir).ok()?;
    let mut latest: Option<(i64, PathBuf)> = None;
    for entry in entries.flatten() {
        let Some(revision) = entry
            .file_name()
            .to_str()
            .and_then(|value| value.parse::<i64>().ok())
        else {
            continue;
        };
        if latest
            .as_ref()
            .map(|(current, _)| revision > *current)
            .unwrap_or(true)
        {
            latest = Some((revision, entry.path()));
        }
    }
    let (revision, path) = latest?;
    let body = fs::read_to_string(path.join("note.md")).ok()?;
    Some((revision, body))
}

fn strip_front_matter(markdown: &str) -> &str {
    let normalized = markdown.strip_prefix('\u{feff}').unwrap_or(markdown);
    if !normalized.starts_with("---\n") && !normalized.starts_with("---\r\n") {
        return normalized;
    }
    let rest = normalized
        .strip_prefix("---\n")
        .or_else(|| normalized.strip_prefix("---\r\n"))
        .unwrap_or(normalized);
    if let Some(end) = rest.find("\n---") {
        let after = &rest[end + 4..];
        after.trim_start_matches(['\r', '\n'])
    } else {
        normalized
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn package(root: &Path, note_id: &str, title: &str, body: &str, revision: i64) -> PathBuf {
        let dir = root
            .join(OUTBOX_DIR)
            .join(note_id)
            .join(revision.to_string());
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("artifact.json"),
            serde_json::to_string(&serde_json::json!({
                "schema": "yebian.artifact.v2",
                "artifactId": note_id,
                "noteId": note_id,
                "revision": revision,
                "status": "ready",
                "title": title,
                "noteType": "学习笔记",
                "tags": ["话题/AI", "UP主/不该写", "自动制作"],
                "entities": {"人物": ["张三"]},
                "source": {"kind": "text", "label": "文本", "author": "测试"},
                "run": {"runId": "run_1", "projectName": "测试工程"},
                "generatedAt": "2026-11-05T10:00:00Z"
            }))
            .unwrap(),
        )
        .unwrap();
        fs::write(dir.join("note.md"), body).unwrap();
        fs::write(dir.join("READY"), "").unwrap();
        dir
    }

    #[test]
    fn drains_ready_package_and_acks_only_once() {
        let root =
            std::env::temp_dir().join(format!("yebian-outbox-{}", uuid::Uuid::new_v4().simple()));
        fs::create_dir_all(&root).unwrap();
        let dir = package(&root, "note-1", "测试笔记", "正文", 1);
        let first = drain(&root);
        assert_eq!(first.published, 1, "{first:?}");
        assert!(dir.join("ACK").exists());
        let note = fs::read_to_string(root.join(STUDIO_FOLDER).join("测试笔记.md")).unwrap();
        assert!(note.contains("id: \"note-1\""));
        assert!(note.contains("来源: \"文本\""));
        assert!(!note.contains("UP主/不该写"));
        assert!(!note.contains("自动制作"));
        let registry = fs::read_to_string(root.join(REGISTRY_DIR).join("note-1.json")).unwrap();
        assert!(registry.contains("\"runId\": \"run_1\""));
        let second = drain(&root);
        assert_eq!(second.skipped, 1, "{second:?}");
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn file_stem_pairs_ascii_quotes_into_readable_quotes() {
        assert_eq!(
            safe_file_stem("青苗法是\"好心办坏事\"，坏在执行机制不在动机"),
            "青苗法是“好心办坏事”，坏在执行机制不在动机"
        );
        assert_eq!(safe_file_stem("a/b:c"), "a_b_c");
        assert_eq!(safe_file_stem("  ..  "), "笔记");
    }

    #[test]
    fn renders_expand_lineage_into_front_matter() {
        let file = ArtifactFile {
            schema: "yebian.artifact.v2".into(),
            note_id: "child-1".into(),
            title: "如何验证复利".into(),
            note_type: "拓展笔记".into(),
            source: Some(ArtifactSource {
                kind: "text".into(),
                label: "知识拓展".into(),
                ..Default::default()
            }),
            run: Some(crate::artifact::ArtifactRun {
                run_id: "run_expand".into(),
                ..Default::default()
            }),
            expand: Some(crate::artifact::ArtifactExpand {
                parent_id: "parent-1".into(),
                parent_title: "创新复利".into(),
                root_id: "root-1".into(),
                root_title: "根笔记".into(),
                question: "怎样判断创新投入形成了复利？".into(),
                quote: "真正决定化工竞争胜负的是创新能力带来的长期复利".into(),
                block_id: "block-7".into(),
                why: "把判断变成可观察指标".into(),
                depth: 2,
                order: 3,
            }),
            ..Default::default()
        };
        let note = render_note(&file, "# 如何验证复利\n\n正文");
        assert!(note.contains("类型: \"拓展笔记\""));
        assert!(note.contains("来源: \"知识拓展\""));
        assert!(note.contains("父笔记ID: \"parent-1\""));
        assert!(note.contains("父笔记: \"创新复利\""));
        assert!(note.contains("根笔记ID: \"root-1\""));
        assert!(note.contains("根笔记标题: \"根笔记\""));
        assert!(note.contains("分支问题: \"怎样判断创新投入形成了复利？\""));
        assert!(note.contains("分支引用: \"真正决定化工竞争胜负的是创新能力带来的长期复利\""));
        assert!(note.contains("分支引用块: \"block-7\""));
        assert!(note.contains("分支理由: \"把判断变成可观察指标\""));
        assert!(note.contains("分支层级: 2"));
        assert!(note.contains("分支顺序: 3"));
        assert!(note.contains("来源任务: \"run_expand\""));
    }

    #[test]
    fn reads_latest_generated_revision_and_body_only() {
        let root = std::env::temp_dir().join(format!(
            "yebian-outbox-latest-{}",
            uuid::Uuid::new_v4().simple()
        ));
        fs::create_dir_all(&root).unwrap();
        package(&root, "note-latest", "最新", "第一版", 1);
        package(&root, "note-latest", "最新", "第二版", 3);
        let (revision, body) = latest_generated(&root, "note-latest").unwrap();
        assert_eq!(revision, 3);
        assert!(body.contains("第二版"));
        assert_eq!(
            body_only(
                "---
id: x
---

正文
"
            ),
            "正文
"
        );
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn renders_a_generated_revision_for_restore() {
        let root = std::env::temp_dir().join(format!(
            "yebian-outbox-version-{}",
            uuid::Uuid::new_v4().simple()
        ));
        fs::create_dir_all(&root).unwrap();
        package(&root, "note-version", "旧版", "旧版正文", 1);
        let note = generated_note(&root, "note-version", 1).unwrap();
        assert!(note.contains("id: \"note-version\""));
        assert!(note.contains("# 旧版"));
        assert!(note.contains("旧版正文"));
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn overwrite_publish_saves_a_manual_snapshot() {
        let root = std::env::temp_dir().join(format!(
            "yebian-outbox-snapshot-{}",
            uuid::Uuid::new_v4().simple()
        ));
        fs::create_dir_all(&root).unwrap();
        package(&root, "note-snap", "快照", "第一版", 1);
        drain(&root);
        let note_path = root.join(STUDIO_FOLDER).join("快照.md");
        fs::write(&note_path, "手改后的正文").unwrap();
        let dir = package(&root, "note-snap", "快照", "第二版", 2);
        let manifest = fs::read_to_string(dir.join("artifact.json")).unwrap();
        fs::write(
            dir.join("artifact.json"),
            manifest.replace(
                "\"schema\"",
                "\"conflictAction\": \"overwrite\", \"schema\"",
            ),
        )
        .unwrap();
        let report = drain(&root);
        assert_eq!(report.published, 1, "{report:?}");
        let versions = root.join(".yebian").join("versions").join("note-snap");
        let files = fs::read_dir(&versions)
            .unwrap()
            .flatten()
            .collect::<Vec<_>>();
        assert_eq!(files.len(), 1);
        let snapshot = fs::read_to_string(files[0].path()).unwrap();
        assert!(snapshot.contains("手改后的正文"));
        assert!(fs::read_to_string(&note_path).unwrap().contains("第二版"));
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn moved_note_is_found_by_front_matter_id() {
        let root = std::env::temp_dir().join(format!(
            "yebian-outbox-moved-{}",
            uuid::Uuid::new_v4().simple()
        ));
        fs::create_dir_all(&root).unwrap();
        package(&root, "note-moved", "搬家笔记", "第一版", 1);
        assert_eq!(drain(&root).published, 1);
        let old_path = root.join(STUDIO_FOLDER).join("搬家笔记.md");
        let new_dir = root.join("历史");
        fs::create_dir_all(&new_dir).unwrap();
        let new_path = new_dir.join("搬家笔记.md");
        fs::rename(&old_path, &new_path).unwrap();
        package(&root, "note-moved", "搬家笔记", "第二版", 2);
        let report = drain(&root);
        assert_eq!(report.published, 1, "{report:?}");
        let updated = fs::read_to_string(&new_path).unwrap();
        assert!(updated.contains("第二版"));
        assert!(!old_path.exists());
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn explicit_note_path_wins_over_registry_copy() {
        let root = std::env::temp_dir().join(format!(
            "yebian-outbox-explicit-{}",
            uuid::Uuid::new_v4().simple()
        ));
        fs::create_dir_all(root.join("待整理")).unwrap();
        fs::create_dir_all(root.join("时事")).unwrap();
        fs::create_dir_all(root.join(REGISTRY_DIR)).unwrap();
        let note_id = "note-explicit";
        fs::write(
            root.join("待整理/旧版.md"),
            format!("---\nid: \"{note_id}\"\n---\n\n旧稿正文"),
        )
        .unwrap();
        fs::write(
            root.join("时事/当前稿.md"),
            format!("---\nid: \"{note_id}\"\n---\n\n当前副本"),
        )
        .unwrap();
        let registry = StudioArtifact {
            artifact_id: note_id.into(),
            note_id: note_id.into(),
            source_key: "source".into(),
            note_rel_path: "待整理/旧版.md".into(),
            title: "当前稿".into(),
            status: "published".into(),
            revision: 1,
            generated_at: "2026-01-01T00:00:00Z".into(),
            source: None,
            run: None,
            usage: None,
            assets: Vec::new(),
            note_exists: true,
            annotation_count: 0,
            derived: false,
            error: None,
            layout: None,
        };
        write_registry(&root, &registry).unwrap();

        let dir = package(&root, note_id, "当前稿", "第二版", 2);
        let manifest = fs::read_to_string(dir.join("artifact.json")).unwrap();
        fs::write(
            dir.join("artifact.json"),
            manifest.replace(
                "\"revision\"",
                "\"noteRelPath\": \"时事/当前稿.md\", \"revision\"",
            ),
        )
        .unwrap();
        let report = drain(&root);
        assert_eq!(report.published, 1, "{report:?}");
        assert!(
            fs::read_to_string(root.join("时事/当前稿.md"))
                .unwrap()
                .contains("第二版")
        );
        assert!(
            !fs::read_to_string(root.join("待整理/旧版.md"))
                .unwrap()
                .contains("第二版")
        );
        let updated =
            fs::read_to_string(root.join(REGISTRY_DIR).join(format!("{note_id}.json"))).unwrap();
        assert!(updated.contains("\"noteRelPath\": \"时事/当前稿.md\""));
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn rerun_keeps_note_and_writes_revision_two() {
        let root = std::env::temp_dir().join(format!(
            "yebian-outbox-rerun-{}",
            uuid::Uuid::new_v4().simple()
        ));
        fs::create_dir_all(&root).unwrap();
        package(&root, "note-2", "重跑笔记", "第一版", 1);
        drain(&root);
        package(&root, "note-2", "重跑笔记", "第二版", 2);
        let report = drain(&root);
        assert_eq!(report.published, 1, "{report:?}");
        let note = fs::read_to_string(root.join(STUDIO_FOLDER).join("重跑笔记.md")).unwrap();
        assert!(note.contains("第二版"));
        assert!(note.contains("id: \"note-2\""));
        let _ = fs::remove_dir_all(root);
    }
}
