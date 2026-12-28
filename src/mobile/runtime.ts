import { reactive } from 'vue'

import {
  Capacitor,
} from '@capacitor/core'
import {
  clearDeviceCredentials,
  clearLibraryData,
  getState,
  mobileDb,
  prepareMobileDatabase,
  readSyncSettings,
  readSyncSnapshot,
  saveSyncSnapshot,
  setState,
} from './db'
import {
  defaultSyncSettings,
  embeddedBuildVersion,
  mobileBuildLabel,
} from './config'
import { seedDemoLibrary } from './demo'
import {
  installGlobalDiagnostics,
  logDiagnostic,
  logDiagnosticError,
} from './diagnostics'
import { nextHlc } from './hlc'
import {
  pairLibrary,
  pushOutbox,
  recordSyncError,
  syncLibrary,
  userFacingSyncError,
} from './sync'
import type {
  MobileAnnotation,
  MobileNote,
  OutboxEntry,
  RemoteOp,
  SyncSettings,
  SyncSnapshot,
} from './types'
import { normalizeAnnotationColor, normalizeAnnotationStyle } from '../lib/annotationStyle'

export const mobileRuntime = reactive({
  ready: false,
  demo: false,
  online: navigator.onLine,
  syncing: false,
  notes: [] as MobileNote[],
  annotations: [] as MobileAnnotation[],
  settings: { ...defaultSyncSettings } as SyncSettings,
  snapshot: {
    cursor: 0,
    lastSyncAt: 0,
    lastError: '',
  } as SyncSnapshot,
  pending: 0,
  error: '',
})

export async function refreshMobileData(): Promise<void> {
  const [notes, annotations, settings, snapshot, demo, pending] = await Promise.all([
    mobileDb.notes.toArray(),
    mobileDb.annotations.toArray(),
    readSyncSettings(),
    readSyncSnapshot(),
    getState('demo', false),
    mobileDb.outbox.count(),
  ])
  notes.sort((left, right) => right.updatedAt - left.updatedAt)
  annotations.sort((left, right) => left.createdAt - right.createdAt)
  mobileRuntime.notes = notes
  mobileRuntime.annotations = annotations.map((annotation) => ({
    ...annotation,
    color: normalizeAnnotationColor(annotation.color),
    style: normalizeAnnotationStyle(annotation.style),
  }))
  mobileRuntime.settings = settings
  mobileRuntime.snapshot = snapshot
  mobileRuntime.demo = demo
  mobileRuntime.pending = pending
  mobileRuntime.ready = true
  logDiagnostic('数据库', '界面数据已刷新', 'info', {
    notes: notes.length,
    annotations: annotations.length,
    pending,
    cursor: snapshot.cursor,
    lastSyncAt: snapshot.lastSyncAt,
    lastError: snapshot.lastError,
  })
}

export async function bootstrapMobile(): Promise<void> {
  installGlobalDiagnostics()
  logDiagnostic('启动', '移动阅读器开始启动', 'info', {
    build: embeddedBuildVersion || '未标记构建',
    connection: mobileBuildLabel,
    online: navigator.onLine,
    secureContext: window.isSecureContext,
    fetch: typeof fetch,
    cryptoSubtle: Boolean(crypto.subtle),
    nativePlatform: Capacitor.isNativePlatform(),
    platform: Capacitor.getPlatform(),
    nativeHttpInterface: typeof (
      window as Window & { CapacitorHttpAndroidInterface?: unknown }
    ).CapacitorHttpAndroidInterface,
  })
  try {
    const migrated = await prepareMobileDatabase()
    if (migrated) {
      logDiagnostic('启动', '已清理旧版长期凭证及其缓存', 'warn')
    }
    window.addEventListener('online', () => {
      mobileRuntime.online = true
      logDiagnostic('网络', '设备恢复联网', 'info')
      if (isLibraryPaired()) void syncNow({ quiet: true })
    })
    window.addEventListener('offline', () => {
      mobileRuntime.online = false
      logDiagnostic('网络', '设备已离线', 'warn')
    })
    await refreshMobileData()
    if (
      isLibraryPaired()
      && mobileRuntime.notes.length === 0
      && mobileRuntime.snapshot.cursor > 0
    ) {
      const rescanKey = `library-rescan:${embeddedBuildVersion || 'dev'}`
      if (!await getState(rescanKey, false)) {
        logDiagnostic('数据库', '本地库为空但游标非零，安排一次完整快照重扫', 'warn', {
          cursor: mobileRuntime.snapshot.cursor,
        })
        await setState(rescanKey, true)
        await saveSyncSnapshot({
          ...mobileRuntime.snapshot,
          cursor: 0,
          lastSyncAt: 0,
          lastError: '',
        })
        await refreshMobileData()
      }
    }
    if (isLibraryPaired()) {
      logDiagnostic('启动', '安排自动同步', 'info')
      void syncNow({ quiet: true })
    } else {
      logDiagnostic('启动', '尚未配对笔记库，跳过自动同步', 'warn')
    }
  } catch (error) {
    mobileRuntime.error = userFacingSyncError(error)
    mobileRuntime.ready = true
    logDiagnosticError('启动', error, '移动阅读器启动失败')
  }
}

