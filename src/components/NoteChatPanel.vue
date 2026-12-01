<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'
import {
  History,
  LoaderCircle,
  MessageCircle,
  Plus,
  Send,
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
  ChatUsage,
} from '../types'

const props = defineProps<{
  open: boolean
  noteId: string
  noteTitle: string
  preserveThread?: boolean
}>()

const emit = defineEmits<{
  'open-citation': [citation: ChatCitation]
}>()

interface ViewMessage extends ChatMessageRecord {
  warning?: string
  grounded?: boolean
  fullContent?: string
  revealing?: boolean
  usage?: ChatUsage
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
const scope = ref<ChatScope>('library')
const question = ref('')
const sending = ref(false)
const stopping = ref(false)
const error = ref('')
const liveSteps = ref<ChatStep[]>([])
const requestId = ref('')
const showHistory = ref(false)
const historyFilter = ref<'note' | 'all'>('note')
const booting = ref(false)
const ragStatus = ref<{ enabled: boolean; ready: boolean; message: string } | null>(null)
const bodyEl = ref<HTMLElement | null>(null)
const inputEl = ref<HTMLTextAreaElement | null>(null)
let unlisten: UnlistenFn | null = null
let revealTimer = 0

const empty = computed(() => !messages.value.length && !sending.value)
const ragBlocked = computed(() => Boolean(ragStatus.value?.enabled && !ragStatus.value.ready))
const ragDisabled = computed(() => Boolean(ragStatus.value && !ragStatus.value.enabled))
const scopeLabel = computed(() => (scope.value === 'note' ? '本篇' : '全库'))
const visibleThreads = computed(() => {
  if (historyFilter.value === 'all') return threads.value
  return threads.value.filter((item) => item.noteId === props.noteId || item.id === thread.value?.id)
})
const suggestions = computed(() => [
  props.noteTitle ? '这篇笔记的核心结论是什么？' : '笔记库里最近在讨论什么？',
  props.noteTitle ? '库里还有哪些内容和这篇笔记相关？' : '哪些笔记之间有共同的人物或主题？',
  '把和这个问题有关的关键证据列出来。',
])

function normalizeMessages(items: ChatMessageRecord[]): ViewMessage[] {
  return items.map((item) => ({ ...item }))
}

async function scrollToBottom(): Promise<void> {
  await nextTick()
  const el = bodyEl.value
  if (!el) return
  el.scrollTo({ top: el.scrollHeight, behavior: 'smooth' })
}

async function loadThreads(): Promise<void> {
  try {
    threads.value = await api.chatThreads(30)
  } catch {
    threads.value = []
  }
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

async function loadThread(id: string): Promise<void> {
  window.clearInterval(revealTimer)
  revealTimer = 0
  const detail = await api.chatThreadGet(id)
  if (!detail) {
    thread.value = null
    messages.value = []
    return
  }
  thread.value = detail.thread
  scope.value = detail.thread.scope === 'note' ? 'note' : 'library'
  messages.value = normalizeMessages(detail.messages)
  await scrollToBottom()
}

async function bootstrap(): Promise<void> {
  if (!props.open || booting.value) return
  booting.value = true
  error.value = ''
  try {
    await loadRagStatus()
    await loadThreads()
    const forNote = threads.value.filter((item) => item.noteId === props.noteId)
    const candidate = forNote[0]
      ?? (props.noteId ? undefined : threads.value.find((item) => !item.noteId))
    if (candidate) {
      await loadThread(candidate.id)
    } else {
      thread.value = null
      messages.value = []
      scope.value = 'library'
    }
  } catch (cause) {
    error.value = api.errorText(cause)
  } finally {
    booting.value = false
    await nextTick(() => inputEl.value?.focus({ preventScroll: true }))
  }
}

function newThread(): void {
  if (sending.value) return
  window.clearInterval(revealTimer)
  revealTimer = 0
  thread.value = null
  messages.value = []
  liveSteps.value = []
  error.value = ''
  scope.value = 'library'
  showHistory.value = false
  void nextTick(() => inputEl.value?.focus({ preventScroll: true }))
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
      if (el) el.scrollTop = el.scrollHeight
    }
    if (index >= full.length) {
      window.clearInterval(revealTimer)
      revealTimer = 0
      message.revealing = false
      void scrollToBottom()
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
}

async function send(): Promise<void> {
  const text = question.value.trim()
  if (!text || sending.value) return
  if (ragBlocked.value) {
    error.value = ragStatus.value?.message || 'RAG 混合检索未配置完整'
    return
  }
  finishReveals()
  sending.value = true
  stopping.value = false
  error.value = ''
  liveSteps.value = []
  const rid = `chat_${Date.now()}_${Math.random().toString(36).slice(2, 8)}`
  requestId.value = rid
  try {
    if (!thread.value) {
      thread.value = await api.chatThreadNew(props.noteId, scope.value)
    }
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
    await scrollToBottom()

    const result: ChatAskResult = await api.chatAsk({
      requestId: rid,
      threadId: currentThread.id,
      question: text,
      scope: scope.value,
      noteId: props.noteId,
    })
    if (requestId.value !== rid) return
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
      usage: result.usage,
      revealing: true,
    }
    messages.value.push(assistant)
    const live = messages.value[messages.value.length - 1]
    await loadThreads()
    if (live) revealAnswer(live, result.answer)
  } catch (cause) {
    if (requestId.value !== rid) return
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
    sending.value = false
    stopping.value = false
    liveSteps.value = []
    await nextTick(() => inputEl.value?.focus({ preventScroll: true }))
  }
}

function stop(): void {
  if (!sending.value || !requestId.value) return
  stopping.value = true
  void api.chatCancel(requestId.value)
}

function renderAnswer(message: ViewMessage): string {
  const known = new Set(message.citations.map((item) => item.id))
  const bolded = message.content.replace(/\*\*([\s\S]+?)\*\*/g, '<strong>$1</strong>').replace(/\*\*/g, '')
  const text = bolded.replace(/\[S(\d+)\]/g, (_match, number: string) => {
    const id = `S${number}`
    if (!known.has(id)) return `<span class="chat-cite is-missing" title="这条引用未核对">${number}</span>`
    return `<button type="button" class="chat-cite" data-cite="${id}" title="查看笔记出处">${number}</button>`
  })
  return renderRichText(text)
}

function onBodyClick(event: MouseEvent, message: ViewMessage): void {
  const target = (event.target as Element | null)?.closest<HTMLElement>('.chat-cite[data-cite]')
  const id = target?.dataset.cite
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

function tokenLabel(usage?: ChatUsage): string {
  if (!usage) return ''
  const total = usage.promptTokens + usage.completionTokens
  return total >= 1000 ? `${(total / 1000).toFixed(1)}k tokens` : `${total} tokens`
}

onMounted(async () => {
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
  if (sending.value && requestId.value) void api.chatCancel(requestId.value)
  window.clearInterval(revealTimer)
  unlisten?.()
})

watch(
  () => props.open,
  (open) => {
    if (open) void bootstrap()
  },
)

watch(
  () => props.noteId,
  () => {
    if (props.preserveThread) return
    if (sending.value && requestId.value) {
      void api.chatCancel(requestId.value)
      requestId.value = ''
      sending.value = false
    }
    if (props.open) void bootstrap()
  },
)
</script>

<template>
  <div class="chat-panel" aria-label="问笔记">
    <div class="chat-toolbar">
      <div class="chat-scope" role="group" aria-label="检索范围">
        <button type="button" :class="{ 'is-active': scope === 'library' }" @click="setScope('library')">全库</button>
        <button type="button" :class="{ 'is-active': scope === 'note' }" :disabled="!noteId" @click="setScope('note')">本篇</button>
      </div>
      <span class="chat-thread-title" :title="thread?.title">{{ thread?.title || '新对话' }}</span>
      <div class="chat-toolbar-actions">
        <button type="button" title="历史对话" aria-label="历史对话" :class="{ 'is-active': showHistory }" @click="showHistory = !showHistory">
          <History :size="13" />
        </button>
        <button type="button" title="新对话" aria-label="新对话" :disabled="sending" @click="newThread">
          <Plus :size="14" />
        </button>
      </div>
    </div>

    <div v-if="showHistory" class="chat-history">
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

    <div ref="bodyEl" class="chat-body chat-scroll yb-scroll" aria-live="polite">
      <div v-if="empty" class="chat-empty">
        <span class="chat-empty-mark"><MessageCircle :size="18" /></span>
        <h3>问你的笔记库</h3>
        <p>回答只来自已有笔记，每个判断都能点回原文。</p>
        <button v-for="suggestion in suggestions" :key="suggestion" type="button" class="chat-suggestion" @click="useSuggestion(suggestion)">
          {{ suggestion }}
        </button>
      </div>

      <article v-for="message in messages" :key="message.id" class="chat-msg" :class="message.role === 'user' ? 'is-user' : 'is-assistant'">
        <div v-if="message.role === 'user'" class="chat-user-bubble">{{ message.content }}</div>
        <div v-else class="chat-assistant">
          <div class="chat-msg-body" @click="onBodyClick($event, message)" v-html="renderAnswer(message)" />
          <p v-if="message.warning" class="chat-warning">{{ message.warning }}</p>
          <details v-if="!message.revealing && message.trace.length" class="chat-trace">
            <summary>检索过程 · {{ message.trace.length }} 步<template v-if="message.usage"> · {{ tokenLabel(message.usage) }}</template></summary>
            <ol>
              <li v-for="(step, index) in message.trace" :key="`${message.id}-step-${index}`">
                <span>{{ step.label }}</span>
                <small v-if="step.detail">{{ step.detail }}</small>
              </li>
            </ol>
          </details>
          <details v-if="!message.revealing && message.citations.length" class="chat-sources">
            <summary>依据 · {{ message.citations.length }} 段</summary>
            <button
              v-for="citation in message.citations"
              :key="`${message.id}-${citation.id}`"
              type="button"
              class="chat-source"
              @click="openCitation(citation)"
            >
              <span class="chat-source-id">{{ citation.id }}</span>
              <span class="chat-source-main">
                <b>{{ citation.noteTitle }}</b>
                <small>{{ citation.section || citation.date }}</small>
                <em>{{ citation.quote }}</em>
              </span>
            </button>
          </details>
        </div>
      </article>

      <div v-if="sending" class="chat-live">
        <LoaderCircle :size="14" class="chat-spin" />
        <div>
          <b>{{ stopping ? '正在停止…' : '正在查笔记' }}</b>
          <span>{{ liveSteps.at(-1)?.label || '准备检索…' }}</span>
          <small v-if="liveSteps.at(-1)?.detail">{{ liveSteps.at(-1)?.detail }}</small>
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
      <div class="chat-input-wrap">
        <textarea
          ref="inputEl"
          v-model="question"
          rows="1"
          class="chat-input"
          :placeholder="ragBlocked ? '请先配置 RAG 检索后再提问…' : '问笔记库里的任何事…'"
          aria-label="问笔记"
          :disabled="sending || ragBlocked"
          @input="onInput"
          @keydown="onKeydown"
        />
        <button v-if="!sending" type="button" class="chat-send" :disabled="!question.trim() || ragBlocked" title="发送（Enter）" aria-label="发送" @click="send">
          <Send :size="15" />
        </button>
        <button v-else type="button" class="chat-stop" title="停止生成" aria-label="停止生成" @click="stop">
          <Square :size="12" />
        </button>
      </div>
      <div class="chat-composer-hint">
        <span>Enter 发送 · Shift+Enter 换行</span>
        <span>{{ scopeLabel }} · {{ ragBlocked ? 'RAG 未配置' : ragDisabled ? 'BM25 · RAG 已关闭' : 'RAG 混合检索' }}</span>
      </div>
    </footer>
  </div>
</template>
