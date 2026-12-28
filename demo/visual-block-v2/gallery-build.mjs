import fs from 'node:fs'
import path from 'node:path'

const root = process.cwd()
const outPath = path.join(root, 'demo/visual-block-v2/index.html')
const styleSource = fs.readFileSync(path.join(root, 'src-tauri/src/production/visual_style.rs'), 'utf8')
const cssMatch = styleSource.match(/pub const VISUAL_CSS: &str = r##"([\s\S]*?)"##;/)
if (!cssMatch) throw new Error('VISUAL_CSS not found')
const latestCss = cssMatch[1]

const EXAMPLES = [
  {
    kind: 'compare',
    label: '对照',
    status: 'done',
    count: 177,
    note: '历史/南朝和北朝各找十个人，组成最强阵容.md',
    fig: '图 02',
    source: '《南朝和北朝各找十个人，组成最强阵容》',
    blurb: '左维度栏 + 两条等宽通道 + 中线；横向逐维比较。',
  },
  {
    kind: 'process',
    label: '流程',
    status: 'done',
    count: 142,
    note: '待整理/连卡马克都认输的满级程序员：手搓半个互联网，留个假名就走人.md',
    fig: '图 01',
    source: '《连卡马克都认输的满级程序员》',
    blurb: '逐行阶段账本：编号在左、结论居中、解释在右；无横线分隔。',
  },
  {
    kind: 'layers',
    label: '层级',
    status: 'done',
    count: 36,
    note: '待整理/4人团队怎么管上千个 bot？Orca 创始人梁津晶直播回放.md',
    fig: '图 02',
    source: '《4人团队怎么管上千个 bot？》',
    blurb: '并列立柱共享基线，顶部细规则 + 序号；横向看层级。',
  },
  {
    kind: 'metrics',
    label: '指标',
    status: 'done',
    count: 40,
    note: '待整理/连卡马克都认输的满级程序员：手搓半个互联网，留个假名就走人.md',
    fig: '图 03',
    source: '《连卡马克都认输的满级程序员》',
    blurb: '数字账本：数值在左、口径与解释在右，逐条对齐。',
  },
  {
    kind: 'timeline',
    label: '时间线',
    status: 'done',
    batch: 'supplement',
    count: 64,
    note: '待整理/4人团队怎么管上千个 bot？Orca 创始人梁津晶直播回放.md',
    fig: '图 01',
    source: '《4人团队怎么管上千个 bot？》',
    blurb: '一条连续时间轴 + 方形节点，日期在轴上方；去掉竖向分栏线。',
  },
  {
    kind: 'bars',
    label: '条形图',
    status: 'done',
    batch: 'supplement',
    count: 36,
    note: '待整理/2026 年 GitHub 上十个高星 AI Skill 盘点.md',
    fig: '图 01',
    source: '《2026 年 GitHub 上十个高星 AI Skill 盘点》',
    blurb: '去掉网格底纹和行分隔线，实心条形 + 等宽数值列。',
  },
  {
    kind: 'matrix',
    label: '矩阵',
    status: 'done',
    batch: 'supplement',
    count: 2,
    note: '科技/Agent到底怎么选？Codex、Claude Code、Hermes、WorkBuddy一个视频讲清楚.md',
    fig: '图 01',
    source: '《Agent到底怎么选？》',
    blurb: '去掉外框和色块，只保留十字细线；标签带方形节点。',
  },
  {
    kind: 'quote',
    label: '引语',
    status: 'done',
    batch: 'supplement',
    count: 10,
    note: '更新待审/没人写代码了，开源社区怎么办？.md',
    fig: '图 02',
    source: '《没人写代码了，开源社区怎么办？》',
    blurb: '去掉巨大引号装饰，改为左侧粗竖线的拉引言。',
  },
]

const fontCss = `
@font-face{font-family:"Sora";font-style:normal;font-weight:400;font-display:swap;src:url("../../src/assets/fonts/sora-400.woff2") format("woff2")}
@font-face{font-family:"Sora";font-style:normal;font-weight:500;font-display:swap;src:url("../../src/assets/fonts/sora-500.woff2") format("woff2")}
@font-face{font-family:"Newsreader";font-style:normal;font-weight:400;font-display:swap;src:url("../../src/assets/fonts/newsreader-400.woff2") format("woff2")}
@font-face{font-family:"Bricolage Grotesque";font-style:normal;font-weight:400;font-display:swap;src:url("../../src/assets/fonts/bricolage-400.woff2") format("woff2")}
@font-face{font-family:"Bricolage Grotesque";font-style:normal;font-weight:500;font-display:swap;src:url("../../src/assets/fonts/bricolage-500.woff2") format("woff2")}
@font-face{font-family:"Noto Serif SC";font-style:normal;font-weight:400;font-display:swap;src:url("../../src/assets/fonts/noto-serif-sc-400.woff2") format("woff2")}
@font-face{font-family:"Noto Serif SC";font-style:normal;font-weight:600;font-display:swap;src:url("../../src/assets/fonts/noto-serif-sc-600.woff2") format("woff2")}
`

function escapeAttr(value) {
  return value
    .replaceAll('&', '&amp;')
    .replaceAll('"', '&quot;')
    .replaceAll('<', '&lt;')
    .replaceAll('>', '&gt;')
}

function extractBlock(rel, kind, fig) {
  const raw = fs.readFileSync(path.join(root, 'sample-vault', rel), 'utf8')
  const lines = raw.split(/\r?\n/)
  for (let index = 0; index < lines.length; index += 1) {
    if (lines[index].trim().toLowerCase() !== '```html') continue
    let end = index + 1
    while (end < lines.length && lines[end].trim() !== '```') end += 1
    if (end >= lines.length) break
    const block = lines.slice(index + 1, end).join('\n')
    if (
      new RegExp(`class="ybv[^"]*is-kind-${kind}"`).test(block) &&
      block.includes(`class="ybv-fig">${fig}<`)
    ) {
      const styleStart = block.indexOf('<style>')
      const styleEnd = block.indexOf('</style>', styleStart)
      if (styleStart < 0 || styleEnd < 0) throw new Error(`style missing: ${rel} ${fig}`)
      return {
        css: block.slice(styleStart + '<style>'.length, styleEnd),
        body: block.slice(styleEnd + '</style>'.length),
      }
    }
    index = end
  }
  throw new Error(`block not found: ${rel} ${kind} ${fig}`)
}

function blockDoc(body) {
  return `<!doctype html><html lang="zh-CN" data-mode="light"><head><meta charset="utf-8"><style>${fontCss}${latestCss}
*,*::before,*::after{box-sizing:border-box}
html,body{margin:0;padding:0;background:transparent;color:var(--ink);font-family:var(--sans);font-size:14px;line-height:1.65;overflow:hidden}
body{padding:0}
img,svg{max-width:100%}
</style></head><body>${body}</body></html>`
}

const sections = [
  {
    id: 'done',
    batch: 'primary',
    title: '已定稿 · 已刷新到笔记 · 4 种',
    kicker: 'APPROVED / V2',
    note: '这 4 种已经按同一套黑白灰编辑部语言完成重做，并刷新进已迁移的 103 篇笔记。',
  },
  {
    id: 'supplement',
    batch: 'supplement',
    title: '同批补全并定稿 · 4 种',
    kicker: 'SUPPLEMENT / V2',
    note: '这 4 种已按同一套语言补齐，并和前面 4 种一起刷新进已迁移的 103 篇笔记。',
  },
]

const cards = (batch) =>
  EXAMPLES.filter((item) => (item.batch || 'primary') === batch)
    .map((item) => {
      const block = extractBlock(item.note, item.kind, item.fig)
      const doc = blockDoc(block.body)
      const badge = item.status === 'done' ? '已定稿' : '新方案'
      return `
      <article class="card" id="${item.kind}" data-kind="${item.kind}">
        <div class="card-head">
          <div class="card-title">
            <h3><span class="idx">${String(EXAMPLES.indexOf(item) + 1).padStart(2, '0')}</span>${item.label}<code>${item.kind}</code></h3>
            <span class="badge ${item.status}">${badge}</span>
          </div>
          <p class="blurb">${item.blurb}</p>
          <p class="source">${item.source} · ${item.fig} · 库内 ${item.count} 块</p>
        </div>
        <div class="frame-wrap">
          <iframe class="visual-frame" title="${item.label} ${item.fig}" sandbox="allow-same-origin" srcdoc="${escapeAttr(doc)}"></iframe>
        </div>
      </article>`
    })
    .join('\n')

const navChips = EXAMPLES.map(
  (item) =>
    `<a class="chip ${item.status}" href="#${item.kind}"><i></i>${item.label}</a>`,
).join('')

const html = `<!doctype html>
<html lang="zh-CN" data-view="light">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>视觉块 V2 · 全部图组件汇总</title>
<style>
*{box-sizing:border-box}
:root{
  --bg:#f5f5f5;--surface:#ffffff;--ink:#1a1a1a;--ink-2:#4a4a4a;--ink-3:#707070;--line:#e3e3e3;--line-2:#cacaca;
  --sans:"Segoe UI Variable Text","Segoe UI","PingFang SC","Microsoft YaHei",sans-serif;
  --serif:"Newsreader","Noto Serif SC","Songti SC","SimSun",serif;
  --mono:"Bricolage Grotesque","Cascadia Code",Consolas,monospace;
  --stage-width:977px;
}
html[data-view="dark"]{
  --bg:#111111;--surface:#181818;--ink:#ededed;--ink-2:#b8b8b8;--ink-3:#878787;--line:#2a2a2a;--line-2:#444444;
}
html{scroll-behavior:smooth}
html,body{margin:0;padding:0;background:var(--bg);color:var(--ink);font-family:var(--sans);font-size:14px;line-height:1.6}
body{padding-bottom:72px}
.topbar{position:sticky;top:0;z-index:20;background:color-mix(in srgb,var(--bg) 92%,transparent);backdrop-filter:blur(10px);padding:16px 24px 12px}
.topbar-inner{max-width:1220px;margin:0 auto;display:flex;flex-wrap:wrap;align-items:flex-end;justify-content:space-between;gap:14px}
.eyebrow{margin:0 0 6px;font:600 11px/1.2 var(--mono);letter-spacing:.14em;color:var(--ink-3)}
h1{margin:0;font-family:var(--serif);font-size:26px;line-height:1.25;font-weight:600;letter-spacing:0}
.sub{margin:6px 0 0;color:var(--ink-2);font-size:13px}
.controls{display:flex;flex-wrap:wrap;align-items:center;gap:14px}
.control{display:flex;align-items:center;gap:8px}
.control-label{font:600 11px/1.2 var(--mono);letter-spacing:.08em;color:var(--ink-3)}
.seg{display:flex;background:var(--surface);padding:2px;gap:2px}
.seg button{appearance:none;border:0;background:transparent;color:var(--ink-2);padding:6px 10px;font:500 12px/1.2 var(--sans);cursor:pointer;white-space:nowrap}
.seg button:hover{color:var(--ink)}
.seg button[aria-pressed="true"]{background:var(--ink);color:var(--surface)}
.nav{max-width:1220px;margin:10px auto 0;display:flex;flex-wrap:wrap;gap:8px}
.chip{display:inline-flex;align-items:center;gap:7px;padding:5px 10px;background:var(--surface);color:var(--ink-2);text-decoration:none;font:500 12px/1.2 var(--sans)}
.chip i{width:7px;height:7px;display:block;border-radius:50%;background:var(--ink)}
.chip.pending{color:var(--ink-3)}
.chip.pending i{background:transparent;border:1px solid var(--ink-3)}
.chip:hover{color:var(--ink)}
.page{max-width:1220px;margin:0 auto;padding:26px 24px 0}
.group{margin:0 0 46px}
.group-head{display:flex;flex-wrap:wrap;align-items:baseline;gap:8px 14px;margin:0 0 6px}
.group-kicker{font:600 11px/1.2 var(--mono);letter-spacing:.1em;color:var(--ink-3)}
.group-head h2{margin:0;font-family:var(--serif);font-size:22px;line-height:1.3;font-weight:600}
.group-note{margin:0 0 20px;color:var(--ink-2);font-size:13px}
.list{display:grid;gap:26px}
.card{background:var(--surface);padding:20px 22px 22px;scroll-margin-top:170px}
.card-head{width:min(100%,var(--stage-width));margin:0 auto 12px}
.card-title{display:flex;flex-wrap:wrap;align-items:center;gap:10px}
.card-title h3{margin:0;font-family:var(--serif);font-size:21px;line-height:1.3;font-weight:600;display:flex;align-items:baseline;gap:10px}
.idx{font:600 12px/1 var(--mono);letter-spacing:.06em;color:var(--ink-3)}
.card-title code{font:500 11px/1.2 var(--mono);letter-spacing:.04em;color:var(--ink-3)}
.badge{font:600 11px/1.2 var(--sans);letter-spacing:.06em;padding:5px 8px}
.badge.done{background:var(--ink);color:var(--surface)}
.badge.pending{color:var(--ink-3);background:transparent;outline:1px solid var(--line-2)}
.blurb{margin:8px 0 0;color:var(--ink-2);font-size:13.5px}
.source{margin:4px 0 0;color:var(--ink-3);font:500 11.5px/1.4 var(--mono);letter-spacing:.02em}
.frame-wrap{width:min(100%,var(--stage-width));margin:0 auto}
.visual-frame{display:block;width:100%;border:0;background:transparent;height:240px}
@media (max-width:640px){
  .topbar{padding:14px 14px 10px}
  .page{padding:20px 14px 0}
  h1{font-size:22px}
  .card{padding:14px 10px 16px}
}
</style>
</head>
<body>
<header class="topbar">
  <div class="topbar-inner">
    <div>
      <p class="eyebrow">VISUAL BLOCK · V2 · GALLERY</p>
      <h1>全部图组件汇总</h1>
      <p class="sub">8 种结构化图型 · 全部定稿并刷新到笔记 · 全部来自真实笔记</p>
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
    </div>
  </div>
  <nav class="nav" aria-label="图型目录">${navChips}</nav>
</header>
<main class="page">
${sections
  .map(
    (section) => `
  <section class="group" id="${section.id}">
    <div class="group-head">
      <span class="group-kicker">${section.kicker}</span>
      <h2>${section.title}</h2>
    </div>
    <p class="group-note">${section.note}</p>
    <div class="list">
${cards(section.batch)}
    </div>
  </section>`,
  )
  .join('\n')}
</main>
<script>
const frames = [...document.querySelectorAll('.visual-frame')]
function fit(frame) {
  try {
    const doc = frame.contentDocument
    if (!doc || !doc.documentElement) return
    frame.style.height = Math.max(120, Math.ceil(doc.documentElement.getBoundingClientRect().height)) + 'px'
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
      new ResizeObserver(() => fit(frame)).observe(doc.body)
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
</script>
</body>
</html>`

fs.writeFileSync(outPath, html)
console.log(`wrote ${outPath} (${EXAMPLES.length} kinds)`)
