<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, reactive, ref, watch } from 'vue'
import { ExternalLink, LoaderCircle, RefreshCw, Save, Sparkles, X } from 'lucide-vue-next'

import * as api from '../lib/api'
import { requestPluginBrowserOpen } from '../lib/browserOpen'
import {
  finishPanelMetric,
  markPanelMetricLoaded,
  startPanelMetric,
  type PanelMetricSession,
} from '../lib/panelMetrics'
import { appearance, resolvedMode } from '../stores/appearance'
import { library, loadLibrary } from '../stores/library'
import {
  getCapability,
  missingCapabilityPermissions,
  type PanelCapability,
} from '../lib/pluginCapabilities'
import type { MapContext, PluginInfo, PluginPanel } from '../types'

// Re-entering /gitpane remounts this host. Remembering the resolved loopback
// URL lets the iframe start in the same frame as the route. The workbench views
// keep their matching skeleton on top until the plugin reports a data-backed
// first paint, so a cold start never shows a blank/black iframe in between.
const WORKBENCH_SRC = new Map<string, string>()

const props = withDefaults(
  defineProps<{
    plugin: PluginInfo
    panel: PluginPanel
    params: Record<string, string | number | boolean>
    noteId?: string
    embedded?: boolean
    active?: boolean
  }>(),
  { active: true },
)

const emit = defineEmits<{
  close: []
  painted: []
  'fixed-state': [state: { url: string; fixed: boolean }]
}>()

const values = reactive<Record<string, string | number | boolean>>({})
for (const [key, value] of Object.entries(props.plugin.settingsValues || {})) {
  if (typeof value === 'string' || typeof value === 'number' || typeof value === 'boolean') {
    values[key] = value
  }
}
for (const [key, value] of Object.entries(props.params)) values[key] = value
for (const field of props.panel.fields) {
  if (!(field.key in values)) values[field.key] = ''
}
const isWeekWorkbench = computed(() => props.panel.context === 'weekly-workbench')
const isResourceWorkbench = computed(() => props.panel.context === 'resource-workbench')
const isCommonPagesWorkbench = computed(() => props.panel.context === 'commonpages-workbench')
// Generic panels declare capabilities instead of a bespoke context. They use
// the `pane:` protocol and reuse the host capability registry. A UI-only panel
// may declare none and still use theme/active/painted plus storage/browser.
const isCapabilityWorkbench = computed(() => props.panel.context === 'workbench')
const isWorkbench = computed(
  () =>
    props.panel.context === 'git-workbench' ||
    isWeekWorkbench.value ||
    isResourceWorkbench.value ||
    isCommonPagesWorkbench.value ||
    isCapabilityWorkbench.value,
)
const workbenchPrefix = computed(() =>
  isCapabilityWorkbench.value
    ? 'pane'
    : isCommonPagesWorkbench.value
    ? 'commonpages'
    : isWeekWorkbench.value
      ? 'weekpane'
      : isResourceWorkbench.value
        ? 'resourcepane'
        : 'gitpane',
)
const workbenchName = computed(() =>
  isCapabilityWorkbench.value
    ? props.panel.title || props.plugin.name
    : isCommonPagesWorkbench.value
    ? '常用页'
    : isWeekWorkbench.value
      ? 'WeekPane'
      : isResourceWorkbench.value
        ? 'ResourcePane'
        : 'GitPane',
)
const devPaneUrl = computed(() => (props.panel.devPaneUrl || '').trim())
function workbenchKey(): string {
  return `${props.plugin.id}|${props.panel.id}|${props.panel.local}|${devPaneUrl.value}|${appearance.theme}|${resolvedMode.value}`
}
function cachedWorkbenchSrc(): string {
  return isWorkbench.value ? WORKBENCH_SRC.get(workbenchKey()) || '' : ''
}
const src = ref(cachedWorkbenchSrc())
const loading = ref(true)
const error = ref('')
const emptyReason = ref('')
const localBase = ref('')
const frameKey = ref(0)
const aiBusy = ref(false)
const aiError = ref('')
const aiHint = ref('')
const aiHintTone = ref<'ai' | 'warn' | ''>('')
const saveBusy = ref(false)
const saveError = ref('')
const lastAi = ref<MapContext | null>(null)
const personMode = ref(false)
const frame = ref<HTMLIFrameElement | null>(null)
const panelRef = ref<HTMLElement | null>(null)
let returnFocus: HTMLElement | null = null
const recoveryNotice = ref('')
const recoveryStuck = ref(false)
let loadTimer = 0
let paintTimer = 0
let frameAlive = false
let recoveryAttempts = 0
let metricSession: PanelMetricSession | null = null
const LOAD_TIMEOUT_MS = 25_000
const HANDOFF_TIMEOUT_MS = 12_000

function beginMetricSession(): void {
  if (metricSession) return
  metricSession = startPanelMetric(props.plugin.id, props.panel.id, props.noteId || '')
}

function endMetricSession(): void {
  finishPanelMetric(metricSession, error.value)
  metricSession = null
}

const GITPANE_READ_METHODS = new Set([
  'listRepos',
  'summary',
  'addRepo',
  'removeRepo',
  'status',
  'log',
  'branches',
  'diff',
  'commitFiles',
  'commitDiff',
  'gitOutput',
  'pickRepoFolder',
])
const GITPANE_WRITE_METHODS = new Set([
  'stage',
  'unstage',
  'stageAll',
  'unstageAll',
  'commit',
  'fetch',
  'pull',
  'gitAction',
])
const WEEKPANE_READ_METHODS = new Set([
  'listRecent',
  'listSelected',
  'saveSelection',
  'getAuthorFilter',
  'saveAuthorFilter',
  'inspect',
  'scan',
  'pickRepo',
  'pickRepos',
  'pickScheduleFiles',
  'listReports',
  'loadReport',
  'saveReportDraft',
  'updateReportMeta',
  'deleteReport',
  'previewScheduleImport',
  'saveScheduleSource',
  'listScheduleSources',
  'getScheduleSource',
  'updateScheduleSource',
  'deleteScheduleSource',
  'createScheduleItem',
  'updateScheduleItem',
  'deleteScheduleItem',
  'listNextWeekPlanCandidates',
])
const WEEKPANE_AI_METHODS = new Set(['generate'])
const WEEKPANE_ARCHIVE_METHODS = new Set(['listFolders', 'saveArchive'])
function workbenchOrigin(): string {
  try {
    return new URL(src.value).origin
  } catch {
    return ''
  }
}

