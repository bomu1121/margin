import { readFileSync, readdirSync, statSync, writeFileSync } from 'node:fs'
import { basename, join, relative } from 'node:path'
import { marked } from 'marked'

const root = process.cwd()
const vaultRoot = join(root, 'sample-vault')
const outDir = join(root, 'demo/note-presentation-prototypes')

function walk(dir, files = []) {
  for (const entry of readdirSync(dir)) {
    if (entry.startsWith('.')) continue
    const full = join(dir, entry)
    const info = statSync(full)
    if (info.isDirectory()) walk(full, files)
    else if (entry.endsWith('.md')) files.push(full)
  }
  return files
}

function stripStyle(html) {
  return html.replace(/<style\b[^>]*>[\s\S]*?<\/style>/gi, '').trim()
}

function readFrontmatter(raw) {
  const match = raw.match(/^---\r?\n([\s\S]*?)\r?\n---\r?\n?/)
  const meta = {}
  const tags = []
  if (!match) return { meta, tags, body: raw }
  for (const line of match[1].split(/\r?\n/)) {
    const scalar = line.match(/^([^:\s][^:]*):\s*"?([\s\S]*?)"?\s*$/)
    if (scalar) {
      meta[scalar[1].trim()] = scalar[2].trim()
      continue
    }
    const tag = line.match(/^\s+-\s+"?([^"]+?)"?\s*$/)
    if (tag) tags.push(tag[1])
  }
  return { meta, tags, body: raw.slice(match[0].length) }
}

function escapeHtml(value) {
  return String(value)
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
}

function wrapTables(html) {
  return html
    .replace(/<table\b/g, '<div class="table-scroll"><table')
    .replace(/<\/table>/g, '</table></div>')
}

function splitBody(body) {
  const fence = /```html\s*\r?\n([\s\S]*?)```/g
  let html = ''
  let last = 0
  let section = 0
  const renderMarkdown = (chunk) => {
    if (!chunk.trim()) return ''
    const rendered = marked.parse(chunk)
    const withIds = rendered.replace(/<h2>([\s\S]*?)<\/h2>/g, (_match, inner) => {
      section += 1
      return `<h2 id="sec-${section}">${inner}</h2>`
    })
    return wrapTables(withIds)
  }
  for (const match of body.matchAll(fence)) {
    html += renderMarkdown(body.slice(last, match.index))
    const markup = stripStyle(match[1])
    if (markup) html += `<div class="visual-slot">${markup}</div>`
    last = match.index + match[0].length
  }
  html += renderMarkdown(body.slice(last))
  return html
}

function findOrcaNote() {
  return walk(vaultRoot).find((path) => /4人团队怎么管上千个 bot.*\.md$/.test(path))
}

function findVisualKind(kind, files) {
  const needle = `is-kind-${kind}`
  for (const file of files) {
    const raw = readFileSync(file, 'utf8')
    if (!raw.includes(needle)) continue
    const fences = raw.matchAll(/```html\s*\r?\n([\s\S]*?)```/g)
    for (const match of fences) {
      if (!match[1].includes(needle)) continue
      const markup = stripStyle(match[1])
      if (markup) return { markup, source: relative(root, file) }
    }
  }
  return null
}

function findMarkdownSample(files, pick) {
  for (const file of files) {
    const raw = readFileSync(file, 'utf8')
    const { body } = readFrontmatter(raw)
    const noVisuals = body.replace(/```html[\s\S]*?```/g, '')
    const value = pick(noVisuals)
    if (value) return value
  }
  return ''
}

