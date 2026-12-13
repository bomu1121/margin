<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, type Component } from 'vue'
import {
  ArrowRight,
  Boxes,
  CheckCircle2,
  Cpu,
  GitBranch,
  Pause,
  PenLine,
  Play,
  ScanText,
  XCircle,
} from 'lucide-vue-next'
import { LAYERS, MODES, type LayerKey, type Mode, type PartStatus } from './engine-scene'

const props = withDefaults(defineProps<{ initialMode?: Mode }>(), { initialMode: 'ai' })
const emit = defineEmits<{ change: [mode: Mode] }>()

const mode = ref<Mode>(props.initialMode)
const selectedLayer = ref<LayerKey>(MODES[props.initialMode].signature)
const playing = ref(true)
let stopReducedMotion: (() => void) | null = null

const MODE_THEME: Record<Mode, { accent: string; soft: string; line: string }> = {
  zcode: { accent: 'var(--ink-3)', soft: 'var(--rail)', line: 'var(--line-2)' },
  ai: { accent: 'var(--blue)', soft: 'var(--blue-soft)', line: 'var(--blue-line)' },
  tech: { accent: 'var(--gold)', soft: 'var(--gold-soft)', line: 'var(--gold-line)' },
}

const MODE_TAGLINE: Record<Mode, string> = {
  zcode: '短提示 · 全工具 · 多回合',
  ai: '素材直入 · 配方进 user',
  tech: '画面预处理 · 文本只做术语',
}

const modeOptions: Array<{ key: Mode; icon: Component }> = [
  { key: 'zcode', icon: Boxes },
  { key: 'ai', icon: PenLine },
  { key: 'tech', icon: ScanText },
]

const LEDGER_GROUPS: Array<{ key: 'keep' | 'change' | 'skip'; title: string; icon: Component; items: string[] }> = [
  { key: 'keep', title: '继承的原理', icon: CheckCircle2, items: ['短系统提示', '原生 tool calling', '多回合 / 无 finish', '模型不调工具即结束', '写文件产出 note.md'] },
  { key: 'change', title: '底座改造', icon: GitBranch, items: ['Electron / Node → Rust 进程内', '全工具 → 6 个本地工具', '上下文收窄到 workspace', '产物：Outbox / 成本 / 断点'] },
  { key: 'skip', title: '没有沿用', icon: XCircle, items: ['110KB 主会话提示', '聊天层 / 后续对话', 'AGENTS.md / skills 注入'] },
]

const PART_MARK: Record<PartStatus, string> = { keep: '=', add: '+', change: '~', remove: '−', ref: '·' }
const PART_NAME: Record<PartStatus, string> = { keep: '继承', add: '新增', change: '替换', remove: '移除', ref: '参照' }
const PART_ORDER: PartStatus[] = ['add', 'change', 'keep', 'remove', 'ref']

const active = computed(() => MODES[mode.value])
const changed = computed(() => new Set(active.value.changed))
const themeVars = computed<Record<string, string>>(() => ({
  '--accent': MODE_THEME[mode.value].accent,
  '--accent-soft': MODE_THEME[mode.value].soft,
  '--accent-line': MODE_THEME[mode.value].line,
}))
const selected = computed(() => LAYERS.find((layer) => layer.key === selectedLayer.value) ?? LAYERS[0])
const isChanged = (key: LayerKey): boolean => changed.value.has(key)
const tagFor = (key: LayerKey): string => (mode.value === 'zcode' ? '参照' : isChanged(key) ? '改动' : '继承')
const partName = (status: PartStatus): string => PART_NAME[status]
const partMark = (status: PartStatus): string => PART_MARK[status]

const selectedParts = computed(() => active.value.parts[selectedLayer.value])
const partGroups = computed(() => PART_ORDER
  .map((status) => ({
    status,
    label: partName(status),
    items: selectedParts.value.filter((part) => part.status === status),
  }))
  .filter((group) => group.items.length > 0))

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
const deltaText = computed(() => {
  const stats = activeStats.value
  if (mode.value === 'zcode') return '只作参照'
  const pieces = [`改动 ${active.value.changed.length} 层`]
  if (stats.add) pieces.push(`+${stats.add}`)
  if (stats.change) pieces.push(`~${stats.change}`)
  if (stats.remove) pieces.push(`−${stats.remove}`)
  return pieces.join(' · ')
})
const changedLayerNames = computed(() => active.value.changed
  .map((key) => LAYERS.find((layer) => layer.key === key)?.name ?? key)
  .join(' / '))

