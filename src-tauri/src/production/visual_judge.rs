//! Screenshot-based aesthetic review for generated visuals.
//!
//! Geometry QA proves that a block does not overflow or clip. It cannot tell
//! whether the eye lands in the right place, whether the whitespace is doing
//! work, or whether a chart says anything the prose did not. This module sends
//! the real rendered screenshots to an OpenAI-compatible vision model and turns
//! the judgement into a bounded, spec-only repair decision.

use std::collections::BTreeMap;
use std::path::Path;

use base64::Engine as _;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio_util::sync::CancellationToken;

use super::Usage;
use super::checkpoint::{self, CostModel};
use super::clients::AiConfig;
use super::store::ProductionStore;
use super::visual::VisualPlacement;
use super::visual_qa::{self, VisualShot};

const DEFAULT_SILICONFLOW_JUDGE: &str = "Qwen/Qwen3-VL-32B-Instruct";

#[derive(Clone)]
pub struct JudgeConfig {
    pub base_url: String,
    pub api_key: String,
    pub model: String,
    pub provider: String,
}

impl JudgeConfig {
    pub fn from_store(store: &ProductionStore) -> Result<Self, String> {
        let enabled = setting(store, "production.visual.judge.enabled")
            .map(|value| value == "1" || value.eq_ignore_ascii_case("true"))
            .unwrap_or(true);
        if !enabled {
            return Err("视觉评审已关闭".into());
        }
        let base_url = first_non_empty([
            setting(store, "production.visual.judge.base_url"),
            env("YEBIAN_VISUAL_JUDGE_BASE_URL"),
            setting(store, "production.screen.base_url"),
            setting(store, "production.rag.base_url"),
        ])
        .unwrap_or_else(|| "https://api.siliconflow.cn/v1".into());
        let api_key = first_non_empty([
            setting(store, "production.visual.judge.api_key"),
            env("YEBIAN_VISUAL_JUDGE_API_KEY"),
            setting(store, "production.screen.api_key"),
            setting(store, "production.rag.api_key"),
        ])
        .unwrap_or_default();
        if api_key.trim().is_empty() {
            return Err("视觉评审需要 OpenAI 兼容视觉 API Key（可复用 RAG Key）".into());
        }
        let configured = first_non_empty([
            setting(store, "production.visual.judge.model"),
            env("YEBIAN_VISUAL_JUDGE_MODEL"),
        ]);
        let screen_model =
            setting(store, "production.screen.model").filter(|value| !looks_like_ocr(value));
        let model = configured
            .or(screen_model)
            .or_else(|| default_model_for(&base_url).map(str::to_string))
            .ok_or_else(|| {
                "视觉评审没有可用模型；请在「引擎能力 → 视觉评审」里指定 VL 模型".to_string()
            })?;
        Ok(Self {
            provider: infer_provider(&base_url),
            base_url,
            api_key,
            model,
        })
    }

    pub fn ai(&self) -> AiConfig {
        AiConfig {
            provider: self.provider.clone(),
            protocol: "openai".into(),
            base_url: self.base_url.clone(),
            model: self.model.clone(),
            api_key: self.api_key.clone(),
            retries: 2,
        }
    }
}

