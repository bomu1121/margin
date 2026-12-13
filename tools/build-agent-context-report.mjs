import { execFileSync } from "node:child_process";
import {
  existsSync,
  mkdirSync,
  readFileSync,
  writeFileSync,
} from "node:fs";
import { dirname, join } from "node:path";
import {
  findRepoRoot,
  loadPolicy,
  readJson,
  validatePolicy,
} from "./lib/agent-policy.mjs";

const root = findRepoRoot();
const args = process.argv.slice(2);
const ablationIndex = args.indexOf("--ablation");
const ablationPath = ablationIndex === -1
  ? null
  : join(root, args[ablationIndex + 1]);
const outputIndex = args.indexOf("--out");
const output = join(
  root,
  outputIndex === -1
    ? "docs/agent-context-policy-report.html"
    : args[outputIndex + 1],
);

const policy = loadPolicy(root);
const report = validatePolicy(root, policy);
const performance = readJson(join(root, ".agents/performance-budget.json"));
const experimentStatus = readJson(
  join(root, "docs/agent-context-experiment-status.json"),
);
const reportData = readJson(
  join(root, "docs/agent-context-report-data.json"),
);
const measured = readJson(join(root, "docs/measured.json"));
const measuredPerformance =
  measured.agentContextGovernanceP51320261212?.performance;
const ablation = ablationPath && existsSync(ablationPath)
  ? readJson(ablationPath)
  : null;
const hasAblationResult = Boolean(
  ablation?.ok &&
  Array.isArray(ablation.report) &&
  ablation.report.length > 0,
);
const completedExperiment = experimentStatus.status === "completed"
  ? experimentStatus.result
  : null;
const commits = execFileSync(
  "git",
  ["log", "-8", "--oneline", "--decorate"],
  { cwd: root, encoding: "utf8" },
).trim().split(/\r?\n/);

const byte = (value) => new Intl.NumberFormat("zh-CN").format(value);
const kb = (value) => `${(value / 1024).toFixed(1)} KB`;
const percent = (actual, budget) => Math.round((actual / budget) * 100);
const escape = (value) => String(value)
  .replaceAll("&", "&amp;")
  .replaceAll("<", "&lt;")
  .replaceAll(">", "&gt;")
  .replaceAll('"', "&quot;");

const context = report.files.map((file) => ({
  ...file,
  percent: percent(file.bytes, file.budget),
}));
const agentsBudget = context.find((file) => file.file === "AGENTS.md");
const limitBudget = context.find((file) => file.file.includes("README.md#"));
const staticSamples = performance.staticBudget.samples;
const devRuntimeSamples = performance.runtimeBudget.profiles.dev.samples;
const installedRuntimeSamples =
  performance.runtimeBudget.profiles.installed.samples;
const devRuntimeCheck =
  measuredPerformance?.runtimeProfiles?.dev?.check ?? devRuntimeSamples;
const installedRuntimeCheck =
  measuredPerformance?.runtimeProfiles?.installed?.check ??
  installedRuntimeSamples;