const entrySteps = computed<Array<{ title: string; detail: string; key?: boolean }>>(() => {
  if (mode.value === 'zcode') {
    return [
      { title: '主会话不参与', detail: '110KB 提示、聊天层、AGENTS / skills 不注入子代理' },
      { title: 'general-purpose 子代理', detail: '任务与文件直接进入；短提示 + 全部工具 + 多回合', key: true },
    ]
  }
  if (mode.value === 'tech') {
    return [
      { title: '转写 / 画面识别', detail: '视频源先做转写、场景识别与 OCR；文本源跳过画面' },
      { title: '术语校正', detail: '所有来源统一校正术语，保留待确认项', key: true },
      { title: 'agent_note 入口', detail: '整理后的素材与任务进入 workspace', key: true },
    ]
  }
  return [
    { title: '转写 / 文稿', detail: '声音或已有文字整理成可读素材' },
    { title: 'material.md', detail: '素材与任务直接进入 workspace，由模型决定读什么、写什么', key: true },
  ]
})

function setMode(next: Mode) {
  mode.value = next
  selectedLayer.value = MODES[next].signature
  emit('change', next)
}

function selectLayer(next: LayerKey) {
  selectedLayer.value = next
}

onMounted(() => {
  const query = window.matchMedia?.('(prefers-reduced-motion: reduce)')
  if (query?.matches) playing.value = false
  if (!query) return
  const onChange = () => { if (query.matches) playing.value = false }
  query.addEventListener?.('change', onChange)
  stopReducedMotion = () => query.removeEventListener?.('change', onChange)
})

onBeforeUnmount(() => stopReducedMotion?.())
</script>