/// Resolve the review model and its separate cost model. A missing price must
/// stay unpriced rather than borrowing the writing model's price.
pub async fn configure(
    store: &ProductionStore,
    cache_dir: &Path,
) -> Result<(JudgeConfig, CostModel), String> {
    let config = JudgeConfig::from_store(store)?;
    let price = super::resolve_price(store, cache_dir, &config.provider, &config.model).await;
    Ok((
        config,
        CostModel {
            price,
            asr_price_per_minute: 0.0,
        },
    ))
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct VisualScores {
    #[serde(default)]
    pub hierarchy: f64,
    #[serde(default, alias = "whitespace")]
    pub breathing: f64,
    #[serde(default)]
    pub focus: f64,
    #[serde(default)]
    pub density: f64,
    #[serde(default)]
    pub fidelity: f64,
    #[serde(default, alias = "readability")]
    pub polish: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct VisualJudgement {
    pub index: usize,
    pub overall: f64,
    pub verdict: String,
    pub scores: VisualScores,
    pub summary: String,
    #[serde(default)]
    pub issues: Vec<String>,
    pub fix: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct JudgeReport {
    pub model: String,
    pub judgements: Vec<VisualJudgement>,
    #[serde(default)]
    pub dropped: Vec<usize>,
    #[serde(default)]
    pub round: usize,
    #[serde(default)]
    pub warning: String,
}

pub struct VisualReview {
    pub report: JudgeReport,
    pub shots: Vec<VisualShot>,
}

pub async fn review(
    store: &ProductionStore,
    job_id: &str,
    note: &str,
    plan: &super::visual::VisualPlan,
    blocks: &[String],
    indices: &[usize],
    config: &JudgeConfig,
    cost: &CostModel,
    usage: &mut Usage,
    token: &CancellationToken,
    round: usize,
    log: &(dyn Fn(&str) + Sync),
) -> Result<VisualReview, String> {
    if indices.is_empty() {
        return Ok(VisualReview {
            report: JudgeReport {
                model: config.model.clone(),
                round: round + 1,
                ..JudgeReport::default()
            },
            shots: Vec::new(),
        });
    }
    let shots = visual_qa::capture(blocks, indices, token).await?;
    let grouped = group_shots(&shots);
    let mut judgements = Vec::new();
    for &index in indices {
        let Some(placement) = plan.visuals.get(index) else {
            judgements.push(unreviewed(index, "方案里找不到这张图"));
            continue;
        };
        let images: Vec<String> = grouped
            .get(&index)
            .map(|items| items.iter().map(shot_data_url).collect())
            .unwrap_or_default();
        if images.len() != 3 {
            log(&format!(
                "第 {} 张图截图不完整（{} 张），跳过审美评审",
                index + 1,
                images.len()
            ));
            judgements.push(unreviewed(
                index,
                &format!("截图不完整（{} / 3），无法评审", images.len()),
            ));
            continue;
        }
        let system = judge_system();
        let user = judge_user(note, placement, index, round);
        let result = checkpoint::cached_vision(
            store,
            job_id,
            "visual",
            &format!("visual:judge:{round}:{index}"),
            system,
            &user,
            &images,
            &config.ai(),
            usage,
            cost,
            token,
        )
        .await?;
        match parse_judgement(&result.content, index) {
            Ok(judgement) => {
                log(&format!(
                    "视觉评审 #{}：{:.1}/5 · {}",
                    index + 1,
                    judgement.overall,
                    judgement.verdict
                ));
                if judgement.verdict != "keep" && !judgement.issues.is_empty() {
                    log(&format!(
                        "视觉评审 #{} 问题：{}",
                        index + 1,
                        judgement.issues.join("；")
                    ));
                }
                judgements.push(judgement);
            }
            Err(error) => {
                log(&format!(
                    "视觉评审 #{} 返回无法解析：{error}；重试一次",
                    index + 1
                ));
                let retry_user = format!(
                    "{user}\n\n上一次输出无法解析为评审 JSON（{error}）。请严格只输出一个 JSON 对象。"
                );
                let retry = checkpoint::cached_vision(
                    store,
                    job_id,
                    "visual",
                    &format!("visual:judge:{round}:{index}:json-retry"),
                    system,
                    &retry_user,
                    &images,
                    &config.ai(),
                    usage,
                    cost,
                    token,
                )
                .await?;
                match parse_judgement(&retry.content, index) {
                    Ok(judgement) => {
                        log(&format!(
                            "视觉评审 #{}：{:.1}/5 · {}",
                            index + 1,
                            judgement.overall,
                            judgement.verdict
                        ));
                        if judgement.verdict != "keep" && !judgement.issues.is_empty() {
                            log(&format!(
                                "视觉评审 #{} 问题：{}",
                                index + 1,
                                judgement.issues.join("；")
                            ));
                        }
                        judgements.push(judgement);
                    }
                    Err(error) => {
                        log(&format!("视觉评审 #{} JSON 仍无法解析：{error}", index + 1));
                        judgements.push(unreviewed(index, &format!("评审 JSON 无法解析：{error}")));
                    }
                }
            }
        }
    }
    Ok(VisualReview {
        report: JudgeReport {
            model: config.model.clone(),
            judgements,
            round: round + 1,
            warning: String::new(),
            ..JudgeReport::default()
        },
        shots,
    })
}

/// A screenshot that cannot be reviewed must never pass silently. Treat it as a
/// drop so the geometry-only result cannot masquerade as an aesthetic pass.
fn unreviewed(index: usize, reason: &str) -> VisualJudgement {
    VisualJudgement {
        index,
        overall: 0.0,
        verdict: "drop".into(),
        scores: VisualScores::default(),
        summary: format!("无法完成审美评审：{reason}"),
        issues: vec![reason.to_string()],
        fix: String::new(),
    }
}

pub async fn propose_revision(
    store: &ProductionStore,
    job_id: &str,
    note: &str,
    plan: &super::visual::VisualPlan,
    judgements: &[VisualJudgement],
    shots: &[VisualShot],
    config: &JudgeConfig,
    cost: &CostModel,
    usage: &mut Usage,
    token: &CancellationToken,
    round: usize,
) -> Result<String, String> {
    let grouped = group_shots(shots);
    let failing: Vec<&VisualJudgement> = judgements
        .iter()
        .filter(|judgement| needs_revision(judgement))
        .collect();
    if failing.is_empty() {
        return Err("没有需要修改的视觉块".into());
    }
    let mut images = Vec::new();
    let mut order = Vec::new();
    for judgement in &failing {
        if let Some(items) = grouped.get(&judgement.index) {
            for shot in items {
                images.push(shot_data_url(shot));
                order.push(format!(
                    "原图 #{} · {}px · {}",
                    judgement.index + 1,
                    shot.width,
                    if shot.mode == "dark" {
                        "深色"
                    } else {
                        "浅色"
                    }
                ));
            }
        }
    }
    if images.is_empty() {
        return Err("没有可用于修正的评审截图".into());
    }
    let current = serde_json::to_string_pretty(&plan.visuals).unwrap_or_default();
    let report = serde_json::to_string_pretty(&failing).unwrap_or_default();
    let context = failing
        .iter()
        .map(|judgement| {
            plan.visuals
                .get(judgement.index)
                .map(|placement| {
                    format!(
                        "--- 原图 #{} 的正文上下文 ---\n{}",
                        judgement.index + 1,
                        note_context(note, &placement.anchor)
                    )
                })
                .unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join("\n\n");
    let user = format!(
        "截图顺序：\n{}\n\n当前完整方案：\n{}\n\n需要修正的评审结论：\n{}\n\n正文上下文：\n{}\n\n请只输出修正后的完整 JSON 方案。",
        order.join("\n"),
        current,
        report,
        context
    );
    let result = checkpoint::cached_vision(
        store,
        job_id,
        "visual",
        &format!("visual:revision:{round}"),
        revision_system(),
        &user,
        &images,
        &config.ai(),
        usage,
        cost,
        token,
    )
    .await?;
    Ok(result.content)
}

pub fn needs_revision(judgement: &VisualJudgement) -> bool {
    judgement.verdict != "keep"
        || judgement.overall < 3.7
        || judgement.scores.hierarchy < 3.2
        || judgement.scores.focus < 3.2
        || judgement.scores.breathing < 2.8
        || judgement.scores.density < 2.8
        || judgement.scores.fidelity < 3.8
}

pub fn must_drop(judgement: &VisualJudgement) -> bool {
    judgement.verdict == "drop" || judgement.overall < 2.5 || judgement.scores.fidelity < 2.5
}

pub fn final_keep(judgement: &VisualJudgement) -> bool {
    !must_drop(judgement)
        && !needs_revision(judgement)
        && judgement.overall >= 3.2
        && judgement.scores.fidelity >= 3.0
}

/// A revision is only allowed to replace the previous plan when its weakest
/// reviewed visual is at least as good. The average breaks ties, so a plan with
/// one crisp 4.5 and one 3.8 beats a plan with two 4.0s only when the minimum
/// score is not worse.
pub fn review_score(report: &JudgeReport) -> f64 {
    if report.judgements.is_empty() {
        return 0.0;
    }
    let minimum = report
        .judgements
        .iter()
        .map(|judgement| judgement.overall)
        .fold(f64::INFINITY, f64::min);
    let average = report
        .judgements
        .iter()
        .map(|judgement| judgement.overall)
        .sum::<f64>()
        / report.judgements.len() as f64;
    minimum * 100.0 + average
}

/// A revision must not survive when it lowers the plan's worst reviewed visual.
/// Missing judgements are treated as a regression, because the changed plan has
/// no evidence that it is at least as good as the last reviewed version.
pub fn review_regressed(best: f64, current: Option<f64>) -> bool {
    current.map(|score| score + 1e-9 < best).unwrap_or(true)
}

fn group_shots(shots: &[VisualShot]) -> BTreeMap<usize, Vec<VisualShot>> {
    let mut grouped: BTreeMap<usize, Vec<VisualShot>> = BTreeMap::new();
    for shot in shots {
        grouped.entry(shot.index).or_default().push(shot.clone());
    }
    grouped
}

fn shot_data_url(shot: &VisualShot) -> String {
    format!(
        "data:image/png;base64,{}",
        base64::engine::general_purpose::STANDARD.encode(&shot.png)
    )
}

fn judge_system() -> &'static str {
    r###"你是《页边笔记》的视觉评审，标准接近成熟编辑设计团队，而不是通用聊天机器人。你只能看到三张真实截图和图的 JSON 规格；不要假设隐藏实现，也不要因为“可以更花哨”就要求返工。

只输出一个 JSON 对象，不要 Markdown，不要解释。字段形状如下，分数位置必须填 1–5 的数值：
{"overall":"1-5","verdict":"keep|revise|drop","scores":{"hierarchy":"1-5","breathing":"1-5","focus":"1-5","density":"1-5","fidelity":"1-5","polish":"1-5"},"summary":"一句话结论","issues":["最多 3 条具体问题"],"fix":"一条可执行的结构修改；keep 时留空"}
不要照抄模板里的占位文字，也不要把示例当成默认分。每张图独立判断，分数可以落在 2.0、3.4、4.6 等不同位置。

评分标尺（校准用，不是要求平均分）：
- 5：编辑级，可以直接进付费刊物；很少给。
- 4：可发布，只有不影响阅读的小瑕疵。
- 3：能读，但有明显的重点、密度或留白问题。
- 2：需要重做，读者第一眼会迷路或不想读。

六个维度都用 1–5 分：
- hierarchy：第一眼是否知道先看什么；标题、主体、注释的层级是否清楚。
- breathing：留白是否让内容呼吸，而不是空得散或挤得满。
- focus：是否只有一个视觉重点；强调色和 emphasis 是否克制。
- density：每屏信息量是否恰当；文字是否被塞成小字卡片。
- fidelity：图是否忠于正文和规格；有没有编造、漏掉关键关系或把观点画成事实；条形图刻度必须与展示值一致，同一张图不能混量纲、混单位。
- polish：边框、对齐、节奏、数字排版是否达到可发布水平；不是要求装饰更多。

判定规则：
- keep：overall ≥ 3.8，所有维度 ≥ 3，fidelity ≥ 4；允许存在不影响阅读的小瑕疵。
- revise：结构成立，但重点、密度或留白有明确问题；overall 大约 2.6–3.7。
- drop：overall < 2.6，或事实/关系画错，或条形图混量纲/刻度与展示值明显不一致，或这张图对正文没有增量，或截图不可读。

严格要求：
- 不要要求增加正文没有的事实、数字或引语。
- 不要把“换一种更炫的图型”当作默认建议；先判断当前图型能否表达结构。
- fix 必须是具体动作，例如“把三列压成两列，并把迁移成本并成一行”，不能写“提高美观”“优化设计”。
- issues 只写截图上看得见的问题；不要猜 CSS 类名。
- 如果三张截图（桌面浅色 / 窄栏浅色 / 窄栏深色）表现不同，必须在 issues 里指出是哪种视图；不要重复同一句话。
- 575px 窄栏是响应式布局：compare 会按列纵向堆叠，timeline/process 会纵向排列，layers 会缩窄左栏。这是预期降级，不要因为“横向对照被拆开”或“没有保持横排”判为缺陷；只看堆叠后是否仍然清楚、标签是否重复到妨碍阅读。
- 深色模式的主题色已经按对比度校准；除非文字确实难以辨认，不要只凭“暗背景上的金色/蓝色”要求换色，必须指出具体元素和实际可读性问题。
- 中文输出，summary 不超过 60 字，fix 不超过 80 字。"###
}

fn revision_system() -> &'static str {
    r###"你是《页边笔记》的视觉编辑，正在根据真实截图评审修正结构化视觉方案。你看得到当前截图，但不能写 HTML/CSS/SVG。

只输出修正后的完整 JSON 方案，格式仍为 {"visuals":[...]}，不要 Markdown、不要解释。
要求：
- 只修改评审指出的图；评审通过的图保持原样。
- 可以缩短文字、减少节点、调整 emphasis、换更合适的图型或删除一张图。
- 不要增加图的总数，不要引入正文没有的事实、数字、引语或因果。
- 575px 窄栏的 compare 堆叠、timeline/process 纵向排列是正确降级；不要为了保留横向对照强行压成多列。
- 一张图只表达一个结构；每张图最多一个 emphasis:true。
- 尺寸和字段限制与视觉导演相同：title ≤ 34 字、subtitle ≤ 42 字、body ≤ 72 字；compare 每列 body ≤ 44 字、rows 每格 ≤ 18 字。
- 宁可删掉一张图，也不要输出拥挤、空泛或会溢出的版面。"###
}

fn judge_user(note: &str, placement: &VisualPlacement, index: usize, round: usize) -> String {
    let spec = serde_json::to_string_pretty(&placement.spec).unwrap_or_default();
    let context = note_context(note, &placement.anchor);
    format!(
        "图号：#{}（第 {} 轮评审）\n图型：{}\n\n截图顺序：\n1. 1120px 桌面 · 浅色\n2. 575px 阅读栏 · 浅色\n3. 575px 阅读栏 · 深色\n\n图规格：\n{}\n\n对应正文：\n{}",
        index + 1,
        round + 1,
        placement.spec.kind,
        spec,
        context
    )
}

fn note_context(note: &str, anchor: &str) -> String {
    let anchor = anchor.trim();
    let start = if anchor.is_empty() {
        0
    } else {
        note.find(anchor).unwrap_or(0)
    };
    let text: String = note[start..].chars().take(1800).collect();
    text.trim().to_string()
}

fn parse_judgement(content: &str, index: usize) -> Result<VisualJudgement, String> {
    let json = extract_json(content)?;
    let value: Value =
        serde_json::from_str(&json).map_err(|error| format!("JSON 解析失败：{error}"))?;
    let value = value
        .as_array()
        .and_then(|items| items.first())
        .cloned()
        .unwrap_or(value);
    if !value.is_object() {
        return Err("评审结果不是 JSON 对象".into());
    }
    let scores_value = value
        .get("scores")
        .cloned()
        .unwrap_or_else(|| value.clone());
    let scores = VisualScores {
        hierarchy: score(&scores_value, "hierarchy"),
        breathing: score(&scores_value, "breathing"),
        focus: score(&scores_value, "focus"),
        density: score(&scores_value, "density"),
        fidelity: score(&scores_value, "fidelity"),
        polish: score(&scores_value, "polish"),
    };
    let mut overall = number(value.get("overall"));
    if overall <= 0.0 {
        let values = [
            scores.hierarchy,
            scores.breathing,
            scores.focus,
            scores.density,
            scores.fidelity,
            scores.polish,
        ];
        let present: Vec<f64> = values.into_iter().filter(|value| *value > 0.0).collect();
        if present.is_empty() {
            return Err("评审结果没有 overall 或任何评分".into());
        }
        overall = present.iter().sum::<f64>() / present.len() as f64;
    }
    overall = clamp_score(overall);
    let verdict = normalize_verdict(value.get("verdict").and_then(Value::as_str), overall);
    let summary = clip(
        value.get("summary").and_then(Value::as_str).unwrap_or(""),
        160,
    );
    let fix = clip(value.get("fix").and_then(Value::as_str).unwrap_or(""), 200);
    let issues = value
        .get("issues")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(|item| clip(item, 180))
                .filter(|item| !item.is_empty())
                .take(4)
                .collect()
        })
        .unwrap_or_default();
    Ok(VisualJudgement {
        index,
        overall,
        verdict,
        scores,
        summary,
        issues,
        fix,
    })
}

fn extract_json(content: &str) -> Result<String, String> {
    let trimmed = content.trim();
    let start = trimmed
        .find(|ch| ch == '{' || ch == '[')
        .ok_or_else(|| "输出里没有 JSON 对象或数组".to_string())?;
    let open = trimmed.as_bytes()[start] as char;
    let close = if open == '{' { '}' } else { ']' };
    let end = trimmed
        .rfind(close)
        .ok_or_else(|| "JSON 没有结束符".to_string())?;
    if end <= start {
        return Err("JSON 范围不完整".into());
    }
    Ok(trimmed[start..=end].to_string())
}

fn score(value: &Value, key: &str) -> f64 {
    let raw = value
        .get(key)
        .or_else(|| value.get(&key.replace('_', "-")))
        .or_else(|| value.get(&key.replace('-', "_")));
    clamp_score(number(raw))
}

fn number(value: Option<&Value>) -> f64 {
    match value {
        Some(Value::Number(number)) => number.as_f64().unwrap_or(0.0),
        Some(Value::String(text)) => text.parse().unwrap_or(0.0),
        _ => 0.0,
    }
}

fn clamp_score(value: f64) -> f64 {
    if value.is_finite() {
        value.clamp(1.0, 5.0)
    } else {
        0.0
    }
}

fn normalize_verdict(value: Option<&str>, overall: f64) -> String {
    match value.map(str::trim).map(str::to_ascii_lowercase).as_deref() {
        Some("keep") | Some("pass") | Some("ok") | Some("通过") => "keep".into(),
        Some("revise") | Some("edit") | Some("rework") | Some("修正") => "revise".into(),
        Some("drop") | Some("reject") | Some("删除") => "drop".into(),
        _ if overall >= 3.8 => "keep".into(),
        _ if overall >= 2.6 => "revise".into(),
        _ => "drop".into(),
    }
}

fn clip(value: &str, max: usize) -> String {
    let text = value.split_whitespace().collect::<Vec<_>>().join(" ");
    if text.chars().count() <= max {
        return text;
    }
    let mut out: String = text.chars().take(max.saturating_sub(1)).collect();
    out.push('…');
    out
}

fn setting(store: &ProductionStore, key: &str) -> Option<String> {
    store
        .get_setting(key)
        .ok()
        .flatten()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

fn env(key: &str) -> Option<String> {
    std::env::var(key)
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

fn first_non_empty<const N: usize>(values: [Option<String>; N]) -> Option<String> {
    values
        .into_iter()
        .flatten()
        .find(|value| !value.trim().is_empty())
}

fn looks_like_ocr(model: &str) -> bool {
    let lower = model.to_ascii_lowercase();
    lower.contains("ocr") || lower.contains("paddleocr")
}

fn default_model_for(base_url: &str) -> Option<&'static str> {
    let lower = base_url.to_ascii_lowercase();
    if lower.contains("siliconflow.cn") {
        Some(DEFAULT_SILICONFLOW_JUDGE)
    } else if lower.contains("dashscope") {
        Some("qwen-vl-max")
    } else if lower.contains("openai.com") {
        Some("gpt-4.1-mini")
    } else {
        None
    }
}

fn infer_provider(base_url: &str) -> String {
    let lower = base_url.to_ascii_lowercase();
    if lower.contains("siliconflow.cn") {
        "siliconflow".into()
    } else if lower.contains("openrouter.ai") {
        "openrouter".into()
    } else if lower.contains("dashscope") {
        "dashscope".into()
    } else if lower.contains("openai.com") {
        "openai".into()
    } else {
        "custom".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::production::visual::{VisualItem, VisualPlan, VisualSpec};

    #[test]
    fn parses_scores_and_clamps_them() {
        let raw = r###"```json
{"overall":4.4,"verdict":"keep","scores":{"hierarchy":4,"breathing":5,"focus":4,"density":3,"fidelity":5,"polish":4},"summary":"层级清楚","issues":[],"fix":""}
```"###;
        let judgement = parse_judgement(raw, 0).unwrap();
        assert_eq!(judgement.verdict, "keep");
        assert_eq!(judgement.scores.breathing, 5.0);
        assert!((judgement.overall - 4.4).abs() < 1e-9);
        assert!(!needs_revision(&judgement));
    }

    #[test]
    fn computes_overall_from_scores_when_missing() {
        let raw = r#"{"scores":{"hierarchy":4,"breathing":4,"focus":4,"density":4,"fidelity":4,"polish":4},"summary":"ok"}"#;
        let judgement = parse_judgement(raw, 1).unwrap();
        assert!((judgement.overall - 4.0).abs() < 1e-9);
        assert_eq!(judgement.verdict, "keep");
    }

    #[test]
    fn review_score_prioritizes_the_weakest_visual() {
        let report = |scores: &[f64]| JudgeReport {
            judgements: scores
                .iter()
                .enumerate()
                .map(|(index, overall)| VisualJudgement {
                    index,
                    overall: *overall,
                    ..VisualJudgement::default()
                })
                .collect(),
            ..JudgeReport::default()
        };

        assert_eq!(review_score(&JudgeReport::default()), 0.0);
        let steady = review_score(&report(&[4.0, 4.0]));
        let uneven = review_score(&report(&[3.6, 4.8]));
        assert!(steady > uneven);
        assert!(review_score(&report(&[4.0, 4.5])) > steady);
    }

    #[test]
    fn review_regression_uses_the_plan_score_not_the_round() {
        assert!(review_regressed(404.0, Some(390.0)));
        assert!(!review_regressed(404.0, Some(404.0)));
        assert!(!review_regressed(404.0, Some(404.0 + 1e-10)));
        assert!(review_regressed(404.0, None));
    }

    #[test]
    fn revision_decisions_are_conservative() {
        let mut judgement = VisualJudgement {
            index: 0,
            overall: 4.1,
            verdict: "keep".into(),
            scores: VisualScores {
                hierarchy: 4.0,
                breathing: 4.0,
                focus: 4.0,
                density: 4.0,
                fidelity: 5.0,
                polish: 4.0,
            },
            ..VisualJudgement::default()
        };
        assert!(!needs_revision(&judgement));
        judgement.scores.fidelity = 3.2;
        assert!(needs_revision(&judgement));
        assert!(!final_keep(&judgement));
        judgement.scores.fidelity = 4.5;
        judgement.overall = 3.6;
        judgement.verdict = "revise".into();
        assert!(!final_keep(&judgement));
        judgement.overall = 2.4;
        assert!(must_drop(&judgement));
        assert!(!final_keep(&judgement));
    }

    #[test]
    fn rejects_ocr_models_as_default_reviewers() {
        assert!(looks_like_ocr("deepseek-ai/DeepSeek-OCR"));
        assert!(!looks_like_ocr("Qwen/Qwen3-VL-32B-Instruct"));
        assert_eq!(
            default_model_for("https://api.siliconflow.cn/v1"),
            Some(DEFAULT_SILICONFLOW_JUDGE)
        );
    }

    #[test]
    fn unreviewed_visual_cannot_pass_silently() {
        let judgement = unreviewed(0, "截图不完整");
        assert_eq!(judgement.verdict, "drop");
        assert!(must_drop(&judgement));
        assert!(!final_keep(&judgement));
    }

    /// Real endpoint check. Run with:
    /// `YEBIAN_VISUAL_TEST_API_KEY=... cargo test --lib \
    ///  production::visual_judge::tests::live_reviews_real_screenshot -- --ignored --nocapture`
    #[tokio::test]
    #[ignore = "requires a real OpenAI-compatible vision endpoint"]
    async fn live_reviews_real_screenshot() {
        let api_key =
            std::env::var("YEBIAN_VISUAL_TEST_API_KEY").expect("set YEBIAN_VISUAL_TEST_API_KEY");
        let base_url = std::env::var("YEBIAN_VISUAL_TEST_BASE_URL")
            .unwrap_or_else(|_| "https://api.siliconflow.cn/v1".into());
        let model = std::env::var("YEBIAN_VISUAL_TEST_MODEL")
            .unwrap_or_else(|_| DEFAULT_SILICONFLOW_JUDGE.into());
        let spec = VisualSpec {
            kind: "timeline".into(),
            eyebrow: "时间线 · TIMELINE".into(),
            title: "科举不是被一场争论废掉的，而是被三个压力同时压垮".into(),
            subtitle: "从制度合法性到人才供给，再到财政能力，三条线在 1905 年交汇。".into(),
            note: "读法：三个节点不是单因果链，而是压力叠加后的制度切换。".into(),
            items: vec![
                VisualItem {
                    label: "1901".into(),
                    title: "新政重启".into(),
                    body: "清廷把改革重新摆上桌面，但科举仍是选官主轴。".into(),
                    meta: "制度惯性".into(),
                    ..VisualItem::default()
                },
                VisualItem {
                    label: "1903".into(),
                    title: "学堂与科举并行".into(),
                    body: "新式学堂需要出路，旧功名又占着名额。".into(),
                    emphasis: true,
                    ..VisualItem::default()
                },
                VisualItem {
                    label: "1905".into(),
                    title: "科举停废".into(),
                    body: "不是单因素获胜，而是人才、财政与政治合法性同时要求换轨。".into(),
                    ..VisualItem::default()
                },
            ],
            ..VisualSpec::default()
        };
        let html = crate::production::visual_render::render_spec(&spec);
        let token = CancellationToken::new();
        let shots = visual_qa::capture(&[html.clone()], &[0], &token)
            .await
            .expect("capture three screenshots");
        assert_eq!(
            shots.len(),
            3,
            "expected desktop light, narrow light and narrow dark"
        );
        for shot in &shots {
            assert!(
                shot.png.len() > 1024,
                "screenshot {} is too small",
                shot.width
            );
        }
        let dir = std::env::temp_dir().join(format!(
            "yebian-visual-judge-{}",
            uuid::Uuid::new_v4().simple()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let store = ProductionStore::open(&dir.join("yebian.sqlite")).unwrap();
        let note = "# 标题\n\n## 一\n\n科举不是被一场争论废掉的，而是被三个压力同时压垮。";
        let plan = VisualPlan {
            visuals: vec![VisualPlacement {
                anchor: "## 一".into(),
                spec,
            }],
        };
        let config = JudgeConfig {
            provider: "siliconflow".into(),
            base_url,
            api_key,
            model,
        };
        let cost = CostModel {
            price: None,
            asr_price_per_minute: 0.0,
        };
        let mut usage = Usage::default();
        let review = review(
            &store,
            "live-judge",
            note,
            &plan,
            &[html],
            &[0],
            &config,
            &cost,
            &mut usage,
            &token,
            0,
            &|message| println!("{message}"),
        )
        .await
        .expect("vision review");
        assert_eq!(review.shots.len(), 3);
        assert_eq!(review.report.judgements.len(), 1);
        let judgement = &review.report.judgements[0];
        println!(
            "model={} overall={:.1} verdict={} scores={:?} issues={:?} fix={}",
            review.report.model,
            judgement.overall,
            judgement.verdict,
            judgement.scores,
            judgement.issues,
            judgement.fix
        );
        println!(
            "usage prompt={} completion={} cost={:.6}",
            usage.prompt_tokens, usage.completion_tokens, usage.estimated_cost
        );
        assert!(judgement.overall > 0.0);
        let _ = std::fs::remove_dir_all(dir);
    }
}
