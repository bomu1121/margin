<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, type Component } from 'vue'
import { Boxes, CheckCircle2, Cpu, GitBranch, Pause, PenLine, Play, RotateCcw, ScanText, XCircle } from 'lucide-vue-next'
import {
  LAYERS,
  LOOP,
  MODES,
  STAGE,
  TOWER,
  boxFaces,
  boxTop,
  floorGrid,
  insetPolygon,
  layerZ,
  loopBandPath,
  loopHub,
  loopPath,
  loopPoint,
  loopTicks,
  pointsAttr,
  project,
  type LayerKey,
  type LayerPart,
  type Mode,
  type PartStatus,
  type View,
} from './engine-scene'
import './engine-architecture.css'
import ProductionArchitectureReader from './ProductionArchitectureReader.vue'

const displayMode = ref<'overview' | 'reader'>('overview')
const mode = ref<Mode>('ai')
const selectedLayer = ref<LayerKey>('context')
const view = ref<View>({ yaw: -34, pitch: 30 })
const playing = ref(true)
const tokenAngle = ref(300)
const dragging = ref(false)
const didDrag = ref(false)
const hoveredPart = ref<{ layer: LayerKey; index: number } | null>(null)

const MODE_THEME: Record<Mode, { accent: string; soft: string; line: string }> = {
  zcode: { accent: 'var(--ink-3)', soft: 'var(--rail)', line: 'var(--line-2)' },
  ai: { accent: 'var(--blue)', soft: 'var(--blue-soft)', line: 'var(--blue-line)' },
  tech: { accent: 'var(--gold)', soft: 'var(--gold-soft)', line: 'var(--gold-line)' },
}

const MODE_TAGLINE: Record<Mode, string> = {
  zcode: '短提示 · 全工具 · 多回合',
  ai: '素材直入 · 配方进 user',
  tech: '有画面先看 · 文本源只做术语',
}

const SLOT_COUNTS: Record<LayerKey, number> = LAYERS.reduce((counts, layer) => {
  counts[layer.key] = Math.max(...Object.values(MODES).map((mode) => mode.parts[layer.key].length))
  return counts
}, {} as Record<LayerKey, number>)

const modeOptions: Array<{ key: Mode; icon: Component }> = [
  { key: 'zcode', icon: Boxes },
  { key: 'ai', icon: PenLine },
  { key: 'tech', icon: ScanText },
]

const LEDGER_GROUPS: Array<{ key: 'keep' | 'change' | 'skip'; title: string; icon: Component; items: string[] }> = [
  { key: 'keep', title: '继承的原理', icon: CheckCircle2, items: ['短系统提示', '原生 tool calling', '多回合 / 无 finish', '模型不调工具即结束', '写文件产出 note.md'] },
  { key: 'change', title: '底座改造', icon: GitBranch, items: ['Electron / Node → Rust 进程内', '全工具 → 6 个本地工具', '上下文收窄到 workspace', '产物：Outbox / 成本 / 断点'] },
  { key: 'skip', title: '没抄', icon: XCircle, items: ['110KB 主会话提示', '聊天层 / 后续对话', 'AGENTS.md / skills 注入'] },
]

const active = computed(() => MODES[mode.value])
const changed = computed(() => new Set(active.value.changed))
const themeVars = computed<Record<string, string>>(() => ({
  '--accent': MODE_THEME[mode.value].accent,
  '--accent-soft': MODE_THEME[mode.value].soft,
  '--accent-line': MODE_THEME[mode.value].line,
}))

const isChanged = (key: LayerKey): boolean => changed.value.has(key)
const tagFor = (key: LayerKey): string => (mode.value === 'zcode' ? '参照' : isChanged(key) ? '改动' : '继承')
const tagClassFor = (key: LayerKey): string => (isChanged(key) ? 'is-changed' : mode.value === 'zcode' ? 'is-ref' : 'is-inherit')

const PART_MARK: Record<PartStatus, string> = { keep: '=', add: '+', change: '~', remove: '−', ref: '·' }
const PART_NAME: Record<PartStatus, string> = { keep: '继承', add: '新增', change: '替换', remove: '移除', ref: '参照' }
const partMark = (status: PartStatus): string => PART_MARK[status]
const partName = (status: PartStatus): string => PART_NAME[status]
const partClass = (status: PartStatus): string => `is-${status}`

interface ModuleView {
  index: number
  empty: boolean
  status?: PartStatus
  label?: string
}

const moduleClass = (module: ModuleView): string => (module.empty || !module.status ? 'is-empty' : partClass(module.status))
const moduleTitle = (module: ModuleView): string =>
  module.empty || !module.status || !module.label ? '' : `${partMark(module.status)} ${partName(module.status)} · ${module.label}`

function enterModule(layer: LayerKey, module: ModuleView): void {
  if (module.empty) return
  hoveredPart.value = { layer, index: module.index }
}

function leaveModule(module: ModuleView): void {
  if (module.empty) return
  hoveredPart.value = null
}

