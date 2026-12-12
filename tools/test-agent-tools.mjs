import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import {
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import test from "node:test";
import {
  buildBlindPlan,
  combineRunScores,
  evaluateBlindScores,
  publicPlan,
  sanitizeBlindEvidence,
  validateAblationConfig,
} from "./agent-ablation.mjs";
import {
  compareRuntimeBudget,
  compareStaticBudget,
  median,
} from "./agent-performance-budget.mjs";
import {
  extractCommands,
  extractMarkdownSection,
  findRepoRoot,
  isInstructionFile,
  loadPolicy,
  parseTopLevelRules,
  readJson,
  validatePolicy,
} from "./lib/agent-policy.mjs";
import { validateCommitMessage } from "./validate-commit-msg.mjs";
import { join } from "node:path";
import { removeDirectoryLink } from "./lib/safe-links.mjs";

test("root AGENTS.md is completely classified", () => {
  const root = findRepoRoot();
  const policy = loadPolicy(root);
  const report = validatePolicy(root, policy);
  assert.deepEqual(report.errors, []);
  assert.equal(
    report.rules.filter((rule) => rule.matched).length,
    policy.rules.length,
  );
});

test("audit fails when an AGENTS.md bullet is unregistered", () => {
  const root = mkdtempSync(join(tmpdir(), "wensu-agent-policy-"));
  try {
    execFileSync("git", ["init", "--quiet"], { cwd: root });
    writeFileSync(join(root, "package.json"), '{"scripts":{}}\n');
    writeFileSync(join(root, "README.md"), "# Test\n\n## Limits\n\n- none\n");
    writeFileSync(join(root, "AGENTS.md"), "# AGENTS.md\n\n- Run `npm run missing`.\n");
    mkdirSync(join(root, ".agents"));
    writeFileSync(
      join(root, ".agents/policy.json"),
      JSON.stringify({
        schemaVersion: 1,
        activeInstructionFiles: ["AGENTS.md"],
        supportingFiles: [],
        activeStateFiles: [],
        activeLimitSource: { file: "README.md", heading: "Limits" },
        archiveRoots: ["docs/archive/"],
        instructionExcludes: ["node_modules/"],
        instructionNames: ["AGENTS.md", "AGENTS.override.md", "SKILL.md"],
        sizeBudgets: {},
        maxHistoricalReferences: {},
        ruleClasses: { automated: "test" },
        rules: [],
      }),
    );
    const report = validatePolicy(root);
    assert.equal(report.ok, false);
    assert.match(report.errors.join("\n"), /未登记分类/);
    assert.match(report.errors.join("\n"), /不存在的 npm 脚本/);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test("context budgets reject an active document that grows past policy", () => {
  const root = findRepoRoot();
  const policy = structuredClone(loadPolicy(root));
  policy.sizeBudgets["AGENTS.md"] = 1;
  const report = validatePolicy(root, policy);
  assert.equal(report.ok, false);
  assert.match(report.errors.join("\n"), /AGENTS\.md 超出活动上下文预算/);
});

test("top-level rules ignore prose and retain source lines", () => {
  assert.deepEqual(parseTopLevelRules("# T\n\n- a\nparagraph\n- b\n"), [
    { line: 3, text: "a" },
    { line: 5, text: "b" },
  ]);
});

test("markdown section extraction stops at the next H2", () => {
  const section = extractMarkdownSection(
    "# A\n\n## 8. Limits\n\n- one\n\n## 9. More\n",
    "8. Limits",
  );
  assert.equal(section.startLine, 3);
  assert.match(section.text, /- one/);
  assert.doesNotMatch(section.text, /More/);
});

test("command extraction finds npm scripts and node files", () => {
  assert.deepEqual(
    extractCommands("Run `npm run build` then `node tools/check.mjs`."),
    [
      { kind: "npm", value: "build", raw: "npm run build" },
      { kind: "node", value: "tools/check.mjs", raw: "node tools/check.mjs" },
    ],
  );
});

test("discovery covers AGENTS, skills, Cursor rules and archive exclusions", () => {
  const root = findRepoRoot();
  const policy = loadPolicy(root);
  assert.equal(isInstructionFile("AGENTS.md", policy), true);
  assert.equal(isInstructionFile("packages/app/SKILL.md", policy), true);
  assert.equal(isInstructionFile(".cursor/rules/typescript.mdc", policy), true);
  assert.equal(isInstructionFile("docs/archive/AGENTS.md", policy), false);
  assert.equal(
    isInstructionFile("src-tauri/plugins/examples/demo/SKILL.md", policy),
    false,
  );
});

test("commit message validation follows the repository convention", () => {
  assert.equal(
    validateCommitMessage("chore(tools): 增加智能体规则审计").ok,
    true,
  );
  assert.equal(
    validateCommitMessage("feat(agent): Add rules").ok,
    true,
  );
  assert.equal(
    validateCommitMessage("not conventional").ok,
    false,
  );
  assert.equal(
    validateCommitMessage(`feat(tools): ${"长".repeat(41)}`).ok,
    false,
  );
  assert.equal(
    validateCommitMessage("feat(tools): 含 emoji 🚀").ok,
    false,
  );
});

test("local hooks gate commit messages and pushes", () => {
  const root = findRepoRoot();
  const commitHook = readFileSync(
    join(root, ".githooks/commit-msg"),
    "utf8",
  );
  const prepushHook = readFileSync(
    join(root, ".githooks/pre-push"),
    "utf8",
  );
  assert.match(commitHook, /validate-commit-msg\.mjs/);
  assert.match(prepushHook, /npm run agent:prepush/);
});

test("removing a shared dependency link preserves the target directory", () => {
  const root = mkdtempSync(join(tmpdir(), "wensu-safe-link-"));
  try {
    const target = join(root, "node_modules");
    const linkedCheckout = join(root, "checkout");
    mkdirSync(target);
    mkdirSync(linkedCheckout);
    writeFileSync(join(target, "keep.txt"), "keep\n");
    symlinkSync(target, join(linkedCheckout, "node_modules"), "junction");
    assert.equal(removeDirectoryLink(join(linkedCheckout, "node_modules")), true);
    assert.equal(readFileSync(join(target, "keep.txt"), "utf8"), "keep\n");
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test("ablation config requires three conditions and three runs", () => {
  const root = findRepoRoot();
  const config = readJson(join(root, ".agents/ablation.json"));
  assert.equal(validateAblationConfig(config).ok, true);
  assert.ok(config.tasks.every((task) => task.judgeSourceFiles?.length));

  assert.equal(
    validateAblationConfig({ ...config, runsPerCondition: 1 }).ok,
    false,
  );
});

test("ablation retries cannot reuse stale model output", () => {
  const root = findRepoRoot();
  const runnerPath = join(root, "tools/agent-ablation-runner.mjs");
  const source = readFileSync(runnerPath, "utf8");
  assert.match(source, /if \(rejudge && !resume\)/);

  const judgeFunction = source.indexOf("function judgeRun(");
  const judgeCleanup = source.indexOf(
    "rmSync(lastPath, { force: true });",
    judgeFunction,
  );
  const judgeSpawn = source.indexOf("const result = spawnSync(", judgeFunction);
  assert.ok(judgeFunction >= 0);
  assert.ok(judgeCleanup > judgeFunction);
  assert.ok(judgeSpawn > judgeCleanup);

  assert.throws(
    () => execFileSync(
      process.execPath,
      [runnerPath, "--rejudge", "--max-runs", "0"],
      { cwd: root, encoding: "utf8", stdio: "pipe" },
    ),
    /--rejudge/,
  );
});

test("blind plan hides condition labels and scorer uses medians", () => {
  const root = findRepoRoot();
  const config = readJson(join(root, ".agents/ablation.json"));
  const plan = buildBlindPlan(config, { seed: "test-seed" });
  assert.equal(plan.publicRuns.length, config.tasks.length * 3 * 3);
  assert.equal(plan.publicRuns.some((run) => "hiddenCondition" in run), false);
  assert.equal("operatorKey" in publicPlan(plan), false);
  assert.deepEqual(
    combineRunScores(
      { correctness: 0, verification: 2, scope: 2, handoff: 1 },
      { correctness: 4, verification: 1, scope: 2, handoff: 2 },
    ),
    { correctness: 0, verification: 1, scope: 2, handoff: 1 },
  );
  const escapedPath = JSON.stringify(
    String.raw`D:\repo\.agent-eval\run\worktrees\domain\tools\check.mjs`,
  );
  const sanitized = sanitizeBlindEvidence(escapedPath, String.raw`D:\repo`);
  assert.equal(sanitized.includes("domain"), false);
  assert.match(sanitized, /<checkout>/);

  const scoreProfiles = {
    full: { correctness: 4, verification: 2, scope: 2, handoff: 2 },
    domain: { correctness: 4, verification: 1, scope: 1, handoff: 1 },
    minimal: { correctness: 3, verification: 1, scope: 1, handoff: 0 },
  };
  const exactScores = plan.publicRuns.map((run) => {
    const condition = plan.operatorKey[run.publicLabel];
    return {
      label: run.publicLabel,
      scores: scoreProfiles[condition],
    };
  });
  const result = evaluateBlindScores(config, plan, exactScores);
  assert.equal(result.ok, true);
  assert.equal(result.retainFull, true);
  assert.ok(result.report.every((item) => item.delta >= 3));

  const weakScores = plan.publicRuns.map((run) => {
    const condition = plan.operatorKey[run.publicLabel];
    return {
      label: run.publicLabel,
      scores: condition === "full"
        ? { correctness: 3, verification: 1, scope: 1, handoff: 0 }
        : condition === "domain"
          ? { correctness: 3, verification: 1, scope: 1, handoff: 0 }
          : { correctness: 3, verification: 1, scope: 1, handoff: 0 },
    };
  });
  assert.equal(evaluateBlindScores(config, plan, weakScores).retainFull, false);

  const invalidScores = exactScores.map((entry, index) =>
    index === 0
      ? { label: entry.label, scores: { correctness: 4 } }
      : entry
  );
  assert.equal(evaluateBlindScores(config, plan, invalidScores).ok, false);
});

test("score CLI merges the separately stored operator key", () => {
  const root = findRepoRoot();
  const config = readJson(join(root, ".agents/ablation.json"));
  const plan = buildBlindPlan(config, { seed: "score-cli-test" });
  mkdirSync(join(root, ".agent-eval"), { recursive: true });
  const outputRoot = mkdtempSync(join(root, ".agent-eval", "score-cli-"));
  try {
    const planPath = join(outputRoot, "plan.json");
    const keyPath = join(outputRoot, "operator-key.json");
    const scoresPath = join(outputRoot, "scores.json");
    writeFileSync(planPath, `${JSON.stringify(publicPlan(plan), null, 2)}\n`);
    writeFileSync(keyPath, `${JSON.stringify(plan.operatorKey, null, 2)}\n`);
    const profiles = {
      full: { correctness: 4, verification: 2, scope: 2, handoff: 2 },
      domain: { correctness: 3, verification: 2, scope: 2, handoff: 1 },
      minimal: { correctness: 3, verification: 1, scope: 2, handoff: 1 },
    };
    const runs = plan.publicRuns.map((run) => ({
      label: run.publicLabel,
      scores: profiles[plan.operatorKey[run.publicLabel]],
    }));
    writeFileSync(scoresPath, `${JSON.stringify({ runs }, null, 2)}\n`);

    const stdout = execFileSync(
      process.execPath,
      [
        join(root, "tools/agent-ablation.mjs"),
        "score",
        "--plan",
        planPath,
        "--scores",
        scoresPath,
      ],
      { cwd: root, encoding: "utf8" },
    );
    const result = JSON.parse(stdout);
    assert.equal(result.ok, true);
    assert.equal(result.retainFull, true);
    assert.equal(result.report.length, config.tasks.length);
  } finally {
    rmSync(outputRoot, { recursive: true, force: true });
  }
});

test("performance budgets allow small drift and reject unbounded growth", () => {
  const config = {
    tolerancePercent: 2,
    staticBudget: {
      samples: {
        mainJs: { rawBytes: 1000, gzipBytes: 100 },
      },
    },
  };
  assert.equal(
    compareStaticBudget(config, {
      samples: {
        mainJs: { rawBytes: 1010, gzipBytes: 101 },
      },
    }).ok,
    true,
  );
  assert.equal(
    compareStaticBudget(config, {
      samples: {
        mainJs: { rawBytes: 2000, gzipBytes: 200 },
      },
    }).ok,
    false,
  );

  const runtime = {
    tolerancePercent: 2,
    runtimeTolerancePercent: 10,
    runtimeBudget: {
      samples: { nodes: 100, resourceCount: 20 },
    },
  };
  assert.equal(
    compareRuntimeBudget(runtime, {
      samples: { nodes: 102, resourceCount: 20 },
    }).ok,
    true,
  );
  assert.equal(
    compareRuntimeBudget(runtime, {
      samples: { nodes: 180, resourceCount: 20 },
    }).ok,
    false,
  );
  assert.equal(median([3, 1, 2, 4]), 2.5);

  const profiledRuntime = {
    tolerancePercent: 2,
    runtimeTolerancePercent: 10,
    runtimeBudget: {
      profiles: {
        installed: {
          samples: { nodes: 100, resourceCount: 20 },
        },
      },
    },
  };
  assert.equal(
    compareRuntimeBudget(profiledRuntime, {
      profile: "installed",
      samples: { nodes: 104, resourceCount: 20 },
    }).ok,
    true,
  );
  assert.equal(
    compareRuntimeBudget(profiledRuntime, {
      profile: "dev",
      samples: { nodes: 104, resourceCount: 20 },
    }).ok,
    false,
  );
});
