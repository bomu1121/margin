import { Capacitor, CapacitorHttp, type HttpResponseType } from '@capacitor/core'

import {
  mobileDb,
  readSyncSettings,
  readSyncSnapshot,
  replaceLibraryWithPairing,
  saveSyncSnapshot,
} from './db'
import { defaultSyncServerUrl } from './config'
import { logDiagnostic, logDiagnosticError } from './diagnostics'
import { noteIdForPath, noteMetadata } from './noteParser'
import type {
  MobileAnnotation,
  MobileNote,
  OutboxEntry,
  RawAnnotationRow,
  RemoteOp,
  SyncSettings,
} from './types'
import { parseSegments } from './types'

const PULL_LIMIT = 500
const DOWNLOAD_CONCURRENCY = 6
const FILE_ENTITY = 'file'
const ANNOTATION_ENTITY = 'table:annotations'
const MAX_REQUEST_ATTEMPTS = 4
const RETRY_BASE_DELAY_MS = 500

interface PullResponse {
  ops: Array<{ seq: number; op: RemoteOp }>
  cursor: number
  has_more: boolean
}

interface SnapshotResponse {
  files: RemoteOp[]
  annotations: RemoteOp[]
  cursor: number
}

interface ApplySummary {
  filesSeen: number
  filesDeleted: number
  skippedWithoutHash: number
  filesUnchanged: number
  downloaded: number
  hidden: number
  stored: number
  annotationsSeen: number
  annotationsDeleted: number
  annotationsStored: number
  annotationsSkipped: number
  noteCount: number
}

export interface PairingTarget {
  serverUrl: string
  code: string
}

interface PairingResponse {
  vault_id?: unknown
  device_id?: unknown
  device_name?: unknown
  device_token?: unknown
}

interface RequestJsonOptions {
  hideResponseBody?: boolean
}

const PAIRING_CODE_ALPHABET = 'ABCDEFGHJKLMNPQRSTUVWXYZ23456789'
const PAIRING_CODE_LENGTH = 12

function stringValue(value: unknown): string {
  return typeof value === 'string' ? value.trim() : ''
}

function recordValue(value: unknown): Record<string, unknown> | null {
  return value && typeof value === 'object' && !Array.isArray(value)
    ? value as Record<string, unknown>
    : null
}

export function normalizePairingCode(value: string): string {
  const normalized = value
    .replace(/[^A-Za-z0-9]/g, '')
    .toUpperCase()
  if (
    normalized.length !== PAIRING_CODE_LENGTH
    || [...normalized].some((character) => !PAIRING_CODE_ALPHABET.includes(character))
  ) {
    throw new Error('连接码无效，请核对电脑端显示的 12 位字母和数字')
  }
  return normalized
}

function isLoopbackHostname(hostname: string): boolean {
  const host = hostname.replace(/^\[|\]$/g, '').toLowerCase()
  return host === 'localhost' || host === '::1' || host.startsWith('127.')
}

function normalizePairingServerUrl(
  value: string,
  allowLocalHttp = import.meta.env.DEV,
): string {
  const raw = value.trim().replace(/\/+$/, '')
  let parsed: URL
  try {
    parsed = new URL(raw)
  } catch {
    throw new Error('配对服务地址格式不正确')
  }
  if (parsed.username || parsed.password || parsed.search || parsed.hash) {
    throw new Error('配对服务地址不能包含账号、查询参数或片段')
  }
  if (parsed.protocol !== 'https:') {
    if (!(allowLocalHttp && parsed.protocol === 'http:' && isLoopbackHostname(parsed.hostname))) {
      throw new Error('配对服务地址必须使用 HTTPS')
    }
  }
  return `${parsed.origin}${parsed.pathname}`.replace(/\/+$/, '')
}

function unwrapPairingPayload(value: unknown, depth = 0): Record<string, unknown> | null {
  if (depth > 2) return null
  if (typeof value === 'string') {
    const trimmed = value.trim()
    if (!trimmed.startsWith('{')) return null
    try {
      return unwrapPairingPayload(JSON.parse(trimmed) as unknown, depth + 1)
    } catch {
      return null
    }
  }
  const record = recordValue(value)
  if (!record) return null
  if ('payload' in record && record.payload !== undefined) {
    const nested = unwrapPairingPayload(record.payload, depth + 1)
    if (nested) {
      return {
        ...nested,
        ...(record.server !== undefined ? { server: record.server } : {}),
        ...(record.code !== undefined ? { code: record.code } : {}),
      }
    }
  }
  return record
}