export function isLibraryPaired(): boolean {
  const settings = mobileRuntime.settings
  return Boolean(settings.vaultId && settings.deviceId && settings.deviceToken)
}

export function noteById(id: string): MobileNote | undefined {
  return mobileRuntime.notes.find((note) => note.id === id)
}

export function annotationsForNote(noteId: string): MobileAnnotation[] {
  return mobileRuntime.annotations.filter((item) => item.noteId === noteId)
}

export async function startDemo(): Promise<void> {
  logDiagnostic('示例库', '清空当前数据并载入示例库', 'info')
  await clearLibraryData()
  await seedDemoLibrary()
  await refreshMobileData()
}

export async function connectWithPairingCode(input: string): Promise<void> {
  if (mobileRuntime.syncing) {
    throw new Error('后台同步正在进行，请等待完成后再配对')
  }
  logDiagnostic('配对', '使用一次性连接码连接笔记库', 'info')
  await pairLibrary(input)
  await refreshMobileData()
  try {
    await syncNow()
  } catch (error) {
    throw new Error(`配对成功，但首次下载失败：${userFacingSyncError(error)}`)
  }
}

export async function disconnectLibrary(): Promise<void> {
  if (mobileRuntime.syncing) {
    throw new Error('后台同步正在进行，请等待完成后再断开连接')
  }
  await clearDeviceCredentials()
  mobileRuntime.error = ''
  await refreshMobileData()
}

export type SyncRunResult = 'completed' | 'failed' | 'busy' | 'demo' | 'unconfigured'

export async function syncNow(options: { quiet?: boolean } = {}): Promise<SyncRunResult> {
  if (mobileRuntime.syncing) {
    logDiagnostic('同步', '已有同步任务运行，跳过本次请求', 'warn')
    return 'busy'
  }
  if (mobileRuntime.demo) {
    logDiagnostic('同步', '当前是示例库，跳过同步', 'info')
    return 'demo'
  }
  if (!isLibraryPaired()) {
    logDiagnostic('同步', '尚未完成设备配对，跳过同步', 'warn')
    return 'unconfigured'
  }
  mobileRuntime.syncing = true
  mobileRuntime.error = ''
  const clearedSnapshot = {
    ...mobileRuntime.snapshot,
    lastError: '',
  }
  mobileRuntime.snapshot = clearedSnapshot
  await saveSyncSnapshot(clearedSnapshot)
  logDiagnostic('同步', '执行同步任务', 'info', {
    quiet: Boolean(options.quiet),
    online: mobileRuntime.online,
    localNotes: mobileRuntime.notes.length,
    cursor: mobileRuntime.snapshot.cursor,
  })
  try {
    const result = await syncLibrary()
    logDiagnostic('同步', '同步任务返回', 'info', result)
    await refreshMobileData()
    return 'completed'
  } catch (error) {
    const message = userFacingSyncError(error)
    mobileRuntime.error = message
    logDiagnosticError('同步', error, '同步任务失败')
    await recordSyncError(error)
    await refreshMobileData()
    if (!options.quiet) throw error
    return 'failed'
  } finally {
    mobileRuntime.syncing = false
  }
}

async function flushPendingQuietly(): Promise<void> {
  if (
    mobileRuntime.demo
    || !mobileRuntime.online
    || !mobileRuntime.settings.vaultId
    || !mobileRuntime.settings.deviceId
    || !mobileRuntime.settings.deviceToken
  ) {
    return
  }
  try {
    await pushOutbox(mobileRuntime.settings)
    await refreshMobileData()
  } catch {
    await recordSyncError('标注已保存在本机，但暂时没有同步到服务器')
  }
}