function countParts(key: Mode) {
  const parts = LAYERS.flatMap((layer) => MODES[key].parts[layer.key])
  return {
    add: parts.filter((part) => part.status === 'add').length,
    change: parts.filter((part) => part.status === 'change').length,
    remove: parts.filter((part) => part.status === 'remove').length,
    keep: parts.filter((part) => part.status === 'keep').length,
    ref: parts.filter((part) => part.status === 'ref').length,
    total: parts.length,
  }
}

const activeStats = computed(() => countParts(mode.value))
const statSummary = computed(() => {
  const stats = activeStats.value
  const parts = [`${active.value.changed.length} 层`]
  if (stats.add) parts.push(`+${stats.add}`)
  if (stats.remove) parts.push(`−${stats.remove}`)
  if (stats.change) parts.push(`~${stats.change}`)
  return parts.join(' · ')
})
const baselineLabel = computed(() => (mode.value === 'zcode' ? 'ZCode CLI general-purpose' : '共享底座 · ZCode 原理 + Rust 落地'))

function isPartHot(layer: LayerKey, index: number): boolean {
  return hoveredPart.value?.layer === layer && hoveredPart.value.index === index
}

const floorShadow = computed(() => boxTop(18, 24, 0, TOWER.baseW + 34, TOWER.baseD + 34, view.value))

const base = computed(() => {
  const faces = boxFaces(0, 0, TOWER.baseZ, TOWER.baseW, TOWER.baseD, TOWER.baseT, view.value)
  const boltZ = TOWER.baseZ + TOWER.baseT / 2 + 0.5
  return {
    faces,
    rim: insetPolygon(faces.top, 0.972),
    seam: [faces.top[0], faces.top[1]],
    bolts: [
      [-1, -1],
      [1, -1],
      [1, 1],
      [-1, 1],
    ].map(([sx, sy]) => project({ x: sx * (TOWER.baseW / 2 - 20), y: sy * (TOWER.baseD / 2 - 18), z: boltZ }, view.value)),
  }
})

const slabs = computed(() => LAYERS.map((layer, index) => {
  const z = layerZ(index)
  const faces = boxFaces(0, 0, z, TOWER.w, TOWER.d, TOWER.t, view.value)
  const parts: LayerPart[] = active.value.parts[layer.key]
  const slotCount = SLOT_COUNTS[layer.key]
  const moduleGap = 5
  const moduleSpan = TOWER.w - 58
  const moduleW = (moduleSpan - moduleGap * (slotCount - 1)) / slotCount
  const moduleY = -TOWER.d / 2 - 14
  const moduleZ = z + 1
  const modules = Array.from({ length: slotCount }, (_, partIndex) => {
    const cx = -moduleSpan / 2 + moduleW / 2 + partIndex * (moduleW + moduleGap)
    const moduleFaces = boxFaces(cx, moduleY, moduleZ, moduleW, 20, 14, view.value)
    const part = parts[partIndex]
    if (!part) {
      return {
        index: partIndex,
        empty: true,
        faces: moduleFaces,
        edge: [moduleFaces.front[2], moduleFaces.front[3]],
      }
    }
    return {
      ...part,
      index: partIndex,
      empty: false,
      faces: moduleFaces,
      edge: [moduleFaces.front[2], moduleFaces.front[3]],
    }
  })
  return {
    ...layer,
    index,
    z,
    parts,
    modules,
    faces,
    rim: insetPolygon(faces.top, 0.94),
    shadow: index < LAYERS.length - 1 ? boxTop(14, 9, z + TOWER.t / 2 + 0.8, TOWER.w - 14, TOWER.d - 14, view.value) : null,
    screws: [
      project({ x: -TOWER.w / 2 + 22, y: -TOWER.d / 2 + 18, z: z + TOWER.t / 2 + 0.6 }, view.value),
      project({ x: TOWER.w / 2 - 22, y: -TOWER.d / 2 + 18, z: z + TOWER.t / 2 + 0.6 }, view.value),
    ],
    topEdge: [faces.front[2], faces.front[3]],
    bottomEdge: [faces.front[0], faces.front[1]],
    changeEdge: [faces.top[0], faces.top[1]],
  }
}))

const TOP_Z = layerZ(LAYERS.length - 1) + TOWER.t / 2
const postSpecs = [
  { key: 'back-left', x: -TOWER.w / 2 - 9, y: TOWER.d / 2 + 9, front: false },
  { key: 'back-right', x: TOWER.w / 2 + 9, y: TOWER.d / 2 + 9, front: false },
  { key: 'front-left', x: -TOWER.w / 2 - 9, y: -TOWER.d / 2 - 9, front: true },
  { key: 'front-right', x: TOWER.w / 2 + 9, y: -TOWER.d / 2 - 9, front: true },
]

const posts = computed(() => postSpecs.map((spec) => ({
  ...spec,
  bottom: project({ x: spec.x, y: spec.y, z: 0 }, view.value),
  top: project({ x: spec.x, y: spec.y, z: TOP_Z + 5 }, view.value),
  bolts: LAYERS.map((_, index) => project({ x: spec.x, y: spec.y, z: layerZ(index) }, view.value)),
})))
const backPosts = computed(() => posts.value.filter((post) => !post.front))