export function parsePairingInput(
  input: string,
  fallbackServerUrl = defaultSyncServerUrl,
): PairingTarget {
  const trimmed = input.trim()
  if (!trimmed) throw new Error('请输入电脑端生成的连接码')
  let rawCode = trimmed
  let serverValue = fallbackServerUrl
  if (trimmed.startsWith('{')) {
    let parsed: unknown
    try {
      parsed = JSON.parse(trimmed) as unknown
    } catch {
      throw new Error('配对信息不是有效的 JSON，请重新复制电脑端的完整内容')
    }
    const payload = unwrapPairingPayload(parsed)
    if (!payload) throw new Error('配对信息格式不正确')
    const type = stringValue(payload.type)
    if (type && type !== 'wensu-pair') {
      throw new Error('这不是文溯手机配对信息')
    }
    const version = payload.v
    if (version !== undefined && Number(version) !== 1) {
      throw new Error('这版手机阅读器不支持该配对信息版本，请更新应用')
    }
    rawCode = stringValue(payload.code)
    serverValue = stringValue(payload.server) || fallbackServerUrl
  }
  return {
    serverUrl: normalizePairingServerUrl(serverValue),
    code: normalizePairingCode(rawCode),
  }
}

function pairingDeviceName(): string {
  return /Android/i.test(navigator.userAgent) ? 'Android 手机' : '文溯手机'
}

function pairingRequestError(error: unknown): Error {
  const message = error instanceof Error ? error.message : String(error)
  if (/HTTP 400\b/.test(message)) {
    return new Error('连接码无效或已过期，请在电脑端重新生成')
  }
  if (/HTTP 404\b/.test(message)) {
    return new Error('配对服务地址不可用，请检查电脑端显示的服务地址')
  }
  if (/HTTP 5\d\d\b/.test(message)) {
    return new Error('配对服务暂时不可用，请稍后重试')
  }
  if (/Failed to fetch|NetworkError|Load failed|timed out|timeout|failed to connect|ERR_/i.test(message)) {
    return new Error('网络连接失败，请检查手机网络后重试')
  }
  return error instanceof Error ? error : new Error(message)
}

export function userFacingSyncError(error: unknown): string {
  const message = error instanceof Error ? error.message : String(error)
  if (/HTTP 401\b/.test(message)) {
    return '这台手机的同步凭证已失效，请在电脑端重新生成连接码并重新配对。'
  }
  if (/Failed to fetch|NetworkError|Load failed|timed out|timeout|failed to connect/i.test(message)) {
    return `同步请求失败：${message}。请查看“同步诊断”中的具体阶段。`
  }
  return message
}

function trimBase(value: string): string {
  return value.trim().replace(/\/+$/, '')
}

function apiUrl(base: string, path: string): string {
  const clean = trimBase(base || '/sync-api')
  return `${clean}${path}`
}

function canUseNativeHttp(url: string): boolean {
  return Capacitor.isNativePlatform() && /^https?:\/\//i.test(url)
}

function requestHeaders(token: string, init: RequestInit): Record<string, string> {
  const headers: Record<string, string> = {
    ...(init.body ? { 'Content-Type': 'application/json' } : {}),
    ...Object.fromEntries(new Headers(init.headers).entries()),
  }
  if (token) headers.Authorization = `Bearer ${token}`
  return headers
}

async function nativeHttpRequest(
  url: string,
  token: string,
  serverUrl: string,
  path: string,
  init: RequestInit,
  responseType: HttpResponseType,
): Promise<{ status: number; data: unknown }> {
  logDiagnostic('网络', '使用 Android 原生 HTTP 请求', 'info', {
    serverUrl,
    method: init.method || 'GET',
    path: path.split('?')[0],
    authenticated: Boolean(token),
    responseType,
  })
  try {
    const response = await CapacitorHttp.request({
      url,
      method: init.method || 'GET',
      headers: requestHeaders(token, init),
      data: typeof init.body === 'string' ? JSON.parse(init.body) as unknown : undefined,
      responseType,
      connectTimeout: 10_000,
      readTimeout: 90_000,
    })
    logDiagnostic('网络', 'Android 原生 HTTP 已返回', 'info', {
      method: init.method || 'GET',
      path: path.split('?')[0],
      status: response.status,
      dataBytes: typeof response.data === 'string' ? response.data.length : null,
    })
    return { status: response.status, data: response.data }
  } catch (error) {
    logDiagnosticError('网络', error, `${init.method || 'GET'} ${path.split('?')[0]} 原生请求失败`)
    throw error
  }
}

