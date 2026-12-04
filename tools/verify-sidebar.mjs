// Drives the sidebar's file operations through the real Tauri window via CDP.
// usage: node --no-warnings tools/verify-sidebar.mjs [vault-dir]
//
// Prereq: launch the app with
//   WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=9222
// The script rebuilds [vault-dir] from sample-vault, switches the app to it,
// reloads, runs the checks, and switches the app back to the previous vault.
//
// Every step asserts against the DOM, the filesystem, or SQLite; it exits
// non-zero if any check fails. Screenshots go to shots/accept-*.png.

import fs from 'node:fs'
import path from 'node:path'
import os from 'node:os'
import { DatabaseSync } from 'node:sqlite'

const vault = process.argv[2] || 'D:\\Develop\\yebian-accept-20261105\\库'
const userDbPath = path.join(os.homedir(), 'AppData', 'Roaming', 'com.yebian.notes', 'yebian.sqlite')
const dbPath = path.join(os.homedir(), 'AppData', 'Roaming', 'com.yebian.notes', 'yebian-index.sqlite')
const shotsDir = path.resolve('shots')
fs.mkdirSync(shotsDir, { recursive: true })

const results = []
let failed = false

function check(name, ok, detail = '') {
  results.push({ name, ok, detail })
  if (!ok) failed = true
  console.log(`${ok ? 'PASS' : 'FAIL'}  ${name}${detail ? `  ${detail}` : ''}`)
}

const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms))

// ---------- fixture ----------

const targetNote = `---
标题: 目标笔记
类型: 测试
创建日期: 2026-11-05
发布日期: 2026-11-05
领域: 测试
tags:
- 领域/测试
---

# 目标笔记

## 速览

- 这是移动与重命名的验收目标。

## 正文

### 第一节

这段文字用来验证标注在移动之后是否仍然锚定，所以它必须是一段独立的、足够长的正文。

### 第二节

另一段正文，用来让上面那段有明确的边界。
`

const linkSource = `---
标题: 链接源
类型: 测试
创建日期: 2026-11-05
发布日期: 2026-10-01
领域: 测试
tags:
- 领域/测试
---

# 链接源

## 正文

### 链接

指向 [[目标笔记]] 的 wikilink。

以及一个 [相对链接](研究/目标笔记.md)。
`

const sampleVault = path.resolve('sample-vault')
fs.rmSync(vault, { recursive: true, force: true })
fs.mkdirSync(path.join(vault, '研究', '空目录'), { recursive: true })
fs.mkdirSync(path.join(vault, '归档'), { recursive: true })
for (const name of ['nanbei.md', 'shebao.md', 'yingxue.md', 'zhuanai.md']) {
  const source = path.join(sampleVault, name)
  if (fs.existsSync(source)) fs.copyFileSync(source, path.join(vault, name))
}
fs.writeFileSync(path.join(vault, '研究', '目标笔记.md'), targetNote)
fs.writeFileSync(path.join(vault, '链接源.md'), linkSource)
console.log(`fixture rebuilt at ${vault}`)

// ---------- CDP ----------

const targets = await (await fetch('http://127.0.0.1:9222/json/list')).json()
const pages = targets.filter((item) => item.type === 'page')
const appPages = pages.filter((item) => !item.url.includes('whiteboard.html'))
const page =
  appPages.find((item) => item.url.includes(process.env.CDP_TARGET || 'localhost:1420')) ||
  appPages[0] ||
  pages[0]
if (!page) throw new Error('no CDP page target')

const ws = new WebSocket(page.webSocketDebuggerUrl)
await new Promise((resolve, reject) => {
  ws.addEventListener('open', resolve, { once: true })
  ws.addEventListener('error', reject, { once: true })
})

let nextId = 0
const pending = new Map()
ws.addEventListener('message', (event) => {
  const message = JSON.parse(String(event.data))
  const entry = pending.get(message.id)
  if (!entry) return
  pending.delete(message.id)
  entry(message)
})

function send(method, params = {}) {
  const id = ++nextId
  ws.send(JSON.stringify({ id, method, params }))
  return new Promise((resolve, reject) => {
    pending.set(id, (message) => {
      if (message.error) reject(new Error(JSON.stringify(message.error)))
      else resolve(message.result)
    })
  })
}

async function evaluate(expression) {
  const result = await send('Runtime.evaluate', {
    expression,
    awaitPromise: true,
    returnByValue: true,
  })
  if (result.exceptionDetails) {
    throw new Error(`page error: ${JSON.stringify(result.exceptionDetails)}`)
  }
  return result.result?.value
}

async function waitFor(expression, label, timeout = 10000) {
  const start = Date.now()
  while (Date.now() - start < timeout) {
    try {
      if (await evaluate(expression)) return true
    } catch {
      // The execution context is briefly gone while the page reloads.
    }
    await sleep(120)
  }
  throw new Error(`timeout waiting for ${label}`)
}

async function screenshot(name) {
  const shot = await send('Page.captureScreenshot', { format: 'png' })
  fs.writeFileSync(path.join(shotsDir, `accept-${name}.png`), Buffer.from(shot.data, 'base64'))
}

const previousVault = await evaluate(`window.__TAURI_INTERNALS__.invoke('get_vault')`)
await evaluate(`window.__TAURI_INTERNALS__.invoke('set_vault', { path: ${JSON.stringify(vault)} })`)
// This suite drives folder rows; make the precondition explicit instead of
// inheriting whichever view (folder/UP) the previous session left behind.
await evaluate(`localStorage.setItem('yebian.sidebar.grouping', '"folder"'); localStorage.removeItem('yebian.sidebar.contextFolder')`)
await evaluate(`location.hash = '#/note'`)
await send('Page.reload', { ignoreCache: true })
await waitFor(`document.readyState === 'complete'`, 'page reload', 15000)
console.log(`vault switched to ${vault} (previous: ${previousVault ?? 'none'})`)

