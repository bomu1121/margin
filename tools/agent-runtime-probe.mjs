import { join } from "node:path";
import { writeFileSync } from "node:fs";
import { connectCdp, sleep } from "./lib/cdp.mjs";
import {
  PERFORMANCE_PATH,
  compareRuntimeBudget,
  median,
} from "./agent-performance-budget.mjs";
import { findRepoRoot, readJson } from "./lib/agent-policy.mjs";

const root = findRepoRoot();
const args = process.argv.slice(2);
const capture = args.includes("--capture");
const runsAt = args.indexOf("--runs");
const config = readJson(join(root, PERFORMANCE_PATH));
const runs = runsAt === -1 ? config.runtimeBudget.runs : Number(args[runsAt + 1]);

if (!Number.isInteger(runs) || runs < 1 || runs > 10) {
  throw new Error("--runs 必须是 1–10 的整数");
}

const cdp = await connectCdp(Number(process.env.CDP_PORT || 9222));
await cdp.send("Page.enable");
await cdp.send("Runtime.enable");
await cdp.send("Performance.enable");
await cdp.send("HeapProfiler.enable");
const profile = await cdp.evaluate(
  `location.host === 'tauri.localhost' ? 'installed' : 'dev'`,
);
const route = config.runtimeBudget.route || "/settings/about";
const metricNames = [
  "domContentLoadedMs",
  "loadEventMs",
  "nodes",
  "jsHeapUsedBytes",
  "resourceCount",
  "resourceTransferBytes",
];

async function metricMap() {
  const { metrics } = await cdp.send("Performance.getMetrics");
  return Object.fromEntries(metrics.map((metric) => [metric.name, metric.value]));
}

async function waitForShell(timeoutMs = 20_000) {
  const started = Date.now();
  while (Date.now() - started < timeoutMs) {
    const ready = await cdp.evaluate(
      `document.readyState === 'complete' && Boolean(document.querySelector('.shell-app'))`,
    ).catch(() => false);
    if (ready) return;
    await sleep(100);
  }
  throw new Error("等待 .shell-app 超时");
}

async function waitForStableDom(timeoutMs = 15_000) {
  const started = Date.now();
  let previous = -1;
  let stable = 0;
  while (Date.now() - started < timeoutMs) {
    const nodes = await cdp.evaluate(
      `document.getElementsByTagName('*').length`,
    );
    if (previous >= 0 && Math.abs(nodes - previous) <= 4) stable += 1;
    else stable = 0;
    previous = nodes;
    if (stable >= 3) return nodes;
    await sleep(200);
  }
  throw new Error(`DOM 未稳定，最后节点数 ${previous}`);
}

const samples = [];
for (let run = 1; run <= runs; run += 1) {
  await cdp.evaluate(`location.hash = ${JSON.stringify(`#${route}`)}`);
  await cdp.send("Page.reload", { ignoreCache: false });
  await waitForShell();
  const nodes = await waitForStableDom();
  await sleep(500);

  const pageState = await cdp.evaluate(`(() => {
    const entry = performance.getEntriesByType('navigation')[0]
    const resources = performance.getEntriesByType('resource')
    return {
      domContentLoadedMs: Math.round(entry?.domContentLoadedEventEnd || 0),
      loadEventMs: Math.round(entry?.loadEventEnd || 0),
      resourceCount: resources.length,
      resourceTransferBytes: resources.reduce((sum, item) => sum + (item.transferSize || 0), 0),
    }
  })()`);
  await cdp.send("HeapProfiler.collectGarbage");
  await sleep(250);
  const metrics = await metricMap();
  samples.push({
    run,
    domContentLoadedMs: pageState.domContentLoadedMs,
    loadEventMs: pageState.loadEventMs,
    nodes,
    jsHeapUsedBytes: Math.round(metrics.JSHeapUsedSize ?? 0),
    resourceCount: pageState.resourceCount,
    resourceTransferBytes: pageState.resourceTransferBytes,
  });
  process.stdout.write(`${JSON.stringify(samples.at(-1))}\n`);
}
cdp.close();

const current = {
  capturedAt: new Date().toISOString(),
  runs,
  profile,
  route,
  samples: Object.fromEntries(
    metricNames.map((name) => [
      name,
      Math.round(median(samples.map((sample) => sample[name]))),
    ]),
  ),
  raw: samples,
};

if (capture) {
  config.runtimeBudget.profiles ??= {};
  config.runtimeBudget.profiles[profile] = current;
  writeFileSync(join(root, PERFORMANCE_PATH), `${JSON.stringify(config, null, 2)}\n`);
  process.stdout.write(
    `runtime performance budget captured (${profile}): ${JSON.stringify(current.samples)}\n`,
  );
} else {
  const result = compareRuntimeBudget(config, current);
  process.stdout.write(`${JSON.stringify({ ...result, samples: current.samples }, null, 2)}\n`);
  if (!result.ok) process.exitCode = 1;
}
