//! Visual-only rerun for an existing note.
//!
//! The prose is not regenerated. We read the current live note, strip only the
//! previously generated visual blocks (recognised by the app's `.ybv`/`.ybw`
//! signatures), run the selected visual director or Skill on that prose, then
//! replace only the visual blocks while preserving the note's front matter and
//! all non-visual text. The previous file is kept as a versioned backup, and
//! the result is recorded as a normal generated revision so version history
//! and conflict detection stay consistent.

use std::path::Path;
use std::sync::Mutex;

use chrono::Utc;
use serde::{Deserialize, Serialize};
use tokio_util::sync::CancellationToken;

use crate::artifact::{ArtifactFile, ArtifactRun, ArtifactUsage, OUTBOX_DIR};
use crate::outbox;
use crate::vault;

use super::checkpoint::CostModel;
use super::clients::AiConfig;
use super::store::ProductionStore;
use super::{Usage, publish, visual, visual_skills};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct VisualRerunInput {
    #[serde(default)]
    pub note_id: String,
    #[serde(default)]
    pub note_path: String,
    /// Empty means "use the workspace default skill"; if that is also empty,
    /// the legacy editorial director runs.
    #[serde(default)]
    pub visual_skill: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct VisualRerunResult {
    pub note_rel_path: String,
    pub note_id: String,
    pub revision: i64,
    pub visual_count: usize,
    pub visual_skill: String,
    pub visual_skill_name: String,
    pub changed: bool,
    pub detail: String,
    #[serde(default)]
    pub warning: String,
}

fn resolve_target(root: &Path, input: &VisualRerunInput) -> Result<(String, String), String> {
    if let Some(rel) = super::note_rel_argument(root, &input.note_path) {
        let raw = std::fs::read_to_string(root.join(&rel)).map_err(|error| error.to_string())?;
        let note_id = vault::front_id_of(&raw)
            .filter(|id| !id.trim().is_empty())
            .or_else(|| {
                let wanted = input.note_id.trim();
                (!wanted.is_empty()).then(|| wanted.to_string())
            })
            .ok_or_else(|| "笔记 front matter 缺少 id，无法重跑配图".to_string())?;
        return Ok((rel, note_id));
    }
    let wanted = input.note_id.trim();
    if wanted.is_empty() {
        return Err("缺少要重跑配图的笔记路径".into());
    }
    let artifact = crate::artifact::registry_for_note(root, wanted)
        .ok_or_else(|| "没有找到这篇笔记的生成记录".to_string())?;
    let rel = super::note_rel_argument(root, &artifact.note_rel_path)
        .ok_or_else(|| "找不到这篇笔记的当前文件".to_string())?;
    let raw = std::fs::read_to_string(root.join(&rel)).map_err(|error| error.to_string())?;
    let note_id = vault::front_id_of(&raw)
        .filter(|id| !id.trim().is_empty())
        .unwrap_or_else(|| artifact.note_id.clone());
    Ok((rel, note_id))
}

fn latest_package_artifact(root: &Path, note_id: &str, current_revision: i64) -> Option<ArtifactFile> {
    let base = root.join(OUTBOX_DIR).join(note_id);
    let mut revisions = Vec::new();
    if let Ok(entries) = std::fs::read_dir(&base) {
        for entry in entries.flatten() {
            if let Some(value) = entry.file_name().to_str().and_then(|name| name.parse::<i64>().ok())
            {
                revisions.push(value);
            }
        }
    }
    revisions.sort_unstable_by(|a, b| b.cmp(a));
    if !revisions.contains(&current_revision) {
        revisions.insert(0, current_revision);
    }
    for revision in revisions {
        let path = base.join(revision.to_string()).join("artifact.json");
        let Ok(raw) = std::fs::read_to_string(path) else {
            continue;
        };
        if let Ok(file) = serde_json::from_str::<ArtifactFile>(&raw) {
            return Some(file);
        }
    }
    None
}

fn build_artifact_file(
    root: &Path,
    stable_id: &str,
    rel_path: &str,
    current_raw: &str,
    artifact: &crate::artifact::StudioArtifact,
    revision: i64,
    run_id: &str,
    label: &str,
    model: &str,
    usage: &Usage,
    generated_at: &str,
) -> ArtifactFile {
    let mut file = latest_package_artifact(root, stable_id, artifact.revision).unwrap_or_else(|| {
        let note_type = vault::front_scalar_of(current_raw, "类型")
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| "学习笔记".into());
        let note_mode = vault::front_scalar_of(current_raw, "笔记形态")
            .map(|value| value.trim().to_string())
            .unwrap_or_else(|| "analysis".into());
        ArtifactFile {
            schema: "yebian.artifact.v2".into(),
            artifact_id: if artifact.artifact_id.is_empty() {
                stable_id.to_string()
            } else {
                artifact.artifact_id.clone()
            },
            note_id: stable_id.to_string(),
            source_key: artifact.source_key.clone(),
            revision,
            status: "ready".into(),
            note_rel_path: rel_path.to_string(),
            folder: rel_path
                .rsplit_once('/')
                .map(|(folder, _)| folder.to_string())
                .unwrap_or_default(),
            title: artifact.title.clone(),
            note_type,
            note_mode,
            source: artifact.source.clone(),
            generated_at: generated_at.to_string(),
            ..ArtifactFile::default()
        }
    });
    let prior_run = file.run.clone().unwrap_or_default();
    file.schema = if file.schema.trim().is_empty() {
        "yebian.artifact.v2".into()
    } else {
        file.schema.clone()
    };
    file.artifact_id = if file.artifact_id.trim().is_empty() {
        stable_id.to_string()
    } else {
        file.artifact_id.clone()
    };
    file.note_id = stable_id.to_string();
    file.revision = revision;
    file.status = "ready".into();
    file.note_rel_path = rel_path.to_string();
    file.generated_at = generated_at.to_string();
    file.conflict_action = String::new();
    file.error = None;
    file.run = Some(ArtifactRun {
        project_id: if prior_run.project_id.trim().is_empty() {
            "yebian-production".into()
        } else {
            prior_run.project_id
        },
        project_name: prior_run.project_name,
        run_id: run_id.to_string(),
        node_id: "visual".into(),
        prompt: format!("配图重跑 · {label}"),
        model: model.to_string(),
    });
    file.usage = Some(ArtifactUsage {
        prompt_tokens: usage.prompt_tokens as i64,
        completion_tokens: usage.completion_tokens as i64,
        estimated_cost: usage.estimated_cost,
        currency: usage.currency.clone(),
    });
    file
}

