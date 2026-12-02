// Measures and screenshots the inline relation map in the note page margin.
// usage: node --no-warnings tools/audit-relation-map.mjs <label>
//
// Prereq: `npm run tauri dev` with
//   WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=9222
// and a note open in the app.
//
// Writes shots/relation-<label>-{light,dark,rail}.png and
// docs/relation-map-audit-<label>.json.

import fs from 'node:fs'
import path from 'node:path'

const label = process.argv[2] || 'current'
const viewportWidth = Number(process.argv[3]) || 0
const viewportHeight = Number(process.argv[4]) || 0
const shotsDir = path.resolve('shots')
const docsDir = path.resolve('docs')
fs.mkdirSync(shotsDir, { recursive: true })
fs.mkdirSync(docsDir, { recursive: true })

const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms))

const targets = await (await fetch('http://127.0.0.1:9222/json/list')).json()
const page = targets.find((item) => item.type === 'page')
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
  if (result.exceptionDetails) throw new Error(`page error: ${JSON.stringify(result.exceptionDetails)}`)
  return result.result?.value
}

async function shot(name, clip) {
  const result = await send('Page.captureScreenshot', {
    format: 'png',
    clip: clip ? { ...clip, scale: 1 } : undefined,
  })
  fs.writeFileSync(path.join(shotsDir, `relation-${label}-${name}.png`), Buffer.from(result.data, 'base64'))
}

const METRICS = `(() => {
  const card = document.querySelector('.note-layout .graph-card')
  if (!card) return { error: 'graph card not found' }
  const rect = card.getBoundingClientRect()
  const rail = document.querySelector('.note-layout .rail')
  const railRect = rail?.getBoundingClientRect()
  const canvas = card.querySelector('canvas.graph-canvas')
  const canvasRect = canvas?.getBoundingClientRect()
  const pick = (selector) => {
    const element = card.querySelector(selector)
    if (!element) return null
    const style = getComputedStyle(element)
    const box = element.getBoundingClientRect()
    return {
      text: (element.textContent || '').trim(),
      fontSize: style.fontSize,
      lineHeight: style.lineHeight,
      color: style.color,
      background: style.backgroundColor,
      border: style.borderTopWidth + ' ' + style.borderTopStyle + ' ' + style.borderTopColor,
      width: Math.round(box.width * 10) / 10,
      height: Math.round(box.height * 10) / 10,
    }
  }
  const cardStyle = getComputedStyle(card)
  return {
    viewport: { width: innerWidth, height: innerHeight, dpr: devicePixelRatio },
    theme: document.documentElement.dataset.theme,
    mode: document.documentElement.dataset.mode,
    card: {
      width: Math.round(rect.width * 10) / 10,
      height: Math.round(rect.height * 10) / 10,
      background: cardStyle.backgroundColor,
      backgroundImage: cardStyle.backgroundImage.slice(0, 120),
      border: cardStyle.borderTopWidth + ' ' + cardStyle.borderTopColor,
      radius: cardStyle.borderRadius,
      shadow: cardStyle.boxShadow,
      color: cardStyle.color,
    },
    rail: railRect ? { width: Math.round(railRect.width * 10) / 10 } : null,
    canvas: canvasRect ? {
      width: Math.round(canvasRect.width * 10) / 10,
      height: Math.round(canvasRect.height * 10) / 10,
      pixelRatio: canvas.width / Math.max(1, canvasRect.width),
    } : null,
    eyebrow: pick('.graph-eyebrow'),
    title: pick('.graph-heading b'),
    summary: pick('.graph-summary'),
    expand: pick('.graph-expand'),
    foot: pick('.graph-foot'),
    legend: pick('.graph-legend'),
    hint: pick('.graph-hint'),
    railKicker: pick('.rail-kicker'),
  }
})()`

