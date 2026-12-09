// Records per-frame geometry and layout-shift entries while switching shell
// routes. Development-only diagnostic; it does not change app state beyond
// navigating the hash route.
//
// usage: node tools/probe-panel-jitter.mjs [route ...]
const port = process.env.CDP_PORT || '9222'
const routes = process.argv.slice(2)
if (!routes.length) routes.push('/metrics', '/common', '/gitpane', '/weekpane', '/note')

const version = await (await fetch(`http://127.0.0.1:${port}/json/version`)).json()
const browser = connect(version.webSocketDebuggerUrl)
const targets = await browser.send('Target.getTargets')
const page = targets.targetInfos.find((item) => item.type === 'page' && item.url.includes('localhost:1420'))
if (!page) throw new Error('main page target not found')
const session = await browser.attach(page.targetId)
await session.send('Runtime.enable')

const install = `
(() => {
  window.__panelJitter = { shifts: [], errors: [] };
  try {
    new PerformanceObserver((list) => {
      for (const entry of list.getEntries()) {
        if (entry.hadRecentInput) continue;
        window.__panelJitter.shifts.push({
          t: performance.now(),
          value: entry.value,
          sources: (entry.sources || []).map((s) => ({
            node: s.node && (s.node.id || s.node.className || s.node.nodeName),
            prev: s.previousRect && [s.previousRect.x, s.previousRect.y, s.previousRect.width, s.previousRect.height],
            curr: s.currentRect && [s.currentRect.x, s.currentRect.y, s.currentRect.width, s.currentRect.height],
          })),
        });
      }
    }).observe({ type: 'layout-shift', buffered: true });
  } catch {}
  const originalError = window.onerror;
  window.addEventListener('error', (event) => {
    if (String(event.message).includes('ResizeObserver')) {
      window.__panelJitter.errors.push({
        t: performance.now(),
        message: event.message,
        filename: event.filename || '',
        lineno: event.lineno || 0,
        colno: event.colno || 0,
        stack: (event.error && event.error.stack) || '',
      });
    }
    if (typeof originalError === 'function') originalError.call(window, event.message, event.filename, event.lineno, event.colno, event.error);
  });
})();
`
await session.send('Runtime.evaluate', { expression: install })

for (const route of routes) {
  const expression = `
  (async () => {
    const probe = window.__panelJitter;
    probe.shifts.length = 0;
    probe.errors.length = 0;
    const samples = [];
    const rect = (el) => {
      if (!el) return null;
      const r = el.getBoundingClientRect();
      return [Math.round(r.x * 10) / 10, Math.round(r.y * 10) / 10, Math.round(r.width * 10) / 10, Math.round(r.height * 10) / 10];
    };
    const sample = () => {
      samples.push({
        t: Math.round(performance.now() * 10) / 10,
        body: rect(document.querySelector('.shell-body')),
        main: rect(document.querySelector('.shell-main-frame')),
        view: rect(document.querySelector('.shell-view')),
        overlay: rect(document.querySelector('.plugin-panel-overlay')),
        panel: rect(document.querySelector('.plugin-panel')),
        iframe: rect(document.querySelector('.plugin-panel-iframe')),
        scroll: [document.documentElement.scrollWidth, document.documentElement.clientWidth, document.body.scrollWidth],
      });
    };
    const start = performance.now();
    location.hash = '#${route}';
    await new Promise((resolve) => {
      const tick = () => {
        sample();
        if (performance.now() - start < 1800) requestAnimationFrame(tick);
        else resolve();
      };
      requestAnimationFrame(tick);
    });
    return { route: '${route}', samples, shifts: probe.shifts, errors: probe.errors };
  })()
  `
  const result = await session.send('Runtime.evaluate', {
    expression,
    awaitPromise: true,
    returnByValue: true,
    timeout: 10_000,
  })
  const value = result.result.value
  if (process.env.PANEL_JITTER_SUMMARY === '1') {
    const widths = [...new Set(value.samples.map((sample) => sample.main?.[2]).filter((width) => width != null))]
    const maxShift = value.shifts.reduce((max, shift) => Math.max(max, shift.value), 0)
    const shiftNodes = [...new Set(value.shifts.flatMap((shift) => shift.sources.map((source) => source.node)).filter(Boolean))]
    const shiftWidths = {}
    for (const shift of value.shifts) {
      for (const source of shift.sources) {
        if (!source.node) continue
        const widths = shiftWidths[source.node] ||= []
        if (source.curr && !widths.includes(source.curr[2])) widths.push(source.curr[2])
      }
    }
    const errorFiles = [...new Set(value.errors.map((error) => error.filename || '(main)'))]
    console.log(JSON.stringify({
      route: value.route,
      mainWidths: widths,
      mainWidthChanges: Math.max(0, widths.length - 1),
      shifts: value.shifts.length,
      maxShift: Math.round(maxShift * 10000) / 10000,
      shiftNodes,
      shiftWidths,
      shiftSamples: value.shifts.slice(0, 3),
      resizeObserverErrors: value.errors.length,
      errorFiles,
      errorSamples: value.errors.slice(0, 2),
    }))
  } else {
    console.log(JSON.stringify(value))
  }
}

browser.close()

function connect(url) {
  const ws = new WebSocket(url)
  let nextId = 0
  const pending = new Map()
  ws.addEventListener('message', (event) => {
    const message = JSON.parse(String(event.data))
    if (!message.id || !pending.has(message.id)) return
    const entry = pending.get(message.id)
    pending.delete(message.id)
    if (message.error) entry.reject(new Error(JSON.stringify(message.error)))
    else entry.resolve(message.result)
  })
  const open = new Promise((resolve, reject) => {
    ws.addEventListener('open', resolve, { once: true })
    ws.addEventListener('error', reject, { once: true })
  })
  const send = async (method, params = {}, sessionId) => {
    await open
    return new Promise((resolve, reject) => {
      const id = ++nextId
      pending.set(id, { resolve, reject })
      ws.send(JSON.stringify({ id, method, params, sessionId }))
    })
  }
  return {
    send,
    async attach(targetId) {
      const { sessionId } = await send('Target.attachToTarget', { targetId, flatten: true })
      return { send: (method, params) => send(method, params, sessionId) }
    },
    close: () => ws.close(),
  }
}
