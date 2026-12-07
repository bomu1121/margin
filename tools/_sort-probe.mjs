import { connectCdp } from './lib/cdp.mjs'
const cdp = await connectCdp(9222)
await cdp.send('Emulation.setDeviceMetricsOverride', { width: 1440, height: 900, deviceScaleFactor: 1, mobile: false })
const sleep = (ms) => new Promise((r) => setTimeout(r, ms))
const page = (code) => cdp.evaluate(`(async () => { ${code} })()`)
console.log(await page(`typeof window.__TAURI_INTERNALS__`))
const before = await page(`
  const scroll = document.querySelector('.tree-scroll')
  const sr = scroll.getBoundingClientRect()
  const rows = [...document.querySelectorAll('.tree-body .note-row[data-key], .up-view .note-row[data-key]')]
    .map((row) => ({ key: row.dataset.key, text: row.textContent.replace(/\\s+/g, ' ').trim(), top: Math.round(row.getBoundingClientRect().top * 10) / 10, bottom: row.getBoundingClientRect().bottom }))
    .filter((row) => row.bottom > sr.top + 1 && row.top < sr.bottom - 1)
  window.__ybAnchorDebug = true
  window.__ybAnchorLog = []
  return { scrollTop: Math.round(scroll.scrollTop), rows: rows.slice(0, 5), sort: document.querySelector('.side-sort-wrap .side-utility-btn')?.textContent.trim() }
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
    rows: [...document.querySelectorAll('.tree-body .note-row[data-key], .up-view .note-row[data-key]')]
      .filter((row) => { const r = row.getBoundingClientRect(); return r.bottom > sr.top + 1 && r.top < sr.bottom - 1 })
      .slice(0, 5)
      .map((row) => ({ key: row.dataset.key, text: row.textContent.replace(/\\s+/g, ' ').trim(), top: Math.round(row.getBoundingClientRect().top * 10) / 10 })),
    log: window.__ybAnchorLog,
  }
`)
console.log('after', JSON.stringify(after, null, 2))
// restore time sort
await page(`
  document.querySelector('.side-sort-wrap .side-utility-btn')?.click()
  await new Promise((resolve) => setTimeout(resolve, 150))
  const button = [...document.querySelectorAll('.side-sort-pop button')].find((item) => item.textContent.includes('最近更新'))
  if (button) button.click()
  await new Promise((resolve) => setTimeout(resolve, 800))
`)
cdp.close()
process.exit(0)