// Page-side helpers live on window.__v so they survive across evaluations.
await evaluate(`window.__v = {
  noteRow(title) {
    return [...document.querySelectorAll('.tree-body .note-row')]
      .find((row) => row.querySelector('.tree-title')?.textContent.trim() === title) || null
  },
  folder(path) {
    return document.querySelector('[data-folder="' + path + '"]')
  },
  menuOn(el, x = 320, y = 260) {
    el.dispatchEvent(new MouseEvent('contextmenu', {
      bubbles: true, cancelable: true, clientX: x, clientY: y,
    }))
  },
  menuItem(text) {
    return [...document.querySelectorAll('.ctx button')]
      .find((b) => b.textContent.trim().startsWith(text)) || null
  },
  setInput(el, value) {
    el.focus()
    el.value = value
    el.dispatchEvent(new Event('input', { bubbles: true }))
  },
  pressEnter(el) {
    el.dispatchEvent(new KeyboardEvent('keydown', {
      key: 'Enter', code: 'Enter', keyCode: 13, which: 13,
      bubbles: true, cancelable: true,
    }))
  },
  dragTo(fromRow, folderPath) {
    const dt = new DataTransfer()
    fromRow.dispatchEvent(new DragEvent('dragstart', {
      bubbles: true, cancelable: true, dataTransfer: dt,
    }))
    const dst = this.folder(folderPath)
    if (!dst) return false
    dst.dispatchEvent(new DragEvent('dragover', {
      bubbles: true, cancelable: true, dataTransfer: dt,
    }))
    dst.dispatchEvent(new DragEvent('drop', {
      bubbles: true, cancelable: true, dataTransfer: dt,
    }))
    return true
  },
  toastText() {
    return document.querySelector('.toast')?.textContent.trim() || ''
  },
}`)

// ---------- filesystem / db helpers ----------

const abs = (rel) => path.join(vault, ...rel.split('/'))
const exists = (rel) => fs.existsSync(abs(rel))
const read = (rel) => fs.readFileSync(abs(rel), 'utf8')

function frontMatterId(rel) {
  const match = read(rel).match(/^---\r?\n([\s\S]*?)\r?\n---/)
  return match?.[1].match(/^id:\s*(\S+)\s*$/m)?.[1] ?? null
}

function trashEntries() {
  const root = path.join(vault, '.trash')
  if (!fs.existsSync(root)) return []
  return fs
    .readdirSync(root, { withFileTypes: true })
    .filter((entry) => entry.isDirectory())
    .map((entry) => path.join(root, entry.name))
}

function userRows(sql, ...params) {
  const db = new DatabaseSync(userDbPath, { readOnly: true })
  try {
    return db.prepare(sql).all(...params)
  } finally {
    db.close()
  }
}

function dbRows(sql, ...params) {
  const db = new DatabaseSync(dbPath, { readOnly: true })
  try {
    return db.prepare(sql).all(...params)
  } finally {
    db.close()
  }
}

async function waitForDb(expression, label) {
  const start = Date.now()
  while (Date.now() - start < 10000) {
    const row = dbRows(expression)
    if (row.length) return row
    await sleep(150)
  }
  throw new Error(`timeout waiting for db: ${label}`)
}

// The fixture note keeps a path-derived id across runs, so an annotation from
// a previous run would still be attached. Remove only the fixture paragraph's
// rows for that note before measuring; nothing else is touched.
async function clearStaleAnnotations(noteId) {
  for (let attempt = 1; attempt <= 5; attempt += 1) {
    try {
      const db = new DatabaseSync(userDbPath)
      try {
        const result = db
          .prepare("delete from annotations where note_id = ? and quote like '这段文字用来验证%'")
          .run(noteId)
        if (result.changes) console.log(`cleared ${result.changes} stale annotation(s) for ${noteId}`)
      } finally {
        db.close()
      }
      return
    } catch (error) {
      if (attempt === 5) throw error
      await sleep(200)
    }
  }
}

// ---------- steps ----------

await waitFor(`!!document.querySelector('.side-nav .tree-title')`, 'sidebar notes')
check('sidebar-rendered', true)
await waitForDb("select id from notes where rel_path = '研究/目标笔记.md'", 'fixture indexed')
const fixtureRow = dbRows('select id from notes where rel_path = ?', '研究/目标笔记.md')[0]
await clearStaleAnnotations(fixtureRow.id)
await screenshot('01-start')

// Empty folders are real structure, not derived from .md files.
const expandResearch = await evaluate(`(() => {
  const btn = window.__v.folder('研究')
  if (!btn) return false
  if (btn.getAttribute('aria-expanded') === 'false') btn.click()
  return true
})()`)
await sleep(250)
const foldersVisible = await evaluate(`({
  archive: !!window.__v.folder('归档'),
  empty: !!window.__v.folder('研究/空目录'),
})`)
check('empty-folders-visible', expandResearch && foldersVisible.archive && foldersVisible.empty,
  JSON.stringify(foldersVisible))

// The file tree follows Codex's row grammar: folders keep one icon slot and
// notes have no leading file glyph; a note title starts under its parent
// folder's name, not under the folder glyph.
const treeGeometry = await evaluate(`(() => {
  const folder = window.__v.folder('研究')
  const note = window.__v.noteRow('目标笔记')
  if (!folder || !note) return null
  const name = folder.querySelector('.tree-name')?.getBoundingClientRect()
  const title = note.querySelector('.tree-title')?.getBoundingClientRect()
  return {
    nameLeft: name?.left ?? null,
    titleLeft: title?.left ?? null,
    hasNoteLead: !!note.querySelector('.tree-lead'),
    hasFolderCount: !!folder.querySelector('.tree-count'),
    hasFolderMeta: !!folder.querySelector('.tree-meta'),
  }
})()`)
check('tree-note-aligns-folder-name',
  !!treeGeometry && !treeGeometry.hasNoteLead &&
    Math.abs(treeGeometry.nameLeft - treeGeometry.titleLeft) < 0.5,
  JSON.stringify(treeGeometry))
check('tree-folder-trailing-meta-removed',
  !!treeGeometry && !treeGeometry.hasFolderCount && !treeGeometry.hasFolderMeta,
  JSON.stringify(treeGeometry))

