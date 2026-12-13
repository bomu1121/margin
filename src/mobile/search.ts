import MiniSearch, { type SearchResult } from 'minisearch'

import type { MobileNote } from './types'

interface IndexedNote {
  id: string
  title: string
  text: string
  tags: string
}

export interface MobileSearchHit {
  note: MobileNote
  score: number
  matchedTitle: boolean
  excerpt: string
}

let cacheKey = ''
let engine: MiniSearch<IndexedNote> | null = null

function cjkTokens(text: string): string[] {
  const lower = text.toLowerCase()
  const out = new Set<string>()
  for (const match of lower.matchAll(/[\p{Script=Han}]+/gu)) {
    const run = match[0]
    for (const character of run) out.add(character)
    for (let index = 0; index < run.length - 1; index += 1) {
      out.add(run.slice(index, index + 2))
    }
  }
  for (const match of lower.matchAll(/[a-z0-9_]+/g)) out.add(match[0])
  return [...out]
}

function buildEngine(notes: MobileNote[]): MiniSearch<IndexedNote> {
  const index = new MiniSearch<IndexedNote>({
    fields: ['title', 'text', 'tags'],
    storeFields: ['id', 'title', 'tags'],
    tokenize: cjkTokens,
    processTerm: (term) => term.trim(),
    searchOptions: {
      boost: { title: 4, tags: 2 },
      prefix: true,
      fuzzy: false,
      combineWith: 'AND',
    },
  })
  index.addAll(notes.map((note) => ({
    id: note.id,
    title: note.title,
    text: note.text,
    tags: note.tags.join(' '),
  })))
  return index
}

function ensureEngine(notes: MobileNote[]): MiniSearch<IndexedNote> {
  const nextKey = notes.map((note) => `${note.id}:${note.updatedAt}:${note.text.length}`).join('|')
  if (!engine || nextKey !== cacheKey) {
    engine = buildEngine(notes)
    cacheKey = nextKey
  }
  return engine
}

function excerptFor(note: MobileNote, query: string): string {
  const normalized = note.text.replace(/\s+/g, ' ')
  const terms = cjkTokens(query).sort((left, right) => right.length - left.length)
  const direct = terms.map((term) => normalized.toLowerCase().indexOf(term)).filter((value) => value >= 0)
  const index = direct.length ? Math.min(...direct) : 0
  const start = Math.max(0, index - 24)
  return `${start ? '…' : ''}${normalized.slice(start, start + 92)}${start + 92 < normalized.length ? '…' : ''}`
}

export function searchNotes(
  notes: MobileNote[],
  query: string,
  limit = 30,
): MobileSearchHit[] {
  const trimmed = query.trim()
  if (!trimmed) return []
  const index = ensureEngine(notes)
  const noteMap = new Map(notes.map((note) => [note.id, note]))
  return (index.search(trimmed) as SearchResult[])
    .slice(0, limit)
    .map((result) => {
      const note = noteMap.get(String(result.id))
      if (!note) return null
      return {
        note,
        score: result.score,
        matchedTitle: cjkTokens(trimmed).some((term) => note.title.toLowerCase().includes(term)),
        excerpt: excerptFor(note, trimmed),
      }
    })
    .filter((item): item is MobileSearchHit => Boolean(item))
}