fn replace_body_preserving_frontmatter(current: &str, new_body: &str) -> String {
    let current_body = outbox::body_only(current);
    let prefix_len = current.len().saturating_sub(current_body.len());
    let prefix = &current[..prefix_len];
    let mut body = new_body.trim().to_string();
    body.push('\n');
    format!("{prefix}{body}")
}

#[allow(clippy::too_many_arguments)]
pub async fn run(
    store: &ProductionStore,
    cache_dir: &Path,
    root: &Path,
    input: &VisualRerunInput,
    ai: &AiConfig,
    cost: &CostModel,
) -> Result<VisualRerunResult, String> {
    let (rel_path, stable_id) = resolve_target(root, input)?;
    let target = root.join(&rel_path);
    let current_raw = std::fs::read_to_string(&target).map_err(|error| error.to_string())?;
    let current_body = outbox::body_only(&current_raw).to_string();
    let cleaned_body = visual::strip_legacy_visuals(&current_body);
    let artifact = super::ensure_legacy_artifact(root, &stable_id, Some(&rel_path))?;

    let skills_root = visual_skills::skills_root_for_cache(cache_dir);
    let default_skill = store
        .get_setting("production.visual.skill")
        .ok()
        .flatten()
        .unwrap_or_default();
    let skill_id = visual_skills::effective_skill_id(&input.visual_skill, &default_skill);
    let skill_name = if skill_id.is_empty() {
        "原文溯自动导演".to_string()
    } else {
        visual_skills::list(&skills_root)
            .into_iter()
            .find(|item| item.id == skill_id)
            .map(|item| item.name)
            .unwrap_or_else(|| skill_id.clone())
    };
    let run_id = format!("visual-rerun-{}", uuid::Uuid::new_v4().simple());
    let token = CancellationToken::new();
    let mut usage = Usage::default();
    let logs = Mutex::new(Vec::<String>::new());
    let log = |message: &str| {
        if let Ok(mut buffer) = logs.lock() {
            buffer.push(message.to_string());
        }
    };

    let outcome_result = if skill_id.is_empty() {
        visual::apply(
            store,
            &run_id,
            cache_dir,
            &cleaned_body,
            "",
            ai,
            &mut usage,
            cost,
            &token,
            &log,
        )
        .await
    } else {
        visual_skills::apply(
            store,
            &run_id,
            cache_dir,
            &skills_root,
            &cleaned_body,
            "",
            &skill_id,
            ai,
            &mut usage,
            cost,
            &token,
            &log,
        )
        .await
    };
    let _ = store.clear_checkpoints(&run_id);
    let outcome = outcome_result?;

    if usage.prompt_tokens > 0 || usage.completion_tokens > 0 || usage.estimated_cost > 0.0 {
        let label = format!("{skill_name} · {}", artifact.title.trim());
        if let Err(error) =
            store.record_usage_event("visual-rerun", &label, &ai.provider, &ai.model, &usage)
        {
            log(&format!("记录视觉用量失败：{error}"));
        }
    }

    let new_raw = replace_body_preserving_frontmatter(&current_raw, &outcome.body);
    if new_raw.trim() == current_raw.trim() {
        return Ok(VisualRerunResult {
            note_rel_path: rel_path,
            note_id: stable_id,
            revision: artifact.revision,
            visual_count: outcome.plan.visuals.len(),
            visual_skill: skill_id,
            visual_skill_name: skill_name,
            changed: false,
            detail: "配图结果与当前一致".into(),
            warning: outcome.warning,
        });
    }

    let revision = publish::next_revision(root, &stable_id);
    let generated_at = Utc::now().to_rfc3339();
    let mut file = build_artifact_file(
        root,
        &stable_id,
        &rel_path,
        &current_raw,
        &artifact,
        revision,
        &run_id,
        &skill_name,
        &ai.model,
        &usage,
        &generated_at,
    );
    file.note_rel_path = rel_path.clone();

    outbox::snapshot_note_labeled(root, &target, &stable_id, "visual")?;
    let package = outbox::write_acked_revision(
        root,
        &stable_id,
        revision,
        &file,
        &outcome.body,
        &rel_path,
    )?;
    if let Err(error) = vault::write_atomic(&target, &new_raw) {
        let _ = std::fs::remove_dir_all(&package);
        return Err(format!("写入更新后的笔记失败：{error}"));
    }
    let mut updated = artifact.clone();
    updated.artifact_id = if updated.artifact_id.trim().is_empty() {
        stable_id.clone()
    } else {
        updated.artifact_id
    };
    updated.note_id = stable_id.clone();
    updated.note_rel_path = rel_path.clone();
    updated.status = "published".into();
    updated.revision = revision;
    updated.generated_at = generated_at;
    updated.run = file.run.clone();
    updated.usage = file.usage.clone();
    updated.note_exists = true;
    updated.error = None;
    if let Err(error) = outbox::write_registry(root, &updated) {
        let _ = vault::write_atomic(&target, &current_raw);
        let _ = std::fs::remove_dir_all(&package);
        return Err(format!("更新生成记录失败，已恢复原笔记：{error}"));
    }

    let count = outcome.plan.visuals.len();
    let detail = if count == 0 {
        let reason = outcome.skipped_reason.trim();
        if reason.is_empty() {
            format!("配图已重跑，当前未保留图片（{skill_name}）")
        } else {
            format!("配图已重跑，当前未保留图片（{skill_name}）：{reason}")
        }
    } else {
        format!("配图已更新：{count} 张 · {skill_name}")
    };
    Ok(VisualRerunResult {
        note_rel_path: rel_path,
        note_id: stable_id,
        revision,
        visual_count: count,
        visual_skill: skill_id,
        visual_skill_name: skill_name,
        changed: true,
        detail,
        warning: outcome.warning,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn temp_root(label: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!(
            "yebian-visual-rerun-{label}-{}",
            uuid::Uuid::new_v4().simple()
        ));
        std::fs::create_dir_all(&root).unwrap();
        root
    }

    fn write_command_skill(root: &Path, id: &str, script: &str) {
        let dir = root.join("visual-skills").join(id);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("skill.json"),
            serde_json::json!({
                "id": id,
                "name": "Rerender Test",
                "runtime": "command",
                "command": ["node", "skill/render.mjs", "{input}"],
                "maxVisuals": 1
            })
            .to_string(),
        )
        .unwrap();
        std::fs::write(dir.join("render.mjs"), script).unwrap();
    }

    fn ai_config() -> AiConfig {
        AiConfig {
            provider: "mock".into(),
            protocol: "openai".into(),
            base_url: "http://127.0.0.1:1".into(),
            model: "mock-model".into(),
            api_key: "x".into(),
            retries: 0,
        }
    }

    fn cost_model() -> CostModel {
        CostModel {
            price: None,
            asr_price_per_minute: 0.0,
        }
    }

    #[tokio::test]
    async fn visual_rerun_preserves_prose_and_frontmatter_and_versions_the_change() {
        if std::process::Command::new("node")
            .arg("--version")
            .output()
            .is_err()
        {
            return;
        }
        let root = temp_root("success");
        write_command_skill(
            &root,
            "rerender",
            r#"import fs from 'node:fs';
const input = JSON.parse(fs.readFileSync(process.argv[2], 'utf8'));
const heading = input.note.split('\n').find((line) => line.startsWith('## '));
if (input.note.includes('OLD_VISUAL')) process.exit(7);
fs.writeFileSync('result.json', JSON.stringify({
  visuals: [{
    anchor: heading,
    title: '新配图',
    html: '<style>.new-visual{padding:16px;border:1px solid #345}</style><div class="new-visual"><b>NEW_VISUAL</b><p>正文没有变化</p></div>'
  }]
}));
"#,
        );
        let rel = "notes/测试.md";
        let note_path = root.join(rel);
        std::fs::create_dir_all(note_path.parent().unwrap()).unwrap();
        let original = "---\nid: \"note-rerun\"\n标题: \"测试\"\n自定义字段: \"keep-me\"\n---\n\n# 测试\n\n## 一节\n\n正文保持不变。\n\n```html\n<div class=\"ybv old-visual\">OLD_VISUAL</div>\n```\n\n<!-- yebian-claims\n[]\n-->\n";
        std::fs::write(&note_path, original).unwrap();
        let cache_dir = root.join("production");
        std::fs::create_dir_all(&cache_dir).unwrap();
        let store = ProductionStore::open(&root.join("test.sqlite")).unwrap();
        let result = run(
            &store,
            &cache_dir,
            &root,
            &VisualRerunInput {
                note_id: "note-rerun".into(),
                note_path: rel.into(),
                visual_skill: "rerender".into(),
            },
            &ai_config(),
            &cost_model(),
        )
        .await
        .expect("visual rerun");
        assert!(result.changed);
        assert_eq!(result.visual_count, 1);
        assert_eq!(result.revision, 1);
        assert_eq!(result.visual_skill, "rerender");
        let updated = std::fs::read_to_string(&note_path).unwrap();
        assert!(updated.starts_with("---\nid: \"note-rerun\"\n标题: \"测试\"\n自定义字段: \"keep-me\"\n---\n"));
        assert!(updated.contains("正文保持不变。"));
        assert!(updated.contains("NEW_VISUAL"));
        assert!(!updated.contains("OLD_VISUAL"));
        assert!(updated.contains("<!-- yebian-claims"));
        let registry: crate::artifact::StudioArtifact = serde_json::from_str(
            &std::fs::read_to_string(root.join(".yebian/artifacts/note-rerun.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(registry.revision, 1);
        assert_eq!(registry.note_rel_path, rel);
        assert!(registry.run.as_ref().unwrap().prompt.contains("配图重跑"));
        let backups = root.join(".yebian/versions/note-rerun");
        let visual_backup = std::fs::read_dir(&backups)
            .unwrap()
            .flatten()
            .map(|entry| entry.path())
            .find(|path| {
                path.file_name()
                    .and_then(|name| name.to_str())
                    .map(|name| name.starts_with("visual-") && name.ends_with(".md"))
                    .unwrap_or(false)
            })
            .expect("visual backup");
        assert!(std::fs::read_to_string(visual_backup)
            .unwrap()
            .contains("OLD_VISUAL"));
        let (revision, body) = outbox::latest_generated(&root, "note-rerun").unwrap();
        assert_eq!(revision, 1);
        assert!(body.contains("NEW_VISUAL"));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[tokio::test]
    async fn failed_visual_rerun_leaves_live_note_and_version_history_untouched() {
        if std::process::Command::new("node")
            .arg("--version")
            .output()
            .is_err()
        {
            return;
        }
        let root = temp_root("failure");
        write_command_skill(&root, "failing", "process.exit(9);\n");
        let rel = "notes/原稿.md";
        let note_path = root.join(rel);
        std::fs::create_dir_all(note_path.parent().unwrap()).unwrap();
        let original = "---\nid: \"note-fail\"\n标题: \"原稿\"\n---\n\n# 原稿\n\n## 一节\n\n原文。\n\n```html\n<div class=\"ybv\">OLD</div>\n```\n";
        std::fs::write(&note_path, original).unwrap();
        let cache_dir = root.join("production");
        std::fs::create_dir_all(&cache_dir).unwrap();
        let store = ProductionStore::open(&root.join("test.sqlite")).unwrap();
        let error = run(
            &store,
            &cache_dir,
            &root,
            &VisualRerunInput {
                note_id: "note-fail".into(),
                note_path: rel.into(),
                visual_skill: "failing".into(),
            },
            &ai_config(),
            &cost_model(),
        )
        .await
        .expect_err("failing skill must fail");
        assert!(error.contains("退出失败"));
        assert_eq!(std::fs::read_to_string(&note_path).unwrap(), original);
        assert!(!root.join(".yebian/versions/note-fail").exists());
        assert!(!root.join(".yebian/outbox/note-fail/1").exists());
        let _ = std::fs::remove_dir_all(&root);
    }
}

