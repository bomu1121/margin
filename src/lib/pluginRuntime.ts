import workerSource from './pluginWorker.js?raw'

import { requestNoteConsent } from '../stores/pluginConsent'
import * as api from './api'
import { requestPluginBrowserOpen } from './browserOpen'
import { selectRendererDelta } from './resourceDelta'
import type { PluginCommand, PluginInfo, PluginRunResult } from '../types'

const RUN_TIMEOUT_MS = 12_000
const MAX_RESULT_CHARS = 200_000

interface WorkerRpc {
  type: 'rpc'
  id: number
  method: string
  params: Record<string, unknown>
}

export interface PluginContext {
  noteId: string
  noteTitle: string
}

/** Run one command in a fresh Worker. The Worker is terminated on success,
 * error or timeout; plugins never share state between runs. */
export async function runPluginCommand(
  plugin: PluginInfo,
  command: PluginCommand,
  context: PluginContext,
): Promise<PluginRunResult> {
  const startedAt = Date.now()
  let sourceMs = 0
  let workerBootMs = 0
  let runMs = 0
  let hostMs = 0
  let workerRpcMs = 0
  let workerHeapBytes: number | null = null
  let resultBytes = 0
  let ok = false
  let failure = ''
  let runSentAt = 0
  const resourceBefore = await api.resourceSnapshot(true).catch(() => null)
  const startedClock = performance.now()

  // The caller passes a Vue reactive object. Clone once so no Proxy leaks into
  // checks or messages (structured clone of a Proxy is not reliable).
  const info = JSON.parse(JSON.stringify(plugin)) as PluginInfo
  const cmd = info.commands.find((item) => item.id === command.id)
  if (!info.enabled) throw new Error('插件未启用')
  if (info.error) throw new Error(info.error)
  if (info.needsPermission) throw new Error('插件缺少已授权的权限，请先在插件页重新授权')
  if (!cmd) throw new Error('插件没有声明这个命令')
  // `notes:read` is the legacy broad grant. The two granular permissions let a
  // new plugin read only the open note, or read others with a one-time prompt.
  const canReadAll = info.grantedPermissions.some(
    (permission) => permission === 'notes:read:all' || permission === 'notes:read',
  )
  const canReadCurrent =
    canReadAll || info.grantedPermissions.includes('notes:read:current')
  const canOpenBrowser = info.grantedPermissions.includes('browser:open')
  const canStorage = info.grantedPermissions.includes('storage:readwrite')
  const sourceStarted = performance.now()
  const source = await api.pluginSource(info.id)
  sourceMs = Math.round(performance.now() - sourceStarted)
  if (!source.trim()) throw new Error('插件入口为空')
  const settings = { ...(info.settingsValues || {}) }

  const workerCode = `${workerSource}\n//# sourceURL=plugin-${info.id}.js\n${source}\nself.postMessage({ type: 'ready' })\n`
  const blob = new Blob([workerCode], { type: 'text/javascript' })
  const url = URL.createObjectURL(blob)
  const workerStarted = performance.now()
  const worker = new Worker(url)

  try {
    const result = await new Promise<PluginRunResult>((resolve, reject) => {
      let settled = false
      const finish = (error: Error | null, result?: PluginRunResult) => {
        if (settled) return
        settled = true
        window.clearTimeout(timer)
        if (error) reject(error)
        else resolve(result ?? {})
      }
      const timer = window.setTimeout(
        () => finish(new Error(`插件运行超过 ${RUN_TIMEOUT_MS / 1000} 秒，已终止`)),
        RUN_TIMEOUT_MS,
      )

      worker.addEventListener('message', (event: MessageEvent) => {
        const message = event.data as
          | { type: 'ready' }
          | {
              type: 'result'
              ok: boolean
              data?: unknown
              error?: string
              metrics?: {
                runMs?: number
                rpcCalls?: number
                rpcMs?: number
                heapBefore?: number | null
                heapAfter?: number | null
              }
            }
          | WorkerRpc
        if (!message || typeof message !== 'object') return
        if (message.type === 'ready') {
          workerBootMs = Math.round(performance.now() - workerStarted)
          runSentAt = performance.now()
          worker.postMessage({
            type: 'run',
            commandId: cmd.id,
            context,
            settings,
          })
          return
        }
        if (message.type === 'rpc') {
          void handleRpc(
            message,
            {
              readMode: canReadAll ? 'all' : canReadCurrent ? 'current' : 'none',
              currentNoteId: context.noteId,
              pluginId: info.id,
              pluginName: info.name,
              canOpenBrowser,
              canStorage,
            },
            info.id,
          )
            .then((data) => {
              worker.postMessage({ type: 'rpc-result', id: message.id, ok: true, data })
            })
            .catch((error: unknown) => {
              worker.postMessage({
                type: 'rpc-result',
                id: message.id,
                ok: false,
                error: api.errorText(error),
              })
            })
          return
        }
        if (message.type === 'result') {
          const metrics = message.metrics
          runMs = Math.round(metrics?.runMs ?? (runSentAt ? performance.now() - runSentAt : 0))
          workerRpcMs = Math.round(metrics?.rpcMs ?? 0)
          workerHeapBytes = metrics?.heapAfter ?? metrics?.heapBefore ?? null
          resultBytes = jsonBytes(message.data ?? message.error ?? '')
          ok = message.ok
          if (!message.ok) {
            const error = message.error || '插件运行失败'
            failure = error
            finish(new Error(error))
            return
          }
          const normalizeStarted = performance.now()
          const normalized = normalizeResult(message.data)
          hostMs += performance.now() - normalizeStarted
          finish(null, normalized)
        }
      })
      worker.addEventListener('error', (event) => {
        failure = event.message || '插件 Worker 出错'
        finish(new Error(failure))
      })
      worker.addEventListener('messageerror', () => {
        failure = '插件返回了无法读取的数据'
        finish(new Error(failure))
      })
    })
    ok = true
    return result
  } catch (error) {
    failure = error instanceof Error ? error.message : String(error)
    throw error
  } finally {
    const wallMs = Math.round(performance.now() - startedClock)
    const resourceAfter = await api.resourceSnapshot(true).catch(() => null)
    const renderer = selectRendererDelta(resourceBefore, resourceAfter)
    worker.terminate()
    URL.revokeObjectURL(url)
    void api
      .pluginMetricsRecord({
        pluginId: info.id,
        commandId: cmd.id,
        noteId: context.noteId,
        startedAt,
        ok,
        wallMs,
        sourceMs,
        workerBootMs,
        runMs,
        hostMs: Math.round(hostMs + workerRpcMs),
        cpuMs: Math.max(
          0,
          resourceBefore && resourceAfter
            ? resourceAfter.cpuTimeTotalMs - resourceBefore.cpuTimeTotalMs
            : 0,
        ),
        rendererCpuMs: renderer.cpuMs,
        readBytes: Math.max(
          0,
          resourceBefore && resourceAfter
            ? resourceAfter.readBytesTotal - resourceBefore.readBytesTotal
            : 0,
        ),
        writeBytes: Math.max(
          0,
          resourceBefore && resourceAfter
            ? resourceAfter.writtenBytesTotal - resourceBefore.writtenBytesTotal
            : 0,
        ),
        memoryDeltaBytes:
          resourceBefore && resourceAfter
            ? resourceAfter.privateBytes - resourceBefore.privateBytes
            : 0,
        rendererMemoryDeltaBytes: renderer.memoryDeltaBytes,
        workerHeapBytes,
        resultBytes,
        error: failure,
      })
      .catch(() => {})
  }
}