<template>
  <div class="engine-page" :class="`is-${mode}`" :style="themeVars">
    <section class="mode-switch" role="tablist" aria-label="选择要对照的 Agent">
      <button
        v-for="item in modeOptions"
        :key="item.key"
        type="button"
        role="tab"
        :aria-selected="mode === item.key"
        :class="['mode-card', `is-${item.key}`, { 'is-on': mode === item.key, 'is-ref': item.key === 'zcode' }]"
        @click="setMode(item.key)"
      >
        <span class="mode-icon"><component :is="item.icon" :size="17" /></span>
        <span class="mode-copy">
          <span class="mode-name-row"><b>{{ MODES[item.key].label }}</b><em>{{ MODES[item.key].role }}</em></span>
          <small>{{ MODE_TAGLINE[item.key] }}</small>
        </span>
        <span class="mode-count">
          <b>{{ item.key === 'zcode' ? '0 改动' : `${MODES[item.key].changed.length} 层改动` }}</b>
          <small>{{ item.key === 'zcode' ? '仅参照' : `${countParts(item.key).add} 新增` }}</small>
        </span>
      </button>
    </section>

    <section class="engine-board" aria-labelledby="engine-board-title">
      <header class="engine-board-head">
        <div>
          <span class="section-kicker">当前模式 / {{ active.role }}</span>
          <h2 id="engine-board-title">{{ active.label }}</h2>
          <p>{{ active.summary }}</p>
        </div>
        <div class="engine-board-delta">
          <b>{{ deltaText }}</b>
          <span>{{ mode === 'zcode' ? 'ZCode CLI general-purpose' : changedLayerNames }}</span>
        </div>
      </header>

      <div class="engine-board-grid">
        <nav class="layer-nav" aria-label="六层 Agent 结构">
          <header>
            <div><b>六层结构</b><span>从上到下选择查看</span></div>
            <em>{{ mode === 'zcode' ? '参照原型' : `${active.changed.length} 层有改动` }}</em>
          </header>
          <button
            v-for="(layer, index) in LAYERS"
            :key="layer.key"
            type="button"
            :class="['layer-row', { 'is-selected': selectedLayer === layer.key, 'is-changed': isChanged(layer.key), 'is-ref': mode === 'zcode' }]"
            :aria-pressed="selectedLayer === layer.key"
            @click="selectLayer(layer.key)"
          >
            <span class="layer-index">0{{ index + 1 }}</span>
            <span class="layer-copy">
              <b>{{ layer.name }}</b>
              <small>{{ layer.hint }}</small>
            </span>
            <span class="layer-tag">{{ tagFor(layer.key) }}</span>
          </button>
        </nav>

        <article class="layer-inspector">
          <header class="layer-inspector-head">
            <div class="layer-title">
              <span>0{{ LAYERS.findIndex((item) => item.key === selectedLayer) + 1 }}</span>
              <div>
                <span>{{ selected.hint }}</span>
                <h3>{{ selected.name }}</h3>
              </div>
            </div>
            <em :class="{ 'is-changed': isChanged(selectedLayer), 'is-ref': mode === 'zcode' }">{{ tagFor(selectedLayer) }}</em>
          </header>

          <p class="layer-description">{{ active.layers[selectedLayer] }}</p>

          <div class="part-groups">
            <section v-for="group in partGroups" :key="group.status" class="part-group" :class="`is-${group.status}`">
              <header>
                <i>{{ partMark(group.status) }}</i>
                <b>{{ group.label }}</b>
                <span>{{ group.items.length }}</span>
              </header>
              <div>
                <span v-for="part in group.items" :key="part.label" class="part-item" :title="part.detail">
                  {{ part.label }}
                  <small v-if="part.phase === 'pre'">前置</small>
                </span>
              </div>
            </section>
          </div>

          <footer class="layer-inspector-foot">
            <span>对照基线 · {{ mode === 'zcode' ? 'ZCode CLI general-purpose' : '共享底座 · ZCode 原理 + Rust 落地' }}</span>
            <span class="part-legend"><i class="is-add">+</i>新增 <i class="is-change">~</i>替换 <i class="is-keep">=</i>继承</span>
          </footer>
        </article>
      </div>
    </section>

    <div class="engine-lower-grid">
      <section class="loop-card" :class="{ 'is-playing': playing }" aria-labelledby="loop-title">
        <header>
          <div>
            <span class="section-kicker">所有模式共用</span>
            <h2 id="loop-title">Agent 循环</h2>
          </div>
          <button type="button" @click="playing = !playing">
            <component :is="playing ? Pause : Play" :size="13" />
            {{ playing ? '暂停' : '播放' }}
          </button>
        </header>
        <ol class="loop-track">
          <li><span /><b>模型调用</b></li>
          <li><span /><b>tool_calls</b></li>
          <li><span /><b>工具执行</b></li>
          <li><span /><b>观察结果</b></li>
        </ol>
        <p><ArrowRight :size="14" /> 观察结果回到模型，直到模型不再调用工具；没有额外的 finish 工具。</p>
      </section>

      <section class="entry-card" aria-labelledby="entry-title">
        <header>
          <div>
            <span class="section-kicker">进入 Agent 前</span>
            <h2 id="entry-title">进料路径</h2>
          </div>
          <em>{{ mode === 'tech' ? '画面工具不在循环里' : mode === 'ai' ? '素材直接进 workspace' : '只参照子代理' }}</em>
        </header>
        <ol class="entry-list">
          <li v-for="(step, index) in entrySteps" :key="step.title" :class="{ 'is-key': step.key }">
            <span>{{ index + 1 }}</span>
            <div><b>{{ step.title }}</b><small>{{ step.detail }}</small></div>
          </li>
        </ol>
      </section>

      <section class="ledger-card" aria-labelledby="ledger-title">
        <header>
          <div>
            <span class="section-kicker">{{ mode === 'zcode' ? 'ZCode 对照' : '相对共享底座' }}</span>
            <h2 id="ledger-title">{{ mode === 'zcode' ? '原型账本' : '差异账本' }}</h2>
          </div>
          <em>{{ deltaText }}</em>
        </header>

        <div v-if="mode === 'zcode'" class="ledger-groups">
          <section v-for="group in LEDGER_GROUPS" :key="group.key" :class="`is-${group.key}`">
            <h3><component :is="group.icon" :size="13" />{{ group.title }}<b>{{ group.items.length }}</b></h3>
            <ul>
              <li v-for="item in group.items" :key="item">{{ item }}</li>
            </ul>
          </section>
        </div>
        <div v-else class="changed-layers">
          <button
            v-for="layer in LAYERS.filter((item) => isChanged(item.key))"
            :key="layer.key"
            type="button"
            @click="selectLayer(layer.key)"
          >
            <span>{{ layer.name }}</span>
            <b>{{ active.layers[layer.key] }}</b>
            <ArrowRight :size="14" />
          </button>
        </div>
      </section>
    </div>

    <footer class="engine-page-foot">
      <Cpu :size="14" />
      <span>共享底座保持不动。模式切换只改变写作 brief、素材准备和产物插件，不会改变已有任务。</span>
    </footer>
  </div>
