<script setup lang="ts">
import { computed, ref } from 'vue'
import {
  ArrowRight,
  Check,
  CircleAlert,
  Cpu,
  FileCheck2,
  GitBranch,
  Layers,
  Route,
  ShieldCheck,
  TriangleAlert,
  Wrench,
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
    id: 'deep',
    name: '讲清选段 / 深挖分支',
    kind: 'expand_explain · expand_deep',
    who: '知识拓展 · 选中原文追问 / 机制解释',
    tools: '文件读写 / 目录 / 受控抓取 / 联网检索 · 无 bash / 无 MCP',
    budget: '12 回合 · 50 万 prompt tokens · 单工具 ≤ 3 次 · 3 分钟',
    output: 'note.md 聚焦笔记（≤ 5000 / ≤ 8000 字）',
    check: '标题 ≤ 24 字 · 事实/推断/待核实分开 · 深挖时才要求“可以怎么用”',
    tone: 'rose',
  },
]

const activeContract = computed(
  () => contracts.find((item) => item.id === selectedContract.value) ?? contracts[0],
)

const pipelineSteps = [
  { label: '入口任务', detail: '成稿 / 技术 / 白板 / 拓展', icon: Route },
  { label: '任务契约', detail: '身份 · 工具 · 预算 · 验收', icon: FileCheck2 },
  { label: '共享运行时', detail: '循环 · 压缩 · 限次 · 取消', icon: Cpu },
  { label: 'Provider 层', detail: '工具调用 · 重试 · 超时', icon: Layers },
  { label: '校验与入库', detail: '修复 ≤ 2 次 · 血缘 · 事件', icon: ShieldCheck },
]

const oldPainPoints = [
  { title: '身份错位', before: 'ZCode 编码子代理人设 + “NEVER create files”', after: '中文笔记编辑人设 + 明确 note.md 交付契约' },
  { title: '单一产出', before: '所有任务只产 note.md，问地址也写长综述', after: '5 种输出契约，事实问答强制短答案' },
  { title: '预算事后判死', before: '无上下文管理，烧完 token 整单失败', after: '上下文截断 + 自动压缩 + 实时预算门' },
  { title: '工具不设限', before: '固定全量工具；bash 无超时；抓取自写一份', after: '按契约白名单、工具级限次、bash 20s、复用受控抓取' },
  { title: '网络无重试', before: 'chat_tools 一次失败即终止长任务', after: '429/5xx/超时退避重试，保留已完成回合' },
  { title: '假日志 / 无评测', before: 'phases 写死、compacted 恒为 0，测试只测边角', after: '真实 turns/phases/compaction + 模拟 LLM 循环与契约回归测试' },
]

const oldFlow = [
  { label: 'ZCode general-purpose', sub: '编码代理系统提示', bad: true },
  { label: '固定 NOTE_OUTPUT_CONTRACT', sub: '写死 note.md', bad: true },
  { label: '手写 while 循环 ×4', sub: '各写各的，无共享状态机', bad: true },
  { label: '全量工具', sub: 'bash / fetch / MCP 无按任务裁剪', bad: true },
  { label: 'messages 无限追加', sub: '无压缩，compacted 恒为 0', bad: true },
  { label: '仅检查 ``` 奇偶', sub: '输出质量无校验', bad: false },
]
</script>

