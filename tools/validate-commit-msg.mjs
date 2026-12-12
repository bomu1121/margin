import { readFileSync } from "node:fs";

const TYPES = new Set([
  "feat",
  "fix",
  "refactor",
  "perf",
  "docs",
  "test",
  "chore",
]);

export function validateCommitMessage(message) {
  const errors = [];
  const subject = message.split(/\r?\n/, 1)[0]?.trim() ?? "";
  const match = /^([a-z]+)(?:\(([a-z0-9-]+)\))?: (.+)$/.exec(subject);

  if (!match) {
    errors.push("首行必须使用 <type>(<scope>): <主题>");
    return { ok: false, subject, errors };
  }

  const [, type, scope, title] = match;
  if (!TYPES.has(type)) {
    errors.push(`不支持的 type：${type}`);
  }
  if (!scope) {
    errors.push("必须填写 scope");
  }
  const length = Array.from(title).length;
  if (length > 40) {
    errors.push(`主题超过 40 个字符：${length}`);
  }
  if (/[。.!！]$/.test(title)) {
    errors.push("主题末尾不要加句号或感叹号");
  }
  if (/\p{Extended_Pictographic}/u.test(subject)) {
    errors.push("提交主题不要使用 emoji");
  }

  return {
    ok: errors.length === 0,
    subject,
    type,
    scope,
    title,
    titleLength: length,
    errors,
  };
}

function cli() {
  const args = process.argv.slice(2);
  const messageFlag = args.indexOf("--message");
  let message;

  if (messageFlag !== -1) {
    message = args[messageFlag + 1];
  } else if (args[0]) {
    message = readFileSync(args[0], "utf8");
  } else {
    process.stderr.write(
      "usage: npm run check:commit-msg -- --message \"feat(scope): 主题\"\n",
    );
    process.exit(2);
  }

  const result = validateCommitMessage(message ?? "");
  if (!result.ok) {
    process.stderr.write(`${result.errors.join("\n")}\n`);
    process.exit(1);
  }
  process.stdout.write(`commit message OK: ${result.subject}\n`);
}

if (process.argv[1]?.endsWith("validate-commit-msg.mjs")) {
  cli();
}
