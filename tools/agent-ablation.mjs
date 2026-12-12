import {
  existsSync,
  mkdirSync,
  readFileSync,
  writeFileSync,
} from "node:fs";
import { dirname, join, resolve } from "node:path";
import { findRepoRoot, readJson } from "./lib/agent-policy.mjs";

export const ABLATION_CONFIG = ".agents/ablation.json";

function median(values) {
  const sorted = [...values].sort((a, b) => a - b);
  const middle = Math.floor(sorted.length / 2);
  return sorted.length % 2 === 0
    ? (sorted[middle - 1] + sorted[middle]) / 2
    : sorted[middle];
}

function seededRandom(seed) {
  let state = 2166136261;
  for (const char of seed) {
    state ^= char.codePointAt(0);
    state = Math.imul(state, 16777619);
  }
  return () => {
    state += 0x6d2b79f5;
    let value = state;
    value = Math.imul(value ^ (value >>> 15), value | 1);
    value ^= value + Math.imul(value ^ (value >>> 7), value | 61);
    return ((value ^ (value >>> 14)) >>> 0) / 4294967296;
  };
}

function shuffle(values, random) {
  const copy = [...values];
  for (let index = copy.length - 1; index > 0; index -= 1) {
    const swap = Math.floor(random() * (index + 1));
    [copy[index], copy[swap]] = [copy[swap], copy[index]];
  }
  return copy;
}

export function validateAblationConfig(config) {
  const errors = [];
  const conditions = Object.keys(config.conditions ?? {});
  const dimensionTotal = (config.scoring ?? []).reduce(
    (sum, item) => sum + item.max,
    0,
  );

  if (conditions.length !== 3) {
    errors.push(`必须恰好定义 3 个条件，当前为 ${conditions.length}`);
  }
  if (!conditions.includes("full")) {
    errors.push("缺少 full 条件");
  }
  if (!conditions.includes("domain")) {
    errors.push("缺少 domain 条件");
  }
  if (!conditions.includes("minimal")) {
    errors.push("缺少 minimal 条件");
  }
  if (config.runsPerCondition !== 3) {
    errors.push("预登记要求每个条件运行 3 次");
  }
  if (!(config.thresholdPoints > 0)) {
    errors.push("thresholdPoints 必须大于 0");
  }
  if (dimensionTotal !== config.scoreScale?.max) {
    errors.push(
      `评分维度合计 ${dimensionTotal} 与满分 ${config.scoreScale?.max} 不一致`,
    );
  }
  if (!Array.isArray(config.tasks) || config.tasks.length < 1 || config.tasks.length > 2) {
    errors.push("代表性任务必须为 1–2 个");
  }
  for (const task of config.tasks ?? []) {
    if (!task.id || !task.prompt || !Array.isArray(task.objectiveChecks)) {
      errors.push(`任务 ${task.id ?? "(missing id)"} 缺少 id/prompt/objectiveChecks`);
    }
    if (task.judgeSourceFiles !== undefined &&
      !Array.isArray(task.judgeSourceFiles)) {
      errors.push(`任务 ${task.id ?? "(missing id)"} 的 judgeSourceFiles 必须是数组`);
    }
  }
  const taskIds = (config.tasks ?? []).map((task) => task.id);
  if (new Set(taskIds).size !== taskIds.length) {
    errors.push("任务 id 必须唯一");
  }

  return { ok: errors.length === 0, errors };
}

export function buildBlindPlan(config, { seed = "wensu-agent-ablation-v1" } = {}) {
  const validation = validateAblationConfig(config);
  if (!validation.ok) {
    throw new Error(validation.errors.join("\n"));
  }

  const random = seededRandom(seed);
  const conditionNames = Object.keys(config.conditions);
  const runs = [];

  for (const task of config.tasks) {
    for (let run = 1; run <= config.runsPerCondition; run += 1) {
      const shuffled = shuffle(conditionNames, random);
      shuffled.forEach((condition, index) => {
        runs.push({
          publicLabel: `${task.id}-run-${String(run).padStart(2, "0")}-${String.fromCharCode(65 + index)}`,
          taskId: task.id,
          run,
          hiddenCondition: condition,
        });
      });
    }
  }

  return {
    schemaVersion: 1,
    seed,
    thresholdPoints: config.thresholdPoints,
    conditions: config.conditions,
    scoring: config.scoring,
    tasks: config.tasks,
    publicRuns: runs.map(({ hiddenCondition, ...run }) => run),
    operatorKey: Object.fromEntries(
      runs.map((run) => [run.publicLabel, run.hiddenCondition]),
    ),
  };
}

