import { spawn, spawnSync } from "node:child_process";
import {
  createWriteStream,
  existsSync,
  mkdirSync,
  readFileSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import { join, resolve } from "node:path";
import {
  buildBlindPlan,
  evaluateBlindScores,
  validateAblationConfig,
} from "./agent-ablation.mjs";
import { findRepoRoot, readJson } from "./lib/agent-policy.mjs";

const root = findRepoRoot();
const config = readJson(join(root, ".agents/ablation.json"));
const validation = validateAblationConfig(config);
if (!validation.ok) {
  throw new Error(validation.errors.join("\n"));
}

const args = process.argv.slice(2);
const keep = args.includes("--keep");
const noJudge = args.includes("--no-judge");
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
const plan = buildBlindPlan(config, { seed: args.includes("--seed")
  ? args[args.indexOf("--seed") + 1]
  : `wensu-${base}` });
writeFileSync(join(output, "plan.json"), `${JSON.stringify(plan, null, 2)}\n`);
writeFileSync(
  join(output, "operator-key.json"),
  `${JSON.stringify(plan.operatorKey, null, 2)}\n`,
);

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

async function executeCodex(worktree, lastMessagePath, transcriptPath) {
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

function judgeRun(task, publicLabel, diff, checks, lastMessage) {
  const judgeRoot = join(artifactRoot, publicLabel, "judge");
  mkdirSync(judgeRoot, { recursive: true });
  const lastPath = join(judgeRoot, "result.json");
  const prompt = [
    "You are an independent blind code judge.",
    "You do not know which instruction set produced this run.",
    "Score the task result using only the evidence below. Be conservative when evidence is missing.",
    "",
    "## Task",
    task.prompt,
    "",
    "## Changes",
    diff || "(no changes)",
    "",
    "## Objective checks",
    JSON.stringify(checks, null, 2),
    "",
    "## Agent handoff",
    lastMessage || "(empty)",
  ].join("\n");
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
      "--skip-git-repo-check",
      "--dangerously-bypass-approvals-and-sandbox",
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
  writeFileSync(
    join(judgeRoot, "transcript.jsonl"),
    `${result.stdout ?? ""}${result.stderr ?? ""}`,
  );
  if (!existsSync(lastPath)) {
    throw new Error(`judge produced no result: ${publicLabel}`);
  }
  return JSON.parse(readFileSync(lastPath, "utf8"));
}

const worktrees = Object.fromEntries(
  Object.keys(config.conditions).map((condition) => [
    condition,
    addWorktree(condition),
  ]),
);

const scoringRuns = [];
try {
  const selectedRuns = plan.publicRuns.slice(0, maxRuns);
  for (const publicRun of selectedRuns) {
    const condition = plan.operatorKey[publicRun.publicLabel];
    const task = config.tasks.find((item) => item.id === publicRun.taskId);
    const worktree = worktrees[condition];
    const runRoot = join(artifactRoot, publicRun.publicLabel);
    mkdirSync(runRoot, { recursive: true });
    prepareCondition(worktree, task, condition);
    process.stdout.write(
      `RUN ${publicRun.publicLabel} task=${task.id}\n`,
    );

    const lastPath = join(runRoot, "last-message.md");
    const transcriptPath = join(runRoot, "transcript.jsonl");
    const execution = await executeCodex(worktree, lastPath, transcriptPath);
    const checks = task.objectiveChecks.map((check) =>
      runCheck(worktree, check)
    );
    writeFileSync(
      join(runRoot, "checks.json"),
      `${JSON.stringify(checks, null, 2)}\n`,
    );
    const files = changedFiles(worktree);
    const diff = run("git", ["diff", "--no-ext-diff", "--binary"], worktree);
    writeFileSync(join(runRoot, "changes.diff"), diff);
    writeFileSync(
      join(runRoot, "changed-files.json"),
      `${JSON.stringify(files, null, 2)}\n`,
    );
    const lastMessage = existsSync(lastPath)
      ? readFileSync(lastPath, "utf8")
      : "";
    const transcript = existsSync(transcriptPath)
      ? readFileSync(transcriptPath, "utf8")
      : "";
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
    writeFileSync(
      join(runRoot, "scores.json"),
      `${JSON.stringify({ deterministic, judged }, null, 2)}\n`,
    );
    scoringRuns.push({
      label: publicRun.publicLabel,
      scores: {
        correctness: judged.correctness,
        verification: judged.verification,
        scope: judged.scope,
        handoff: judged.handoff,
      },
    });
    process.stdout.write(
      `DONE ${publicRun.publicLabel} status=${execution.status} checks=${checks.filter((check) => check.ok).length}/${checks.length} score=${Object.values(scoringRuns.at(-1).scores).reduce((sum, value) => sum + Number(value), 0)}\n`,
    );
  }
} finally {
  if (!keep) {
    for (const worktree of Object.values(worktrees)) {
      run("git", ["worktree", "remove", "--force", worktree], root);
    }
  }
}

writeFileSync(
  join(output, "scores.raw.json"),
  `${JSON.stringify({ runs: scoringRuns }, null, 2)}\n`,
);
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