function jsonBytes(value: unknown): number {
  if (value === undefined || value === null) return 0
  try {
    return new Blob([JSON.stringify(value)]).size
  } catch {
    return 0
  }
}

/** Cold Worker cost with no plugin code. Useful for separating framework
 * startup from a plugin's own run time. */
export async function measureWorkerBaseline(
  runs = 5,
): Promise<{ bootMs: number; runMs: number; totalMs: number }> {
  const boot: number[] = []
  const run: number[] = []
  const total: number[] = []
  for (let index = 0; index < runs; index += 1) {
    const started = performance.now()
    const code = `${workerSource}\nself.margin.commands['__baseline__'] = async () => 'ok'\nself.postMessage({ type: 'ready' })\n`
    const url = URL.createObjectURL(new Blob([code], { type: 'text/javascript' }))
    const worker = new Worker(url)
    let workerStarted = 0
    let runStarted = 0
    try {
      await new Promise<void>((resolve, reject) => {
        const timer = window.setTimeout(() => reject(new Error('空 Worker 基线超时')), 5000)
        worker.addEventListener('message', (event: MessageEvent) => {
          const message = event.data as { type?: string }
          if (message?.type === 'ready') {
            workerStarted = performance.now()
            boot.push(workerStarted - started)
            runStarted = performance.now()
            worker.postMessage({ type: 'run', commandId: '__baseline__', context: {}, settings: {} })
            return
          }
          if (message?.type === 'result') {
            run.push(performance.now() - runStarted)
            total.push(performance.now() - started)
            window.clearTimeout(timer)
            resolve()
          }
        })
        worker.addEventListener('error', (event) => {
          window.clearTimeout(timer)
          reject(new Error(event.message || '空 Worker 基线失败'))
        })
      })
    } finally {
      worker.terminate()
      URL.revokeObjectURL(url)
    }
  }
  return {
    bootMs: Math.round(median(boot)),
    runMs: median(run),
    totalMs: Math.round(median(total)),
  }
}

