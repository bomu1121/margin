import { readFileSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'

const dir = join(process.cwd(), 'demo/note-design-references')
const sites = JSON.parse(readFileSync(join(dir, 'sites.json'), 'utf8')).filter((site) => site.ok)

const monoIds = new Set([
  '01-stripe-press', '02-stripe-press-book', '03-tufte-css', '04-steph-ango',
  '05-works-in-progress', '07-browser-company', '09-robin-sloan', '11-ruanyifeng',
  '12-liqi', '13-quartz', '14-andy-matuschak', '15-are-na', '16-notion-help',
  '17-linear-docs', '18-vercel-geist', '19-stripe-docs', '21-bear', '22-ia-writer',
])
const GROUPS = {
  '01': '出版与编辑', '02': '出版与编辑', '03': '出版与编辑',
  '05': '出版与编辑', '07': '出版与编辑', '08': '出版与编辑',
  '04': '个人与长文', '09': '个人与长文', '10': '个人与长文',
  '11': '个人与长文', '12': '个人与长文',
  '06': '图文与科研',
  '13': '笔记与知识库', '14': '笔记与知识库', '15': '笔记与知识库',
  '16': '文档与产品', '17': '文档与产品', '18': '文档与产品', '19': '文档与产品',
  '20': '阅读与写作工具', '21': '阅读与写作工具', '22': '阅读与写作工具',
}
const data = sites.map((site) => ({
  id: site.id,
  number: site.id.slice(0, 2),
  title: site.title,
  category: GROUPS[site.id.slice(0, 2)] || site.category,
  originalCategory: site.category,
  url: site.url,
  note: site.note,
  image: `shots/${site.id}.png`,
  mono: monoIds.has(site.id),
}))

const html = `<!doctype html>
<html lang="zh-CN">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>笔记展示参考 · 22 个真实网站</title>
<style>
*{box-sizing:border-box}
html,body{margin:0;min-height:100%}
body{background:#f2f2f2;color:#171717;font:13px/1.5 "Segoe UI Variable Text","Segoe UI","PingFang SC","Microsoft YaHei",sans-serif;-webkit-font-smoothing:antialiased}
button,input{font:inherit;color:inherit}
button{cursor:pointer}
.top{position:sticky;top:0;z-index:20;border-bottom:1px solid #dedede;background:rgba(250,250,250,.96);backdrop-filter:blur(8px)}
.top-in{display:flex;align-items:center;gap:14px;width:min(1480px,100%);min-height:56px;margin:0 auto;padding:10px 20px}
.title{min-width:0;margin-right:auto}
.title b{display:block;font-size:15px;font-weight:600;line-height:1.3}
.title span{display:block;margin-top:2px;color:#737373;font-size:12px}
.filters{display:flex;gap:4px;flex-wrap:wrap;justify-content:flex-end}
.filters button{height:28px;padding:0 10px;border:1px solid transparent;border-radius:6px;background:transparent;color:#555;font-size:12px;white-space:nowrap}
.filters button:hover{background:#ececec;color:#171717}
.filters button.is-active{border-color:#d5d5d5;background:#fff;color:#171717;font-weight:500}
.search{width:180px;height:30px;padding:0 10px;border:1px solid #dedede;border-radius:6px;background:#fff;font-size:12px;outline:none}
.search:focus{border-color:#999}
.bar{display:flex;align-items:center;gap:10px;width:min(1480px,100%);margin:0 auto;padding:10px 20px 0;color:#666;font-size:12px}
.picked{display:flex;align-items:center;gap:6px;flex-wrap:wrap;min-width:0}
.pick-chip{display:inline-flex;align-items:center;gap:4px;height:24px;padding:0 8px;border-radius:5px;background:#171717;color:#fff;font-size:12px}
.pick-chip button{border:0;background:transparent;color:#cfcfcf;padding:0;font-size:13px;line-height:1}
.pick-chip button:hover{color:#fff}
.bar-note{margin-left:auto;color:#737373}
.grid{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:22px;width:min(1480px,100%);margin:0 auto;padding:18px 20px 60px}
.card{min-width:0;overflow:hidden;border:1px solid #dedede;border-radius:8px;background:#fff;transition:border-color .12s ease,box-shadow .12s ease}
.card:hover{border-color:#bdbdbd;box-shadow:0 3px 14px rgba(0,0,0,.06)}
.card.is-picked{border-color:#171717;box-shadow:0 0 0 1px #171717}
.shot-wrap{position:relative;overflow:hidden;border-bottom:1px solid #ececec;background:#f5f5f5;aspect-ratio:3/2}
.shot{display:block;width:100%;height:100%;object-fit:cover;object-position:top center;cursor:zoom-in;transition:transform .35s cubic-bezier(.22,1,.36,1)}
.card:hover .shot{transform:scale(1.012)}
.num{position:absolute;top:9px;left:9px;display:inline-flex;align-items:center;justify-content:center;min-width:28px;height:24px;padding:0 6px;border-radius:5px;background:rgba(20,20,20,.82);color:#fff;font-size:12px;font-weight:500;letter-spacing:.02em}
.pick{position:absolute;top:9px;right:9px;display:inline-flex;align-items:center;gap:5px;height:26px;padding:0 9px;border:1px solid rgba(255,255,255,.5);border-radius:6px;background:rgba(20,20,20,.72);color:#fff;font-size:12px}
.pick:hover{background:rgba(20,20,20,.9)}
.card.is-picked .pick{background:#fff;border-color:#fff;color:#171717}
.body{padding:13px 15px 15px}
.head{display:flex;align-items:baseline;gap:8px;min-width:0}
.head h2{margin:0;font-size:15px;font-weight:600;line-height:1.4;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
.cat{flex:none;color:#737373;font-size:12px}
.note{margin:7px 0 0;color:#4c4c4c;font-size:13px;line-height:1.65}
.foot{display:flex;align-items:center;gap:10px;margin-top:11px}
.tags{display:flex;gap:5px;flex-wrap:wrap}
.tag{display:inline-flex;align-items:center;height:21px;padding:0 7px;border:1px solid #e1e1e1;border-radius:4px;color:#666;font-size:11.5px}
.tag.mono{border-color:#c9c9c9;color:#171717}
.open{margin-left:auto;color:#393939;font-size:12px;text-decoration:none;white-space:nowrap}
.open:hover{text-decoration:underline;text-underline-offset:3px}
.modal{position:fixed;inset:0;z-index:100;display:grid;place-items:center;padding:24px;background:rgba(10,10,10,.86)}
.modal[hidden]{display:none!important}
.modal-box{display:flex;flex-direction:column;width:min(1320px,100%);max-height:calc(100vh - 48px);overflow:hidden;border-radius:8px;background:#fff;box-shadow:0 24px 70px rgba(0,0,0,.45)}
.modal-top{display:flex;align-items:center;gap:12px;flex:none;padding:12px 16px;border-bottom:1px solid #ececec}
.modal-top b{font-size:14px;font-weight:600}
.modal-top .cat{color:#737373}
.modal-actions{display:flex;align-items:center;gap:8px;margin-left:auto}
.modal-actions button,.modal-actions a{display:inline-flex;align-items:center;height:28px;padding:0 10px;border:1px solid #dedede;border-radius:6px;background:#fff;color:#393939;font-size:12px;text-decoration:none}
.modal-actions button:hover,.modal-actions a:hover{background:#f4f4f4}
.modal-actions button.is-picked{background:#171717;border-color:#171717;color:#fff}
.modal-note{flex:none;padding:10px 16px;border-bottom:1px solid #ececec;color:#4c4c4c;font-size:12.5px;line-height:1.65}
.modal-img-wrap{flex:1;min-height:0;overflow:auto;background:#f4f4f4}
.modal-img{display:block;width:100%;height:auto}
.empty{display:none;padding:60px 20px;text-align:center;color:#777;font-size:13px}
@media(max-width:980px){.grid{grid-template-columns:1fr}.top-in{flex-wrap:wrap}.title{flex:1 1 100%}.filters{justify-content:flex-start}.search{order:3;width:100%}.bar{flex-wrap:wrap}.bar-note{margin-left:0;width:100%}}
</style>
</head>
<body>
<header class="top">
  <div class="top-in">
    <div class="title">
      <b>笔记展示 · 参考网站</b>
      <span>22 个真实页面截图。点截图看大图，勾选你喜欢的编号，最后把编号告诉我即可。</span>
    </div>
    <div class="filters" id="filters"></div>
    <input class="search" id="search" type="search" placeholder="搜索标题或看点…" aria-label="搜索参考">
  </div>
  <div class="bar">
    <div class="picked" id="picked"></div>
    <div class="bar-note">参考板只展示截图与链接；所有页面版权归原站所有。</div>
  </div>
</header>
<main class="grid" id="grid"></main>
<div class="empty" id="empty">没有匹配的参考</div>

<div class="modal" id="modal" hidden role="dialog" aria-modal="true" aria-label="参考大图">
  <div class="modal-box">
    <div class="modal-top">
      <b id="modalTitle"></b>
      <span class="cat" id="modalCategory"></span>
      <div class="modal-actions">
        <button type="button" id="modalPick"></button>
        <a id="modalOpen" target="_blank" rel="noreferrer">打开原站 ↗</a>
        <button type="button" id="modalClose">关闭</button>
      </div>
    </div>
    <div class="modal-note" id="modalNote"></div>
    <div class="modal-img-wrap"><img class="modal-img" id="modalImg" alt=""></div>
  </div>
</div>

<script>
(() => {
  const SITES = ${JSON.stringify(data)};
  const KEY = 'yb.note.design.refs.picked';
  const picked = new Set(JSON.parse(localStorage.getItem(KEY) || '[]'));
  const grid = document.getElementById('grid')
  const filters = document.getElementById('filters')
  const search = document.getElementById('search')
  const pickedEl = document.getElementById('picked')
  const empty = document.getElementById('empty')
  const modal = document.getElementById('modal')
  const modalImg = document.getElementById('modalImg')
  const modalTitle = document.getElementById('modalTitle')
  const modalCategory = document.getElementById('modalCategory')
  const modalNote = document.getElementById('modalNote')
  const modalOpen = document.getElementById('modalOpen')
  const modalPick = document.getElementById('modalPick')
  let activeCategory = '全部'
  let current = null

  const categories = ['全部', ...Array.from(new Set(SITES.map((s) => s.category)))]
  const categoryKey = (site) => site.category

  function save() {
    try { localStorage.setItem(KEY, JSON.stringify(Array.from(picked))) } catch {}
  }
  function renderPicked() {
    pickedEl.innerHTML = ''
    if (!picked.size) {
      const span = document.createElement('span')
      span.textContent = '还没有勾选'
      pickedEl.appendChild(span)
      return
    }
    SITES.filter((s) => picked.has(s.id)).forEach((site) => {
      const chip = document.createElement('span')
      chip.className = 'pick-chip'
      chip.textContent = site.number
      const x = document.createElement('button')
      x.type = 'button'
      x.setAttribute('aria-label', '取消选择 ' + site.number)
      x.textContent = '×'
      x.addEventListener('click', () => { picked.delete(site.id); save(); render() })
      chip.appendChild(x)
      pickedEl.appendChild(chip)
    })
  }
  function togglePick(id) {
    if (picked.has(id)) picked.delete(id)
    else picked.add(id)
    save()
    render()
    if (current?.id === id) updateModalPick()
  }
  function renderFilters() {
    filters.innerHTML = ''
    categories.forEach((cat) => {
      const button = document.createElement('button')
      button.type = 'button'
      button.textContent = cat === '全部' ? '全部' : cat
      button.className = cat === activeCategory ? 'is-active' : ''
      button.addEventListener('click', () => { activeCategory = cat; renderFilters(); render() })
      filters.appendChild(button)
    })
  }
  function matches(site) {
    const q = search.value.trim().toLowerCase()
    const catOk = activeCategory === '全部' || categoryKey(site) === activeCategory
    const text = [site.title, site.category, site.note, site.mono ? '黑白灰' : ''].join(' ').toLowerCase()
    return catOk && (!q || text.includes(q))
  }
  function render() {
    grid.innerHTML = ''
    const list = SITES.filter(matches)
    empty.style.display = list.length ? 'none' : 'block'
    list.forEach((site) => {
      const card = document.createElement('article')
      card.className = 'card' + (picked.has(site.id) ? ' is-picked' : '')
      card.innerHTML = \`
        <div class="shot-wrap">
          <img class="shot" src="\${site.image}" alt="\${site.title} 页面截图" loading="lazy">
          <span class="num">\${site.number}</span>
          <button type="button" class="pick">\${picked.has(site.id) ? '已选' : '选这个'}</button>
        </div>
        <div class="body">
          <div class="head"><h2 title="\${site.title}">\${site.number} · \${site.title}</h2><span class="cat">\${site.category}</span></div>
          <p class="note">\${site.note}</p>
          <div class="foot">
            <div class="tags">\${site.mono ? '<span class="tag mono">黑白灰倾向</span>' : ''}</div>
            <a class="open" href="\${site.url}" target="_blank" rel="noreferrer">打开原站 ↗</a>
          </div>
        </div>\`
      card.querySelector('.pick').addEventListener('click', (event) => { event.stopPropagation(); togglePick(site.id) })
      card.querySelector('.shot').addEventListener('click', () => openModal(site))
      grid.appendChild(card)
    })
    renderPicked()
  }
  function updateModalPick() {
    if (!current) return
    modalPick.textContent = picked.has(current.id) ? '已选 ' + current.number : '选这个'
    modalPick.classList.toggle('is-picked', picked.has(current.id))
  }
  function openModal(site) {
    current = site
    modalImg.src = site.image
    modalImg.alt = site.title + ' 页面截图'
    modalTitle.textContent = site.number + ' · ' + site.title
    modalCategory.textContent = site.category
    modalNote.textContent = site.note
    modalOpen.href = site.url
    updateModalPick()
    modal.hidden = false
  }
  function closeModal() { modal.hidden = true; current = null; modalImg.src = '' }
  modalPick.addEventListener('click', () => { if (current) togglePick(current.id) })
  document.getElementById('modalClose').addEventListener('click', closeModal)
  modal.addEventListener('click', (event) => { if (event.target === modal) closeModal() })
  document.addEventListener('keydown', (event) => { if (event.key === 'Escape' && !modal.hidden) closeModal() })
  search.addEventListener('input', render)
  renderFilters()
  render()
})()
</script>
</body>
</html>`

writeFileSync(join(dir, 'index.html'), html)
console.log(`Built demo/note-design-references/index.html with ${data.length} references`)