function isGatewayFailure(status: number): boolean {
  return status === 502 || status === 503 || status === 504
}

function isRetryableNetworkError(error: unknown): boolean {
  const message = error instanceof Error ? error.message : String(error)
  return /Failed to fetch|NetworkError|Load failed|timed out|timeout|failed to connect|network request failed/i.test(message)
}

function retryDelay(attempt: number): Promise<void> {
  return new Promise<void>((resolve) => {
    setTimeout(resolve, RETRY_BASE_DELAY_MS * (2 ** attempt))
  })
}

async function requestJson<T>(
  serverUrl: string,
  path: string,
  init: RequestInit = {},
  token = '',
  options: RequestJsonOptions = {},
): Promise<T> {
  const url = apiUrl(serverUrl, path)
  const method = init.method || 'GET'
  const safePath = path.split('?')[0]
  logDiagnostic('网络', `${method} ${safePath} 开始请求`, 'info', {
    serverUrl: trimBase(serverUrl),
    path: safePath,
    authenticated: Boolean(token),
  })
  const native = canUseNativeHttp(url)
  for (let attempt = 0; attempt < MAX_REQUEST_ATTEMPTS; attempt += 1) {
    if (native) {
      let response: { status: number; data: unknown }
      try {
        response = await nativeHttpRequest(url, token, serverUrl, path, init, 'json')
      } catch (error) {
        if (isRetryableNetworkError(error) && attempt + 1 < MAX_REQUEST_ATTEMPTS) {
          logDiagnostic('网络', `${method} ${safePath} 原生请求失败，准备重试`, 'warn', {
            attempt: attempt + 1,
            error: error instanceof Error ? error.message : String(error),
          })
          await retryDelay(attempt)
          continue
        }
        throw error
      }
      if (response.status < 200 || response.status >= 300) {
        const detail = options.hideResponseBody
          ? ''
          : typeof response.data === 'string'
            ? response.data
            : JSON.stringify(response.data)
        const error = new Error(`同步服务器返回 HTTP ${response.status}${detail ? `：${detail.slice(0, 180)}` : ''}`)
        logDiagnostic(
          '网络',
          `${method} ${path.split('?')[0]} 返回 HTTP ${response.status}`,
          isGatewayFailure(response.status) && attempt + 1 < MAX_REQUEST_ATTEMPTS ? 'warn' : 'error',
          detail ? detail.slice(0, 500) : { status: response.status, responseBody: '[hidden]' },
        )
        if (isGatewayFailure(response.status) && attempt + 1 < MAX_REQUEST_ATTEMPTS) {
          await retryDelay(attempt)
          continue
        }
        throw error
      }
      return (
        typeof response.data === 'string'
          ? JSON.parse(response.data)
          : response.data
      ) as T
    }
    let response: Response
    try {
      response = await fetch(url, {
        ...init,
        headers: requestHeaders(token, init),
      })
    } catch (error) {
      logDiagnosticError('网络', error, `${method} ${safePath} 请求失败`)
      if (isRetryableNetworkError(error) && attempt + 1 < MAX_REQUEST_ATTEMPTS) {
        logDiagnostic('网络', `${method} ${safePath} 请求失败，准备重试`, 'warn', {
          attempt: attempt + 1,
        })
        await retryDelay(attempt)
        continue
      }
      throw error
    }
    if (!response.ok) {
      const detail = options.hideResponseBody
        ? ''
        : await response.text().catch(() => '')
      const error = new Error(
        `同步服务器返回 HTTP ${response.status}${detail ? `：${detail.slice(0, 180)}` : ''}`,
      )
      logDiagnostic(
        '网络',
        `${method} ${safePath} 返回 HTTP ${response.status}`,
        isGatewayFailure(response.status) && attempt + 1 < MAX_REQUEST_ATTEMPTS ? 'warn' : 'error',
        detail ? detail.slice(0, 500) : { status: response.status, responseBody: '[hidden]' },
      )
      if (isGatewayFailure(response.status) && attempt + 1 < MAX_REQUEST_ATTEMPTS) {
        await retryDelay(attempt)
        continue
      }
      throw error
    }
    logDiagnostic('网络', `${method} ${safePath} 返回 HTTP ${response.status}`, 'info')
    return response.json() as Promise<T>
  }
  throw new Error('同步请求失败')
}

