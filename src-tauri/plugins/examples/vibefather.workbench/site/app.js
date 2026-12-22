const root = document.getElementById('app')
const embedded = window.parent !== window

const ICONS = {
  play: '<polygon points="6 3 20 12 6 21 6 3"/>',
  square: '<rect width="15" height="15" x="4.5" y="4.5" rx="2"/>',
  folder: '<path d="M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z"/>',
  folderOpen: '<path d="m6 14 1.45-2.9A2 2 0 0 1 9.24 10H20a2 2 0 0 1 1.94 2.5l-1.55 6a2 2 0 0 1-1.94 1.5H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h3.93a2 2 0 0 1 1.66.9l.82 1.2a2 2 0 0 0 1.66.9H18a2 2 0 0 1 2 2v2"/>',
  fileText: '<path d="M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7Z"/><path d="M14 2v4a2 2 0 0 0 2 2h4"/><path d="M10 9H8"/><path d="M16 13H8"/><path d="M16 17H8"/>',
  bookOpen: '<path d="M12 7v14"/><path d="M3 18a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1h5a4 4 0 0 1 4 4 4 4 0 0 1 4-4h5a1 1 0 0 1 1 1v13a1 1 0 0 1-1 1h-6a3 3 0 0 0-3 3 3 3 0 0 0-3-3z"/>',
  map: '<path d="M14.106 5.553a2 2 0 0 0 1.788 0l3.659-1.83A1 1 0 0 1 21 4.619v12.764a1 1 0 0 1-.553.894l-4.553 2.277a2 2 0 0 1-1.788 0l-4.212-2.106a2 2 0 0 0-1.788 0l-3.659 1.83A1 1 0 0 1 3 19.381V6.618a1 1 0 0 1 .553-.894l4.553-2.277a2 2 0 0 1 1.788 0z"/><path d="M15 5.764v15"/><path d="M9 3.236v15"/>',
  plus: '<path d="M5 12h14"/><path d="M12 5v14"/>',
  refresh: '<path d="M3 12a9 9 0 0 1 9-9 9.75 9.75 0 0 1 6.74 2.74L21 8"/><path d="M21 3v5h-5"/><path d="M21 12a9 9 0 0 1-9 9 9.75 9.75 0 0 1-6.74-2.74L3 16"/><path d="M8 16H3v5"/>',
  external: '<path d="M15 3h6v6"/><path d="M10 14 21 3"/><path d="M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6"/>',
  pencil: '<path d="M21.174 6.812a1 1 0 0 0-3.986-3.987L3.842 16.174a2 2 0 0 0-.5.83l-1.321 4.352a.5.5 0 0 0 .623.622l4.353-1.32a2 2 0 0 0 .83-.497z"/><path d="m15 5 4 4"/>',
  trash: '<path d="M3 6h18"/><path d="M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6"/><path d="M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2"/><line x1="10" x2="10" y1="11" y2="17"/><line x1="14" x2="14" y1="11" y2="17"/>',
  search: '<circle cx="11" cy="11" r="8"/><path d="m21 21-4.3-4.3"/>',
  alert: '<path d="m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3"/><path d="M12 9v4"/><path d="M12 17h.01"/>',
  loader: '<path d="M21 12a9 9 0 1 1-6.219-8.56"/>',
  x: '<path d="M18 6 6 18"/><path d="m6 6 12 12"/>',
  copy: '<rect width="14" height="14" x="8" y="8" rx="2" ry="2"/><path d="M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2"/>',
  chevronRight: '<path d="m9 18 6-6-6-6"/>',
  circle: '<circle cx="12" cy="12" r="9"/>',
  graduation: '<path d="M21.42 10.922a1 1 0 0 0-.019-1.838L12.83 5.18a2 2 0 0 0-1.66 0L2.6 9.08a1 1 0 0 0 0 1.832l8.57 3.908a2 2 0 0 0 1.66 0z"/><path d="M22 10v6"/><path d="M6 12.5V16a6 3 0 0 0 12 0v-3.5"/>',
}

function icon(name, size = 15, extra = '') {
  const body = ICONS[name] || ICONS.circle
  return `<svg class="${extra}" width="${size}" height="${size}" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${body}</svg>`
}

function esc(value) {
  return String(value ?? '').replace(/[&<>"']/g, (ch) => ({
    '&': '&amp;',
    '<': '&lt;',
    '>': '&gt;',
    '"': '&quot;',
    "'": '&#39;',
  }[ch]))
}

const state = {
  booted: false,
  active: true,
  tab: 'projects',
  projects: [],
  states: {},
  tutorials: [],
  selectedId: '',
  query: '',
  tutorialQuery: '',
  tutorialCategory: 'all',
  loading: true,
  error: '',
  busy: '',
  modal: null,
  confirmDeleteId: '',
  logs: { projectId: '', runId: 0, nextSeq: 0, lines: [] },
  autoScroll: true,
  focusModal: false,
}

let requestSeq = 0
let polling = false
let noticeTimer = 0
const rpcPending = new Map()
const hostPending = new Map()
let themeResolve = null
let themeDone = false
const themeReady = new Promise((resolve) => {
  themeResolve = resolve
})

function settleTheme(value) {
  if (themeDone) return
  themeDone = true
  themeResolve(value)
}

function errorMessage(cause) {
  return cause instanceof Error ? cause.message : String(cause ?? '未知错误')
}

function emptyForm() {
  return {
    id: '',
    name: '',
    description: '',
    noteId: '',
    noteTitle: '',
    sourceUrl: '',
    folder: '',
    recipeId: '',
    recipe: null,
  }
}

function selectedProject() {
  return state.projects.find((project) => project.id === state.selectedId) || null
}

function projectState(id) {
  return state.states[id] || {
    runId: 0,
    status: 'stopped',
    pid: null,
    url: null,
    startedAt: 0,
    exitCode: null,
    error: '',
  }
}

function findNote(id) {
  if (!id) return null
  return state.tutorials.find((note) => note.id === id) || null
}

function mapNote() {
  return state.tutorials.find((note) => note.kind === 'map')
    || state.tutorials.find((note) => note.title.includes('学习地图'))
    || null
}

function applySnapshot(snapshot) {
  state.projects = Array.isArray(snapshot?.projects) ? snapshot.projects : []
  state.states = snapshot?.states && typeof snapshot.states === 'object' ? snapshot.states : {}
  state.error = ''
  if (!state.projects.some((project) => project.id === state.selectedId)) {
    state.selectedId = state.projects[0]?.id || ''
  }
}

function applyTheme(message) {
  if (!message || typeof message !== 'object') return
  if (message.mode === 'dark' || message.mode === 'light') {
    document.documentElement.dataset.mode = message.mode
  }
  const tokens = message.tokens && typeof message.tokens === 'object' ? message.tokens : {}
  for (const [key, value] of Object.entries(tokens)) {
    if (key.startsWith('--') && typeof value === 'string') {
      document.documentElement.style.setProperty(key, value)
    }
  }
}