</template>

<style scoped>
.engine-page {
  --accent: var(--blue);
  --accent-soft: var(--blue-soft);
  --accent-line: var(--blue-line);
  max-width: 1160px;
  margin: 0 auto;
  padding: 0 0 42px;
  color: var(--ink);
}

.mode-switch {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 10px;
  margin: 0 0 14px;
}
.mode-card {
  display: grid;
  grid-template-columns: 38px minmax(0, 1fr) auto;
  gap: 11px;
  align-items: center;
  min-width: 0;
  min-height: 82px;
  padding: 14px 15px;
  border: 1px solid var(--line);
  border-radius: 8px;
  background: var(--surface);
  color: var(--ink-2);
  text-align: left;
  cursor: pointer;
  transition: border-color .15s ease, background .15s ease;
}
.mode-card:hover { border-color: var(--line-2); background: color-mix(in srgb, var(--rail) 26%, var(--surface)); }
.mode-card.is-ref { border-color: var(--line); }
.mode-card.is-on {
  border-color: var(--accent-line);
  background: color-mix(in srgb, var(--accent-soft) 52%, var(--surface));
}
.mode-icon {
  display: grid;
  place-items: center;
  width: 38px;
  height: 38px;
  border: 0;
  border-radius: 6px;
  background: var(--rail);
  color: var(--prod-muted);
}
.mode-card.is-on .mode-icon { border-color: var(--accent-line); color: var(--accent); }
.mode-copy { display: grid; gap: 3px; min-width: 0; }
.mode-name-row { display: flex; align-items: center; gap: 7px; min-width: 0; }
.mode-name-row b { color: var(--ink); font-size: 14px; font-weight: 600; }
.mode-name-row em { flex: none; color: var(--prod-muted); font-size: 12px; font-style: normal; }
.mode-copy small { overflow: hidden; color: var(--prod-muted); font-size: 12px; line-height: 1.45; text-overflow: ellipsis; white-space: nowrap; }
.mode-count { display: grid; justify-items: end; gap: 2px; white-space: nowrap; }
.mode-count b { color: var(--accent); font-family: var(--mono); font-size: 12px; font-weight: 500; }
.mode-count small { color: var(--prod-muted); font-size: 12px; }
.mode-card.is-ref .mode-count b { color: var(--prod-muted); }

.engine-board {
  border: 1px solid var(--line);
  border-radius: 8px;
  background: var(--surface);
  overflow: hidden;
}
.engine-board-head {
  display: grid;
  grid-template-columns: minmax(0, 1fr) auto;
  gap: 26px;
  align-items: end;
  padding: 18px 20px 16px;
  border-bottom: 1px solid var(--line);
  background: color-mix(in srgb, var(--rail) 32%, var(--surface));
}
.section-kicker { display: block; color: var(--prod-muted); font-family: var(--mono); font-size: 12px; letter-spacing: .035em; }
.engine-board-head h2,
.loop-card h2,
.entry-card h2,
.ledger-card h2 { margin: 3px 0 0; color: var(--ink); font-family: var(--sans); font-size: 20px; font-weight: 600; letter-spacing: -.015em; line-height: 1.3; }
.engine-board-head p { max-width: 680px; margin: 5px 0 0; color: var(--ink-2); font-size: 12px; line-height: 1.65; }
.engine-board-delta { display: grid; justify-items: end; gap: 3px; max-width: 260px; text-align: right; }
.engine-board-delta b { color: var(--accent); font-family: var(--mono); font-size: 12px; font-weight: 500; }
.engine-board-delta span { color: var(--prod-muted); font-size: 12px; line-height: 1.45; }