if (viewportWidth && viewportHeight) {
  await send('Emulation.setDeviceMetricsOverride', {
    width: viewportWidth,
    height: viewportHeight,
    deviceScaleFactor: 1,
    mobile: false,
  })
}

await sleep(400)
let metrics = await evaluate(METRICS)
if (metrics.error === 'graph card not found') {
  await evaluate(`(() => { location.hash = '#/note'; return true })()`)
  await sleep(900)
  const opened = await evaluate(`(() => {
    const link = document.querySelector('.file[href^="#/note/"]')
    if (link) { link.click(); return link.getAttribute('href') }
    return null
  })()`)
  if (opened) await sleep(1000)
  await evaluate(`(() => {
    const tab = document.querySelector('button[aria-label="关联"]')
    if (tab) tab.click()
    return Boolean(tab)
  })()`)
  await sleep(700)
  metrics = await evaluate(METRICS)
}
if (metrics.error) {
  const diagnostics = await evaluate(`(() => ({
    href: location.href,
    title: document.title,
    hasNoteLayout: Boolean(document.querySelector('.note-layout')),
    hasRail: Boolean(document.querySelector('.note-layout .rail')),
    tabs: [...document.querySelectorAll('.rail-tabs button')].map((b) => ({ label: b.getAttribute('aria-label'), selected: b.getAttribute('aria-selected') })),
    railText: document.querySelector('.note-layout .rail')?.innerText.slice(0, 240) || '',
    links: [...document.querySelectorAll('a')].slice(0, 30).map((a) => a.getAttribute('href')),
    bodyText: document.body.innerText.slice(0, 300)
  }))()`)
  throw new Error(metrics.error + ' ' + JSON.stringify(diagnostics))
}

const clip = await evaluate(`(() => {
  const card = document.querySelector('.note-layout .graph-card')
  const r = card.getBoundingClientRect()
  return { x: Math.max(0, r.x - 8), y: Math.max(0, r.y - 8), width: Math.min(innerWidth, r.width + 16), height: Math.min(innerHeight, r.height + 16) }
})()`)

await shot('card-light', clip)
await evaluate(`(() => {
  const card = document.querySelector('.note-layout .graph-card')
  if (card) card.scrollIntoView({ block: 'center' })
  return true
})()`)
await sleep(300)
await shot('rail', await evaluate(`(() => {
  const rail = document.querySelector('.note-layout .rail')
  const r = rail.getBoundingClientRect()
  return { x: r.x, y: r.y, width: r.width, height: r.height }
})()`))

const original = await evaluate(`({ theme: document.documentElement.dataset.theme, mode: document.documentElement.dataset.mode })`)
await evaluate(`(() => {
  document.documentElement.dataset.theme = '${original.theme || 'neutral'}'
  document.documentElement.dataset.mode = 'dark'
  window.dispatchEvent(new CustomEvent('yb-theme-change', { detail: { theme: '${original.theme || 'neutral'}', mode: 'dark', resolved: 'dark' } }))
  return true
})()`)
await sleep(500)
const darkMetrics = await evaluate(METRICS)
await shot('card-dark', clip)
await evaluate(`(() => {
  document.documentElement.dataset.theme = '${original.theme || 'neutral'}'
  document.documentElement.dataset.mode = '${original.mode || 'light'}'
  window.dispatchEvent(new CustomEvent('yb-theme-change', { detail: { theme: '${original.theme || 'neutral'}', mode: '${original.mode || 'light'}', resolved: '${original.mode || 'light'}' } }))
  return true
})()`)

const report = { label, light: metrics, dark: darkMetrics, note: 'Canvas text is drawn at fixed px sizes; measure visually in the screenshots.' }
fs.writeFileSync(path.join(docsDir, `relation-map-audit-${label}.json`), JSON.stringify(report, null, 2))
console.log(JSON.stringify(report, null, 2))
ws.close()
if (viewportWidth && viewportHeight) {
  // The emulation override is process-local to this CDP session.
}