<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'
import { writeText } from '@tauri-apps/plugin-clipboard-manager'
import {
  AlertTriangle,
  ArrowDown,
  ArrowUp,
  BookOpen,
  Check,
  ChevronDown,
  ChevronRight,
  Copy,
  LoaderCircle,
  Search,
  Square,
  Trash2,
  X,
} from 'lucide-vue-next'

import * as api from '../lib/api'
import { renderRichText } from '../lib/richText'
import type {
  ChatAskResult,
  ChatCitation,
  ChatMessageRecord,
  ChatScope,
  ChatStep,
  ChatThread,
} from '../types'

const props = defineProps<{
  open: boolean
  noteId: string
  noteTitle: string
  preserveThread?: boolean
}>()

const emit = defineEmits<{
  'open-citation': [citation: ChatCitation]
  'open-link': [url: string]
}>()

interface ViewMessage extends ChatMessageRecord {
  warning?: string
  grounded?: boolean
  fullContent?: string
  revealing?: boolean
}

interface ViewTurn {
  id: string
  user?: ViewMessage
  assistant?: ViewMessage
}

interface ChatStepEvent {
  requestId: string
  threadId: string
  stage: string
  label: string
  detail: string
}

const threads = ref<ChatThread[]>([])
const thread = ref<ChatThread | null>(null)
const messages = ref<ViewMessage[]>([])
const scope = ref<ChatScope>(props.noteId ? 'note' : 'library')
const question = ref('')
const sending = ref(false)
const stopping = ref(false)
const error = ref('')
const liveSteps = ref<ChatStep[]>([])
const requestId = ref('')
const showHistory = ref(false)
const historyFilter = ref<'note' | 'all'>('note')
const booting = ref(false)
const ready = ref(false)
const copiedId = ref('')
const ragStatus = ref<{ enabled: boolean; ready: boolean; message: string } | null>(null)
const bodyEl = ref<HTMLElement | null>(null)
const inputEl = ref<HTMLTextAreaElement | null>(null)
const historyEl = ref<HTMLElement | null>(null)
const pinned = ref(true)
const openActivities = ref<string[]>([])
const openSources = ref<string[]>([])
const expandedAnswers = ref<string[]>([])
const answerCache = new WeakMap<ViewMessage, { key: string; html: string; foldable: boolean }>()
let unlisten: UnlistenFn | null = null
let revealTimer = 0
let loadEpoch = 0
let threadLoadSeq = 0

const MAX_VISIBLE_POINTS = 3

const empty = computed(() => ready.value && !booting.value && !messages.value.length && !sending.value)
const turns = computed<ViewTurn[]>(() => {
  const result: ViewTurn[] = []
  for (const message of messages.value) {
    const last = result[result.length - 1]
    if (message.role === 'user') {
      result.push({ id: message.id, user: message })
      continue
    }
    if (last && !last.assistant) last.assistant = message
    else result.push({ id: message.id, assistant: message })
  }
  return result
})
const lastTurnId = computed(() => turns.value[turns.value.length - 1]?.id ?? '')
const ragBlocked = computed(() => Boolean(ragStatus.value?.enabled && !ragStatus.value.ready))
const ragDisabled = computed(() => Boolean(ragStatus.value && !ragStatus.value.enabled))
const scopeLabel = computed(() => (scope.value === 'note' ? '本篇' : '全库'))
const modeLabel = computed(() => (ragBlocked.value ? 'RAG 未配置' : ragDisabled.value ? 'BM25' : 'RAG'))
const chatModeLabel = computed(() => `${scopeLabel.value} · ${modeLabel.value}`)
const visibleThreads = computed(() => {
  if (historyFilter.value === 'all') return threads.value
  return threads.value.filter((item) => item.noteId === props.noteId || item.id === thread.value?.id)
})
const suggestions = computed(() => [
  scope.value === 'note' && props.noteTitle
    ? '这篇笔记的核心结论是什么？'
    : '笔记库里最近在讨论什么？',
  scope.value === 'note' && props.noteTitle
    ? '这篇笔记有哪些容易被忽略的限定？'
    : '哪些笔记之间有共同的人物或主题？',
  scope.value === 'note' ? '把这篇笔记的关键证据列出来。' : '把和这个问题有关的关键证据列出来。',
])

function normalizeMessages(items: ChatMessageRecord[]): ViewMessage[] {
  return items.map((item) => ({ ...item }))
}

