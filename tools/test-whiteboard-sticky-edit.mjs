// Verifies double-click editing on a sticky card in a live dev window:
//   1. the rendered text never exposes a native DOM selection before the
//      textarea replaces it;
//   2. double-clicking and immediately clicking outside never changes the
//      card's width or height, even when its height sits just below the
//      textarea's auto-grow threshold;
//   3. focusing the textarea does not scroll the canvas.
// usage: CDP_PORT=9222 node --no-warnings tools/test-whiteboard-sticky-edit.mjs
// Creates a temporary card tagged with a marker, then deletes it and restores the view.

const port = process.env.CDP_PORT || '9222'
const BOARD_KEY = 'yebian.whiteboard.board'
const VIEWS_KEY = 'yebian.whiteboard.views'
const MARKER = '{"test":"whiteboard-sticky-edit"}'
const TEXT = '双击便签文字编辑时选区不应闪动，卡片高度也不应出现抖动，点击外部后保持稳定。'
const CLICK_WORD = '高度'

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
async function mouse(type, x, y, button = 'none', buttons = 0, clickCount = 0) {
  await send('Input.dispatchMouseEvent', {
    type,
    x: Math.round(x),
    y: Math.round(y),
    button,
    buttons,
    clickCount,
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

const saved = await ev(`({ board: localStorage.getItem('${BOARD_KEY}'), views: localStorage.getItem('${VIEWS_KEY}') })`)
const findCardExpression = `[...document.querySelectorAll('.wb-card.is-sticky')].find((card) => {
  const view = card.querySelector('.wb-sticky-view')
  const input = card.querySelector('.wb-sticky-text')
  return (view?.textContent || input?.value || '').startsWith(${JSON.stringify(TEXT.slice(0, 12))})
})`

let createdId = ''
try {
  createdId = await ev(`(async () => {
    const boardId = localStorage.getItem('${BOARD_KEY}') || 'board_default'
    const item = await window.__TAURI_INTERNALS__.invoke('whiteboard_item_save', {
      input: {
        boardId,
        kind: 'sticky',
        x: 420,
        y: 220,
        w: 270,
        h: 190,
        z: 2147483000,
        text: ${JSON.stringify(TEXT)},
        color: 'plain',
        dataJson: ${JSON.stringify(MARKER)},
      },
    })
    return item.id
  })()`)
  console.log('created', createdId)

  await send('Page.reload', { ignoreCache: true })
  await waitFor(`!!(${findCardExpression})`)
  await ev(`document.querySelector('.wb-zoom button[aria-label="回到默认视图"]')?.click()`)
  await sleep(500)

  // Measure the rendered view so we can shrink the card just below its
  // auto-grow threshold, the state a user reaches by dragging the resize
  // corner. Before the fix, blurring scheduled a second growSticky()
  // measurement that pushed the height back up to the threshold; the
  // in-flight commit then restored the old height a frame later, visibly
  // jittering the card's bottom edge.
  const calibration = await ev(`(() => {
    const card = ${findCardExpression}
    const view = card.querySelector('.wb-sticky-view')
    const scale = parseFloat(getComputedStyle(card).getPropertyValue('--wb-card-scale')) || 1
    const width = parseFloat(card.style.width) / scale
    const naturalHeight = (element) => {
      const previousWidth = card.style.width
      const previousScale = card.style.getPropertyValue('--wb-card-scale')
      const previousPriority = card.style.getPropertyPriority('--wb-card-scale')
      const previousHeight = element.style.height
      const previousMin = element.style.minHeight
      try {
        card.style.setProperty('--wb-card-scale', '1')
        card.style.width = width + 'px'
        element.style.height = '0px'
        element.style.minHeight = '0px'
        return element.scrollHeight
      } finally {
        element.style.height = previousHeight
        element.style.minHeight = previousMin
        card.style.width = previousWidth
        if (previousScale) card.style.setProperty('--wb-card-scale', previousScale, previousPriority)
        else card.style.removeProperty('--wb-card-scale')
      }
    }
    const viewNeeded = naturalHeight(view)
    return { viewNeeded, width }
  })()`)
  const viewThreshold = calibration.viewNeeded + 30
  const targetHeight = viewThreshold - 3
  assert(
    viewThreshold > targetHeight + 2,
    `could not calibrate a height that triggers the old blur race: ${JSON.stringify(calibration)}`,
  )

  const resizeHandle = await ev(`(() => {
    const card = ${findCardExpression}
    const rect = card.querySelector('.wb-resize')?.getBoundingClientRect()
    if (!rect) return null
    const scale = parseFloat(getComputedStyle(card).getPropertyValue('--wb-card-scale')) || 1
    return { x: rect.right - 6, y: rect.bottom - 6, height: parseFloat(card.style.height) / scale }
  })()`)
  assert(resizeHandle, 'could not locate the sticky resize handle')
  const dragY = resizeHandle.y + (targetHeight - resizeHandle.height)
  await mouse('mouseMoved', resizeHandle.x, resizeHandle.y)
  await mouse('mousePressed', resizeHandle.x, resizeHandle.y, 'left', 1, 1)
  for (let step = 1; step <= 8; step += 1) {
    await mouse('mouseMoved', resizeHandle.x, resizeHandle.y + ((dragY - resizeHandle.y) * step) / 8, 'left', 1)
    await sleep(30)
  }
  await mouse('mouseReleased', resizeHandle.x, dragY, 'left', 0, 1)
  const resizedHeight = await ev(`(async () => {
    const items = await window.__TAURI_INTERNALS__.invoke('whiteboard_items', {
      boardId: localStorage.getItem('${BOARD_KEY}') || 'board_default',
    })
    return items.find((entry) => entry.id === ${JSON.stringify(createdId)})?.h
  })()`)
  assert(
    Math.abs(resizedHeight - targetHeight) <= 1,
    `could not shrink card below auto-grow threshold: wanted ${targetHeight}, stored ${resizedHeight}`,
  )
  await sleep(250)

  const baseline = await ev(`(() => {
    const card = ${findCardExpression}
    const view = card.querySelector('.wb-sticky-view')
    const rect = card.getBoundingClientRect()
    const canvas = document.querySelector('.wb-canvas')
    const style = getComputedStyle(card)
    return {
      rect: { x: rect.x, y: rect.y, width: rect.width, height: rect.height },
      inlineHeight: card.style.height,
      userSelect: getComputedStyle(view).userSelect,
      borderColor: style.borderColor,
      scroll: { left: canvas.scrollLeft, top: canvas.scrollTop },
    }
  })()`)

  const clickPoint = await ev(`(() => {
    const card = ${findCardExpression}
    const view = card.querySelector('.wb-sticky-view')
    const walker = document.createTreeWalker(view, NodeFilter.SHOW_TEXT)
    let node
    while ((node = walker.nextNode())) {
      const index = node.textContent.indexOf(${JSON.stringify(CLICK_WORD)})
      if (index < 0) continue
      const range = document.createRange()
      range.setStart(node, index)
      range.setEnd(node, index + ${CLICK_WORD.length})
      const rect = range.getBoundingClientRect()
      return { x: rect.left + rect.width / 2, y: rect.top + rect.height / 2 }
    }
    return null
  })()`)
  assert(clickPoint, 'could not locate the word to double-click')

  const outsidePoint = await ev(`(() => {
    const canvas = document.querySelector('.wb-canvas')
    const card = ${findCardExpression}
    const rect = canvas.getBoundingClientRect()
    for (let y = rect.bottom - 24; y > rect.top + 24; y -= 24) {
      for (let x = rect.left + 24; x < rect.right - 24; x += 24) {
        const target = document.elementFromPoint(x, y)
        if (target?.closest('.wb-card, .wb-zoom, .wb-selection-bar, button, input, textarea, a, label')) continue
        if (target?.closest('.wb-canvas')) return { x, y }
      }
    }
    return null
  })()`)
  assert(outsidePoint, 'could not find an empty canvas point outside the card')

  assert(baseline.userSelect === 'none', `rendered sticky text still allows native selection: ${baseline.userSelect}`)

  await ev(`(() => {
    const card = ${findCardExpression}
    const canvas = document.querySelector('.wb-canvas')
    const probe = window.__stickyEditProbe = {
      baseline: ${JSON.stringify(baseline)},
      violations: [],
      modes: [],
      frames: 0,
      stopped: false,
    }
    const record = (label) => {
      const rect = card.getBoundingClientRect()
      const view = card.querySelector('.wb-sticky-view')
      const input = card.querySelector('.wb-sticky-text')
      const mode = input ? 'textarea' : view ? 'view' : 'none'
      if (!probe.modes.includes(mode)) probe.modes.push(mode)
      const selection = window.getSelection()
      const selected = selection && !selection.isCollapsed ? selection.toString() : ''
      const active = document.activeElement
      const inTextarea = active?.classList?.contains('wb-sticky-text')
      if (selected && !inTextarea) {
        probe.violations.push(label + ':selection:' + selected)
      }
      if (
        Math.abs(rect.width - probe.baseline.rect.width) > 0.01 ||
        Math.abs(rect.height - probe.baseline.rect.height) > 0.01 ||
        card.style.height !== probe.baseline.inlineHeight
      ) {
        probe.violations.push(
          label + ':rect:' + [rect.width, rect.height, card.style.height].join(','),
        )
      }
      if (canvas.scrollLeft !== probe.baseline.scroll.left || canvas.scrollTop !== probe.baseline.scroll.top) {
        probe.violations.push(label + ':scroll:' + [canvas.scrollLeft, canvas.scrollTop].join(','))
      }
    }
    probe.record = record
    probe.listeners = [['selectstart', record], ['selectionchange', record]]
    for (const [name, listener] of probe.listeners) {
      document.addEventListener(name, () => listener(name), true)
    }
    probe.resizeObserver = new ResizeObserver(() => record('resize'))
    probe.resizeObserver.observe(card)
    probe.styleObserver = new MutationObserver(() => record('style'))
    probe.styleObserver.observe(card, { attributes: true, attributeFilter: ['style'] })
    const tick = () => {
      record('frame')
      probe.frames += 1
      if (!probe.stopped) requestAnimationFrame(tick)
    }
    requestAnimationFrame(tick)
  })()`)

  await mouse('mouseMoved', clickPoint.x, clickPoint.y)
  await mouse('mousePressed', clickPoint.x, clickPoint.y, 'left', 1, 1)
  await sleep(35)
  await mouse('mouseReleased', clickPoint.x, clickPoint.y, 'left', 0, 1)
  await sleep(70)
  await mouse('mousePressed', clickPoint.x, clickPoint.y, 'left', 1, 2)
  await sleep(20)
  await mouse('mouseReleased', clickPoint.x, clickPoint.y, 'left', 0, 2)
  await sleep(35)

  // Click outside immediately after the edit gesture, while the textarea is
  // focused. This is where the old second height measurement raced the commit.
  await mouse('mouseMoved', outsidePoint.x, outsidePoint.y)
  await mouse('mousePressed', outsidePoint.x, outsidePoint.y, 'left', 1, 1)
  await sleep(25)
  await mouse('mouseReleased', outsidePoint.x, outsidePoint.y, 'left', 0, 1)
  await sleep(950)

  const probe = await ev(`(() => {
    window.__stickyEditProbe.stopped = true
    window.__stickyEditProbe.resizeObserver?.disconnect()
    window.__stickyEditProbe.styleObserver?.disconnect()
    const result = {
      violations: window.__stickyEditProbe.violations,
      modes: window.__stickyEditProbe.modes,
      frames: window.__stickyEditProbe.frames,
    }
    return result
  })()`)
  const finalHeight = await ev(`(async () => {
    const items = await window.__TAURI_INTERNALS__.invoke('whiteboard_items', {
      boardId: localStorage.getItem('${BOARD_KEY}') || 'board_default',
    })
    return items.find((entry) => entry.id === ${JSON.stringify(createdId)})?.h
  })()`)

  console.log(JSON.stringify({
    calibration: { ...calibration, viewThreshold, targetHeight, resizedHeight },
    baseline,
    probe,
    finalHeight,
  }, null, 2))

  assert(probe.violations.length === 0, `sticky edit jittered: ${probe.violations.slice(0, 8).join(' | ')}`)
  assert(probe.modes.includes('textarea'), 'double-click did not open the textarea')
  assert(probe.modes.includes('view'), 'textarea did not return to the rendered view after blur')
  assert(Math.abs(finalHeight - baseline.rect.height) < 0.6, `stored height changed: ${baseline.rect.height} -> ${finalHeight}`)
} finally {
  try {
    await ev(`(async () => {
      const boardId = localStorage.getItem('${BOARD_KEY}') || 'board_default'
      const items = await window.__TAURI_INTERNALS__.invoke('whiteboard_items', { boardId })
      for (const item of items) {
        if (item.dataJson === ${JSON.stringify(MARKER)}) {
          await window.__TAURI_INTERNALS__.invoke('whiteboard_item_delete', { id: item.id })
        }
      }
    })()`)
  } catch {}
  try {
    await ev(`(() => {
      const board = ${JSON.stringify(saved.board === null ? '__NULL__' : saved.board)}
      const views = ${JSON.stringify(saved.views === null ? '__NULL__' : saved.views)}
      if (board === '__NULL__') localStorage.removeItem('${BOARD_KEY}')
      else localStorage.setItem('${BOARD_KEY}', board)
      if (views === '__NULL__') localStorage.removeItem('${VIEWS_KEY}')
      else localStorage.setItem('${VIEWS_KEY}', views)
    })()`)
    await send('Page.reload', { ignoreCache: true })
    await sleep(900)
  } catch {}
  ws.close()
}
