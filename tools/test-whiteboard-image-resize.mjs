// Verifies image cards in the live whiteboard window:
//   1. selecting a single image puts 查来源 / 搜相似 in the bottom bar and
//      leaves no floating action row on the card itself;
//   2. horizontal and vertical resizing keep the bitmap frame at the source
//      aspect, including at a non-100% canvas zoom (81%);
//   3. oversized drags stop at the 900x2000 card bounds on both axes without
//      stretching the frame, and further drags no longer change the size;
//   4. the 520px wide selection bar wraps instead of overflowing.
// usage: CDP_PORT=9222 node --no-warnings tools/test-whiteboard-image-resize.mjs
// Uses an existing image asset to create a temporary marked card, then deletes
// it and restores the saved board/view localStorage state.

const port = process.env.CDP_PORT || '9222'
const BOARD_KEY = 'yebian.whiteboard.board'
const VIEWS_KEY = 'yebian.whiteboard.views'
const TEST_MARKER = 'whiteboard-image-resize'
const CARD_X = 40
const CARD_Y = 53
const CARD_Z = 999999
const MAX_CARD_W = 900
const MAX_CARD_H = 2000
const CARD_BORDER = 2
const CARD_HEADER = 23
const FRAME_MAX_W = MAX_CARD_W - CARD_BORDER
const FRAME_MAX_H = MAX_CARD_H - CARD_HEADER - CARD_BORDER

const targets = await (await fetch(`http://127.0.0.1:${port}/json/list`)).json()
const page = targets.find((item) => item.type === 'page' && item.url.includes('whiteboard.html'))
if (!page) throw new Error('whiteboard window is not open')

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
async function ev(expression) {
  const result = await send('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true })
  if (result.exceptionDetails) throw new Error(`page error: ${JSON.stringify(result.exceptionDetails)}`)
  return result.result?.value
}
const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms))
async function mouse(type, x, y, button = 'none', buttons = 0) {
  await send('Input.dispatchMouseEvent', {
    type,
    x: Math.round(x),
    y: Math.round(y),
    button,
    buttons,
    clickCount: button === 'left' ? 1 : 0,
  })
}
async function wheel(x, y, deltaY) {
  await send('Input.dispatchMouseEvent', {
    type: 'mouseWheel',
    x,
    y,
    deltaX: 0,
    deltaY,
  })
}
async function waitFor(expression, timeout = 8000) {
  const started = Date.now()
  for (;;) {
    if (await ev(expression)) return
    if (Date.now() - started > timeout) throw new Error(`timeout: ${expression}`)
    await sleep(120)
  }
}
function assert(condition, message) {
  if (!condition) throw new Error(message)
}
function near(actual, expected, tolerance) {
  return Math.abs(actual - expected) <= tolerance
}
function ratioOfStored(item) {
  return (item.w - CARD_BORDER) / (item.h - CARD_HEADER - CARD_BORDER)
}
function assertStoredAspect(item, aspect, label) {
  assert(item.w <= MAX_CARD_W + 1e-6 && item.h <= MAX_CARD_H + 1e-6, `${label}: saved size ${item.w}x${item.h} exceeds upper bounds`)
  assert(near(ratioOfStored(item), aspect, 1e-4), `${label}: stored frame ratio ${ratioOfStored(item)} != ${aspect}`)
}
function assertDomAspect(metrics, aspect, scale, label) {
  assert(metrics, `${label}: temporary image card is missing from the DOM`)
  assert(metrics.naturalW > 0 && metrics.naturalH > 0, `${label}: bitmap did not load`)
  const ratio = metrics.frameW / metrics.frameH
  assert(near(ratio, aspect, 0.002), `${label}: rendered frame ratio ${ratio} drifted from ${aspect}`)
  assert(near(metrics.frameW, metrics.cardCssW - CARD_BORDER * scale, 0.75), `${label}: frame width ${metrics.frameW} does not match card geometry`)
  assert(near(metrics.frameH, metrics.cardCssH - (CARD_HEADER + CARD_BORDER) * scale, 0.75), `${label}: frame height ${metrics.frameH} does not match card geometry`)
  assert(metrics.overlay === 0, `${label}: image card still has its own action overlay`)
}

const saved = await ev(`({ board: localStorage.getItem('${BOARD_KEY}'), views: localStorage.getItem('${VIEWS_KEY}') })`)