// P348: the header is a single line; the count must share the title's
// baseline, and the old duplicate "当前位置" block stays gone.
const headerGeometry = await evaluate(`(() => {
  const bottom = (el) => {
    if (!el) return null
    const range = document.createRange()
    range.selectNodeContents(el)
    return range.getBoundingClientRect().bottom
  }
  return {
    titleBottom: bottom(document.querySelector('.side-title')),
    totalBottom: bottom(document.querySelector('.side-total')),
    contexts: document.querySelectorAll('.side-context').length,
  }
})()`)
check('side-title-total-aligned',
  headerGeometry.titleBottom !== null &&
    Math.abs(headerGeometry.titleBottom - headerGeometry.totalBottom) < 0.6,
  JSON.stringify(headerGeometry))
check('sidebar-context-removed', headerGeometry.contexts === 0, `${headerGeometry.contexts} blocks`)

// Switching folder/UP must not move the toolbar or the first content row.
const switchGeometry = await evaluate(`(async () => {
  const sample = async (label) => {
    const btn = [...document.querySelectorAll('.side-view-switch button')]
      .find((b) => b.textContent.includes(label))
    btn.click()
    await new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)))
    const sc = document.querySelector('.side-scroll')
    const first = document.querySelector('.tree-body .tree-row, .up-head')
    return {
      bar: document.querySelector('.side-view-bar')?.getBoundingClientRect().height ?? null,
      width: sc?.clientWidth ?? null,
      firstTop: first?.getBoundingClientRect().top ?? null,
    }
  }
  const up = await sample('UP')
  const folder = await sample('文件')
  return { up, folder }
})()`)
check('grouping-switch-no-layout-jump',
  Math.abs(switchGeometry.up.bar - switchGeometry.folder.bar) < 0.5 &&
    switchGeometry.up.width === switchGeometry.folder.width &&
    Math.abs(switchGeometry.up.firstTop - switchGeometry.folder.firstTop) < 0.5,
  JSON.stringify(switchGeometry))

// UP groups use the same row grammar as folders: a real button, no repeated
// file glyph on notes, and note titles start under the UP name.
await evaluate(`[...document.querySelectorAll('.side-view-switch button')]
  .find((b) => b.textContent.includes('UP')).click()`)
await sleep(250)
const upGeometry = await evaluate(`(() => {
  const head = document.querySelector('.up-head')
  const name = document.querySelector('.up-name')
  const row = document.querySelector('.up-row')
  const title = row?.querySelector('.tree-title')
  return {
    button: head?.tagName || '',
    hasLead: !!row?.querySelector('.tree-lead'),
    nameLeft: name?.getBoundingClientRect().left ?? null,
    titleLeft: title?.getBoundingClientRect().left ?? null,
  }
})()`)
check('up-groups-use-tree-rows',
  upGeometry.button === 'BUTTON' && !upGeometry.hasLead &&
    upGeometry.nameLeft !== null &&
    Math.abs(upGeometry.nameLeft - upGeometry.titleLeft) < 0.5,
  JSON.stringify(upGeometry))

const upCollapse = await evaluate(`(async () => {
  const group = document.querySelector('.up-group')
  const head = group?.querySelector('.up-head')
  if (!head) return null
  const before = group.querySelectorAll('.up-row').length
  head.click()
  await new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)))
  const collapsed = {
    expanded: head.getAttribute('aria-expanded'),
    rows: group.querySelectorAll('.up-row').length,
    count: group.querySelector('.up-count')?.textContent.trim() || '',
  }
  head.click()
  await new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)))
  const restored = {
    expanded: head.getAttribute('aria-expanded'),
    rows: group.querySelectorAll('.up-row').length,
  }
  return { before, collapsed, restored }
})()`)
check('up-group-collapses',
  !!upCollapse && upCollapse.collapsed.expanded === 'false' &&
    upCollapse.collapsed.rows === 0 && upCollapse.collapsed.count.includes('篇') &&
    upCollapse.restored.rows === upCollapse.before,
  JSON.stringify(upCollapse))

const upDates = await evaluate(`document.querySelectorAll('.up-date').length`)
check('up-list-hides-video-date', upDates === 0, `${upDates} date cells`)

// Search owns the toolbar while a query is active: the file/UP switch, sort
// and refresh controls disappear, and results are grouped by folder so rows
// only need a title. The old per-row path, "正文命中" prefix and map launcher
// are gone.
await evaluate(`(() => {
  const input = document.querySelector('.side-filter')
  const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set
  setter.call(input, '目标笔记')
  input.dispatchEvent(new Event('input', { bubbles: true }))
})()`)
await waitFor(`document.querySelectorAll('.search-row').length > 0`, 'search results')
const searchState = await evaluate(`(() => {
  const bar = document.querySelector('.side-search-bar')
  return {
    viewBar: !!document.querySelector('.side-view-bar'),
    barHeight: bar ? bar.getBoundingClientRect().height : null,
    barText: bar?.innerText.replace(/\\s+/g, ' ') || '',
    groups: [...document.querySelectorAll('.search-group-head')].map((h) => h.innerText.replace(/\\s+/g, ' ')),
    rows: document.querySelectorAll('.search-row').length,
    maps: document.querySelectorAll('.side-search-map').length,
    legacyCards: document.querySelectorAll('.side-search-row, .side-search-path').length,
    leads: document.querySelectorAll('.search-row .tree-lead').length,
  }
})()`)
check('search-replaces-view-toolbar',
  !searchState.viewBar && Math.abs(searchState.barHeight - 34) < 0.5 &&
    searchState.barText.includes('条结果'),
  JSON.stringify(searchState))
check('search-groups-by-folder',
  searchState.groups.length > 0 && searchState.groups.some((g) => g.includes('研究')),
  JSON.stringify(searchState.groups))
check('search-rows-keep-one-job',
  searchState.maps === 0 && searchState.legacyCards === 0 && searchState.leads === 0 &&
    searchState.rows > 0,
  JSON.stringify(searchState))

const searchCollapse = await evaluate(`(async () => {
  const head = document.querySelector('.search-group-head')
  const group = head.closest('.search-group')
  const before = document.querySelectorAll('.search-group .search-row').length
  head.click()
  await new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)))
  const collapsed = {
    expanded: head.getAttribute('aria-expanded'),
    rows: group.querySelectorAll('.search-row').length,
  }
  head.click()
  await new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)))
  return { before, collapsed, restored: document.querySelectorAll('.search-group .search-row').length }
})()`)
check('search-group-collapses',
  searchCollapse.collapsed.expanded === 'false' &&
    searchCollapse.collapsed.rows === 0 &&
    searchCollapse.restored === searchCollapse.before,
  JSON.stringify(searchCollapse))