.engine-board-grid { display: grid; grid-template-columns: 264px minmax(0, 1fr); min-height: 470px; }
.layer-nav { display: grid; align-content: start; border-right: 1px solid var(--line); background: color-mix(in srgb, var(--rail) 22%, var(--surface)); }
.layer-nav > header { display: flex; align-items: center; justify-content: space-between; gap: 10px; min-height: 62px; padding: 12px 14px; border-bottom: 1px solid var(--line); }
.layer-nav > header > div { display: grid; gap: 1px; }
.layer-nav > header b { color: var(--ink); font-size: 13px; font-weight: 600; }
.layer-nav > header span,
.layer-nav > header em { color: var(--prod-muted); font-size: 12px; font-style: normal; }
.layer-row {
  position: relative;
  display: grid;
  grid-template-columns: 28px minmax(0, 1fr) auto;
  gap: 9px;
  align-items: center;
  width: 100%;
  min-height: 66px;
  padding: 10px 13px;
  border: 0;
  border-bottom: 1px solid var(--line);
  background: transparent;
  text-align: left;
  cursor: pointer;
  transition: background .16s ease;
}
.layer-row::before { content: ""; position: absolute; inset: 10px auto 10px 0; width: 3px; border-radius: 0 3px 3px 0; background: transparent; }
.layer-row:hover { background: var(--shell-hover, var(--rail)); }
.layer-row.is-selected { background: color-mix(in srgb, var(--accent-soft) 60%, var(--surface)); }
.layer-row.is-changed::before { background: var(--accent); }
.layer-row.is-selected::before { background: var(--accent); }
.layer-row.is-ref::before { background: var(--line-2); }
.layer-index { color: var(--prod-muted); font-family: var(--mono); font-size: 12px; }
.layer-copy { display: grid; gap: 2px; min-width: 0; }
.layer-copy b { color: var(--ink); font-size: 13px; font-weight: 500; }
.layer-copy small { overflow: hidden; color: var(--prod-muted); font-size: 12px; line-height: 1.4; text-overflow: ellipsis; white-space: nowrap; }
.layer-tag { padding: 2px 6px; border: 1px solid var(--line); border-radius: 999px; color: var(--prod-muted); font-size: 12px; white-space: nowrap; }
.layer-row.is-changed .layer-tag { border-color: var(--accent-line); background: var(--accent-soft); color: var(--accent); }
.layer-row.is-ref .layer-tag { border-style: dashed; }

.layer-inspector { display: flex; flex-direction: column; min-width: 0; padding: 20px; }
.layer-inspector-head { display: flex; align-items: flex-start; justify-content: space-between; gap: 18px; }
.layer-title { display: flex; align-items: center; gap: 12px; min-width: 0; }
.layer-title > span { display: grid; place-items: center; width: 42px; height: 42px; flex: none; border: 1px solid var(--accent-line); border-radius: 10px; background: var(--accent-soft); color: var(--accent); font-family: var(--mono); font-size: 13px; }
.layer-title > div { display: grid; gap: 2px; min-width: 0; }
.layer-title > div > span { color: var(--prod-muted); font-size: 12px; }
.layer-title h3 { margin: 0; color: var(--ink); font-size: 21px; font-weight: 600; line-height: 1.3; }
.layer-inspector-head > em { flex: none; padding: 3px 8px; border: 1px solid var(--line); border-radius: 999px; color: var(--prod-muted); font-size: 12px; font-style: normal; }
.layer-inspector-head > em.is-changed { border-color: var(--accent-line); background: var(--accent-soft); color: var(--accent); }
.layer-inspector-head > em.is-ref { border-style: dashed; }
.layer-description { max-width: 760px; margin: 16px 0 18px; padding: 12px 14px; border-left: 3px solid var(--accent); border-radius: 0 8px 8px 0; background: color-mix(in srgb, var(--accent-soft) 42%, var(--surface)); color: var(--ink-2); font-size: 13px; line-height: 1.7; }
.part-groups { display: grid; gap: 14px; }
.part-group { display: grid; gap: 7px; }
.part-group > header { display: flex; align-items: center; gap: 7px; }
.part-group > header i { display: grid; place-items: center; width: 20px; height: 20px; border-radius: 5px; background: var(--rail); color: var(--prod-muted); font-family: var(--mono); font-size: 12px; font-style: normal; }
.part-group > header b { color: var(--ink-2); font-size: 12px; font-weight: 600; }
.part-group > header span { margin-left: auto; color: var(--prod-muted); font-family: var(--mono); font-size: 12px; }
.part-group > div { display: flex; flex-wrap: wrap; gap: 6px; }
.part-item { display: inline-flex; align-items: center; gap: 5px; min-height: 28px; padding: 4px 8px; border: 1px solid var(--line); border-radius: 7px; background: var(--surface); color: var(--ink-2); font-size: 12px; line-height: 1.4; }
.part-item small { padding: 0 4px; border-radius: 3px; background: var(--gold-soft); color: var(--warning-ink); font-size: 12px; }
.part-group.is-add > header i,
.part-group.is-add .part-item { border-color: color-mix(in srgb, var(--green) 30%, var(--line)); }
.part-group.is-add > header i { background: color-mix(in srgb, var(--green) 10%, var(--surface)); color: var(--green); }
.part-group.is-change > header i,
.part-group.is-change .part-item { border-color: var(--accent-line); }
.part-group.is-change > header i { background: var(--accent-soft); color: var(--accent); }
.part-group.is-remove .part-item { border-color: color-mix(in srgb, var(--red) 30%, var(--line)); color: var(--ink-2); text-decoration: line-through; }
.part-group.is-remove > header i { background: color-mix(in srgb, var(--red) 8%, var(--surface)); color: var(--red); }
.part-group.is-ref .part-item { border-style: dashed; }
.layer-inspector-foot { display: flex; align-items: center; justify-content: space-between; gap: 14px; margin-top: auto; padding-top: 16px; border-top: 1px solid var(--line); color: var(--prod-muted); font-size: 12px; }
.part-legend { display: inline-flex; gap: 6px; white-space: nowrap; }
.part-legend i { font-family: var(--mono); font-style: normal; }
.part-legend .is-add { color: var(--green); }
.part-legend .is-change { color: var(--accent); }
.part-legend .is-keep { color: var(--prod-muted); }

