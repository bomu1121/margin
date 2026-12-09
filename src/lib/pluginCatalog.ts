/**
 * Market entries carry an ISO timestamp from the release that produced them.
 * Show a stable local date instead of the raw timestamp; a missing or broken
 * value must read as "not declared" rather than "Invalid Date".
 */
export function formatCatalogDate(value: string | null | undefined): string {
  const text = (value ?? "").trim()
  if (!text) return "未声明"
  const date = new Date(text)
  if (Number.isNaN(date.getTime())) return "未声明"
  const year = date.getFullYear()
  const month = String(date.getMonth() + 1).padStart(2, "0")
  const day = String(date.getDate()).padStart(2, "0")
  return `${year}-${month}-${day}`
}

export type CatalogStateKey = "install" | "update" | "installed" | "ahead" | "incompatible";

export interface CatalogState {
  key: CatalogStateKey;
  label: string;
  tone: "on" | "warn" | "bad" | "off";
}

/**
 * Compare the published market version with the installed one.
 *
 * "ahead" exists because the index can lag behind a local build: showing only
 * "已安装" would tell the user the market has nothing newer when in fact the
 * market is older and the install button would downgrade the plugin.
 */
export function resolveCatalogState(input: {
  marketVersion: string;
  installedVersion: string | null;
  compatible: boolean;
  minAppVersion: string;
}): CatalogState {
  if (!input.compatible) {
    return { key: "incompatible", label: `需文溯 ${input.minAppVersion}`, tone: "bad" };
  }
  const installed = input.installedVersion;
  if (!installed) return { key: "install", label: "未安装", tone: "off" };
  const order = compareCatalogVersions(input.marketVersion, installed);
  if (order > 0) {
    return { key: "update", label: `可更新 v${input.marketVersion}`, tone: "warn" };
  }
  if (order < 0) {
    return {
      key: "ahead",
      label: `本地 v${installed} · 市场 v${input.marketVersion}`,
      tone: "warn",
    };
  }
  return { key: "installed", label: `已安装 v${installed}`, tone: "on" };
}

export function compareCatalogVersions(left: string, right: string): number {
  const parse = (value: string) =>
    String(value || "").split(".").map((part) => Number.parseInt(part, 10) || 0);
  const a = parse(left);
  const b = parse(right);
  for (let index = 0; index < 3; index += 1) {
    const x = a[index] || 0;
    const y = b[index] || 0;
    if (x !== y) return x > y ? 1 : -1;
  }
  return 0;
}
