// Verifies the note rail's in-app browser and Codex-style chat surface.
// usage: node --no-warnings tools/verify-panels.mjs
//
// Prereq: launch the app with
//   WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=9222
// and open any note. The script injects a temporary external link, drives the
// real Tauri child WebView, and removes the link afterwards.

import fs from 'node:fs'
import path from 'node:path'

const shotsDir = path.resolve('shots')
fs.mkdirSync(shotsDir, { recursive: true })

const results = []
let failed = false

function check(name, ok, detail = '') {
  results.push({ name, ok, detail })
  if (!ok) failed = true
  console.log(`${ok ? 'PASS' : 'FAIL'}  ${name}${detail ? `  ${detail}` : ''}`)
}

const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms))

const targets = await (await fetch('http://127.0.0.1:9222/json/list')).json()
const pages = targets.filter((item) => item.type === 'page')
const page =
  pages.find((item) => item.url.includes(process.env.CDP_TARGET || 'localhost:1420')) ||
  pages.find((item) => !item.url.includes('whiteboard.html')) ||
  pages[0]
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
  if (result.exceptionDetails) {
    throw new Error(`page error: ${JSON.stringify(result.exceptionDetails)}`)
  }
  return result.result?.value
}

async function waitFor(expression, label, timeout = 10000) {
  const start = Date.now()
  while (Date.now() - start < timeout) {
    try {
      if (await evaluate(expression)) return true
    } catch {
      // The execution context can dip while a native view is created.
    }
    await sleep(140)
  }
  throw new Error(`timeout waiting for ${label}`)
}

async function screenshot(name) {
  const shot = await send('Page.captureScreenshot', { format: 'png' })
  fs.writeFileSync(path.join(shotsDir, name), Buffer.from(shot.data, 'base64'))
}

// ---------- precondition ----------

await evaluate(`localStorage.setItem('yebian.theme.mode', 'light')`)
if (!(await evaluate(`Boolean(document.querySelector('.doc-main'))`))) {
  await evaluate(`document.querySelector('.tree-body .note-row')?.click()`)
}
try {
  await waitFor(`Boolean(document.querySelector('.doc-main'))`, 'a note page', 8000)
} catch {
  await evaluate(`location.hash = '#/note'`)
  await waitFor(`Boolean(document.querySelector('.tree-body .note-row'))`, 'note list', 8000)
  await evaluate(`document.querySelector('.tree-body .note-row')?.click()`)
  await waitFor(`Boolean(document.querySelector('.doc-main'))`, 'a note page', 8000)
}

check(
  'note-meta-actions-are-quiet',
  await evaluate(`(() => {
    const buttons = [...document.querySelectorAll('.note-meta-foot .note-chat-trigger, .note-meta-foot .plugin-action-btn')]
    if (!buttons.length) return false
    return buttons.every((button) => {
      const style = getComputedStyle(button)
      return parseFloat(style.borderTopWidth) === 0
        && Math.round(button.getBoundingClientRect().height) === 26
        && parseFloat(style.borderTopLeftRadius) === 7
        && !style.color.includes('59, 130, 246')
    })
  })()`),
  await evaluate(`[...document.querySelectorAll('.note-meta-foot .note-chat-trigger, .note-meta-foot .plugin-action-btn')]
    .map((b) => b.textContent.trim() + ':' + Math.round(b.getBoundingClientRect().height) + 'px/' + getComputedStyle(b).borderTopWidth)
    .join(' ')`),
)

const bylineSource = await evaluate(`(() => {
    const byline = document.querySelector('.note-byline')
    if (!byline) return { ok: false, detail: 'no byline' }
    let el = byline.querySelector('.byline-link')
    const temp = !el
    if (!el) {
      el = document.createElement('button')
      el.type = 'button'
      el.className = 'byline-link'
      el.textContent = '原视频'
      byline.appendChild(el)
    }
    const style = getComputedStyle(el)
    const detail = style.color + ' / ' + style.textDecorationLine + ' / '
      + Math.round(el.getBoundingClientRect().height) + 'px / ' + style.borderTopLeftRadius
      + (temp ? ' (temporary probe)' : '')
    const ok = parseFloat(style.borderTopWidth) === 0
      && style.textDecorationLine === 'none'
      && parseFloat(style.borderTopLeftRadius) === 6
      && Math.round(el.getBoundingClientRect().height) === 22
      && !style.color.includes('9, 105, 218')
    if (temp) el.remove()
    return { ok, detail }
  })()`)

