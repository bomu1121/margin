import { spawn } from 'node:child_process'
import { mkdtempSync, rmSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'

const chrome = 'C:/Program Files/Google/Chrome/Application/chrome.exe'
const profile = mkdtempSync(join(tmpdir(), 'yb-inspect-'))
const port = 9340
const urls = [
  ['quartz', 'https://quartz.jzhao.xyz/'],
  ['linear', 'https://linear.app/docs/creating-issues'],
  ['stripe', 'https://docs.stripe.com/payments/checkout'],
]
const child = spawn(chrome, [
  '--headless=new', '--disable-gpu', '--no-first-run',
  '--user-agent=Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36',
  `--remote-debugging-port=${port}`, `--user-data-dir=${profile}`, '--window-size=1440,960', 'about:blank',
], { stdio: 'ignore', windowsHide: true })
const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms))
async function waitForCdp() {
  for (let i = 0; i < 80; i += 1) {
    try { const r = await fetch(`http://127.0.0.1:${port}/json/version`); if (r.ok) return r.json() } catch {}
    await sleep(100)
  }
  throw new Error('CDP start failed')
}
async function connect(wsUrl) {
  const ws = new WebSocket(wsUrl)
  await new Promise((resolve, reject) => { ws.addEventListener('open', resolve, { once: true }); ws.addEventListener('error', reject, { once: true }) })
  let id = 0
  const pending = new Map()
  ws.addEventListener('message', (event) => { const m = JSON.parse(String(event.data)); const p = pending.get(m.id); if (!p) return; pending.delete(m.id); m.error ? p.reject(new Error(JSON.stringify(m.error))) : p.resolve(m.result) })
  const send = (method, params = {}, sessionId) => new Promise((resolve, reject) => { const next = ++id; pending.set(next, { resolve, reject }); ws.send(JSON.stringify(sessionId ? { id: next, method, params, sessionId } : { id: next, method, params })) })
  return { ws, send }
}
try {
  const version = await waitForCdp()
  const { ws, send } = await connect(version.webSocketDebuggerUrl)
  for (const [name, url] of urls) {
    const { targetId } = await send('Target.createTarget', { url: 'about:blank' })
    const { sessionId } = await send('Target.attachToTarget', { targetId, flatten: true })
    const sendSession = (method, params = {}) => send(method, params, sessionId)
    const evaluate = async (expression) => {
      const result = await sendSession('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true })
      if (result.exceptionDetails) throw new Error(JSON.stringify(result.exceptionDetails))
      return result.result.value
    }
    await sendSession('Page.enable')
    await sendSession('Runtime.enable')
    await sendSession('Emulation.setDeviceMetricsOverride', { width: 1440, height: 960, deviceScaleFactor: 1, mobile: false })
    await sendSession('Page.navigate', { url })
    await sleep(4000)
    const data = await evaluate(`(() => {
      const info = (el) => {
        if (!el) return null
        const s = getComputedStyle(el)
        const r = el.getBoundingClientRect()
        return { tag: el.tagName.toLowerCase(), cls: String(el.className).slice(0, 60), font: s.fontFamily.slice(0, 80), size: s.fontSize, weight: s.fontWeight, lh: s.lineHeight, color: s.color, bg: s.backgroundColor, maxW: s.maxWidth, w: Math.round(r.width), h: Math.round(r.height), pad: s.padding, margin: s.margin, radius: s.borderRadius, border: s.borderTopWidth + ' ' + s.borderTopColor }
      }
      const main = document.querySelector('article, main, [class*="markdown-preview-view"], [class*="doc-content"], [class*="article"]') || document.body
      const candidates = Array.from(document.querySelectorAll('h1, h2, p')).filter((el) => main.contains(el) && el.getClientRects().length)
      const widths = Array.from(document.querySelectorAll('main, article, [class*="content"], [class*="article"], [class*="doc"]')).filter((el) => el.getClientRects().length).slice(0, 12).map((el) => { const r = el.getBoundingClientRect(); return { cls: String(el.className).slice(0, 50), tag: el.tagName.toLowerCase(), w: Math.round(r.width), maxW: getComputedStyle(el).maxWidth } })
      const side = Array.from(document.querySelectorAll('aside, nav')).filter((el) => el.getClientRects().length).slice(0, 6).map((el) => { const r = el.getBoundingClientRect(); return { tag: el.tagName.toLowerCase(), cls: String(el.className).slice(0, 50), w: Math.round(r.width), h: Math.round(r.height), bg: getComputedStyle(el).backgroundColor } })
      const blocks = Array.from(document.querySelectorAll('pre, blockquote, table, [class*="callout"], [class*="note"], [class*="card"]')).filter((el) => main.contains(el) && el.getClientRects().length).slice(0, 6).map((el) => { const s = getComputedStyle(el); const r = el.getBoundingClientRect(); return { tag: el.tagName.toLowerCase(), cls: String(el.className).slice(0, 50), w: Math.round(r.width), bg: s.backgroundColor, border: s.borderTopWidth + ' ' + s.borderTopColor, radius: s.borderRadius, pad: s.padding, font: s.fontFamily.slice(0, 50), size: s.fontSize } })
      return {
        title: document.title,
        body: info(document.body),
        main: info(main),
        h1: info(document.querySelector('h1')),
        h2: info(document.querySelector('h2')),
        p: info(candidates.find((el) => el.tagName === 'P')),
        widths,
        side,
        blocks,
      }
    })()`)
    console.log('\n=== ' + name + ' ===')
    console.log(JSON.stringify(data, null, 2))
    await send('Target.closeTarget', { targetId })
  }
  ws.close()
} finally {
  child.kill()
  await sleep(200)
  try { rmSync(profile, { recursive: true, force: true }) } catch {}
}