.engine-lower-grid { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 12px; margin-top: 14px; }
.loop-card,
.entry-card,
.ledger-card { min-width: 0; padding: 16px; border: 1px solid var(--line); border-radius: 8px; background: var(--surface); }
.loop-card > header,
.entry-card > header,
.ledger-card > header { display: flex; align-items: flex-start; justify-content: space-between; gap: 10px; }
.loop-card > header button { display: inline-flex; align-items: center; gap: 5px; height: 30px; padding: 0 9px; border: 1px solid var(--line); border-radius: 7px; background: transparent; color: var(--prod-muted); font-size: 12px; cursor: pointer; }
.loop-card > header button:hover { border-color: var(--line-2); color: var(--ink); }
.loop-track { position: relative; display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 6px; margin: 20px 0 0; padding: 0; list-style: none; }
.loop-track::before { content: ""; position: absolute; left: 10%; right: 10%; top: 6px; height: 1px; background: var(--accent-line); }
.loop-track li { position: relative; display: grid; justify-items: center; gap: 7px; text-align: center; }
.loop-track li span { position: relative; z-index: 1; width: 13px; height: 13px; border: 3px solid var(--surface); border-radius: 50%; background: var(--accent); box-shadow: 0 0 0 1px var(--accent-line); }
.loop-card.is-playing .loop-track li span { animation: loop-pulse 2.2s ease-in-out infinite; }
.loop-card.is-playing .loop-track li:nth-child(2) span { animation-delay: .34s; }
.loop-card.is-playing .loop-track li:nth-child(3) span { animation-delay: .68s; }
.loop-card.is-playing .loop-track li:nth-child(4) span { animation-delay: 1.02s; }
.loop-track b { color: var(--ink-2); font-size: 12px; font-weight: 500; }
.loop-card > p { display: flex; align-items: flex-start; gap: 7px; margin: 18px 0 0; padding-top: 12px; border-top: 1px solid var(--line); color: var(--prod-muted); font-size: 12px; line-height: 1.55; }
.loop-card > p svg { flex: none; margin-top: 1px; color: var(--accent); }
@keyframes loop-pulse { 0%, 100% { transform: scale(1); opacity: .55; } 45% { transform: scale(1.35); opacity: 1; } }

.entry-card > header em,
.ledger-card > header em { max-width: 180px; color: var(--prod-muted); font-size: 12px; font-style: normal; line-height: 1.45; text-align: right; }
.entry-list { display: grid; gap: 8px; margin: 16px 0 0; padding: 0; list-style: none; }
.entry-list li { display: grid; grid-template-columns: 25px minmax(0, 1fr); gap: 9px; align-items: start; }
.entry-list li > span { display: grid; place-items: center; width: 24px; height: 24px; border: 1px solid var(--line); border-radius: 50%; color: var(--prod-muted); font-family: var(--mono); font-size: 12px; }
.entry-list li.is-key > span { border-color: var(--accent-line); background: var(--accent-soft); color: var(--accent); }
.entry-list li > div { display: grid; gap: 2px; padding: 2px 0 8px; border-bottom: 1px solid var(--line); }
.entry-list li:last-child > div { border-bottom: 0; }
.entry-list b { color: var(--ink); font-size: 12px; font-weight: 500; }
.entry-list small { color: var(--prod-muted); font-size: 12px; line-height: 1.5; }

