// Stable ResourcePane fixtures for offline panel development.
// Shapes mirror the host resource.read / resource.write capability results.

export interface ResourceProcess {
  pid: number
  name: string
  role: 'app' | 'webview-browser' | 'webview-renderer' | 'webview-gpu' | 'webview-utility' | 'webview' | 'helper' | string
  cpuPercent: number
  cpuTimeMs: number
  privateBytes: number
  workingSetBytes: number
  readBytes: number
  writtenBytes: number
  runTimeSecs: number
}

export interface ResourceHistoryPoint {
  timestamp: number
  machineCpuPercent: number
  privateBytes: number
  workingSetBytes: number
  processes: number
}

export interface ResourceSnapshot {
  sampledAt: number
  appPid: number
  uptimeSecs: number
  cpuCount: number
  processCpuPercent: number
  machineCpuPercent: number
  cpuTimeTotalMs: number
  privateBytes: number
  workingSetBytes: number
  readBytesTotal: number
  writtenBytesTotal: number
  readBytesPerSec: number
  writtenBytesPerSec: number
  systemCpuPercent: number
  systemMemoryTotal: number
  systemMemoryUsed: number
  processes: ResourceProcess[]
  history: ResourceHistoryPoint[]
}

export interface ResourceMetricSummary {
  pluginId: string
  runs: number
  okRuns: number
  failedRuns: number
  lastStartedAt: number
  lastError: string
  wallP50Ms: number
  wallP95Ms: number
  wallMaxMs: number
  bootP50Ms: number
  runP50Ms: number
  runP95Ms: number
  cpuP50Ms: number
  cpuP95Ms: number
  rendererCpuP50Ms: number
  rendererCpuP95Ms: number
  memoryDeltaP50Bytes: number
  rendererMemoryDeltaP50Bytes: number
  resultP50Bytes: number
  totalCpuMs: number
  totalReadBytes: number
  totalWriteBytes: number
}

export interface ResourceMetricRun {
  id: number
  pluginId: string
  commandId: string
  noteId?: string
  startedAt: number
  ok: boolean
  wallMs: number
  sourceMs: number
  workerBootMs: number
  runMs: number
  hostMs: number
  cpuMs: number
  rendererCpuMs: number
  readBytes: number
  writeBytes: number
  memoryDeltaBytes: number
  rendererMemoryDeltaBytes: number
  workerHeapBytes: number | null
  resultBytes: number
  error: string
}

export interface ResourcePanelSummary {
  pluginId: string
  panelId: string
  sessions: number
  ratedSessions: number
  totalOpenMs: number
  totalCpuMs: number
  totalRendererCpuMs: number
  cpuPerMinMs: number
  rendererCpuPerMinMs: number
  loadP50Ms: number
  durationP50Ms: number
  memoryDeltaP50Bytes: number
  rendererMemoryDeltaP50Bytes: number
  lastOpenedAt: number
  lastError: string
}

export interface ResourcePanelRun {
  id: number
  pluginId: string
  panelId: string
  noteId?: string
  openedAt: number
  durationMs: number
  loadMs: number
  cpuMs: number
  rendererCpuMs: number
  readBytes: number
  writeBytes: number
  memoryDeltaBytes: number
  rendererMemoryDeltaBytes: number
  error: string
}

export interface ResourcePluginBrief {
  id: string
  name: string
  version: string
  enabled: boolean
  error: string
  needsPermission: boolean
}

const now = 1_796_600_000_000

