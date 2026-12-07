import fs from 'node:fs'
import path from 'node:path'
import { connectCdp } from './lib/cdp.mjs'

const cdp = await connectCdp(9222)
await cdp.send('Emulation.setDeviceMetricsOverride', { width: 1440, height: 900, deviceScaleFactor: 1, mobile: false })
const sleep = (ms) => new Promise((r) => setTimeout(r, ms))
const vault = await cdp.evaluate(`document.querySelector('.side-sync-state')?.title || ''`)
const vaultPath = path.resolve(vault)
const stamp = new Date().toISOString().replace(/[-:T]/g, '').slice(0, 14)
const name = `_批量探针-${stamp}`
const root = `开发测试/${name}`
const invoke = (command, args = {}) => cdp.evaluate(`window.__TAURI_INTERNALS__.invoke(${JSON.stringify(command)}, ${JSON.stringify(args)})`)
const page = (code) => cdp.evaluate(`(async () => { ${code} })()`)

try {
  await invoke('create_folder', { parent: '开发测试', name })
  for (const letter of ['A', 'B', 'C', 'D', 'E', 'F', 'I', 'J']) {
    await invoke('create_note', { parent: root, title: `抖动_${letter}` })
  }
  for (let i = 1; i <= 12; i += 1) {
    const tail = `抖动_T${String(i).padStart(2, '0')}`
    fs.writeFileSync(path.join(vaultPath, `${root}/${tail}.md`), `---\n标题: ${tail}\n创建日期: 2000-01-01\n---\n\n# ${tail}\n`, 'utf8')
  }
  await page(`document.querySelector('button[title="刷新笔记库"]')?.click(); await new Promise((r) => setTimeout(r, 1600))`)
  await page(`window.dispatchEvent(new CustomEvent('yb-reveal-folder', { detail: ${JSON.stringify(root)} })); await new Promise((r) => setTimeout(r, 800))`)
  const before = await page(`
    const scroll = document.querySelector('.tree-scroll')
    const activeKey = document.querySelector('.tree-body .note-row.is-active')?.dataset.key || ''
    const startRow = [...document.querySelectorAll('.tree-body .note-row[data-key]')]
      .filter((row) => row.dataset.key !== activeKey)
      .sort((a, b) => a.getBoundingClientRect().top - b.getBoundingClientRect().top)
      .find((row) => row.getBoundingClientRect().bottom > scroll.getBoundingClientRect().top + 1)
    if (!startRow) throw new Error('no note row to align')
    scroll.scrollTop = Math.max(0, scroll.scrollTop + startRow.getBoundingClientRect().top - scroll.getBoundingClientRect().top)
    await new Promise((resolve) => setTimeout(resolve, 400))
    const sr = scroll.getBoundingClientRect()
    const rows = [...document.querySelectorAll('.tree-body .note-row[data-key]')]
      .filter((row) => { const r = row.getBoundingClientRect(); return r.top > sr.top + 1 && r.bottom < sr.bottom - 1 })
      .filter((row) => !row.classList.contains('is-active'))
      .sort((a, b) => a.getBoundingClientRect().top - b.getBoundingClientRect().top)
    if (rows.length < 3) throw new Error('need three visible rows')
    for (const row of [rows[0], rows[1]]) row.dispatchEvent(new MouseEvent('click', { bubbles: true, ctrlKey: true }))
    await new Promise((resolve) => setTimeout(resolve, 450))
    window.__ybAnchorDebug = true
    window.__ybAnchorLog = []
    return {
      activeKey,
      selected: [rows[0].dataset.key, rows[1].dataset.key],
      survivorKey: rows[2].dataset.key,
      survivorTop: Math.round(rows[2].getBoundingClientRect().top),
      selectionBar: Boolean(document.querySelector('.selection-bar')),
      names: rows.slice(0, 4).map((row) => row.textContent.replace(/\\s+/g, ' ').trim()),
    }
  `)
  console.log('before', JSON.stringify(before, null, 2))
  await page(`
    const button = document.querySelector('.selection-bar button.danger')
    if (!button) throw new Error('selection delete missing')
    button.click()
    await new Promise((resolve) => setTimeout(resolve, 300))
    const confirm = document.querySelector('.confirm-actions button.danger')
    if (!confirm) throw new Error('confirm missing')
    confirm.click()
    await new Promise((resolve) => setTimeout(resolve, 2600))
  `)
  const after = await page(`
    const row = document.querySelector('.tree-body [data-key="' + CSS.escape(${JSON.stringify(before.survivorKey)}) + '"]')
    return {
      survivorTop: row ? Math.round(row.getBoundingClientRect().top) : null,
      scrollTop: Math.round(document.querySelector('.tree-scroll').scrollTop),
      selectionBar: Boolean(document.querySelector('.selection-bar')),
      log: window.__ybAnchorLog || [],
    }
  `)
  console.log('after', JSON.stringify(after, null, 2))
} finally {
  fs.rmSync(path.join(vaultPath, root), { recursive: true, force: true })
  await page(`document.querySelector('button[title="刷新笔记库"]')?.click(); await new Promise((r) => setTimeout(r, 700))`).catch(() => {})
  cdp.close()
  process.exit(0)
}
