import type { Annotation, AnnotationSegment } from '../types'

export interface MobileNote {
  id: string
  relPath: string
  title: string
  body: string
  text: string
  tags: string[]
  people: string[]
  events: string[]
  periods: string[]
  author: string
  date: string
  published: string
  chars: number
  blobHash: string
  remoteHlc: string
  updatedAt: number
  downloadedAt: number
  hasAnnotations: boolean
}

export interface MobileAnnotation extends Annotation {
  remoteHlc: string
  pending: boolean
}

export interface SyncSettings {
  serverUrl: string
  vaultId: string
  deviceId: string
  deviceToken: string
  deviceName: string
  pairedAt: number
}

export interface SyncSnapshot {
  cursor: number
  lastSyncAt: number
  lastError: string
}

export interface RemoteOp {
  op_id: string
  entity: string
  pk: string
  kind: 'upsert' | 'delete' | string
  hlc: string
  device_id: string
  codec?: string
  payload: Record<string, unknown> | null
}

export interface OutboxEntry {
  id: string
  op: RemoteOp
  createdAt: number
}

export interface RawAnnotationRow {
  id: string
  note_id: string
  block_id: string
  segments_json?: string
  quote: string
  body: string
  kind: string
  color: string
  style?: string
  created_at: number
}

export interface ParsedFrontMatter {
  data: Record<string, unknown>
  body: string
}

export function parseSegments(value: unknown): AnnotationSegment[] {
  if (Array.isArray(value)) return value as AnnotationSegment[]
  if (typeof value !== 'string' || !value.trim()) return []
  try {
    const parsed = JSON.parse(value) as unknown
    return Array.isArray(parsed) ? parsed as AnnotationSegment[] : []
  } catch {
    return []
  }
}
