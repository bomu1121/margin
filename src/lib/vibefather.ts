import type { NoteMeta } from '../types'

export const VIBEFATHER_MODULE_FOLDER = 'VibeFather学习'
export const VIBEFATHER_MODULE_TAG = '模块/VibeFather学习'

type ModuleNote = Pick<NoteMeta, 'relPath' | 'tags'>

export type VibeFatherNoteKind = 'map' | 'guide' | 'entry' | 'concept' | 'tutorial'
export type VibeFatherConceptStatus = 'complete' | 'pending' | 'summary'

const moduleOrderCollator = new Intl.Collator('zh-Hans-CN', { numeric: true, sensitivity: 'base' })

export interface VibeFatherConceptCard {
  id: string
  title: string
  relPath: string
  tags: string[]
  chars: number
  mtime: number
  date: string
  kind: 'concept'
  category: string
  status: VibeFatherConceptStatus
  statusLabel: string
}

export function isVibeFatherModuleNote(note: ModuleNote | null | undefined): boolean {
  if (!note) return false
  const path = (note.relPath ?? '').replace(/\\/g, '/')
  const inFolder = path === VIBEFATHER_MODULE_FOLDER || path.startsWith(`${VIBEFATHER_MODULE_FOLDER}/`)
  const tagged = (note.tags ?? []).some(
    (tag) => tag.trim().toLowerCase() === VIBEFATHER_MODULE_TAG.toLowerCase(),
  )
  return inFolder || tagged
}

export function vibeFatherNoteKind(tags: string[] | null | undefined): VibeFatherNoteKind {
  const list = tags ?? []
  if (list.includes('类型/学习地图')) return 'map'
  if (list.includes('类型/模块说明')) return 'guide'
  if (list.includes('类型/教程入口')) return 'entry'
  if (list.includes('类型/教程概念')) return 'concept'
  return 'tutorial'
}

export function vibeFatherConceptCategory(tags: string[] | null | undefined): string {
  return (tags ?? [])
    .find((tag) => tag.startsWith('教程分类/'))
    ?.slice('教程分类/'.length)
    .trim() ?? ''
}

export function vibeFatherConceptOrder(tags: string[] | null | undefined): string {
  return (tags ?? [])
    .find((tag) => tag.startsWith('教程序号/'))
    ?.slice('教程序号/'.length)
    .trim() ?? ''
}

export function compareVibeFatherNotes(
  left: Pick<NoteMeta, 'relPath' | 'tags'>,
  right: Pick<NoteMeta, 'relPath' | 'tags'>,
): number {
  const leftOrder = vibeFatherConceptOrder(left.tags)
  const rightOrder = vibeFatherConceptOrder(right.tags)
  if (leftOrder || rightOrder) {
    if (leftOrder && !rightOrder) return -1
    if (!leftOrder && rightOrder) return 1
    if (leftOrder !== rightOrder) return moduleOrderCollator.compare(leftOrder, rightOrder)
  }
  return moduleOrderCollator.compare(left.relPath, right.relPath)
}

export function vibeFatherConceptStatus(tags: string[] | null | undefined): VibeFatherConceptStatus {
  const list = tags ?? []
  if (list.includes('状态/已补全')) return 'complete'
  if (list.includes('状态/待补全')) return 'pending'
  return 'summary'
}

export function vibeFatherConceptStatusLabel(status: VibeFatherConceptStatus | 'ready' | string): string {
  if (status === 'complete') return '已补全'
  if (status === 'pending') return '待补全'
  return '摘要已整理'
}

export function toVibeFatherConceptCard(note: NoteMeta): VibeFatherConceptCard | null {
  if (!isVibeFatherModuleNote(note)) return null
  if (vibeFatherNoteKind(note.tags) !== 'concept') return null
  const status = vibeFatherConceptStatus(note.tags)
  return {
    id: note.id,
    title: note.title,
    relPath: note.relPath,
    tags: [...(note.tags ?? [])],
    chars: Number(note.chars || 0),
    mtime: note.mtime,
    date: note.date,
    kind: 'concept',
    category: vibeFatherConceptCategory(note.tags),
    status,
    statusLabel: vibeFatherConceptStatusLabel(status),
  }
}

export function isVibeFatherUrl(value: string | null | undefined): boolean {
  const raw = (value ?? '').trim()
  if (!raw) return false
  try {
    const url = new URL(raw, 'https://localhost/')
    if (url.protocol !== 'http:' && url.protocol !== 'https:') return false
    const host = url.hostname.replace(/\.$/, '').toLowerCase()
    return host === 'vibefather.ai' || host.endsWith('.vibefather.ai')
  } catch {
    return false
  }
}