export function publicPlan(plan) {
  const { operatorKey: _operatorKey, ...visible } = plan;
  return visible;
}

export function combineRunScores(deterministic, judged) {
  const gate = (dimension) => Math.min(
    Number(deterministic[dimension] ?? 0),
    Number(judged[dimension] ?? 0),
  );
  return {
    correctness: gate("correctness"),
    verification: gate("verification"),
    scope: gate("scope"),
    handoff: gate("handoff"),
  };
}

export function sanitizeBlindEvidence(value, root = "") {
  let text = String(value);
  if (root) {
    text = text.replaceAll(root, "<repo>");
    text = text.replaceAll(root.replaceAll("\\", "\\\\"), "<repo>");
  }
  return text.replace(
    /[\\/]{1,2}worktrees[\\/]{1,2}(?:cohort-[abc]|full|domain|minimal)(?=[\\/]|$)/gi,
    "/worktrees/<checkout>",
  );
}

export function evaluateBlindScores(config, plan, scoreEntries) {
  const byLabel = new Map(scoreEntries.map((entry) => [entry.label, entry]));
  const expectedLabels = new Set(plan.publicRuns.map((run) => run.publicLabel));
  const errors = [];
  const dimensions = new Map(config.scoring.map((item) => [item.id, item]));
  if (byLabel.size !== scoreEntries.length) {
    errors.push("评分标签必须唯一");
  }

  for (const label of expectedLabels) {
    if (!byLabel.has(label)) {
      errors.push(`缺少评分：${label}`);
    }
  }
  for (const entry of scoreEntries) {
    if (!expectedLabels.has(entry.label)) {
      errors.push(`未知评分标签：${entry.label}`);
      continue;
    }
    const submitted = entry.scores ?? {};
    for (const id of dimensions.keys()) {
      if (!(id in submitted)) {
        errors.push(`评分缺少维度：${entry.label} / ${id}`);
      }
    }
    for (const [id, value] of Object.entries(submitted)) {
      const dimension = dimensions.get(id);
      if (!dimension) {
        errors.push(`评分包含未知维度：${entry.label} / ${id}`);
        continue;
      }
      const numeric = Number(value);
      if (!Number.isInteger(numeric) || numeric < 0 || numeric > dimension.max) {
        errors.push(
          `评分维度越界：${entry.label} / ${id} = ${value}，范围 0–${dimension.max}`,
        );
      }
    }
  }

  if (errors.length > 0) {
    return { ok: false, errors, report: [] };
  }

  const report = [];
  const byCondition = {};
  for (const task of config.tasks) {
    byCondition[task.id] = {};
    for (const condition of Object.keys(config.conditions)) {
      byCondition[task.id][condition] = [];
    }
  }

  for (const run of plan.publicRuns) {
    if (!(run.publicLabel in (plan.operatorKey ?? {}))) {
      errors.push(`实验计划缺少条件映射：${run.publicLabel}`);
    }
    const condition = plan.operatorKey?.[run.publicLabel];
    if (condition && !(condition in config.conditions)) {
      errors.push(`实验条件未知：${run.publicLabel} / ${condition}`);
    }
    if (!byLabel.has(run.publicLabel)) {
      continue;
    }
    const entry = byLabel.get(run.publicLabel);
    const total = Object.values(entry.scores).reduce(
      (sum, value) => sum + Number(value),
      0,
    );
    byCondition[run.taskId][condition].push(total);
  }

  for (const task of config.tasks) {
    for (const condition of Object.keys(config.conditions)) {
      if (byCondition[task.id][condition].length !== config.runsPerCondition) {
        errors.push(
          `实验运行数不完整：${task.id} / ${condition} = ${byCondition[task.id][condition].length}`,
        );
      }
    }
  }

  if (errors.length > 0) {
    return { ok: false, errors, report: [] };
  }

  for (const task of config.tasks) {
    const medians = Object.fromEntries(
      Object.entries(byCondition[task.id]).map(([condition, values]) => [
        condition,
        median(values),
      ]),
    );
    const bestShorter = Math.max(medians.domain, medians.minimal);
    const delta = medians.full - bestShorter;
    report.push({
      taskId: task.id,
      samples: Object.fromEntries(
        Object.entries(byCondition[task.id]).map(([condition, values]) => [
          condition,
          values.length,
        ]),
      ),
      medians,
      delta,
      decision:
        delta >= config.thresholdPoints
          ? "retain-full"
          : "remove-full",
    });
  }

  return {
    ok: true,
    errors: [],
    thresholdPoints: config.thresholdPoints,
    retainFull: report.every((item) => item.decision === "retain-full"),
    report,
  };
}

