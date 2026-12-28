// Headless verification harness for the production annotation UI.
// Uses a mocked Tauri bridge so the real Vue app can run in Chrome without
// touching the user's vault or database.
import fs from 'node:fs/promises'
import path from 'node:path'

const PORT = Number(process.env.CDP_PORT || 9333)
const URL = process.env.APP_URL || 'http://localhost:1420/note/demo-anno-note'
const OUT_DIR = path.resolve('shots/annotation-redesign')

const MOCK = String.raw`
(() => {
  const noteId = 'demo-anno-note';
  const noteBody = [
    '## 常见问题',
    '',
    '### 完全没学过编程，真的能用 Vibe Coding 做出网站吗？',
    '',
    '完全可以，零基础新手恰恰是 Vibe Coding 最大的受益人群。只要你会用大白话描述「页面上要有啥」「点这个按钮后发生啥」，AI 就能把代码写出来。玩上两三个小项目后，你顺手看几眼生成的源码，反而比啃厚教材更容易入门。',
    '',
    '### Vibe Coding 和以前的 Wix、Webflow 这类无代码拖拽工具有什么区别？',
    '',
    '传统无代码工具像拼积木，拖拽方便，但一旦想要平台没提供的自定义功能就会卡死，而且往往很难把网站迁走。Vibe Coding 直接生成通用网页代码，既能按你的奇思妙想定制交互小工具，也能把完整代码打包部署到任何服务器上。',
    '',
    '## 小结',
    '',
    '好的阅读工具不会让标注操作抢走注意力。选中一句话，划线或涂成荧光笔，再决定要不要补一句批注。',
  ].join('\n');
  const now = Date.now();
  const meta = {
    id: noteId,
    path: 'D:\\\\demo-vault\\\\annotation.md',
    relPath: 'annotation.md',
    title: '标注系统验证笔记',
    up: '',
    date: '2026-12-25',
    published: '',
    domain: '',
    tags: [],
    people: [],
    events: [],
    periods: [],
    runId: '',
    mtime: now,
    chars: noteBody.length,
    annotationCount: 0,
    isNew: false,
  };
  const state = { annotations: [], next: 1 };
  const listeners = new Map();
  let callbackId = 0;
  const callbacks = new Map();
  const settings = {
    aiProvider: '', aiProtocol: '', aiBaseUrl: '', aiModel: '', hasAiKey: false,
    aiExchangeRate: 0, monthlyBudgetCny: 0, asrEngine: '', asrBaseUrl: '', asrModel: '',
    hasAsrKey: false, asrFallbackBaseUrl: '', asrFallbackModel: '', hasAsrFallbackKey: false,
    asrPricePerMinute: 0, searchProvider: '', hasSearchKey: false, hasCtextKey: false,
    searchMaxResults: 0, ragEnabled: false, ragBaseUrl: '', ragEmbeddingModel: '',
    ragRerankModel: '', hasRagKey: false, visualEnabled: false,
  };
  function handle(cmd, args) {
    switch (cmd) {
      case 'get_vault': return 'D:\\\\demo-vault';
      case 'list_notes': return [meta];
      case 'get_stats': return { notes: 1, annotations: state.annotations.length, vault: 'D:\\\\demo-vault' };
      case 'get_index_status': return { state: 'idle', done: 0, total: 0, current: '', generation: 1, error: null, root: 'D:\\\\demo-vault' };
      case 'get_note': return { meta, body: noteBody };
      case 'list_annotations': return state.annotations.filter((item) => item.noteId === args.noteId).map((item) => ({ ...item }));
      case 'add_annotation': {
        const quote = String(args.quote ?? '');
        const item = {
          id: 'a' + state.next++,
          noteId: args.noteId,
          blockId: args.blockId,
          segments: args.segments || [{ blockId: args.blockId, start: 0, end: quote.length }],
          quote,
          body: String(args.body ?? ''),
          kind: String(args.kind || '标记'),
          color: String(args.color || 'gold'),
          style: args.style === 'highlighter' ? 'highlighter' : 'underline',
          createdAt: Date.now(),
        };
        state.annotations.push(item);
        return { ...item };
      }
      case 'update_annotation': {
        const item = state.annotations.find((row) => row.id === args.id);
        if (!item) throw new Error('annotation not found');
        item.body = String(args.body ?? '');
        item.color = String(args.color || 'gold');
        if (args.style) item.style = args.style === 'highlighter' ? 'highlighter' : 'underline';
        return { ...item };
      }
      case 'delete_annotation':
        state.annotations = state.annotations.filter((row) => row.id !== args.id);
        return null;
      case 'relocate_annotations': return 0;
      case 'production_settings': return { ...settings };
      case 'production_conflict_check': return null;
      case 'production_get': return null;
      case 'production_duplicate_notes': return [];
      case 'production_versions': return [];
      case 'production_note_facts': return [];
      case 'production_note_citations': return [];
      case 'plugin:event|listen': {
        const id = ++callbackId;
        callbacks.set(args.handler, { event: args.event, id });
        return id;
      }
      case 'plugin:event|unlisten': return null;
      default:
        if (/^plugin:window\|/.test(cmd)) return false;
        if (/^plugin:/.test(cmd)) return null;
        if (/(templates|production_list|prompts|visual_skills|plugins_list|artifacts|subscriptions|folders|production_duplicate_notes|versions|facts|citations|expand_tree|outbox)/.test(cmd)) return [];
        if (/(account|resume_info|studio_info)/.test(cmd)) return null;
        return null;
    }
  }
  window.__ANNO_STATE__ = state;
  window.__TAURI_INTERNALS__ = {
    metadata: {
      currentWindow: { label: 'main' },
      currentWebview: { label: 'main', windowLabel: 'main' },
    },
    convertFileSrc: (value) => value,
    transformCallback: (callback) => {
      const id = ++callbackId;
      callbacks.set(id, callback);
      window['_' + id] = callback;
      return id;
    },
    invoke: async (cmd, args = {}) => {
      const delay = window.__ANNO_LATENCY__ && /^(add_annotation|update_annotation|list_annotations)$/.test(cmd)
        ? window.__ANNO_LATENCY__
        : 0;
      if (delay) await new Promise((resolve) => setTimeout(resolve, delay));
      return handle(cmd, args || {});
    },
  };
  window.__TAURI_EVENT_PLUGIN_INTERNALS__ = { unregisterListener: () => {} };
})();
`

