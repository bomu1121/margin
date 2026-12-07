import fs from 'node:fs'
import path from 'node:path'
import { connectCdp } from './lib/cdp.mjs'

const cdp = await connectCdp(9222)
await cdp.send('Emulation.setDeviceMetricsOverride', { width: 1440, height: 900, deviceScaleFactor: 1, mobile: false })
const sleep = (ms) => new Promise((r) => setTimeout(r, ms))
const vault = await cdp.evaluate(`document.querySelector('.side-sync-state')?.title || ''`)
const vaultPath = path.resolve(vault)
const stamp = new Date().toISOString().replace(/[-:T]/g, '').slice(0, 14)
const name = `_重排探针-${stamp}`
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
  const before = await page(`
    const scroll = document.querySelector('.tree-scroll')
    const row = [...document.querySelectorAll('.tree-body [data-key]')].find((item) => item.textContent.includes('抖动_D'))
    if (!row) throw new Error('D missing')
    const sr = scroll.getBoundingClientRect()
    scroll.scrollTop = Math.max(0, scroll.scrollTop + row.getBoundingClientRect().top - sr.top - 160)
    await new Promise((resolve) => setTimeout(resolve, 400))
    window.__ybAnchorDebug = true
    window.__ybAnchorLog = []
    return {
      key: row.dataset.key,
      top: Math.round(row.getBoundingClientRect().top),
      scrollTop: Math.round(scroll.scrollTop),
      sh: Math.round(scroll.scrollHeight),
      ch: scroll.clientHeight,
    }
  `)
  console.log('before', JSON.stringify(before, null, 2))
  const file = path.join(vaultPath, `${root}/抖动_F.md`)
  const text = fs.readFileSync(file, 'utf8')
  fs.writeFileSync(file, text.replace(/^创建日期:.*$/m, '创建日期: 2030-01-01'), 'utf8')
  await sleep(5000)
  const after = await page(`
    const scroll = document.querySelector('.tree-scroll')
    const row = document.querySelector('.tree-body [data-key="' + CSS.escape(${JSON.stringify(before.key)}) + '"]')
    return {
      top: row ? Math.round(row.getBoundingClientRect().top) : null,
      scrollTop: Math.round(scroll.scrollTop),
      sh: Math.round(scroll.scrollHeight),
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