function postToWorkbench(message: Record<string, unknown>): void {
  const target = frame.value?.contentWindow
  if (!target) return
  target.postMessage(message, workbenchOrigin() || '*')
}

defineExpose({ post: postToWorkbench })

const WORKBENCH_THEME_VARS = [
  '--blue',
  '--gold',
  '--gold-soft',
  '--gold-line',
  '--warning-ink',
  '--green',
  '--red',
  '--serif',
  '--mono',
  '--scrollbar-thumb',
  '--scrollbar-thumb-hover',
  '--shell-canvas',
  '--shell-sidebar-bg',
  '--shell-rail-bg',
  '--shell-surface',
  '--shell-ink',
  '--shell-ink-2',
  '--shell-ink-3',
  '--shell-border',
  '--shell-border-light',
  '--shell-border-strong',
  '--shell-hover',
  '--shell-pressed',
  '--shell-selected',
]

function workbenchTokens(): Record<string, string> {
  const rootStyle = getComputedStyle(document.documentElement)
  const shell = document.querySelector('.shell-app')
  const shellStyle = shell ? getComputedStyle(shell) : rootStyle
  const tokens: Record<string, string> = {}
  for (const name of WORKBENCH_THEME_VARS) {
    const value = rootStyle.getPropertyValue(name).trim()
    if (value) tokens[name] = value
  }
  for (const name of ['--sans', '--shell-font']) {
    const value = shellStyle.getPropertyValue(name).trim()
    if (value) tokens[name] = value
  }
  return tokens
}

function postWorkbenchTheme(): void {
  if (!isWorkbench.value) return
  postToWorkbench({
    type: `${workbenchPrefix.value}:theme`,
    theme: appearance.theme,
    mode: resolvedMode.value,
    tokens: workbenchTokens(),
  })
}

function postWorkbenchActive(): void {
  if (!isWorkbench.value) return
  postToWorkbench({ type: `${workbenchPrefix.value}:active`, active: props.active !== false })
}

interface PaneRpcRun {
  prefix: string
  runId: string
  method: string
  startedAt: number
  controller: AbortController
  timer: number
  capability: PanelCapability
}

const paneRpcRuns = new Map<string, PaneRpcRun>()
const PANE_RPC_TIMEOUT_MS = 120_000

function recordPaneAudit(
  capability: string,
  method: string,
  startedAt: number,
  ok: boolean,
  error = '',
): void {
  void api
    .pluginAuditRecord({
      pluginId: props.plugin.id,
      capability,
      method,
      durationMs: Math.max(0, Math.round(performance.now() - startedAt)),
      ok,
      error,
    })
    .catch(() => {
      // Auditing is diagnostic only; it must never fail the plugin call.
    })
}

function settlePaneRpc(id: string): PaneRpcRun | undefined {
  const run = paneRpcRuns.get(id)
  if (!run) return undefined
  window.clearTimeout(run.timer)
  paneRpcRuns.delete(id)
  return run
}

function cancelPaneRpc(id: string, message = '已取消'): void {
  const run = settlePaneRpc(id)
  if (!run) return
  recordPaneAudit(run.capability.id, run.method, run.startedAt, false, message)
  run.controller.abort()
  try {
    void run.capability.cancel?.(run.runId)
  } catch {
    // The visible result already says cancelled; a failed backend stop is
    // reported by the plugin's next call instead of masking the cancellation.
  }
  postToWorkbench({ type: `${run.prefix}:rpc-result`, id, ok: false, error: message })
}

async function runPaneCapability(
  prefix: string,
  id: string,
  capability: PanelCapability,
  method: string,
  data: { params?: unknown },
): Promise<void> {
  const startedAt = performance.now()
  if (!props.plugin.enabled) {
    recordPaneAudit(capability.id, method, startedAt, false, '插件未启用')
    postToWorkbench({ type: `${prefix}:rpc-result`, id, ok: false, error: '插件未启用' })
    return
  }
  const missing = missingCapabilityPermissions(capability, props.plugin.grantedPermissions)
  if (missing.length) {
    recordPaneAudit(capability.id, method, startedAt, false, `缺少权限：${missing.join('、')}`)
    postToWorkbench({
      type: `${prefix}:rpc-result`,
      id,
      ok: false,
      error: `缺少权限：${missing.join('、')}`,
    })
    return
  }
  if (!capability.methods.includes(method)) {
    recordPaneAudit(
      capability.id,
      method,
      startedAt,
      false,
      `能力 ${capability.id} 不支持方法：${method}`,
    )
    postToWorkbench({
      type: `${prefix}:rpc-result`,
      id,
      ok: false,
      error: `能力 ${capability.id} 不支持方法：${method}`,
    })
    return
  }
  const params =
    data.params && typeof data.params === 'object' && !Array.isArray(data.params)
      ? (data.params as Record<string, unknown>)
      : {}
  if (paneRpcRuns.has(id)) {
    recordPaneAudit(capability.id, method, startedAt, false, '重复的调用 id')
    postToWorkbench({ type: `${prefix}:rpc-result`, id, ok: false, error: '重复的调用 id' })
    return
  }
  const runId = `${props.plugin.id}:${props.panel.id}:${id}`.slice(0, 160)
  const controller = new AbortController()
  const timeoutMs = capability.timeoutMs ?? PANE_RPC_TIMEOUT_MS
  const timer = window.setTimeout(() => {
    cancelPaneRpc(id, `操作超过 ${Math.round(timeoutMs / 1000)}s 未完成，已取消`)
  }, timeoutMs)
  const context = {
    runId,
    signal: controller.signal,
    progress(stage: string, percent: number, message: string) {
      if (!paneRpcRuns.has(id)) return
      postToWorkbench({
        type: `${prefix}:rpc-progress`,
        id,
        stage,
        percent: Math.max(0, Math.min(100, Math.round(percent))),
        message,
      })
    },
  }
  paneRpcRuns.set(id, { prefix, runId, method, startedAt, controller, timer, capability })
  try {
    const result = await capability.invoke(method, params, context)
    if (!paneRpcRuns.has(id)) return
    settlePaneRpc(id)
    recordPaneAudit(capability.id, method, startedAt, true)
    postToWorkbench({ type: `${prefix}:rpc-result`, id, ok: true, result })
  } catch (cause) {
    if (!paneRpcRuns.has(id)) return
    settlePaneRpc(id)
    const error = api.errorText(cause)
    recordPaneAudit(capability.id, method, startedAt, false, error)
    postToWorkbench({ type: `${prefix}:rpc-result`, id, ok: false, error })
  }
}

