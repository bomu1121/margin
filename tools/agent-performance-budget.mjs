import {
  existsSync,
  readFileSync,
  readdirSync,
  writeFileSync,
} from "node:fs";
import { gzipSync } from "node:zlib";
import { join } from "node:path";
import {
  findRepoRoot,
  loadPolicy,
  readJson,
  validatePolicy,
} from "./lib/agent-policy.mjs";

export const PERFORMANCE_PATH = ".agents/performance-budget.json";

function findAssetFiles(root, extension) {
  const assetsDir = join(root, "dist/assets");
  if (!existsSync(assetsDir)) {
    throw new Error("dist/assets 不存在；先运行 npm run build");
  }
  return readdirSync(assetsDir)
    .filter((name) => name.endsWith(extension))
    .map((name) => join(assetsDir, name));
}

function fileSizes(path) {
  const bytes = readFileSync(path);
  return {
    rawBytes: bytes.byteLength,
    gzipBytes: gzipSync(bytes, { level: 9 }).byteLength,
  };
}

function sumSizes(paths) {
  let rawBytes = 0;
  let gzipBytes = 0;
  for (const path of paths) {
    const sizes = fileSizes(path);
    rawBytes += sizes.rawBytes;
    gzipBytes += sizes.gzipBytes;
  }
  return { rawBytes, gzipBytes };
}

function findMain(paths, extension) {
  const matches = paths.filter((path) => {
    const name = path.split(/[\\/]/).at(-1);
    return name.startsWith(`main-`) && name.endsWith(extension);
  });
  if (matches.length !== 1) {
    throw new Error(
      `期望恰好一个 main${extension}，实际 ${matches.length} 个`,
    );
  }
  return matches[0];
}

export function captureStaticBudget(root) {
  const jsFiles = findAssetFiles(root, ".js");
  const cssFiles = findAssetFiles(root, ".css");
  const mainJs = findMain(jsFiles, ".js");
  const mainCss = findMain(cssFiles, ".css");

  return {
    capturedAt: new Date().toISOString(),
    samples: {
      mainJs: fileSizes(mainJs),
      mainCss: fileSizes(mainCss),
      allJs: sumSizes(jsFiles),
      allCss: sumSizes(cssFiles),
    },
  };
}

function limit(baseline, tolerancePercent) {
  return Math.floor(baseline * (1 + tolerancePercent / 100));
}

export function compareStaticBudget(config, current) {
  const errors = [];
  const samples = config.staticBudget?.samples ?? {};
  const compared = {};

  for (const [name, baseline] of Object.entries(samples)) {
    if (!baseline || baseline.rawBytes === null || baseline.gzipBytes === null) {
      errors.push(`静态预算未捕获：${name}`);
      continue;
    }
    const actual = current.samples[name];
    compared[name] = {};
    for (const metric of ["rawBytes", "gzipBytes"]) {
      const maximum = limit(baseline[metric], config.tolerancePercent);
      compared[name][metric] = {
        baseline: baseline[metric],
        actual: actual[metric],
        maximum,
      };
      if (actual[metric] > maximum) {
        errors.push(
          `${name}.${metric} 超预算：${actual[metric]} > ${maximum}`,
        );
      }
    }
  }

  return {
    ok: errors.length === 0,
    tolerancePercent: config.tolerancePercent,
    compared,
    errors,
  };
}

function contextBytes(root) {
  const policy = loadPolicy(root);
  const report = validatePolicy(root, policy);
  return {
    ok: report.ok,
    errors: report.errors,
    files: report.files,
  };
}

function captureCommand(root, args) {
  const path = join(root, PERFORMANCE_PATH);
  const config = readJson(path);
  config.staticBudget = captureStaticBudget(root);
  writeFileSync(path, `${JSON.stringify(config, null, 2)}\n`);
  process.stdout.write(
    `static performance budget captured: ${JSON.stringify(config.staticBudget.samples)}\n`,
  );
}

function checkCommand(root, args) {
  const path = join(root, PERFORMANCE_PATH);
  const config = readJson(path);
  const current = captureStaticBudget(root);
  const comparison = compareStaticBudget(config, current);
  const contexts = contextBytes(root);
  const report = {
    ok: comparison.ok && contexts.ok,
    tolerancePercent: config.tolerancePercent,
    static: comparison,
    context: contexts,
  };

  if (args.includes("--json")) {
    process.stdout.write(`${JSON.stringify(report, null, 2)}\n`);
  } else {
    const lines = [
      "# Performance budget",
      "",
      `status: ${report.ok ? "PASS" : "FAIL"}`,
      `tolerance: ${config.tolerancePercent}%`,
      "",
      "## Build assets",
      "",
    ];
    for (const [name, metrics] of Object.entries(comparison.compared)) {
      for (const [metric, values] of Object.entries(metrics)) {
        lines.push(
          `- ${name}.${metric}: ${values.actual} / ${values.maximum} (baseline ${values.baseline})`,
        );
      }
    }
    lines.push("", "## Agent context", "");
    for (const file of contexts.files) {
      lines.push(`- ${file.file}: ${file.bytes} / ${file.budget}`);
    }
    const errors = [...comparison.errors, ...contexts.errors];
    if (errors.length > 0) {
      lines.push("", "## Errors", "", ...errors.map((error) => `- ${error}`));
    }
    process.stdout.write(`${lines.join("\n")}\n`);
  }

  if (!report.ok) {
    process.exitCode = 1;
  }
}

export function median(values) {
  const sorted = [...values].sort((left, right) => left - right);
  const middle = Math.floor(sorted.length / 2);
  return sorted.length % 2 === 0
    ? (sorted[middle - 1] + sorted[middle]) / 2
    : sorted[middle];
}

export function compareRuntimeBudget(config, current) {
  const errors = [];
  const compared = {};
  const tolerancePercent = config.runtimeTolerancePercent ??
    config.tolerancePercent;
  const budget = current.profile
    ? config.runtimeBudget?.profiles?.[current.profile]
    : config.runtimeBudget;
  if (!budget) {
    return {
      ok: false,
      profile: current.profile ?? null,
      tolerancePercent,
      compared,
      errors: [`运行时预算未捕获：profile ${current.profile}`],
    };
  }
  for (const [name, baseline] of Object.entries(
    budget.samples ?? {},
  )) {
    if (baseline === null) {
      errors.push(`运行时预算未捕获：${name}`);
      continue;
    }
    const maximum = limit(baseline, tolerancePercent);
    compared[name] = {
      baseline,
      actual: current.samples[name],
      maximum,
    };
    if (current.samples[name] > maximum) {
      errors.push(
        `runtime.${name} 超预算：${current.samples[name]} > ${maximum}`,
      );
    }
  }
  return {
    ok: errors.length === 0,
    profile: current.profile ?? null,
    tolerancePercent,
    compared,
    errors,
  };
}

if (process.argv[1]?.endsWith("agent-performance-budget.mjs")) {
  const root = findRepoRoot();
  if (process.argv.includes("--capture")) {
    captureCommand(root, process.argv.slice(2));
  } else {
    checkCommand(root, process.argv.slice(2));
  }
}
