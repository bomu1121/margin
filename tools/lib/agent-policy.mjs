import { execFileSync } from "node:child_process";
import {
  existsSync,
  readFileSync,
  statSync,
} from "node:fs";
import { dirname, join, normalize, relative, sep } from "node:path";

export const POLICY_PATH = ".agents/policy.json";

export function toPosixPath(value) {
  return value.split(sep).join("/");
}

export function findRepoRoot(start = process.cwd()) {
  return execFileSync("git", ["rev-parse", "--show-toplevel"], {
    cwd: start,
    encoding: "utf8",
  }).trim();
}

export function readJson(path) {
  return JSON.parse(readFileSync(path, "utf8"));
}

export function loadPolicy(root) {
  return readJson(join(root, POLICY_PATH));
}

export function listTrackedAndUntrackedFiles(root) {
  const output = execFileSync(
    "git",
    ["ls-files", "-co", "--exclude-standard", "-z"],
    { cwd: root, encoding: "utf8" },
  );

  return output
    .split("\0")
    .filter(Boolean)
    .map(toPosixPath);
}

function matchesPrefix(file, prefixes) {
  return prefixes.some((prefix) => file === prefix || file.startsWith(prefix));
}

export function isInstructionFile(file, policy) {
  if (matchesPrefix(file, policy.archiveRoots)) {
    return false;
  }
  if (matchesPrefix(file, policy.instructionExcludes)) {
    return false;
  }

  const name = file.split("/").at(-1);
  if (policy.instructionNames.includes(name)) {
    return true;
  }
  return file.includes(".cursor/rules/") && file.endsWith(".mdc");
}

export function parseTopLevelRules(markdown) {
  const lines = markdown.split(/\r?\n/);
  const rules = [];

  for (let index = 0; index < lines.length; index += 1) {
    const line = lines[index];
    if (!line.startsWith("- ")) {
      continue;
    }
    rules.push({
      line: index + 1,
      text: line.slice(2).trim(),
    });
  }

  return rules;
}

export function extractMarkdownSection(markdown, heading) {
  const lines = markdown.split(/\r?\n/);
  const wanted = `## ${heading}`;
  const start = lines.findIndex((line) => line.trim() === wanted);
  if (start === -1) {
    return null;
  }

  let end = lines.length;
  for (let index = start + 1; index < lines.length; index += 1) {
    if (/^##\s+/.test(lines[index])) {
      end = index;
      break;
    }
  }

  return {
    startLine: start + 1,
    endLine: end,
    text: lines.slice(start, end).join("\n").trimEnd(),
    bytes: Buffer.byteLength(lines.slice(start, end).join("\n"), "utf8"),
  };
}

export function extractCommands(markdown) {
  const commands = [];
  const npmPattern = /\bnpm run ([a-zA-Z0-9:_-]+)/g;
  const nodePattern = /\bnode ([a-zA-Z0-9_./-]+\.(?:mjs|cjs|js))/g;

  for (const match of markdown.matchAll(npmPattern)) {
    commands.push({ kind: "npm", value: match[1], raw: match[0] });
  }
  for (const match of markdown.matchAll(nodePattern)) {
    commands.push({ kind: "node", value: match[1], raw: match[0] });
  }

  return commands;
}

export function extractRelativeLinks(markdown) {
  const links = [];
  const pattern = /\[[^\]]*\]\(([^)]+)\)/g;

  for (const match of markdown.matchAll(pattern)) {
    const target = match[1].trim();
    if (
      target.startsWith("http://") ||
      target.startsWith("https://") ||
      target.startsWith("#") ||
      target.startsWith("mailto:")
    ) {
      continue;
    }
    links.push(target.split("#")[0]);
  }

  return links;
}

function resolveInstructionPath(file, link) {
  return normalize(join(dirname(file), link)).split(sep).join("/");
}

function countHistoricalReferences(text) {
  return (text.match(/\bP\d{3,}\b/g) ?? []).length;
}