function settleRpc(data) {
  const entry = rpcPending.get(data.id)
  if (!entry) return false
  rpcPending.delete(data.id)
  window.clearTimeout(entry.timer)
  if (data.ok) entry.resolve(data.result)
  else entry.reject(new Error(data.error || '操作失败'))
  return true
}

window.addEventListener('message', (event) => {
  if (event.source !== window.parent) return
  const data = event.data
  if (!data || typeof data.type !== 'string') return
  if (data.type === 'pane:theme') {
    applyTheme(data)
    settleTheme(data)
    return
  }
  if (data.type === 'pane:active') {
    state.active = data.active !== false
    if (state.active && state.booted && embedded) void pollTick()
    return
  }
  if (data.type === 'pane:rpc-result' && typeof data.id === 'string') {
    settleRpc(data)
    return
  }
  if (data.type.endsWith('-result') && typeof data.id === 'string') {
    const entry = hostPending.get(data.id)
    if (!entry) return
    hostPending.delete(data.id)
    window.clearTimeout(entry.timer)
    if (data.ok) entry.resolve(data)
    else entry.reject(new Error(data.error || '宿主操作失败'))
  }
})

function paneCall(capability, method, params = {}, timeoutMs = 20_000) {
  return new Promise((resolve, reject) => {
    const id = `r-${++requestSeq}`
    const timer = window.setTimeout(() => {
      rpcPending.delete(id)
      reject(new Error(`操作超过 ${Math.round(timeoutMs / 1000)} 秒未返回`))
    }, timeoutMs)
    rpcPending.set(id, { resolve, reject, timer })
    window.parent.postMessage({ type: 'pane:rpc', id, capability, method, params }, '*')
  })
}

function hostCall(type, payload = {}, timeoutMs = 8_000) {
  return new Promise((resolve, reject) => {
    const id = `h-${++requestSeq}`
    const timer = window.setTimeout(() => {
      hostPending.delete(id)
      reject(new Error('宿主没有响应'))
    }, timeoutMs)
    hostPending.set(id, { resolve, reject, timer })
    window.parent.postMessage({ type, id, ...payload }, '*')
  })
}

function rpc(method, params = {}) {
  switch (method) {
    case 'tutorials':
    case 'snapshot':
    case 'inspectFolder':
    case 'logs':
      return paneCall('vibefather.read', method, params)
    case 'pickFolder':
    case 'saveProject':
    case 'deleteProject':
      return paneCall('vibefather.manage', method, params)
    case 'start':
    case 'stop':
    case 'openPreview':
    case 'openFolder':
      return paneCall('vibefather.run', method, params)
    default:
      return Promise.reject(new Error(`未知操作：${method}`))
  }
}

function toast(message, isError = false) {
  window.clearTimeout(noticeTimer)
  let element = document.getElementById('vf-toast')
  if (!element) {
    element = document.createElement('div')
    element.id = 'vf-toast'
    document.body.appendChild(element)
  }
  element.className = `vf-toast${isError ? ' is-error' : ''}`
  element.setAttribute('role', 'status')
  element.textContent = message
  noticeTimer = window.setTimeout(() => {
    document.getElementById('vf-toast')?.remove()
  }, 2800)
}

function isActiveStatus(status) {
  return status === 'installing' || status === 'starting' || status === 'running'
}

function statusMeta(status) {
  switch (status) {
    case 'installing':
      return { label: '安装依赖中', cls: 'is-installing', icon: 'loader', spin: true }
    case 'starting':
      return { label: '启动中', cls: 'is-starting', icon: 'loader', spin: true }
    case 'running':
      return { label: '运行中', cls: 'is-running', icon: 'circle', spin: false }
    case 'failed':
      return { label: '启动失败', cls: 'is-failed', icon: 'alert', spin: false }
    default:
      return { label: '未启动', cls: '', icon: 'circle', spin: false }
  }
}

function recipeLabel(recipe) {
  if (!recipe) return '未选择启动方式'
  switch (recipe.kind) {
    case 'package-script':
      return `${recipe.runner} run ${recipe.script}`
    case 'static':
      return `静态入口 ${recipe.entry}`
    case 'node':
      return `node ${recipe.entry}`
    case 'python':
      return `Python · ${recipe.entry}`
    default:
      return '未知启动方式'
  }
}

function recipeIdOf(recipe) {
  if (!recipe) return ''
  switch (recipe.kind) {
    case 'package-script':
      return `package:${recipe.runner}:${recipe.script}`
    case 'static':
      return `static:${recipe.entry}`
    case 'node':
      return `node:${recipe.entry}`
    case 'python':
      return `python:${recipe.entry}`
    default:
      return ''
  }
}

function noteKindLabel(kind) {
  if (kind === 'map') return '学习地图'
  if (kind === 'guide') return '整理约定'
  if (kind === 'entry') return '教程入口'
  if (kind === 'concept') return '教程概念'
  return '教程笔记'
}

const CONCEPT_CATEGORY_ORDER = [
  '基础与思维',
  '大模型核心原理',
  '提示词、上下文与智能体',
  '编程语言与前端技术栈',
  '网页审美、布局与交互',
  'vibe 多模态内容创作',
  '后端、数据库与架构',
  '排错、部署上线与变现',
]

function formatDate(value) {
  if (!value) return '—'
  try {
    return new Date(value).toLocaleDateString('zh-CN', {
      year: 'numeric',
      month: '2-digit',
      day: '2-digit',
    })
  } catch {
    return '—'
  }
}

function formatTime(value) {
  if (!value) return '—'
  try {
    return new Date(value).toLocaleString('zh-CN', {
      month: '2-digit',
      day: '2-digit',
      hour: '2-digit',
      minute: '2-digit',
      second: '2-digit',
      hour12: false,
    })
  } catch {
    return '—'
  }
}

function basename(path) {
  const parts = String(path || '').split(/[\\/]/).filter(Boolean)
  return parts.at(-1) || ''
}

function filteredProjects() {
  const needle = state.query.trim().toLowerCase()
  if (!needle) return state.projects
  return state.projects.filter((project) => {
    const note = findNote(project.noteId)
    return `${project.name} ${project.description} ${project.folder} ${project.sourceUrl} ${note?.title || project.noteTitle || ''}`
      .toLowerCase()
      .includes(needle)
  })
}

function conceptStatusLabel(status) {
  if (status === 'complete') return '已补全'
  if (status === 'pending') return '待补全'
  return '摘要已整理'
}

function categoryRank(name) {
  const index = CONCEPT_CATEGORY_ORDER.indexOf(name)
  return index >= 0 ? index : CONCEPT_CATEGORY_ORDER.length
}

function conceptNotes() {
  return state.tutorials.filter((note) => note.kind === 'concept')
}

function entryNotes() {
  return state.tutorials.filter((note) => note.kind === 'map' || note.kind === 'entry' || note.kind === 'guide')
}

