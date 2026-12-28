import { spawn } from 'node:child_process'
import { mkdtempSync, rmSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { pathToFileURL } from 'node:url'

const chrome = 'C:/Program Files/Google/Chrome/Application/chrome.exe'
const profile = mkdtempSync(join(tmpdir(), 'yb-presentation-'))
const port = 9336
const url = pathToFileURL(join(process.cwd(), 'demo/note-presentation-prototypes/index.html')).href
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
  await evaluate('document.fonts.ready.then(() => true)')

  for (const viewport of [{ width: 1440, height: 900, name: 'desktop' }, { width: 390, height: 844, name: 'mobile' }]) {
    await sendSession('Emulation.setDeviceMetricsOverride', {
      width: viewport.width, height: viewport.height, deviceScaleFactor: 1, mobile: viewport.width < 600,
    })
    for (const view of ['reading', 'visuals', 'blocks']) {
      const metrics = await evaluate(`(() => {
        document.querySelector('[data-view-btn="${view}"]').click()
        const root = document.documentElement
        const frame = document.querySelector('.app-frame')
        const panel = document.querySelector('[data-panel="${view}"]')
        const scroller = document.querySelector('.doc-scroll')
        const visible = Array.from(panel.querySelectorAll('*')).filter((el) => el.getClientRects().length > 0)
        const tiny = visible.filter((el) => el.children.length === 0 && el.textContent.trim())
          .map((el) => ({ text: el.textContent.trim().slice(0, 16), size: parseFloat(getComputedStyle(el).fontSize) }))
          .filter((item) => item.size < 12)
        const colored = visible.filter((el) => {
          if (el.closest('.anno-hl, .anno-blue-mark')) return false
          const style = getComputedStyle(el)
          return [style.color, style.backgroundColor, style.borderLeftColor, style.borderTopColor, style.borderBottomColor]
            .some((value) => {
              const m = value.match(/rgba?\\((\\d+),\\s*(\\d+),\\s*(\\d+)/)
              if (!m) return false
              const [r, g, b] = [Number(m[1]), Number(m[2]), Number(m[3])]
              return Math.max(r, g, b) - Math.min(r, g, b) > 18
            })
        }).slice(0, 5).map((el) => ({ tag: el.tagName, cls: el.className, color: getComputedStyle(el).color, bg: getComputedStyle(el).backgroundColor }))
        const h2 = panel.querySelector('h2')
        const firstH2Top = h2 ? Math.round(h2.getBoundingClientRect().top - scroller.getBoundingClientRect().top) : null
        const goldMark = panel.querySelector('.anno-hl')
        const blueMark = panel.querySelector('.anno-blue-mark')
        const leafText = visible.filter((el) => el.children.length === 0 && el.textContent.trim())
        const fontSizeSet = Array.from(new Set(leafText.map((el) => parseFloat(getComputedStyle(el).fontSize)))).sort((a, b) => a - b)
        const ruleCount = visible.filter((el) => {
          const style = getComputedStyle(el)
          return parseFloat(style.borderTopWidth) > 0 || parseFloat(style.borderBottomWidth) > 0 || parseFloat(style.borderLeftWidth) > 0 || parseFloat(style.borderRightWidth) > 0
        }).length
        return {
          view: '${view}',
          overflowX: root.scrollWidth - root.clientWidth,
          frameOverflowX: frame.scrollWidth - frame.clientWidth,
          docOverflowX: scroller.scrollWidth - scroller.clientWidth,
          panelWidth: Math.round(panel.getBoundingClientRect().width),
          tinyTextCount: tiny.length,
          tinySamples: tiny.slice(0, 4),
          coloredCount: colored.length,
          coloredSamples: colored,
          fontSizeSet,
          ruleCount,
          annoGold: goldMark ? getComputedStyle(goldMark).backgroundColor : null,
          annoBlue: blueMark ? getComputedStyle(blueMark).textDecorationColor : null,
          firstH2Top,
          firstH2Visible: firstH2Top === null ? null : firstH2Top < scroller.clientHeight,
        }
      })()`)
      console.log(viewport.name, JSON.stringify(metrics))
    }
  }
  await sendSession('Emulation.clearDeviceMetricsOverride')
  await sendSession('Page.navigate', { url: `${url}?view=visuals&theme=dark` })
  await sleep(700)
  const interactions = await evaluate(`(() => {
    const initial = { view: document.body.dataset.view, theme: document.body.dataset.theme, visualPanelHidden: document.querySelector('[data-panel="visuals"]').hidden }
    document.querySelector('[data-view-btn="blocks"]').click()
    document.querySelector('[data-rail-tab="notes"]').click()
    document.querySelector('#themeToggle').click()
    return {
      initial,
      afterView: document.body.dataset.view,
      blocksVisible: !document.querySelector('[data-panel="blocks"]').hidden,
      visualsHidden: document.querySelector('[data-panel="visuals"]').hidden,
      activeRail: document.querySelector('.rail-tab.is-active')?.dataset.railTab,
      activePanel: document.querySelector('.rail-panel.is-active')?.dataset.railPanel,
      afterTheme: document.body.dataset.theme,
      h2Count: document.querySelectorAll('[data-panel="reading"] h2').length,
    }
  })()`)
  console.log('interactions', JSON.stringify(interactions))
  ws.close()
} finally {
  child.kill()
  await sleep(200)
  try { rmSync(profile, { recursive: true, force: true }) } catch {}
}
