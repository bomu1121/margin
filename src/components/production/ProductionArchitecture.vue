<script setup lang="ts">
import { computed, ref } from 'vue'
import {
  ArrowDown,
  ArrowRight,
  Bot,
  Boxes,
  CheckCircle2,
  ChevronRight,
  CircleDot,
  Cpu,
  Database,
  FileCheck2,
  FileText,
  GitBranch,
  LockKeyhole,
  ScanText,
  ShieldCheck,
  Sparkles,
  TerminalSquare,
  Wrench,
} from 'lucide-vue-next'

type Mode = 'agent' | 'tech'

const mode = ref<Mode>('agent')
const activeAgent = ref('model')
const activeTech = ref('gate')

const agentDetails: Record<string, { title: string; tag: string; body: string; points: string[] }> = {
  model: {
    title: '模型调用',
    tag: '01 / 每一回合的起点',
    body: '引擎把系统提示、任务、当前消息和工具表一起发给模型。模型返回两样东西之一：一段文字，或者一个/多个 tool_calls。',
    points: ['原生 tool calling，不解析 JSON-in-text', '每轮都记 prompt / completion / reasoning / cached token', '没有 tool_calls 时，才进入收尾分支'],
  },
  calls: {
    title: 'tool_calls',
    tag: '02 / 模型决定动作',
    body: '模型可以在一轮里发起多个工具调用。每个调用带 id 和参数，由 Rust 侧按工作区执行，不经过 webview。',
    points: ['工具名未知或参数错误，返回错误观察，不会崩任务', '模型可以连续多轮调用，直到自己不再调用', '没有 finish 工具，结束信号就是“不再调用工具”'],
  },
  execute: {
    title: '工具执行',
    tag: '03 / 工作区边界内',
    body: '六个本地工具只在任务 workspace 里工作：读、写、改、列目录、受限 bash、抓公开网页。search_web 和 MCP 是可选扩展。',
    points: ['路径解析限制在 material.md / note.md 所在目录', 'bash 不能跳出工作区；输出会截断后作为观察返回', 'MCP 工具以 mcp__server__tool 追加到同一张工具表'],
  },
  observe: {
    title: '观察结果',
    tag: '04 / 把结果塞回上下文',
    body: '工具输出作为 tool 消息追加到 messages，模型下一回合看到它。错误也走同一条路，所以模型能自己修正命令或换文件。',
    points: ['每次工具调用都记录耗时和参数，结果进入 trace', '观察可以很长，但会在工具层截断', '上下文因此一轮轮变长，token 预算就是护栏'],
  },
  state: {
    title: '循环状态',
    tag: '05 / 什么时候停',
    body: '循环不是一个 while(true)：有最大回合、token 预算、取消令牌三道护栏。模型停下来后，引擎读 note.md，读不到才失败。',
    points: ['max_rounds = 100，只是安全上限', '取消会中断当前模型请求和工具执行', 'note.md 是最终产物，不是工具参数里的字符串'],
  },
}

const techDetails: Record<string, { title: string; tag: string; body: string; points: string[] }> = {
  gate: {
    title: '线索判断',
    tag: '先判断值不值得看画面',
    body: '转写出现“这里 / 按钮 / 二维码 / 链接 / 端口 / 命令”等词，才触发画面步骤。普通技术讲解不会每条都下载视频。',
    points: ['无线索直接跳过，不消耗下载和 OCR', '触发词是保守白名单，不是模型判断'],
  },
  video: {
    title: '画面获取',
    tag: 'B 站 / 本地文件',
    body: 'B 站用登录 cookies 取 1080p 画面；本地文件直接用路径。下载失败或 403 时跳过，不拖死整篇笔记。',
    points: ['1080p 比 480p 的 UI 文字可读性高一个量级', '失败会写进 screen 步骤日志'],
  },
  scene: {
    title: '场景抽帧',
    tag: 'PySceneDetect',
    body: '按场景变化取代表帧，而不是每 10 秒盲抽。切换页面、打开弹窗、进入设置都会形成场景。',
    points: ['每个场景默认 1 帧，最多 80 帧', '短暂弹窗仍可能漏掉，这是当前边界'],
  },
  ocr: {
    title: '本地 OCR',
    tag: 'RapidOCR / Windows OCR',
    body: 'RapidOCR 读中文界面，保留时间戳和原始文本；Python 或依赖缺失时回退 Windows OCR。',
    points: ['只读文字，不理解“这个界面在做什么”', '误读会进“待确认”，不直接当事实'],
  },
  writer: {
    title: 'Agent 成稿',
    tag: 'TECHNICAL_NOTE + note_engine',
    body: '画面证据压成短句后，和技术转写一起交给同一个 Agent。Agent 用文件工具读素材、写 note.md；它看不到 ffmpeg/Python 工具表。',
    points: ['画面工具在链路里，不在模型手里', '成稿复用 AI 成稿的 Agent 循环'],
  },
  validate: {
    title: '发布前校验',
    tag: '来源与长度',
    body: 'URL/命令必须来自素材；转写标记、超长稿会拦下。通过后才写 frontmatter，类型为“技术笔记”。',
    points: ['画面 OCR 允许窄范围的 t/l、1/l 混淆等价', '校验不过不会入库'],
  },
}