async function scrollToBottom(force = false): Promise<void> {
  await nextTick()
  const el = bodyEl.value
  if (!el) return
  if (!force && !pinned.value) return
  el.scrollTo({ top: el.scrollHeight, behavior: force ? 'auto' : 'smooth' })
}

function refreshPinned(): void {
  const el = bodyEl.value
  if (!el) return
  pinned.value = el.scrollHeight - el.scrollTop - el.clientHeight < 36
}

function onBodyScroll(): void {
  refreshPinned()
}

async function loadThreads(epoch = loadEpoch): Promise<void> {
  let next: ChatThread[] = []
  try {
    next = await api.chatThreads(30)
  } catch {
    next = []
  }
  if (epoch !== loadEpoch) return
  threads.value = next
}

async function loadRagStatus(): Promise<void> {
  try {
    const settings = await api.productionSettings()
    if (!settings.ragEnabled) {
      ragStatus.value = {
        enabled: false,
        ready: true,
        message: 'RAG 混合检索已关闭，当前仅使用 BM25。',
      }
      return
    }
    const missing: string[] = []
    if (!settings.ragBaseUrl.trim()) missing.push('Base URL')
    if (!settings.hasRagKey) missing.push('API Key')
    if (!settings.ragEmbeddingModel.trim()) missing.push('Embedding 模型')
    if (!settings.ragRerankModel.trim()) missing.push('Rerank 模型')
    ragStatus.value = {
      enabled: true,
      ready: missing.length === 0,
      message:
        missing.length === 0
          ? ''
          : `RAG 混合检索未配置完整：缺少${missing.join('、')}。当前不会回答，也不会降级到 BM25；请到「设置 → 模型与检索 → RAG 检索」补全。`,
    }
  } catch (cause) {
    ragStatus.value = {
      enabled: true,
      ready: false,
      message: `无法读取 RAG 配置：${api.errorText(cause)}`,
    }
  }
}

async function loadThread(id: string, epoch = loadEpoch): Promise<void> {
  const seq = ++threadLoadSeq
  window.clearInterval(revealTimer)
  revealTimer = 0
  openActivities.value = []
  openSources.value = []
  expandedAnswers.value = []
  const detail = await api.chatThreadGet(id)
  if (epoch !== loadEpoch || seq !== threadLoadSeq) return
  if (!detail) {
    thread.value = null
    messages.value = []
    return
  }
  thread.value = detail.thread
  scope.value = detail.thread.scope === 'note' ? 'note' : 'library'
  messages.value = normalizeMessages(detail.messages)
  pinned.value = true
  await scrollToBottom(true)
  await nextTick()
  decorateCodeBlocks()
}

async function bootstrap(): Promise<void> {
  if (!props.open || ready.value || booting.value) return
  const epoch = loadEpoch
  const noteId = props.noteId
  booting.value = true
  error.value = ''
  try {
    await loadRagStatus()
    if (epoch !== loadEpoch) return
    await loadThreads(epoch)
    if (epoch !== loadEpoch) return
    const forNote = threads.value.filter((item) => item.noteId === noteId)
    const candidate = forNote[0]
      ?? (noteId ? undefined : threads.value.find((item) => !item.noteId))
    if (candidate) {
      await loadThread(candidate.id, epoch)
    } else if (epoch === loadEpoch) {
      thread.value = null
      messages.value = []
      scope.value = noteId ? 'note' : 'library'
    }
  } catch (cause) {
    if (epoch === loadEpoch) error.value = api.errorText(cause)
  } finally {
    if (epoch === loadEpoch) {
      booting.value = false
      ready.value = true
      if (props.open) await nextTick(() => inputEl.value?.focus({ preventScroll: true }))
    }
  }
}

function resetConversationView(nextScope: ChatScope, nextReady: boolean): void {
  window.clearInterval(revealTimer)
  revealTimer = 0
  thread.value = null
  messages.value = []
  liveSteps.value = []
  openActivities.value = []
  openSources.value = []
  expandedAnswers.value = []
  error.value = ''
  scope.value = nextScope
  showHistory.value = false
  pinned.value = true
  ready.value = nextReady
}

function newThread(): void {
  if (sending.value) return
  loadEpoch += 1
  threadLoadSeq += 1
  booting.value = false
  resetConversationView(props.noteId ? 'note' : 'library', true)
  void nextTick(() => inputEl.value?.focus({ preventScroll: true }))
}