export async function pairLibrary(input: string): Promise<SyncSettings> {
  const target = parsePairingInput(input)
  const deviceName = pairingDeviceName()
  logDiagnostic('配对', '开始一次性设备配对', 'info', {
    serverUrl: target.serverUrl,
    inputFormat: input.trim().startsWith('{') ? 'payload' : 'code',
  })
  let response: PairingResponse
  try {
    response = await requestJson<PairingResponse>(
      target.serverUrl,
      '/v1/pair',
      {
        method: 'POST',
        body: JSON.stringify({
          code: target.code,
          device_name: deviceName,
        }),
      },
      '',
      { hideResponseBody: true },
    )
  } catch (error) {
    throw pairingRequestError(error)
  }
  const vaultId = stringValue(response.vault_id)
  const deviceId = stringValue(response.device_id)
  const deviceToken = stringValue(response.device_token)
  if (!vaultId || !deviceId || !deviceToken) {
    throw new Error('配对服务器返回的信息不完整，请稍后重试')
  }
  const settings: SyncSettings = {
    serverUrl: target.serverUrl,
    vaultId,
    deviceId,
    deviceToken,
    deviceName: stringValue(response.device_name) || deviceName,
    pairedAt: Date.now(),
  }
  await replaceLibraryWithPairing(settings)
  logDiagnostic('配对', '设备凭证已保存到本机', 'info', {
    serverUrl: settings.serverUrl,
    deviceName: settings.deviceName,
  })
  return settings
}

async function sha256Hex(bytes: ArrayBuffer): Promise<string> {
  const digest = await crypto.subtle.digest('SHA-256', bytes)
  return Array.from(new Uint8Array(digest))
    .map((value) => value.toString(16).padStart(2, '0'))
    .join('')
}

function decodeBase64(value: string): Uint8Array {
  const binary = atob(value)
  const bytes = new Uint8Array(binary.length)
  for (let index = 0; index < binary.length; index += 1) {
    bytes[index] = binary.charCodeAt(index)
  }
  return bytes
}

async function runLimited<T>(
  items: T[],
  concurrency: number,
  worker: (item: T) => Promise<void>,
): Promise<void> {
  let nextIndex = 0
  let firstError: unknown
  const runners = Array.from(
    { length: Math.min(concurrency, items.length) },
    async () => {
      while (nextIndex < items.length) {
        const item = items[nextIndex]
        nextIndex += 1
        try {
          await worker(item)
        } catch (error) {
          firstError ??= error
        }
      }
    },
  )
  await Promise.all(runners)
  if (firstError) throw firstError
}

async function downloadBlob(settings: SyncSettings, hash: string): Promise<string> {
  const path = `/v1/vaults/${encodeURIComponent(settings.vaultId)}/blobs/${hash}`
  const url = apiUrl(settings.serverUrl, path)
  let bytes: Uint8Array
  if (canUseNativeHttp(url)) {
    const response = await nativeHttpRequest(
      url,
      settings.deviceToken,
      settings.serverUrl,
      path,
      {},
      'arraybuffer',
    )
    if (response.status < 200 || response.status >= 300) {
      throw new Error(`下载正文失败：HTTP ${response.status}`)
    }
    if (typeof response.data !== 'string') {
      throw new Error('Android 原生 HTTP 返回的正文不是 base64')
    }
    bytes = decodeBase64(response.data)
  } else {
    const response = await fetch(url, {
      headers: { Authorization: `Bearer ${settings.deviceToken}` },
    })
    if (!response.ok) {
      logDiagnostic('正文', '正文请求失败', 'error', {
        path,
        status: response.status,
      })
      throw new Error(`下载正文失败：HTTP ${response.status}`)
    }
    bytes = new Uint8Array(await response.arrayBuffer())
  }
  const actual = await sha256Hex(bytes.buffer.slice(
    bytes.byteOffset,
    bytes.byteOffset + bytes.byteLength,
  ) as ArrayBuffer)
  if (actual !== hash) throw new Error('下载正文的 SHA-256 校验失败')
  return new TextDecoder().decode(bytes)
}

