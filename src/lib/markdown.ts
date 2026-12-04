import DOMPurify from 'dompurify'
import { marked } from 'marked'
import { renderVisualBlock, visualText } from './visualBlock'

export interface Block {
  id: string
  text: string
  html: string
  kind: 'p' | 'quote' | 'li' | 'raw'
}

export interface Section {
  heading: string
  blocks: Block[]
}

export interface GlossaryItem {
  cat: string
  term: string
  desc: string
  block: Block
}

export interface ParsedNote {
  lead: Block[]
  summary: Block[]
  sections: Section[]
  glossary: GlossaryItem[]
  allBlocks: Block[]
  generic: boolean
}

marked.setOptions({ gfm: true, breaks: false })

function normalize(text: string): string {
  return text.replace(/\s+/g, ' ').trim()
}

export function blockId(text: string): string {
  const value = normalize(text)
  let hash = 2166136261
  for (let i = 0; i < value.length; i += 1) {
    hash ^= value.charCodeAt(i)
    hash = Math.imul(hash, 16777619)
  }
  return `b${(hash >>> 0).toString(16).padStart(8, '0')}`
}

export function plain(text: string): string {
  return normalize(
    text
      .replace(/!\[([^\]]*)\]\([^)]*\)/g, '$1')
      .replace(/\[([^\]]*)\]\([^)]*\)/g, '$1')
      .replace(/[*_`>#~]/g, '')
      .replace(/<[^>]+>/g, ''),
  )
}

function sanitize(html: string): string {
  return DOMPurify.sanitize(html, {
    USE_PROFILES: { html: true },
  })
}

function inline(text: string): string {
  return sanitize(marked.parseInline(text) as string)
}

function escapeHtml(value: string): string {
  return value
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
}

interface MarkedToken {
  type?: string
  text?: string
  raw?: string
  ordered?: boolean
  start?: number
  items?: MarkedToken[]
  tokens?: MarkedToken[]
}

/** Render a list item's own text plus any nested lists. The reader stores one
 * block per top-level item, so nested items must be part of that block's HTML
 * or they collapse into one line. */
function listItemHtml(item: MarkedToken): string {
  const tokens = item.tokens ?? []
  if (!tokens.length) return inline(String(item.text ?? ''))
  return tokens
    .map((token) => {
      if (token.type === 'list') return nestedListHtml(token)
      if (token.type === 'code') return sanitize(marked.parse(String(token.raw ?? '')) as string)
      if (token.type === 'paragraph' || token.type === 'text') return inline(String(token.text ?? ''))
      return token.text ? inline(String(token.text)) : ''
    })
    .join('')
}

function nestedListHtml(token: MarkedToken): string {
  const tag = token.ordered ? 'ol' : 'ul'
  const items = (token.items ?? []).map((item) => `<li>${listItemHtml(item)}</li>`).join('')
  return `<${tag} class="li-sub">${items}</${tag}>`
}

interface BlockFactory {
  (text: string, kind: Block['kind'], html: string): Block
}

function createFactory(): BlockFactory {
  const seen = new Map<string, number>()
  return (text: string, kind: Block['kind'], html: string) => {
    const base = blockId(text)
    const count = (seen.get(base) ?? 0) + 1
    seen.set(base, count)
    return {
      id: count > 1 ? `${base}-${count}` : base,
      text: plain(text),
      html,
      kind,
    }
  }
}

export interface WikiTarget {
  id: string
  title: string
}

export type WikiResolver = (title: string) => WikiTarget | null

function wikiLabel(value: string): string {
  return value.replace(/\\"/g, '"').replace(/\\'/g, "'").trim()
}

/** Convert `[[note title]]` / `[[note title|alias]]` into router links.
 * Fenced code is left untouched; unresolved targets stay visible but inert. */
function expandWikiLinks(markdown: string, resolve?: WikiResolver): string {
  const chunks = markdown.split(/(```[\s\S]*?```|~~~[\s\S]*?~~~)/g)
  return chunks
    .map((chunk, index) => {
      if (index % 2 === 1) return chunk
      return chunk.replace(/\[\[([^\[\]]+)\]\]/g, (_match, raw: string) => {
        const separator = raw.indexOf('|')
        const target = wikiLabel(separator >= 0 ? raw.slice(0, separator) : raw)
        const alias = separator >= 0 ? wikiLabel(raw.slice(separator + 1)) : ''
        const hit = resolve?.(target)
        const label = (alias || hit?.title || target).replace(/[\[\]]/g, '').trim()
        if (!hit) return `<span class="wiki-missing">${escapeHtml(label)}</span>`
        return `[${label.replace(/\]/g, '\]')}](#/note/${encodeURIComponent(hit.id)})`
      })
    })
    .join('')
}