const processes: ResourceProcess[] = [
  { pid: 4012, name: 'msedgewebview2.exe', role: 'webview-renderer', cpuPercent: 3.2, cpuTimeMs: 41_280, privateBytes: 312 * 1024 * 1024, workingSetBytes: 356 * 1024 * 1024, readBytes: 96 * 1024 * 1024, writtenBytes: 28 * 1024 * 1024, runTimeSecs: 1_840 },
  { pid: 2244, name: 'msedgewebview2.exe', role: 'webview-gpu', cpuPercent: 1.1, cpuTimeMs: 9_040, privateBytes: 238 * 1024 * 1024, workingSetBytes: 276 * 1024 * 1024, readBytes: 21 * 1024 * 1024, writtenBytes: 8 * 1024 * 1024, runTimeSecs: 1_840 },
  { pid: 7016, name: 'msedgewebview2.exe', role: 'webview-browser', cpuPercent: 0.9, cpuTimeMs: 6_220, privateBytes: 84 * 1024 * 1024, workingSetBytes: 186 * 1024 * 1024, readBytes: 18 * 1024 * 1024, writtenBytes: 6 * 1024 * 1024, runTimeSecs: 1_840 },
  { pid: 3310, name: 'wensu.exe', role: 'app', cpuPercent: 1.8, cpuTimeMs: 17_440, privateBytes: 36 * 1024 * 1024, workingSetBytes: 82 * 1024 * 1024, readBytes: 42 * 1024 * 1024, writtenBytes: 15 * 1024 * 1024, runTimeSecs: 1_840 },
  { pid: 8820, name: 'msedgewebview2.exe', role: 'webview-utility', cpuPercent: 0.4, cpuTimeMs: 1_580, privateBytes: 16 * 1024 * 1024, workingSetBytes: 48 * 1024 * 1024, readBytes: 2 * 1024 * 1024, writtenBytes: 1 * 1024 * 1024, runTimeSecs: 1_830 },
  { pid: 9980, name: 'msedgewebview2.exe', role: 'webview', cpuPercent: 0, cpuTimeMs: 31, privateBytes: 3 * 1024 * 1024, workingSetBytes: 13 * 1024 * 1024, readBytes: 0, writtenBytes: 0, runTimeSecs: 1_830 },
]

const history: ResourceHistoryPoint[] = Array.from({ length: 12 }, (_, index) => ({
  timestamp: now - (11 - index) * 2_000,
  machineCpuPercent: 6.2 + (index % 4) * 0.8,
  privateBytes: (640 + (index % 5) * 14) * 1024 * 1024,
  workingSetBytes: (930 + (index % 6) * 18) * 1024 * 1024,
  processes: 6,
}))

export const resourceSnapshot: ResourceSnapshot = {
  sampledAt: now,
  appPid: 3310,
  uptimeSecs: 1_840,
  cpuCount: 24,
  processCpuPercent: 7.4,
  machineCpuPercent: 0.31,
  cpuTimeTotalMs: 75_662,
  privateBytes: processes.reduce((sum, item) => sum + item.privateBytes, 0),
  workingSetBytes: processes.reduce((sum, item) => sum + item.workingSetBytes, 0),
  readBytesTotal: 179 * 1024 * 1024,
  writtenBytesTotal: 58 * 1024 * 1024,
  readBytesPerSec: 18_240,
  writtenBytesPerSec: 4_120,
  systemCpuPercent: 8.4,
  systemMemoryTotal: 63.43 * 1024 * 1024 * 1024,
  systemMemoryUsed: 32.4 * 1024 * 1024 * 1024,
  processes,
  history,
}

export const resourceMetricSummaries: ResourceMetricSummary[] = [
  {
    pluginId: 'gitpane.workbench',
    runs: 7,
    okRuns: 7,
    failedRuns: 0,
    lastStartedAt: now - 180_000,
    lastError: '',
    wallP50Ms: 42,
    wallP95Ms: 68,
    wallMaxMs: 72,
    bootP50Ms: 7,
    runP50Ms: 34,
    runP95Ms: 58,
    cpuP50Ms: 64,
    cpuP95Ms: 118,
    rendererCpuP50Ms: 12,
    rendererCpuP95Ms: 22,
    memoryDeltaP50Bytes: 1.8 * 1024 * 1024,
    rendererMemoryDeltaP50Bytes: 920 * 1024,
    resultP50Bytes: 1_420,
    totalCpuMs: 482,
    totalReadBytes: 3.1 * 1024 * 1024,
    totalWriteBytes: 1.2 * 1024 * 1024,
  },
  {
    pluginId: 'weekpane.workbench',
    runs: 3,
    okRuns: 3,
    failedRuns: 0,
    lastStartedAt: now - 240_000,
    lastError: '',
    wallP50Ms: 58,
    wallP95Ms: 91,
    wallMaxMs: 94,
    bootP50Ms: 8,
    runP50Ms: 49,
    runP95Ms: 82,
    cpuP50Ms: 79,
    cpuP95Ms: 95,
    rendererCpuP50Ms: 16,
    rendererCpuP95Ms: 32,
    memoryDeltaP50Bytes: 3 * 1024 * 1024,
    rendererMemoryDeltaP50Bytes: 1.2 * 1024 * 1024,
    resultP50Bytes: 86,
    totalCpuMs: 253,
    totalReadBytes: 1.56 * 1024 * 1024,
    totalWriteBytes: 484 * 1024,
  },
]

