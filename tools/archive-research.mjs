#!/usr/bin/env node
// 调研归档口子：把一份外部调研报告写成笔记库「研究/」下的调研笔记，
// 并在文溯的批注库里为目标笔记的那段原文挂一条可点击的「延伸调研」批注。
// 约定与用法见 docs/RESEARCH_ARCHIVE.md。
import { randomUUID } from 'node:crypto'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { fileURLToPath, pathToFileURL } from 'node:url'
import YAML from 'yaml'

const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
const SKIP_DIRS = new Set(['.yebian', '.trash', '.git', 'node_modules'])

function pad2(value) {
  return String(value).padStart(2, '0')
}

export function todayISO(date = new Date()) {
  return `${date.getFullYear()}-${pad2(date.getMonth() + 1)}-${pad2(date.getDate())}`
}

export function wikiKey(value) {
  return String(value ?? '')
    .replace(/\\"/g, '"')
    .replace(/[“”"‘’']/g, '')
    .replace(/\s+/g, '')
    .toLowerCase()
}

function escapeRegExp(value) {
  return value.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
}

function scalarText(value) {
  return value == null ? '' : String(value).trim()
}

export function parseFrontmatter(source) {
  const text = String(source ?? '').replace(/^\uFEFF/, '')
  const lines = text.split(/\r?\n/)
  if (lines[0]?.trim() !== '---') return { data: {}, body: text, hasFrontmatter: false }
  let end = -1
  for (let i = 1; i < lines.length; i += 1) {
    if (lines[i].trim() === '---') {
      end = i
      break
    }
  }
  if (end < 0) return { data: {}, body: text, hasFrontmatter: false }
  let data = {}
  try {
    const parsed = YAML.parse(lines.slice(1, end).join('\n'))
    if (parsed && typeof parsed === 'object' && !Array.isArray(parsed)) data = parsed
  } catch {
    data = {}
  }
  return { data, body: lines.slice(end + 1).join('\n'), hasFrontmatter: true }
}

function firstHeading(body) {
  const match = /^\s{0,3}#\s+(.+?)\s*#*\s*$/m.exec(body)
  return match ? match[1].trim() : ''
}

export function sanitizeFileName(title) {
  const cleaned = String(title ?? '')
    .replace(/[\\/:*?"<>|\u0000-\u001f]/g, '-')
    .replace(/[：？，、！]/g, '-')
    .replace(/-{2,}/g, '-')
    .replace(/\s+/g, ' ')
    .replace(/^[-\s.]+|[-\s.]+$/g, '')
  return (cleaned || '调研笔记').slice(0, 100).trim()
}

/** Same normalisation as `plain()` in src/lib/markdown.ts. */
export function plainBlockText(text) {
  return String(text ?? '')
    .replace(/!\[([^\]]*)\]\([^)]*\)/g, '$1')
    .replace(/\[([^\]]*)\]\([^)]*\)/g, '$1')
    .replace(/[*_`>#~]/g, '')
    .replace(/<[^>]+>/g, '')
    .replace(/\s+/g, ' ')
    .trim()
}

/** Same whitespace normalisation and FNV-1a hash as `blockId()` in src/lib/markdown.ts. */
export function blockIdFor(text) {
  const value = String(text ?? '').replace(/\s+/g, ' ').trim()
  let hash = 2166136261
  for (let i = 0; i < value.length; i += 1) {
    hash ^= value.charCodeAt(i)
    hash = Math.imul(hash, 16777619)
  }
  return `b${(hash >>> 0).toString(16).padStart(8, '0')}`
}

export function scanNotes(vault) {
  const out = []
  const walk = (dir) => {
    for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
      if (entry.isDirectory()) {
        if (!SKIP_DIRS.has(entry.name)) walk(path.join(dir, entry.name))
        continue
      }
      if (!entry.isFile() || !/\.md$/i.test(entry.name)) continue
      const filePath = path.join(dir, entry.name)
      const text = fs.readFileSync(filePath, 'utf8')
      const { data, body } = parseFrontmatter(text)
      const relPath = path.relative(vault, filePath).split(path.sep).join('/')
      const title =
        scalarText(data['标题'] ?? data.title) ||
        firstHeading(body) ||
        path.basename(entry.name, path.extname(entry.name))
      out.push({ id: scalarText(data.id), title, relPath, filePath, text, data, body })
    }
  }
  walk(vault)
  return out
}

export function resolveTarget(notes, selector) {
  const raw = scalarText(selector)
  if (!raw) throw new Error('target note is required (--target <笔记 id | 路径 | 标题>)')
  const want = raw.replace(/\\/g, '/')
  const byId = notes.filter((note) => note.id && note.id === raw)
  if (byId.length === 1) return byId[0]
  const byPath = notes.filter(
    (note) => note.relPath === want || note.relPath.endsWith(`/${want}`) || note.relPath.endsWith(want),
  )
  if (byPath.length === 1) return byPath[0]
  const byTitle = notes.filter((note) => wikiKey(note.title) === wikiKey(raw))
  if (byTitle.length === 1) return byTitle[0]
  const candidates = [...byId, ...byPath, ...byTitle].map((note) => `${note.relPath} [${note.id}]`)
  if (candidates.length > 1) {
    throw new Error(`target note is ambiguous: ${raw} -> ${[...new Set(candidates)].join(' | ')}`)
  }
  throw new Error(`target note not found: ${raw}`)
}

function appDbPath() {
  const appData = process.env.APPDATA || path.join(os.homedir(), 'AppData', 'Roaming')
  return process.env.YEBJAN_DB || path.join(appData, 'com.yebian.notes', 'yebian.sqlite')
}

export async function resolveVault(explicit) {
  if (explicit) return path.resolve(explicit)
  if (process.env.YEBJAN_VAULT) return path.resolve(process.env.YEBJAN_VAULT)
  const dbPath = appDbPath()
  if (fs.existsSync(dbPath)) {
    try {
      const { DatabaseSync } = await import('node:sqlite')
      const db = new DatabaseSync(dbPath, { readOnly: true })
      const row = db.prepare("select value from settings where key = 'vault_path'").get()
      db.close()
      if (row?.value) return path.resolve(String(row.value))
    } catch {
      // Fall back to the repo sample vault when the app database is unavailable.
    }
  }
  return path.join(REPO_ROOT, 'sample-vault')
}

async function openUserDb(explicit) {
  const dbPath = explicit ? path.resolve(explicit) : appDbPath()
  if (!fs.existsSync(dbPath)) throw new Error(`文溯用户数据库不存在：${dbPath}`)
  let DatabaseSync
  try {
    ;({ DatabaseSync } = await import('node:sqlite'))
  } catch {
    throw new Error('当前 Node 加载不了 node:sqlite；请用 npm run archive:research（已带 --experimental-sqlite）')
  }
  const db = new DatabaseSync(dbPath)
  db.exec('PRAGMA busy_timeout = 5000')
  return { db, dbPath }
}

function normalizeReportBody(input) {
  let body = String(input ?? '').replace(/^\uFEFF/, '').replace(/\r\n/g, '\n').trim()
  const fm = parseFrontmatter(body)
  if (fm.hasFrontmatter) body = fm.body.trim()
  body = body.replace(/^#\s+[^\n]*\n+/, '').trim()
  return body
}

function composeReportBody({ title, targetTitle, date, body }) {
  const content = normalizeReportBody(body)
  const header = `# ${title}\n\n> 关联笔记：[[${targetTitle}]] ｜ 调研日期：${date}`
  return content ? `${header}\n\n${content}\n` : `${header}\n`
}

function renderReportNote(data, bodyText) {
  const yaml = YAML.stringify(data, { lineWidth: 0 }).trimEnd()
  return `---\n${yaml}\n---\n\n${bodyText.trimEnd()}\n`
}

function blockSourceForPlain(kind, raw) {
  if (kind === 'quote') return raw.replace(/^\s*>\s?/gm, '')
  if (kind === 'li') return raw.replace(/^\s*(?:[-*+]|\d+[.)])\s+/gm, '')
  return raw
}

/**
 * Locate the block a 批注 should be anchored to. `after` is a substring of a
 * line; when that line is a heading, the block that follows the heading (an
 * FAQ answer blockquote, a paragraph, a list) is used.
 */
export function locateAnchorBlock(text, after) {
  const lines = String(text ?? '').split(/\r?\n/)
  const anchorIdx = lines.findIndex((line) => line.includes(after))
  if (anchorIdx < 0) throw new Error(`anchor not found in target note: ${after}`)
  let cursor = anchorIdx
  if (/^\s{0,3}#{1,6}\s/.test(lines[cursor])) {
    cursor += 1
    while (cursor < lines.length && lines[cursor].trim() === '') cursor += 1
  }
  if (cursor >= lines.length) throw new Error(`anchor has no following block: ${after}`)
  let end = cursor
  let kind = 'p'
  if (/^\s*>/.test(lines[cursor])) {
    kind = 'quote'
    while (end < lines.length && /^\s*>/.test(lines[end])) end += 1
  } else if (/^\s*([-*+]|\d+[.)])\s/.test(lines[cursor])) {
    kind = 'li'
    while (end < lines.length && /^\s*([-*+]|\d+[.)])\s/.test(lines[end])) end += 1
  } else {
    while (
      end < lines.length &&
      lines[end].trim() !== '' &&
      !/^\s{0,3}#{1,6}\s/.test(lines[end])
    ) {
      end += 1
    }
  }
  return { startLine: cursor + 1, endLine: end, kind, raw: lines.slice(cursor, end).join('\n') }
}

