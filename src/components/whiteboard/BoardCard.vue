<script setup lang="ts">
import { computed, nextTick, onMounted, ref, watch } from 'vue'
import {
  ArrowUpRight,
  Check,
  Layers,
  Palette,
  X,
} from 'lucide-vue-next'

import MapPanelLauncher from '../MapPanelLauncher.vue'
import type { AgentState } from '../../stores/whiteboard'
import type { WhiteboardItem } from '../../lib/api'
import {
  clampImageFrame,
  fitImageFrame,
  imageCardSize,
  imageFrameSize,
  imageSourceAspect,
} from '../../lib/imageCard'
import { domainOf } from '../../stores/whiteboard'

const props = defineProps<{
  item: WhiteboardItem
  selected: boolean
  scale: number
  assetUrl: string
  agentState?: AgentState
  linkLoading?: boolean
  groupCount?: number
  groupOpen?: boolean
}>()

const emit = defineEmits<{
  select: [additive: boolean]
  patch: [values: Partial<WhiteboardItem>]
  commit: []
  remove: []
  openLink: [url?: string]
  openNote: []
  openResearch: []
  cycleColor: []
  toggleGroup: []
}>()

const dragging = ref(false)
const resizing = ref(false)
const editing = ref(false)
const card = ref<HTMLElement | null>(null)
const textarea = ref<HTMLTextAreaElement | null>(null)
const stickyView = ref<HTMLElement | null>(null)
const todoInput = ref<HTMLTextAreaElement | null>(null)

let dragArmed = false
let startX = 0
let startY = 0
let originX = 0
let originY = 0
let originW = 0
let originH = 0

const stickyHtml = computed(() =>
  props.item.kind === 'sticky' ? renderStickyHtml(props.item.text) : '',
)

const imageAspect = computed(() =>
  props.item.kind === 'image' ? imageSourceAspect(props.item.dataJson) : null,
)

const domain = computed(() => {
  try {
    const data = JSON.parse(props.item.dataJson || '{}') as { domain?: string }
    if (data.domain) return data.domain
  } catch {
    // Fall through to the URL parser.
  }
  return domainOf(props.item.url)
})

const kindLabel = computed(() => {
  switch (props.item.kind) {
    case 'sticky':
      return '便签'
    case 'link':
      return '链接'
    case 'image':
      return '图片'
    case 'todo':
      return '待办'
    default:
      return '研究'
  }
})

const agentStatus = computed(() => props.agentState?.status || (props.item.noteId ? 'done' : 'queued'))
const agentLabel = computed(() => {
  switch (agentStatus.value) {
    case 'done':
      return '研究完成'
    case 'failed':
      return '研究失败'
    case 'running':
      return '正在研究'
    default:
      return '排队中'
  }
})
const agentProgress = computed(() => Math.max(0, Math.min(100, props.agentState?.progress || 0)))

const style = computed(() => ({
  left: `${props.item.x * props.scale}px`,
  top: `${props.item.y * props.scale}px`,
  width: `${props.item.w * props.scale}px`,
  height: `${props.item.h * props.scale}px`,
  zIndex: props.item.z,
  '--wb-card-scale': props.scale,
}))

const tintClass = computed(() =>
  props.item.kind === 'sticky' ? `is-tint-${props.item.color || 'gold'}` : '',
)

function select(event: PointerEvent | MouseEvent): void {
  emit('select', event.shiftKey || event.metaKey || event.ctrlKey)
}

function isCardControl(target: EventTarget | null): boolean {
  const element = target as HTMLElement | null
  return !!element?.closest('button, input, textarea, a, label, [contenteditable="true"]')
}

function onCardPointerDownCapture(event: PointerEvent): void {
  if (event.button !== 0) return
  const element = event.target as HTMLElement | null
  if (element?.closest('.wb-resize')) {
    if (!props.selected) select(event)
    return
  }
  if (isCardControl(event.target)) return
  select(event)
}

function onCardPointerDown(event: PointerEvent): void {
  if (event.button !== 0 || isCardControl(event.target)) return
  // Keep click/dblclick intact on rendered sticky text; dragging disables
  // selection through the .is-dragging state once the pointer passes the threshold.
  const element = event.target as HTMLElement | null
  if (!element?.closest('.wb-sticky-view')) event.preventDefault()
  dragArmed = true
  dragging.value = false
  startX = event.clientX
  startY = event.clientY
  originX = props.item.x
  originY = props.item.y
}

