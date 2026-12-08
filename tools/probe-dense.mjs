import { spawn } from 'node:child_process'
import fs from 'node:fs'
import http from 'node:http'
import os from 'node:os'
import path from 'node:path'

const OUT = process.env.OUT || path.join(process.cwd(), 'shots', 'tmp-dense')
const delay = (ms) => new Promise((r) => setTimeout(r, ms))
const mime = (p) => ({ '.html': 'text/html; charset=utf-8', '.css': 'text/css; charset=utf-8', '.js': 'text/javascript; charset=utf-8', '.svg': 'image/svg+xml', '.png': 'image/png', '.woff2': 'font/woff2', '.woff': 'font/woff', '.json': 'application/json' }[path.extname(p).toLowerCase()] || 'application/octet-stream')
const SITE = 'C:/Users/Admin（无密码）/AppData/Roaming/com.yebian.notes/plugins/gitpane.workbench'
const SLOW_JS = Number(process.env.SLOW_JS || 350)

function edgePath() {
  return ['C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe', 'C:/Program Files/Microsoft/Edge/Application/msedge.exe', 'C:/Program Files/Google/Chrome/Application/chrome.exe'].find((p) => fs.existsSync(p))
}

async function main() {
  fs.rmSync(OUT, { recursive: true, force: true })
  fs.mkdirSync(OUT, { recursive: true })
  const server = http.createServer((req, res) => {
    const url = new URL(req.url, 'http://x')
    let rel = decodeURIComponent(url.pathname)
    if (!rel.startsWith('/plugin-site/')) { res.writeHead(404); res.end(); return }
    rel = rel.slice('/plugin-site/'.length)
    const file = path.join(SITE, rel)
    if (!fs.existsSync(file) || !fs.statSync(file).isFile()) { res.writeHead(404); res.end('nope'); return }
    const body = fs.readFileSync(file)
    const type = mime(file)
    const wait = /\.js$/.test(file) ? SLOW_JS : 0
    setTimeout(() => {
      res.writeHead(200, { 'content-type': type, 'cache-control': 'no-store' })
      res.end(body)
    }, wait)
  })
  await new Promise((r) => server.listen(0, '127.0.0.1', r))
  const siteUrl = 'http://127.0.0.1:' + server.address().port + '/plugin-site/site/index.html'

  const profile = fs.mkdtempSync(path.join(os.tmpdir(), 'yb-dense-'))
  const child = spawn(edgePath(), ['--headless=new', '--disable-gpu', '--no-first-run', '--no-default-browser-check', '--disable-extensions', '--disable-background-networking', '--mute-audio', '--remote-debugging-port=0', '--user-data-dir=' + profile, '--window-size=1480,940', 'about:blank'], { stdio: 'ignore', windowsHide: true })
  const active = path.join(profile, 'DevToolsActivePort')
  let portFile = ''
  for (let i = 0; i < 200; i++) { if (fs.existsSync(active)) { portFile = fs.readFileSync(active, 'utf8'); break } await delay(100) }
  const dbg = Number(portFile.split(/\r?\n/)[0])
  const list = await (await fetch('http://127.0.0.1:' + dbg + '/json/list')).json()
  const page = list.find((x) => x.type === 'page')
  const socket = new WebSocket(page.webSocketDebuggerUrl)
  await new Promise((r, j) => { socket.addEventListener('open', r, { once: true }); socket.addEventListener('error', j, { once: true }) })
  let seq = 0
  const pending = new Map()
  socket.addEventListener('message', (ev) => {
    const msg = JSON.parse(String(ev.data))
    if (!msg.id) return
    const p = pending.get(msg.id)
    if (!p) return
    pending.delete(msg.id)
    msg.error ? p.reject(new Error(JSON.stringify(msg.error))) : p.resolve(msg.result)
  })
  const send = (method, params = {}) => { const id = ++seq; socket.send(JSON.stringify({ id, method, params })); return new Promise((res, rej) => pending.set(id, { resolve: res, reject: rej })) }
  const evalJs = (expr) => send('Runtime.evaluate', { expression: expr, returnByValue: true, awaitPromise: true }).then((r) => r.result?.value)

  await send('Page.enable')
  await send('Runtime.enable')

  const plugin = {
    id: 'gitpane.workbench', name: 'GitPane', version: '0.1.1', apiVersion: 2,
    description: '', author: 'yebian', homepage: '', repository: '', license: 'MIT',
    features: [], icon: '', screenshots: [], main: '',
    permissions: ['git:read', 'git:write'], grantedPermissions: ['git:read', 'git:write'],
    enabled: true, needsPermission: false, settings: [], settingsValues: {}, commands: [],
    panels: [{ id: 'workbench', title: 'GitPane', url: 'https://gitpane.invalid/', local: 'index.html', width: 1480, height: 940, fields: [], context: 'git-workbench' }],
  }
  await send('Page.addScriptToEvaluateOnNewDocument', {
    source: `
      try { localStorage.setItem('yebian.theme.palette', 'warm'); localStorage.setItem('yebian.theme.mode', 'dark') } catch (e) {}
      (function () {
        var plugin = ${JSON.stringify(plugin)};
        var siteUrl = ${JSON.stringify(siteUrl)};
        function invoke(cmd) {
          if (cmd === 'plugins_list') return Promise.resolve([plugin]);
          if (cmd === 'plugins_site_url') return Promise.resolve(siteUrl);
          if (cmd === 'list_notes' || cmd === 'list_folders' || cmd === 'production_list' || cmd === 'list_artifacts') return Promise.resolve([]);
          if (cmd === 'get_stats') return Promise.resolve({ notes: 0, annotations: 0, vault: null });
          if (cmd === 'get_index_status') return Promise.resolve({ state: 'idle' });
          return Promise.resolve(null);
        }
        window.__TAURI_INTERNALS__ = { invoke: invoke, transformCallback: function () { return 0 }, unregisterCallback: function () {}, metadata: { currentWindow: { label: 'main' }, currentWebview: { label: 'main' } } };
      })();
    `,
  })

  await send('Page.navigate', { url: 'http://localhost:1420/#/note' })
  await delay(3000)
  await evalJs(`document.querySelector('button[aria-label="GitPane"]').click(); 1`)
  await delay(2500)
  await evalJs(`document.querySelector('button[aria-label="文溯 · 回到笔记"]').click(); 1`)
  await delay(1000)

  await evalJs(`window.__t0 = performance.now(); 1`)
  await evalJs(`document.querySelector('button[aria-label="GitPane"]').click(); 1`)
  const shots = []
  for (let i = 0; i < 45; i++) {
    const data = await send('Page.captureScreenshot', { format: 'png', captureBeyondViewport: false })
    const t = await evalJs('Math.round(performance.now()-window.__t0)')
    const name = String(i).padStart(2, '0') + '.png'
    fs.writeFileSync(path.join(OUT, name), Buffer.from(data.data, 'base64'))
    const state = await evalJs(`(function(){var b=document.querySelector('.gitpane-boot');return {boot:!!b,iframe:!!document.querySelector('.plugin-panel-iframe')}})()`)
    shots.push({ name, t, boot: state.boot, iframe: state.iframe })
    await delay(20)
  }
  fs.writeFileSync(path.join(OUT, 'shots.json'), JSON.stringify(shots, null, 1))
  for (const s of shots) console.log(s.name, s.t + 'ms', 'boot=' + s.boot, 'iframe=' + s.iframe)

  socket.close()
  child.kill()
  await new Promise((r) => child.once('exit', r))
  server.close()
  await delay(300)
  try { fs.rmSync(profile, { recursive: true, force: true }) } catch (e) {}
}
main().catch((e) => { console.error(e); process.exit(1) })
