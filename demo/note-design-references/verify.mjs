import { spawn } from 'node:child_process'
import { mkdtempSync, rmSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { pathToFileURL } from 'node:url'

const chrome = 'C:/Program Files/Google/Chrome/Application/chrome.exe'
const profile = mkdtempSync(join(tmpdir(), 'yb-refs-verify-'))
const port = 9339
const url = pathToFileURL(join(process.cwd(), 'demo/note-design-references/index.html')).href
const child = spawn(chrome, [
  '--headless=new', '--disable-gpu', '--hide-scrollbars', '--no-first-run',
  `--remote-debugging-port=${port}`, `--user-data-dir=${profile}`, '--window-size=1440,900', 'about:blank',
], { stdio: 'ignore', windowsHide: true })
const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms))

async function waitForCdp() {
  for (let i = 0; i < 60; i += 1) {
    try {
      const response = await fetch(`http://127.0.0.1:${port}/json/version`)
      if (response.ok) return response.json()
    } catch {}
    await sleep(100)
  }
  throw new Error('Chrome CDP did not start')
}
async function connect(wsUrl) {
  const ws = new WebSocket(wsUrl)
  await new Promise((resolve, reject) => {
    ws.addEventListener('open', resolve, { once: true })
    ws.addEventListener('error', reject, { once: true })
  })
  let id = 0
  const pending = new Map()
  ws.addEventListener('message', (event) => {
    const message = JSON.parse(String(event.data))
    const entry = pending.get(message.id)
    if (!entry) return
    pending.delete(message.id)
    if (message.error) entry.reject(new Error(JSON.stringify(message.error)))
    else entry.resolve(message.result)
  })
  const send = (method, params = {}, sessionId) => new Promise((resolve, reject) => {
    const next = ++id
    pending.set(next, { resolve, reject })
    ws.send(JSON.stringify(sessionId ? { id: next, method, params, sessionId } : { id: next, method, params }))
  })
  return { ws, send }
}
try {
  const version = await waitForCdp()
  const { ws, send } = await connect(version.webSocketDebuggerUrl)
  const { targetId } = await send('Target.createTarget', { url })
  const { sessionId } = await send('Target.attachToTarget', { targetId, flatten: true })
  const sendSession = (method, params = {}) => send(method, params, sessionId)
  const evaluate = async (expression) => {
    const result = await sendSession('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true })
    if (result.exceptionDetails) throw new Error(JSON.stringify(result.exceptionDetails))
    return result.result.value
  }
  await sendSession('Page.enable')
  await sendSession('Runtime.enable')
  await sendSession('Page.navigate', { url })
  await sleep(1200)
  for (const viewport of [{ width: 1440, height: 900, name: 'desktop' }, { width: 390, height: 844, name: 'mobile' }]) {
    await sendSession('Emulation.setDeviceMetricsOverride', {
      width: viewport.width, height: viewport.height, deviceScaleFactor: 1, mobile: viewport.width < 600,
    })
    const metrics = await evaluate(`(async () => {
      const imgs = Array.from(document.querySelectorAll('.card .shot'))
      imgs.forEach((img) => { img.loading = 'eager' })
      await new Promise((resolve) => setTimeout(resolve, 900))
      return {
        cards: document.querySelectorAll('.card').length,
        loadedImages: imgs.filter((img) => img.naturalWidth > 0).length,
        overflowX: document.documentElement.scrollWidth - document.documentElement.clientWidth,
        filters: document.querySelectorAll('#filters button').length,
      }
    })()`)
    console.log(viewport.name, JSON.stringify(metrics))
  }
  await sendSession('Emulation.clearDeviceMetricsOverride')
  const interactions = await evaluate(`(async () => {
    document.querySelector('.card .pick').click()
    const pickedAfterOne = document.querySelectorAll('.pick-chip').length
    document.querySelector('.card .shot').click()
    const modalOpen = !document.getElementById('modal').hidden
    await new Promise((resolve) => setTimeout(resolve, 250))
    const modalImgOk = document.getElementById('modalImg').naturalWidth > 0
    document.getElementById('modalClose').click()
    const filterButtons = Array.from(document.querySelectorAll('#filters button'))
    filterButtons.find((b) => b.textContent === '个人与长文').click()
    const filtered = document.querySelectorAll('.card').length
    return { pickedAfterOne, modalOpen, modalImgOk, filtered, filterActive: document.querySelector('#filters button.is-active')?.textContent }
  })()`)
  console.log('interactions', JSON.stringify(interactions))
  ws.close()
} finally {
  child.kill()
  await sleep(200)
  try { rmSync(profile, { recursive: true, force: true }) } catch {}
}
