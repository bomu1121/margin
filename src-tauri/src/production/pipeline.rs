use std::collections::HashMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use tauri::{AppHandle, Emitter};
use tokio_util::sync::CancellationToken;

use super::checkpoint::{self, CostModel};
use super::cite_agent;
use super::clients::{self, AiConfig, AsrConfig, ChatResult, SearchConfig};
use super::engine_mode;
use super::media;
use super::note_engine;
use super::prompts;
use super::publish::{self, PublishInput};
use super::store::ProductionStore;
use super::visual;
use super::{
    BiliVideoRef, DrillItem, Job, JobConfig, JobOptions, JobResult, JobVariant, TraceItem, Usage,
};

struct Item {
    text: String,
    audio: Option<PathBuf>,
    title: String,
    author: String,
    url: String,
    pubdate: i64,
    duration: i64,
}

/// A talking-head video should produce at least ~1.5 Chinese characters per
/// second of audio. This is intentionally conservative: it catches an ASR
/// request that returns only the tail (the 2026-11-12 MiMo case: 414s audio,
/// 193 chars) while tolerating intros, music and pauses.
const MIN_ASR_CHARS_PER_SECOND: f64 = 1.5;

fn asr_coverage_issue(
    duration_sec: i64,
    part_count: usize,
    non_empty_parts: usize,
    chars: usize,
) -> Option<String> {
    if duration_sec < 60 || part_count == 0 {
        return None;
    }
    let coverage = chars as f64 / duration_sec as f64;
    if coverage < MIN_ASR_CHARS_PER_SECOND {
        return Some(format!(
            "转写覆盖不足：{duration_sec} 秒音频只得到 {chars} 字（{coverage:.2} 字/秒，{part_count} 段中 {non_empty_parts} 段有内容）；疑似 ASR 截断，已停止制作"
        ));
    }
    if part_count >= 3 && non_empty_parts * 2 < part_count {
        return Some(format!(
            "转写覆盖不足：{part_count} 段中只有 {non_empty_parts} 段有内容；疑似 ASR 漏段，已停止制作"
        ));
    }
    None
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CachedItem {
    text: String,
    audio: Option<String>,
    title: String,
    author: String,
    url: String,
    pubdate: i64,
    duration: i64,
}

impl From<&Item> for CachedItem {
    fn from(item: &Item) -> Self {
        Self {
            text: item.text.clone(),
            audio: item
                .audio
                .as_ref()
                .map(|path| path.to_string_lossy().to_string()),
            title: item.title.clone(),
            author: item.author.clone(),
            url: item.url.clone(),
            pubdate: item.pubdate,
            duration: item.duration,
        }
    }
}

impl From<CachedItem> for Item {
    fn from(item: CachedItem) -> Self {
        Self {
            text: item.text,
            audio: item.audio.map(PathBuf::from),
            title: item.title,
            author: item.author,
            url: item.url,
            pubdate: item.pubdate,
            duration: item.duration,
        }
    }
}

fn cached_source_item(
    store: &ProductionStore,
    job_id: &str,
    key: &str,
    input_hash: &str,
) -> Result<Option<Item>, String> {
    let Some(row) = store.checkpoint(job_id, key)? else {
        return Ok(None);
    };
    if row.input_hash != input_hash {
        return Ok(None);
    }
    let cached: CachedItem = match serde_json::from_str(&row.payload_json) {
        Ok(value) => value,
        Err(_) => return Ok(None),
    };
    if let Some(audio) = &cached.audio {
        if !Path::new(audio).is_file() {
            return Ok(None);
        }
    }
    Ok(Some(cached.into()))
}

fn save_source_item(
    store: &ProductionStore,
    job_id: &str,
    key: &str,
    input_hash: &str,
    item: &Item,
) -> Result<(), String> {
    let payload =
        serde_json::to_string(&CachedItem::from(item)).map_err(|error| error.to_string())?;
    store.save_checkpoint(
        job_id,
        key,
        "source",
        "source",
        input_hash,
        &payload,
        "{}",
        payload.len() as i64,
    )
}

pub async fn run(
    app: &AppHandle,
    store: &ProductionStore,
    facts: &super::facts::FactStore,
    history: &super::history::HistoryStore,
    cache_dir: &Path,
    root: &Path,
    id: &str,
    token: &CancellationToken,
) -> Result<String, String> {
    let Some(mut job) = store.get_job(id)? else {
        return Err("任务不存在".into());
    };
    if job.status == "cancelled" {
        return Ok(String::new());
    }
    if job.steps.is_empty() {
        job.steps = store.ensure_steps(id, &job.template_id, &job.source, &job.options)?;
        let _ = store.log(
            id,
            None,
            "info",
            "补建缺失的任务步骤（任务来自同步/旧记录）",
        );
    }
    match store.reconcile_note_binding(root, &mut job) {
        Ok(true) => {
            let _ = store.log(
                id,
                None,
                "info",
                &format!("排队期间出现同源笔记，已改写到 {}", job.note_rel_path),
            );
        }
        Ok(false) => {}
        Err(error) => {
            let _ = store.log(id, None, "warn", &format!("核对同源笔记失败：{error}"));
        }
    }
    store.start_job(id)?;
    emit(app, store, id);

    let settings = store.settings();
    let mut config = store
        .job_config(id)?
        .unwrap_or_else(|| config_from_job(&job, &settings));
    // A job snapshot can contain another machine's ffmpeg path (this setting
    // used to be synced). Resolve on every run so a stale path cannot poison
    // retries; text-only jobs simply keep the unresolved value.
    if let Ok(path) = media::resolve_and_store(store) {
        config.ffmpeg_path = path;
    }
    // The note engine speaks OpenAI-compatible tool calling. Fail before any
    // ASR/transcription work instead of losing tokens on a provider that cannot
    // carry tools.
    if engine_mode::resolve(&job.template_id).is_some() && config.protocol != "openai" {
        return Err("笔记引擎需要 OpenAI 兼容协议（DeepSeek 属于这一类）；当前模型协议不是 OpenAI 兼容，请到设置里切回 DeepSeek/OpenAI 兼容模型".into());
    }
    let price = match config.price.clone() {
        Some(price) => Some(price),
        None => super::resolve_price(store, cache_dir, &config.provider, &config.model).await,
    };
    if config.price.is_none() && price.is_some() {
        config.price = price.clone();
    }
    store.set_job_config(id, &config)?;
    let ai = AiConfig {
        provider: config.provider.clone(),
        protocol: config.protocol.clone(),
        base_url: config.base_url.clone(),
        model: config.model.clone(),
        api_key: store.ai_key(&config.provider),
        retries: config.retries.min(3),
    };
    let fallback_base = config.asr_fallback_base_url.trim();
    let asr = AsrConfig {
        engine: config.asr_engine.clone(),
        ffmpeg_path: config.ffmpeg_path.clone(),
        base_url: config.asr_base_url.clone(),
        model: config.asr_model.clone(),
        api_key: store
            .get_setting("production.asr.api_key")
            .ok()
            .flatten()
            .unwrap_or_default(),
        fallback: if fallback_base.is_empty() {
            None
        } else {
            Some(clients::AsrFallback {
                base_url: fallback_base.to_string(),
                model: if config.asr_fallback_model.trim().is_empty() {
                    "whisper-small".into()
                } else {
                    config.asr_fallback_model.clone()
                },
                api_key: store
                    .get_setting("production.asr.fallback.api_key")
                    .ok()
                    .flatten()
                    .unwrap_or_default(),
            })
        },
    };
    let search_key = store
        .get_setting("production.search.api_key")
        .ok()
        .flatten()
        .unwrap_or_default();
    // DeepSeek Search 与 DeepSeek 模型使用同一个平台 Key；检索 Key 留空时直接复用，
    // 避免用户在两个输入框里重复粘贴同一把 Key。
    let search_key = if search_key.trim().is_empty() && config.search_provider == "deepseek" {
        store.ai_key("deepseek")
    } else {
        search_key
    };
    let search = SearchConfig {
        provider: config.search_provider.clone(),
        api_key: search_key,
    };
    let custom_prompts = store.list_prompts().unwrap_or_default();
    let cost = CostModel {
        price: price.clone(),
        asr_price_per_minute: config.asr_price_per_minute,
    };
    let mut usage = Usage {
        currency: "CNY".into(),
        provider_currency: "USD".into(),
        priced: price.is_some(),
        ..Usage::default()
    };
    store.set_usage(id, &usage)?;
    let temp = media::job_temp_dir(root, id);
    tokio::fs::create_dir_all(&temp)
        .await
        .map_err(|error| error.to_string())?;

    let source_step = find_step(&job, "source");
    if let Some(index) = source_step {
        mark(store, app, id, index, "running", "正在读取来源", token)?;
    }
    let mut items = resolve_source(store, &mut job, root, token).await?;
    if items.is_empty() {
        return Err("没有读到可处理的素材".into());
    }
    let _ = store.set_source(id, &job.source);
    let generic_title = matches!(
        job.title.as_str(),
        "B站视频笔记" | "粘贴文稿" | "本地音视频"
    );
    if generic_title {
        if let Some(first) = items.first() {
            if !first.title.trim().is_empty() {
                let _ = store.set_title(id, &first.title);
                job.title = first.title.clone();
            }
        }
    }
    if let Some(index) = source_step {
        mark(
            store,
            app,
            id,
            index,
            "done",
            &format!("{} 个素材", items.len()),
            token,
        )?;
    }
    let source_meta = json!({
        "kind": job.source.kind,
        "description": job.source.description,
        "items": items.iter().map(|item| json!({
            "title": item.title,
            "author": item.author,
            "url": item.url,
            "duration": item.duration,
            "pubdate": item.pubdate,
            "textChars": item.text.chars().count(),
            "hasAudio": item.audio.is_some(),
        })).collect::<Vec<_>>(),
    });
    write_artifact(
        root,
        store,
        id,
        "source",
        "source.json",
        "json",
        serde_json::to_string_pretty(&source_meta)
            .unwrap_or_default()
            .as_bytes(),
        "{}",
    );

    let mut body = if job.template_id == "note-trace" {
        join_items(&items)
    } else {
        String::new()
    };

    if let Some(index) = find_step(&job, "transcribe") {
        if items.iter().any(|item| item.audio.is_some()) {
            mark(store, app, id, index, "running", "正在转写音频", token)?;
            let total_items = items.len();
            let _ = store.log(
                id,
                Some(index),
                "info",
                &format!("开始转写：{} 个音频", total_items),
            );
            for (item_index, item) in items.iter_mut().enumerate() {
                if let Some(audio) = item.audio.clone() {
                    let prepared = media::prepare_audio(
                        &audio,
                        id,
                        root,
                        item_index,
                        token,
                        &config.asr_engine,
                        &config.ffmpeg_path,
                    )
                    .await?;
                    let parts = media::prepare_asr_parts(
                        &prepared,
                        id,
                        root,
                        item_index,
                        token,
                        &config.ffmpeg_path,
                    )
                    .await?;
                    let _ = store.log(
                        id,
                        Some(index),
                        "info",
                        &format!(
                            "音频 {}/{} 已就绪，切成 {} 段开始识别",
                            item_index + 1,
                            total_items,
                            parts.len()
                        ),
                    );
                    let audio_hash = checkpoint::file_sha256(&prepared)?;
                    let mut texts = Vec::new();
                    for (part_index, part) in parts.iter().enumerate() {
                        let _ = store.log(
                            id,
                            Some(index),
                            "info",
                            &format!("识别第 {}/{} 段…", part_index + 1, parts.len()),
                        );
                        let key = format!("asr:item:{item_index}:part:{part_index}");
                        let hash = checkpoint::hash_json(&json!({
                            "pipelineVersion": checkpoint::PIPELINE_VERSION,
                            "audio": audio_hash,
                            "part": part_index,
                            "engine": asr.engine,
                            "baseUrl": asr.base_url,
                            "model": asr.model,
                        }))?;
                        let text = checkpoint::memo(
                            store,
                            id,
                            "transcribe",
                            &key,
                            "asr",
                            &hash,
                            &mut usage,
                            &cost,
                            || async {
                                let result = if parts.len() > 1 {
                                    clients::transcribe_part(&asr, part, token).await.map_err(
                                        |error| {
                                            format!(
                                                "转写第 {}/{} 段：{error}",
                                                part_index + 1,
                                                parts.len()
                                            )
                                        },
                                    )?
                                } else {
                                    clients::transcribe_single(&asr, part, token).await?
                                };
                                Ok((result.text, Usage::default()))
                            },
                        )
                        .await?;
                        let mut text = text;
                        if clients::looks_like_asr_rejection(&text) {
                            let rejected = text.chars().take(200).collect::<String>();
                            match clients::transcribe_fallback(&asr, part, token, true).await {
                                Ok(result) => text = result.text,
                                Err(fallback_error) => {
                                    return Err(format!(
                                        "转写第 {}/{} 段被服务商拒绝（疑似内容审核）：{rejected}；本地兜底失败：{fallback_error}",
                                        part_index + 1,
                                        parts.len()
                                    ));
                                }
                            }
                        }
                        texts.push(text);
                        usage.audio_seconds +=
                            item.duration.max(0) as f64 / parts.len().max(1) as f64;
                        cost.apply(&mut usage);
                        store.set_usage(id, &usage)?;
                    }
                    item.text = texts.join(
                        "
",
                    );
                    let chars = item.text.chars().count();
                    let non_empty = texts.iter().filter(|text| !text.trim().is_empty()).count();
                    let coverage = chars as f64 / item.duration.max(1) as f64;
                    store.log(
                        id,
                        Some(index),
                        "info",
                        &format!(
                            "转写分段 {} 段，{} 段有内容，共 {} 字（{:.2} 字/秒）",
                            parts.len(),
                            non_empty,
                            chars,
                            coverage
                        ),
                    )?;
                    store.log(
                        id,
                        Some(index),
                        "info",
                        &format!(
                            "转写稿 {} 已保存（{} 字），可在阶段产物中查看全文",
                            item_index + 1,
                            chars
                        ),
                    )?;
                    if let Some(issue) =
                        asr_coverage_issue(item.duration, parts.len(), non_empty, chars)
                    {
                        let _ = store.log(id, Some(index), "warn", &issue);
                        return Err(issue);
                    }
                    write_artifact(
                        root,
                        store,
                        id,
                        "transcribe",
                        &format!("transcript-{:02}.md", item_index + 1),
                        "md",
                        item.text.as_bytes(),
                        &json!({ "chars": chars, "parts": parts.len(), "nonEmptyParts": non_empty }).to_string(),
                    );
                    let detail = format!("{}/{} · {} 字", item_index + 1, total_items, chars);
                    store.progress(
                        id,
                        progress_for_step(&job, index, item_index, total_items),
                        &detail,
                    )?;
                    emit(app, store, id);
                }
            }
            mark(
                store,
                app,
                id,
                index,
                "done",
                &format!("{} 个音频", total_items),
                token,
            )?;
        } else {
            mark(store, app, id, index, "done", "文本来源，跳过转写", token)?;
        }
    }

    let mut screen_context = String::new();
    let mut screen_reason = String::new();
    if let Some(index) = find_step(&job, "screen") {
        mark(store, app, id, index, "running", "正在读取画面", token)?;
        if !items
            .iter()
            .any(|item| super::screen::needs_screen(&item.text))
        {
            let _ = store.log(
                id,
                Some(index),
                "info",
                "转写稿没有指向画面的线索，跳过画面识别",
            );
            mark(store, app, id, index, "done", "未发现画面需求", token)?;
            screen_context.clear();
        } else {
            let mut screen_failures: Vec<String> = Vec::new();
            let ffmpeg = media::resolve_ffmpeg(&config.ffmpeg_path)?;
            let cookies = store
                .get_setting("production.bili.cookies")
                .ok()
                .flatten()
                .unwrap_or_default();
            for (item_index, _item) in items.iter().enumerate() {
                if token.is_cancelled() {
                    return Err("已取消".into());
                }
                let video_path = match job.source.kind.as_str() {
                    "bili" | "favorites" => {
                        let Some(reference) = job.source.videos.get(item_index) else {
                            let _ =
                                store.log(id, Some(index), "warn", "画面识别缺少视频信息，已跳过");
                            screen_failures.push("缺少视频信息".into());
                            continue;
                        };
                        let url =
                            match clients::bili_video_url(&reference.bvid, reference.cid, &cookies)
                                .await
                            {
                                Ok(url) => url,
                                Err(error) => {
                                    let _ = store.log(
                                        id,
                                        Some(index),
                                        "warn",
                                        &format!("画面识别取视频地址失败，已跳过：{error}"),
                                    );
                                    screen_failures.push(error.to_string());
                                    continue;
                                }
                            };
                        let path = temp.join(format!("screen-video-{item_index}.m4s"));
                        if let Err(error) =
                            clients::download_bili_video(&url, &path, &cookies, token).await
                        {
                            let _ = store.log(
                                id,
                                Some(index),
                                "warn",
                                &format!("画面识别下载视频失败，已跳过：{error}"),
                            );
                            screen_failures.push(error.to_string());
                            continue;
                        }
                        path
                    }
                    "file" => {
                        let path = PathBuf::from(job.source.path.trim());
                        if !path.exists() {
                            let _ = store.log(
                                id,
                                Some(index),
                                "warn",
                                &format!("画面识别找不到视频文件，已跳过：{}", path.display()),
                            );
                            screen_failures.push("找不到视频文件".into());
                            continue;
                        }
                        path
                    }
                    other => {
                        let _ = store.log(
                            id,
                            Some(index),
                            "warn",
                            &format!("画面识别暂不支持来源 {other}，已跳过"),
                        );
                        screen_failures.push(format!("来源 {other} 不支持画面识别"));
                        continue;
                    }
                };
                let mut frame_rows = Vec::new();
                let mut ocr_chars = 0usize;
                match super::screen::rapid_evidence(
                    store,
                    &video_path,
                    &temp.join(format!("rapid-{item_index}")),
                    token,
                ) {
                    Ok(rows) => {
                        for (seconds, text) in rows {
                            ocr_chars += text.chars().count();
                            frame_rows.push(json!({"seconds": seconds, "text": text}));
                        }
                    }
                    Err(error) => {
                        let _ = store.log(
                            id,
                            Some(index),
                            "warn",
                            &format!("RapidOCR/场景检测不可用，回退 Windows OCR：{error}"),
                        );
                    }
                }
                if frame_rows.is_empty() {
                    let frames = match super::screen::extract_frames(
                        &ffmpeg,
                        &video_path,
                        &temp.join(format!("screen-{item_index}")),
                        10,
                        60,
                    ) {
                        Ok(frames) => frames,
                        Err(error) => {
                            let _ = store.log(
                                id,
                                Some(index),
                                "warn",
                                &format!("画面识别提取帧失败，已跳过：{error}"),
                            );
                            screen_failures.push(format!("提取帧失败：{error}"));
                            continue;
                        }
                    };
                    if frames.is_empty() {
                        let _ =
                            store.log(id, Some(index), "warn", "画面识别没有提取到任何帧，已跳过");
                        screen_failures.push("没有提取到任何帧".into());
                        continue;
                    }
                    for (frame_index, (seconds, path)) in frames.iter().enumerate() {
                        if token.is_cancelled() {
                            return Err("已取消".into());
                        }
                        match super::screen::ocr_frame(path) {
                            Ok(text) => {
                                let text = text.trim().to_string();
                                if !text.is_empty() {
                                    ocr_chars += text.chars().count();
                                    frame_rows.push(json!({"seconds": seconds, "text": text}));
                                }
                            }
                            Err(error) => {
                                let _ = store.log(
                                    id,
                                    Some(index),
                                    "warn",
                                    &format!("画面帧 {} OCR 失败：{error}", frame_index + 1),
                                );
                            }
                        }
                        if frame_index % 10 == 0 {
                            store.progress(
                                id,
                                progress_for_step(&job, index, frame_index, frames.len()),
                                &format!("画面 {}/{}", frame_index + 1, frames.len()),
                            )?;
                            emit(app, store, id);
                        }
                    }
                }
                if frame_rows.is_empty() {
                    let _ = store.log(id, Some(index), "warn", "画面识别没有读出任何文字，已跳过");
                    screen_failures.push("没有读出任何文字".into());
                    continue;
                }
                let artifact = json!({
                    "frames": frame_rows,
                    "chars": ocr_chars,
                    "intervalSec": 10,
                });
                write_artifact(
                    root,
                    store,
                    id,
                    "screen",
                    &format!("screen-{:02}.json", item_index + 1),
                    "json",
                    serde_json::to_string_pretty(&artifact)
                        .unwrap_or_default()
                        .as_bytes(),
                    &json!({"frames": artifact["frames"].as_array().map(Vec::len).unwrap_or(0)})
                        .to_string(),
                );
                if !screen_context.is_empty() {
                    screen_context.push('\n');
                }
                screen_context.push_str(&format!(
                    "画面 OCR（每 10 秒一帧，可能有误；第 {} 个视频）：\n",
                    item_index + 1
                ));
                let mut seen_lines: Vec<String> = Vec::new();
                let mut screen_chars = 0usize;
                for row in artifact["frames"].as_array().cloned().unwrap_or_default() {
                    let seconds = row
                        .get("seconds")
                        .and_then(serde_json::Value::as_u64)
                        .unwrap_or(0);
                    let text = row
                        .get("text")
                        .and_then(serde_json::Value::as_str)
                        .unwrap_or("");
                    for line in super::screen::ui_evidence(text) {
                        if seen_lines.iter().any(|item| item == &line) {
                            continue;
                        }
                        if screen_chars + line.chars().count() > 8_000 {
                            break;
                        }
                        screen_chars += line.chars().count();
                        seen_lines.push(line.clone());
                        screen_context.push_str(&format!("[{seconds}s] {line}\n"));
                    }
                }
            }
            if screen_context.trim().is_empty() && !screen_failures.is_empty() {
                screen_reason = screen_failures.join("；");
            }
            let detail = if screen_context.trim().is_empty() {
                if screen_reason.is_empty() {
                    "画面识别失败，已跳过".to_string()
                } else {
                    format!(
                        "画面识别失败：{}",
                        screen_reason.chars().take(120).collect::<String>()
                    )
                }
            } else {
                "画面已读取".to_string()
            };
            mark(store, app, id, index, "done", &detail, token)?;
        }
    }

    if let Some(index) = find_step(&job, "terms") {
        mark(store, app, id, index, "running", "正在校正术语", token)?;
        let glossary = super::terms::load_glossary(store, &job.options.extra_terms);
        let total_items = items.len();
        let mut total_changes = 0usize;
        let mut total_reviews = 0usize;
        for (item_index, item) in items.iter_mut().enumerate() {
            if token.is_cancelled() {
                return Err("已取消".into());
            }
            let report = super::terms::normalize(&item.text, &glossary);
            total_changes += report
                .changes
                .iter()
                .map(|change| change.count)
                .sum::<usize>();
            total_reviews += report.reviews.len();
            let artifact = serde_json::to_string_pretty(&report).unwrap_or_default();
            item.text = report.text;
            write_artifact(
                root,
                store,
                id,
                "terms",
                &format!("terms-{:02}.json", item_index + 1),
                "json",
                artifact.as_bytes(),
                &json!({
                    "changes": report.changes.len(),
                    "reviews": report.reviews.len(),
                })
                .to_string(),
            );
            if !report.changes.is_empty() || !report.reviews.is_empty() {
                store.log(
                    id,
                    Some(index),
                    "info",
                    &format!(
                        "术语校正 {}：{} 处变更，{} 条待确认",
                        item_index + 1,
                        report
                            .changes
                            .iter()
                            .map(|change| change.count)
                            .sum::<usize>(),
                        report.reviews.len()
                    ),
                )?;
            }
            store.progress(
                id,
                progress_for_step(&job, index, item_index, total_items),
                &format!("{} 处校正 · {} 待确认", total_changes, total_reviews),
            )?;
            emit(app, store, id);
        }
        mark(
            store,
            app,
            id,
            index,
            "done",
            &format!("{} 处校正 · {} 待确认", total_changes, total_reviews),
            token,
        )?;
    }

    if let Some(index) = find_step(&job, "refine") {
        mark(store, app, id, index, "running", "正在校对文稿", token)?;
        let total_items = items.len();
        let _ = store.log(
            id,
            Some(index),
            "info",
            &format!("开始校对：{} 份文稿", total_items),
        );
        for (item_index, item) in items.iter_mut().enumerate() {
            let _ = store.log(
                id,
                Some(index),
                "info",
                &format!("校对第 {}/{} 份…", item_index + 1, total_items),
            );
            item.text = refine_text(
                store,
                id,
                item_index,
                &item.text,
                &ai,
                &mut usage,
                &cost,
                token,
                job.options.note_mode == "operation",
            )
            .await?;
            store.log(
                id,
                Some(index),
                "info",
                &format!(
                    "校对稿 {}（{} 字）：
{}",
                    item_index + 1,
                    item.text.chars().count(),
                    item.text
                ),
            )?;
            write_artifact(
                root,
                store,
                id,
                "refine",
                &format!("refined-{:02}.md", item_index + 1),
                "md",
                item.text.as_bytes(),
                &json!({ "chars": item.text.chars().count() }).to_string(),
            );
            store.progress(
                id,
                progress_for_step(&job, index, item_index, total_items),
                "校对完成",
            )?;
            emit(app, store, id);
        }
        mark(store, app, id, index, "done", "校对完成", token)?;
    }

    let template_id = job.template_id.clone();
    let mut options = job.options.clone();
    let title = job.title.clone();
    let mut variants: Vec<JobVariant> = Vec::new();
    let mut mindmap: Option<String> = None;
    let mut drill: Vec<DrillItem> = Vec::new();
    let mut trace: Vec<TraceItem> = Vec::new();

    if template_id == "gameguide" {
        if let Some(index) = find_step(&job, "gameguide") {
            mark(store, app, id, index, "running", "正在核对攻略", token)?;
            let text = join_items(&items);
            let result = cached_generate(
                store,
                id,
                "gameguide",
                "gameguide",
                &ai,
                prompts::gameguide_system(),
                &title,
                &text,
                &mut usage,
                &cost,
                token,
            )
            .await?;
            body = result.content;
            mark(store, app, id, index, "done", "攻略完成", token)?;
        }
    } else if template_id == "mindmap" {
        if let Some(index) = find_step(&job, "mindmap") {
            mark(store, app, id, index, "running", "正在整理导图", token)?;
            let text = join_items(&items);
            let result = cached_generate(
                store,
                id,
                "mindmap",
                "mindmap",
                &ai,
                &prompts::mindmap_system(options.mind_depth.max(2)),
                &title,
                &text,
                &mut usage,
                &cost,
                token,
            )
            .await?;
            let outline = strip_leading_h1(&result.content);
            mindmap = Some(outline.clone());
            body = format!(
                "# {title}

{outline}"
            );
            mark(store, app, id, index, "done", "导图完成", token)?;
        }
    } else {
        if let Some(index) = find_step(&job, "prompt") {
            mark(store, app, id, index, "running", "正在生成笔记", token)?;
            let styles = styles_for(&template_id, &options, &config.default_prompt);
            let source_context =
                if options.note_mode == "operation" || options.screen_reader.trim() == "vision" {
                    let mut context = String::new();
                    if !job.source.description.trim().is_empty() {
                        context.push_str("视频简介（作者提供的链接/说明）：\n");
                        context.push_str(job.source.description.trim());
                        context.push('\n');
                    }
                    if !options.source_notes.trim().is_empty() {
                        context.push_str("用户补充（不是视频原话，只作为来源）：\n");
                        context.push_str(options.source_notes.trim());
                        context.push('\n');
                    }
                    if !screen_context.trim().is_empty() {
                        context.push_str(screen_context.trim());
                        context.push('\n');
                    }
                    context
                } else {
                    String::new()
                };
            let mut item_notes: Vec<String> = Vec::new();
            for (item_index, item) in items.iter().enumerate() {
                let note = generate_note(
                    store,
                    id,
                    item_index,
                    &ai,
                    &custom_prompts,
                    &styles,
                    item,
                    &title,
                    &source_context,
                    options.note_mode == "operation",
                    &mut usage,
                    &cost,
                    token,
                )
                .await?;
                for variant in &note.0 {
                    store.log(
                        id,
                        Some(index),
                        "info",
                        &format!(
                            "{} 原文（{} 字）：
{}",
                            variant.name,
                            variant.body.chars().count(),
                            variant.body
                        ),
                    )?;
                }
                variants.extend(note.0);
                item_notes.push(note.1);
                store.progress(
                    id,
                    progress_for_step(&job, index, item_index, items.len()),
                    "笔记生成中",
                )?;
                emit(app, store, id);
            }
            body = if item_notes.len() > 1 {
                merge_notes(
                    store,
                    id,
                    "prompt:items:merge",
                    &ai,
                    &title,
                    &item_notes,
                    &mut usage,
                    &cost,
                    token,
                )
                .await?
            } else {
                item_notes.into_iter().next().unwrap_or_default()
            };
            if template_id == "multi-style" || template_id == "multi-branch" {
                if let Some(second) = variants.first().map(|item| item.body.clone()) {
                    if !body.contains(&second) {
                        body.push_str("\n\n## 另一版\n\n");
                        body.push_str(&second);
                    }
                }
            }
            mark(store, app, id, index, "done", "笔记完成", token)?;
        }

        if let Some(index) = find_step(&job, "chapter") {
            mark(store, app, id, index, "running", "正在切分章节", token)?;
            let text = join_items(&items);
            let result = cached_generate(
                store,
                id,
                "chapter",
                "chapter",
                &ai,
                &prompts::chapter_system(&options.chapter, options.max_chapters.max(2)),
                &title,
                &text,
                &mut usage,
                &cost,
                token,
            )
            .await?;
            body = result.content;
            mark(store, app, id, index, "done", "章节完成", token)?;
        }
        if let Some(index) = find_step(&job, "merge") {
            if items.len() > 1 {
                mark(store, app, id, index, "running", "正在合并多份产物", token)?;
                body = merge_notes(
                    store,
                    id,
                    "merge",
                    &ai,
                    &title,
                    &[body],
                    &mut usage,
                    &cost,
                    token,
                )
                .await?;
                mark(store, app, id, index, "done", "合并完成", token)?;
            } else {
                mark(store, app, id, index, "done", "单份素材，无需合并", token)?;
            }
        }
        body = strip_unheard_markers(&body);
        if let Some(index) = find_step(&job, "drill") {
            mark(store, app, id, index, "running", "正在出题", token)?;
            let result = cached_generate(
                store,
                id,
                "drill",
                "drill",
                &ai,
                &prompts::drill_system(options.drill_count.max(3)),
                &title,
                &body,
                &mut usage,
                &cost,
                token,
            )
            .await?;
            drill = parse_drill(&result.content);
            if drill.is_empty() {
                store.log(id, Some(index), "info", "练习 JSON 解析为空，保留笔记正文")?;
            } else {
                body.push_str("\n\n## 练一练\n\n");
                for item in &drill {
                    body.push_str(&format!("### {}\n\n", item.question));
                    for option in &item.options {
                        body.push_str(&format!("- {option}\n"));
                    }
                    body.push_str(&format!("\n答案：{}\n\n", item.answer));
                }
            }
            mark(store, app, id, index, "done", "练习完成", token)?;
        }
        body = strip_unheard_markers(&body);
        if let Some(index) = find_step(&job, "trace") {
            if search.api_key.trim().is_empty() {
                return Err("已经选择溯源模板，但还没有配置联网检索 Key".into());
            }
            mark(store, app, id, index, "running", "正在联网核查", token)?;
            let trace_items = super::trace::run(
                store,
                facts,
                history,
                &job.note_id,
                id,
                index,
                &ai,
                &search,
                &title,
                &body,
                options.trace_claims,
                options.trace_max,
                &mut usage,
                &cost,
                token,
            )
            .await?;
            trace = trace_items;
            // 事实与来源已写入事实库；新笔记不再把整份溯源报告追加到 Markdown 末尾。
            // 旧笔记里已经存在的“## 溯源”文本保留，避免重写用户文件。
            mark(store, app, id, index, "done", "溯源完成", token)?;
        }
    }

    if job.template_id == "note-trace" {
        cost.apply(&mut usage);
        if let Some(index) = find_step(&job, "publish") {
            mark(
                store,
                app,
                id,
                index,
                "done",
                "事实已更新，笔记正文未改写",
                token,
            )?;
        }
        let result_body = if trace.is_empty() {
            "# 溯源完成

没有提取到可外部核查的主张。"
                .to_string()
        } else {
            format!(
                "# 溯源完成

本次处理 {} 条主张，事实与来源已写入事实库；笔记正文未改写。",
                trace.len()
            )
        };
        let result = JobResult {
            body: result_body,
            summary: format!("{} 条主张 · 只更新事实库", trace.len()),
            variants: Vec::new(),
            mindmap: None,
            drill: Vec::new(),
            trace,
            related: Vec::new(),
            note_path: job.note_rel_path.clone(),
        };
        store.finish(id, &result, &usage, &job.note_rel_path)?;
        let _ = store.clear_checkpoints(id);
        publish::cleanup_temp(root, id);
        emit(app, store, id);
        return Ok(job.note_rel_path);
    }

    if token.is_cancelled() {
        return Err("已取消".into());
    }
    if body.trim().is_empty() && find_step(&job, "agent_note").is_none() {
        return Err("模型没有返回笔记正文".into());
    }

    if let Some(index) = find_step(&job, "agent_note") {
        let mut material_text = join_items(&items);
        if !job.source.description.trim().is_empty() {
            material_text.push_str(
                "

视频简介（作者提供的链接/说明）：
",
            );
            material_text.push_str(job.source.description.trim());
        }
        if !job.options.source_notes.trim().is_empty() {
            material_text.push_str(
                "

用户补充（不是视频原话，只作为来源）：
",
            );
            material_text.push_str(job.options.source_notes.trim());
        }
        if !screen_context.trim().is_empty() {
            material_text.push_str(
                "

",
            );
            material_text.push_str(screen_context.trim());
        } else if !screen_reason.trim().is_empty() {
            material_text.push_str(
                "

画面识别：本次没有可用的画面 OCR（",
            );
            material_text.push_str(&screen_reason);
            material_text.push_str("）。涉及界面文字时写“素材未提供”，不要猜。");
        }
        let material_chars = material_text.chars().count();
        if material_chars > MATERIAL_CHAR_LIMIT {
            let _ = store.log(
                id,
                Some(index),
                "warn",
                &format!(
                    "素材 {material_chars} 字超过上限 {MATERIAL_CHAR_LIMIT} 字，超出部分已截断"
                ),
            );
        }
        let material = clip_material(&material_text);
        let mode = engine_mode::resolve(&job.template_id);
        let capabilities = mode.map(|mode| mode.capabilities).unwrap_or_default();
        let mut engine_options = note_engine::NoteEngineOptions::default();
        engine_options.dense_source =
            uses_technical_contract(&job.template_id, &job.options.prompt, &config.default_prompt);
        if let Some(active) = mode {
            engine_options.max_rounds = active.budget.max_rounds;
            engine_options.max_prompt_tokens = active.budget.max_prompt_tokens;
            engine_options.max_wall_ms = active.budget.max_wall_ms;
            engine_options.max_tool_calls = active.budget.max_tool_calls;
            engine_options.max_tool_calls_per_name = active.budget.max_tool_calls_per_name;
            engine_options.max_context_chars = active.budget.max_context_chars;
            engine_options.max_tool_output_chars = active.budget.max_tool_output_chars;
            engine_options.contract = active.contract;
            if active.id == "expand-note" {
                if let Some(contract) =
                    note_engine::NoteContract::parse(&options.expand_contract)
                {
                    engine_options.contract = contract;
                }
            }
            engine_options.allowed_tools =
                Some(note_engine::default_allowed_tools(engine_options.contract));
        }
        // Do not advertise a tool that can only fail. Without a key the agent
        // still fetches links that are already in the material.
        if capabilities.search && !search.api_key.trim().is_empty() {
            engine_options.search = Some(clients::SearchConfig {
                provider: search.provider.clone(),
                api_key: search.api_key.clone(),
            });
        }
        if capabilities.mcp {
            engine_options.mcp = crate::mcp::McpSession::connect_from_app(app).await;
        }
        let task = mode
            .map(|mode| mode.task(&options.note_task))
            .unwrap_or_else(|| options.note_task.trim().to_string());
        let log = |message: &str| {
            let _ = store.log(id, Some(index), "info", message);
        };
        let turn = |turn: &note_engine::NoteTurn| {
            let label = turn.tool.clone().unwrap_or_else(|| "model".into());
            let detail = turn.observation.chars().take(160).collect::<String>();
            let stats = turn
                .usage
                .as_ref()
                .map(|usage| format!("{}/{} tok", usage.prompt_tokens, usage.completion_tokens))
                .unwrap_or_default();
            let parts: Vec<String> = [stats, detail]
                .into_iter()
                .filter(|item| !item.is_empty())
                .collect();
            let suffix = if parts.is_empty() {
                String::new()
            } else {
                format!(" · {}", parts.join(" · "))
            };
            let _ = store.log(
                id,
                Some(index),
                "info",
                &format!("#{} {label}{suffix}", turn.index + 1),
            );
        };
        let hooks = note_engine::NoteEngineHooks {
            log: &log,
            turn: &turn,
        };
        let task = if task.trim().is_empty() {
            None
        } else {
            Some(task.as_str())
        };
        let engine_label = mode
            .map(|mode| mode.label)
            .unwrap_or("AI 成稿（Rust 引擎）");
        mark(store, app, id, index, "running", engine_label, token)?;
        store.progress(id, 90, engine_label)?;
        store.log(
            id,
            Some(index),
            "info",
            &format!("已启动 {engine_label}；不需要保持制作页打开"),
        )?;
        emit(app, store, id);
        match note_engine::run(
            &ai,
            root,
            id,
            &title,
            &material,
            task,
            &engine_options,
            &hooks,
            token,
        )
        .await
        {
            Ok(result) => {
                checkpoint::add_usage(&mut usage, &result.usage);
                cost.apply(&mut usage);
                store.set_usage(id, &usage)?;
                body = result.note;
                write_artifact(
                    root,
                    store,
                    id,
                    "agent_note",
                    "note.md",
                    "md",
                    body.as_bytes(),
                    &json!({
                        "rounds": result.rounds,
                        "promptTokens": result.usage.prompt_tokens,
                        "completionTokens": result.usage.completion_tokens,
                        "noteSource": result.note_source,
                    })
                    .to_string(),
                );
                write_artifact(
                    root,
                    store,
                    id,
                    "agent_note",
                    "agent-run.json",
                    "json",
                    result.run_json.as_bytes(),
                    "{}",
                );
                store.log(
                    id,
                    Some(index),
                    "info",
                    &format!(
                        "{engine_label} 完成：{} 回合，{}/{} tokens",
                        result.rounds, result.usage.prompt_tokens, result.usage.completion_tokens
                    ),
                )?;
                mark(
                    store,
                    app,
                    id,
                    index,
                    "done",
                    &format!(
                        "{} 回合 · {}/{} tokens",
                        result.rounds, result.usage.prompt_tokens, result.usage.completion_tokens
                    ),
                    token,
                )?;
            }
            Err(failure) => {
                checkpoint::add_usage(&mut usage, &failure.usage);
                cost.apply(&mut usage);
                store.set_usage(id, &usage)?;
                write_artifact(
                    root,
                    store,
                    id,
                    "agent_note",
                    "agent-run.json",
                    "json",
                    failure.run_json.as_bytes(),
                    &json!({ "failed": true }).to_string(),
                );
                if !failure.draft.trim().is_empty() {
                    write_artifact(
                        root,
                        store,
                        id,
                        "agent_note",
                        "note.md",
                        "md",
                        failure.draft.as_bytes(),
                        &json!({ "failed": true }).to_string(),
                    );
                }
                store.log(id, Some(index), "error", &failure.error)?;
                let _ = mark(store, app, id, index, "failed", &failure.error, token);
                return Err(failure.error);
            }
        }
    }
    if body.trim().is_empty() {
        return Err("AI 成稿没有返回笔记正文".into());
    }
    if generic_title {
        if let Some(title) = body
            .lines()
            .find_map(|line| line.strip_prefix("# "))
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            let _ = store.set_title(id, title);
            job.title = title.to_string();
        }
    }

    if job.options.note_mode == "operation" {
        super::operation::normalize_loose_steps(&mut body);
        super::operation::normalize_step_indent(&mut body);
        super::operation::align_source_url(&mut body, &job.source.url);
        let material = format!(
            "{}

{}

{}

{}",
            join_items(&items),
            job.source.description,
            job.options.source_notes,
            screen_context
        );
        let report = super::operation::validate(&body, &material, &job.source.url)?;
        write_artifact(
            root,
            store,
            id,
            "prompt",
            "operation-validate.json",
            "json",
            serde_json::to_string_pretty(&report)
                .unwrap_or_default()
                .as_bytes(),
            "{}",
        );
        let _ = store.log(
            id,
            None,
            "info",
            &format!(
                "操作稿校验通过：{} 步 / {} URL / {} 命令 / {} 字",
                report.step_count, report.url_count, report.command_count, report.chars
            ),
        );
    }

    let technical_note = uses_technical_contract(
        &job.template_id,
        &job.options.prompt,
        &config.default_prompt,
    );
    if job.options.note_mode != "operation" && technical_note {
        super::operation::align_source_url(&mut body, &job.source.url);
        let material = format!(
            "{}

{}

{}

{}",
            join_items(&items),
            job.source.description,
            job.options.source_notes,
            screen_context
        );
        let report = super::operation::validate_technical(&body, &material, &job.source.url)?;
        write_artifact(
            root,
            store,
            id,
            "prompt",
            "technical-validate.json",
            "json",
            serde_json::to_string_pretty(&report)
                .unwrap_or_default()
                .as_bytes(),
            "{}",
        );
        let _ = store.log(
            id,
            None,
            "info",
            &format!(
                "技术笔记校验通过：{} URL / {} 命令 / {} 字",
                report.url_count, report.command_count, report.chars
            ),
        );
    }

    let tagging = tag_note(store, id, &ai, &body, &mut usage, &cost, token)
        .await
        .unwrap_or_else(|error| {
            let _ = store.log(id, None, "info", &format!("自动打标失败：{error}"));
            TaggingResult {
                genre: "其他".into(),
                tags: vec!["领域/综合".into()],
                ..TaggingResult::default()
            }
        });
    let _ = store.log(
        id,
        None,
        "info",
        &format!(
            "自动打标：{} · {} 个标签 · {} 人物 · {} 时间",
            tagging.genre,
            tagging.tags.len(),
            tagging.people.len(),
            tagging.periods.len()
        ),
    );
    options.tags = tagging.tags.clone();
    if job.options.note_mode == "operation" && !options.tags.iter().any(|tag| tag == "形态/操作稿")
    {
        options.tags.push("形态/操作稿".into());
    }
    let mut entities = HashMap::new();
    if !tagging.people.is_empty() {
        entities.insert("人物".to_string(), tagging.people.clone());
    }
    if !tagging.periods.is_empty() {
        entities.insert("时期".to_string(), tagging.periods.clone());
    }
    let related_fields = if entities.contains_key("人物") {
        vec!["人物".to_string()]
    } else {
        Vec::new()
    };
    let related = publish::related_notes(root, &job, &related_fields, &entities);
    if !related.is_empty() {
        body.push_str("\n\n## 相关笔记\n\n");
        for title in &related {
            body.push_str(&format!("- [[{}]]\n", title));
        }
    }

    // Resolve the destination before cost accounting: auto classification is
    // one extra model call and must count toward the task's tokens and cost.
    let mut destination_folder = String::new();
    if options.destination == "auto" {
        let classified = super::classify::classify(&ai, root, &job.title, &body, token).await;
        usage.prompt_tokens += classified.prompt_tokens;
        usage.completion_tokens += classified.completion_tokens;
        destination_folder = classified.folder.clone();
        let _ = store.log(
            id,
            None,
            "info",
            &format!("自动归类：{}（{}）", classified.folder, classified.reason),
        );
    } else if options.destination == "folder" {
        destination_folder = options.folder.clone();
        if !destination_folder.trim().is_empty() {
            let _ = store.log(id, None, "info", &format!("入库位置：{destination_folder}"));
        }
    }

    if token.is_cancelled() {
        return Err("已取消".into());
    }
    let publish_index = find_step(&job, "publish");
    if let Some(index) = publish_index {
        mark(store, app, id, index, "running", "正在入库", token)?;
    }
    cost.apply(&mut usage);
    for variant in &mut variants {
        variant.body = strip_unheard_markers(&variant.body);
    }
    let mut body = strip_unheard_markers(&body);
    let mut layout_attachment: Option<publish::LayoutAttachment> = None;
    let visual_layout_enabled = store
        .get_setting("production.visual.layout")
        .ok()
        .flatten()
        .map(|value| value == "1" || value.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    let default_skill = store
        .get_setting("production.visual.skill")
        .ok()
        .flatten()
        .unwrap_or_default();
    let explicit_skill = job.options.visual_skill.trim().to_string();
    let legacy_visual_requested =
        !explicit_skill.is_empty() || !default_skill.trim().is_empty() || !visual_layout_enabled;
    let engine_with_visual = engine_mode::resolve(&job.template_id).is_some()
        && find_step(&job, "visual").is_some();
    if engine_mode::resolve(&job.template_id).is_some() {
        if let Some(index) = find_step(&job, "visual") {
            if token.is_cancelled() {
                return Err("已取消".into());
            }
            mark(
                store,
                app,
                id,
                index,
                "running",
                "正在设计并验收配图",
                token,
            )?;
            store.progress(id, 94, "视觉排版")?;
            let log = |message: &str| {
                let _ = store.log(id, Some(index), "info", message);
            };
            let mut run_legacy_visual = legacy_visual_requested;
            if !run_legacy_visual {
                let generated_at = chrono::Utc::now().to_rfc3339();
                match publish::layout_attachment_for_job(
                    &job,
                    &body,
                    &options.tags,
                    &generated_at,
                ) {
                    Ok(attachment) => {
                        let detail =
                            format!("整篇阅读版式 · {} 处版式元素", attachment.visual_count);
                        log(&format!("整篇阅读版式已生成：{detail}"));
                        let _ = mark(store, app, id, index, "done", &detail, token);
                        layout_attachment = Some(attachment);
                    }
                    Err(error) => {
                        if token.is_cancelled() {
                            return Err("已取消".into());
                        }
                        let _ = store.log(
                            id,
                            Some(index),
                            "warn",
                            &format!("整篇阅读版式生成失败，回退旧视觉导演：{error}"),
                        );
                        run_legacy_visual = true;
                    }
                }
            }
            if run_legacy_visual {
                let skill_id = super::visual_skills::effective_skill_id(
                    &job.options.visual_skill,
                    &default_skill,
                );
                if !skill_id.is_empty() {
                    let _ = store.log(
                        id,
                        Some(index),
                        "info",
                        &format!("使用视觉 Skill：{skill_id}"),
                    );
                }
                let visual_result = if skill_id.is_empty() {
                    visual::apply(
                        store,
                        id,
                        cache_dir,
                        &body,
                        &job.options.note_task,
                        &ai,
                        &mut usage,
                        &cost,
                        token,
                        &log,
                    )
                    .await
                } else {
                    let skills_root = super::visual_skills::skills_root_for_cache(cache_dir);
                    super::visual_skills::apply(
                        store,
                        id,
                        cache_dir,
                        &skills_root,
                        &body,
                        &job.options.note_task,
                        &skill_id,
                        &ai,
                        &mut usage,
                        &cost,
                        token,
                        &log,
                    )
                    .await
                };
                match visual_result {
                    Ok(outcome) => {
                        body = outcome.body;
                        layout_attachment = None;
                        store.set_usage(id, &usage)?;
                        let count = outcome.plan.visuals.len();
                        if count == 0 {
                            let reason = if outcome.skipped_reason.trim().is_empty() {
                                "没有安排配图"
                            } else {
                                outcome.skipped_reason.trim()
                            };
                            let _ = mark(store, app, id, index, "skipped", reason, token);
                        } else {
                            let plan = if let Some(report) = &outcome.skill_report {
                                serde_json::to_string_pretty(report).unwrap_or_default()
                            } else {
                                serde_json::to_string_pretty(&outcome.plan).unwrap_or_default()
                            };
                            let visual_meta = if outcome.skill_id.is_empty() {
                                json!({ "visuals": count }).to_string()
                            } else {
                                json!({ "visuals": count, "skillId": outcome.skill_id })
                                    .to_string()
                            };
                            write_artifact(
                                root,
                                store,
                                id,
                                "visual",
                                "plan.json",
                                "json",
                                plan.as_bytes(),
                                &visual_meta,
                            );
                            write_artifact(
                                root,
                                store,
                                id,
                                "visual",
                                "render.html",
                                "html",
                                outcome.render_html.as_bytes(),
                                &visual_meta,
                            );
                            let qa =
                                serde_json::to_string_pretty(&outcome.checks).unwrap_or_default();
                            write_artifact(
                                root,
                                store,
                                id,
                                "visual",
                                "qa.json",
                                "json",
                                qa.as_bytes(),
                                &json!({ "checks": outcome.checks.len(), "warning": &outcome.warning })
                                    .to_string(),
                            );
                            if let Some(report) = &outcome.judge {
                                let judge = serde_json::to_string_pretty(report).unwrap_or_default();
                                write_artifact(root, store, id, "visual", "judge.json", "json", judge.as_bytes(), &json!({ "model": report.model, "judged": report.judgements.len(), "dropped": report.dropped.len() }).to_string());
                            }
                            if !outcome.warning.trim().is_empty() {
                                let _ = store.log(id, Some(index), "info", &outcome.warning);
                            }
                            let judge_detail = if let Some(report) = &outcome.judge {
                                let scored: Vec<f64> = report
                                    .judgements
                                    .iter()
                                    .filter(|judgement| {
                                        !report.dropped.contains(&judgement.index)
                                    })
                                    .map(|judgement| judgement.overall)
                                    .collect();
                                if scored.is_empty() {
                                    String::new()
                                } else {
                                    let average = scored.iter().sum::<f64>() / scored.len() as f64;
                                    if report.dropped.is_empty() {
                                        format!(" · 审美 {average:.1}/5")
                                    } else {
                                        format!(
                                            " · 审美 {average:.1}/5，剔除 {} 张",
                                            report.dropped.len()
                                        )
                                    }
                                }
                            } else {
                                " · 审美未评审".to_string()
                            };
                            let detail = if outcome.checks.is_empty() {
                                format!("{count} 张图 · 未做真实渲染验收")
                            } else {
                                format!("{count} 张图 · 1120/575/350 明暗通过{judge_detail}")
                            };
                            let _ = store.log(
                                id,
                                Some(index),
                                "info",
                                &format!("视觉排版完成：{detail}"),
                            );
                            let _ = mark(store, app, id, index, "done", &detail, token);
                        }
                    }
                    Err(error) => {
                        if token.is_cancelled() {
                            return Err("已取消".into());
                        }
                        layout_attachment = None;
                        let (log_message, reason) = if skill_id.is_empty() {
                            (
                                format!("视觉排版已降级：{error}"),
                                "视觉不可用，保留正文".to_string(),
                            )
                        } else {
                            let short: String = error.chars().take(120).collect();
                            (
                                format!("视觉 Skill「{skill_id}」失败，保留正文：{error}"),
                                format!("Skill 运行失败，保留正文：{short}"),
                            )
                        };
                        let _ = store.log(id, Some(index), "info", &log_message);
                        let _ = mark(store, app, id, index, "skipped", &reason, token);
                    }
                }
            }
        }
    }
    if !engine_with_visual && !legacy_visual_requested {
        let generated_at = chrono::Utc::now().to_rfc3339();
        match publish::layout_attachment_for_job(&job, &body, &options.tags, &generated_at) {
            Ok(attachment) => {
                let _ = store.log(
                    id,
                    None,
                    "info",
                    &format!("已生成整篇阅读版式（{} 处版式元素）", attachment.visual_count),
                );
                layout_attachment = Some(attachment);
            }
            Err(error) => {
                let _ = store.log(
                    id,
                    None,
                    "warn",
                    &format!("整篇阅读版式生成失败，保留正文：{error}"),
                );
            }
        }
    }
    let summary = format!(
        "{} 字 · {} tokens",
        body.chars().count(),
        usage.prompt_tokens + usage.completion_tokens
    );
    let mut result = JobResult {
        body: body.clone(),
        summary,
        variants,
        mindmap,
        drill,
        trace,
        related,
        note_path: String::new(),
    };
    let prompt_name = if job.options.note_mode == "operation" {
        "操作稿".to_string()
    } else if job.template_id == "ai-note" {
        "AI 成稿".to_string()
    } else if job.template_id == "whiteboard-research" {
        "白板研究".to_string()
    } else {
        options.prompt.clone()
    };
    match store.reconcile_note_binding(root, &mut job) {
        Ok(true) => {
            let _ = store.log(
                id,
                None,
                "info",
                &format!("发布前出现同源笔记，已改写到 {}", job.note_rel_path),
            );
        }
        Ok(false) => {}
        Err(error) => {
            let _ = store.log(
                id,
                None,
                "warn",
                &format!("发布前核对同源笔记失败：{error}"),
            );
        }
    }
    let note_rel = publish::publish_with_layout(
        store,
        PublishInput {
            root,
            job: &job,
            body: body.clone(),
            tags: options.tags.clone(),
            entities,
            prompt_tokens: usage.prompt_tokens,
            completion_tokens: usage.completion_tokens,
            estimated_cost: usage.estimated_cost,
            currency: usage.currency.clone(),
            model: config.model.clone(),
            prompt: prompt_name,
            folder: destination_folder,
        },
        layout_attachment,
    )?;
    result.note_path = note_rel.clone();
    if let Some(index) = publish_index {
        mark(store, app, id, index, "done", &note_rel, token)?;
    }
    if engine_mode::resolve(&job.template_id)
        .map(|mode| mode.capabilities.claims)
        .unwrap_or(false)
    {
        if let Some(index) = find_step(&job, "cites") {
            if token.is_cancelled() {
                return Err("已取消".into());
            }
            mark(store, app, id, index, "running", "生成出处", token)?;
            match cite_agent::run_claims_block(
                history,
                &job.note_id,
                &body,
                &cite_agent::CiteAgentOptions::default(),
            ) {
                Ok(Some(report)) => {
                    let pending = report
                        .citations
                        .iter()
                        .filter(|item| item.status == "candidate")
                        .count();
                    let detail = if report.citations.is_empty() {
                        "没有可用出处".to_string()
                    } else if pending > 0 {
                        format!("{} 条出处 · {} 条待补原文", report.citations.len(), pending)
                    } else {
                        format!("{} 条出处", report.citations.len())
                    };
                    let _ = store.log(id, Some(index), "info", &report.summary);
                    mark(store, app, id, index, "done", &detail, token)?;
                }
                Ok(None) => {
                    mark(
                        store,
                        app,
                        id,
                        index,
                        "done",
                        "没有史源清单，未自动生成出处",
                        token,
                    )?;
                }
                Err(error) => {
                    let _ = store.log(id, Some(index), "error", &error);
                    mark(store, app, id, index, "failed", &error, token)?;
                }
            }
        }
    }
    if let Ok(bytes) = std::fs::read(root.join(&note_rel)) {
        write_artifact(
            root,
            store,
            id,
            "publish",
            "note.md",
            "md",
            &bytes,
            &json!({ "notePath": note_rel }).to_string(),
        );
    }
    store.finish(id, &result, &usage, &note_rel)?;
    if let Err(error) = store.clear_checkpoints(id) {
        let _ = store.log(id, None, "info", &format!("清理检查点失败：{error}"));
    }
    publish::cleanup_temp(root, id);
    emit(app, store, id);
    Ok(note_rel)
}

fn subscription_author(store: &ProductionStore, job: &Job) -> Option<String> {
    if job.options.subscription_id.trim().is_empty() {
        return None;
    }
    store
        .get_subscription(&job.options.subscription_id)
        .ok()
        .flatten()
        .filter(|sub| sub.kind != "favorites" && sub.media_id <= 0)
        .map(|sub| sub.name.trim().to_string())
        .filter(|name| !name.is_empty())
}

/// Bilibili media URLs expire quickly and single CDN edges can answer 403
/// under bursty traffic. Re-resolve the playurl and retry once before failing
/// the whole job, so one bad edge does not turn into a red note.
async fn download_source_audio(
    bvid: &str,
    cid: i64,
    target: &Path,
    cookies: &str,
    token: &CancellationToken,
) -> Result<(), String> {
    let mut last = String::new();
    for attempt in 0..2 {
        if attempt > 0 {
            tokio::select! {
                _ = token.cancelled() => return Err("已取消".into()),
                _ = tokio::time::sleep(std::time::Duration::from_millis(1_500)) => {}
            }
        }
        match clients::bili_audio_urls(bvid, cid, cookies).await {
            Ok(urls) => match clients::download_bili_audio(&urls, target, cookies, token).await {
                Ok(_) => return Ok(()),
                Err(error) => last = error,
            },
            Err(error) => last = error,
        }
    }
    Err(last)
}

async fn resolve_source(
    store: &ProductionStore,
    job: &mut Job,
    root: &Path,
    token: &CancellationToken,
) -> Result<Vec<Item>, String> {
    let temp = media::job_temp_dir(root, &job.id);
    tokio::fs::create_dir_all(&temp)
        .await
        .map_err(|error| error.to_string())?;
    let cookies = store
        .get_setting("production.bili.cookies")
        .ok()
        .flatten()
        .unwrap_or_default();
    if job.source.kind == "bili" {
        // Rebuild from the source list on resume; the persisted source already
        // contains the videos from the previous attempt.
        job.source.videos.clear();
    }
    match job.source.kind.as_str() {
        "text" => Ok(vec![Item {
            text: job.source.text.clone(),
            audio: None,
            title: job.title.clone(),
            author: String::new(),
            url: String::new(),
            pubdate: 0,
            duration: 0,
        }]),
        "file" => {
            let path = PathBuf::from(&job.source.path);
            if !path.is_file() {
                return Err(format!("文件不存在：{}", path.display()));
            }
            let title = path
                .file_stem()
                .map(|value| value.to_string_lossy().to_string())
                .unwrap_or_else(|| job.title.clone());
            Ok(vec![Item {
                text: String::new(),
                audio: Some(path),
                title,
                author: String::new(),
                url: String::new(),
                pubdate: 0,
                duration: 0,
            }])
        }
        "bili" => {
            let preview = clients::fetch_bili_preview(&job.source.url).await?;
            if preview.is_charge_exclusive {
                return Err("充电专属视频（付费内容），已跳过制作".into());
            }
            job.source.description = preview.description.clone();
            // A joint submission may list another collaborator as the video
            // owner. Automatic jobs must keep the UP the user subscribed to;
            // otherwise the note's 作者/UP tag points at the wrong person.
            let subscription_author = subscription_author(store, job);
            let pages = if job.source.pages.is_empty() {
                preview
                    .pages
                    .first()
                    .cloned()
                    .into_iter()
                    .collect::<Vec<_>>()
            } else {
                preview
                    .pages
                    .iter()
                    .filter(|page| job.source.pages.contains(&(page.page as u32)))
                    .cloned()
                    .collect::<Vec<_>>()
            };
            if pages.is_empty() {
                return Err("这个视频没有可用的分P".into());
            }
            let mut items = Vec::new();
            for (index, page) in pages.iter().enumerate() {
                if token.is_cancelled() {
                    return Err("已取消".into());
                }
                let key = format!("source:item:{index}");
                let input_hash = checkpoint::hash_json(&json!({
                    "pipelineVersion": checkpoint::PIPELINE_VERSION,
                    "kind": "bili",
                    "url": job.source.url,
                    "bvid": preview.bvid,
                    "cid": page.cid,
                    "index": index,
                }))?;
                let mut item = if let Some(item) =
                    cached_source_item(store, &job.id, &key, &input_hash)?
                {
                    item
                } else {
                    let audio = temp.join(format!("bili-{index}.m4s"));
                    download_source_audio(&preview.bvid, page.cid, &audio, &cookies, token).await?;
                    let page_title = if preview.pages.len() > 1 {
                        format!("{} · {}", preview.title, page.part)
                    } else {
                        preview.title.clone()
                    };
                    let item = Item {
                        text: String::new(),
                        audio: Some(audio),
                        title: page_title,
                        author: subscription_author
                            .clone()
                            .unwrap_or_else(|| preview.author.clone()),
                        url: format!(
                            "https://www.bilibili.com/video/{}?p={}",
                            preview.bvid, page.page
                        ),
                        pubdate: preview.pubdate,
                        duration: page.duration,
                    };
                    save_source_item(store, &job.id, &key, &input_hash, &item)?;
                    item
                };
                if let Some(author) = &subscription_author {
                    item.author = author.clone();
                }
                job.source.videos.push(BiliVideoRef {
                    bvid: preview.bvid.clone(),
                    title: item.title.clone(),
                    author: item.author.clone(),
                    duration: item.duration,
                    pubdate: item.pubdate,
                    cover: preview.cover.clone(),
                    cid: page.cid,
                    fav_time: 0,
                    is_charge_exclusive: false,
                });
                items.push(item);
            }
            Ok(items)
        }
        "favorites" => {
            let mut items = Vec::new();
            for (index, video) in job.source.videos.clone().iter().enumerate() {
                if token.is_cancelled() {
                    return Err("已取消".into());
                }
                let preview = clients::fetch_bili_preview(&format!(
                    "https://www.bilibili.com/video/{}",
                    video.bvid
                ))
                .await?;
                if preview.is_charge_exclusive {
                    continue;
                }
                let page = preview
                    .pages
                    .first()
                    .ok_or_else(|| format!("{} 没有分P", video.bvid))?;
                if job.source.description.trim().is_empty() {
                    job.source.description = preview.description.clone();
                }
                let key = format!("source:item:{index}");
                let input_hash = checkpoint::hash_json(&json!({
                    "pipelineVersion": checkpoint::PIPELINE_VERSION,
                    "kind": "favorites",
                    "bvid": preview.bvid,
                    "cid": page.cid,
                    "index": index,
                }))?;
                let item = if let Some(item) =
                    cached_source_item(store, &job.id, &key, &input_hash)?
                {
                    item
                } else {
                    let audio = temp.join(format!("favorite-{index}.m4s"));
                    download_source_audio(&preview.bvid, page.cid, &audio, &cookies, token).await?;
                    let item = Item {
                        text: String::new(),
                        audio: Some(audio),
                        title: preview.title.clone(),
                        author: preview.author.clone(),
                        url: format!("https://www.bilibili.com/video/{}", preview.bvid),
                        pubdate: preview.pubdate,
                        duration: page.duration,
                    };
                    save_source_item(store, &job.id, &key, &input_hash, &item)?;
                    item
                };
                if let Some(target) = job.source.videos.get_mut(index) {
                    target.title = item.title.clone();
                    target.author = item.author.clone();
                    target.duration = item.duration;
                    target.pubdate = item.pubdate;
                    target.cover = preview.cover.clone();
                    target.cid = page.cid;
                }
                items.push(item);
            }
            if items.is_empty() && !job.source.videos.is_empty() {
                return Err("所选视频均为充电专属视频（付费内容），已跳过制作".into());
            }
            Ok(items)
        }
        other => Err(format!("不支持的来源：{other}")),
    }
}

async fn refine_text(
    store: &ProductionStore,
    job_id: &str,
    item_index: usize,
    text: &str,
    ai: &AiConfig,
    usage: &mut Usage,
    cost: &CostModel,
    token: &CancellationToken,
    operation: bool,
) -> Result<String, String> {
    let system = if operation {
        prompts::operation_refine_system()
    } else {
        prompts::refine_system()
    };
    let chunks = split_text(text, 6000);
    let mut output = Vec::new();
    for (part_index, chunk) in chunks.iter().enumerate() {
        let key = format!("refine:item:{item_index}:part:{part_index}");
        let result = checkpoint::cached_chat(
            store, job_id, "refine", &key, system, chunk, ai, usage, cost, token,
        )
        .await?;
        output.push(result.content.trim().to_string());
    }
    Ok(output.join("\n\n"))
}

fn build_source_header(item: &Item, include: bool) -> String {
    if !include {
        return String::new();
    }
    let date = if item.pubdate > 0 {
        chrono::DateTime::from_timestamp(item.pubdate, 0)
            .map(|value| value.format("%Y-%m-%d").to_string())
            .unwrap_or_default()
    } else {
        String::new()
    };
    let mut header = String::new();
    if !item.url.trim().is_empty() {
        header.push_str(&format!("原始链接：{}\n", item.url.trim()));
    }
    if !item.author.trim().is_empty() {
        header.push_str(&format!("作者：{}\n", item.author.trim()));
    }
    if !date.is_empty() {
        header.push_str(&format!("发布日期：{date}\n"));
    }
    header
}

async fn generate_note(
    store: &ProductionStore,
    job_id: &str,
    item_index: usize,
    ai: &AiConfig,
    custom: &[prompts::PromptEntry],
    styles: &[String],
    item: &Item,
    title: &str,
    source_context: &str,
    operation: bool,
    usage: &mut Usage,
    cost: &CostModel,
    token: &CancellationToken,
) -> Result<(Vec<JobVariant>, String), String> {
    let chunks = split_text(&item.text, 12000);
    // Operation notes always need the source metadata, even when the video
    // has no description; otherwise the model invents "链接未给出".
    let source_header = build_source_header(item, operation || !source_context.trim().is_empty());
    let mut variants = Vec::new();
    let mut primary = String::new();
    for (style_index, style) in styles.iter().enumerate() {
        let system = if style == "操作稿" {
            prompts::operation_system().to_string()
        } else {
            prompts::prompt_system(style, custom)
        };
        let mut parts = Vec::new();
        for (part_index, chunk) in chunks.iter().enumerate() {
            let key = format!("prompt:item:{item_index}:style:{style_index}:part:{part_index}");
            let has_source = !source_context.trim().is_empty()
                || (operation && !source_header.trim().is_empty());
            let user = if has_source {
                format!("标题：{title}\n\n{source_header}{source_context}\n素材：\n{chunk}")
            } else {
                format!("标题：{title}\n\n素材：\n{chunk}")
            };
            let result = checkpoint::cached_chat(
                store, job_id, "prompt", &key, &system, &user, ai, usage, cost, token,
            )
            .await?;
            parts.push(result.content);
        }
        let mut body = if parts.len() > 1 {
            let key = format!("prompt:item:{item_index}:style:{style_index}:merge");
            merge_notes(store, job_id, &key, ai, title, &parts, usage, cost, token).await?
        } else {
            parts.into_iter().next().unwrap_or_default()
        };
        if style == "速览版" {
            let section = add_xianyin(
                store,
                job_id,
                item_index,
                style_index,
                ai,
                item,
                &body,
                usage,
                cost,
                token,
            )
            .await?;
            body = insert_before_section(&body, "## 速查", &section);
        }
        if style_index == 0 {
            primary = body.clone();
        }
        variants.push(JobVariant {
            name: style.clone(),
            summary: format!("{} 字", body.chars().count()),
            body,
        });
    }
    Ok((variants, primary))
}

async fn add_xianyin(
    store: &ProductionStore,
    job_id: &str,
    item_index: usize,
    style_index: usize,
    ai: &AiConfig,
    item: &Item,
    body: &str,
    usage: &mut Usage,
    cost: &CostModel,
    token: &CancellationToken,
) -> Result<String, String> {
    let system = format!(
        "{}

原文全文：
{}",
        prompts::xianyin_system(),
        item.text
    );
    let key = format!("prompt:item:{item_index}:style:{style_index}:xianyin");
    let result = checkpoint::cached_chat(
        store, job_id, "prompt", &key, &system, body, ai, usage, cost, token,
    )
    .await?;
    let content = result.content.trim();
    Ok(if content.starts_with("## 弦外之音") {
        content.to_string()
    } else {
        format!(
            "## 弦外之音
{}",
            content
        )
    })
}

/// Remove transcription-status wording from a finished note. The model is
/// told not to emit it, but stored custom prompts and raw ASR text can still
/// leak it; notes should read like prose, not like a transcript review.
fn strip_unheard_markers(text: &str) -> String {
    let mut out = text
        .replace("（原文此处标注听不清）", "（原文此处转写缺失）")
        .replace("(原文此处标注听不清)", "（原文此处转写缺失）")
        .replace("（原文此处标注未听清）", "（原文此处转写缺失）")
        .replace("(原文此处标注未听清)", "（原文此处转写缺失）")
        .replace("【听不清】", "")
        .replace("【未听清】", "")
        .replace("〔听不清〕", "")
        .replace("〔未听清〕", "")
        .replace("[听不清]", "")
        .replace("[未听清]", "")
        .replace("（听不清）", "")
        .replace("（未听清）", "")
        .replace("(听不清)", "")
        .replace("(未听清)", "")
        .replace("原文此处标注听不清", "原文此处转写缺失")
        .replace("此处标注听不清", "此处转写缺失")
        .replace("原文听不清", "原文未说明")
        .replace("原文未听清", "原文未说明")
        .replace("此处听不清", "此处原文未说明")
        .replace("此处未听清", "此处原文未说明")
        .replace("听不清", "原文未说明")
        .replace("未听清", "原文未说明")
        .replace("原文未说明楚", "原文未说明");
    for pair in ["，，", "。。", "；；", "、、", "  "] {
        let one = pair.chars().next().unwrap().to_string();
        while out.contains(pair) {
            out = out.replace(pair, &one);
        }
    }
    out
}

fn insert_before_section(body: &str, marker: &str, section: &str) -> String {
    if let Some(index) = body.find(marker) {
        format!(
            "{}

{}

{}",
            body[..index].trim_end(),
            section.trim(),
            &body[index..]
        )
    } else {
        format!(
            "{}

{}",
            body.trim_end(),
            section.trim()
        )
    }
}

async fn cached_generate(
    store: &ProductionStore,
    job_id: &str,
    step_key: &str,
    unit_key: &str,
    ai: &AiConfig,
    system: &str,
    title: &str,
    text: &str,
    usage: &mut Usage,
    cost: &CostModel,
    token: &CancellationToken,
) -> Result<ChatResult, String> {
    let user = format!(
        "标题：{title}

素材：
{text}"
    );
    checkpoint::cached_chat(
        store, job_id, step_key, unit_key, system, &user, ai, usage, cost, token,
    )
    .await
}

async fn merge_notes(
    store: &ProductionStore,
    job_id: &str,
    key: &str,
    ai: &AiConfig,
    title: &str,
    notes: &[String],
    usage: &mut Usage,
    cost: &CostModel,
    token: &CancellationToken,
) -> Result<String, String> {
    if notes.len() <= 1 {
        return Ok(notes.first().cloned().unwrap_or_default());
    }
    let user = format!(
        "标题：{title}

以下是同一主题的多份笔记：

{}",
        notes.join(
            "

---

"
        )
    );
    let result = checkpoint::cached_chat(
        store,
        job_id,
        "prompt",
        key,
        prompts::merge_system(),
        &user,
        ai,
        usage,
        cost,
        token,
    )
    .await?;
    Ok(result.content)
}

fn styles_for(template_id: &str, options: &JobOptions, default_prompt: &str) -> Vec<String> {
    if template_id == "tech-note" {
        return vec!["技术笔记".into()];
    }
    if options.note_mode.trim() == "operation" {
        return vec!["操作稿".into()];
    }
    if template_id == "multi-style" || template_id == "multi-branch" {
        if options.styles.len() >= 2 {
            return options.styles.clone();
        }
        return vec!["成文版".into(), "速览版".into()];
    }
    let primary = if options.prompt.trim().is_empty() {
        if default_prompt.trim().is_empty() {
            "成文版".to_string()
        } else {
            default_prompt.to_string()
        }
    } else {
        options.prompt.clone()
    };
    vec![primary]
}

#[derive(Debug, Default, Clone)]
struct TaggingResult {
    genre: String,
    tags: Vec<String>,
    people: Vec<String>,
    periods: Vec<String>,
}

fn inferred_domain(genre: &str) -> &'static str {
    match genre {
        "历史" => "历史",
        "技术" => "技术",
        "时事" => "时事",
        "访谈" => "访谈",
        "教程" => "教程",
        "科普" => "科普",
        "观点" => "观点",
        _ => "综合",
    }
}