function loadConfig(root) {
  return readJson(join(root, ABLATION_CONFIG));
}

function planCommand(root) {
  const config = loadConfig(root);
  const validation = validateAblationConfig(config);
  if (!validation.ok) {
    process.stderr.write(`${validation.errors.join("\n")}\n`);
    process.exit(1);
  }

  const outIndex = process.argv.indexOf("--out");
  const output = join(
    root,
    outIndex === -1
      ? join(".agent-eval", `plan-${Date.now()}`)
      : process.argv[outIndex + 1],
  );
  const plan = buildBlindPlan(config);
  mkdirSync(output, { recursive: true });
  writeFileSync(
    join(output, "plan.json"),
    `${JSON.stringify(publicPlan(plan), null, 2)}\n`,
  );
  writeFileSync(
    join(output, "operator-key.json"),
    `${JSON.stringify(plan.operatorKey, null, 2)}\n`,
  );
  writeFileSync(
    join(output, "README.md"),
    [
      "# Agent ablation run",
      "",
      "只把 `plan.json` 交给执行和评分流程。`operator-key.json` 由实验负责人保管，评分完成前不要暴露。",
      "",
      `- tasks: ${plan.tasks.length}`,
      `- runs per task per condition: ${config.runsPerCondition}`,
      `- threshold: ${config.thresholdPoints} points`,
      "- required judge: independent from the agent under test",
      "- required evidence: clean instruction-only commits and read/open traces",
      "",
    ].join("\n"),
  );
  process.stdout.write(`planned: ${output}\n`);
}

function checkCommand(root) {
  const config = loadConfig(root);
  const validation = validateAblationConfig(config);
  if (!validation.ok) {
    process.stderr.write(`${validation.errors.join("\n")}\n`);
    process.exit(1);
  }
  const referencedFiles = [
    ...Object.values(config.conditions).flatMap(
      (condition) => condition.instructionFiles ?? [],
    ),
    ...config.tasks.flatMap((task) => task.domainFiles ?? []),
    ...config.tasks.flatMap((task) => task.judgeSourceFiles ?? []),
  ];
  const missing = [...new Set(referencedFiles)].filter(
    (file) => !existsSync(join(root, file)),
  );
  if (missing.length > 0) {
    process.stderr.write(`消融配置引用了不存在的文件：\n${missing.join("\n")}\n`);
    process.exit(1);
  }
  process.stdout.write(
    `ablation protocol OK: ${config.tasks.length} tasks x 3 conditions x ${config.runsPerCondition} runs = ${config.tasks.length * 3 * config.runsPerCondition} unblinded runs\n`,
  );
}

function scoreCommand(root) {
  const planIndex = process.argv.indexOf("--plan");
  const scoresIndex = process.argv.indexOf("--scores");
  const operatorKeyIndex = process.argv.indexOf("--operator-key");
  if (planIndex === -1 || scoresIndex === -1) {
    process.stderr.write(
      "usage: npm run agent:ablation -- score --plan <plan.json> --scores <scores.json> [--operator-key <operator-key.json>]\n",
    );
    process.exit(2);
  }

  const planPath = resolve(root, process.argv[planIndex + 1]);
  const scoresPath = resolve(root, process.argv[scoresIndex + 1]);
  const operatorKeyPath = operatorKeyIndex === -1
    ? join(dirname(planPath), "operator-key.json")
    : resolve(root, process.argv[operatorKeyIndex + 1]);
  if (
    !existsSync(planPath) ||
    !existsSync(scoresPath) ||
    !existsSync(operatorKeyPath)
  ) {
    process.stderr.write("plan、scores 或 operator-key 文件不存在\n");
    process.exit(2);
  }

  const config = loadConfig(root);
  const plan = {
    ...readJson(planPath),
    operatorKey: readJson(operatorKeyPath),
  };
  const scores = readJson(scoresPath);
  const result = evaluateBlindScores(config, plan, scores.runs ?? scores);
  process.stdout.write(`${JSON.stringify(result, null, 2)}\n`);
  if (!result.ok) {
    process.exit(1);
  }
}

if (process.argv[1]?.endsWith("agent-ablation.mjs")) {
  const root = findRepoRoot();
  const command = process.argv[2] ?? "check";
  if (command === "check") {
    checkCommand(root);
  } else if (command === "plan") {
    planCommand(root);
  } else if (command === "score") {
    scoreCommand(root);
  } else {
    process.stderr.write(`unknown ablation command: ${command}\n`);
    process.exit(2);
  }
}
