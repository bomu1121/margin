// Reopening GitPane must not re-create (or re-load) its iframe. This probe runs
// the real shell against the built plugin site in headless Edge, with the
// Tauri bridge stubbed, and asserts:
//   1. the iframe survives a /note -> /gitpane round trip with the same frameId
//   2. no boot skeleton is rendered on re-entry
//   3. the iframe element exists in every sampled animation frame
// No visible window is created; the profile is temporary and deleted.
import { spawn } from 'node:child_process'
import fs from 'node:fs'
import http from 'node:http'
import os from 'node:os'
import path from 'node:path'

const SITE = path.resolve('D:/Develop/gitpane/site')
const delay = (ms) => new Promise((resolve) => setTimeout(resolve, ms))
const MIME = {
  '.html': 'text/html; charset=utf-8',
  '.css': 'text/css; charset=utf-8',
  '.js': 'text/javascript; charset=utf-8',
  '.svg': 'image/svg+xml',
  '.png': 'image/png',
  '.woff2': 'font/woff2',
  '.woff': 'font/woff',
  '.json': 'application/json',
}

function edgePath() {
  return [
    'C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe',
    'C:/Program Files/Microsoft/Edge/Application/msedge.exe',
    'C:/Program Files/Google/Chrome/Application/chrome.exe',
  ].find((candidate) => fs.existsSync(candidate))
}

function assert(condition, message) {
  if (!condition) throw new Error(message)
}