export function parseNote(markdown: string, resolveWiki?: WikiResolver): ParsedNote {
  const source = expandWikiLinks(markdown, resolveWiki)
  const tokens = marked.lexer(source) as unknown as Array<Record<string, unknown>>
  const factory = createFactory()

  const lead: Block[] = []
  const summary: Block[] = []
  const sections: Section[] = []
  const glossary: GlossaryItem[] = []
  let current: Section | null = null
  let mode: 'lead' | 'summary' | 'body' | 'glossary' | 'other' = 'lead'
  let sawH2 = false

  const target = (): Section => {
    if (!current) {
      current = { heading: '', blocks: [] }
      sections.push(current)
    }
    return current
  }

  const push = (block: Block) => {
    if (mode === 'summary') {
      summary.push(block)
    } else if (mode === 'body' || mode === 'other') {
      target().blocks.push(block)
    } else if (mode === 'lead') {
      lead.push(block)
    }
  }

  const makeGlossary = (text: string) => {
    const match = text.match(/^\*\*(.+?)\*\*\s*（(.+?)）\s*[：:]\s*([\s\S]+)$/)
    const term = match ? match[1].trim() : text.split('：')[0].trim()
    const cat = match ? match[2].trim() : '未分类'
    const desc = match ? match[3].trim() : text.replace(/^\*\*.+?\*\*/, '').trim()
    const block = factory(`${term}：${desc}`, 'li',
      `<span class="gloss-term">${escapeHtml(term)}</span>　<span class="gloss-desc">${escapeHtml(desc)}</span>`)
    glossary.push({ cat, term, desc, block })
  }

  for (const token of tokens) {
    const type = token.type as string
    if (type === 'heading') {
      const depth = Number(token.depth ?? 1)
      const text = plain(String(token.text ?? ''))
      if (depth === 1) continue
      if (depth === 2) {
        sawH2 = true
        current = null
        if (text === '速览' || text === '摘要' || text === '核心结论') {
          mode = 'summary'
        } else if (text === '正文' || text === '核心观点与支撑') {
          mode = 'body'
        } else if (text === '速查' || text === '速查表' || text === '术语表') {
          mode = 'glossary'
        } else {
          mode = 'other'
          current = { heading: text, blocks: [] }
          sections.push(current)
        }
      } else if (depth >= 3) {
        if (text) {
          // `###` is a subheading inside the current section, not a new
          // section. Treating each operation step as a section added 30px of
          // section spacing per step and made short guides look like forms.
          const block = factory(text, 'raw', `<h3 class="note-h3">${escapeHtml(text)}</h3>`)
          push(block)
        }
      }
      continue
    }

    if (type === 'paragraph') {
      const text = String(token.text ?? '')
      if (!text.trim()) continue
      const block = factory(text, 'p', inline(text))
      if (mode === 'glossary') {
        makeGlossary(text)
      } else {
        push(block)
      }
      continue
    }

    if (type === 'blockquote') {
      const text = String(token.text ?? '')
      const block = factory(text, 'quote', sanitize(marked.parse(text) as string))
      push(block)
      continue
    }

    if (type === 'list') {
      const items = (token.items ?? []) as MarkedToken[]
      const ordered = Boolean(token.ordered)
      const start = typeof token.start === 'number' ? token.start : 1
      for (const [index, item] of items.entries()) {
        const text = String(item.text ?? '')
        if (!text.trim()) continue
        if (mode === 'glossary') {
          makeGlossary(text)
        } else if (mode === 'summary') {
          summary.push(factory(text, 'li', inline(text)))
        } else {
          const label = text.match(/^(做|看到|注意|链接|命令)[：:]\s*([\s\S]*)$/)
          if (label && !ordered) {
            const key = { 做: 'do', 看到: 'see', 注意: 'note', 链接: 'link', 命令: 'cmd' }[label[1]]
            const html = `<span class="step-k is-${key}">${label[1]}</span>${inline(label[2])}`
            push(factory(text, 'li', html))
            continue
          }
          const marker = ordered ? `${start + index}.` : '·'
          const html = `<span class="li-mark${ordered ? ' is-number' : ''}">${marker}</span> ${listItemHtml(item)}`
          push(factory(text, 'li', html))
        }
      }
      continue
    }

    if (type === 'table') {
      const raw = String(token.raw ?? '')
      const block = factory(raw, 'raw', sanitize(marked.parse(raw) as string))
      push(block)
      continue
    }

    if (type === 'code') {
      const lang = String(token.lang ?? '').trim().toLowerCase()
      if (lang === 'html') {
        const raw = String(token.text ?? '')
        const html = renderVisualBlock(raw)
        if (html) push(factory(visualText(raw) || '视觉块', 'raw', html))
        continue
      }
      const raw = String(token.raw ?? '')
      const block = factory(raw, 'raw', sanitize(marked.parse(raw) as string))
      push(block)
      continue
    }
  }

  if (!sawH2 && lead.length) {
    sections.unshift({ heading: '', blocks: lead.splice(0, lead.length) })
  }

  const allBlocks: Block[] = [
    ...lead,
    ...summary,
    ...sections.flatMap((section) => section.blocks),
    ...glossary.map((item) => item.block),
  ]

  return {
    lead,
    summary,
    sections,
    glossary,
    allBlocks,
    generic: summary.length === 0 && glossary.length === 0,
  }
}

/** Remove the YAML front matter so generated versions can be previewed as body text. */
export function stripFrontMatter(markdown: string): string {
  const normalized = markdown.startsWith('\uFEFF') ? markdown.slice(1) : markdown
  if (!normalized.startsWith('---\n') && !normalized.startsWith('---\r\n')) return normalized
  const rest = normalized.startsWith('---\r\n') ? normalized.slice(5) : normalized.slice(4)
  const end = rest.indexOf('\n---')
  if (end === -1) return normalized
  return rest.slice(end + 4).replace(/^[\r\n]+/, '')
}