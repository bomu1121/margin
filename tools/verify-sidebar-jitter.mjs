// Sidebar jitter regression through the real Tauri window.
// usage: node tools/verify-sidebar-jitter.mjs [--keep]
//
// Prereq: `npm run dev:app` is running with CDP on 9222.
// The script creates a temporary folder under 开发测试, drives every sidebar
// interaction that can change layout, and asserts:
//   - .tree-scroll top/height stay fixed unless the action intentionally
//     changes the viewport (bottom action bars) or enters search mode;
//   - the first visible row keeps its visual position;
//   - index progress never renders as a document-flow banner.
// Exit code is non-zero when any assertion fails. The temporary folder is
// removed unless --keep is passed.

import fs from 'node:fs'
import path from 'node:path'
import { connectCdp } from './lib/cdp.mjs'

const keep = process.argv.includes('--keep')
const cdp = await connectCdp(9222)
await cdp.send('Emulation.setDeviceMetricsOverride', {
  width: 1440,
  height: 900,
  deviceScaleFactor: 1,
  mobile: false,
})
const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms))

// A collapsed shell sidebar keeps its DOM laid out but `innerText` becomes
// empty, so footer/index assertions silently lose their text. Fixed-size
// regression runs need the sidebar visible; expand it through the real control.
const shellSidebarWidth = await cdp.evaluate(`document.querySelector('aside.shell-sidebar')?.getBoundingClientRect().width ?? 0`)
if (shellSidebarWidth < 100) {
  await cdp.evaluate(`document.querySelector('button[title^="展开侧栏"]')?.click()`)
  await sleep(500)
}

// The folder tree is a persistent view: a previous manual run may have left
// every folder collapsed. Collapse/expand tests assume the fixture folder has
// visible peers above it, so normalize to "all expanded" and restore the saved
// state in `finally`.
const collapsedBefore = await cdp.evaluate(`localStorage.getItem('yebian.sidebar.collapsed')`)
const sidebarWidthBefore = await cdp.evaluate(`localStorage.getItem('yebian.shell.sidebar.width')`)
await cdp.evaluate(`document.querySelector('.side-expand-all')?.click()`)
await sleep(500)
const afterFirstToggle = await cdp.evaluate(`document.querySelector('.side-expand-all')?.title || ''`)
if (afterFirstToggle.includes('展开所有文件夹')) {
  await cdp.evaluate(`document.querySelector('.side-expand-all')?.click()`)
  await sleep(500)
}

const vault = await cdp.evaluate(`document.querySelector('.side-sync-state')?.title || ''`)
if (!vault) throw new Error('cannot read the active vault path from the sidebar')
const vaultPath = path.resolve(vault)
const stamp = new Date().toISOString().replace(/[-:T]/g, '').slice(0, 14)
const root = `开发测试/_抖动回归-${stamp}`
const moveTarget = `${root}/移动目标`
const externalRel = `${root}/抖动_外部变化.md`
const externalPath = path.join(vaultPath, externalRel)
const trashPath = path.join(vaultPath, '.trash')
const trashBefore = new Set(fs.existsSync(trashPath) ? fs.readdirSync(trashPath) : [])

const checks = []
let failed = false
function check(name, ok, detail = '') {
  checks.push({ name, ok, detail })
  if (!ok) failed = true
  console.log(`${ok ? 'PASS' : 'FAIL'}  ${name}${detail ? `  ${detail}` : ''}`)
}

const sampler = String.raw`(() => {
  delete window.__ybJitter
  const state = { samples: [], on: false, t0: 0, anchorKey: '' }
  const q = (s) => document.querySelector(s)
  const qa = (s) => [...document.querySelectorAll(s)]
  const r1 = (n) => Math.round(n * 10) / 10
  const rowEl = (key) => document.querySelector('.tree-body [data-key="' + CSS.escape(key) + '"], .up-view [data-key="' + CSS.escape(key) + '"]')
  function footer() {
    const el = q('.side-statusbar')
    if (!el) return null
    return {
      cls: el.className,
      text: el.innerText.replace(/\s+/g, ' ').trim(),
      progress: getComputedStyle(el).getPropertyValue('--index-progress').trim(),
    }
  }
  function snap() {
    const scroll = q('.tree-scroll')
    if (!scroll) return null
    const sr = scroll.getBoundingClientRect()
    const rows = qa('.tree-body [data-key], .up-view [data-key]').map((el) => ({
      k: el.dataset.key,
      note: el.classList.contains('note-row'),
      r: el.getBoundingClientRect(),
    }))
    const visible = rows
      .filter((item) => item.r.bottom > sr.top + 1 && item.r.top < sr.bottom - 1)
      .sort((a, b) => a.r.top - b.r.top)
    const first = visible[0] || null
    // Match the sidebar anchor: prefer the first readable note row, not a
    // folder header that may legitimately stay put while notes re-sort below it.
    const anchorRow =
      visible.find((row) => row.note && row.r.top >= sr.top) ||
      visible.find((row) => row.note && row.r.bottom >= sr.top + 8) ||
      visible.find((row) => row.note) ||
      first
    if (!state.anchorKey && anchorRow) state.anchorKey = anchorRow.k
    const banner = q('.index-state')
    return {
      t: r1(performance.now() - state.t0),
      st: r1(scroll.scrollTop),
      sh: r1(scroll.scrollHeight),
      rt: r1(sr.top),
      rh: r1(sr.height),
      banner: banner ? { h: r1(banner.getBoundingClientRect().height), text: banner.innerText.replace(/\s+/g, ' ').trim() } : null,
      footer: footer(),
      sel: Boolean(q('.selection-bar')),
      clip: Boolean(q('.clip-strip')),
      pinned: (() => { const p = q('.pinned'); return p ? r1(p.getBoundingClientRect().height) : 0 })(),
      n: rows.length,
      first: first ? { k: first.k, t: r1(first.r.top) } : null,
      anchor: state.anchorKey
        ? (() => { const el = rowEl(state.anchorKey); return el ? r1(el.getBoundingClientRect().top) : null })()
        : null,
    }
  }
  function signature(s) {
    return JSON.stringify({
      b: s.banner ? s.banner.h : 0,
      f: s.footer ? s.footer.cls : '',
      ft: s.footer ? s.footer.text : '',
      p: s.footer ? s.footer.progress : '',
      sel: s.sel,
      clip: s.clip,
      st: Math.round(s.st),
      rt: Math.round(s.rt),
      rh: Math.round(s.rh),
      pin: Math.round(s.pinned),
      n: s.n,
      first: s.first ? s.first.k : '',
      ftop: s.first ? Math.round(s.first.t) : 0,
      a: s.anchor === null ? -1 : Math.round(s.anchor),
    })
  }
  function unique(values) {
    return [...new Set(values)]
  }
  function summarize() {
    const samples = state.samples.filter(Boolean)
    const anchors = samples.map((s) => s.anchor).filter((v) => v !== null && v !== undefined)
    let anchorMaxDelta = 0
    for (let i = 1; i < samples.length; i += 1) {
      if (samples[i].anchor !== null && samples[i - 1].anchor !== null) {
        anchorMaxDelta = Math.max(anchorMaxDelta, Math.abs(samples[i].anchor - samples[i - 1].anchor))
      }
    }
    const changes = []
    let previous = ''
    for (const sample of samples) {
      const current = signature(sample)
      if (current !== previous) {
        changes.push(sample)
        previous = current
      }
    }
    return {
      frames: samples.length,
      anchorKey: state.anchorKey,
      anchorStart: anchors[0] ?? null,
      anchorMin: anchors.length ? Math.min(...anchors) : null,
      anchorMax: anchors.length ? Math.max(...anchors) : null,
      anchorMaxDelta: r1(anchorMaxDelta),
      anchorMissing: samples.filter((s) => s.anchor === null).length,
      bannerFrames: samples.filter((s) => s.banner).length,
      bannerTexts: unique(samples.filter((s) => s.banner).map((s) => s.banner.text)),
      footerClasses: unique(samples.filter((s) => s.footer).map((s) => s.footer.cls)),
      footerTexts: unique(samples.filter((s) => s.footer).map((s) => s.footer.text)),
      footerProgress: unique(samples.filter((s) => s.footer).map((s) => s.footer.progress)),
      selFrames: samples.filter((s) => s.sel).length,
      clipFrames: samples.filter((s) => s.clip).length,
      rt: [Math.min(...samples.map((s) => s.rt)), Math.max(...samples.map((s) => s.rt))],
      rtValues: unique(samples.map((s) => Math.round(s.rt))),
      rh: [Math.min(...samples.map((s) => s.rh)), Math.max(...samples.map((s) => s.rh))],
      st: [Math.min(...samples.map((s) => s.st)), Math.max(...samples.map((s) => s.st))],
      stEnd: samples[samples.length - 1]?.st ?? null,
      sh: [Math.min(...samples.map((s) => s.sh)), Math.max(...samples.map((s) => s.sh))],
      pinned: [Math.min(...samples.map((s) => s.pinned)), Math.max(...samples.map((s) => s.pinned))],
      firstKeys: unique(samples.map((s) => (s.first ? s.first.k : 'none'))),
      changes: changes.slice(0, 40).map((s) => ({
        t: s.t,
        banner: s.banner ? s.banner.h : 0,
        footer: s.footer ? s.footer.text : '',
        st: Math.round(s.st),
        rt: s.rt,
        rh: s.rh,
        pinned: s.pinned,
        n: s.n,
        first: s.first ? s.first.k : '',
        firstTop: s.first ? s.first.t : null,
        anchor: s.anchor,
      })),
    }
  }
  window.__ybJitter = {
    start(ms, anchorText = '') {
      state.samples = []
      state.on = true
      state.t0 = performance.now()
      state.anchorKey = ''
      if (anchorText) {
        const sr = q('.tree-scroll')?.getBoundingClientRect()
        const row = [...document.querySelectorAll('.tree-body [data-key], .up-view [data-key]')].find((el) => {
          const r = el.getBoundingClientRect()
          return (
            el.textContent.includes(anchorText) &&
            (!sr || (r.bottom > sr.top + 1 && r.top < sr.bottom - 1))
          )
        })
        state.anchorKey = row?.dataset.key || ''
      }
      const tick = () => {
        if (!state.on) return
        state.samples.push(snap())
        requestAnimationFrame(tick)
      }
      requestAnimationFrame(tick)
      return new Promise((resolve) => {
        setTimeout(() => {
          state.on = false
          resolve(summarize())
        }, ms)
      })
    },
    stop() {
      state.on = false
      return summarize()
    },
  }
  return 'ok'
})()`

