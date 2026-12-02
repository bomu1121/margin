<script setup lang="ts">
import { computed, ref } from 'vue'
import { ArrowRight, Bot, Boxes, CheckCircle2, ChevronRight, CircleDot, Cpu, GitBranch, ScanText } from 'lucide-vue-next'

type Mode = 'zcode' | 'ai' | 'tech'
type LayerKey = 'runtime' | 'prompt' | 'loop' | 'context' | 'tools' | 'output'

const mode = ref<Mode>('ai')
const selectedLayer = ref<LayerKey>('runtime')

const layers: Array<{ key: LayerKey; label: string; hint: string }> = [
  { key: 'runtime', label: '运行时', hint: '跑在哪里' },
  { key: 'prompt', label: '指令层', hint: '系统提示 + 任务' },
  { key: 'loop', label: '循环', hint: '模型 → 工具 → 观察' },
  { key: 'context', label: '上下文', hint: '消息 / 证据 / 工作区' },
  { key: 'tools', label: '工具', hint: '能做什么' },
  { key: 'output', label: '产物', hint: 'note.md 之后' },
]

const modes = {
  zcode: {
    label: 'ZCode Agent',
    role: '参照物',
    icon: Boxes,
    color: 'slate',
    summary: '通用文件代理：短系统提示、全套工具、多回合、文件产出。它不是我们的模板，是拿来对照的原型。',
    layers: {
      runtime: 'Electron / Node CLI',
      prompt: 'general-purpose 子代理短提示',
      loop: '原生 tool calling · 多回合 · 无 finish',
      context: '主会话 110KB 提示 + 子代理 AGENTS/skills',
      tools: '全部工具（tools: ["*"]）',
      output: '写文件，调用方读取',
    },
    diffs: ['参照物，不是页边的模板', '主会话提示、AGENTS/skills 体系完整', '工具权限最大，不按任务收窄'],
    inherited: ['短系统提示', '原生 tool calling', '多回合、无 finish', '文件产出'],
    changed: [],
  },
  ai: {
    label: 'AI 成稿',
    role: '模板 A',
    icon: Bot,
    color: 'blue',
    summary: '把写作交给同一个 Agent。素材直接进循环，不再为每个模板写一套新的执行器。',
    layers: {
      runtime: 'Rust 进程内 · 无 Node sidecar',
      prompt: '同一份 general-purpose 短提示 + 任务',
      loop: '同一循环 · 100 回合 / 预算 / 取消',
      context: '不注入 AGENTS/skills；workspace 只有 material/note',
      tools: '6 个本地工具 + 可选 search/MCP',
      output: 'note.md + 每轮轨迹 + outbox + 成本',
    },
    diffs: ['运行时从 Electron 换成 Rust 进程内', '上下文收窄到任务 workspace', '工具收窄到 6 个 + 可选 search/MCP', '产物进 Outbox，带成本、断点和出处'],
    inherited: ['短系统提示', '原生 tool calling', '多回合、无 finish', '模型不调工具就结束'],
    changed: ['runtime', 'context', 'tools', 'output'],
  },
  tech: {
    label: '技术笔记',
    role: '模板 B',
    icon: ScanText,
    color: 'gold',
    summary: '先把画面变成证据，再交给同一个 Agent 成稿。画面工具固定在链路里，不交给模型。',
    layers: {
      runtime: 'Rust 进程内 · 同一引擎',
      prompt: 'TECHNICAL_NOTE 技术写作',
      loop: '同一循环；画面工具不在循环里',
      context: '转写 + 画面 OCR 证据 + 术语 / 校对',
      tools: '画面：PySceneDetect + RapidOCR（链路）；成稿：6 文件工具',
      output: 'note.md + screen-01 + 技术校验 + 类型',
    },
    diffs: ['在 Agent 前加 screen / terms / refine 预处理', '画面工具固定在链路，不交给模型', '技术写作 system prompt 独立', '发布类型为“技术笔记”'],
    inherited: ['Rust 进程内', '同一套 Agent 循环', '6 个文件工具', 'note.md + outbox'],
    changed: ['prompt', 'context', 'tools', 'output'],
  },
} as const

const active = computed(() => modes[mode.value])
const loopNote = computed(() => ({ zcode: '全部工具 · AGENTS/skills 上下文', ai: '6 个本地工具 + 可选 search/MCP', tech: '同一循环；画面工具在进入循环前' }[mode.value]))
const selected = computed(() => layers.find((layer) => layer.key === selectedLayer.value)!)
const isChanged = (key: LayerKey): boolean => (active.value.changed as readonly string[]).includes(key)