check('byline-source-link-is-quiet', bylineSource?.ok === true, bylineSource?.detail || '')

// ---------- chat ----------

await evaluate(`document.querySelector('.rail-tabs button[aria-label="问笔记"]')?.click()`)
await waitFor(`Boolean(document.querySelector('.chat-panel'))`, 'chat panel', 8000)
await sleep(400)

// Always reload the newest thread so disclosure state starts clean.
await evaluate(`document.querySelector('.chat-head-actions button[title="历史对话"]')?.click()`)
await sleep(260)
if (await evaluate(`Boolean(document.querySelector('.chat-history-row'))`)) {
  await evaluate(`document.querySelector('.chat-history-row')?.click()`)
  await sleep(700)
} else {
  await evaluate(`document.querySelector('.chat-history-head > button[title="关闭"]')?.click()`)
}

check(
  'chat-head-is-compact',
  await evaluate(`(() => {
    const top = document.querySelector('.rail--chat .rail-top')
    const actions = top?.querySelector('.rail-chat-tools .chat-head-actions')
    if (!top || !actions) return false
    if (document.querySelector('.chat-head')) return false
    const height = top.getBoundingClientRect().height
    return height >= 40 && height <= 52
      && actions.querySelectorAll('button').length === 2
  })()`),
)

check(
  'chat-user-bubble-is-right-aligned',
  await evaluate(`(() => {
    const bubble = document.querySelector('.chat-user-bubble')
    if (!bubble) return true
    const row = bubble.closest('.chat-turn')
    const leftGap = bubble.getBoundingClientRect().left - row.getBoundingClientRect().left
    const rightGap = row.getBoundingClientRect().right - bubble.getBoundingClientRect().right
    return leftGap > rightGap
  })()`),
)

check(
  'chat-user-bubble-has-codex-geometry',
  await evaluate(`(() => {
    const bubble = document.querySelector('.chat-user-bubble')
    if (!bubble) return false
    const style = getComputedStyle(bubble)
    const max = getComputedStyle(bubble.closest('.chat-user-wrap')).maxWidth
    return Math.abs(parseFloat(style.borderTopLeftRadius) - 16) < 0.6
      && parseFloat(style.paddingTop) === 8
      && parseFloat(style.paddingLeft) === 12
      && (max.includes('456px') || max === '92%')
      && style.backgroundColor !== 'rgba(0, 0, 0, 0)'
      && parseFloat(style.fontSize) === 15
      && Math.abs(parseFloat(style.lineHeight) - 22) < 0.6
  })()`),
  await evaluate(`(() => {
    const bubble = document.querySelector('.chat-user-bubble')
    if (!bubble) return 'no bubble'
    const style = getComputedStyle(bubble)
    return 'radius=' + style.borderTopLeftRadius + ' padding=' + style.padding
      + ' font=' + style.fontSize + '/' + style.lineHeight
      + ' max=' + getComputedStyle(bubble.closest('.chat-user-wrap')).maxWidth
  })()`),
)

check(
  'chat-user-action-sits-outside-bubble',
  await evaluate(`(() => {
    const bubble = document.querySelector('.chat-user-bubble')
    const action = document.querySelector('.chat-user-actions')
    if (!bubble || !action) return false
    return action.getBoundingClientRect().right <= bubble.getBoundingClientRect().left + 1
  })()`),
)

check(
  'chat-assistant-is-plain-text',
  await evaluate(`(() => {
    const answer = document.querySelector('.chat-answer')
    if (!answer) return false
    const style = getComputedStyle(answer)
    return style.backgroundColor === 'rgba(0, 0, 0, 0)'
      && parseFloat(style.fontSize) === 15
      && Math.abs(parseFloat(style.lineHeight) - 25) < 0.8
      && (style.letterSpacing === 'normal' || Math.abs(parseFloat(style.letterSpacing)) < 0.01)
  })()`),
  await evaluate(`(() => {
    const answer = document.querySelector('.chat-answer')
    if (!answer) return 'no answer'
    const style = getComputedStyle(answer)
    return 'font=' + style.fontSize + ' line=' + style.lineHeight + ' bg=' + style.backgroundColor
  })()`),
)

check(
  'chat-turn-rhythm-is-not-uniform',
  await evaluate(`(() => {
    const assistant = document.querySelector('.chat-user + .chat-assistant')
    if (!assistant) return false
    return Math.abs(parseFloat(getComputedStyle(assistant).marginTop) - 12) < 1
  })()`),
)