.ledger-groups { display: grid; gap: 10px; margin-top: 16px; }
.ledger-groups section { display: grid; gap: 6px; }
.ledger-groups h3 { display: flex; align-items: center; gap: 6px; margin: 0; color: var(--ink-2); font-size: 12px; font-weight: 600; }
.ledger-groups h3 b { margin-left: auto; color: var(--prod-muted); font-family: var(--mono); font-weight: 400; }
.ledger-groups section.is-keep h3 svg { color: var(--green); }
.ledger-groups section.is-change h3 svg { color: var(--accent); }
.ledger-groups section.is-skip h3 svg { color: var(--prod-muted); }
.ledger-groups ul { display: flex; flex-wrap: wrap; gap: 5px; margin: 0; padding: 0; list-style: none; }
.ledger-groups li { padding: 3px 6px; border: 1px solid var(--line); border-radius: 5px; color: var(--ink-2); font-size: 12px; line-height: 1.45; }
.ledger-groups .is-skip li { color: var(--prod-muted); text-decoration: line-through; }
.changed-layers { display: grid; gap: 5px; margin-top: 16px; }
.changed-layers button { display: grid; grid-template-columns: 58px minmax(0, 1fr) auto; gap: 8px; align-items: center; width: 100%; padding: 9px 10px; border: 1px solid var(--line); border-radius: 8px; background: transparent; color: var(--ink-2); text-align: left; cursor: pointer; }
.changed-layers button:hover { border-color: var(--accent-line); background: var(--accent-soft); }
.changed-layers span { color: var(--ink); font-size: 12px; font-weight: 500; }
.changed-layers b { overflow: hidden; color: var(--prod-muted); font-size: 12px; font-weight: 400; text-overflow: ellipsis; white-space: nowrap; }
.changed-layers svg { color: var(--accent); }

.engine-page-foot { display: flex; align-items: flex-start; gap: 8px; margin-top: 16px; padding: 11px 13px; border: 1px solid var(--line); border-radius: 6px; color: var(--prod-muted); font-size: 12px; line-height: 1.55; }
.engine-page-foot svg { flex: none; margin-top: 1px; color: var(--blue); }

@container prodmain (max-width: 920px) {
  .mode-switch { grid-template-columns: repeat(3, minmax(0, 1fr)); }
  .mode-card { grid-template-columns: 34px minmax(0, 1fr); min-height: 72px; padding: 10px 11px; }
  .mode-icon { width: 34px; height: 34px; }
  .mode-count { display: none; }
  .mode-copy small { white-space: normal; }
  .engine-lower-grid { grid-template-columns: repeat(2, minmax(0, 1fr)); }
  .ledger-card { grid-column: 1 / -1; }
}

@container prodmain (max-width: 700px) {
  .mode-switch { grid-template-columns: minmax(0, 1fr); }
  .engine-board-head { grid-template-columns: minmax(0, 1fr); }
  .engine-board-delta { justify-items: start; max-width: none; text-align: left; }
  .engine-board-grid { grid-template-columns: minmax(0, 1fr); }
  .layer-nav { border-right: 0; border-bottom: 1px solid var(--line); }
  .layer-nav > header { min-height: 52px; }
  .layer-row { min-height: 56px; }
  .layer-inspector { padding: 16px; }
  .engine-lower-grid { grid-template-columns: minmax(0, 1fr); }
  .ledger-card { grid-column: auto; }
}

@container prodmain (max-width: 520px) {
  .engine-page { padding-bottom: 34px; }
  .mode-card { grid-template-columns: 38px minmax(0, 1fr); }
  .mode-count { grid-column: 2; grid-row: 2; justify-items: start; }
  .layer-title h3 { font-size: 19px; }
  .layer-inspector-foot { flex-direction: column; align-items: flex-start; }
  .loop-track { grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 16px 8px; }
  .loop-track::before { display: none; }
  .changed-layers button { grid-template-columns: 52px minmax(0, 1fr) auto; }
}

@media (prefers-reduced-motion: reduce) {
  .engine-page *, .engine-page *::before, .engine-page *::after { animation-duration: .001ms !important; transition-duration: .001ms !important; }
}
</style>
