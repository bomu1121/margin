import * as api from './api'
import { selectRendererDelta } from './resourceDelta'
import type { ResourceSnapshot } from '../types'

export interface PanelMetricSession {
  pluginId: string
  panelId: string
  noteId: string
  openedAt: number
  clock: number
  loadMs: number
  before: Promise<ResourceSnapshot | null>
  finished: boolean
}

export function startPanelMetric(
  pluginId: string,
  panelId: string,
  noteId = '',
): PanelMetricSession {
  return {
    pluginId,
    panelId,
    noteId,
    openedAt: Date.now(),
    clock: performance.now(),
    loadMs: 0,
    before: api.resourceSnapshot(true).catch(() => null),
    finished: false,
  }
}

export function markPanelMetricLoaded(session: PanelMetricSession | null): void {
  if (!session || session.loadMs) return
  session.loadMs = Math.max(0, Math.round(performance.now() - session.clock))
}

export function finishPanelMetric(session: PanelMetricSession | null, error = ''): void {
  if (!session || session.finished) return
  session.finished = true
  const durationMs = Math.max(0, Math.round(performance.now() - session.clock))
  // Older plugins may never emit pane:hydrated; keep their metric meaningful.
  if (!session.loadMs) session.loadMs = durationMs
  void (async () => {
    const before = await session.before
    const after = await api.resourceSnapshot(true).catch(() => null)
    const renderer = selectRendererDelta(before, after)
    await api
      .pluginPanelMetricsRecord({
        pluginId: session.pluginId,
        panelId: session.panelId,
        noteId: session.noteId,
        openedAt: session.openedAt,
        durationMs,
        loadMs: session.loadMs,
        cpuMs: Math.max(
          0,
          before && after ? after.cpuTimeTotalMs - before.cpuTimeTotalMs : 0,
        ),
        rendererCpuMs: renderer.cpuMs,
        readBytes: Math.max(
          0,
          before && after ? after.readBytesTotal - before.readBytesTotal : 0,
        ),
        writeBytes: Math.max(
          0,
          before && after ? after.writtenBytesTotal - before.writtenBytesTotal : 0,
        ),
        memoryDeltaBytes:
          before && after ? after.privateBytes - before.privateBytes : 0,
        rendererMemoryDeltaBytes: renderer.memoryDeltaBytes,
        error,
      })
      .catch(() => {})
  })()
}