async function connect() {
  const list = await (await fetch(`http://127.0.0.1:${PORT}/json/list`)).json()
  const page = list.find((item) => item.type === 'page')
  if (!page) throw new Error('no page target')
  const ws = new WebSocket(page.webSocketDebuggerUrl)
  await new Promise((resolve, reject) => {
    ws.addEventListener('open', resolve, { once: true })
    ws.addEventListener('error', reject, { once: true })
  })
  let nextId = 0
  const pending = new Map()
  const events = []
  ws.addEventListener('message', (event) => {
    const message = JSON.parse(String(event.data))
    if (message.id) {
      const entry = pending.get(message.id)
      if (entry) {
        pending.delete(message.id)
        if (message.error) entry.reject(new Error(JSON.stringify(message.error)))
        else entry.resolve(message.result)
      }
      return
    }
    if (message.method === 'Runtime.exceptionThrown' || message.method === 'Runtime.consoleAPICalled') {
      events.push(message)
    }
  })
  function send(method, params = {}) {
    const id = ++nextId
    ws.send(JSON.stringify({ id, method, params }))
    return new Promise((resolve, reject) => pending.set(id, { resolve, reject }))
  }
  async function evaluate(expression) {
    const result = await send('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true })
    if (result.exceptionDetails) throw new Error(`page error: ${JSON.stringify(result.exceptionDetails)}`)
    return result.result?.value
  }
  return { send, evaluate, events, close: () => ws.close() }
}

const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms))

async function shot(client, name) {
  const result = await client.send('Page.captureScreenshot', { format: 'png', captureBeyondViewport: false })
  await fs.mkdir(OUT_DIR, { recursive: true })
  await fs.writeFile(path.join(OUT_DIR, name), Buffer.from(result.data, 'base64'))
}

const client = await connect()
function dumpErrors() {
  for (const event of client.events) {
    if (event.method === 'Runtime.exceptionThrown') {
      console.log('PAGE EXCEPTION', JSON.stringify(event.params).slice(0, 1200))
    }
    if (event.method === 'Runtime.consoleAPICalled' && event.params.type === 'error') {
      console.log('PAGE CONSOLE ERROR', JSON.stringify(event.params.args).slice(0, 1200))
    }
  }
}
process.on('uncaughtException', (error) => {
  console.error('UNCAUGHT', error)
  dumpErrors()
  process.exit(1)
})
process.on('unhandledRejection', (error) => {
  console.error('UNHANDLED', error)
  dumpErrors()
  process.exit(1)
})
const checks = []
function check(name, pass, detail = '') {
  checks.push({ name, pass: Boolean(pass), detail })
  console.log(`${pass ? 'PASS' : 'FAIL'}  ${name}${detail ? ` :: ${detail}` : ''}`)
}
async function click(selector) {
  const point = await client.evaluate(`(() => {
    const el = document.querySelector(${JSON.stringify(selector)})
    if (!el) return null
    el.scrollIntoView({ block: 'nearest', inline: 'nearest' })
    const rect = el.getBoundingClientRect()
    if (!rect.width || !rect.height) return null
    return { x: rect.left + rect.width / 2, y: rect.top + rect.height / 2 }
  })()`)
  if (!point) throw new Error(`missing click target: ${selector}`)
  await client.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: point.x, y: point.y })
  await client.send('Input.dispatchMouseEvent', { type: 'mousePressed', x: point.x, y: point.y, button: 'left', clickCount: 1 })
  await client.send('Input.dispatchMouseEvent', { type: 'mouseReleased', x: point.x, y: point.y, button: 'left', clickCount: 1 })
  await sleep(220)
}
async function selectPhrase(blockIndex, phrase) {
  const ok = await client.evaluate(`(() => {
    const block = document.querySelectorAll('.doc [data-block]')[${blockIndex}]
    if (!block) return false
    const host = block.querySelector('.prose') || block
    const walker = document.createTreeWalker(host, NodeFilter.SHOW_TEXT)
    let node
    while ((node = walker.nextNode())) {
      const at = node.data.indexOf(${JSON.stringify(phrase)})
      if (at < 0) continue
      const range = document.createRange()
      range.setStart(node, at)
      range.setEnd(node, at + ${phrase.length})
      const selection = window.getSelection()
      selection.removeAllRanges()
      selection.addRange(range)
      document.querySelector('.doc-scroll').dispatchEvent(new MouseEvent('mouseup', { bubbles: true }))
      return true
    }
    return false
  })()`)
  return ok
}

