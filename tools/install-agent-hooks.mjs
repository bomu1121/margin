import { execFileSync } from "node:child_process";

execFileSync("git", ["config", "core.hooksPath", ".githooks"], {
  stdio: "inherit",
});

process.stdout.write(
  "agent hooks enabled: core.hooksPath=.githooks (commit-msg, pre-push)\n",
);