const ablationSection = hasAblationResult || completedExperiment
  ? (() => {
    const result = hasAblationResult ? ablation : completedExperiment;
    const rows = result.report.map((item) => `
      <tr>
        <td>${escape(item.taskId)}</td>
        <td><strong>${item.medians.full}</strong></td>
        <td>${item.medians.domain}</td>
        <td>${item.medians.minimal}</td>
        <td class="${item.delta >= result.thresholdPoints ? "good" : "bad"}">${item.delta > 0 ? "+" : ""}${item.delta}</td>
        <td>${item.decision === "retain-full" ? "保留完整上下文" : "删除较大上下文"}</td>
      </tr>`).join("");
    return `
      <section id="ablation" class="section">
        <div class="section-kicker">04 / 真实消融</div>
        <h2>18 次盲运行后，按预登记门槛裁决</h2>
        <div class="verdict ${result.retainFull ? "is-good" : "is-bad"}">
          <span>${result.retainFull ? "PASS" : "REMOVE"}</span>
          <strong>${result.retainFull ? "完整上下文达到 2 分门槛" : "完整上下文未达到 2 分门槛"}</strong>
          <p>每组每任务 3 次，使用各条件中位数比较完整上下文与两个较短条件中较强的一组。</p>
        </div>
        <div class="table-wrap">
          <table>
            <thead><tr><th>任务</th><th>full 中位数</th><th>domain 中位数</th><th>minimal 中位数</th><th>差值</th><th>裁决</th></tr></thead>
            <tbody>${rows}</tbody>
          </table>
        </div>
        <div class="step-grid">
          <article><small>完成运行</small><strong>${experimentStatus.completedRuns} / ${experimentStatus.plannedRuns}</strong><p>两份任务的所有执行均完成，条件映射在评分结束后才合并。</p></article>
          <article><small>客观检查</small><strong>${experimentStatus.objectiveChecks.passed} / ${experimentStatus.objectiveChecks.total}</strong><p>每次运行都执行聚焦测试与 diff 检查，没有测试假通过。</p></article>
          <article><small>效度复核</small><strong>${experimentStatus.validityReview.evidence}</strong><p>首次 judge 缺少源代码上下文，已保留旧分数并用相同执行重评。</p></article>
        </div>
      </section>`;
  })()
  : `
    <section id="ablation" class="section">
      <div class="section-kicker">04 / 真实消融</div>
      <h2>协议已可执行，真盲评被外部额度阻断</h2>
      <div class="pending-panel is-blocked">
        <b>0 / ${experimentStatus.plannedRuns} 个有效盲评分数</b>
        <p>第 1 个运行产生了执行轨迹，但隔离 checkout 缺少被忽略的运行时资源标记，客观检查无效；独立 judge 随后收到模型代理的 HTTP ${experimentStatus.attempt.httpStatus} 与“${escape(experimentStatus.attempt.providerMessage)}”。没有用空结果或自评分补位。</p>
        <p>执行器已补齐资源注入、GC 后运行时测量、失败隔离、条件名清洗、续跑和逐次持久化。恢复额度后应使用同一个 2 分门槛重跑，不能事后更换任务。</p>
      </div>
      <div class="step-grid">
        <article><small>预先登记</small><strong>${experimentStatus.tasks} 任务 × 3 条件 × ${experimentStatus.runsPerTaskPerCondition} 次</strong><p>运行数固定为 ${experimentStatus.plannedRuns}，任务与门槛不随结果调整。</p></article>
        <article><small>隔离</small><strong>cohort-a / b / c</strong><p>条件映射单独保存，judge 只看到 diff、客观检查和脱敏路径。</p></article>
        <article><small>当前裁决</small><strong>暂无</strong><p>没有完整分数时，完整规则既不保留为“有效”，也不删除为“无效”。</p></article>
      </div>
    </section>`;

