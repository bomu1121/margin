import { readFileSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { marked } from 'marked'

const root = process.cwd()
const outDir = join(root, 'demo/note-reader-redesign')

const NOTES = [
  {
    id: 'orca',
    file: 'sample-vault/待整理/4人团队怎么管上千个 bot？Orca 创始人梁津晶直播回放.md',
    label: 'Orca · 3 图连排',
  },
  {
    id: 'caocao',
    file: 'sample-vault/待整理/曹操明明可以走陆路，为什么非要打赤壁之战渡江？.md',
    label: '曹操·赤壁 · 2 图',
  },
]

const ICONS = {
  play: '<svg viewBox="0 0 24 24" aria-hidden="true"><polygon points="6 4 20 12 6 20 6 4"/></svg>',
  message: '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M7.9 20A9 9 0 1 0 4 16.1L2 22Z"/></svg>',
  more: '<svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="1"/><circle cx="19" cy="12" r="1"/><circle cx="5" cy="12" r="1"/></svg>',
}

const visualCssBlocks = new Set()

function escapeHtml(value) {
  return String(value)
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
}

function extractVisual(raw) {
  let css = ''
  const markup = raw
    .replace(/<style\b[^>]*>([\s\S]*?)<\/style>/gi, (_match, style) => {
      css += style + '\n'
      return ''
    })
    .trim()
  const safeCss = css
    .replace(/<\/?style\b[^>]*>/gi, '')
    .replace(/@import[\s\S]*?(?:;|$)/gi, '')
    .replace(/@namespace[\s\S]*?(?:;|$)/gi, '')
    .replace(/url\s*\([^)]*\)/gi, 'none')
    .replace(/expression\s*\(/gi, '')
    .replace(/javascript\s*:/gi, '')
    .replace(/behavior\s*:/gi, '')
    .trim()
  if (safeCss) visualCssBlocks.add(safeCss)
  return markup
    .replace(/<script\b[\s\S]*?<\/script>/gi, '')
    .replace(/\son[a-z]+\s*=\s*"[^"]*"/gi, '')
    .replace(/\son[a-z]+\s*=\s*'[^']*'/gi, '')
    .trim()
}

function cleanTitle(value) {
  return String(value)
    .replace(/<[^>]+>/g, '')
    .replace(/&amp;/g, '&')
    .replace(/&lt;/g, '<')
    .replace(/&gt;/g, '>')
    .trim()
}

function parseBlocks(markdown, noteId, state) {
  if (!markdown.trim()) return []
  const tokens = marked.lexer(markdown)
  const blocks = []
  for (const token of tokens) {
    if (token.type === 'space') continue
    if (token.type === 'code' && String(token.lang ?? '').trim().toLowerCase().startsWith('html')) {
      const markup = extractVisual(String(token.text ?? ''))
      if (!markup) continue
      state.visualSeq += 1
      blocks.push({
        type: 'visual',
        id: noteId + '-v' + state.visualSeq,
        kind: (markup.match(/class="ybv[^"]*?is-kind-([a-z]+)/) ?? [])[1] ?? 'visual',
        title: cleanTitle((markup.match(/class="ybv-title"[^>]*>([\s\S]*?)<\/h3>/) ?? [])[1] ?? ''),
        markup,
      })
      continue
    }
    const html = marked.parser([token]).trim()
    const className = token.type === 'blockquote' ? 'prose quote' : 'prose'
    blocks.push({
      type: 'markdown',
      html: `<div class="unit"><div class="${className}">${html}</div></div>`,
    })
  }
  return blocks
}

function parseSummary(markdown) {
  const items = []
  for (const line of markdown.split(/\r?\n/)) {
    const bullet = line.match(/^\s*[-*]\s+(.+)$/)
    if (bullet) {
      items.push(marked.parseInline(bullet[1].trim()))
    } else if (items.length && /^\s+\S/.test(line)) {
      items[items.length - 1] += ' ' + marked.parseInline(line.trim())
    }
  }
  return items
}