async function listItems() {
  return ev(`(async () => {
    const boardId = localStorage.getItem('${BOARD_KEY}') || 'board_default'
    return window.__TAURI_INTERNALS__.invoke('whiteboard_items', { boardId })
  })()`)
}
async function waitForItem(id, predicate, timeout = 8000) {
  const started = Date.now()
  let last = null
  for (;;) {
    const items = await listItems()
    last = items.find((item) => item.id === id) || null
    if (last && predicate(last)) return last
    if (Date.now() - started > timeout) {
      throw new Error(`timeout waiting for ${id}: ${JSON.stringify(last)}`)
    }
    await sleep(150)
  }
}
async function cardMetrics(scale) {
  return ev(`(() => {
    const scale = ${scale}
    const left = ${CARD_X} * scale
    const top = ${CARD_Y} * scale
    const candidates = [...document.querySelectorAll('.wb-card.is-image')]
      .filter((el) => Math.abs(parseFloat(el.style.left) - left) < 0.05 && Math.abs(parseFloat(el.style.top) - top) < 0.05)
      .sort((a, b) => Number(b.style.zIndex) - Number(a.style.zIndex))
    const card = candidates[0]
    if (!card) return null
    const img = card.querySelector('img')
    const frame = card.querySelector('.wb-image-frame')
    const frameRect = frame?.getBoundingClientRect()
    const cardRect = card.getBoundingClientRect()
    return {
      scale: parseFloat(card.style.getPropertyValue('--wb-card-scale')),
      cardCssW: parseFloat(card.style.width),
      cardCssH: parseFloat(card.style.height),
      rectW: cardRect.width,
      rectH: cardRect.height,
      frameW: frameRect?.width || 0,
      frameH: frameRect?.height || 0,
      naturalW: img?.naturalWidth || 0,
      naturalH: img?.naturalHeight || 0,
      selected: card.classList.contains('is-selected'),
      overlay: card.querySelectorAll('.wb-image-actions').length,
    }
  })()`)
}
async function waitForCard(scale) {
  await waitFor(`(() => {
    const left = ${CARD_X} * ${scale}
    const top = ${CARD_Y} * ${scale}
    const card = [...document.querySelectorAll('.wb-card.is-image')]
      .filter((el) => Math.abs(parseFloat(el.style.left) - left) < 0.05 && Math.abs(parseFloat(el.style.top) - top) < 0.05)
      .sort((a, b) => Number(b.style.zIndex) - Number(a.style.zIndex))[0]
    const img = card?.querySelector('img')
    return !!card && !!img && img.complete && img.naturalWidth > 0
  })()`)
}
async function handleCenter(scale) {
  return ev(`(() => {
    const left = ${CARD_X} * ${scale}
    const top = ${CARD_Y} * ${scale}
    const card = [...document.querySelectorAll('.wb-card.is-image')]
      .filter((el) => Math.abs(parseFloat(el.style.left) - left) < 0.05 && Math.abs(parseFloat(el.style.top) - top) < 0.05)
      .sort((a, b) => Number(b.style.zIndex) - Number(a.style.zIndex))[0]
    const rect = card?.querySelector('.wb-resize')?.getBoundingClientRect()
    return rect ? { x: rect.left + rect.width / 2, y: rect.top + rect.height / 2 } : null
  })()`)
}
async function dragHandle(scale, dx, dy, steps = 8) {
  const handle = await handleCenter(scale)
  if (!handle) throw new Error(`resize handle not found at scale ${scale}`)
  await mouse('mouseMoved', handle.x, handle.y)
  await mouse('mousePressed', handle.x, handle.y, 'left', 1)
  for (let step = 1; step <= steps; step += 1) {
    await mouse('mouseMoved', handle.x + (dx * step) / steps, handle.y + (dy * step) / steps, 'left', 1)
    await sleep(30)
  }
  await mouse('mouseReleased', handle.x + dx, handle.y + dy, 'left', 0)
  await sleep(120)
}

