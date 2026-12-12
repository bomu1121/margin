import { loadPolicy, findRepoRoot, validatePolicy, formatPolicyReport } from "./lib/agent-policy.mjs";

const root = findRepoRoot();
const policy = loadPolicy(root);
const report = validatePolicy(root, policy);
const asJson = process.argv.includes("--json");

if (asJson) {
  process.stdout.write(`${JSON.stringify(report, null, 2)}\n`);
} else {
  process.stdout.write(formatPolicyReport(report));
}

if (!report.ok) {
  process.exitCode = 1;
}
