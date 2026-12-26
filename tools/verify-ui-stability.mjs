// Cold-load layout-shift regression probe for the running dev shell.
// It only connects to the existing main page over CDP, reloads each route,
// and reports CLS plus runtime errors. It never activates the window, clicks
// the page, mutates the vault, or visits the VibeFather route.
//
// usage: node tools/verify-ui-stability.mjs [--json] [--threshold=0.01]
//        [--settle-ms=3000] [--port=9222] [route ...]
import { connectCdp, sleep } from './lib/cdp.mjs'

const DEFAULT_ROUTES = [
  '/note',
  '/graph',
  '/tags',
  '/sources',
  '/facts',
  '/studio',
  '/plugins',
  '/metrics',
  '/common',
  '/pack',
  '/settings',
]

const argv = process.argv.slice(2)
const json = argv.includes('--json')
const optionValue = (name, fallback) => {
  const prefix = `--${name}=`
  const found = argv.find((item) => item.startsWith(prefix))
  return found ? found.slice(prefix.length) : fallback
}
const threshold = Number(optionValue('threshold', '0.01'))
const settleMs = Number(optionValue('settle-ms', '3000'))
const port = Number(optionValue('port', process.env.CDP_PORT || '9222'))
const requestedRoutes = argv.filter((item) => !item.startsWith('--'))
const routes = requestedRoutes.length ? requestedRoutes : DEFAULT_ROUTES

if (!Number.isFinite(threshold) || threshold < 0) {
  throw new Error('--threshold must be a non-negative number')
}
if (!Number.isFinite(settleMs) || settleMs < 500) {
  throw new Error('--settle-ms must be at least 500')
}
if (!Number.isInteger(port) || port < 1 || port > 65535) {
  throw new Error('--port must be a valid port')
}

function assertRoute(route) {
  if (!route.startsWith('/') || route.startsWith('//') || route.includes('://')) {
    throw new Error(`route must be a local hash path: ${route}`)
  }
  if (/^\/vibefather(?:\/|$|\?)/i.test(route)) {
    throw new Error('refusing to visit the VibeFather route')
  }
  return route
}

routes.forEach(assertRoute)

// Expected route canonicalization: optional segments resolve to a default
// child route, and plugin workbench entries fall back to /plugins when the
// plugin is unavailable in the current workspace.
const ROUTE_EXPECTATIONS = {
  '/note': (actual) => actual === '/note' || actual.startsWith('/note/'),
  '/settings': (actual) => actual === '/settings' || actual.startsWith('/settings/'),
  '/pack': (actual) => actual === '/pack' || actual === '/plugins',
}

function routeMatches(expected, actual) {
  const accepts = ROUTE_EXPECTATIONS[expected]
  return accepts ? accepts(actual) : actual === expected
}