const searchKeys = await evaluate(`(async () => {
  const input = document.querySelector('.side-filter')
  input.focus()
  input.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowDown', bubbles: true, cancelable: true }))
  await new Promise((r) => setTimeout(r, 40))
  const first = document.querySelector('.search-row.is-search-active')?.id || ''
  input.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowDown', bubbles: true, cancelable: true }))
  await new Promise((r) => setTimeout(r, 40))
  const second = document.querySelector('.search-row.is-search-active')?.id || ''
  return { first, second }
})()`)
check('search-keyboard-navigates',
  searchKeys.first.startsWith('side-search-') &&
    searchKeys.second.startsWith('side-search-') &&
    searchKeys.first !== searchKeys.second,
  JSON.stringify(searchKeys))

// Esc leaves search entirely: the query clears, result rows disappear and the
// folder/UP toolbar comes back instead of leaving a half-active search shell.
const searchEsc = await evaluate(`(async () => {
  const input = document.querySelector('.side-filter')
  input.focus()
  input.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }))
  await new Promise((r) => setTimeout(r, 220))
  return {
    value: input.value,
    results: document.querySelectorAll('.search-row').length,
    viewBar: !!document.querySelector('.side-view-bar'),
  }
})()`)
check('search-esc-clears',
  searchEsc.value === '' && searchEsc.results === 0 && searchEsc.viewBar,
  JSON.stringify(searchEsc))

await evaluate(`(() => {
  const input = document.querySelector('.side-filter')
  const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set
  setter.call(input, '不存在的词xyz')
  input.dispatchEvent(new Event('input', { bubbles: true }))
})()`)
await waitFor(`!!document.querySelector('.search-empty')`, 'search empty state')
const emptyState = await evaluate(`document.querySelector('.search-empty')?.innerText.replace(/\\s+/g, ' ') || ''`)
check('search-empty-state', emptyState.includes('不存在的词xyz'), emptyState)

await evaluate(`(() => {
  const input = document.querySelector('.side-filter')
  const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set
  setter.call(input, '')
  input.dispatchEvent(new Event('input', { bubbles: true }))
})()`)
await sleep(200)

await evaluate(`[...document.querySelectorAll('.side-view-switch button')]
  .find((b) => b.textContent.includes('文件')).click()`)
await sleep(250)

// Hover keeps the folder glyph (open vs. closed is the only icon change) and
// never paints a second disclosure glyph; hovered notes reserve the action
// width instead of letting the title run underneath.
// WebView2 does not update CSS :hover from synthesized mouseMoved events when
// the native window is behind another app, so force the pseudo-class through
// CDP. This still exercises the real selectors, transitions and computed styles.
await send('DOM.enable')
await send('CSS.enable')
async function forceRowStates(key, states) {
  const doc = await send('DOM.getDocument', { depth: 0 })
  const node = await send('DOM.querySelector', {
    nodeId: doc.root.nodeId,
    selector: `[data-key="${key.replaceAll('"', '\\"')}"]`,
  })
  if (!node.nodeId) return false
  await send('CSS.forcePseudoState', {
    nodeId: node.nodeId,
    forcedPseudoClasses: states,
  })
  return true
}
async function forceRowHover(key, hover) {
  return forceRowStates(key, hover ? ['hover'] : [])
}
await send('Page.bringToFront')
await evaluate(`window.focus()`)
await sleep(120)
const folderHoverKey = await evaluate(`window.__v.folder('研究')?.dataset.key ?? ''`)
const folderHoverForced = await forceRowHover(folderHoverKey, true)
await sleep(240)
const folderHover = await evaluate(`(() => {
  const row = window.__v.folder('研究')
  if (!row) return null
  return {
    glyph: !!row.querySelector('.tree-folder-glyph'),
    disclosure: !!row.querySelector('.tree-disclosure'),
    background: getComputedStyle(row).backgroundColor,
    selected: row.classList.contains('is-selected'),
  }
})()`)
check('tree-folder-hover-keeps-folder-glyph',
  folderHoverForced && !!folderHover &&
    folderHover.glyph && !folderHover.disclosure && !folderHover.selected,
  JSON.stringify(folderHover))

// Pressing an already-hovered folder must not add a darker :active tint.
// Codex keeps the same row surface from pointer-down through click.
const folderPressForced = await forceRowStates(folderHoverKey, ['hover', 'active'])
await sleep(180)
const folderPressed = await evaluate(`(() => {
  const row = window.__v.folder('研究')
  if (!row) return null
  return {
    background: getComputedStyle(row).backgroundColor,
    selected: row.classList.contains('is-selected'),
    active: row.classList.contains('is-active'),
  }
})()`)
check('tree-folder-press-keeps-tint',
  folderPressForced && !!folderHover && !!folderPressed &&
    folderPressed.background === folderHover.background &&
    !folderPressed.selected && !folderPressed.active,
  JSON.stringify({ hover: folderHover?.background, pressed: folderPressed?.background }))
await forceRowStates(folderHoverKey, [])
await sleep(200)

const noteHoverKey = await evaluate(`window.__v.noteRow('目标笔记')?.dataset.key ?? ''`)
const noteHoverForced = await forceRowHover(noteHoverKey, true)
await sleep(220)
const noteHover = await evaluate(`(() => {
  const row = window.__v.noteRow('目标笔记')
  if (!row) return null
  const text = row.querySelector('.tree-text')
  const meta = row.querySelector('.tree-meta')
  const actions = row.querySelector('.tree-actions')
  return {
    meta: getComputedStyle(meta).opacity,
    actions: getComputedStyle(actions).opacity,
    reserve: getComputedStyle(text).paddingRight,
  }
})()`)
check('tree-note-hover-reserves-actions',
  noteHoverForced && !!noteHover &&
    noteHover.meta === '0' && noteHover.actions === '1' && noteHover.reserve === '62px',
  JSON.stringify(noteHover))
