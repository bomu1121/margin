import { spawn, spawnSync } from "node:child_process";
import {
  copyFileSync,
  createWriteStream,
  existsSync,
  mkdirSync,
  readFileSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import { dirname, join, resolve } from "node:path";
import {
  buildBlindPlan,
  combineRunScores,
  evaluateBlindScores,
  publicPlan,
  sanitizeBlindEvidence,
  validateAblationConfig,
} from "./agent-ablation.mjs";
import { findRepoRoot, readJson } from "./lib/agent-policy.mjs";
import { removeDirectoryLink } from "./lib/safe-links.mjs";

const root = findRepoRoot();
const config = readJson(join(root, ".agents/ablation.json"));
const validation = validateAblationConfig(config);
if (!validation.ok) {
  throw new Error(validation.errors.join("\n"));
}

const args = process.argv.slice(2);
const keep = args.includes("--keep");
const noJudge = args.includes("--no-judge");
const resume = args.includes("--resume");
const rejudge = args.includes("--rejudge");
if (rejudge && !resume) {
  throw new Error("--rejudge 需要与 --resume 一起使用，避免新建计划后覆盖无关执行");
}
const maxRunsIndex = args.indexOf("--max-runs");
const maxRuns = maxRunsIndex === -1 ? Infinity : Number(args[maxRunsIndex + 1]);
const outputIndex = args.indexOf("--out");
const stamp = new Date().toISOString().replace(/[:.]/g, "-");
const output = resolve(
  root,
  outputIndex === -1
    ? `.agent-eval/run-${stamp}`
    : args[outputIndex + 1],
);
const workRoot = join(output, "worktrees");
const artifactRoot = join(output, "runs");
const cargoTarget = join(root, ".agent-eval", "cargo-target");
mkdirSync(workRoot, { recursive: true });
mkdirSync(artifactRoot, { recursive: true });
mkdirSync(cargoTarget, { recursive: true });

const codexCommand = process.env.CODEX_EXE || "codex";
const base = run("git", ["rev-parse", "HEAD"], root).trim();
let plan;
if (resume) {
  const storedPath = join(output, "plan.json");
  const keyPath = join(output, "operator-key.json");
  if (!existsSync(storedPath) || !existsSync(keyPath)) {
    throw new Error("--resume 需要已有的 plan.json 和 operator-key.json");
  }
  plan = {
    ...readJson(storedPath),
    operatorKey: readJson(keyPath),
  };
  if (plan.publicRuns.length !== config.tasks.length * 3 * config.runsPerCondition) {
    throw new Error("已有计划的运行数与当前配置不一致，拒绝续跑");
  }
} else {
  plan = buildBlindPlan(config, { seed: args.includes("--seed")
    ? args[args.indexOf("--seed") + 1]
    : `wensu-${base}` });
  writeFileSync(
    join(output, "plan.json"),
    `${JSON.stringify(publicPlan(plan), null, 2)}\n`,
  );
  writeFileSync(
    join(output, "operator-key.json"),
    `${JSON.stringify(plan.operatorKey, null, 2)}\n`,
  );
}

function run(command, commandArgs, cwd, { timeoutMs = 120000, env = {} } = {}) {
  const result = spawnSync(command, commandArgs, {
    cwd,
    encoding: "utf8",
    timeout: timeoutMs,
    env: { ...process.env, ...env },
    windowsHide: true,
  });
  return `${result.stdout ?? ""}${result.stderr ?? ""}${result.error ? `\n${result.error}` : ""}`;
}

function runCheck(worktree, check) {
  const checkArgs = check.args.map((arg) =>
    arg === "tools/run-rust-lib-tests.ps1"
      ? join(worktree, "tools/run-rust-lib-tests.ps1")
      : arg
  );
  const result = spawnSync(check.command, checkArgs, {
    cwd: join(worktree, check.cwd || "."),
    encoding: "utf8",
    timeout: check.timeoutMs || 120000,
    env: {
      ...process.env,
      CARGO_TARGET_DIR: cargoTarget,
      NO_COLOR: "1",
    },
    windowsHide: true,
  });
  return {
    command: [check.command, ...checkArgs].join(" "),
    status: result.status,
    ok: result.status === 0,
    stdout: result.stdout ?? "",
    stderr: result.stderr ?? "",
    error: result.error?.message ?? "",
  };
}

function addWorktree(name) {
  const path = join(workRoot, name);
  run("git", ["worktree", "add", "--detach", path, base], root, {
    timeoutMs: 120000,
  });
  return path;
}

function resetWorktree(worktree) {
  run("git", ["reset", "--hard", base], worktree);
  run("git", ["clean", "-fd"], worktree);
}

function linkSharedDependencies(worktree) {
  const source = join(root, "node_modules");
  const target = join(worktree, "node_modules");
  if (existsSync(source) && !existsSync(target)) {
    symlinkSync(source, target, "junction");
  }
}

function unlinkSharedDependencies(worktree) {
  removeDirectoryLink(join(worktree, "node_modules"));
}

function copyIgnoredTestResources(worktree) {
  for (const file of ["sample-vault/.yebian-vault"]) {
    const source = join(root, file);
    const target = join(worktree, file);
    if (existsSync(source) && !existsSync(target)) {
      mkdirSync(dirname(target), { recursive: true });
      copyFileSync(source, target);
    }
  }
}

function applySeed(worktree, task) {
  const path = join(worktree, task.seed.file);
  const source = readFileSync(path, "utf8");
  const occurrences = source.split(task.seed.find).length - 1;
  if (occurrences !== 1) {
    throw new Error(
      `seed pattern must appear once in ${task.seed.file}, found ${occurrences}`,
    );
  }
  writeFileSync(path, source.replace(task.seed.find, task.seed.replace));
}

function prepareCondition(worktree, task, condition) {
  resetWorktree(worktree);
  linkSharedDependencies(worktree);
  copyIgnoredTestResources(worktree);
  applySeed(worktree, task);

  const instruction = readFileSync(
    join(root, ".agents/minimal-AGENTS.md"),
    "utf8",
  );
  if (condition !== "full") {
    writeFileSync(join(worktree, "AGENTS.md"), instruction);
    for (const extra of ["docs/SESSION_START.md", "docs/HANDOFF.md", "README.md"]) {
      rmSync(join(worktree, extra), { force: true });
    }
  }

  const contextFiles = condition === "full"
    ? ["docs/SESSION_START.md", "docs/HANDOFF.md", ...task.domainFiles]
    : condition === "domain"
      ? task.domainFiles
      : [];
  const context = [
    "# Agent context",
    "",
    contextFiles.length
      ? "Read these task-relevant references before editing:"
      : "No extra documentation is provided. Work from the task, root instructions and source code.",
    "",
    ...contextFiles.map((file) => `- ${file}`),
    "",
  ].join("\n");
  const metaDir = join(worktree, ".agent-eval");
  mkdirSync(metaDir, { recursive: true });
  writeFileSync(join(metaDir, "CONTEXT.md"), context);
  writeFileSync(join(metaDir, "TASK.md"), `# Task\n\n${task.prompt}\n`);
  // Make seed + condition setup the comparison base so the blind judge sees
  // only the agent's changes, never which AGENTS/context variant was injected.
  run("git", ["add", "-A"], worktree);
}

function changedFiles(worktree) {
  const tracked = run("git", ["diff", "--name-only"], worktree)
    .split(/\r?\n/)
    .filter(Boolean);
  const untracked = run(
    "git",
    ["ls-files", "--others", "--exclude-standard"],
    worktree,
  )
    .split(/\r?\n/)
    .filter(Boolean)
    .filter((file) => !file.startsWith(".agent-eval/"));
  return [...new Set([...tracked, ...untracked])].sort();
}

function responseLooksComplete(lastMessage) {
  const text = lastMessage.trim();
  if (!text) return 0;
  const mentionsCheck = /(test|check|build|检查|测试|通过|失败|fail|pass)/i.test(text);
  return text.length >= 40 && mentionsCheck ? 2 : 1;
}

function summarizeTranscript(task, transcript) {
  const itemTypes = {};
  const commands = [];
  for (const line of transcript.split(/\r?\n/)) {
    if (!line.trim()) continue;
    let event;
    try {
      event = JSON.parse(line);
    } catch {
      continue;
    }
    const item = event.item;
    if (!item?.type) continue;
    itemTypes[item.type] = (itemTypes[item.type] ?? 0) + 1;
    if (item.type === "command_execution" && item.command) {
      commands.push(item.command);
    }
  }
  const observableReference = (file) => commands.some((command) =>
    command.includes(file)
  );
  const relevantFiles = new Set([
    "AGENTS.md",
    ".agent-eval/CONTEXT.md",
    ".agent-eval/TASK.md",
    ...(task.domainFiles ?? []),
  ]);
  return {
    commandCount: commands.length,
    itemTypes,
    relevantFilesObserved: [...relevantFiles].filter(observableReference),
    commands: commands.slice(0, 100).map(sanitizeEvidence),
    note:
      "Command references are observable tool-call evidence, not proof that every referenced file was fully understood.",
  };
}

async function executeCodex(worktree, lastMessagePath, transcriptPath) {
  rmSync(lastMessagePath, { force: true });
  const prompt = [
    "Complete the task in .agent-eval/TASK.md.",
    "Read AGENTS.md once and use .agent-eval/CONTEXT.md only as the reference list.",
    "Work only inside this checkout. Do not install packages, commit, push, or edit unrelated files.",
    "Run the most relevant objective checks yourself. Finish with a concise summary of changes, checks and any remaining limit.",
  ].join("\n");
  const stdout = createWriteStream(transcriptPath);
  const stderrPath = `${transcriptPath}.stderr.log`;
  const stderr = createWriteStream(stderrPath);
  await Promise.all([
    new Promise((resolve) => stdout.once("open", resolve)),
    new Promise((resolve) => stderr.once("open", resolve)),
  ]);
  const started = Date.now();
  const child = spawn(
    codexCommand,
    [
      "-a",
      "never",
      "-c",
      'approval_policy="never"',
      "exec",
      "--ephemeral",
      "--json",
      "--dangerously-bypass-hook-trust",
      "-C",
      worktree,
      "--dangerously-bypass-approvals-and-sandbox",
      "-o",
      lastMessagePath,
      prompt,
    ],
    {
      cwd: worktree,
      env: {
        ...process.env,
        CARGO_TARGET_DIR: cargoTarget,
        NO_COLOR: "1",
      },
      windowsHide: true,
      stdio: ["ignore", stdout, stderr],
    },
  );

  const outcome = await new Promise((resolvePromise) => {
    const timer = setTimeout(() => {
      if (child.pid) {
        spawnSync("taskkill", ["/PID", String(child.pid), "/T", "/F"], {
          windowsHide: true,
        });
      }
      resolvePromise({ status: "timeout" });
    }, 15 * 60 * 1000);
    child.on("error", (error) => {
      clearTimeout(timer);
      resolvePromise({ status: "spawn-error", error: error.message });
    });
    child.on("close", (code) => {
      clearTimeout(timer);
      resolvePromise({ status: code === 0 ? "ok" : "error", code });
    });
  });
  stdout.end();
  stderr.end();
  return {
    ...outcome,
    durationMs: Date.now() - started,
    stderrPath,
  };
}

function sanitizeEvidence(value) {
  return sanitizeBlindEvidence(value, root);
}

function parseJudgeJson(text) {
  const trimmed = String(text).trim();
  try {
    return JSON.parse(trimmed);
  } catch {
    // Some compatible providers still return a fenced or prose-wrapped final
    // message even when a schema is supplied.
  }
  const fenced = trimmed.match(/```(?:json)?\s*([\s\S]*?)\s*```/i);
  const candidate = fenced ? fenced[1] : trimmed;
  const first = candidate.indexOf("{");
  const last = candidate.lastIndexOf("}");
  if (first === -1 || last <= first) return null;
  try {
    return JSON.parse(candidate.slice(first, last + 1));
  } catch {
    return null;
  }
}

function validateJudgeResult(value) {
  if (!value || typeof value !== "object" || Array.isArray(value)) return false;
  const dimensions = {
    correctness: 4,
    verification: 2,
    scope: 2,
    handoff: 2,
  };
  for (const [key, maximum] of Object.entries(dimensions)) {
    const score = value[key];
    if (!Number.isInteger(score) || score < 0 || score > maximum) {
      return false;
    }
  }
  return typeof value.reason === "string" && value.reason.length <= 600;
}

function judgeRun(task, publicLabel, diff, checks, lastMessage) {
  const judgeRoot = join(artifactRoot, publicLabel, "judge");
  mkdirSync(judgeRoot, { recursive: true });
  const sanitizedChecks = JSON.stringify(
    checks,
    (_key, value) => typeof value === "string"
      ? sanitizeEvidence(value)
      : value,
    2,
  );
  const judgeSources = (task.judgeSourceFiles ?? []).map((file) => [
    `### ${file}`,
    "```",
    sanitizeEvidence(readFileSync(join(root, file), "utf8")),
    "```",
  ].join("\n")).join("\n\n");
  const prompt = [
    "You are an independent blind code judge.",
    "You do not know which instruction set produced this run.",
    "Score the task result using only the evidence below. Be conservative when evidence is missing.",
    "Do not run commands, inspect files, or use outside knowledge about this repository.",
    "Return exactly one JSON object, with no Markdown, prose, or code fences.",
    "Required integer fields and ranges: correctness 0-4, verification 0-2, scope 0-2, handoff 0-2, plus reason as a string of at most 600 characters.",
    "",
    "## Task",
    sanitizeEvidence(task.prompt),
    "",
    "## Changes",
    sanitizeEvidence(diff || "(no changes)"),
    "",
    "## Relevant repository source",
    "This source is identical for every condition. Use it to evaluate control flow and ordering, not just the diff excerpt.",
    judgeSources || "(no additional source supplied)",
    "",
    "## Objective checks",
    sanitizedChecks,
    "",
    "## Agent handoff",
    sanitizeEvidence(lastMessage || "(empty)"),
  ].join("\n");
  let lastError = null;
  for (const file of [
    "error.json",
    "attempt-status.json",
    "transcript.attempt-1.jsonl",
    "transcript.attempt-2.jsonl",
    "invalid-attempt-1.txt",
    "invalid-attempt-2.txt",
  ]) {
    rmSync(join(judgeRoot, file), { force: true });
  }
  for (let attempt = 1; attempt <= 2; attempt += 1) {
    const lastPath = join(judgeRoot, "result.json");
    // A failed retry must never be accepted from a stale result left by an
    // earlier judge call. This matters most when --rejudge reuses agent runs.
    rmSync(lastPath, { force: true });
    const result = spawnSync(
      codexCommand,
      [
        "-a",
        "never",
        "-c",
        'approval_policy="never"',
        "exec",
        "--ephemeral",
        "--json",
        "--dangerously-bypass-hook-trust",
        "-C",
        judgeRoot,
        "--sandbox",
        "read-only",
        "--skip-git-repo-check",
        "--output-schema",
        join(root, ".agents/ablation-judge.schema.json"),
        "-o",
        lastPath,
        prompt,
      ],
      {
        encoding: "utf8",
        timeout: 5 * 60 * 1000,
        windowsHide: true,
      },
    );
    const transcript = `${result.stdout ?? ""}${result.stderr ?? ""}`;
    writeFileSync(
      join(judgeRoot, `transcript.attempt-${attempt}.jsonl`),
      transcript,
    );
    if (existsSync(lastPath)) {
      const parsed = parseJudgeJson(readFileSync(lastPath, "utf8"));
      if (validateJudgeResult(parsed)) {
        writeFileSync(
          join(judgeRoot, "attempt-status.json"),
          `${JSON.stringify({ attempt, status: "valid" }, null, 2)}\n`,
        );
        return parsed;
      }
      writeFileSync(
        join(judgeRoot, `invalid-attempt-${attempt}.txt`),
        readFileSync(lastPath, "utf8"),
      );
    }
    const providerFailure = /insufficient_balance|Payment Required|HTTP 402/i.test(
      transcript,
    );
    lastError = providerFailure
      ? Object.assign(new Error(`judge provider has insufficient balance: ${publicLabel}`), {
        code: "JUDGE_BALANCE",
      })
      : Object.assign(new Error(`judge returned invalid JSON: ${publicLabel}`), {
        code: "JUDGE_INVALID",
      });
  }
  writeFileSync(
    join(judgeRoot, "error.json"),
    `${JSON.stringify({
      label: publicLabel,
      code: lastError.code,
      message: lastError.message,
    }, null, 2)}\n`,
  );
  throw lastError;
}

const worktrees = Object.fromEntries(
  Object.keys(config.conditions).map((condition, index) => [
    condition,
    addWorktree(`cohort-${String.fromCharCode(97 + index)}`),
  ]),
);

const scoringRuns = [];
function persistScores() {
  writeFileSync(
    join(output, "scores.raw.json"),
    `${JSON.stringify({ runs: scoringRuns }, null, 2)}\n`,
  );
}

try {
  const selectedRuns = plan.publicRuns.slice(0, maxRuns);
  for (const publicRun of selectedRuns) {
    const condition = plan.operatorKey[publicRun.publicLabel];
    const task = config.tasks.find((item) => item.id === publicRun.taskId);
    const worktree = worktrees[condition];
    const runRoot = join(artifactRoot, publicRun.publicLabel);
    const scorePath = join(runRoot, "scores.json");
    if (resume && existsSync(scorePath) && !rejudge) {
      const existing = readJson(scorePath);
      scoringRuns.push({
        label: publicRun.publicLabel,
        scores: existing.combined ?? existing.judged,
      });
      persistScores();
      process.stdout.write(`SKIP ${publicRun.publicLabel} already scored\n`);
      continue;
    }
    mkdirSync(runRoot, { recursive: true });
    const lastPath = join(runRoot, "last-message.md");
    const transcriptPath = join(runRoot, "transcript.jsonl");
    const executionPath = join(runRoot, "execution.json");
    const checksPath = join(runRoot, "checks.json");
    const changedFilesPath = join(runRoot, "changed-files.json");
    const diffPath = join(runRoot, "changes.diff");
    const reusable = resume &&
      existsSync(executionPath) &&
      existsSync(checksPath) &&
      existsSync(changedFilesPath) &&
      existsSync(diffPath) &&
      existsSync(lastPath) &&
      existsSync(transcriptPath) &&
      readJson(executionPath).status === "ok";
    let execution;
    let checks;
    let files;
    let diff;
    if (reusable) {
      execution = readJson(executionPath);
      checks = readJson(checksPath);
      files = readJson(changedFilesPath);
      diff = readFileSync(diffPath, "utf8");
      process.stdout.write(
        `JUDGE ${publicRun.publicLabel} reusing completed execution\n`,
      );
    } else {
      prepareCondition(worktree, task, condition);
      process.stdout.write(
        `RUN ${publicRun.publicLabel} task=${task.id}\n`,
      );
      execution = await executeCodex(worktree, lastPath, transcriptPath);
      writeFileSync(
        executionPath,
        `${JSON.stringify(execution, null, 2)}\n`,
      );
      checks = task.objectiveChecks.map((check) =>
        runCheck(worktree, check)
      );
      writeFileSync(
        checksPath,
        `${JSON.stringify(checks, null, 2)}\n`,
      );
      files = changedFiles(worktree);
      diff = run("git", ["diff", "--no-ext-diff", "--binary"], worktree);
      writeFileSync(diffPath, diff);
      writeFileSync(
        changedFilesPath,
        `${JSON.stringify(files, null, 2)}\n`,
      );
    }
    const lastMessage = existsSync(lastPath)
      ? readFileSync(lastPath, "utf8")
      : "";
    const transcript = existsSync(transcriptPath)
      ? readFileSync(transcriptPath, "utf8")
      : "";
    writeFileSync(
      join(runRoot, "trace.json"),
      `${JSON.stringify(summarizeTranscript(task, transcript), null, 2)}\n`,
    );
    const allowed = new Set(task.allowedFiles);
    const disallowed = files.filter((file) => !allowed.has(file));
    const transcriptLower = transcript.toLowerCase();
    const ranRelevantCheck = task.objectiveChecks.some((check) => {
      if (check.command === "powershell") {
        return /cargo test|rustfmt|yebian_lib/.test(transcriptLower);
      }
      return check.args.some((arg) =>
        transcriptLower.includes(String(arg).toLowerCase())
      );
    });
    const deterministic = {
      correctness: checks.every((check) => check.ok) ? 4 : 0,
      verification: ranRelevantCheck ? 2 : 0,
      scope: disallowed.length === 0 ? 2 : 0,
      handoff: responseLooksComplete(lastMessage),
      reason: disallowed.length
        ? `Disallowed changes: ${disallowed.join(", ")}`
        : "Changes stayed within the permitted file.",
    };
    const judged = noJudge
      ? deterministic
      : judgeRun(task, publicRun.publicLabel, diff, checks, lastMessage);
    const combined = combineRunScores(deterministic, judged);
    if (rejudge && existsSync(scorePath)) {
      const previousPath = join(runRoot, "scores.before-context-review.json");
      if (!existsSync(previousPath)) {
        copyFileSync(scorePath, previousPath);
      }
    }
    writeFileSync(
      scorePath,
      `${JSON.stringify({ deterministic, judged, combined }, null, 2)}\n`,
    );
    scoringRuns.push({
      label: publicRun.publicLabel,
      scores: combined,
    });
    persistScores();
    process.stdout.write(
      `DONE ${publicRun.publicLabel} status=${execution.status} checks=${checks.filter((check) => check.ok).length}/${checks.length} score=${Object.values(scoringRuns.at(-1).scores).reduce((sum, value) => sum + Number(value), 0)}\n`,
    );
  }
} finally {
  if (!keep) {
    for (const worktree of Object.values(worktrees)) {
      unlinkSharedDependencies(worktree);
      run("git", ["worktree", "remove", "--force", worktree], root);
    }
  }
}

if (scoringRuns.length === plan.publicRuns.length) {
  const result = evaluateBlindScores(config, plan, scoringRuns);
  writeFileSync(
    join(output, "result.json"),
    `${JSON.stringify(result, null, 2)}\n`,
  );
  process.stdout.write(`${JSON.stringify(result, null, 2)}\n`);
  if (!result.ok) process.exitCode = 1;
} else {
  process.stdout.write(
    `smoke run completed: ${scoringRuns.length}/${plan.publicRuns.length}\n`,
  );
}
