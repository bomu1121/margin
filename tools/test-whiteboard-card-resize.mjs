// Verifies sticky/todo card sizing in a live dev window:
//   1. shrinking below the creation defaults (sticky 190, todo 110) is saved;
//   2. resized width and height survive a reload;
//   3. long content still grows taller than the default height;
//   4. zoomed-out cards render at final screen size without CSS zoom/transform,
//      and the text floor does not grow or save card heights;
//   5. only the bottom-right corner is rounded, its diagonal grip is visible,
//      and its enlarged resize target stays easy to hit when zoomed out
//      without swallowing the card;
//   6. cards use a move cursor distinct from the canvas grab hand.
// usage: CDP_PORT=9222 node --no-warnings tools/test-whiteboard-card-resize.mjs
// Creates temporary cards tagged with a marker, then deletes them and restores the view.

const port = process.env.CDP_PORT || '9222'
const BOARD_KEY = 'yebian.whiteboard.board'
const VIEWS_KEY = 'yebian.whiteboard.views'
const MARKER = '{"test":"whiteboard-card-resize"}'
const FIT_TEXT = '缩小后文字仍应保持清晰可读'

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
function near(actual, expected, tolerance = 1) {
  return Math.abs(actual - expected) <= tolerance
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
async function cardMetrics(kind, left) {
  return ev(`(() => {
    const card = [...document.querySelectorAll('.wb-card.is-${kind}')].find((el) => el.style.left === '${left}px')
    if (!card) return null
    return {
      w: parseFloat(card.style.width),
      h: parseFloat(card.style.height),
    }
  })()`)
}
async function resizeCard(kind, left, dx, dy) {
  const handle = await ev(`(() => {
    const card = [...document.querySelectorAll('.wb-card.is-${kind}')].find((el) => el.style.left === '${left}px')
    if (!card) return null
    const rect = card.querySelector('.wb-resize').getBoundingClientRect()
    return { x: rect.left + rect.width / 2, y: rect.top + rect.height / 2 }
  })()`)
  if (!handle) throw new Error(`card not found: ${kind} at ${left}`)
  await mouse('mouseMoved', handle.x, handle.y)
  await mouse('mousePressed', handle.x, handle.y, 'left', 1)
  for (let step = 1; step <= 8; step += 1) {
    await mouse('mouseMoved', handle.x + (dx * step) / 8, handle.y + (dy * step) / 8, 'left', 1)
    await sleep(30)
  }
  await mouse('mouseReleased', handle.x + dx, handle.y + dy, 'left', 0)
  await sleep(120)
}

let created = null
try {
  created = await ev(`(async () => {
    const boardId = localStorage.getItem('${BOARD_KEY}') || 'board_default'
    const base = { boardId, z: 2147483000, dataJson: ${JSON.stringify(MARKER)} }
    const save = (input) => window.__TAURI_INTERNALS__.invoke('whiteboard_item_save', { input })
    const sticky = await save({
      ...base,
      kind: 'sticky',
      x: 420,
      y: 40,
      w: 270,
      h: 190,
      text: ${JSON.stringify(FIT_TEXT)},
      color: 'plain',
    })
    const todo = await save({
      ...base,
      kind: 'todo',
      x: 420,
      y: 260,
      w: 280,
      h: 110,
      text: 'Buy milk',
      checked: false,
    })
    const longStickyText = 'Long content verifies auto growth still works after manual resizing. '.repeat(8)
    const longTodoText = 'Long todo content verifies auto growth still works after manual resizing. '.repeat(8)
    const growSticky = await save({
      ...base,
      kind: 'sticky',
      x: 1000,
      y: 40,
      w: 270,
      h: 190,
      text: longStickyText,
      color: 'plain',
    })
    const growTodo = await save({
      ...base,
      kind: 'todo',
      x: 1000,
      y: 260,
      w: 280,
      h: 110,
      text: longTodoText,
      checked: false,
    })
    return { sticky: sticky.id, todo: todo.id, growSticky: growSticky.id, growTodo: growTodo.id }
  })()`)
  console.log('created', created)

  await send('Page.reload', { ignoreCache: true })
  await waitFor(`!!document.querySelector('.wb-card.is-sticky') && !!document.querySelector('.wb-card.is-todo')`)
  await ev(`document.querySelector('.wb-zoom button[aria-label="回到默认视图"]')?.click()`)
  await sleep(350)

  const grownSticky = await waitForItem(created.growSticky, (item) => item.h > 192)
  const grownTodo = await waitForItem(created.growTodo, (item) => item.h > 112)
  const grownStickyDom = await cardMetrics('sticky', 1000)
  const grownTodoDom = await cardMetrics('todo', 1000)
  console.log('auto-grow', { sticky: grownSticky.h, todo: grownTodo.h })
  assert(grownStickyDom && near(grownStickyDom.h, grownSticky.h, 0.5), 'long sticky DOM height does not match storage')
  assert(grownTodoDom && near(grownTodoDom.h, grownTodo.h, 0.5), 'long todo DOM height does not match storage')

  await resizeCard('sticky', 420, -40, -100)
  await resizeCard('todo', 420, -60, -30)

  const savedSticky = await waitForItem(
    created.sticky,
    (item) => near(item.w, 230, 2) && near(item.h, 90, 2),
  )
  const savedTodo = await waitForItem(
    created.todo,
    (item) => near(item.w, 220, 2) && near(item.h, 80, 2),
  )
  console.log('saved after resize', {
    sticky: { w: savedSticky.w, h: savedSticky.h },
    todo: { w: savedTodo.w, h: savedTodo.h },
  })
  assert(savedSticky.h < 150, `sticky was not shrunk below its 190px default: ${savedSticky.h}`)
  assert(savedTodo.h < 100, `todo was not shrunk below its 110px default: ${savedTodo.h}`)

  await send('Page.reload', { ignoreCache: true })
  await waitFor(`!!document.querySelector('.wb-card.is-sticky') && !!document.querySelector('.wb-card.is-todo')`)
  await ev(`document.querySelector('.wb-zoom button[aria-label="回到默认视图"]')?.click()`)
  await sleep(1200)

  const reloaded = await listItems()
  const byId = new Map(reloaded.map((item) => [item.id, item]))
  const persistedSticky = byId.get(created.sticky)
  const persistedTodo = byId.get(created.todo)
  const persistedGrowSticky = byId.get(created.growSticky)
  const persistedGrowTodo = byId.get(created.growTodo)
  assert(persistedSticky, 'resized sticky disappeared after reload')
  assert(persistedTodo, 'resized todo disappeared after reload')
  assert(
    near(persistedSticky.w, savedSticky.w, 0.5) && near(persistedSticky.h, savedSticky.h, 0.5),
    `sticky size changed after reload: before ${savedSticky.w}x${savedSticky.h}, after ${persistedSticky.w}x${persistedSticky.h}`,
  )
  assert(
    near(persistedTodo.w, savedTodo.w, 0.5) && near(persistedTodo.h, savedTodo.h, 0.5),
    `todo size changed after reload: before ${savedTodo.w}x${savedTodo.h}, after ${persistedTodo.w}x${persistedTodo.h}`,
  )
  assert(
    persistedGrowSticky && near(persistedGrowSticky.h, grownSticky.h, 0.5),
    'long sticky auto-growth changed after reload',
  )
  assert(
    persistedGrowTodo && near(persistedGrowTodo.h, grownTodo.h, 0.5),
    'long todo auto-growth changed after reload',
  )

  const stickyDom = await cardMetrics('sticky', 420)
  const todoDom = await cardMetrics('todo', 420)
  assert(stickyDom && near(stickyDom.w, persistedSticky.w, 0.5) && near(stickyDom.h, persistedSticky.h, 0.5), 'sticky DOM size does not match storage after reload')
  assert(todoDom && near(todoDom.w, persistedTodo.w, 0.5) && near(todoDom.h, persistedTodo.h, 0.5), 'todo DOM size does not match storage after reload')

  for (let step = 0; step < 3; step += 1) {
    await ev(`document.querySelector('.wb-zoom button[aria-label="缩小"]')?.click()`)
  }
  await sleep(100)
  assert(
    (await ev(`document.querySelector('.wb-zoom span')?.textContent || ''`)).includes('70%'),
    'zoom-out control did not reach 70%',
  )

  await send('Page.reload', { ignoreCache: true })
  await waitFor(`document.querySelector('.wb-zoom')?.textContent?.includes('70%')`)
  await sleep(1000)

  const zoomedMetrics = await ev(`(() => {
    const atScreenX = (el) => Math.abs(parseFloat(el.style.left) - 294) < 0.01
    const sticky = [...document.querySelectorAll('.wb-card.is-sticky')].find(atScreenX)
    const todo = [...document.querySelectorAll('.wb-card.is-todo')].find(atScreenX)
    const world = document.querySelector('.wb-stage-world')
    const stage = document.querySelector('.wb-stage')
    const canvas = document.querySelector('.wb-canvas')
    const text = sticky?.querySelector('.wb-sticky-view')
    const todoText = todo?.querySelector('.wb-todo-text')
    const stickyStyle = sticky ? getComputedStyle(sticky) : null
    const grip = sticky?.querySelector('.wb-card-grip')
    const resize = sticky?.querySelector('.wb-resize')
    const resizeRect = resize?.getBoundingClientRect()
    const resizeGripStyle = resize ? getComputedStyle(resize, '::after') : null
    const transformed = [canvas, stage, world].filter((el) => {
      if (!el) return true
      const style = getComputedStyle(el)
      return style.transform !== 'none' || parseFloat(style.zoom || '1') !== 1
    }).length
    const dpr = window.devicePixelRatio || 1
    return {
      transformed,
      inlineZoom: world?.style.zoom || '',
      stickyFont: text ? parseFloat(getComputedStyle(text).fontSize) : 0,
      todoFont: todoText ? parseFloat(getComputedStyle(todoText).fontSize) : 0,
      sticky: sticky ? { w: parseFloat(sticky.style.width), h: parseFloat(sticky.style.height) } : null,
      todo: todo ? { w: parseFloat(todo.style.width), h: parseFloat(todo.style.height) } : null,
      radii: stickyStyle ? {
        topLeft: parseFloat(stickyStyle.borderTopLeftRadius),
        topRight: parseFloat(stickyStyle.borderTopRightRadius),
        bottomRight: parseFloat(stickyStyle.borderBottomRightRadius),
        bottomLeft: parseFloat(stickyStyle.borderBottomLeftRadius),
      } : null,
      resize: resizeRect ? {
        w: resizeRect.width,
        h: resizeRect.height,
        cursor: getComputedStyle(resize).cursor,
      } : null,
      resizeGrip: resizeGripStyle ? {
        gradients: resizeGripStyle.backgroundImage.split('linear-gradient').length - 1,
        borderRight: resizeGripStyle.borderRightWidth,
        borderBottom: resizeGripStyle.borderBottomWidth,
        width: parseFloat(resizeGripStyle.width),
        height: parseFloat(resizeGripStyle.height),
      } : null,
      cursors: stickyStyle && grip ? {
        card: stickyStyle.cursor,
        grip: getComputedStyle(grip).cursor,
        canvas: getComputedStyle(canvas).cursor,
      } : null,
      dpr,
    }
  })()`)
  const afterZoomItems = await listItems()
  const zoomedSticky = afterZoomItems.find((item) => item.id === created.sticky)
  const zoomedTodo = afterZoomItems.find((item) => item.id === created.todo)
  assert(zoomedSticky && zoomedTodo, 'resized cards disappeared after zoomed reload')
  assert(zoomedMetrics.transformed === 0 && !zoomedMetrics.inlineZoom, `board still rescales a subtree: ${JSON.stringify(zoomedMetrics)}`)
  assert(
    near(zoomedSticky.h, persistedSticky.h, 0.5) &&
      near(zoomedSticky.updatedAt, persistedSticky.updatedAt, 0),
    `zoomed text floor changed sticky height: before ${persistedSticky.h}, after ${zoomedSticky.h}`,
  )
  assert(
    near(zoomedTodo.h, persistedTodo.h, 0.5) &&
      near(zoomedTodo.updatedAt, persistedTodo.updatedAt, 0),
    `zoomed text floor changed todo height: before ${persistedTodo.h}, after ${zoomedTodo.h}`,
  )
  assert(
    zoomedMetrics.sticky &&
      near(zoomedMetrics.sticky.w, persistedSticky.w * 0.7, 0.5) &&
      near(zoomedMetrics.sticky.h, persistedSticky.h * 0.7, 0.5) &&
      zoomedMetrics.todo &&
      near(zoomedMetrics.todo.w, persistedTodo.w * 0.7, 0.5) &&
      near(zoomedMetrics.todo.h, persistedTodo.h * 0.7, 0.5),
    `zoomed screen-space size is wrong: ${JSON.stringify(zoomedMetrics)}`,
  )
  assert(
    near(zoomedMetrics.stickyFont, Math.max(9, 14.5 * 0.7), 0.05) &&
      near(zoomedMetrics.todoFont, Math.max(9, 13 * 0.7), 0.05),
    `zoomed text is not rasterized at its final screen size: ${JSON.stringify(zoomedMetrics)}`,
  )
  assert(
    zoomedMetrics.radii &&
      zoomedMetrics.radii.topLeft === 0 &&
      zoomedMetrics.radii.topRight === 0 &&
      zoomedMetrics.radii.bottomLeft === 0 &&
      zoomedMetrics.radii.bottomRight === 12,
    `only the resize corner should stay rounded: ${JSON.stringify(zoomedMetrics.radii)}`,
  )
  assert(
    zoomedMetrics.resize &&
      zoomedMetrics.resize.w >= 31.5 &&
      zoomedMetrics.resize.h >= 31.5 &&
      zoomedMetrics.resize.cursor === 'nwse-resize' &&
      zoomedMetrics.resize.w <= zoomedMetrics.sticky.w * 0.45 + 0.5 &&
      zoomedMetrics.resize.h <= zoomedMetrics.sticky.h * 0.6 + 0.5,
    `zoomed resize target is too small or covers the card: ${JSON.stringify(zoomedMetrics)}`,
  )
  assert(
    zoomedMetrics.resizeGrip &&
      zoomedMetrics.resizeGrip.gradients === 3 &&
      zoomedMetrics.resizeGrip.borderRight === '0px' &&
      zoomedMetrics.resizeGrip.borderBottom === '0px' &&
      zoomedMetrics.resizeGrip.width >= 14.5 &&
      zoomedMetrics.resizeGrip.height >= 14.5,
    `resize corner grip should use three diagonal strokes: ${JSON.stringify(zoomedMetrics.resizeGrip)}`,
  )
  assert(
    zoomedMetrics.cursors &&
      zoomedMetrics.cursors.card === 'move' &&
      zoomedMetrics.cursors.grip === 'move' &&
      zoomedMetrics.cursors.canvas === 'grab',
    `card drag and canvas pan cursors should be distinct: ${JSON.stringify(zoomedMetrics.cursors)}`,
  )

  // At 70% the old 24px handle was only 16.8px square. Starting 26px above
  // the bottom edge therefore proves the screen-space minimum is clickable.
  const extendedCorner = await ev(`(() => {
    const atScreenX = (el) => Math.abs(parseFloat(el.style.left) - 294) < 0.01
    const sticky = [...document.querySelectorAll('.wb-card.is-sticky')].find(atScreenX)
    const rect = sticky?.querySelector('.wb-resize')?.getBoundingClientRect()
    return rect ? { x: rect.right - 4, y: rect.bottom - 26 } : null
  })()`)
  assert(extendedCorner, 'sticky resize target disappeared at 70%')
  await mouse('mouseMoved', extendedCorner.x, extendedCorner.y)
  await mouse('mousePressed', extendedCorner.x, extendedCorner.y, 'left', 1)
  for (let step = 1; step <= 8; step += 1) {
    await mouse(
      'mouseMoved',
      extendedCorner.x + (14 * step) / 8,
      extendedCorner.y + (14 * step) / 8,
      'left',
      1,
    )
    await sleep(30)
  }
  await mouse('mouseReleased', extendedCorner.x + 14, extendedCorner.y + 14, 'left', 0)
  const edgeResized = await waitForItem(
    created.sticky,
    (item) => near(item.w, zoomedSticky.w + 20, 2) && near(item.h, zoomedSticky.h + 20, 2),
  )

  console.log(JSON.stringify({
    sticky: { expected: { w: 230, h: 90 }, saved: { w: savedSticky.w, h: savedSticky.h }, reloaded: { w: persistedSticky.w, h: persistedSticky.h }, dom: stickyDom },
    todo: { expected: { w: 220, h: 80 }, saved: { w: savedTodo.w, h: savedTodo.h }, reloaded: { w: persistedTodo.w, h: persistedTodo.h }, dom: todoDom },
    autoGrow: {
      sticky: { h: persistedGrowSticky.h },
      todo: { h: persistedGrowTodo.h },
    },
    zoomedAt70: {
      cssPx: { sticky: zoomedMetrics.stickyFont, todo: zoomedMetrics.todoFont },
      screenSize: { sticky: zoomedMetrics.sticky, todo: zoomedMetrics.todo },
      radii: zoomedMetrics.radii,
      resize: zoomedMetrics.resize,
      resizeGrip: zoomedMetrics.resizeGrip,
      cursors: zoomedMetrics.cursors,
      extendedCornerDrag: {
        from: extendedCorner,
        stored: { w: edgeResized.w, h: edgeResized.h },
      },
      transformedSubtree: zoomedMetrics.transformed,
      stored: { sticky: zoomedSticky.h, todo: zoomedTodo.h },
    },
  }, null, 2))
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