function isMarkdownPath(path: string): boolean {
  const normalized = path.replace(/\\/g, '/')
  if (!normalized.toLowerCase().endsWith('.md')) return false
  return !normalized.split('/').some((part) => [
    '.trash',
    '.yebian',
    '.git',
    '.obsidian',
    'node_modules',
    'target',
    'Attachments',
    '90-Templates',
  ].includes(part))
}

function annotationFromPayload(row: RawAnnotationRow): MobileAnnotation {
  return {
    id: String(row.id),
    noteId: String(row.note_id),
    blockId: String(row.block_id),
    segments: parseSegments(row.segments_json),
    quote: String(row.quote ?? ''),
    body: String(row.body ?? ''),
    kind: String(row.kind ?? '标记'),
    color: String(row.color || 'gold'),
    style: row.style === 'highlighter' ? 'highlighter' : 'underline',
    createdAt: Number(row.created_at ?? Date.now()),
    remoteHlc: '',
    pending: false,
  }
}

async function applyOperationMaps(
  settings: SyncSettings,
  latestFiles: Map<string, RemoteOp>,
  latestAnnotations: Map<string, RemoteOp>,
): Promise<ApplySummary> {
  const summary: ApplySummary = {
    filesSeen: latestFiles.size,
    filesDeleted: 0,
    skippedWithoutHash: 0,
    filesUnchanged: 0,
    downloaded: 0,
    hidden: 0,
    stored: 0,
    annotationsSeen: latestAnnotations.size,
    annotationsDeleted: 0,
    annotationsStored: 0,
    annotationsSkipped: 0,
    noteCount: 0,
  }
  logDiagnostic('同步', '开始写入本地库', 'info', {
    files: latestFiles.size,
    annotations: latestAnnotations.size,
  })
  const pendingIds = new Set((await mobileDb.outbox.toCollection().primaryKeys()).map(String))
  const downloads: Array<{
    path: string
    op: RemoteOp
    hash: string
    existing?: MobileNote
  }> = []
  for (const [path, op] of latestFiles) {
    if (op.kind === 'delete') {
      const existing = await mobileDb.notes.where('relPath').equals(path).first()
      if (existing) {
        await mobileDb.notes.delete(existing.id)
        summary.filesDeleted += 1
      }
      continue
    }
    const payload = op.payload
    const hash = typeof payload?.hash === 'string' ? payload.hash : ''
    if (!hash) {
      summary.skippedWithoutHash += 1
      logDiagnostic('同步', '跳过没有正文哈希的文件操作', 'warn', { path, hlc: op.hlc })
      continue
    }
    const existing = await mobileDb.notes.where('relPath').equals(path).first()
    if (existing?.blobHash === hash && existing.remoteHlc >= op.hlc) {
      summary.filesUnchanged += 1
      continue
    }
    downloads.push({ path, op, hash, existing })
  }
  logDiagnostic('正文', `开始下载 ${downloads.length} 篇正文`, 'info', {
    concurrency: DOWNLOAD_CONCURRENCY,
  })
  await runLimited(downloads, DOWNLOAD_CONCURRENCY, async ({ path, op, hash, existing }) => {
    let source: string
    try {
      source = await downloadBlob(settings, hash)
    } catch (error) {
      logDiagnosticError('正文', error, `${path} 下载失败`)
      throw new Error(`${path} 下载失败：${error instanceof Error ? error.message : String(error)}`)
    }
    summary.downloaded += 1
    if (summary.downloaded % 10 === 0 || summary.downloaded === downloads.length) {
      logDiagnostic('正文', `已处理 ${summary.downloaded}/${downloads.length} 篇`, 'info', {
        currentPath: path,
      })
    }
    const meta = noteMetadata(source, path)
    if (meta.hidden) {
      if (existing) await mobileDb.notes.delete(existing.id)
      summary.hidden += 1
      return
    }
    const id = await noteIdForPath(path, meta.id)
    const next: MobileNote = {
      id,
      relPath: path,
      title: meta.title,
      body: meta.body,
      text: meta.text,
      tags: meta.tags,
      people: meta.people,
      events: meta.events,
      periods: meta.periods,
      author: meta.author,
      date: meta.date,
      published: meta.published,
      chars: meta.chars,
      blobHash: hash,
      remoteHlc: op.hlc,
      updatedAt: Number(String(op.hlc).slice(0, 13)) || Date.now(),
      downloadedAt: Date.now(),
      hasAnnotations: false,
    }
    if (existing && existing.id !== id) await mobileDb.notes.delete(existing.id)
    await mobileDb.notes.put(next)
    summary.stored += 1
  })

  for (const [id, op] of latestAnnotations) {
    const existing = await mobileDb.annotations.get(id)
    if (pendingIds.has(id) || (existing?.remoteHlc && existing.remoteHlc >= op.hlc)) {
      summary.annotationsSkipped += 1
      continue
    }
    if (op.kind === 'delete') {
      await mobileDb.annotations.delete(id)
      summary.annotationsDeleted += 1
      continue
    }
    if (!op.payload) {
      summary.annotationsSkipped += 1
      continue
    }
    const annotation = annotationFromPayload(op.payload as unknown as RawAnnotationRow)
    annotation.remoteHlc = op.hlc
    await mobileDb.annotations.put(annotation)
    summary.annotationsStored += 1
  }

  for (const note of await mobileDb.notes.toArray()) {
    const count = await mobileDb.annotations.where('noteId').equals(note.id).count()
    if ((count > 0) !== note.hasAnnotations) {
      await mobileDb.notes.update(note.id, { hasAnnotations: count > 0 })
    }
  }
  summary.noteCount = await mobileDb.notes.count()
  logDiagnostic('同步', '本地库写入完成', 'info', summary)
  return summary
}