async function handleWorkbenchMessage(event: MessageEvent): Promise<void> {
  if (!frame.value || event.source !== frame.value.contentWindow) return
  const origin = workbenchOrigin()
  if (origin && event.origin !== origin) return
  const data = event.data as
    | {
        type?: string
        id?: string
        method?: string
        capability?: string
        params?: unknown
        url?: string
        title?: string
        fixed?: boolean
        key?: string
        value?: string
        noteId?: string
      }
    | undefined
  if (!data || typeof data.type !== 'string') return
  if (data.type === 'host:fixed-page-state') {
    emit('fixed-state', {
      url: typeof data.url === 'string' ? data.url.slice(0, 2048) : '',
      fixed: data.fixed === true,
    })
    return
  }
  if (data.type === 'host:open-note') {
    const id = typeof data.id === 'string' && data.id.length <= 128 ? data.id : ''
    const noteId = typeof data.noteId === 'string' ? data.noteId.trim().slice(0, 160) : ''
    const reply = (ok: boolean, error = '') => {
      if (id) postToWorkbench({ type: 'host:open-note-result', id, ok, error })
    }
    if (!props.plugin.enabled) {
      reply(false, '插件未启用')
      return
    }
    try {
      if (!library.notes.length) await loadLibrary()
      const note = library.notes.find((item) => item.id === noteId)
      if (!note) {
        reply(false, '笔记不存在或不在当前笔记库')
        return
      }
      reply(true)
      window.location.hash = `#/note/${encodeURIComponent(note.id)}`
    } catch (cause) {
      reply(false, api.errorText(cause))
    }
    return
  }
  if (data.type === 'host:storage-get' || data.type === 'host:storage-set') {
    const id = typeof data.id === 'string' && data.id.length <= 128 ? data.id : ''
    const reply = (ok: boolean, error = '', value: string | null = null) => {
      if (id) postToWorkbench({ type: 'host:storage-result', id, ok, error, value })
    }
    if (!props.plugin.enabled) {
      reply(false, '插件未启用')
      return
    }
    if (!props.plugin.grantedPermissions.includes('storage:readwrite')) {
      reply(false, '缺少权限：storage:readwrite')
      return
    }
    const key = typeof data.key === 'string' ? data.key : ''
    if (!key || key.length > 128) {
      reply(false, '存储 key 必须是 1–128 字节')
      return
    }
    try {
      if (data.type === 'host:storage-get') {
        const value = await api.pluginStorageGet(props.plugin.id, key)
        reply(true, '', value)
      } else {
        if (typeof data.value !== 'string') throw new Error('存储值必须是字符串')
        await api.pluginStorageSet(props.plugin.id, key, data.value)
        reply(true)
      }
    } catch (cause) {
      reply(false, api.errorText(cause))
    }
    return
  }
  if (data.type === 'host:browser-open') {
    const id = typeof data.id === 'string' && data.id.length <= 128 ? data.id : ''
    const reply = (ok: boolean, error = '') => {
      if (id) postToWorkbench({ type: 'host:browser-result', id, ok, error })
    }
    if (!props.plugin.enabled) {
      reply(false, '插件未启用')
      return
    }
    if (!props.plugin.grantedPermissions.includes('browser:open')) {
      reply(false, '缺少权限：browser:open')
      return
    }
    try {
      requestPluginBrowserOpen(
        data.url,
        data.fixed === true,
        typeof data.title === 'string' ? data.title : '',
      )
      reply(true)
      if (!props.embedded) emit('close')
    } catch (cause) {
      reply(false, api.errorText(cause))
    }
    return
  }
  if (data.type === 'host:favicon-get') {
    const id = typeof data.id === 'string' && data.id.length <= 128 ? data.id : ''
    const reply = (ok: boolean, error = '', value: string | null = null) => {
      if (id) postToWorkbench({ type: 'host:favicon-result', id, ok, error, value })
    }
    if (!props.plugin.enabled) {
      reply(false, '插件未启用')
      return
    }
    if (!props.plugin.grantedPermissions.includes('favicon:read')) {
      reply(false, '缺少权限：favicon:read')
      return
    }
    const url = typeof data.url === 'string' ? data.url.trim() : ''
    if (!url || url.length > 2048) {
      reply(false, '网址必须是 1–2048 个字符')
      return
    }
    try {
      const value = await api.pluginFavicon(props.plugin.id, url)
      reply(true, '', value)
    } catch (cause) {
      reply(false, api.errorText(cause))
    }
    return
  }
  if (!isWorkbench.value) return
  const prefix = workbenchPrefix.value
  if (data.type.startsWith(`${prefix}:`)) markFrameAlive()
  if (data.type === `${prefix}:ready`) {
    postWorkbenchTheme()
    postWorkbenchActive()
    return
  }
  if (data.type === `${prefix}:painted`) {
    emit('painted')
    return
  }
  if (data.type === `${prefix}:hydrated`) {
    markPanelMetricLoaded(metricSession)
    return
  }
  if (data.type === `${prefix}:close`) {
    emit('close')
    return
  }
  if (data.type === `${prefix}:cancel`) {
    if (typeof data.id === 'string' && data.id.length <= 128) cancelPaneRpc(data.id)
    return
  }
  if (isCommonPagesWorkbench.value) return
  if (data.type !== `${prefix}:rpc` || typeof data.id !== 'string' || data.id.length > 128) return
  const id = data.id
  const method = typeof data.method === 'string' ? data.method : ''
  if (!method || method.length > 64) return
  if (isCapabilityWorkbench.value) {
    const declared = props.panel.capabilities || []
    const capability = getCapability(data.capability)
    if (!capability || !declared.includes(capability.id)) {
      const requested = typeof data.capability === 'string' ? data.capability.trim().slice(0, 64) : ''
      const error = `不支持的能力：${requested || '未声明'}`
      recordPaneAudit(requested || '未声明', method, performance.now(), false, error)
      postToWorkbench({
        type: `${prefix}:rpc-result`,
        id,
        ok: false,
        error,
      })
      return
    }
    await runPaneCapability(prefix, id, capability, method, data)
    return
  }
  // Legacy ResourcePane 0.1.x sent `resourcepane:rpc` without a capability.
  if (isResourceWorkbench.value) {
    const read = getCapability("resource.read")
    const write = getCapability("resource.write")
    const capability = read?.methods.includes(method)
      ? read
      : write?.methods.includes(method)
        ? write
        : undefined
    if (!capability) {
      postToWorkbench({
        type: `${prefix}:rpc-result`,
        id,
        ok: false,
        error: `不支持的 ResourcePane 操作：${method}`,
      })
      return
    }
    await runPaneCapability(prefix, id, capability, method, data)
    return
  }
  if (isWeekWorkbench.value) {
    const isRead = WEEKPANE_READ_METHODS.has(method)
    const isAi = WEEKPANE_AI_METHODS.has(method)
    const isArchive = WEEKPANE_ARCHIVE_METHODS.has(method)
    if (isAi) {
      const capability = getCapability('week.ai')
      if (capability) {
        await runPaneCapability(prefix, id, capability, method, data)
        return
      }
    }
    if (isArchive) {
      const capability = getCapability('week.archive')
      if (capability) {
        await runPaneCapability(prefix, id, capability, method, data)
        return
      }
    }
    if (!isRead) {
      postToWorkbench({ type: `${prefix}:rpc-result`, id, ok: false, error: `不支持的 WeekPane 操作：${method}` })
      return
    }
    if (!props.plugin.enabled) {
      postToWorkbench({ type: `${prefix}:rpc-result`, id, ok: false, error: '插件未启用' })
      return
    }
    if (!props.plugin.grantedPermissions.includes('git:read')) {
      postToWorkbench({ type: `${prefix}:rpc-result`, id, ok: false, error: '缺少权限：git:read' })
      return
    }
    const params =
      data.params && typeof data.params === 'object' && !Array.isArray(data.params)
        ? (data.params as Record<string, unknown>)
        : {}
    try {
      const result = method === 'pickRepos'
        ? await api.weekpanePickRepos()
        : method === 'pickRepo'
          ? await api.weekpanePickRepo()
          : method === 'pickScheduleFiles'
            ? await api.weekpanePickScheduleFiles()
          : await api.weekpaneRpc(method, params)
      postToWorkbench({ type: `${prefix}:rpc-result`, id, ok: true, result })
    } catch (cause) {
      postToWorkbench({ type: `${prefix}:rpc-result`, id, ok: false, error: api.errorText(cause) })
    }
    return
  }
  const isRead = GITPANE_READ_METHODS.has(method)
  const isWrite = GITPANE_WRITE_METHODS.has(method)
  if (!isRead && !isWrite) {
    postToWorkbench({ type: `${prefix}:rpc-result`, id, ok: false, error: `不支持的 GitPane 操作：${method}` })
    return
  }
  if (!props.plugin.enabled) {
    postToWorkbench({ type: `${prefix}:rpc-result`, id, ok: false, error: '插件未启用' })
    return
  }
  const needed = isWrite ? 'git:write' : 'git:read'
  if (!props.plugin.grantedPermissions.includes(needed)) {
    postToWorkbench({ type: `${prefix}:rpc-result`, id, ok: false, error: `缺少权限：${needed}` })
    return
  }
  const params =
    data.params && typeof data.params === 'object' && !Array.isArray(data.params)
      ? (data.params as Record<string, unknown>)
      : {}
  try {
    const result = method === 'pickRepoFolder'
      ? await api.gitpanePickFolder()
      : await api.gitpaneRpc(method, params)
    postToWorkbench({ type: `${prefix}:rpc-result`, id, ok: true, result })
  } catch (cause) {
    postToWorkbench({ type: `${prefix}:rpc-result`, id, ok: false, error: api.errorText(cause) })
  }
}