await client.send('Page.enable')
await client.send('Runtime.enable')
await client.send('DOM.enable')
await client.send('Emulation.setDeviceMetricsOverride', { width: 1440, height: 940, deviceScaleFactor: 1, mobile: false })
await client.send('Page.addScriptToEvaluateOnNewDocument', { source: MOCK })
await client.send('Page.navigate', { url: URL })
await sleep(3200)

const snapshot = await client.evaluate(`(() => ({
  url: location.href,
  blocks: document.querySelectorAll('.doc [data-block]').length,
  marks: document.querySelectorAll('.anno-hl').length,
  railOpen: !document.querySelector('.note-layout')?.classList.contains('rail-collapsed'),
}))()`)
console.log('BOOT', JSON.stringify(snapshot))
check('note rendered with blocks', snapshot.blocks >= 3, `blocks=${snapshot.blocks}`)
await shot(client, 'prod-initial.png')

// Open the rail and switch to 标注.
await click('button[aria-label="展开页边"]')
await sleep(350)
await click('.rail-tabs button[aria-label="标注"]')
await sleep(250)
check('annotation rail is open', await client.evaluate(`!!document.querySelector('.rail-anno-panel')`))
const filterLabels = await client.evaluate(`[...document.querySelectorAll('.rail-anno-filter')].map((el) => el.innerText.trim())`)
check('rail filters are 全部 / 批注 / 划线', filterLabels.length === 3 && filterLabels[0].startsWith('全部') && filterLabels[1].startsWith('批注') && filterLabels[2].startsWith('划线'), JSON.stringify(filterLabels))
check('empty state shown', await client.evaluate(`!!document.querySelector('.rail-empty')`))
await shot(client, 'prod-rail-empty.png')

// Select text -> toolbar appears.
const selected = await selectPhrase(1, '零基础新手恰恰是 Vibe Coding 最大的受益人群')
check('text selection captured', selected)
await sleep(320)
const toolbar = await client.evaluate(`(() => {
  const bar = document.querySelector('.anno-floating.is-toolbar')
  return {
    visible: !!bar,
    text: bar?.innerText.replace(/\\s+/g, ' ').trim(),
    primary: document.querySelector('.anno-tool-primary')?.innerText.trim(),
  }
})()`)
check('selection toolbar appears', toolbar.visible, JSON.stringify(toolbar))
check('selection toolbar defaults to underline', toolbar.primary === '划线', JSON.stringify(toolbar))
await shot(client, 'prod-toolbar.png')