const grid = computed(() => floorGrid(view.value))

const loop = computed(() => {
  const center = loopHub(view.value)
  const stations = [
    { deg: -90, name: '模型调用', layer: 'prompt' as LayerKey },
    { deg: 0, name: 'tool_calls', layer: 'tools' as LayerKey },
    { deg: 90, name: '工具执行', layer: 'tools' as LayerKey },
    { deg: 180, name: '观察结果', layer: 'context' as LayerKey },
  ].map((station) => {
    const point = loopPoint(station.deg, view.value)
    const dx = point.x - center.x
    const dy = point.y - center.y
    const length = Math.hypot(dx, dy) || 1
    const labelX = point.x + (dx / length) * 42
    const labelY = point.y + (dy / length) * 34
    const textWidth = [...station.name].reduce((sum, char) => sum + (/[\u4e00-\u9fa5]/.test(char) ? 10 : 6), 0)
    const labelW = textWidth + 30
    const clampedX = Math.max(labelW / 2 + 22, Math.min(STAGE.w - labelW / 2 - 22, labelX))
    return {
      ...station,
      point,
      label: { x: clampedX, y: labelY, w: labelW, h: 18 },
    }
  })
  const hubRx = 52
  const hubRy = 20
  const hubLift = 10
  return {
    band: loopBandPath(view.value),
    flow: loopPath(view.value),
    ticks: loopTicks(view.value),
    center,
    standBase: project({ x: LOOP.cx, y: LOOP.cy, z: 0 }, view.value),
    captionStyle: { left: `${(center.x / STAGE.w) * 100}%`, top: `${((center.y + 56) / STAGE.h) * 100}%` },
    hub: {
      top: { cx: center.x, cy: center.y - hubLift },
      bottom: { cx: center.x, cy: center.y + hubLift },
      rx: hubRx,
      ry: hubRy,
      side: `M ${center.x - hubRx} ${center.y - hubLift} L ${center.x - hubRx} ${center.y + hubLift} A ${hubRx} ${hubRy} 0 0 0 ${center.x + hubRx} ${center.y + hubLift} L ${center.x + hubRx} ${center.y - hubLift}`,
    },
    arrows: [45, 135, 225, 315].map((deg) => {
      const point = loopPoint(deg, view.value)
      const before = loopPoint(deg - 4, view.value)
      const after = loopPoint(deg + 4, view.value)
      const length = Math.hypot(after.x - before.x, after.y - before.y) || 1
      const ux = (after.x - before.x) / length
      const uy = (after.y - before.y) / length
      const nx = -uy
      const ny = ux
      const tip = { x: point.x + ux * 8, y: point.y + uy * 8 }
      const back1 = { x: point.x - ux * 4 + nx * 4, y: point.y - uy * 4 + ny * 4 }
      const back2 = { x: point.x - ux * 4 - nx * 4, y: point.y - uy * 4 - ny * 4 }
      return `M ${tip.x.toFixed(1)} ${tip.y.toFixed(1)} L ${back1.x.toFixed(1)} ${back1.y.toFixed(1)} L ${back2.x.toFixed(1)} ${back2.y.toFixed(1)} Z`
    }),
    stations,
  }
})

const token = computed(() => loopPoint(tokenAngle.value, view.value, LOOP.r, LOOP.z + 2))
const tokenTrail = computed(() => loopPoint(tokenAngle.value - 18, view.value, LOOP.r, LOOP.z + 2))

const gate = computed(() => project({ x: -TOWER.w / 2, y: -TOWER.d / 2, z: layerZ(3) + 8 }, view.value))
const gateLabel = computed(() => ({ zcode: '任务 + workspace', ai: 'material.md', tech: '转写 + OCR + 术语' }[mode.value]))
const gateTitle = computed(() => (mode.value === 'zcode' ? '任务入口' : 'agent_note 入口'))
const feedExitY = computed(() => ({ zcode: 244, ai: 250, tech: 232 }[mode.value]))

const feedLink = computed(() => {
  const target = gate.value
  const exitY = feedExitY.value
  return `M 340 ${exitY} C 392 ${exitY} 396 ${target.y.toFixed(1)} ${target.x.toFixed(1)} ${target.y.toFixed(1)}`
})

const loopLink = computed(() => {
  const right = loopPoint(0, view.value)
  const baseLeft = project({ x: -TOWER.baseW / 2, y: 0, z: TOWER.baseZ + TOWER.baseT / 2 }, view.value)
  return `M ${right.x.toFixed(1)} ${right.y.toFixed(1)} C ${(right.x + 30).toFixed(1)} ${right.y.toFixed(1)} ${(baseLeft.x - 26).toFixed(1)} ${baseLeft.y.toFixed(1)} ${baseLeft.x.toFixed(1)} ${baseLeft.y.toFixed(1)}`
})

function setMode(next: Mode) {
  mode.value = next
  selectedLayer.value = MODES[next].signature
  hoveredPart.value = null
}

function selectLayer(next: LayerKey) {
  if (didDrag.value) return
  selectedLayer.value = next
}