const activeDetail = computed(() =>
  mode.value === 'agent' ? agentDetails[activeAgent.value] : techDetails[activeTech.value],
)

const compareRows = [
  ['拓扑', '纯 Agent 循环：模型 ↔ 工具，多回合', '画面准备 + 复用同一个 Agent 成稿'],
  ['工具权限', '模型自己决定调用哪个工具', '画面工具在链路里；成稿用 Agent 文件工具'],
  ['结束条件', '模型不再调用工具，写出 note.md', '固定准备步骤 + Agent 写出 note.md + 校验'],
  ['产物', 'note.md + 每轮工具轨迹 + 出处', 'screen-01.json + Agent trace + 技术笔记'],
  ['最适合', '长视频、访谈、需要查证和论证', '技术讲解、工具介绍、UI 证据多的视频'],
  ['主要风险', '多跑几轮，成本和延迟不可预测', 'OCR 误读、抽帧漏掉短暂弹窗'],
]

const zcode = {
  copied: ['general-purpose 子代理的短系统提示', '原生 tool calling、多回合、无 finish 工具', '工作区 material.md / note.md + 文件工具', '模型不调工具就结束，引擎读文件'],
  changed: ['引擎放进 Rust app 进程，不起 Node sidecar', '6 个本地工具 + 可选 search_web / MCP', '任务队列、断点、成本账、Outbox 入库', '模板可以换 system prompt 和步骤链'],
  skipped: ['ZCode 主会话那套 110KB 交互提示', '聊天层和“继续追问”', 'skills / AGENTS 注入体系', '把所有模板都塞进一个通用 agent'],
}
</script>