// Open style/color menu, pick 荧光笔 + 藤紫, apply.
const toolbarLayout = () => client.evaluate(`(() => {
  const pick = (sel) => {
    const el = document.querySelector(sel)
    if (!el) return null
    const r = el.getBoundingClientRect()
    return [Math.round(r.left * 10) / 10, Math.round(r.top * 10) / 10, Math.round(r.width * 10) / 10]
  }
  return ['.anno-tool-split', '.anno-selection-note[title="写批注"]', '.anno-selection-expand', '.anno-selection-close'].map(pick)
})()`)
const toolbarLayoutBefore = await toolbarLayout()
await click('.anno-tool-caret')
const menu = await client.evaluate(`(() => ({
  open: !!document.querySelector('.anno-tool-menu'),
  styles: [...document.querySelectorAll('.anno-tool-menu .anno-style-option')].map((el) => el.innerText.trim()),
  colors: [...document.querySelectorAll('.anno-tool-menu .anno-color')].map((el) => el.className),
}))()`)
check('style/color menu opens', menu.open && menu.styles.length === 2 && menu.colors.length === 6, JSON.stringify(menu))
const swatchMarker = await client.evaluate(`(() => {
  const btn = document.querySelector('.anno-tool-menu .anno-color.is-picked')
  const button = getComputedStyle(btn)
  const dot = getComputedStyle(btn, '::before')
  const check = getComputedStyle(btn, '::after')
  return {
    buttonShadow: button.boxShadow,
    dotShadow: dot.boxShadow,
    check: check.content,
    checkColor: check.borderRightColor,
  }
})()`)
check('picked swatch uses an inner check instead of a ring', swatchMarker.buttonShadow === 'none' && swatchMarker.dotShadow === 'none' && swatchMarker.check !== 'none' && swatchMarker.check !== 'normal', JSON.stringify(swatchMarker))
await shot(client, 'prod-tool-menu.png')
await client.evaluate(`(() => {
  [...document.querySelectorAll('.anno-tool-menu .anno-style-option')].find((el) => el.innerText.includes('荧光笔')).click()
  document.querySelector('.anno-tool-menu .anno-color.is-violet').click()
})()`)
await sleep(180)
const picked = await client.evaluate(`(() => {
  const primary = document.querySelector('.anno-tool-primary')
  return {
    label: primary?.innerText.trim(),
    icon: primary?.querySelector('svg')?.getAttribute('class') || '',
    bg: getComputedStyle(primary).backgroundColor,
  }
})()`)
check('picking 荧光笔 + 藤紫 updates the toolbar', picked.label === '荧光笔' && picked.icon.includes('is-violet'), JSON.stringify(picked))
const toolbarLayoutAfter = await toolbarLayout()
check('toolbar controls do not shift when style/color changes', JSON.stringify(toolbarLayoutBefore) === JSON.stringify(toolbarLayoutAfter), `${JSON.stringify(toolbarLayoutBefore)} => ${JSON.stringify(toolbarLayoutAfter)}`)
const docBeforeApply = await client.evaluate(`(() => ({
  scrollHeight: document.querySelector('.doc').scrollHeight,
  blocks: [...document.querySelectorAll('.doc [data-block]')].map((b) => { const r = b.getBoundingClientRect(); return [Math.round(r.top * 10) / 10, Math.round(r.height * 10) / 10] }),
}))()`)
await client.evaluate(`(() => {
  window.__flashSamples = []
  window.__flashRunning = true
  window.__ANNO_LATENCY__ = 90
  const tick = () => {
    window.__flashSamples.push(document.querySelectorAll('.anno-hl, .anno-pending-mark').length)
    if (window.__flashRunning) requestAnimationFrame(tick)
  }
  requestAnimationFrame(tick)
})()`)
await click('.anno-tool-apply')
await sleep(800)
const docAfterApply = await client.evaluate(`(() => ({
  scrollHeight: document.querySelector('.doc').scrollHeight,
  blocks: [...document.querySelectorAll('.doc [data-block]')].map((b) => { const r = b.getBoundingClientRect(); return [Math.round(r.top * 10) / 10, Math.round(r.height * 10) / 10] }),
}))()`)
check('applying a highlight does not reflow the document', JSON.stringify(docBeforeApply) === JSON.stringify(docAfterApply), `${JSON.stringify(docBeforeApply)} => ${JSON.stringify(docAfterApply)}`)
const saved1 = await client.evaluate(`(() => ({
  stored: window.__ANNO_STATE__.annotations.map((a) => ({ color: a.color, style: a.style, body: a.body })),
  marks: [...document.querySelectorAll('.anno-hl')].map((m) => m.className),
  badge: document.querySelectorAll('.anno-note-badge').length,
  toolbar: !!document.querySelector('.anno-floating.is-toolbar'),
}))()`)
check('highlighter saved with chosen style/color', saved1.stored.length === 1 && saved1.stored[0].style === 'highlighter' && saved1.stored[0].color === 'violet', JSON.stringify(saved1.stored))
check('saved mark carries highlighter violet classes', saved1.marks.length > 0 && saved1.marks.every((c) => c.includes('is-style-highlighter') && c.includes('is-violet')), JSON.stringify(saved1.marks))
const markPaint1 = await client.evaluate(`(() => {
  const s = getComputedStyle(document.querySelector('.anno-hl'))
  return { bg: s.backgroundColor, deco: s.textDecorationLine }
})()`)
check('highlighter paints background without underline', markPaint1.bg !== 'rgba(0, 0, 0, 0)' && markPaint1.deco === 'none', JSON.stringify(markPaint1))
check('bare highlighter has no endpoint badge', saved1.badge === 0)
check('toolbar closes after applying', !saved1.toolbar)
const flashApply = await client.evaluate(`(() => {
  window.__flashRunning = false
  window.__ANNO_LATENCY__ = 0
  const samples = window.__flashSamples
  const first = samples.findIndex((n) => n > 0)
  return {
    frames: samples.length,
    first,
    zerosAfter: first < 0 ? -1 : samples.slice(first).filter((n) => n === 0).length,
    finalMarks: document.querySelectorAll('.anno-hl').length,
    finalPending: document.querySelectorAll('.anno-pending-mark').length,
  }
})()`)
check('applying a highlight never drops the mark for a frame', flashApply.first >= 0 && flashApply.zerosAfter === 0 && flashApply.finalMarks > 0 && flashApply.finalPending === 0, JSON.stringify(flashApply))
const highlighterLabel = await client.evaluate(`document.querySelector('.anno-rail-card[data-anno="a1"] .anno-type-label')?.innerText.trim()`)
check('highlighter is labelled as 划线 · 荧光笔', highlighterLabel === '划线 · 荧光笔', String(highlighterLabel))
await shot(client, 'prod-highlighter.png')