function toggleHistory(): void {
  showHistory.value = !showHistory.value
}

async function selectThread(item: ChatThread): Promise<void> {
  if (sending.value) return
  showHistory.value = false
  error.value = ''
  await loadThread(item.id)
}

async function deleteThread(item: ChatThread): Promise<void> {
  try {
    await api.chatThreadDelete(item.id)
    if (thread.value?.id === item.id) newThread()
    await loadThreads()
  } catch (cause) {
    error.value = api.errorText(cause)
  }
}

function setScope(next: ChatScope): void {
  if (sending.value) return
  scope.value = next
  void nextTick(() => inputEl.value?.focus({ preventScroll: true }))
}

function toggleScope(): void {
  if (sending.value) return
  if (scope.value === 'library') {
    if (props.noteId) setScope('note')
  } else {
    setScope('library')
  }
}

async function copyText(text: string): Promise<void> {
  if (!text) return
  try {
    await writeText(text)
  } catch {
    await navigator.clipboard.writeText(text)
  }
}

async function copyAnswer(message: ViewMessage): Promise<void> {
  const text = message.fullContent ?? message.content
  if (!text) return
  await copyText(text)
  copiedId.value = message.id
  window.setTimeout(() => {
    if (copiedId.value === message.id) copiedId.value = ''
  }, 1600)
}

function toggleActivity(id: string): void {
  openActivities.value = openActivities.value.includes(id)
    ? openActivities.value.filter((item) => item !== id)
    : [...openActivities.value, id]
}

function toggleSources(id: string): void {
  openSources.value = openSources.value.includes(id)
    ? openSources.value.filter((item) => item !== id)
    : [...openSources.value, id]
}

function isActivityOpen(id: string): boolean {
  return openActivities.value.includes(id)
}

function isSourcesOpen(id: string): boolean {
  return openSources.value.includes(id)
}

function useSuggestion(text: string): void {
  question.value = text
  void nextTick(() => {
    inputEl.value?.focus({ preventScroll: true })
    const el = inputEl.value
    if (!el) return
    el.style.height = 'auto'
    el.style.height = `${Math.min(120, el.scrollHeight)}px`
  })
}

function onInput(event: Event): void {
  const el = event.target as HTMLTextAreaElement
  el.style.height = 'auto'
  el.style.height = `${Math.min(120, el.scrollHeight)}px`
}

function onKeydown(event: KeyboardEvent): void {
  if (event.key !== 'Enter' || event.shiftKey || event.isComposing) return
  event.preventDefault()
  void send()
}

function revealAnswer(message: ViewMessage, full: string): void {
  window.clearInterval(revealTimer)
  message.fullContent = full
  message.revealing = true
  message.content = ''
  let index = 0
  const step = Math.max(3, Math.ceil(full.length / 90))
  revealTimer = window.setInterval(() => {
    index = Math.min(full.length, index + step)
    message.content = full.slice(0, index)
    if (index % (step * 6) === 0) {
      const el = bodyEl.value
      if (el && pinned.value) el.scrollTop = el.scrollHeight
    }
    if (index >= full.length) {
      window.clearInterval(revealTimer)
      revealTimer = 0
      message.revealing = false
      void scrollToBottom()
      void nextTick(() => {
        decorateCodeBlocks()
        refreshPinned()
      })
    }
  }, 16)
}

function finishReveals(): void {
  window.clearInterval(revealTimer)
  revealTimer = 0
  for (const message of messages.value) {
    if (message.revealing && message.fullContent) message.content = message.fullContent
    message.revealing = false
  }
  void nextTick(() => decorateCodeBlocks())
}