<template>
  <div class="architecture-shell">
    <header class="prod-page-head architecture-page-head">
      <div class="architecture-page-copy">
        <div class="prod-eyebrow">引擎 / 架构</div>
        <h1>共享 Agent 运行时</h1>
        <p>引擎从 ZCode 编码子代理照搬的单循环，重构为“任务契约 + 共享有界运行时 + 输出验收 + 评测门禁”。</p>
      </div>
      <div class="prod-page-actions architecture-page-actions">
        <div class="architecture-viewswitch" role="tablist" aria-label="引擎图版本">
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

    <div v-if="view === 'old'" class="engine-old" aria-label="旧版引擎示意图">
      <div class="old-banner">
        <CircleAlert :size="16" />
        <div>
          <b>旧版引擎图（2026-12 之前，已废弃，仅作对照）</b>
          <p>照搬 ZCode general-purpose 子代理的编码提示与单循环；后续只靠叠加 user 提示词修修补补。</p>
        </div>
      </div>

      <div class="old-flow">
        <div v-for="(step, index) in oldFlow" :key="step.label" class="old-step">
          <div class="old-step-box" :class="{ 'is-bad': step.bad }">
            <span class="old-step-index">{{ String(index + 1).padStart(2, '0') }}</span>
            <b>{{ step.label }}</b>
            <small>{{ step.sub }}</small>
          </div>
          <ArrowRight v-if="index < oldFlow.length - 1" :size="15" class="old-arrow" />
        </div>
      </div>

      <div class="old-pain-grid">
        <article v-for="item in oldPainPoints" :key="item.title" class="old-pain-card">
          <div class="old-pain-head"><TriangleAlert :size="13" /><b>{{ item.title }}</b></div>
          <p class="old-pain-before">{{ item.before }}</p>
          <p class="old-pain-after"><Check :size="12" /><span>{{ item.after }}</span></p>
        </article>
      </div>

      <div class="old-footnote">
        旧版不是“模型不行”，而是把编码代理的身份、单产出契约和无约束循环套到了读中问答与笔记生成上；新版逐项替换为可执行的契约和运行时规则。
      </div>
    </div>

    <div v-else class="engine-new" aria-label="新版引擎架构图">
      <section class="new-pipeline" aria-label="新版引擎主链路">
        <template v-for="(step, index) in pipelineSteps" :key="step.label">
          <div class="pipeline-node">
            <span class="pipeline-icon"><component :is="step.icon" :size="16" /></span>
            <b>{{ step.label }}</b>
            <small>{{ step.detail }}</small>
          </div>
          <ArrowRight v-if="index < pipelineSteps.length - 1" :size="16" class="pipeline-arrow" />
        </template>
      </section>

      <div class="engine-new-grid">
        <section class="new-block contracts-block">
          <div class="new-block-head">
            <span class="block-no">01</span>
            <div><b>任务契约</b><small>显式声明，不再靠长提示词猜</small></div>
          </div>
          <div class="contract-list" role="listbox" aria-label="任务契约">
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
              <span class="contract-card-top">
                <b>{{ item.name }}</b>
                <code>{{ item.kind }}</code>
              </span>
              <small>{{ item.who }}</small>
            </button>
          </div>
          <div class="contract-detail" :class="`tone-${activeContract.tone}`">
            <dl>
              <div><dt>可用工具</dt><dd>{{ activeContract.tools }}</dd></div>
              <div><dt>预算</dt><dd>{{ activeContract.budget }}</dd></div>
              <div><dt>产出</dt><dd>{{ activeContract.output }}</dd></div>
              <div><dt>验收</dt><dd>{{ activeContract.check }}</dd></div>
            </dl>
          </div>
        </section>

        <section class="new-block runtime-block">
          <div class="new-block-head">
            <span class="block-no">02</span>
            <div><b>共享 Agent 运行时</b><small>一套状态机承载所有循环</small></div>
          </div>
          <div class="runtime-loop" role="list" aria-label="共享运行时回路">
            <div class="loop-chip"><span>1</span>轮次 / 壁钟检查</div>
            <ArrowRight :size="13" />
            <div class="loop-chip is-accent"><span>2</span>上下文压缩</div>
            <ArrowRight :size="13" />
            <div class="loop-chip"><span>3</span>Provider 调用</div>
            <ArrowRight :size="13" />
            <div class="loop-chip is-accent"><span>4</span>工具白名单 / 限次</div>
            <ArrowRight :size="13" />
            <div class="loop-chip"><span>5</span>真实事件记录</div>
            <ArrowRight :size="13" />
            <div class="loop-chip is-good"><span>6</span>输出校验 / 修复</div>
          </div>
          <div class="runtime-cards">
            <article>
              <span><Layers :size="13" />上下文管理</span>
              <p>字符预算 + 旧工具结果截断 + 整组淘汰；压缩次数写入 <code>compacted</code>。</p>
            </article>
            <article>
              <span><Wrench :size="13" />工具策略</span>
              <p>契约白名单在运行时二次拦截；单工具与总调用双上限；bash 20 秒超时；抓取走受控 <code>web_fetch</code>。</p>
            </article>
            <article>
              <span><ShieldCheck :size="13" />预算与取消</span>
              <p>轮次、prompt token、壁钟、工具次数四重上限；取消即时生效；超限给出明确 stop_reason。</p>
            </article>
            <article>
              <span><GitBranch :size="13" />接入模块</span>
              <p>note_engine（成稿 / 技术 / 白板 / 拓展）、trace_agent、cite_agent 已收敛；问笔记保留专用检索合成管线，共用 Provider 重试与超时。</p>
            </article>
          </div>
        </section>

        <section class="new-block output-block">
          <div class="new-block-head">
            <span class="block-no">03</span>
            <div><b>Provider + 输出验收</b><small>失败可恢复，产出有约束</small></div>
          </div>
          <div class="output-card">
            <b>Provider 层</b>
            <p>OpenAI 兼容工具调用；429 / 5xx / 超时的退避重试保留已完成回合；单请求 120 秒超时；取消会中止响应体读取。</p>
          </div>
          <div class="output-card">
            <b>任务验收</b>
            <p>标题上限、正文字数、代码围栏、事实问答题禁止完整笔记小节；失败只发定向修复提示，最多 2 轮，不重写整篇。</p>
          </div>
          <div class="output-card">
            <b>产物与血缘</b>
            <p><code>note.md</code> 正文；拓展子笔记写入父/根 ID、分支引用、引用块与问题；<code>agent-run.json</code> 记录真实 turns、phases、compaction 与 usage。</p>
          </div>
        </section>
      </div>

      <section class="new-eval" aria-label="评测与回归">
        <div class="new-block-head">
          <span class="block-no">04</span>
          <div><b>评测与回归</b><small>改引擎前先过这些检查</small></div>
        </div>
        <div class="eval-grid">
          <div><b>契约单测</b><span>标题长度、篇幅上限、禁止小节、工具白名单</span></div>
          <div><b>模拟 LLM 循环测试</b><span>429 重试、工具限次、自动修复、上下文压缩</span></div>
          <div><b>真实问题实跑</b><span>本轮“找地址”6 回合 / 4.7 万 prompt tokens；其余用例待接自动化基线</span></div>
        </div>
      </section>
    </div>
  </div>