// Second selection -> composer opens as a draft card in the rail (not a floating overlay).
const selected2 = await selectPhrase(3, '既能按你的奇思妙想定制交互小工具')
check('second selection captured', selected2)
await sleep(320)
await click('.anno-selection-note[title="写批注"]')
await sleep(350)
const draftStarted = Date.now()
let draft = null
for (let i = 0; i < 40; i += 1) {
  draft = await client.evaluate(`(() => {
  const card = document.querySelector('.anno-rail-draft')
  const scroller = document.querySelector('.rail-anno-scroll')
  const composer = card?.querySelector('.anno-composer')
  const cr = card?.getBoundingClientRect()
  const sr = scroller?.getBoundingClientRect()
  return {
    exists: !!card,
    insideRail: !!card?.closest('.rail-anno-scroll'),
    floating: !!document.querySelector('.anno-floating:not(.is-toolbar)'),
    colors: card?.querySelectorAll('.anno-color').length || 0,
    styles: [...(card?.querySelectorAll('.anno-style-option') || [])].map((el) => el.innerText.trim()),
    within: cr && sr ? cr.top >= sr.top - 1 && cr.bottom <= sr.bottom + 1 : false,
    composer: !!composer,
  }
})()`)
  if (draft.exists) break
  await sleep(100)
}
console.log('DRAFT_WAIT_MS', Date.now() - draftStarted)
check('composer is an inline rail draft card', draft.exists && draft.insideRail && !draft.floating && draft.composer, JSON.stringify(draft))
check('draft card sits inside the scroll viewport', draft.within, JSON.stringify(draft))
check('draft offers 2 styles and 6 colors', draft.styles.length === 2 && draft.colors === 6, JSON.stringify(draft))
const composerLayout = () => client.evaluate(`(() => {
  const root = document.querySelector('.anno-rail-draft .anno-composer')
  const r = root.getBoundingClientRect()
  const controls = root.querySelector('.anno-composer-controls')?.getBoundingClientRect()
  const foot = root.querySelector('.anno-composer-foot')
  const textarea = root.querySelector('textarea')?.getBoundingClientRect()
  return {
    composer: [Math.round(r.width * 10) / 10, Math.round(r.height * 10) / 10],
    controls: controls ? [Math.round(controls.top * 10) / 10, Math.round(controls.width * 10) / 10, Math.round(controls.height * 10) / 10] : null,
    textarea: textarea ? [Math.round(textarea.top * 10) / 10, Math.round(textarea.height * 10) / 10] : null,
    foot: [...foot.children].map((el) => {
      const q = el.getBoundingClientRect()
      const name = el.classList.contains('anno-composer-del') ? 'delete' : el.classList.contains('anno-composer-actions') ? 'actions' : el.className
      return [name, Math.round(q.left * 10) / 10, Math.round(q.top * 10) / 10, Math.round(q.width * 10) / 10, Math.round(q.height * 10) / 10]
    }),
  }
})()`)
const draftLayout = await composerLayout()
await client.evaluate(`document.querySelector('.anno-rail-draft .anno-color.is-blue').click()`)
await sleep(80)
const layoutAfterColor = await composerLayout()
await sleep(700)
const layoutAfterColorWait = await composerLayout()
check('picking a color does not shift the composer', JSON.stringify(layoutAfterColor) === JSON.stringify(draftLayout) && JSON.stringify(layoutAfterColorWait) === JSON.stringify(draftLayout), `${JSON.stringify(draftLayout)} => ${JSON.stringify(layoutAfterColor)}`)
await client.evaluate(`document.querySelector('.anno-rail-draft .anno-color.is-gold').click(); [...document.querySelectorAll('.anno-rail-draft .anno-style-option')].find((el) => el.innerText.includes('荧光笔')).click()`)
await sleep(80)
const layoutAfterStyle = await composerLayout()
check('picking a style does not shift the composer', JSON.stringify(layoutAfterStyle) === JSON.stringify(draftLayout), `${JSON.stringify(draftLayout)} => ${JSON.stringify(layoutAfterStyle)}`)
await client.evaluate(`[...document.querySelectorAll('.anno-rail-draft .anno-style-option')].find((el) => el.innerText.includes('划线')).click()`)
await sleep(80)

await client.evaluate(`(() => {
  const ta = document.querySelector('.anno-rail-draft textarea')
  const setter = Object.getOwnPropertyDescriptor(HTMLTextAreaElement.prototype, 'value').set
  setter.call(ta, '关键不是“生成了一次”，而是产出的代码可以迁移和部署。')
  ta.dispatchEvent(new Event('input', { bubbles: true }))
})()`)
await sleep(900)
const layoutAfterSave = await composerLayout()
check('autosave does not shift the composer', JSON.stringify(layoutAfterSave) === JSON.stringify(draftLayout), `${JSON.stringify(draftLayout)} => ${JSON.stringify(layoutAfterSave)}`)
const saved2 = await client.evaluate(`(() => ({
  stored: window.__ANNO_STATE__.annotations.map((a) => ({ id: a.id, body: a.body, color: a.color, style: a.style })),
  badges: document.querySelectorAll('.anno-note-badge').length,
  draftState: document.querySelector('.anno-rail-draft .anno-save-state')?.innerText,
}))()`)
check('note autosaved while typing', saved2.stored.length === 2 && saved2.stored[1].body.includes('关键不是'), JSON.stringify(saved2.stored))
const docBeforeCloseDraft = await client.evaluate(`(() => ({
  scrollHeight: document.querySelector('.doc').scrollHeight,
  blocks: [...document.querySelectorAll('.doc [data-block]')].map((b) => { const r = b.getBoundingClientRect(); return [Math.round(r.top * 10) / 10, Math.round(r.height * 10) / 10] }),
}))()`)
await client.evaluate(`(() => {
  window.__flashSamples = []
  window.__flashRunning = true
  window.__ANNO_LATENCY__ = 90
  const tick = () => {
    window.__flashSamples.push(document.querySelectorAll('.anno-hl, .anno-pending-mark').length)
    if (window.__flashRunning) requestAnimationFrame(tick)
  }
  requestAnimationFrame(tick)
})()`)
await click('.anno-rail-draft .anno-composer-close')
await sleep(450)
const docAfterCloseDraft = await client.evaluate(`(() => ({
  scrollHeight: document.querySelector('.doc').scrollHeight,
  blocks: [...document.querySelectorAll('.doc [data-block]')].map((b) => { const r = b.getBoundingClientRect(); return [Math.round(r.top * 10) / 10, Math.round(r.height * 10) / 10] }),
}))()`)
check('closing the draft note does not reflow document blocks', JSON.stringify(docBeforeCloseDraft) === JSON.stringify(docAfterCloseDraft), `${JSON.stringify(docBeforeCloseDraft)} => ${JSON.stringify(docAfterCloseDraft)}`)
const flashClose = await client.evaluate(`(() => {
  window.__flashRunning = false
  window.__ANNO_LATENCY__ = 0
  const samples = window.__flashSamples
  const first = samples.findIndex((n) => n > 0)
  return {
    frames: samples.length,
    first,
    zerosAfter: first < 0 ? -1 : samples.slice(first).filter((n) => n === 0).length,
    finalMarks: document.querySelectorAll('.anno-hl').length,
    finalPending: document.querySelectorAll('.anno-pending-mark').length,
  }
})()`)
check('closing a note draft never drops the mark for a frame', flashClose.first >= 0 && flashClose.zerosAfter === 0 && flashClose.finalMarks > 0 && flashClose.finalPending === 0, JSON.stringify(flashClose))
check('draft closes into a card', await client.evaluate(`!document.querySelector('.anno-rail-draft') && document.querySelectorAll('.anno-rail-card').length === 2`))
check('note endpoint badge appears', await client.evaluate(`document.querySelectorAll('.anno-note-badge').length >= 1 && !!document.querySelector('.anno-note-badge[data-anno="a2"]')`))
await shot(client, 'prod-rail-cards.png')