check(
  'chat-activity-is-collapsed',
  await evaluate(`(() => {
    const toggle = document.querySelector('.chat-activity-toggle')
    if (!toggle) return true
    const body = document.querySelector('.chat-activity-body')
    return !toggle.classList.contains('is-open')
      && toggle.getAttribute('aria-expanded') === 'false'
      && body?.getAttribute('aria-hidden') === 'true'
  })()`),
)

const traceCount = await evaluate(`(() => {
  const label = document.querySelector('.chat-activity-toggle .chat-disclosure-label')?.textContent || ''
  const match = label.match(/(\\d+)/)
  return match ? Number(match[1]) : 0
})()`)
await evaluate(`document.querySelector('.chat-activity-toggle')?.click()`)
await sleep(260)
check(
  'chat-activity-expands-with-trace-steps',
  await evaluate(`(() => {
    const toggle = document.querySelector('.chat-activity-toggle')
    const body = document.querySelector('.chat-activity-body')
    if (!toggle || !body) return true
    const first = body.querySelector('.chat-step')
    return toggle.classList.contains('is-open')
      && toggle.getAttribute('aria-expanded') === 'true'
      && body.getAttribute('aria-hidden') === 'false'
      && first && first.getBoundingClientRect().height > 0
      && body.querySelectorAll('.chat-step').length === ${traceCount}
  })()`),
  `steps=${traceCount}`,
)
await evaluate(`document.querySelector('.chat-activity-toggle')?.click()`)
await sleep(240)

const sourceCount = await evaluate(`(() => {
  const label = document.querySelector('.chat-source-toggle .chat-disclosure-label')?.textContent || ''
  const match = label.match(/(\\d+)/)
  return match ? Number(match[1]) : 0
})()`)
check(
  'chat-meta-row-groups-activity-and-sources',
  await evaluate(`(() => {
    const row = document.querySelector('.chat-meta-row')
    const activity = row?.querySelector('.chat-activity-toggle')
    const source = row?.querySelector('.chat-source-toggle')
    if (!activity || !source) return true
    const a = activity.getBoundingClientRect()
    const s = source.getBoundingClientRect()
    return Math.abs(a.top - s.top) < 2
  })()`),
)
await evaluate(`document.querySelector('.chat-source-toggle')?.click()`)
await sleep(260)
check(
  'chat-sources-expand-with-numbered-rows',
  await evaluate(`(() => {
    const toggle = document.querySelector('.chat-source-toggle')
    const body = document.querySelector('.chat-source-body')
    if (!toggle || !body) return true
    const rows = body.querySelectorAll('.chat-source')
    const first = rows[0]
    return toggle.classList.contains('is-open')
      && toggle.getAttribute('aria-expanded') === 'true'
      && body.getAttribute('aria-hidden') === 'false'
      && rows.length === ${sourceCount}
      && first && first.getBoundingClientRect().height > 0
      && !first.querySelector('.chat-source-id')?.textContent?.startsWith('S')
  })()`),
  `sources=${sourceCount}`,
)
await evaluate(`document.querySelector('.chat-source-toggle')?.click()`)
await sleep(240)

check(
  'chat-citations-are-superscript',
  await evaluate(`(() => {
    const cite = document.querySelector('.chat-cite')
    if (!cite) return true
    const style = getComputedStyle(cite)
    return style.verticalAlign === 'super'
      && parseFloat(style.fontSize) >= 10.4
      && parseFloat(style.fontSize) <= 11.01
  })()`),
)

const foldState = await evaluate(`(() => {
  const toggle = document.querySelector('.chat-fold-toggle')
  if (!toggle) return { foldable: false }
  const answer = toggle.closest('.chat-assistant')?.querySelector('.chat-answer')
  if (!answer) return { foldable: false }
  const extras = [...answer.querySelectorAll('.chat-point-extra, .chat-fold-extra')]
  const hidden = extras.filter((el) => getComputedStyle(el).display === 'none').length
  return {
    foldable: true,
    folded: answer.classList.contains('is-folded'),
    hidden,
    label: toggle.textContent.trim(),
  }
})()`)
if (foldState?.foldable) {
  check(
    'chat-long-answer-folds-by-default',
    foldState.folded === true && foldState.hidden > 0 && foldState.label === '展开全文',
    `hidden=${foldState.hidden} label=${foldState.label}`,
  )
  await evaluate(`document.querySelector('.chat-fold-toggle')?.click()`)
  await sleep(160)
  check(
    'chat-fold-toggle-expands-full-answer',
    await evaluate(`(() => {
      const toggle = document.querySelector('.chat-fold-toggle')
      const answer = toggle?.closest('.chat-assistant')?.querySelector('.chat-answer')
      if (!toggle || !answer) return false
      const extras = [...answer.querySelectorAll('.chat-point-extra, .chat-fold-extra')]
      return !answer.classList.contains('is-folded')
        && extras.length > 0
        && extras.every((el) => getComputedStyle(el).display !== 'none')
        && toggle.textContent.trim() === '收起'
    })()`),
  )
  await evaluate(`document.querySelector('.chat-fold-toggle')?.click()`)
  await sleep(160)
}

