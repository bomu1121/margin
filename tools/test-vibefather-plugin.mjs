#!/usr/bin/env node
// Headless smoke test for the built-in VibeFather workbench panel.
// Serves the panel plus a tiny host-protocol harness, then drives it through
// headless Edge: tutorial jump, one-click start, logs, add-project modal and
// narrow viewport overflow checks. No Tauri app or network is required.

import { spawn } from 'node:child_process'
import fs from 'node:fs'
import http from 'node:http'
import os from 'node:os'
import path from 'node:path'

const siteDir = path.resolve('src-tauri/plugins/examples/vibefather.workbench/site')
const delay = (ms) => new Promise((resolve) => setTimeout(resolve, ms))
const mime = (file) => ({
  '.html': 'text/html; charset=utf-8',
  '.css': 'text/css; charset=utf-8',
  '.js': 'text/javascript; charset=utf-8',
}[path.extname(file).toLowerCase()] || 'application/octet-stream')

function edgePath() {
  return [
    'C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe',
    'C:/Program Files/Microsoft/Edge/Application/msedge.exe',
    'C:/Program Files/Google/Chrome/Application/chrome.exe',
  ].find((candidate) => fs.existsSync(candidate))
}

function assert(condition, message) {
  if (!condition) throw new Error(`ASSERT: ${message}`)
}

