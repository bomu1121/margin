<script setup lang="ts">
import {
  ArrowRight,
  Bot,
  Boxes,
  CheckCircle2,
  CircleDot,
  Cpu,
  GitBranch,
  Image,
  Layers3,
  ScanText,
  ShieldCheck,
  Sparkles,
  Wrench,
} from 'lucide-vue-next'

const baseSteps = ['来源', '转写 / 文稿', '校对', '产物 outbox', '入库 / 同步']
const agentSteps = ['读取来源', '转写', '校对', 'Agent 循环', 'note.md', '入库', '出处']
const techSteps = ['读取来源', '转写', '线索判断', '画面抽帧 + OCR', '术语校正', '技术成文', '入库']

const agentTools = ['read_file', 'write_file', 'edit_file', 'list_dir', 'bash', 'fetch_url']
const optionalTools = ['search_web', 'MCP 工具']

const differences = [
  {
    label: '适合什么',
    agent: '长视频、访谈、需要查证和组织论证的内容',
    tech: '技术讲解、工具/项目介绍，画面里有按钮、字段、链接',
  },
  {
    label: '工具在谁手里',
    agent: '模型自己决定调用哪个工具，可以多轮',
    tech: '链路固定调用画面/术语步骤，模型只负责最后写作',
  },
  {
    label: '怎么结束',
    agent: '模型不再调用工具、写出 note.md 时结束',
    tech: '固定步骤跑完，技术校验通过才发布',
  },
  {
    label: '留下什么',
    agent: 'note.md + 每轮工具调用轨迹 + 出处',
    tech: 'screen-01.json + 校验报告 + 技术笔记',
  },
  {
    label: '主要风险',
    agent: '多跑几轮、成本和延迟不可预测',
    tech: 'OCR 误读、抽帧漏掉短暂弹窗',
  },
]

const extensionPoints = [
  {
    icon: GitBranch,
    title: '加步骤',
    text: '在 templates.rs 里给模板加自己的 step。技术笔记的 screen 和 terms 就是这么来的，不是藏在 prompt 里。',
  },
  {
    icon: Sparkles,
    title: '换成文方式',
    text: '每个模板有自己的 system prompt。技术笔记用 TECHNICAL_NOTE，不再继承“判断/依据”模板。',
  },
  {
    icon: Wrench,
    title: '加工具',
    text: 'Agent 模板可以把工具交给模型；链路模板把工具固定在步骤里。两种都行，但不能混着说成“只换提示词”。',
  },
  {
    icon: ShieldCheck,
    title: '加边界',
    text: 'URL/命令来源、长度、转写标记、发布类型都在模板层校验；新模板要带自己的验收，而不是共用一套软规则。',
  },
]
</script>

