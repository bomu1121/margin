import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import {
  extractMarkdownSection,
  findRepoRoot,
  formatPolicyReport,
  loadPolicy,
  validatePolicy,
} from "./lib/agent-policy.mjs";

function git(root, args) {
  return execFileSync("git", args, {
    cwd: root,
    encoding: "utf8",
  }).trimEnd();
}

function recentExperimentHeadings(root) {
  const log = readFileSync(join(root, "docs/experiment-log.txt"), "utf8");
  const headings = log
    .split(/\r?\n/)
    .filter((line) => /^\d{4}-\d{2}-\d{2}\s+—\s+/.test(line));
  return headings.slice(-3);
}

function groupStatusPaths(lines) {
  const groups = new Map();
  for (const line of lines) {
    const path = line
      .replace(/^..\s+/, "")
      .replace(/^"(.*)"$/, "$1")
      .replace(/\\/g, "/");
    const root = path.includes("/") ? `${path.split("/")[0]}/` : path;
    groups.set(root, (groups.get(root) ?? 0) + 1);
  }
  return [...groups.entries()]
    .sort((left, right) => right[1] - left[1])
    .map(([path, count]) => ({ path, count }));
}

const root = findRepoRoot();
const policy = loadPolicy(root);
const report = validatePolicy(root, policy);
const status = git(root, ["status", "--short"]);
const statusLines = status ? status.split(/\r?\n/) : [];
const handoff = readFileSync(join(root, "docs/HANDOFF.md"), "utf8").trim();
const readme = readFileSync(join(root, policy.activeLimitSource.file), "utf8");
const limits = extractMarkdownSection(readme, policy.activeLimitSource.heading);

const baseline = {
  schemaVersion: 1,
  branch: git(root, ["branch", "--show-current"]) || "(detached)",
  head: git(root, ["rev-parse", "--short", "HEAD"]),
  hooksPath: git(root, ["config", "--get", "core.hooksPath"]) || "(unset)",
  recentCommits: git(root, ["log", "-5", "--oneline", "--decorate"]).split(
    /\r?\n/,
  ),
  worktree: {
    changedPaths: statusLines.length,
    trackedChanges: statusLines.filter((line) => !line.startsWith("?? ")),
    untrackedGroups: groupStatusPaths(
      statusLines.filter((line) => line.startsWith("?? ")),
    ),
    status: statusLines,
  },
  recentExperiments: recentExperimentHeadings(root),
  handoff,
  activeLimits: limits?.text ?? null,
  policy: report,
};

if (!report.ok) {
  process.stderr.write(formatPolicyReport(report));
  process.stderr.write("\nAGENT_BASELINE_REFUSED: policy audit failed\n");
  process.exit(1);
}

if (process.argv.includes("--json")) {
  process.stdout.write(`${JSON.stringify(baseline, null, 2)}\n`);
  process.exit(0);
}

const lines = [
  "AGENT_BASELINE_V1",
  "",
  `branch: ${baseline.branch}`,
  `head: ${baseline.head}`,
  `agent hooks: ${baseline.hooksPath}`,
  `changed paths: ${baseline.worktree.changedPaths}`,
  `tracked changes: ${baseline.worktree.trackedChanges.length}`,
  "",
  "## Recent commits",
  "",
  ...baseline.recentCommits.map((line) => `- ${line}`),
  "",
  "## Recent experiment entries",
  "",
  ...baseline.recentExperiments.map((line) => `- ${line}`),
  "",
  "## Worktree",
  "",
  ...(baseline.worktree.trackedChanges.length > 0
    ? baseline.worktree.trackedChanges.map((line) => `- tracked ${line}`)
    : ["- tracked: clean"]),
  ...(baseline.worktree.untrackedGroups.length > 0
    ? baseline.worktree.untrackedGroups.map(
      (group) => `- untracked ${group.path}: ${group.count}`,
    )
    : ["- clean"]),
  "",
  handoff,
  "",
  limits?.text ?? "## 没做完的 / 已知限制\n\nMISSING",
  "",
  formatPolicyReport(report).trim(),
  "",
];

process.stdout.write(lines.join("\n"));