console.log(`vault: ${vaultPath}`)
console.log(`fixture: ${root}`)
await cdp.evaluate(sampler)

async function invoke(command, args = {}) {
  return cdp.evaluate(`window.__TAURI_INTERNALS__.invoke(${JSON.stringify(command)}, ${JSON.stringify(args)})`)
}

async function page(code) {
  return cdp.evaluate(`(async () => { ${code} })()`)
}

async function measure(name, ms, action, options = {}) {
  await sleep(options.before ?? 350)
  const started = cdp.evaluate(
    `window.__ybJitter.start(${ms}, ${JSON.stringify(options.anchorText || '')})`,
  )
  await sleep(80)
  let error = null
  try {
    await action()
  } catch (errorValue) {
    error = String(errorValue?.stack || errorValue)
  }
  const summary = await started
  if (error) check(`${name}: action completed`, false, error)
  return { name, error, summary }
}

function assertTreeStable(name, summary, { top = true, height = true } = {}) {
  if (top) {
    check(`${name}: tree top fixed`, summary.rt[1] - summary.rt[0] <= 0.6, `${summary.rt[0]}..${summary.rt[1]}`)
  }
  if (height) {
    check(`${name}: tree height fixed`, summary.rh[1] - summary.rh[0] <= 0.6, `${summary.rh[0]}..${summary.rh[1]}`)
  }
}

function assertAnchorStable(name, summary) {
  check(
    `${name}: first visible row fixed`,
    summary.anchorMaxDelta <= 1 && summary.anchorMissing === 0,
    `${summary.anchorStart} delta=${summary.anchorMaxDelta} missing=${summary.anchorMissing}`,
  )
}

function assertNoBanner(name, summary) {
  check(`${name}: no index banner in flow`, summary.bannerFrames === 0, summary.bannerTexts.join(' | '))
}

async function reveal(relPath, wait = 650) {
  await page(`
    window.dispatchEvent(new CustomEvent('yb-reveal-folder', { detail: ${JSON.stringify(relPath)} }))
    await new Promise((resolve) => setTimeout(resolve, ${wait}))
  `)
}

async function refreshList(wait = 800) {
  await page(`
    document.querySelector('button[title="刷新笔记库"]')?.click()
    await new Promise((resolve) => setTimeout(resolve, ${wait}))
  `)
}

async function placeFolder(relPath, offset = 300) {
  await page(`
    const scroll = document.querySelector('.tree-scroll')
    const rows = [...document.querySelectorAll('.tree-body [data-key]')]
    const target = rows.find((row) => row.textContent.includes(${JSON.stringify(relPath.split('/').pop())}))
    if (target) {
      const sr = scroll.getBoundingClientRect()
      const tr = target.getBoundingClientRect()
      scroll.scrollTop = Math.max(0, scroll.scrollTop + tr.top - sr.top - ${offset})
    }
    await new Promise((resolve) => setTimeout(resolve, 300))
  `)
}

async function clickVisibleNote(index = 0) {
  await page(`
    const sr = document.querySelector('.tree-scroll').getBoundingClientRect()
    const rows = [...document.querySelectorAll('.tree-body .note-row[data-key]')]
      .filter((row) => { const r = row.getBoundingClientRect(); return r.top > sr.top + 16 && r.bottom < sr.bottom - 16 })
    rows[${index}]?.click()
    await new Promise((resolve) => setTimeout(resolve, 400))
  `)
}

async function scrollToBottom() {
  await page(`
    const scroll = document.querySelector('.tree-scroll')
    scroll.scrollTop = scroll.scrollHeight
    await new Promise((resolve) => setTimeout(resolve, 400))
  `)
}

async function ensureVisibleText(text) {
  await page(`
    const row = [...document.querySelectorAll('.tree-body [data-key]')].find((item) => item.textContent.includes(${JSON.stringify(text)}))
    if (!row) {
      const scroll = document.querySelector('.tree-scroll')
      const rootRow = [...document.querySelectorAll('.tree-body .folder-row[data-key]')].find((item) => item.textContent.includes('_抖动回归-'))
      const visible = [...document.querySelectorAll('.tree-body [data-key]')].slice(0, 18).map((item) => item.textContent.replace(/\\s+/g, ' ').trim().slice(0, 18))
      throw new Error('row not found: ' + ${JSON.stringify(text)} + ' st=' + Math.round(scroll?.scrollTop ?? -1) + '/' + Math.round(scroll?.scrollHeight ?? -1) + ' root=' + (rootRow ? rootRow.textContent.replace(/\\s+/g, ' ').trim().slice(0, 28) + ' collapsed=' + rootRow.classList.contains('is-collapsed') : 'absent') + ' visible=' + visible.join('|'))
    }
    row.scrollIntoView({ block: 'center' })
    await new Promise((resolve) => setTimeout(resolve, 300))
  `)
}

async function openMenu(text) {
  return page(`
    const row = [...document.querySelectorAll('.tree-body [data-key]')].find((item) => item.textContent.includes(${JSON.stringify(text)}))
    if (!row) throw new Error('row not found: ' + ${JSON.stringify(text)})
    const r = row.getBoundingClientRect()
    row.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: r.left + 40, clientY: r.top + 10 }))
    await new Promise((resolve) => setTimeout(resolve, 150))
    if (!document.querySelector('.ctx')) throw new Error('context menu did not open')
    return 'open'
  `)
}