function conceptCategories() {
  const counts = new Map()
  for (const note of conceptNotes()) {
    const name = note.category || '未分类'
    const item = counts.get(name) || { name, count: 0, complete: 0 }
    item.count += 1
    if (note.status === 'complete') item.complete += 1
    counts.set(name, item)
  }
  return [...counts.values()]
    .sort((left, right) => categoryRank(left.name) - categoryRank(right.name) || left.name.localeCompare(right.name, 'zh-CN'))
    .map((item, index) => ({ ...item, order: index + 1 }))
}

function ensureTutorialCategory() {
  if (state.tutorialCategory === 'all') return
  if (!conceptCategories().some((item) => item.name === state.tutorialCategory)) {
    state.tutorialCategory = 'all'
  }
}

function filteredConcepts() {
  const needle = state.tutorialQuery.trim().toLowerCase()
  return conceptNotes().filter((note) => {
    if (state.tutorialCategory !== 'all' && (note.category || '未分类') !== state.tutorialCategory) {
      return false
    }
    if (!needle) return true
    const tags = Array.isArray(note.tags) ? note.tags.join(' ') : ''
    return `${note.title} ${note.relPath} ${tags} ${note.category || ''} ${noteKindLabel(note.kind)}`
      .toLowerCase()
      .includes(needle)
  })
}

function conceptGroups() {
  const notes = filteredConcepts()
  if (!notes.length) return []
  const names = conceptCategories().map((item) => item.name)
  if (notes.some((note) => !note.category)) names.push('未分类')
  return names
    .map((name, index) => ({
      name,
      order: index + 1,
      items: notes.filter((note) => (note.category || '未分类') === name),
    }))
    .filter((group) => group.items.length)
}

function projectListLine(project) {
  const note = findNote(project.noteId)
  if (note) return note.title
  if (project.noteTitle) return project.noteTitle
  return recipeLabel(project.recipe)
}

function renderHeader() {
  const map = mapNote()
  const refreshIcon = state.busy === 'refresh' ? 'vf-spin' : ''
  return `
    <header class="vf-header">
      <div class="vf-brand">
        <span class="vf-brand-mark">${icon('graduation', 18)}</span>
        <div class="vf-brand-copy">
          <b>VibeFather 工作台</b>
          <small>教程留在笔记链路，项目在这里一键启动</small>
        </div>
      </div>
      <div class="vf-header-actions">
        ${map ? `<button type="button" class="vf-btn" data-action="open-note" data-note-id="${esc(map.id)}">${icon('map', 14)}学习地图</button>` : ''}
        <button type="button" class="vf-btn" data-action="refresh" ${state.busy === 'refresh' ? 'disabled' : ''}>${icon('refresh', 14, refreshIcon)}刷新</button>
        <button type="button" class="vf-btn is-primary" data-action="add-project">${icon('plus', 14)}添加项目</button>
      </div>
    </header>
  `
}

function renderTabs() {
  const isProjects = state.tab === 'projects'
  const query = isProjects ? state.query : state.tutorialQuery
  return `
    <nav class="vf-tabs" aria-label="VibeFather 工作台视图">
      <div class="vf-tab-group" role="tablist">
        <button type="button" class="vf-tab ${isProjects ? 'is-active' : ''}" data-action="tab" data-tab="projects" role="tab" aria-selected="${isProjects}">
          ${icon('folder', 14)}项目<span class="count">${state.projects.length}</span>
        </button>
        <button type="button" class="vf-tab ${!isProjects ? 'is-active' : ''}" data-action="tab" data-tab="tutorials" role="tab" aria-selected="${!isProjects}">
          ${icon('bookOpen', 14)}教程入口<span class="count">${conceptNotes().length}</span>
        </button>
      </div>
      <div class="vf-tab-tools">
        <label class="vf-search">
          ${icon('search', 14)}
          <input id="${isProjects ? 'vf-project-search' : 'vf-tutorial-search'}" type="search" value="${esc(query)}" placeholder="${isProjects ? '筛选项目…' : '筛选概念、分类或术语…'}" aria-label="${isProjects ? '筛选项目' : '筛选教程概念'}" />
        </label>
      </div>
    </nav>
  `
}

function renderProjectsView() {
  const projects = filteredProjects()
  const selected = selectedProject()
  const items = projects.map((project) => {
    const projectRun = projectState(project.id)
    return `
      <button type="button" class="vf-project-item ${project.id === state.selectedId ? 'is-active' : ''}" data-action="select-project" data-id="${esc(project.id)}">
        <span class="vf-status-dot is-${esc(projectRun.status)}"></span>
        <span class="vf-project-item-copy">
          <b>${esc(project.name)}</b>
          <small>${esc(projectListLine(project))}</small>
        </span>
      </button>
    `
  }).join('')
  const listBody = state.projects.length === 0
    ? '<div class="vf-list-empty">还没有项目条目。添加一个已经下载到本机的项目目录，就能关联教程并一键启动。</div>'
    : projects.length === 0
      ? '<div class="vf-list-empty">没有匹配的项目。</div>'
      : items
  return `
    <div class="vf-workspace">
      <aside class="vf-list-pane" aria-label="本地项目列表">
        <div class="vf-list-head">
          <span>本地项目</span>
          <span>${projects.length}/${state.projects.length}</span>
        </div>
        <div class="vf-project-list">${listBody}</div>
      </aside>
      <main class="vf-detail-pane">
        ${selected ? renderDetail(selected) : renderEmptyProjects()}
      </main>
    </div>
  `
}

function renderEmptyProjects() {
  if (state.projects.length > 0) {
    return `
      <div class="vf-empty">
        <div class="vf-empty-inner">
          <span class="vf-empty-icon">${icon('folderOpen', 22)}</span>
          <b>请选择一个项目</b>
          <p>从左侧项目列表选择条目后，可以查看关联教程、本地目录和运行日志。</p>
        </div>
      </div>
    `
  }
  return `
    <div class="vf-empty">
      <div class="vf-empty-inner">
        <span class="vf-empty-icon">${icon('folderOpen', 22)}</span>
        <b>还没有项目条目</b>
        <p>添加一个已经下载到本机的项目目录，关联教程笔记，然后一键启动。教程正文继续保存在笔记链路里，项目配置只存在这台电脑。</p>
        <button type="button" class="vf-btn is-primary" data-action="add-project">${icon('plus', 14)}添加本地项目</button>
      </div>
    </div>
  `
}