export const resourceMetricRuns: ResourceMetricRun[] = [
  {
    id: 700,
    pluginId: 'gitpane.workbench',
    commandId: 'summary',
    noteId: 'yn-fixture',
    startedAt: now - 12_000,
    ok: true,
    wallMs: 34,
    sourceMs: 2,
    workerBootMs: 7,
    runMs: 22,
    hostMs: 21,
    cpuMs: 74,
    rendererCpuMs: 8,
    readBytes: 520 * 1024,
    writeBytes: 160 * 1024,
    memoryDeltaBytes: 2 * 1024 * 1024,
    rendererMemoryDeltaBytes: 600 * 1024,
    workerHeapBytes: null,
    resultBytes: 86,
    error: '',
  },
  {
    id: 701,
    pluginId: 'weekpane.workbench',
    commandId: 'generate',
    noteId: 'yn-fixture',
    startedAt: now - 73_000,
    ok: true,
    wallMs: 58,
    sourceMs: 3,
    workerBootMs: 8,
    runMs: 49,
    hostMs: 44,
    cpuMs: 79,
    rendererCpuMs: 16,
    readBytes: 640 * 1024,
    writeBytes: 220 * 1024,
    memoryDeltaBytes: 3 * 1024 * 1024,
    rendererMemoryDeltaBytes: 1.2 * 1024 * 1024,
    workerHeapBytes: null,
    resultBytes: 96,
    error: '',
  },
]

export const resourcePanelSummaries: ResourcePanelSummary[] = [
  {
    pluginId: 'gitpane.workbench',
    panelId: 'workbench',
    sessions: 3,
    ratedSessions: 2,
    totalOpenMs: 18_410,
    totalCpuMs: 1_480,
    totalRendererCpuMs: 322,
    cpuPerMinMs: 4_820,
    rendererCpuPerMinMs: 1_070,
    loadP50Ms: 71,
    durationP50Ms: 7_010,
    memoryDeltaP50Bytes: 43.3 * 1024 * 1024,
    rendererMemoryDeltaP50Bytes: -1.69 * 1024 * 1024,
    lastOpenedAt: now - 190_000,
    lastError: '',
  },
]

export const resourcePanelRuns: ResourcePanelRun[] = [
  {
    id: 900,
    pluginId: 'gitpane.workbench',
    panelId: 'workbench',
    noteId: '',
    openedAt: now - 190_000,
    durationMs: 7_010,
    loadMs: 71,
    cpuMs: 563,
    rendererCpuMs: 125,
    readBytes: 3.24 * 1024 * 1024,
    writeBytes: 1.29 * 1024 * 1024,
    memoryDeltaBytes: 43.3 * 1024 * 1024,
    rendererMemoryDeltaBytes: -1.69 * 1024 * 1024,
    error: '',
  },
]

export const resourcePlugins: ResourcePluginBrief[] = [
  { id: 'gitpane.workbench', name: 'GitPane', version: '0.2.0', enabled: true, error: '', needsPermission: false },
  { id: 'weekpane.workbench', name: 'WeekPane', version: '0.2.1', enabled: true, error: '', needsPermission: false },
  { id: 'resourcepane.workbench', name: 'ResourcePane', version: '0.2.0', enabled: true, error: '', needsPermission: false },
]

export const resourceFixtures = {
  snapshot: resourceSnapshot,
  metricSummaries: resourceMetricSummaries,
  metricRuns: resourceMetricRuns,
  panelSummaries: resourcePanelSummaries,
  panelRuns: resourcePanelRuns,
  plugins: resourcePlugins,
}
