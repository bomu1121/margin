<script setup lang="ts">
import { computed, ref } from 'vue'
import {
  ArrowDown,
  ArrowRight,
  Bot,
  Braces,
  Check,
  ChevronRight,
  CircleAlert,
  Clock,
  Cpu,
  Database,
  Eye,
  FileCheck2,
  FileText,
  GitBranch,
  Globe,
  Layers,
  Lock,
  RefreshCw,
  RotateCcw,
  Route,
  ShieldCheck,
  Sparkles,
  TriangleAlert,
  Wrench,
  Zap,
} from 'lucide-vue-next'

type ViewMode = 'new' | 'old'

interface ContractCard {
  id: string
  name: string
  kind: string
  who: string
  tools: string
  budget: string
  output: string
  check: string
  tone: 'blue' | 'gold' | 'green' | 'rose'
}

const view = ref<ViewMode>('new')
const selectedContract = ref('fact')

const contracts: ContractCard[] = [
  {
    id: 'full',
    name: '完整笔记',
    kind: 'full_note',
    who: 'AI 成稿 · 技术笔记',
    tools: '文件读写 / 目录 / 受控抓取 / 受控 bash / 可选 MCP 与检索',
    budget: '40 回合 · 120 万 prompt tokens · 80 次工具 · 10 分钟',
    output: 'note.md 完整正文 + 视觉阶段 + 出处',
    check: '标题 ≤ 80 字、代码围栏闭合、素材不编造',
    tone: 'blue',
  },
  {
    id: 'research',
    name: '研究笔记',
    kind: 'whiteboard_research',
    who: '白板研究',
    tools: '文件读写 / 目录 / 受控抓取 / 联网检索 / 可选 MCP',
    budget: '40 回合 · 120 万 prompt tokens · 单工具 ≤ 20 次',
    output: 'note.md 研究笔记（事实 / 推断 / 待查分开）',
    check: '标题 ≤ 48 字、来源 URL、代码围栏闭合',
    tone: 'gold',
  },
  {
    id: 'fact',
    name: '短问答',
    kind: 'expand_fact',
    who: '知识拓展 · 找地址 / 定义 / 名称',
    tools: '文件读写 / 目录 / 受控抓取 / 联网检索 · 无 bash / 无 MCP',
    budget: '12 回合 · 50 万 prompt tokens · 单工具 ≤ 3 次 · 3 分钟',
    output: 'note.md 短笔记（≤ 1200 字，开头直接答案）',
    check: '标题 ≤ 24 字 · 禁止“可以怎么用”等完整笔记小节 · 超长/跑题自动打回修复',
    tone: 'green',
  },
  {
    id: 'explain',
    name: '讲清选段',
    kind: 'expand_explain',
    who: '知识拓展 · 绑定选段追问',
    tools: '文件读写 / 目录 / 受控抓取 / 联网检索 · 无 bash / 无 MCP',
    budget: '12 回合 · 50 万 prompt tokens · 单工具 ≤ 3 次 · 3 分钟',
    output: 'note.md 聚焦笔记（≤ 3500 字）',
    check: '标题 ≤ 24 字 · 事实/推断/待核实分开 · 按需才写“可以怎么用”',
    tone: 'rose',
  },
  {
    id: 'deep',
    name: '深挖分支',
    kind: 'expand_deep',
    who: '知识拓展 · 机制 / 为什么类问题',
    tools: '文件读写 / 目录 / 受控抓取 / 联网检索 · 无 bash / 无 MCP',
    budget: '12 回合 · 50 万 prompt tokens · 单工具 ≤ 3 次 · 3 分钟',
    output: 'note.md 完整但克制的笔记（≤ 6000 字）',
    check: '标题 ≤ 24 字 · 事实/判断/待核实分开 · 结尾“可以怎么用”',
    tone: 'blue',
  },
]

const activeContract = computed(
  () => contracts.find((item) => item.id === selectedContract.value) ?? contracts[2],
)

const entries = [
  { label: 'AI 成稿', icon: Sparkles },
  { label: '技术笔记', icon: Braces },
  { label: '白板研究', icon: Layers },
  { label: '知识拓展', icon: GitBranch },
  { label: '溯源 / 出处', icon: ShieldCheck },
]

const loopSteps = [
  { no: '01', title: '组装上下文', sub: 'system + task + 证据', icon: FileText },
  { no: '02', title: '模型调用', sub: 'Provider 工具调用', icon: Cpu },
  { no: '03', title: '工具执行', sub: '白名单 · 限次 · 超时', icon: Wrench },
  { no: '04', title: '观察结果', sub: '截断 · 记入 turns', icon: Eye },
]

const guardrails = [
  { icon: Clock, title: '轮次', value: '40 / 12 回合' },
  { icon: Clock, title: '壁钟', value: '10 / 3 分钟' },
  { icon: Zap, title: 'prompt token', value: '120 万 / 50 万' },
  { icon: Wrench, title: '工具调用', value: '总 80 · 单工具 3–20' },
  { icon: Database, title: '上下文压缩', value: '截断 + 整组淘汰' },
  { icon: Lock, title: '取消令牌', value: '即时中止模型/工具' },
]