function renderDetail(project) {
  const run = projectState(project.id)
  const status = statusMeta(run.status)
  const note = findNote(project.noteId)
  const active = isActiveStatus(run.status)
  const busy = Boolean(state.busy)
  const canPreview = run.status === 'running' && (project.recipe?.kind === 'static' || Boolean(run.url))
  const warnings = []
  if (!project.exists) {
    warnings.push({ error: true, text: '项目目录不存在，请编辑项目重新选择目录，或删除这个条目。' })
  } else if (!project.recipeReady) {
    warnings.push({ error: true, text: '项目目录里的入口已经变化，当前启动方式不可用；请编辑项目并重新检测目录。' })
  }
  if (project.noteId && !note) {
    warnings.push({ error: false, text: '关联的教程笔记在当前笔记库里找不到；可以通过编辑重新选择。' })
  }
  if (run.status === 'failed' && run.error) {
    warnings.push({ error: true, text: run.error })
  }
  if (project.needsInstall && project.recipe?.kind === 'package-script' && run.status === 'stopped') {
    warnings.push({ error: false, text: '还没有检测到 node_modules：首次点击一键启动会先安装依赖，再运行启动脚本。' })
  }
  const launchButton = active
    ? `<button type="button" class="vf-btn is-small" data-action="stop-project" ${busy ? 'disabled' : ''}>${icon('square', 13, state.busy === 'stop' ? 'vf-spin' : '')}${state.busy === 'stop' ? '停止中…' : '停止项目'}</button>`
    : `<button type="button" class="vf-btn is-primary is-small" data-action="start-project" ${busy || !project.exists || !project.recipeReady ? 'disabled' : ''}>${icon(state.busy === 'start' ? 'loader' : 'play', 13, state.busy === 'start' ? 'vf-spin' : '')}${state.busy === 'start' ? '正在启动…' : '一键启动'}</button>`
  const deleteActions = state.confirmDeleteId === project.id
    ? `
      <button type="button" class="vf-btn is-danger is-small" data-action="confirm-delete" data-id="${esc(project.id)}" ${busy ? 'disabled' : ''}>${icon('trash', 13)}确认删除</button>
      <button type="button" class="vf-btn is-small" data-action="cancel-delete">取消</button>
    `
    : `<button type="button" class="vf-btn is-small" data-action="request-delete" data-id="${esc(project.id)}" ${busy || active ? 'disabled' : ''} title="${active ? '先停止项目再删除' : ''}">${icon('trash', 13)}删除</button>`
  return `
    <div class="vf-detail">
      <header class="vf-detail-head">
        <div class="vf-detail-title">
          <span class="vf-kicker">LOCAL PROJECT</span>
          <h1>${esc(project.name)}</h1>
          ${project.description ? `<p>${esc(project.description)}</p>` : ''}
          <span class="vf-status-pill ${status.cls}">
            ${icon(status.icon, 12, status.spin ? 'vf-spin' : '')}
            ${status.label}${run.pid ? ` · PID ${run.pid}` : ''}
          </span>
        </div>
        <div class="vf-detail-actions">
          <button type="button" class="vf-btn is-small" data-action="open-folder" data-id="${esc(project.id)}">${icon('folderOpen', 13)}打开目录</button>
          ${note ? `<button type="button" class="vf-btn is-small" data-action="open-note" data-note-id="${esc(note.id)}">${icon('fileText', 13)}打开笔记</button>` : ''}
          <button type="button" class="vf-btn is-small" data-action="edit-project" data-id="${esc(project.id)}" ${busy || active ? 'disabled' : ''} title="${active ? '先停止项目再编辑' : ''}">${icon('pencil', 13)}编辑</button>
          ${deleteActions}
        </div>
      </header>

      <div class="vf-launch-bar">
        ${launchButton}
        ${canPreview ? `<button type="button" class="vf-btn is-small" data-action="open-preview" data-id="${esc(project.id)}">${icon('external', 13)}打开本地预览</button>` : ''}
        ${run.status === 'running' ? `<span class="vf-launch-url">${esc(run.url || (project.recipe?.kind === 'static' ? '静态入口已在浏览器打开' : '等待日志输出本地地址…'))}</span>` : ''}
      </div>

      ${warnings.map((warning) => `<div class="vf-warning ${warning.error ? 'is-error' : ''}">${icon(warning.error ? 'alert' : 'circle', 15)}<span>${esc(warning.text)}</span></div>`).join('')}

      <dl class="vf-meta-grid">
        <div class="vf-meta-item">
          <dt>启动方式</dt>
          <dd>
            <code>${esc(recipeLabel(project.recipe))}</code>
            <span class="vf-meta-note">${project.needsInstall ? '首次启动自动安装依赖' : project.recipeReady ? '宿主只使用检测到的启动方式' : '需要重新检测目录'}</span>
          </dd>
        </div>
        <div class="vf-meta-item">
          <dt>关联笔记</dt>
          <dd>
            ${note
              ? `<button type="button" class="vf-meta-link" data-action="open-note" data-note-id="${esc(note.id)}">${icon('bookOpen', 13)}${esc(note.title)}</button>`
              : project.noteId
                ? `<span class="vf-missing-note">${esc(project.noteTitle || project.noteId)}（未在当前笔记库找到）</span>`
                : '未关联笔记'}
          </dd>
        </div>
        <div class="vf-meta-item">
          <dt>本地目录</dt>
          <dd><code>${esc(project.folder)}</code></dd>
        </div>
        <div class="vf-meta-item">
          <dt>来源页面</dt>
          <dd>
            ${project.sourceUrl
              ? `<div class="vf-copy-line"><code>${esc(project.sourceUrl)}</code><button type="button" class="vf-icon-btn" data-action="copy-source" data-id="${esc(project.id)}" aria-label="复制来源链接" title="复制来源链接">${icon('copy', 13)}</button></div><span class="vf-meta-note">只作为来源标识，不抓取、不自动打开</span>`
              : '未填写'}
          </dd>
        </div>
        <div class="vf-meta-item">
          <dt>最近启动</dt>
          <dd>${run.startedAt ? esc(formatTime(run.startedAt)) : '尚未启动'}</dd>
        </div>
        <div class="vf-meta-item">
          <dt>退出信息</dt>
          <dd>${run.exitCode === null || run.exitCode === undefined ? '—' : `exit ${run.exitCode}`}</dd>
        </div>
      </dl>

      <section class="vf-logs" aria-label="运行日志">
        <div class="vf-section-head">
          <h2>运行日志</h2>
          <label class="vf-auto-scroll">
            <input id="vf-auto-scroll" type="checkbox" ${state.autoScroll ? 'checked' : ''} />自动滚动
          </label>
        </div>
        <div id="vf-terminal" class="vf-terminal" role="log" aria-live="off"></div>
      </section>
    </div>
  `
}