</template>

<style scoped>
.architecture-shell {
  --arch-blue: var(--blue);
  --arch-blue-soft: color-mix(in srgb, var(--blue) 10%, transparent);
  display: flex;
  flex-direction: column;
  gap: 16px;
  height: 100%;
  min-height: 0;
  padding: 20px 24px 40px;
  overflow: auto;
  color: var(--ink-2);
  background: var(--paper);
  font-family: var(--sans);
}

.architecture-page-head {
  display: flex;
  flex-wrap: wrap;
  align-items: flex-end;
  justify-content: space-between;
  gap: 16px;
  flex: none;
}

.architecture-page-copy h1 {
  margin: 6px 0 6px;
  color: var(--ink);
  font-family: var(--serif);
  font-size: 30px;
  font-weight: 500;
  line-height: 1.25;
}

.architecture-page-copy p {
  max-width: 720px;
  margin: 0;
  color: var(--ink-3);
  font-size: 12.5px;
  line-height: 1.7;
}

.architecture-viewswitch {
  display: inline-flex;
  padding: 3px;
  border: 1px solid var(--line);
  border-radius: 8px;
  background: var(--surface);
}

.architecture-viewswitch button {
  padding: 6px 12px;
  border: 0;
  border-radius: 5px;
  background: transparent;
  color: var(--ink-3);
  font: 500 11.5px/1.4 var(--sans);
  cursor: pointer;
}

.architecture-viewswitch button.is-on {
  background: var(--arch-blue-soft);
  color: var(--arch-blue);
}

.engine-new,
.engine-old {
  display: flex;
  flex-direction: column;
  gap: 16px;
  min-width: 0;
}

.new-pipeline {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 12px 14px;
  border: 1px solid var(--line);
  border-radius: 10px;
  background: var(--surface);
  overflow-x: auto;
}

.pipeline-node {
  display: grid;
  grid-template-columns: 28px minmax(0, 1fr);
  grid-template-rows: auto auto;
  flex: 1 1 0;
  min-width: 150px;
  column-gap: 8px;
}

.pipeline-icon {
  display: grid;
  grid-row: 1 / 3;
  place-items: center;
  width: 28px;
  height: 28px;
  border-radius: 7px;
  background: var(--arch-blue-soft);
  color: var(--arch-blue);
}

.pipeline-node b {
  color: var(--ink);
  font-size: 12px;
  font-weight: 600;
}

.pipeline-node small {
  color: var(--ink-3);
  font-size: 10px;
}

.pipeline-arrow {
  flex: none;
  color: var(--ink-3);
  opacity: 0.55;
}