fn strings(value: &Value, key: &str) -> Vec<String> {
    value
        .get(key)
        .and_then(Value::as_array)
        .map(|items| {
            let mut out = Vec::new();
            for item in items {
                let Some(text) = item.as_str().map(str::trim).filter(|text| !text.is_empty())
                else {
                    continue;
                };
                if !out.iter().any(|existing: &String| existing == text) {
                    out.push(text.to_string());
                }
            }
            out
        })
        .unwrap_or_default()
}

fn normalize_facet(value: &str, prefix: &str) -> Option<String> {
    let rest = value.trim().strip_prefix(prefix)?.trim();
    if rest.is_empty() {
        None
    } else {
        Some(format!("{prefix}{rest}"))
    }
}

fn parse_tagging(content: &str) -> Result<TaggingResult, String> {
    let raw = clients::strip_fence(content);
    let value: Value =
        serde_json::from_str(&raw).map_err(|error| format!("标签 JSON 无法解析：{error}"))?;
    let genre = value
        .get("genre")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| {
            matches!(
                *value,
                "历史" | "技术" | "时事" | "访谈" | "教程" | "科普" | "观点"
            )
        })
        .unwrap_or("其他")
        .to_string();

    let mut domains = Vec::new();
    let mut topics = Vec::new();
    for item in strings(&value, "tags") {
        if let Some(domain) = normalize_facet(&item, "领域/") {
            if domains.is_empty() {
                domains.push(domain);
            }
        } else if let Some(topic) = normalize_facet(&item, "主题/") {
            if topics.len() < 2 && !topics.iter().any(|existing| existing == &topic) {
                topics.push(topic);
            }
        }
    }
    if domains.is_empty() {
        domains.push(format!("领域/{}", inferred_domain(&genre)));
    }
    let mut tags = domains;
    tags.extend(topics);

    let people = if matches!(genre.as_str(), "历史" | "时事" | "访谈") {
        strings(&value, "people").into_iter().take(3).collect()
    } else {
        Vec::new()
    };
    let periods = if matches!(genre.as_str(), "历史" | "时事") {
        strings(&value, "periods").into_iter().take(1).collect()
    } else {
        Vec::new()
    };
    Ok(TaggingResult {
        genre,
        tags,
        people,
        periods,
    })
}