function renderTutorialsView() {
  const concepts = conceptNotes()
  const categories = conceptCategories()
  const groups = conceptGroups()
  const complete = concepts.filter((note) => note.status === 'complete').length
  const pending = concepts.filter((note) => note.status === 'pending').length
  const percent = concepts.length ? Math.round((complete / concepts.length) * 100) : 0
  const entryLinks = entryNotes().map((note) => `
    <button type="button" class="vf-entry-link" data-action="open-note" data-note-id="${esc(note.id)}">
      <span class="vf-entry-link-icon">${icon(note.kind === 'entry' ? 'graduation' : note.kind === 'map' ? 'map' : 'bookOpen', 16)}</span>
      <span class="vf-entry-link-copy">
        <b>${esc(note.title)}</b>
        <small>${esc(noteKindLabel(note.kind))}</small>
      </span>
      ${icon('chevronRight', 14)}
    </button>
  `).join('')
  const chips = [
    `<button type="button" class="vf-chip ${state.tutorialCategory === 'all' ? 'is-active' : ''}" data-action="tutorial-category" data-category="all">全部<span>${concepts.length}</span></button>`,
    ...categories.map((category) => `<button type="button" class="vf-chip ${state.tutorialCategory === category.name ? 'is-active' : ''}" data-action="tutorial-category" data-category="${esc(category.name)}">${esc(category.name)}<span>${category.count}</span></button>`),
  ].join('')
  const groupHtml = groups.map((group) => {
    const completeInGroup = group.items.filter((note) => note.status === 'complete').length
    const cards = group.items.map((note) => `
      <button type="button" class="vf-concept-card" data-action="open-note" data-note-id="${esc(note.id)}">
        <span class="vf-concept-card-head">
          <b>${esc(note.title)}</b>
          <span class="vf-concept-status is-${esc(note.status || 'pending')}">${esc(conceptStatusLabel(note.status))}</span>
        </span>
        <span class="vf-concept-card-meta">${esc(note.category || '未分类')} · ${Number(note.chars || 0).toLocaleString('zh-CN')} 字</span>
        <span class="vf-concept-card-foot">打开概念笔记${icon('chevronRight', 13)}</span>
      </button>
    `).join('')
    return `
      <section class="vf-concept-group">
        <div class="vf-concept-group-head">
          <div>
            <span class="vf-concept-index">${String(group.order).padStart(2, '0')}</span>
            <h3>${esc(group.name)}</h3>
          </div>
          <span>${group.items.length} 项 · ${completeInGroup} 已补全</span>
        </div>
        <div class="vf-concept-grid">${cards}</div>
      </section>
    `
  }).join('')
  let body = ''
  if (concepts.length === 0) {
    body = `
      <div class="vf-empty">
        <div class="vf-empty-inner">
          <span class="vf-empty-icon">${icon('bookOpen', 22)}</span>
          <b>还没有概念笔记</b>
          <p>把教程概念笔记放进 VibeFather学习/教程 目录，并使用标签 类型/教程概念 与 教程分类/xxx。</p>
        </div>
      </div>
    `
  } else if (groups.length === 0) {
    body = `
      <div class="vf-empty">
        <div class="vf-empty-inner">
          <span class="vf-empty-icon">${icon('search', 22)}</span>
          <b>没有匹配的概念</b>
          <p>换一个关键词或分类，或者清空当前筛选。</p>
          <button type="button" class="vf-btn" data-action="clear-tutorial-filter">${icon('refresh', 14)}清空筛选</button>
        </div>
      </div>
    `
  } else {
    body = `<div class="vf-concept-groups">${groupHtml}</div>`
  }
  return `
    <div class="vf-tutorials">
      <div class="vf-tutorials-inner">
        <div class="vf-section-head">
          <div>
            <span class="vf-kicker">TUTORIAL ENTRY</span>
            <h2 class="vf-title-lg">教程入口</h2>
          </div>
          <div class="vf-progress-box" aria-label="概念补全进度">
            <div class="vf-progress-copy"><b>${complete}</b> / ${concepts.length} 已补全</div>
            <div class="vf-progress-track"><i style="width:${percent}%"></i></div>
            <small>${pending} 个概念待补全</small>
          </div>
        </div>
        ${entryLinks ? `<div class="vf-entry-links">${entryLinks}</div>` : ''}
        <div class="vf-warning">${icon('bookOpen', 15)}<span>每个概念对应一篇独立笔记：截图摘要已导入，后续补全时直接更新对应笔记，并把标签状态改为「已补全」。</span></div>
        <div class="vf-category-bar" role="tablist" aria-label="教程分类">${chips}</div>
        ${body}
      </div>
    </div>
  `
}

function renderInspection() {
  const modal = state.modal
  if (!modal) return ''
  if (modal.inspecting) {
    return `<div class="vf-inspect">${icon('loader', 14, 'vf-spin')} 正在检测项目目录…</div>`
  }
  const inspection = modal.inspection
  if (!inspection) return ''
  const warnings = Array.isArray(inspection.warnings) ? inspection.warnings : []
  return `
    <div class="vf-inspect">
      <b>目录检测：${Array.isArray(inspection.recipes) ? inspection.recipes.length : 0} 种启动方式${inspection.packageManager ? ` · 包管理器 ${esc(inspection.packageManager)}` : ''}</b>
      ${warnings.length ? `<ul>${warnings.map((warning) => `<li>${esc(warning)}</li>`).join('')}</ul>` : ''}
      ${!warnings.length && Array.isArray(inspection.recipes) && inspection.recipes.length ? `<span>启动时只执行这里检测到的入口，不接受任意命令。</span>` : ''}
    </div>
  `
}

