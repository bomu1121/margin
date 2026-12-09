// Measures whether WebView2 gives each plugin iframe its own renderer and
// whether CDP can attribute main-thread time per plugin.
//
// usage: node tools/probe-plugin-attribution.mjs [busyTarget] [busyMs]
//   busyTarget: substring of an iframe URL (default: gitpane.workbench)
//   busyMs:     how long to busy-loop that target (default: 1500)
//
// The probe reports:
//   - renderer process count and CPU time from SystemInfo.getProcessInfo
//   - per-target Performance metrics before/after the busy loop
//
// If only the busy target's TaskDuration/ScriptDuration jumps, per-plugin
// attribution is feasible through CDP. If every iframe jumps together, the
// frames share one renderer and per-target metrics are process-wide.
const port = process.env.CDP_PORT || '9222'
const busyTarget = process.argv[2] || 'gitpane.workbench'
const busyMs = Number(process.argv[3] || 1500)

const version = await (await fetch(`http://127.0.0.1:${port}/json/version`)).json()
const browser = await connect(version.webSocketDebuggerUrl)
const targets = await browser.send('Target.getTargets')
const iframes = targets.targetInfos.filter((info) => info.type === 'iframe')
if (!iframes.length) throw new Error('no iframe targets; open a plugin panel first')

const processesBefore = await browser.send('SystemInfo.getProcessInfo')
const renderersBefore = processesBefore.processInfo.filter((item) => item.type === 'renderer')
console.log(
  JSON.stringify(
    {
      rendererProcessCount: renderersBefore.length,
      renderers: renderersBefore.map((item) => ({
        id: item.id,
        cpuTimeSeconds: round(item.cpuTime),
      })),
      iframeCount: iframes.length,
    },
    null,
    2,
  ),
)

const sessions = []
for (const info of iframes) {
  const session = await browser.attach(info.targetId)
  await session.send('Performance.enable')
  sessions.push({ info, session, before: await readMetrics(session) })
}

const busy = sessions.find((item) => item.info.url.includes(busyTarget))
if (!busy) throw new Error(`no iframe matching ${busyTarget}`)
console.log(`busy loop: ${busy.info.url} for ${busyMs} ms`)
await busy.session.send('Runtime.evaluate', {
  expression: `(() => { const end = performance.now() + ${busyMs}; let n = 0; while (performance.now() < end) n += Math.sqrt(n + 1); return n; })()`,
  returnByValue: true,
  timeout: busyMs + 10_000,
})

const rows = []
for (const item of sessions) {
  const after = await readMetrics(item.session)
  rows.push({
    target: shortUrl(item.info.url),
    taskMs: round((after.TaskDuration - item.before.TaskDuration) * 1000),
    scriptMs: round((after.ScriptDuration - item.before.ScriptDuration) * 1000),
    layoutMs: round((after.LayoutDuration - item.before.LayoutDuration) * 1000),
    heapMiB: round(after.JSHeapUsedSize / 1024 / 1024, 2),
  })
}
const processesAfter = await browser.send('SystemInfo.getProcessInfo')
const renderersAfter = processesAfter.processInfo.filter((item) => item.type === 'renderer')
console.log(JSON.stringify({ busyTarget, rows }, null, 2))
console.log(
  JSON.stringify(
    {
      rendererCountAfter: renderersAfter.length,
      rendererCpuDeltaSeconds: sumRendererDelta(renderersBefore, renderersAfter),
    },
    null,
    2,
  ),
)
browser.close()

async function readMetrics(session) {
  const result = await session.send('Performance.getMetrics')
  return Object.fromEntries(result.metrics.map((metric) => [metric.name, metric.value]))
}

function sumRendererDelta(before, after) {
  const previous = new Map(before.map((item) => [item.id, item.cpuTime]))
  return round(
    after.reduce((total, item) => total + Math.max(0, item.cpuTime - (previous.get(item.id) ?? item.cpuTime)), 0),
    3,
  )
}

function round(value, digits = 1) {
  const factor = 10 ** digits
  return Math.round(Number(value) * factor) / factor
}

function shortUrl(url) {
  try {
    const parsed = new URL(url)
    const plugin = parsed.pathname.split('/').filter(Boolean)[0] || parsed.pathname
    return `${plugin} (${parsed.port})`
  } catch {
    return url.slice(0, 60)
  }
}

async function connect(url) {
  const ws = new WebSocket(url)
  await new Promise((resolve, reject) => {
    ws.addEventListener('open', resolve, { once: true })
    ws.addEventListener('error', reject, { once: true })
  })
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
  const send = (method, params = {}, sessionId) =>
    new Promise((resolve, reject) => {
      const id = ++nextId
      pending.set(id, { resolve, reject })
      ws.send(JSON.stringify({ id, method, params, sessionId }))
    })
  return {
    send,
    async attach(targetId) {
      const { sessionId } = await send('Target.attachToTarget', { targetId, flatten: true })
      return {
        send: (method, params) => send(method, params, sessionId),
      }
    },
    close: () => ws.close(),
  }
}
