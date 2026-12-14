import Dexie, { type EntityTable } from 'dexie'

import { defaultSyncServerUrl, defaultSyncSettings } from './config'
import type {
  MobileAnnotation,
  MobileNote,
  OutboxEntry,
  SyncSettings,
  SyncSnapshot,
} from './types'

interface MobileStateRow {
  key: string
  value: unknown
}

class MobileDatabase extends Dexie {
  notes!: EntityTable<MobileNote, 'id'>
  annotations!: EntityTable<MobileAnnotation, 'id'>
  outbox!: EntityTable<OutboxEntry, 'id'>
  state!: EntityTable<MobileStateRow, 'key'>

  constructor() {
    super('wensu-mobile')
    this.version(1).stores({
      notes: 'id, relPath, title, updatedAt, downloadedAt, *tags',
      annotations: 'id, noteId, blockId, createdAt',
      outbox: 'id, createdAt',
      state: 'key',
    })
    // Booleans are not valid IndexedDB keys. Keep the columns on the records
    // for filtering in memory, but do not declare them as indexes.
    this.version(2).stores({
      notes: 'id, relPath, title, updatedAt, downloadedAt, *tags',
      annotations: 'id, noteId, blockId, createdAt',
      outbox: 'id, createdAt',
      state: 'key',
    })
  }
}

export const mobileDb = new MobileDatabase()

export async function getState<T>(key: string, fallback: T): Promise<T> {
  const row = await mobileDb.state.get(key)
  return (row?.value as T | undefined) ?? fallback
}

export async function setState(key: string, value: unknown): Promise<void> {
  await mobileDb.state.put({ key, value })
}

function recordValue(value: unknown): Record<string, unknown> | null {
  return value && typeof value === 'object'
    ? value as Record<string, unknown>
    : null
}

function stringValue(value: unknown): string {
  return typeof value === 'string' ? value.trim() : ''
}

function normalizeSettings(value: unknown): SyncSettings {
  const record = recordValue(value)
  if (!record) return { ...defaultSyncSettings }
  const clean: SyncSettings = {
    serverUrl: stringValue(record.serverUrl).replace(/\/+$/, '') || defaultSyncServerUrl,
    vaultId: stringValue(record.vaultId),
    deviceId: stringValue(record.deviceId),
    deviceToken: stringValue(record.deviceToken),
    deviceName: stringValue(record.deviceName),
    pairedAt: typeof record.pairedAt === 'number' && Number.isFinite(record.pairedAt)
      ? record.pairedAt
      : 0,
  }
  if (!clean.vaultId || !clean.deviceId || !clean.deviceToken) {
    return { ...defaultSyncSettings, serverUrl: clean.serverUrl }
  }
  return clean
}

function hasRetiredCredentials(value: unknown): boolean {
  const record = recordValue(value)
  if (!record) return false
  const legacyToken = stringValue(record.token)
  const hasVault = Boolean(stringValue(record.vaultId))
  const hasDeviceSession = Boolean(
    stringValue(record.deviceId)
    && stringValue(record.deviceToken)
    && hasVault,
  )
  return Boolean(legacyToken || (hasVault && !hasDeviceSession))
}

/**
 * Remove the retired long-lived vault token from older installs. Clearing the
 * offline tables in the same transaction prevents notes from two different
 * vaults being mixed when the user pairs again.
 */
export async function prepareMobileDatabase(): Promise<boolean> {
  return mobileDb.transaction(
    'rw',
    mobileDb.notes,
    mobileDb.annotations,
    mobileDb.outbox,
    mobileDb.state,
    async () => {
      const row = await mobileDb.state.get('sync-settings')
      if (!row || !hasRetiredCredentials(row.value)) return false
      await mobileDb.notes.clear()
      await mobileDb.annotations.clear()
      await mobileDb.outbox.clear()
      await mobileDb.state.clear()
      await mobileDb.state.put({
        key: 'sync-settings',
        value: { ...defaultSyncSettings },
      })
      await mobileDb.state.put({
        key: 'sync-snapshot',
        value: { cursor: 0, lastSyncAt: 0, lastError: '' },
      })
      return true
    },
  )
}

export async function readSyncSettings(): Promise<SyncSettings> {
  const row = await mobileDb.state.get('sync-settings')
  return normalizeSettings(row?.value)
}

export async function saveSyncSettings(settings: SyncSettings): Promise<void> {
  await setState('sync-settings', normalizeSettings(settings))
}

/**
 * Store a freshly paired device and clear every vault-scoped offline table
 * atomically. A pairing code may point at a different vault than the previous
 * one, so retaining the old notes or cursor would show incorrect content.
 */
export async function replaceLibraryWithPairing(settings: SyncSettings): Promise<void> {
  const clean = normalizeSettings(settings)
  if (!clean.vaultId || !clean.deviceId || !clean.deviceToken) {
    throw new Error('设备配对结果不完整')
  }
  await mobileDb.transaction(
    'rw',
    mobileDb.notes,
    mobileDb.annotations,
    mobileDb.outbox,
    mobileDb.state,
    async () => {
      await mobileDb.notes.clear()
      await mobileDb.annotations.clear()
      await mobileDb.outbox.clear()
      await mobileDb.state.clear()
      await mobileDb.state.put({ key: 'sync-settings', value: clean })
      await mobileDb.state.put({
        key: 'sync-snapshot',
        value: { cursor: 0, lastSyncAt: 0, lastError: '' },
      })
    },
  )
}

/**
 * Forget this phone's credential while keeping downloaded notes available for
 * offline reading. Pairing again will replace the vault-scoped cache atomically.
 */
export async function clearDeviceCredentials(): Promise<void> {
  await mobileDb.transaction('rw', mobileDb.state, async () => {
    const current = normalizeSettings((await mobileDb.state.get('sync-settings'))?.value)
    await mobileDb.state.put({
      key: 'sync-settings',
      value: {
        ...defaultSyncSettings,
        serverUrl: current.serverUrl,
      },
    })
    await mobileDb.state.put({
      key: 'sync-snapshot',
      value: { cursor: 0, lastSyncAt: 0, lastError: '' },
    })
  })
}

export async function readSyncSnapshot(): Promise<SyncSnapshot> {
  return getState<SyncSnapshot>('sync-snapshot', {
    cursor: 0,
    lastSyncAt: 0,
    lastError: '',
  })
}

export async function saveSyncSnapshot(snapshot: SyncSnapshot): Promise<void> {
  await setState('sync-snapshot', snapshot)
}

export async function clearLibraryData(): Promise<void> {
  await mobileDb.transaction(
    'rw',
    mobileDb.notes,
    mobileDb.annotations,
    mobileDb.outbox,
    mobileDb.state,
    async () => {
      await mobileDb.notes.clear()
      await mobileDb.annotations.clear()
      await mobileDb.outbox.clear()
      await mobileDb.state.clear()
    },
  )
}