function renderModal() {
  const modal = state.modal
  if (!modal) return ''
  const form = modal.form
  const inspection = modal.inspection
  const recipes = Array.isArray(inspection?.recipes) ? inspection.recipes : []
  const selectedRecipe = recipes.find((recipe) => recipe.id === form.recipeId) || null
  const entryOptions = entryNotes().map(
    (note) => `<option value="${esc(note.id)}" ${note.id === form.noteId ? 'selected' : ''}>${esc(note.title)} · ${esc(noteKindLabel(note.kind))}</option>`,
  ).join('')
  const conceptOptions = conceptCategories().map((category) => {
    const items = conceptNotes()
      .filter((note) => (note.category || '未分类') === category.name)
      .map((note) => `<option value="${esc(note.id)}" ${note.id === form.noteId ? 'selected' : ''}>${esc(note.title)}${note.status === 'complete' ? '' : '（待补全）'}</option>`)
      .join('')
    return `<optgroup label="${esc(category.name)}">${items}</optgroup>`
  }).join('')
  const otherNotes = state.tutorials
    .filter((note) => !['map', 'entry', 'guide', 'concept'].includes(note.kind))
    .map((note) => `<option value="${esc(note.id)}" ${note.id === form.noteId ? 'selected' : ''}>${esc(note.title)}</option>`)
    .join('')
  const noteOptions = [
    '<option value="">不关联笔记</option>',
    entryOptions ? `<optgroup label="入口与约定">${entryOptions}</optgroup>` : '',
    conceptOptions,
    otherNotes ? `<optgroup label="其他笔记">${otherNotes}</optgroup>` : '',
  ].join('')
  const recipeOptions = recipes.length
    ? recipes.map((recipe) => `<option value="${esc(recipe.id)}" ${recipe.id === form.recipeId ? 'selected' : ''}>${esc(recipe.label)}${recipe.recommended ? '（推荐）' : ''}</option>`).join('')
    : '<option value="">没有检测到可用启动方式</option>'
  const disabled = modal.saving || modal.busy || modal.inspecting ? 'disabled' : ''
  return `
    <div class="vf-modal-backdrop">
      <div class="vf-modal" role="dialog" aria-modal="true" aria-labelledby="vf-modal-title">
        <div class="vf-modal-head">
          <div>
            <span class="vf-kicker">${modal.mode === 'edit' ? 'EDIT PROJECT' : 'NEW PROJECT'}</span>
            <h2 id="vf-modal-title">${modal.mode === 'edit' ? '编辑项目' : '添加本地项目'}</h2>
          </div>
          <button type="button" class="vf-icon-btn" data-action="close-modal" aria-label="关闭" ${modal.saving ? 'disabled' : ''}>${icon('x', 15)}</button>
        </div>
        <div class="vf-modal-body">
          ${modal.error ? `<div class="vf-warning is-error">${icon('alert', 15)}<span>${esc(modal.error)}</span></div>` : ''}
          <div class="vf-field">
            <label for="vf-project-name">项目名称</label>
            <input id="vf-project-name" data-form-field="name" value="${esc(form.name)}" maxlength="80" placeholder="例如：AI 对话工作台" />
          </div>
          <div class="vf-field">
            <label for="vf-project-desc">简介</label>
            <textarea id="vf-project-desc" data-form-field="description" maxlength="400" placeholder="一句话说明它能做什么">${esc(form.description)}</textarea>
          </div>
          <div class="vf-field">
            <label for="vf-project-folder">本地源码目录</label>
            <div class="vf-inline-row">
              <input id="vf-project-folder" data-form-field="folder" value="${esc(form.folder)}" placeholder="选择已经下载到本机的项目目录" />
              <button type="button" class="vf-btn" data-action="pick-folder" ${disabled}>${icon('folderOpen', 14)}选择目录</button>
            </div>
            <small>只管理你选中的本机目录，不抓取网页，也不会自动下载项目。</small>
          </div>
          ${renderInspection()}
          <div class="vf-field">
            <label for="vf-recipe-select">启动方式</label>
            <select id="vf-recipe-select" data-form-field="recipeId" ${!recipes.length || modal.inspecting ? 'disabled' : ''}>
              ${recipeOptions}
            </select>
            <small>${selectedRecipe ? esc(selectedRecipe.detail) : '先选择或填写项目目录，宿主会读取 package.json、index.html 等入口。'}</small>
          </div>
          <div class="vf-field">
            <label for="vf-note-select">关联教程笔记</label>
            <select id="vf-note-select" data-form-field="noteId">${noteOptions}</select>
            <small>项目可以回跳到笔记链路里的教程；也可以暂不关联。</small>
          </div>
          <div class="vf-field">
            <label for="vf-project-source">来源页面（可选）</label>
            <input id="vf-project-source" data-form-field="sourceUrl" value="${esc(form.sourceUrl)}" maxlength="2048" placeholder="https://..." />
            <small>只作为来源标识保存和展示，不抓取，也不提供自动打开。</small>
          </div>
        </div>
        <div class="vf-modal-foot">
          <button type="button" class="vf-btn" data-action="close-modal" ${modal.saving ? 'disabled' : ''}>取消</button>
          <button type="button" class="vf-btn is-primary" data-action="save-project" ${disabled}>${modal.saving ? '保存中…' : modal.mode === 'edit' ? '保存修改' : '添加项目'}</button>
        </div>
      </div>
    </div>
  `
}

function renderLogHtml() {
  if (!state.logs.projectId) {
    return '<div class="vf-log-empty">选择一个项目并启动后，运行日志会出现在这里。</div>'
  }
  if (!state.logs.lines.length) {
    return '<div class="vf-log-empty">还没有运行日志。点击「一键启动」开始。</div>'
  }
  return state.logs.lines
    .map((line) => `<div class="vf-log-line is-${esc(line.stream || 'stdout')}">${esc(line.text)}</div>`)
    .join('')
}

function updateLogDom(forceScroll = false) {
  const box = document.getElementById('vf-terminal')
  if (!box) return
  const nearBottom = box.scrollHeight - box.scrollTop - box.clientHeight < 64
  box.innerHTML = renderLogHtml()
  if (state.autoScroll && (forceScroll || nearBottom)) box.scrollTop = box.scrollHeight
}

function render() {
  if (!state.booted) {
    root.innerHTML = `<div class="vf-loading">${icon('loader', 16, 'vf-spin')} 正在载入 VibeFather 工作台…</div>`
    return
  }
  const content = state.tab === 'projects' ? renderProjectsView() : renderTutorialsView()
  root.innerHTML = `
    <div class="vf-app">
      ${renderHeader()}
      ${renderTabs()}
      ${state.error ? `<div class="vf-warning is-error vf-global-error">${icon('alert', 15)}<span>${esc(state.error)}</span></div>` : ''}
      ${content}
      ${state.modal ? renderModal() : ''}
    </div>
  `
  if (state.focusModal) {
    state.focusModal = false
    const input = document.getElementById('vf-project-name')
    input?.focus()
  }
  updateLogDom(state.autoScroll)
}

function renderWithFocus() {
  const active = document.activeElement
  const id = active instanceof HTMLElement ? active.id : ''
  const selectionStart = active && typeof active.selectionStart === 'number' ? active.selectionStart : null
  const selectionEnd = active && typeof active.selectionEnd === 'number' ? active.selectionEnd : null
  render()
  if (id) {
    const next = document.getElementById(id)
    if (next instanceof HTMLElement) {
      next.focus({ preventScroll: true })
      if (selectionStart !== null && typeof next.setSelectionRange === 'function') {
        try {
          next.setSelectionRange(selectionStart, selectionEnd)
        } catch {
          // Some input types do not support selection ranges.
        }
      }
    }
  }
}

async function loadLogs(projectId, reset = false) {
  if (!embedded || !projectId) return
  const run = projectState(projectId)
  if (!run.runId) {
    const changed = state.logs.projectId !== projectId || state.logs.lines.length > 0
    if (changed) {
      state.logs = { projectId, runId: 0, nextSeq: 0, lines: [] }
      if (!state.modal) updateLogDom(true)
    }
    return
  }
  const sameRun = state.logs.projectId === projectId && state.logs.runId === run.runId
  const after = reset || !sameRun ? 0 : state.logs.nextSeq
  try {
    const response = await rpc('logs', { projectId, after })
    if (state.selectedId !== projectId) return
    const nextRunId = Number(response?.runId || run.runId || 0)
    const responseReset = reset || response?.reset === true || !sameRun || nextRunId !== state.logs.runId
    const merged = responseReset ? [] : [...state.logs.lines]
    for (const line of Array.isArray(response?.lines) ? response.lines : []) {
      if (line && typeof line.seq === 'number' && !merged.some((item) => item.seq === line.seq)) merged.push(line)
    }
    merged.sort((left, right) => left.seq - right.seq)
    const changed = responseReset
      || merged.length !== state.logs.lines.length
      || merged.some((line, index) => line.seq !== state.logs.lines[index]?.seq)
    state.logs = {
      projectId,
      runId: nextRunId,
      nextSeq: Number(response?.nextSeq || nextRunId || 0),
      lines: merged.slice(-250),
    }
    if (changed && !state.modal) updateLogDom(responseReset)
  } catch {
    // Log polling is diagnostic; keep the main project view usable on transient failures.
  }
}

async function loadData() {
  try {
    const [snapshot, tutorials] = await Promise.all([rpc('snapshot', {}), rpc('tutorials', {})])
    applySnapshot(snapshot)
    state.tutorials = Array.isArray(tutorials) ? tutorials : []
    ensureTutorialCategory()
    state.error = ''
    if (state.selectedId) await loadLogs(state.selectedId, true)
  } catch (cause) {
    state.error = errorMessage(cause)
  } finally {
    state.loading = false
  }
}