function moveDrag(event: PointerEvent): void {
  if (!dragArmed) return
  if (!(event.buttons & 1)) {
    dragArmed = false
    dragging.value = false
    return
  }
  const dx = (event.clientX - startX) / props.scale
  const dy = (event.clientY - startY) / props.scale
  if (!dragging.value && Math.hypot(dx, dy) < 3) return
  if (!dragging.value) {
    dragging.value = true
    // Capture only once a real drag starts so plain clicks and dblclicks keep
    // landing on the rendered text instead of being retargeted to the card.
    try {
      card.value?.setPointerCapture(event.pointerId)
    } catch {
      // The pointer can already be gone on fast gestures.
    }
    window.getSelection()?.removeAllRanges()
  }
  emit('patch', {
    x: originX + dx,
    y: originY + dy,
  })
}

function endDrag(event: PointerEvent): void {
  if (!dragArmed) return
  const moved = dragging.value
  dragArmed = false
  dragging.value = false
  try {
    card.value?.releasePointerCapture(event.pointerId)
  } catch {
    // Pointer capture can already be gone.
  }
  if (moved) emit('commit')
}

function startResize(event: PointerEvent): void {
  if (event.button !== 0) return
  event.preventDefault()
  resizing.value = true
  startX = event.clientX
  startY = event.clientY
  originW = props.item.w
  originH = props.item.h
  ;(event.currentTarget as HTMLElement).setPointerCapture(event.pointerId)
}

function moveResize(event: PointerEvent): void {
  if (!resizing.value) return
  const dx = (event.clientX - startX) / props.scale
  const dy = (event.clientY - startY) / props.scale
  if (props.item.kind === 'image' && imageAspect.value) {
    const aspect = imageAspect.value
    // Older cards can still carry a non-proportional size; start from the contained frame
    // so the first drag snaps to the source ratio instead of jumping.
    const startFrame = imageFrameSize(originW, originH)
    const start = fitImageFrame(startFrame.width, startFrame.height, aspect)
    // Follow whichever axis the pointer moved further, measured in frame-width units.
    const frame = clampImageFrame(
      Math.abs(dx) >= Math.abs(dy) * aspect ? start.width + dx : start.width + dy * aspect,
      aspect,
    )
    emit('patch', imageCardSize(frame.width, frame.height))
    return
  }
  emit('patch', {
    w: Math.max(140, originW + dx),
    h: Math.max(72, originH + dy),
  })
}

function endResize(event: PointerEvent): void {
  if (!resizing.value) return
  resizing.value = false
  try {
    ;(event.currentTarget as HTMLElement).releasePointerCapture(event.pointerId)
  } catch {
    // Pointer capture can already be gone.
  }
  emit('commit')
}

function onText(event: Event): void {
  emit('patch', { text: (event.target as HTMLTextAreaElement).value })
  if (props.item.kind === 'sticky') void nextTick(growSticky)
  if (props.item.kind === 'todo') void nextTick(growTodo)
}

function measureNaturalHeight(element: HTMLElement): number {
  const container = card.value
  if (!container) return 0
  const previousWidth = container.style.width
  const previousScale = container.style.getPropertyValue('--wb-card-scale')
  const previousScalePriority = container.style.getPropertyPriority('--wb-card-scale')
  const previousHeight = element.style.height
  const previousMin = element.style.minHeight
  try {
    // Auto-growth is stored in world pixels. Measure the authored layout in
    // the same coordinate space so a temporary zoomed-out font floor cannot
    // make the card grow taller when the board is reloaded at a smaller zoom.
    container.style.setProperty('--wb-card-scale', '1')
    container.style.width = `${props.item.w}px`
    element.style.height = '0px'
    element.style.minHeight = '0px'
    return element.scrollHeight
  } finally {
    element.style.height = previousHeight
    element.style.minHeight = previousMin
    container.style.width = previousWidth
    if (previousScale) {
      container.style.setProperty('--wb-card-scale', previousScale, previousScalePriority)
    } else {
      container.style.removeProperty('--wb-card-scale')
    }
  }
}

function growSticky(): void {
  const element = editing.value || !props.item.text ? textarea.value : stickyView.value
  if (!element) return
  const needed = measureNaturalHeight(element)
  // Default sizes are applied when cards are created; auto-grow only adds room
  // for overflowing content so user-shrunk heights survive reloads.
  const height = Math.max(props.item.h, needed + 30)
  if (height > props.item.h + 2) emit('patch', { h: height })
}

function growTodo(): void {
  const element = todoInput.value
  if (!element) return
  const needed = measureNaturalHeight(element)
  const height = Math.max(props.item.h, needed + 50)
  if (height > props.item.h + 2) emit('patch', { h: height })
}