// Card click toggles selection only; document must not move.
const scrollBeforeCard = await client.evaluate(`document.querySelector('.doc-scroll').scrollTop`)
await click('.anno-rail-card[data-anno="a2"]')
const cardState = await client.evaluate(`(() => ({
  active: document.querySelector('.anno-rail-card[data-anno="a2"]')?.classList.contains('is-active'),
  focusBlocks: document.querySelectorAll('.doc .unit.is-anno-focus').length,
  filledBadge: document.querySelectorAll('.anno-note-badge.is-active').length,
  scroll: document.querySelector('.doc-scroll').scrollTop,
  markPaint: (() => {
    const m = document.querySelector('.anno-hl[data-anno="a2"]')
    const s = getComputedStyle(m)
    return { bg: s.backgroundColor, deco: s.textDecorationLine, thickness: s.textDecorationThickness, color: s.textDecorationColor }
  })(),
}))()`)
check('card click selects row', cardState.active)
check('selection shows gutter tick', cardState.focusBlocks >= 1, JSON.stringify(cardState))
check('selection fills endpoint badge', cardState.filledBadge === 1, JSON.stringify(cardState))
check('card click does not move the document', cardState.scroll === scrollBeforeCard, `${scrollBeforeCard} -> ${cardState.scroll}`)
check('selected mark keeps underline paint', cardState.markPaint.deco.includes('underline') && cardState.markPaint.bg === 'rgba(0, 0, 0, 0)', JSON.stringify(cardState.markPaint))
await shot(client, 'prod-card-selected.png')

// Second click deselects.
await click('.anno-rail-card[data-anno="a2"]')
check('second card click toggles off', await client.evaluate(`!document.querySelector('.anno-rail-card.is-active') && document.querySelectorAll('.doc .unit.is-anno-focus').length === 0`))

// Clicking a mark opens the anchored viewer; repeated clicks are idempotent.
const scrollBeforeViewer = await client.evaluate(`document.querySelector('.doc-scroll').scrollTop`)
await evaluateClick(`document.querySelector('.anno-hl[data-anno="a2"]').click()`)
await sleep(300)
const viewer = await client.evaluate(`(() => {
  const el = document.querySelector('.anno-viewer-pop')
  const mark = document.querySelector('.anno-hl[data-anno="a2"]')
  const vr = el?.getBoundingClientRect()
  const mr = mark?.getBoundingClientRect()
  return {
    open: !!el,
    count: document.querySelectorAll('.anno-viewer-pop').length,
    text: el?.innerText.replace(/\\s+/g, ' ').trim(),
    body: el?.innerText.includes('关键不是'),
    near: vr && mr ? Math.abs(vr.top - mr.bottom) < 60 : false,
    onScreen: vr ? vr.left >= 0 && vr.top >= 0 && vr.right <= innerWidth && vr.bottom <= innerHeight : false,
    scroll: document.querySelector('.doc-scroll').scrollTop,
    markActive: mark?.classList.contains('is-active'),
  }
})()`)
check('mark click opens anchored viewer', viewer.open && viewer.body, JSON.stringify(viewer))
check('viewer is anchored near the text and on screen', viewer.near && viewer.onScreen, JSON.stringify(viewer))
check('viewer does not move document', viewer.scroll === scrollBeforeViewer)
await shot(client, 'prod-viewer.png')
for (let i = 0; i < 3; i += 1) {
  await evaluateClick(`document.querySelector('.anno-hl[data-anno="a2"]').click()`)
}
await sleep(160)
const viewerRepeat = await client.evaluate(`(() => ({
  open: !!document.querySelector('.anno-viewer-pop'),
  count: document.querySelectorAll('.anno-viewer-pop').length,
  collapsed: window.getSelection()?.isCollapsed ?? true,
}))()`)
check('repeated mark clicks keep one viewer open', viewerRepeat.open && viewerRepeat.count === 1, JSON.stringify(viewerRepeat))
check('repeated clicks leave no native selection', viewerRepeat.collapsed)