let dragStart: { x: number; y: number; yaw: number; pitch: number } | null = null
let downTarget: Element | null = null

function onPointerDown(event: PointerEvent) {
  if ((event.target as Element | null)?.closest('.feed-panel, .engine-rail, .loop-station-svg, .stage-tool')) return
  downTarget = event.target as Element | null
  dragStart = { x: event.clientX, y: event.clientY, yaw: view.value.yaw, pitch: view.value.pitch }
  dragging.value = true
  didDrag.value = false
  ;(event.currentTarget as Element | null)?.setPointerCapture(event.pointerId)
}

function onPointerMove(event: PointerEvent) {
  if (!dragStart) return
  const dx = event.clientX - dragStart.x
  const dy = event.clientY - dragStart.y
  if (Math.hypot(dx, dy) > 4) didDrag.value = true
  view.value = {
    yaw: Math.max(-60, Math.min(-8, dragStart.yaw + dx * 0.12)),
    pitch: Math.max(22, Math.min(38, dragStart.pitch - dy * 0.08)),
  }
}

function endDrag(event: PointerEvent) {
  if (!dragStart) return
  const wasDragging = didDrag.value
  dragStart = null
  dragging.value = false
  ;(event.currentTarget as Element | null)?.releasePointerCapture?.(event.pointerId)
  if (!wasDragging && downTarget?.closest('.slab')) {
    const next = downTarget.closest('.slab')?.getAttribute('data-layer') as LayerKey | null
    if (next) selectedLayer.value = next
  }
  downTarget = null
  window.setTimeout(() => { didDrag.value = false }, 0)
}

function resetView() {
  view.value = { yaw: -34, pitch: 30 }
}

let frame = 0
let last = 0
let reduced = false

function tick(time: number) {
  if (playing.value && !reduced && !document.hidden) {
    if (!last) last = time
    const delta = Math.min(64, time - last)
    last = time
    tokenAngle.value = (tokenAngle.value + delta * 0.045) % 360
  } else {
    last = 0
  }
  frame = requestAnimationFrame(tick)
}

onMounted(() => {
  reduced = window.matchMedia?.('(prefers-reduced-motion: reduce)').matches ?? false
  if (reduced) playing.value = false
  frame = requestAnimationFrame(tick)
})

onBeforeUnmount(() => cancelAnimationFrame(frame))
</script>