async function pollSnapshotOnce(preferId = '') {
  const snapshot = await rpc('snapshot', {})
  applySnapshot(snapshot)
  if (preferId && state.projects.some((project) => project.id === preferId)) {
    state.selectedId = preferId
  } else if (!state.selectedId && state.projects.length) {
    state.selectedId = state.projects[0].id
  }
}

async function pollTick() {
  if (polling || !state.booted || !state.active || document.hidden || !embedded) return
  polling = true
  try {
    const before = JSON.stringify({ projects: state.projects, states: state.states })
    const previousSelected = state.selectedId
    const snapshot = await rpc('snapshot', {})
    applySnapshot(snapshot)
    const changed = before !== JSON.stringify({ projects: state.projects, states: state.states })
    if (previousSelected !== state.selectedId) {
      state.logs = { projectId: '', runId: 0, nextSeq: 0, lines: [] }
    }
    if (changed && !state.modal) renderWithFocus()
    if (state.selectedId && !state.modal) await loadLogs(state.selectedId, previousSelected !== state.selectedId)
  } catch (cause) {
    if (!state.error && !state.modal) {
      state.error = errorMessage(cause)
      renderWithFocus()
    }
  } finally {
    polling = false
  }
}

function openModal(mode, project = null) {
  state.confirmDeleteId = ''
  state.focusModal = true
  if (mode === 'edit' && project) {
    const form = {
      id: project.id,
      name: project.name || '',
      description: project.description || '',
      noteId: project.noteId || '',
      noteTitle: project.noteTitle || '',
      sourceUrl: project.sourceUrl || '',
      folder: project.folder || '',
      recipeId: recipeIdOf(project.recipe),
      recipe: project.recipe ? { ...project.recipe } : null,
    }
    state.modal = {
      mode: 'edit',
      id: project.id,
      form,
      inspection: null,
      inspecting: false,
      saving: false,
      busy: false,
      error: '',
    }
    render()
    if (form.folder) void inspectFolder(form.folder, true)
  } else {
    state.modal = {
      mode: 'add',
      id: '',
      form: emptyForm(),
      inspection: null,
      inspecting: false,
      saving: false,
      busy: false,
      error: '',
    }
    render()
  }
}

function closeModal() {
  if (state.modal?.saving) return
  state.modal = null
  state.confirmDeleteId = ''
  renderWithFocus()
}

function syncRecipe() {
  const modal = state.modal
  if (!modal) return
  const recipes = Array.isArray(modal.inspection?.recipes) ? modal.inspection.recipes : []
  const selected = recipes.find((recipe) => recipe.id === modal.form.recipeId) || null
  modal.form.recipe = selected
    ? {
        kind: selected.kind,
        runner: selected.runner || '',
        script: selected.script || '',
        entry: selected.entry || '',
      }
    : null
}

async function inspectFolder(folder, keepSelection) {
  const modal = state.modal
  if (!modal || !folder.trim()) return
  modal.inspecting = true
  modal.error = ''
  renderWithFocus()
  try {
    const inspection = await rpc('inspectFolder', { folder: folder.trim() })
    if (state.modal !== modal) return
    modal.inspection = inspection
    modal.form.folder = inspection?.folder || folder.trim()
    const recipes = Array.isArray(inspection?.recipes) ? inspection.recipes : []
    const currentValid = keepSelection && recipes.some((recipe) => recipe.id === modal.form.recipeId)
    if (!currentValid) {
      modal.form.recipeId = inspection?.recommendedRecipeId || recipes[0]?.id || ''
    }
    syncRecipe()
  } catch (cause) {
    if (state.modal !== modal) return
    modal.inspection = null
    modal.form.recipeId = ''
    modal.form.recipe = null
    modal.error = errorMessage(cause)
  } finally {
    if (state.modal === modal) {
      modal.inspecting = false
      renderWithFocus()
    }
  }
}

async function pickFolder() {
  const modal = state.modal
  if (!modal || modal.busy || modal.saving) return
  modal.busy = true
  modal.error = ''
  render()
  try {
    const folder = await rpc('pickFolder', {})
    if (state.modal !== modal) return
    modal.busy = false
    if (typeof folder === 'string' && folder.trim()) {
      modal.form.folder = folder.trim()
      if (!modal.form.name.trim()) modal.form.name = basename(folder)
      await inspectFolder(folder, false)
    } else {
      renderWithFocus()
    }
  } catch (cause) {
    if (state.modal !== modal) return
    modal.busy = false
    modal.error = errorMessage(cause)
    renderWithFocus()
  }
}

async function saveModal() {
  const modal = state.modal
  if (!modal || modal.saving || modal.busy) return
  const form = modal.form
  if (!form.name.trim()) {
    modal.error = '请填写项目名称'
    renderWithFocus()
    return
  }
  if (!form.folder.trim()) {
    modal.error = '请选择或填写本地源码目录'
    renderWithFocus()
    return
  }
  syncRecipe()
  if (!form.recipe) {
    modal.error = '请选择检测到的启动方式'
    renderWithFocus()
    return
  }
  modal.saving = true
  modal.error = ''
  render()
  try {
    const note = form.noteId ? findNote(form.noteId) : null
    const snapshot = await rpc('saveProject', {
      id: modal.id || '',
      name: form.name.trim(),
      description: form.description.trim(),
      noteId: form.noteId || '',
      noteTitle: note?.title || form.noteTitle || '',
      sourceUrl: form.sourceUrl.trim(),
      folder: form.folder.trim(),
      recipe: form.recipe,
    })
    applySnapshot(snapshot)
    const saved = [...state.projects].sort((left, right) => (right.updatedAt || 0) - (left.updatedAt || 0))[0]
    state.selectedId = saved?.id || state.selectedId
    state.logs = { projectId: state.selectedId, runId: 0, nextSeq: 0, lines: [] }
    state.modal = null
    state.focusModal = false
    toast(modal.mode === 'edit' ? '项目已更新' : '项目已添加')
    render()
    if (state.selectedId) await loadLogs(state.selectedId, true)
  } catch (cause) {
    modal.saving = false
    modal.error = errorMessage(cause)
    renderWithFocus()
  }
}

async function withBusy(action, task) {
  if (state.busy) return
  state.busy = action
  render()
  try {
    await task()
  } catch (cause) {
    toast(errorMessage(cause), true)
  } finally {
    state.busy = ''
    if (state.booted) renderWithFocus()
  }
}

async function startProject(projectId) {
  await withBusy('start', async () => {
    await rpc('start', { projectId })
    await pollSnapshotOnce(projectId)
    await loadLogs(projectId, true)
    toast('已发出启动指令')
  })
}

async function stopProject(projectId) {
  await withBusy('stop', async () => {
    await rpc('stop', { projectId })
    await pollSnapshotOnce(projectId)
    await loadLogs(projectId, false)
    toast('项目已停止')
  })
}

