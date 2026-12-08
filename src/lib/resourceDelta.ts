import type { ResourceSnapshot } from '../types'

export interface RendererDelta {
  cpuMs: number
  memoryDeltaBytes: number
}

/** Pick the WebView2 renderer with the largest CPU-time delta. Workers share a
 * renderer process, so this is the closest available per-plugin CPU signal;
 * it still includes any UI drawing in the same process and window. */
export function selectRendererDelta(
  before: ResourceSnapshot | null,
  after: ResourceSnapshot | null,
): RendererDelta {
  if (!before || !after) return { cpuMs: 0, memoryDeltaBytes: 0 }
  const previous = new Map(before.processes.map((process) => [process.pid, process]))
  // A WebView2 child with an unreadable command line cannot be classified as
  // renderer. Prefer real renderers, then fall back to unknown WebView2
  // processes so the panel still gets a directional CPU delta.
  const renderers = after.processes.filter((process) => process.role === 'webview-renderer')
  const candidates = renderers.length
    ? renderers
    : after.processes.filter((process) => process.role === 'webview')
  let best = { cpuMs: 0, memoryDeltaBytes: 0 }
  for (const process of candidates) {
    const beforeProcess = previous.get(process.pid)
    if (!beforeProcess) continue
    const cpuMs = Math.max(0, process.cpuTimeMs - beforeProcess.cpuTimeMs)
    if (cpuMs > best.cpuMs) {
      best = {
        cpuMs,
        memoryDeltaBytes: process.privateBytes - beforeProcess.privateBytes,
      }
    }
  }
  return best
}