// Real hover: actions must appear only while the turn is hovered.
await evaluate(`document.querySelector('.chat-body')?.scrollTo({ top: 0 })`)
await sleep(160)
const turnRect = await evaluate(`(() => {
  const turn = document.querySelector('.chat-turn')
  if (!turn) return null
  const rect = turn.getBoundingClientRect()
  return { x: rect.left + rect.width / 2, y: rect.top + 24 }
})()`)
if (turnRect) {
  await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: turnRect.x, y: turnRect.y })
  await sleep(180)
}
check(
  'chat-actions-appear-on-hover',
  await evaluate(`(() => {
    const actions = document.querySelector('.chat-answer-actions')
    if (!actions) return true
    return parseFloat(getComputedStyle(actions).opacity) > 0.5
  })()`),
)
await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 4, y: 4 })
await sleep(180)
check(
  'chat-actions-hide-away-from-turn',
  await evaluate(`(() => {
    const actions = document.querySelector('.chat-answer-actions')
    if (!actions) return true
    return parseFloat(getComputedStyle(actions).opacity) < 0.1
  })()`),
)

check(
  'chat-has-no-unsupported-actions',
  await evaluate(`(() => {
    const text = document.querySelector('.chat-assistant')?.textContent || ''
    return !/(重新生成|点赞|点踩|编辑消息|添加附件|切换模型)/.test(text)
  })()`),
)

// Code copy is delegated from .chat-answer; verify the handler, not just CSS.
const codeCopy = await evaluate(`(async () => {
  const answer = document.querySelector('.chat-answer')
  if (!answer) return 'no answer'
  const pre = document.createElement('pre')
  pre.id = 'p350-code-probe'
  const code = document.createElement('code')
  code.textContent = 'const answer = 42'
  const button = document.createElement('button')
  button.type = 'button'
  button.className = 'chat-code-copy'
  button.textContent = '复制'
  pre.append(code, button)
  answer.appendChild(pre)
  try {
    Object.defineProperty(navigator, 'clipboard', { value: { writeText: async () => {} }, configurable: true })
  } catch {}
  button.click()
  await new Promise((resolve) => setTimeout(resolve, 80))
  const ok = button.textContent === '已复制'
  pre.remove()
  return ok ? 'ok' : 'no feedback'
})()`)
check('chat-code-copy-works', codeCopy === 'ok', codeCopy)

check(
  'chat-composer-uses-compact-radius',
  await evaluate(`(() => {
    const box = document.querySelector('.chat-composer-box')
    if (!box) return false
    const radius = parseFloat(getComputedStyle(box).borderTopLeftRadius)
    return Math.abs(radius - 16) < 0.6
  })()`),
  `radius=${await evaluate(`parseFloat(getComputedStyle(document.querySelector('.chat-composer-box')).borderTopLeftRadius)`)}px`,
)

check(
  'chat-composer-pinned-to-bottom',
  await evaluate(`(() => {
    const box = document.querySelector('.chat-composer-box')
    if (!box) return false
    return box.getBoundingClientRect().bottom > innerHeight - 40
  })()`),
)

const scopeBefore = await evaluate(`document.querySelector('.chat-scope-pill')?.innerText.trim()`)
await evaluate(`document.querySelector('.chat-scope-pill')?.click()`)
await sleep(200)
const scopeAfter = await evaluate(`document.querySelector('.chat-scope-pill')?.innerText.trim()`)
check('chat-scope-pill-toggles', scopeBefore !== scopeAfter, `${scopeBefore} → ${scopeAfter}`)