const html = `<!doctype html>
<html lang="zh-CN">
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1" />
  <title>P513 · 智能体上下文与性能治理</title>
  <style>
    :root {
      --paper: #f4f1ea;
      --surface: #fffdf8;
      --ink: #171714;
      --ink-2: #55534d;
      --ink-3: #7d7a71;
      --line: #d8d3c8;
      --line-2: #bcb5a7;
      --accent: #173f5f;
      --accent-soft: #e7eef2;
      --good: #1d6848;
      --good-soft: #e6f2ea;
      --warn: #9a5b12;
      --bad: #9d3e36;
      --shadow: 0 18px 60px rgba(47, 39, 24, .09);
    }
    * { box-sizing: border-box; }
    html { scroll-behavior: smooth; }
    body {
      margin: 0;
      background:
        radial-gradient(circle at 15% 0%, rgba(255,255,255,.9), transparent 28rem),
        linear-gradient(90deg, rgba(23,23,20,.025) 1px, transparent 1px),
        var(--paper);
      background-size: auto, 34px 34px, auto;
      color: var(--ink);
      font: 16px/1.65 "Aptos", "Microsoft YaHei UI", sans-serif;
    }
    a { color: inherit; }
    code { padding: .12em .38em; border-radius: 4px; background: #ece8df; font: .88em/1.4 "Cascadia Code", monospace; overflow-wrap: anywhere; }
    .shell { display: grid; grid-template-columns: 236px minmax(0, 1fr); max-width: 1500px; margin: 0 auto; }
    nav {
      position: sticky; top: 0; align-self: start; height: 100vh; padding: 42px 26px;
      border-right: 1px solid var(--line); background: color-mix(in srgb, var(--paper) 90%, transparent);
      backdrop-filter: blur(16px);
    }
    .mark { display: flex; align-items: center; gap: 11px; margin-bottom: 34px; font-size: 14px; font-weight: 700; letter-spacing: .04em; }
    .mark i { display: grid; place-items: center; width: 38px; height: 38px; overflow: hidden; border-radius: 50%; background: var(--ink); color: var(--paper); font: 600 11px/1 "Cascadia Code", monospace; font-style: normal; }
    nav a { display: flex; align-items: center; gap: 10px; margin: 4px 0; padding: 9px 10px; border-radius: 8px; color: var(--ink-2); font-size: 13px; text-decoration: none; }
    nav a:hover { background: rgba(255,255,255,.7); color: var(--ink); }
    nav span { width: 20px; color: var(--ink-3); font: 11px/1 "Cascadia Code", monospace; }
    .nav-note { margin-top: 32px; padding-top: 20px; border-top: 1px solid var(--line); color: var(--ink-3); font-size: 12px; }
    main { min-width: 0; padding: 44px clamp(28px, 5vw, 84px) 90px; }
    .hero { position: relative; padding: 42px 0 56px; border-bottom: 1px solid var(--line); }
    .eyebrow, .section-kicker { color: var(--accent); font: 700 12px/1.3 "Cascadia Code", monospace; letter-spacing: .1em; text-transform: uppercase; }
    h1 { max-width: 880px; margin: 18px 0 20px; font: 600 clamp(42px, 6vw, 76px)/1.02 "Iowan Old Style", "Noto Serif SC", serif; letter-spacing: -.045em; }
    .hero p { max-width: 760px; margin: 0; color: var(--ink-2); font-size: clamp(17px, 2vw, 21px); line-height: 1.55; }
    .hero-meta { display: flex; flex-wrap: wrap; gap: 10px; margin-top: 30px; }
    .chip { padding: 6px 10px; border: 1px solid var(--line-2); border-radius: 999px; background: rgba(255,255,255,.5); color: var(--ink-2); font-size: 12px; }
    .hero-stamp { position: absolute; top: 42px; right: 0; display: grid; place-items: center; width: 112px; height: 112px; border: 1px solid var(--line-2); border-radius: 50%; color: var(--ink-3); text-align: center; font: 11px/1.45 "Cascadia Code", monospace; transform: rotate(7deg); }
    .section { padding: 58px 0; border-bottom: 1px solid var(--line); }
    h2 { max-width: 780px; margin: 12px 0 16px; font: 600 clamp(30px, 4vw, 48px)/1.1 "Iowan Old Style", "Noto Serif SC", serif; letter-spacing: -.025em; }
    .lead { max-width: 780px; color: var(--ink-2); font-size: 17px; }
    .metric-grid { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 12px; margin-top: 28px; }
    .metric { min-height: 168px; padding: 20px; border: 1px solid var(--line); border-radius: 14px; background: color-mix(in srgb, var(--surface) 92%, transparent); box-shadow: 0 8px 28px rgba(47,39,24,.04); }
    .metric small { color: var(--ink-3); font: 11px/1.4 "Cascadia Code", monospace; text-transform: uppercase; }
    .metric strong { display: block; margin: 18px 0 7px; font: 600 32px/1 "Iowan Old Style", serif; }
    .metric span { color: var(--ink-2); font-size: 13px; }
    .before-after { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 16px; margin-top: 28px; }
    .panel { padding: 22px; border: 1px solid var(--line); border-radius: 14px; background: var(--surface); box-shadow: var(--shadow); }
    .panel h3 { margin: 0 0 5px; font-size: 16px; }
    .panel p { margin: 0; color: var(--ink-2); font-size: 13px; }
    .bar-stack { display: grid; gap: 13px; margin-top: 20px; }
    .bar-row { display: grid; grid-template-columns: 105px 1fr 92px; align-items: center; gap: 10px; font-size: 12px; }
    .bar-track { position: relative; height: 9px; overflow: hidden; border-radius: 999px; background: #e9e4da; }
    .bar-fill { height: 100%; border-radius: inherit; background: var(--ink-3); }
    .bar-fill.accent { background: var(--accent); }
    .bar-fill.good { background: var(--good); }
    .bar-value { color: var(--ink-2); text-align: right; font-family: "Cascadia Code", monospace; }
    .impact-intro { margin: 42px 0 14px; }
    .impact-intro h3 { margin: 0 0 7px; font: 600 25px/1.15 "Iowan Old Style", "Noto Serif SC", serif; }
    .impact-intro p { max-width: 760px; margin: 0; color: var(--ink-2); font-size: 14px; }
    .impact-list { display: grid; gap: 14px; }
    .impact-card { min-width: 0; padding: 22px; border: 1px solid var(--line); border-radius: 14px; background: var(--surface); box-shadow: 0 8px 28px rgba(47,39,24,.04); }
    .impact-head { display: grid; grid-template-columns: 38px minmax(0, 1fr); gap: 14px; align-items: start; }
    .impact-index { display: grid; place-items: center; width: 34px; height: 34px; border-radius: 50%; background: var(--accent-soft); color: var(--accent); font: 700 11px/1 "Cascadia Code", monospace; }
    .impact-head h3 { margin: 1px 0 5px; font-size: 17px; }
    .impact-purpose { margin: 0; color: var(--ink-2); font-size: 13px; }
    .impact-diff { display: grid; grid-template-columns: minmax(0, 1fr) 30px minmax(0, 1fr); gap: 10px; margin-top: 18px; }
    .impact-side { min-width: 0; padding: 16px; border: 1px solid var(--line); border-radius: 11px; }
    .impact-side.is-before { border-color: color-mix(in srgb, var(--warn) 35%, var(--line)); background: #fbf3e8; }
    .impact-side.is-after { border-color: color-mix(in srgb, var(--good) 35%, var(--line)); background: var(--good-soft); }
    .impact-side small { display: block; margin-bottom: 7px; color: var(--ink-3); font: 700 10px/1.2 "Cascadia Code", monospace; letter-spacing: .08em; text-transform: uppercase; }
    .impact-side p { margin: 0; color: var(--ink-2); font-size: 13px; line-height: 1.65; }
    .impact-arrow { align-self: center; color: var(--ink-3); text-align: center; font: 300 24px/1 "Cascadia Code", monospace; }
    .impact-result { display: grid; grid-template-columns: 88px minmax(0, 1fr); gap: 12px; margin-top: 13px; padding-top: 12px; border-top: 1px solid var(--line); font-size: 12px; }
    .impact-result b { color: var(--accent); }
    .impact-result span { color: var(--ink-2); }
    .flow { display: grid; grid-template-columns: repeat(5, minmax(0, 1fr)); gap: 10px; margin-top: 28px; }
    .flow-step { position: relative; min-height: 190px; padding: 18px; border-top: 3px solid var(--accent); background: rgba(255,255,255,.58); }
    .flow-step b { display: block; margin-bottom: 26px; font: 600 25px/1 "Iowan Old Style", serif; }
    .flow-step h3 { margin: 0 0 8px; font-size: 14px; }
    .flow-step p { margin: 0; color: var(--ink-2); font-size: 12px; }
    .flow-step::after { content: "→"; position: absolute; top: 23px; right: -12px; z-index: 2; color: var(--accent); font-size: 20px; }
    .flow-step:last-child::after { content: ""; }
    .budget-list { display: grid; gap: 9px; margin-top: 24px; }
    .budget { display: grid; grid-template-columns: minmax(150px, 1fr) 100px 55px; align-items: center; gap: 12px; padding: 14px 0; border-bottom: 1px solid var(--line); }
    .budget code { background: transparent; color: var(--ink); font-size: 12px; }
    .budget-meter { height: 8px; overflow: hidden; border-radius: 999px; background: #e8e3d9; }
    .budget-meter i { display: block; height: 100%; border-radius: inherit; background: var(--good); }
    .budget strong { color: var(--good); text-align: right; font: 12px/1 "Cascadia Code", monospace; }
    .verdict { display: grid; grid-template-columns: 92px 1fr; gap: 8px 20px; margin: 28px 0; padding: 22px; border: 1px solid var(--line); border-radius: 14px; background: var(--surface); }
    .verdict span { grid-row: 1 / span 2; align-self: center; color: var(--good); font: 700 13px/1 "Cascadia Code", monospace; }
    .verdict.is-bad span { color: var(--bad); }
    .verdict strong { font-size: 17px; }
    .verdict p { margin: 0; color: var(--ink-2); font-size: 13px; }
    .table-wrap { overflow-x: auto; border: 1px solid var(--line); border-radius: 14px; background: var(--surface); }
    table { width: 100%; border-collapse: collapse; min-width: 760px; }
    th, td { padding: 13px 16px; border-bottom: 1px solid var(--line); text-align: left; font-size: 13px; }
    th { color: var(--ink-3); font: 11px/1.2 "Cascadia Code", monospace; text-transform: uppercase; }
    tr:last-child td { border-bottom: 0; }
    td.good { color: var(--good); font-weight: 700; }
    td.bad { color: var(--bad); font-weight: 700; }
    .pending-panel { margin-top: 28px; padding: 22px; border: 1px dashed var(--line-2); border-radius: 14px; background: rgba(255,255,255,.4); }
    .pending-panel.is-blocked { border-color: color-mix(in srgb, var(--warn) 55%, var(--line)); background: #fbf3e8; }
    .pending-panel p { margin: 5px 0 0; color: var(--ink-2); }
    .step-grid { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 12px; margin-top: 18px; }
    .step-grid article { padding: 18px; border: 1px solid var(--line); border-radius: 12px; background: var(--surface); }
    .step-grid small { display: block; color: var(--ink-3); font: 11px/1.3 "Cascadia Code", monospace; text-transform: uppercase; }
    .step-grid strong { display: block; margin: 12px 0 7px; font: 600 20px/1.2 "Iowan Old Style", serif; }
    .step-grid p { margin: 0; color: var(--ink-2); font-size: 12px; }
    .change-list { display: grid; gap: 1px; margin-top: 28px; overflow: hidden; border: 1px solid var(--line); border-radius: 14px; background: var(--line); }
    .change-row { display: grid; grid-template-columns: 44px minmax(0, 1fr); gap: 16px; padding: 20px; background: var(--surface); }
    .change-row b { display: block; margin-bottom: 4px; font-size: 15px; }
    .change-row p { margin: 0; color: var(--ink-2); font-size: 13px; }
    .change-row span { color: var(--accent); font: 700 11px/1.4 "Cascadia Code", monospace; }
    .commit-list { display: grid; gap: 1px; margin-top: 24px; overflow: hidden; border: 1px solid var(--line); border-radius: 14px; background: var(--line); }
    .commit { display: grid; grid-template-columns: 84px 1fr; gap: 18px; padding: 15px 18px; background: var(--surface); font-size: 13px; }
    .commit code { background: transparent; color: var(--accent); }
    .limits { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 12px; margin-top: 26px; }
    .limit { padding: 18px; border-left: 2px solid var(--warn); background: rgba(255,255,255,.5); }
    .limit b { display: block; margin-bottom: 6px; font-size: 13px; }
    .limit p { margin: 0; color: var(--ink-2); font-size: 12px; }
    footer { padding-top: 42px; color: var(--ink-3); font-size: 12px; }
    @media (max-width: 1050px) {
      .shell { grid-template-columns: 1fr; }
      nav { position: static; height: auto; padding: 20px 26px; border-right: 0; border-bottom: 1px solid var(--line); }
      .mark { margin-bottom: 12px; }
      nav a, .nav-note { display: none; }
      main { padding-top: 28px; }
      .metric-grid { grid-template-columns: repeat(2, minmax(0, 1fr)); }
      .flow { grid-template-columns: 1fr; }
      .step-grid { grid-template-columns: 1fr; }
      .flow-step { min-height: 0; }
      .flow-step::after { content: "↓"; top: auto; right: 20px; bottom: -16px; }
    }
    @media (max-width: 900px) {
      .hero-stamp { display: none; }
      .impact-diff { grid-template-columns: 1fr; }
      .impact-arrow { transform: rotate(90deg); }
      .impact-result { grid-template-columns: 1fr; gap: 4px; }
    }
    @media (max-width: 680px) {
      .metric-grid, .before-after, .limits, .step-grid { grid-template-columns: 1fr; }
      .bar-row { grid-template-columns: 78px 1fr 78px; }
      .budget { grid-template-columns: 1fr 80px; }
      .budget-meter { display: none; }
    }
    @media print {
      body { background: white; }
      .shell { display: block; }
      nav { display: none; }
      main { padding: 20mm; }
      .section, .hero { break-inside: avoid; }
      .panel, .metric { box-shadow: none; }
    }
  </style>
</head>
<body>
<div class="shell">
  <nav>
    <div class="mark"><i>P513</i><span>上下文治理</span></div>
    <a href="#overview"><span>01</span>全貌</a>
    <a href="#before-after"><span>02</span>改动前后</a>
    <a href="#architecture"><span>03</span>执行结构</a>
    <a href="#ablation"><span>04</span>真实消融</a>
    <a href="#performance"><span>05</span>性能棘轮</a>
    <a href="#commits"><span>06</span>提交与验证</a>
    <a href="#limits"><span>07</span>诚实边界</a>
    <div class="nav-note">静态整页报告<br>无外部字体和脚本<br>2026-12-12</div>
  </nav>
  <main>
    <header class="hero">
      <div class="eyebrow">Agent context / performance / evidence</div>
      <h1>把叫得出名字的规格，变成会失败的检查</h1>
      <p>P513 把规则文档从“不断追加”改成短活动层、机器策略、真实盲法和性能棘轮。重点不在删文字本身，而在让每条约束能找到执行证据。</p>
      <div class="hero-meta">
        <span class="chip">分支 feat/native-production-facts-ui</span>
        <span class="chip">${report.activeRuleCount} 条根规则 · ${report.rules.length} 个策略</span>
        <span class="chip">${completedExperiment ? (completedExperiment.retainFull ? "消融通过" : "消融要求精简") : (hasAblationResult ? (ablation.retainFull ? "消融通过" : "消融要求精简") : "消融待完成")}</span>
      </div>
      <div class="hero-stamp">PASS<br>POLICY<br>RATCHET</div>
    </header>

    <section id="overview" class="section">
      <div class="section-kicker">01 / 全貌</div>
      <h2>完整活动包未过线，最小契约保留</h2>
      <p class="lead">旧交接卡有 ${byte(466306)} 字节，README 旧限制有 ${byte(273659)} 字节。18 次盲跑后，完整活动包相对较强短组没有达到 2 分，因此根活动指令收缩为四条通用判断。</p>
      <div class="metric-grid">
        <article class="metric"><small>AGENTS</small><strong>${byte(agentsBudget.bytes)} B</strong><span>4 条根规则，${agentsBudget.percent}% 预算</span></article>
        <article class="metric"><small>README limits</small><strong>${kb(limitBudget.bytes)}</strong><span>当前限制，${limitBudget.percent}% 预算</span></article>
        <article class="metric"><small>Agent gate</small><strong>${report.rules.filter((item) => item.matched).length}/${report.rules.length}</strong><span>根规则全部登记并可审计</span></article>
        <article class="metric"><small>Static budget</small><strong>${performance.tolerancePercent}%</strong><span>JS/CSS 与上下文预算的容忍棘轮</span></article>
      </div>
    </section>

    <section id="before-after" class="section">
      <div class="section-kicker">02 / 改动前后</div>
      <h2>默认加载只剩最小契约</h2>
      <div class="before-after">
        <article class="panel">
          <h3>活动上下文</h3>
          <p>任务目标、范围、检查和禁止越权四条规则；运行手册与历史按需检索。</p>
          <div class="bar-stack">
            ${context.map((file) => `
              <div class="bar-row">
                <code>${escape(file.file.split("#").at(-1))}</code>
                <div class="bar-track"><div class="bar-fill accent" style="width:${Math.min(100, file.percent)}%"></div></div>
                <span class="bar-value">${file.percent}%</span>
              </div>`).join("")}
          </div>
        </article>
        <article class="panel">
          <h3>归档证据</h3>
          <p>旧交接、旧限制、实验日志与评分原件继续保留，但默认不进入会话上下文。</p>
          <div class="bar-stack">
            <div class="bar-row"><code>旧 HANDOFF</code><div class="bar-track"><div class="bar-fill" style="width:100%"></div></div><span class="bar-value">466 KB</span></div>
            <div class="bar-row"><code>旧限制</code><div class="bar-track"><div class="bar-fill" style="width:59%"></div></div><span class="bar-value">274 KB</span></div>
            <div class="bar-row"><code>实验日志</code><div class="bar-track"><div class="bar-fill" style="width:100%"></div></div><span class="bar-value">保留</span></div>
            <div class="bar-row"><code>结构化实测</code><div class="bar-track"><div class="bar-fill good" style="width:100%"></div></div><span class="bar-value">JSON</span></div>
          </div>
        </article>
      </div>
      <div class="impact-intro">
        <h3>具体改了哪些东西</h3>
        <p>每一组都回答三个问题：以前会发生什么，现在由什么接管，以及这项变化产生了什么可观察结果。</p>
      </div>
      <div class="impact-list">
        ${reportData.impactChanges.map((item, index) => `<article class="impact-card">
            <div class="impact-head">
              <span class="impact-index">${String(index + 1).padStart(2, "0")}</span>
              <div>
                <h3>${escape(item.title)}</h3>
                <p class="impact-purpose"><strong>为什么改：</strong>${escape(item.purpose)}</p>
              </div>
            </div>
            <div class="impact-diff">
              <div class="impact-side is-before">
                <small>修改前</small>
                <p>${escape(item.before)}</p>
              </div>
              <div class="impact-arrow" aria-hidden="true">→</div>
              <div class="impact-side is-after">
                <small>修改后</small>
                <p>${escape(item.after)}</p>
              </div>
            </div>
            <div class="impact-result"><b>可观察结果</b><span>${escape(item.evidence)}</span></div>
          </article>`).join("")}
      </div>
    </section>

    <section id="architecture" class="section">
      <div class="section-kicker">03 / 执行结构</div>
      <h2>五层闭环，而不是五份更长的说明</h2>
      <div class="flow">
        <article class="flow-step"><b>01</b><h3>基线</h3><p><code>agent:baseline</code> 生成真实分支、工作区、最近实验与活动限制。</p></article>
        <article class="flow-step"><b>02</b><h3>分类</h3><p>重复信息删除，机械约束迁移，判断性内容保留最短规格。</p></article>
        <article class="flow-step"><b>03</b><h3>执行</h3><p>策略 JSON、Node 测试、提交 hook、GitHub Actions 共同执行规则。</p></article>
        <article class="flow-step"><b>04</b><h3>盲法</h3><p>18 个随机标签运行，条件映射隐藏，独立评分后计算中位数。</p></article>
        <article class="flow-step"><b>05</b><h3>棘轮</h3><p>上下文、构建产物和运行时指标设上限，有意增长必须显式更新。</p></article>
      </div>
      <div class="change-list">
        ${reportData.changes.map((item, index) => `
          <div class="change-row">
            <span>${String(index + 1).padStart(2, "0")}</span>
            <div><b>${escape(item.title)}</b><p>${escape(item.detail)}</p></div>
          </div>`).join("")}
      </div>
    </section>

    ${ablationSection}

    <section id="performance" class="section">
      <div class="section-kicker">05 / 性能棘轮</div>
      <h2>继续 Vibecoding，也不能悄悄变慢</h2>
      <p class="lead">静态门禁在每次 CI 构建后比较 main JS/CSS 的 raw 与 gzip 大小。真实运行探针分别在本机 dev 与安装版中重载稳定路由，比较导航、DOM、堆和资源指标。</p>
      <div class="metric-grid">
        <article class="metric"><small>main JS · gzip</small><strong>${kb(staticSamples.mainJs.gzipBytes)}</strong><span>${byte(staticSamples.mainJs.rawBytes)} B raw；总 JS ${kb(staticSamples.allJs.gzipBytes)} gzip</span></article>
        <article class="metric"><small>main CSS · gzip</small><strong>${kb(staticSamples.mainCss.gzipBytes)}</strong><span>${byte(staticSamples.mainCss.rawBytes)} B raw；总 CSS ${kb(staticSamples.allCss.gzipBytes)} gzip</span></article>
        <article class="metric"><small>dev current</small><strong>${devRuntimeCheck.loadEventMs} ms</strong><span>${devRuntimeCheck.domContentLoadedMs} ms DOMContentLoaded · ${(devRuntimeCheck.jsHeapUsedBytes / 1048576).toFixed(1)} MB heap · 基线 ${devRuntimeSamples.loadEventMs} ms</span></article>
        <article class="metric"><small>installed current</small><strong>${installedRuntimeCheck.loadEventMs} ms</strong><span>${installedRuntimeCheck.domContentLoadedMs} ms DOMContentLoaded · ${(installedRuntimeCheck.jsHeapUsedBytes / 1048576).toFixed(1)} MB heap · 基线 ${installedRuntimeSamples.loadEventMs} ms</span></article>
      </div>
      <div class="step-grid">
        <article><small>all JS</small><strong>${kb(staticSamples.allJs.gzipBytes)} gzip</strong><p>${byte(staticSamples.allJs.rawBytes)} B raw，整体预算容忍 ${performance.tolerancePercent}%。</p></article>
        <article><small>all CSS</small><strong>${kb(staticSamples.allCss.gzipBytes)} gzip</strong><p>${byte(staticSamples.allCss.rawBytes)} B raw，构建后与基线逐项比较。</p></article>
        <article><small>dev runtime</small><strong>${devRuntimeCheck.nodes} nodes</strong><p>${devRuntimeCheck.resourceCount} resources · ${byte(devRuntimeCheck.resourceTransferBytes)} B transfer，独立预算。</p></article>
        <article><small>installed runtime</small><strong>${installedRuntimeCheck.nodes} nodes</strong><p>${installedRuntimeCheck.resourceCount} resources · ${byte(installedRuntimeCheck.resourceTransferBytes)} B transfer，独立预算。</p></article>
        <article><small>runtime gate</small><strong>${performance.runtimeTolerancePercent}%</strong><p>两条 profile 都在稳定路由 <code>${escape(performance.runtimeBudget.route)}</code> 上测 5 次，不混用 dev 与安装包。</p></article>
      </div>
      <div class="budget-list">
        ${context.map((file) => `
          <div class="budget">
            <code>${escape(file.file)}</code>
            <div class="budget-meter"><i style="width:${Math.min(100, file.percent)}%"></i></div>
            <strong>${file.percent}%</strong>
          </div>`).join("")}
      </div>
    </section>

    <section id="commits" class="section">
      <div class="section-kicker">06 / 提交与验证</div>
      <h2>每层独立，验证可复跑</h2>
      <div class="commit-list">
        ${commits.map((line) => {
          const [hash, ...subject] = line.split(" ");
          return `<div class="commit"><code>${escape(hash)}</code><span>${escape(subject.join(" "))}</span></div>`;
        }).join("")}
      </div>
      <div class="limits">
        <div class="limit"><b>Agent policy</b><p><code>npm run verify:agent</code> 覆盖规则、预算、负例、提交格式和消融协议。</p></div>
        <div class="limit"><b>Performance</b><p><code>npm run verify:perf</code> 构建后检查 JS/CSS 与活动上下文；运行时另行检查。</p></div>
        <div class="limit"><b>Blind run</b><p><code>npm run agent:ablation:run</code> 使用独立 worktree、隐藏映射与独立 judge。</p></div>
      </div>
    </section>

    <section id="limits" class="section">
      <div class="section-kicker">07 / 诚实边界</div>
      <h2>能证明什么，不能证明什么</h2>
      <div class="limits">
        <div class="limit"><b>术语不是验收</b><p>专业词压缩的是先验规格。具体时长、回滚、并发顺序和失败路径仍要写成检查。</p></div>
        <div class="limit"><b>2 分不是常数</b><p>它是本仓库预登记的治理门槛。评分接近门槛时必须扩大样本或报告不确定。</p></div>
        <div class="limit"><b>CI 不跑桌面真机</b><p>静态预算和 Node 契约进 CI；Tauri 启动、内存与真实窗口仍要在本机或专用 runner 验收。</p></div>
      </div>
    </section>

    <footer>
      文溯 P513 · 静态整页报告 · 数据来自 <code>.agents/</code>、<code>docs/measured.json</code> 与本次盲法产物。
    </footer>
  </main>
</div>
</body>
</html>`;

mkdirSync(dirname(output), { recursive: true });
writeFileSync(output, html);
process.stdout.write(`report: ${output}\n`);