function tagFor(key: LayerKey): string {
  if (mode.value === 'zcode') return '参照'
  return isChanged(key) ? '不同' : '继承'
}
</script>

<template>
  <div class="engine-page">
    <header class="engine-hero">
      <div>
        <div class="prod-eyebrow">制作 / 引擎</div>
        <h1>一套底座，三种 Agent</h1>
        <p class="engine-lead">
          ZCode 是参照物；AI 成稿和技术笔记都长在同一套六层框架上。
          切换模板时，框架不动，只高亮这套模板改掉的层。
        </p>
      </div>
      <span class="engine-badge"><Cpu :size="15" /><span>Rust<br /><small>in-process</small></span></span>
    </header>

    <div class="mode-switch" role="tablist" aria-label="选择要对照的 Agent">
      <button
        v-for="item in (['zcode', 'ai', 'tech'] as Mode[])"
        :key="item"
        type="button"
        :class="[`is-${item}`, { 'is-on': mode === item }]"
        @click="mode = item; selectedLayer = 'runtime'"
      >
        <component :is="modes[item].icon" :size="15" />
        <span><b>{{ modes[item].label }}</b><small>{{ modes[item].role }}</small></span>
      </button>
    </div>

    <div class="board">
      <section class="tower-panel">
        <div class="tower-head">
          <div>
            <span class="panel-kicker">同一套框架 / 六个切面</span>
            <h2>Agent 积木</h2>
          </div>
          <span class="tower-legend"><i class="dot is-inherit" />继承 <i class="dot is-diff" />不同 <i class="dot is-ref" />参照</span>
        </div>

        <div class="tower" :class="`is-${mode}`">
          <button
            v-for="(layer, index) in layers"
            :key="layer.key"
            type="button"
            class="slab"
            :class="{ 'is-changed': isChanged(layer.key), 'is-selected': selectedLayer === layer.key, 'is-ref': mode === 'zcode' }"
            :style="{ transform: `translateX(${index * 5}px)` }"
            @click="selectedLayer = layer.key"
          >
            <span class="slab-index">0{{ index + 1 }}</span>
            <span class="slab-copy">
              <b>{{ layer.label }}</b>
              <small>{{ modes[mode].layers[layer.key] }}</small>
            </span>
            <span class="slab-tag">{{ tagFor(layer.key) }}</span>
          </button>
          <div class="tower-base">
            <span>BASE</span>
            <b>同一套任务 / 产物 / 入库</b>
            <small>换模板，不换执行器</small>
          </div>

          <div class="loop-strip">
            <div class="loop-strip-head">
              <span>Agent 循环 / 三套共用</span>
              <small>{{ loopNote }}</small>
            </div>
            <div class="loop-flow">
              <span class="loop-chip is-model">模型调用</span>
              <ArrowRight :size="12" />
              <span class="loop-chip">tool_calls</span>
              <ArrowRight :size="12" />
              <span class="loop-chip">工具执行</span>
              <ArrowRight :size="12" />
              <span class="loop-chip">观察结果</span>
              <span class="loop-back">↺ 回到模型</span>
            </div>
            <div class="loop-guards"><span>max 100 rounds</span><span>token budget</span><span>cancel token</span><span>no finish tool</span></div>
          </div>
        </div>
      </section>

      <aside class="mode-panel" :class="`is-${mode}`">
        <div class="mode-panel-head">
          <span class="mode-role">{{ active.role }}</span>
          <h2>{{ active.label }}</h2>
          <p>{{ active.summary }}</p>
        </div>

        <div class="changed-block">
          <span class="block-label"><GitBranch :size="13" /> 这套模板改了什么</span>
          <ul>
            <li v-for="item in active.diffs" :key="item"><ChevronRight :size="12" />{{ item }}</li>
          </ul>
        </div>

        <div class="inherit-block">
          <span class="block-label"><CheckCircle2 :size="13" /> 从基础框架继承</span>
          <div class="inherit-chips">
            <span v-for="item in active.inherited" :key="item">{{ item }}</span>
          </div>
        </div>

        <div class="layer-detail">
          <span class="block-label"><CircleDot :size="13" /> 当前切面 / {{ selected.label }}</span>
          <b>{{ selected.hint }}</b>
          <p>{{ active.layers[selected.key] }}</p>
        </div>
      </aside>
    </div>

    <footer class="engine-foot">
      <span><i class="dot is-inherit" /> 继承 = 和基础框架同一层</span>
      <span><i class="dot is-diff" /> 不同 = 这套模板改掉的层</span>
      <span><i class="dot is-ref" /> 参照 = ZCode 原样，不是页边模板</span>
    </footer>
  </div>
</template>

<style scoped src="./engine-architecture.css"></style>