.engine-new-grid {
  display: grid;
  grid-template-columns: minmax(280px, 1.05fr) minmax(360px, 1.45fr) minmax(260px, 0.9fr);
  gap: 14px;
  align-items: start;
}

.new-block {
  display: flex;
  flex-direction: column;
  gap: 12px;
  min-width: 0;
  padding: 14px;
  border: 1px solid var(--line);
  border-radius: 10px;
  background: var(--surface);
}

.new-block-head {
  display: flex;
  align-items: center;
  gap: 9px;
}

.block-no {
  display: grid;
  place-items: center;
  width: 26px;
  height: 24px;
  border-radius: 6px;
  background: var(--arch-blue-soft);
  color: var(--arch-blue);
  font: 600 10px/1 var(--mono);
}

.new-block-head div {
  display: flex;
  flex-direction: column;
  gap: 1px;
}

.new-block-head b {
  color: var(--ink);
  font-size: 13px;
  font-weight: 600;
}

.new-block-head small {
  color: var(--ink-3);
  font-size: 10.5px;
}

.contract-list {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 7px;
}

.contract-card {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 4px;
  min-width: 0;
  padding: 9px 10px;
  border: 1px solid var(--line);
  border-radius: 8px;
  background: transparent;
  color: var(--ink-2);
  text-align: left;
  cursor: pointer;
}

.contract-card:hover {
  border-color: color-mix(in srgb, var(--arch-blue) 35%, var(--line));
}

.contract-card.is-selected {
  border-color: color-mix(in srgb, var(--arch-blue) 55%, var(--line));
  background: var(--arch-blue-soft);
}

.contract-card-top {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 2px;
  min-width: 0;
}

.contract-card-top b {
  color: var(--ink);
  font-size: 12px;
  font-weight: 600;
}

.contract-card code {
  overflow: hidden;
  max-width: 100%;
  color: var(--arch-blue);
  font: 500 9.5px/1.3 var(--mono);
  text-overflow: ellipsis;
  white-space: nowrap;
}

.contract-card small {
  color: var(--ink-3);
  font-size: 10px;
  line-height: 1.45;
}

.contract-detail {
  padding: 10px 11px;
  border-left: 2px solid color-mix(in srgb, var(--arch-blue) 55%, transparent);
  border-radius: 0 7px 7px 0;
  background: color-mix(in srgb, var(--ink) 3%, transparent);
}

.contract-detail dl {
  display: flex;
  flex-direction: column;
  gap: 6px;
  margin: 0;
}

.contract-detail dl div {
  display: grid;
  grid-template-columns: 54px minmax(0, 1fr);
  gap: 8px;
}

.contract-detail dt {
  color: var(--ink-3);
  font-size: 10px;
}

.contract-detail dd {
  margin: 0;
  color: var(--ink-2);
  font-size: 10.5px;
  line-height: 1.55;
}

.runtime-loop {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 5px;
  padding: 10px;
  border: 1px solid var(--line);
  border-radius: 8px;
  background: color-mix(in srgb, var(--ink) 2%, transparent);
}

.runtime-loop > svg {
  color: var(--ink-3);
  opacity: 0.55;
}

.loop-chip {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  padding: 4px 7px;
  border-radius: 6px;
  background: var(--surface);
  color: var(--ink-2);
  font-size: 10px;
  line-height: 1.3;
  white-space: nowrap;
}

.loop-chip span {
  color: var(--ink-3);
  font-family: var(--mono);
  font-size: 9px;
}

.loop-chip.is-accent {
  background: var(--arch-blue-soft);
  color: var(--arch-blue);
}

.loop-chip.is-good {
  background: color-mix(in srgb, var(--green) 10%, transparent);
  color: var(--green);
}

.runtime-cards {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 7px;
}

.runtime-cards article {
  padding: 9px 10px;
  border: 1px solid var(--line);
  border-radius: 8px;
}

.runtime-cards article > span {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  color: var(--ink);
  font-size: 11px;
  font-weight: 600;
}

.runtime-cards p {
  margin: 5px 0 0;
  color: var(--ink-3);
  font-size: 10px;
  line-height: 1.55;
}

code {
  padding: 0 3px;
  border-radius: 3px;
  background: color-mix(in srgb, var(--ink) 5%, transparent);
  font-family: var(--mono);
  font-size: 0.94em;
}

.output-block {
  gap: 8px;
}