async fn tag_note(
    store: &ProductionStore,
    job_id: &str,
    ai: &AiConfig,
    body: &str,
    usage: &mut Usage,
    cost: &CostModel,
    token: &CancellationToken,
) -> Result<TaggingResult, String> {
    let text = body.chars().take(16000).collect::<String>();
    let result = checkpoint::cached_chat(
        store,
        job_id,
        "tag",
        "tag",
        prompts::tagging_system(),
        &text,
        ai,
        usage,
        cost,
        token,
    )
    .await?;
    parse_tagging(&result.content)
}

fn parse_drill(content: &str) -> Vec<DrillItem> {
    let raw = clients::strip_fence(content);
    let Ok(value) = serde_json::from_str::<Value>(&raw) else {
        return Vec::new();
    };
    let items = value
        .as_array()
        .cloned()
        .or_else(|| value.get("items").and_then(Value::as_array).cloned())
        .unwrap_or_default();
    items
        .iter()
        .enumerate()
        .filter_map(|(index, item)| {
            let question = item.get("question").and_then(Value::as_str)?.to_string();
            let options = item
                .get("options")
                .and_then(Value::as_array)
                .map(|items| {
                    items
                        .iter()
                        .filter_map(Value::as_str)
                        .map(str::to_string)
                        .collect()
                })
                .unwrap_or_default();
            let answer = item
                .get("answer")
                .map(|value| {
                    if let Some(text) = value.as_str() {
                        text.to_string()
                    } else if let Some(items) = value.as_array() {
                        items
                            .iter()
                            .filter_map(Value::as_str)
                            .collect::<Vec<_>>()
                            .join("、")
                    } else {
                        String::new()
                    }
                })
                .unwrap_or_default();
            Some(DrillItem {
                id: item
                    .get("id")
                    .and_then(Value::as_str)
                    .map(str::to_string)
                    .unwrap_or_else(|| format!("q{}", index + 1)),
                question,
                kind: item
                    .get("kind")
                    .and_then(Value::as_str)
                    .unwrap_or("single")
                    .to_string(),
                options,
                answer,
                note: item
                    .get("note")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string(),
            })
        })
        .collect()
}

