// Capture the cold first-paint timeline for one workbench route.
// usage: node tools/probe-first-paint.mjs /common
import fs from 'node:fs'
import path from 'node:path'

const route = process.argv[2] || '/common'
const port = process.env.CDP_PORT || '9222'
const outDir = path.resolve('shots/first-paint')
fs.mkdirSync(outDir, { recursive: true })

const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms))
const targets = await (await fetch(`http://127.0.0.1:${port}/json/list`)).json()
const page = targets.find((item) => item.type === 'page' && item.url.includes('localhost:1420'))
if (!page) throw new Error('main page target not found')
const ws = new WebSocket(page.webSocketDebuggerUrl)
await new Promise((resolve, reject) => {
  ws.addEventListener('open', resolve, { once: true })
  ws.addEventListener('error', reject, { once: true })
})

let nextId = 0
const pending = new Map()
const listeners = new Set()
ws.addEventListener('message', (event) => {
  const message = JSON.parse(String(event.data))
  if (message.id) {
    const entry = pending.get(message.id)
    if (!entry) return
    pending.delete(message.id)
    if (message.error) entry.reject(new Error(JSON.stringify(message.error)))
    else entry.resolve(message.result)
    return
  }
  for (const listener of listeners) listener(message)
})

function send(method, params = {}) {
  const id = ++nextId
  ws.send(JSON.stringify({ id, method, params }))
  return new Promise((resolve, reject) => pending.set(id, { resolve, reject }))
}

async function evaluate(expression) {
  const result = await send('Runtime.evaluate', {
    expression,
    awaitPromise: true,
    returnByValue: true,
  })
  if (result.exceptionDetails) throw new Error(JSON.stringify(result.exceptionDetails))
  return result.result?.value
}

async function shot(name) {
  const result = await send('Page.captureScreenshot', { format: 'png' })
  const target = path.join(outDir, name)
  fs.writeFileSync(target, Buffer.from(result.data, 'base64'))
}

await send('Page.enable')
await send('Runtime.enable')
await evaluate(`location.hash = '#/note'; 'ok'`)
await sleep(500)
await send('Page.reload', { ignoreCache: false })
await sleep(1400)

const timeline = evaluate(`
  (() => new Promise((resolve) => {
    const frames = []
    const start = performance.now()
    const tick = () => {
      const boot = document.querySelector('.commonpages-boot.is-overlay, .gitpane-boot.is-overlay, .weekpane-boot.is-overlay, .resourcepane-boot.is-overlay')
      frames.push({
        t: Math.round(performance.now() - start),
        boot: Boolean(boot),
        iframe: Boolean(document.querySelector('.plugin-panel-iframe')),
        bootName: boot ? boot.className : '',
      })
      if (performance.now() - start < 2600) requestAnimationFrame(tick)
      else resolve(frames)
    }
    location.hash = '#${route}'
    requestAnimationFrame(tick)
  }))()
`)

const shotStart = performance.now()
for (const delay of [0, 60, 120, 200, 320, 500, 800, 1400, 2400]) {
  await sleep(Math.max(0, delay - (performance.now() - shotStart)))
  await shot(`${route.replaceAll('/', '_') || 'root'}-${String(delay).padStart(4, '0')}.png`)
}

const frames = await timeline
let firstVisible = frames.find((frame) => frame.boot && frame.iframe)
let lastBoot = [...frames].reverse().find((frame) => frame.boot)
console.log(JSON.stringify({
  route,
  totalFrames: frames.length,
  firstVisibleAt: firstVisible?.t ?? null,
  lastBootAt: lastBoot?.t ?? null,
  gaps: frames.filter((frame, index) => index > 0 && frame.boot !== frames[index - 1].boot).map((frame) => ({ t: frame.t, boot: frame.boot })),
}, null, 2))
ws.close()