function onTitle(event: Event): void {
  emit('patch', { title: (event.target as HTMLInputElement).value })
}

function beginEdit(): void {
  window.getSelection()?.removeAllRanges()
  editing.value = true
  void nextTick(() => {
    const element = textarea.value
    if (!element) return
    element.focus({ preventScroll: true })
    const end = element.value.length
    element.setSelectionRange(end, end)
  })
}

function finishEdit(): void {
  emit('commit')
  editing.value = false
}

function onStickyClick(event: MouseEvent): void {
  const target = event.target as HTMLElement | null
  const anchor = target?.closest('a[data-url]') as HTMLAnchorElement | null
  if (!anchor) return
  event.preventDefault()
  event.stopPropagation()
  emit('openLink', anchor.dataset.url || '')
}

function onStickyDoubleClick(event: MouseEvent): void {
  const target = event.target as HTMLElement | null
  if (target?.closest('a[data-url]')) return
  event.preventDefault()
  event.stopPropagation()
  beginEdit()
}

function escapeHtml(value: string): string {
  return value
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
    .replace(/'/g, '&#39;')
}

/** 把便签正文里的 http(s) 渲染成蓝色链接，其余文字保持原样并转义。 */
function renderStickyHtml(text: string): string {
  const pattern = /https?:\/\/[^\s<>"']+/gi
  let cursor = 0
  let html = ''
  for (const match of text.matchAll(pattern)) {
    const start = match.index ?? 0
    const raw = match[0]
    html += escapeHtml(text.slice(cursor, start))
    const url = raw.replace(/[),.;!?，。；、！？）】》]+$/, '')
    if (url) {
      const escaped = escapeHtml(url)
      html += `<a href="${escaped}" data-url="${escaped}" class="wb-sticky-url">${escaped}</a>`
    }
    html += escapeHtml(raw.slice(url.length))
    cursor = start + raw.length
  }
  html += escapeHtml(text.slice(cursor))
  return html
}

function onChecked(event: Event): void {
  emit('patch', { checked: (event.target as HTMLInputElement).checked })
}

function stop(event: Event): void {
  event.stopPropagation()
}

onMounted(() => {
  if (props.item.kind === 'sticky' && !props.item.text) {
    editing.value = true
    void nextTick(() => textarea.value?.focus({ preventScroll: true }))
  }
  if (props.item.kind === 'sticky') void nextTick(growSticky)
  if (props.item.kind === 'todo') void nextTick(growTodo)
  if (document.fonts?.ready) {
    void document.fonts.ready.then(() => {
      if (props.item.kind === 'sticky') growSticky()
      if (props.item.kind === 'todo') growTodo()
    })
  }
})

watch(
  () => props.item.text,
  () => {
    if (!editing.value) void nextTick(growSticky)
  },
)

watch(
  () => props.selected,
  (selected) => {
    if (selected && props.item.kind === 'sticky' && !props.item.text) {
      void nextTick(() => textarea.value?.focus({ preventScroll: true }))
    }
  },
)
</script>

<template>
  <article
    ref="card"
    class="wb-card"
    :class="[
      `is-${item.kind}`,
      tintClass,
      { 'is-selected': selected, 'is-dragging': dragging, 'is-resizing': resizing },
    ]"
    :style="style"
    @pointerdown.capture="onCardPointerDownCapture"
    @pointerdown.stop="onCardPointerDown"
    @pointermove.stop="moveDrag"
    @pointerup.stop="endDrag"
    @pointercancel.stop="endDrag"
  >
    <header class="wb-card-grip">
      <div class="wb-card-grip-main">
        <span class="wb-card-kind">{{ kindLabel }}</span>
        <button
          v-if="groupCount"
          type="button"
          class="wb-group-badge"
          :class="{ 'is-open': groupOpen }"
          :aria-label="`${groupCount} 张归属，点击${groupOpen ? '收起' : '查看'}`"
          :title="`${groupCount} 张归属图 · 点击${groupOpen ? '收起' : '查看'}`"
          @pointerdown.stop
          @click.stop="emit('toggleGroup')"
        >
          <Layers :size="11" />
          <span>{{ groupCount }}</span>
        </button>
      </div>
      <div class="wb-card-tools">
        <button
          v-if="item.kind === 'link'"
          type="button"
          class="wb-card-tool"
          aria-label="打开链接"
          @pointerdown.stop
          @click.stop="emit('openLink')"
        >
          <ArrowUpRight :size="12" />
        </button>
        <MapPanelLauncher
          v-if="['sticky', 'link', 'todo'].includes(item.kind) && (item.text || item.title || item.url)"
          :text="[item.title, item.text, item.url].filter(Boolean).join(' ')"
          require-year
          compact
          label="地图"
          title="按卡片文字里的年代/地点打开地图"
          hide-title
          class="wb-card-tool"
        />
        <button
          v-if="item.kind === 'sticky'"
          type="button"
          class="wb-card-tool"
          aria-label="换颜色"
          @pointerdown.stop
          @click.stop="emit('cycleColor')"
        >
          <Palette :size="12" />
        </button>
        <button
          type="button"
          class="wb-card-tool"
          aria-label="删除"
          @pointerdown.stop
          @click.stop="emit('remove')"
        >
          <X :size="12" />
        </button>
      </div>
    </header>

    <div v-if="item.kind === 'sticky'" class="wb-sticky-body">
      <textarea
        v-if="editing || !item.text"
        ref="textarea"
        class="wb-sticky-text"
        :value="item.text"
        placeholder="写点什么…"
        spellcheck="false"
        @pointerdown.stop="stop"
        @input="onText"
        @blur="finishEdit"
      />
      <div
        v-else
        ref="stickyView"
        class="wb-sticky-view"
        @click.stop="onStickyClick"
        @dblclick.stop="onStickyDoubleClick"
        v-html="stickyHtml"
      />
    </div>

    <div v-else-if="item.kind === 'todo'" class="wb-todo-body">
      <label class="wb-check" @pointerdown.stop>
        <input type="checkbox" :checked="item.checked" @change="onChecked" />
        <span class="wb-check-mark"><Check :size="11" /></span>
      </label>
      <textarea
        ref="todoInput"
        class="wb-todo-text"
        :class="{ 'is-checked': item.checked }"
        :value="item.text"
        rows="2"
        placeholder="要做的事…"
        @pointerdown.stop="stop"
        @input="onText"
        @blur="emit('commit')"
      />
    </div>

    <div v-else-if="item.kind === 'link'" class="wb-link-body">
      <div class="wb-link-domain">{{ domain || '链接' }}</div>
      <input
        class="wb-link-title"
        :value="item.title"
        placeholder="链接标题"
        @pointerdown.stop="stop"
        @input="onTitle"
        @blur="emit('commit')"
      />
      <p class="wb-link-desc">
        {{ item.text || (linkLoading ? '正在读取链接…' : '没有摘要') }}
      </p>
      <button type="button" class="wb-open-link" @pointerdown.stop @click.stop="emit('openLink')">
        打开链接 <ArrowUpRight :size="12" />
      </button>
    </div>

    <div v-else-if="item.kind === 'image'" class="wb-image-body">
      <div class="wb-image-frame">
        <img v-if="assetUrl" :src="assetUrl" alt="" draggable="false" />
        <div v-else class="wb-image-placeholder">图片同步中…</div>
      </div>
    </div>

    <div v-else class="wb-agent-body">
      <div class="wb-agent-status" :class="`is-${agentStatus}`">
        <span class="wb-agent-dot" />
        <b>{{ agentLabel }}</b>
        <span class="wb-agent-progress">{{ agentProgress }}%</span>
      </div>
      <p class="wb-agent-step">
        {{ agentState?.currentStep || item.text || '正在准备研究…' }}
      </p>
      <div v-if="item.jobId" class="wb-agent-actions">
        <button
          v-if="agentStatus === 'done' && (agentState?.noteId || item.noteId)"
          type="button"
          class="wb-note-btn"
          @pointerdown.stop
          @click.stop="emit('openNote')"
        >
          打开笔记 <ArrowUpRight :size="12" />
        </button>
        <MapPanelLauncher
          v-if="agentState?.noteId || item.noteId"
          :note-id="agentState?.noteId || item.noteId"
          historical-only
          compact
          label="地图"
          title="按这篇研究笔记保存的年代/地点打开地图"
          hide-title
          class="wb-note-btn is-quiet"
        />
        <button
          type="button"
          class="wb-note-btn is-quiet"
          @pointerdown.stop
          @click.stop="emit('openResearch')"
        >
          {{ agentStatus === 'done' ? '研究过程' : '查看进度' }}
        </button>
      </div>
      <p v-else-if="agentState?.error" class="wb-agent-error">{{ agentState.error }}</p>
    </div>

    <span
      class="wb-resize"
      @pointerdown.stop="startResize"
      @pointermove.stop="moveResize"
      @pointerup.stop="endResize"
      @pointercancel.stop="endResize"
    />
  </article>
</template>