fn strip_leading_h1(value: &str) -> String {
    let trimmed = value.trim_start();
    if let Some(rest) = trimmed.strip_prefix("# ") {
        if let Some(line_end) = rest.find('\n') {
            return rest[line_end + 1..].trim_start().to_string();
        }
    }
    trimmed.to_string()
}

fn find_step(job: &Job, key: &str) -> Option<usize> {
    job.steps.iter().position(|step| step.key == key)
}

fn mark(
    store: &ProductionStore,
    app: &AppHandle,
    id: &str,
    index: usize,
    status: &str,
    detail: &str,
    token: &CancellationToken,
) -> Result<(), String> {
    if token.is_cancelled() {
        return Err("已取消".into());
    }
    store.set_step(id, index, status, detail)?;
    // Mirror the legacy step onto the run graph so the UI can show node
    // timings, token deltas and per-node artifacts.
    if let Ok(Some(job)) = store.get_job(id) {
        if let Some(step) = job.steps.get(index) {
            match status {
                "running" => {
                    let _ = store.node_start(id, &step.key, &step.label);
                }
                "done" | "skipped" | "error" => {
                    let error = if status == "error" { detail } else { "" };
                    let summary = if status == "error" { "" } else { detail };
                    let _ = store.node_finish(id, &step.key, status, summary, error);
                }
                _ => {}
            }
        }
    }
    emit(app, store, id);
    Ok(())
}

