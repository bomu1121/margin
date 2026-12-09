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