export function anchorQuote(block) {
  return plainBlockText(blockSourceForPlain(block.kind, block.raw))
}

/**
 * Attach the research link to the target block as a native 文溯 annotation.
 * - Existing annotation on that block with an empty body is reused (keeps id/color).
 * - Existing annotation that already contains the link is left alone (idempotent).
 * - Existing annotation written by the user is never overwritten; a new one is added.
 */
export function attachAnnotation(db, { noteId, blockKey, quote, reportTitle, linkLine, color, dryRun, now }) {
  const linkMark = new RegExp(`\\[\\[\\s*${escapeRegExp(reportTitle)}\\s*(?:\\||\\]\\])`)
  const rows = db
    .prepare('select id, body, color from annotations where note_id = ? and block_id = ? order by created_at asc')
    .all(noteId, blockKey)

  const linked = rows.find((row) => linkMark.test(String(row.body ?? '')))
  if (linked) {
    return {
      action: 'none',
      changed: false,
      alreadyLinked: true,
      annotationId: String(linked.id),
      color: String(linked.color || 'gold'),
      blockId: blockKey,
      quote,
      body: String(linked.body ?? ''),
    }
  }

  const empty = rows.find((row) => !String(row.body ?? '').trim())
  if (empty) {
    if (!dryRun) db.prepare('update annotations set body = ? where id = ?').run(linkLine, String(empty.id))
    return {
      action: 'updated',
      changed: true,
      alreadyLinked: false,
      annotationId: String(empty.id),
      color: String(empty.color || 'gold'),
      blockId: blockKey,
      quote,
      body: linkLine,
    }
  }

  const id = 'a' + randomUUID().replace(/-/g, '')
  const annColor = scalarText(color || 'gold')
  const segments = JSON.stringify([{ blockId: blockKey, start: 0, end: quote.length }])
  if (!dryRun) {
    db.prepare(
      'insert into annotations (id, note_id, block_id, quote, body, kind, created_at, color, segments_json) values (?, ?, ?, ?, ?, ?, ?, ?, ?)',
    ).run(id, noteId, blockKey, quote, linkLine, '标记', now ?? Date.now(), annColor, segments)
  }
  return {
    action: 'created',
    changed: true,
    alreadyLinked: false,
    annotationId: id,
    color: annColor,
    blockId: blockKey,
    quote,
    body: linkLine,
  }
}