async function pullAll(settings: SyncSettings): Promise<number> {
  const snapshot = await readSyncSnapshot()
  let cursor = snapshot.cursor
  const latestFiles = new Map<string, RemoteOp>()
  const latestAnnotations = new Map<string, RemoteOp>()
  let pages = 0
  let opsRead = 0
  logDiagnostic('同步', '开始增量拉取', 'info', { cursor })
  for (;;) {
    const response = await requestJson<PullResponse>(
      settings.serverUrl,
      `/v1/vaults/${encodeURIComponent(settings.vaultId)}/ops?cursor=${cursor}&limit=${PULL_LIMIT}`,
      {},
      settings.deviceToken,
    )
    for (const entry of response.ops) {
      const op = entry.op
      if (op.entity === FILE_ENTITY && isMarkdownPath(op.pk)) {
        const previous = latestFiles.get(op.pk)
        if (!previous || previous.hlc <= op.hlc) latestFiles.set(op.pk, op)
      } else if (op.entity === ANNOTATION_ENTITY) {
        const previous = latestAnnotations.get(op.pk)
        if (!previous || previous.hlc <= op.hlc) latestAnnotations.set(op.pk, op)
      }
    }
    pages += 1
    opsRead += response.ops.length
    cursor = response.cursor
    if (!response.has_more) break
  }
  logDiagnostic('同步', '增量拉取完成', 'info', {
    pages,
    opsRead,
    files: latestFiles.size,
    annotations: latestAnnotations.size,
    cursor,
  })
  const applied = await applyOperationMaps(settings, latestFiles, latestAnnotations)
  // Keep the old cursor until every file and annotation has been applied.
  // Saving page cursors before that point can permanently skip file ops if the
  // app is closed or a blob download fails midway.
  await saveSyncSnapshot({
    ...snapshot,
    cursor,
    lastSyncAt: Date.now(),
    lastError: '',
  })
  logDiagnostic('同步', '增量游标已保存', 'info', {
    cursor,
    noteCount: applied.noteCount,
  })
  return cursor
}