function clearRecoveryTimers(): void {
  window.clearTimeout(loadTimer)
  window.clearTimeout(paintTimer)
}

function resetRecovery(): void {
  clearRecoveryTimers()
  frameAlive = false
  recoveryAttempts = 0
  recoveryNotice.value = ''
  recoveryStuck.value = false
}

function markFrameAlive(): void {
  frameAlive = true
  window.clearTimeout(paintTimer)
  recoveryAttempts = 0
  recoveryNotice.value = ''
  recoveryStuck.value = false
}

function restartFrame(): void {
  if (!src.value) {
    apply()
    return
  }
  frameAlive = false
  loading.value = true
  startLoadTimer()
  frameKey.value += 1
}

function recoverWorkbench(reason: 'timeout' | 'load-error' | 'unpainted'): void {
  window.clearTimeout(paintTimer)
  if (recoveryAttempts < 1 && src.value) {
    recoveryAttempts += 1
    recoveryStuck.value = false
    recoveryNotice.value = `${workbenchName.value} 面板没有响应，正在自动重新加载…`
    restartFrame()
    return
  }
  loading.value = false
  if (reason === 'unpainted') {
    // The iframe is cross-origin, so the host cannot inspect its DOM. A
    // missing ready/painted handshake is the only white-screen signal. Keep
    // the frame visible and offer a manual reload instead of covering a panel
    // that may still be rendering without the handshake.
    recoveryStuck.value = true
    recoveryNotice.value = `${workbenchName.value} 面板没有报告首帧。如果页面空白，请重新加载。`
    return
  }
  recoveryNotice.value = ''
  recoveryStuck.value = false
  error.value =
    reason === 'timeout'
      ? `${workbenchName.value} 页面加载超时，请检查插件资源是否完整。`
      : `${workbenchName.value} 页面加载失败，请检查插件资源是否完整。`
}