<template>
  <div class="arch-page">
    <header class="arch-hero">
      <div>
        <div class="prod-eyebrow">制作 / 引擎</div>
        <h1>两条链路，一套底座</h1>
        <p class="arch-lead">
          AI 成稿负责把素材写成文章；技术笔记先读画面，再写技术文章。
          它们共用来源、转写、校对、产物和入库，但工具调用和产出结构不同。
        </p>
      </div>
      <div class="arch-hero-badge">
        <Cpu :size="15" />
        <span>Rust 单进程</span>
        <small>无 Node sidecar</small>
      </div>
    </header>

    <section class="arch-panel arch-base">
      <div class="arch-panel-head">
        <div>
          <span class="arch-kicker">共用底座</span>
          <h2>素材先变成可写的底稿</h2>
        </div>
        <span class="arch-note">两条链路都经过这里</span>
      </div>
      <div class="arch-flow">
        <template v-for="(step, index) in baseSteps" :key="step">
          <span class="arch-node is-base">{{ step }}</span>
          <ArrowRight v-if="index < baseSteps.length - 1" :size="14" class="arch-arrow" />
        </template>
      </div>
      <div class="arch-base-notes">
        <span><CheckCircle2 :size="14" /> 本地 SQLite 队列</span>
        <span><CheckCircle2 :size="14" /> 断点续跑 / 取消</span>
        <span><CheckCircle2 :size="14" /> 成本账本</span>
        <span><CheckCircle2 :size="14" /> Artifact + 同步</span>
      </div>
    </section>

    <div class="arch-two">
      <section class="arch-panel arch-agent">
        <div class="arch-panel-head">
          <div>
            <span class="arch-kicker is-blue">模板 A</span>
            <h2>AI 成稿</h2>
          </div>
          <span class="arch-icon-badge is-blue"><Bot :size="17" /></span>
        </div>
        <p class="arch-copy">
          把写作交给一个通用文件 agent。模型自己决定读素材、查资料、改草稿，
          直到它不再调用工具，产物落在 <code>note.md</code>。
        </p>
        <div class="arch-flow is-column">
          <template v-for="(step, index) in agentSteps" :key="step">
            <span class="arch-node" :class="{ 'is-key': step === 'Agent 循环' }">{{ step }}</span>
            <ArrowRight v-if="index < agentSteps.length - 1" :size="13" class="arch-arrow is-down" />
          </template>
        </div>
        <div class="arch-tools">
          <span class="arch-tools-label">模型可调用</span>
          <code v-for="tool in agentTools" :key="tool">{{ tool }}</code>
        </div>
        <div class="arch-tools">
          <span class="arch-tools-label">可选</span>
          <code v-for="tool in optionalTools" :key="tool">{{ tool }}</code>
        </div>
      </section>

      <section class="arch-panel arch-tech">
        <div class="arch-panel-head">
          <div>
            <span class="arch-kicker is-gold">模板 B</span>
            <h2>技术笔记</h2>
          </div>
          <span class="arch-icon-badge is-gold"><ScanText :size="17" /></span>
        </div>
        <p class="arch-copy">
          先把画面看明白，再写。转写出现“这里 / 按钮 / 二维码 / 链接”等线索时才抽帧；
          PySceneDetect 找场景，RapidOCR 读中文界面，失败回退 Windows OCR。
        </p>
        <div class="arch-flow is-column">
          <template v-for="(step, index) in techSteps" :key="step">
            <span class="arch-node" :class="{ 'is-key': step === '画面抽帧 + OCR' }">{{ step }}</span>
            <ArrowRight v-if="index < techSteps.length - 1" :size="13" class="arch-arrow is-down" />
          </template>
        </div>
        <div class="arch-callout">
          <Image :size="15" />
          <span><b>工具在链路里，不在模型手里。</b> 技术笔记先把画面抽成证据，再把短证据交给写作提示词；模型不自己跑 ffmpeg。</span>
        </div>
      </section>
    </div>

    <section class="arch-panel">
      <div class="arch-panel-head">
        <div>
          <span class="arch-kicker">ZCode 对照</span>
          <h2>AI 成稿抄了什么，没抄什么</h2>
        </div>
      </div>
      <div class="arch-zcode-grid">
        <div class="arch-zcode-card">
          <span class="arch-zcode-label is-green"><CheckCircle2 :size="14" /> 抄了</span>
          <ul>
            <li>general-purpose 子代理的短系统提示</li>
            <li>原生 tool calling、多回合、无 finish 工具</li>
            <li>工作区 <code>material.md</code> / <code>note.md</code> + 文件工具</li>
            <li>模型不调工具就结束，引擎读文件</li>
          </ul>
        </div>
        <div class="arch-zcode-card">
          <span class="arch-zcode-label is-gold"><Layers3 :size="14" /> 改成自己的</span>
          <ul>
            <li>引擎放在 Rust app 进程内，不起 Node sidecar</li>
            <li>6 个本地工具 + 可选 search_web / MCP</li>
            <li>任务队列、断点、成本账、Outbox 入库</li>
            <li>模板可以换 system prompt 和步骤链</li>
          </ul>
        </div>
        <div class="arch-zcode-card">
          <span class="arch-zcode-label is-muted"><CircleDot :size="14" /> 没抄</span>
          <ul>
            <li>ZCode 主会话那套 110KB 交互提示</li>
            <li>聊天层和“继续追问”</li>
            <li>skills / AGENTS 注入体系</li>
            <li>把所有模板都塞进一个通用 agent</li>
          </ul>
        </div>
      </div>
    </section>

    <section class="arch-panel">
      <div class="arch-panel-head">
        <div>
          <span class="arch-kicker">模板差异</span>
          <h2>什么时候用哪条</h2>
        </div>
      </div>
      <div class="arch-compare">
        <div class="arch-compare-row is-head">
          <span></span>
          <span><Bot :size="14" /> AI 成稿</span>
          <span><ScanText :size="14" /> 技术笔记</span>
        </div>
        <div v-for="row in differences" :key="row.label" class="arch-compare-row">
          <span class="arch-compare-label">{{ row.label }}</span>
          <span>{{ row.agent }}</span>
          <span>{{ row.tech }}</span>
        </div>
      </div>
    </section>

    <section class="arch-panel">
      <div class="arch-panel-head">
        <div>
          <span class="arch-kicker">以后怎么加模板</span>
          <h2>新链路 = 新步骤 + 新工具 + 新验收</h2>
        </div>
        <span class="arch-note">不是换一个提示词</span>
      </div>
      <div class="arch-extension-grid">
        <div v-for="item in extensionPoints" :key="item.title" class="arch-extension">
          <span class="arch-extension-icon"><component :is="item.icon" :size="16" /></span>
          <b>{{ item.title }}</b>
          <p>{{ item.text }}</p>
        </div>
      </div>
      <div class="arch-principle">
        <Boxes :size="16" />
        <span>技术笔记就是按这个原则长出来的：独立模板、固定画面步骤、自己的写作提示词、自己的 <code>类型: 技术笔记</code>。它不和视频笔记共用一个提示词下拉。</span>
      </div>
    </section>
  </div>