function parseGlossary(markdown) {
  const groups = []
  let current = null
  for (const line of markdown.split(/\r?\n/)) {
    const trimmed = line.trim()
    const category = trimmed.match(/^\*\*([^*]+)\*\*$/)
    if (category) {
      current = { name: category[1].trim(), items: [] }
      groups.push(current)
      continue
    }
    const item = trimmed.match(/^[-*]\s+(.+)$/)
    if (!item) continue
    if (!current) {
      current = { name: '词条', items: [] }
      groups.push(current)
    }
    current.items.push(marked.parseInline(item[1].trim()))
  }
  return groups
}

function parseNote(definition) {
  const raw = readFileSync(join(root, definition.file), 'utf8')
  const match = raw.match(/^---\r?\n([\s\S]*?)\r?\n---\r?\n?/)
  const meta = {}
  const tags = []
  let body = raw

  if (match) {
    let inTags = false
    for (const line of match[1].split(/\r?\n/)) {
      if (/^tags:\s*$/.test(line)) {
        inTags = true
        continue
      }
      if (inTags) {
        const tag = line.match(/^\s+-\s+"?([^"]+?)"?\s*$/)
        if (tag) {
          tags.push(tag[1])
          continue
        }
        if (line.trim()) inTags = false
      }
      const scalar = line.match(/^([^\s:][^:]*):\s*"?([\s\S]*?)"?\s*$/)
      if (scalar) meta[scalar[1].trim()] = scalar[2].trim()
    }
    body = raw.slice(match[0].length)
  }

  body = body.replace(/^\s*#\s+.*\r?\n+/, '')

  const lines = body.split(/\r?\n/)
  const leadLines = []
  const chunks = []
  let current = null
  for (const line of lines) {
    const heading = line.match(/^##\s+(.+)$/)
    if (heading) {
      current = { heading: heading[1].trim(), lines: [] }
      chunks.push(current)
    } else if (current) {
      current.lines.push(line)
    } else {
      leadLines.push(line)
    }
  }

  const authorTag = tags.find((tag) => /^(?:UP主|作者)[/／]/.test(tag)) ?? ''
  const note = {
    id: definition.id,
    label: definition.label,
    title: meta['标题'] || definition.file.split('/').pop()?.replace(/\.md$/i, '') || '未命名笔记',
    published: meta['发布日期'] || '',
    sourceUrl: meta['原始链接'] || '',
    bylineAuthor: authorTag.replace(/^(?:UP主|作者)[/／]\s*/, '').trim(),
    tags: tags.filter((tag) => tag !== authorTag),
    leadBlocks: [],
    sections: [],
    summary: [],
    glossary: [],
    visuals: [],
  }

  const state = { visualSeq: 0 }
  note.leadBlocks = parseBlocks(leadLines.join('\n'), definition.id, state)

  for (const chunk of chunks) {
    const markdown = chunk.lines.join('\n')
    if (['速览', '摘要', '核心结论'].includes(chunk.heading)) {
      note.summary = parseSummary(markdown)
      continue
    }
    if (chunk.heading === '速查') {
      note.glossary = parseGlossary(markdown)
      continue
    }
    note.sections.push({
      heading: chunk.heading,
      blocks: parseBlocks(markdown, definition.id, state),
    })
  }

  note.sections.forEach((section, sectionIndex) => {
    section.blocks.forEach((block) => {
      if (block.type !== 'visual') return
      block.sectionIndex = sectionIndex
      block.sectionHeading = section.heading
      note.visuals.push(block)
    })
  })

  const plainText = body
    .replace(/```[\s\S]*?```/g, '')
    .replace(/[#>*_`~\-|]/g, '')
    .replace(/\s+/g, '')
  note.chars = plainText.length
  return note
}

function planOccurrence(note) {
  const visuals = note.visuals
  const kept = []
  const dropped = new Map()
  const spacing = visuals.length > 1 && note.sections.length >= 4 ? 2 : 1

  for (let index = 0; index < visuals.length; index += 1) {
    const visual = visuals[index]
    const last = kept[kept.length - 1]
    const reasons = []

    if (last && last.sectionIndex === visual.sectionIndex) {
      reasons.push('同一小节已有视觉块')
    } else if (last && visual.sectionIndex - last.sectionIndex < spacing) {
      reasons.push('与上一张图仅隔 ' + (visual.sectionIndex - last.sectionIndex) + ' 个小节')
    }

    const duplicateKept = kept.some((item) => item.kind === visual.kind)
    const laterSameKind = visuals.slice(index + 1).some((item) => item.kind === visual.kind)
    const laterDifferentKind = visuals.slice(index + 1).some((item) => item.kind !== visual.kind)
    if (duplicateKept && laterDifferentKind) {
      reasons.push('重复 ' + visual.kind + ' 图型，后文还有不同图型可选')
    } else if (!duplicateKept && laterSameKind && reasons.length) {
      reasons.push('与后一张同为 ' + visual.kind + ' 图型')
    }

    if (reasons.length) dropped.set(visual.id, reasons)
    else kept.push(visual)
  }

  const keptSections = kept.map((item) => item.sectionIndex + 1)
  let summary = ''
  if (!visuals.length) {
    summary = '本篇没有视觉块。'
  } else if (!dropped.size) {
    if (kept.length === 1) {
      summary = '1 张保持；位于第 ' + keptSections[0] + ' 节。'
    } else {
      const gaps = []
      for (let index = 1; index < kept.length; index += 1) {
        gaps.push(kept[index].sectionIndex - kept[index - 1].sectionIndex)
      }
      summary =
        kept.length +
        ' 张保持；位于第 ' +
        keptSections.join('、') +
        ' 节，最小间隔 ' +
        Math.min(...gaps) +
        ' 节' +
        (new Set(kept.map((item) => item.kind)).size === kept.length ? '，图型不重复。' : '。')
    }
  } else {
    const removed = []
    for (const visual of visuals) {
      if (!dropped.has(visual.id)) continue
      removed.push('第 ' + (visual.sectionIndex + 1) + ' 节的 ' + visual.kind + '（' + dropped.get(visual.id).join('；') + '）')
    }
    summary =
      visuals.length +
      ' 张 → ' +
      kept.length +
      ' 张；移除 ' +
      removed.join('，') +
      '；保留第 ' +
      keptSections.join('、') +
      ' 节。'
  }

  return {
    kept,
    keptIds: new Set(kept.map((item) => item.id)),
    dropped,
    pinnedId: kept[0]?.id ?? '',
    hasDrops: dropped.size > 0,
    summary,
  }
}

function renderByline(note) {
  const parts = []
  if (note.chars) parts.push(`<span class="byline-count">${note.chars.toLocaleString('zh-CN')} 字</span>`)
  if (note.published) parts.push(`<span class="byline-date">视频 ${escapeHtml(note.published)}</span>`)
  if (note.bylineAuthor) parts.push(`<span class="byline-author">${escapeHtml(note.bylineAuthor)}</span>`)
  if (note.sourceUrl) {
    parts.push(
      `<span class="byline-prov"><button type="button" class="byline-link" title="在应用内看原视频">${ICONS.play}原视频</button></span>`,
    )
  }
  return parts.join('')
}

function renderTags(note) {
  if (!note.tags.length) return ''
  return (
    '<div class="tags">' +
    note.tags
      .map((tag, index) => {
        const label = tag.includes('/') ? tag.split('/').pop() || tag : tag
        const className = index === 0 && tag.startsWith('领域/') ? 'tag tag--domain' : 'tag'
        return `<a class="${className}" href="#" title="${escapeHtml(tag)}">${escapeHtml(label)}</a>`
      })
      .join('') +
    '</div>'
  )
}

function renderActions() {
  return [
    `<button type="button" class="note-action-btn" title="问笔记库">${ICONS.message}<span>问笔记</span></button>`,
    `<button type="button" class="note-action-btn" title="插件命令">${ICONS.more}<span>更多</span></button>`,
  ].join('')
}

function renderTakes(note) {
  if (!note.summary.length) return ''
  const items = note.summary
    .map(
      (item, index) =>
        `<li class="take"><span class="take-n">${String(index + 1).padStart(2, '0')}</span><div class="unit"><div class="prose"><p>${item}</p></div></div></li>`,
    )
    .join('\n')
  return `<section class="takes"><div class="takes-head"><b>速览</b><span>${note.summary.length} 条判断</span></div><ol>${items}</ol></section>`
}

function renderGlossary(note) {
  if (!note.glossary.length) return ''
  const count = note.glossary.reduce((total, group) => total + group.items.length, 0)
  const groups = note.glossary
    .map((group) => {
      const items = group.items
        .map((item) => `<div class="gloss-item"><div class="unit"><div class="prose"><p>${item}</p></div></div></div>`)
        .join('')
      return `<div class="gloss-cat">${escapeHtml(group.name)}</div><div class="gloss-grid">${items}</div>`
    })
    .join('\n')
  return `<section class="gloss"><div class="gloss-head"><h2>速查</h2><span>${count} 条</span></div>${groups}</section>`
}

function localizeVisual(markup) {
  return markup
    .replace(/<span class="ybv-fig">FIG\.\s*(\d+)<\/span>/g, '<span class="ybv-fig">图 $1</span>')
    .replace(/<span class="ybv-kicker">([^<]+?)\s*·\s*[A-Z][A-Z ]+<\/span>/g, '<span class="ybv-kicker">$1</span>')
}

function addVisualPins(markup) {
  let result = markup
  result = result.replace('<div class="ybv-mast">', '<div class="ybv-mast"><span class="diff-pin">2</span>')
  result = result.replace(/(<h3 class="ybv-title"[^>]*>)/, '$1<span class="diff-pin">3</span>')
  result = result.replace(/(<div class="ybv-body[^"]*"[^>]*>)/, '$1<span class="diff-pin">4</span>')
  const closeIndex = result.lastIndexOf('</div></div>')
  if (closeIndex >= 0) {
    result = result.slice(0, closeIndex) + '<span class="diff-pin pin-layout">5</span>' + result.slice(closeIndex)
  }
  return result
}

function visualUnit(markup) {
  return `<div class="unit unit--visual"><div class="prose"><div class="yb-visual-frame"><div class="yb-visual">${markup}</div></div></div></div>`
}

function ruleNote(kind, label, text) {
  return `<div class="visual-rule-note is-${kind}"><span class="diff-pin">1</span><b>${escapeHtml(label)}</b><span>${escapeHtml(text)}</span></div>`
}

function renderBlocks(blocks, context) {
  const output = []
  for (const block of blocks) {
    if (block.type !== 'visual') {
      output.push(block.html)
      continue
    }

    if (context.mode === 'proposal') {
      const occurrence = context.note.occurrence
      if (!occurrence.keptIds.has(block.id)) {
        const reasons = occurrence.dropped.get(block.id) ?? []
        output.push(ruleNote('drop', '出图规则拦截', '第 ' + (block.sectionIndex + 1) + ' 节 ' + block.kind + '：' + reasons.join('；')))
        continue
      }
      let markup = localizeVisual(block.markup)
      if (block.id === occurrence.pinnedId) {
        markup = addVisualPins(markup)
      }
      output.push(visualUnit(markup))
      if (block.id === occurrence.pinnedId && !occurrence.hasDrops) {
        output.push(ruleNote('keep', '出图规则通过', occurrence.summary))
      }
      continue
    }

    output.push(visualUnit(block.markup))
  }
  return output.join('\n')
}

function renderSections(note, mode) {
  return note.sections
    .map(
      (section) =>
        `<section class="sec"><h2>${escapeHtml(section.heading)}</h2>${renderBlocks(section.blocks, { note, mode })}</section>`,
    )
    .join('\n')
}

const notes = NOTES.map(parseNote)
for (const note of notes) {
  note.occurrence = planOccurrence(note)
}

const css = readFileSync(join(outDir, 'prototype.css'), 'utf8')
const js = readFileSync(join(outDir, 'prototype.js'), 'utf8')
const visualCss = [...visualCssBlocks].join('\n')

const currentDocs = notes
  .map((note, index) => {
    const context = { hidden: index > 0 }
    const className = 'pane-doc note-content sheet-doc current-doc'
    const lead = renderBlocks(note.leadBlocks, { note, mode: 'current' })
    return `<article class="${className}" data-note="${note.id}"${context.hidden ? ' hidden' : ''}>
      <div class="doc">
        <div class="doc-main">
          <header class="note-title-row"><h1 class="note-title">${escapeHtml(note.title)}</h1></header>
          ${lead ? `<div class="lead-zone">${lead}</div>` : ''}
          <div class="note-meta">
            <div class="note-byline">${renderByline(note)}</div>
            <div class="note-meta-foot">${renderTags(note)}<span class="byline-actions">${renderActions()}</span></div>
          </div>
          ${renderTakes(note)}
          ${renderSections(note, 'current')}
          ${renderGlossary(note)}
        </div>
      </div>
    </article>`
  })
  .join('\n')

const proposalDocs = notes
  .map((note, index) => {
    const lead = renderBlocks(note.leadBlocks, { note, mode: 'proposal' })
    return `<article class="pane-doc note-content sheet-doc current-doc visual-proposal" data-note="${note.id}"${index > 0 ? ' hidden' : ''}>
      <div class="doc">
        <div class="doc-main">
          <header class="note-title-row"><h1 class="note-title">${escapeHtml(note.title)}</h1></header>
          ${lead ? `<div class="lead-zone">${lead}</div>` : ''}
          <div class="note-meta">
            <div class="note-byline">${renderByline(note)}</div>
            <div class="note-meta-foot">${renderTags(note)}<span class="byline-actions">${renderActions()}</span></div>
          </div>
          ${renderTakes(note)}
          ${renderSections(note, 'proposal')}
          ${renderGlossary(note)}
        </div>
      </div>
    </article>`
  })
  .join('\n')

const prototypeData = {
  occurrence: Object.fromEntries(notes.map((note) => [note.id, note.occurrence.summary])),
  counts: Object.fromEntries(
    notes.map((note) => [note.id, { current: note.visuals.length, proposal: note.occurrence.kept.length }]),
  ),
  layers: {
    tri: {
      summary: '三栏承重（默认）：把并列的订阅 / 机器 / 隔离做成三根等宽立柱，共用一条底线；每栏按“序号 → 类别 → 判断 → 解释”分层。',
      detail: '为什么这样改：三项是同时成立的三个前提，不是上下级依赖；三栏 + 共用底线比三行列表更准确。依据视觉层级（尺度 / 对比 / 分组）和数据墨水比，去掉无意义的渐变、竖线和装饰大号。',
    },
    rows: {
      summary: '横排：保留三行结构，去掉逐层右移，保留灰阶渐变和装饰序号。',
      detail: '适合比较三行的信息密度，但仍然是列表语法，结构表达弱于三栏承重。',
    },
    stack: {
      summary: '原版阶梯：保留原始的逐层右移、灰阶渐变和装饰序号，只做黑白灰与字号修正。',
      detail: '变化最小，但阶梯缩进容易被误读为层级从属关系。',
    },
  },
  compare: {
    matrix: {
      summary: '双栏对照（默认）：表头和数据行共用同一套 96px 维度栏 + 两列栅格，共用一条中轴线和行分隔，去掉卡片头、渐变和斑马纹。',
      detail: '为什么这样改：原版在宽容器下表头是 110px 栏、数据行却是 120px 栏，列本来就没对齐；这是“两条路线 × 同一组维度”的对照，不是数据表。统一栅格后用衬线判断句和留白建立主次。',
    },
    original: {
      summary: '原版：保留两列渐变卡片头、交替行底纹和左侧维度栏，只做黑白灰与字号修正。',
      detail: '变化最小，但卡片列头和斑马纹仍然更像后台表格。',
    },
  },
}

const html = `<!doctype html>
<html lang="zh-CN">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>文溯 · 视觉块对比原型</title>
<style>
${css}
${visualCss}
</style>
</head>
<body data-theme="light" data-mode="compare" data-note="orca" data-layers="tri" data-compare="matrix">
<header class="proto-bar">
  <div class="proto-title" title="页面骨架保持原样，只改视觉块：黑白灰、出现逻辑与局部图型">
    <b>视觉块对比</b>
  </div>
  <div class="proto-controls">
    <div class="control">
      <span class="control-label">看</span>
      <div class="seg" data-control="mode" role="group" aria-label="对比模式">
        <button type="button" data-value="compare" aria-pressed="true">并排</button>
        <button type="button" data-value="current" aria-pressed="false">现状</button>
        <button type="button" data-value="proposal" aria-pressed="false">提案</button>
        <button type="button" data-value="annotated" aria-pressed="false">差异标注</button>
      </div>
    </div>
    <div class="control">
      <span class="control-label">内容</span>
      <div class="seg" data-control="note" role="group" aria-label="笔记内容">
        ${NOTES.map((item, index) => `<button type="button" data-value="${item.id}" aria-pressed="${index === 0}">${escapeHtml(item.label)}</button>`).join('')}
      </div>
    </div>
    <div class="control">
      <span class="control-label">分层图</span>
      <div class="seg" data-control="layers" role="group" aria-label="层级图布局">
        <button type="button" data-value="tri" aria-pressed="true">三栏承重</button>
        <button type="button" data-value="rows" aria-pressed="false">横排</button>
        <button type="button" data-value="stack" aria-pressed="false">原版阶梯</button>
      </div>
    </div>
    <div class="control">
      <span class="control-label">对照图</span>
      <div class="seg" data-control="compare" role="group" aria-label="对照图布局">
        <button type="button" data-value="matrix" aria-pressed="true">双栏</button>
        <button type="button" data-value="original" aria-pressed="false">原版</button>
      </div>
    </div>
    <div class="seg" data-control="theme" role="group" aria-label="主题">
      <button type="button" data-value="light" aria-pressed="true">浅色</button>
      <button type="button" data-value="dark" aria-pressed="false">深色</button>
    </div>
    <button type="button" class="proto-action" id="jumpVisual" title="两侧同时滚动到第一张视觉块">定位首图</button>
  </div>
</header>

<main class="stage">
  <div class="compare-grid">
    <section class="pane pane--current" aria-label="现状">
      <header class="pane-head">
        <span class="pane-tag">现状</span>
        <div class="pane-head-copy">
          <b>生产笔记原样</b>
          <small>页面标题、正文列、信息条、章节全部不动 · 视觉块按当前生成结果渲染</small>
        </div>
        <span class="pane-metric js-current-count">${notes[0].visuals.length} 张视觉块</span>
      </header>
      <div class="pane-canvas">
        <div class="pane-fit">${currentDocs}</div>
      </div>
    </section>

    <section class="pane pane--proposal" aria-label="提案">
      <header class="pane-head">
        <span class="pane-tag">提案</span>
        <div class="pane-head-copy">
          <b>只改视觉块</b>
          <small>黑白灰视觉块 · 出现逻辑防连排与重复 · 对照图默认双栏 · 层级图默认三栏承重，均可切回原版</small>
        </div>
        <span class="pane-metric js-proposal-count">${notes[0].occurrence.kept.length} 张视觉块</span>
      </header>
      <div class="pane-canvas">
        <div class="pane-fit">${proposalDocs}</div>
      </div>
    </section>

    <aside class="annotation-panel" aria-label="视觉块改动说明">
      <header class="ann-head">
        <b>视觉块改了什么</b>
        <span>编号对应页面上的蓝点，切到“差异标注”查看</span>
      </header>
      <ol class="ann-list">
        <li class="ann-item">
          <span class="ann-n">1</span>
          <div class="ann-copy">
            <b>出图位置与密度</b>
            <p class="js-occurrence-summary">${escapeHtml(notes[0].occurrence.summary)}</p>
            <em>规则：同一小节最多 1 张；≥4 个小节时相邻小节不连出；优先保留不同图型。仓库 225 篇带视觉块笔记中，188 篇多图，106 篇存在相邻小节连出，34 篇有重复图型。</em>
          </div>
        </li>
        <li class="ann-item">
          <span class="ann-n">2</span>
          <div class="ann-copy">
            <b>编号与眉题</b>
            <p>把 <code>FIG. 01</code> 改成 <code>图 01</code>，默认眉题去掉大写英文后缀，只保留“流程 / 对照 / 层级”等中文。</p>
            <em>旧：英文编号和“流程 · PROCESS”重复表达同一信息，顶部还有渐变横线。</em>
          </div>
        </li>
        <li class="ann-item">
          <span class="ann-n">3</span>
          <div class="ann-copy">
            <b>标题层级</b>
            <p>图内标题从约 32px / 600 收敛到约 24px / 600，明确低于文章小节标题 26px。</p>
            <em>旧：ybv-title 最大 38px，实际约 32px，比正文 H2 还大，视觉块抢正文层级。</em>
          </div>
        </li>
        <li class="ann-item">
          <span class="ann-n">4</span>
          <div class="ann-copy">
            <b>对照图设计（顶部可切）</b>
            <p class="js-compare-summary">${escapeHtml(prototypeData.compare.matrix.summary)}</p>
            <em class="js-compare-detail">${escapeHtml(prototypeData.compare.matrix.detail)}</em>
          </div>
        </li>
        <li class="ann-item">
          <span class="ann-n">5</span>
          <div class="ann-copy">
            <b>小字与留白</b>
            <p>图号、眉题、时间、行列头、图注统一到 12px。</p>
            <em>旧：图号、轴标、列头等大量 10.5–11px 小字。</em>
          </div>
        </li>
        <li class="ann-item">
          <span class="ann-n">6</span>
          <div class="ann-copy">
            <b>层级图设计（顶部可切）</b>
            <p class="js-layer-summary">${escapeHtml(prototypeData.layers.tri.summary)}</p>
            <em class="js-layer-detail">${escapeHtml(prototypeData.layers.tri.detail)}</em>
          </div>
        </li>
      </ol>
      <div class="ann-foot">页面骨架、正文列宽、标题、信息条、标签和按钮完全没动。视觉块统一黑白灰；对照图默认改为双栏，层级图默认改为三栏承重，顶部都可切回原版。依据：NN/g 视觉层级（对比 / 尺度 / 分组）与 Tufte 数据墨水比。</div>
    </aside>
  </div>
</main>

<script id="prototype-data" type="application/json">${JSON.stringify(prototypeData).replace(/</g, '\\u003c')}</script>
<script>
${js}
</script>
</body>
</html>
`

writeFileSync(join(outDir, 'index.html'), html, 'utf8')
console.log(`Wrote ${join(outDir, 'index.html')} (${(Buffer.byteLength(html) / 1024).toFixed(1)} KB)`)