function startLoadTimer(): void {
  window.clearTimeout(loadTimer)
  loadTimer = window.setTimeout(() => {
    if (!loading.value) return
    if (isWorkbench.value) {
      recoverWorkbench('timeout')
      return
    }
    loading.value = false
    error.value = '地图加载超时。可以点右上角「在浏览器打开」，或检查网络后重试。'
  }, LOAD_TIMEOUT_MS)
}

function schedulePaintWatchdog(): void {
  window.clearTimeout(paintTimer)
  if (!isWorkbench.value || frameAlive) return
  paintTimer = window.setTimeout(() => {
    if (frameAlive) return
    recoverWorkbench('unpainted')
  }, HANDOFF_TIMEOUT_MS)
}

function frameLoaded(): void {
  window.clearTimeout(loadTimer)
  loading.value = false
  // Workbench panels report data readiness separately through pane:hydrated.
  // Frame load only proves the iframe document arrived, not that content did.
  if (!isWorkbench.value) markPanelMetricLoaded(metricSession)
  postWorkbenchTheme()
  postWorkbenchActive()
  schedulePaintWatchdog()
}

function frameError(): void {
  if (localBase.value) {
    // The bundled site is missing/unreadable: fall back to the upstream URL.
    localBase.value = ''
    apply()
    return
  }
  if (isWorkbench.value) {
    recoverWorkbench('load-error')
    return
  }
  loading.value = false
  error.value = '地图页面加载失败，请检查网络或在浏览器打开。'
}

const domain = computed(() => {
  if (localBase.value) return '本地地图'
  try {
    return new URL(src.value || props.panel.url).host
  } catch {
    return 'invalid'
  }
})

const frameStyle = computed(() => ({
  width: `${Math.min(props.panel.width, 1600)}px`,
  height: `${Math.min(props.panel.height, 1200)}px`,
}))

const fallbackMessage = computed(() => {
  if (props.panel.context !== 'historical-map') return ''
  if (currentYear() === null) return '先填年份，或点 AI 定位。'
  if (currentPlace() === '') return '地点为空；地图只按年份显示，可补地点后定位。'
  return ''
})

const hintText = computed(
  () =>
    aiError.value ||
    saveError.value ||
    aiHint.value ||
    fallbackMessage.value ||
    '改年份或地点后按「定位」重新加载',
)

const hintClass = computed(() => ({
  'is-ai': !aiError.value && !saveError.value && aiHintTone.value === 'ai',
  'is-bad': Boolean(aiError.value || saveError.value),
  'is-warn':
    !aiError.value &&
    !saveError.value &&
    (aiHintTone.value === 'warn' || (!aiHint.value && Boolean(fallbackMessage.value))),
}))

function formatTokens(tokens: number): string {
  if (!tokens) return ''
  return tokens >= 1000 ? `${(tokens / 1000).toFixed(1)}k` : String(tokens)
}

function formatDuration(ms: number): string {
  if (!ms) return ''
  return ms >= 1000 ? `${(ms / 1000).toFixed(1)}s` : `${ms}ms`
}

function formatCost(context: MapContext): string {
  if (context.estimatedCost && context.estimatedCost > 0) {
    const currency = context.currency || 'CNY'
    if (currency === 'CNY') return `≈¥${context.estimatedCost.toFixed(4)}`
    if (currency === 'USD') return `≈$${context.estimatedCost.toFixed(4)}`
    return `≈${currency} ${context.estimatedCost.toFixed(4)}`.trim()
  }
  if (!context.providerCost || context.providerCost <= 0) return ''
  const currency = context.providerCurrency || ''
  if (currency === 'USD') return `$${context.providerCost.toFixed(4)}`
  if (currency === 'CNY') return `¥${context.providerCost.toFixed(4)}`
  return `${currency} ${context.providerCost.toFixed(4)}`.trim()
}

function originLabel(origin: string): string {
  return origin === 'ai' ? 'AI' : origin === 'manual' ? '手动' : '笔记'
}

function contextHint(context: MapContext, prefix: string): string {
  const parts = [prefix]
  if (context.confidence > 0) parts.push(`${Math.round(context.confidence * 100)}%`)
  const tokens = context.promptTokens + context.completionTokens
  if (tokens) parts.push(`${formatTokens(tokens)} tok`)
  const duration = formatDuration(context.durationMs)
  if (duration) parts.push(duration)
  const cost = formatCost(context)
  if (cost) parts.push(cost)
  if (context.reason) parts.push(context.reason)
  if (context.stale) parts.push('笔记已变更，建议重跑 AI')
  return parts.join(' · ')
}