/// Persist one step output under `.yebian/runs/<job>/<node>/` and register it
/// in the run store. Artifacts survive successful runs on purpose: the point is
/// to inspect them afterwards.
fn write_artifact(
    root: &Path,
    store: &ProductionStore,
    job_id: &str,
    node: &str,
    name: &str,
    kind: &str,
    content: &[u8],
    meta: &str,
) {
    let dir = root.join(".yebian").join("runs").join(job_id).join(node);
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    let path = dir.join(name);
    if std::fs::write(&path, content).is_err() {
        return;
    }
    let mut hasher = Sha256::new();
    hasher.update(content);
    let sha = format!("{:x}", hasher.finalize());
    let _ = store.add_artifact(&super::RunArtifact {
        id: 0,
        job_id: job_id.to_string(),
        node_key: node.to_string(),
        kind: kind.to_string(),
        name: name.to_string(),
        path: path.to_string_lossy().into_owned(),
        bytes: content.len() as i64,
        sha256: sha,
        meta: meta.to_string(),
        created_at: super::store::now_ms(),
    });
}

fn emit(app: &AppHandle, store: &ProductionStore, id: &str) {
    if let Ok(Some(job)) = store.get_job(id) {
        let _ = app.emit("production-update", &job);
    }
}

fn progress_for_step(job: &Job, index: usize, item: usize, total: usize) -> i64 {
    let base = if job.steps.is_empty() {
        0
    } else {
        index as i64 * 100 / job.steps.len() as i64
    };
    let span = if job.steps.is_empty() {
        100
    } else {
        100 / job.steps.len() as i64
    };
    base + if total == 0 {
        0
    } else {
        span * item as i64 / total as i64
    }
}