<template>
  <div class="engine-page">
    <header class="engine-hero">
      <div>
        <div class="prod-eyebrow">制作 / 引擎</div>
        <h1>引擎不是一条线</h1>
        <p class="engine-lead">
          AI 成稿是一个会自己调工具的 agent；技术笔记先把画面变成证据，再把同一套 Agent 成稿引擎接在后面。
          一个从素材直接进循环，一个先补画面证据再进循环。
        </p>
      </div>
      <div class="engine-mode-switch" role="tablist" aria-label="查看哪条链路">
        <button type="button" :class="{ 'is-on': mode === 'agent' }" @click="mode = 'agent'">
          <Bot :size="15" />
          <span><b>AI 成稿</b><small>Agent 循环</small></span>
        </button>
        <button type="button" :class="{ 'is-on': mode === 'tech' }" @click="mode = 'tech'">
          <ScanText :size="15" />
          <span><b>技术笔记</b><small>画面 + Agent</small></span>
        </button>
      </div>
    </header>

    <section v-if="mode === 'agent'" class="engine-stage is-agent">
      <div class="stage-top">
        <div>
          <span class="stage-kicker">模板 A / AI 成稿</span>
          <h2>Agent 核心：模型、工具和观察的循环</h2>
        </div>
        <span class="stage-chip"><CircleDot :size="12" /> 原生 tool calling</span>
      </div>

      <div class="agent-canvas">
        <div class="input-rail">
          <span class="rail-label">输入层</span>
          <div class="rail-node"><span>01</span><b>Source</b><small>B 站 / 文件 / 文稿</small></div>
          <ArrowDown :size="12" class="rail-arrow" />
          <div class="rail-node"><span>02</span><b>Transcribe</b><small>ASR / 已有文稿</small></div>
          <ArrowDown :size="12" class="rail-arrow" />
          <div class="rail-node"><span>03</span><b>Refine</b><small>校对与术语</small></div>
          <ArrowDown :size="12" class="rail-arrow" />
          <div class="rail-node is-file"><FileText :size="13" /><b>material.md</b></div>
        </div>

        <div class="agent-core">
          <div class="core-head">
            <span class="core-dot" />
            <b>Agent runtime</b>
            <small>Rust · in-process</small>
          </div>
          <div class="loop-wrap">
            <svg class="loop-ring" viewBox="0 0 100 100" aria-hidden="true">
              <defs>
                <marker id="loopArrow" markerWidth="5" markerHeight="5" refX="4" refY="2.5" orient="auto">
                  <path d="M0,0 L5,2.5 L0,5 Z" fill="currentColor" />
                </marker>
              </defs>
              <circle cx="50" cy="50" r="41" fill="none" stroke="currentColor" stroke-width="1.2" stroke-dasharray="4 5" marker-end="url(#loopArrow)" />
            </svg>
            <button type="button" class="loop-node is-top" :class="{ 'is-active': activeAgent === 'model' }" @click="activeAgent = 'model'">
              <span>01</span><b>模型调用</b><small>messages + tools</small>
            </button>
            <button type="button" class="loop-node is-right" :class="{ 'is-active': activeAgent === 'calls' }" @click="activeAgent = 'calls'">
              <span>02</span><b>tool_calls</b><small>原生函数调用</small>
            </button>
            <button type="button" class="loop-node is-bottom" :class="{ 'is-active': activeAgent === 'execute' }" @click="activeAgent = 'execute'">
              <span>03</span><b>工具执行</b><small>workspace only</small>
            </button>
            <button type="button" class="loop-node is-left" :class="{ 'is-active': activeAgent === 'observe' }" @click="activeAgent = 'observe'">
              <span>04</span><b>观察结果</b><small>tool message</small>
            </button>
            <button type="button" class="loop-center" :class="{ 'is-active': activeAgent === 'state' }" @click="activeAgent = 'state'">
              <Cpu :size="17" />
              <b>循环</b>
              <small>直到不再调用工具</small>
            </button>
          </div>
          <div class="core-guards">
            <span><LockKeyhole :size="11" /> max 100 rounds</span>
            <span><LockKeyhole :size="11" /> token budget</span>
            <span><LockKeyhole :size="11" /> cancel token</span>
            <span><LockKeyhole :size="11" /> no finish tool</span>
          </div>
        </div>

        <div class="tool-rail">
          <span class="rail-label">工具与边界</span>
          <div class="workspace-box">
            <div class="workspace-head"><Database :size="13" /><b>workspace</b><small>task temp</small></div>
            <div class="file-row"><FileText :size="12" /> material.md</div>
            <div class="file-row"><FileCheck2 :size="12" /> note.md</div>
            <div class="tool-grid">
              <code>read_file</code><code>write_file</code><code>edit_file</code>
              <code>list_dir</code><code>bash</code><code>fetch_url</code>
            </div>
            <div class="optional-row"><span>可选</span><code>search_web</code><code>MCP</code></div>
          </div>
          <div class="boundary-note"><ShieldCheck :size="13" /> 路径不能跳出工作区；bash 也在边界内。</div>
        </div>
      </div>

      <div class="output-rail">
        <span class="rail-label">落地</span>
        <div class="output-flow">
          <span class="output-node"><FileCheck2 :size="13" /> note.md</span>
          <ArrowRight :size="12" />
          <span class="output-node">artifact / trace</span>
          <ArrowRight :size="12" />
          <span class="output-node">校验</span>
          <ArrowRight :size="12" />
          <span class="output-node">outbox</span>
          <ArrowRight :size="12" />
          <span class="output-node is-final">笔记 / 索引 / 同步</span>
        </div>
      </div>

      <div class="detail-panel">
        <div class="detail-copy">
          <span class="detail-tag">{{ activeDetail.tag }}</span>
          <h3>{{ activeDetail.title }}</h3>
          <p>{{ activeDetail.body }}</p>
          <ul>
            <li v-for="point in activeDetail.points" :key="point">{{ point }}</li>
          </ul>
        </div>
        <div class="detail-side">
          <span class="detail-side-label">点击图中节点看细节</span>
          <div class="detail-mini"><b>ZCode 来源</b><span>general-purpose 子代理 · 短提示 · 全文件工具 · 原生 tool calls</span></div>
          <div class="detail-mini"><b>我们的改法</b><span>Rust 进程内执行 · 6 工具 · 可选 search/MCP · 队列/成本/断点</span></div>
        </div>
      </div>
    </section>

    <section v-else class="engine-stage is-tech">
      <div class="stage-top">
        <div>
          <span class="stage-kicker">模板 B / 技术笔记</span>
          <h2>画面准备 + 同一个 Agent 成稿</h2>
        </div>
        <span class="stage-chip is-gold"><LockKeyhole :size="12" /> 画面工具在链路里</span>
      </div>

      <div class="tech-canvas">
        <div class="tech-main">
          <span class="rail-label">主线</span>
          <div class="tech-node"><span>01</span><b>读取来源</b><small>B 站 / 收藏 / 文件</small></div>
          <ArrowDown :size="11" class="rail-arrow" />
          <div class="tech-node"><span>02</span><b>转写</b><small>ASR + 校对底稿</small></div>
          <ArrowDown :size="11" class="rail-arrow" />
          <div class="tech-node"><span>03</span><b>术语校正</b><small>规范名 / 别名 / 待确认</small></div>
          <ArrowDown :size="11" class="rail-arrow" />
          <div class="tech-node is-key"><span>04</span><b>AI 成稿（Agent）</b><small>复用 6 工具循环 · note.md</small></div>
          <ArrowDown :size="11" class="rail-arrow" />
          <div class="tech-node"><span>05</span><b>发布前校验</b><small>URL / 命令 / 长度</small></div>
          <ArrowDown :size="11" class="rail-arrow" />
          <div class="tech-node is-final"><span>06</span><b>入库</b><small>类型：技术笔记</small></div>
        </div>

        <div class="tech-side">
          <span class="rail-label">画面证据支路</span>
          <button type="button" class="tech-evidence" :class="{ 'is-active': activeTech === 'gate' }" @click="activeTech = 'gate'">
            <span>01</span><b>线索判断</b><small>没有“这里/按钮/二维码”就跳过</small>
          </button>
          <ArrowDown :size="11" class="rail-arrow" />
          <button type="button" class="tech-evidence" :class="{ 'is-active': activeTech === 'video' }" @click="activeTech = 'video'">
            <span>02</span><b>画面获取</b><small>1080p / 本地文件</small>
          </button>
          <ArrowDown :size="11" class="rail-arrow" />
          <button type="button" class="tech-evidence" :class="{ 'is-active': activeTech === 'scene' }" @click="activeTech = 'scene'">
            <span>03</span><b>场景抽帧</b><small>PySceneDetect</small>
          </button>
          <ArrowDown :size="11" class="rail-arrow" />
          <button type="button" class="tech-evidence" :class="{ 'is-active': activeTech === 'ocr' }" @click="activeTech = 'ocr'">
            <span>04</span><b>本地 OCR</b><small>RapidOCR / Windows OCR</small>
          </button>
          <ArrowDown :size="11" class="rail-arrow" />
          <button type="button" class="tech-evidence" :class="{ 'is-active': activeTech === 'writer' }" @click="activeTech = 'writer'">
            <span>05</span><b>短证据注入</b><small>screen-01.json</small>
          </button>
          <div class="evidence-join"><ArrowRight :size="12" /> 证据进入 Agent 成稿</div>
        </div>

        <div class="tech-lock">
          <LockKeyhole :size="18" />
          <div><b>画面工具在链路里，成稿仍走 Agent</b><span>模型看不到 ffmpeg/Python 工具表，只收到画面证据；写 note.md 时复用 AI 成稿的 6 文件工具循环。</span></div>
        </div>
      </div>

      <div class="detail-panel">
        <div class="detail-copy">
          <span class="detail-tag is-gold">{{ activeDetail.tag }}</span>
          <h3>{{ activeDetail.title }}</h3>
          <p>{{ activeDetail.body }}</p>
          <ul>
            <li v-for="point in activeDetail.points" :key="point">{{ point }}</li>
          </ul>
        </div>
        <div class="detail-side">
          <span class="detail-side-label">这条链路的重点</span>
          <div class="detail-mini"><b>可复现</b><span>同样的视频、同样的场景和 OCR，不会因为模型心情改变抽帧。</span></div>
          <div class="detail-mini"><b>可降级</b><span>403、Python 缺失、OCR 无字都跳过画面，继续用转写成稿。</span></div>
        </div>
      </div>
    </section>

    <section class="engine-panel">
      <div class="panel-head">
        <div>
          <span class="stage-kicker">两条链路的差异</span>
          <h2>一个是循环，一个是流水线</h2>
        </div>
        <span class="panel-note">不是“同一个模板换个 prompt”</span>
      </div>
      <div class="compare-top">
        <div class="topology-card is-agent">
          <div class="topology-icon"><Bot :size="17" /></div>
          <b>AI 成稿 · 循环拓扑</b>
          <span>模型 ↔ 工具 ↔ 观察</span>
          <small>重点是“下一步做什么”由模型决定。</small>
        </div>
        <div class="topology-card is-tech">
          <div class="topology-icon"><GitBranch :size="17" /></div>
          <b>技术笔记 · 流水线 + Agent</b>
          <span>画面准备 → Agent 成稿</span>
          <small>证据由模板准备，写作复用同一个 Agent。</small>
        </div>
      </div>
      <div class="compare-table">
        <div class="compare-row is-head"><span></span><span><Bot :size="13" /> AI 成稿</span><span><ScanText :size="13" /> 技术笔记</span></div>
        <div v-for="row in compareRows" :key="row[0]" class="compare-row">
          <span class="compare-label">{{ row[0] }}</span><span>{{ row[1] }}</span><span>{{ row[2] }}</span>
        </div>
      </div>
    </section>

    <section class="engine-panel">
      <div class="panel-head">
        <div>
          <span class="stage-kicker">ZCode 对照</span>
          <h2>我们到底抄了什么</h2>
        </div>
      </div>
      <div class="zcode-grid">
        <div class="zcode-col is-green">
          <span class="zcode-title"><CheckCircle2 :size="14" /> 抄了机制</span>
          <div v-for="item in zcode.copied" :key="item" class="zcode-item"><ChevronRight :size="12" />{{ item }}</div>
        </div>
        <div class="zcode-col is-blue">
          <span class="zcode-title"><Wrench :size="14" /> 改成自己的</span>
          <div v-for="item in zcode.changed" :key="item" class="zcode-item"><ChevronRight :size="12" />{{ item }}</div>
        </div>
        <div class="zcode-col is-muted">
          <span class="zcode-title"><CircleDot :size="14" /> 刻意没做</span>
          <div v-for="item in zcode.skipped" :key="item" class="zcode-item"><ChevronRight :size="12" />{{ item }}</div>
        </div>
      </div>
    </section>

    <section class="engine-panel">
      <div class="panel-head">
        <div>
          <span class="stage-kicker">以后怎么加模板</span>
          <h2>新链路 = 新步骤 + 新工具 + 新验收</h2>
        </div>
        <span class="panel-note">技术笔记就是按这个长出来的</span>
      </div>
      <div class="extend-grid">
        <div class="extend-card"><span><GitBranch :size="15" /></span><b>加步骤</b><p>在模板里加自己的 step。技术笔记的 screen、terms 就是步骤，不是 prompt 里的暗号。</p></div>
        <div class="extend-card"><span><Sparkles :size="15" /></span><b>换成文方式</b><p>每个模板有自己的 system prompt。技术笔记用 TECHNICAL_NOTE，不继承“判断/依据”模板。</p></div>
        <div class="extend-card"><span><TerminalSquare :size="15" /></span><b>加工具</b><p>Agent 模板把工具交给模型；链路模板把工具固定在步骤里。两者不能混称为“只换提示词”。</p></div>
        <div class="extend-card"><span><ShieldCheck :size="15" /></span><b>加边界</b><p>URL/命令来源、长度、转写标记、发布类型都在模板层校验；新模板要带自己的验收。</p></div>
      </div>
      <div class="extend-principle"><Boxes :size="16" /><span>技术笔记：独立模板、固定画面步骤、自己的 writing prompt、自己的 <code>类型: 技术笔记</code>。它和视频笔记不共用一个提示词下拉。</span></div>
    </section>
  </div>