const capabilities = [
  {
    icon: Globe,
    title: 'Provider 层',
    tag: 'clients.rs',
    items: ['OpenAI 兼容工具调用', '429 / 5xx / 超时退避重试', '单请求 120 秒超时', '取消会中止响应体读取'],
  },
  {
    icon: Wrench,
    title: '工具执行层',
    tag: 'agent_runtime + note_engine',
    items: ['契约白名单二次拦截', 'bash 异步 + 20 秒超时', 'fetch_url 复用受控 web_fetch', 'search_web / MCP 可选'],
  },
  {
    icon: Database,
    title: '上下文与检索',
    tag: 'workspace + FTS5',
    items: ['material.md 只读素材', '超过字符预算自动截断/淘汰', '旧工具结果保留头部摘要', '笔记库 FTS5 检索现成可用'],
  },
]

const oldRows = [
  {
    title: '引擎身份',
    old: 'ZCode general-purpose 编码子代理：搜代码库、NEVER create files',
    now: '文溯中文笔记编辑：明确 note.md 交付、不编造、待核实直写',
  },
  {
    title: '产出形态',
    old: '所有任务只写一篇完整 note.md；问地址也被模板拉成长综述',
    now: '5 种显式契约；expand_fact 强制短答案、标题 ≤ 24 字、禁止完整笔记小节',
  },
  {
    title: '循环与共享',
    old: '4 套手写 while 循环各写各的（note / trace / cite / chat）',
    now: 'note_engine / trace_agent / cite_agent 共用 agent_runtime 状态机',
  },
  {
    title: '预算与上下文',
    old: 'messages 无限追加；预算只在累计 token 超限后判死；compacted 恒为 0',
    now: '轮次 / 壁钟 / token / 工具次数四重门；上下文自动截断淘汰并记录真实 compacted',
  },
  {
    title: '工具与网络',
    old: '固定全量工具；bash 同步阻塞无超时；fetch_url 自写一份无内网拦截；chat_tools 无重试',
    now: '按契约裁剪 + 运行时二次拦截；bash 异步 20s；fetch 走 web_fetch；429/5xx 退避重试',
  },
  {
    title: '验收与日志',
    old: 'validate_note 只查 ``` 奇偶；修复提示写死 HTML；phases 写死',
    now: '标题/字数/小节/围栏校验 → 定向修复 ≤ 2 轮；真实 turns / phases / usage / duration',
  },
]

const oldPainPoints = [
  '问“找一下对应的项目地址” → 被完整笔记模板拉成 3000 字综述与“可以怎么用”',
  '拓展分支连续检索 20+ 轮 → 200 万 prompt token 预算耗尽，整单失败',
  '选区来自渲染后的正文（粗体标记被去掉）→ 回原始 Markdown 匹配失败',
]

</script>