fn join_items(items: &[Item]) -> String {
    items
        .iter()
        .map(|item| item.text.trim())
        .filter(|text| !text.is_empty())
        .collect::<Vec<_>>()
        .join("\n\n---\n\n")
}

/// The agent engine reads material.md in pages, so the cap only needs to stop
/// runaway sources. 150k chars covers multi-hour Chinese speech transcripts
/// while staying under the `read_file` size limit.
const MATERIAL_CHAR_LIMIT: usize = 150_000;

fn clip_material(text: &str) -> String {
    if text.chars().count() <= MATERIAL_CHAR_LIMIT {
        return text.to_string();
    }
    let clipped: String = text.chars().take(MATERIAL_CHAR_LIMIT).collect();
    format!(
        "{clipped}\n\n（素材超过 {MATERIAL_CHAR_LIMIT} 字，已截断；以上为前 {MATERIAL_CHAR_LIMIT} 字。）"
    )
}

/// The technical-note contract belongs to the engine mode, not to the prompt
/// name. Legacy templates still select it by prompt, but an engine mode must
/// keep the contract even when the user changes the writing recipe.
fn uses_technical_contract(template_id: &str, prompt: &str, default_prompt: &str) -> bool {
    if template_id == "tech-note" {
        return true;
    }
    engine_mode::resolve(template_id).is_none()
        && (prompt.trim() == "技术笔记"
            || (prompt.trim().is_empty() && default_prompt.trim() == "技术笔记"))
}