function isVibefatherUrl(url) {
  const parsed = new URL(url)
  if (parsed.hostname === 'vibefather.ai') return true
  const path = parsed.hash.replace(/^#/, '')
  return /^\/vibefather(?:\/|$|\?)/i.test(path)
}

const targetNeedle = process.env.CDP_TARGET || 'localhost:1420'
const targets = await (await fetch(`http://127.0.0.1:${port}/json/list`)).json()
const mainPage = targets.find(
  (item) =>
    item.type === 'page' &&
    item.url.includes(targetNeedle) &&
    !item.url.includes('whiteboard.html'),
)
if (!mainPage) {
  throw new Error(
    `no main app page on CDP ${port} matching ${targetNeedle}; start the dev app first`,
  )
}

const originalUrl = mainPage.url
const base = new URL(originalUrl)
if (!['localhost', '127.0.0.1'].includes(base.hostname)) {
  throw new Error(`main page must be local, got ${base.origin}`)
}

const cdp = await connectCdp(port)
await cdp.send('Page.enable')
await cdp.send('Runtime.enable')

const injection = await cdp.send('Page.addScriptToEvaluateOnNewDocument', {
  source: `(() => {
    const state = { shifts: [], errors: [] };
    window.__ybUiStability = state;
    try {
      new PerformanceObserver((list) => {
        for (const entry of list.getEntries()) {
          if (entry.hadRecentInput) continue;
          state.shifts.push({
            t: Math.round(entry.startTime),
            v: Math.round(entry.value * 1000000) / 1000000,
            sources: (entry.sources || []).slice(0, 4).map((source) => {
              const node = source.node;
              let desc = node && node.tagName ? node.tagName.toLowerCase() : String(node || '');
              if (node) {
                if (node.id) desc += '#' + node.id;
                if (typeof node.className === 'string' && node.className.trim()) {
                  desc += '.' + node.className.trim().split(/\\s+/).slice(0, 3).join('.');
                }
              }
              const rect = (value) => value ? {
                x: Math.round(value.x),
                y: Math.round(value.y),
                w: Math.round(value.width),
                h: Math.round(value.height),
              } : null;
              return { node: desc, prev: rect(source.previousRect), cur: rect(source.currentRect) };
            }),
          });
        }
      }).observe({ type: 'layout-shift', buffered: true });
    } catch (error) {
      state.errors.push('observer: ' + String(error));
    }
    window.addEventListener('error', (event) => {
      if (state.errors.length < 20) state.errors.push(String(event.message || event));
    });
    window.addEventListener('unhandledrejection', (event) => {
      if (state.errors.length < 20) state.errors.push('rejection: ' + String(event.reason));
    });
  })();`,
})

const results = []
try {
  for (const route of routes) {
    await cdp.evaluate(`location.hash = ${JSON.stringify(`#${route}`)}`).catch(() => undefined)
    await sleep(60)
    await cdp.send('Page.reload', { ignoreCache: true })
    await sleep(140)
    for (let attempt = 0; attempt < 100; attempt += 1) {
      const ready = await cdp
        .evaluate(`document.readyState === 'complete' && !!window.__ybUiStability`)
        .catch(() => false)
      if (ready) break
      await sleep(50)
    }
    await sleep(settleMs)
    const value = await cdp
      .evaluate(`(() => {
        const state = window.__ybUiStability || { shifts: [], errors: [] };
        const cls = state.shifts.reduce((sum, item) => sum + item.v, 0);
        const maxShift = state.shifts.reduce((max, item) => Math.max(max, item.v), 0);
        return {
          actualRoute: location.hash.replace(/^#/, '') || '/',
          cls: Math.round(cls * 1000000) / 1000000,
          maxShift: Math.round(maxShift * 1000000) / 1000000,
          shiftCount: state.shifts.length,
          shifts: state.shifts.slice(0, 8),
          errors: state.errors.slice(0, 8),
          shell: !!document.querySelector('.shell-app, .shell-body, #app > *'),
        };
      })()`)
      .catch((error) => ({
        actualRoute: route,
        cls: 1,
        maxShift: 1,
        shiftCount: 0,
        shifts: [],
        errors: [String(error)],
        shell: false,
      }))
    const ok =
      value.shell &&
      value.errors.length === 0 &&
      routeMatches(route, value.actualRoute) &&
      value.cls <= threshold
    results.push({ expectedRoute: route, ...value, ok })
    if (!json) {
      const status = ok ? 'PASS' : 'FAIL'
      console.log(
        `${status} ${route} cls=${value.cls.toFixed(6)} max=${value.maxShift.toFixed(6)} shifts=${value.shiftCount} errors=${value.errors.length}`,
      )
    }
  }
} finally {
  await cdp.send('Page.removeScriptToEvaluateOnNewDocument', {
    identifier: injection.identifier,
  }).catch(() => undefined)
  if (!isVibefatherUrl(originalUrl)) {
    const originalHash = new URL(originalUrl).hash || '#/note'
    await cdp.evaluate(`location.hash = ${JSON.stringify(originalHash)}`).catch(() => undefined)
    await cdp.send('Page.reload', { ignoreCache: false }).catch(() => undefined)
  }
  cdp.close()
}

const failed = results.filter((item) => !item.ok)
if (json) {
  console.log(JSON.stringify({
    ok: failed.length === 0,
    threshold,
    routes: results,
  }, null, 2))
} else if (failed.length > 0) {
  for (const item of failed) {
    console.log(`\n${item.expectedRoute} details:`)
    if (!routeMatches(item.expectedRoute, item.actualRoute)) {
      console.log(`  actual route: ${item.actualRoute}`)
    }
    if (!item.shell) console.log('  shell did not render')
    for (const error of item.errors) console.log(`  error: ${error}`)
    for (const shift of item.shifts.slice(0, 3)) {
      const sources = shift.sources
        .filter((source) => source.node)
        .map((source) => `${source.node} ${JSON.stringify(source.prev)} -> ${JSON.stringify(source.cur)}`)
        .join('; ')
      console.log(`  shift ${shift.v} @${shift.t}ms: ${sources || '(no sources)'}`)
    }
  }
  console.log(`\n${failed.length}/${results.length} routes failed (threshold ${threshold}).`)
}
if (failed.length > 0) process.exitCode = 1
