import { Capacitor, CapacitorHttp, type HttpResponseType } from '@capacitor/core'

import {
  mobileDb,
  readSyncSettings,
  readSyncSnapshot,
  saveSyncSnapshot,
} from './db'
import { defaultSyncSettings } from './config'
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

export function userFacingSyncError(error: unknown): string {
  const message = error instanceof Error ? error.message : String(error)
  if (/Failed to fetch|NetworkError|Load failed/i.test(message)) {
    if (defaultSyncSettings.serverUrl.startsWith('http://10.88.')) {
      return `同步请求失败：${message}。请确认 WireGuard 已连接，具体阶段见“同步诊断”。`
    }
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

function requestHeaders(settings: SyncSettings, init: RequestInit): Record<string, string> {
  return {
    Authorization: `Bearer ${settings.token}`,
    ...(init.body ? { 'Content-Type': 'application/json' } : {}),
    ...Object.fromEntries(new Headers(init.headers).entries()),
  }
}

async function nativeHttpRequest(
  url: string,
  settings: SyncSettings,
  path: string,
  init: RequestInit,
  responseType: HttpResponseType,
): Promise<{ status: number; data: unknown }> {
  logDiagnostic('网络', '使用 Android 原生 HTTP 请求', 'info', {
    method: init.method || 'GET',
    path: path.split('?')[0],
    responseType,
  })
  try {
    const response = await CapacitorHttp.request({
      url,
      method: init.method || 'GET',
      headers: requestHeaders(settings, init),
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

async function requestJson<T>(
  settings: SyncSettings,
  path: string,
  init: RequestInit = {},
): Promise<T> {
  const url = apiUrl(settings.serverUrl, path)
  const method = init.method || 'GET'
  if (canUseNativeHttp(url)) {
    const response = await nativeHttpRequest(url, settings, path, init, 'json')
    if (response.status < 200 || response.status >= 300) {
      const detail = typeof response.data === 'string'
        ? response.data
        : JSON.stringify(response.data)
      const error = new Error(
        `同步服务器返回 HTTP ${response.status}${detail ? `：${detail.slice(0, 180)}` : ''}`,
      )
      logDiagnostic(
        '网络',
        `${method} ${path.split('?')[0]} 返回 HTTP ${response.status}`,
        'error',
        detail.slice(0, 500),
      )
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
      headers: requestHeaders(settings, init),
    })
  } catch (error) {
    logDiagnosticError('网络', error, `${method} ${path.split('?')[0]} 请求失败`)
    throw error
  }
  if (!response.ok) {
    const detail = await response.text().catch(() => '')
    const error = new Error(
      `同步服务器返回 HTTP ${response.status}${detail ? `：${detail.slice(0, 180)}` : ''}`,
    )
    logDiagnostic(
      '网络',
      `${method} ${path.split('?')[0]} 返回 HTTP ${response.status}`,
      'error',
      detail.slice(0, 500),
    )
    throw error
  }
  return response.json() as Promise<T>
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
      settings,
      path,
      { headers: { Authorization: `Bearer ${settings.token}` } },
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
      headers: { Authorization: `Bearer ${settings.token}` },
    })
    if (!response.ok) throw new Error(`下载正文失败：HTTP ${response.status}`)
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
      settings,
      `/v1/vaults/${encodeURIComponent(settings.vaultId)}/ops?cursor=${cursor}&limit=${PULL_LIMIT}`,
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
  const snapshot = await requestJson<SnapshotResponse>(settings, `/v1/vaults/${encodeURIComponent(settings.vaultId)}/snapshot`)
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
    await requestJson<{ accepted: string[] }>(
      settings,
      `/v1/vaults/${encodeURIComponent(settings.vaultId)}/ops`,
      {
        method: 'POST',
        body: JSON.stringify({ ops: batch.map((entry) => entry.op) }),
      },
    )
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
  if (!settings.vaultId.trim() || !settings.token.trim()) {
    throw new Error('请先填写笔记库 ID 和 Token')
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