async function main() {
  const server = http.createServer((req, res) => {
    const url = new URL(req.url, 'http://x')
    const rel = decodeURIComponent(url.pathname).replace(/^\/+/, '')
    const file = path.join(SITE, rel)
    if (!file.startsWith(SITE) || !fs.existsSync(file) || !fs.statSync(file).isFile()) {
      res.writeHead(404)
      res.end('not found')
      return
    }
    res.writeHead(200, {
      'content-type': MIME[path.extname(file).toLowerCase()] || 'application/octet-stream',
      'cache-control': 'no-store',
    })
    res.end(fs.readFileSync(file))
  })
  await new Promise((resolve) => server.listen(0, '127.0.0.1', resolve))
  const siteUrl = 'http://127.0.0.1:' + server.address().port + '/index.html'

  const repos = [
    { id: 'r1', name: 'alpha', path: 'D:/work/alpha', branch: 'main', head: 'a1', upstream: 'origin/main', ahead: 1, behind: 0, staged: 1, unstaged: 1, untracked: 0, changed: 2, detached: false, error: '' },
    { id: 'r2', name: 'beta', path: 'D:/work/beta', branch: 'dev', head: 'b1', upstream: 'origin/dev', ahead: 0, behind: 2, staged: 0, unstaged: 1, untracked: 0, changed: 1, detached: false, error: '' },
  ]
  const files = [
    { path: 'src/main.ts', origPath: '', index: 'M', worktree: ' ', untracked: false, conflicted: false, kind: 'modified' },
    { path: 'README.md', origPath: '', index: ' ', worktree: 'M', untracked: false, conflicted: false, kind: 'modified' },
  ]

  const profile = fs.mkdtempSync(path.join(os.tmpdir(), 'yb-gitpane-'))
  const child = spawn(
    edgePath(),
    [
      '--headless=new', '--disable-gpu', '--no-first-run', '--no-default-browser-check',
      '--disable-extensions', '--disable-background-networking', '--mute-audio',
      '--remote-debugging-port=0', '--user-data-dir=' + profile, '--window-size=1480,940',
      'about:blank',
    ],
    { stdio: 'ignore', windowsHide: true },
  )

  const activeFile = path.join(profile, 'DevToolsActivePort')
  let portText = ''
  for (let i = 0; i < 200; i++) {
    if (fs.existsSync(activeFile)) {
      portText = fs.readFileSync(activeFile, 'utf8')
      break
    }
    await delay(100)
  }
  assert(portText, 'Edge did not expose a DevTools port')
  const debugPort = Number(portText.split(/\r?\n/)[0])
  const targets = await (await fetch('http://127.0.0.1:' + debugPort + '/json/list')).json()
  const page = targets.find((target) => target.type === 'page')
  const socket = new WebSocket(page.webSocketDebuggerUrl)
  await new Promise((resolve, reject) => {
    socket.addEventListener('open', resolve, { once: true })
    socket.addEventListener('error', reject, { once: true })
  })

  let seq = 0
  const pending = new Map()
  socket.addEventListener('message', (event) => {
    const message = JSON.parse(String(event.data))
    if (!message.id) return
    const entry = pending.get(message.id)
    if (!entry) return
    pending.delete(message.id)
    if (message.error) entry.reject(new Error(JSON.stringify(message.error)))
    else entry.resolve(message.result)
  })
  const send = (method, params = {}, sessionId) => {
    const id = ++seq
    socket.send(JSON.stringify({ id, method, params, ...(sessionId ? { sessionId } : {}) }))
    return new Promise((resolve, reject) => pending.set(id, { resolve, reject }))
  }
  const evaluate = (expression) =>
    send('Runtime.evaluate', { expression, returnByValue: true, awaitPromise: true }).then((result) => {
      if (result.exceptionDetails) throw new Error(result.exceptionDetails.text)
      return result.result?.value
    })

  await send('Page.enable')
  await send('Runtime.enable')

  const plugin = {
    id: 'gitpane.workbench', name: 'GitPane', version: '0.1.1', apiVersion: 2,
    description: '多仓库 Git 工作台', author: 'yebian', homepage: '', repository: '',
    license: 'MIT', features: [], icon: '', screenshots: [], main: '',
    permissions: ['git:read', 'git:write'], grantedPermissions: ['git:read', 'git:write'],
    enabled: true, needsPermission: false, settings: [], settingsValues: {},
    commands: [],
    panels: [{ id: 'workbench', title: 'GitPane', url: 'https://gitpane.invalid/', local: 'index.html', width: 1480, height: 940, fields: [], context: 'git-workbench' }],
  }

  await send('Page.addScriptToEvaluateOnNewDocument', {
    source: `
      try {
        localStorage.setItem('yebian.theme.palette', 'neutral')
        localStorage.setItem('yebian.theme.mode', 'light')
      } catch (error) {}
      (function () {
        var plugin = ${JSON.stringify(plugin)};
        var siteUrl = ${JSON.stringify(siteUrl)};
        var repos = ${JSON.stringify(repos)};
        var files = ${JSON.stringify(files)};
        function statusFor(id) {
          var repo = repos.find(function (item) { return item.id === id }) || repos[0];
          return Object.assign({}, repo, { files: files, operation: '' });
        }
        window.__called = [];
        function invoke(cmd, args) {
          window.__called.push(cmd);
          if (cmd === 'plugins_list') return Promise.resolve([plugin]);
          if (cmd === 'plugins_site_url') return Promise.resolve(siteUrl);
          if (cmd === 'get_vault') return Promise.resolve(null);
          if (cmd === 'list_notes') return Promise.resolve([]);
          if (cmd === 'list_folders') return Promise.resolve([]);
          if (cmd === 'get_stats') return Promise.resolve({ notes: 0, annotations: 0, vault: null });
          if (cmd === 'get_index_status') return Promise.resolve({ state: 'idle', done: 0, total: 0 });
          if (cmd === 'production_list' || cmd === 'list_artifacts') return Promise.resolve([]);
          if (cmd === 'gitpane_rpc') {
            var method = args && args.method;
            var params = (args && args.params) || {};
            if (method === 'summary' || method === 'listRepos') return Promise.resolve(repos);
            if (method === 'status') return Promise.resolve(statusFor(params.id));
            if (method === 'log') return Promise.resolve([]);
            if (method === 'branches') return Promise.resolve([]);
            return Promise.resolve(null);
          }
          return Promise.resolve(null);
        }
        window.__TAURI_INTERNALS__ = {
          invoke: invoke,
          transformCallback: function () { return 0 },
          unregisterCallback: function () {},
          metadata: { currentWindow: { label: 'main' }, currentWebview: { label: 'main' } },
        };
      })();
    `,
  })

  const childFrameId = async () => {
    // The plugin iframe is cross-origin, so Edge keeps it in its own target and
    // Page.getFrameTree only reports the top document.
    const { targetInfos } = await send('Target.getTargets')
    const frame = targetInfos.find(
      (target) => target.type === 'iframe' && target.url.includes('127.0.0.1') && target.url.includes('/index.html'),
    )
    return frame ? frame.targetId : ''
  }

  await send('Page.navigate', { url: 'http://localhost:1420/#/note' })
  await delay(3000)
  assert(await evaluate("!!document.querySelector('button[aria-label=\"GitPane\"]')"), 'GitPane rail entry missing')

  await evaluate("document.querySelector('button[aria-label=\"GitPane\"]').click(); 1")
  for (let i = 0; i < 60; i++) {
    const ready = await evaluate("!!document.querySelector('.plugin-panel-iframe') && !document.querySelector('.gitpane-boot')")
    if (ready) break
    await delay(100)
  }
  const firstFrame = await childFrameId()
  if (!firstFrame) {
    console.log('hash', await evaluate('location.hash'))
    console.log('calls', JSON.stringify(await evaluate('window.__called')))
    console.log('state', await evaluate("(document.querySelector('.plugin-workbench-view')?.innerText || '').replace(/\\s+/g, ' ').slice(0, 200)"))
    console.log('iframe', await evaluate('!!document.querySelector(\'.plugin-panel-iframe\')'))
    console.log('tree', JSON.stringify(await send('Page.getFrameTree')).slice(0, 1200))
    console.log('targets', JSON.stringify(await send('Target.getTargets')).slice(0, 1200))
  }
  assert(firstFrame, 'plugin iframe never loaded')
  console.log('first open frame', firstFrame)

  const attached = await send('Target.attachToTarget', { targetId: firstFrame, flatten: true })
  const childSession = attached.sessionId
  const evaluateInChild = (expression) =>
    send('Runtime.evaluate', { expression, returnByValue: true }, childSession).then((result) => result.result?.value)
  const childState = async () =>
    JSON.parse(
      await evaluateInChild(`JSON.stringify({
        repos: document.querySelectorAll('.gp-repo').length,
        skeleton: !!document.querySelector('.gp-skeleton'),
        main: !!document.querySelector('.gp-main'),
        boot: !!document.querySelector('.gp-rail-skeleton'),
      })`),
    )
  for (let i = 0; i < 40; i++) {
    if ((await childState()).repos > 0) break
    await delay(100)
  }
  const before = await childState()
  assert(before.repos === 2 && !before.skeleton && before.main, 'plugin did not settle before the round trip: ' + JSON.stringify(before))

  await evaluate("document.querySelector('button[aria-label=\"文溯 · 回到笔记\"]').click(); 1")
  await delay(900)
  assert((await evaluate('location.hash')) === '#/note', 'did not return to the note route')
  assert(await evaluate("!!document.querySelector('.plugin-panel-iframe')"), 'iframe was destroyed on close')

  await evaluate(`
    window.__samples = [];
    window.__t0 = performance.now();
    (function loop() {
      var section = document.querySelector('.plugin-workbench-view');
      window.__samples.push({
        t: Math.round(performance.now() - window.__t0),
        boot: !!document.querySelector('.gitpane-boot'),
        iframe: !!document.querySelector('.plugin-panel-iframe'),
        hidden: section ? getComputedStyle(section).display === 'none' : true,
      });
      if (performance.now() - window.__t0 < 1500) requestAnimationFrame(loop);
    })();
    1
  `)
  await evaluate("document.querySelector('button[aria-label=\"GitPane\"]').click(); 1")
  await delay(1700)

  const samples = JSON.parse(await evaluate('JSON.stringify(window.__samples || [])'))
  const secondFrame = await childFrameId()
  assert(samples.length > 20, 'reopen timeline was not sampled')
  const booted = samples.filter((sample) => sample.boot)
  const missing = samples.filter((sample) => !sample.iframe)
  assert(!booted.length, 'boot skeleton appeared on reopen: ' + JSON.stringify(booted.slice(0, 3)))
  assert(!missing.length, 'iframe element disappeared during reopen: ' + JSON.stringify(missing.slice(0, 3)))
  assert(secondFrame === firstFrame, 'iframe was re-created: ' + firstFrame + ' -> ' + secondFrame)

  const visible = samples.filter((sample) => !sample.hidden).length
  const after = await childState()
  assert(
    after.repos === before.repos && !after.skeleton && after.main && !after.boot,
    'reopened panel re-entered the skeleton: ' + JSON.stringify(after),
  )
  console.log('reopen frames', samples.length, 'visible', visible)
  console.log('child before', JSON.stringify(before), 'after', JSON.stringify(after))
  console.log('frame stayed', secondFrame)
  console.log('OK: reopen keeps the same iframe and never shows the boot skeleton')

  socket.close()
  child.kill()
  await new Promise((resolve) => child.once('exit', resolve))
  server.close()
  await delay(300)
  try { fs.rmSync(profile, { recursive: true, force: true }) } catch {}
}

main().catch((error) => {
  console.error(error)
  process.exit(1)
})
