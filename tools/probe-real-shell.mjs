import { spawn } from 'node:child_process'
import fs from 'node:fs'
import http from 'node:http'
import os from 'node:os'
import path from 'node:path'

const OUT = process.env.OUT || path.join(process.cwd(), 'shots', 'tmp-shell')
const delay = (ms) => new Promise((r) => setTimeout(r, ms))
const mime = (p) => ({ '.html': 'text/html; charset=utf-8', '.css': 'text/css; charset=utf-8', '.js': 'text/javascript; charset=utf-8', '.svg': 'image/svg+xml', '.png': 'image/png', '.woff2': 'font/woff2', '.woff': 'font/woff', '.json': 'application/json' }[path.extname(p).toLowerCase()] || 'application/octet-stream')
const SITE = 'C:/Users/Admin（无密码）/AppData/Roaming/com.yebian.notes/plugins/gitpane.workbench'

function edgePath() {
  return ['C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe', 'C:/Program Files/Microsoft/Edge/Application/msedge.exe', 'C:/Program Files/Google/Chrome/Application/chrome.exe'].find((p) => fs.existsSync(p))
}

async function main() {
  fs.rmSync(OUT, { recursive: true, force: true })
  fs.mkdirSync(OUT, { recursive: true })

  const server = http.createServer((req, res) => {
    const url = new URL(req.url, 'http://x')
    let rel = decodeURIComponent(url.pathname)
    if (rel.startsWith('/plugin-site/')) {
      rel = rel.slice('/plugin-site/'.length)
      const file = path.join(SITE, rel)
      if (!fs.existsSync(file) || !fs.statSync(file).isFile()) { res.writeHead(404); res.end('nope'); return }
      res.writeHead(200, { 'content-type': mime(file), 'cache-control': /\.html$/.test(file) ? 'no-cache' : 'public, max-age=60' })
      res.end(fs.readFileSync(file))
      return
    }
    res.writeHead(404); res.end('nope')
  })
  await new Promise((r) => server.listen(0, '127.0.0.1', r))
  const siteUrl = 'http://127.0.0.1:' + server.address().port + '/plugin-site/site/index.html'

  const profile = fs.mkdtempSync(path.join(os.tmpdir(), 'yb-shell-'))
  const child = spawn(edgePath(), ['--headless=new', '--disable-gpu', '--no-first-run', '--no-default-browser-check', '--disable-extensions', '--disable-background-networking', '--mute-audio', '--remote-debugging-port=0', '--user-data-dir=' + profile, '--window-size=1480,940', 'about:blank'], { stdio: 'ignore', windowsHide: true })
  const active = path.join(profile, 'DevToolsActivePort')
  let portFile = ''
  for (let i = 0; i < 200; i++) { if (fs.existsSync(active)) { portFile = fs.readFileSync(active, 'utf8'); break } await delay(100) }
  if (!portFile) throw new Error('no devtools port')
  const dbg = Number(portFile.split(/\r?\n/)[0])
  const list = await (await fetch('http://127.0.0.1:' + dbg + '/json/list')).json()
  const page = list.find((x) => x.type === 'page')
  const socket = new WebSocket(page.webSocketDebuggerUrl)
  await new Promise((r, j) => { socket.addEventListener('open', r, { once: true }); socket.addEventListener('error', j, { once: true }) })
  let seq = 0
  const pending = new Map()
  const listeners = new Map()
  socket.addEventListener('message', (ev) => {
    const msg = JSON.parse(String(ev.data))
    if (msg.id) { const p = pending.get(msg.id); if (p) { pending.delete(msg.id); msg.error ? p.reject(new Error(JSON.stringify(msg.error))) : p.resolve(msg.result) } return }
    const fn = listeners.get(msg.method)
    if (fn) fn(msg.params)
  })
  const send = (method, params = {}) => { const id = ++seq; socket.send(JSON.stringify({ id, method, params })); return new Promise((res, rej) => pending.set(id, { resolve: res, reject: rej })) }
  const evalJs = (expr) => send('Runtime.evaluate', { expression: expr, returnByValue: true, awaitPromise: true }).then((r) => { if (r.exceptionDetails) throw new Error(r.exceptionDetails.text + ' ' + (r.exceptionDetails.exception?.description || '')); return r.result?.value })

  await send('Page.enable')
  await send('Runtime.enable')

  const logs = []
  listeners.set('Runtime.consoleAPICalled', (p) => logs.push(p.type + ': ' + (p.args || []).map((a) => a.value || a.description || '').join(' ').slice(0, 160)))
  listeners.set('Runtime.exceptionThrown', (p) => logs.push('EXC: ' + (p.exceptionDetails?.exception?.description || p.exceptionDetails?.text || '').slice(0, 200)))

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
        localStorage.setItem('yebian.theme.palette', 'warm')
        localStorage.setItem('yebian.theme.mode', 'dark')
      } catch (error) {}
      (function () {
        var plugin = ${JSON.stringify(plugin)};
        var siteUrl = ${JSON.stringify(siteUrl)};
        function invoke(cmd, args) {
          if (cmd === 'plugins_list') return Promise.resolve([plugin]);
          if (cmd === 'plugins_site_url') return Promise.resolve(siteUrl);
          if (cmd === 'get_vault') return Promise.resolve(null);
          if (cmd === 'list_notes') return Promise.resolve([]);
          if (cmd === 'list_folders') return Promise.resolve([]);
          if (cmd === 'get_stats') return Promise.resolve({ notes: 0, annotations: 0, vault: null });
          if (cmd === 'get_index_status') return Promise.resolve({ state: 'idle', done: 0, total: 0 });
          if (cmd === 'production_list' || cmd === 'list_artifacts') return Promise.resolve([]);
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

  let frames = 0
  const index = []
  listeners.set('Page.screencastFrame', async (p) => {
    frames += 1
    const name = String(frames).padStart(3, '0') + '.png'
    fs.writeFileSync(path.join(OUT, name), Buffer.from(p.data, 'base64'))
    index.push(name)
    await send('Page.screencastFrameAck', { sessionId: p.sessionId }).catch(() => {})
  })

  await send('Page.navigate', { url: 'http://localhost:1420/#/note' })
  await delay(3500)
  console.log('route', await evalJs('location.hash'))
  console.log('rail', await evalJs('!!document.querySelector(\'button[aria-label="GitPane"]\')'))

  await evalJs(`document.querySelector('button[aria-label="GitPane"]').click(); 1`)
  await delay(2000)
  console.log('after first enter', await evalJs('location.hash'), await evalJs('!!document.querySelector(".plugin-panel-iframe")'))

  await evalJs(`document.querySelector('button[aria-label="文溯 · 回到笔记"]').click(); 1`)
  await delay(1200)
  console.log('back', await evalJs('location.hash'), await evalJs('!!document.querySelector(".plugin-panel-iframe")'))

  // sample DOM timeline across the second entry
  await evalJs(`
    window.__t0 = performance.now();
    window.__samples = [];
    (function loop() {
      var boot = document.querySelector('.gitpane-boot');
      var iframe = document.querySelector('.plugin-panel-iframe');
      var overlay = document.querySelector('.plugin-panel-loading');
      var section = document.querySelector('.plugin-workbench-view');
      window.__samples.push({
        t: Math.round(performance.now() - window.__t0),
        boot: !!boot,
        iframe: !!iframe,
        overlay: !!overlay,
        text: (section ? section.innerText : '').replace(/\\s+/g, ' ').trim().slice(0, 60),
        nodes: section ? section.querySelectorAll('*').length : 0
      });
      if (performance.now() - window.__t0 < 2000) requestAnimationFrame(loop);
    })();
    1
  `)
  await send('Page.startScreencast', { format: 'png', everyNthFrame: 1 })
  await evalJs(`document.querySelector('button[aria-label="GitPane"]').click(); 1`)
  await delay(2200)
  await send('Page.stopScreencast').catch(() => {})

  const samples = await evalJs('JSON.stringify(window.__samples||[])')
  fs.writeFileSync(path.join(OUT, 'samples.json'), samples || '[]')
  const rows = JSON.parse(samples || '[]')
  console.log('samples', rows.length)
  for (const r of rows) console.log(r.t + 'ms boot=' + r.boot + ' iframe=' + r.iframe + ' overlay=' + r.overlay + ' nodes=' + r.nodes + ' text="' + r.text + '"')

  socket.close()
  child.kill()
  await new Promise((r) => child.once('exit', r))
  server.close()
  await delay(400)
  try { fs.rmSync(profile, { recursive: true, force: true }) } catch (error) {}
  console.log('frames', frames)
  console.log('LOGS', logs.slice(0, 10).join(' | '))
}
main().catch((e) => { console.error(e); process.exit(1) })
