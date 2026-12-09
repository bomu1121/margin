#!/usr/bin/env node
// Compare the published market catalog with the plugin checkouts on disk.
// It reports version drift and missing display metadata; it never downloads,
// rebuilds or signs a package.

import { readFile, readdir } from "node:fs/promises";
import { join, resolve } from "node:path";

const DEFAULT_URL = "https://cdn.jsdelivr.net/gh/bomu1121/wensu-plugins@main/catalog.json";

function parseArgs(argv) {
  const args = { repos: "", url: process.env.WENSU_CATALOG_URL || DEFAULT_URL, json: false };
  for (let index = 0; index < argv.length; index += 1) {
    const token = argv[index];
    if (token === "--repos") args.repos = argv[++index] || "";
    else if (token === "--url") args.url = argv[++index] || "";
    else if (token === "--json") args.json = true;
    else if (token === "--help" || token === "-h") {
      console.log("node tools/check-catalog-freshness.mjs --repos <dir> [--url <catalog.json>] [--json]");
      process.exit(0);
    } else {
      throw new Error(`未知参数：${token}`);
    }
  }
  if (!args.repos) throw new Error("必须提供 --repos");
  return args;
}

async function readJson(path) {
  return JSON.parse(await readFile(path, "utf8"));
}

async function optionalJson(path) {
  try {
    return await readJson(path);
  } catch (error) {
    if (error.code === "ENOENT") return null;
    throw error;
  }
}

function registryVersion(value) {
  const entries = Array.isArray(value) ? value : value?.plugins;
  if (!Array.isArray(entries)) return "";
  let best = "";
  for (const entry of entries) {
    if (typeof entry?.version === "string" && compareVersion(entry.version, best) > 0) best = entry.version;
  }
  return best;
}

function compareVersion(left, right) {
  const parse = (value) => String(value || "").split(".").map((part) => Number.parseInt(part, 10) || 0);
  const a = parse(left);
  const b = parse(right);
  for (let index = 0; index < 3; index += 1) {
    const x = a[index] || 0;
    const y = b[index] || 0;
    if (x !== y) return x > y ? 1 : -1;
  }
  return 0;
}

async function localPlugins(reposRoot) {
  const found = [];
  for (const child of await readdir(reposRoot, { withFileTypes: true })) {
    if (!child.isDirectory()) continue;
    const repo = join(reposRoot, child.name);
    const manifest = await optionalJson(join(repo, "plugin", "plugin.json"));
    if (!manifest?.id) continue;
    const registry = await optionalJson(join(repo, "dist", "registry.json"));
    const meta = await optionalJson(join(repo, "catalog.meta.json"));
    found.push({
      repo: child.name,
      id: manifest.id,
      manifestVersion: String(manifest.version || ""),
      registryVersion: registryVersion(registry),
      hasMeta: Boolean(meta),
      categories: Array.isArray(meta?.categories) ? meta.categories : [],
      keywords: Array.isArray(meta?.keywords) ? meta.keywords : [],
    });
  }
  return found.sort((a, b) => a.id.localeCompare(b.id));
}

async function main() {
  const args = parseArgs(process.argv.slice(2));
  let catalog;
  if (/^https?:\/\//i.test(args.url)) {
    let response;
    try {
      response = await fetch(args.url, {
        headers: { "user-agent": "wensu-catalog-check" },
        signal: AbortSignal.timeout(20000),
      });
    } catch (error) {
      const cause = error.cause?.code || error.cause?.message || error.message;
      throw new Error(`无法连接 ${args.url}（${cause}）；可先设置 HTTPS_PROXY，或用 --url 指向已下载的 catalog.json`);
    }
    if (!response.ok) throw new Error(`索引请求失败：HTTP ${response.status}`);
    catalog = await response.json();
  } else {
    catalog = await readJson(resolve(args.url));
  }
  const published = new Map();
  for (const entry of Array.isArray(catalog?.plugins) ? catalog.plugins : []) {
    if (entry?.id) published.set(entry.id, entry);
  }
  const report = [];
  for (const local of await localPlugins(resolve(args.repos))) {
    const entry = published.get(local.id);
    const issues = [];
    if (!local.hasMeta) issues.push("缺少 catalog.meta.json");
    if (!local.categories.length) issues.push("没有分类");
    if (!local.keywords.length) issues.push("没有关键词");
    if (!local.registryVersion) issues.push("缺少 dist/registry.json（未打包）");
    else if (compareVersion(local.registryVersion, local.manifestVersion) !== 0) {
      issues.push(`registry ${local.registryVersion} 与清单 ${local.manifestVersion} 不一致`);
    }
    if (!entry) {
      issues.push("市场索引里没有这个插件");
    } else {
      const marketVersion = String(entry.latest?.version || "");
      if (compareVersion(local.manifestVersion, marketVersion) > 0) {
        issues.push(`本地 ${local.manifestVersion} 比市场 ${marketVersion} 新，索引未刷新`);
      } else if (compareVersion(local.manifestVersion, marketVersion) < 0) {
        issues.push(`市场 ${marketVersion} 比本地清单 ${local.manifestVersion} 新`);
      }
      if (!Array.isArray(entry.categories) || !entry.categories.length) {
        issues.push("市场条目没有分类（索引需重建）");
      }
      if (!entry.latest?.publishedAt) issues.push("市场条目没有发布时间");
    }
    report.push({ id: local.id, repo: local.repo, market: entry?.latest?.version || "", local: local.manifestVersion, issues });
  }
  if (args.json) {
    console.log(JSON.stringify({ url: args.url, generatedAt: catalog?.generatedAt || "", plugins: report }, null, 2));
  } else {
    console.log(`索引 ${args.url}`);
    console.log(`生成时间 ${catalog?.generatedAt || "未声明"}，${published.size} 个插件`);
    for (const item of report) {
      const head = `${item.id} 本地 ${item.local || "?"} / 市场 ${item.market || "缺失"}`;
      console.log(`\n${head}`);
      if (!item.issues.length) console.log("  一致");
      for (const issue of item.issues) console.log(`  - ${issue}`);
    }
  }
  const drifted = report.filter((item) => item.issues.length);
  if (drifted.length) {
    console.log(`\n${drifted.length}/${report.length} 个插件需要刷新索引或补齐元数据`);
    process.exitCode = 1;
  }
}

main().catch((error) => {
  console.error(`[catalog-check] ${error.message}`);
  process.exit(1);
});