// Close button arms the click-through guard.
const guard = await client.evaluate(`(() => {
  document.querySelector('.anno-viewer-pop .viewer-close').click()
  const mark = document.querySelector('.anno-hl[data-anno="a2"]')
  const ev = new MouseEvent('click', { bubbles: true, cancelable: true })
  mark.dispatchEvent(ev)
  return { prevented: ev.defaultPrevented }
})()`)
await sleep(80)
const guardClosed = await client.evaluate(`!document.querySelector('.anno-viewer-pop')`)
check('viewer closes via X', guardClosed)
check('click-through guard blocks an immediate reopen', guard.prevented && guardClosed, JSON.stringify(guard))
await sleep(300)
await evaluateClick(`document.querySelector('.anno-hl[data-anno="a2"]').click()`)
await sleep(250)
check('mark reopens viewer after the guard window', await client.evaluate(`!!document.querySelector('.anno-viewer-pop')`))
await evaluateClick(`document.body.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }))`)
await sleep(120)
check('Escape closes the viewer', await client.evaluate(`!document.querySelector('.anno-viewer-pop')`))
check('Escape on the viewer leaves the rail open', await client.evaluate(`!document.querySelector('.note-layout')?.classList.contains('rail-collapsed')`))

// Double/triple click on a mark must not start native word selection.
const dbl = await client.evaluate(`(() => {
  const mark = document.querySelector('.anno-hl[data-anno="a2"]')
  const down = new MouseEvent('mousedown', { bubbles: true, cancelable: true, detail: 2 })
  mark.dispatchEvent(down)
  const dblclick = new MouseEvent('dblclick', { bubbles: true, cancelable: true })
  mark.dispatchEvent(dblclick)
  return { down: down.defaultPrevented, dbl: dblclick.defaultPrevented }
})()`)
check('double click on a mark is prevented', dbl.down && dbl.dbl, JSON.stringify(dbl))

// Locate scrolls only when needed and shows the transient gutter tick.
await client.evaluate(`document.querySelector('.doc-scroll').scrollTop = 0`)
await click('.anno-rail-card[data-anno="a1"] .card-actions .anno-text-action')
const located = await client.evaluate(`(() => ({
  focus: document.querySelectorAll('.doc .unit.is-anno-focus').length,
  scroll: document.querySelector('.doc-scroll').scrollTop,
}))()`)
check('locate marks the annotated block', located.focus >= 1, JSON.stringify(located))
await sleep(1700)
check('locate tick clears after a moment', await client.evaluate(`document.querySelectorAll('.doc .unit.is-anno-focus').length === 0`))

// Hover must not change mark or card paint.
async function hoverDiff(selector) {
  const rect = await client.evaluate(`(() => {
    const r = document.querySelector(${JSON.stringify(selector)}).getBoundingClientRect()
    return { x: r.left + r.width / 2, y: r.top + r.height / 2 }
  })()`)
  const read = () => client.evaluate(`(() => {
    const s = getComputedStyle(document.querySelector(${JSON.stringify(selector)}))
    return [s.backgroundColor, s.backgroundImage, s.color, s.borderColor, s.boxShadow, s.textDecorationLine, s.textDecorationColor, s.textDecorationThickness, s.opacity].join('|')
  })()`)
  const before = await read()
  await client.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: rect.x, y: rect.y })
  await sleep(180)
  const after = await read()
  return { before, after, same: before === after }
}
const hoverMark = await hoverDiff('.anno-hl[data-anno="a1"]')
check('hovering a mark does not repaint it', hoverMark.same, `${hoverMark.before} => ${hoverMark.after}`)
const hoverCard = await hoverDiff('.anno-rail-card[data-anno="a1"]')
check('hovering a card does not repaint it', hoverCard.same, `${hoverCard.before} => ${hoverCard.after}`)

// Inline editing inside the card.
const editClick = await click('.anno-rail-card[data-anno="a2"] .card-actions .anno-text-action:nth-child(2)')
void editClick
await sleep(300)
const editor = await client.evaluate(`(() => {
  const card = document.querySelector('.anno-rail-card[data-anno="a2"]')
  const editor = card?.querySelector('.rail-anno-editor')
  const cr = card?.getBoundingClientRect()
  const er = editor?.getBoundingClientRect()
  return {
    insideCard: !!editor,
    floating: !!document.querySelector('.anno-floating:not(.is-toolbar)'),
    styles: editor?.querySelectorAll('.anno-style-option').length || 0,
    colors: editor?.querySelectorAll('.anno-color').length || 0,
    contained: cr && er ? er.top >= cr.top - 1 && er.bottom <= cr.bottom + 1 : false,
    activeElement: document.activeElement?.tagName,
  }
})()`)
check('edit opens inline inside the card', editor.insideCard && !editor.floating, JSON.stringify(editor))
check('inline editor offers style/color controls', editor.styles === 2 && editor.colors === 6, JSON.stringify(editor))
await client.evaluate(`(() => {
  const card = document.querySelector('.anno-rail-card[data-anno="a2"]')
  ;[...card.querySelectorAll('.anno-style-option')].find((el) => el.innerText.includes('荧光笔')).click()
  card.querySelector('.anno-color.is-green').click()
})()`)
await sleep(800)
const edited = await client.evaluate(`(() => {
  const a = window.__ANNO_STATE__.annotations.find((item) => item.id === 'a2')
  const mark = document.querySelector('.anno-hl[data-anno="a2"]')
  return { style: a?.style, color: a?.color, body: a?.body, cls: mark?.className || '' }
})()`)
check('inline edit persists style and color', edited.style === 'highlighter' && edited.color === 'green', JSON.stringify(edited))
check('edited mark repaints in place', edited.cls.includes('is-style-highlighter') && edited.cls.includes('is-green'), edited.cls)
await click('.anno-rail-card[data-anno="a2"] .anno-done-btn')
await sleep(300)
check('完成 closes inline editor', await client.evaluate(`!document.querySelector('.rail-anno-editor')`))