async function applySnapshot(settings: SyncSettings): Promise<number> {
  logDiagnostic('同步', '请求快照', 'info', {
    serverUrl: settings.serverUrl,
    vaultId: settings.vaultId,
  })
  const snapshot = await requestJson<SnapshotResponse>(
    settings.serverUrl,
    `/v1/vaults/${encodeURIComponent(settings.vaultId)}/snapshot`,
    {},
    settings.deviceToken,
  )
  if (!Array.isArray(snapshot.files) || !Array.isArray(snapshot.annotations)) {
    const error = new Error('快照响应格式错误：files 或 annotations 不是数组')
    logDiagnostic('同步', error.message, 'error', snapshot)
    throw error
  }
  logDiagnostic('同步', '快照响应已解析', 'info', {
    files: snapshot.files.length,
    annotations: snapshot.annotations.length,
    cursor: snapshot.cursor,
  })
  const files = new Map<string, RemoteOp>()
  const annotations = new Map<string, RemoteOp>()
  for (const op of snapshot.files) {
    if (isMarkdownPath(op.pk)) files.set(op.pk, op)
  }
  for (const op of snapshot.annotations) annotations.set(op.pk, op)
  logDiagnostic('同步', '快照文件已筛选', 'info', {
    received: snapshot.files.length,
    eligibleMarkdown: files.size,
  })
  const applied = await applyOperationMaps(settings, files, annotations)
  logDiagnostic('同步', '快照处理完成', 'info', {
    cursor: snapshot.cursor,
    noteCount: applied.noteCount,
  })
  return snapshot.cursor
}

export async function pushOutbox(settings: SyncSettings): Promise<number> {
  const entries = await mobileDb.outbox.orderBy('createdAt').toArray()
  if (!entries.length) return 0
  const batches: OutboxEntry[][] = []
  for (let index = 0; index < entries.length; index += 100) {
    batches.push(entries.slice(index, index + 100))
  }
  let sent = 0
  for (const batch of batches) {
    const response = await requestJson<{ accepted?: unknown }>(
      settings.serverUrl,
      `/v1/vaults/${encodeURIComponent(settings.vaultId)}/ops`,
      {
        method: 'POST',
        body: JSON.stringify({ ops: batch.map((entry) => entry.op) }),
      },
      settings.deviceToken,
    )
    const accepted = response?.accepted
    if (!Array.isArray(accepted) || accepted.some((id) => typeof id !== 'string')) {
      throw new Error('同步响应格式错误：缺少有效的 accepted 确认列表')
    }
    const acceptedIds = new Set(accepted as string[])
    const missing = batch.filter((entry) => !acceptedIds.has(entry.op.op_id))
    if (missing.length > 0) {
      // Only drop outbox rows the server explicitly confirmed. Keeping the
      // unconfirmed ops means the next sync retries them instead of losing
      // annotations permanently.
      throw new Error(`服务端未确认全部标注变更（缺少 ${missing.length} 条），将在下次同步重试`)
    }
    await mobileDb.outbox.bulkDelete(batch.map((entry) => entry.id))
    await mobileDb.annotations
      .where('id')
      .anyOf(batch.map((entry) => entry.op.pk))
      .modify({ pending: false })
    sent += batch.length
  }
  return sent
}

export async function syncLibrary(): Promise<{ pulledCursor: number; pushed: number }> {
  const settings = await readSyncSettings()
  if (!settings.vaultId.trim() || !settings.deviceToken.trim() || !settings.deviceId.trim()) {
    throw new Error('请先在电脑端生成连接码，并在这台手机上完成配对')
  }
  const before = await readSyncSnapshot()
  const mode = before.cursor === 0 ? 'snapshot' : 'incremental'
  logDiagnostic('同步', '同步开始', 'info', {
    mode,
    cursor: before.cursor,
    serverUrl: settings.serverUrl,
  })
  const pulledCursor = before.cursor === 0
    ? await applySnapshot(settings)
    : await pullAll(settings)
  logDiagnostic('同步', '拉取阶段完成，准备上传待同步标注', 'info', {
    pulledCursor,
  })
  const pushed = await pushOutbox(settings)
  const snapshot = await readSyncSnapshot()
  await saveSyncSnapshot({
    ...snapshot,
    cursor: pulledCursor,
    lastSyncAt: Date.now(),
    lastError: '',
  })
  logDiagnostic('同步', '同步完成', 'info', {
    pulledCursor,
    pushed,
    noteCount: await mobileDb.notes.count(),
    annotationCount: await mobileDb.annotations.count(),
  })
  return { pulledCursor, pushed }
}

export async function recordSyncError(error: unknown): Promise<void> {
  logDiagnosticError('同步', error, '同步失败')
  const snapshot = await readSyncSnapshot()
  await saveSyncSnapshot({
    ...snapshot,
    lastError: userFacingSyncError(error),
  })
}