await forceRowHover(noteHoverKey, false)
await sleep(200)

// The action bar is hover-only. Clicking a folder leaves DOM focus on the row,
// which must not keep the buttons visible after the pointer leaves.
const folderClickRect = await evaluate(`(() => {
  const row = window.__v.folder('研究')
  if (!row) return null
  row.scrollIntoView({ block: 'center' })
  const rect = row.getBoundingClientRect()
  return { x: rect.x, y: rect.y, width: rect.width, height: rect.height }
})()`)
if (folderClickRect) {
  await send('Input.dispatchMouseEvent', {
    type: 'mousePressed', x: folderClickRect.x + 100, y: folderClickRect.y + folderClickRect.height / 2,
    button: 'left', clickCount: 1, pointerType: 'mouse',
  })
  await send('Input.dispatchMouseEvent', {
    type: 'mouseReleased', x: folderClickRect.x + 100, y: folderClickRect.y + folderClickRect.height / 2,
    button: 'left', clickCount: 1, pointerType: 'mouse',
  })
  await sleep(350)
  await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 900, y: 700, button: 'none', pointerType: 'mouse' })
  await sleep(350)
}
const hoverOnly = await evaluate(`(() => {
  const row = window.__v.folder('研究')
  if (!row) return null
  const actions = row.querySelector('.tree-actions')
  return {
    opacity: getComputedStyle(actions).opacity,
    selected: row.classList.contains('is-selected'),
    aria: row.getAttribute('aria-selected'),
    focusWithin: row.matches(':focus-within'),
    focusVisible: row.matches(':focus-visible'),
  }
})()`)
check('tree-actions-hover-only',
  !!hoverOnly && hoverOnly.opacity === '0' && !hoverOnly.selected && hoverOnly.aria === 'false' &&
    hoverOnly.focusWithin && !hoverOnly.focusVisible,
  JSON.stringify(hoverOnly))
// Restore the expanded state consumed by the click above.
await evaluate(`(() => {
  const row = window.__v.folder('研究')
  if (row && row.getAttribute('aria-expanded') === 'false') row.click()
})()`)
await sleep(420)

// The action buttons paint directly on the row background; a background on
// the wrapper double-tints the row and produces a nested inner rounded box.
const actionsShell = await evaluate(`(() => {
  const row = window.__v.folder('研究')
  if (!row) return null
  const actions = row.querySelector('.tree-actions')
  const rect = actions.getBoundingClientRect()
  const buttons = [...actions.querySelectorAll('button')].map((button) => button.getBoundingClientRect())
  return {
    background: getComputedStyle(actions).backgroundImage,
    width: rect.width,
    height: rect.height,
    firstLeft: buttons[0]?.left ?? null,
    lastRight: buttons[buttons.length - 1]?.right ?? null,
    innerWidth: buttons.reduce((sum, button) => sum + button.width, 0) + Math.max(0, buttons.length - 1) * 2,
  }
})()`)
check('tree-actions-single-surface',
  !!actionsShell && actionsShell.background === 'none' &&
    Math.abs(actionsShell.width - actionsShell.innerWidth) < 0.5 &&
    Math.abs(actionsShell.firstLeft - (actionsShell.lastRight - actionsShell.width)) < 0.5,
  JSON.stringify(actionsShell))

// Leaving a context menu clears the temporary target selection.
await evaluate(`(() => {
  const row = window.__v.folder('研究')
  if (row) window.__v.menuOn(row)
})()`)
await waitFor(`!!window.__v.menuItem('重命名')`, 'folder context menu')
await evaluate(`document.querySelector('.ctx button')?.dispatchEvent(
  new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }),
)`)
await sleep(250)
const menuCleared = await evaluate(`(() => {
  const row = window.__v.folder('研究')
  return row ? { aria: row.getAttribute('aria-selected'), selected: row.classList.contains('is-selected') } : null
})()`)
check('tree-folder-menu-clears-selection',
  !!menuCleared && menuCleared.aria === 'false' && !menuCleared.selected,
  JSON.stringify(menuCleared))

// Ctrl-click is an explicit multi-select and may highlight folders; a plain
// click must clear it again instead of leaving a project row active.
await evaluate(`(() => {
  const rows = [...document.querySelectorAll('.tree-body .folder-row')].slice(0, 2)
  for (const row of rows) {
    row.dispatchEvent(new MouseEvent('click', { bubbles: true, cancelable: true, ctrlKey: true }))
  }
})()`)
await sleep(200)
const multiSelect = await evaluate(`[...document.querySelectorAll('.tree-body .folder-row')].slice(0, 2)
  .map((row) => ({
    path: row.dataset.folder,
    selected: row.classList.contains('is-selected'),
    aria: row.getAttribute('aria-selected'),
  }))`)
await evaluate(`window.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }))`)
await sleep(200)
const multiCleared = await evaluate(`[...document.querySelectorAll('.tree-body .folder-row')].slice(0, 2)
  .map((row) => ({
    path: row.dataset.folder,
    selected: row.classList.contains('is-selected'),
    aria: row.getAttribute('aria-selected'),
  }))`)
check('tree-folder-modifier-selection',
  multiSelect.length === 2 && multiSelect.every((row) => row.selected && row.aria === 'true') &&
    multiCleared.length === 2 && multiCleared.every((row) => !row.selected && row.aria === 'false'),
  JSON.stringify({ multiSelect, multiCleared }))
await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 8, y: 8, button: 'none', pointerType: 'mouse' })

// A drag that ends without a drop is a transient operation. It must not leave
// the source row (or a folder target) visually selected for the next command.
const dragCleared = await evaluate(`(async () => {
  const row = window.__v.noteRow('目标笔记')
  if (!row) return null
  const dt = new DataTransfer()
  row.dispatchEvent(new DragEvent('dragstart', {
    bubbles: true, cancelable: true, dataTransfer: dt,
  }))
  await new Promise((resolve) => setTimeout(resolve, 60))
  const during = row.classList.contains('is-selected')
  row.dispatchEvent(new DragEvent('dragend', {
    bubbles: true, cancelable: true, dataTransfer: dt,
  }))
  await new Promise((resolve) => setTimeout(resolve, 140))
  return {
    during,
    after: row.classList.contains('is-selected'),
    selectedRows: document.querySelectorAll('.note-row.is-selected').length,
  }
})()`)
check('tree-dragend-clears-single-selection',
  !!dragCleared && dragCleared.during && !dragCleared.after && dragCleared.selectedRows === 0,
  JSON.stringify(dragCleared))