async function refreshData() {
  await withBusy('refresh', async () => {
    state.loading = true
    await loadData()
    toast('已刷新项目与教程索引')
  })
}

async function deleteProject(projectId) {
  await withBusy('delete', async () => {
    const snapshot = await rpc('deleteProject', { projectId })
    applySnapshot(snapshot)
    state.confirmDeleteId = ''
    state.logs = { projectId: state.selectedId || '', runId: 0, nextSeq: 0, lines: [] }
    toast('项目已删除')
    render()
    if (state.selectedId) await loadLogs(state.selectedId, true)
  })
}

async function openNote(noteId) {
  if (!noteId) return
  try {
    await hostCall('host:open-note', { noteId })
  } catch (cause) {
    toast(errorMessage(cause), true)
  }
}

async function copyText(value) {
  if (!value) return
  try {
    await navigator.clipboard.writeText(value)
  } catch {
    const area = document.createElement('textarea')
    area.value = value
    area.style.position = 'fixed'
    area.style.opacity = '0'
    document.body.appendChild(area)
    area.select()
    document.execCommand('copy')
    area.remove()
  }
}

async function handleAction(action, element) {
  const id = element.dataset.id || ''
  if (action === 'tab') {
    state.tab = element.dataset.tab === 'tutorials' ? 'tutorials' : 'projects'
    renderWithFocus()
    return
  }
  if (action === 'tutorial-category') {
    state.tutorialCategory = element.dataset.category || 'all'
    renderWithFocus()
    return
  }
  if (action === 'clear-tutorial-filter') {
    state.tutorialCategory = 'all'
    state.tutorialQuery = ''
    renderWithFocus()
    return
  }
  if (action === 'select-project') {
    if (!id || state.selectedId === id) return
    state.selectedId = id
    state.confirmDeleteId = ''
    state.logs = { projectId: id, runId: 0, nextSeq: 0, lines: [] }
    render()
    await loadLogs(id, true)
    return
  }
  if (action === 'add-project') {
    openModal('add')
    return
  }
  if (action === 'edit-project') {
    const project = state.projects.find((item) => item.id === id) || selectedProject()
    if (!project) return
    if (isActiveStatus(projectState(project.id).status)) {
      toast('先停止项目，再编辑启动配置', true)
      return
    }
    openModal('edit', project)
    return
  }
  if (action === 'close-modal') {
    closeModal()
    return
  }
  if (action === 'pick-folder') {
    await pickFolder()
    return
  }
  if (action === 'save-project') {
    await saveModal()
    return
  }
  if (action === 'start-project') {
    await startProject(id || state.selectedId)
    return
  }
  if (action === 'stop-project') {
    await stopProject(id || state.selectedId)
    return
  }
  if (action === 'open-preview') {
    const projectId = id || state.selectedId
    await withBusy('preview', async () => {
      await rpc('openPreview', { projectId })
      toast('已在系统浏览器打开本地预览')
    })
    return
  }
  if (action === 'open-folder') {
    const projectId = id || state.selectedId
    await withBusy('folder', async () => {
      await rpc('openFolder', { projectId })
      toast('已打开本地目录')
    })
    return
  }
  if (action === 'open-note') {
    await openNote(element.dataset.noteId || '')
    return
  }
  if (action === 'refresh') {
    await refreshData()
    return
  }
  if (action === 'request-delete') {
    state.confirmDeleteId = id || state.selectedId
    renderWithFocus()
    return
  }
  if (action === 'cancel-delete') {
    state.confirmDeleteId = ''
    renderWithFocus()
    return
  }
  if (action === 'confirm-delete') {
    await deleteProject(id || state.selectedId)
    return
  }
  if (action === 'copy-source') {
    const project = state.projects.find((item) => item.id === id) || selectedProject()
    if (!project?.sourceUrl) return
    await copyText(project.sourceUrl)
    toast('来源链接已复制')
  }
}

root.addEventListener('click', async (event) => {
  const target = event.target instanceof Element ? event.target : null
  if (!target) return
  if (target.classList.contains('vf-modal-backdrop')) {
    closeModal()
    return
  }
  const element = target.closest('[data-action]')
  if (!(element instanceof HTMLElement)) return
  await handleAction(element.dataset.action || '', element)
})

let composing = false

function handleSearchInput(target) {
  if (target.id === 'vf-project-search') {
    state.query = target.value
    renderWithFocus()
    return
  }
  if (target.id === 'vf-tutorial-search') {
    state.tutorialQuery = target.value
    renderWithFocus()
  }
}

root.addEventListener('compositionstart', () => {
  composing = true
})

root.addEventListener('compositionend', (event) => {
  composing = false
  const target = event.target
  if (target instanceof HTMLElement) handleSearchInput(target)
})

root.addEventListener('input', (event) => {
  const target = event.target
  if (!(target instanceof HTMLElement)) return
  if (target.matches('[data-form-field]') && state.modal) {
    const field = target.dataset.formField
    if (!field) return
    state.modal.form[field] = target.value
    if (field === 'noteId') {
      const note = findNote(target.value)
      state.modal.form.noteTitle = note?.title || ''
    }
    return
  }
  if (target.id === 'vf-project-search' || target.id === 'vf-tutorial-search') {
    if (composing || event.isComposing) {
      if (target.id === 'vf-project-search') state.query = target.value
      else state.tutorialQuery = target.value
      return
    }
    handleSearchInput(target)
  }
})

root.addEventListener('change', async (event) => {
  const target = event.target
  if (!(target instanceof HTMLElement)) return
  if (target.id === 'vf-auto-scroll' && target instanceof HTMLInputElement) {
    state.autoScroll = target.checked
    if (state.autoScroll) updateLogDom(true)
    return
  }
  if (!(state.modal && target.matches('[data-form-field]'))) return
  const field = target.dataset.formField
  if (!field) return
  state.modal.form[field] = target.value
  if (field === 'noteId') {
    const note = findNote(target.value)
    state.modal.form.noteTitle = note?.title || ''
    return
  }
  if (field === 'recipeId') {
    syncRecipe()
    renderWithFocus()
    return
  }
  if (field === 'folder' && target.value.trim()) {
    await inspectFolder(target.value.trim(), false)
  }
})

window.addEventListener('keydown', (event) => {
  if (event.key === 'Escape' && state.modal) closeModal()
})

document.addEventListener('visibilitychange', () => {
  if (!document.hidden && state.booted) void pollTick()
})

async function bootstrap() {
  window.parent.postMessage({ type: 'pane:ready' }, '*')
  if (!embedded) {
    settleTheme(null)
    state.booted = true
    state.error = '请从文溯的 VibeFather 学习入口打开工作台。'
    render()
    return
  }
  window.setTimeout(() => settleTheme(null), 700)
  await themeReady
  state.booted = true
  render()
  await loadData()
  render()
  window.parent.postMessage({ type: 'pane:painted' }, '*')
  window.setInterval(() => void pollTick(), 1100)
  if (state.selectedId) await loadLogs(state.selectedId, true)
}

void bootstrap()