async function send(): Promise<void> {
  const text = question.value.trim()
  if (!text || sending.value || !ready.value) return
  if (ragBlocked.value) {
    error.value = ragStatus.value?.message || 'RAG 混合检索未配置完整'
    return
  }
  const epoch = loadEpoch
  const targetNoteId = props.noteId
  const targetScope = scope.value
  finishReveals()
  sending.value = true
  pinned.value = true
  stopping.value = false
  error.value = ''
  liveSteps.value = []
  const rid = `chat_${Date.now()}_${Math.random().toString(36).slice(2, 8)}`
  requestId.value = rid
  try {
    if (!thread.value) {
      const created = await api.chatThreadNew(targetNoteId, targetScope)
      if (requestId.value !== rid || epoch !== loadEpoch) return
      thread.value = created
    }
    if (requestId.value !== rid || epoch !== loadEpoch) return
    const currentThread = thread.value
    if (!currentThread) throw new Error('无法创建对话')
    const optimistic: ViewMessage = {
      id: `tmp_${rid}`,
      threadId: currentThread.id,
      role: 'user',
      content: text,
      citations: [],
      trace: [],
      createdAt: Date.now(),
    }
    messages.value.push(optimistic)
    question.value = ''
    const input = inputEl.value
    if (input) input.style.height = 'auto'
    await scrollToBottom(true)
    if (requestId.value !== rid || epoch !== loadEpoch) return

    const result: ChatAskResult = await api.chatAsk({
      requestId: rid,
      threadId: currentThread.id,
      question: text,
      scope: targetScope,
      noteId: targetNoteId,
    })
    if (requestId.value !== rid || epoch !== loadEpoch) return
    thread.value = result.thread
    const assistant: ViewMessage = {
      id: `asst_${rid}`,
      threadId: result.thread.id,
      role: 'assistant',
      content: '',
      citations: result.citations,
      trace: result.trace,
      createdAt: Date.now(),
      warning: result.warning,
      grounded: result.grounded,
      fullContent: result.answer,
      revealing: true,
    }
    messages.value.push(assistant)
    const live = messages.value[messages.value.length - 1]
    await loadThreads(epoch)
    if (requestId.value !== rid || epoch !== loadEpoch) return
    if (live) revealAnswer(live, result.answer)
  } catch (cause) {
    if (requestId.value !== rid || epoch !== loadEpoch) return
    error.value = api.errorText(cause)
    messages.value = messages.value.filter((item) => !item.id.startsWith('tmp_'))
    if (thread.value) {
      try {
        await loadThread(thread.value.id)
      } catch {
        // Keep the visible error; a retry will resync the thread.
      }
    }
  } finally {
    if (requestId.value === rid) {
      requestId.value = ''
      sending.value = false
      stopping.value = false
      liveSteps.value = []
      if (props.open) await nextTick(() => inputEl.value?.focus({ preventScroll: true }))
    }
  }
}

function stop(): void {
  if (!sending.value || !requestId.value) return
  stopping.value = true
  void api.chatCancel(requestId.value)
}