// Delete through the card "more" menu (two-step confirm).
await click('.anno-rail-card[data-anno="a2"] .anno-more-btn')
check('more menu opens', await client.evaluate(`!!document.querySelector('.anno-card-menu-pop')`))
const menuRect = await client.evaluate(`(() => {
  const el = document.querySelector('.anno-card-menu-pop')
  const r = el.getBoundingClientRect()
  const hit = document.elementFromPoint(r.left + r.width / 2, r.top + r.height / 2)
  return {
    onScreen: r.left >= 0 && r.top >= 0 && r.right <= innerWidth && r.bottom <= innerHeight,
    hit: !!hit?.closest('.anno-card-menu-pop'),
  }
})()`)
check('more menu is viewport-clamped and clickable', menuRect.onScreen && menuRect.hit, JSON.stringify(menuRect))
await click('.anno-card-menu-pop .anno-menu-item')
check('delete needs a second confirmation', await client.evaluate(`window.__ANNO_STATE__.annotations.length === 2 && document.querySelector('.anno-menu-item')?.innerText.includes('确认')`))
await click('.anno-card-menu-pop .anno-menu-item')
await sleep(600)
const afterDelete = await client.evaluate(`(() => ({
  stored: window.__ANNO_STATE__.annotations.map((a) => a.id),
  cards: document.querySelectorAll('.anno-rail-card').length,
  marks: document.querySelectorAll('.anno-hl').length,
}))()`)
check('confirmed delete removes the annotation', afterDelete.stored.length === 1 && afterDelete.cards === 1, JSON.stringify(afterDelete))

// Bare highlighter viewer keeps its paint stable while selected.
const highlighterBefore = await client.evaluate(`(() => {
  const s = getComputedStyle(document.querySelector('.anno-hl[data-anno="a1"]'))
  return [s.backgroundColor, s.textDecorationLine, s.opacity].join('|')
})()`)
await evaluateClick(`document.querySelector('.anno-hl[data-anno="a1"]').click()`)
await sleep(260)
const bareViewer = await client.evaluate(`(() => {
  const el = document.querySelector('.anno-viewer-pop')
  const s = getComputedStyle(document.querySelector('.anno-hl[data-anno="a1"]'))
  return {
    open: !!el,
    action: el?.querySelector('.viewer-primary')?.innerText.trim(),
    hasQuote: el?.innerText.includes('零基础新手'),
    paint: [s.backgroundColor, s.textDecorationLine, s.opacity].join('|'),
  }
})()`)
check('bare highlighter opens quote viewer', bareViewer.open && bareViewer.hasQuote && bareViewer.action === '写批注', JSON.stringify(bareViewer))
check('selecting a highlighter keeps its paint', bareViewer.paint === highlighterBefore, `${highlighterBefore} => ${bareViewer.paint}`)
await evaluateClick(`document.body.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }))`)
await sleep(200)

// Filters.
await client.evaluate(`[...document.querySelectorAll('.rail-anno-filter')].find((el) => el.innerText.includes('划线')).click()`)
await sleep(150)
const markFilter = await client.evaluate(`(() => ({
  cards: [...document.querySelectorAll('.anno-rail-card')].map((el) => el.dataset.anno),
  label: document.querySelector('.anno-rail-card .anno-type-label')?.innerText.trim(),
}))()`)
check('划线 filter includes the highlighter', markFilter.cards.length === 1 && markFilter.cards[0] === 'a1' && markFilter.label === '划线 · 荧光笔', JSON.stringify(markFilter))
await client.evaluate(`[...document.querySelectorAll('.rail-anno-filter')].find((el) => el.innerText.includes('批注')).click()`)
await sleep(150)
check('note filter shows empty state after delete', await client.evaluate(`!!document.querySelector('.rail-empty')`))
await client.evaluate(`[...document.querySelectorAll('.rail-anno-filter')].find((el) => el.innerText.includes('全部')).click()`)
await sleep(150)
await shot(client, 'prod-final.png')

dumpErrors()
const failures = checks.filter((item) => !item.pass)
console.log(`\n${checks.length - failures.length}/${checks.length} checks passed`)
client.close()
if (failures.length) process.exit(1)

async function evaluateClick(expression) {
  await client.evaluate(`(() => { ${expression} })()`)
  await sleep(120)
}