const harness = `<!doctype html>
<html lang="zh-CN"><head><meta charset="utf-8"><style>html,body{margin:0;height:100%;overflow:hidden}iframe{border:0;width:100vw;height:100vh;display:block}</style></head>
<body><iframe id="pane"></iframe><script>
const iframe = document.getElementById('pane')
const projects = [
  { id: 'p1', name: 'AI 对话工作台', description: '本地运行的 AI 对话示例项目', intro: '一个用来演示项目介绍直接显示在项目页的示例。\\n\\n- 支持流式对话\\n- 本地保存会话', noteId: 'note-t1', noteTitle: '从零搭建 AI 对话工作台', sourceUrl: 'https://example.com/demo', folder: 'D:/sandbox/ai-chat', recipe: { kind: 'package-script', runner: 'npm', script: 'dev', entry: '' }, createdAt: 1, updatedAt: 2, exists: true, needsInstall: false, recipeReady: true },
  { id: 'p2', name: '静态落地页', description: '单文件 HTML 项目', noteId: 'note-t2', noteTitle: 'AI 内容页教程', sourceUrl: '', folder: 'D:/sandbox/landing', recipe: { kind: 'static', entry: 'index.html' }, createdAt: 1, updatedAt: 1, exists: true, needsInstall: false, recipeReady: true },
]
const tutorials = [
  { id: 'note-map', title: 'VibeFather 学习地图', relPath: 'VibeFather学习/00-VibeFather学习地图.md', tags: ['模块/VibeFather学习', '类型/学习地图'], chars: 520, mtime: 100, date: '2026-12-22', kind: 'map' },
  { id: 'note-entry', title: 'Vibe Coding 教程入口', relPath: 'VibeFather学习/02-Vibe-Coding教程入口.md', tags: ['模块/VibeFather学习', '类型/教程入口'], chars: 900, mtime: 180, date: '2026-12-22', kind: 'entry' },
  { id: 'note-guide', title: 'VibeFather 学习：取材与整理约定', relPath: 'VibeFather学习/01-取材与整理约定.md', tags: ['模块/VibeFather学习', '类型/模块说明'], chars: 600, mtime: 90, date: '2026-12-22', kind: 'guide' },
  { id: 'note-t1', title: '从零搭建 AI 对话工作台', relPath: 'VibeFather学习/教程/01-基础与思维/01-01 什么是 Vibe Coding.md', tags: ['模块/VibeFather学习', '类型/教程概念', '教程分类/基础与思维', '状态/已补全'], chars: 1800, mtime: 200, date: '2026-12-22', kind: 'concept', category: '基础与思维', status: 'complete' },
  { id: 'note-t2', title: 'AI 内容页教程', relPath: 'VibeFather学习/教程/01-基础与思维/01-02 AI 编程工具怎么选.md', tags: ['模块/VibeFather学习', '类型/教程概念', '教程分类/基础与思维', '状态/待补全'], chars: 960, mtime: 150, date: '2026-12-22', kind: 'concept', category: '基础与思维', status: 'pending' },
  { id: 'note-t3', title: '什么是提示词', relPath: 'VibeFather学习/教程/03-提示词、上下文与智能体/03-01 什么是提示词.md', tags: ['模块/VibeFather学习', '类型/教程概念', '教程分类/提示词、上下文与智能体', '状态/待补全'], chars: 820, mtime: 140, date: '2026-12-22', kind: 'concept', category: '提示词、上下文与智能体', status: 'pending' },
]
const states = {}
const logs = {}
const imports = []
const importSummaries = () => imports.map(({ html, ...item }) => item)
window.__calls = []
window.__painted = false
window.__openedNote = ''
function reply(data, ok, result, error) {
  iframe.contentWindow.postMessage({ type: 'pane:rpc-result', id: data.id, ok, result, error }, '*')
}
function appendLog(projectId, stream, text) {
  const list = logs[projectId] || (logs[projectId] = [])
  list.push({ seq: list.length + 1, stream, text, at: Date.now() })
}
window.addEventListener('message', (event) => {
  if (!iframe.contentWindow || event.source !== iframe.contentWindow) return
  const data = event.data || {}
  if (data.type === 'pane:ready') {
    iframe.contentWindow.postMessage({ type: 'pane:theme', theme: 'neutral', mode: 'light', tokens: {} }, '*')
    iframe.contentWindow.postMessage({ type: 'pane:active', active: true }, '*')
    return
  }
  if (data.type === 'pane:painted') {
    window.__painted = true
    return
  }
  if (data.type === 'host:open-note') {
    window.__openedNote = data.noteId
    iframe.contentWindow.postMessage({ type: 'host:open-note-result', id: data.id, ok: true }, '*')
    return
  }
  if (data.type !== 'pane:rpc') return
  window.__calls.push({ capability: data.capability, method: data.method, params: data.params })
  const p = data.params || {}
  try {
    if (data.capability === 'vibefather.read' && data.method === 'tutorials') {
      reply(data, true, tutorials)
      return
    }
    if (data.capability === 'vibefather.read' && data.method === 'snapshot') {
      reply(data, true, { projects, states })
      return
    }
    if (data.capability === 'vibefather.read' && data.method === 'imports') {
      reply(data, true, importSummaries())
      return
    }
    if (data.capability === 'vibefather.read' && data.method === 'importDetail') {
      const found = imports.find((item) => item.id === p.importId)
      if (!found) throw new Error('导入草稿不存在')
      reply(data, true, found)
      return
    }
    if (data.capability === 'vibefather.read' && data.method === 'inspectFolder') {
      reply(data, true, {
        folder: p.folder,
        name: 'ai-chat',
        packageManager: 'npm',
        recommendedRecipeId: 'package:npm:dev',
        warnings: [],
        recipes: [
          { id: 'package:npm:dev', kind: 'package-script', runner: 'npm', script: 'dev', entry: '', label: 'npm run dev', detail: '首次启动会先执行 npm install', recommended: true, needsInstall: true },
          { id: 'static:index.html', kind: 'static', runner: '', script: '', entry: 'index.html', label: '静态入口 index.html', detail: '直接打开本地页面', recommended: false, needsInstall: false },
        ],
      })
      return
    }
    if (data.capability === 'vibefather.read' && data.method === 'logs') {
      const run = states[p.projectId] || { runId: 0 }
      const all = logs[p.projectId] || []
      const after = Number(p.after || 0)
      const lines = all.filter((line) => line.seq > after)
      reply(data, true, { runId: run.runId || 0, lines, nextSeq: all.at(-1)?.seq || 0, reset: false })
      return
    }
    if (data.capability === 'vibefather.manage' && data.method === 'pickFolder') {
      reply(data, true, 'D:/sandbox/ai-chat')
      return
    }
    if (data.capability === 'vibefather.manage' && data.method === 'saveProject') {
      const id = p.id || 'p3'
      const existing = projects.find((item) => item.id === id)
      const record = {
        id,
        name: p.name,
        description: p.description || '',
        noteId: p.noteId || '',
        noteTitle: p.noteTitle || '',
        sourceUrl: p.sourceUrl || '',
        folder: p.folder,
        recipe: p.recipe,
        createdAt: existing?.createdAt || 10,
        updatedAt: 20,
        exists: true,
        needsInstall: false,
        recipeReady: true,
      }
      if (existing) Object.assign(existing, record)
      else projects.push(record)
      reply(data, true, { projects, states })
      return
    }
    if (data.capability === 'vibefather.manage' && data.method === 'saveImport') {
      const record = {
        id: p.id || 'import-' + (imports.length + 1),
        conceptId: p.conceptId,
        conceptTitle: p.conceptTitle || '',
        category: p.category || '',
        title: p.title || '',
        sourceName: p.sourceName || '',
        sourceKind: p.sourceKind || 'html',
        excerpt: p.excerpt || '',
        textChars: Number(p.textChars || 0),
        createdAt: 100,
        updatedAt: Date.now(),
        html: p.html || '',
      }
      const existing = imports.findIndex((item) => item.id === record.id)
      if (existing >= 0) imports.splice(existing, 1, record)
      else imports.unshift(record)
      reply(data, true, importSummaries())
      return
    }
    if (data.capability === 'vibefather.manage' && data.method === 'deleteImport') {
      const index = imports.findIndex((item) => item.id === p.importId)
      if (index < 0) throw new Error('导入草稿不存在')
      imports.splice(index, 1)
      reply(data, true, importSummaries())
      return
    }
    if (data.capability === 'vibefather.run' && data.method === 'start') {
      const state = { runId: (states[p.projectId]?.runId || 0) + 1, status: 'running', pid: 4321, url: 'http://localhost:5173/', startedAt: Date.now(), exitCode: null, error: '' }
      states[p.projectId] = state
      appendLog(p.projectId, 'system', '> npm run dev')
      appendLog(p.projectId, 'stdout', 'Local: http://localhost:5173/')
      reply(data, true, { state })
      return
    }
    if (data.capability === 'vibefather.run' && data.method === 'stop') {
      const state = { ...(states[p.projectId] || {}), status: 'stopped', pid: null }
      states[p.projectId] = state
      reply(data, true, { state })
      return
    }
    reply(data, true, { ok: true })
  } catch (error) {
    reply(data, false, null, String(error && error.message ? error.message : error))
  }
})
iframe.src = '/plugin/index.html'
</script></body></html>`