async function openMenuOnVisibleNote(fromEnd = true) {
  return page(`
    const sr = document.querySelector('.tree-scroll').getBoundingClientRect()
    const rows = [...document.querySelectorAll('.tree-body .note-row[data-key]')]
      .filter((row) => { const r = row.getBoundingClientRect(); return r.top > sr.top + 24 && r.bottom < sr.bottom - 12 })
    const row = ${fromEnd ? 'rows[rows.length - 1]' : 'rows[0]'}
    if (!row) throw new Error('no visible note row')
    const r = row.getBoundingClientRect()
    row.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: r.left + 40, clientY: r.top + 10 }))
    await new Promise((resolve) => setTimeout(resolve, 150))
    if (!document.querySelector('.ctx')) throw new Error('context menu did not open')
    return 'open'
  `)
}

async function menuClick(label) {
  return page(`
    const button = [...document.querySelectorAll('.ctx button:not([disabled])')]
      .find((item) => item.textContent.includes(${JSON.stringify(label)}))
    if (!button) throw new Error('menu item not found: ' + ${JSON.stringify(label)})
    button.click()
    await new Promise((resolve) => setTimeout(resolve, 250))
    return 'clicked'
  `)
}

async function confirmDelete() {
  return page(`
    const end = performance.now() + 2000
    while (performance.now() < end) {
      const button = document.querySelector('.confirm-actions button.danger')
      if (button) {
        button.click()
        const closedBy = performance.now() + 1500
        while (performance.now() < closedBy) {
          if (!document.querySelector('.confirm')) return 'confirmed'
          await new Promise((resolve) => setTimeout(resolve, 50))
        }
        throw new Error('delete confirmation stayed open after click')
      }
      await new Promise((resolve) => setTimeout(resolve, 50))
    }
    throw new Error('delete confirmation did not open')
  `)
}

async function setSearch(value) {
  await page(`
    const input = document.querySelector('.side-filter')
    const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set
    setter.call(input, ${JSON.stringify(value)})
    input.dispatchEvent(new Event('input', { bubbles: true }))
    await new Promise((resolve) => setTimeout(resolve, 750))
  `)
}

async function clickTab(label) {
  await page(`
    const button = [...document.querySelectorAll('.side-view-switch button')].find((item) => item.textContent.includes(${JSON.stringify(label)}))
    if (!button) throw new Error('tab not found: ' + ${JSON.stringify(label)})
    button.click()
    await new Promise((resolve) => setTimeout(resolve, 500))
  `)
}

async function clickFolder(name) {
  await page(`
    const row = [...document.querySelectorAll('.tree-body .folder-row[data-key]')].find((item) => item.textContent.includes(${JSON.stringify(name)}))
    if (!row) throw new Error('folder row not found: ' + ${JSON.stringify(name)})
    row.click()
    await new Promise((resolve) => setTimeout(resolve, 450))
  `)
}

async function ctrlClickVisible(indexes) {
  await page(`
    const sr = document.querySelector('.tree-scroll').getBoundingClientRect()
    const rows = [...document.querySelectorAll('.tree-body .note-row[data-key]')]
      .filter((row) => { const r = row.getBoundingClientRect(); return r.top > sr.top && r.bottom < sr.bottom })
    for (const index of ${JSON.stringify(indexes)}) {
      const resolved = index < 0 ? rows[rows.length + index] : rows[index]
      if (!resolved) throw new Error('visible row missing at index ' + index)
      resolved.dispatchEvent(new MouseEvent('click', { bubbles: true, ctrlKey: true }))
    }
    await new Promise((resolve) => setTimeout(resolve, 350))
  `)
}

async function listRelPaths() {
  return cdp.evaluate(`window.__TAURI_INTERNALS__.invoke('list_notes').then((notes) => notes.map((note) => note.relPath))`)
}

