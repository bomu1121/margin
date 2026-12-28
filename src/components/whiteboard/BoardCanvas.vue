<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, ref, watch, type CSSProperties } from 'vue'
import {
  ArrowUpRight,
  ChevronLeft,
  ChevronRight,
  Layers,
  Unlink,
  X,
} from 'lucide-vue-next'

import BoardCard from './BoardCard.vue'
import type { AgentState } from '../../stores/whiteboard'
import type { WhiteboardItem } from '../../lib/api'
import {
  board,
  closeGroup,
  detachChild,
  expandedGroupId,
  saveView,
  settleView,
  toggleGroup,
  ungroup,
  view,
} from '../../stores/whiteboard'
import { resolveWhiteboardGroups } from '../../lib/whiteboardGroup'
import {
  nextWheelScale,
  readDevicePixelRatio,
  snapToDevicePixel,
  zoomViewAt,
  type ViewAnchor,
} from '../../lib/whiteboardView'

const props = defineProps<{
  items: WhiteboardItem[]
  selectedIds: string[]
  assetUrls: Record<string, string>
  agentStates: Record<string, AgentState>
  linkLoading: Record<string, boolean>
}>()

const emit = defineEmits<{
  select: [id: string, additive: boolean]
  clearSelection: []
  createSticky: [x: number, y: number]
  patch: [item: WhiteboardItem, values: Partial<WhiteboardItem>]
  commit: [item: WhiteboardItem]
  remove: [item: WhiteboardItem]
  openLink: [item: WhiteboardItem, url?: string]
  openNote: [item: WhiteboardItem]
  openResearch: [item: WhiteboardItem]
  cycleColor: [item: WhiteboardItem]
}>()

const canvas = ref<HTMLElement | null>(null)
const tray = ref<HTMLElement | null>(null)
const panning = ref(false)
const dpr = ref(readDevicePixelRatio())
const previewId = ref('')
const trayPlaced = ref(false)
const trayPos = ref({ left: '0px', top: '0px' })
let startX = 0
let startY = 0
let originX = 0
let originY = 0
let moved = false
let wheelTimer = 0
let wheelAnchor: ViewAnchor | null = null

const stageStyle = computed(() => ({
  left: `${snapToDevicePixel(view.x, dpr.value)}px`,
  top: `${snapToDevicePixel(view.y, dpr.value)}px`,
}))

const gridStyle = computed(() => ({
  backgroundSize: `${28 * view.scale}px ${28 * view.scale}px`,
  backgroundPosition: `${snapToDevicePixel(view.x, dpr.value)}px ${snapToDevicePixel(view.y, dpr.value)}px`,
}))

const groupLayout = computed(() => resolveWhiteboardGroups(props.items))
const visibleItems = computed(() => groupLayout.value.visible)
const openGroupParent = computed(
  () => props.items.find((item) => item.id === expandedGroupId.value) || null,
)
const openGroupChildren = computed(() => {
  const id = expandedGroupId.value
  return id ? groupLayout.value.childrenByParent.get(id) || [] : []
})
const previewIndex = computed(() =>
  openGroupChildren.value.findIndex((item) => item.id === previewId.value),
)
const previewItem = computed(() =>
  previewIndex.value >= 0 ? openGroupChildren.value[previewIndex.value] : null,
)
const trayStyle = computed<CSSProperties>(() => ({
  left: trayPos.value.left,
  top: trayPos.value.top,
  visibility: trayPlaced.value ? 'visible' : 'hidden',
}))

function isUiTarget(target: EventTarget | null): boolean {
  return !!(
    (target as HTMLElement | null)?.closest(
      '.wb-card, .wb-group-tray, .wb-group-preview',
    )
  )
}

function assetFor(item: WhiteboardItem): string {
  return item.assetPath ? props.assetUrls[item.assetPath] || '' : ''
}