fn split_text(text: &str, max_chars: usize) -> Vec<String> {
    let text = text.trim();
    if text.chars().count() <= max_chars {
        return vec![text.to_string()];
    }
    let mut chunks = Vec::new();
    let mut current = String::new();
    for paragraph in text.split("\n\n") {
        let paragraph = paragraph.trim();
        if paragraph.is_empty() {
            continue;
        }
        if !current.is_empty()
            && current.chars().count() + paragraph.chars().count() + 2 > max_chars
        {
            chunks.push(current.trim().to_string());
            current.clear();
        }
        if !current.is_empty() {
            current.push_str("\n\n");
        }
        current.push_str(paragraph);
    }
    if !current.trim().is_empty() {
        chunks.push(current.trim().to_string());
    }
    if chunks.is_empty() {
        vec![text.to_string()]
    } else {
        chunks
    }
}

fn config_from_job(job: &Job, settings: &super::ProductionSettings) -> JobConfig {
    JobConfig {
        pipeline_version: checkpoint::PIPELINE_VERSION,
        provider: job.provider.clone(),
        protocol: settings.ai_protocol.clone(),
        base_url: settings.ai_base_url.clone(),
        model: job.model.clone(),
        asr_engine: settings.asr_engine.clone(),
        asr_base_url: settings.asr_base_url.clone(),
        asr_model: settings.asr_model.clone(),
        asr_fallback_base_url: settings.asr_fallback_base_url.clone(),
        asr_fallback_model: settings.asr_fallback_model.clone(),
        asr_price_per_minute: settings.asr_price_per_minute,
        ffmpeg_path: settings.ffmpeg_path.clone(),
        search_provider: settings.search_provider.clone(),
        default_prompt: settings.default_prompt.clone(),
        exchange_rate: settings.ai_exchange_rate,
        retries: settings.retries,
        price: None,
    }
}

