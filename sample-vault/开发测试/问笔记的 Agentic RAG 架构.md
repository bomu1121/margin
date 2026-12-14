---
id: 1f938309-675e-422d-a096-fd4e46228f86
标题: 问笔记的 Agentic RAG 架构
类型: HTML
来源: 本地
作者: 页边笔记
创建日期: 2026-12-01
tags:
  - 领域/技术
  - 主题/AI Agent
  - 主题/RAG
  - 项目/页边笔记
  - 格式/HTML
---

<div id="yebian-chat-arch">
  <style>
    #yebian-chat-arch {
      --yca-accent: var(--viz-series-1, var(--primary));
      --yca-soft: color-mix(in srgb, var(--muted) 55%, transparent);
      --yca-soft-2: color-mix(in srgb, var(--muted) 32%, transparent);
      --yca-line: var(--border);
      box-sizing: border-box;
      width: 100%;
      max-width: 1120px;
      margin: 0 auto;
      color: var(--foreground);
    }

    #yebian-chat-arch *,
    #yebian-chat-arch *::before,
    #yebian-chat-arch *::after {
      box-sizing: border-box;
    }

    #yebian-chat-arch code {
      overflow-wrap: anywhere;
    }

    #yebian-chat-arch strong {
      font-weight: 500;
    }

    #yebian-chat-arch .yca-head {
      display: flex;
      flex-wrap: wrap;
      align-items: flex-end;
      justify-content: space-between;
      gap: 14px;
      padding-bottom: 12px;
      border-bottom: 1px solid var(--yca-line);
    }

    #yebian-chat-arch .yca-eyebrow {
      margin: 0 0 4px;
      color: var(--muted-foreground);
      letter-spacing: 0.08em;
      text-transform: uppercase;
    }

    #yebian-chat-arch h1 {
      margin: 0;
    }

    #yebian-chat-arch .yca-sub {
      max-width: 720px;
      margin: 8px 0 0;
      color: var(--muted-foreground);
    }

    #yebian-chat-arch .yca-meta-line {
      display: flex;
      flex-wrap: wrap;
      gap: 5px 10px;
      margin: 7px 0 0;
      color: var(--muted-foreground);
    }

    #yebian-chat-arch .yca-meta-line span + span::before {
      content: "·";
      margin-right: 10px;
      color: var(--border);
    }

    #yebian-chat-arch .yca-legend {
      display: flex;
      flex-wrap: wrap;
      gap: 10px 16px;
      padding-bottom: 2px;
      color: var(--muted-foreground);
    }

    #yebian-chat-arch .yca-legend > span {
      display: inline-flex;
      align-items: center;
      gap: 6px;
    }

    #yebian-chat-arch .yca-key {
      display: inline-block;
      width: 22px;
      height: 10px;
      border-radius: 2px;
    }

    #yebian-chat-arch .yca-key.is-solid {
      border: 1px solid var(--muted-foreground);
      background: var(--yca-soft);
    }

    #yebian-chat-arch .yca-key.is-dashed {
      border: 1px dashed var(--muted-foreground);
    }

    #yebian-chat-arch .yca-layout {
      display: grid;
      grid-template-columns: minmax(0, 1fr) 286px;
      gap: 22px;
      align-items: start;
      padding-top: 16px;
    }

    #yebian-chat-arch .yca-flow {
      display: flex;
      min-width: 0;
      flex-direction: column;
    }

    #yebian-chat-arch .yca-layer {
      display: grid;
      grid-template-columns: 52px minmax(0, 1fr);
      gap: 11px;
      align-items: start;
    }

    #yebian-chat-arch .yca-lane {
      display: flex;
      flex-direction: column;
      gap: 1px;
      padding-top: 13px;
      color: var(--muted-foreground);
    }

    #yebian-chat-arch .yca-num {
      color: var(--foreground);
      font-variant-numeric: tabular-nums;
      font-weight: 500;
    }

    #yebian-chat-arch .yca-layer-body {
      min-width: 0;
    }

    #yebian-chat-arch .yca-node {
      display: block;
      width: 100%;
      margin: 0;
      padding: 12px 14px;
      border: 1px solid var(--yca-line);
      border-radius: 11px;
      background: var(--yca-soft);
      color: inherit;
      font: inherit;
      text-align: left;
      -webkit-appearance: none;
      appearance: none;
      transition: border-color 140ms ease, background 140ms ease, box-shadow 140ms ease;
    }

    #yebian-chat-arch .yca-node:hover {
      border-color: color-mix(in srgb, var(--yca-accent) 38%, var(--yca-line));
    }

    #yebian-chat-arch .yca-node[aria-pressed="true"] {
      border-color: var(--yca-accent);
      background: color-mix(in srgb, var(--yca-accent) 7%, var(--yca-soft));
      box-shadow: inset 3px 0 0 var(--yca-accent);
    }

    #yebian-chat-arch .yca-node-head {
      display: flex;
      flex-wrap: wrap;
      align-items: center;
      justify-content: space-between;
      gap: 5px 10px;
    }

    #yebian-chat-arch .yca-node-title {
      font-weight: 500;
    }

    #yebian-chat-arch .yca-tag,
    #yebian-chat-arch .yca-kind {
      display: inline-flex;
      align-items: center;
      padding: 1px 7px;
      border: 1px solid var(--border);
      border-radius: 999px;
      color: var(--muted-foreground);
      white-space: nowrap;
    }

    #yebian-chat-arch .yca-tabs {
      display: flex;
      flex-wrap: wrap;
      gap: 4px;
      margin-top: 9px;
    }

    #yebian-chat-arch .yca-tab {
      display: inline-flex;
      align-items: center;
      padding: 1px 7px;
      border: 1px solid transparent;
      border-radius: 5px;
      color: var(--muted-foreground);
    }

    #yebian-chat-arch .yca-tab.is-on {
      border-color: var(--primary);
      background: var(--primary);
      color: var(--primary-foreground);
    }

    #yebian-chat-arch .yca-grid2 {
      display: grid;
      grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
      gap: 0;
      margin-top: 10px;
    }

    #yebian-chat-arch .yca-mini {
      display: block;
      min-width: 0;
      padding-right: 12px;
    }

    #yebian-chat-arch .yca-mini + .yca-mini {
      padding-right: 0;
      padding-left: 12px;
      border-left: 1px solid var(--border);
    }

    #yebian-chat-arch .yca-mini-title {
      display: block;
      font-weight: 500;
    }

    #yebian-chat-arch .yca-line {
      display: block;
      margin-top: 3px;
      color: var(--muted-foreground);
    }

    #yebian-chat-arch .yca-chips {
      display: flex;
      flex-wrap: wrap;
      gap: 4px;
      margin-top: 9px;
    }

    #yebian-chat-arch .yca-chip {
      display: inline-block;
      padding: 1px 6px;
      border: 1px solid var(--border);
      border-radius: 5px;
      background: var(--background);
      color: var(--foreground);
    }

    #yebian-chat-arch .yca-link {
      display: flex;
      flex-wrap: wrap;
      align-items: center;
      gap: 7px 10px;
      margin: 5px 0 5px 63px;
      color: var(--muted-foreground);
    }

    #yebian-chat-arch .yca-link-line {
      flex: 1 1 24px;
      height: 1px;
      min-width: 18px;
      background: linear-gradient(90deg, var(--border), transparent);
    }

    #yebian-chat-arch .yca-service-head {
      display: flex;
      flex-wrap: wrap;
      align-items: center;
      gap: 5px 9px;
      padding-bottom: 8px;
      border-bottom: 1px solid var(--yca-line);
    }

    #yebian-chat-arch .yca-service-note {
      display: block;
      flex-basis: 100%;
      color: var(--muted-foreground);
    }

    #yebian-chat-arch .yca-pipeline {
      display: flex;
      flex-direction: column;
    }

    #yebian-chat-arch .yca-stage {
      display: grid;
      grid-template-columns: 22px minmax(0, 1fr) auto;
      gap: 9px;
      align-items: center;
      width: 100%;
      margin: 0;
      padding: 9px 5px 9px 2px;
      border: 0;
      border-top: 1px solid var(--border);
      border-radius: 0;
      background: transparent;
      color: inherit;
      font: inherit;
      text-align: left;
      -webkit-appearance: none;
      appearance: none;
      transition: background 140ms ease, box-shadow 140ms ease;
    }

    #yebian-chat-arch .yca-stage:first-child {
      border-top: 0;
    }

    #yebian-chat-arch .yca-stage:hover {
      background: color-mix(in srgb, var(--muted) 42%, transparent);
    }

    #yebian-chat-arch .yca-stage[aria-pressed="true"] {
      background: color-mix(in srgb, var(--yca-accent) 7%, transparent);
      box-shadow: inset 3px 0 0 var(--yca-accent);
    }

    #yebian-chat-arch .yca-stage-no {
      display: grid;
      place-items: center;
      width: 21px;
      height: 21px;
      border: 1px solid var(--border);
      border-radius: 50%;
      color: var(--muted-foreground);
      font-variant-numeric: tabular-nums;
    }

    #yebian-chat-arch .yca-stage-body {
      display: block;
      min-width: 0;
    }

    #yebian-chat-arch .yca-stage-title {
      display: block;
      font-weight: 500;
    }

    #yebian-chat-arch .yca-stage-line {
      display: block;
      margin-top: 2px;
      color: var(--muted-foreground);
    }

    #yebian-chat-arch .yca-kind {
      border-style: dashed;
      color: var(--muted-foreground);
    }

    #yebian-chat-arch .yca-loopnote {
      display: flex;
      flex-wrap: wrap;
      justify-content: space-between;
      gap: 4px 12px;
      padding-top: 7px;
      border-top: 1px solid var(--border);
      color: var(--muted-foreground);
    }

    #yebian-chat-arch .yca-deps {
      display: grid;
      grid-template-columns: minmax(0, 1.4fr) minmax(0, 1fr);
      gap: 10px;
    }

    #yebian-chat-arch .yca-data-grid {
      display: grid;
      grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
      gap: 7px 12px;
      margin-top: 9px;
    }

    #yebian-chat-arch .yca-data-item {
      min-width: 0;
      padding-top: 5px;
      border-top: 1px solid var(--border);
    }

    #yebian-chat-arch .yca-data-item strong {
      display: block;
    }

    #yebian-chat-arch .yca-data-item span {
      display: block;
      color: var(--muted-foreground);
    }

    #yebian-chat-arch .yca-side {
      position: sticky;
      top: 0;
      min-width: 0;
      padding-left: 16px;
      border-left: 1px solid var(--yca-line);
    }

    #yebian-chat-arch .yca-side-kicker {
      margin: 0 0 5px;
      color: var(--muted-foreground);
      letter-spacing: 0.06em;
      text-transform: uppercase;
    }

    #yebian-chat-arch .yca-side h2 {
      margin: 0;
    }

    #yebian-chat-arch .yca-side-summary {
      margin: 7px 0 0;
      color: var(--muted-foreground);
    }

    #yebian-chat-arch .yca-meta {
      display: grid;
      gap: 6px;
      margin: 12px 0;
    }

    #yebian-chat-arch .yca-meta > div {
      display: grid;
      grid-template-columns: 34px minmax(0, 1fr);
      gap: 7px;
    }

    #yebian-chat-arch .yca-meta dt {
      color: var(--muted-foreground);
    }

    #yebian-chat-arch .yca-meta dd {
      min-width: 0;
      margin: 0;
    }

    #yebian-chat-arch .yca-points {
      display: grid;
      gap: 6px;
      margin: 0;
      padding-left: 18px;
    }

    #yebian-chat-arch .yca-boundary {
      margin: 12px 0 0;
      padding-left: 9px;
      border-left: 2px solid var(--orange);
      color: var(--muted-foreground);
    }

    #yebian-chat-arch .yca-gaps {
      margin-top: 20px;
      padding-top: 13px;
      border-top: 1px solid var(--yca-line);
    }

    #yebian-chat-arch .yca-gaps-head {
      display: flex;
      flex-wrap: wrap;
      align-items: baseline;
      justify-content: space-between;
      gap: 4px 12px;
    }

    #yebian-chat-arch .yca-gaps-head h2 {
      margin: 0;
    }

    #yebian-chat-arch .yca-gaps-head span {
      color: var(--muted-foreground);
    }

    #yebian-chat-arch .yca-gap-grid {
      display: grid;
      grid-template-columns: repeat(3, minmax(0, 1fr));
      gap: 8px;
      margin-top: 9px;
    }

    #yebian-chat-arch .yca-gap {
      min-width: 0;
      padding: 8px 9px;
      border: 1px dashed color-mix(in srgb, var(--border) 72%, var(--muted-foreground));
      border-radius: 8px;
    }

    #yebian-chat-arch .yca-gap-title {
      display: block;
      font-weight: 500;
    }

    #yebian-chat-arch .yca-gap span + span {
      display: block;
      margin-top: 2px;
      color: var(--muted-foreground);
    }

    #yebian-chat-arch .yca-proof {
      margin: 15px 0 0;
      padding-top: 10px;
      border-top: 1px solid var(--yca-line);
      color: var(--muted-foreground);
    }

    #yebian-chat-arch .yca-proof strong {
      color: var(--foreground);
    }

    #yebian-chat-arch .yca-proof-caveat {
      display: block;
      margin-top: 3px;
    }

    @media (max-width: 900px) {
      #yebian-chat-arch .yca-layout {
        grid-template-columns: minmax(0, 1fr);
        gap: 16px;
      }

      #yebian-chat-arch .yca-side {
        position: static;
        padding-top: 13px;
        padding-left: 0;
        border-top: 1px solid var(--yca-line);
        border-left: 0;
      }
    }

    @media (max-width: 720px) {
      #yebian-chat-arch .yca-layer {
        grid-template-columns: minmax(0, 1fr);
        gap: 5px;
      }

      #yebian-chat-arch .yca-lane {
        flex-direction: row;
        align-items: baseline;
        gap: 7px;
        padding-top: 0;
      }

      #yebian-chat-arch .yca-link {
        margin-left: 0;
      }

      #yebian-chat-arch .yca-deps {
        grid-template-columns: minmax(0, 1fr);
      }

      #yebian-chat-arch .yca-gap-grid {
        grid-template-columns: repeat(2, minmax(0, 1fr));
      }
    }

    @media (max-width: 520px) {
      #yebian-chat-arch .yca-grid2,
      #yebian-chat-arch .yca-data-grid,
      #yebian-chat-arch .yca-gap-grid {
        grid-template-columns: minmax(0, 1fr);
      }

      #yebian-chat-arch .yca-mini {
        padding-right: 0;
      }

      #yebian-chat-arch .yca-mini + .yca-mini {
        margin-top: 8px;
        padding-top: 8px;
        padding-left: 0;
        border-top: 1px solid var(--border);
        border-left: 0;
      }

      #yebian-chat-arch .yca-stage {
        grid-template-columns: 22px minmax(0, 1fr);
      }

      #yebian-chat-arch .yca-kind {
        grid-column: 2;
        justify-self: start;
      }
    }
  </style>

  <header class="yca-head">
    <div>
      <p class="yca-eyebrow text-small">页边笔记 · 问笔记 · P301–P303</p>
      <h1>本地笔记库的 Agentic RAG 架构</h1>
      <p class="yca-sub">从右页边的一次提问，到可核对的笔记引用。实线是已落地，虚线是尚未实现的能力边界。点击任一模块查看代码位置、输入输出与约束。</p>
      <p class="yca-meta-line text-small">
        <span>81 篇笔记</span>
        <span>Rust + Vue 3</span>
        <span>SQLite 本地持久化</span>
      </p>
    </div>
    <div class="yca-legend text-small" aria-label="图例">
      <span><i class="yca-key is-solid" aria-hidden="true"></i>已实现</span>
      <span><i class="yca-key is-dashed" aria-hidden="true"></i>未实现 / 边界</span>
    </div>
  </header>

  <div class="yca-layout">
    <div class="yca-flow" role="group" aria-label="问笔记架构分层">
      <section class="yca-layer" aria-label="界面层">
        <div class="yca-lane">
          <span class="yca-num">01</span>
          <span class="text-small">界面</span>
        </div>
        <div class="yca-layer-body">
          <button type="button" class="yca-node cursor-interaction" data-node="ui" aria-pressed="false">
            <span class="yca-node-head">
              <span class="yca-node-title">NoteView · 统一右页边</span>
              <span class="yca-tag text-small">Vue 3</span>
            </span>
            <span class="yca-tabs" aria-hidden="true">
              <span class="yca-tab is-on">问</span>
              <span class="yca-tab">标注</span>
              <span class="yca-tab">出处</span>
              <span class="yca-tab">关联</span>
              <span class="yca-tab">目录</span>
              <span class="yca-tab">信息</span>
            </span>
            <span class="yca-grid2">
              <span class="yca-mini">
                <span class="yca-mini-title"><code>NoteChatPanel.vue</code></span>
                <span class="yca-line text-small">全库 / 本篇 · 本篇对话归属 · 历史 本篇 / 全部</span>
                <span class="yca-line text-small">实时阶段 · [S#] · 来源 / 轨迹 · 停止</span>
              </span>
              <span class="yca-mini">
                <span class="yca-mini-title">引用回跳</span>
                <span class="yca-line text-small"><code>/note/:id?cite=…</code> → block 匹配</span>
                <span class="yca-line text-small">页边不收起 · 目标闪 2s</span>
              </span>
            </span>
          </button>
        </div>
      </section>

      <div class="yca-link" aria-hidden="true">
        <span class="text-small">↓ invoke · 7 个 command</span>
        <span class="yca-link-line"></span>
        <span class="text-small">↑ chat-step · 5 种阶段</span>
      </div>

      <section class="yca-layer" aria-label="命令边界">
        <div class="yca-lane">
          <span class="yca-num">02</span>
          <span class="text-small">桥接</span>
        </div>
        <div class="yca-layer-body">
          <button type="button" class="yca-node cursor-interaction" data-node="ipc" aria-pressed="false">
            <span class="yca-node-head">
              <span class="yca-node-title">lib.rs · Tauri IPC</span>
              <span class="yca-tag text-small">边界</span>
            </span>
            <span class="yca-chips">
              <code class="yca-chip text-small">chat_threads</code>
              <code class="yca-chip text-small">chat_thread_get</code>
              <code class="yca-chip text-small">chat_thread_new</code>
              <code class="yca-chip text-small">chat_thread_delete</code>
              <code class="yca-chip text-small">chat_ask</code>
              <code class="yca-chip text-small">chat_cancel</code>
              <code class="yca-chip text-small">chat_search</code>
            </span>
            <span class="yca-line text-small">同步线程 CRUD · 异步问答 · 取消 · 无模型检索（评测）</span>
          </button>
        </div>
      </section>

      <div class="yca-link" aria-hidden="true">
        <span class="text-small">↓ chat_ask（异步）</span>
        <span class="yca-link-line"></span>
        <span class="text-small">↑ ChatAskResult · chat-step</span>
      </div>

      <section class="yca-layer" aria-label="编排层">
        <div class="yca-lane">
          <span class="yca-num">03</span>
          <span class="text-small">编排</span>
        </div>
        <div class="yca-layer-body">
          <div class="yca-service-head">
            <span class="yca-node-title">ResearchChatService</span>
            <code class="yca-file text-small">research_chat.rs</code>
            <span class="yca-tag text-small">Rust</span>
            <span class="yca-service-note text-small"><code>ask()</code> 先确定线程归属（<code>note_id</code> 不被覆盖）→ 读最近 6 条历史 → 写 user 消息</span>
          </div>
          <div class="yca-pipeline">
            <button type="button" class="yca-stage cursor-interaction" data-node="plan" aria-pressed="false">
              <span class="yca-stage-no text-small">1</span>
              <span class="yca-stage-body">
                <span class="yca-stage-title">规划 <code>plan_queries()</code></span>
                <span class="yca-stage-line text-small">2–4 条检索短句 + tags / people / events + intent；失败回退原问题</span>
              </span>
              <span class="yca-kind text-small">LLM</span>
            </button>
            <button type="button" class="yca-stage cursor-interaction" data-node="retrieval" aria-pressed="true">
              <span class="yca-stage-no text-small">2</span>
              <span class="yca-stage-body">
                <span class="yca-stage-title">检索 <code>build_corpus()</code> → <code>retrieve()</code></span>
                <span class="yca-stage-line text-small">BM25 + 可选 dense（API）→ RRF → 可选 rerank（API）；top 8 · S1…S8</span>
              </span>
              <span class="yca-kind text-small">程序 + API</span>
            </button>
            <button type="button" class="yca-stage cursor-interaction" data-node="gate" aria-pressed="false">
              <span class="yca-stage-no text-small">3</span>
              <span class="yca-stage-body">
                <span class="yca-stage-title">证据闸门</span>
                <span class="yca-stage-line text-small">无证据 → 确定性拒答；不进入回答模型与工具循环</span>
              </span>
              <span class="yca-kind text-small">程序</span>
            </button>
            <button type="button" class="yca-stage cursor-interaction" data-node="tools" aria-pressed="false">
              <span class="yca-stage-no text-small">4</span>
              <span class="yca-stage-body">
                <span class="yca-stage-title">工具循环 <code>execute_tool()</code></span>
                <span class="yca-stage-line text-small">4 个工具 · 最多 5 轮 · 结果回填同一证据台账 · 新 S#</span>
              </span>
              <span class="yca-kind text-small">LLM + tools</span>
            </button>
            <button type="button" class="yca-stage cursor-interaction" data-node="citation" aria-pressed="false">
              <span class="yca-stage-no text-small">5</span>
              <span class="yca-stage-body">
                <span class="yca-stage-title">引用校验 <code>validate_citations()</code></span>
                <span class="yca-stage-line text-small">未知 [S#] → [?]；只返回真正用到的来源；标记 grounded</span>
              </span>
              <span class="yca-kind text-small">程序</span>
            </button>
            <button type="button" class="yca-stage cursor-interaction" data-node="persist" aria-pressed="false">
              <span class="yca-stage-no text-small">6</span>
              <span class="yca-stage-body">
                <span class="yca-stage-title">落库 <code>chat_messages</code></span>
                <span class="yca-stage-line text-small">assistant + citations + trace；线程详情返回界面</span>
              </span>
              <span class="yca-kind text-small">SQLite</span>
            </button>
          </div>
          <div class="yca-loopnote text-small">
            <span>↺ 检索与工具共用同一证据台账；工具最多 5 轮</span>
            <span>没有证据就不让模型补常识</span>
          </div>
        </div>
      </section>

      <div class="yca-link" aria-hidden="true">
        <span class="text-small">↓ 读笔记 / 写线程</span>
        <span class="yca-link-line"></span>
        <span class="text-small">↑ 模型响应 / 证据</span>
      </div>

      <section class="yca-layer" aria-label="依赖层">
        <div class="yca-lane">
          <span class="yca-num">04</span>
          <span class="text-small">依赖</span>
        </div>
        <div class="yca-layer-body">
          <div class="yca-deps">
            <button type="button" class="yca-node cursor-interaction" data-node="data" aria-pressed="false">
              <span class="yca-node-head">
                <span class="yca-node-title">本地数据层</span>
                <span class="yca-tag text-small">SQLite / note store</span>
              </span>
              <span class="yca-data-grid">
                <span class="yca-data-item">
                  <strong class="text-small"><code>chat_threads</code></strong>
                  <span class="text-small">owner note_id · title · scope · 同步</span>
                </span>
                <span class="yca-data-item">
                  <strong class="text-small"><code>chat_messages</code></strong>
                  <span class="text-small">role · content · citations · trace · 同步</span>
                </span>
                <span class="yca-data-item">
                  <strong class="text-small">笔记库</strong>
                  <span class="text-small">81 篇正文 · tags · people · events</span>
                </span>
                <span class="yca-data-item">
                  <strong class="text-small">annotations</strong>
                  <span class="text-small">用户标注 · 工具按需读取</span>
                </span>
              </span>
              <span class="yca-line text-small"><code>chat_chunk_embeddings</code> · 可选 API 向量缓存（model / hash / blob）</span>
            </button>
            <button type="button" class="yca-node cursor-interaction" data-node="model" aria-pressed="false">
              <span class="yca-node-head">
                <span class="yca-node-title">OpenAI 兼容模型</span>
                <span class="yca-tag text-small">外部 · 需联网</span>
              </span>
              <span class="yca-line text-small">planner / answer / tool calls</span>
              <span class="yca-line text-small"><code>ProductionService.chat_ai_config()</code></span>
              <span class="yca-line text-small">可选 embedding / rerank API：SiliconFlow / Jina</span>
              <span class="yca-line text-small">无本地模型 · 离线不可用</span>
            </button>
          </div>
        </div>
      </section>
    </div>

    <aside class="yca-side" aria-live="polite" aria-atomic="true">
      <p class="yca-side-kicker text-small" id="yca-detail-kicker">03 · 编排 / 检索</p>
      <h2 id="yca-detail-title">BM25 + 可选 dense + RRF</h2>
      <p class="yca-side-summary" id="yca-detail-summary">先拆检索短句，再融合 BM25 与可选 API 向量；配置 API 时再做 rerank，失败自动回退。</p>
      <dl class="yca-meta text-small">
        <div>
          <dt>代码</dt>
          <dd><code id="yca-detail-code">research_chat.rs · retrieve_hybrid() / rag_api.rs</code></dd>
        </div>
        <div>
          <dt>输入</dt>
          <dd id="yca-detail-input">问题、planner queries、scope、current note</dd>
        </div>
        <div>
          <dt>输出</dt>
          <dd id="yca-detail-output">top 8 ChatCitation（S1…S8）</dd>
        </div>
      </dl>
      <ul class="yca-points" id="yca-detail-points">
        <li>81 篇笔记每次现读现切块；跳过 frontmatter、代码块、HTML 注释。</li>
        <li>中文 bigram + ASCII 词；BM25 k1=1.2 / b=0.75；IDF 门槛 0.32 / 0.12。</li>
        <li>可选 API dense：BM25 top 50 + dense top 50 → RRF k=60 → top 30。</li>
        <li>可选 API rerank：30 候选 → 8；当前笔记 +0.006；每篇最多 3 段（本篇 8 段）。</li>
      </ul>
      <p class="yca-boundary text-small" id="yca-detail-boundary">dense/rerank 需要单独 API Key；未配置或失败回退 BM25。真实 SiliconFlow 已验；0.48 门禁是 bge-m3 的 44 条校准值，换模型要重标。</p>
    </aside>
  </div>

  <section class="yca-gaps" aria-label="未实现的能力">
    <div class="yca-gaps-head">
      <h2>诚实边界</h2>
      <span class="text-small">这些是当前实现里没有的东西，不藏在图后面。</span>
    </div>
    <div class="yca-gap-grid">
      <div class="yca-gap">
        <span class="yca-gap-title">dense 门禁校准</span>
        <span class="text-small">0.48 只在 bge-m3 的 40+4 条上校准；换模型或更大语料必须重标。</span>
      </div>
      <div class="yca-gap">
        <span class="yca-gap-title">持久化 chunk 索引</span>
        <span class="text-small">每次提问重读并切块；10k 篇需要索引与增量更新。</span>
      </div>
      <div class="yca-gap">
        <span class="yca-gap-title">True token streaming</span>
        <span class="text-small">工具阶段实时；最终答案是完整响应后的逐字 reveal。</span>
      </div>
      <div class="yca-gap">
        <span class="yca-gap-title">Semantic citation verifier</span>
        <span class="text-small">只校验 [S#] 是否存在；不校验句子是否被证据支持。</span>
      </div>
      <div class="yca-gap">
        <span class="yca-gap-title">CRAG / Self-RAG</span>
        <span class="text-small">有 planner + 工具循环，但没有检索充分性评估、纠正检索或 reflection。</span>
      </div>
      <div class="yca-gap">
        <span class="yca-gap-title">答案级评测</span>
        <span class="text-small">只测检索 hit/MRR；没有 faithfulness、citation support、answer relevancy。</span>
      </div>
      <div class="yca-gap">
        <span class="yca-gap-title">Chat export</span>
        <span class="text-small">对话已同步；还没有导出、分享、重命名或删除撤销。</span>
      </div>
    </div>
  </section>

  <p class="yca-proof text-small">
    <strong>已验证</strong>：BM25 40 条 hit@1 95% / MRR 0.95；API bge-m3 + rerank 40 条 hit@1 **100%** / MRR **1.00** / 拒答 4/4；完整问答 6.4s / 3 段引用 / grounded；首问 15.7s，缓存后检索 1.06–1.26s；cargo test --lib 325 passed / 8 ignored（含聊天同步收敛/删除测试）。
    <span class="yca-proof-caveat">40 条偏标题关键词，100% 不能外推；dense 门禁 0.48 是 bge-m3 专用；引用校验仍是 ID 级；这不是完整的 Agentic RAG。</span>
  </p>

  <script>
    (function () {
      var root = document.getElementById('yebian-chat-arch');
      if (!root) return;

      var details = {
        ui: {
          kicker: '01 · 界面 / 右页边',
          title: '统一右页边 + 按笔记归属的对话',
          summary: '聊天不是独立抽屉，而是右页边的一个 tab；切换笔记时恢复该笔记自己的最近一段对话。',
          code: 'src/views/NoteView.vue · src/components/NoteChatPanel.vue · src/styles/chat.css',
          input: '当前 noteId、scope、问题、route.query.cite',
          output: '消息、[S#] 引用、来源 / 工具轨迹、跳转',
          points: [
            '页边共用宽度、拖拽 resizer 和收起逻辑；聊天与标注、出处、关联、目录、信息并列。',
            'chat_threads.note_id 是归属；ask 只在为空时采用当前笔记，不覆盖已有 owner。',
            '历史支持 本篇 / 全部；打开笔记恢复该篇最近对话，没有就空态。',
            'citation 跳转不收起页边；route.query.cite 时保留当前线程。',
            '回跳按 quote 前 80 / 40 / 20 / 12 字匹配 block；跨段或原文改动只能近似定位。',
            '最终答案是拿到完整响应后的逐字 reveal，不是网络 token stream。'
          ],
          boundary: '≤760 页边整体隐藏；聊天线程/消息已同步，API Key 与向量缓存仍只在本机。'
        },
        ipc: {
          kicker: '02 · 桥接 / Tauri IPC',
          title: '7 个 command + 1 个事件',
          summary: '前端只通过这些命令进入聊天服务；问答是异步的，生成过程通过事件实时回传。',
          code: 'src-tauri/src/lib.rs · src/lib/api.ts · src/types.ts',
          input: '线程 id、问题、scope、note_id、request_id',
          output: '线程详情 / ChatAskResult / chat-step 事件',
          points: [
            '线程：chat_threads / chat_thread_get / chat_thread_new / chat_thread_delete。',
            '问答：chat_ask（异步） / chat_cancel（按 request_id 取消）。',
            'chat_search 不调用模型，只走块级检索，用于评测和调试。',
            'chat-step 推送 plan / retrieve / evidence / tool / answer 五个阶段。'
          ],
          boundary: 'chat_ask 依赖已配置的模型；未配置或非 OpenAI 兼容协议会直接报错。'
        },
        plan: {
          kicker: '03 · 编排 / 规划',
          title: 'LLM 只做检索规划',
          summary: '把自然语言问题拆成 2–4 条检索短句，并抽取实体和意图；失败时退回原问题。',
          code: 'research_chat.rs · plan_queries() / clients::chat',
          input: '问题、当前笔记标题、最近 4 条历史',
          output: 'queries / tags / people / events / intent',
          points: [
            '要求只输出 JSON；解析失败或调用失败 → fallback 原问题。',
            '最多 4 条 query；planner 的 token 计入 usage。',
            '不直接回答，不接触证据。'
          ],
          boundary: 'planner 失败时召回会下降；没有 query expansion 以外的语义改写。'
        },
        retrieval: {
          kicker: '03 · 编排 / 检索',
          title: 'BM25 + 可选 API dense + RRF',
          summary: '先拆检索短句，再融合 BM25 与可选 API 向量；配置 rerank 时再做精排，失败自动回退。',
          code: 'research_chat.rs · retrieve_hybrid() / rag_api.rs',
          input: '问题、planner queries、scope、current note、API 配置',
          output: 'top 8 ChatCitation（S1…S8）',
          points: [
            '81 篇笔记每次现读现切块；跳过 frontmatter、代码块、HTML 注释。',
            '中文 bigram + ASCII 词；BM25 k1=1.2 / b=0.75；IDF 门槛 0.32 / 0.12。',
            '可选 API dense：BM25 top 50 + dense top 50 → RRF k=60 → top 30。',
            '可选 API rerank：30 候选 → 8；当前笔记 +0.006；每篇最多 3 段（本篇 8 段）。'
          ],
          boundary: 'dense/rerank 需要单独 API Key；未配置或失败回退 BM25。真实 SiliconFlow 已验；0.48 门禁是 bge-m3 的 44 条校准值，换模型要重标。'
        },
        gate: {
          kicker: '03 · 编排 / 证据闸门',
          title: '没有证据就不生成',
          summary: '初始检索为空或语料为空时，直接返回确定性的拒答文案，不进入回答模型。',
          code: 'research_chat.rs · answer() 的 early return / no_evidence()',
          input: 'initial citations / corpus',
          output: 'no_evidence 回答 + 空 citations + trace',
          points: [
            '拒答是程序路径，不靠模型自觉。',
            'planner 已经调用过；这里省掉的是回答模型和工具循环。',
            '返回 grounded=false、citations=[]。'
          ],
          boundary: '只判断有没有检索到，不判断证据是否足以回答；充分性仍由模型和用户判断。'
        },
        tools: {
          kicker: '03 · 编排 / 工具循环',
          title: '有界工具循环',
          summary: '模型可以继续搜索、读笔记、找关联、读标注；最多 5 轮，工具结果进入同一证据台账。',
          code: 'research_chat.rs · answer() loop / execute_tool()',
          input: 'evidence pack + messages + tool calls',
          output: 'answer + expanded evidence',
          points: [
            '4 个工具：search_notes / read_note / related_notes / list_annotations。',
            'MAX_ROUNDS=5；MAX_PROMPT_TOKENS=120_000；超预算报错。',
            '每个工具结果分配新的 S#，不会覆盖初始证据。',
            'chat-step 实时推送 tool 阶段。'
          ],
          boundary: '工具循环由模型驱动；没有程序化的“证据足够”停止条件，只有轮数和预算上限。'
        },
        citation: {
          kicker: '03 · 编排 / 引用校验',
          title: '引用是程序化校验的',
          summary: '回答里的每个 [S#] 都必须能在证据台账里找到；未知编号改成 [?]，只返回真正用到的来源。',
          code: 'research_chat.rs · validate_citations()',
          input: 'answer + evidence BTreeMap',
          output: 'cleaned answer + used citations + invalid count + grounded',
          points: [
            '有效引用去重、按编号排序；无效引用计数并给出 warning。',
            '没有引用 → warning；grounded=false。',
            '界面只展示 used citations，不把“检索到但没用”混进依据。'
          ],
          boundary: '只校验 ID 存在，不校验这句话是否真的被该段支持；仍可能过度概括。'
        },
        persist: {
          kicker: '03 · 编排 / 持久化',
          title: '对话按笔记落库',
          summary: '线程归属、消息、引用和工具轨迹写进 SQLite；chat_threads / chat_messages 通过 sync registry 同步到其他设备。',
          code: 'yebian.sqlite · chat_threads / chat_messages',
          input: 'thread id、assistant answer、citations、trace',
          output: 'thread detail / history',
          points: [
            'chat_threads.note_id 只在为空时采用当前笔记，不被后续 ask 覆盖。',
            '线程按 id LWW，消息按 id 追加，删除走墓碑；不同设备对同一笔记新建的线程并存。',
            '最近 6 条消息进入下一次 prompt；标题取问题前 36 字。',
            '历史面板可按 本篇 / 全部 过滤，并显示归属笔记标题。'
          ],
          boundary: '聊天线程/消息已同步；API Key 和 chat_chunk_embeddings 仍只在本机；没有重命名、导出、分享、删除撤销。'
        },
        data: {
          kicker: '04 · 依赖 / 本地数据',
          title: '本地数据 + 可选 API',
          summary: '笔记正文、标注、对话库和向量缓存都在本机；对话线程/消息会同步，只有启用 dense/rerank API 时 chunk 文本和查询才会发给所填服务商。',
          code: 'note store · annotations · yebian.sqlite',
          input: 'note_id、scope、线程 id',
          output: 'chunks、citations、线程与消息',
          points: [
            '全库模式读取笔记列表；本篇模式只读当前笔记。',
            '标注通过 list_annotations 工具按需读取。',
            '对话线程和消息独立于 Markdown 文件，不写回笔记；通过 sync registry 跨设备同步。',
            'chat_chunk_embeddings 缓存可选 API 的 chunk 向量，按 model + hash 复用；不同步。',
            '启用 API 时 chunk 文本会离开本机；不启用时完全本地 BM25。'
          ],
          boundary: '没有持久化 chunk 文本索引；每次提问仍重新读取并切分 81 篇，只复用向量。'
        },
        model: {
          kicker: '04 · 依赖 / 外部模型',
          title: '外部 OpenAI 兼容模型',
          summary: 'planner 和回答 / 工具调用共用现有生产模型配置；没有本地模型 fallback。',
          code: 'ProductionService::chat_ai_config() · clients::chat / chat_tools',
          input: 'system prompt、history、evidence、tool definitions',
          output: 'plan JSON / answer / tool calls / usage',
          points: [
            '使用已配置的 endpoint 和 key；非 OpenAI 协议会被拒绝。',
            'planner 与回答的 token 都计入 usage。',
            'dense/rerank 另配 OpenAI-compatible / Cohere-style API（默认 SiliconFlow），与 chat key 分开。',
            '需要联网；实测样本单次约 5k–16k prompt tokens。'
          ],
          boundary: '模型不可用或未配置时问答失败；dense/rerank 未配置时回退 BM25。'
        }
      };

      var els = {
        kicker: root.querySelector('#yca-detail-kicker'),
        title: root.querySelector('#yca-detail-title'),
        summary: root.querySelector('#yca-detail-summary'),
        code: root.querySelector('#yca-detail-code'),
        input: root.querySelector('#yca-detail-input'),
        output: root.querySelector('#yca-detail-output'),
        points: root.querySelector('#yca-detail-points'),
        boundary: root.querySelector('#yca-detail-boundary')
      };

      function render(key) {
        var detail = details[key];
        if (!detail) return;
        if (els.kicker) els.kicker.textContent = detail.kicker;
        if (els.title) els.title.textContent = detail.title;
        if (els.summary) els.summary.textContent = detail.summary;
        if (els.code) els.code.textContent = detail.code;
        if (els.input) els.input.textContent = detail.input;
        if (els.output) els.output.textContent = detail.output;
        if (els.boundary) els.boundary.textContent = detail.boundary;
        if (els.points) {
          els.points.replaceChildren();
          detail.points.forEach(function (text) {
            var li = document.createElement('li');
            li.textContent = text;
            els.points.appendChild(li);
          });
        }
        var nodes = root.querySelectorAll('[data-node]');
        for (var i = 0; i < nodes.length; i += 1) {
          nodes[i].setAttribute('aria-pressed', nodes[i].getAttribute('data-node') === key ? 'true' : 'false');
        }
      }

      function save(key) {
        try {
          if (window.zcode && typeof window.zcode.setWidgetState === 'function') {
            var result = window.zcode.setWidgetState({ privateContent: { selected: key } });
            if (result && typeof result.catch === 'function') result.catch(function () {});
          }
        } catch (error) {}
      }

      root.addEventListener('click', function (event) {
        var target = event.target;
        if (!(target instanceof Element)) return;
        var node = target.closest('[data-node]');
        if (!node || !root.contains(node)) return;
        var key = node.getAttribute('data-node');
        if (!key || !details[key]) return;
        render(key);
        save(key);
      });

      window.addEventListener('zcode:set_globals', function (event) {
        try {
          var state = event.detail && event.detail.globals && event.detail.globals.widgetState;
          if (state && state.privateContent && details[state.privateContent.selected]) {
            render(state.privateContent.selected);
          }
        } catch (error) {}
      });

      var initial = 'retrieval';
      try {
        var state = window.zcode && window.zcode.widgetState;
        if (state && state.privateContent && details[state.privateContent.selected]) {
          initial = state.privateContent.selected;
        }
      } catch (error) {}
      render(initial);
    })();
  </script>
</div>
<style>#yebian-chat-arch{max-width:1320px;padding:0 8px}</style>