// Collapsing a folder keeps the old rows on screen long enough to animate
// away, and never leaves the folder in a persistent selected state.
const folderMotion = await evaluate(`(async () => {
  const folder = window.__v.folder('研究')
  if (!folder) return null
  folder.click()
  await new Promise((resolve) => setTimeout(resolve, 50))
  const mid = {
    expanded: folder.getAttribute('aria-expanded'),
    ghost: !!document.querySelector('.tree-ghost'),
    selected: folder.classList.contains('is-selected'),
    active: folder.classList.contains('is-active'),
  }
  await new Promise((resolve) => setTimeout(resolve, 400))
  const settled = { ghost: !!document.querySelector('.tree-ghost') }
  folder.click()
  await new Promise((resolve) => setTimeout(resolve, 400))
  return { mid, settled, reopened: folder.getAttribute('aria-expanded') }
})()`)
check('tree-folder-collapse-motion',
  !!folderMotion && folderMotion.mid.expanded === 'false' && folderMotion.mid.ghost &&
    !folderMotion.mid.selected && !folderMotion.mid.active &&
    !folderMotion.settled.ghost && folderMotion.reopened === 'true',
  JSON.stringify(folderMotion))

const rapidToggle = await evaluate(`(async () => {
  const folder = window.__v.folder('研究')
  if (!folder) return null
  folder.click()
  await new Promise((resolve) => setTimeout(resolve, 60))
  const firstGhost = document.querySelectorAll('.tree-ghost').length
  folder.click()
  await new Promise((resolve) => setTimeout(resolve, 60))
  const secondGhost = document.querySelectorAll('.tree-ghost').length
  await new Promise((resolve) => setTimeout(resolve, 350))
  return { firstGhost, secondGhost, expanded: folder.getAttribute('aria-expanded') }
})()`)
check('tree-folder-rapid-toggle',
  !!rapidToggle && rapidToggle.firstGhost === 1 && rapidToggle.secondGhost === 0 &&
    rapidToggle.expanded === 'true',
  JSON.stringify(rapidToggle))

// Open the target note and add one annotation to it.
const opened = await evaluate(`(() => {
  const row = window.__v.noteRow('目标笔记')
  if (!row) return false
  row.click()
  return true
})()`)
await waitFor(`document.querySelector('.doc h1')?.textContent.includes('目标笔记')`, 'target note')
const annotated = await evaluate(`(() => {
  const prose = [...document.querySelectorAll('.doc .prose')]
    .find((node) => node.textContent.includes('这段文字用来验证'))
  if (!prose) return false
  const textNode = document.createTreeWalker(prose, NodeFilter.SHOW_TEXT).nextNode()
  if (!textNode) return false
  const range = document.createRange()
  range.setStart(textNode, 0)
  range.setEnd(textNode, textNode.textContent.length)
  const selection = window.getSelection()
  if (!selection) return false
  selection.removeAllRanges()
  selection.addRange(range)
  prose.dispatchEvent(new MouseEvent('mouseup', { bubbles: true }))
  return true
})()`)
await waitFor(`!!document.querySelector('.anno-selection-note')`, 'selection toolbar')
await evaluate(`document.querySelector('.anno-selection-note').click()`)
await waitFor(`!!document.querySelector('.anno-floating .anno-input')`, 'annotation composer')
await evaluate(`(() => {
  const input = document.querySelector('.anno-floating .anno-input')
  window.__v.setInput(input, '移动验收：标注应跟随笔记')
  return true
})()`)
await sleep(700)
await evaluate(`document.querySelector('.anno-composer-close')?.click()`)
await waitFor(`!!document.querySelector('.rail .anno:not(.is-orphan)')`, 'annotation card')
const quote = await evaluate(`document.querySelector('.rail .anno .anno-q')?.textContent.trim()`)
check('annotation-added', opened && annotated && !!quote, quote ?? '')
await sleep(300)

// The annotation count is chrome-light metadata: no capsule, no border, just
// a small gold dot and tabular number pinned near the row's right edge.
const annoTree = await evaluate(`(() => {
  const row = window.__v.noteRow('目标笔记')
  if (!row) return null
  const anno = row.querySelector('.tree-anno')
  if (!anno) return null
  const style = getComputedStyle(anno)
  const dot = getComputedStyle(anno, '::before')
  const rowRect = row.getBoundingClientRect()
  const annoRect = anno.getBoundingClientRect()
  return {
    text: anno.textContent.trim(),
    border: style.borderTopWidth,
    backgroundImage: style.backgroundImage,
    fontSize: style.fontSize,
    dot: dot.content,
    dotWidth: dot.width,
    rightGap: rowRect.right - annoRect.right,
  }
})()`)
check('tree-anno-lightweight',
  !!annoTree && Number(annoTree.text) >= 1 && annoTree.border === '0px' &&
    annoTree.backgroundImage === 'none' && annoTree.fontSize === '9.5px' &&
    annoTree.dot !== 'none' && annoTree.dotWidth === '4px' &&
    annoTree.rightGap >= 6 && annoTree.rightGap <= 8.5,
  JSON.stringify(annoTree))

const beforeId = dbRows('select id, rel_path from notes where rel_path = ?', '研究/目标笔记.md')[0] ?? null
const beforeAnno = userRows('select note_id from annotations where quote = ?', quote)[0] ?? null
check('baseline-identity', !!beforeId && !!beforeAnno && beforeId.id === beforeAnno.note_id,
  JSON.stringify({ beforeId, beforeAnno }))
await screenshot('02-annotated')