fn estimate_cost(
    usage: &Usage,
    price: Option<&super::providers::PriceQuote>,
    settings: &super::ProductionSettings,
) -> f64 {
    let mut cost = 0.0;
    if let Some(price) = price {
        let cache_read = if price.cache_read_priced {
            price.cache_read_cny
        } else {
            price.input_cny
        };
        let cache_write = if price.cache_write_priced {
            price.cache_write_cny
        } else {
            price.input_cny
        };
        cost += usage.uncached_input_tokens as f64 / 1_000_000.0 * price.input_cny;
        cost += usage.cached_tokens as f64 / 1_000_000.0 * cache_read;
        cost += usage.cache_write_tokens as f64 / 1_000_000.0 * cache_write;
        cost += usage.completion_tokens as f64 / 1_000_000.0 * price.output_cny;
    }
    cost += usage.audio_seconds / 60.0 * settings.asr_price_per_minute;
    cost
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn technical_contract_follows_the_engine_mode_not_the_prompt_name() {
        assert!(uses_technical_contract("tech-note", "速览版", ""));
        assert!(!uses_technical_contract("ai-note", "技术笔记", ""));
        assert!(uses_technical_contract("video-note", "技术笔记", ""));
        assert!(uses_technical_contract("video-note", "", "技术笔记"));
        assert!(!uses_technical_contract("video-note", "", "成稿 Agent"));
    }

    #[test]
    fn operation_source_header_does_not_require_a_description() {
        let item = Item {
            text: String::new(),
            audio: None,
            title: "示例".into(),
            author: "作者".into(),
            url: "https://www.bilibili.com/video/BV1x1sp6MEWg/".into(),
            pubdate: 0,
            duration: 0,
        };
        let header = build_source_header(&item, true);
        assert!(header.contains("原始链接：https://www.bilibili.com/video/BV1x1sp6MEWg/"));
        assert!(header.contains("作者：作者"));
        assert!(build_source_header(&item, false).is_empty());
    }

    #[test]
    fn tagging_keeps_history_people_and_period() {
        let parsed = parse_tagging(
            r#"{"genre":"历史","tags":["领域/历史","主题/官渡之战","类型/学习笔记","来源/三国志"],"people":["曹操","袁绍","曹操"],"periods":["东汉末"]}"#,
        )
        .unwrap();
        assert_eq!(parsed.genre, "历史");
        assert_eq!(parsed.tags, vec!["领域/历史", "主题/官渡之战"]);
        assert_eq!(parsed.people, vec!["曹操", "袁绍"]);
        assert_eq!(parsed.periods, vec!["东汉末"]);
    }

    #[test]
    fn tagging_drops_people_and_period_for_tech() {
        let parsed = parse_tagging(
            r#"{"genre":"技术","tags":["领域/技术","主题/AI 编程","主题/IntelliJ IDEA"],"people":["某人"],"periods":["2026"]}"#,
        )
        .unwrap();
        assert_eq!(parsed.tags.len(), 3);
        assert!(parsed.people.is_empty());
        assert!(parsed.periods.is_empty());
    }

    #[test]
    fn tagging_infers_domain_and_ignores_book_titles() {
        let parsed = parse_tagging(
            r#"{"genre":"观点","tags":["主题/AI 泡沫","来源/三国志"],"people":[],"periods":[]}"#,
        )
        .unwrap();
        assert_eq!(parsed.tags, vec!["领域/观点", "主题/AI 泡沫"]);
    }

    fn price() -> super::super::providers::PriceQuote {
        super::super::providers::PriceQuote {
            input_cny: 1.0,
            output_cny: 4.0,
            cache_read_cny: 0.5,
            cache_write_cny: 2.0,
            cache_read_priced: true,
            cache_write_priced: true,
            ..super::super::providers::PriceQuote::default()
        }
    }

    #[test]
    fn subscription_author_overrides_joint_video_owner() {
        let dir =
            std::env::temp_dir().join(format!("yebian-author-{}", uuid::Uuid::new_v4().simple()));
        std::fs::create_dir_all(&dir).unwrap();
        let store = ProductionStore::open(&dir.join("yebian.sqlite")).unwrap();
        let sub = store
            .save_subscription(
                &dir.to_string_lossy(),
                &crate::production::SubscriptionInput {
                    mid: 397_490_386,
                    name: "肝帝董佳宁".into(),
                    template_id: "video-note".into(),
                    prompt: "速览版".into(),
                    enabled: true,
                    ..Default::default()
                },
            )
            .unwrap();
        let template = crate::production::templates::template("text-note").unwrap();
        let job = store
            .create_job(
                &dir,
                crate::production::StartJobRequest {
                    template_id: "text-note".into(),
                    title: "联合投稿".into(),
                    source: crate::production::SourceSpec {
                        kind: "text".into(),
                        text: "素材".into(),
                        ..Default::default()
                    },
                    options: crate::production::JobOptions {
                        auto: true,
                        subscription_id: sub.id.clone(),
                        ..Default::default()
                    },
                },
                &template,
            )
            .unwrap();
        assert_eq!(
            subscription_author(&store, &job).as_deref(),
            Some("肝帝董佳宁")
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn subscription_author_keeps_favorites_folder_name_out() {
        let dir = std::env::temp_dir().join(format!(
            "yebian-fav-author-{}",
            uuid::Uuid::new_v4().simple()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let store = ProductionStore::open(&dir.join("yebian.sqlite")).unwrap();
        let sub = store
            .save_subscription(
                &dir.to_string_lossy(),
                &crate::production::SubscriptionInput {
                    kind: "favorites".into(),
                    media_id: 123_456,
                    name: "我的收藏夹".into(),
                    template_id: "video-note".into(),
                    enabled: true,
                    ..Default::default()
                },
            )
            .unwrap();
        let template = crate::production::templates::template("text-note").unwrap();
        let job = store
            .create_job(
                &dir,
                crate::production::StartJobRequest {
                    template_id: "text-note".into(),
                    title: "收藏夹视频".into(),
                    source: crate::production::SourceSpec {
                        kind: "text".into(),
                        text: "素材".into(),
                        ..Default::default()
                    },
                    options: crate::production::JobOptions {
                        auto: true,
                        subscription_id: sub.id.clone(),
                        ..Default::default()
                    },
                },
                &template,
            )
            .unwrap();
        assert_eq!(subscription_author(&store, &job), None);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn costs_each_token_class_and_audio() {
        let usage = Usage {
            uncached_input_tokens: 1_000_000,
            cached_tokens: 1_000_000,
            cache_write_tokens: 1_000_000,
            completion_tokens: 1_000_000,
            audio_seconds: 60.0,
            ..Usage::default()
        };
        let settings = super::super::ProductionSettings {
            asr_price_per_minute: 0.5,
            ..Default::default()
        };
        let cost = estimate_cost(&usage, Some(&price()), &settings);
        assert!((cost - 8.0).abs() < 1e-9, "got {cost}");
    }

    #[test]
    fn missing_cache_price_falls_back_to_input_price() {
        let usage = Usage {
            cached_tokens: 1_000_000,
            cache_write_tokens: 1_000_000,
            ..Usage::default()
        };
        let mut quote = price();
        quote.cache_read_priced = false;
        quote.cache_write_priced = false;
        let cost = estimate_cost(
            &usage,
            Some(&quote),
            &super::super::ProductionSettings::default(),
        );
        assert!((cost - 2.0).abs() < 1e-9, "got {cost}");
    }

    #[test]
    fn strips_unheard_markers_from_finished_notes() {
        assert_eq!(
            strip_unheard_markers("路虎想要【听不清】的智驾。"),
            "路虎想要的智驾。"
        );
        assert_eq!(
            strip_unheard_markers("最新款显卡（型号原文听不清）。"),
            "最新款显卡（型号原文未说明）。"
        );
        assert_eq!(
            strip_unheard_markers("按“听不清”处理（原文此处标注听不清）。"),
            "按“原文未说明”处理（原文此处转写缺失）。"
        );
        assert_eq!(
            strip_unheard_markers("型号原文未听清，只听到“200”。"),
            "型号原文未说明，只听到“200”。"
        );
        assert_eq!(
            strip_unheard_markers("原文听不清楚，只听到“200”。"),
            "原文未说明，只听到“200”。"
        );
        assert!(!strip_unheard_markers("【听不清】听不清未听清").contains("听不清"));
    }

    #[test]
    fn inserts_xianyin_before_glossary() {
        let body = "# 标题

## 速览
- 一

## 速查
- **条目**（数字）：说明";
        let result = insert_before_section(
            body,
            "## 速查",
            "## 弦外之音
作者在反讽。",
        );
        assert!(result.find("## 弦外之音").unwrap() < result.find("## 速查").unwrap());
        assert!(result.contains("作者在反讽。"));
    }

    #[test]
    fn no_price_records_no_model_cost() {
        let usage = Usage {
            completion_tokens: 1_000_000,
            ..Usage::default()
        };
        let cost = estimate_cost(&usage, None, &super::super::ProductionSettings::default());
        assert_eq!(cost, 0.0);
    }

    #[test]
    fn tail_only_asr_is_rejected() {
        let issue = asr_coverage_issue(414, 7, 1, 193).expect("tail-only transcript must fail");
        assert!(issue.contains("0.47"));
        assert!(issue.contains("1 段有内容"));
    }

    #[test]
    fn full_asr_passes_coverage_gate() {
        assert!(asr_coverage_issue(414, 7, 7, 2_354).is_none());
        assert!(asr_coverage_issue(414, 7, 7, 2_636).is_none());
    }

    #[test]
    fn moderate_undercoverage_is_rejected() {
        assert!(asr_coverage_issue(414, 7, 7, 600).is_some());
    }

    #[test]
    fn short_clip_skips_coverage_gate() {
        assert!(asr_coverage_issue(30, 1, 0, 0).is_none());
    }

    #[test]
    fn mostly_empty_parts_are_rejected_even_with_some_chars() {
        assert!(asr_coverage_issue(414, 7, 2, 300).is_some());
    }

    #[test]
    fn clip_material_keeps_long_transcripts_intact() {
        let transcript = "会议记录".repeat(20_000);
        let material = format!("【转写】\n{transcript}");
        let clipped = clip_material(&material);
        assert_eq!(clipped, material);
        assert!(!clipped.contains("已截断"));
    }

    #[test]
    fn clip_material_still_caps_runaway_sources() {
        let huge = "字".repeat(MATERIAL_CHAR_LIMIT + 5_000);
        let clipped = clip_material(&huge);
        assert!(clipped.contains("已截断"));
        let prefix: String = clipped.chars().take(MATERIAL_CHAR_LIMIT).collect();
        assert_eq!(prefix.chars().count(), MATERIAL_CHAR_LIMIT);
    }
}