function currentYear(): number | null {
  const first = String(values.year ?? '')
    .replace(/，/g, ',')
    .split(',')[0]
    .trim()
  const raw = Number(first)
  return Number.isFinite(raw) && raw !== 0 && raw >= -403 && raw <= 2026 ? raw : null
}

function currentYearText(): string {
  return String(values.year ?? '').trim()
}

function currentPlace(): string {
  return String(values.place ?? '').trim()
}

function onFieldEdit(): void {
  aiError.value = ''
  aiHint.value = ''
  aiHintTone.value = ''
  saveError.value = ''
}

const canSave = computed(() => Boolean(props.noteId) && currentYear() !== null)

const EVENT_KEYS: Record<string, string> = {
  安史之乱: 'anshi',
  靖康之变: 'jingkang',
  靖康之耻: 'jingkang',
  秦统一: 'qintongyi',
  楚汉相争: 'chuhan',
  长征: 'changzheng',
}

function mapEventKey(value: string): string {
  const text = value.trim()
  if (EVENT_KEYS[text]) return EVENT_KEYS[text]
  return ['anshi', 'jingkang', 'qintongyi', 'chuhan', 'changzheng'].includes(text)
    ? text
    : ''
}

function urlValue(value: string | number | boolean | undefined): string {
  if (typeof value === 'boolean') return value ? '1' : '0'
  if (value === undefined || value === null) return ''
  return String(value).replace(/，/g, ',').replace(/；/g, ';')
}

function buildUrl(): string {
  // Debug-only dev server: skip the bundled site and its template entirely.
  if (devPaneUrl.value) return devPaneUrl.value
  const remote = props.panel.url
  const template = localBase.value
    ? `${localBase.value}?${remote.split('?')[1] || ''}`
    : remote
  const missing: string[] = []
  const filled = template.replace(/\{([a-zA-Z0-9._-]+)\}/g, (_match, key: string) => {
    if (!(key in values)) {
      missing.push(key)
      return ''
    }
    // The upstream `event` parameter is a storyline key (`anshi`), not the
    // note's human-readable event label. Unknown labels are omitted instead of
    // being sent as a broken key.
    if (key === 'event') return encodeURIComponent(mapEventKey(String(values.event ?? '')))
    // Person mode is explicit: sending person by default replaces the place
    // card with a biography (upstream behavior). Default to the note's place.
    if (key === 'person') return personMode.value ? encodeURIComponent(urlValue(values.person)) : ''
    return encodeURIComponent(urlValue(values[key]))
  })
  if (missing.length) throw new Error(`面板缺少参数：${missing.join('、')}`)
  const localAsset = Boolean(localBase.value) && filled.startsWith(localBase.value)
  if (!/^https:\/\//i.test(filled) && !localAsset) {
    throw new Error('插件面板只允许 https 或本地插件资源')
  }
  if (isWorkbench.value) {
    const themed = new URL(filled)
    themed.searchParams.set('theme', appearance.theme)
    themed.searchParams.set('mode', resolvedMode.value)
    if (props.plugin.version) themed.searchParams.set('v', props.plugin.version)
    const surface = workbenchTokens()['--shell-surface']
    if (surface) themed.searchParams.set('bg', surface)
    return themed.toString()
  }
  return filled
}

async function resolveLocalBase(): Promise<void> {
  if (devPaneUrl.value || !props.panel.local) return
  try {
    const url = await api.pluginSiteUrl(props.plugin.id, props.panel.local)
    if (url) localBase.value = url
  } catch {
    // The online URL remains the fallback.
  }
}

const STATE_PREFIX = 'yebian.map.panel.'

function readSavedState(): {
  year?: number | string
  place?: string
  person?: string
  event?: string
} | null {
  if (!props.noteId) return null
  try {
    const raw = localStorage.getItem(STATE_PREFIX + props.noteId)
    if (!raw) return null
    const value = JSON.parse(raw) as {
      year?: number | string
      place?: string
      person?: string
      event?: string
    }
    return value && typeof value === 'object' ? value : null
  } catch {
    return null
  }
}

function saveState(): void {
  if (!props.noteId) return
  try {
    localStorage.setItem(
      STATE_PREFIX + props.noteId,
      JSON.stringify({
        year: values.year,
        place: values.place,
        person: values.person,
        event: values.event,
      }),
    )
  } catch {
    // The map still works when localStorage is unavailable.
  }
}

function apply(remember = false): void {
  resetRecovery()
  error.value = ''
  if (props.panel.context === 'historical-map' && currentYear() === null) {
    src.value = ''
    emptyReason.value = '先填年份，地图才能定位；地点可以留空，也可以填古城/关隘。'
    loading.value = false
    return
  }
  emptyReason.value = ''
  try {
    src.value = buildUrl()
    frameKey.value += 1
    loading.value = true
    startLoadTimer()
    if (isWorkbench.value) WORKBENCH_SRC.set(workbenchKey(), src.value)
    if (remember) saveState()
  } catch (cause) {
    loading.value = false
    error.value = String(cause instanceof Error ? cause.message : cause)
  }
}

function reload(): void {
  resetRecovery()
  restartFrame()
}

function retryPanel(): void {
  if (isWorkbench.value) reload()
  else apply()
}

function openExternal(): void {
  if (!src.value) return
  void api.openExternalUrl(src.value).catch((cause) => {
    error.value = api.errorText(cause)
  })
}