function escapeAttr(value: string): string {
  return value.replace(/&/g, '&amp;').replace(/"/g, '&quot;').replace(/</g, '&lt;').replace(/>/g, '&gt;')
}

function baseAnswerHtml(message: ViewMessage): string {
  const known = new Set(message.citations.map((item) => item.id))
  const bolded = message.content.replace(/\*\*([\s\S]+?)\*\*/g, '<strong>$1</strong>').replace(/\*\*/g, '')
  // Consecutive markers collapse into one chip: [S2][S14] -> [2,14].
  const text = bolded.replace(/\[S(\d+)\](?:\s*\[S(\d+)\])*/g, (match) => {
    const ids = [...match.matchAll(/\[S(\d+)\]/g)].map((item) => `S${item[1]}`)
    const label = ids.map((id) => id.slice(1)).join(',')
    const knownIds = ids.filter((id) => known.has(id))
    if (!knownIds.length) {
      return `<span class="chat-cite is-missing" title="这些引用未核对">${label}</span>`
    }
    const titles = knownIds
      .map((id) => message.citations.find((item) => item.id === id))
      .filter((item): item is ChatCitation => Boolean(item))
      .map((item) => `[${item.id.replace(/^S/, '')}] ${item.noteTitle}`)
      .join('；')
    const missing = knownIds.length < ids.length ? ' is-missing' : ''
    return `<button type="button" class="chat-cite${missing}" data-cite="${knownIds[0]}" title="查看出处：${escapeAttr(titles)}">${label}</button>`
  })
  return renderRichText(text)
    .replace(/<table\b([^>]*)>/g, '<div class="chat-table-scroll"><table$1>')
    .replace(/<\/table>/g, '</table></div>')
}

interface AnswerView {
  html: string
  foldable: boolean
}

function buildAnswerView(message: ViewMessage): AnswerView {
  const html = baseAnswerHtml(message)
  if (!html || message.revealing) return { html, foldable: false }
  const doc = new DOMParser().parseFromString(`<body>${html}</body>`, 'text/html')
  const nodes = [...doc.body.children] as HTMLElement[]
  let concluded = false
  let units = 0
  let hidden = 0
  for (const node of nodes) {
    const tag = node.tagName
    const text = (node.textContent || '').trim()
    if (!text) continue
    const inferred = concluded && /^(?:[（(【\[]\s*(?:我的)?推断\s*[）)】\]]|(?:我的)?推断\s*[:：])/.test(text)
    if (inferred) {
      node.classList.add('chat-inference')
      continue
    }
    if (tag === 'H1' || tag === 'H2' || tag === 'H3' || tag === 'H4') {
      if (!concluded || units < MAX_VISIBLE_POINTS) {
        node.classList.add('chat-section-label')
      } else {
        node.classList.add('chat-fold-extra')
        hidden += 1
      }
      continue
    }
    if (!concluded) {
      if (tag === 'UL' || tag === 'OL') {
        // A list-first answer has no prose conclusion; fold its items instead.
        concluded = true
      } else {
        node.classList.add('chat-conclusion')
        concluded = true
        continue
      }
    }
    if (tag === 'UL' || tag === 'OL') {
      node.classList.add('chat-points')
      const items = [...node.children].filter((child) => child.tagName === 'LI') as HTMLElement[]
      for (const item of items) {
        if (units < MAX_VISIBLE_POINTS) {
          units += 1
        } else {
          item.classList.add('chat-point-extra')
          hidden += 1
        }
      }
      continue
    }
    if (units < MAX_VISIBLE_POINTS) {
      node.classList.add('chat-point')
      units += 1
    } else {
      node.classList.add('chat-fold-extra')
      hidden += 1
    }
  }
  return { html: doc.body.innerHTML, foldable: hidden > 0 }
}

function answerView(message: ViewMessage): AnswerView {
  const source = message.content || ''
  const key = `${message.revealing ? 1 : 0}|${source.length}|${source.slice(0, 32)}|${source.slice(-32)}`
  const cached = answerCache.get(message)
  if (cached && cached.key === key) return cached
  const view = buildAnswerView(message)
  answerCache.set(message, { key, ...view })
  return view
}

function answerFolded(message: ViewMessage): boolean {
  const view = answerView(message)
  return view.foldable && !expandedAnswers.value.includes(message.id)
}

function toggleAnswer(id: string): void {
  expandedAnswers.value = expandedAnswers.value.includes(id)
    ? expandedAnswers.value.filter((item) => item !== id)
    : [...expandedAnswers.value, id]
  void nextTick(refreshPinned)
}

function hasMeta(message: ViewMessage): boolean {
  return Boolean(message.trace.length || (!message.revealing && message.citations.length))
}

async function onBodyClick(event: MouseEvent, message: ViewMessage): Promise<void> {
  const target = event.target as Element | null
  if (!target) return

  const codeButton = target.closest<HTMLElement>('.chat-code-copy')
  if (codeButton) {
    event.preventDefault()
    const code = codeButton.closest('pre')?.querySelector('code')?.textContent ?? ''
    await copyText(code)
    codeButton.textContent = '已复制'
    window.setTimeout(() => {
      codeButton.textContent = '复制'
    }, 1400)
    return
  }

  const anchor = target.closest<HTMLAnchorElement>('a[href]')
  if (anchor) {
    event.preventDefault()
    const href = anchor.getAttribute('href') || ''
    if (/^https?:\/\//i.test(href)) emit('open-link', href)
    return
  }

  const cite = target.closest<HTMLElement>('.chat-cite[data-cite]')
  const id = cite?.dataset.cite
  if (!id) return
  const citation = message.citations.find((item) => item.id === id)
  if (citation) emit('open-citation', citation)
}

function openCitation(citation: ChatCitation): void {
  emit('open-citation', citation)
}

function formatTime(value: number): string {
  const date = new Date(value)
  return `${date.getMonth() + 1}-${String(date.getDate()).padStart(2, '0')} ${String(date.getHours()).padStart(2, '0')}:${String(date.getMinutes()).padStart(2, '0')}`
}

function formatClock(value: number): string {
  const date = new Date(value)
  return `${String(date.getHours()).padStart(2, '0')}:${String(date.getMinutes()).padStart(2, '0')}`
}

function decorateCodeBlocks(): void {
  const root = bodyEl.value
  if (!root) return
  for (const pre of root.querySelectorAll<HTMLElement>('.chat-answer pre')) {
    if (pre.querySelector('.chat-code-copy')) continue
    const button = document.createElement('button')
    button.type = 'button'
    button.className = 'chat-code-copy'
    button.textContent = '复制'
    button.setAttribute('aria-label', '复制代码')
    pre.appendChild(button)
  }
}

function onDocumentPointerDown(event: PointerEvent): void {
  if (!showHistory.value) return
  const target = event.target as Element | null
  if (target && (target.closest?.('.chat-head-actions') || historyEl.value?.contains(target))) return
  showHistory.value = false
}

function onDocumentKeydown(event: KeyboardEvent): void {
  if (event.key === 'Escape' && showHistory.value) showHistory.value = false
}

onMounted(async () => {
  document.addEventListener('pointerdown', onDocumentPointerDown, true)
  document.addEventListener('keydown', onDocumentKeydown)
  unlisten = await listen<ChatStepEvent>('chat-step', (event) => {
    if (!sending.value || event.payload.requestId !== requestId.value) return
    liveSteps.value.push({
      stage: event.payload.stage,
      label: event.payload.label,
      detail: event.payload.detail,
    })
    void scrollToBottom()
  })
  if (props.open) await bootstrap()
})

onBeforeUnmount(() => {
  loadEpoch += 1
  threadLoadSeq += 1
  if (sending.value && requestId.value) void api.chatCancel(requestId.value)
  window.clearInterval(revealTimer)
  document.removeEventListener('pointerdown', onDocumentPointerDown, true)
  document.removeEventListener('keydown', onDocumentKeydown)
  unlisten?.()
})

watch(
  () => props.open,
  (open) => {
    if (!open) {
      showHistory.value = false
      return
    }
    void bootstrap()
    if (ready.value) void nextTick(() => inputEl.value?.focus({ preventScroll: true }))
  },
)

watch(
  () => props.noteId,
  () => {
    if (props.preserveThread) return
    loadEpoch += 1
    threadLoadSeq += 1
    if (sending.value && requestId.value) {
      void api.chatCancel(requestId.value)
    }
    requestId.value = ''
    sending.value = false
    stopping.value = false
    booting.value = false
    resetConversationView(props.noteId ? 'note' : 'library', false)
    if (props.open) void bootstrap()
  },
)

defineExpose({
  showHistory,
  sending,
  chatModeLabel,
  toggleHistory,
  newThread,
})
</script>

<template>
  <div class="chat-panel" aria-label="问笔记" :aria-busy="booting">
    <div v-if="showHistory" ref="historyEl" class="chat-history">
      <div class="chat-history-head">
        <b>最近对话</b>
        <div class="chat-history-filter" role="group" aria-label="历史范围">
          <button type="button" :class="{ 'is-active': historyFilter === 'note' }" @click="historyFilter = 'note'">本篇</button>
          <button type="button" :class="{ 'is-active': historyFilter === 'all' }" @click="historyFilter = 'all'">全部</button>
        </div>
        <button type="button" title="关闭" aria-label="关闭历史" @click="showHistory = false"><X :size="13" /></button>
      </div>
      <p v-if="!visibleThreads.length" class="chat-history-empty">
        {{ historyFilter === 'note' ? '这篇笔记还没有对话。' : '还没有历史对话。' }}
      </p>
      <div
        v-for="item in visibleThreads"
        :key="item.id"
        class="chat-history-row"
        :class="{ 'is-active': thread?.id === item.id }"
        role="button"
        tabindex="0"
        @click="selectThread(item)"
        @keydown.enter.prevent="selectThread(item)"
      >
        <span class="chat-history-main">
          <b>{{ item.title }}</b>
          <small>{{ item.noteTitle || '未关联笔记' }} · {{ item.messageCount }} 条 · {{ item.scope === 'note' ? '本篇' : '全库' }} · {{ formatTime(item.updatedAt) }}</small>
        </span>
        <button type="button" class="chat-history-delete" title="删除对话" aria-label="删除对话" @click.stop="deleteThread(item)">
          <Trash2 :size="12" />
        </button>
      </div>
    </div>

    <div ref="bodyEl" class="chat-body chat-scroll" :class="{ 'is-empty': empty }" aria-live="polite" @scroll.passive="onBodyScroll">
      <div v-if="empty" class="chat-empty">
        <h3>{{ scope === 'note' && noteTitle ? '问这篇笔记' : '问笔记库' }}</h3>
        <p>{{ scope === 'note' ? '回答只来自这篇笔记，引用都能点回原文。' : '回答只来自你的笔记，引用都能点回原文。' }}</p>
        <div class="chat-suggestions">
          <button v-for="suggestion in suggestions" :key="suggestion" type="button" class="chat-suggestion" @click="useSuggestion(suggestion)">
            <span>{{ suggestion }}</span>
            <ChevronRight :size="13" />
          </button>
        </div>
      </div>

      <div v-for="turn in turns" :key="turn.id" class="chat-turn">
        <div v-if="turn.user" class="chat-user">
          <div class="chat-user-wrap">
            <div class="chat-user-bubble">{{ turn.user.content }}</div>
            <div class="chat-user-actions">
              <button
                type="button"
                class="chat-action"
                :class="{ 'is-copied': copiedId === turn.user.id }"
                :title="copiedId === turn.user.id ? '已复制' : '复制问题'"
                :aria-label="copiedId === turn.user.id ? '已复制' : '复制问题'"
                @click="copyAnswer(turn.user)"
              >
                <Check v-if="copiedId === turn.user.id" :size="14" />
                <Copy v-else :size="14" />
              </button>
            </div>
          </div>
        </div>

        <div v-if="turn.assistant" class="chat-assistant">
          <div v-if="hasMeta(turn.assistant)" class="chat-meta-row">
            <button
              v-if="turn.assistant.trace.length"
              type="button"
              class="chat-disclosure-toggle chat-activity-toggle"
              :class="{ 'is-open': isActivityOpen(turn.assistant.id) }"
              :aria-expanded="isActivityOpen(turn.assistant.id)"
              @click="toggleActivity(turn.assistant.id)"
            >
              <Search :size="12" class="chat-disclosure-icon" />
              <span class="chat-disclosure-label">已检索 {{ turn.assistant.trace.length }} 步</span>
              <span v-if="turn.assistant.revealing" class="chat-live-dot" />
              <ChevronDown :size="12" class="chat-disclosure-chevron" />
            </button>
            <button
              v-if="!turn.assistant.revealing && turn.assistant.citations.length"
              type="button"
              class="chat-disclosure-toggle chat-source-toggle"
              :class="{ 'is-open': isSourcesOpen(turn.assistant.id) }"
              :aria-expanded="isSourcesOpen(turn.assistant.id)"
              @click="toggleSources(turn.assistant.id)"
            >
              <BookOpen :size="12" class="chat-disclosure-icon" />
              <span class="chat-disclosure-label">依据 {{ turn.assistant.citations.length }} 段</span>
              <ChevronDown :size="12" class="chat-disclosure-chevron" />
            </button>
          </div>

          <div
            v-if="turn.assistant.trace.length"
            class="chat-disclosure-body chat-activity-body"
            :class="{ 'is-open': isActivityOpen(turn.assistant.id) }"
            :aria-hidden="!isActivityOpen(turn.assistant.id)"
          >
            <div class="chat-disclosure-inner chat-activity-inner">
              <ol class="chat-steps">
                <li v-for="(step, index) in turn.assistant.trace" :key="`${turn.assistant.id}-step-${index}`" class="chat-step">
                  <span class="chat-step-dot" />
                  <span class="chat-step-main">
                    <span class="chat-step-label">{{ step.label }}</span>
                    <small v-if="step.detail" class="chat-step-detail">{{ step.detail }}</small>
                  </span>
                </li>
              </ol>
            </div>
          </div>

          <div
            v-if="!turn.assistant.revealing && turn.assistant.citations.length"
            class="chat-disclosure-body chat-source-body"
            :class="{ 'is-open': isSourcesOpen(turn.assistant.id) }"
            :aria-hidden="!isSourcesOpen(turn.assistant.id)"
          >
            <div class="chat-disclosure-inner chat-source-inner">
              <button
                v-for="citation in turn.assistant.citations"
                :key="`${turn.assistant.id}-${citation.id}`"
                type="button"
                class="chat-source"
                @click="openCitation(citation)"
              >
                <span class="chat-source-id">{{ citation.id.replace(/^S/, '') }}</span>
                <span class="chat-source-main">
                  <span class="chat-source-title">{{ citation.noteTitle }}</span>
                  <small v-if="citation.section || citation.date">{{ citation.section || citation.date }}</small>
                  <em>{{ citation.quote }}</em>
                </span>
              </button>
            </div>
          </div>

          <div
            class="chat-answer"
            :class="{ 'is-folded': answerFolded(turn.assistant) }"
            @click="onBodyClick($event, turn.assistant)"
            v-html="answerView(turn.assistant).html"
          />

          <button
            v-if="answerView(turn.assistant).foldable && !turn.assistant.revealing"
            type="button"
            class="chat-fold-toggle"
            :class="{ 'is-expanded': !answerFolded(turn.assistant) }"
            :aria-expanded="!answerFolded(turn.assistant)"
            @click="toggleAnswer(turn.assistant.id)"
          >
            <span>{{ answerFolded(turn.assistant) ? '展开全文' : '收起' }}</span>
            <ChevronDown :size="12" />
          </button>

          <p v-if="turn.assistant.warning" class="chat-warning">
            <AlertTriangle :size="12" />
            <span>{{ turn.assistant.warning }}</span>
          </p>

          <div v-if="!turn.assistant.revealing" class="chat-answer-actions">
            <button
              type="button"
              class="chat-action"
              :class="{ 'is-copied': copiedId === turn.assistant.id }"
              :title="copiedId === turn.assistant.id ? '已复制' : '复制回答'"
              :aria-label="copiedId === turn.assistant.id ? '已复制' : '复制回答'"
              @click="copyAnswer(turn.assistant)"
            >
              <Check v-if="copiedId === turn.assistant.id" :size="14" />
              <Copy v-else :size="14" />
            </button>
            <span class="chat-answer-time">{{ formatClock(turn.assistant.createdAt) }}</span>
          </div>
        </div>

        <div v-if="sending && turn.id === lastTurnId" class="chat-live">
          <div class="chat-live-head">
            <LoaderCircle :size="13" class="chat-spin" />
            <b>{{ stopping ? '正在停止' : '正在检索' }}</b>
            <span v-if="liveSteps.length" class="chat-live-count">{{ liveSteps.length }} 步</span>
          </div>
          <ol v-if="liveSteps.length" class="chat-steps chat-steps--live">
            <li
              v-for="(step, index) in liveSteps"
              :key="`live-${index}`"
              class="chat-step"
              :class="{ 'is-current': index === liveSteps.length - 1 }"
            >
              <span class="chat-step-dot" />
              <span class="chat-step-main">
                <span class="chat-step-label">{{ step.label }}</span>
                <small v-if="step.detail" class="chat-step-detail">{{ step.detail }}</small>
              </span>
            </li>
          </ol>
          <p v-else class="chat-live-hint">准备检索…</p>
        </div>
      </div>
    </div>

    <div v-if="ragBlocked" class="chat-rag-block">
      <b>RAG 没有配置完整</b>
      <span>{{ ragStatus?.message }}</span>
    </div>
    <div v-else-if="ragDisabled" class="chat-rag-note">
      {{ ragStatus?.message }}
    </div>

    <div v-if="error" class="chat-error">{{ error }}</div>

    <footer class="chat-composer">
      <div class="chat-composer-box">
        <textarea
          ref="inputEl"
          v-model="question"
          rows="1"
          class="chat-input"
          :placeholder="
            ragBlocked
              ? '请先配置 RAG 检索后再提问…'
              : scope === 'note'
                ? '问这篇笔记里的任何事…'
                : '问笔记库里的任何事…'
          "
          aria-label="问笔记"
          :disabled="sending || ragBlocked || !ready"
          @input="onInput"
          @keydown="onKeydown"
        />
        <div class="chat-composer-foot">
          <button
            type="button"
            class="chat-scope-pill"
            :disabled="sending"
            :title="noteId ? `检索范围：${scopeLabel}，点击切换` : '当前没有关联笔记'"
            @click="toggleScope"
          >
            <BookOpen :size="12" />
            <span>{{ scopeLabel }}</span>
          </button>
          <button v-if="!pinned && messages.length" type="button" class="chat-jump" title="回到最新" aria-label="回到最新" @click="scrollToBottom(true)">
            <ArrowDown :size="12" />
            <span>回到最新</span>
          </button>
          <div class="chat-composer-meta">
            <span class="chat-mode">{{ modeLabel }}</span>
            <button v-if="!sending" type="button" class="chat-send" :disabled="!ready || !question.trim() || ragBlocked" title="发送（Enter）" aria-label="发送" @click="send">
              <ArrowUp :size="15" :stroke-width="2.2" />
            </button>
            <button v-else type="button" class="chat-stop" title="停止生成" aria-label="停止生成" @click="stop">
              <Square :size="10" fill="currentColor" />
            </button>
          </div>
        </div>
      </div>
    </footer>
  </div>
</template>
