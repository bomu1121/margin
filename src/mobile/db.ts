import Dexie, { type EntityTable } from 'dexie'

import { defaultSyncSettings } from './config'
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

export async function readSyncSettings(): Promise<SyncSettings> {
  return getState<SyncSettings>('sync-settings', { ...defaultSyncSettings })
}

export async function saveSyncSettings(settings: SyncSettings): Promise<void> {
  await setState('sync-settings', settings)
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
