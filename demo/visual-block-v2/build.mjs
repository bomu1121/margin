import fs from 'node:fs'
import path from 'node:path'

const root = process.cwd()
const notePath = path.join(
  root,
  'sample-vault/待整理/连卡马克都认输的满级程序员：手搓半个互联网，留个假名就走人.md',
)
const stylePath = path.join(root, 'src-tauri/src/production/visual_style.rs')
const outPath = path.join(root, 'demo/visual-block-v2/index.html')

const styleSource = fs.readFileSync(stylePath, 'utf8')
const cssMatch = styleSource.match(/pub const VISUAL_CSS: &str = r##"([\s\S]*?)"##;/)
if (!cssMatch) throw new Error('VISUAL_CSS not found')
const newCss = cssMatch[1]

const noteRaw = fs.readFileSync(notePath, 'utf8')
const lines = noteRaw.split(/\r?\n/)
const blocks = []
for (let index = 0; index < lines.length; index += 1) {
  if (lines[index].trim().toLowerCase() !== '```html') continue
  let end = index + 1
  while (end < lines.length && lines[end].trim() !== '```') end += 1
  if (end >= lines.length) break
  const body = lines.slice(index + 1, end).join('\n')
  if (body.includes('ybv-body ybv-process') || body.includes('ybv-body ybv-metrics')) {
    blocks.push(body)
  }
  index = end
}

function splitBlock(block) {
  const styleStart = block.indexOf('<style>')
  const styleEnd = block.indexOf('</style>', styleStart)
  if (styleStart < 0 || styleEnd < 0) throw new Error('block style missing')
  return {
    css: block.slice(styleStart + '<style>'.length, styleEnd),
    body: block.slice(styleEnd + '</style>'.length),
  }
}

function escapeAttr(value) {
  return value
    .replaceAll('&', '&amp;')
    .replaceAll('"', '&quot;')
    .replaceAll('<', '&lt;')
    .replaceAll('>', '&gt;')
}

const fontCss = `
@font-face{font-family:"Sora";font-style:normal;font-weight:400;font-display:swap;src:url("../../src/assets/fonts/sora-400.woff2") format("woff2")}
@font-face{font-family:"Sora";font-style:normal;font-weight:500;font-display:swap;src:url("../../src/assets/fonts/sora-500.woff2") format("woff2")}
@font-face{font-family:"Newsreader";font-style:normal;font-weight:400;font-display:swap;src:url("../../src/assets/fonts/newsreader-400.woff2") format("woff2")}
@font-face{font-family:"Bricolage Grotesque";font-style:normal;font-weight:400;font-display:swap;src:url("../../src/assets/fonts/bricolage-400.woff2") format("woff2")}
@font-face{font-family:"Bricolage Grotesque";font-style:normal;font-weight:500;font-display:swap;src:url("../../src/assets/fonts/bricolage-500.woff2") format("woff2")}
@font-face{font-family:"Noto Serif SC";font-style:normal;font-weight:400;font-display:swap;src:url("../../src/assets/fonts/noto-serif-sc-400.woff2") format("woff2")}
@font-face{font-family:"Noto Serif SC";font-style:normal;font-weight:600;font-display:swap;src:url("../../src/assets/fonts/noto-serif-sc-600.woff2") format("woff2")}
`

function blockDoc(css, body) {
  return `<!doctype html><html lang="zh-CN" data-mode="light"><head><meta charset="utf-8"><style>${fontCss}${css}
*,*::before,*::after{box-sizing:border-box}
html,body{margin:0;padding:0;background:transparent;color:var(--ink);font-family:var(--sans);font-size:14px;line-height:1.65;overflow:hidden}
body{padding:0}
img,svg{max-width:100%}
</style></head><body>${body}</body></html>`
}

const parsed = blocks.map((block) => {
  const { css, body } = splitBlock(block)
  const kind = body.includes('ybv-body ybv-process') ? 'process' : 'metrics'
  return { kind, oldCss: css, body }
})

const panels = parsed
  .map((item) => {
    const title = item.kind === 'process' ? '流程 · 图 01' : '指标 · 图 03'
    const caption =
      item.kind === 'process'
        ? '四个阶段按阅读顺序逐行展开：左侧步骤编号，中间衬线结论，右侧解释。'
        : '四条数字按同一账本对齐：数值在左、口径与解释在右，不再用大小卡片拼贴。'
    const oldDoc = blockDoc(item.oldCss, item.body)
    const newDoc = blockDoc(newCss, item.body)
    return `
      <section class="block" data-kind="${item.kind}">
        <div class="block-head">
          <h2>${title}</h2>
          <p>${caption}</p>
        </div>
        <div class="panels">
          <article class="panel panel--old">
            <div class="panel-label"><b>现状</b><span>迁移后的旧版结构</span></div>
            <iframe class="visual-frame" data-theme-frame title="现状：${title}" sandbox="allow-same-origin" srcdoc="${escapeAttr(oldDoc)}"></iframe>
          </article>
          <article class="panel panel--new">
            <div class="panel-label"><b>新方案</b><span>黑白灰 · 编辑部图表语言</span></div>
            <iframe class="visual-frame" data-theme-frame title="新方案：${title}" sandbox="allow-same-origin" srcdoc="${escapeAttr(newDoc)}"></iframe>
          </article>
        </div>
      </section>`
  })
  .join('\n')

const html = `<!doctype html>
<html lang="zh-CN" data-view="light">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>视觉块局部重构 · 流程 / 指标</title>
<style>
*{box-sizing:border-box}
:root{
  --bg:#f5f5f5;--surface:#ffffff;--surface-2:#fafafa;--ink:#1a1a1a;--ink-2:#4a4a4a;--ink-3:#707070;--line:#e3e3e3;--line-2:#cacaca;
  --sans:"Segoe UI Variable Text","Segoe UI","PingFang SC","Microsoft YaHei",sans-serif;
  --serif:"Newsreader","Noto Serif SC","Songti SC","SimSun",serif;
  --mono:"Bricolage Grotesque","Cascadia Code",Consolas,monospace;
  --stage-width:977px;
}
html[data-view="dark"]{
  --bg:#111111;--surface:#181818;--surface-2:#1d1d1d;--ink:#ededed;--ink-2:#b8b8b8;--ink-3:#878787;--line:#2a2a2a;--line-2:#444444;
}
html,body{margin:0;padding:0;background:var(--bg);color:var(--ink);font-family:var(--sans);font-size:14px;line-height:1.6}
body{padding-bottom:72px}
.topbar{
  position:sticky;top:0;z-index:10;background:color-mix(in srgb,var(--bg) 92%,transparent);backdrop-filter:blur(10px);
  border-bottom:1px solid var(--line);padding:18px 24px 14px;
}
.topbar-inner{max-width:1220px;margin:0 auto;display:flex;flex-wrap:wrap;align-items:flex-end;justify-content:space-between;gap:16px}
.eyebrow{margin:0 0 6px;font:600 11px/1.2 var(--mono);letter-spacing:.14em;color:var(--ink-3)}
h1{margin:0;font-family:var(--serif);font-size:26px;line-height:1.25;font-weight:600;letter-spacing:0}
.sub{margin:6px 0 0;color:var(--ink-2);font-size:13px}
.controls{display:flex;flex-wrap:wrap;align-items:center;gap:14px}
.control{display:flex;align-items:center;gap:8px}
.control-label{font:600 11px/1.2 var(--mono);letter-spacing:.08em;color:var(--ink-3)}
.seg{display:flex;border:1px solid var(--line-2);background:var(--surface);padding:2px;gap:2px}
.seg button{
  appearance:none;border:0;background:transparent;color:var(--ink-2);padding:6px 10px;font:500 12px/1.2 var(--sans);cursor:pointer;white-space:nowrap;
}
.seg button:hover{color:var(--ink)}
.seg button[aria-pressed="true"]{background:var(--ink);color:var(--surface)}
.page{max-width:1220px;margin:0 auto;padding:28px 24px 0}
.intro{
  display:flex;flex-wrap:wrap;align-items:baseline;justify-content:space-between;gap:10px;
  padding:0;border:0;margin-bottom:22px;color:var(--ink-2);font-size:13px;
}
.intro b{color:var(--ink);font-weight:600}
.stage{width:min(100%,var(--stage-width));margin:0 auto}
.block{margin:0 0 40px}
.block-head{display:flex;flex-wrap:wrap;align-items:baseline;gap:8px 14px;margin:0 auto 14px;width:min(100%,var(--stage-width))}
.block-head h2{margin:0;font-family:var(--serif);font-size:21px;line-height:1.3;font-weight:600}
.block-head p{margin:0;color:var(--ink-2);font-size:13px}
.panels{display:grid;gap:16px}
.panel{background:var(--surface);border:0;padding:16px}
.panel--new{background:var(--surface)}
.panel-label{display:flex;align-items:baseline;gap:10px;margin:0 0 12px}
.panel-label b{font:600 12px/1.2 var(--sans);letter-spacing:.06em;color:var(--ink)}
.panel-label span{font:500 11px/1.2 var(--mono);letter-spacing:.04em;color:var(--ink-3)}
.visual-frame{display:block;width:100%;border:0;background:transparent;height:240px}
body.only-new .panel--old{display:none}
@media (max-width:640px){
  .topbar{padding:14px 14px 12px}
  .page{padding:20px 14px 0}
  h1{font-size:22px}
  .panel{padding:10px}
}
</style>
</head>
<body>
<header class="topbar">
  <div class="topbar-inner">
    <div>
      <p class="eyebrow">VISUAL BLOCK · V2</p>
      <h1>流程与指标：局部重构对比</h1>
      <p class="sub">同一篇笔记里的两张图，同一份内容，只改版式。</p>
    </div>
    <div class="controls">
      <div class="control">
        <span class="control-label">主题</span>
        <div class="seg" id="theme-seg">
          <button type="button" data-theme="light" aria-pressed="true">浅色</button>
          <button type="button" data-theme="dark" aria-pressed="false">深色</button>
        </div>
      </div>
      <div class="control">
        <span class="control-label">宽度</span>
        <div class="seg" id="width-seg">
          <button type="button" data-width="977" aria-pressed="true">977</button>
          <button type="button" data-width="720" aria-pressed="false">720</button>
          <button type="button" data-width="575" aria-pressed="false">575</button>
          <button type="button" data-width="350" aria-pressed="false">350</button>
        </div>
      </div>
      <div class="control">
        <span class="control-label">视图</span>
        <div class="seg" id="view-seg">
          <button type="button" data-view-mode="compare" aria-pressed="true">对比</button>
          <button type="button" data-view-mode="new" aria-pressed="false">只看新方案</button>
        </div>
      </div>
    </div>
  </div>
</header>
<main class="page">
  <div class="intro">
    <span><b>新方案</b>：流程 = 逐行阶段账本；指标 = 逐条对齐的数字账本。</span>
    <span>统一使用 图号、黑白灰 token、衬线结论与细线分隔。</span>
  </div>
  <div class="stage">
${panels}
  </div>
</main>
<script>
const frames = [...document.querySelectorAll('.visual-frame')]

function fit(frame) {
  try {
    const doc = frame.contentDocument
    if (!doc || !doc.documentElement) return
    const height = Math.max(120, Math.ceil(doc.documentElement.getBoundingClientRect().height))
    frame.style.height = height + 'px'
  } catch {}
}

function syncTheme(mode) {
  document.documentElement.dataset.view = mode
  document.querySelectorAll('#theme-seg button').forEach((button) => {
    button.setAttribute('aria-pressed', String(button.dataset.theme === mode))
  })
  frames.forEach((frame) => {
    try {
      frame.contentDocument.documentElement.dataset.mode = mode
      setTimeout(() => fit(frame), 80)
    } catch {}
  })
}

frames.forEach((frame) => {
  frame.addEventListener('load', () => {
    try {
      const doc = frame.contentDocument
      doc.documentElement.dataset.mode = document.documentElement.dataset.view
      const observer = new ResizeObserver(() => fit(frame))
      observer.observe(doc.body)
      doc.fonts?.ready.then(() => fit(frame))
      fit(frame)
    } catch {}
  })
})

document.querySelectorAll('#theme-seg button').forEach((button) => {
  button.addEventListener('click', () => syncTheme(button.dataset.theme))
})
document.querySelectorAll('#width-seg button').forEach((button) => {
  button.addEventListener('click', () => {
    document.documentElement.style.setProperty('--stage-width', button.dataset.width + 'px')
    document.querySelectorAll('#width-seg button').forEach((item) => {
      item.setAttribute('aria-pressed', String(item === button))
    })
    setTimeout(() => frames.forEach(fit), 80)
  })
})
document.querySelectorAll('#view-seg button').forEach((button) => {
  button.addEventListener('click', () => {
    document.body.classList.toggle('only-new', button.dataset.viewMode === 'new')
    document.querySelectorAll('#view-seg button').forEach((item) => {
      item.setAttribute('aria-pressed', String(item === button))
    })
    setTimeout(() => frames.forEach(fit), 80)
  })
})
</script>
</body>
</html>`

fs.mkdirSync(path.dirname(outPath), { recursive: true })
fs.writeFileSync(outPath, html)
console.log(`wrote ${outPath} (${parsed.length} blocks)`)