// Rename the target from the context menu.
await evaluate(`(() => {
  const row = window.__v.noteRow('目标笔记')
  window.__v.menuOn(row)
})()`)
await waitFor(`!!window.__v.menuItem('重命名')`, 'rename menu item')
await evaluate(`window.__v.menuItem('重命名').click()`)
await waitFor(`!!document.querySelector('.rename-input')`, 'rename input')
await evaluate(`(() => {
  const input = document.querySelector('.rename-input')
  window.__v.setInput(input, '目标笔记-改名')
  window.__v.pressEnter(input)
})()`)
await waitFor(`!!window.__v.noteRow('目标笔记-改名')`, 'renamed tree row', 15000)
check('rename-file', exists('研究/目标笔记-改名.md') && !exists('研究/目标笔记.md'),
  exists('研究/目标笔记-改名.md') ? '研究/目标笔记-改名.md' : 'missing')

const afterRenameId = dbRows('select id, rel_path from notes where rel_path = ?', '研究/目标笔记-改名.md')[0] ?? null
const afterRenameAnno = userRows('select note_id from annotations where quote = ?', quote)[0] ?? null
check('rename-keeps-id',
  !!afterRenameId && !!afterRenameAnno &&
    afterRenameId.id === afterRenameAnno.note_id &&
    afterRenameAnno.note_id === beforeAnno.note_id,
  JSON.stringify({ afterRenameId, afterRenameAnno }))
check('rename-writes-front-matter-id', !!frontMatterId('研究/目标笔记-改名.md'),
  frontMatterId('研究/目标笔记-改名.md') ?? 'none')

const linkAfterRename = read('链接源.md')
check('rename-rewrites-wikilink', linkAfterRename.includes('[[目标笔记-改名]]'),
  linkAfterRename.split('\n').find((line) => line.includes('[[')) ?? '')

// Move the renamed note into 归档 with a synthetic HTML5 drag.
const draggedTarget = await evaluate(`(() => {
  const row = window.__v.noteRow('目标笔记-改名')
  return row ? window.__v.dragTo(row, '归档') : false
})()`)
await waitFor(`!!window.__v.noteRow('目标笔记-改名')`, 'moved row still listed', 15000)
await waitForDb(`select id from notes where rel_path = '归档/目标笔记-改名.md'`, 'moved note indexed')
const movedId = dbRows('select id from notes where rel_path = ?', '归档/目标笔记-改名.md')[0]
const movedAnno = userRows('select note_id from annotations where quote = ?', quote)[0]
check('drag-move-file', draggedTarget && exists('归档/目标笔记-改名.md') && !exists('研究/目标笔记-改名.md'),
  draggedTarget ? '归档/目标笔记-改名.md' : 'drag failed')
check('move-keeps-id-and-annotation',
  movedId?.id === beforeAnno.note_id && movedAnno?.note_id === beforeAnno.note_id,
  JSON.stringify({ movedId, movedAnno }))
const moveToast = await evaluate(`window.__v.toastText()`)
check('move-reports-link-rewrites', /更新了 \d+ 处链接/.test(moveToast), moveToast)
await screenshot('03-moved')

// Moving a link *source* must re-relativize its Markdown links.
await waitFor(`!!window.__v.noteRow('链接源')`, 'link source row')
await evaluate(`(() => {
  const row = window.__v.noteRow('链接源')
  window.__v.dragTo(row, '研究')
})()`)
await waitForDb(`select id from notes where rel_path = '研究/链接源.md'`, 'moved link source indexed')
const movedLink = exists('研究/链接源.md') ? read('研究/链接源.md') : ''
check('move-rewrites-relative-link',
  movedLink.includes('[相对链接](../归档/目标笔记-改名.md)') &&
    movedLink.includes('[[目标笔记-改名]]'),
  movedLink.split('\n').find((line) => line.includes('相对链接')) ?? 'missing')

// Create a note at the root through the root context menu.
await evaluate(`window.__v.menuOn(document.querySelector('.tree-scroll'), 420, 320)`)
await waitFor(`!!window.__v.menuItem('新建笔记')`, 'create-note menu item')
await evaluate(`window.__v.menuItem('新建笔记').click()`)
await waitFor(`!!document.querySelector('.rename-input')`, 'new note rename input')
await evaluate(`(() => {
  const input = document.querySelector('.rename-input')
  window.__v.setInput(input, '验收新笔记')
  window.__v.pressEnter(input)
})()`)
await waitFor(`!!window.__v.noteRow('验收新笔记')`, 'new note row', 15000)
const newNoteId = exists('验收新笔记.md') ? frontMatterId('验收新笔记.md') : null
check('create-note', !!newNoteId && exists('验收新笔记.md'), newNoteId ?? 'missing')

// Create a folder at the root, then drag the new note into it.
await evaluate(`window.__v.menuOn(document.querySelector('.tree-scroll'), 420, 320)`)
await waitFor(`!!window.__v.menuItem('新建文件夹')`, 'create-folder menu item')
await evaluate(`window.__v.menuItem('新建文件夹').click()`)
await waitFor(`!!document.querySelector('.rename-input')`, 'new folder rename input')
await evaluate(`(() => {
  const input = document.querySelector('.rename-input')
  window.__v.setInput(input, '验收目录')
  window.__v.pressEnter(input)
})()`)
await waitFor(`!!window.__v.folder('验收目录')`, 'new folder row', 15000)
check('create-folder', fs.existsSync(abs('验收目录')) && fs.statSync(abs('验收目录')).isDirectory(),
  exists('验收目录') ? '验收目录' : 'missing')

const draggedNew = await evaluate(`(() => {
  const row = window.__v.noteRow('验收新笔记')
  return row ? window.__v.dragTo(row, '验收目录') : false
})()`)
await waitFor(`!!window.__v.noteRow('验收新笔记')`, 'note row after folder move', 15000)
await waitForDb(`select id from notes where rel_path = '验收目录/验收新笔记.md'`, 'new note indexed in folder')
check('drag-note-into-new-folder',
  draggedNew && exists('验收目录/验收新笔记.md') && !exists('验收新笔记.md'),
  draggedNew ? '验收目录/验收新笔记.md' : 'drag failed')
check('moved-note-keeps-front-matter-id',
  frontMatterId('验收目录/验收新笔记.md') === newNoteId,
  `${newNoteId} -> ${frontMatterId('验收目录/验收新笔记.md')}`)