function median(values: number[]): number {
  if (!values.length) return 0
  const sorted = [...values].sort((left, right) => left - right)
  return sorted[Math.floor(sorted.length / 2)]
}

async function handleRpc(
  message: WorkerRpc,
  permissions: {
    readMode: 'none' | 'current' | 'all'
    currentNoteId: string
    pluginId: string
    pluginName: string
    canOpenBrowser: boolean
    canStorage: boolean
  },
  pluginId: string,
): Promise<unknown> {
  if (message.method === 'notes.read') {
    if (permissions.readMode === 'none') {
      throw new Error('插件没有获得 notes:read:current 或 notes:read:all 权限')
    }
    const noteId = String(message.params?.noteId ?? '')
    if (!noteId) throw new Error('notes.read 需要 noteId')
    if (permissions.readMode === 'current' && noteId !== permissions.currentNoteId) {
      throw new Error('插件只有读取当前笔记的权限（notes:read:current）')
    }
    const note = await api.getNote(noteId)
    if (!note) throw new Error('笔记不存在')
    if (permissions.readMode === 'all' && noteId !== permissions.currentNoteId) {
      const allowed = await requestNoteConsent({
        pluginId: permissions.pluginId,
        pluginName: permissions.pluginName,
        noteId,
        noteTitle: note.meta.title,
      })
      if (!allowed) throw new Error('用户拒绝了一次性读取这篇笔记')
    }
    return {
      id: note.meta.id,
      title: note.meta.title,
      body: note.body,
      people: note.meta.people,
      events: note.meta.events,
      periods: note.meta.periods,
      tags: note.meta.tags,
    }
  }
  if (message.method === 'browser.open') {
    if (!permissions.canOpenBrowser) throw new Error('插件没有获得 browser:open 权限')
    requestPluginBrowserOpen(message.params?.url)
    return { opened: true }
  }
  if (message.method === 'storage.get') {
    if (!permissions.canStorage) throw new Error('插件没有获得 storage:readwrite 权限')
    const key = typeof message.params?.key === 'string' ? message.params.key : ''
    if (!key) throw new Error('storage.get 需要 key')
    return api.pluginStorageGet(pluginId, key)
  }
  if (message.method === 'storage.set') {
    if (!permissions.canStorage) throw new Error('插件没有获得 storage:readwrite 权限')
    const key = typeof message.params?.key === 'string' ? message.params.key : ''
    if (!key) throw new Error('storage.set 需要 key')
    if (typeof message.params?.value !== 'string') throw new Error('storage.set 需要 string value')
    await api.pluginStorageSet(pluginId, key, message.params.value)
    return { saved: true }
  }
  throw new Error(`不支持的插件 API：${message.method}`)
}

function normalizeResult(data: unknown): PluginRunResult {
  if (typeof data === 'string') return { message: data.slice(0, MAX_RESULT_CHARS) }
  if (data && typeof data === 'object') {
    const record = data as Record<string, unknown>
    if (record.panel && typeof record.panel === 'object') {
      const panel = record.panel as Record<string, unknown>
      const id = typeof panel.id === 'string' ? panel.id : ''
      const raw = panel.params && typeof panel.params === 'object' ? panel.params : {}
      const params: Record<string, string | number | boolean> = {}
      for (const [key, value] of Object.entries(raw as Record<string, unknown>)) {
        if (typeof value === 'string' || typeof value === 'number' || typeof value === 'boolean') {
          params[key] = value
        }
      }
      if (id) return { panel: { id, params } }
    }
    const markdown = typeof record.markdown === 'string' ? record.markdown : ''
    const message = typeof record.message === 'string' ? record.message : ''
    if (markdown || message) {
      return {
        markdown: markdown.slice(0, MAX_RESULT_CHARS),
        message: message.slice(0, MAX_RESULT_CHARS),
      }
    }
    return { message: JSON.stringify(data, null, 2).slice(0, MAX_RESULT_CHARS) }
  }
  return { message: String(data ?? '') }
}