function annotationRow(annotation: MobileAnnotation): Record<string, unknown> {
  return {
    id: annotation.id,
    note_id: annotation.noteId,
    block_id: annotation.blockId,
    quote: annotation.quote,
    body: annotation.body,
    kind: annotation.kind,
    color: annotation.color,
    style: annotation.style || 'underline',
    segments_json: JSON.stringify(annotation.segments),
    created_at: annotation.createdAt,
  }
}

async function queueAnnotation(annotation: MobileAnnotation, kind: 'upsert' | 'delete'): Promise<void> {
  const id = crypto.randomUUID()
  const op: RemoteOp = {
    op_id: id,
    entity: 'table:annotations',
    pk: annotation.id,
    kind,
    hlc: annotation.remoteHlc || nextHlc(),
    device_id: mobileRuntime.settings.deviceId
      || localStorage.getItem('wensu.mobile.device-id')
      || '',
    codec: 'json',
    payload: kind === 'delete' ? { id: annotation.id } : annotationRow(annotation),
  }
  annotation.remoteHlc = op.hlc
  const entry: OutboxEntry = { id, op, createdAt: Date.now() }
  await mobileDb.outbox.put(entry)
  await mobileDb.annotations.put(annotation)
  await mobileDb.notes.update(annotation.noteId, { hasAnnotations: true })
}

export async function createAnnotation(input: {
  noteId: string
  blockId: string
  quote: string
  body: string
  color: string
  style?: string
  segments: MobileAnnotation['segments']
}): Promise<MobileAnnotation> {
  // Values copied out of Vue refs are Proxies. IndexedDB's structured clone
  // cannot persist them, so normalise the segment objects before touching DB.
  const segments = input.segments.map((segment) => ({
    blockId: segment.blockId,
    start: segment.start,
    end: segment.end,
  }))
  const annotation: MobileAnnotation = {
    id: `a${crypto.randomUUID().replace(/-/g, '')}`,
    noteId: input.noteId,
    blockId: input.blockId,
    segments,
    quote: input.quote.trim(),
    body: input.body.trim(),
    kind: '标记',
    color: input.color || 'gold',
    style: input.style === 'highlighter' ? 'highlighter' : 'underline',
    createdAt: Date.now(),
    remoteHlc: nextHlc(),
    pending: !mobileRuntime.demo,
  }
  if (mobileRuntime.demo) {
    await mobileDb.annotations.put(annotation)
    await mobileDb.notes.update(input.noteId, { hasAnnotations: true })
  } else {
    await queueAnnotation(annotation, 'upsert')
    void flushPendingQuietly()
  }
  await refreshMobileData()
  return annotation
}

export async function editAnnotation(
  id: string,
  input: { body: string; color: string; style?: string },
): Promise<MobileAnnotation> {
  const existing = await mobileDb.annotations.get(id)
  if (!existing) throw new Error('这条标注已经不存在')
  const annotation: MobileAnnotation = {
    ...existing,
    body: input.body.trim(),
    color: input.color || 'gold',
    style: input.style === undefined
      ? existing.style || 'underline'
      : input.style === 'highlighter' ? 'highlighter' : 'underline',
    pending: !mobileRuntime.demo,
    remoteHlc: nextHlc(),
  }
  if (mobileRuntime.demo) {
    await mobileDb.annotations.put(annotation)
  } else {
    await queueAnnotation(annotation, 'upsert')
    void flushPendingQuietly()
  }
  await refreshMobileData()
  return annotation
}

export async function removeAnnotation(id: string): Promise<void> {
  const existing = await mobileDb.annotations.get(id)
  if (!existing) return
  if (mobileRuntime.demo) {
    await mobileDb.annotations.delete(id)
  } else {
    const deleted: MobileAnnotation = {
      ...existing,
      pending: true,
      remoteHlc: nextHlc(),
    }
    const operationId = crypto.randomUUID()
    const op: RemoteOp = {
      op_id: operationId,
      entity: 'table:annotations',
      pk: id,
      kind: 'delete',
      hlc: deleted.remoteHlc,
      device_id: mobileRuntime.settings.deviceId
        || localStorage.getItem('wensu.mobile.device-id')
        || '',
      codec: 'json',
      payload: { id },
    }
    await mobileDb.transaction('rw', mobileDb.annotations, mobileDb.outbox, async () => {
      await mobileDb.annotations.delete(id)
      await mobileDb.outbox.put({ id: operationId, op, createdAt: Date.now() })
    })
    void flushPendingQuietly()
  }
  const remaining = await mobileDb.annotations.where('noteId').equals(existing.noteId).count()
  await mobileDb.notes.update(existing.noteId, { hasAnnotations: remaining > 0 })
  await refreshMobileData()
}
