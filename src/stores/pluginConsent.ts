import { reactive } from 'vue'

export interface NoteConsentView {
  pluginId: string
  pluginName: string
  noteId: string
  noteTitle: string
}

interface PendingConsent extends NoteConsentView {
  resolve: (allowed: boolean) => void
}

export const pluginConsent = reactive<{ current: NoteConsentView | null }>({
  current: null,
})

const queue: PendingConsent[] = []
let active: PendingConsent | null = null

/** Ask before a command plugin reads a note other than the open one. The
 * grant lasts for this single call and is never written to plugin state. */
export function requestNoteConsent(view: NoteConsentView): Promise<boolean> {
  return new Promise((resolve) => {
    queue.push({ ...view, resolve })
    pump()
  })
}

export function resolveNoteConsent(allowed: boolean): void {
  if (!active) return
  const settled = active
  active = null
  pluginConsent.current = null
  settled.resolve(allowed)
  pump()
}

/** Fail closed if the app tears down while a prompt is still queued. */
export function denyPendingNoteConsent(): void {
  if (active) {
    const settled = active
    active = null
    settled.resolve(false)
  }
  for (const pending of queue.splice(0)) pending.resolve(false)
  pluginConsent.current = null
}

function pump(): void {
  if (active) return
  const next = queue.shift()
  if (!next) {
    pluginConsent.current = null
    return
  }
  active = next
  pluginConsent.current = {
    pluginId: next.pluginId,
    pluginName: next.pluginName,
    noteId: next.noteId,
    noteTitle: next.noteTitle,
  }
}