</template>

<style scoped>
.arch-page {
  max-width: 1120px;
  margin: 0 auto;
  padding: 8px 0 72px;
  color: var(--ink);
}
.arch-hero {
  display: flex;
  justify-content: space-between;
  align-items: flex-end;
  gap: 28px;
  margin-bottom: 22px;
}
.arch-hero h1 {
  margin: 4px 0 8px;
  font-size: clamp(32px, 4vw, 46px);
  font-weight: 400;
  letter-spacing: -.03em;
  line-height: 1.15;
}
.arch-lead {
  max-width: 680px;
  margin: 0;
  color: var(--ink-2);
  font-size: 15px;
  line-height: 1.85;
}
.arch-hero-badge {
  display: flex;
  flex-direction: column;
  align-items: flex-end;
  gap: 2px;
  flex: none;
  padding: 12px 14px;
  border: 1px solid var(--line);
  border-radius: 10px;
  background: var(--surface);
  font-family: var(--sans);
  font-size: 12px;
}
.arch-hero-badge span { display: inline-flex; align-items: center; gap: 6px; color: var(--ink-2); }
.arch-hero-badge small { color: var(--ink-3); font-size: 11px; }
.arch-panel {
  margin-bottom: 16px;
  padding: 20px 22px;
  border: 1px solid var(--line);
  border-radius: 12px;
  background: var(--surface);
  box-shadow: 0 8px 28px #2b21120a;
}
.arch-panel-head { display: flex; justify-content: space-between; align-items: flex-start; gap: 16px; margin-bottom: 14px; }
.arch-panel-head h2 { margin: 3px 0 0; font-size: 21px; font-weight: 400; letter-spacing: -.01em; }
.arch-kicker { display: block; color: var(--ink-3); font-family: var(--sans); font-size: 10px; letter-spacing: .12em; text-transform: uppercase; }
.arch-kicker.is-blue { color: var(--blue); }
.arch-kicker.is-gold { color: var(--gold); }
.arch-note { color: var(--ink-3); font-family: var(--sans); font-size: 11px; white-space: nowrap; }
.arch-flow { display: flex; align-items: center; gap: 6px; flex-wrap: wrap; }
.arch-flow.is-column { flex-direction: column; align-items: stretch; gap: 2px; margin: 14px 0; }
.arch-node {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-height: 30px;
  padding: 4px 10px;
  border: 1px solid var(--line-2);
  border-radius: 6px;
  background: var(--paper);
  color: var(--ink-2);
  font-family: var(--sans);
  font-size: 12px;
  line-height: 1.4;
  white-space: nowrap;
}
.arch-node.is-base { background: var(--paper); }
.arch-node.is-key { border-color: var(--blue-line); background: var(--blue-soft); color: var(--blue); }
.arch-arrow { flex: none; color: var(--ink-3); }
.arch-arrow.is-down { transform: rotate(90deg); align-self: center; }
.arch-base-notes { display: flex; flex-wrap: wrap; gap: 6px 16px; margin-top: 14px; color: var(--ink-3); font-size: 11.5px; }
.arch-base-notes span { display: inline-flex; align-items: center; gap: 5px; }
.arch-base-notes svg { color: var(--green); }
.arch-two { display: grid; grid-template-columns: 1fr 1fr; gap: 16px; }
.arch-agent { border-top: 3px solid var(--blue); }
.arch-tech { border-top: 3px solid var(--gold); }
.arch-icon-badge { display: grid; place-items: center; width: 32px; height: 32px; border-radius: 8px; }
.arch-icon-badge.is-blue { background: var(--blue-soft); color: var(--blue); }
.arch-icon-badge.is-gold { background: var(--gold-soft); color: var(--gold); }
.arch-copy { margin: 0 0 4px; color: var(--ink-2); font-size: 13px; line-height: 1.8; }
.arch-tools { display: flex; flex-wrap: wrap; align-items: center; gap: 5px; margin-top: 9px; }
.arch-tools-label { color: var(--ink-3); font-family: var(--sans); font-size: 10.5px; margin-right: 2px; }
.arch-tools code, .arch-copy code, .arch-principle code, .arch-zcode-card code {
  padding: 1px 4px;
  border-radius: 3px;
  background: var(--paper);
  color: var(--ink-2);
  font-family: var(--mono);
  font-size: .9em;
}
.arch-callout {
  display: flex;
  gap: 8px;
  margin-top: 12px;
  padding: 10px 11px;
  border-left: 2px solid var(--gold);
  background: var(--gold-soft);
  color: var(--ink-2);
  font-size: 12px;
  line-height: 1.65;
}
.arch-callout svg { flex: none; color: var(--gold); margin-top: 1px; }
.arch-zcode-grid { display: grid; grid-template-columns: repeat(3, 1fr); gap: 10px; }
.arch-zcode-card { padding: 12px 13px; border: 1px solid var(--line); border-radius: 8px; background: var(--paper); }
.arch-zcode-label { display: inline-flex; align-items: center; gap: 5px; margin-bottom: 7px; font-family: var(--sans); font-size: 11.5px; }
.arch-zcode-label.is-green { color: var(--green); }
.arch-zcode-label.is-gold { color: var(--gold); }
.arch-zcode-label.is-muted { color: var(--ink-3); }
.arch-zcode-card ul { margin: 0; padding-left: 17px; color: var(--ink-2); font-size: 12px; line-height: 1.75; }
.arch-zcode-card li + li { margin-top: 3px; }
.arch-compare { border-top: 1px solid var(--line); }
.arch-compare-row { display: grid; grid-template-columns: 100px 1fr 1fr; gap: 12px; padding: 9px 0; border-bottom: 1px solid var(--line); color: var(--ink-2); font-size: 12px; line-height: 1.65; }
.arch-compare-row.is-head { color: var(--ink); font-family: var(--sans); font-size: 12px; font-weight: 500; }
.arch-compare-row.is-head span { display: inline-flex; align-items: center; gap: 5px; }
.arch-compare-label { color: var(--ink-3); font-family: var(--sans); font-size: 11px; }
.arch-extension-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 10px; }
.arch-extension { padding: 13px; border: 1px solid var(--line); border-radius: 8px; background: var(--paper); }
.arch-extension-icon { display: grid; place-items: center; width: 28px; height: 28px; margin-bottom: 7px; border-radius: 7px; background: var(--surface); color: var(--blue); }
.arch-extension b { display: block; margin-bottom: 3px; font-family: var(--sans); font-size: 12.5px; font-weight: 500; }
.arch-extension p { margin: 0; color: var(--ink-2); font-size: 12px; line-height: 1.7; }
.arch-principle { display: flex; gap: 8px; margin-top: 12px; padding: 11px 12px; border-radius: 8px; background: var(--blue-soft); color: var(--ink-2); font-size: 12px; line-height: 1.7; }
.arch-principle svg { flex: none; color: var(--blue); margin-top: 1px; }
@media (max-width: 1000px) {
  .arch-two, .arch-zcode-grid { grid-template-columns: 1fr; }
  .arch-hero { align-items: flex-start; flex-direction: column; gap: 14px; }
  .arch-hero-badge { align-items: flex-start; }
}
@media (max-width: 760px) {
  .arch-panel { padding: 16px; }
  .arch-compare-row { grid-template-columns: 80px 1fr 1fr; gap: 8px; font-size: 11px; }
  .arch-extension-grid { grid-template-columns: 1fr; }
  .arch-flow { gap: 4px; }
  .arch-node { font-size: 11px; }
}
</style>
