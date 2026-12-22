import type { NoteMeta } from '../types'

export const VIBEFATHER_MODULE_FOLDER = 'VibeFather学习'
export const VIBEFATHER_MODULE_TAG = '模块/VibeFather学习'

type ModuleNote = Pick<NoteMeta, 'relPath' | 'tags'>

export function isVibeFatherModuleNote(note: ModuleNote | null | undefined): boolean {
  if (!note) return false
  const path = (note.relPath ?? '').replace(/\\/g, '/')
  const inFolder = path === VIBEFATHER_MODULE_FOLDER || path.startsWith(`${VIBEFATHER_MODULE_FOLDER}/`)
  const tagged = (note.tags ?? []).some(
    (tag) => tag.trim().toLowerCase() === VIBEFATHER_MODULE_TAG.toLowerCase(),
  )
  return inFolder || tagged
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