const files = walk(vaultRoot)
const orcaPath = findOrcaNote()
if (!orcaPath) throw new Error('Orca note not found')
const orcaRaw = readFileSync(orcaPath, 'utf8')
const { meta, tags, body } = readFrontmatter(orcaRaw)
const title = meta['标题'] || '未命名笔记'
const author = meta['作者'] || ''
const published = meta['发布日期'] || ''
const created = meta['创建日期'] || ''
const link = meta['原始链接'] || ''
const kindLabel = meta['类型'] || '笔记'
const plainBody = body
  .replace(/^#\s+.*$/m, '')
  .replace(/```html[\s\S]*?```/g, '')
  .replace(/\s+/g, '')
const charCount = plainBody.length

let readingBody = splitBody(body.replace(/^\s*#\s+.*$/m, ''))
// A real annotation mark on an existing sentence, so the prototype shows the
// reading surface and the margin rail are still connected.
readingBody = readingBody.replace(
  '尽量用 bot 把简单到中等难度的任务接过去',
  '<span class="anno-hl">尽量用 bot 把简单到中等难度的任务接过去</span>',
)
readingBody = readingBody.replace(
  '前两层把量筛掉，人只做最后那一下判断',
  '<span class="anno-blue-mark">前两层把量筛掉，人只做最后那一下判断</span>',
)

const readingHtml = `
<article class="note-article" data-panel="reading">
  <header class="article-head">
    <div class="article-kicker">${escapeHtml(kindLabel)} · ${escapeHtml(created)}</div>
    <h1>${escapeHtml(title)}</h1>
    <div class="article-meta">
      <div class="byline">
        <span>${charCount.toLocaleString('zh-CN')} 字</span>
        <span>视频 ${escapeHtml(published)}</span>
        <span>${escapeHtml(author)}</span>
        <a href="${escapeHtml(link)}" target="_blank" rel="noreferrer">原视频 ↗</a>
      </div>
      <div class="article-tags">
        ${tags.slice(0, 4).map((tag) => `<span class="article-tag">${escapeHtml(tag.split('/').pop())}</span>`).join('')}
      </div>
      <div class="article-actions">
        <button type="button">问笔记</button>
        <button type="button">更多</button>
      </div>
    </div>
  </header>
  <div class="article-body article-main">${readingBody}</div>
</article>`

const kinds = ['timeline', 'process', 'compare', 'layers', 'matrix', 'bars', 'metrics', 'quote']
const visualItems = kinds
  .map((kind) => {
    const found = findVisualKind(kind, files)
    if (!found) return ''
    return `<section class="gallery-item">
      <div class="gallery-label"><b>${kind}</b> · ${escapeHtml(basename(found.source))}</div>
      ${found.markup}
    </section>`
  })
  .filter(Boolean)
  .join('\n')

const visualsHtml = `
<article class="note-article" data-panel="visuals" hidden>
  <header class="gallery-head">
    <h1>视觉块系统 · 黑白编排语法</h1>
    <p>同一批内容，不改文案；所有图型共用一套语法：发丝线、衬线标题、灰阶层级、留白。没有彩色卡片、渐变、水印数字和独立外框，图块属于正文这张纸。</p>
  </header>
  <div class="spec-grid">
    <div class="spec-cell"><small>01 · 层级</small><b>标题用衬线，标签用等宽</b><p>图块只保留“图号 / 类型 / 标题 / 主体 / 注”五层，每层靠字号和灰度区分。</p></div>
    <div class="spec-cell"><small>02 · 线条</small><b>发丝线分隔，不用底色卡片</b><p>横线承担分组；唯一强调是正文标题上方或关键行的黑色主线。</p></div>
    <div class="spec-cell"><small>03 · 色彩</small><b>只用纸白、油墨黑和灰</b><p>原先生成器里的 blue/gold/green/red 都映射到灰阶；强调靠字重和留白，不靠色相。</p></div>
    <div class="spec-cell"><small>04 · 归属</small><b>图块是正文的一段，不是挂件</b><p>同一版心、同一基线、同一注脚；导出与窄屏都不改变它的阅读顺序。</p></div>
  </div>
  <div class="gallery-section">${visualItems}</div>
</article>`

const quoteSource = findMarkdownSample(files, (raw) => {
  const match = raw.match(/^(?:> .+\r?\n?){1,4}/m)
  return match ? match[0].trim() : ''
})
const tableSource = findMarkdownSample(files, (raw) => {
  const match = raw.match(/(?:^\|.+\|\s*\r?\n?){2,}/m)
  return match ? match[0].trim() : ''
})
const codeSource = findMarkdownSample(files, (raw) => {
  const match = raw.match(/```(?!html|vf-|mermaid)[a-zA-Z0-9_-]*\r?\n[\s\S]*?```/)
  return match ? match[0] : ''
})
const listSource = findMarkdownSample(files, (raw) => {
  const match = raw.match(/(?:^- .+\r?\n?){3,}/m)
  return match ? match[0].trim() : ''
})

const quoteSample = quoteSource
  ? marked.parse(quoteSource)
  : '<blockquote>“这样三个不同 agent 互相 review 之后，我就会觉得比较放心”</blockquote>'
const tableSample = tableSource ? wrapTables(marked.parse(tableSource)) : ''
const codeSample = codeSource ? marked.parse(codeSource) : ''
const listSample = listSource ? marked.parse(listSource) : ''

const blocksHtml = `
<article class="note-article" data-panel="blocks" hidden>
  <header class="gallery-head">
    <h1>排版组件 · Markdown 内容块</h1>
    <p>标题、导语、段落、小节、列表、引文、表格、代码和标注都在同一张纸上，按同一套字号、行高、灰度与线宽编排。</p>
  </header>
  <section class="block-sample">
    <div class="block-sample-title">导语与正文 · 开篇放大，正文保持稳定节奏</div>
    <div class="article-body">
      <h2>小节标题：判断句优先，靠留白和细线分段</h2>
      <p>让 bot 自主跑，前提是有一套能让人放心的检查方式。作者说团队的做法分三层：AI 互相 review、人工 review、全组一起 review，前两层把量筛掉，人只做最后那一下判断。</p>
      <p>阅读段落保持固定行宽和行高；<span class="anno-hl">重点标注</span>只用灰阶底色和下划线，不破坏纸张感。</p>
    </div>
  </section>
  ${listSample ? `<section class="block-sample"><div class="block-sample-title">列表 · 只在不适合写成段落时使用</div><div class="article-body">${listSample}</div></section>` : ''}
  <section class="block-sample">
    <div class="block-sample-title">引文 · 黑线引导，不放大引号装饰</div>
    <div class="article-body">${quoteSample}</div>
  </section>
  ${tableSample ? `<section class="block-sample"><div class="block-sample-title">表格 · 顶线 + 行线，不用卡片外框</div><div class="article-body">${tableSample}</div></section>` : ''}
  ${codeSample ? `<section class="block-sample"><div class="block-sample-title">代码 · 纸面灰底，等宽字体</div><div class="article-body">${codeSample}</div></section>` : ''}
</article>`

const template = readFileSync(join(outDir, 'template.html'), 'utf8')
const output = template
  .replace('<!--READING_HTML-->', readingHtml)
  .replace('<!--VISUAL_GALLERY-->', visualsHtml)
  .replace('<!--BLOCK_GALLERY-->', blocksHtml)

writeFileSync(join(outDir, 'index.html'), output)
console.log(`Built demo/note-presentation-prototypes/index.html`)
console.log(`Reading note: ${relative(root, orcaPath)}`)
console.log(`Chars: ${plainBody.length}, visual kinds: ${visualItems ? kinds.filter((kind) => findVisualKind(kind, files)).join(', ') : ''}`)