<template>
  <div class="architecture-shell">
    <header class="arch-head">
      <div class="arch-head-copy">
        <div class="prod-eyebrow">引擎 / 架构</div>
        <h1>共享 Agent 运行时</h1>
        <p>任务契约决定身份、工具、预算与验收；一套有界运行时承载主循环；Provider、工具、上下文、校验各守一层。</p>
      </div>
      <div class="arch-head-actions">
        <div class="arch-viewswitch" role="tablist" aria-label="引擎图版本">
          <button
            type="button"
            role="tab"
            :aria-selected="view === 'new'"
            :class="{ 'is-on': view === 'new' }"
            @click="view = 'new'"
          >
            新版引擎图
          </button>
          <button
            type="button"
            role="tab"
            :aria-selected="view === 'old'"
            :class="{ 'is-on': view === 'old' }"
            @click="view = 'old'"
          >
            旧版对照（已废弃）
          </button>
        </div>
      </div>
    </header>

    <!-- ============ 旧版对照 ============ -->
    <div v-if="view === 'old'" class="old-wrap" aria-label="旧版引擎架构图">
      <div class="old-banner">
        <CircleAlert :size="16" />
        <div>
          <b>旧版引擎架构（2026-12 之前，已废弃，仅作对照）</b>
          <p>照搬 ZCode general-purpose 子代理的编码提示与单循环，后续只靠叠加 user 提示词修补。</p>
        </div>
      </div>

      <div class="old-diagram">
        <div class="old-layer">
          <div class="old-layer-rail"><span>01</span><b>身份层</b></div>
          <div class="old-layer-body">
            <div class="old-node is-bad">
              <Bot :size="15" />
              <div><b>ZCode general-purpose 编码子代理</b><small>“搜索代码库… NEVER create files … NEVER proactively create *.md”</small></div>
            </div>
          </div>
        </div>
        <ArrowDown :size="15" class="old-down" />
        <div class="old-layer">
          <div class="old-layer-rail"><span>02</span><b>契约层</b></div>
          <div class="old-layer-body">
            <div class="old-node is-bad">
              <FileText :size="15" />
              <div><b>固定 NOTE_OUTPUT_CONTRACT</b><small>所有任务只写一篇完整 note.md，没有篇幅/形态区分</small></div>
            </div>
          </div>
        </div>
        <ArrowDown :size="15" class="old-down" />
        <div class="old-layer">
          <div class="old-layer-rail"><span>03</span><b>循环层</b></div>
          <div class="old-layer-body old-loop-grid">
            <div class="old-node is-bad">
              <RefreshCw :size="15" />
              <div><b>手写 while 循环 × 4</b><small>note_engine / trace_agent / cite_agent / research_chat 各自一套</small></div>
            </div>
            <div class="old-node is-bad">
              <Database :size="15" />
              <div><b>messages 无限追加</b><small>无上下文压缩，compacted 恒为 0，预算用完才判死</small></div>
            </div>
            <div class="old-node is-bad">
              <Wrench :size="15" />
              <div><b>固定全量工具</b><small>bash 同步阻塞无超时；fetch_url 自写一份；chat_tools 无重试</small></div>
            </div>
            <div class="old-node">
              <FileCheck2 :size="15" />
              <div><b>校验只看 ``` 奇偶</b><small>标题、篇幅、结构、是否答非所问都不检查</small></div>
            </div>
          </div>
        </div>
      </div>

      <div class="old-symptoms">
        <div class="old-symptoms-head"><TriangleAlert :size="14" /><b>实际症状</b></div>
        <ul>
          <li v-for="item in oldPainPoints" :key="item">{{ item }}</li>
        </ul>
      </div>

      <div class="old-compare">
        <div class="old-compare-head"><b>逐项优化对照</b><small>旧版问题 → 新版规则</small></div>
        <div class="old-compare-table">
          <div v-for="row in oldRows" :key="row.title" class="old-compare-row">
            <b>{{ row.title }}</b>
            <p class="is-old"><TriangleAlert :size="12" /><span>{{ row.old }}</span></p>
            <p class="is-new"><Check :size="12" /><span>{{ row.now }}</span></p>
          </div>
        </div>
      </div>
    </div>

    <!-- ============ 新版架构图 ============ -->
    <div v-else class="new-wrap" aria-label="新版引擎架构图">
      <div class="arch-canvas">
        <!-- 01 调用入口 -->
        <section class="arch-layer entry-layer">
          <div class="layer-rail">
            <span class="layer-no">01</span>
            <b>调用入口</b>
            <small>谁来发起任务</small>
          </div>
          <div class="layer-body entry-body">
            <div class="entry-list">
              <span v-for="item in entries" :key="item.label" class="entry-chip">
                <component :is="item.icon" :size="13" />{{ item.label }}
              </span>
            </div>
            <p class="layer-note">每个入口只负责把素材整理成任务；<b>身份、工具、预算、验收由下一层的契约决定</b>，提示词不再各自发挥。</p>
          </div>
        </section>

        <div class="layer-connector"><span class="connector-line" /><ArrowDown :size="14" /></div>

        <!-- 02 任务契约 -->
        <section class="arch-layer contract-layer">
          <div class="layer-rail">
            <span class="layer-no">02</span>
            <b>任务契约</b>
            <small>显式声明，不靠猜</small>
          </div>
          <div class="layer-body">
            <div class="contract-grid" role="listbox" aria-label="任务契约">
              <button
                v-for="item in contracts"
                :key="item.id"
                type="button"
                role="option"
                class="contract-card"
                :class="[`tone-${item.tone}`, { 'is-selected': selectedContract === item.id }]"
                :aria-selected="selectedContract === item.id"
                @click="selectedContract = item.id"
              >
                <span class="contract-top"><b>{{ item.name }}</b><code>{{ item.kind }}</code></span>
                <small>{{ item.who }}</small>
              </button>
            </div>
            <div class="contract-inspector" :class="`tone-${activeContract.tone}`">
              <div class="inspector-head">
                <span class="inspector-dot" />
                <b>{{ activeContract.name }}</b>
                <code>{{ activeContract.kind }}</code>
                <em>决定 → 系统提示 · 工具白名单 · 预算 · 验收器</em>
              </div>
              <dl>
                <div><dt>可用工具</dt><dd>{{ activeContract.tools }}</dd></div>
                <div><dt>预算</dt><dd>{{ activeContract.budget }}</dd></div>
                <div><dt>产出</dt><dd>{{ activeContract.output }}</dd></div>
                <div><dt>验收</dt><dd>{{ activeContract.check }}</dd></div>
              </dl>
            </div>
          </div>
        </section>

        <div class="layer-connector"><span class="connector-line" /><ArrowDown :size="14" /></div>

        <!-- 03 共享运行时 -->
        <section class="arch-layer runtime-layer">
          <div class="layer-rail is-accent">
            <span class="layer-no">03</span>
            <b>共享运行时</b>
            <small>有界状态机</small>
          </div>
          <div class="layer-body runtime-body">
            <div class="runtime-main">
              <div class="loop-flow" role="list" aria-label="主循环">
                <template v-for="(step, index) in loopSteps" :key="step.no">
                  <div class="loop-step" role="listitem">
                    <span class="loop-step-icon"><component :is="step.icon" :size="15" /></span>
                    <span class="loop-step-no">{{ step.no }}</span>
                    <b>{{ step.title }}</b>
                    <small>{{ step.sub }}</small>
                  </div>
                  <ArrowRight v-if="index < loopSteps.length - 1" :size="16" class="loop-arrow" />
                </template>
              </div>
              <div class="loop-return" aria-hidden="true">
                <span class="loop-return-line" />
                <span class="loop-return-tag"><RotateCcw :size="12" /> 未完成且有 tool_calls：回到 01 开始下一回合</span>
              </div>
              <div class="loop-exit">
                <ArrowDown :size="13" />
                <span>无 tool_calls → 进入任务验收；校验失败只发定向修复提示（≤ 2 轮）</span>
              </div>
              <div class="runtime-modules">
                <span class="modules-label">已接入模块</span>
                <span class="module-chip is-on">note_engine<small>成稿 · 技术 · 白板 · 拓展</small></span>
                <span class="module-chip is-on">trace_agent<small>溯源</small></span>
                <span class="module-chip is-on">cite_agent<small>出处</small></span>
                <span class="module-chip">research_chat<small>保留专用检索合成管线，共用 Provider 重试</small></span>
              </div>
            </div>
            <aside class="guardrails" aria-label="运行时护栏">
              <div class="guardrails-head"><ShieldCheck :size="13" /><b>护栏 Guardrails</b></div>
              <div class="guardrail-list">
                <div v-for="item in guardrails" :key="item.title" class="guardrail-row">
                  <component :is="item.icon" :size="12" />
                  <span>{{ item.title }}</span>
                  <b>{{ item.value }}</b>
                </div>
              </div>
              <div class="guardrail-foot">
                <Check :size="12" />
                <span>每回合检查；超限返回明确 <code>stop_reason</code>，不静默失败</span>
              </div>
            </aside>
          </div>
        </section>

        <div class="layer-connector is-bidirectional">
          <span class="bidir-label">↓ 模型 / 工具请求</span>
          <span class="connector-line" />
          <span class="bidir-label">↑ 观察 / 结果返回</span>
        </div>

        <!-- 04 能力层 -->
        <section class="arch-layer capability-layer">
          <div class="layer-rail">
            <span class="layer-no">04</span>
            <b>能力层</b>
            <small>运行时调用的零件</small>
          </div>
          <div class="layer-body capability-grid">
            <article v-for="cap in capabilities" :key="cap.title" class="cap-card">
              <header>
                <span class="cap-icon"><component :is="cap.icon" :size="15" /></span>
                <div><b>{{ cap.title }}</b><code>{{ cap.tag }}</code></div>
              </header>
              <ul>
                <li v-for="line in cap.items" :key="line">{{ line }}</li>
              </ul>
            </article>
          </div>
        </section>

        <div class="layer-connector"><span class="connector-line" /><ArrowDown :size="14" /></div>

        <!-- 05 验收与产物 -->
        <section class="arch-layer output-layer">
          <div class="layer-rail">
            <span class="layer-no">05</span>
            <b>验收与产物</b>
            <small>可检查、可追溯</small>
          </div>
          <div class="layer-body output-body">
            <div class="output-step">
              <FileCheck2 :size="15" />
              <div><b>validate_contract</b><small>标题上限 · 字数上限 · 禁止小节 · 代码围栏</small></div>
            </div>
            <ChevronRight :size="15" class="output-arrow" />
            <div class="output-step is-repair">
              <RefreshCw :size="15" />
              <div><b>定向修复 ≤ 2 轮</b><small>只修失败点，不重写整篇；仍失败明确报错</small></div>
            </div>
            <ChevronRight :size="15" class="output-arrow" />
            <div class="output-step is-final">
              <FileText :size="15" />
              <div><b>note.md</b><small>正文 + 父/根 ID · 分支引用 · 分支问题</small></div>
            </div>
            <ChevronRight :size="15" class="output-arrow" />
            <div class="output-step is-final">
              <Route :size="15" />
              <div><b>agent-run.json</b><small>真实 turns · phases · compaction · usage · duration</small></div>
            </div>
          </div>
        </section>
      </div>

      <div class="eval-strip">
        <div class="eval-head">
          <span class="layer-no">06</span>
          <div><b>评测与回归</b><small>改引擎前先过这些检查</small></div>
        </div>
        <div class="eval-cards">
          <div class="eval-card">
            <b>契约单测</b>
            <span>标题长度、篇幅上限、禁止小节、工具白名单、代码围栏、年份归一</span>
          </div>
          <div class="eval-card">
            <b>模拟 LLM 循环测试</b>
            <span>429 重试、白名单拦截 bash、事实契约打回修复、上下文压缩、真实 phases/compacted</span>
          </div>
          <div class="eval-card is-accent">
            <b>真实问题实跑</b>
            <span>“找地址”6 回合 / 4.7 万 prompt tokens；解释选段与机制深挖的自动化基线待接</span>
          </div>
        </div>
      </div>

      <footer class="arch-legend">
        <span><i class="dot is-blue" />契约 / 运行时</span>
        <span><i class="dot is-gold" />研究 / 检索</span>
        <span><i class="dot is-green" />短问答</span>
        <span><i class="dot is-red" />旧版问题</span>
        <span class="legend-note">图示：ProductionArchitecture.vue · 运行时：agent_runtime.rs · 契约：note_engine.rs</span>
      </footer>
    </div>
  </div>
</template>

<style scoped>
.architecture-shell {
  display: flex;
  flex-direction: column;
  gap: 10px;
  height: 100%;
  min-height: 0;
  padding: 16px 24px 30px;
  overflow: auto;
  color: var(--ink-2);
  background: var(--paper);
  font-family: var(--sans);
}

.arch-head {
  display: flex;
  flex-wrap: wrap;
  align-items: flex-end;
  justify-content: space-between;
  gap: 16px;
  flex: none;
}

.arch-head-copy h1 {
  margin: 4px 0 4px;
  color: var(--ink);
  font-family: var(--serif);
  font-size: 27px;
  font-weight: 500;
  line-height: 1.25;
}

.arch-head-copy p {
  max-width: 720px;
  margin: 0;
  color: var(--ink-3);
  font-size: 12.5px;
  line-height: 1.7;
}

.arch-viewswitch {
  display: inline-flex;
  padding: 3px;
  border: 1px solid var(--line);
  border-radius: 8px;
  background: var(--surface);
}

.arch-viewswitch button {
  padding: 6px 12px;
  border: 0;
  border-radius: 5px;
  background: transparent;
  color: var(--ink-3);
  font: 500 11.5px/1.4 var(--sans);
  cursor: pointer;
}

.arch-viewswitch button.is-on {
  background: color-mix(in srgb, var(--blue) 10%, transparent);
  color: var(--blue);
}

/* ---------- 新版架构画布 ---------- */
.new-wrap {
  display: flex;
  flex-direction: column;
  gap: 9px;
  min-width: 0;
}

.arch-canvas {
  position: relative;
  display: flex;
  flex-direction: column;
  gap: 0;
  padding: 13px;
  border: 1px solid var(--line);
  border-radius: 14px;
  background-color: var(--surface);
  background-image: radial-gradient(color-mix(in srgb, var(--ink) 9%, transparent) 1px, transparent 1px);
  background-size: 18px 18px;
}

.arch-layer {
  display: grid;
  grid-template-columns: 108px minmax(0, 1fr);
  gap: 12px;
  align-items: stretch;
}

.layer-rail {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 3px;
  padding: 9px 10px;
  border-left: 2px solid var(--line-2);
  border-radius: 8px;
  background: color-mix(in srgb, var(--ink) 3%, transparent);
}

.layer-rail.is-accent {
  border-left-color: var(--blue);
  background: color-mix(in srgb, var(--blue) 7%, transparent);
}

.layer-no {
  display: inline-grid;
  place-items: center;
  width: 24px;
  height: 20px;
  border-radius: 5px;
  background: var(--surface);
  color: var(--blue);
  font: 600 9.5px/1 var(--mono);
}

.layer-rail b {
  color: var(--ink);
  font-size: 12px;
  font-weight: 600;
  line-height: 1.35;
}

.layer-rail small {
  color: var(--ink-3);
  font-size: 9.5px;
  line-height: 1.45;
}

.layer-body {
  min-width: 0;
  padding: 9px 10px;
  border: 1px solid var(--line);
  border-radius: 10px;
  background: color-mix(in srgb, var(--surface) 92%, var(--paper));
}

.layer-connector {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 0;
  height: 20px;
  margin-left: 114px;
  color: var(--ink-3);
}

.connector-line {
  width: 1px;
  height: 9px;
  background: var(--line-2);
}

.layer-connector.is-bidirectional {
  flex-direction: row;
  justify-content: center;
  gap: 10px;
  height: 24px;
}

.layer-connector.is-bidirectional .connector-line {
  width: 1px;
  height: 14px;
}

.bidir-label {
  color: var(--ink-3);
  font-size: 9.5px;
  white-space: nowrap;
}

/* 01 入口 */
.entry-body {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 10px 16px;
}

.entry-list {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}

.entry-chip {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  padding: 5px 9px;
  border: 1px solid var(--line);
  border-radius: 7px;
  background: var(--surface);
  color: var(--ink-2);
  font-size: 11px;
  font-weight: 500;
}

.entry-chip svg {
  color: var(--blue);
}

.layer-note {
  flex: 1 1 260px;
  margin: 0;
  color: var(--ink-3);
  font-size: 10.5px;
  line-height: 1.6;
}

.layer-note b {
  color: var(--ink-2);
  font-weight: 600;
}

/* 02 契约 */
.contract-grid {
  display: grid;
  grid-template-columns: repeat(5, minmax(0, 1fr));
  gap: 7px;
}

.contract-card {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 4px;
  min-width: 0;
  padding: 6px 9px;
  border: 1px solid var(--line);
  border-radius: 8px;
  background: var(--surface);
  color: var(--ink-2);
  text-align: left;
  cursor: pointer;
  transition: border-color 0.12s ease, background-color 0.12s ease;
}

.contract-card:hover {
  border-color: color-mix(in srgb, var(--blue) 35%, var(--line));
}

.contract-card.is-selected {
  border-color: color-mix(in srgb, var(--blue) 55%, var(--line));
  background: color-mix(in srgb, var(--blue) 7%, var(--surface));
}

.contract-top {
  display: flex;
  flex-direction: column;
  gap: 2px;
  min-width: 0;
}

.contract-top b {
  color: var(--ink);
  font-size: 12px;
  font-weight: 600;
  line-height: 1.35;
}

.contract-card code {
  overflow: hidden;
  max-width: 100%;
  color: var(--blue);
  font: 500 9px/1.3 var(--mono);
  text-overflow: ellipsis;
  white-space: nowrap;
}

.contract-card small {
  color: var(--ink-3);
  font-size: 9.5px;
  line-height: 1.45;
}

.contract-inspector {
  margin-top: 7px;
  padding: 8px 11px;
  border-left: 2px solid color-mix(in srgb, var(--blue) 60%, transparent);
  border-radius: 0 8px 8px 0;
  background: color-mix(in srgb, var(--blue) 5%, transparent);
}

.inspector-head {
  display: flex;
  flex-wrap: wrap;
  align-items: baseline;
  gap: 7px;
  margin-bottom: 6px;
}

.inspector-dot {
  align-self: center;
  width: 6px;
  height: 6px;
  border-radius: 50%;
  background: var(--blue);
}

.inspector-head b {
  color: var(--ink);
  font-size: 12px;
  font-weight: 600;
}

.inspector-head code {
  color: var(--blue);
  font: 500 10px/1.3 var(--mono);
}

.inspector-head em {
  margin-left: auto;
  color: var(--ink-3);
  font-size: 9.5px;
  font-style: normal;
}

.contract-inspector dl {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 5px 18px;
  margin: 0;
}

.contract-inspector dl div {
  display: grid;
  grid-template-columns: 52px minmax(0, 1fr);
  gap: 8px;
  align-items: baseline;
}

.contract-inspector dt {
  color: var(--ink-3);
  font-size: 10px;
}

.contract-inspector dd {
  margin: 0;
  color: var(--ink-2);
  font-size: 10.5px;
  line-height: 1.55;
}

/* 03 运行时 */
.runtime-layer .layer-body {
  padding: 0;
  border-color: color-mix(in srgb, var(--blue) 32%, var(--line));
  background: var(--surface);
  overflow: hidden;
}

.runtime-body {
  display: grid;
  grid-template-columns: minmax(0, 1.7fr) minmax(220px, 0.9fr);
}

.runtime-main {
  display: flex;
  flex-direction: column;
  gap: 0;
  padding: 11px 12px 10px;
  min-width: 0;
}

.loop-flow {
  display: flex;
  align-items: stretch;
  gap: 6px;
}

.loop-step {
  position: relative;
  display: flex;
  flex: 1 1 0;
  flex-direction: column;
  align-items: flex-start;
  gap: 2px;
  min-width: 0;
  padding: 7px 9px 7px;
  border: 1px solid var(--line);
  border-radius: 9px;
  background: color-mix(in srgb, var(--ink) 2%, var(--surface));
}

.loop-step-icon {
  display: inline-grid;
  place-items: center;
  width: 24px;
  height: 24px;
  margin-bottom: 1px;
  border-radius: 7px;
  background: color-mix(in srgb, var(--blue) 10%, transparent);
  color: var(--blue);
}

.loop-step-no {
  position: absolute;
  top: 8px;
  right: 8px;
  color: var(--ink-3);
  font: 500 9px/1 var(--mono);
}

.loop-step b {
  color: var(--ink);
  font-size: 11.5px;
  font-weight: 600;
  line-height: 1.35;
}

.loop-step small {
  color: var(--ink-3);
  font-size: 9.5px;
  line-height: 1.4;
}

.loop-arrow {
  flex: none;
  align-self: center;
  color: var(--ink-3);
  opacity: 0.6;
}

.loop-return {
  position: relative;
  display: flex;
  justify-content: center;
  padding: 0 0 2px;
}

.loop-return-line {
  position: absolute;
  top: 0;
  right: 12%;
  left: 12%;
  height: 11px;
  border: 1px solid var(--line-2);
  border-top: 0;
  border-radius: 0 0 10px 10px;
}

.loop-return-tag {
  position: relative;
  display: inline-flex;
  align-items: center;
  gap: 5px;
  margin-top: 5px;
  padding: 2px 8px;
  border: 1px solid var(--line);
  border-radius: 999px;
  background: var(--surface);
  color: var(--ink-3);
  font-size: 9.5px;
  white-space: nowrap;
}

.loop-exit {
  display: flex;
  align-items: center;
  gap: 6px;
  margin-top: 2px;
  padding: 6px 9px;
  border: 1px dashed color-mix(in srgb, var(--green) 45%, var(--line));
  border-radius: 8px;
  color: var(--ink-2);
  font-size: 10.5px;
  line-height: 1.5;
}

.loop-exit svg {
  flex: none;
  color: var(--green);
}

.runtime-modules {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 5px;
  margin-top: 7px;
}

.modules-label {
  margin-right: 2px;
  color: var(--ink-3);
  font-size: 9.5px;
  letter-spacing: 0.04em;
}

.module-chip {
  display: inline-flex;
  align-items: baseline;
  gap: 5px;
  padding: 3px 7px;
  border: 1px solid var(--line);
  border-radius: 6px;
  color: var(--ink-3);
  font: 500 10px/1.35 var(--mono);
}

.module-chip small {
  font: 400 9px/1.3 var(--sans);
}

.module-chip.is-on {
  border-color: color-mix(in srgb, var(--blue) 30%, var(--line));
  background: color-mix(in srgb, var(--blue) 5%, transparent);
  color: var(--blue);
}

.guardrails {
  display: flex;
  flex-direction: column;
  gap: 8px;
  min-width: 0;
  padding: 10px 12px;
  border-left: 1px solid var(--line);
  background: color-mix(in srgb, var(--ink) 2%, var(--surface));
}

.guardrails-head {
  display: flex;
  align-items: center;
  gap: 6px;
  color: var(--ink);
  font-size: 11.5px;
  font-weight: 600;
}

.guardrails-head svg {
  color: var(--blue);
}

.guardrail-list {
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.guardrail-row {
  display: flex;
  align-items: center;
  gap: 6px;
  color: var(--ink-3);
  font-size: 10px;
  line-height: 1.4;
}

.guardrail-row svg {
  flex: none;
}

.guardrail-row span {
  flex: none;
}

.guardrail-row b {
  margin-left: auto;
  color: var(--ink-2);
  font: 500 9.5px/1.3 var(--mono);
  text-align: right;
}

.guardrail-foot {
  display: flex;
  align-items: flex-start;
  gap: 5px;
  margin-top: auto;
  padding-top: 7px;
  border-top: 1px solid var(--line);
  color: var(--ink-3);
  font-size: 9.5px;
  line-height: 1.5;
}

.guardrail-foot svg {
  flex: none;
  margin-top: 1px;
  color: var(--green);
}

/* 04 能力层 */
.capability-grid {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 9px;
  padding: 0;
  border: 0;
  background: transparent;
}

.cap-card {
  display: flex;
  flex-direction: column;
  gap: 6px;
  min-width: 0;
  padding: 8px 11px;
  border: 1px solid var(--line);
  border-radius: 10px;
  background: color-mix(in srgb, var(--surface) 92%, var(--paper));
}

.cap-card header {
  display: flex;
  align-items: center;
  gap: 7px;
}

.cap-icon {
  display: inline-grid;
  flex: none;
  place-items: center;
  width: 24px;
  height: 24px;
  border-radius: 7px;
  background: color-mix(in srgb, var(--blue) 10%, transparent);
  color: var(--blue);
}

.cap-card header div {
  display: flex;
  flex-direction: column;
  min-width: 0;
  gap: 1px;
}

.cap-card header b {
  color: var(--ink);
  font-size: 12px;
  font-weight: 600;
}

.cap-card header code {
  overflow: hidden;
  color: var(--ink-3);
  font: 500 9px/1.3 var(--mono);
  text-overflow: ellipsis;
  white-space: nowrap;
}

.cap-card ul {
  display: flex;
  flex-direction: column;
  gap: 2px;
  margin: 0;
  padding: 0;
  list-style: none;
}

.cap-card li {
  position: relative;
  padding-left: 11px;
  color: var(--ink-2);
  font-size: 10px;
  line-height: 1.5;
}

.cap-card li::before {
  position: absolute;
  top: 6px;
  left: 2px;
  width: 3px;
  height: 3px;
  border-radius: 50%;
  background: var(--blue);
  content: "";
}

/* 05 验收与产物 */
.output-body {
  display: flex;
  flex-wrap: wrap;
  align-items: stretch;
  gap: 6px;
  padding: 7px 8px;
}

.output-step {
  display: flex;
  flex: 1 1 180px;
  align-items: flex-start;
  gap: 7px;
  min-width: 0;
  padding: 7px 9px;
  border: 1px solid var(--line);
  border-radius: 8px;
  background: var(--surface);
}

.output-step > svg {
  flex: none;
  margin-top: 1px;
  color: var(--ink-3);
}

.output-step b {
  display: block;
  color: var(--ink);
  font-size: 11px;
  font-weight: 600;
  line-height: 1.4;
}

.output-step small {
  display: block;
  margin-top: 1px;
  color: var(--ink-3);
  font-size: 9.5px;
  line-height: 1.45;
}

.output-step.is-repair {
  border-color: color-mix(in srgb, var(--gold) 35%, var(--line));
}

.output-step.is-repair > svg {
  color: var(--gold);
}

.output-step.is-final {
  border-color: color-mix(in srgb, var(--green) 32%, var(--line));
  background: color-mix(in srgb, var(--green) 4%, var(--surface));
}

.output-step.is-final > svg {
  color: var(--green);
}

.output-arrow {
  flex: none;
  align-self: center;
  color: var(--ink-3);
  opacity: 0.55;
}

/* 06 评测 */
.eval-strip {
  display: grid;
  grid-template-columns: 150px minmax(0, 1fr);
  gap: 10px;
  padding: 9px 12px;
  border: 1px solid var(--line);
  border-radius: 12px;
  background: var(--surface);
}

.eval-head {
  display: flex;
  align-items: flex-start;
  gap: 7px;
}

.eval-head div {
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.eval-head b {
  color: var(--ink);
  font-size: 12px;
  font-weight: 600;
}

.eval-head small {
  color: var(--ink-3);
  font-size: 9.5px;
  line-height: 1.4;
}

.eval-cards {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 8px;
}

.eval-card {
  display: flex;
  flex-direction: column;
  gap: 3px;
  padding: 6px 9px;
  border: 1px solid var(--line);
  border-radius: 8px;
}

.eval-card.is-accent {
  border-color: color-mix(in srgb, var(--blue) 30%, var(--line));
  background: color-mix(in srgb, var(--blue) 4%, transparent);
}

.eval-card b {
  color: var(--ink);
  font-size: 11px;
  font-weight: 600;
}

.eval-card span {
  color: var(--ink-3);
  font-size: 10px;
  line-height: 1.5;
}

.arch-legend {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 14px;
  color: var(--ink-3);
  font-size: 10px;
}

.arch-legend span {
  display: inline-flex;
  align-items: center;
  gap: 5px;
}

.dot {
  width: 7px;
  height: 7px;
  border-radius: 50%;
}

.dot.is-blue { background: var(--blue); }
.dot.is-gold { background: var(--gold); }
.dot.is-green { background: var(--green); }
.dot.is-red { background: var(--red); }

.arch-legend .legend-note {
  margin-left: auto;
  color: var(--ink-3);
  font-family: var(--mono);
  font-size: 9.5px;
}

/* ---------- 旧版对照 ---------- */
.old-wrap {
  display: flex;
  flex-direction: column;
  gap: 12px;
  min-width: 0;
}

.old-banner {
  display: flex;
  align-items: flex-start;
  gap: 10px;
  padding: 12px 14px;
  border: 1px solid color-mix(in srgb, var(--red) 30%, var(--line));
  border-radius: 12px;
  background: color-mix(in srgb, var(--red) 6%, var(--surface));
  color: var(--red);
}

.old-banner b {
  font-size: 13px;
  font-weight: 600;
}

.old-banner p {
  margin: 4px 0 0;
  color: var(--ink-2);
  font-size: 11px;
  line-height: 1.6;
}

.old-diagram {
  display: flex;
  flex-direction: column;
  gap: 0;
  padding: 16px;
  border: 1px dashed var(--line-2);
  border-radius: 12px;
  background: color-mix(in srgb, var(--ink) 2%, var(--surface));
}

.old-layer {
  display: grid;
  grid-template-columns: 86px minmax(0, 1fr);
  gap: 12px;
}

.old-layer-rail {
  display: flex;
  flex-direction: column;
  gap: 2px;
  padding: 9px 8px;
  border-left: 2px solid color-mix(in srgb, var(--red) 45%, var(--line-2));
  border-radius: 7px;
  background: color-mix(in srgb, var(--red) 4%, transparent);
}

.old-layer-rail span {
  color: var(--red);
  font: 600 9.5px/1 var(--mono);
}

.old-layer-rail b {
  color: var(--ink-2);
  font-size: 11.5px;
  font-weight: 600;
}

.old-layer-body {
  display: grid;
  gap: 8px;
  padding: 9px;
  border: 1px solid var(--line);
  border-radius: 9px;
  background: var(--surface);
}

.old-loop-grid {
  grid-template-columns: repeat(2, minmax(0, 1fr));
}

.old-node {
  display: flex;
  align-items: flex-start;
  gap: 8px;
  padding: 8px 10px;
  border: 1px solid var(--line);
  border-radius: 8px;
  background: color-mix(in srgb, var(--surface) 94%, var(--paper));
}

.old-node.is-bad {
  border-color: color-mix(in srgb, var(--red) 26%, var(--line));
}

.old-node > svg {
  flex: none;
  margin-top: 1px;
  color: var(--ink-3);
}

.old-node.is-bad > svg {
  color: var(--red);
}

.old-node b {
  display: block;
  color: var(--ink);
  font-size: 11.5px;
  font-weight: 600;
  line-height: 1.4;
}

.old-node small {
  display: block;
  margin-top: 2px;
  color: var(--ink-3);
  font-size: 9.5px;
  line-height: 1.45;
}

.old-down {
  align-self: center;
  margin: 4px 0 4px 98px;
  color: var(--ink-3);
  opacity: 0.6;
}

.old-symptoms {
  padding: 11px 14px;
  border: 1px solid var(--line);
  border-radius: 10px;
  background: var(--surface);
}

.old-symptoms-head {
  display: flex;
  align-items: center;
  gap: 6px;
  margin-bottom: 5px;
  color: var(--red);
  font-size: 11.5px;
  font-weight: 600;
}

.old-symptoms ul {
  display: flex;
  flex-direction: column;
  gap: 3px;
  margin: 0;
  padding-left: 16px;
  color: var(--ink-3);
  font-size: 10.5px;
  line-height: 1.6;
}

.old-compare {
  padding: 13px 14px;
  border: 1px solid var(--line);
  border-radius: 10px;
  background: var(--surface);
}

.old-compare-head {
  display: flex;
  align-items: baseline;
  gap: 8px;
  margin-bottom: 8px;
}

.old-compare-head b {
  color: var(--ink);
  font-size: 12.5px;
  font-weight: 600;
}

.old-compare-head small {
  color: var(--ink-3);
  font-size: 10px;
}

.old-compare-table {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 8px;
}

.old-compare-row {
  display: flex;
  flex-direction: column;
  gap: 4px;
  padding: 9px 10px;
  border: 1px solid var(--line);
  border-radius: 8px;
}

.old-compare-row > b {
  color: var(--ink);
  font-size: 11px;
  font-weight: 600;
}

.old-compare-row p {
  display: flex;
  align-items: flex-start;
  gap: 5px;
  margin: 0;
  font-size: 10px;
  line-height: 1.55;
}

.old-compare-row p svg {
  flex: none;
  margin-top: 2px;
}

.old-compare-row .is-old {
  color: var(--ink-3);
  text-decoration: line-through;
  text-decoration-color: color-mix(in srgb, var(--red) 40%, transparent);
}

.old-compare-row .is-old svg {
  color: var(--red);
}

.old-compare-row .is-new {
  color: var(--ink-2);
}

.old-compare-row .is-new svg {
  color: var(--green);
}

/* ---------- 响应式 ---------- */
@media (max-width: 1280px) {
  .capability-grid {
    grid-template-columns: 1fr;
  }
  .old-compare-table {
    grid-template-columns: 1fr;
  }
}

@media (max-width: 1120px) {
  .contract-grid {
    grid-template-columns: repeat(3, minmax(0, 1fr));
  }
  .runtime-body {
    grid-template-columns: 1fr;
  }
  .guardrails {
    border-top: 1px solid var(--line);
    border-left: 0;
  }
  .guardrail-list {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 4px 14px;
  }
  .guardrail-foot {
    margin-top: 4px;
  }
  .eval-strip {
    grid-template-columns: 1fr;
  }
}

@media (max-width: 900px) {
  .architecture-shell {
    padding: 14px 12px 30px;
  }
  .arch-head-copy h1 {
    font-size: 24px;
  }
  .arch-layer,
  .old-layer {
    grid-template-columns: 1fr;
  }
  .layer-rail,
  .old-layer-rail {
    flex-direction: row;
    align-items: center;
    gap: 8px;
    padding: 6px 9px;
  }
  .layer-rail small,
  .old-layer-rail small {
    margin-left: auto;
  }
  .layer-connector {
    margin-left: 0;
  }
  .loop-flow {
    flex-wrap: wrap;
  }
  .loop-step {
    flex: 1 1 44%;
  }
  .loop-arrow {
    display: none;
  }
  .contract-grid,
  .contract-inspector dl,
  .eval-cards,
  .old-loop-grid {
    grid-template-columns: 1fr;
  }
  .old-down {
    margin-left: 0;
  }
  .output-arrow {
    display: none;
  }
  .arch-legend .legend-note {
    margin-left: 0;
  }
}

@media (max-width: 520px) {
  .loop-step {
    flex-basis: 100%;
  }
  .old-pain-grid {
    grid-template-columns: 1fr;
  }
}
</style>
