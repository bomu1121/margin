//! Structured visual planning for generated notes.
//!
//! The old path asked one model to write raw HTML inside the note. That made
//! every image a one-shot, unreviewed CSS experiment. This module separates
//! the concerns:
//!
//! 1. a visual director reads the finished note and picks 0-3 structures;
//! 2. it emits a small JSON spec (timeline/compare/process/...), not HTML;
//! 3. the deterministic renderer owns the layout and typography;
//! 4. Edge measures the result at 1120/575/350px in light/dark;
//! 5. failed specs are sent back for a bounded repair, then dropped if needed.
//!
//! The note remains a Markdown file: rendered blocks are ordinary ```html
//! fences so the existing reader, FTS extraction and export path keep working.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio_util::sync::CancellationToken;

use super::Usage;
use super::checkpoint::{self, CostModel};
use super::clients::AiConfig;
use super::store::ProductionStore;
use super::visual_judge::{self, JudgeReport, VisualJudgement};
use super::visual_qa::{self, VisualCheck};

const MAX_REPAIR_ROUNDS: usize = 2;
const MAX_JUDGE_ROUNDS: usize = 2;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct VisualItem {
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub body: String,
    /// Numeric value for bars; metrics may also put a display string here.
    #[serde(default)]
    pub value: Value,
    /// Exact display text, e.g. `42%` or `¥0.08`.
    #[serde(default)]
    pub display: String,
    #[serde(default)]
    pub tone: String,
    #[serde(default)]
    pub meta: String,
    #[serde(default)]
    pub emphasis: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct VisualColumn {
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub body: String,
    #[serde(default)]
    pub tone: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct VisualRow {
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub values: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct VisualSpec {
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub eyebrow: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub subtitle: String,
    #[serde(default)]
    pub tone: String,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub unit: String,
    #[serde(default)]
    pub items: Vec<VisualItem>,
    #[serde(default)]
    pub columns: Vec<VisualColumn>,
    #[serde(default)]
    pub rows: Vec<VisualRow>,
    #[serde(default)]
    pub quote: String,
    #[serde(default)]
    pub attribution: String,
    #[serde(default)]
    pub x_axis: String,
    #[serde(default)]
    pub y_axis: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct VisualPlacement {
    #[serde(default)]
    pub anchor: String,
    #[serde(default)]
    pub spec: VisualSpec,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct VisualPlan {
    #[serde(default)]
    pub visuals: Vec<VisualPlacement>,
}

pub struct VisualOutcome {
    pub body: String,
    pub plan: VisualPlan,
    pub checks: Vec<VisualCheck>,
    pub render_html: String,
    pub judge: Option<JudgeReport>,
    pub skipped_reason: String,
    pub warning: String,
    /// Non-empty when a visual Skill (rather than the legacy editorial
    /// director) produced this outcome. Kept separate from `plan` so a Skill
    /// can return free HTML/SVG/bitmap assets without being forced into the
    /// eight structured VisualSpec kinds.
    pub skill_id: String,
    /// Serializable diagnostics/plan for a Skill run. Pipeline writes this as
    /// `plan.json`; `render.html`, `qa.json` and `judge.json` stay identical.
    pub skill_report: Option<Value>,
}

impl VisualOutcome {
    pub(crate) fn skipped(note: &str, reason: &str) -> Self {
        Self {
            body: note.to_string(),
            plan: VisualPlan::default(),
            checks: Vec::new(),
            render_html: String::new(),
            judge: None,
            skipped_reason: reason.to_string(),
            warning: String::new(),
            skill_id: String::new(),
            skill_report: None,
        }
    }
}

/// Plan and render visuals for one finished note. This function never makes
/// the note fail: the caller logs an error and keeps the prose if the director
/// or renderer is unavailable.
pub async fn apply(
    store: &ProductionStore,
    job_id: &str,
    cache_dir: &Path,
    note: &str,
    brief: &str,
    ai: &AiConfig,
    usage: &mut Usage,
    cost: &CostModel,
    token: &CancellationToken,
    log: &(dyn Fn(&str) + Sync),
) -> Result<VisualOutcome, String> {
    let cleaned = strip_legacy_visuals(note);
    let cjk = cleaned.chars().filter(|ch| is_cjk(*ch)).count();
    if cjk < 240 {
        return Ok(VisualOutcome::skipped(
            &cleaned,
            "正文太短，没有足够结构可画",
        ));
    }

    let max_visuals = if cjk < 900 {
        1
    } else if cjk < 2200 {
        2
    } else {
        3
    };
    let system = director_system();
    let user = director_user(&cleaned, brief, max_visuals);
    log(&format!("视觉导演：分析正文，最多 {max_visuals} 张图"));
    let first = checkpoint::cached_chat(
        store,
        job_id,
        "visual",
        "visual:plan",
        system,
        &user,
        ai,
        usage,
        cost,
        token,
    )
    .await?;
    let mut plan = match parse_plan(&first.content) {
        Ok(plan) => plan,
        Err(error) => {
            log(&format!("视觉导演输出不是合法 JSON：{error}；重试一次"));
            let retry_user = format!(
                "{user}\n\n上一次输出无法解析为 JSON（{error}）。请严格只输出一个合法 JSON 对象，不要 Markdown、不要解释。"
            );
            let retry = checkpoint::cached_chat(
                store,
                job_id,
                "visual",
                "visual:plan:json-retry",
                system,
                &retry_user,
                ai,
                usage,
                cost,
                token,
            )
            .await?;
            parse_plan(&retry.content)
                .map_err(|error| format!("视觉导演 JSON 仍无法解析：{error}"))?
        }
    };
    let mut warning = String::new();
    normalize_plan(&mut plan);
    let dropped_anchors = prune_unplaceable(&mut plan, &cleaned);
    let dropped_occurrence = filter_plan_occurrence(&mut plan, &cleaned);
    plan.visuals.truncate(max_visuals);
    if append_anchor_warning(&mut warning, &dropped_anchors) {
        log(&warning);
    }
    if append_occurrence_warning(&mut warning, &dropped_occurrence) {
        log(&warning);
    }
    if plan.visuals.is_empty() {
        let reason = if dropped_anchors.is_empty() && dropped_occurrence.is_empty() {
            "视觉导演判断这篇笔记不需要图"
        } else {
            "视觉方案锚点或位置不合格，已跳过"
        };
        return Ok(VisualOutcome::skipped(&cleaned, reason));
    }
    log(&format!("视觉导演：计划 {} 张图", plan.visuals.len()));

    let mut rendered = render_plan(&plan);
    let mut checks = Vec::new();
    match visual_qa::measure(&rendered, token).await {
        Ok(value) => checks = value,
        Err(error) => {
            warning = error.clone();
            log(&format!("真实渲染验收不可用：{error}"));
        }
    }

    for round in 0..MAX_REPAIR_ROUNDS {
        let failed = failed_indices(&checks);
        if failed.is_empty() {
            break;
        }
        log(&format!(
            "视觉验收未通过：{} 张图需要修正（第 {} 轮）",
            failed.len(),
            round + 1
        ));
        let repair = repair_user(&cleaned, &plan, &checks, &failed);
        let repaired = checkpoint::cached_chat(
            store,
            job_id,
            "visual",
            &format!("visual:repair:{round}"),
            repair_system(),
            &repair,
            ai,
            usage,
            cost,
            token,
        )
        .await?;
        let mut next = parse_plan(&repaired.content)
            .map_err(|error| format!("视觉修正 JSON 无法解析：{error}"))?;
        normalize_plan(&mut next);
        let dropped_anchors = prune_unplaceable(&mut next, &cleaned);
        if append_anchor_warning(&mut warning, &dropped_anchors) {
            log(&warning);
        }
        let dropped_occurrence = filter_plan_occurrence(&mut next, &cleaned);
        if append_occurrence_warning(&mut warning, &dropped_occurrence) {
            log(&warning);
        }
        next.visuals.truncate(max_visuals);
        if next.visuals.is_empty() {
            break;
        }
        plan = next;
        rendered = render_plan(&plan);
        checks = visual_qa::measure(&rendered, token)
            .await
            .unwrap_or_default();
    }

    let mut judge_report: Option<JudgeReport> = None;
    let mut judge_warning = String::new();
    let mut judge_rounds = 0usize;
    let mut best_review: Option<(f64, VisualPlan, Vec<String>, Vec<VisualCheck>, JudgeReport)> =
        None;
    match visual_judge::configure(store, cache_dir).await {
        Ok((config, judge_cost)) => {
            log(&format!("审美评审：{}", config.model));
            for round in 0..MAX_JUDGE_ROUNDS {
                judge_rounds = round + 1;
                let indices = passed_indices(&plan, &checks);
                if indices.is_empty() {
                    break;
                }
                judge_report = None;
                let review = match visual_judge::review(
                    store,
                    job_id,
                    &cleaned,
                    &plan,
                    &rendered,
                    &indices,
                    &config,
                    &judge_cost,
                    usage,
                    token,
                    round,
                    log,
                )
                .await
                {
                    Ok(value) => value,
                    Err(error) => {
                        judge_warning = format!("审美评审不可用：{error}");
                        log(&judge_warning);
                        break;
                    }
                };
                let failed: Vec<usize> = review
                    .report
                    .judgements
                    .iter()
                    .filter(|judgement| visual_judge::needs_revision(judgement))
                    .map(|judgement| judgement.index)
                    .collect();
                let shots = review.shots;
                judge_report = Some(review.report);
                let score = visual_judge::review_score(
                    judge_report.as_ref().expect("judge report just set"),
                );
                if best_review
                    .as_ref()
                    .map(|(best, ..)| score > *best + 1e-9)
                    .unwrap_or(true)
                {
                    best_review = Some((
                        score,
                        plan.clone(),
                        rendered.clone(),
                        checks.clone(),
                        judge_report.clone().expect("judge report just set"),
                    ));
                }
                if failed.is_empty() {
                    break;
                }
                if round + 1 >= MAX_JUDGE_ROUNDS {
                    break;
                }
                let report = judge_report.as_ref().expect("judge report just set");
                log(&format!(
                    "审美评审要求重排：{} 张图（第 {} 轮）",
                    failed.len(),
                    round + 1
                ));
                let revised = match visual_judge::propose_revision(
                    store,
                    job_id,
                    &cleaned,
                    &plan,
                    &report.judgements,
                    &shots,
                    &config,
                    &judge_cost,
                    usage,
                    token,
                    round,
                )
                .await
                {
                    Ok(value) => value,
                    Err(error) => {
                        judge_warning = format!("审美修图未完成：{error}");
                        log(&judge_warning);
                        break;
                    }
                };
                let mut next = match parse_plan(&revised) {
                    Ok(value) => value,
                    Err(error) => {
                        judge_warning = format!("审美修图 JSON 无法解析：{error}");
                        log(&judge_warning);
                        break;
                    }
                };
                normalize_plan(&mut next);
                let dropped_anchors = prune_unplaceable(&mut next, &cleaned);
                if append_anchor_warning(&mut warning, &dropped_anchors) {
                    log(&warning);
                }
                let dropped_occurrence = filter_plan_occurrence(&mut next, &cleaned);
                if append_occurrence_warning(&mut warning, &dropped_occurrence) {
                    log(&warning);
                }
                next.visuals.truncate(max_visuals);
                if next.visuals.is_empty() {
                    break;
                }
                plan = next;
                rendered = render_plan(&plan);
                match visual_qa::measure(&rendered, token).await {
                    Ok(value) => checks = value,
                    Err(error) => {
                        judge_warning = format!("审美修图后真实渲染验收不可用：{error}");
                        log(&judge_warning);
                        // The plan changed after the last review, so the old
                        // judgement no longer describes these blocks.
                        checks = Vec::new();
                        judge_report = None;
                        break;
                    }
                }
            }
            let current_score = judge_report.as_ref().map(visual_judge::review_score);
            if let Some((best_score, best_plan, best_rendered, best_checks, best_report)) =
                best_review.take()
            {
                if visual_judge::review_regressed(best_score, current_score) {
                    if current_score.is_some() {
                        log("审美重排得分下降，回滚到上一轮方案");
                    } else {
                        log("审美重排后失去评审结论，回滚到上一轮方案");
                    }
                    plan = best_plan;
                    rendered = best_rendered;
                    checks = best_checks;
                    judge_report = Some(best_report);
                }
            }
        }
        Err(error) => {
            judge_warning = format!("审美评审未启用：{error}");
            log(&judge_warning);
        }
    }

    let geometry_failed = failed_indices(&checks);
    let judged: BTreeMap<usize, &VisualJudgement> = judge_report
        .as_ref()
        .map(|report| {
            report
                .judgements
                .iter()
                .map(|judgement| (judgement.index, judgement))
                .collect()
        })
        .unwrap_or_default();
    let mut dropped = Vec::new();
    let mut unreviewed: Vec<usize> = Vec::new();
    let mut keep_set = BTreeSet::new();
    for index in 0..plan.visuals.len() {
        if geometry_failed.contains(&index) {
            dropped.push(index);
            continue;
        }
        match judged.get(&index) {
            Some(judgement) => {
                if !visual_judge::final_keep(judgement) {
                    dropped.push(index);
                    continue;
                }
            }
            None if judge_report.is_some() => unreviewed.push(index),
            None => {}
        }
        keep_set.insert(index);
    }
    if !unreviewed.is_empty() {
        let message = format!(
            "审美评审缺少 {} 张图的结论，按几何验收结果保留",
            unreviewed.len()
        );
        log(&message);
        if !judge_warning.is_empty() {
            judge_warning.push_str("；");
        }
        judge_warning.push_str(&message);
    }
    if let Some(report) = &mut judge_report {
        report.dropped = dropped.clone();
        report.round = judge_rounds.max(report.round);
        report.warning = judge_warning.clone();
    }
    if !judge_warning.is_empty() {
        if !warning.is_empty() {
            warning.push_str("；");
        }
        warning.push_str(&judge_warning);
    }
    let checks: Vec<VisualCheck> = checks
        .into_iter()
        .filter(|check| keep_set.contains(&check.index))
        .collect();
    let mut kept: Vec<VisualPlacement> = Vec::new();
    let mut kept_html: Vec<String> = Vec::new();
    for (index, (placement, html)) in plan.visuals.iter().zip(rendered.iter()).enumerate() {
        if !keep_set.contains(&index) {
            continue;
        }
        kept.push(placement.clone());
        kept_html.push(html.clone());
    }
    if kept.is_empty() {
        #[cfg(test)]
        if let Ok(out_dir) = std::env::var("YEBIAN_VISUAL_TEST_OUT") {
            let out_dir = std::path::PathBuf::from(out_dir);
            let _ = std::fs::create_dir_all(&out_dir);
            let _ = std::fs::write(
                out_dir.join("attempt-plan.json"),
                serde_json::to_string_pretty(&plan).unwrap_or_default(),
            );
            let _ = std::fs::write(out_dir.join("attempt-render.html"), rendered.join("\n"));
            if let Some(report) = &judge_report {
                let _ = std::fs::write(
                    out_dir.join("attempt-judge.json"),
                    serde_json::to_string_pretty(report).unwrap_or_default(),
                );
            }
            let indices: Vec<usize> = (0..rendered.len()).collect();
            if let Ok(shots) = visual_qa::capture(&rendered, &indices, token).await {
                for shot in shots {
                    let name = format!(
                        "attempt-{}-{}-{}.png",
                        shot.index + 1,
                        shot.width,
                        shot.mode
                    );
                    let _ = std::fs::write(out_dir.join(name), &shot.png);
                }
            }
        }
        return Ok(VisualOutcome::skipped(
            &cleaned,
            if judge_report.is_some() {
                "视觉块未通过审美与渲染验收，保留正文"
            } else {
                "视觉块未通过真实渲染验收，保留正文"
            },
        ));
    }
    let plan = VisualPlan {
        visuals: kept.clone(),
    };
    let body = insert_visuals(&cleaned, &kept, &kept_html);
    Ok(VisualOutcome {
        body,
        plan: plan.clone(),
        checks,
        render_html: kept_html.join("\n"),
        judge: judge_report,
        skipped_reason: String::new(),
        warning,
        skill_id: String::new(),
        skill_report: None,
    })
}

fn director_system() -> &'static str {
    r###"你是《文溯》的视觉编辑。任务不是写 HTML，而是为已经写好的中文笔记设计少量真正有帮助的图。

只输出 JSON，不要 Markdown，不要解释。格式：
{"visuals":[{"anchor":"## 二级标题原文","spec":{"kind":"timeline","title":"...","items":[...]}}]}

判断标准：
- 只有正文里存在关系、顺序、对比、层级、分类或量化时出图；纯观点、抒情、重复正文不要出图。
- 每篇 1-3 张，短笔记 0-1 张；宁缺毋滥。
- 图必须能脱离正文独立读懂，但不能引入正文没有的事实、数字、引语或因果。
- 一张图只表达一个结构，不要把时间线、对照和指标混在一起。
- anchor 必须逐字复制正文里的一个二级标题（含 ##）或一个完整段落。优先用二级标题，表示插在该节末尾。
- anchor 必须是这张图所解释的论点所在小节，不要因为标题在文中出现过就复用它。图跨多个小节时，选论点真正落点的那一节；同一小节只放一张图。不要拿代码块里的标题当 anchor。
- 文章有 4 个及以上小节时，两张图至少隔一个小节，不要把视觉块连续堆在相邻小节；优先让图分散在文章前后段。
- 优先使用不同图型；相邻位置不要连续放同一种图型，`layers` / `compare` 尤其不要连排。
- 不要给“相关笔记”“延伸阅读”“参考”“速查”这类工具小节配图。

可用图型：
1 timeline：时间/阶段变化。字段 title、subtitle?、eyebrow?、tone?、items[{label:时间,title,body,tone?,emphasis?}]、note?
2 compare：2-3 个方案/立场/时期/阵容对照。字段 title、subtitle?、columns[{label,title,body,tone}]、rows[{label,values:[...]}]、note?
3 process：3-6 步流程/因果链。字段 title、subtitle?、items[{label:步骤号,title,body,emphasis?}]、note?
4 layers：2-5 层结构/技术栈/制度层级。字段 title、subtitle?、items[{label:层名,title,body,emphasis?}]、note?
5 matrix：2x2 分类/优先级。字段 title、xAxis、yAxis、items 必须正好 4 个[{label,title,body,tone}]、note?
6 bars：2-6 个可独立比较对象的量值排名/占比。字段 title、subtitle?、items[{label,value:数字,display:"42%",body?}]、note?
7 metrics：2-4 个关键数字。字段 title、subtitle?、items[{value:"¥0.08",label,title?,body?}]、note?
8 quote：一句正文里的核心判断或原话。字段 title、quote、attribution?、subtitle?、note?

字段限制：title ≤ 34 字；subtitle ≤ 42 字；body ≤ 72 字；timeline/process/layers 每项 body ≤ 64 字；compare 每列 body ≤ 44 字，rows 每格 ≤ 18 字（名单型最多 36 字，用「、」分隔 2-6 个短名）；matrix 每格 body ≤ 44 字；quote ≤ 100 字。tone 只能是 blue/gold/green/red/ink。每张图最多 1 个 emphasis:true，标出最关键节点；没有就不写。

写法要求：
- title 写一句能独立成立的判断，不写“XX 对比 / XX 时间线”这种栏目名；subtitle 只补一句口径、范围或边界，不写第二层论证；note 写读法、来源或提醒，不要复述标题。
- timeline / process / layers 的 label 只放时间、序号或层名；title 放结论；body 放解释；meta 只放一个短标签。
- compare 的 columns.label 是对象名，columns.title 是它的核心特征；rows 只放可横向比较的短维度，不要把整段话塞进单元格。两队/两套阵容对照时，columns 放队伍，rows 放君主、文臣、武将等角色，每格用「、」列名字；不要把同一支队伍的角色人数拆成条形图。
- bars 的 label 是对象名，value 是唯一数值，display 是界面展示文本；body 只写解释，禁止重复 display、value 或单位。条形图只能放同一量纲、同一单位、可直接比较的 2–6 项；不要把数量、百分比、比率混在同一张图里，单位不同就改用 metrics 或拆图。条形图的每一项必须是可独立比较的对象，不要用 bars 画同一整体内部的构成（例如 6 武将 / 3 文臣 / 1 君主）；构成不是排名。
- metrics 的 value 是唯一数字，可以带单位（如 33%、327亿欧元）；label 只放单位（如 %、亿欧元）或极短标签，不要写解释性短语；title 写这个数字指什么（如 2025年全球净销售额），body 是解释。不要让 body 重复 value，也不要让 label 与 title 同义重复。

不要输出 HTML、CSS、SVG 或 Markdown 代码围栏。"###
}

fn repair_system() -> &'static str {
    r###"你是《文溯》的视觉编辑，正在修正真实浏览器验收不合格的图。

只输出修正后的完整 JSON 方案，格式仍为 {"visuals":[...]}，不要 Markdown、不要解释。
要求：
- 保留验收通过的图；不合格的图可以缩短文字、减少节点、换更合适的图型或删除。
- 不要增加图的总数；不要引入正文没有的事实、数字或引语。
- 保留通过图的 anchor 原文；不要为了修版面把图挪到无关小节。
- 每张图只表达一个结构；每张图最多 1 个 emphasis:true。
- 修正时保持字段分工：bars 的 body 不重复数值，metrics 的 body 不重复 value；title 写判断，不写栏目名。bars 混了量纲就删掉不可比的项，或换成 metrics，不能硬画在同一根轴上。
- 字段限制与上一次相同；宁可删掉一张图，也不要输出会溢出的版面。"###
}

fn director_user(note: &str, brief: &str, max_visuals: usize) -> String {
    let brief = if brief.trim().is_empty() {
        "无"
    } else {
        brief.trim()
    };
    format!(
        "用户写作要求（可为空）：\n{brief}\n\n最多出 {max_visuals} 张图。\n\n笔记正文：\n{note}"
    )
}

fn repair_user(
    note: &str,
    plan: &VisualPlan,
    checks: &[VisualCheck],
    failed: &BTreeSet<usize>,
) -> String {
    let diagnostics: Vec<String> = checks
        .iter()
        .filter(|check| failed.contains(&check.index))
        .map(|check| {
            let errors = check.errors.join("；");
            let warnings = check.warnings.join("；");
            format!(
                "第 {} 张，{}：{}{}{}",
                check.index + 1,
                check.label(),
                if errors.is_empty() {
                    "未记录错误"
                } else {
                    &errors
                },
                if warnings.is_empty() {
                    ""
                } else {
                    "；提示："
                },
                warnings
            )
        })
        .collect();
    let current = serde_json::to_string_pretty(&plan.visuals).unwrap_or_default();
    format!(
        "以下视觉块在真实浏览器中不合格：\n{}\n\n当前方案：\n{}\n\n笔记正文：\n{}",
        diagnostics.join("\n"),
        current,
        note
    )
}

fn parse_plan(content: &str) -> Result<VisualPlan, String> {
    let json = extract_json(content)?;
    let value: Value =
        serde_json::from_str(&json).map_err(|error| format!("JSON 解析失败：{error}"))?;
    let items = if let Some(items) = value.get("visuals").and_then(Value::as_array) {
        items.clone()
    } else if let Some(items) = value.as_array() {
        items.clone()
    } else if value.is_object() {
        vec![value]
    } else {
        return Err("视觉方案必须是对象或数组".into());
    };
    let mut visuals = Vec::new();
    let mut errors = Vec::new();
    for item in items {
        let anchor = item
            .get("anchor")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .trim()
            .to_string();
        let spec_value = item.get("spec").cloned().unwrap_or_else(|| item.clone());
        match serde_json::from_value::<VisualSpec>(spec_value) {
            Ok(spec) => {
                if let Some(spec) = normalize_spec(spec) {
                    visuals.push(VisualPlacement { anchor, spec });
                }
            }
            Err(error) => errors.push(error.to_string()),
        }
    }
    if visuals.is_empty() && !errors.is_empty() {
        return Err(format!("没有可解析的视觉规格：{}", errors.join("；")));
    }
    Ok(VisualPlan { visuals })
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

fn normalize_plan(plan: &mut VisualPlan) {
    let mut visuals = Vec::new();
    for placement in plan.visuals.drain(..) {
        if let Some(spec) = normalize_spec(placement.spec) {
            visuals.push(VisualPlacement {
                anchor: placement.anchor.trim().to_string(),
                spec,
            });
        }
    }
    plan.visuals = visuals;
}

fn normalize_spec(mut spec: VisualSpec) -> Option<VisualSpec> {
    let kind = canonical_kind(&spec.kind)?;
    spec.kind = kind.to_string();
    spec.eyebrow = clean_eyebrow(&spec.eyebrow, kind);
    spec.title = clip_plain(&spec.title, 42);
    spec.subtitle = clip_plain(&spec.subtitle, 72);
    spec.note = clip_plain(&spec.note, 140);
    spec.tone = normalize_tone(&spec.tone);
    spec.unit = plain_text(&spec.unit);
    for item in &mut spec.items {
        item.label = clip_plain(&item.label, 24);
        item.title = clip_plain(&item.title, 32);
        item.body = clip_plain(&item.body, 90);
        item.display = clip_plain(&item.display, 18);
        item.meta = clip_plain(&item.meta, 48);
        item.tone = normalize_tone(&item.tone);
    }
    for column in &mut spec.columns {
        column.label = clip_plain(&column.label, 18);
        column.title = clip_plain(&column.title, 26);
        column.body = clip_plain(&column.body, 52);
        column.tone = normalize_tone(&column.tone);
    }
    for row in &mut spec.rows {
        row.label = clip_plain(&row.label, 14);
        for value in &mut row.values {
            *value = clip_plain(value, 42);
        }
    }
    spec.quote = clip_plain(&spec.quote, 140);
    spec.attribution = clip_plain(&spec.attribution, 36);
    spec.x_axis = clip_plain(&spec.x_axis, 18);
    spec.y_axis = clip_plain(&spec.y_axis, 18);

    if kind == "bars" {
        let mut families: BTreeMap<String, Vec<usize>> = BTreeMap::new();
        for (index, item) in spec.items.iter().enumerate() {
            if let Some(value) = bar_value(item, &spec.unit) {
                families.entry(value.family).or_default().push(index);
            }
        }
        if families.len() > 1 {
            let keep = families
                .values()
                .max_by_key(|indices| indices.len())
                .cloned()
                .unwrap_or_default();
            let keep: BTreeSet<usize> = keep.into_iter().collect();
            let mut index = 0;
            spec.items.retain(|_| {
                let retain = keep.contains(&index);
                index += 1;
                retain
            });
        }
    }

    if kind == "bars" || kind == "metrics" {
        for item in &mut spec.items {
            let value_text = match &item.value {
                Value::String(text) => text.trim().to_string(),
                Value::Number(number) => number.to_string(),
                _ => String::new(),
            };
            let value_text = compact_text(&value_text);
            let display = compact_text(&item.display);
            let body = compact_text(&item.body);
            let repeats_value = !body.is_empty()
                && ((!display.is_empty() && body == display)
                    || (!value_text.is_empty() && body == value_text));
            if repeats_value {
                item.body.clear();
            }
            if item.body.trim().is_empty() && !item.label.trim().is_empty() {
                let title = compact_text(&item.title);
                if !title.is_empty()
                    && title != compact_text(&item.label)
                    && title != display
                    && title != value_text
                {
                    item.body = item.title.clone();
                }
            }
        }
    }

    match kind {
        "timeline" | "process" | "layers" => {
            if spec.items.len() < 2 {
                return None;
            }
            spec.items.truncate(6);
        }
        "compare" => {
            spec.columns.retain(|column| {
                !(column.label.trim().is_empty()
                    && column.title.trim().is_empty()
                    && column.body.trim().is_empty())
            });
            if spec.columns.len() < 2 && !spec.items.is_empty() {
                let candidate: Vec<VisualColumn> = spec
                    .items
                    .iter()
                    .filter(|item| {
                        !item.label.trim().is_empty()
                            && (!item.title.trim().is_empty() || !item.body.trim().is_empty())
                    })
                    .map(|item| VisualColumn {
                        label: item.label.clone(),
                        title: item.title.clone(),
                        body: item.body.clone(),
                        tone: item.tone.clone(),
                    })
                    .collect();
                let labels: BTreeSet<&str> = candidate
                    .iter()
                    .map(|column| column.label.as_str())
                    .collect();
                if candidate.len() >= 2 && labels.len() == candidate.len() {
                    spec.columns = candidate;
                }
            }
            if spec.columns.len() < 2 {
                return None;
            }
            if spec.rows.is_empty()
                && spec
                    .columns
                    .iter()
                    .all(|column| column.title.trim().is_empty() && column.body.trim().is_empty())
            {
                return None;
            }
            spec.columns.truncate(3);
            spec.rows.truncate(6);
            for row in &mut spec.rows {
                row.values.truncate(spec.columns.len());
                while row.values.len() < spec.columns.len() {
                    row.values.push(String::new());
                }
            }
        }
        "matrix" => {
            if spec.items.len() < 4 {
                return None;
            }
            spec.items.truncate(4);
        }
        "bars" => {
            spec.items.retain(|item| numeric_value(item).is_some());
            if spec.items.len() < 2 {
                return None;
            }
            spec.items.truncate(6);
        }
        "metrics" => {
            spec.items
                .retain(|item| !item_value_text(item).trim().is_empty());
            if spec.items.len() < 2 {
                return None;
            }
            spec.items.truncate(4);
        }
        "quote" => {
            if spec.quote.is_empty() {
                return None;
            }
        }
        _ => return None,
    }
    Some(spec)
}

fn canonical_kind(value: &str) -> Option<&'static str> {
    let value = plain_text(value).to_ascii_lowercase();
    Some(match value.as_str() {
        "timeline" | "time" | "时间线" | "时间轴" | "阶段" => "timeline",
        "compare" | "comparison" | "对照" | "对比" | "比较" => "compare",
        "process" | "flow" | "流程" | "步骤" | "因果链" => "process",
        "layers" | "layer" | "层级" | "分层" | "技术栈" => "layers",
        "matrix" | "quadrant" | "矩阵" | "四象限" => "matrix",
        "bars" | "bar" | "ranking" | "排名" | "条形图" | "占比" => "bars",
        "metrics" | "metric" | "kpi" | "指标" | "数字" => "metrics",
        "quote" | "pullquote" | "引语" | "金句" | "引用" => "quote",
        _ => return None,
    })
}

fn default_eyebrow(kind: &str) -> &'static str {
    match kind {
        "timeline" => "时间线",
        "compare" => "对照",
        "process" => "流程",
        "layers" => "层级",
        "matrix" => "矩阵",
        "bars" => "排名",
        "metrics" => "指标",
        "quote" => "引语",
        _ => "结构",
    }
}

fn clean_eyebrow(value: &str, kind: &str) -> String {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return default_eyebrow(kind).to_string();
    }
    let base = trimmed.split('·').next().unwrap_or(trimmed).trim();
    if base.is_empty() {
        clip_plain(trimmed, 28)
    } else {
        clip_plain(base, 28)
    }
}

fn normalize_tone(value: &str) -> String {
    let value = plain_text(value).to_ascii_lowercase();
    match value.as_str() {
        "gold" | "amber" | "yellow" | "金" | "黄" => "gold".into(),
        "green" | "绿" => "green".into(),
        "red" | "danger" | "红" => "red".into(),
        "ink" | "neutral" | "gray" | "grey" | "灰" => "ink".into(),
        _ => "blue".into(),
    }
}

fn failed_indices(checks: &[VisualCheck]) -> BTreeSet<usize> {
    checks
        .iter()
        .filter(|check| !check.pass())
        .map(|check| check.index)
        .collect()
}

fn passed_indices(plan: &VisualPlan, checks: &[VisualCheck]) -> Vec<usize> {
    let failed = failed_indices(checks);
    (0..plan.visuals.len())
        .filter(|index| !failed.contains(index))
        .collect()
}

fn render_plan(plan: &VisualPlan) -> Vec<String> {
    plan.visuals
        .iter()
        .enumerate()
        .map(|(index, placement)| super::visual_render::render_spec_at(&placement.spec, index + 1))
        .collect()
}

pub(crate) fn strip_legacy_visuals(note: &str) -> String {
    let lines: Vec<&str> = note.lines().collect();
    let mut out: Vec<&str> = Vec::new();
    let mut index = 0usize;
    while index < lines.len() {
        if lines[index].trim().eq_ignore_ascii_case("```html") {
            let mut end = index + 1;
            while end < lines.len() && lines[end].trim() != "```" {
                end += 1;
            }
            if end < lines.len() {
                let body = lines[index + 1..end].join("\n");
                if looks_like_visual_html(&body) {
                    while out
                        .last()
                        .map(|line| line.trim().is_empty())
                        .unwrap_or(false)
                    {
                        out.pop();
                    }
                    out.push("");
                    index = end + 1;
                    continue;
                }
            }
        }
        out.push(lines[index]);
        index += 1;
    }
    let mut text = out.join("\n");
    while text.contains("\n\n\n") {
        text = text.replace("\n\n\n", "\n\n");
    }
    text.trim().to_string()
}

pub(crate) fn looks_like_visual_html(body: &str) -> bool {
    // Only remove blocks carrying this app's visual signatures. A note about
    // HTML may legitimately contain a generic `<div>` example, and silently
    // deleting that would be data loss.
    let lower = body.to_ascii_lowercase();
    [
        "class=\"ybv",
        "class='ybv",
        "class=\"ybw",
        "class='ybw",
        "class=\"yb-visual",
        "class='yb-visual",
        "data-yebian-visual",
        ".ybv{",
        ".ybw{",
    ]
    .iter()
    .any(|needle| lower.contains(needle))
}

fn insert_visuals(note: &str, placements: &[VisualPlacement], rendered: &[String]) -> String {
    let claims = note.find("<!-- yebian-claims").unwrap_or(note.len());
    let mut inserts: Vec<(usize, usize, String)> = Vec::new();
    for (index, (placement, html)) in placements.iter().zip(rendered.iter()).enumerate() {
        // A missing anchor is a planner error, not permission to dump the
        // figure at the end of the note. Callers prune these first; keep this
        // guard for any other caller.
        let Some(offset) = find_anchor(note, &placement.anchor).map(|offset| offset.min(claims))
        else {
            continue;
        };
        inserts.push((offset, index, format!("```html\n{}\n```", html.trim())));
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

pub(crate) fn find_anchor(note: &str, anchor: &str) -> Option<usize> {
    let anchor = anchor.trim();
    if anchor.is_empty() {
        return None;
    }
    if anchor.starts_with('#') {
        return find_heading_end(note, anchor);
    }
    // The director sometimes drops the leading `##` but still copies the
    // heading verbatim. Treat an exact heading-text match as a section anchor
    // rather than a paragraph inside it.
    if let Some(offset) = find_heading_end(note, anchor) {
        return Some(offset);
    }
    let target = normalize_spaces(anchor);
    let mut offset = 0usize;
    let mut in_fence = false;
    let mut exact: Option<usize> = None;
    let mut loose: Option<usize> = None;
    for line in note.split_inclusive('\n') {
        let trimmed = line.trim();
        if trimmed.starts_with("```") {
            in_fence = !in_fence;
        }
        if !in_fence && !trimmed.is_empty() {
            let normalized = normalize_spaces(trimmed);
            let hit = if normalized == target {
                true
            } else if normalized.contains(&target) {
                true
            } else {
                false
            };
            if hit {
                let end = paragraph_end(note, offset + line.len());
                if normalized == target && exact.is_none() {
                    exact = Some(end);
                } else if loose.is_none() {
                    loose = Some(end);
                }
            }
        }
        offset += line.len();
    }
    exact.or(loose)
}

fn find_heading_end(note: &str, anchor: &str) -> Option<usize> {
    let target = normalize_spaces(anchor.trim_start_matches('#').trim());
    if target.is_empty() {
        return None;
    }
    let mut offset = 0usize;
    let mut in_fence = false;
    let mut section_level: Option<usize> = None;
    for line in note.split_inclusive('\n') {
        let trimmed = line.trim();
        if trimmed.starts_with("```") {
            in_fence = !in_fence;
            offset += line.len();
            continue;
        }
        if in_fence || !trimmed.starts_with('#') {
            offset += line.len();
            continue;
        }
        let level = trimmed.chars().take_while(|ch| *ch == '#').count();
        if let Some(found_level) = section_level {
            if level <= found_level {
                // Stop before the next same-or-higher heading. This also
                // fixes duplicate headings: the first match wins instead of
                // the last one silently swallowing the rest of the note.
                return Some(offset);
            }
        } else if normalize_spaces(trimmed.trim_start_matches('#').trim()) == target {
            section_level = Some(level);
        }
        offset += line.len();
    }
    section_level.map(|_| note.len())
}

fn prune_unplaceable(plan: &mut VisualPlan, note: &str) -> Vec<String> {
    let mut kept = Vec::new();
    let mut dropped = Vec::new();
    for placement in plan.visuals.drain(..) {
        if find_anchor(note, &placement.anchor).is_some() {
            kept.push(placement);
        } else {
            let label = if placement.anchor.trim().is_empty() {
                "空锚点".to_string()
            } else {
                clip_plain(&placement.anchor, 40)
            };
            dropped.push(label);
        }
    }
    plan.visuals = kept;
    dropped
}

fn append_anchor_warning(warning: &mut String, dropped: &[String]) -> bool {
    if dropped.is_empty() {
        return false;
    }
    let message = format!(
        "视觉锚点不在正文中，已跳过 {} 张：{}",
        dropped.len(),
        dropped.join("；")
    );
    if !warning.is_empty() {
        warning.push_str("；");
    }
    warning.push_str(&message);
    true
}

#[derive(Debug, Clone)]
struct SectionRef {
    heading: String,
    start: usize,
    content_index: Option<usize>,
}

#[derive(Debug, Clone)]
enum PlacementSection {
    Content(usize),
    Utility(String),
    Unsectioned,
}

const UTILITY_SECTIONS: &[&str] = &[
    "速览",
    "摘要",
    "核心结论",
    "速查",
    "相关笔记",
    "延伸阅读",
    "参考",
    "参考资料",
];

fn is_utility_section(heading: &str) -> bool {
    let trimmed = heading.trim().trim_end_matches(['：', ':']);
    UTILITY_SECTIONS.iter().any(|name| trimmed == *name)
}

fn collect_sections(note: &str) -> Vec<SectionRef> {
    let mut sections = Vec::new();
    let mut offset = 0usize;
    let mut in_fence = false;
    let mut content_index = 0usize;
    for line in note.split_inclusive('\n') {
        let trimmed = line.trim();
        if trimmed.starts_with("```") {
            in_fence = !in_fence;
            offset += line.len();
            continue;
        }
        if !in_fence {
            let hashes = trimmed.chars().take_while(|ch| *ch == '#').count();
            let separated = trimmed
                .as_bytes()
                .get(hashes)
                .map(|byte| byte.is_ascii_whitespace())
                .unwrap_or(false);
            if hashes == 2 && separated {
                let heading = trimmed[2..].trim().to_string();
                let utility = is_utility_section(&heading);
                let content_index = if utility {
                    None
                } else {
                    let index = content_index;
                    content_index += 1;
                    Some(index)
                };
                sections.push(SectionRef {
                    heading,
                    start: offset,
                    content_index,
                });
            }
        }
        offset += line.len();
    }
    sections
}

/// Locate the first Markdown heading that `find_anchor` would match for this
/// anchor text, returning its level and line offset.
fn find_heading_line(note: &str, anchor: &str) -> Option<(usize, usize)> {
    let target = normalize_spaces(anchor.trim_start_matches('#').trim());
    if target.is_empty() {
        return None;
    }
    let mut offset = 0usize;
    let mut in_fence = false;
    for line in note.split_inclusive('\n') {
        let trimmed = line.trim();
        if trimmed.starts_with("```") {
            in_fence = !in_fence;
            offset += line.len();
            continue;
        }
        if !in_fence && trimmed.starts_with('#') {
            let level = trimmed.chars().take_while(|ch| *ch == '#').count();
            let text = normalize_spaces(trimmed.trim_start_matches('#').trim());
            if text == target {
                return Some((level, offset));
            }
        }
        offset += line.len();
    }
    None
}

fn section_for_offset(sections: &[SectionRef], offset: usize) -> PlacementSection {
    match sections.iter().rev().find(|section| section.start < offset) {
        Some(section) => match section.content_index {
            Some(index) => PlacementSection::Content(index),
            None => PlacementSection::Utility(section.heading.clone()),
        },
        None => PlacementSection::Unsectioned,
    }
}

fn section_for_anchor(note: &str, sections: &[SectionRef], anchor: &str) -> PlacementSection {
    if let Some((level, start)) = find_heading_line(note, anchor) {
        if level == 2 {
            if let Some(section) = sections.iter().find(|section| section.start == start) {
                return match section.content_index {
                    Some(index) => PlacementSection::Content(index),
                    None => PlacementSection::Utility(section.heading.clone()),
                };
            }
        }
        return section_for_offset(sections, start + 1);
    }
    match find_anchor(note, anchor) {
        Some(offset) => section_for_offset(sections, offset),
        None => PlacementSection::Unsectioned,
    }
}

/// Apply the editorial occurrence rules shared with the reader prototype:
/// one visual per section, at least one section gap once a note has four or
/// more content sections, distinct kinds preferred, and no utility sections.
fn filter_plan_occurrence(plan: &mut VisualPlan, note: &str) -> Vec<String> {
    let sections = collect_sections(note);
    let content_sections = sections
        .iter()
        .filter(|section| section.content_index.is_some())
        .count();

    struct Candidate {
        placement: VisualPlacement,
        offset: usize,
        section: PlacementSection,
    }

    let mut candidates: Vec<Candidate> = plan
        .visuals
        .drain(..)
        .map(|placement| {
            let offset = find_anchor(note, &placement.anchor).unwrap_or(usize::MAX);
            let section = section_for_anchor(note, &sections, &placement.anchor);
            Candidate {
                placement,
                offset,
                section,
            }
        })
        .collect();
    candidates.sort_by_key(|candidate| candidate.offset);

    let total = candidates.len();
    let spacing = if total > 1 && content_sections >= 4 {
        2
    } else {
        1
    };
    let mut kept: Vec<VisualPlacement> = Vec::new();
    let mut kept_kinds: Vec<String> = Vec::new();
    let mut last_section: Option<usize> = None;
    let mut dropped: Vec<String> = Vec::new();

    for index in 0..total {
        let candidate = &candidates[index];
        let kind = candidate.placement.spec.kind.as_str();
        let mut reasons: Vec<String> = Vec::new();

        match &candidate.section {
            PlacementSection::Content(section) => {
                if let Some(last) = last_section {
                    if *section == last {
                        reasons.push("同一小节已有视觉块".to_string());
                    } else if *section > last && *section - last < spacing {
                        reasons.push(format!("与上一张图仅隔 {} 个小节", *section - last));
                    }
                }
            }
            PlacementSection::Utility(heading) => {
                reasons.push(format!("位于工具小节「{heading}」"));
            }
            PlacementSection::Unsectioned => {}
        }

        let duplicate_kept = kept_kinds.iter().any(|kept| kept == kind);
        let later_same_kind = candidates[index + 1..]
            .iter()
            .any(|other| other.placement.spec.kind == kind);
        let later_different_kind = candidates[index + 1..]
            .iter()
            .any(|other| other.placement.spec.kind != kind);
        if duplicate_kept && later_different_kind {
            reasons.push(format!("重复 {kind} 图型，后文还有不同图型可选"));
        } else if !duplicate_kept && later_same_kind && !reasons.is_empty() {
            reasons.push(format!("与后一张同为 {kind} 图型"));
        }

        if reasons.is_empty() {
            if let PlacementSection::Content(section) = candidate.section {
                last_section = Some(section);
            }
            kept_kinds.push(kind.to_string());
            kept.push(candidate.placement.clone());
        } else {
            let label = match &candidate.section {
                PlacementSection::Content(section) => {
                    format!("第 {} 节的 {kind}", section + 1)
                }
                _ => kind.to_string(),
            };
            dropped.push(format!("{label}（{}）", reasons.join("；")));
        }
    }

    plan.visuals = kept;
    dropped
}

fn append_occurrence_warning(warning: &mut String, dropped: &[String]) -> bool {
    if dropped.is_empty() {
        return false;
    }
    let message = format!(
        "视觉出现规则移除了 {} 张：{}",
        dropped.len(),
        dropped.join("，")
    );
    if !warning.is_empty() {
        warning.push_str("；");
    }
    warning.push_str(&message);
    true
}

fn paragraph_end(note: &str, start: usize) -> usize {
    let mut offset = start;
    for line in note[start..].split_inclusive('\n') {
        if line.trim().is_empty() || line.trim_start().starts_with('#') {
            break;
        }
        offset += line.len();
    }
    offset
}

fn normalize_spaces(value: &str) -> String {
    value.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn is_cjk(ch: char) -> bool {
    matches!(
        ch as u32,
        0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xF900..=0xFAFF
    )
}

fn plain_text(value: &str) -> String {
    let value = strip_links(value);
    let mut out = String::new();
    let mut in_tag = false;
    for ch in value.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    for marker in ["**", "__", "`", "*", "_"] {
        out = out.replace(marker, "");
    }
    let out = out.trim_start_matches(|ch: char| matches!(ch, '#' | '>' | '-' | '*' | ' ' | '\t'));
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn strip_links(value: &str) -> String {
    let mut out = String::new();
    let mut chars = value.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch != '[' {
            out.push(ch);
            continue;
        }
        let mut label = String::new();
        let mut closed = false;
        for next in chars.by_ref() {
            if next == ']' {
                closed = true;
                break;
            }
            label.push(next);
        }
        if closed && chars.peek() == Some(&'(') {
            chars.next();
            let mut depth = 1usize;
            for next in chars.by_ref() {
                match next {
                    '(' => depth += 1,
                    ')' => {
                        depth -= 1;
                        if depth == 0 {
                            break;
                        }
                    }
                    _ => {}
                }
            }
            out.push_str(&label);
        } else {
            out.push('[');
            out.push_str(&label);
            if closed {
                out.push(']');
            }
        }
    }
    out
}

fn clip_plain(value: &str, max: usize) -> String {
    let text = plain_text(value);
    let count = text.chars().count();
    if count <= max {
        return text;
    }
    let take = max.saturating_sub(1);
    let mut out: String = text.chars().take(take).collect();
    if let Some((index, ch)) = out.char_indices().rev().find(|(_, ch)| {
        matches!(
            ch,
            '。' | '；' | '，' | '、' | '：' | '！' | '？' | '.' | ';' | ','
        )
    }) {
        if index > take / 2 {
            out.truncate(index + ch.len_utf8());
        }
    }
    out.push('…');
    out
}

fn compact_text(value: &str) -> String {
    value
        .chars()
        .filter(|ch| !ch.is_whitespace())
        .collect::<String>()
        .to_lowercase()
}

pub(crate) fn numeric_value(item: &VisualItem) -> Option<f64> {
    match &item.value {
        Value::Number(number) => number.as_f64(),
        Value::String(text) => parse_first_number(text),
        _ => None,
    }
    .or_else(|| parse_first_number(&item.display))
}

#[derive(Debug, Clone)]
pub(crate) struct BarValue {
    /// Canonical value in the base unit, e.g. 2.4 亿部 -> 240_000_000.
    pub value: f64,
    /// The unit as written in the display string, e.g. 亿部 / TB/s / %.
    pub suffix: String,
    /// Unit family used to decide whether two bars are comparable.
    pub family: String,
    /// Multiplier encoded by the suffix, e.g. 亿 -> 100_000_000.
    pub multiplier: f64,
    pub display: String,
}

pub(crate) fn bar_value(item: &VisualItem, unit: &str) -> Option<BarValue> {
    let display = item_value_text(item);
    let number = parse_first_number(&display).or_else(|| numeric_value(item))?;
    let mut suffix = bar_suffix(&display);
    if suffix.is_empty() {
        suffix = plain_text(unit);
    }
    let multiplier = bar_multiplier(&suffix);
    let family = bar_family(&suffix);
    Some(BarValue {
        value: number * multiplier,
        suffix,
        family,
        multiplier,
        display,
    })
}

fn bar_suffix(display: &str) -> String {
    let last_number = display
        .char_indices()
        .filter(|(_, ch)| ch.is_ascii_digit() || *ch == '.' || *ch == ',')
        .map(|(index, ch)| index + ch.len_utf8())
        .last()
        .unwrap_or(0);
    display[last_number..].trim().to_string()
}

fn bar_multiplier(suffix: &str) -> f64 {
    let lower = suffix.to_ascii_lowercase();
    if lower.contains("万亿") {
        1e12
    } else if lower.contains('亿') {
        1e8
    } else if lower.contains('万') {
        1e4
    } else if lower.contains('千') {
        1e3
    } else if lower.ends_with("kb") {
        1e3
    } else if lower.ends_with("mb") {
        1e6
    } else if lower.ends_with("tb") {
        1e12
    } else if lower.ends_with("gb") {
        1e9
    } else if lower.ends_with('k') {
        1e3
    } else if lower.ends_with('m') {
        1e6
    } else if lower.ends_with('b') {
        1e9
    } else {
        1.0
    }
}

fn bar_family(suffix: &str) -> String {
    suffix
        .to_ascii_lowercase()
        .replace(' ', "")
        .replace("万亿", "")
        .replace('亿', "")
        .replace('万', "")
        .replace('千', "")
}

fn parse_first_number(value: &str) -> Option<f64> {
    let mut out = String::new();
    let mut started = false;
    for ch in value.chars() {
        if ch.is_ascii_digit() || ch == '.' || (ch == '-' && !started) {
            out.push(ch);
            started = true;
        } else if ch == ',' && started {
            continue;
        } else if started {
            break;
        }
    }
    out.parse().ok()
}

pub(crate) fn item_value_text(item: &VisualItem) -> String {
    if !item.display.trim().is_empty() {
        return plain_text(&item.display);
    }
    match &item.value {
        Value::String(text) => plain_text(text),
        Value::Number(number) => number.as_f64().map(format_number).unwrap_or_default(),
        _ => String::new(),
    }
}

pub(crate) fn format_number(value: f64) -> String {
    if (value.fract()).abs() < 1e-9 {
        format!("{}", value as i64)
    } else {
        format!("{value}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(label: &str, title: &str, body: &str) -> VisualItem {
        VisualItem {
            label: label.into(),
            title: title.into(),
            body: body.into(),
            ..VisualItem::default()
        }
    }

    #[test]
    fn parses_object_and_array_plans() {
        let object = r###"{"visuals":[{"anchor":"## 一","spec":{"kind":"timeline","title":"T","items":[{"label":"1","title":"a"},{"label":"2","title":"b"}]}}]}"###;
        assert_eq!(parse_plan(object).unwrap().visuals.len(), 1);
        let array = r#"[{"anchor":"段落","spec":{"kind":"quote","title":"Q","quote":"一句话"}}]"#;
        assert_eq!(parse_plan(array).unwrap().visuals.len(), 1);
    }

    #[test]
    fn normalizes_aliases_and_rejects_short_structures() {
        let spec = VisualSpec {
            kind: "时间线".into(),
            eyebrow: "时间线 · TIMELINE".into(),
            title: "标题".into(),
            items: vec![item("1901", "A", "a"), item("1905", "B", "b")],
            ..VisualSpec::default()
        };
        let spec = normalize_spec(spec).unwrap();
        assert_eq!(spec.kind, "timeline");
        assert_eq!(spec.eyebrow, "时间线");
        assert_eq!(clean_eyebrow("流程 · PROCESS", "process"), "流程");
        assert_eq!(clean_eyebrow("", "layers"), "层级");

        let short = VisualSpec {
            kind: "process".into(),
            title: "标题".into(),
            items: vec![item("1", "A", "a")],
            ..VisualSpec::default()
        };
        assert!(normalize_spec(short).is_none());
    }

    #[test]
    fn compare_keeps_full_roster_names() {
        let spec = VisualSpec {
            kind: "compare".into(),
            title: "北朝在文臣和武将两项都更厚".into(),
            columns: vec![
                VisualColumn {
                    label: "南朝".into(),
                    title: "十人阵容".into(),
                    body: "君主1 · 文臣3 · 武将6".into(),
                    tone: "blue".into(),
                },
                VisualColumn {
                    label: "北朝".into(),
                    title: "十人阵容".into(),
                    body: "君主1 · 文臣3 · 武将6".into(),
                    tone: "gold".into(),
                },
            ],
            rows: vec![
                VisualRow {
                    label: "君主".into(),
                    values: vec!["刘裕".into(), "宇文泰".into()],
                },
                VisualRow {
                    label: "文臣".into(),
                    values: vec!["刘穆之、陈蒨、刘义隆".into(), "崔浩、苏绰、高允".into()],
                },
                VisualRow {
                    label: "武将".into(),
                    values: vec![
                        "檀道济、韦睿、陈庆之、王镇恶、萧摩诃、王僧辩".into(),
                        "段韶、斛律光、高长恭、韦孝宽、尉迟迥、独孤信".into(),
                    ],
                },
            ],
            ..VisualSpec::default()
        };
        let spec = normalize_spec(spec).unwrap();
        assert_eq!(
            spec.rows[2].values[0],
            "檀道济、韦睿、陈庆之、王镇恶、萧摩诃、王僧辩"
        );
        assert_eq!(
            spec.rows[2].values[1],
            "段韶、斛律光、高长恭、韦孝宽、尉迟迥、独孤信"
        );
        let html = super::super::visual_render::render_spec(&spec);
        assert!(html.contains("王僧辩"));
        assert!(html.contains("独孤信"));
        assert!(!html.contains('…'));
    }

    #[test]
    fn clips_long_text_and_keeps_plain_text() {
        let clipped = clip_plain("**这是一段很长的正文**，里面有 Markdown 标记。", 12);
        assert!(!clipped.contains('*'));
        assert!(clipped.chars().count() <= 12);
        assert!(clipped.ends_with('…'));
    }

    #[test]
    fn removes_values_misplaced_in_bar_and_metric_bodies() {
        let bars = VisualSpec {
            kind: "bars".into(),
            title: "带宽".into(),
            items: vec![
                VisualItem {
                    label: "昇腾".into(),
                    title: "当前带宽".into(),
                    body: "4 TB/s".into(),
                    value: Value::from(4.0),
                    display: "4 TB/s".into(),
                    ..VisualItem::default()
                },
                VisualItem {
                    label: "H200".into(),
                    value: Value::from(4.8),
                    display: "4.8 TB/s".into(),
                    ..VisualItem::default()
                },
            ],
            ..VisualSpec::default()
        };
        let bars = normalize_spec(bars).unwrap();
        assert_eq!(bars.items[0].body, "当前带宽");
        assert!(bars.items[1].body.is_empty());

        let metrics = VisualSpec {
            kind: "metrics".into(),
            title: "电力".into(),
            items: vec![
                VisualItem {
                    value: "10.58 万亿".into(),
                    label: "千瓦时".into(),
                    title: "中国 2025 年发电量".into(),
                    body: "10.58万亿".into(),
                    ..VisualItem::default()
                },
                VisualItem {
                    value: "2.3 倍+".into(),
                    label: "对美比较".into(),
                    title: "发电量差距".into(),
                    body: "2.3倍+".into(),
                    ..VisualItem::default()
                },
            ],
            ..VisualSpec::default()
        };
        let metrics = normalize_spec(metrics).unwrap();
        assert_eq!(metrics.items[0].body, "中国 2025 年发电量");
        assert_eq!(metrics.items[1].body, "发电量差距");
    }

    #[test]
    fn bar_values_canonicalize_units_and_drop_mixed_dimensions() {
        let item = VisualItem {
            label: "2019 年出货量".into(),
            display: "2.4 亿部".into(),
            value: Value::from(24000.0),
            ..VisualItem::default()
        };
        let value = bar_value(&item, "").unwrap();
        assert!((value.value - 240_000_000.0).abs() < 1.0);
        assert_eq!(value.family, "部");

        let spec = VisualSpec {
            kind: "bars".into(),
            title: "出货量".into(),
            items: vec![
                item,
                VisualItem {
                    label: "2021 年出货量".into(),
                    display: "3500 万部".into(),
                    value: Value::from(3500.0),
                    ..VisualItem::default()
                },
                VisualItem {
                    label: "同比跌幅".into(),
                    display: "81.6%".into(),
                    value: Value::from(81.6),
                    ..VisualItem::default()
                },
            ],
            ..VisualSpec::default()
        };
        let spec = normalize_spec(spec).unwrap();
        assert_eq!(spec.items.len(), 2);
        assert!(spec.items.iter().all(|item| item.display.contains("部")));
    }

    #[test]
    fn compare_requires_columns_with_content_and_rebuilds_from_unique_items() {
        let label_only = VisualSpec {
            kind: "compare".into(),
            title: "电力账本".into(),
            columns: vec![
                VisualColumn {
                    label: "中国".into(),
                    ..VisualColumn::default()
                },
                VisualColumn {
                    label: "美国".into(),
                    ..VisualColumn::default()
                },
            ],
            items: vec![
                item("中国", "10.58 万亿千瓦时", "发电量"),
                item("中国", "95.2%", "新增电力"),
                item("美国", "70% 以上", "电网老化"),
            ],
            ..VisualSpec::default()
        };
        assert!(normalize_spec(label_only).is_none());

        let rebuild = VisualSpec {
            kind: "compare".into(),
            title: "两条路线".into(),
            items: vec![
                item("路线 A", "单次成稿", "一次请求写完"),
                item("路线 B", "有状态循环", "可以局部修复"),
            ],
            ..VisualSpec::default()
        };
        let rebuild = normalize_spec(rebuild).unwrap();
        assert_eq!(rebuild.columns.len(), 2);
        assert_eq!(rebuild.columns[0].label, "路线 A");
    }

    #[test]
    fn finds_heading_and_paragraph_anchors() {
        let note = "# 标题\n\n开头。\n\n## 一\n\n正文一。\n\n## 二\n\n正文二。\n";
        let after_one = find_anchor(note, "## 一").unwrap();
        assert!(note[after_one..].starts_with("## 二"));
        let after_para = find_anchor(note, "正文一。").unwrap();
        assert!(note[after_para..].trim_start().starts_with("## 二"));
    }

    fn placement(anchor: &str, kind: &str) -> VisualPlacement {
        VisualPlacement {
            anchor: anchor.into(),
            spec: VisualSpec {
                kind: kind.into(),
                ..VisualSpec::default()
            },
        }
    }

    #[test]
    fn occurrence_drops_adjacent_duplicate_layers_like_the_prototype() {
        let note = "# 标题\n\n## 一\n\n正文一。\n\n## 二\n\n正文二。\n\n## 三\n\n正文三。\n\n## 四\n\n正文四。\n\n## 五\n\n正文五。\n\n## 六\n\n正文六。\n\n## 七\n\n正文七。\n";
        let mut plan = VisualPlan {
            visuals: vec![
                placement("## 二", "compare"),
                placement("## 三", "layers"),
                placement("## 四", "layers"),
            ],
        };
        let dropped = filter_plan_occurrence(&mut plan, note);
        assert_eq!(plan.visuals.len(), 2);
        assert_eq!(plan.visuals[0].anchor, "## 二");
        assert_eq!(plan.visuals[0].spec.kind, "compare");
        assert_eq!(plan.visuals[1].anchor, "## 四");
        assert_eq!(plan.visuals[1].spec.kind, "layers");
        assert_eq!(dropped.len(), 1);
        assert!(dropped[0].contains("第 3 节"));
        assert!(dropped[0].contains("与后一张同为 layers 图型"));
    }

    #[test]
    fn occurrence_keeps_spaced_distinct_visuals() {
        let note = "# 标题\n\n## 一\n\n正文一。\n\n## 二\n\n正文二。\n\n## 三\n\n正文三。\n\n## 四\n\n正文四。\n";
        let mut plan = VisualPlan {
            visuals: vec![placement("## 一", "process"), placement("## 四", "compare")],
        };
        let dropped = filter_plan_occurrence(&mut plan, note);
        assert!(dropped.is_empty());
        assert_eq!(plan.visuals.len(), 2);
    }

    #[test]
    fn occurrence_prefers_distinct_kind_when_a_later_option_exists() {
        let note = "# 标题\n\n## 一\n\n正文一。\n\n## 二\n\n正文二。\n\n## 三\n\n正文三。\n\n## 四\n\n正文四。\n";
        let mut plan = VisualPlan {
            visuals: vec![
                placement("## 一", "compare"),
                placement("## 三", "compare"),
                placement("## 四", "layers"),
            ],
        };
        let dropped = filter_plan_occurrence(&mut plan, note);
        assert_eq!(dropped.len(), 1);
        assert!(dropped[0].contains("重复 compare 图型"));
        assert_eq!(plan.visuals.len(), 2);
        assert_eq!(plan.visuals[0].spec.kind, "compare");
        assert_eq!(plan.visuals[1].spec.kind, "layers");
        assert_eq!(plan.visuals[1].anchor, "## 四");
    }

    #[test]
    fn occurrence_drops_same_section_duplicates() {
        let note = "# 标题\n\n## 一\n\n正文一。\n\n## 二\n\n正文二。\n";
        let mut plan = VisualPlan {
            visuals: vec![
                placement("正文一。", "compare"),
                placement("## 一", "process"),
            ],
        };
        let dropped = filter_plan_occurrence(&mut plan, note);
        assert_eq!(dropped.len(), 1);
        assert!(dropped[0].contains("同一小节已有视觉块"));
        assert_eq!(plan.visuals.len(), 1);
        assert_eq!(plan.visuals[0].anchor, "正文一。");
    }

    #[test]
    fn occurrence_skips_utility_sections_and_does_not_count_them() {
        let note = "# 标题\n\n## 一\n\n正文一。\n\n## 二\n\n正文二。\n\n## 速览\n\n三条判断。\n\n## 延伸阅读\n\n资料。\n\n## 三\n\n正文三。\n";
        let mut utility = VisualPlan {
            visuals: vec![
                placement("## 速览", "compare"),
                placement("## 延伸阅读", "layers"),
            ],
        };
        let dropped = filter_plan_occurrence(&mut utility, note);
        assert_eq!(dropped.len(), 2);
        assert!(dropped[0].contains("工具小节「速览」"));
        assert!(dropped[1].contains("工具小节「延伸阅读」"));

        let mut adjacent = VisualPlan {
            visuals: vec![placement("## 一", "compare"), placement("## 二", "layers")],
        };
        let dropped = filter_plan_occurrence(&mut adjacent, note);
        assert!(dropped.is_empty());
        assert_eq!(adjacent.visuals.len(), 2);
    }

    #[test]
    fn heading_anchor_uses_first_duplicate_and_actual_level() {
        let note = "# 标题\n\n## 同名\n\n第一段。\n\n## 同名\n\n第二段。\n\n## 结尾\n\n末段。\n";
        let end = find_anchor(note, "## 同名").unwrap();
        assert!(note[end..].starts_with("## 同名"));
        assert!(note[..end].contains("第一段"));
        assert!(!note[..end].contains("第二段"));

        let level_mismatch = find_anchor(note, "### 同名").unwrap();
        assert!(note[level_mismatch..].starts_with("## 同名"));
    }

    #[test]
    fn missing_anchor_is_pruned_not_moved_to_the_end() {
        let note = "# 标题\n\n## 一\n\n正文。\n";
        let mut plan = VisualPlan {
            visuals: vec![
                VisualPlacement {
                    anchor: "## 不存在".into(),
                    spec: VisualSpec::default(),
                },
                VisualPlacement {
                    anchor: "## 一".into(),
                    spec: VisualSpec::default(),
                },
            ],
        };
        let dropped = prune_unplaceable(&mut plan, note);
        assert_eq!(dropped.len(), 1);
        assert_eq!(plan.visuals.len(), 1);
        assert_eq!(plan.visuals[0].anchor, "## 一");

        let out = insert_visuals(
            note,
            &[VisualPlacement {
                anchor: "## 不存在".into(),
                spec: VisualSpec::default(),
            }],
            &["<div>不应落文末</div>".to_string()],
        );
        assert!(!out.contains("不应落文末"));
    }

    #[test]
    fn inserts_before_claims_and_keeps_order() {
        let note = "# 标题\n\n## 一\n\n正文。\n\n<!-- yebian-claims\n[]\n-->\n";
        let placements = vec![
            VisualPlacement {
                anchor: "## 一".into(),
                spec: VisualSpec::default(),
            },
            VisualPlacement {
                anchor: "## 一".into(),
                spec: VisualSpec::default(),
            },
        ];
        let rendered = vec!["<div>A</div>".to_string(), "<div>B</div>".to_string()];
        let out = insert_visuals(note, &placements, &rendered);
        let a = out.find("<div>A</div>").unwrap();
        let b = out.find("<div>B</div>").unwrap();
        let claims = out.find("<!-- yebian-claims").unwrap();
        assert!(a < b && b < claims);
    }

    #[test]
    fn strips_only_visual_html_fences() {
        let note = "# 标题\n\n```html\n<div class=\"ybv\">旧图</div>\n```\n\n正文。\n\n```html\n<div class=\"demo\">普通 HTML 示例</div>\n```\n\n```html\n<p>普通示例</p>\n```\n";
        let out = strip_legacy_visuals(note);
        assert!(!out.contains("旧图"));
        assert!(out.contains("普通 HTML 示例"));
        assert!(out.contains("普通示例"));
    }

    #[test]
    fn numeric_values_accept_commas_and_currency() {
        assert_eq!(parse_first_number("¥0.08"), Some(0.08));
        assert_eq!(parse_first_number("1,200 人"), Some(1200.0));
    }

    /// End-to-end live check: real director + real renderer + real VL review.
    /// Set `YEBIAN_VISUAL_TEST_DIRECTOR_*` and `YEBIAN_VISUAL_TEST_*`, then run
    /// with `--ignored --nocapture`.
    #[tokio::test]
    #[ignore = "requires real director and vision endpoints"]
    async fn live_apply_from_fixture() {
        let note_path = std::env::var("YEBIAN_VISUAL_TEST_NOTE")
            .unwrap_or_else(|_| r"D:\Develop\yebian\shots\visual\run-p328b\note.md".into());
        let note = std::fs::read_to_string(&note_path)
            .unwrap_or_else(|error| panic!("read {note_path}: {error}"));
        let ai = AiConfig {
            provider: std::env::var("YEBIAN_VISUAL_TEST_DIRECTOR_PROVIDER")
                .unwrap_or_else(|_| "deepseek".into()),
            protocol: "openai".into(),
            base_url: std::env::var("YEBIAN_VISUAL_TEST_DIRECTOR_BASE_URL")
                .expect("YEBIAN_VISUAL_TEST_DIRECTOR_BASE_URL"),
            model: std::env::var("YEBIAN_VISUAL_TEST_DIRECTOR_MODEL")
                .expect("YEBIAN_VISUAL_TEST_DIRECTOR_MODEL"),
            api_key: std::env::var("YEBIAN_VISUAL_TEST_DIRECTOR_API_KEY")
                .expect("YEBIAN_VISUAL_TEST_DIRECTOR_API_KEY"),
            retries: 1,
        };
        let dir = std::env::temp_dir().join(format!(
            "yebian-visual-apply-{}",
            uuid::Uuid::new_v4().simple()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let store = ProductionStore::open(&dir.join("yebian.sqlite")).unwrap();
        store
            .set_setting("production.visual.judge.enabled", "1")
            .unwrap();
        store
            .set_setting(
                "production.visual.judge.base_url",
                &std::env::var("YEBIAN_VISUAL_TEST_BASE_URL")
                    .unwrap_or_else(|_| "https://api.siliconflow.cn/v1".into()),
            )
            .unwrap();
        store
            .set_setting(
                "production.visual.judge.model",
                &std::env::var("YEBIAN_VISUAL_TEST_MODEL")
                    .unwrap_or_else(|_| "Qwen/Qwen3-VL-32B-Instruct".into()),
            )
            .unwrap();
        store
            .set_setting(
                "production.visual.judge.api_key",
                &std::env::var("YEBIAN_VISUAL_TEST_API_KEY").expect("YEBIAN_VISUAL_TEST_API_KEY"),
            )
            .unwrap();
        let cost = CostModel {
            price: None,
            asr_price_per_minute: 0.0,
        };
        let mut usage = Usage::default();
        let token = CancellationToken::new();
        let outcome = apply(
            &store,
            "live-visual",
            &dir,
            &note,
            "综合成稿：把钱和权力怎么运转讲清楚",
            &ai,
            &mut usage,
            &cost,
            &token,
            &|message| println!("{message}"),
        )
        .await
        .expect("visual apply");
        if outcome.plan.visuals.is_empty() {
            println!("skipped: {}", outcome.skipped_reason);
            let _ = std::fs::remove_dir_all(dir);
            return;
        }
        assert_eq!(
            outcome.checks.len(),
            outcome.plan.visuals.len() * 6,
            "expected six geometry checks per kept visual"
        );
        assert!(
            outcome.judge.is_some(),
            "judge was not run: {}",
            outcome.warning
        );
        println!(
            "plan={}",
            serde_json::to_string_pretty(&outcome.plan).unwrap_or_default()
        );
        for judgement in &outcome.judge.as_ref().unwrap().judgements {
            println!(
                "#{} {:.1} {} {:?}",
                judgement.index + 1,
                judgement.overall,
                judgement.verdict,
                judgement.issues
            );
        }
        println!(
            "warning={} usage prompt={} completion={} cost={:.6}",
            outcome.warning, usage.prompt_tokens, usage.completion_tokens, usage.estimated_cost
        );
        let out_dir = std::env::var("YEBIAN_VISUAL_TEST_OUT")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|_| dir.join("out"));
        std::fs::create_dir_all(&out_dir).unwrap();
        std::fs::write(out_dir.join("note-with-visuals.md"), &outcome.body).unwrap();
        std::fs::write(
            out_dir.join("plan.json"),
            serde_json::to_string_pretty(&outcome.plan).unwrap_or_default(),
        )
        .unwrap();
        std::fs::write(out_dir.join("render.html"), &outcome.render_html).unwrap();
        if let Some(report) = &outcome.judge {
            std::fs::write(
                out_dir.join("judge.json"),
                serde_json::to_string_pretty(report).unwrap_or_default(),
            )
            .unwrap();
        }
        let blocks = render_plan(&outcome.plan);
        let indices: Vec<usize> = (0..blocks.len()).collect();
        match visual_qa::capture(&blocks, &indices, &token).await {
            Ok(shots) => {
                for shot in shots {
                    let name = format!("live-{}-{}-{}.png", shot.index + 1, shot.width, shot.mode);
                    std::fs::write(out_dir.join(name), &shot.png).unwrap();
                }
            }
            Err(error) => println!("capture artifacts failed: {error}"),
        }
        println!("artifacts={}", out_dir.display());
        if std::env::var("YEBIAN_VISUAL_TEST_KEEP").is_err() {
            let _ = std::fs::remove_dir_all(dir);
        }
    }
}