try {
  // ---------- fixture ----------
  try { await invoke('create_folder', { parent: '开发测试', name: root.split('/').pop() }) } catch {}
  try { await invoke('create_folder', { parent: root, name: '移动目标' }) } catch {}
  for (const letter of ['A', 'B', 'C', 'D', 'E', 'F']) {
    try { await invoke('create_note', { parent: root, title: `抖动_${letter}` }) } catch {}
  }
  // Tail rows keep reorder/delete anchors away from max scrollTop. At the very
  // bottom, a row inserted above cannot be held fixed without blank space, so
  // that position is not a meaningful jitter assertion.
  for (let i = 1; i <= 24; i += 1) {
    const name = `抖动_Z${String(i).padStart(2, '0')}`
    fs.writeFileSync(
      path.join(vaultPath, `${root}/${name}.md`),
      `---\n标题: ${name}\n创建日期: 2000-01-01\n---\n\n# ${name}\n`,
      'utf8',
    )
  }
  await refreshList(1400)
  await reveal(root)
  await placeFolder(root, 300)

  // ---------- baseline ----------
  let { summary } = await measure('idle', 1600, async () => {})
  assertTreeStable('idle', summary)
  assertAnchorStable('idle', summary)
  assertNoBanner('idle', summary)

  ;({ summary } = await measure('switch-visible-note', 2200, async () => { await clickVisibleNote(0) }))
  assertTreeStable('switch-visible-note', summary)
  assertAnchorStable('switch-visible-note', summary)
  assertNoBanner('switch-visible-note', summary)

  // Resizing the shell sidebar re-runs the tree ResizeObserver and row-height
  // measurement on every key step. The row under the cursor must not move.
  const widthBefore = await page(`return Math.round(document.querySelector('.tree-scroll').getBoundingClientRect().width)`)
  ;({ summary } = await measure('sidebar-narrow', 2400, async () => {
    await page(`
      const bar = document.querySelector('.shell-sidebar-resizer')
      bar?.focus()
      for (let i = 0; i < 15; i += 1) {
        bar?.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowLeft', bubbles: true }))
        await new Promise((resolve) => setTimeout(resolve, 30))
      }
      await new Promise((resolve) => setTimeout(resolve, 300))
    `)
  }, { before: 500 }))
  assertTreeStable('sidebar-narrow', summary)
  assertAnchorStable('sidebar-narrow', summary)
  assertNoBanner('sidebar-narrow', summary)
  const widthNarrow = await page(`return Math.round(document.querySelector('.tree-scroll').getBoundingClientRect().width)`)
  check('sidebar-narrow: width actually changed', widthBefore - widthNarrow >= 100, `${widthBefore} -> ${widthNarrow}`)
  ;({ summary } = await measure('sidebar-wide', 2400, async () => {
    await page(`
      const bar = document.querySelector('.shell-sidebar-resizer')
      bar?.focus()
      for (let i = 0; i < 15; i += 1) {
        bar?.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowRight', bubbles: true }))
        await new Promise((resolve) => setTimeout(resolve, 30))
      }
      await new Promise((resolve) => setTimeout(resolve, 300))
    `)
  }, { before: 500 }))
  assertTreeStable('sidebar-wide', summary)
  assertAnchorStable('sidebar-wide', summary)
  assertNoBanner('sidebar-wide', summary)
  const widthBack = await page(`return Math.round(document.querySelector('.tree-scroll').getBoundingClientRect().width)`)
  check('sidebar-wide: width restored', Math.abs(widthBack - widthBefore) <= 2, `${widthNarrow} -> ${widthBack} (start ${widthBefore})`)

  ;({ summary } = await measure('grouping-up', 2200, async () => { await clickTab('UP') }, { before: 300 }))
  assertTreeStable('grouping-up', summary)
  assertNoBanner('grouping-up', summary)
  ;({ summary } = await measure('grouping-folder', 2200, async () => { await clickTab('文件') }, { before: 300 }))
  assertTreeStable('grouping-folder', summary)
  assertNoBanner('grouping-folder', summary)

  await reveal(root)
  await placeFolder(root, 300)
  ;({ summary } = await measure('collapse-folder', 1800, async () => { await clickFolder(root.split('/').pop()) }))
  assertTreeStable('collapse-folder', summary)
  assertAnchorStable('collapse-folder', summary)
  assertNoBanner('collapse-folder', summary)
  ;({ summary } = await measure('expand-folder', 1800, async () => { await clickFolder(root.split('/').pop()) }))
  assertTreeStable('expand-folder', summary)
  assertAnchorStable('expand-folder', summary)
  assertNoBanner('expand-folder', summary)

  // Sorting rebuilds the row order. The note the user is looking at should stay
  // under the cursor instead of the list jumping to an unrelated position.
  await ensureVisibleText('抖动_B')
  ;({ summary } = await measure('sort-name', 2200, async () => {
    await page(`
      document.querySelector('.side-sort-wrap .side-utility-btn')?.click()
      await new Promise((resolve) => setTimeout(resolve, 150))
      const button = [...document.querySelectorAll('.side-sort-pop button')].find((item) => item.textContent.includes('名称 A → Z'))
      if (!button) throw new Error('sort option missing')
      button.click()
      await new Promise((resolve) => setTimeout(resolve, 500))
    `)
  }))
  assertTreeStable('sort-name', summary)
  assertAnchorStable('sort-name', summary)
  assertNoBanner('sort-name', summary)
  ;({ summary } = await measure('sort-time', 2200, async () => {
    await page(`
      document.querySelector('.side-sort-wrap .side-utility-btn')?.click()
      await new Promise((resolve) => setTimeout(resolve, 150))
      const button = [...document.querySelectorAll('.side-sort-pop button')].find((item) => item.textContent.includes('最近更新'))
      if (!button) throw new Error('sort option missing')
      button.click()
      await new Promise((resolve) => setTimeout(resolve, 500))
    `)
  }))
  assertTreeStable('sort-time', summary)
  assertAnchorStable('sort-time', summary)
  assertNoBanner('sort-time', summary)

  // The UP view is not virtualised; native scroll anchoring must stay enabled
  // there. Re-sorting the user's group from below to above the viewport is the
  // same failure mode as the folder tree, minus the windowed slice.
  await clickTab('UP')
  const upAnchor = await page(`getComputedStyle(document.querySelector('.tree-scroll')).overflowAnchor`)
  check('up-reorder-above: native scroll anchoring enabled', upAnchor !== 'none', upAnchor)
  await page(`const s = document.querySelector('.tree-scroll'); s.scrollTop = 700; await new Promise((resolve) => setTimeout(resolve, 500))`)
  ;({ summary } = await measure('up-reorder-above', 6400, async () => {
    const movedPath = path.join(vaultPath, `${root}/抖动_C.md`)
    const text = fs.readFileSync(movedPath, 'utf8')
    fs.writeFileSync(movedPath, text.replace(/^创建日期:.*$/m, '创建日期: 2026-12-06\n发布日期: 2030-01-01'), 'utf8')
    await sleep(4200)
  }, { before: 250 }))
  assertTreeStable('up-reorder-above', summary)
  assertAnchorStable('up-reorder-above', summary)
  assertNoBanner('up-reorder-above', summary)

  // Reversing 视频时间 moves every row inside the group. Native anchoring
  // keeps the offset, not the row, so the sidebar pins the first visible UP row
  // by key while the order flips.
  for (const [letter, published] of [['A', '2026-01-01'], ['B', '2026-06-01']]) {
    const target = path.join(vaultPath, `${root}/抖动_${letter}.md`)
    const text = fs.readFileSync(target, 'utf8')
    fs.writeFileSync(target, text.replace(/^创建日期:.*$/m, `创建日期: 2026-12-06\n发布日期: ${published}`), 'utf8')
  }
  await sleep(1200)
  await page(`const s = document.querySelector('.tree-scroll'); s.scrollTop = 700; await new Promise((resolve) => setTimeout(resolve, 400))`)
  ;({ summary } = await measure('up-order-toggle', 1800, async () => {
    await page(`document.querySelector('.side-up-order')?.click(); await new Promise((resolve) => setTimeout(resolve, 450))`)
  }))
  assertTreeStable('up-order-toggle', summary)
  assertAnchorStable('up-order-toggle', summary)
  assertNoBanner('up-order-toggle', summary)
  await clickTab('文件')

  ;({ summary } = await measure('search-enter', 2200, async () => { await setSearch('抖动') }))
  check('search-enter: tree top changes once', summary.rtValues.length <= 2, summary.rtValues.join(','))
  check('search-enter: no repeated oscillation', summary.changes.length <= 5, `${summary.changes.length} states`)
  assertNoBanner('search-enter', summary)
  ;({ summary } = await measure('search-exit', 2000, async () => { await setSearch('') }))
  check('search-exit: tree top returns', summary.rtValues.length <= 2, summary.rtValues.join(','))
  check('search-exit: no repeated oscillation', summary.changes.length <= 5, `${summary.changes.length} states`)
  assertNoBanner('search-exit', summary)

  await reveal(root)
  await placeFolder(root, 120)
  await ensureVisibleText('抖动_A')
  ;({ summary } = await measure('copy-strip', 2000, async () => {
    await openMenu('抖动_A')
    await menuClick('复制')
  }))
  assertTreeStable('copy-strip', summary, { height: false })
  assertAnchorStable('copy-strip', summary)
  assertNoBanner('copy-strip', summary)
  ;({ summary } = await measure('copy-strip-clear', 1800, async () => {
    await page(`document.querySelector('.clip-cancel')?.click(); await new Promise((resolve) => setTimeout(resolve, 300))`)
  }))
  assertTreeStable('copy-strip-clear', summary, { height: false })
  assertAnchorStable('copy-strip-clear', summary)
  assertNoBanner('copy-strip-clear', summary)

  ;({ summary } = await measure('multi-select', 2000, async () => { await ctrlClickVisible([0, 1]) }))
  assertTreeStable('multi-select', summary, { height: false })
  assertAnchorStable('multi-select', summary)
  assertNoBanner('multi-select', summary)
  ;({ summary } = await measure('multi-select-clear', 1800, async () => {
    await page(`document.querySelector('.selection-clear')?.click(); await new Promise((resolve) => setTimeout(resolve, 300))`)
  }))
  assertTreeStable('multi-select-clear', summary, { height: false })
  assertAnchorStable('multi-select-clear', summary)
  assertNoBanner('multi-select-clear', summary)

  await reveal(root)
  await placeFolder(root, 120)
  await ensureVisibleText('抖动_B')
  ;({ summary } = await measure('pin-note', 2200, async () => {
    await openMenu('抖动_B')
    await menuClick('收藏')
  }))
  assertTreeStable('pin-note', summary)
  assertAnchorStable('pin-note', summary)
  assertNoBanner('pin-note', summary)
  await ensureVisibleText('抖动_B')
  ;({ summary } = await measure('unpin-note', 2200, async () => {
    await openMenu('抖动_B')
    await menuClick('取消收藏')
  }))
  assertTreeStable('unpin-note', summary)
  assertAnchorStable('unpin-note', summary)
  assertNoBanner('unpin-note', summary)

  // The pinned section sits above the tree body inside the same scroll box.
  // Opening/closing it changes the base offset; the note under the viewport
  // must stay put instead of shifting by the section height.
  await ensureVisibleText('抖动_B')
  await openMenu('抖动_B')
  await menuClick('收藏')
  await page(`const s = document.querySelector('.tree-scroll'); s.scrollTop = 600; await new Promise((resolve) => setTimeout(resolve, 400))`)
  ;({ summary } = await measure('pinned-collapse', 1800, async () => {
    await page(`document.querySelector('.pinned .section-toggle')?.click(); await new Promise((resolve) => setTimeout(resolve, 400))`)
  }))
  assertTreeStable('pinned-collapse', summary)
  assertAnchorStable('pinned-collapse', summary)
  assertNoBanner('pinned-collapse', summary)
  ;({ summary } = await measure('pinned-expand', 1800, async () => {
    await page(`document.querySelector('.pinned .section-toggle')?.click(); await new Promise((resolve) => setTimeout(resolve, 400))`)
  }))
  assertTreeStable('pinned-expand', summary)
  assertAnchorStable('pinned-expand', summary)
  assertNoBanner('pinned-expand', summary)
  await ensureVisibleText('抖动_B')
  await openMenu('抖动_B')
  await menuClick('取消收藏')

  ;({ summary } = await measure('refresh-button', 2200, async () => { await refreshList(650) }))
  assertTreeStable('refresh-button', summary)
  assertAnchorStable('refresh-button', summary)
  assertNoBanner('refresh-button', summary)

  // User scrolling during a refresh/index must win over the burst anchor. The
  // tree should not snap back to the row that was pinned before the wheel.
  await ensureVisibleText('抖动_C')
  const scrollGoal = await page(`
    const scroll = document.querySelector('.tree-scroll')
    return Math.min(scroll.scrollHeight - scroll.clientHeight, scroll.scrollTop + 260)
  `)
  ;({ summary } = await measure('scroll-during-refresh', 2400, async () => {
    await page(`
      document.querySelector('button[title="刷新笔记库"]')?.click()
      await new Promise((resolve) => setTimeout(resolve, 120))
      document.querySelector('.tree-scroll').scrollTop = ${scrollGoal}
    `)
  }))
  assertTreeStable('scroll-during-refresh', summary)
  assertNoBanner('scroll-during-refresh', summary)
  const scrollAfter = await page(`return Math.round(document.querySelector('.tree-scroll').scrollTop)`)
  check('scroll-during-refresh: user scroll is kept', Math.abs(scrollAfter - scrollGoal) <= 2, `${scrollGoal} -> ${scrollAfter}`)

  await page(`
    window.__indexFooterTexts = []
    window.__indexFooterTimer = setInterval(() => {
      const el = document.querySelector('.side-statusbar')
      if (!el) return
      const text = el.innerText.replace(/\s+/g, ' ').trim()
      if (text) window.__indexFooterTexts.push(text)
    }, 60)
  `)
  ;({ summary } = await measure('reindex', 14000, async () => {
    try { await invoke('reindex') } catch (errorValue) { console.log('reindex warning:', String(errorValue)) }
    await sleep(400)
  }, { before: 300 }))
  assertTreeStable('reindex', summary)
  assertAnchorStable('reindex', summary)
  assertNoBanner('reindex', summary)
  const footerTexts = await page(`
    clearInterval(window.__indexFooterTimer)
    return [...new Set(window.__indexFooterTexts)]
  `)
  const allFooterTexts = footerTexts.length ? footerTexts : summary.footerTexts
  check('reindex: footer enters indexing state', summary.footerClasses.some((value) => value.includes('is-indexing')), summary.footerClasses.join(' | '))
  check('reindex: footer shows done / total and percent', allFooterTexts.some((value) => /\d+\s*\/\s*\d+/.test(value) && value.includes('%')), allFooterTexts.join(' | '))

  // ---------- external filesystem changes ----------
  fs.mkdirSync(path.dirname(externalPath), { recursive: true })
  fs.writeFileSync(externalPath, `---\ntitle: 抖动_外部变化\ndate: 2026-12-06\n---\n\ninitial\n`, 'utf8')
  ;({ summary } = await measure('external-create', 5200, async () => { await sleep(3400) }, { before: 200 }))
  assertTreeStable('external-create', summary)
  assertAnchorStable('external-create', summary)
  assertNoBanner('external-create', summary)
  check('external-create: note entered the index', (await listRelPaths()).includes(externalRel), externalRel)

  fs.appendFileSync(externalPath, '\nappended\n', 'utf8')
  ;({ summary } = await measure('external-modify', 4200, async () => { await sleep(2400) }, { before: 200 }))
  assertTreeStable('external-modify', summary)
  assertAnchorStable('external-modify', summary)
  assertNoBanner('external-modify', summary)

  fs.unlinkSync(externalPath)
  ;({ summary } = await measure('external-delete', 5200, async () => { await sleep(3400) }, { before: 200 }))
  assertTreeStable('external-delete', summary)
  assertAnchorStable('external-delete', summary)
  assertNoBanner('external-delete', summary)
  check('external-delete: note left the index', !(await listRelPaths()).includes(externalRel), externalRel)

  // A watcher can deliver a burst of files in several patches. The anchor
  // must come from the model the user saw before the burst and survive every
  // follow-up patch, not be re-captured mid-burst.
  const burstNames = Array.from({ length: 6 }, (_, index) => `抖动_突发${index}.md`)
  ;({ summary } = await measure('external-burst-create', 5600, async () => {
    for (const name of burstNames) {
      fs.writeFileSync(path.join(vaultPath, root, name), `---\n标题: ${name.replace(/\.md$/, '')}\n创建日期: 2026-12-06\n---\n\nburst\n`, 'utf8')
    }
    await sleep(3800)
  }, { before: 200 }))
  assertTreeStable('external-burst-create', summary)
  assertAnchorStable('external-burst-create', summary)
  assertNoBanner('external-burst-create', summary)
  ;({ summary } = await measure('external-burst-delete', 5600, async () => {
    for (const name of burstNames) fs.unlinkSync(path.join(vaultPath, root, name))
    await sleep(3800)
  }, { before: 200 }))
  assertTreeStable('external-burst-delete', summary)
  assertAnchorStable('external-burst-delete', summary)
  assertNoBanner('external-burst-delete', summary)

  // A re-index can re-sort a row from below the viewport to above it (for
  // example when a regenerated note gets a newer 创建日期). The visible row
  // must stay pinned instead of being pushed down by the moved row.
  await reveal(root)
  await placeFolder(root, 220)
  await ensureVisibleText('抖动_D')
  // Keep the anchor away from the list bottom: when the viewport is already at
  // max scrollTop, a row moving above it cannot be compensated without blank
  // space, so that position is not a meaningful jitter assertion.
  await page(`
    const scroll = document.querySelector('.tree-scroll')
    const row = [...document.querySelectorAll('.tree-body [data-key]')].find((item) => item.textContent.includes('抖动_D'))
    if (!row) throw new Error('fixture D not found')
    const sr = scroll.getBoundingClientRect()
    scroll.scrollTop = Math.max(0, scroll.scrollTop + row.getBoundingClientRect().top - sr.top - 160)
    await new Promise((resolve) => setTimeout(resolve, 300))
  `)
  ;({ summary } = await measure('reorder-above', 6200, async () => {
    const movedPath = path.join(vaultPath, `${root}/抖动_F.md`)
    const text = fs.readFileSync(movedPath, 'utf8')
    fs.writeFileSync(movedPath, text.replace(/^创建日期:.*$/m, '创建日期: 2030-01-01'), 'utf8')
    await sleep(4000)
  }, { before: 250 }))
  assertTreeStable('reorder-above', summary)
  assertAnchorStable('reorder-above', summary)
  assertNoBanner('reorder-above', summary)
  const fixtureOrder = (await listRelPaths()).filter((rel) => rel.startsWith(`${root}/`))
  check(
    'reorder-above: moved note now sorts above the anchor',
    fixtureOrder.indexOf(`${root}/抖动_F.md`) >= 0 &&
      fixtureOrder.indexOf(`${root}/抖动_F.md`) < fixtureOrder.indexOf(`${root}/抖动_D.md`),
    fixtureOrder.map((rel) => rel.split('/').pop()).join(' > '),
  )

  // ---------- file operations ----------
  await reveal(root)
  await placeFolder(root, 300)
  await ensureVisibleText('抖动_F')
  ;({ summary } = await measure('delete-note', 2600, async () => {
    await openMenu('抖动_F')
    await menuClick('删除')
    await confirmDelete()
  }))
  assertTreeStable('delete-note', summary)
  assertAnchorStable('delete-note', summary)
  assertNoBanner('delete-note', summary)
  const deletedRel = `${root}/抖动_F.md`
  check('delete-note: file left the index', !(await listRelPaths()).includes(deletedRel), deletedRel)
  ;({ summary } = await measure('undo-delete', 2600, async () => {
    await page(`
      const button = document.querySelector('.toast button')
      if (!button) throw new Error('undo toast missing')
      button.click()
      await new Promise((resolve) => setTimeout(resolve, 400))
    `)
  }))
  assertTreeStable('undo-delete', summary)
  assertAnchorStable('undo-delete', summary)
  assertNoBanner('undo-delete', summary)
  check('undo-delete: file returned to the index', (await listRelPaths()).includes(deletedRel), deletedRel)

  // Deleting the row that is currently first in the viewport must not yank the
  // rest of the list upward by one row. The next visible row is the fallback
  // anchor and should stay at the same screen position.
  for (const letter of ['G', 'H']) {
    try { await invoke('create_note', { parent: root, title: `抖动_${letter}` }) } catch {}
  }
  await refreshList(900)
  await page(`
    const scroll = document.querySelector('.tree-scroll')
    const row = [...document.querySelectorAll('.tree-body .note-row[data-key]')].find((item) => item.textContent.includes('抖动_G'))
    if (!row) throw new Error('fixture G not found')
    row.scrollIntoView({ block: 'start' })
    const scrollTop = scroll.getBoundingClientRect().top
    const rowTop = row.getBoundingClientRect().top
    scroll.scrollTop = Math.min(scroll.scrollHeight, Math.max(0, scroll.scrollTop + rowTop - scrollTop))
    await new Promise((resolve) => setTimeout(resolve, 350))
  `)
  const deleteFirstPair = await page(`
    const sr = document.querySelector('.tree-scroll').getBoundingClientRect()
    const rows = [...document.querySelectorAll('.tree-body .note-row[data-key]')]
      .filter((row) => { const r = row.getBoundingClientRect(); return r.bottom > sr.top + 1 && r.top < sr.bottom - 1 })
      .sort((a, b) => a.getBoundingClientRect().top - b.getBoundingClientRect().top)
    if (!rows[0]?.textContent.includes('抖动_G')) throw new Error('G is not the first visible row: ' + rows[0]?.textContent)
    const second = rows[1]
    if (!second) throw new Error('second visible row missing')
    return { firstKey: rows[0].dataset.key, secondKey: second.dataset.key, secondTop: Math.round(second.getBoundingClientRect().top) }
  `)
  await openMenu('抖动_G')
  await menuClick('删除')
  await confirmDelete()
  await sleep(800)
  const secondAfter = await page(`
    const row = document.querySelector('.tree-body [data-key="' + CSS.escape(${JSON.stringify(deleteFirstPair.secondKey)}) + '"]')
    return row ? Math.round(row.getBoundingClientRect().top) : null
  `)
  check(
    'delete-first-row: next row stays put',
    secondAfter !== null && Math.abs(secondAfter - deleteFirstPair.secondTop) <= 1,
    `${deleteFirstPair.secondTop} -> ${secondAfter}`,
  )
  check(
    'delete-first-row: file left the index',
    !(await listRelPaths()).includes(`${root}/抖动_G.md`),
    `${root}/抖动_G.md`,
  )

  // Batch delete removes the anchor and its neighbour at once. The first
  // surviving row below the selection must keep its old screen position.
  for (const letter of ['I', 'J']) {
    try { await invoke('create_note', { parent: root, title: `抖动_${letter}` }) } catch {}
  }
  await refreshList(900)
  await ensureVisibleText('抖动_I')
  const batch = await page(`
    const scroll = document.querySelector('.tree-scroll')
    const sr = scroll.getBoundingClientRect()
    const all = [...document.querySelectorAll('.tree-body .note-row[data-key]')]
    const startRow = all.find((row) => row.textContent.includes('抖动_I'))
    const secondRow = all.find((row) => row.textContent.includes('抖动_J'))
    if (!startRow || !secondRow) throw new Error('batch notes are not rendered')
    const startRect = startRow.getBoundingClientRect()
    // Put the first selected row at the top so it is the row anchor; deleting
    // it must hand the position to the next surviving row.
    scroll.scrollTop = Math.max(0, scroll.scrollTop + startRect.top - sr.top - 8)
    await new Promise((resolve) => setTimeout(resolve, 350))
    const rows = [...document.querySelectorAll('.tree-body .note-row[data-key]')]
      .filter((row) => { const r = row.getBoundingClientRect(); return r.bottom >= sr.top + 8 && r.top < sr.bottom - 1 })
      .filter((row) => !row.classList.contains('is-active'))
      .sort((a, b) => a.getBoundingClientRect().top - b.getBoundingClientRect().top)
    if (rows.length < 3) throw new Error('need three visible note rows for batch delete')
    for (const row of [startRow, secondRow]) {
      row.dispatchEvent(new MouseEvent('click', { bubbles: true, ctrlKey: true }))
    }
    await new Promise((resolve) => setTimeout(resolve, 400))
    if (!document.querySelector('.selection-bar')) throw new Error('selection bar missing')
    const survivor = rows.find((row) => row.getBoundingClientRect().top > secondRow.getBoundingClientRect().top + 1)
    if (!survivor) throw new Error('row below the batch selection is missing')
    return {
      survivorKey: survivor.dataset.key,
      survivorTop: Math.round(survivor.getBoundingClientRect().top),
      selected: [startRow.textContent.trim(), secondRow.textContent.trim()],
    }
  `)
  check('batch-delete: selected the intended notes', batch.selected[0].includes('抖动_I') && batch.selected[1].includes('抖动_J'), batch.selected.join(' / '))
  ;({ summary } = await measure('batch-delete', 3400, async () => {
    await page(`
      const button = document.querySelector('.selection-bar button.danger')
      if (!button) throw new Error('selection delete missing')
      button.click()
      await new Promise((resolve) => setTimeout(resolve, 300))
    `)
    await confirmDelete()
  }))
  // The bottom selection bar intentionally shortens the tree viewport; only
  // the row position and the tree top are expected to stay fixed.
  assertTreeStable('batch-delete', summary, { height: false })
  assertNoBanner('batch-delete', summary)
  const survivorAfter = await page(`
    const row = document.querySelector('.tree-body [data-key="' + CSS.escape(${JSON.stringify(batch.survivorKey)}) + '"]')
    return row ? Math.round(row.getBoundingClientRect().top) : null
  `)
  check(
    'batch-delete: next surviving row stays put',
    survivorAfter !== null && Math.abs(survivorAfter - batch.survivorTop) <= 1,
    `${batch.survivorTop} -> ${survivorAfter}`,
  )

  await reveal(root)
  await placeFolder(root, 300)
  await ensureVisibleText('抖动_E')
  ;({ summary } = await measure('rename-note', 2600, async () => {
    await openMenu('抖动_E')
    await menuClick('重命名')
    await page(`
      await new Promise((resolve) => setTimeout(resolve, 180))
      const input = document.querySelector('.rename-input')
      if (!input) throw new Error('rename input did not open')
      const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set
      setter.call(input, '抖动_E改')
      input.dispatchEvent(new Event('input', { bubbles: true }))
      input.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true }))
      await new Promise((resolve) => setTimeout(resolve, 350))
    `)
  }))
  assertTreeStable('rename-note', summary)
  assertAnchorStable('rename-note', summary)
  assertNoBanner('rename-note', summary)

  // Opening and cancelling the rename editor swaps a 32px row for a 32px
  // input. It must not push the rows below it.
  await reveal(root)
  await placeFolder(root, 300)
  await ensureVisibleText('抖动_E改')
  ;({ summary } = await measure('rename-open-escape', 1800, async () => {
    await openMenu('抖动_E改')
    await menuClick('重命名')
    await page(`
      await new Promise((resolve) => setTimeout(resolve, 200))
      const input = document.querySelector('.rename-input')
      if (!input) throw new Error('rename input did not open')
      input.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }))
      await new Promise((resolve) => setTimeout(resolve, 350))
    `)
  }))
  assertTreeStable('rename-open-escape', summary)
  assertAnchorStable('rename-open-escape', summary)
  assertNoBanner('rename-open-escape', summary)

  await reveal(root)
  await placeFolder(root, 300)
  await ensureVisibleText('抖动_D')
  ;({ summary } = await measure('move-note', 2800, async () => {
    await openMenu('抖动_D')
    await menuClick('移动到')
    await page(`
      await new Promise((resolve) => setTimeout(resolve, 180))
      const buttons = [...document.querySelectorAll('.move-list button')]
      const target = buttons.find((button) => button.textContent.includes('移动目标'))
      if (!target) throw new Error('move target did not appear')
      target.click()
      await new Promise((resolve) => setTimeout(resolve, 450))
    `)
  }))
  assertTreeStable('move-note', summary)
  assertNoBanner('move-note', summary)

  await reveal(root)
  await placeFolder(root, 300)
  ;({ summary } = await measure('create-note-ui', 3200, async () => {
    await page(`
      // Shortcuts are ignored while a preceding menu/dialog still owns focus.
      if (document.activeElement instanceof HTMLElement) document.activeElement.blur()
      window.dispatchEvent(new KeyboardEvent('keydown', { key: 'n', code: 'KeyN', ctrlKey: true, bubbles: true, cancelable: true }))
      await new Promise((resolve) => setTimeout(resolve, 280))
    `)
    await page(`
      const deadline = performance.now() + 900
      while (!document.querySelector('.rename-input') && performance.now() < deadline) {
        await new Promise((resolve) => setTimeout(resolve, 50))
      }
      const input = document.querySelector('.rename-input')
      if (!input) throw new Error('create-note rename input did not open')
      const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set
      setter.call(input, '抖动_新建')
      input.dispatchEvent(new Event('input', { bubbles: true }))
      input.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true }))
      await new Promise((resolve) => setTimeout(resolve, 500))
    `)
  }))
  assertTreeStable('create-note-ui', summary)
  assertNoBanner('create-note-ui', summary)

  // ---------- bottom viewport changes ----------
  await scrollToBottom()
  ;({ summary } = await measure('bottom-copy-strip', 2200, async () => {
    await openMenuOnVisibleNote(true)
    await menuClick('复制')
  }))
  assertTreeStable('bottom-copy-strip', summary, { height: false })
  assertAnchorStable('bottom-copy-strip', summary)
  assertNoBanner('bottom-copy-strip', summary)
  ;({ summary } = await measure('bottom-copy-strip-clear', 1800, async () => {
    await page(`document.querySelector('.clip-cancel')?.click(); await new Promise((resolve) => setTimeout(resolve, 300))`)
  }))
  assertTreeStable('bottom-copy-strip-clear', summary, { height: false })
  assertAnchorStable('bottom-copy-strip-clear', summary)
  assertNoBanner('bottom-copy-strip-clear', summary)

  await scrollToBottom()
  ;({ summary } = await measure('bottom-multi-select', 2200, async () => { await ctrlClickVisible([-1, -2]) }))
  assertTreeStable('bottom-multi-select', summary, { height: false })
  assertAnchorStable('bottom-multi-select', summary)
  assertNoBanner('bottom-multi-select', summary)
  ;({ summary } = await measure('bottom-multi-select-clear', 1800, async () => {
    await page(`document.querySelector('.selection-clear')?.click(); await new Promise((resolve) => setTimeout(resolve, 300))`)
  }))
  assertTreeStable('bottom-multi-select-clear', summary, { height: false })
  assertAnchorStable('bottom-multi-select-clear', summary)
  assertNoBanner('bottom-multi-select-clear', summary)

  // ---------- structure-level expand / collapse ----------
  // Wait for the watcher/indexer to stop adding folders, otherwise a folder
  // that arrives between the two clicks flips `allCollapsed` and the button
  // would collapse again instead of expanding.
  let listSignature = ''
  for (let attempt = 0; attempt < 10; attempt += 1) {
    const current = await page(`JSON.stringify({ f: document.querySelectorAll('.tree-body .folder-row').length, t: document.querySelector('.side-total')?.textContent, b: document.querySelector('.side-expand-all')?.title })`)
    if (current === listSignature) break
    listSignature = current
    await sleep(500)
  }
  await page(`const s = document.querySelector('.tree-scroll'); s.scrollTop = 520; await new Promise((resolve) => setTimeout(resolve, 350))`)
  ;({ summary } = await measure('collapse-all', 1800, async () => {
    await page(`document.querySelector('.side-expand-all')?.click(); await new Promise((resolve) => setTimeout(resolve, 450))`)
  }))
  assertTreeStable('collapse-all', summary)
  check('collapse-all: settles at the top', summary.stEnd === 0, String(summary.stEnd))
  check('collapse-all: no repeated oscillation', summary.changes.length <= 3, `${summary.changes.length} states`)
  assertNoBanner('collapse-all', summary)
  const expandLabel = await page(`return document.querySelector('.side-expand-all')?.title || ''`)
  check('collapse-all: toggle now offers expand', expandLabel.includes('展开所有文件夹'), expandLabel)
  ;({ summary } = await measure('expand-all', 2200, async () => {
    await page(`document.querySelector('.side-expand-all')?.click(); await new Promise((resolve) => setTimeout(resolve, 550))`)
  }))
  assertTreeStable('expand-all', summary)
  check('expand-all: stays at the top', summary.stEnd === 0, String(summary.stEnd))
  check('expand-all: no repeated oscillation', summary.changes.length <= 4, `${summary.changes.length} states`)
  assertNoBanner('expand-all', summary)

  // ---------- continuous scroll to the bottom ----------
  // Precision-touchpad scrolling used to relocate the virtual window on every
  // 32px row, leaving the main thread behind the compositor and making the
  // list appear to shake or rebound near the end. Drive one continuous trusted
  // gesture past the bottom and assert the rows never move backwards, jump, or
  // leave the viewport uncovered while the window stays bucketed.
  const overscroll = await page(`
    const read = (sel) => {
      const el = sel === 'html' ? document.documentElement : document.querySelector(sel)
      return el ? getComputedStyle(el).overscrollBehavior : 'missing'
    }
    return {
      html: read('html'),
      body: read('body'),
      tree: read('.tree-scroll'),
      doc: read('.doc-scroll'),
      rail: read('.rail-body'),
    }
  `)
  check('continuous-scroll: tree overscroll rebound disabled', overscroll.tree === 'none', overscroll.tree)
  check(
    'continuous-scroll: document overscroll rebound disabled',
    overscroll.html === 'none' && overscroll.body === 'none',
    `html=${overscroll.html} body=${overscroll.body}`,
  )
  check(
    'continuous-scroll: note panes overscroll rebound disabled',
    overscroll.doc === 'none' && overscroll.rail === 'none',
    `doc=${overscroll.doc} rail=${overscroll.rail}`,
  )
  await page(`const s = document.querySelector('.tree-scroll'); s.scrollTop = 0; await new Promise((resolve) => setTimeout(resolve, 450))`)
  const scrollBox = await page(`
    const rect = document.querySelector('.tree-scroll').getBoundingClientRect()
    return { x: rect.left + rect.width / 2, y: rect.top + rect.height / 2 }
  `)
  await page(`
    const scroll = document.querySelector('.tree-scroll')
    const win = document.querySelector('.tree-window')
    const body = document.querySelector('.tree-body')
    const state = { frames: [], styleChanges: 0, on: true, t0: performance.now(), anchorKey: '' }
    const mo = new MutationObserver((list) => {
      for (const rec of list) if (rec.type === 'attributes' && rec.attributeName === 'style') state.styleChanges += 1
    })
    mo.observe(win, { attributes: true, attributeFilter: ['style'], childList: true, subtree: true })
    const tick = () => {
      if (!state.on) return
      const sr = scroll.getBoundingClientRect()
      const br = body.getBoundingClientRect()
      const rows = [...win.querySelectorAll('[data-key]')]
      let anchorEl = state.anchorKey ? win.querySelector('[data-key="' + CSS.escape(state.anchorKey) + '"]') : null
      if (!anchorEl && rows.length) {
        anchorEl = rows[0]
        state.anchorKey = rows[0].dataset.key || ''
      }
      let maxBottom = -Infinity
      let maxAlign = 0
      let maxGap = 0
      let prevBottom = null
      for (const el of rows) {
        const r = el.getBoundingClientRect()
        maxBottom = Math.max(maxBottom, r.bottom - sr.top)
        const rowH = r.height || 1
        const offset = r.top - br.top
        maxAlign = Math.max(maxAlign, Math.abs(offset / rowH - Math.round(offset / rowH)) * rowH)
        if (prevBottom !== null) maxGap = Math.max(maxGap, Math.abs(r.top - prevBottom))
        prevBottom = r.bottom
      }
      state.frames.push({
        st: scroll.scrollTop,
        sh: scroll.scrollHeight,
        n: rows.length,
        coverage: maxBottom - sr.height,
        align: maxAlign,
        gap: maxGap,
        key: anchorEl ? anchorEl.dataset.key || '' : '',
        top: anchorEl ? anchorEl.getBoundingClientRect().top : null,
      })
      requestAnimationFrame(tick)
    }
    requestAnimationFrame(tick)
    window.__ybSmoothScroll = { state, mo }
  `)
  const scrollDistance = Math.ceil(await page(`return document.querySelector('.tree-scroll').scrollHeight`)) + 1800
  await cdp.send('Input.synthesizeScrollGesture', {
    x: scrollBox.x,
    y: scrollBox.y,
    yDistance: -scrollDistance,
    speed: 3200,
    gestureSourceType: 'default',
  })
  await sleep(700)
  const smooth = await page(`
    const { state, mo } = window.__ybSmoothScroll
    state.on = false
    mo.disconnect()
    delete window.__ybSmoothScroll
    const frames = state.frames
    const last = frames[frames.length - 1]
    const max = Math.max(...frames.map((f) => f.sh)) - document.querySelector('.tree-scroll').clientHeight
    const rowH = parseFloat(getComputedStyle(document.querySelector('.tree-scroll')).getPropertyValue('--sb-row')) ||
      document.querySelector('.tree-window [data-key]')?.getBoundingClientRect().height || 32
    let backward = 0
    let maxBack = 0
    let jumps = 0
    let maxJump = 0
    for (let i = 1; i < frames.length; i += 1) {
      const delta = frames[i].st - frames[i - 1].st
      if (delta < -0.01) {
        backward += 1
        maxBack = Math.min(maxBack, delta)
      }
      if (frames[i].key && frames[i].key === frames[i - 1].key && frames[i].top !== null && frames[i - 1].top !== null) {
        const err = Math.abs((frames[i].top - frames[i - 1].top) + delta)
        if (err > 0.75) {
          jumps += 1
          maxJump = Math.max(maxJump, err)
        }
      }
    }
    if (frames.length < 20) throw new Error('continuous scroll gesture produced too few frames: ' + frames.length)
    return {
      frames: frames.length,
      styleChanges: state.styleChanges,
      styleBudget: Math.max(4, Math.ceil(max / (rowH * 4)) + 2),
      stStart: frames[0].st,
      stEnd: last.st,
      max: Math.round(max),
      endAtBottom: Math.abs(last.st - max) <= 1,
      backward,
      maxBack: Math.round(maxBack * 10) / 10,
      jumps,
      maxJump: Math.round(maxJump * 10) / 10,
      heightStates: new Set(frames.map((f) => Math.round(f.sh))).size,
      alignMax: Math.round(Math.max(...frames.map((f) => f.align)) * 100) / 100,
      gapMax: Math.round(Math.max(...frames.map((f) => f.gap)) * 100) / 100,
      minCoverage: Math.round(Math.min(...frames.map((f) => f.coverage)) * 10) / 10,
      bottomGap: Math.round(Math.abs(last.coverage) * 10) / 10,
      minRows: Math.min(...frames.map((f) => f.n)),
    }
  `)
  check('continuous-scroll: reaches the bottom', smooth.endAtBottom, `${Math.round(smooth.stStart)} -> ${Math.round(smooth.stEnd)} / ${smooth.max}`)
  check('continuous-scroll: no backward frames', smooth.backward === 0, `${smooth.backward} frames, max ${smooth.maxBack}px`)
  check('continuous-scroll: rows never jump', smooth.jumps === 0, `${smooth.jumps} frames, max ${smooth.maxJump}px`)
  check('continuous-scroll: scroll height stays fixed', smooth.heightStates === 1, `${smooth.heightStates} heights`)
  check('continuous-scroll: rows stay aligned and contiguous', smooth.alignMax <= 0.75 && smooth.gapMax <= 0.75, `align=${smooth.alignMax} gap=${smooth.gapMax}`)
  check('continuous-scroll: mounted rows cover the viewport', smooth.minCoverage >= -12, `${smooth.minCoverage}px (${smooth.minRows} rows min)`)
  check('continuous-scroll: last row reaches the bottom', smooth.bottomGap <= 24, `${smooth.bottomGap}px gap`)
  check('continuous-scroll: virtual window advances in buckets', smooth.styleChanges <= smooth.styleBudget, `${smooth.styleChanges} updates / budget ${smooth.styleBudget} over ${smooth.frames} frames`)
} finally {
  // Restore the sidebar to its default mode so a later manual run starts clean.
  await page(`
    const input = document.querySelector('.side-filter')
    if (input && input.value) {
      const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set
      setter.call(input, '')
      input.dispatchEvent(new Event('input', { bubbles: true }))
    }
    document.querySelector('.clip-cancel')?.click()
    document.querySelector('.selection-clear')?.click()
    document.querySelector('.confirm .cancel')?.click()
    await new Promise((resolve) => setTimeout(resolve, 300))
  `).catch(() => {})

  if (!keep) {
    fs.rmSync(path.join(vaultPath, root), { recursive: true, force: true })
    if (fs.existsSync(trashPath)) {
      for (const name of fs.readdirSync(trashPath)) {
        if (trashBefore.has(name)) continue
        const candidate = path.resolve(trashPath, name)
        if (candidate.startsWith(vaultPath + path.sep)) {
          fs.rmSync(candidate, { recursive: true, force: true })
        }
      }
    }
    await refreshList(700).catch(() => {})
  }

  // Restore the folder state this run inherited and make the persisted value
  // take effect for the next manual/session run.
  await page(
    collapsedBefore === null
      ? `localStorage.removeItem('yebian.sidebar.collapsed')`
      : `localStorage.setItem('yebian.sidebar.collapsed', ${JSON.stringify(collapsedBefore)})`,
  ).catch(() => {})
  await page(
    sidebarWidthBefore === null
      ? `localStorage.removeItem('yebian.shell.sidebar.width')`
      : `localStorage.setItem('yebian.shell.sidebar.width', ${JSON.stringify(sidebarWidthBefore)})`,
  ).catch(() => {})
  await page(`location.reload()`).catch(() => {})
  await sleep(1200)
}

const passed = checks.filter((item) => item.ok).length
console.log(`\n${failed ? 'FAILED' : 'OK'}  ${passed}/${checks.length} checks`)
if (failed) process.exitCode = 1
cdp.close()