async function aiLocate(): Promise<void> {
  if (!props.noteId || aiBusy.value) return
  aiBusy.value = true
  aiError.value = ''
  aiHint.value = ''
  aiHintTone.value = ''
  try {
    const context = await api.mapContext(props.noteId)
    lastAi.value = context
    values.year = context.yearText || (context.year !== null ? context.year : '')
    values.place = context.place || ''
    values.person = context.person || ''
    values.event = context.event || ''
    if (context.year || context.place) {
      apply()
      if (context.year) {
        aiHint.value = contextHint(context, context.cached ? 'AI · 缓存' : 'AI')
        aiHintTone.value = 'ai'
      } else {
        aiHint.value = `${contextHint(context, 'AI 只找到地点')} · 请补年份`
        aiHintTone.value = 'warn'
      }
    } else {
      aiHint.value = 'AI 没有找到可靠年份或地点，请手动填写'
      aiHintTone.value = 'warn'
    }
  } catch (cause) {
    aiError.value = api.errorText(cause)
  } finally {
    aiBusy.value = false
  }
}

async function saveToNote(): Promise<void> {
  if (!props.noteId || saveBusy.value) return
  const year = currentYear()
  const yearText = currentYearText()
  const place = currentPlace()
  if (year === null) {
    saveError.value = '先填年份，再存入笔记'
    return
  }
  const ai = lastAi.value
  const aiYearText = ai?.yearText || (ai?.year != null ? String(ai.year) : '')
  const fromAi = Boolean(
    ai && aiYearText === yearText && (ai.place || '') === place,
  )
  saveBusy.value = true
  saveError.value = ''
  try {
    const saved = await api.mapContextSave(props.noteId, {
      year,
      yearText,
      place,
      person: String(values.person ?? '').trim(),
      event: String(values.event ?? '').trim(),
      source: fromAi ? 'ai' : 'manual',
      confidence: fromAi ? ai?.confidence ?? 0 : 1,
      reason: fromAi ? ai?.reason || '' : '',
    })
    lastAi.value = null
    aiHint.value = contextHint(saved, `已存入笔记 · ${originLabel(saved.origin)}`)
    aiHintTone.value = 'ai'
    apply(true)
  } catch (cause) {
    saveError.value = api.errorText(cause)
  } finally {
    saveBusy.value = false
  }
}

async function restoreContext(): Promise<void> {
  if (!props.noteId || props.panel.context !== 'historical-map') return
  try {
    const context = await api.mapContext(props.noteId, true)
    if (!context.year && !context.place) return
    if (context.source === 'note') {
      values.year = context.yearText || context.year || ''
      values.place = context.place
      values.person = context.person || ''
      values.event = context.event || ''
      aiHint.value = contextHint(context, `笔记 · ${originLabel(context.origin)}`)
      aiHintTone.value = context.stale ? 'warn' : context.origin === 'manual' ? '' : 'ai'
      apply()
      return
    }
    // AI cache fills missing rule fields but never overwrites a rule year/place
    // or injects a person/event into the URL: the rule may be more specific
    // (e.g. 1542/北京) and person mode would replace the place card.
    let filled = false
    if (currentYear() === null && (context.year !== null || context.place)) {
      values.year = context.yearText || context.year || ''
      filled = true
    }
    if (!currentPlace() && context.place) {
      values.place = context.place
      filled = true
    }
    if (!filled) return
    aiHint.value = contextHint(context, 'AI · 缓存补全')
    aiHintTone.value = 'ai'
    apply()
    return
  } catch {
    // No saved note context or cached AI result: fall through to local state.
  }
  const saved = readSavedState()
  if (saved && (saved.year !== undefined || saved.place)) {
    if (saved.year !== undefined) values.year = saved.year
    if (saved.place !== undefined) values.place = saved.place
    if (saved.person !== undefined) values.person = saved.person
    if (saved.event !== undefined) values.event = saved.event
    aiHint.value = '上次定位（本机）'
    aiHintTone.value = ''
    apply()
  }
}

function onKeydown(event: KeyboardEvent): void {
  if (!props.embedded && event.key === 'Escape') emit('close')
}

function onPanelKeydown(event: KeyboardEvent): void {
  if (props.embedded || event.key !== 'Tab' || !panelRef.value) return
  const items = [
    ...panelRef.value.querySelectorAll<HTMLElement>(
      'a[href], button:not([disabled]), input:not([disabled]), iframe, [tabindex]:not([tabindex="-1"])',
    ),
  ].filter((element) => element.getClientRects().length > 0)
  const first = items[0]
  const last = items[items.length - 1]
  if (!first || !last) return
  if (event.shiftKey && (document.activeElement === first || document.activeElement === panelRef.value)) {
    event.preventDefault()
    last.focus()
  } else if (!event.shiftKey && (document.activeElement === last || document.activeElement === panelRef.value)) {
    event.preventDefault()
    first.focus()
  }
}

watch([() => appearance.theme, () => resolvedMode.value], () => {
  if (!isWorkbench.value || !src.value || loading.value) return
  postWorkbenchTheme()
})

watch(() => props.active, () => {
  postWorkbenchActive()
  if (props.active === false) endMetricSession()
  else beginMetricSession()
})

// ZIP updates and rollbacks replace the plugin files under a live iframe.
// Reload the frame so a kept-alive workbench does not keep running old JS.
watch(
  () => `${props.plugin.version}|${props.plugin.path}`,
  (value, previous) => {
    if (previous && value !== previous) reload()
  },
)

onMounted(() => {
  if (props.active !== false) beginMetricSession()
  if (!props.embedded) {
    returnFocus = document.activeElement instanceof HTMLElement ? document.activeElement : null
    void nextTick(() => panelRef.value?.querySelector<HTMLElement>('.is-close')?.focus())
  }
  void (async () => {
    await resolveLocalBase()
    await restoreContext()
    if (!src.value) apply()
  })()
  window.addEventListener('keydown', onKeydown)
})

onBeforeUnmount(() => {
  for (const id of [...paneRpcRuns.keys()]) cancelPaneRpc(id, '插件面板已关闭')
  endMetricSession()
  clearRecoveryTimers()
  window.removeEventListener('keydown', onKeydown)
  window.removeEventListener('message', handleWorkbenchMessage)
  if (!props.embedded) {
    const target = returnFocus
    returnFocus = null
    if (target?.isConnected) target.focus()
  }
})