</template>

<style scoped>
.engine-page { max-width: 1160px; margin: 0 auto; padding: 8px 0 72px; color: var(--ink); }
.engine-hero { display: flex; align-items: flex-end; justify-content: space-between; gap: 30px; margin-bottom: 20px; }
.engine-hero h1 { margin: 4px 0 8px; font-size: clamp(34px, 4vw, 48px); font-weight: 400; letter-spacing: -.035em; line-height: 1.1; }
.engine-lead { max-width: 720px; margin: 0; color: var(--ink-2); font-size: 15px; line-height: 1.85; }
.engine-mode-switch { display: flex; flex-direction: column; gap: 6px; flex: none; }
.engine-mode-switch button { display: flex; align-items: center; gap: 8px; min-width: 184px; padding: 9px 11px; border: 1px solid var(--line); border-radius: 8px; background: var(--surface); color: var(--ink-3); text-align: left; }
.engine-mode-switch button span { display: grid; gap: 1px; }
.engine-mode-switch b { color: var(--ink-2); font-family: var(--sans); font-size: 12px; font-weight: 500; }
.engine-mode-switch small { font-family: var(--sans); font-size: 10.5px; }
.engine-mode-switch button.is-on { border-color: var(--blue-line); background: var(--blue-soft); color: var(--blue); }
.engine-mode-switch button.is-on b { color: var(--blue); }
.engine-stage { margin-bottom: 16px; padding: 20px; border: 1px solid var(--line); border-radius: 14px; background: var(--surface); box-shadow: 0 14px 44px #2b21120d; }
.engine-stage.is-agent { border-top: 3px solid var(--blue); }
.engine-stage.is-tech { border-top: 3px solid var(--gold); }
.stage-top { display: flex; justify-content: space-between; align-items: flex-start; gap: 16px; margin-bottom: 16px; }
.stage-kicker { display: block; color: var(--ink-3); font-family: var(--sans); font-size: 10px; letter-spacing: .13em; text-transform: uppercase; }
.stage-top h2, .panel-head h2 { margin: 3px 0 0; font-size: 22px; font-weight: 400; letter-spacing: -.015em; }
.stage-chip { display: inline-flex; align-items: center; gap: 5px; padding: 4px 8px; border: 1px solid var(--blue-line); border-radius: 999px; background: var(--blue-soft); color: var(--blue); font-family: var(--sans); font-size: 10.5px; white-space: nowrap; }
.stage-chip.is-gold { border-color: var(--gold-line); background: var(--gold-soft); color: var(--gold); }
.panel-note { color: var(--ink-3); font-family: var(--sans); font-size: 10.5px; white-space: nowrap; }
.rail-label { display: block; margin-bottom: 6px; color: var(--ink-3); font-family: var(--sans); font-size: 10px; letter-spacing: .1em; text-transform: uppercase; }
.agent-canvas { display: grid; grid-template-columns: 178px minmax(0, 1fr) 230px; gap: 14px; align-items: stretch; }
.input-rail, .tool-rail { display: flex; flex-direction: column; justify-content: center; }
.rail-node, .tech-node { display: grid; grid-template-columns: 22px minmax(0, 1fr); gap: 2px 4px; align-items: center; padding: 7px 8px; border: 1px solid var(--line); border-radius: 7px; background: var(--paper); }
.rail-node span, .tech-node span, .tech-evidence span { color: var(--ink-3); font-family: var(--mono); font-size: 9.5px; }
.rail-node b, .tech-node b, .tech-evidence b { color: var(--ink-2); font-family: var(--sans); font-size: 11.5px; font-weight: 500; }
.rail-node small, .tech-node small, .tech-evidence small { grid-column: 2; color: var(--ink-3); font-size: 10px; line-height: 1.35; }
.rail-node.is-file { grid-template-columns: 18px minmax(0, 1fr); color: var(--blue); border-color: var(--blue-line); background: var(--blue-soft); }
.rail-node.is-file b { color: var(--blue); }
.rail-arrow { align-self: center; color: var(--ink-3); }
.agent-core { min-width: 0; padding: 10px 12px 9px; border: 1px solid var(--line-2); border-radius: 12px; background: radial-gradient(120% 120% at 50% 45%, var(--surface), var(--paper)); }
.core-head { display: flex; align-items: center; gap: 6px; color: var(--ink-2); font-family: var(--sans); font-size: 11.5px; }
.core-head small { margin-left: auto; color: var(--ink-3); font-size: 10px; }
.core-dot { width: 7px; height: 7px; border-radius: 50%; background: var(--blue); box-shadow: 0 0 0 3px var(--blue-soft); }
.loop-wrap { position: relative; height: 292px; max-width: 470px; margin: 2px auto 0; }
.loop-ring { position: absolute; inset: 12px 22px; width: calc(100% - 44px); height: calc(100% - 24px); color: var(--line-2); overflow: visible; }
.loop-node { position: absolute; display: grid; gap: 1px; width: 135px; padding: 8px 9px; border: 1px solid var(--line); border-radius: 8px; background: var(--surface); text-align: left; box-shadow: 0 3px 12px #2b211208; }
.loop-node span { color: var(--ink-3); font-family: var(--mono); font-size: 9px; }
.loop-node b { color: var(--ink-2); font-family: var(--sans); font-size: 11.5px; font-weight: 500; }
.loop-node small { color: var(--ink-3); font-size: 10px; line-height: 1.3; }
.loop-node:hover, .loop-node.is-active { border-color: var(--blue-line); background: var(--blue-soft); }
.loop-node.is-active b { color: var(--blue); }
.loop-node.is-top { top: 0; left: 50%; transform: translateX(-50%); }
.loop-node.is-right { top: 50%; right: 0; transform: translateY(-50%); }
.loop-node.is-bottom { bottom: 0; left: 50%; transform: translateX(-50%); }
.loop-node.is-left { top: 50%; left: 0; transform: translateY(-50%); }
.loop-center { position: absolute; top: 50%; left: 50%; display: grid; place-items: center; gap: 2px; width: 106px; height: 106px; transform: translate(-50%, -50%); border: 1px solid var(--blue-line); border-radius: 50%; background: var(--blue-soft); color: var(--blue); }
.loop-center b { font-family: var(--sans); font-size: 13px; font-weight: 500; }
.loop-center small { color: var(--ink-3); font-size: 9px; text-align: center; line-height: 1.25; }
.loop-center.is-active { box-shadow: 0 0 0 6px #1f4fd814; }
.core-guards { display: flex; flex-wrap: wrap; justify-content: center; gap: 4px 7px; margin-top: 2px; color: var(--ink-3); font-family: var(--sans); font-size: 9.5px; }
.core-guards span { display: inline-flex; align-items: center; gap: 3px; padding: 2px 5px; border-radius: 3px; background: var(--paper); }
.workspace-box { padding: 9px; border: 1px dashed var(--line-2); border-radius: 9px; background: var(--paper); }
.workspace-head { display: flex; align-items: center; gap: 5px; color: var(--ink-2); font-family: var(--sans); font-size: 11.5px; }
.workspace-head small { margin-left: auto; color: var(--ink-3); font-size: 9.5px; }
.file-row { display: flex; align-items: center; gap: 5px; margin-top: 6px; color: var(--ink-3); font-family: var(--mono); font-size: 10px; }
.tool-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 4px; margin-top: 8px; }
.tool-grid code, .optional-row code, .engine-page code { padding: 2px 4px; border-radius: 3px; background: var(--surface); color: var(--ink-2); font-family: var(--mono); font-size: 9.5px; }
.optional-row { display: flex; align-items: center; flex-wrap: wrap; gap: 4px; margin-top: 7px; color: var(--ink-3); font-size: 9.5px; }
.optional-row span { font-family: var(--sans); }
.boundary-note { display: flex; gap: 5px; margin-top: 8px; color: var(--ink-3); font-size: 10px; line-height: 1.45; }
.boundary-note svg { flex: none; color: var(--green); margin-top: 1px; }
.output-rail { display: flex; align-items: center; gap: 10px; margin-top: 14px; padding-top: 12px; border-top: 1px solid var(--line); }
.output-rail .rail-label { margin: 0; white-space: nowrap; }
.output-flow { display: flex; align-items: center; flex-wrap: wrap; gap: 5px; }
.output-node { display: inline-flex; align-items: center; gap: 4px; padding: 4px 7px; border: 1px solid var(--line); border-radius: 4px; color: var(--ink-3); font-family: var(--sans); font-size: 10px; }
.output-node.is-final { border-color: var(--green); background: var(--green); color: var(--paper); }
.detail-panel { display: grid; grid-template-columns: minmax(0, 1.2fr) minmax(220px, .8fr); gap: 18px; margin-top: 16px; padding-top: 14px; border-top: 1px solid var(--line); }
.detail-tag { color: var(--blue); font-family: var(--sans); font-size: 10px; letter-spacing: .08em; }
.detail-tag.is-gold { color: var(--gold); }
.detail-copy h3 { margin: 3px 0 4px; font-size: 18px; font-weight: 400; }
.detail-copy p { margin: 0; color: var(--ink-2); font-size: 12.5px; line-height: 1.75; }
.detail-copy ul { display: flex; flex-wrap: wrap; gap: 4px 14px; margin: 8px 0 0; padding: 0; list-style: none; color: var(--ink-3); font-size: 11px; }
.detail-copy li { display: inline-flex; gap: 4px; align-items: baseline; }
.detail-copy li::before { content: "·"; color: var(--blue); }
.detail-side { display: grid; gap: 7px; align-content: start; }
.detail-side-label { color: var(--ink-3); font-family: var(--sans); font-size: 10px; }
.detail-mini { display: grid; gap: 2px; padding: 7px 8px; border-left: 2px solid var(--line-2); background: var(--paper); }
.detail-mini b { color: var(--ink-2); font-family: var(--sans); font-size: 10.5px; font-weight: 500; }
.detail-mini span { color: var(--ink-3); font-size: 10.5px; line-height: 1.5; }
.tech-canvas { display: grid; grid-template-columns: minmax(0, 1fr) minmax(230px, .85fr); gap: 22px; position: relative; }
.tech-main, .tech-side { display: flex; flex-direction: column; }
.tech-main { max-width: 330px; }
.tech-node, .tech-evidence { width: 100%; text-align: left; }
.tech-node.is-key { border-color: var(--gold-line); background: var(--gold-soft); }
.tech-node.is-key b { color: var(--gold); }
.tech-node.is-final { border-color: var(--green); background: #187a4d0d; }
.tech-node.is-final b { color: var(--green); }
.tech-evidence { display: grid; grid-template-columns: 22px minmax(0, 1fr); gap: 2px 4px; align-items: center; padding: 7px 8px; border: 1px solid var(--line); border-radius: 7px; background: var(--paper); }
.tech-evidence:hover, .tech-evidence.is-active { border-color: var(--gold-line); background: var(--gold-soft); }
.tech-evidence.is-active b { color: var(--gold); }
.evidence-join { display: flex; align-items: center; gap: 4px; margin-top: 8px; color: var(--gold); font-family: var(--sans); font-size: 10px; }
.tech-lock { position: absolute; right: 0; bottom: 0; display: flex; gap: 9px; width: 230px; padding: 11px; border: 1px solid var(--gold-line); border-radius: 9px; background: var(--gold-soft); color: var(--gold); }
.tech-lock div { display: grid; gap: 3px; }
.tech-lock b { font-family: var(--sans); font-size: 11px; font-weight: 500; }
.tech-lock span { color: var(--ink-2); font-size: 10.5px; line-height: 1.55; }
.engine-panel { margin-bottom: 16px; padding: 20px; border: 1px solid var(--line); border-radius: 12px; background: var(--surface); }
.panel-head { display: flex; justify-content: space-between; align-items: flex-start; gap: 16px; margin-bottom: 14px; }
.compare-top { display: grid; grid-template-columns: 1fr 1fr; gap: 10px; margin-bottom: 14px; }
.topology-card { padding: 12px 13px; border: 1px solid var(--line); border-radius: 9px; background: var(--paper); }
.topology-card.is-agent { border-left: 3px solid var(--blue); }
.topology-card.is-tech { border-left: 3px solid var(--gold); }
.topology-icon { display: grid; place-items: center; width: 28px; height: 28px; margin-bottom: 6px; border-radius: 7px; background: var(--surface); color: var(--blue); }
.topology-card.is-tech .topology-icon { color: var(--gold); }
.topology-card b { display: block; color: var(--ink-2); font-family: var(--sans); font-size: 12px; font-weight: 500; }
.topology-card span { display: block; margin-top: 2px; color: var(--ink-3); font-family: var(--mono); font-size: 10px; }
.topology-card small { display: block; margin-top: 5px; color: var(--ink-3); font-size: 10.5px; line-height: 1.5; }
.compare-table { border-top: 1px solid var(--line); }
.compare-row { display: grid; grid-template-columns: 92px 1fr 1fr; gap: 12px; padding: 9px 0; border-bottom: 1px solid var(--line); color: var(--ink-2); font-size: 11.5px; line-height: 1.6; }
.compare-row.is-head { color: var(--ink); font-family: var(--sans); font-size: 11.5px; font-weight: 500; }
.compare-row.is-head span { display: inline-flex; align-items: center; gap: 5px; }
.compare-label { color: var(--ink-3); font-family: var(--sans); font-size: 10.5px; }
.zcode-grid { display: grid; grid-template-columns: repeat(3, 1fr); gap: 10px; }
.zcode-col { padding: 12px; border: 1px solid var(--line); border-radius: 8px; background: var(--paper); }
.zcode-col.is-green { border-top: 2px solid var(--green); }
.zcode-col.is-blue { border-top: 2px solid var(--blue); }
.zcode-col.is-muted { border-top: 2px solid var(--line-2); }
.zcode-title { display: inline-flex; align-items: center; gap: 5px; margin-bottom: 8px; font-family: var(--sans); font-size: 11.5px; }
.zcode-col.is-green .zcode-title { color: var(--green); }
.zcode-col.is-blue .zcode-title { color: var(--blue); }
.zcode-col.is-muted .zcode-title { color: var(--ink-3); }
.zcode-item { display: flex; gap: 3px; padding: 4px 0; border-top: 1px solid var(--line); color: var(--ink-2); font-size: 10.5px; line-height: 1.55; }
.zcode-item svg { flex: none; margin-top: 2px; color: var(--ink-3); }
.extend-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 10px; }
.extend-card { padding: 12px; border: 1px solid var(--line); border-radius: 8px; background: var(--paper); }
.extend-card > span { display: grid; place-items: center; width: 27px; height: 27px; margin-bottom: 6px; border-radius: 6px; background: var(--surface); color: var(--blue); }
.extend-card b { display: block; margin-bottom: 3px; font-family: var(--sans); font-size: 12px; font-weight: 500; }
.extend-card p { margin: 0; color: var(--ink-2); font-size: 11px; line-height: 1.65; }
.extend-principle { display: flex; gap: 8px; margin-top: 12px; padding: 10px 11px; border-radius: 8px; background: var(--blue-soft); color: var(--ink-2); font-size: 11px; line-height: 1.65; }
.extend-principle svg { flex: none; color: var(--blue); }
@media (max-width: 1060px) {
  .agent-canvas { grid-template-columns: 1fr; }
  .input-rail, .tool-rail { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); align-items: start; }
  .input-rail .rail-label, .tool-rail .rail-label { grid-column: 1 / -1; }
  .input-rail .rail-arrow, .tool-rail .rail-arrow { display: none; }
  .tool-rail .boundary-note { grid-column: 1 / -1; }
  .loop-wrap { max-width: 520px; }
  .loop-node { width: 135px; }
  .loop-center { width: 100px; height: 100px; }
  .tech-canvas { grid-template-columns: 1fr 1fr; }
  .tech-lock { position: static; width: auto; margin-top: 12px; }
}
@media (max-width: 900px) {
  .engine-hero { flex-direction: column; align-items: flex-start; gap: 14px; }
  .engine-mode-switch { flex-direction: row; }
  .agent-canvas, .tech-canvas { grid-template-columns: 1fr; }
  .input-rail, .tool-rail { display: grid; grid-template-columns: repeat(2, 1fr); align-items: start; }
  .input-rail .rail-label, .tool-rail .rail-label { grid-column: 1 / -1; }
  .rail-arrow { display: none; }
  .loop-wrap { height: 330px; max-width: 440px; }
  .tech-main { max-width: none; }
  .tech-lock { position: static; width: auto; }
  .compare-top, .extend-grid, .zcode-grid { grid-template-columns: 1fr; }
}
@media (max-width: 620px) {
  .engine-stage, .engine-panel { padding: 14px; }
  .loop-wrap { height: 410px; }
  .loop-node { width: 150px; }
  .loop-node.is-top { top: 0; }
  .loop-node.is-right { right: 0; }
  .loop-node.is-bottom { bottom: 0; }
  .loop-node.is-left { left: 0; }
  .loop-center { width: 88px; height: 88px; }
  .compare-row { grid-template-columns: 74px 1fr 1fr; gap: 7px; font-size: 10.5px; }
  .output-rail { align-items: flex-start; flex-direction: column; }
}
</style>