/**
 * Legacy inline mode (`--inline`): insert a link paragraph into the note body.
 * Kept for notes that should carry a visible「延伸调研」section instead of an annotation.
 */
export function insertLinkIntoText(text, { reportTitle, linkText, after }) {
  const linkPattern = new RegExp(`\\[\\[\\s*${escapeRegExp(reportTitle)}\\s*(?:\\||\\]\\])`)
  if (linkPattern.test(text)) return { changed: false, reason: 'already-linked' }
  const eol = text.includes('\r\n') ? '\r\n' : '\n'
  const lines = text.split(/\r?\n/)
  const linkLine = `**延伸调研**：[[${reportTitle}|${linkText}]]`

  if (after) {
    const block = locateAnchorBlock(text, after)
    let insertAt = block.endLine
    if (insertAt < lines.length && lines[insertAt].trim() === '') insertAt += 1
    const before = insertAt > 0 ? lines[insertAt - 1] : ''
    const insertLines = before.trim() === '' ? [linkLine, ''] : ['', linkLine, '']
    lines.splice(insertAt, 0, ...insertLines)
    return { changed: true, line: insertAt + 1, text: lines.join(eol) }
  }

  const bullet = `- [[${reportTitle}|${linkText}]]`
  const start = lines.findIndex((line) => /^##\s+延伸调研\s*$/.test(line.trim()))
  if (start >= 0) {
    let next = start + 1
    while (next < lines.length && !/^##\s+/.test(lines[next])) next += 1
    let at = next
    while (at > start + 1 && lines[at - 1].trim() === '') at -= 1
    lines.splice(at, 0, bullet)
    return { changed: true, line: at + 1, text: lines.join(eol) }
  }
  const trimmed = text.replace(/\s+$/, '')
  const nextText = `${trimmed}${eol}${eol}## 延伸调研${eol}${eol}${bullet}${eol}`
  const line = nextText.split(/\r?\n/).findIndex((item) => item === bullet) + 1
  return { changed: true, line, text: nextText }
}

export async function archiveResearch(options = {}) {
  const title = scalarText(options.title)
  if (!title) throw new Error('report title is required (--title)')
  const vault = await resolveVault(options.vault)
  if (!vault || !fs.existsSync(vault)) throw new Error(`vault not found: ${vault}`)
  const notes = scanNotes(vault)
  const target = resolveTarget(notes, options.target)
  const date = scalarText(options.date) || todayISO()
  const folder = scalarText(options.folder || '研究')
    .replace(/\\/g, '/')
    .replace(/^\/+|\/+$/g, '')
  const type = scalarText(options.type || '调研笔记')
  const linkText = scalarText(options.linkText || `${title}（${date} 调研）`)
  const tags = Array.isArray(options.tags) ? options.tags.map((tag) => scalarText(tag)).filter(Boolean) : []
  const inline = Boolean(options.inline)
  const existing = notes.find((note) => wikiKey(note.title) === wikiKey(title)) || null

  const report = {
    id: existing?.id || randomUUID(),
    title,
    relPath: existing?.relPath || `${folder}/${sanitizeFileName(title)}.md`,
    created: false,
    updated: false,
  }

  let reportText = null
  if (existing) {
    if (options.update) {
      if (options.body == null) throw new Error('--update needs a report body (--body-file or --body)')
      const data = { ...existing.data, 更新日期: date }
      data['标题'] = title
      if (options.domain) data['领域'] = scalarText(options.domain)
      if (tags.length) data.tags = tags
      reportText = renderReportNote(
        data,
        composeReportBody({ title, targetTitle: target.title, date, body: options.body }),
      )
      report.updated = true
    }
  } else {
    if (options.body == null) throw new Error('report body is required (--body-file or --body)')
    const data = {
      id: report.id,
      标题: title,
      类型: type,
      关联笔记: target.id,
      创建日期: date,
    }
    if (options.domain) data['领域'] = scalarText(options.domain)
    if (tags.length) data.tags = tags
    reportText = renderReportNote(
      data,
      composeReportBody({ title, targetTitle: target.title, date, body: options.body }),
    )
    report.created = true
  }

  const linkLine = `延伸调研：[[${title}|${linkText}]]`
  const dryRun = Boolean(options.dryRun)
  let targetResult
  let dbHandle = null
  let inlineLink = null
  try {
    if (inline) {
      inlineLink = insertLinkIntoText(target.text, { reportTitle: title, linkText, after: options.after })
      targetResult = {
        id: target.id,
        title: target.title,
        relPath: target.relPath,
        linkInserted: inlineLink.changed,
        alreadyLinked: inlineLink.reason === 'already-linked',
        line: inlineLink.line ?? null,
      }
    } else {
      if (!options.after) throw new Error('annotation mode needs --after "<笔记里的定位文字>"（或加 --inline 改用正文段落）')
      const block = locateAnchorBlock(target.text, options.after)
      const quote = anchorQuote(block)
      if (!quote) throw new Error(`anchor block is empty: ${options.after}`)
      const blockKey = blockIdFor(quote)
      dbHandle = await openUserDb(options.appDb)
      const annotation = attachAnnotation(dbHandle.db, {
        noteId: target.id,
        blockKey,
        quote,
        reportTitle: title,
        linkLine,
        color: options.color,
        dryRun,
        now: options.now,
      })
      targetResult = {
        id: target.id,
        title: target.title,
        relPath: target.relPath,
        annotation,
      }
    }

    if (!dryRun) {
      if (reportText != null) {
        const filePath = path.join(vault, ...report.relPath.split('/'))
        fs.mkdirSync(path.dirname(filePath), { recursive: true })
        fs.writeFileSync(filePath, reportText, 'utf8')
      }
      if (inline && inlineLink.changed) fs.writeFileSync(target.filePath, inlineLink.text, 'utf8')
    }
  } finally {
    if (dbHandle) dbHandle.db.close()
  }

  return {
    ok: true,
    dryRun,
    mode: inline ? 'inline' : 'annotation',
    vault,
    report: {
      id: report.id,
      title,
      relPath: report.relPath,
      created: report.created,
      updated: report.updated,
    },
    target: targetResult,
  }
}

function parseArgv(argv) {
  const options = { tags: [] }
  const valueFlags = new Set([
    'title',
    'target',
    'after',
    'link-text',
    'vault',
    'folder',
    'type',
    'domain',
    'tags',
    'date',
    'body',
    'body-file',
    'color',
    'app-db',
  ])
  for (let i = 0; i < argv.length; i += 1) {
    const arg = argv[i]
    if (arg === '--update') {
      options.update = true
      continue
    }
    if (arg === '--dry-run') {
      options.dryRun = true
      continue
    }
    if (arg === '--inline') {
      options.inline = true
      continue
    }
    if (arg === '--help' || arg === '-h') {
      options.help = true
      continue
    }
    if (!arg.startsWith('--')) throw new Error(`unexpected argument: ${arg}`)
    const eq = arg.indexOf('=')
    const key = (eq >= 0 ? arg.slice(2, eq) : arg.slice(2)).trim()
    if (!valueFlags.has(key)) throw new Error(`unknown option: --${key}`)
    const value = eq >= 0 ? arg.slice(eq + 1) : argv[++i]
    if (value == null) throw new Error(`missing value for --${key}`)
    if (key === 'body-file') options.bodyFile = value
    else if (key === 'link-text') options.linkText = value
    else if (key === 'app-db') options.appDb = value
    else if (key === 'tags') options.tags.push(...value.split(/[,，、]/).map((item) => item.trim()).filter(Boolean))
    else options[key] = value
  }
  return options
}

const HELP = `调研归档（文溯笔记）

用法：
  npm run archive:research -- --title "<报告标题>" --target <笔记 id|路径|标题> \\
    --after "<这段原文里的定位文字>" --body-file <报告.md> \\
    [--link-text "<链接文字>"] [--tags "领域/商业,主题/Vibe Coding"] [--domain 商业] \\
    [--color gold|blue|rose] [--folder 研究] [--date YYYY-MM-DD] [--vault <笔记库>] [--app-db <yebian.sqlite>] \\
    [--update] [--inline] [--dry-run]

默认行为（批注模式）：
  1. 在 <笔记库>/<folder>/ 下写入一篇「调研笔记」（已存在同名笔记则复用，不覆盖，除非 --update）。
  2. 用 --after 定位目标笔记里的一个块（定位到问题时取问题下的答案块），在文溯的 annotations 表里
     给这个块挂一条批注：body 为「延伸调研：[[<报告标题>|<链接文字>]]」。
     · 该块已有一条空正文批注 → 复用它的 id 与颜色，只补正文；
     · 该块已有用户自己写的批注 → 不动它，另新建一条批注；
     · 已有带本报告链接的批注 → 幂等，不重复添加。
  3. 批注卡片里 [[...]] 与裸 http(s) 链接会渲染成可点击链接；笔记正文一个字节都不改。

--inline：旧模式，在笔记正文 --after 定位到的块后面插入「**延伸调研**：[[...]]」段落（不给 --after 时追加到文末「## 延伸调研」小节）。

环境变量：YEBJAN_VAULT 指定默认笔记库；YEBJAN_DB 指定用户数据库（默认读文溯设置）。
`

async function main() {
  const options = parseArgv(process.argv.slice(2))
  if (options.help) {
    process.stdout.write(HELP)
    return
  }
  if (options.bodyFile) {
    options.body = options.bodyFile === '-' ? fs.readFileSync(0, 'utf8') : fs.readFileSync(options.bodyFile, 'utf8')
  }
  delete options.bodyFile
  const result = await archiveResearch(options)
  process.stdout.write(`${JSON.stringify(result, null, 2)}\n`)
}

const isMain = process.argv[1] && pathToFileURL(path.resolve(process.argv[1])).href === import.meta.url
if (isMain) {
  main().catch((error) => {
    process.stderr.write(`archive-research: ${error instanceof Error ? error.message : String(error)}\n`)
    process.exitCode = 1
  })
}
