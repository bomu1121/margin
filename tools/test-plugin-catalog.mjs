import assert from "node:assert/strict";
import { resolveCatalogState, formatCatalogDate, compareCatalogVersions } from "../src/lib/pluginCatalog.ts";

const base = { compatible: true, minAppVersion: "0.1.0" };

assert.deepEqual(
  resolveCatalogState({ ...base, marketVersion: "0.2.0", installedVersion: null }),
  { key: "install", label: "未安装", tone: "off" }
);

assert.deepEqual(
  resolveCatalogState({ ...base, marketVersion: "0.3.0", installedVersion: "0.2.0" }),
  { key: "update", label: "可更新 v0.3.0", tone: "warn" }
);

assert.deepEqual(
  resolveCatalogState({ ...base, marketVersion: "0.2.0", installedVersion: "0.2.0" }),
  { key: "installed", label: "已安装 v0.2.0", tone: "on" }
);

const ahead = resolveCatalogState({ ...base, marketVersion: "0.1.0", installedVersion: "0.3.0" });
assert.equal(ahead.key, "ahead");
assert.equal(ahead.label, "本地 v0.3.0 · 市场 v0.1.0");
assert.equal(ahead.tone, "warn");

assert.deepEqual(
  resolveCatalogState({ marketVersion: "0.2.0", installedVersion: null, compatible: false, minAppVersion: "0.5.0" }),
  { key: "incompatible", label: "需文溯 0.5.0", tone: "bad" }
);

assert.equal(compareCatalogVersions("0.10.0", "0.9.0"), 1);
assert.equal(compareCatalogVersions("1.0.0", "1.0.0"), 0);
assert.equal(compareCatalogVersions("0.2", "0.2.1"), -1);

assert.equal(formatCatalogDate("2026-12-09T01:38:42Z"), "2026-12-09");
assert.equal(formatCatalogDate(""), "未声明");
assert.equal(formatCatalogDate("not-a-date"), "未声明");

console.log("plugin catalog: 12 cases passed");
