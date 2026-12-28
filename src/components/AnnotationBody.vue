<script setup lang="ts">
import { computed } from 'vue'
import { useRouter } from 'vue-router'

import * as api from '../lib/api'
import { library } from '../stores/library'

const props = defineProps<{ body: string }>()

const router = useRouter()

function wikiKey(value: string): string {
  return value
    .replace(/\\"/g, '"')
    .replace(/[“”"‘’']/g, '')
    .replace(/\s+/g, '')
    .toLowerCase()
}

function escapeHtml(value: string): string {
  return value
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
}

function resolveWiki(title: string): { id: string; title: string } | null {
  const key = wikiKey(title)
  const direct = library.notes.find((item) => wikiKey(item.title) === key)
  if (direct) return { id: direct.id, title: direct.title }
  const base = title.split('/').pop() ?? title
  const hit = library.notes.find((item) => wikiKey(item.title) === wikiKey(base))
  return hit ? { id: hit.id, title: hit.title } : null
}

/**
 * Annotation bodies stay plain text in the editor, but `[[笔记]]` /
 * `[[笔记|别名]]` wiki links and bare http(s) URLs render as real anchors.
 * Everything is escaped before those two shapes are wrapped, so a body can
 * never inject HTML.
 */
function renderBody(body: string): string {
  const source = String(body ?? '')
  const pattern = /\[\[([^\[\]]+)\]\]|(https?:\/\/[^\s<>"'）】]+)/g
  const out: string[] = []
  let last = 0
  for (const match of source.matchAll(pattern)) {
    const start = match.index ?? 0
    if (start > last) out.push(escapeHtml(source.slice(last, start)))
    if (match[1] != null) {
      const raw = match[1]
      const separator = raw.indexOf('|')
      const target = (separator >= 0 ? raw.slice(0, separator) : raw).trim()
      const alias = separator >= 0 ? raw.slice(separator + 1).trim() : ''
      const hit = resolveWiki(target)
      const label = alias || hit?.title || target
      if (hit) {
        out.push(
          `<a class="anno-link" data-note-id="${escapeHtml(hit.id)}" href="#/note/${encodeURIComponent(hit.id)}">${escapeHtml(label)}</a>`,
        )
      } else {
        out.push(`<span class="wiki-missing">${escapeHtml(label)}</span>`)
      }
    } else {
      let url = match[2]
      let tail = ''
      while (/[.,;:!?，。；：、！？）】)]$/.test(url)) {
        tail = url.slice(-1) + tail
        url = url.slice(0, -1)
      }
      out.push(
        `<a class="anno-link" data-external-href="${escapeHtml(url)}" href="${escapeHtml(url)}" target="_blank" rel="noreferrer">${escapeHtml(url)}</a>`,
      )
      if (tail) out.push(escapeHtml(tail))
    }
    last = start + match[0].length
  }
  if (last < source.length) out.push(escapeHtml(source.slice(last)))
  return out.join('')
}

const bodyHtml = computed(() => renderBody(props.body))

function onBodyClick(event: MouseEvent): void {
  const anchor = (event.target as Element | null)?.closest<HTMLAnchorElement>('a.anno-link')
  if (!anchor) return
  event.preventDefault()
  event.stopPropagation()
  const noteId = anchor.dataset.noteId
  if (noteId) {
    void router.push(`/note/${noteId}`)
    return
  }
  const href = anchor.dataset.externalHref || anchor.getAttribute('href') || ''
  if (/^https?:\/\//i.test(href)) void api.openExternalUrl(href)
}
</script>

<template>
  <p class="anno-body" v-html="bodyHtml" @click="onBodyClick" />
</template>