export function validatePolicy(root, policy = loadPolicy(root)) {
  const errors = [];
  const warnings = [];
  const files = listTrackedAndUntrackedFiles(root);
  const discoveredInstructions = files.filter((file) =>
    isInstructionFile(file, policy)
  );

  const activeInstructionSet = new Set(policy.activeInstructionFiles);
  const registeredSet = new Set([
    ...policy.activeInstructionFiles,
    ...policy.supportingFiles,
  ]);

  for (const file of discoveredInstructions) {
    if (!registeredSet.has(file)) {
      errors.push(`未登记智能体指令文件：${file}`);
    }
  }

  for (const file of [
    ...policy.activeInstructionFiles,
    ...policy.supportingFiles,
    ...policy.activeStateFiles,
    policy.activeLimitSource.file,
  ]) {
    if (!existsSync(join(root, file))) {
      errors.push(`策略登记的文件不存在：${file}`);
    }
  }

  const packageJson = readJson(join(root, "package.json"));
  const scripts = packageJson.scripts ?? {};
  const rootInstruction = readFileSync(
    join(root, "AGENTS.md"),
    "utf8",
  );
  const rootRules = parseTopLevelRules(rootInstruction);
  const matchedRuleIds = new Set();

  for (const rule of rootRules) {
    const matches = policy.rules.filter((candidate) =>
      (!candidate.starts || rule.text.startsWith(candidate.starts)) &&
      candidate.allOf.every((needle) => rule.text.includes(needle))
    );

    if (matches.length === 0) {
      errors.push(
        `AGENTS.md:${rule.line} 未登记分类：${rule.text.slice(0, 100)}`,
      );
      continue;
    }
    if (matches.length > 1) {
      errors.push(
        `AGENTS.md:${rule.line} 命中多条策略：${matches.map((item) => item.id).join(", ")}`,
      );
      continue;
    }
    matchedRuleIds.add(matches[0].id);
  }

  for (const rule of policy.rules) {
    if (!(rule.class in policy.ruleClasses)) {
      errors.push(`策略 ${rule.id} 使用了未知分类：${rule.class}`);
    }
    if (!matchedRuleIds.has(rule.id)) {
      errors.push(`策略 ${rule.id} 没有对应的 AGENTS.md 条目`);
    }
  }

  for (const command of extractCommands(rootInstruction)) {
    if (command.kind === "npm" && !(command.value in scripts)) {
      errors.push(`AGENTS.md 引用了不存在的 npm 脚本：${command.value}`);
    }
    if (
      command.kind === "node" &&
      !existsSync(join(root, command.value))
    ) {
      errors.push(`AGENTS.md 引用了不存在的 Node 文件：${command.value}`);
    }
  }

  for (const link of extractRelativeLinks(rootInstruction)) {
    const target = resolveInstructionPath(policy.activeInstructionFiles[0], link);
    if (!existsSync(join(root, target))) {
      errors.push(`AGENTS.md 链接不存在：${link}`);
    }
  }

  if (/[A-Za-z]:\\/.test(rootInstruction)) {
    errors.push("AGENTS.md 不应包含本机绝对路径");
  }

  for (const file of activeInstructionSet) {
    if (!discoveredInstructions.includes(file)) {
      errors.push(`活动指令未出现在发现结果中：${file}`);
    }
  }

  const auditedFiles = [];
  for (const [file, budget] of Object.entries(policy.sizeBudgets)) {
    const [path, heading] = file.split("#");
    if (!existsSync(join(root, path))) {
      errors.push(`预算登记的文件不存在：${path}`);
      continue;
    }

    let bytes;
    if (heading) {
      const section = extractMarkdownSection(
        readFileSync(join(root, path), "utf8"),
        heading,
      );
      if (!section) {
        errors.push(`找不到活动章节：${path} # ${heading}`);
        continue;
      }
      bytes = section.bytes;
    } else {
      bytes = statSync(join(root, path)).size;
    }

    auditedFiles.push({ file, bytes, budget });
    if (bytes > budget) {
      errors.push(`${file} 超出活动上下文预算：${bytes} > ${budget} bytes`);
    }
  }

  const knownLimitSection = extractMarkdownSection(
    readFileSync(join(root, policy.activeLimitSource.file), "utf8"),
    policy.activeLimitSource.heading,
  );
  if (!knownLimitSection) {
    errors.push(
      `活动限制章节不存在：${policy.activeLimitSource.file} # ${policy.activeLimitSource.heading}`,
    );
  } else if (/^\s*(?:>\s*)?历史/m.test(knownLimitSection.text)) {
    warnings.push("活动限制章节包含“历史”标记，请确认不是在复制旧验收日志");
  }

  for (const [file, max] of Object.entries(policy.maxHistoricalReferences)) {
    if (!existsSync(join(root, file))) {
      errors.push(`历史引用预算登记的文件不存在：${file}`);
      continue;
    }
    const count = countHistoricalReferences(readFileSync(join(root, file), "utf8"));
    if (count > max) {
      errors.push(`${file} 回流了过多历史编号：${count} > ${max}`);
    }
  }

  return {
    schemaVersion: 1,
    ok: errors.length === 0,
    root: relative(process.cwd(), root) || ".",
    files: auditedFiles,
    discoveredInstructions,
    registeredInstructions: [...registeredSet],
    rules: policy.rules.map((rule) => ({
      id: rule.id,
      class: rule.class,
      matched: matchedRuleIds.has(rule.id),
      enforcedBy: rule.enforcedBy,
    })),
    activeRuleCount: rootRules.length,
    historicalReferences: Object.fromEntries(
      Object.keys(policy.maxHistoricalReferences).map((file) => [
        file,
        existsSync(join(root, file))
          ? countHistoricalReferences(readFileSync(join(root, file), "utf8"))
          : 0,
      ]),
    ),
    errors,
    warnings,
  };
}

export function formatPolicyReport(report) {
  const lines = [
    "# Agent policy audit",
    "",
    `status: ${report.ok ? "PASS" : "FAIL"}`,
    `active rules: ${report.activeRuleCount}`,
    `registered rules: ${report.rules.filter((rule) => rule.matched).length}/${report.rules.length}`,
    "",
    "## Context budgets",
    "",
  ];

  for (const file of report.files) {
    const percent = Math.round((file.bytes / file.budget) * 100);
    lines.push(
      `- ${file.file}: ${file.bytes} / ${file.budget} bytes (${percent}%)`,
    );
  }

  lines.push("", "## Rules", "");
  for (const rule of report.rules) {
    lines.push(
      `- ${rule.id}: ${rule.class}, ${rule.matched ? "registered" : "MISSING"}, ${rule.enforcedBy.join(", ")}`,
    );
  }

  if (report.warnings.length > 0) {
    lines.push("", "## Warnings", "");
    lines.push(...report.warnings.map((warning) => `- ${warning}`));
  }

  if (report.errors.length > 0) {
    lines.push("", "## Errors", "");
    lines.push(...report.errors.map((error) => `- ${error}`));
  }

  return `${lines.join("\n")}\n`;
}
