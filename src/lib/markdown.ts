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
  native: boolean
}

marked.setOptions({ gfm: true, breaks: false })

// VibeFather media is rendered from Markdown without intrinsic HTML dimensions.
// Declaring the ratio up front keeps the reading column from reflowing when the
// bitmap decodes (or when a local file is missing).
const VIBEFATHER_MEDIA_SIZE: Record<string, { width: number; height: number }> = {
  'bolt-ui-zh.webp': { width: 1360, height: 800 },
  'claude-code-zh.webp': { width: 1360, height: 800 },
  'compare-zh-v3.webp': { width: 1280, height: 720 },
  'flow-zh-v3.webp': { width: 1280, height: 720 },
}
const VIBEFATHER_MEDIA_FALLBACK = { width: 1280, height: 720 }

function decodeAssetPath(value: string): string {
  const clean = value.trim().split(/[?#]/, 1)[0] ?? ''
  try {
    return decodeURIComponent(clean)
  } catch {
    return clean
  }
}

function vibeFatherMediaSize(value: string): { width: number; height: number } | null {
  const normalized = decodeAssetPath(value).replace(/\\/g, '/')
  const packaged = /(^|\/)vibefather-media\//i.test(normalized)
  const vaultMedia = /(^|\/)媒体\//.test(normalized)
  if (!packaged && !vaultMedia) return null
  const name = normalized.split('/').pop()?.toLowerCase() ?? ''
  return VIBEFATHER_MEDIA_SIZE[name] ?? VIBEFATHER_MEDIA_FALLBACK
}

function vibeFatherMediaStyle(size: { width: number; height: number }): string {
  // `auto` keeps the intrinsic ratio once the bitmap decodes; the explicit
  // ratio only reserves height for the loading placeholder.
  return `aspect-ratio:auto ${size.width}/${size.height};`
}

DOMPurify.addHook('afterSanitizeAttributes', (node) => {
  if (node.tagName !== 'IMG') return
  const src = node.getAttribute('src') || node.getAttribute('data-note-src') || ''
  const size = vibeFatherMediaSize(src)
  if (!size) return
  if (!node.hasAttribute('width')) node.setAttribute('width', String(size.width))
  if (!node.hasAttribute('height')) node.setAttribute('height', String(size.height))
  if (!node.hasAttribute('decoding')) node.setAttribute('decoding', 'async')
  if (!node.hasAttribute('style')) {
    node.setAttribute('style', vibeFatherMediaStyle(size))
  }
})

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

function sanitizeWithSvg(html: string): string {
  return DOMPurify.sanitize(html, {
    USE_PROFILES: { html: true, svg: true },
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

const COPY_ICON_SVG = '<svg class="vf-code-copy-icon" xmlns="http://www.w3.org/2000/svg" width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect width="14" height="14" x="8" y="8" rx="2" ry="2"></rect><path d="M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2"></path></svg>'
const TERMINAL_ICON_SVG = '<svg class="vf-command-icon" xmlns="http://www.w3.org/2000/svg" width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M12 19h8"></path><path d="m4 17 6-6-6-6"></path></svg>'

interface MarkedToken {
  type?: string
  text?: string
  raw?: string
  href?: string
  title?: string | null
  depth?: number
  ordered?: boolean
  start?: number
  checked?: boolean
  task?: boolean
  items?: MarkedToken[]
  tokens?: MarkedToken[]
}

function isLocalImageSource(value: string): boolean {
  const href = value.trim()
  if (!href) return false
  if (href.startsWith('//')) return false
  if (href.startsWith('/')) {
    // Root-relative images belong to the vault, except the legacy packaged
    // VibeFather media path that is still served from the app bundle.
    return !href.startsWith('/vibefather-media/')
  }
  if (/^[a-z][a-z0-9+.-]*:/i.test(href)) return false
  return true
}

function safeImageSource(value: string): 'local' | 'external' | 'blocked' {
  const href = value.trim()
  if (!href) return 'blocked'
  if (isLocalImageSource(href)) return 'local'
  if (href.startsWith('/') && !href.startsWith('//')) return 'external'
  if (/^(?:https?:|data:image\/|blob:|asset:)/i.test(href)) return 'external'
  return 'blocked'
}

function imageTag(token: MarkedToken, extraClass = ''): string {
  const href = String(token.href ?? '').trim()
  const mode = safeImageSource(href)
  if (mode === 'blocked') return ''
  const alt = String(token.text ?? '').trim()
  const title = typeof token.title === 'string' ? token.title.trim() : ''
  const className = ['note-image', extraClass].filter(Boolean).join(' ')
  const src = mode === 'external' ? ` src="${escapeHtml(href)}"` : ''
  const local = mode === 'local' ? ` data-note-src="${escapeHtml(href)}"` : ''
  const titleAttr = title ? ` title="${escapeHtml(title)}"` : ''
  const size = vibeFatherMediaSize(href)
  const sizeAttrs = size
    ? ` width="${size.width}" height="${size.height}" style="${vibeFatherMediaStyle(size)}"`
    : ''
  return `<img${src}${local} class="${className}" alt="${escapeHtml(alt)}"${titleAttr} loading="lazy" decoding="async"${sizeAttrs}>`
}

function figureHtml(token: MarkedToken): string {
  const tag = imageTag(token)
  if (!tag) return ''
  const mode = safeImageSource(String(token.href ?? ''))
  const caption = String(token.text ?? '').trim()
  const figcaption = caption ? `<figcaption>${escapeHtml(caption)}</figcaption>` : ''
  return `<figure class="note-figure${mode === 'local' ? ' is-loading' : ''}">${tag}${figcaption}</figure>`
}

function imageParagraph(tokens: MarkedToken[] | undefined): MarkedToken[] | null {
  if (!tokens?.length) return null
  const images: MarkedToken[] = []
  for (const token of tokens) {
    if (token.type === 'image') {
      images.push(token)
      continue
    }
    if (token.type === 'br' || token.type === 'softbreak') continue
    if (token.type === 'text' && !String(token.text ?? '').trim()) continue
    return null
  }
  return images.length ? images : null
}

function renderImageParagraph(images: MarkedToken[]): string {
  const figures = images.map(figureHtml).filter(Boolean)
  if (!figures.length) return ''
  if (figures.length === 1) return figures[0]
  return `<div class="note-figure-grid">${figures.join('')}</div>`
}

/** Annotate images that Markdown emitted as inline HTML (or inside a table or
 * raw HTML block). Relative paths are left without a src so the desktop reader
 * can resolve them against the note's directory instead of the app origin. */
function enhanceImages(html: string): string {
  return html.replace(/<img\b[^>]*>/gi, (tag) => {
    if (/\bdata-note-src\s*=/.test(tag)) return tag
    const sourceMatch = tag.match(/\bsrc\s*=\s*(?:"([^"]*)"|'([^']*)')/i)
    if (!sourceMatch) return tag
    const source = (sourceMatch[1] ?? sourceMatch[2] ?? '').replace(/&amp;/g, '&')
    if (!isLocalImageSource(source)) {
      let next = tag
      if (!/\bloading\s*=/i.test(next)) next = next.replace(/<img\b/i, '<img loading="lazy"')
      if (!/\bdecoding\s*=/i.test(next)) next = next.replace(/<img\b/i, '<img decoding="async"')
      return next
    }
    let next = tag
      .replace(/\s+src\s*=\s*(?:"[^"]*"|'[^']*')/i, '')
      .replace(/\s*\/?>$/i, '')
    if (!/\bclass\s*=/i.test(next)) next += ' class="note-image"'
    next += ` data-note-src="${escapeHtml(source)}"`
    if (!/\bloading\s*=/i.test(next)) next += ' loading="lazy"'
    if (!/\bdecoding\s*=/i.test(next)) next += ' decoding="async"'
    return `${next}>`
  })
}

/** Render a list item's own text plus any nested lists. The reader stores one
 * block per top-level item, so nested items must be part of that block's HTML
 * or they collapse into one line. */
function listItemHtml(item: MarkedToken): string {
  const tokens = item.tokens ?? []
  if (!tokens.length) return inline(String(item.text ?? ''))
  return tokens
    .map((token) => {
      if (token.type === 'checkbox') return ''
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
      html: enhanceImages(html),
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
  const replace = (chunk: string) =>
    chunk.replace(/\[\[([^\[\]]+)\]\]/g, (_match, raw: string) => {
      const separator = raw.indexOf('|')
      const target = wikiLabel(separator >= 0 ? raw.slice(0, separator) : raw)
      const alias = separator >= 0 ? wikiLabel(raw.slice(separator + 1)) : ''
      const hit = resolve?.(target)
      const label = (alias || hit?.title || target).replace(/[\[\]]/g, '').trim()
      if (!hit) return `<span class="wiki-missing">${escapeHtml(label)}</span>`
      return `[${label.replace(/\]/g, '\]')}](#/note/${encodeURIComponent(hit.id)})`
    })

  // A plain split on ``` breaks prompts that nest shorter code fences.
  // Track CommonMark-style fences so links inside any length of code fence
  // stay untouched.
  const output: string[] = []
  let textLines: string[] = []
  let fenceLines: string[] = []
  let fenceChar = ''
  let fenceLength = 0
  const flushText = () => {
    if (!textLines.length) return
    output.push(replace(textLines.join('\n')))
    textLines = []
  }
  const flushFence = () => {
    if (!fenceLines.length) return
    output.push(fenceLines.join('\n'))
    fenceLines = []
  }
  for (const line of markdown.split('\n')) {
    if (fenceChar) {
      fenceLines.push(line)
      const close = line.match(/^ {0,3}(`{3,}|~{3,})\s*$/)
      if (close && close[1][0] === fenceChar && close[1].length >= fenceLength) {
        flushFence()
        fenceChar = ''
        fenceLength = 0
      }
      continue
    }
    const open = line.match(/^ {0,3}(`{3,}|~{3,})(.*)$/)
    if (open) {
      flushText()
      fenceChar = open[1][0]
      fenceLength = open[1].length
      fenceLines = [line]
      continue
    }
    textLines.push(line)
  }
  flushText()
  flushFence()
  return output.join('\n')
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
  let specialBlocks = 0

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

  for (let tokenIndex = 0; tokenIndex < tokens.length; tokenIndex += 1) {
    const token = tokens[tokenIndex]
    const type = token.type as string
    if (type === 'heading') {
      const depth = Number(token.depth ?? 1)
      const text = plain(String(token.text ?? ''))
      if (depth <= 2) {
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
          const level = Math.min(6, Math.max(3, depth))
          const block = factory(text, 'raw', `<h${level} class="note-h${level}">${escapeHtml(text)}</h${level}>`)
          push(block)
        }
      }
      continue
    }

    if (type === 'hr') {
      push(factory('---', 'raw', '<hr class="note-rule">'))
      continue
    }

    if (type === 'html') {
      const raw = String(token.raw ?? token.text ?? '')
      const html = sanitize(raw)
      if (html.trim()) push(factory(raw, 'raw', html))
      continue
    }

    if (type === 'paragraph') {
      const text = String(token.text ?? '')
      if (!text.trim()) continue
      const images = imageParagraph(token.tokens as MarkedToken[] | undefined)
      const imageHtml = images ? renderImageParagraph(images) : ''
      const block = imageHtml
        ? factory(text, 'raw', imageHtml)
        : factory(text, 'p', inline(text))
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
          const task = Boolean(item.task)
          const checked = Boolean(item.checked)
          const taskBox = task
            ? `<span class="task-box${checked ? ' is-checked' : ''}" role="img" aria-label="${checked ? '已完成' : '未完成'}"></span>`
            : ''
          if (label && !ordered && !task) {
            const key = { 做: 'do', 看到: 'see', 注意: 'note', 链接: 'link', 命令: 'cmd' }[label[1]]
            const html = `<span class="step-k is-${key}">${label[1]}</span>${inline(label[2])}`
            push(factory(text, 'li', html))
            continue
          }
          const marker = ordered ? `${start + index}.` : '·'
          const mark = task && !ordered
            ? ''
            : `<span class="li-mark${ordered ? ' is-number' : ''}">${marker}</span> `
          const html = `${mark}${taskBox}${listItemHtml(item)}`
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
      const info = String(token.lang ?? '').trim()
      const lang = info.toLowerCase()
      if (lang === 'html') {
        const raw = String(token.text ?? '')
        const html = renderVisualBlock(raw)
        if (html) {
          specialBlocks += 1
          push(factory(visualText(raw) || '视觉块', 'raw', html))
        }
        continue
      }
      if (lang === 'vf-prompt' || lang.startsWith('vf-prompt ')) {
        const parts = info.slice('vf-prompt'.length).trim().split('|').map((part) => part.trim())
        const title = parts[0] || '提示词'
        const badge = parts[1] || ''
        const buttonLabel = parts[2] || '复制'
        const code = String(token.text ?? '')
        let footer = parts.length > 3 ? parts.slice(3).join(' | ') : ''
        let lookahead = tokenIndex + 1
        while (tokens[lookahead]?.type === 'space') lookahead += 1
        const next = tokens[lookahead] as MarkedToken | undefined
        if (!footer && mode !== 'glossary' && next?.type === 'paragraph') {
          const nextText = String(next.text ?? '').trim()
          if (nextText) {
            footer = nextText
            tokenIndex = lookahead
          }
        }
        const footerHtml = footer ? `<p class="vf-code-footer">${inline(footer)}</p>` : ''
        const html = `<div class="vf-code-card"><div class="vf-code-head"><div class="vf-code-title"><span class="vf-code-name">${escapeHtml(title)}</span>${badge ? `<span class="vf-code-badge">${escapeHtml(badge)}</span>` : ''}</div><button type="button" class="vf-code-copy">${COPY_ICON_SVG}<span class="vf-code-copy-label">${escapeHtml(buttonLabel)}</span></button></div><pre><code>${escapeHtml(code)}</code></pre>${footerHtml}</div>`
        specialBlocks += 1
        push(factory(code, 'raw', sanitizeWithSvg(html)))
        continue
      }
      if (lang === 'vf-command' || lang.startsWith('vf-command ')) {
        const parts = info.slice('vf-command'.length).trim().split('|').map((part) => part.trim())
        const label = parts[0] || ''
        const buttonLabel = parts[1] || '复制命令'
        const command = String(token.text ?? '').trim()
        const html = `<div class="vf-command-bar" role="group" aria-label="${escapeHtml(label || '配套模板命令')}"><span class="vf-command-text">${TERMINAL_ICON_SVG}<code>${escapeHtml(command)}</code></span><button type="button" class="vf-code-copy vf-command-copy"><span class="vf-code-copy-label">${escapeHtml(buttonLabel)}</span></button></div>`
        specialBlocks += 1
        push(factory(command, 'raw', sanitizeWithSvg(html)))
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
    native: summary.length === 0 && glossary.length === 0 && specialBlocks === 0,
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

/** Historical versions can still carry the document's leading H1. The live
 * index strips it before rendering, so mirror that only for previews. */
export function stripLeadingH1(markdown: string): string {
  const normalized = markdown.replace(/\r\n/g, '\n')
  const lines = normalized.split('\n')
  let index = 0
  while (index < lines.length && !lines[index].trim()) index += 1
  if (index < lines.length && /^#\s+/.test(lines[index].trim())) {
    lines.splice(index, 1)
    return lines.join('\n').replace(/^\n+/, '')
  }
  return markdown
}