await evaluate(`document.querySelector('.chat-head-actions button[title="历史对话"]')?.click()`)
await sleep(250)
check('chat-history-opens', await evaluate(`Boolean(document.querySelector('.chat-history'))`))
await evaluate(`document.querySelector('.chat-body')?.dispatchEvent(new PointerEvent('pointerdown', { bubbles: true }))`)
await sleep(250)
check('chat-history-closes-outside', !(await evaluate(`Boolean(document.querySelector('.chat-history'))`)))

const wasFolded = await evaluate(`Boolean(document.querySelector('.chat-answer.is-folded') && document.querySelector('.chat-fold-toggle'))`)
if (wasFolded) {
  await evaluate(`document.querySelector('.chat-fold-toggle')?.click()`)
  await sleep(260)
}
await evaluate(`document.querySelector('.chat-body')?.scrollTo({ top: 0 })`)
await sleep(300)
check(
  'chat-jump-lives-in-composer',
  await evaluate(`(() => {
    const jump = document.querySelector('.chat-jump')
    if (!jump) return true
    const box = document.querySelector('.chat-composer-box')?.getBoundingClientRect()
    const rect = jump.getBoundingClientRect()
    const inside = box && rect.left >= box.left && rect.right <= box.right && rect.bottom <= box.bottom
    return Boolean(jump.closest('.chat-composer-foot'))
      && getComputedStyle(jump).position !== 'absolute'
      && inside
  })()`),
)
await evaluate(`document.querySelector('.chat-jump')?.click()`)
await sleep(320)
if (wasFolded) {
  await evaluate(`document.querySelector('.chat-fold-toggle')?.click()`)
  await sleep(220)
}

// ---------- in-app browser ----------

await evaluate(`(() => {
  const host = document.querySelector('.doc-main')
  if (!host) return false
  const link = document.createElement('a')
  link.id = 'p350-verify-link'
  link.href = 'https://example.com/'
  link.textContent = 'verify-link'
  link.style.cssText = 'display:block;padding:4px;background:#ffe;color:#000'
  host.prepend(link)
  return true
})()`)
await evaluate(`document.getElementById('p350-verify-link')?.click()`)
await waitFor(`Boolean(document.querySelector('.rail-tabs button[aria-label="浏览"]'))`, 'browser tab', 8000)
await sleep(600)

check(
  'article-link-opens-in-app-browser',
  await evaluate(`document.querySelector('.rail-tabs button[aria-label="浏览"]')?.getAttribute('aria-selected') === 'true'`),
)
check(
  'browser-address-tracks-link',
  await evaluate(`(document.querySelector('.browser-address input')?.value || '').startsWith('https://example.com')`),
)
check(
  'browser-host-inside-rail',
  await evaluate(`(() => {
    const host = document.querySelector('.browser-host')
    const rail = document.querySelector('.rail')
    if (!host || !rail) return false
    const h = host.getBoundingClientRect()
    const r = rail.getBoundingClientRect()
    return h.width > 240 && h.left >= r.left - 12 && h.right <= r.right + 12
  })()`),
)

await evaluate(`document.querySelector('.rail-tabs button[aria-label="标注"]')?.click()`)
await sleep(500)
check(
  'browser-hides-off-tab',
  await evaluate(`(() => {
    const host = document.querySelector('.browser-host')
    return !host || host.getBoundingClientRect().width < 2
  })()`),
)

await evaluate(`document.querySelector('.rail-tabs button[aria-label="浏览"]')?.click()`)
await sleep(500)
check(
  'browser-restores-on-tab',
  await evaluate(`document.querySelector('.rail-tabs button[aria-label="浏览"]')?.getAttribute('aria-selected') === 'true'`),
)

await screenshot('p350-verify-browser.png')

await evaluate(`document.querySelector('button[aria-label="关闭浏览"]')?.click()`)
await waitFor(`!document.querySelector('.rail-tabs button[aria-label="浏览"]')`, 'browser tab removed', 5000)
check(
  'browser-close-removes-tab',
  await evaluate(`!document.querySelector('.rail-tabs button[aria-label="浏览"]')`),
)

// Cleanup: remove the temporary link and any stray native view.
await evaluate(`document.getElementById('p350-verify-link')?.remove()`)
await evaluate(`window.__TAURI_INTERNALS__.invoke('browser_close').catch(() => undefined)`)

const passed = results.filter((item) => item.ok).length
console.log(`\n${passed}/${results.length} checks passed`)
ws.close()
if (failed) process.exit(1)