let created = null
try {
  const source = (await listItems()).find((item) => {
    if (item.kind !== 'image') return false
    try {
      const data = JSON.parse(item.dataJson || '{}')
      const aspect = data.width / data.height
      return Number.isFinite(aspect) && aspect >= 0.5 && aspect <= 4
    } catch {
      return false
    }
  })
  assert(source, 'no usable image asset on the current board')
  const sourceData = JSON.parse(source.dataJson)
  const aspect = sourceData.width / sourceData.height
  const markerJson = JSON.stringify({ width: sourceData.width, height: sourceData.height, test: TEST_MARKER })
  const initialFrameW = 400
  const initialFrameH = initialFrameW / aspect
  created = await ev(`window.__TAURI_INTERNALS__.invoke('whiteboard_item_save', {
    input: {
      boardId: localStorage.getItem('${BOARD_KEY}') || 'board_default',
      kind: 'image',
      x: ${CARD_X},
      y: ${CARD_Y},
      w: ${initialFrameW + CARD_BORDER},
      h: ${initialFrameH + CARD_HEADER + CARD_BORDER},
      z: ${CARD_Z},
      assetPath: ${JSON.stringify(source.assetPath)},
      dataJson: ${JSON.stringify(markerJson)},
    },
  })`)
  console.log('source', { natural: `${sourceData.width}x${sourceData.height}`, aspect, id: created.id })
  assertStoredAspect(created, aspect, 'after create')

  await send('Page.reload', { ignoreCache: true })
  await waitFor(`!!document.querySelector('.wb-card')`)
  await ev(`document.querySelector('.wb-zoom button[aria-label="回到默认视图"]')?.click()`)
  await waitFor(`document.querySelector('.wb-zoom span')?.textContent?.includes('100%')`)
  await waitForCard(1)

  const before = await cardMetrics(1)
  console.log('before', before)
  assertDomAspect(before, aspect, 1, 'before select')
  assertStoredAspect(await waitForItem(created.id, (item) => item.w > 0), aspect, 'at 100%')

  const grip = await ev(`(() => {
    const left = ${CARD_X}
    const top = ${CARD_Y}
    const card = [...document.querySelectorAll('.wb-card.is-image')]
      .filter((el) => Math.abs(parseFloat(el.style.left) - left) < 0.05 && Math.abs(parseFloat(el.style.top) - top) < 0.05)
      .sort((a, b) => Number(b.style.zIndex) - Number(a.style.zIndex))[0]
    const rect = card.querySelector('.wb-card-grip').getBoundingClientRect()
    return { x: rect.left + 40, y: rect.top + 10 }
  })()`)
  await mouse('mouseMoved', grip.x, grip.y)
  await mouse('mousePressed', grip.x, grip.y, 'left', 1)
  await mouse('mouseReleased', grip.x, grip.y, 'left', 0)
  await sleep(250)

  const bar = await ev(`(() => {
    const bar = document.querySelector('.wb-selection-bar')
    return {
      visible: !!bar,
      text: bar?.innerText.replace(/\\s+/g, ' ') || '',
      buttons: bar ? bar.querySelectorAll('button').length : 0,
    }
  })()`)
  console.log('selection bar', bar)
  assert(bar.visible && bar.text.includes('查来源') && bar.text.includes('搜相似'), `image selection bar is missing actions: ${JSON.stringify(bar)}`)
  const selected = await cardMetrics(1)
  assert(selected?.selected && selected.overlay === 0, `image card selection state or overlay is wrong: ${JSON.stringify(selected)}`)
  assertDomAspect(selected, aspect, 1, 'after select')

  await dragHandle(1, 150, 18)
  const horizontal = await waitForItem(created.id, (item) => item.w > before.cardCssW + 140)
  const horizontalDom = await cardMetrics(1)
  console.log('after horizontal drag', { stored: { w: horizontal.w, h: horizontal.h }, dom: horizontalDom })
  assert(horizontal.w < before.cardCssW + 160, `horizontal drag changed width by an unexpected amount: ${before.cardCssW} -> ${horizontal.w}`)
  assertStoredAspect(horizontal, aspect, 'after horizontal drag')
  assertDomAspect(horizontalDom, aspect, 1, 'after horizontal drag')

  await dragHandle(1, 4, -60, 6)
  const vertical = await waitForItem(created.id, (item) => item.w < horizontal.w - 100)
  const verticalDom = await cardMetrics(1)
  console.log('after vertical drag', { stored: { w: vertical.w, h: vertical.h }, dom: verticalDom })
  assertStoredAspect(vertical, aspect, 'after vertical drag')
  assertDomAspect(verticalDom, aspect, 1, 'after vertical drag')

  await wheel(520, 420, 140)
  await waitFor(`document.querySelector('.wb-zoom span')?.textContent?.includes('81%')`)
  await sleep(300)
  const zoomed = await cardMetrics(0.81)
  const zoomedStored = await listItems().then((items) => items.find((item) => item.id === created.id))
  console.log('at 81%', { stored: { w: zoomedStored.w, h: zoomedStored.h }, dom: zoomed })
  assert(near(zoomedStored.w, vertical.w, 0.01) && near(zoomedStored.h, vertical.h, 0.01), 'zooming alone changed the saved card size')
  assertStoredAspect(zoomedStored, aspect, 'at 81%')
  assertDomAspect(zoomed, aspect, 0.81, 'at 81%')

  await dragHandle(0.81, 80, 0)
  const smallDrag = await waitForItem(created.id, (item) => item.w > zoomedStored.w + 80)
  const smallDragDom = await cardMetrics(0.81)
  console.log('81% drag', { stored: { w: smallDrag.w, h: smallDrag.h }, dom: smallDragDom })
  assert(smallDrag.w < zoomedStored.w + 115, `81% drag changed width by an unexpected amount: ${zoomedStored.w} -> ${smallDrag.w}`)
  assertStoredAspect(smallDrag, aspect, 'after 81% drag')
  assertDomAspect(smallDragDom, aspect, 0.81, 'after 81% drag')

  await dragHandle(0.81, 380, 0)
  const maxFrameW = Math.min(FRAME_MAX_W, FRAME_MAX_H * aspect)
  const expectedMaxW = maxFrameW + CARD_BORDER
  const expectedMaxH = maxFrameW / aspect + CARD_HEADER + CARD_BORDER
  const maxed = await waitForItem(created.id, (item) => near(item.w, expectedMaxW, 0.01))
  const maxedDom = await cardMetrics(0.81)
  console.log('max width', { expected: { w: expectedMaxW, h: expectedMaxH }, stored: { w: maxed.w, h: maxed.h }, dom: maxedDom })
  assert(near(maxed.w, expectedMaxW, 0.01) && near(maxed.h, expectedMaxH, 0.05), `oversized drag did not stop at ${expectedMaxW}x${expectedMaxH}: ${maxed.w}x${maxed.h}`)
  assert(maxed.w <= MAX_CARD_W + 1e-6 && maxed.h <= MAX_CARD_H + 1e-6, `saved max size exceeds bounds: ${maxed.w}x${maxed.h}`)
  assertStoredAspect(maxed, aspect, 'at max width')
  assertDomAspect(maxedDom, aspect, 0.81, 'at max width')

  await dragHandle(0.81, 60, 0)
  await sleep(550)
  const afterMax = await waitForItem(created.id, () => true)
  const afterMaxDom = await cardMetrics(0.81)
  assert(near(afterMax.w, maxed.w, 1e-6) && near(afterMax.h, maxed.h, 1e-6), `dragging past the limit still changed the card: ${maxed.w}x${maxed.h} -> ${afterMax.w}x${afterMax.h}`)
  assert(near(afterMaxDom.cardCssW, maxedDom.cardCssW, 0.01) && near(afterMaxDom.cardCssH, maxedDom.cardCssH, 0.01), 'DOM size changed after dragging past the limit')

  await send('Emulation.setDeviceMetricsOverride', { width: 520, height: 760, deviceScaleFactor: 1, mobile: false })
  await sleep(400)
  const narrowBar = await ev(`(() => {
    const bar = document.querySelector('.wb-selection-bar')
    const rect = bar.getBoundingClientRect()
    return {
      left: Math.round(rect.left),
      right: Math.round(rect.right),
      width: Math.round(rect.width),
      viewport: innerWidth,
      scrollWidth: bar.scrollWidth,
      clientWidth: bar.clientWidth,
    }
  })()`)
  console.log('narrow bar', narrowBar)
  assert(narrowBar.left >= 0 && narrowBar.right <= narrowBar.viewport, `selection bar overflows 520px viewport: ${JSON.stringify(narrowBar)}`)
  assert(narrowBar.scrollWidth <= narrowBar.clientWidth + 1, `selection bar scrolls horizontally: ${JSON.stringify(narrowBar)}`)
  await send('Emulation.clearDeviceMetricsOverride')
  await sleep(300)

  console.log(JSON.stringify({
    aspect,
    selectionBar: bar,
    initial: before,
    horizontal: { stored: { w: horizontal.w, h: horizontal.h }, dom: horizontalDom },
    vertical: { stored: { w: vertical.w, h: vertical.h }, dom: verticalDom },
    zoom81: { stored: { w: zoomedStored.w, h: zoomedStored.h }, dom: zoomed },
    maxWidth: { stored: { w: maxed.w, h: maxed.h }, dom: maxedDom },
    narrowBar,
  }, null, 2))
  console.log('PASS whiteboard image resize keeps aspect at 100%, 81% and max bounds')
} finally {
  try {
    await ev(`(async () => {
      try {
        const boardId = localStorage.getItem('${BOARD_KEY}') || 'board_default'
        const items = await window.__TAURI_INTERNALS__.invoke('whiteboard_items', { boardId })
        for (const item of items) {
          if (item.kind !== 'image') continue
          try {
            if (JSON.parse(item.dataJson || '{}').test === '${TEST_MARKER}') {
              await window.__TAURI_INTERNALS__.invoke('whiteboard_item_delete', { id: item.id })
            }
          } catch {}
        }
      } catch {}
      const board = ${JSON.stringify(saved.board === null ? '__NULL__' : saved.board)}
      const views = ${JSON.stringify(saved.views === null ? '__NULL__' : saved.views)}
      if (board === '__NULL__') localStorage.removeItem('${BOARD_KEY}')
      else localStorage.setItem('${BOARD_KEY}', board)
      if (views === '__NULL__') localStorage.removeItem('${VIEWS_KEY}')
      else localStorage.setItem('${VIEWS_KEY}', views)
    })()`)
    await send('Emulation.clearDeviceMetricsOverride').catch(() => undefined)
    await send('Page.reload', { ignoreCache: true })
    await sleep(900)
  } catch {}
  ws.close()
}