async function main() {
  const edge = edgePath()
  if (!edge) throw new Error('Edge/Chrome executable not found')
  const server = http.createServer((req, res) => {
    const url = new URL(req.url, 'http://x')
    if (url.pathname === '/harness.html') {
      res.writeHead(200, { 'content-type': 'text/html; charset=utf-8', 'cache-control': 'no-store' })
      res.end(harness)
      return
    }
    if (!url.pathname.startsWith('/plugin/')) {
      res.writeHead(404)
      res.end()
      return
    }
    const relative = decodeURIComponent(url.pathname.slice('/plugin/'.length))
    const file = path.join(siteDir, relative)
    if (!file.startsWith(siteDir) || !fs.existsSync(file) || !fs.statSync(file).isFile()) {
      res.writeHead(404)
      res.end()
      return
    }
    res.writeHead(200, { 'content-type': mime(file), 'cache-control': 'no-store' })
    res.end(fs.readFileSync(file))
  })
  await new Promise((resolve) => server.listen(0, '127.0.0.1', resolve))
  const webPort = server.address().port
  const profile = fs.mkdtempSync(path.join(os.tmpdir(), 'yebian-vibefather-ui-'))
  const child = spawn(edge, [
    '--headless=new', '--disable-gpu', '--no-first-run', '--no-default-browser-check',
    '--disable-extensions', '--disable-background-networking', '--mute-audio',
    '--remote-debugging-port=0', '--user-data-dir=' + profile, '--window-size=1440,900',
    `http://127.0.0.1:${webPort}/harness.html`,
  ], { stdio: 'ignore', windowsHide: true })
  let socket
  try {
    const activePortFile = path.join(profile, 'DevToolsActivePort')
    let portText = ''
    for (let i = 0; i < 200; i += 1) {
      if (fs.existsSync(activePortFile)) {
        portText = fs.readFileSync(activePortFile, 'utf8')
        break
      }
      await delay(100)
    }
    const debugPort = Number(portText.split(/\r?\n/)[0])
    if (!debugPort) throw new Error('DevTools port was not created')
    const targets = await (await fetch(`http://127.0.0.1:${debugPort}/json/list`)).json()
    const page = targets.find((item) => item.type === 'page')
    socket = new WebSocket(page.webSocketDebuggerUrl)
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
      message.error ? entry.reject(new Error(JSON.stringify(message.error))) : entry.resolve(message.result)
    })
    const send = (method, params = {}) => {
      const id = ++seq
      socket.send(JSON.stringify({ id, method, params }))
      return new Promise((resolve, reject) => pending.set(id, { resolve, reject }))
    }
    const evaluate = (expression) => send('Runtime.evaluate', {
      expression,
      awaitPromise: true,
      returnByValue: true,
    }).then((result) => {
      if (result.exceptionDetails) throw new Error(JSON.stringify(result.exceptionDetails))
      return result.result?.value
    })
    await send('Runtime.enable')
    await send('Page.enable')
    for (let i = 0; i < 120; i += 1) {
      if (await evaluate('Boolean(window.__painted)')) break
      await delay(100)
    }
    assert(await evaluate('Boolean(window.__painted)'), 'panel should report painted')

    const initial = await evaluate(`(() => {
      const d = document.querySelector('#pane').contentDocument
      const box = (selector) => { const e = d.querySelector(selector); if (!e) return null; const r = e.getBoundingClientRect(); return { x: Math.round(r.x), y: Math.round(r.y), w: Math.round(r.width), h: Math.round(r.height) } }
      return {
        title: d.querySelector('.vf-detail-title h1')?.textContent.trim() || '',
        projects: d.querySelectorAll('.vf-project-item').length,
        tabs: [...d.querySelectorAll('.vf-tab')].map((e) => e.textContent.replace(/\\s+/g, ' ').trim()),
        status: d.querySelector('.vf-status-pill')?.textContent.replace(/\\s+/g, ' ').trim() || '',
        actions: [...d.querySelectorAll('.vf-detail-actions button, .vf-launch-bar button')].map((e) => e.textContent.replace(/\\s+/g, ' ').trim()),
        intro: d.querySelector('.vf-project-intro')?.textContent.replace(/\\s+/g, ' ').trim() || '',
        introBullets: d.querySelectorAll('.vf-project-intro .vf-intro-list li').length,
        introNoteLink: d.querySelector('.vf-project-intro .vf-intro-note-link')?.textContent.replace(/\\s+/g, ' ').trim() || '',
        detailNoteLink: d.querySelector('.vf-meta-link')?.textContent.replace(/\\s+/g, ' ').trim() || '',
        error: d.querySelector('.vf-global-error')?.textContent.trim() || '',
        overflowX: d.documentElement.scrollWidth > d.documentElement.clientWidth,
        workspace: box('.vf-workspace'),
        detail: box('.vf-detail'),
      }
    })()`)
    assert(initial.title === 'AI 对话工作台', `detail title was ${initial.title}`)
    assert(initial.projects === 2, `expected 2 projects, got ${initial.projects}`)
    assert(initial.tabs.some((text) => text.includes('教程入口') && text.includes('3')), `tutorial entry tab should show concept count: ${initial.tabs}`)
    assert(initial.status.includes('未启动'), `initial status was ${initial.status}`)
    assert(initial.actions.includes('一键启动'), 'start action should exist')
    assert(!initial.actions.includes('打开笔记'), `note entry should not sit in the top action bar: ${initial.actions}`)
    assert(initial.intro.includes('一个用来演示项目介绍直接显示在项目页的示例'), `project intro missing from detail page: ${initial.intro}`)
    assert(initial.introBullets === 2, `expected 2 intro bullets, got ${initial.introBullets}`)
    assert(initial.introNoteLink.includes('完整笔记与提示词'), `intro should keep complete-note link as supplement: ${initial.introNoteLink}`)
    assert(initial.detailNoteLink.includes('从零搭建 AI 对话工作台'), `meta grid should keep note link: ${initial.detailNoteLink}`)
    assert(!initial.overflowX, 'desktop panel has horizontal overflow')
    assert(initial.workspace?.w > 1200 && initial.detail?.w > 600, 'desktop layout should keep list and detail columns')

    await evaluate(`document.querySelector('#pane').contentDocument.querySelector('[data-tab="tutorials"]').click()`)
    await delay(120)
    const tutorials = await evaluate(`(() => {
      const d = document.querySelector('#pane').contentDocument
      return {
        concepts: d.querySelectorAll('.vf-concept-card').length,
        chips: [...d.querySelectorAll('.vf-chip')].map((e) => e.textContent.replace(/\\s+/g, ' ').trim()),
        progress: d.querySelector('.vf-progress-copy')?.textContent.replace(/\\s+/g, ' ').trim() || '',
        entries: [...d.querySelectorAll('.vf-entry-link b')].map((e) => e.textContent.trim()),
        titles: [...d.querySelectorAll('.vf-concept-card-head b')].map((e) => e.textContent.trim()),
      }
    })()`)
    assert(tutorials.concepts === 3, `expected 3 concept cards, got ${tutorials.concepts}`)
    assert(tutorials.chips.length === 3 && tutorials.chips[0].startsWith('全部'), `category chips missing: ${tutorials.chips}`)
    assert(tutorials.progress === '1 / 3 已补全', `progress mismatch: ${tutorials.progress}`)
    assert(tutorials.entries.includes('Vibe Coding 教程入口'), 'entry note should be listed')
    assert(tutorials.entries.includes('VibeFather 学习地图'), 'map note should be listed')
    assert(tutorials.titles.includes('什么是提示词'), 'concept cards should include prompts concept')
    await evaluate(`document.querySelector('#pane').contentDocument.querySelector('.vf-chip[data-category="基础与思维"]').click()`)
    await delay(100)
    assert(await evaluate(`document.querySelector('#pane').contentDocument.querySelectorAll('.vf-concept-card').length`) === 2, 'category chip should filter concept cards')
    await evaluate(`document.querySelector('#pane').contentDocument.querySelector('.vf-chip[data-category="all"]').click()`)
    await delay(80)
    await evaluate(`document.querySelector('#pane').contentDocument.querySelector('.vf-concept-card').click()`)
    await delay(160)
    assert((await evaluate('window.__openedNote')).startsWith('note-t'), 'concept card should ask host to open the linked note')

    const pasteHtml = '<article><h1>什么是提示词</h1><p>给 AI 的指令。</p><section><h2>顺便把这些关联概念也搞明白</h2><p>关联概念保留。</p></section><section><h2>看懂了？拿这些现成模板直接开做</h2><p>模板内容不该保留。</p></section><section><h2>来源与整理说明</h2><p>整理说明不该保留。</p></section><section><h2>关联</h2><p>关联链接不该保留。</p></section><script>window.__evil=1</script><img src="https://example.com/a.png" alt="示意图"></article>'
    await evaluate(`document.querySelector('#pane').contentDocument.querySelector('[data-tab="imports"]').click()`)
    await delay(120)
    const importsInitial = await evaluate(`(() => {
      const d = document.querySelector('#pane').contentDocument
      return {
        tabs: [...d.querySelectorAll('.vf-tab')].map((e) => e.textContent.replace(/\\s+/g, ' ').trim()),
        heading: d.querySelector('.vf-imports .vf-title-lg')?.textContent.trim() || '',
        pasteZone: Boolean(d.querySelector('#vf-import-paste')),
        drafts: d.querySelectorAll('.vf-import-draft-item').length,
      }
    })()`)
    assert(importsInitial.tabs.some((text) => text.includes('手动导入') && text.includes('0')), `import tab missing: ${importsInitial.tabs}`)
    assert(importsInitial.heading === '手动导入 HTML', `import heading was ${importsInitial.heading}`)
    assert(importsInitial.pasteZone, 'paste zone should exist')
    assert(importsInitial.drafts === 0, `expected no drafts initially, got ${importsInitial.drafts}`)
    await evaluate(`(() => {
      const d = document.querySelector('#pane').contentDocument
      const zone = d.querySelector('#vf-import-paste')
      const event = new Event('paste', { bubbles: true, cancelable: true })
      Object.defineProperty(event, 'clipboardData', {
        value: { getData: (type) => type === 'text/html' ? ${JSON.stringify(pasteHtml)} : '什么是提示词 给 AI 的指令。' },
      })
      zone.dispatchEvent(event)
    })()`)
    await delay(180)
    const importQueue = await evaluate(`(() => {
      const d = document.querySelector('#pane').contentDocument
      const row = d.querySelector('.vf-import-queue-item')
      const select = row?.querySelector('select[data-queue-field="conceptId"]')
      return {
        count: d.querySelectorAll('.vf-import-queue-item').length,
        conceptId: select?.value || '',
        title: row?.querySelector('input[data-queue-field="title"]')?.value || '',
        source: row?.querySelector('small')?.textContent || '',
        saveDisabled: Boolean(d.querySelector('[data-action="save-imports"]')?.disabled),
      }
    })()`)
    assert(importQueue.count === 1, `expected 1 queued import, got ${importQueue.count}`)
    assert(importQueue.conceptId === 'note-t3', `paste title should match 什么是提示词, got ${importQueue.conceptId}`)
    assert(importQueue.title === '什么是提示词', `queued title was ${importQueue.title}`)
    assert(importQueue.source.includes('剪贴板粘贴'), `queued source was ${importQueue.source}`)
    assert(!importQueue.saveDisabled, 'save imports button should be enabled')
    await evaluate(`document.querySelector('#pane').contentDocument.querySelector('[data-action="save-imports"]').click()`)
    await delay(450)
    const savedImport = await evaluate(`(() => {
      const d = document.querySelector('#pane').contentDocument
      const call = window.__calls.filter((item) => item.method === 'saveImport').at(-1)
      return {
        drafts: d.querySelectorAll('.vf-import-draft-item').length,
        groups: [...d.querySelectorAll('.vf-import-draft-group-head h3')].map((e) => e.textContent.trim()),
        queue: d.querySelectorAll('.vf-import-queue-item').length,
        payload: call?.params || null,
        error: d.querySelector('.vf-import-compose .vf-warning.is-error')?.textContent.trim() || '',
      }
    })()`)
    assert(savedImport.drafts === 1, `draft should appear: ${savedImport.error}`)
    assert(savedImport.queue === 0, 'queue should clear after saving')
    assert(savedImport.groups.includes('什么是提示词'), `draft group missing: ${savedImport.groups}`)
    assert(savedImport.payload?.conceptId === 'note-t3', 'saved draft should target the matched concept')
    assert(savedImport.payload?.html.includes('给 AI 的指令'), 'saved draft should keep body text')
    assert(savedImport.payload?.html.includes('〔图片：示意图〕'), 'saved draft should degrade images to alt text')
    assert(savedImport.payload?.html.includes('顺便把这些关联概念也搞明白') && savedImport.payload?.html.includes('关联概念保留'), 'related concepts section should stay')
    assert(!savedImport.payload?.html.includes('看懂了') && !savedImport.payload?.html.includes('模板内容不该保留'), 'template section should be stripped on import')
    assert(!savedImport.payload?.html.includes('来源与整理说明') && !savedImport.payload?.html.includes('整理说明不该保留'), 'source notes section should be stripped on import')
    assert(!savedImport.payload?.html.includes('关联链接不该保留'), 'link section should be stripped on import')
    assert(!savedImport.payload?.html.includes('script') && !savedImport.payload?.html.includes('<img'), 'saved draft should strip scripts and images')
    await evaluate(`document.querySelector('#pane').contentDocument.querySelector('[data-action="preview-import"]').click()`)
    await delay(260)
    const importPreview = await evaluate(`(() => {
      const d = document.querySelector('#pane').contentDocument
      const box = d.querySelector('#vf-import-preview')
      return {
        open: Boolean(d.querySelector('.vf-import-modal')),
        title: d.querySelector('#vf-import-preview-title')?.textContent.trim() || '',
        text: box?.textContent || '',
        unsafe: box ? box.querySelectorAll('script, style, img, iframe, object, embed').length : -1,
      }
    })()`)
    assert(importPreview.open, 'preview modal should open')
    assert(importPreview.title === '什么是提示词', `preview title was ${importPreview.title}`)
    assert(importPreview.text.includes('给 AI 的指令') && importPreview.text.includes('〔图片：示意图〕'), `preview content mismatch: ${importPreview.text}`)
    assert(importPreview.unsafe === 0, 'preview should not contain active or remote elements')
    await evaluate(`document.querySelector('#pane').contentDocument.querySelector('[data-action="close-import-preview"]').click()`)
    await delay(100)
    assert(!(await evaluate(`Boolean(document.querySelector('#pane').contentDocument.querySelector('.vf-import-modal'))`)), 'preview modal should close')
    const fileHtml = '<!doctype html><html><head><title>AI 内容页教程 | VibeFather</title></head><body><article><h1>AI 内容页教程</h1><p>对话助手、网页建站、AI 编辑器、终端代理。</p></article></body></html>'
    await evaluate(`(() => {
      const d = document.querySelector('#pane').contentDocument
      const input = d.querySelector('#vf-import-file')
      const transfer = new DataTransfer()
      transfer.items.add(new File([${JSON.stringify(fileHtml)}], '02 AI 内容页教程.html', { type: 'text/html' }))
      Object.defineProperty(input, 'files', { value: transfer.files, configurable: true })
      input.dispatchEvent(new Event('change', { bubbles: true }))
    })()`)
    await delay(350)
    const fileQueue = await evaluate(`(() => {
      const d = document.querySelector('#pane').contentDocument
      const row = d.querySelector('.vf-import-queue-item')
      return {
        count: d.querySelectorAll('.vf-import-queue-item').length,
        conceptId: row?.querySelector('select[data-queue-field="conceptId"]')?.value || '',
        title: row?.querySelector('input[data-queue-field="title"]')?.value || '',
        source: row?.querySelector('small')?.textContent || '',
      }
    })()`)
    assert(fileQueue.count === 1, `file input should queue one document, got ${fileQueue.count}`)
    assert(fileQueue.conceptId === 'note-t2', `file title should match AI 内容页教程, got ${fileQueue.conceptId}`)
    assert(fileQueue.title === 'AI 内容页教程', `file title was ${fileQueue.title}`)
    assert(fileQueue.source.includes('02 AI 内容页教程.html'), `file source was ${fileQueue.source}`)
    await evaluate(`document.querySelector('#pane').contentDocument.querySelector('[data-action="remove-import-queue"]').click()`)
    await delay(100)
    assert(await evaluate(`document.querySelector('#pane').contentDocument.querySelectorAll('.vf-import-queue-item').length`) === 0, 'queue item should be removable')

    await evaluate(`document.querySelector('#pane').contentDocument.querySelector('[data-tab="projects"]').click()`)
    await delay(100)
    await evaluate(`document.querySelector('#pane').contentDocument.querySelector('[data-action="start-project"]').click()`)
    await delay(1700)
    const running = await evaluate(`(() => {
      const d = document.querySelector('#pane').contentDocument
      return {
        status: d.querySelector('.vf-status-pill')?.textContent.replace(/\\s+/g, ' ').trim() || '',
        preview: Boolean(d.querySelector('[data-action="open-preview"]')),
        logs: d.querySelector('#vf-terminal')?.textContent || '',
        url: d.querySelector('.vf-launch-url')?.textContent.trim() || '',
      }
    })()`)
    assert(running.status.includes('运行中'), `running status missing: ${running.status}`)
    assert(running.preview, 'preview action should appear for a running project')
    assert(running.logs.includes('Local: http://localhost:5173/'), `logs missing preview line: ${running.logs}`)
    assert(running.url === 'http://localhost:5173/', `preview url mismatch: ${running.url}`)

    await evaluate(`document.querySelector('#pane').contentDocument.querySelector('[data-action="add-project"]').click()`)
    await delay(100)
    await evaluate(`(() => {
      const d = document.querySelector('#pane').contentDocument
      const name = d.querySelector('#vf-project-name')
      const folder = d.querySelector('#vf-project-folder')
      const intro = d.querySelector('#vf-project-intro')
      name.value = '新项目'
      name.dispatchEvent(new Event('input', { bubbles: true }))
      intro.value = '新项目的介绍\\n- 第一条要点'
      intro.dispatchEvent(new Event('input', { bubbles: true }))
      folder.value = 'D:/sandbox/ai-chat'
      folder.dispatchEvent(new Event('input', { bubbles: true }))
      folder.dispatchEvent(new Event('change', { bubbles: true }))
    })()`)
    await delay(300)
    const modal = await evaluate(`(() => {
      const d = document.querySelector('#pane').contentDocument
      const recipes = d.querySelector('#vf-recipe-select')
      return {
        open: Boolean(d.querySelector('.vf-modal')),
        recipeDisabled: recipes?.disabled,
        recipeCount: recipes?.options.length || 0,
        inspect: d.querySelector('.vf-inspect')?.textContent.replace(/\\s+/g, ' ').trim() || '',
      }
    })()`)
    assert(modal.open, 'add-project modal should open')
    assert(modal.recipeCount >= 2 && !modal.recipeDisabled, 'folder inspection should populate recipes')
    assert(modal.inspect.includes('2 种启动方式'), `inspection summary missing: ${modal.inspect}`)
    await evaluate(`document.querySelector('#pane').contentDocument.querySelector('[data-action="save-project"]').click()`)
    await delay(450)
    const saved = await evaluate(`(() => {
      const d = document.querySelector('#pane').contentDocument
      const calls = window.__calls.filter((call) => call.method === 'saveProject')
      return {
        modal: Boolean(d.querySelector('.vf-modal')),
        projects: d.querySelectorAll('.vf-project-item').length,
        savePayload: calls.at(-1)?.params || null,
      }
    })()`)
    assert(!saved.modal, 'modal should close after save')
    assert(saved.projects === 3, `expected project list to grow to 3, got ${saved.projects}`)
    assert(saved.savePayload?.recipe?.script === 'dev', 'saved recipe should come from the detected selection')
    assert(saved.savePayload?.intro === '新项目的介绍\n- 第一条要点', `saved intro mismatch: ${saved.savePayload?.intro}`)

    const responsive = {}
    for (const [name, width, height] of [['w720', 720, 860], ['w420', 420, 860]]) {
      await send('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 1, mobile: false })
      await delay(220)
      responsive[name] = await evaluate(`(() => {
        const d = document.querySelector('#pane').contentDocument
        return {
          docOverflowX: d.documentElement.scrollWidth > d.documentElement.clientWidth,
          workspaceCols: getComputedStyle(d.querySelector('.vf-workspace')).gridTemplateColumns,
          overflow: [...d.querySelectorAll('.vf-app *')].filter((el) => el instanceof HTMLElement && getComputedStyle(el).display !== 'none' && el.scrollWidth > el.clientWidth + 1).length,
        }
      })()`)
      assert(!responsive[name].docOverflowX, `${name} has horizontal document overflow`)
      assert(responsive[name].overflow === 0, `${name} has ${responsive[name].overflow} overflowing elements`)
    }
    await evaluate(`document.querySelector('#pane').contentDocument.querySelector('[data-tab="tutorials"]').click()`)
    await delay(120)
    responsive.tutorials = {}
    for (const [name, width, height] of [['w720', 720, 860], ['w420', 420, 860]]) {
      await send('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 1, mobile: false })
      await delay(220)
      responsive.tutorials[name] = await evaluate(`(() => {
        const d = document.querySelector('#pane').contentDocument
        return {
          cards: d.querySelectorAll('.vf-concept-card').length,
          docOverflowX: d.documentElement.scrollWidth > d.documentElement.clientWidth,
          overflow: [...d.querySelectorAll('.vf-app *')].filter((el) => el instanceof HTMLElement && getComputedStyle(el).display !== 'none' && el.scrollWidth > el.clientWidth + 1).length,
        }
      })()`)
      assert(responsive.tutorials[name].cards === 3, `${name} tutorial cards missing`)
      assert(!responsive.tutorials[name].docOverflowX, `${name} tutorial entry has horizontal document overflow`)
      assert(responsive.tutorials[name].overflow === 0, `${name} tutorial entry has ${responsive.tutorials[name].overflow} overflowing elements`)
    }
    await evaluate(`document.querySelector('#pane').contentDocument.querySelector('[data-tab="imports"]').click()`)
    await delay(120)
    responsive.imports = {}
    for (const [name, width, height] of [['w720', 720, 860], ['w420', 420, 860]]) {
      await send('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 1, mobile: false })
      await delay(220)
      responsive.imports[name] = await evaluate(`(() => {
        const d = document.querySelector('#pane').contentDocument
        return {
          drafts: d.querySelectorAll('.vf-import-draft-item').length,
          docOverflowX: d.documentElement.scrollWidth > d.documentElement.clientWidth,
          overflow: [...d.querySelectorAll('.vf-app *')].filter((el) => el instanceof HTMLElement && getComputedStyle(el).display !== 'none' && el.scrollWidth > el.clientWidth + 1).length,
        }
      })()`)
      assert(responsive.imports[name].drafts === 1, `${name} import draft missing`)
      assert(!responsive.imports[name].docOverflowX, `${name} import tab has horizontal document overflow`)
      assert(responsive.imports[name].overflow === 0, `${name} import tab has ${responsive.imports[name].overflow} overflowing elements`)
    }
    await send('Emulation.clearDeviceMetricsOverride')

    console.log(JSON.stringify({
      ok: true,
      initial,
      tutorials,
      imports: { initial: importsInitial, queue: importQueue, fileQueue, saved: { drafts: savedImport.drafts, groups: savedImport.groups, payload: { conceptId: savedImport.payload?.conceptId, sourceKind: savedImport.payload?.sourceKind } }, preview: { open: importPreview.open, title: importPreview.title, unsafe: importPreview.unsafe } },
      running,
      modal,
      saved: { modal: saved.modal, projects: saved.projects, recipe: saved.savePayload?.recipe || null },
      responsive,
      apiCalls: await evaluate('window.__calls.map((call) => call.capability + "." + call.method)'),
    }, null, 2))
  } finally {
    try { socket?.close() } catch {}
    try { child.kill() } catch {}
    await new Promise((resolve) => {
      if (child.exitCode !== null) resolve()
      else child.once('exit', resolve)
      setTimeout(resolve, 1000)
    })
    server.close()
    try { fs.rmSync(profile, { recursive: true, force: true }) } catch {}
  }
}

main().catch((error) => {
  console.error(error)
  process.exit(1)
})
