// First-paint probe for the ResourcePane workbench, against a running dev app.
//
// Start the app with CDP first:
//   npm run dev:quiet        (opens --remote-debugging-port=9222)
// then:
//   node tools/measure-first-paint.mjs          # warm host, cold plugin frame
//   node tools/measure-first-paint.mjs --cold   # full app reload on /metrics
//
// The plugin reports its own timeline via window.__rpTrace(); this script also
// polls the host DOM so host handoff and plugin work can be separated.
//
// Numbers are dev-machine wall clock. The iframe document start is estimated
// from the first poll that saw the frame minus the plugin's first trace entry.

import { connectCdp, sleep } from './lib/cdp.mjs'

const cdp = await connectCdp(9222)
await cdp.send('Page.enable')
await cdp.send('Runtime.enable')
await cdp.send('Target.setDiscoverTargets', { discover: true })

const cold = process.argv.includes('--cold')

async function hostState() {
  try {
    return await cdp.evaluate(`(() => {
      const layer = document.querySelector('.shell-metrics-layer')
      if (!layer) return { mounted: false }
      const boot = layer.querySelector('.resourcepane-boot')
      const iframe = layer.querySelector('iframe')
      return {
        mounted: true,
        boot: Boolean(boot),
        overlay: Boolean(boot && boot.classList.contains('is-overlay')),
        iframe: Boolean(iframe),
      }
    })()`)
  } catch {
    return { mounted: false }
  }
}

async function iframeTrace() {
  const targets = await cdp.send('Target.getTargets')
  const frame = targets.targetInfos.find(
    (target) => target.type === 'iframe' && target.url.includes('resourcepane.workbench'),
  )
  if (!frame) return null
  const attached = await cdp.send('Target.attachToTarget', { targetId: frame.targetId, flatten: true })
  const sessionId = attached.sessionId
  try {
    const result = await cdp.send(
      'Runtime.evaluate',
      { expression: 'window.__rpTrace ? window.__rpTrace() : null', returnByValue: true },
      sessionId,
    )
    return result.result?.value ?? null
  } finally {
    await cdp.send('Target.detachFromTarget', { sessionId }).catch(() => {})
  }
}

let wallStart = 0
if (cold) {
  await cdp.evaluate(`window.location.hash = '#/metrics'`)
  wallStart = Date.now()
  await cdp.send('Page.reload', { ignoreCache: true })
} else {
  await cdp.evaluate(`window.location.hash = '#/note'`)
  await sleep(400)
  await cdp.send('Page.reload', { ignoreCache: true })
  await sleep(2_500)
  wallStart = Date.now()
  await cdp.evaluate(`window.location.hash = '#/metrics'`)
}

const events = []
let last = ''
let firstFrameAt = 0
for (let i = 0; i < 600; i += 1) {
  const state = await hostState()
  const key = JSON.stringify(state)
  if (key !== last) {
    last = key
    const at = Date.now() - wallStart
    if (state.iframe && !firstFrameAt) firstFrameAt = at
    events.push({ at, ...state })
  }
  if (state.mounted && state.iframe && !state.overlay && events.length > 1) {
    await sleep(900)
    break
  }
  await sleep(25)
}

const trace = await iframeTrace()
const lines = []
lines.push(`host timeline (ms after ${cold ? 'reload' : 'route switch'}):`)
for (const event of events) {
  const parts = [event.mounted ? 'mounted' : 'unmounted']
  if (event.boot) parts.push(event.overlay ? 'boot-overlay' : 'boot-inline')
  if (event.iframe) parts.push('iframe')
  lines.push(`  ${String(event.at).padStart(6)}  ${parts.join(' + ')}`)
}
if (trace?.length) {
  lines.push('plugin timeline (ms since iframe document start):')
  for (const entry of trace) {
    if (entry.name === 'rpc') {
      lines.push(`  ${String(entry.at).padStart(8)}  rpc ${entry.detail?.name} ${entry.detail?.ms}ms`)
      continue
    }
    if (entry.name === 'app' || entry.name === 'render' || entry.name === 'commit') {
      // Keep the first of each; later renders are the 2s snapshot interval.
      if (trace.find((item) => item.name === entry.name) !== entry) continue
    }
    const detail = entry.detail ? ` ${JSON.stringify(entry.detail)}` : ''
    lines.push(`  ${String(entry.at).padStart(8)}  ${entry.name}${detail}`)
  }
  const painted = trace.find((entry) => entry.name === 'painted')
  if (painted && firstFrameAt) {
    // The iframe element is created (and its document starts navigating on the
    // next task) right around the first poll that saw it.
    lines.push(`estimated iframe document start: ~${Math.round(firstFrameAt)} ms`)
    lines.push(`route -> painted: ~${Math.round(firstFrameAt + painted.at)} ms`)
  }
} else {
  const targets = await cdp.send('Target.getTargets')
  lines.push('plugin timeline unavailable; targets:')
  for (const target of targets.targetInfos) lines.push(`  ${target.type}  ${target.url}`)
}
console.log(lines.join('\n'))
cdp.close()