// Delete it, verify the trash entry, then undo within the 8s window.
await evaluate(`(() => {
  const row = window.__v.noteRow('验收新笔记')
  window.__v.menuOn(row)
})()`)
await waitFor(`!!window.__v.menuItem('删除')`, 'delete menu item')
await evaluate(`window.__v.menuItem('删除').click()`)
await waitFor(`!!document.querySelector('.confirm')`, 'delete confirm')
console.log('delete confirm', await evaluate(`document.querySelector('.confirm-title')?.textContent?.trim() || ''`))
await evaluate(`document.querySelector('.confirm button.danger').click()`)
await waitFor(`!document.querySelector('.confirm')`, 'confirm closed')
await sleep(600)
console.log('delete state', await evaluate(`({
  toast: document.querySelector('.toast')?.textContent?.trim() || '',
  confirm: !!document.querySelector('.confirm'),
  titles: [...document.querySelectorAll('.side-nav .tree-title')].map((t) => t.textContent.trim()),
})`))
try {
  await waitFor(
    `![...document.querySelectorAll('.side-nav .tree-title')].some((t) => t.textContent.includes('验收新笔记'))`,
    'row removed',
    15000,
  )
} catch (error) {
  const state = await evaluate(`({
    toast: document.querySelector('.toast')?.textContent?.trim() || '',
    titles: [...document.querySelectorAll('.side-nav .tree-title')].map((t) => t.textContent.trim()),
    confirm: !!document.querySelector('.confirm'),
  })`)
  console.log('delete debug', JSON.stringify(state))
  throw error
}
const trashed = trashEntries().some((dir) => fs.existsSync(path.join(dir, '验收目录', '验收新笔记.md')))
check('delete-moves-to-trash', trashed && !exists('验收目录/验收新笔记.md'),
  trashed ? 'trash entry found' : 'no trash entry')
await waitFor(`window.__v.toastText().includes('已删除')`, 'delete toast', 5000)
const deleteToast = await evaluate(`window.__v.toastText()`)
check('delete-offers-undo', deleteToast.includes('已删除') && deleteToast.includes('撤销'), deleteToast)
await screenshot('04-deleted')

await evaluate(`document.querySelector('.toast button').click()`)
await waitFor(`!!window.__v.noteRow('验收新笔记')`, 'row restored', 15000)
check('undo-restores-note', exists('验收目录/验收新笔记.md') && !trashEntries().some((dir) => fs.existsSync(path.join(dir, '验收目录', '验收新笔记.md'))),
  exists('验收目录/验收新笔记.md') ? 'restored' : 'missing')

// Final identity check: open the moved note and read the annotation card.
const openedMoved = await evaluate(`(() => {
  const btn = window.__v.folder('归档')
  if (btn && btn.getAttribute('aria-expanded') === 'false') btn.click()
  return true
})()`)
await sleep(300)
await evaluate(`(() => {
  const row = window.__v.noteRow('目标笔记-改名')
  if (!row) return false
  row.click()
  return true
})()`)
await waitFor(`document.querySelector('.doc h1')?.textContent.includes('目标笔记-改名')`, 'moved note page')
const cards = await evaluate(`({
  normal: document.querySelectorAll('.rail .anno:not(.is-orphan)').length,
  orphan: document.querySelectorAll('.rail .anno.is-orphan').length,
  text: document.querySelector('.rail .anno .anno-q')?.textContent.trim() || '',
})`)
check('annotation-still-anchored', openedMoved && cards.normal >= 1 && cards.orphan === 0 && cards.text === quote,
  JSON.stringify(cards))

// The video date is folded into the note byline instead of occupying a
// sidebar column. The fixture target carries 发布日期: 2026-11-05.
const byline = await evaluate(`({
  date: document.querySelector('.note-byline .byline-date')?.textContent.trim() || '',
  listDates: document.querySelectorAll('.up-date').length,
})`)
check('note-byline-shows-video-date',
  byline.date.includes('2026-11-05') && byline.listDates === 0,
  JSON.stringify(byline))

// Enter from the search field opens the keyboard-highlighted result. Move to a
// different note first so the assertion proves navigation, not a no-op.
await evaluate(`(() => {
  const btn = window.__v.folder('研究')
  if (btn && btn.getAttribute('aria-expanded') === 'false') btn.click()
  return true
})()`)
await sleep(300)
await evaluate(`window.__v.noteRow('链接源')?.click()`)
await waitFor(`document.querySelector('.doc h1')?.textContent.includes('链接源')`, 'link source page')
await evaluate(`(() => {
  const input = document.querySelector('.side-filter')
  const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set
  setter.call(input, '改名')
  input.dispatchEvent(new Event('input', { bubbles: true }))
})()`)
await waitFor(`document.querySelectorAll('.search-row').length > 0`, 'rename search results')
await evaluate(`(() => {
  const input = document.querySelector('.side-filter')
  input.focus()
  input.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowDown', bubbles: true, cancelable: true }))
  input.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true, cancelable: true }))
})()`)
await waitFor(`document.querySelector('.doc h1')?.textContent.includes('目标笔记-改名')`, 'search Enter opens note')
check('search-enter-opens-result', true)
await evaluate(`(() => {
  const input = document.querySelector('.side-filter')
  const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set
  setter.call(input, '')
  input.dispatchEvent(new Event('input', { bubbles: true }))
})()`)
await sleep(200)
await screenshot('05-final')

if (previousVault) {
  await evaluate(`window.__TAURI_INTERNALS__.invoke('set_vault', { path: ${JSON.stringify(previousVault)} })`)
  // Switching back can leave the indexer holding the fixture scan, which shows
  // only the three fixture notes in the real vault until something forces a
  // rebuild. Reindex explicitly so a verification run never mutates what the
  // user sees on next launch.
  const restored = await evaluate(`window.__TAURI_INTERNALS__.invoke('reindex')`)
  await sleep(600)
  console.log(`vault restored to ${previousVault} (${restored?.notes ?? '?'} notes indexed)`)
}

ws.close()

const passed = results.filter((item) => item.ok).length
console.log(`\n${passed}/${results.length} checks passed`)
console.log(JSON.stringify({ vault, results }, null, 2))
process.exit(failed ? 1 : 0)
