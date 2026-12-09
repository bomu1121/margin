#!/usr/bin/env node
// Refresh display metadata in an existing catalog.json without touching any
// release block. Release signatures, zip URLs and sha256 stay byte-identical,
// so already-published packages keep verifying against their original key.

import { readFile, readdir, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";

function parseArgs(argv) {
  const args = { catalog: "", repos: "", out: "", check: false };
  for (let index = 0; index < argv.length; index += 1) {
    const token = argv[index];
    if (token === "--catalog") args.catalog = argv[++index] || "";
    else if (token === "--repos") args.repos = argv[++index] || "";
    else if (token === "--out") args.out = argv[++index] || "";
    else if (token === "--check") args.check = true;
    else if (token === "--help" || token === "-h") {
      console.log("node tools/enrich-catalog.mjs --catalog <catalog.json> --repos <dir> [--out <file>] [--check]");
      process.exit(0);
    } else {
      throw new Error(`未知参数：${token}`);
    }
  }
  if (!args.catalog || !args.repos) throw new Error("必须提供 --catalog 和 --repos");
  return args;
}

async function optionalJson(path) {
  try {
    return JSON.parse(await readFile(path, "utf8"));
  } catch (error) {
    if (error.code === "ENOENT") return null;
    throw error;
  }
}

async function localMetadata(reposRoot) {
  const byId = new Map();
  for (const child of await readdir(reposRoot, { withFileTypes: true })) {
    if (!child.isDirectory()) continue;
    const repo = join(reposRoot, child.name);
    const manifest = await optionalJson(join(repo, "plugin", "plugin.json"));
    if (!manifest?.id) continue;
    const meta = await optionalJson(join(repo, "catalog.meta.json"));
    if (!meta) continue;
    byId.set(manifest.id, { meta, manifest, repo: child.name });
  }
  return byId;
}

function strings(value) {
  return Array.isArray(value) ? value.filter((item) => typeof item === "string" && item.trim()) : [];
}

async function main() {
  const args = parseArgs(process.argv.slice(2));
  const catalog = await optionalJson(resolve(args.catalog));
  if (!catalog || !Array.isArray(catalog.plugins)) throw new Error("catalog.json 结构不正确");
  const local = await localMetadata(resolve(args.repos));

  const changes = [];
  const plugins = catalog.plugins.map((entry) => {
    const source = local.get(entry.id);
    if (!source) return entry;
    const { meta, manifest } = source;
    const next = { ...entry };
    const assign = (key, value) => {
      if (value === undefined || value === null || value === "") return;
      if (JSON.stringify(next[key]) === JSON.stringify(value)) return;
      next[key] = value;
    };
    assign("name", meta.name || manifest.name);
    assign("summary", meta.summary);
    assign("description", meta.description);
    assign("author", meta.author || manifest.author);
    assign("license", meta.license || manifest.license);
    assign("repository", meta.repository || manifest.repository);
    assign("categories", strings(meta.categories));
    assign("keywords", strings(meta.keywords));

    const screenshots = strings(meta.screenshots);
    if (screenshots.length) {
      const before = JSON.stringify(next.latest?.screenshots || []);
      const after = JSON.stringify(screenshots);
      if (before !== after) {
        next.latest = { ...next.latest, screenshots };
      }
    }

    const diff = Object.keys(next).filter((key) => JSON.stringify(next[key]) !== JSON.stringify(entry[key]));
    if (next.latest !== entry.latest) diff.push("latest.screenshots");
    if (diff.length) changes.push({ id: entry.id, repo: source.repo, fields: diff });
    return next;
  });

  // Only bump the timestamp when something actually changed, so a no-op run
  // stays byte-identical and does not force a pointless catalog re-sign.
  const generatedAt = changes.length ? new Date().toISOString() : catalog.generatedAt;
  const out = { ...catalog, generatedAt, plugins };
  if (args.check) {
    console.log(`[enrich] ${changes.length} 个插件有元数据更新`);
    for (const change of changes) console.log(`[enrich]   ${change.id}: ${change.fields.join(", ")}`);
    if (changes.length) process.exitCode = 1;
    return;
  }
  const target = resolve(args.out || args.catalog);
  await writeFile(target, `${JSON.stringify(out, null, 2)}\n`, "utf8");
  console.log(`[enrich] ${plugins.length} 个插件，更新 ${changes.length} 个 -> ${target}`);
  for (const change of changes) console.log(`[enrich]   ${change.id}: ${change.fields.join(", ")}`);
}

main().catch((error) => {
  console.error(`[enrich] ${error.message}`);
  process.exit(1);
});