.output-card {
  padding: 9px 10px;
  border: 1px solid var(--line);
  border-radius: 8px;
}

.output-card b {
  color: var(--ink);
  font-size: 11.5px;
  font-weight: 600;
}

.output-card p {
  margin: 4px 0 0;
  color: var(--ink-3);
  font-size: 10.5px;
  line-height: 1.6;
}

.new-eval {
  display: flex;
  flex-direction: column;
  gap: 10px;
  padding: 14px;
  border: 1px solid var(--line);
  border-radius: 10px;
  background: var(--surface);
}

.eval-grid {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 8px;
}

.eval-grid div {
  display: flex;
  flex-direction: column;
  gap: 3px;
  padding: 9px 10px;
  border: 1px solid var(--line);
  border-radius: 8px;
}

.eval-grid b {
  color: var(--ink);
  font-size: 11.5px;
  font-weight: 600;
}

.eval-grid span {
  color: var(--ink-3);
  font-size: 10.5px;
  line-height: 1.5;
}

/* Old schematic */
.old-banner {
  display: flex;
  align-items: flex-start;
  gap: 10px;
  padding: 12px 14px;
  border: 1px solid color-mix(in srgb, var(--red) 30%, var(--line));
  border-radius: 10px;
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

.old-flow {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 7px;
  padding: 14px;
  border: 1px dashed var(--line-2);
  border-radius: 10px;
  background: color-mix(in srgb, var(--ink) 2%, transparent);
}

.old-step {
  display: flex;
  align-items: center;
  gap: 7px;
}

.old-step-box {
  display: flex;
  flex-direction: column;
  gap: 2px;
  flex: 1 1 auto;
  min-width: 0;
  padding: 9px 10px;
  border: 1px solid var(--line);
  border-radius: 8px;
  background: var(--surface);
}

.old-step-box.is-bad {
  border-color: color-mix(in srgb, var(--red) 28%, var(--line));
}

.old-step-index {
  color: var(--ink-3);
  font: 500 9px/1 var(--mono);
}

.old-step-box b {
  color: var(--ink);
  font-size: 11px;
  font-weight: 600;
}

.old-step-box small {
  color: var(--ink-3);
  font-size: 9.5px;
  line-height: 1.4;
}

.old-arrow {
  display: none;
}

.old-pain-grid {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 9px;
}

.old-pain-card {
  display: flex;
  flex-direction: column;
  gap: 5px;
  padding: 11px 12px;
  border: 1px solid var(--line);
  border-radius: 9px;
  background: var(--surface);
}

.old-pain-head {
  display: flex;
  align-items: center;
  gap: 5px;
  color: var(--red);
  font-size: 11.5px;
  font-weight: 600;
}

.old-pain-before {
  margin: 0;
  color: var(--ink-3);
  font-size: 10.5px;
  line-height: 1.55;
  text-decoration: line-through;
  text-decoration-color: color-mix(in srgb, var(--red) 40%, transparent);
}

.old-pain-after {
  display: flex;
  align-items: flex-start;
  gap: 5px;
  margin: 0;
  color: var(--ink-2);
  font-size: 10.5px;
  line-height: 1.55;
}

.old-pain-after svg {
  flex: none;
  margin-top: 2px;
  color: var(--green);
}

.old-footnote {
  padding: 11px 13px;
  border-left: 2px solid var(--ink-3);
  color: var(--ink-3);
  font-size: 11px;
  line-height: 1.65;
  background: color-mix(in srgb, var(--ink) 2%, transparent);
}

@media (max-width: 1280px) {
  .engine-new-grid {
    grid-template-columns: minmax(260px, 1fr) minmax(340px, 1.3fr);
  }
  .output-block {
    grid-column: 1 / -1;
    display: grid;
    grid-template-columns: auto repeat(3, minmax(0, 1fr));
    align-items: start;
  }
}

@media (max-width: 980px) {
  .engine-new-grid,
  .old-pain-grid,
  .eval-grid {
    grid-template-columns: 1fr;
  }
  .output-block {
    display: flex;
  }
  .runtime-cards,
  .contract-list {
    grid-template-columns: 1fr;
  }
}

@media (max-width: 680px) {
  .architecture-shell {
    padding: 14px 12px 30px;
  }
  .architecture-page-copy h1 {
    font-size: 24px;
  }
  .pipeline-node {
    min-width: 140px;
  }
}
</style>