// The iframe is created in the same tick as this component, and a cached
// document can post `gitpane:ready` before `onMounted` has run. Listen from
// setup so the first handshake can never be missed.
window.addEventListener('message', handleWorkbenchMessage)
</script>

<template>
  <Teleport to="body" :disabled="embedded">
    <div
      class="plugin-panel-overlay"
      :class="{
        'is-git-workbench': isWorkbench && !embedded,
        'is-week-workbench': isWeekWorkbench && !embedded,
        'is-resource-workbench': isResourceWorkbench && !embedded,
        'is-commonpages-workbench': isCommonPagesWorkbench && !embedded,
        'is-embedded': embedded,
      }"
      @pointerdown.self="!embedded && emit('close')"
    >
      <section
        ref="panelRef"
        class="plugin-panel"
        :class="{
          'is-git-workbench': isWorkbench && !embedded,
          'is-week-workbench': isWeekWorkbench && !embedded,
          'is-resource-workbench': isResourceWorkbench && !embedded,
          'is-commonpages-workbench': isCommonPagesWorkbench && !embedded,
          'is-embedded': embedded,
        }"
        :role="embedded ? undefined : 'dialog'"
        :aria-modal="embedded ? undefined : 'true'"
        :aria-label="panel.title"
        :style="embedded ? undefined : frameStyle"
        :tabindex="embedded ? undefined : -1"
        @keydown="onPanelKeydown"
      >
        <header v-if="!embedded" class="plugin-panel-head">
          <div class="plugin-panel-title">
            <span class="plugin-panel-kicker">{{ plugin.name }}</span>
            <div class="plugin-panel-heading">
              <h2>{{ panel.title }}</h2>
              <span class="plugin-panel-domain">{{ domain }}</span>
              <span class="plugin-panel-isolation">跨域沙箱</span>
            </div>
          </div>
          <div class="plugin-panel-actions">
            <button type="button" class="plugin-panel-action" title="重新加载" @click="reload">
              <RefreshCw :size="14" />
            </button>
            <button type="button" class="plugin-panel-action" title="在浏览器打开" @click="openExternal">
              <ExternalLink :size="14" />
            </button>
            <button type="button" class="plugin-panel-action is-close" title="关闭" @click="emit('close')">
              <X :size="15" />
            </button>
          </div>
        </header>

        <div v-if="!isWorkbench && panel.fields.length" class="plugin-panel-fields">
          <label v-for="field in panel.fields" :key="field.key" class="plugin-panel-field">
            <span>{{ field.label }}</span>
            <input
              v-model="values[field.key]"
              :type="field.type === 'number' ? 'number' : 'text'"
              :placeholder="field.placeholder || ''"
              spellcheck="false"
              @input="onFieldEdit"
              @keydown.enter.prevent="apply(true)"
            />
          </label>
          <label
            v-if="panel.context === 'historical-map'"
            class="plugin-panel-person-mode"
            title="勾选后把人物作为地图主视角；默认优先年份/地点"
          >
            <input v-model="personMode" type="checkbox" @change="apply()" />
            <span>人物轨迹</span>
          </label>
          <button type="button" class="prod-btn is-primary plugin-panel-go" @click="apply(true)">
            定位
          </button>
          <button
            v-if="panel.context === 'historical-map' && noteId"
            type="button"
            class="prod-btn plugin-panel-ai"
            :disabled="aiBusy"
            title="用当前模型从这篇笔记抽取年份和地点"
            @click="aiLocate"
          >
            <LoaderCircle v-if="aiBusy" :size="12" class="plugin-spin" />
            <Sparkles v-else :size="12" /> AI 定位
          </button>
          <button
            v-if="panel.context === 'historical-map' && noteId"
            type="button"
            class="prod-btn plugin-panel-save"
            :disabled="saveBusy || aiBusy || !canSave"
            title="把当前年份/地点写进笔记 front matter，随笔记同步"
            @click="saveToNote"
          >
            <LoaderCircle v-if="saveBusy" :size="12" class="plugin-spin" />
            <Save v-else :size="12" /> 存入笔记
          </button>
          <span
            class="plugin-panel-hint"
            :class="hintClass"
            :title="hintText"
          >
            {{ hintText }}
          </span>
        </div>

        <div class="plugin-panel-frame">
          <div v-if="emptyReason" class="plugin-panel-empty">
            <b>还没有可定位的年份</b>
            <span>{{ emptyReason }}</span>
          </div>
          <iframe
            v-if="src"
            :key="frameKey"
            ref="frame"
            :src="src"
            class="plugin-panel-iframe"
            allow="clipboard-write"
            sandbox="allow-scripts allow-same-origin allow-popups allow-forms"
            referrerpolicy="no-referrer"
            @load="frameLoaded"
            @error="frameError"
          />
          <div
            v-if="recoveryNotice"
            class="plugin-panel-recovery"
            :class="{ 'is-stuck': recoveryStuck }"
            role="status"
          >
            <LoaderCircle v-if="!recoveryStuck" :size="14" class="plugin-spin" />
            <span>{{ recoveryNotice }}</span>
            <button v-if="recoveryStuck" type="button" class="prod-btn" @click="reload">
              重新加载
            </button>
          </div>
          <div v-if="loading && !isWorkbench" class="plugin-panel-loading">
            <LoaderCircle :size="18" class="plugin-spin" />
            <span>正在加载地图…首次打开可能需要几秒</span>
          </div>
          <div v-if="error" class="plugin-panel-error">
            <b>面板没有加载</b>
            <span>{{ error }}</span>
            <button type="button" class="prod-btn" @click="retryPanel">
              {{ isWorkbench ? '重新加载' : '重试' }}
            </button>
          </div>
        </div>
      </section>
    </div>
  </Teleport>
</template>