<template>
  <div class="architecture-shell">
    <header class="prod-page-head architecture-page-head">
      <div class="architecture-page-copy">
        <div class="prod-eyebrow">引擎 / 框架</div>
        <h1>Agent 框架</h1>
        <p>一套 Rust 底座和六层结构承载三种 Agent。切换模式时，运行时与循环保持不变，只替换进料、写作配方、上下文与产物。</p>
      </div>
      <div class="prod-page-actions architecture-page-actions">
        <div class="architecture-viewswitch" role="tablist" aria-label="选择框架展示方式">
          <button
            type="button"
            role="tab"
            :aria-selected="displayMode === 'overview'"
            :class="{ 'is-on': displayMode === 'overview' }"
            @click="displayMode = 'overview'"
          >三维总览</button>
          <button
            type="button"
            role="tab"
            :aria-selected="displayMode === 'reader'"
            :class="{ 'is-on': displayMode === 'reader' }"
            @click="displayMode = 'reader'"
          >结构阅读</button>
        </div>
      </div>
    </header>

    <ProductionArchitectureReader
      v-if="displayMode === 'reader'"
      :initial-mode="mode"
      @change="mode = $event"
    />

    <div v-else class="engine-page" :class="`is-${mode}`" :style="themeVars">
    <div class="mode-switch" role="tablist" aria-label="选择要对照的 Agent">
      <button
        v-for="item in modeOptions"
        :key="item.key"
        type="button"
        role="tab"
        :aria-selected="mode === item.key"
        :class="['mode-card', `is-${item.key}`, { 'is-on': mode === item.key, 'is-ref': item.key === 'zcode' }]"
        @click="setMode(item.key)"
      >
        <span class="mode-icon"><component :is="item.icon" :size="15" /></span>
        <span class="mode-copy">
          <b>{{ MODES[item.key].label }}</b>
          <small>{{ MODES[item.key].role }}</small>
          <em>{{ MODE_TAGLINE[item.key] }}</em>
        </span>
        <span class="mode-count">
          <b>{{ MODES[item.key].count }}</b>
          <small v-if="item.key === 'zcode'">仅参照</small>
          <span v-else class="mode-delta">
            <i v-if="countParts(item.key).add" class="is-add">+{{ countParts(item.key).add }}</i>
            <i v-if="countParts(item.key).remove" class="is-remove">−{{ countParts(item.key).remove }}</i>
            <i v-if="countParts(item.key).change" class="is-change">~{{ countParts(item.key).change }}</i>
          </span>
        </span>
      </button>
    </div>

    <div class="feed-mobile" :class="`is-${mode}`">
      <template v-if="mode === 'tech'">
        <div class="feed-head"><div><span>进入 Agent 前</span><b>画面准备链</b></div><span class="feed-badge">文本源仅走术语</span></div>
        <div class="feed-steps is-grid">
          <div class="feed-step"><span class="feed-dot">1</span><span class="feed-copy"><b>转写（视频源）</b><small>声音 → 可识别文字</small></span></div>
          <div class="feed-step is-key"><span class="feed-dot">2</span><span class="feed-copy"><b>画面识别（视频源）</b><small>PySceneDetect + RapidOCR</small></span></div>
          <div class="feed-step is-key"><span class="feed-dot">3</span><span class="feed-copy"><b>术语校正（所有来源）</b><small>词表纠正，保留待确认</small></span></div>
        </div>
      </template>
      <template v-else-if="mode === 'ai'">
        <div class="feed-head"><div><span>进料</span><b>素材直入</b></div><span class="feed-badge is-neutral">不做画面预处理</span></div>
        <div class="feed-steps">
          <div class="feed-step"><span class="feed-dot">1</span><span class="feed-copy"><b>转写（视频）/ 文稿（文本）</b><small>声音或已有文字变成可读素材</small></span></div>
          <div class="feed-step is-key"><span class="feed-dot">2</span><span class="feed-copy"><b>material.md</b><small>素材和任务直接进 workspace；模型自己决定读什么、写什么</small></span></div>
        </div>
      </template>
      <template v-else>
        <div class="feed-head"><div><span>参照原型</span><b>只看子代理</b></div><span class="feed-badge is-neutral">仅参照</span></div>
        <div class="feed-ref">
          <div class="ref-card is-ghost"><b class="is-struck">主会话 110KB 提示</b><small class="is-struck">聊天层 / AGENTS / skills 注入</small></div>
          <div class="ref-card"><b>general-purpose 子代理</b><small>短提示 + tools:["*"] + 多回合 + 文件产出</small></div>
        </div>
      </template>
      <div class="feed-gate"><span>{{ gateTitle }}</span><b>{{ gateLabel }}</b><i>→</i></div>
    </div>

    <section class="engine-stage" aria-label="Agent 积木与循环">
      <div class="stage-inner">
        <div class="stage-title"><span>同一套框架 / 六个切面</span><b>Agent 积木</b></div>
        <div class="stage-tools">
          <button type="button" class="stage-tool" :class="{ 'is-on': playing }" @click="playing = !playing">
            <component :is="playing ? Pause : Play" :size="11" />
            <span>{{ playing ? '暂停循环' : '播放循环' }}</span>
          </button>
          <button type="button" class="stage-tool" @click="resetView"><RotateCcw :size="11" /><span>复位视角</span></button>
        </div>

        <svg
          class="engine-scene"
          :class="{ 'is-dragging': dragging }"
          viewBox="0 0 1160 650"
          role="img"
          aria-label="六层 Agent 积木塔，左侧是共用的 Agent 循环飞轮：模型调用、tool_calls、工具执行、观察结果、回到模型"
          @pointerdown="onPointerDown"
          @pointermove="onPointerMove"
          @pointerup="endDrag"
          @pointercancel="endDrag"
        >
          <defs>
            <radialGradient id="engine-shadow" cx="50%" cy="50%" r="50%">
              <stop offset="0" stop-color="#1b1813" stop-opacity=".24" />
              <stop offset="1" stop-color="#1b1813" stop-opacity="0" />
            </radialGradient>
            <linearGradient id="engine-floor-glow" x1="0" y1="0" x2="0" y2="1">
              <stop offset="0" stop-color="var(--accent)" stop-opacity=".12" />
              <stop offset="1" stop-color="var(--accent)" stop-opacity="0" />
            </linearGradient>
            <linearGradient id="loop-band-grad" x1="0" y1="0" x2="1" y2="1">
              <stop offset="0" stop-color="var(--accent)" stop-opacity=".12" />
              <stop offset=".48" stop-color="var(--accent)" stop-opacity=".52" />
              <stop offset="1" stop-color="var(--accent)" stop-opacity=".2" />
            </linearGradient>
            <linearGradient id="hub-grad" x1="0" y1="0" x2="0" y2="1">
              <stop offset="0" stop-color="var(--surface)" />
              <stop offset="1" stop-color="color-mix(in srgb, var(--surface) 72%, var(--accent-soft))" />
            </linearGradient>
            <filter id="engine-blur" x="-40%" y="-40%" width="180%" height="180%"><feGaussianBlur stdDeviation="16" /></filter>
            <filter id="engine-soft" x="-30%" y="-30%" width="160%" height="160%"><feGaussianBlur stdDeviation="6" /></filter>
            <marker id="engine-arrow" viewBox="0 0 8 8" refX="7" refY="4" markerWidth="5" markerHeight="5" orient="auto">
              <path d="M 0 0 L 8 4 L 0 8 z" fill="var(--accent)" opacity=".8" />
            </marker>
          </defs>

          <g class="floor-grid" aria-hidden="true">
            <line v-for="(line, index) in grid" :key="index" :x1="line[0].x" :y1="line[0].y" :x2="line[1].x" :y2="line[1].y" />
          </g>
          <polygon class="floor-shadow" :points="pointsAttr(floorShadow)" filter="url(#engine-blur)" aria-hidden="true" />
          <ellipse :cx="STAGE.ox + 30" :cy="STAGE.oy + 10" rx="330" ry="88" fill="url(#engine-floor-glow)" aria-hidden="true" />

          <g class="rack-back" aria-hidden="true">
            <g v-for="post in backPosts" :key="post.key" class="rack-post">
              <line class="post-body" :x1="post.bottom.x" :y1="post.bottom.y" :x2="post.top.x" :y2="post.top.y" />
              <line class="post-flow" :x1="post.bottom.x" :y1="post.bottom.y" :x2="post.top.x" :y2="post.top.y" />
              <circle class="post-cap" :cx="post.top.x" :cy="post.top.y" r="2.4" />
            </g>
          </g>

          <g class="base-slab" aria-hidden="true">
            <polygon class="face side" :points="pointsAttr(base.faces.side)" />
            <polygon class="face front" :points="pointsAttr(base.faces.front)" />
            <polygon class="face top" :points="pointsAttr(base.faces.top)" />
            <polygon class="base-rim" :points="pointsAttr(base.rim)" />
            <line class="base-seam" :x1="base.seam[0].x" :y1="base.seam[0].y" :x2="base.seam[1].x" :y2="base.seam[1].y" />
            <circle v-for="(bolt, index) in base.bolts" :key="index" class="base-bolt" :cx="bolt.x" :cy="bolt.y" r="2.3" />
          </g>

          <g class="tower" aria-hidden="true">
            <g
              v-for="slab in slabs"
              :key="slab.key"
              :data-layer="slab.key"
              :class="['slab', tagClassFor(slab.key), { 'is-selected': selectedLayer === slab.key }]"
              @click.stop="selectLayer(slab.key)"
            >
              <polygon class="face side" :points="pointsAttr(slab.faces.side)" />
              <polygon class="face front" :points="pointsAttr(slab.faces.front)" />
              <polygon class="face top" :points="pointsAttr(slab.faces.top)" />
              <polygon class="slab-rim" :points="pointsAttr(slab.rim)" />
              <polygon v-if="slab.shadow" class="slab-shadow" :points="pointsAttr(slab.shadow)" filter="url(#engine-soft)" />
              <circle v-for="(screw, screwIndex) in slab.screws" :key="screwIndex" class="slab-screw" :cx="screw.x" :cy="screw.y" r="1.5" />
              <line class="edge-top" :x1="slab.topEdge[0].x" :y1="slab.topEdge[0].y" :x2="slab.topEdge[1].x" :y2="slab.topEdge[1].y" />
              <line class="edge-bottom" :x1="slab.bottomEdge[0].x" :y1="slab.bottomEdge[0].y" :x2="slab.bottomEdge[1].x" :y2="slab.bottomEdge[1].y" />
              <line v-if="isChanged(slab.key)" class="change-edge" :x1="slab.changeEdge[0].x" :y1="slab.changeEdge[0].y" :x2="slab.changeEdge[1].x" :y2="slab.changeEdge[1].y" />
              <g
                v-for="module in slab.modules"
                :key="module.index"
                :class="['slab-module', moduleClass(module), { 'is-hot': !module.empty && isPartHot(slab.key, module.index) }]"
                @mouseenter="enterModule(slab.key, module)"
                @mouseleave="leaveModule(module)"
              >
                <polygon class="face side" :points="pointsAttr(module.faces.side)" />
                <polygon class="face front" :points="pointsAttr(module.faces.front)" />
                <polygon class="face top" :points="pointsAttr(module.faces.top)" />
                <line class="module-edge" :x1="module.edge[0].x" :y1="module.edge[0].y" :x2="module.edge[1].x" :y2="module.edge[1].y" />
                <title v-if="!module.empty">{{ moduleTitle(module) }}</title>
              </g>
            </g>
          </g>

          <g class="loop-wheel" aria-hidden="true">
            <path class="loop-shadow" :d="loop.band" fill-rule="evenodd" transform="translate(8 14)" filter="url(#engine-blur)" />
            <ellipse class="loop-base" :cx="loop.standBase.x" :cy="loop.standBase.y" rx="42" ry="14" />
            <line class="loop-stand" :x1="loop.standBase.x" :y1="loop.standBase.y" :x2="loop.center.x" :y2="loop.center.y" />
            <path class="loop-band" :d="loop.band" fill-rule="evenodd" />
            <line v-for="(tick, index) in loop.ticks" :key="index" class="loop-tick" :x1="tick[0].x" :y1="tick[0].y" :x2="tick[1].x" :y2="tick[1].y" />
            <path class="loop-flow" :d="loop.flow" />
            <path v-for="(arrow, index) in loop.arrows" :key="index" class="loop-arrow" :d="arrow" />
            <g class="loop-hub">
              <ellipse class="hub-bottom" :cx="loop.hub.bottom.cx" :cy="loop.hub.bottom.cy" :rx="loop.hub.rx" :ry="loop.hub.ry" />
              <path class="hub-side" :d="loop.hub.side" />
              <ellipse class="hub-top" :cx="loop.hub.top.cx" :cy="loop.hub.top.cy" :rx="loop.hub.rx" :ry="loop.hub.ry" />
              <text :x="loop.center.x" :y="loop.center.y + 4" text-anchor="middle">AGENT</text>
            </g>
            <g v-for="(station, index) in loop.stations" :key="index" class="loop-node">
              <ellipse class="node-shadow" :cx="station.point.x + 2" :cy="station.point.y + 4" rx="11" ry="6" />
              <ellipse class="node-top" :cx="station.point.x" :cy="station.point.y" rx="10" ry="6" />
              <ellipse class="node-core" :cx="station.point.x" :cy="station.point.y - 2.4" rx="2.6" ry="2.6" />
            </g>
            <circle class="loop-token-trail" :cx="tokenTrail.x" :cy="tokenTrail.y" r="3" />
            <circle class="loop-token-halo" :cx="token.x" :cy="token.y" r="10" />
            <circle class="loop-token" :cx="token.x" :cy="token.y" r="4.2" />
          </g>

          <g class="loop-station-layer">
            <g
              v-for="(station, index) in loop.stations"
              :key="index"
              class="loop-station-svg"
              :class="{ 'is-on': selectedLayer === station.layer }"
              :transform="`translate(${station.label.x.toFixed(1)} ${station.label.y.toFixed(1)})`"
              role="button"
              tabindex="0"
              @click.stop="selectLayer(station.layer)"
              @keydown.enter.prevent="selectLayer(station.layer)"
              @keydown.space.prevent="selectLayer(station.layer)"
            >
              <rect :x="-station.label.w / 2" :y="-station.label.h / 2" :width="station.label.w" :height="station.label.h" rx="9" />
              <circle :cx="-station.label.w / 2 + 9" cy="0" r="2.3" />
              <text :x="-station.label.w / 2 + 15" y="3.2">{{ station.name }}</text>
            </g>
          </g>

          <path class="loop-link" :d="loopLink" />
          <path class="feed-link" :d="feedLink" marker-end="url(#engine-arrow)" />
          <circle class="gate-ring" :cx="gate.x" :cy="gate.y" r="9" />
          <circle class="gate-dot" :cx="gate.x" :cy="gate.y" r="4.2" />

        </svg>

        <Transition name="feed-swap" mode="out-in">
          <div class="feed-panel" :class="`is-${mode}`" :key="mode">
            <template v-if="mode === 'tech'">
              <div class="feed-head"><div><span>进入 Agent 前</span><b>画面准备链</b></div><span class="feed-badge">文本源仅走术语</span></div>
              <div class="feed-steps is-grid">
                <div class="feed-step"><span class="feed-dot">1</span><span class="feed-copy"><b>转写（视频源）</b><small>声音 → 可识别文字</small></span></div>
                <div class="feed-step is-key"><span class="feed-dot">2</span><span class="feed-copy"><b>画面识别（视频源）</b><small>PySceneDetect + RapidOCR</small></span></div>
                <div class="feed-step is-key"><span class="feed-dot">3</span><span class="feed-copy"><b>术语校正（所有来源）</b><small>词表纠正，保留待确认</small></span></div>
              </div>
            </template>
            <template v-else-if="mode === 'ai'">
              <div class="feed-head"><div><span>进料</span><b>素材直入</b></div><span class="feed-badge is-neutral">不做画面预处理</span></div>
              <div class="feed-steps">
                <div class="feed-step"><span class="feed-dot">1</span><span class="feed-copy"><b>转写（视频）/ 文稿（文本）</b><small>声音或已有文字变成可读素材</small></span></div>
                <div class="feed-step is-key"><span class="feed-dot">2</span><span class="feed-copy"><b>material.md</b><small>素材和任务直接进 workspace；模型自己决定读什么、写什么</small></span></div>
              </div>
            </template>
            <template v-else>
              <div class="feed-head"><div><span>参照原型</span><b>只看子代理</b></div><span class="feed-badge is-neutral">仅参照</span></div>
              <div class="feed-ref">
                <div class="ref-card is-ghost"><b class="is-struck">主会话 110KB 提示</b><small class="is-struck">聊天层 / AGENTS / skills 注入</small></div>
                <div class="ref-card"><b>general-purpose 子代理</b><small>短提示 + tools:["*"] + 多回合 + 文件产出</small></div>
              </div>
            </template>
            <div class="feed-gate"><span>{{ gateTitle }}</span><b>{{ gateLabel }}</b><i>→</i></div>
          </div>
        </Transition>

        <aside class="engine-rail" :class="`is-${mode}`" aria-label="当前模式的层内差异">
          <div class="engine-rail-head">
            <div class="rail-eyebrow">{{ mode === 'zcode' ? 'ZCode / 对照账本' : `${active.role} / 差异剖面` }}</div>
            <div class="rail-title-row">
              <h2>{{ active.label }}</h2>
              <span v-if="mode === 'zcode'" class="rail-badge">参照原型</span>
              <span v-else class="rail-badge is-live">{{ statSummary }}</span>
            </div>
            <p>{{ active.summary }}</p>
            <span class="rail-baseline">对照基线 · {{ baselineLabel }}</span>
          </div>

          <div v-if="mode === 'zcode'" class="rail-ledger">
            <div v-for="group in LEDGER_GROUPS" :key="group.key" :class="['rail-ledger-group', `is-${group.key}`]">
              <h3><component :is="group.icon" :size="10" />{{ group.title }}<b>{{ group.items.length }}</b></h3>
              <div class="rail-ledger-list">
                <span v-for="item in group.items" :key="item" class="ledger-item">{{ item }}</span>
              </div>
            </div>
            <p class="rail-note">只保留通用文件代理的骨架，把外骨骼换成制作台自己的零件。</p>
            <div class="rail-ref-map">
              <div class="rail-ref-title"><span>六层参照</span><b>点击看塔体</b></div>
              <div class="rail-ref-grid">
                <button v-for="slab in slabs" :key="slab.key" type="button" class="rail-ref-card" @click="selectLayer(slab.key)">
                  <span><i>0{{ slab.index + 1 }}</i>{{ slab.name }}</span>
                  <small>{{ active.layers[slab.key] }}</small>
                </button>
              </div>
            </div>
          </div>

          <div v-else class="rail-layers">
            <button
              v-for="slab in slabs"
              :key="slab.key"
              type="button"
              :class="['rail-layer', tagClassFor(slab.key), { 'is-selected': selectedLayer === slab.key }]"
              :aria-pressed="selectedLayer === slab.key"
              @click="selectLayer(slab.key)"
            >
              <span class="rail-layer-head">
                <span class="layer-no">0{{ slab.index + 1 }}</span>
                <span class="rail-layer-name">{{ slab.name }}</span>
                <span class="rail-layer-tag">{{ tagFor(slab.key) }}</span>
              </span>
              <span v-if="isChanged(slab.key)" class="rail-parts">
                <span
                  v-for="part in slab.parts"
                  :key="part.label"
                  :class="['part-chip', partClass(part.status), { 'is-pre': part.phase === 'pre' }]"
                  :title="part.detail ?? `${partName(part.status)}：${part.label}`"
                  @mouseenter="hoveredPart = { layer: slab.key, index: slab.parts.indexOf(part) }"
                  @mouseleave="hoveredPart = null"
                >
                  <i>{{ partMark(part.status) }}</i><span>{{ part.label }}</span><em v-if="part.phase === 'pre'">前置</em>
                </span>
              </span>
              <span v-else class="rail-parts is-collapsed"><span class="inherit-line"><i>=</i>{{ slab.parts.length }} 个部件原样继承</span></span>
            </button>
          </div>

          <div class="rail-foot">
            <template v-if="mode === 'zcode'">
              <span class="rail-foot-note">只作对照 · 0 改动 / 6 层参照</span>
            </template>
            <template v-else>
              <span><i class="is-add">+</i>新增</span>
              <span><i class="is-remove">−</i>移除</span>
              <span><i class="is-change">~</i>替换</span>
              <span><i class="is-keep">=</i>继承</span>
            </template>
            <span class="rail-engine"><Cpu :size="9" />Rust</span>
          </div>
        </aside>

        <div class="loop-center-caption" :style="loop.captionStyle"><b>同一循环</b></div>

        <div class="base-caption"><b>BASE</b><span>同一套任务 / 工作区 / 入库 / Rust 运行时</span></div>
        <div class="drag-hint">拖动旋转 · 点层或小积木查看 · 差异已拆到部件</div>
      </div>
    </section>

    <div class="loop-legend-mobile" aria-label="Agent 循环顺序">
      <span>模型调用</span><i>→</i><span>tool_calls</span><i>→</i><span>工具执行</span><i>→</i><span>观察结果</span><i>↺</i><span>回到模型</span>
    </div>

    <div class="layer-mobile">
      <div class="layer-mobile-head"><span>六层 / 当前模式</span><b>{{ active.label }}</b></div>
      <button
        v-for="slab in slabs"
        :key="slab.key"
        type="button"
        :class="['layer-mobile-row', tagClassFor(slab.key), { 'is-selected': selectedLayer === slab.key }]"
        @click="selectLayer(slab.key)"
      >
        <span class="rail-layer-head">
          <span class="layer-no">0{{ slab.index + 1 }}</span>
          <span class="rail-layer-name">{{ slab.name }}</span>
          <span class="rail-layer-tag">{{ tagFor(slab.key) }}</span>
        </span>
        <span v-if="mode === 'zcode' || isChanged(slab.key)" class="rail-parts">
          <span
            v-for="part in slab.parts"
            :key="part.label"
            :class="['part-chip', partClass(part.status), { 'is-pre': part.phase === 'pre' }]"
          >
            <i>{{ partMark(part.status) }}</i><span>{{ part.label }}</span><em v-if="part.phase === 'pre'">前置</em>
          </span>
        </span>
        <span v-else class="rail-parts is-collapsed"><span class="inherit-line"><i>=</i>{{ slab.parts.length }} 个部件原样继承</span></span>
      </button>
    </div>
    </div>
  </div>
</template>