function kindLabel(kind: WhiteboardItem['kind']): string {
  switch (kind) {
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
}

function childLabel(item: WhiteboardItem): string {
  const title = item.title.trim()
  if (title) return title
  const text = item.text.trim()
  if (text) return text.split(/\r?\n/)[0]
  if (item.url.trim()) return item.url.trim()
  return kindLabel(item.kind)
}

function openPreview(item: WhiteboardItem): void {
  previewId.value = item.id
}

function closePreview(): void {
  previewId.value = ''
}

function stepPreview(delta: number): void {
  const list = openGroupChildren.value
  if (!list.length) return
  const index = previewIndex.value < 0 ? 0 : previewIndex.value
  previewId.value = list[(index + delta + list.length) % list.length].id
}

function positionTray(): void {
  const id = expandedGroupId.value
  const canvasElement = canvas.value
  const trayElement = tray.value
  if (!id || !canvasElement || !trayElement) return
  const card = canvasElement.querySelector<HTMLElement>(
    `.wb-card[data-wb-id="${CSS.escape(id)}"]`,
  )
  if (!card) return
  const canvasRect = canvasElement.getBoundingClientRect()
  const cardRect = card.getBoundingClientRect()
  const trayWidth = trayElement.offsetWidth
  const trayHeight = trayElement.offsetHeight
  const margin = 10
  const rightSpace = canvasRect.right - cardRect.right
  const leftSpace = cardRect.left - canvasRect.left
  let left: number
  let top = cardRect.top - canvasRect.top
  if (rightSpace >= trayWidth + margin + 6) {
    left = cardRect.right - canvasRect.left + margin
  } else if (leftSpace >= trayWidth + margin + 6) {
    left = cardRect.left - canvasRect.left - trayWidth - margin
  } else {
    left = cardRect.left - canvasRect.left
    top = cardRect.bottom - canvasRect.top + margin
    const above = cardRect.top - canvasRect.top - trayHeight - margin
    if (top + trayHeight > canvasRect.height - margin && above >= margin) top = above
  }
  left = Math.max(margin, Math.min(left, Math.max(margin, canvasRect.width - trayWidth - margin)))
  top = Math.max(margin, Math.min(top, Math.max(margin, canvasRect.height - trayHeight - margin)))
  trayPos.value = { left: `${Math.round(left)}px`, top: `${Math.round(top)}px` }
}

function applyViewport(next: { x: number; y: number; scale: number }): void {
  view.x = next.x
  view.y = next.y
  view.scale = next.scale
}

function commitWheel(): void {
  if (!wheelTimer) return
  window.clearTimeout(wheelTimer)
  wheelTimer = 0
  const anchor = wheelAnchor || undefined
  wheelAnchor = null
  settleView(anchor)
  saveView()
}

function syncDpr(): void {
  dpr.value = readDevicePixelRatio()
}

function onPointerDownCapture(event: PointerEvent): void {
  if (event.button === 0) commitWheel()
}

function onPointerDown(event: PointerEvent): void {
  if (event.button !== 0 || isUiTarget(event.target)) return
  if (previewItem.value) closePreview()
  if (expandedGroupId.value) closeGroup()
  panning.value = true
  moved = false
  startX = event.clientX
  startY = event.clientY
  originX = snapToDevicePixel(view.x, dpr.value)
  originY = snapToDevicePixel(view.y, dpr.value)
  canvas.value?.setPointerCapture(event.pointerId)
}

function onPointerMove(event: PointerEvent): void {
  if (!panning.value) return
  const dx = event.clientX - startX
  const dy = event.clientY - startY
  if (Math.abs(dx) + Math.abs(dy) > 3) moved = true
  view.x = snapToDevicePixel(originX + dx, dpr.value)
  view.y = snapToDevicePixel(originY + dy, dpr.value)
}

function onPointerUp(event: PointerEvent): void {
  if (!panning.value) return
  panning.value = false
  try {
    canvas.value?.releasePointerCapture(event.pointerId)
  } catch {
    // Pointer capture can already be gone.
  }
  if (!moved) emit('clearSelection')
  settleView()
  saveView()
}

function onWheel(event: WheelEvent): void {
  const element = canvas.value
  if (!element) return
  if (!Number.isFinite(event.deltaY) || event.deltaY === 0) return
  const rect = element.getBoundingClientRect()
  const px = event.clientX - rect.left
  const py = event.clientY - rect.top
  const nextScale = nextWheelScale(view.scale, event.deltaY)
  applyViewport(zoomViewAt(view, px, py, nextScale))
  wheelAnchor = { px, py }
  window.clearTimeout(wheelTimer)
  wheelTimer = window.setTimeout(commitWheel, 160)
}

function onDoubleClick(event: MouseEvent): void {
  if (isUiTarget(event.target)) return
  commitWheel()
  const element = canvas.value
  if (!element) return
  const rect = element.getBoundingClientRect()
  const x = (event.clientX - rect.left - view.x) / view.scale
  const y = (event.clientY - rect.top - view.y) / view.scale
  emit('createSticky', x - 135, y - 95)
}

function onWindowKeydown(event: KeyboardEvent): void {
  if (previewItem.value) {
    if (event.key === 'Escape') {
      event.preventDefault()
      event.stopPropagation()
      closePreview()
      return
    }
    if (event.key === 'ArrowLeft') {
      event.preventDefault()
      event.stopPropagation()
      stepPreview(-1)
      return
    }
    if (event.key === 'ArrowRight') {
      event.preventDefault()
      event.stopPropagation()
      stepPreview(1)
    }
    return
  }
  if (expandedGroupId.value && event.key === 'Escape') {
    event.preventDefault()
    event.stopPropagation()
    closeGroup()
  }
}

watch(
  () => [expandedGroupId.value, openGroupChildren.value.length] as const,
  async ([id, count]) => {
    previewId.value = ''
    trayPlaced.value = false
    if (!id) return
    if (!count) {
      closeGroup()
      return
    }
    await nextTick()
    positionTray()
    trayPlaced.value = true
  },
)

watch(
  () => {
    if (!expandedGroupId.value) return ''
    const parent = openGroupParent.value
    return [
      view.x,
      view.y,
      view.scale,
      dpr.value,
      parent?.x,
      parent?.y,
      parent?.w,
      parent?.h,
      openGroupChildren.value.length,
    ].join('|')
  },
  async () => {
    if (!expandedGroupId.value) return
    await nextTick()
    positionTray()
  },
)

onMounted(() => {
  window.addEventListener('resize', syncDpr)
  window.addEventListener('keydown', onWindowKeydown, true)
})

watch(
  () => board.value?.id,
  () => {
    window.clearTimeout(wheelTimer)
    wheelTimer = 0
    wheelAnchor = null
  },
  { flush: 'sync' },
)

onUnmounted(() => {
  window.removeEventListener('resize', syncDpr)
  window.removeEventListener('keydown', onWindowKeydown, true)
  window.clearTimeout(wheelTimer)
})
</script>

<template>
  <div
    ref="canvas"
    class="wb-canvas"
    :class="{ 'is-panning': panning }"
    :style="gridStyle"
    @pointerdown.capture="onPointerDownCapture"
    @pointerdown="onPointerDown"
    @pointermove="onPointerMove"
    @pointerup="onPointerUp"
    @pointercancel="onPointerUp"
    @wheel.prevent="onWheel"
    @dblclick="onDoubleClick"
  >
    <div class="wb-stage" :style="stageStyle">
      <div class="wb-stage-world">
        <BoardCard
          v-for="item in visibleItems"
          :key="item.id"
          :item="item"
          :data-wb-id="item.id"
          :selected="props.selectedIds.includes(item.id)"
          :scale="view.scale"
          :asset-url="props.assetUrls[item.assetPath] || ''"
          :agent-state="props.agentStates[item.jobId]"
          :link-loading="props.linkLoading[item.id]"
          :group-count="groupLayout.childrenByParent.get(item.id)?.length || 0"
          :group-open="expandedGroupId === item.id"
          @select="(additive) => emit('select', item.id, additive)"
          @patch="(values) => emit('patch', item, values)"
          @commit="emit('commit', item)"
          @remove="emit('remove', item)"
          @open-link="(url) => emit('openLink', item, url)"
          @open-note="emit('openNote', item)"
          @open-research="emit('openResearch', item)"
          @cycle-color="emit('cycleColor', item)"
          @toggle-group="toggleGroup(item.id)"
        />
      </div>
    </div>

    <aside
      v-if="expandedGroupId && openGroupChildren.length"
      ref="tray"
      class="wb-group-tray"
      :class="{ 'is-placed': trayPlaced }"
      :style="trayStyle"
      role="dialog"
      aria-label="归属图"
      @pointerdown.stop
      @wheel.stop
    >
      <header class="wb-group-tray-head">
        <div class="wb-group-tray-title">
          <Layers :size="13" />
          <b>归属</b>
          <span>{{ openGroupChildren.length }}</span>
        </div>
        <div class="wb-group-tray-actions">
          <button
            type="button"
            class="wb-group-tray-btn"
            title="取消归属，全部放回白板"
            aria-label="取消归属"
            @click="ungroup(expandedGroupId)"
          >
            <Unlink :size="13" />
          </button>
          <button
            type="button"
            class="wb-group-tray-btn"
            title="收起"
            aria-label="收起归属图"
            @click="closeGroup"
          >
            <X :size="13" />
          </button>
        </div>
      </header>
      <div class="wb-group-grid">
        <div v-for="child in openGroupChildren" :key="child.id" class="wb-group-item">
          <button
            type="button"
            class="wb-group-open"
            :title="childLabel(child)"
            @click="openPreview(child)"
          >
            <span class="wb-group-thumb">
              <img
                v-if="child.kind === 'image' && assetFor(child)"
                :src="assetFor(child)"
                alt=""
                draggable="false"
              />
              <span v-else-if="child.kind === 'image'" class="wb-group-thumb-kind">图</span>
              <span v-else class="wb-group-thumb-kind">{{ kindLabel(child.kind) }}</span>
            </span>
            <span class="wb-group-caption">{{ childLabel(child) }}</span>
          </button>
          <button
            type="button"
            class="wb-group-unlink"
            title="移出归属"
            aria-label="移出归属"
            @click="detachChild(child.id)"
          >
            <X :size="11" />
          </button>
        </div>
      </div>
    </aside>

    <div
      v-if="previewItem"
      class="wb-group-preview"
      @pointerdown.self="closePreview"
      @wheel.stop
    >
      <section
        class="wb-group-preview-panel"
        role="dialog"
        aria-modal="true"
        :aria-label="childLabel(previewItem)"
      >
        <header class="wb-group-preview-head">
          <div class="wb-group-preview-title">
            <span>{{ kindLabel(previewItem.kind) }}</span>
            <em>{{ previewIndex + 1 }} / {{ openGroupChildren.length }}</em>
          </div>
          <div class="wb-group-tray-actions">
            <button
              v-if="previewItem.url"
              type="button"
              class="wb-group-tray-btn"
              title="打开链接"
              aria-label="打开链接"
              @click="emit('openLink', previewItem, previewItem.url)"
            >
              <ArrowUpRight :size="13" />
            </button>
            <button
              type="button"
              class="wb-group-tray-btn"
              title="移出归属"
              aria-label="移出归属"
              @click="detachChild(previewItem.id)"
            >
              <Unlink :size="13" />
            </button>
            <button
              type="button"
              class="wb-group-tray-btn"
              title="关闭"
              aria-label="关闭预览"
              @click="closePreview"
            >
              <X :size="13" />
            </button>
          </div>
        </header>
        <div class="wb-group-preview-body">
          <img
            v-if="previewItem.kind === 'image' && assetFor(previewItem)"
            :src="assetFor(previewItem)"
            alt=""
            draggable="false"
          />
          <div v-else-if="previewItem.kind === 'image'" class="wb-group-preview-loading">
            图片同步中…
          </div>
          <div v-else class="wb-group-preview-text">
            <h3 v-if="previewItem.title">{{ previewItem.title }}</h3>
            <p v-if="previewItem.text">{{ previewItem.text }}</p>
            <p v-if="previewItem.url" class="wb-group-preview-url">{{ previewItem.url }}</p>
          </div>
        </div>
        <footer v-if="openGroupChildren.length > 1" class="wb-group-preview-foot">
          <button type="button" title="上一张" aria-label="上一张" @click="stepPreview(-1)">
            <ChevronLeft :size="15" />
          </button>
          <span>{{ previewIndex + 1 }} / {{ openGroupChildren.length }}</span>
          <button type="button" title="下一张" aria-label="下一张" @click="stepPreview(1)">
            <ChevronRight :size="15" />
          </button>
        </footer>
      </section>
    </div>
  </div>
</template>
