import fs from 'node:fs'
import { connectCdp } from './lib/cdp.mjs'

const cdp = await connectCdp(9222)
const sleep = (ms) => new Promise((r) => setTimeout(r, ms))
const shot = async (file) => {
  const { data } = await cdp.send('Page.captureScreenshot', { format: 'png', captureBeyondViewport: false })
  fs.writeFileSync(file, Buffer.from(data, 'base64'))
}
const page = (code) => cdp.evaluate(`(async () => { ${code} })()`)

await cdp.send('Page.enable')
await cdp.send('Emulation.setDeviceMetricsOverride', { width: 1040, height: 760, deviceScaleFactor: 1, mobile: false })
await page(`location.hash = '#/note'; await new Promise((r) => setTimeout(r, 900))`)
const light = await page(`
  const bar = document.querySelector('.side-statusbar')
  const meta = document.querySelector('.side-status-meta')
  const tree = document.querySelector('.tree-scroll')
  const side = document.querySelector('.side-nav')
  return {
    viewport: [innerWidth, innerHeight],
    sidebar: Math.round(side.getBoundingClientRect().width),
    tree: [Math.round(tree.getBoundingClientRect().top), Math.round(tree.getBoundingClientRect().height)],
    footer: [bar.clientWidth, bar.scrollWidth, meta.clientWidth, meta.scrollWidth],
    footerText: meta.textContent.trim(),
    mode: document.documentElement.dataset.mode,
  }
`)
console.log('light-1040', JSON.stringify(light))
await shot('shots/p376-sidebar-1040-light.png')

const overflow = await page(`
  const bar = document.querySelector('.side-statusbar')
  const meta = document.querySelector('.side-status-meta')
  const before = { text: meta.textContent, cls: bar.className }
  bar.classList.add('is-indexing')
  meta.textContent = '正在整理笔记库… 12,345 / 99,999 · 100%'
  await new Promise((resolve) => setTimeout(resolve, 120))
  const cs = getComputedStyle(meta)
  const result = {
    barClient: bar.clientWidth,
    barScroll: bar.scrollWidth,
    metaClient: meta.clientWidth,
    metaScroll: meta.scrollWidth,
    overflowX: cs.overflowX,
    textOverflow: cs.textOverflow,
    whiteSpace: cs.whiteSpace,
    bodyScroll: document.documentElement.scrollWidth,
    docClient: document.documentElement.clientWidth,
  }
  bar.className = before.cls
  meta.textContent = before.text
  return result
`)
console.log('overflow-long-status', JSON.stringify(overflow))

await page(`document.documentElement.dataset.mode = 'dark'; await new Promise((r) => setTimeout(r, 350))`)
const dark = await page(`
  const bar = document.querySelector('.side-statusbar')
  const side = document.querySelector('.side-nav')
  return {
    mode: document.documentElement.dataset.mode,
    sidebarBg: getComputedStyle(side).backgroundColor,
    barBg: getComputedStyle(bar).backgroundColor,
    ink: getComputedStyle(document.body).color,
  }
`)
console.log('dark-1040', JSON.stringify(dark))
await shot('shots/p376-sidebar-1040-dark.png')

await page(`document.documentElement.dataset.mode = 'light'; await new Promise((r) => setTimeout(r, 250))`)
await cdp.send('Emulation.setDeviceMetricsOverride', { width: 1440, height: 900, deviceScaleFactor: 1, mobile: false })
await page(`await new Promise((r) => setTimeout(r, 450))`)
await shot('shots/p376-sidebar-1440-light.png')
console.log('shots written')
await cdp.send('Emulation.clearDeviceMetricsOverride')
cdp.close()
process.exit(0)
