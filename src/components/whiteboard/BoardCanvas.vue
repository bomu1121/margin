<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from 'vue'

import BoardCard from './BoardCard.vue'
import type { AgentState } from '../../stores/whiteboard'
import type { WhiteboardItem } from '../../lib/api'
import { board, saveView, settleView, view } from '../../stores/whiteboard'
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
const panning = ref(false)
const dpr = ref(readDevicePixelRatio())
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

const worldStyle = computed(() => ({
  zoom: `${view.scale}`,
}))

const gridStyle = computed(() => ({
  backgroundSize: `${28 * view.scale}px ${28 * view.scale}px`,
  backgroundPosition: `${snapToDevicePixel(view.x, dpr.value)}px ${snapToDevicePixel(view.y, dpr.value)}px`,
}))

function isCard(target: EventTarget | null): boolean {
  return !!((target as HTMLElement | null)?.closest('.wb-card'))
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
  if (event.button !== 0 || isCard(event.target)) return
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
  if (isCard(event.target)) return
  commitWheel()
  const element = canvas.value
  if (!element) return
  const rect = element.getBoundingClientRect()
  const x = (event.clientX - rect.left - view.x) / view.scale
  const y = (event.clientY - rect.top - view.y) / view.scale
  emit('createSticky', x - 135, y - 95)
}

onMounted(() => {
  window.addEventListener('resize', syncDpr)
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
      <div class="wb-stage-world" :style="worldStyle">
        <BoardCard
          v-for="item in props.items"
          :key="item.id"
          :item="item"
          :selected="props.selectedIds.includes(item.id)"
          :scale="view.scale"
          :asset-url="props.assetUrls[item.assetPath] || ''"
          :agent-state="props.agentStates[item.jobId]"
          :link-loading="props.linkLoading[item.id]"
          @select="(additive) => emit('select', item.id, additive)"
          @patch="(values) => emit('patch', item, values)"
          @commit="emit('commit', item)"
          @remove="emit('remove', item)"
          @open-link="(url) => emit('openLink', item, url)"
          @open-note="emit('openNote', item)"
          @open-research="emit('openResearch', item)"
          @cycle-color="emit('cycleColor', item)"
        />
      </div>
    </div>
  </div>
</template>
