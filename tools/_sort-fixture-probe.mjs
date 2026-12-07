import fs from 'node:fs'
import path from 'node:path'
import { connectCdp } from './lib/cdp.mjs'

const cdp = await connectCdp(9222)
await cdp.send('Emulation.setDeviceMetricsOverride', { width: 1440, height: 900, deviceScaleFactor: 1, mobile: false })
const sleep = (ms) => new Promise((r) => setTimeout(r, ms))
const vault = await cdp.evaluate(`document.querySelector('.side-sync-state')?.title || ''`)
const vaultPath = path.resolve(vault)
const stamp = new Date().toISOString().replace(/[-:T]/g, '').slice(0, 14)
const name = `_排序探针-${stamp}`
const root = `开发测试/${name}`
const invoke = (command, args = {}) => cdp.evaluate(`window.__TAURI_INTERNALS__.invoke(${JSON.stringify(command)}, ${JSON.stringify(args)})`)
const page = (code) => cdp.evaluate(`(async () => { ${code} })()`)

try {
  await invoke('create_folder', { parent: '开发测试', name })
  for (const letter of ['A', 'B', 'C', 'D', 'E', 'F']) {
    await invoke('create_note', { parent: root, title: `抖动_${letter}` })
  }
  for (let i = 1; i <= 24; i += 1) {
    const tail = `抖动_Z${String(i).padStart(2, '0')}`
    fs.writeFileSync(path.join(vaultPath, `${root}/${tail}.md`), `---\n标题: ${tail}\n创建日期: 2000-01-01\n---\n\n# ${tail}\n`, 'utf8')
  }
  await page(`document.querySelector('button[title="刷新笔记库"]')?.click(); await new Promise((r) => setTimeout(r, 1600))`)
  await page(`window.dispatchEvent(new CustomEvent('yb-reveal-folder', { detail: ${JSON.stringify(root)} })); await new Promise((r) => setTimeout(r, 800))`)
  await page(`
    const row = [...document.querySelectorAll('.tree-body [data-key]')].find((item) => item.textContent.includes('抖动_B'))
    if (!row) throw new Error('B missing')
    row.scrollIntoView({ block: 'center' })
    await new Promise((resolve) => setTimeout(resolve, 300))
    window.__ybAnchorDebug = true
    window.__ybAnchorLog = []
  `)
  const before = await page(`
    const scroll = document.querySelector('.tree-scroll')
    const sr = scroll.getBoundingClientRect()
    const rows = [...document.querySelectorAll('.tree-body .note-row[data-key]')]
      .map((row) => ({ key: row.dataset.key, text: row.textContent.replace(/\\s+/g, ' ').trim(), top: Math.round(row.getBoundingClientRect().top * 10) / 10, bottom: row.getBoundingClientRect().bottom }))
      .filter((row) => row.bottom > sr.top + 1 && row.top < sr.bottom - 1)
    return { scrollTop: Math.round(scroll.scrollTop), rows: rows.slice(0, 6) }
  `)
  console.log('before', JSON.stringify(before, null, 2))
  await page(`
    document.querySelector('.side-sort-wrap .side-utility-btn')?.click()
    await new Promise((resolve) => setTimeout(resolve, 150))
    const button = [...document.querySelectorAll('.side-sort-pop button')].find((item) => item.textContent.includes('名称 A → Z'))
    if (!button) throw new Error('sort option missing')
    button.click()
    await new Promise((resolve) => setTimeout(resolve, 1200))
  `)
  const after = await page(`
    const scroll = document.querySelector('.tree-scroll')
    const sr = scroll.getBoundingClientRect()
    return {
      scrollTop: Math.round(scroll.scrollTop),
      rows: [...document.querySelectorAll('.tree-body .note-row[data-key]')]
        .filter((row) => { const r = row.getBoundingClientRect(); return r.bottom > sr.top + 1 && r.top < sr.bottom - 1 })
        .slice(0, 6)
        .map((row) => ({ key: row.dataset.key, text: row.textContent.replace(/\\s+/g, ' ').trim(), top: Math.round(row.getBoundingClientRect().top * 10) / 10 })),
      log: window.__ybAnchorLog,
    }
  `)
  console.log('after', JSON.stringify(after, null, 2))
} finally {
  fs.rmSync(path.join(vaultPath, root), { recursive: true, force: true })
  await page(`document.querySelector('button[title="刷新笔记库"]')?.click(); await new Promise((r) => setTimeout(r, 700))`).catch(() => {})
  cdp.close()
  process.exit(0)
}
