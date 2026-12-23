---
标题: "AI会学 1.1 需求规格说明书 v1.0"
类型: "需求文档"
来源: "微信文件"
创建日期: "2026-12-21"
更新日期: "2026-12-23"
文档版本: "v1.0"
来源文件: "AI会学_1.1_需求规格说明书_v1.0.md"
原件位置: "Attachments/AI会学/资料原件/AI会学_1.1_需求规格说明书_v1.0.md"
tags:
  - "项目/AI会学"
  - "模块/AI会学1.1"
  - "类型/需求文档"
  - "类型/资料归档"
  - "格式/HTML"
---


<!-- 文档版阅读页；正文由原始 Markdown 转换，原件保留在附件原文件区。 -->
<div id="docpage">
  <style>
    #docpage,
    #docpage *,
    #docpage *::before,
    #docpage *::after {
      box-sizing: border-box;
      letter-spacing: 0;
    }

    #docpage {
      --dp-surface: var(--surface);
      --dp-paper: var(--paper);
      --dp-line: var(--line);
      --dp-line-2: var(--line-2);
      color: var(--ink-2);
      max-width: 1160px;
      margin: 0 auto;
      padding-bottom: 16px;
      font-family: var(--sans);
      font-size: 13.5px;
      line-height: 1.75;
    }

    #docpage button {
      font: inherit;
      color: inherit;
      cursor: pointer;
    }

    #docpage h1,
    #docpage h2,
    #docpage h3,
    #docpage h4,
    #docpage p,
    #docpage ul,
    #docpage ol,
    #docpage blockquote,
    #docpage pre {
      margin: 0;
      padding: 0;
    }

    #docpage svg {
      display: block;
      flex: none;
    }

    #docpage .hero {
      display: grid;
      grid-template-columns: minmax(0, 1fr) 250px;
      gap: 24px;
      padding: 21px 23px 20px;
      border: 1px solid var(--dp-line);
      border-top: 3px solid var(--blue);
      border-radius: 8px;
      background: var(--dp-surface);
    }

    #docpage .eyebrow {
      display: flex;
      align-items: center;
      gap: 7px;
      margin-bottom: 8px;
      color: var(--blue);
      font-size: 11px;
      font-weight: 500;
    }

    #docpage .eyebrow-mark {
      width: 16px;
      height: 2px;
      background: var(--blue);
    }

    #docpage h1 {
      max-width: 22em;
      color: var(--ink);
      font-size: 27px;
      font-weight: 600;
      line-height: 1.28;
      text-wrap: balance;
      overflow-wrap: anywhere;
    }

    #docpage .summary {
      margin-top: 8px;
      color: var(--ink-2);
      font-size: 13px;
      line-height: 1.65;
    }

    #docpage .chips {
      display: flex;
      align-items: center;
      flex-wrap: wrap;
      gap: 5px;
      margin-top: 13px;
    }

    #docpage .chip {
      display: inline-flex;
      align-items: center;
      height: 23px;
      padding: 0 8px;
      border: 1px solid var(--dp-line);
      border-radius: 4px;
      background: var(--dp-paper);
      color: var(--ink-3);
      font-size: 10.5px;
      line-height: 1;
      white-space: nowrap;
    }

    #docpage .chip.is-primary {
      border-color: color-mix(in srgb, var(--blue) 32%, var(--dp-line));
      background: color-mix(in srgb, var(--blue) 8%, var(--dp-surface));
      color: var(--blue);
      font-weight: 500;
    }

    #docpage .hero-info {
      padding-left: 20px;
      border-left: 1px solid var(--dp-line);
    }

    #docpage .hero-info-title {
      margin-bottom: 8px;
      color: var(--ink-3);
      font-size: 10.5px;
      font-weight: 500;
    }

    #docpage .info-row {
      display: flex;
      align-items: baseline;
      justify-content: space-between;
      gap: 12px;
      padding: 4px 0;
      border-bottom: 1px solid color-mix(in srgb, var(--dp-line) 72%, transparent);
      font-size: 11px;
      line-height: 1.5;
    }

    #docpage .info-row:last-child {
      border-bottom: 0;
    }

    #docpage .info-row span {
      color: var(--ink-3);
      white-space: nowrap;
    }

    #docpage .info-row b {
      color: var(--ink-2);
      font-weight: 500;
      text-align: right;
      overflow-wrap: anywhere;
    }

    #docpage .mobile-toc {
      display: none;
      margin-top: 10px;
      border: 1px solid var(--dp-line);
      border-radius: 7px;
      background: var(--dp-surface);
    }

    #docpage .mobile-toc summary {
      cursor: pointer;
      padding: 9px 12px;
      color: var(--ink-2);
      font-size: 12px;
      font-weight: 500;
      list-style: none;
    }

    #docpage .mobile-toc summary::-webkit-details-marker {
      display: none;
    }

    #docpage .mobile-toc .toc-list {
      padding: 0 8px 9px;
      border-top: 1px solid var(--dp-line);
    }

    #docpage .layout {
      display: grid;
      grid-template-columns: 220px minmax(0, 1fr);
      gap: 18px;
      align-items: start;
      margin-top: 12px;
    }

    #docpage .sidebar {
      min-width: 0;
    }

    #docpage .toc {
      position: sticky;
      top: 16px;
      max-height: calc(100vh - 48px);
      overflow: auto;
      padding: 11px 8px 10px;
      border: 1px solid var(--dp-line);
      border-radius: 7px;
      background: var(--dp-surface);
    }

    #docpage .toc-title {
      padding: 0 7px 8px;
      margin-bottom: 5px;
      border-bottom: 1px solid var(--dp-line);
      color: var(--ink-3);
      font-size: 10.5px;
      font-weight: 500;
    }

    #docpage .toc-list {
      display: grid;
      gap: 1px;
    }

    #docpage .toc-link {
      display: block;
      min-width: 0;
      padding: 5px 7px;
      border-left: 2px solid transparent;
      border-radius: 3px;
      color: var(--ink-2);
      text-decoration: none;
      font-size: 11.5px;
      line-height: 1.45;
      overflow-wrap: anywhere;
      transition: background .12s ease, color .12s ease, border-color .12s ease;
    }

    #docpage .toc-link.lv2 {
      margin-top: 3px;
      color: var(--ink);
      font-weight: 500;
    }

    #docpage .toc-link.lv3 {
      padding-left: 15px;
      color: var(--ink-3);
      font-size: 11px;
    }

    #docpage .toc-link:hover {
      background: var(--dp-paper);
      color: var(--ink);
    }

    #docpage .toc-link.is-active {
      border-left-color: var(--blue);
      background: var(--blue-soft);
      color: var(--blue);
    }

    #docpage .sheet {
      min-width: 0;
      overflow: hidden;
      border: 1px solid var(--dp-line);
      border-radius: 8px;
      background: var(--dp-surface);
    }

    #docpage .doc-body {
      padding: 25px 29px 20px;
      font-family: var(--sans);
      font-size: 13.5px;
      line-height: 1.78;
      color: var(--ink-2);
      overflow-wrap: anywhere;
    }

    #docpage .doc-body p {
      margin: 0 0 10px;
    }

    #docpage .doc-body > p:first-child,
    #docpage .doc-body > p + p {
      color: var(--ink-2);
    }

    #docpage .doc-body strong {
      color: var(--ink);
      font-weight: 600;
    }

    #docpage .doc-body em {
      color: var(--ink);
    }

    #docpage .doc-body h2,
    #docpage .doc-body h3,
    #docpage .doc-body h4 {
      scroll-margin-top: 18px;
      color: var(--ink);
      font-family: var(--sans);
      font-weight: 600;
    }

    #docpage .doc-body h2 {
      margin: 30px 0 12px;
      padding-top: 20px;
      border-top: 1px solid var(--dp-line);
      font-size: 19px;
      line-height: 1.4;
    }

    #docpage .doc-body > h2:first-child {
      margin-top: 0;
      padding-top: 0;
      border-top: 0;
    }

    #docpage .doc-body h3 {
      margin: 22px 0 8px;
      padding-left: 10px;
      border-left: 3px solid var(--blue);
      font-size: 15.5px;
      line-height: 1.48;
    }

    #docpage .doc-body h4 {
      margin: 16px 0 6px;
      color: var(--ink-2);
      font-size: 13.5px;
      line-height: 1.45;
    }

    #docpage .doc-body ul,
    #docpage .doc-body ol {
      margin: 7px 0 13px;
      padding-left: 20px;
    }

    #docpage .doc-body li {
      margin: 3px 0;
      padding-left: 1px;
    }

    #docpage .doc-body li::marker {
      color: var(--ink-3);
    }

    #docpage .doc-body li > p {
      margin: 4px 0;
    }

    #docpage .doc-body blockquote {
      margin: 14px 0 16px;
      padding: 10px 13px;
      border-left: 3px solid var(--blue);
      border-radius: 0 5px 5px 0;
      background: var(--blue-soft);
      color: var(--ink-2);
    }

    #docpage .doc-body blockquote p {
      margin: 4px 0;
    }

    #docpage .doc-body blockquote ul,
    #docpage .doc-body blockquote ol {
      margin: 5px 0;
    }

    #docpage .doc-body hr {
      height: 1px;
      margin: 22px 0;
      border: 0;
      background: var(--dp-line);
    }

    #docpage .doc-body code {
      padding: 1px 4px;
      border-radius: 3px;
      background: color-mix(in srgb, var(--ink) 7%, transparent);
      color: var(--ink);
      font-family: var(--mono);
      font-size: .9em;
      overflow-wrap: anywhere;
    }

    #docpage .doc-body pre {
      margin: 12px 0 16px;
      padding: 12px 14px;
      overflow: auto;
      border: 1px solid var(--dp-line);
      border-radius: 6px;
      background: var(--dp-paper);
      font-size: 12px;
      line-height: 1.62;
    }

    #docpage .doc-body pre code {
      padding: 0;
      background: transparent;
      font-size: 12px;
      white-space: pre;
    }

    #docpage .table-wrap {
      position: relative;
      margin: 12px 0 18px;
      overflow-x: auto;
      overflow-y: hidden;
      border: 1px solid var(--dp-line);
      border-radius: 6px;
      background: var(--dp-surface);
    }

    #docpage .table-wrap::-webkit-scrollbar {
      height: 10px;
    }

    #docpage .table-wrap::-webkit-scrollbar-thumb {
      border: 3px solid transparent;
      border-radius: 999px;
      background: var(--dp-line-2);
      background-clip: content-box;
    }

    #docpage .table-hint {
      display: none;
      position: sticky;
      left: 0;
      width: max-content;
      padding: 5px 10px;
      border-bottom: 1px dashed var(--dp-line);
      background: color-mix(in srgb, var(--dp-paper) 86%, var(--dp-surface));
      color: var(--ink-3);
      font-size: 10.5px;
      line-height: 1.4;
    }

    #docpage .table-wrap.has-scroll .table-hint {
      display: block;
    }

    #docpage .table-wrap table {
      width: 100%;
      min-width: 100%;
      margin: 0;
      border-collapse: separate;
      border-spacing: 0;
      font-size: 12.5px;
      line-height: 1.58;
    }

    #docpage .table-wrap th,
    #docpage .table-wrap td {
      min-width: 88px;
      padding: 7px 10px;
      border-right: 1px solid color-mix(in srgb, var(--dp-line) 72%, transparent);
      border-bottom: 1px solid var(--dp-line);
      text-align: left;
      vertical-align: top;
      overflow-wrap: anywhere;
    }

    #docpage .table-wrap th:last-child,
    #docpage .table-wrap td:last-child {
      border-right: 0;
    }

    #docpage .table-wrap tbody tr:last-child td {
      border-bottom: 0;
    }

    #docpage .table-wrap th {
      background: color-mix(in srgb, var(--dp-paper) 82%, var(--dp-surface));
      color: var(--ink);
      font-weight: 600;
      white-space: nowrap;
    }

    #docpage .table-wrap td {
      color: var(--ink-2);
    }

    #docpage .table-wrap td:last-child {
      min-width: 220px;
    }

    #docpage .table-wrap tbody tr:nth-child(even) td {
      background: color-mix(in srgb, var(--dp-paper) 42%, transparent);
    }

    #docpage .doc-body > :last-child {
      margin-bottom: 0;
    }

    #docpage .doc-foot {
      display: flex;
      align-items: center;
      justify-content: space-between;
      flex-wrap: wrap;
      gap: 5px 14px;
      padding: 10px 29px 13px;
      border-top: 1px solid var(--dp-line);
      background: color-mix(in srgb, var(--dp-paper) 55%, var(--dp-surface));
      color: var(--ink-3);
      font-size: 10.5px;
      line-height: 1.5;
    }

    #docpage .doc-foot span {
      overflow-wrap: anywhere;
    }

    #docpage .to-top {
      position: fixed;
      right: 18px;
      bottom: 18px;
      z-index: 10;
      display: grid;
      place-items: center;
      width: 34px;
      height: 34px;
      padding: 0;
      border: 1px solid var(--dp-line-2);
      border-radius: 6px;
      background: var(--dp-surface);
      color: var(--ink-2);
      box-shadow: 0 6px 20px color-mix(in srgb, var(--ink) 12%, transparent);
      opacity: 0;
      pointer-events: none;
      transform: translateY(6px);
      transition: opacity .14s ease, transform .14s ease, border-color .14s ease;
    }

    #docpage .to-top.show {
      opacity: 1;
      pointer-events: auto;
      transform: translateY(0);
    }

    #docpage .to-top:hover {
      border-color: var(--blue);
      color: var(--blue);
    }

    #docpage .to-top:focus-visible,
    #docpage .toc-link:focus-visible {
      outline: 2px solid var(--blue);
      outline-offset: 2px;
    }

    @media (max-width: 920px) {
      #docpage .hero {
        grid-template-columns: minmax(0, 1fr);
        gap: 14px;
      }

      #docpage .hero-info {
        padding-left: 0;
        padding-top: 12px;
        border-left: 0;
        border-top: 1px solid var(--dp-line);
      }

      #docpage .info-row {
        display: inline-flex;
        width: 50%;
        padding-right: 12px;
        border-bottom: 0;
      }

      #docpage .mobile-toc {
        display: block;
      }

      #docpage .layout {
        grid-template-columns: minmax(0, 1fr);
        margin-top: 10px;
      }

      #docpage .sidebar {
        display: none;
      }
    }

    @media (max-width: 620px) {
      #docpage h1 {
        font-size: 23px;
      }

      #docpage .hero {
        padding: 17px 15px;
      }

      #docpage .info-row {
        display: flex;
        width: 100%;
        padding-right: 0;
      }

      #docpage .doc-body {
        padding: 19px 16px 16px;
      }

      #docpage .doc-body h2 {
        font-size: 17.5px;
      }

      #docpage .doc-body h3 {
        font-size: 14.5px;
      }

      #docpage .doc-foot {
        padding: 9px 16px 12px;
      }

      #docpage .table-wrap th,
      #docpage .table-wrap td {
        padding: 6px 8px;
      }
    }

    @media (prefers-reduced-motion: reduce) {
      #docpage *,
      #docpage *::before,
      #docpage *::after {
        transition: none !important;
      }
    }
  </style>

  <header class="hero">
    <div>
      <div class="eyebrow"><span class="eyebrow-mark"></span><span>AI会学 1.1 · 需求文档</span></div>
      <h1>AI会学 1.1 需求规格说明书 v1.0</h1>
      <p class="summary">1.1 范围边界、25 项需求清单、验收口径与不纳入项。</p>
      <div class="chips"><span class="chip is-primary">需求文档</span><span class="chip">v1.0</span><span class="chip">2026-12-21</span><span class="chip">25 项需求</span></div>
    </div>
    <div class="hero-info">
      <div class="hero-info-title">文档信息</div>
      <div class="info-row"><span>文档版本</span><b>v1.0</b></div><div class="info-row"><span>文档日期</span><b>2026-12-21</b></div><div class="info-row"><span>归档日期</span><b>2026-12-23</b></div><div class="info-row"><span>来源</span><b>微信文件</b></div>
    </div>
  </header>

  <details class="mobile-toc">
    <summary>文档目录</summary>
    <nav class="toc-list" aria-label="文档目录">
      <a class="toc-link lv2" href="#doc-sec-1">一、1.1 需求范围总览（25 项）</a>
<a class="toc-link lv2" href="#doc-sec-2">二、平台基础调整（A01 ~ A05）</a>
<a class="toc-link lv3" href="#doc-sec-3">A01 产品名称统一</a>
<a class="toc-link lv3" href="#doc-sec-8">A02 智能应用开发</a>
<a class="toc-link lv3" href="#doc-sec-10">A03 各平台入口与同步提示</a>
<a class="toc-link lv3" href="#doc-sec-14">A04 旧链接与返回路径</a>
<a class="toc-link lv2" href="#doc-sec-18">三、我的空间（B01 ~ B04, B06 ~ B09）</a>
<a class="toc-link lv3" href="#doc-sec-19">B01 我的空间导航</a>
<a class="toc-link lv3" href="#doc-sec-21">B02 我的项目</a>
<a class="toc-link lv3" href="#doc-sec-23">B03 我的作品</a>
<a class="toc-link lv3" href="#doc-sec-25">B04 我的收藏 + B09 个人收藏夹（建议同一前端合并开发）</a>
<a class="toc-link lv3" href="#doc-sec-29">B08 最近使用</a>
<a class="toc-link lv3" href="#doc-sec-31">B06 共享范围与撤回 &amp; B07 审核及正式上架</a>
<a class="toc-link lv2" href="#doc-sec-33">四、智能应用广场与近 30 天双榜（F03 ~ F06）</a>
<a class="toc-link lv3" href="#doc-sec-34">F05 公开作品访问（沿用核对，无漏洞零开发）</a>
<a class="toc-link lv3" href="#doc-sec-35">F06 广场分类与筛选</a>
<a class="toc-link lv3" href="#doc-sec-37">F03 智能应用活跃榜 &amp; F04 交互资源热度榜</a>
<a class="toc-link lv2" href="#doc-sec-39">五、数据底座与核心埋点（J01, J08, J09, J11, J13~J15, H02）</a>
<a class="toc-link lv3" href="#doc-sec-40">1. 埋点底座建表与接口契约（<code>J01</code>，合并原 <code>J01~J03/J05/J07</code>）&amp; 存量衔接（<code>J08</code>）</a>
<a class="toc-link lv3" href="#doc-sec-41">2. 核心埋点与事件采集（<code>J11, J13, J14, J15, H02</code>）</a>
<a class="toc-link lv2" href="#doc-sec-43">六、测试准备与上线回归（J09, A05）</a>
<a class="toc-link lv3" href="#doc-sec-44">测试准备（<code>J09</code> · 12/22 完成）</a>
<a class="toc-link lv3" href="#doc-sec-45">1.1 回归验收重点（<code>A05</code> · 12/30 ~ 12/31）</a>
<a class="toc-link lv2" href="#doc-sec-46">附录：1.1 研发先核实的代码位置</a>
    </nav>
  </details>

  <div class="layout">
    <aside class="sidebar">
      <nav class="toc" aria-label="文档目录">
        <div class="toc-title">目录</div>
        <div class="toc-list"><a class="toc-link lv2" href="#doc-sec-1">一、1.1 需求范围总览（25 项）</a>
<a class="toc-link lv2" href="#doc-sec-2">二、平台基础调整（A01 ~ A05）</a>
<a class="toc-link lv3" href="#doc-sec-3">A01 产品名称统一</a>
<a class="toc-link lv3" href="#doc-sec-8">A02 智能应用开发</a>
<a class="toc-link lv3" href="#doc-sec-10">A03 各平台入口与同步提示</a>
<a class="toc-link lv3" href="#doc-sec-14">A04 旧链接与返回路径</a>
<a class="toc-link lv2" href="#doc-sec-18">三、我的空间（B01 ~ B04, B06 ~ B09）</a>
<a class="toc-link lv3" href="#doc-sec-19">B01 我的空间导航</a>
<a class="toc-link lv3" href="#doc-sec-21">B02 我的项目</a>
<a class="toc-link lv3" href="#doc-sec-23">B03 我的作品</a>
<a class="toc-link lv3" href="#doc-sec-25">B04 我的收藏 + B09 个人收藏夹（建议同一前端合并开发）</a>
<a class="toc-link lv3" href="#doc-sec-29">B08 最近使用</a>
<a class="toc-link lv3" href="#doc-sec-31">B06 共享范围与撤回 &amp; B07 审核及正式上架</a>
<a class="toc-link lv2" href="#doc-sec-33">四、智能应用广场与近 30 天双榜（F03 ~ F06）</a>
<a class="toc-link lv3" href="#doc-sec-34">F05 公开作品访问（沿用核对，无漏洞零开发）</a>
<a class="toc-link lv3" href="#doc-sec-35">F06 广场分类与筛选</a>
<a class="toc-link lv3" href="#doc-sec-37">F03 智能应用活跃榜 &amp; F04 交互资源热度榜</a>
<a class="toc-link lv2" href="#doc-sec-39">五、数据底座与核心埋点（J01, J08, J09, J11, J13~J15, H02）</a>
<a class="toc-link lv3" href="#doc-sec-40">1. 埋点底座建表与接口契约（<code>J01</code>，合并原 <code>J01~J03/J05/J07</code>）&amp; 存量衔接（<code>J08</code>）</a>
<a class="toc-link lv3" href="#doc-sec-41">2. 核心埋点与事件采集（<code>J11, J13, J14, J15, H02</code>）</a>
<a class="toc-link lv2" href="#doc-sec-43">六、测试准备与上线回归（J09, A05）</a>
<a class="toc-link lv3" href="#doc-sec-44">测试准备（<code>J09</code> · 12/22 完成）</a>
<a class="toc-link lv3" href="#doc-sec-45">1.1 回归验收重点（<code>A05</code> · 12/30 ~ 12/31）</a>
<a class="toc-link lv2" href="#doc-sec-46">附录：1.1 研发先核实的代码位置</a></div>
      </nav>
    </aside>
    <main class="sheet">
      <article class="doc-body"><p><strong>版本</strong>：1.1（教师“我的空间”与广场双榜升级）　｜　<strong>文档版本</strong>：v1.0　｜　<strong>日期</strong>：2026 年 12 月 21 日
<strong>计划周期</strong>：2026-12-22 开工 → 2026-12-29 提测冻结 → 2026-12-31 上线　｜　<strong>包含范围</strong>：共 25 项（原 29 项中 5 项技术规范已合并为 <code>J01</code>）
<strong>配套原型</strong>：在线交互原型 <code>http://10.10.48.131:3780/proto/1.1</code> ｜ 静态截图 <code>1.1_研发交付原型/</code>（10 张）</p>
<blockquote>
<p><strong>1.1 范围边界（研发与测试必看）</strong></p>
<ul>
<li><strong>本版本交付范围（共 25 项）</strong>：平台基础调整（<code>A01~A05</code>）、我的空间核心与个人增强（<code>B01~B04, B06~B09</code>）、智能应用广场与近 30 天双榜（<code>F03~F06</code>）、数据底座与核心埋点（<code>J01, J08, J09, J11, J13~J15, H02</code>；其中 <code>J01</code> 已合并原 <code>J01~J03/J05/J07</code> 五项技术契约规范）。</li>
<li><strong>明确不纳入 1.1 的功能（切勿顺手开发）</strong>：<ul>
<li><code>1.2</code> 内容：我的数据（<code>C01/C02</code>）、积分账户/规则/计分/我的积分/纠错（<code>D01~D05, D10~D11, J06, J10</code>）；</li>
<li><code>1.3</code> 内容：教师个人主页、「最近在用/收藏夹」公开开关、广场点击作者头像/姓名跳转主页（<code>K01~K05, F07</code>）；</li>
<li><code>1.4</code> 及专项内容：站内有效使用判定（<code>J04</code>）、登录活跃（<code>J12</code>）、荣誉与活动（<code>B05, B10, E01~E06</code>）、平台运营看板（<code>G01~G08</code>）、外部生态对接（<code>H03~H10, D06~D07</code>）。</li>
</ul>
</li>
</ul>
</blockquote>
<hr>
<h2 id="doc-sec-1">一、1.1 需求范围总览（25 项）</h2>
<div class="table-wrap"><div class="table-hint">左右滑动查看完整表格</div><table>
<thead>
<tr>
<th align="left">模块</th>
<th align="left">编号</th>
<th align="left">工作项</th>
<th align="center">所属端</th>
<th align="center">性质</th>
<th align="left">核心说明 / 对应原型</th>
</tr>
</thead>
<tbody><tr>
<td align="left">平台基础调整</td>
<td align="left"><code>A01</code></td>
<td align="left">产品名称统一</td>
<td align="center">全端</td>
<td align="center">局部调整</td>
<td align="left">全平台产品称谓由“智能体”统一为“智能应用”</td>
</tr>
<tr>
<td align="left">平台基础调整</td>
<td align="left"><code>A02</code></td>
<td align="left">智能应用开发</td>
<td align="center">用户端</td>
<td align="center">局部调整</td>
<td align="left">去掉顶部旧页签，仅留创作平台卡片（<code>01_智能应用开发.png</code>）</td>
</tr>
<tr>
<td align="left">平台基础调整</td>
<td align="left"><code>A03</code></td>
<td align="left">各平台入口与同步提示</td>
<td align="center">用户端</td>
<td align="center">局部调整</td>
<td align="left">统一同步成功/失败/超时提示，修复缺配置误报成功</td>
</tr>
<tr>
<td align="left">平台基础调整</td>
<td align="left"><code>A04</code></td>
<td align="left">旧链接与返回路径</td>
<td align="center">用户端</td>
<td align="center">局部调整</td>
<td align="left">5 类旧链接自动定位至新入口，详情返回保留筛选</td>
</tr>
<tr>
<td align="left">平台基础调整</td>
<td align="left"><code>A05</code></td>
<td align="left">页面与操作回归</td>
<td align="center">全端</td>
<td align="center">联调验收</td>
<td align="left">上线前全角色回归，确认既有功能未受影响</td>
</tr>
<tr>
<td align="left">我的空间</td>
<td align="left"><code>B01</code></td>
<td align="left">我的空间导航</td>
<td align="center">用户端</td>
<td align="center">功能扩展</td>
<td align="left">侧栏新增入口，1.1 开放 4 个顶部页签（仅 PC 端）</td>
</tr>
<tr>
<td align="left">我的空间</td>
<td align="left"><code>B02</code></td>
<td align="left">我的项目</td>
<td align="center">用户端</td>
<td align="center">局部调整</td>
<td align="left">迁入我的空间，首卡改开发引导，按钮改“申请上架”（<code>02</code>）</td>
</tr>
<tr>
<td align="left">我的空间</td>
<td align="left"><code>B03</code></td>
<td align="left">我的作品</td>
<td align="center">用户端</td>
<td align="center">功能扩展</td>
<td align="left">合并智能应用/工具，新增只读交互资源列表（<code>03/03-2/03-3</code>）</td>
</tr>
<tr>
<td align="left">我的空间</td>
<td align="left"><code>B04</code></td>
<td align="left">我的收藏</td>
<td align="center">用户端</td>
<td align="center">功能扩展</td>
<td align="left">迁入我的空间，简化筛选并明确卡片点击分工（<code>05</code>）</td>
</tr>
<tr>
<td align="left">我的空间</td>
<td align="left"><code>B09</code></td>
<td align="left">个人收藏夹</td>
<td align="center">用户端</td>
<td align="center">新增功能</td>
<td align="left">收藏夹新建/重命名/移动/删除，与 <code>B04</code> 合并开发（<code>05</code>）</td>
</tr>
<tr>
<td align="left">我的空间</td>
<td align="left"><code>B08</code></td>
<td align="left">最近使用</td>
<td align="center">用户端</td>
<td align="center">新增功能</td>
<td align="left">按日期展示近期试用记录，支持搜/筛/再次使用/移除（<code>04</code>）</td>
</tr>
<tr>
<td align="left">我的空间</td>
<td align="left"><code>B06</code></td>
<td align="left">共享范围与撤回</td>
<td align="center">用户端</td>
<td align="center">沿用核对</td>
<td align="left">核对查看/跨校/下载权限与撤回拦截，有缺口再修补</td>
</tr>
<tr>
<td align="left">我的空间</td>
<td align="left"><code>B07</code></td>
<td align="left">审核及正式上架</td>
<td align="center">管理端</td>
<td align="center">功能扩展</td>
<td align="left">拆分审核通过与正式上架状态，新版待审期间旧版可用</td>
</tr>
<tr>
<td align="left">智能应用广场</td>
<td align="left"><code>F05</code></td>
<td align="left">公开作品访问</td>
<td align="center">用户端</td>
<td align="center">沿用核对</td>
<td align="left">核对下架/撤权旧链接拦截、改版版本展示及返回路径</td>
</tr>
<tr>
<td align="left">智能应用广场</td>
<td align="left"><code>F06</code></td>
<td align="left">广场分类与筛选</td>
<td align="center">用户端</td>
<td align="center">功能扩展</td>
<td align="left">保留分类/教材筛选，新增常规排序与双榜切换入口（<code>14</code>）</td>
</tr>
<tr>
<td align="left">智能应用广场</td>
<td align="left"><code>F03</code></td>
<td align="left">智能应用活跃榜</td>
<td align="center">用户端</td>
<td align="center">新增功能</td>
<td align="left">近 30 天试用排行，支持筛选重排与卡片/榜单切换（<code>15</code>）</td>
</tr>
<tr>
<td align="left">智能应用广场</td>
<td align="left"><code>F04</code></td>
<td align="left">交互资源热度榜</td>
<td align="center">用户端</td>
<td align="center">新增功能</td>
<td align="left">近 30 天按主课件组汇总排行，支持教材筛选重排（<code>16</code>）</td>
</tr>
<tr>
<td align="left">数据与权限底座</td>
<td align="left"><code>J09</code></td>
<td align="left">联调环境与样例</td>
<td align="center">后端</td>
<td align="center">联调验收</td>
<td align="left">准备测试账号（教师甲/乙/管理员）与授权测试作品</td>
</tr>
<tr>
<td align="left">数据与权限底座</td>
<td align="left"><code>J01</code></td>
<td align="left">埋点底座建表与接口契约</td>
<td align="center">后端</td>
<td align="center">功能扩展</td>
<td align="left">合并原 <code>J01~J03/J05/J07</code>：定死学校取数、作品稳定ID/主子课件、统一埋点表（双用户字段+幂等号）、行为口径与验权规范</td>
</tr>
<tr>
<td align="left">数据与权限底座</td>
<td align="left"><code>J08</code></td>
<td align="left">统计起点与存量衔接</td>
<td align="center">后端</td>
<td align="center">功能扩展</td>
<td align="left">以 12/31 为新埋点起点，上线前固化存量上架与收藏底表</td>
</tr>
<tr>
<td align="left">核心埋点起跑</td>
<td align="left"><code>J11</code></td>
<td align="left">试用点击与个人记录</td>
<td align="center">后端</td>
<td align="center">功能扩展</td>
<td align="left">记录“立即试用”主动点击，驱动 <code>B08</code> 及 <code>F03/F04</code></td>
</tr>
<tr>
<td align="left">核心埋点起跑</td>
<td align="left"><code>J15</code></td>
<td align="left">作品详情浏览</td>
<td align="center">后端</td>
<td align="center">局部调整</td>
<td align="left">独立记录详情打开，修复现网看详情误报为试用的问题</td>
</tr>
<tr>
<td align="left">核心埋点起跑</td>
<td align="left"><code>J13</code></td>
<td align="left">有效收藏关系与变更</td>
<td align="center">后端</td>
<td align="center">功能扩展</td>
<td align="left">记录收藏状态变化，取消收藏后保留“历史首次收藏”依据</td>
</tr>
<tr>
<td align="left">核心埋点起跑</td>
<td align="left"><code>J14</code></td>
<td align="left">下载按钮点击记录</td>
<td align="center">后端</td>
<td align="center">功能扩展</td>
<td align="left">鉴权通过后点击即计，关联子文件与主课件组</td>
</tr>
<tr>
<td align="left">核心埋点起跑</td>
<td align="left"><code>H02</code></td>
<td align="left">生态入口访问记录</td>
<td align="center">后端</td>
<td align="center">功能扩展</td>
<td align="left">记录教师跳转外部生态平台的平台标识、学校与时间</td>
</tr>
</tbody></table></div>
<hr>
<h2 id="doc-sec-2">二、平台基础调整（A01 ~ A05）</h2>
<h3 id="doc-sec-3">A01 产品名称统一</h3>
<p>将平台内指代 AI会学 产品功能的「智能体」称谓统一调整为「智能应用」，原有功能逻辑、权限、数据归属与操作流程保持不变。</p>
<h4 id="doc-sec-4">名称调整规则</h4>
<div class="table-wrap"><div class="table-hint">左右滑动查看完整表格</div><table>
<thead>
<tr>
<th align="left">原名称</th>
<th align="left">调整后</th>
</tr>
</thead>
<tbody><tr>
<td align="left">智能体、智能体名称</td>
<td align="left">智能应用、智能应用名称</td>
</tr>
<tr>
<td align="left">智能体开发、智能体开发平台</td>
<td align="left">智能应用开发、智能应用开发平台</td>
</tr>
<tr>
<td align="left">智能体管理、智能体审核</td>
<td align="left">智能应用管理、智能应用审核</td>
</tr>
<tr>
<td align="left">上架智能体、使用智能体</td>
<td align="left">上架智能应用、使用智能应用</td>
</tr>
</tbody></table></div>
<p>按语义逐处核对替换，遇到「智能体应用视频」改为「智能应用视频」，避免出现重复词。<strong>禁止对数据库或代码执行全局批量替换。</strong></p>
<h4 id="doc-sec-5">适用范围</h4>
<ul>
<li><strong>教师端</strong>：PC 端及已有移动端入口的菜单、面包屑、页签、表单、搜索框、空状态、卡片及悬浮提示（特别注意：智能应用广场中「智能体 | 交互资源」切换胶囊左侧需同步改为「智能应用」）。</li>
<li><strong>管理端</strong>：管理菜单、审核与上架页面、分类、筛选、表格、详情及操作按钮。</li>
<li><strong>系统提示与消息通知</strong>：前端校验提示、接口返回的业务报错；更名后<strong>新生成</strong>的审核、上下架和赛事通知（分类、标题及正文）。</li>
<li><strong>文件导出与系统配置</strong>：更名后<strong>新导出</strong>的审核、上架、参赛、晋级及获奖报表（文件名、工作表名和列标题）；实际启用的菜单、角色显示名、字典、积分场景与平台介绍。</li>
</ul>
<h4 id="doc-sec-6">必须保留原文的情况</h4>
<ul>
<li>正式赛事名、第三方产品名和技术术语（如「教育智能体大赛」「多智能体协同」）。</li>
<li>教师自行填写的作品名称与介绍；已经生成的历史消息、操作记录和积分流水不回写。</li>
<li>数据库表/字段名、接口路径、参数名、错误码、角色编码、事件编号等内部标识保持不变。</li>
</ul>
<h4 id="doc-sec-7">验收标准</h4>
<ul>
<li><code>A01-AC01</code> 教师端（含已有移动端入口）及广场切换胶囊均已使用“智能应用”。</li>
<li><code>A01-AC02</code> 管理端菜单、审核/上架页面、配置显示名已更新，角色权限与既有分值未受影响。</li>
<li><code>A01-AC03</code> 触发校验或业务报错（如名称为空、重名、删除已上架作品），前后端提示均使用新称谓。</li>
<li><code>A01-AC04</code> 新生成的审核/上下架/赛事通知使用新称谓，正式赛事名和历史旧消息保持原文。</li>
<li><code>A01-AC05</code> 新导出的 Excel 文件名、Sheet 名和列标题已更新，作品原名和正式赛事名保留。</li>
<li><code>A01-AC06</code> 原名含「智能体」的作品仍可正常检索且内容未改写，全平台无遗漏的旧产品称谓或重复词。</li>
</ul>
<hr>
<h3 id="doc-sec-8">A02 智能应用开发</h3>
<ol>
<li>左侧点击「智能应用开发」，直接展示创作平台卡片；<strong>移除原页面顶部的全部页签</strong>（包括原「智能体开发平台」单个页签）。</li>
<li>左侧菜单在「智能应用开发」与「智能应用广场」之间新增「我的空间」，原项目、应用、工具、收藏全部迁入「我的空间」，开发页不再展示这些入口。</li>
<li>点击「其他 → 新建」继续沿用原表单、字段校验与提交逻辑。仅在后端确认项目创建成功后，弹出一次轻提示：<strong>「创建成功，前往我的项目查看」</strong>。</li>
<li><strong>成功提示跳转规则（创建与同步共用）</strong>：每次成功只提示一次；忽略或关闭提示时留在开发页；点击「前往我的项目查看」直接进入「我的空间 → 我的项目」并刷新列表，左侧高亮「我的空间」、顶部选中「我的项目」（不受上次访问页签影响）。</li>
</ol>
<h4 id="doc-sec-9">验收标准</h4>
<ul>
<li><code>A02-AC01</code> 打开开发页并刷新，直接显示有权限的创作平台卡片，无旧页签栏或多余空白区。</li>
<li><code>A02-AC02</code> 通过「其他」新建项目，成功提示仅出现一次，点击链接能看到新项目；取消、校验失败或提交失败时不出现成功提示且不跳转。</li>
</ul>
<hr>
<h3 id="doc-sec-10">A03 各平台入口与同步提示</h3>
<h4 id="doc-sec-11">平台卡片按钮</h4>
<div class="table-wrap"><div class="table-hint">左右滑动查看完整表格</div><table>
<thead>
<tr>
<th align="left">平台</th>
<th align="left">展示按钮</th>
<th align="left">交互说明</th>
</tr>
</thead>
<tbody><tr>
<td align="left">豆包工作</td>
<td align="left">进入使用</td>
<td align="left">沿用原授权与跳转，不提供新建、上传或同步</td>
</tr>
<tr>
<td align="left">讯飞星光、Dify、飞象老师、OpenMAIC、甬上云校</td>
<td align="left">新建、上传、同步</td>
<td align="left">沿用各平台原流程；支持从卡片或原有同步提醒弹窗发起同步</td>
</tr>
<tr>
<td align="left">其他</td>
<td align="left">新建</td>
<td align="left">打开 <code>A02</code> 原创建表单，不增加上传和同步按钮</td>
</tr>
</tbody></table></div>
<h4 id="doc-sec-12">统一同步结果提示（卡片入口与弹窗入口共用）</h4>
<div class="table-wrap"><div class="table-hint">左右滑动查看完整表格</div><table>
<thead>
<tr>
<th align="left">同步结果</th>
<th align="left">页面反馈</th>
<th align="left">实现约束</th>
</tr>
</thead>
<tbody><tr>
<td align="left">同步成功（有新增、仅更新或 0 变化）</td>
<td align="left">「同步成功，前往我的项目查看」</td>
<td align="left">按 <code>A02</code> 处理点击跳转；无新增也算成功，不显示新增数量</td>
</tr>
<tr>
<td align="left">缺配置、授权失败、合作方报错或写入失败</td>
<td align="left">明确提示失败原因，如「同步失败，平台配置不完整，请联系管理员。」</td>
<td align="left"><strong>修复现网缺配置仍返回成功的缺陷</strong>；不给成功链接，不得用“暂无新数据”代替错误</td>
</tr>
<tr>
<td align="left">请求超时，结果未确认</td>
<td align="left">「同步结果暂未确认，请稍后到我的项目查看」</td>
<td align="left">不判定成功或失败，不自动重试、不自动跳转</td>
</tr>
<tr>
<td align="left">取消操作、关闭弹窗或仅跳转外部平台</td>
<td align="left">不弹成功提示</td>
<td align="left">不发起同步请求</td>
</tr>
</tbody></table></div>
<h4 id="doc-sec-13">验收标准</h4>
<ul>
<li><code>A03-AC01</code> 逐一核对 7 张卡片按钮与权限，取消操作或单纯跳转外部平台不报成功。</li>
<li><code>A03-AC02</code> 卡片与弹窗两个入口分别验证有新增、仅更新、无变化三种成功场景，各仅提示一次。</li>
<li><code>A03-AC03</code> 模拟缺配置、授权失败、外部报错、写入失败及请求超时，服务端返回明确状态，前端反馈准确且超时无自动重试。</li>
</ul>
<hr>
<h3 id="doc-sec-14">A04 旧链接与返回路径</h3>
<h4 id="doc-sec-15">五类旧链接兼容（原地址 <code>/ailearn/agent-development</code>）</h4>
<div class="table-wrap"><div class="table-hint">左右滑动查看完整表格</div><table>
<thead>
<tr>
<th align="left">原地址参数</th>
<th align="left">原入口</th>
<th align="left">跳转后的新页面与选中状态</th>
</tr>
</thead>
<tbody><tr>
<td align="left">无参数或 <code>fromTab=tab1</code></td>
<td align="left">智能体开发平台</td>
<td align="left">左侧「智能应用开发」，直接显示平台卡片</td>
</tr>
<tr>
<td align="left"><code>fromTab=tab2</code></td>
<td align="left">我的项目</td>
<td align="left">我的空间 → 我的项目</td>
</tr>
<tr>
<td align="left"><code>fromTab=tab3</code></td>
<td align="left">我的智能体</td>
<td align="left">我的空间 → 我的作品 → 智能应用</td>
</tr>
<tr>
<td align="left"><code>fromTab=tab4</code></td>
<td align="left">我的工具</td>
<td align="left">我的空间 → 我的作品 → 工具（不可错落到智能应用）</td>
</tr>
<tr>
<td align="left"><code>fromTab=tab5</code></td>
<td align="left">我的收藏</td>
<td align="left">我的空间 → 我的收藏（兼容 <code>collectType</code> 0/1/2、<code>collectKeyword</code>；原 <code>collectCategory</code> 参数降级忽略）</td>
</tr>
</tbody></table></div>
<h4 id="doc-sec-16">返回、切换与终端限制</h4>
<ul>
<li><strong>从我的空间进详情/审核页返回</strong>：页面面包屑与左侧菜单高亮均保持在「我的空间」；点击返回后恢复进入前的页签、作品类型、收藏夹及搜索/筛选条件。</li>
<li><strong>从广场或工具商店进同一详情页返回</strong>：回到各自原来源页，不跳入「我的空间」。</li>
<li><strong>在「我的作品」内主动切换类型</strong>：清空搜索框与平台筛选，重置为目标类型的默认列表并从第一页展示（切回原类型不恢复上次筛选）。</li>
<li><strong>未登录与移动端限制</strong>：未登录访问个人页面先走登录校验，登录后回到原目标；移动端访问原开发页、五类旧链接或「我的空间」各页签时，统一跳转现网“移动端暂不支持”提示页，不渲染个人数据（广场等原支持移动端的页面不受影响）。</li>
</ul>
<h4 id="doc-sec-17">验收标准</h4>
<ul>
<li><code>A04-AC01</code> 依次访问五类旧链接并刷新，核对页面、侧栏高亮和目标页签一致（旧工具链接必须直达「我的作品 → 工具」）。</li>
<li><code>A04-AC02</code> 从「我的作品」「我的收藏」「最近使用」进入详情/审核页再返回，原页签、筛选与关键词保持不变；从广场/工具商店进同一详情返回各自来源页。</li>
<li><code>A04-AC03</code> 在「我的作品」主动切换作品类型，搜索词与筛选重置；移动端访问个人空间与五类旧链接均正确拦截至暂不支持页。</li>
</ul>
<hr>
<h2 id="doc-sec-18">三、我的空间（B01 ~ B04, B06 ~ B09）</h2>
<h3 id="doc-sec-19">B01 我的空间导航</h3>
<ul>
<li>左侧菜单在「智能应用开发」与「智能应用广场」之间新增「我的空间」（后台若走 <code>ui-list</code> 动态菜单，发版时须增量新增，严禁覆盖原有工具商店、模型广场、数据集及站外入口）。</li>
<li><strong>1.1 顶部页签（共 4 个）</strong>：从左至右依次为 <strong>「我的项目」「我的作品」「最近使用」「我的收藏」</strong>。未在 1.1 开放的页签及教师主页入口均不显示、不留空白占位。</li>
<li>从侧栏进入默认打开「我的项目」；通过明确指定目标页签的链接进入时直达目标页签；刷新浏览器保持当前页签与作品类型。</li>
<li>1.1 「我的空间」仅支持 PC 端，移动端访问按 <code>A04</code> 拦截。</li>
</ul>
<h4 id="doc-sec-20">验收标准</h4>
<ul>
<li><code>B01-AC01</code> 侧栏「我的空间」位于开发与广场之间，顶部仅展示 4 个 1.1 页签，无未开放页签或空白占位；后台动态菜单增量更新后原有菜单项无丢失。</li>
<li><code>B01-AC02</code> 直接点击进入默认选中「我的项目」，刷新页面停留在当前页签；未登录时走登录校验并回跳原目标。</li>
</ul>
<hr>
<h3 id="doc-sec-21">B02 我的项目</h3>
<ul>
<li>迁入「我的空间 → 我的项目」，列表第一张卡片改为 <strong>「前往智能应用开发」</strong>，点击进入创作平台页；无项目时仍保留该卡片并显示「暂无项目」，不新增通用创建表单。</li>
<li>保留原名称搜索、查询/重置、滚动加载、手工项目编辑及删除二次确认；点击编辑/申请/删除按钮时阻止事件冒泡，避免误触外链跳转。</li>
<li>卡片上的 <strong>「上架」按钮改名为「申请上架」</strong>，保留智能应用和工具两种上架类型、原表单校验与二次确认；仅在申请提交成功后提示 <strong>「上架申请已提交，请等待审核」</strong>；仅提交申请不展示「已上架」。</li>
</ul>
<h4 id="doc-sec-22">验收标准</h4>
<ul>
<li><code>B02-AC01</code> 首张卡片为「前往智能应用开发」且点击跳转正确；无项目时显示首卡及「暂无项目」。</li>
<li><code>B02-AC02</code> 分别对智能应用和工具提交一次申请上架，按钮与成功提示文案正确；取消或失败不弹成功提示，点卡片按钮不误触外链跳转。</li>
</ul>
<hr>
<h3 id="doc-sec-23">B03 我的作品</h3>
<ul>
<li>顶部提供 <strong>「智能应用」「工具」「交互资源」</strong> 三个类型切换按钮，默认选中「智能应用」；快速切换时须防止旧请求晚返回覆盖当前列表。</li>
<li><strong>智能应用与工具</strong>：沿用开发平台筛选、名称搜索、查询重置与滚动加载；按原规则展示「审核中」「审核通过」「审核不通过」「已上架」「已下架」（上下架状态优先于审核状态）；保留编辑、查看审核、下架与删除规则（已上架允许下架、禁止删除）。</li>
<li><strong>交互资源（1.1 新增，只读）</strong>：<ul>
<li>展示已明确归属当前教师且未删除的交互资源（不限来源，含豆包工作等外部回传），按创建时间倒序排列，支持名称搜索与查询/重置；<strong>一组课件仅展示主课件 1 张卡片</strong>（标明“共 X 个子课件”），独立课件按 1 件展示。</li>
<li>资源入库后即出现在本人列表（含审核中、未上架、已下架），卡片展示名称、审核状态与上架状态，<strong>仅提供「查看详情」按钮</strong>（不提供新建、编辑、删除、重提或上下架）。</li>
<li><strong>「查看详情」交互</strong>：直接复用现网已有的 <strong>完整交互资源详情页</strong>（包含封面、教材标签、功能描述、主/子课件列表与试用入口，不另建简陋小弹窗）。已上架资源正常展示「收藏」与「立即试用」；<strong>未上架/审核中/已下架的本人资源</strong>仅作者本人可见，展示当前审核/上架状态（驳回时展示驳回原因），<strong>保留「立即试用」与子课件「下载」供本人预览核对，隐藏「收藏」与对外分享按钮</strong>；返回后仍停留在「我的作品 → 交互资源」。</li>
</ul>
</li>
</ul>
<h4 id="doc-sec-24">验收标准</h4>
<ul>
<li><code>B03-AC01</code> 智能应用、工具、交互资源三类切换正常，快切不串数据；主动切换类型重置筛选，已上架作品可下架、禁止删除。</li>
<li><code>B03-AC02</code> 交互资源列表仅展示归属本人的资源，同组课件只显示主课件 1 张卡片，只读无编辑/上下架/删除按钮。</li>
<li><code>B03-AC03</code> 分别点击已上架与未上架交互资源的「查看详情」，均打开完整详情页；未上架资源仅本人可预览且隐藏「收藏」，他人访问被拦截。</li>
</ul>
<hr>
<h3 id="doc-sec-25">B04 我的收藏 + B09 个人收藏夹（建议同一前端合并开发）</h3>
<h4 id="doc-sec-26">我的收藏（<code>B04</code>）</h4>
<ul>
<li>迁入「我的空间 → 我的收藏」，沿用既有收藏关系；严格按 <code>05_我的收藏.png</code> 实现：默认选中「全部收藏」与「全部」类型胶囊，支持按「全部 / 智能应用 / 工具 / 交互资源」切换与关键词实时搜索（<strong>不再保留旧版「AI助教/AI助学…」二级分类下拉筛选</strong>）。</li>
<li><strong>卡片交互分工</strong>：<ul>
<li>点击卡片主体（图标 / 名称）→ 进入 <strong>作品详情页</strong>（记一次 <code>J15</code> 详情浏览，返回时恢复原收藏夹、作品类型及搜索关键词）；</li>
<li>点击右下角 <strong>「立即使用 →」</strong> → 直接复用现网 <strong>立即试用</strong> 跳转逻辑（记一次 <code>J11</code> 试用点击，不增加详情浏览量，不新增演示弹窗）；</li>
<li>点击右上角星星或左下角文件夹名 → 弹窗管理所属收藏夹或取消收藏。</li>
</ul>
</li>
<li>广场、工具商店、详情页与我的收藏的收藏状态实时一致；操作防连点，接口失败恢复原状态；作品失效/下架时禁止试用和下载，允许取消收藏。</li>
</ul>
<h4 id="doc-sec-27">个人收藏夹（<code>B09</code>）</h4>
<ul>
<li>顶部展示收藏夹标签栏：系统内置 <strong>「全部收藏」「默认收藏夹」</strong> + 教师自建收藏夹 + <strong>「+ 新建收藏夹」</strong>。</li>
<li><strong>容量与命名</strong>：每位教师最多自建 <strong>20 个</strong>收藏夹，名称 <strong>1～20 字</strong>（校验前自动去除首尾空格 <code>trim</code>），不可为空、同账号不可重名且不可命名为「全部收藏」；「默认收藏夹」不可重命名、不可删除。</li>
<li><strong>归属、排序与移动</strong>：全部历史既有收藏自动归入「默认收藏夹」；在广场、工具商店或详情页<strong>首次点击「收藏」时直接静默归入「默认收藏夹」</strong>（不弹选夹框）；自建收藏夹按<strong>创建时间正序</strong>排列（重命名不改变位置），夹内作品按<strong>最近收藏时间倒序</strong>展示；<strong>一件作品同时仅归属一个收藏夹</strong>，支持移动到其他收藏夹；<strong>移动收藏夹不产生新的收藏记录（<code>J13</code>）</strong>。</li>
<li><strong>管理与删除</strong>：选中任意自建收藏夹时，搜索框左侧显示「管理收藏夹 ⌄」（支持重命名、删除）；删除自建夹须二次确认，删除后夹内作品<strong>自动归回「默认收藏夹」</strong>，不取消收藏关系。</li>
<li><strong>1.1 边界</strong>：不做“公开收藏夹”开关与公开提醒（留 1.3 <code>K05</code>）。</li>
</ul>
<h4 id="doc-sec-28">验收标准</h4>
<ul>
<li><code>B04-AC01</code> 既有历史收藏全部归入「默认收藏夹」，默认选中「全部收藏」与「全部」胶囊，无旧版二级分类下拉；各入口收藏状态实时同步，失效作品禁试用但可取消收藏。</li>
<li><code>B04-AC02</code> 点卡片主体进详情页（记 <code>J15</code> 并保留返回筛选），点右下角「立即使用 →」直接触发试用（记 <code>J11</code> 且不加浏览量、无弹窗）。</li>
<li><code>B09-AC01</code> 新建/重命名收藏夹校验 1～20 字、非空、不重名及 20 个上限；「默认收藏夹」不可改名不可删除；删除自建夹后作品全部归回默认夹，移动收藏夹不产生新的 <code>J13</code> 收藏记录。</li>
</ul>
<hr>
<h3 id="doc-sec-29">B08 最近使用</h3>
<ul>
<li>在「我的空间 → 最近使用」按日期倒序分组展示（如 <code>今天 / 昨天 / 12月17日…</code>），数据来源为本人主动点击「立即试用」的记录（<code>J11</code>）。</li>
<li><strong>去重与容量</strong>：同一作品多次试用<strong>仅保留最近一次记录</strong>；最多保留 <strong>最近 90 天或最多 200 条</strong>（按日期分组滚动加载）；列表<strong>不自动过滤</strong>已下架或已撤权的作品，点击「再次使用 →」时实时验权拦截，点击卡片主体进详情页走详情拦截。</li>
<li><strong>筛选与卡片交互分工</strong>：<ul>
<li>顶部支持按「全部 / 智能应用 / 工具 / 交互资源」筛选及关键词搜索；</li>
<li>点击卡片主体（图标 / 名称）→ 进入 <strong>作品详情页</strong>（记一次 <code>J15</code> 详情浏览）；</li>
<li>点击右下角 <strong>「再次使用 →」</strong> → 先实时校验访问权限，有效则直接复用现网 <strong>立即试用</strong> 逻辑（记一次 <code>J11</code> 试用点击，不增加详情浏览量）；若作品已下架或撤权，提示「作品已下架或暂无访问权限」并阻止使用；</li>
<li>点击右上角星星 → 收藏或管理所属收藏夹；</li>
<li>点击 <code>...</code> → 支持「移除使用记录」（仅从个人列表隐藏，<strong>不删除后台 <code>J11</code> 统计数据</strong>；后续再次试用时重新出现）。</li>
</ul>
</li>
<li><strong>空状态</strong>：1.1 上线初期尚无新试用记录时展示空状态与「前往智能应用广场」引导按钮。</li>
<li><strong>1.1 边界</strong>：不做“公开到教师主页”勾选功能（留 1.3 <code>K04</code>）。</li>
</ul>
<h4 id="doc-sec-30">验收标准</h4>
<ul>
<li><code>B08-AC01</code> 主动试用作品后按日期倒序出现在列表，同一作品多次试用只保留最近一次；搜索与三类类型筛选正常，空列表展示引导态。</li>
<li><code>B08-AC02</code> 点卡片主体进详情，点「再次使用 →」先验权再试用（已下架/撤权作品给出拦截提示）；移除记录后列表隐藏但后台 <code>J11</code> 数据不删，再次试用重新出现。</li>
</ul>
<hr>
<h3 id="doc-sec-31">B06 共享范围与撤回 &amp; B07 审核及正式上架</h3>
<ul>
<li><strong><code>B06</code> 共享范围与撤回（沿用核对，查出权限缺口再修补）</strong>：沿用作品所有者设置查看、跨校使用与下载权限及撤回的既有流程；重点核查<strong>撤回授权或下架后，直接访问旧详情/下载链接是否会被服务端拦截</strong>。</li>
<li><strong><code>B07</code> 审核及正式上架（逻辑升级）</strong>：<ul>
<li>保留审核、驳回修改重提与上下架流程，按版本记录状态与操作时间；</li>
<li><strong>明确拆分「审核通过」与「正式上架」</strong>：审核通过但尚未正式上架时，对外不可见，且不写入首次正式上架记录；</li>
<li><strong>改版不断档</strong>：已上架作品提交新版进入待审或被驳回期间，其他教师从广场、收藏或最近使用访问该作品时，<strong>始终打开当前在架的旧版本</strong>；</li>
<li>作品<strong>首次正式上架成功</strong>时，在库中记录首次上架标记（供 1.2 积分防重，后续换版或下架重上架不重复触发）。</li>
</ul>
</li>
</ul>
<h4 id="doc-sec-32">验收标准</h4>
<ul>
<li><code>B06-AC01</code> 撤回跨校使用/下载授权或下架作品后，其他教师通过旧详情链接或下载接口访问均被服务端拦截。</li>
<li><code>B07-AC01</code> 审核通过但未正式上架时，广场不可见且不写首次上架标记；已上架作品提交新版审核中或被驳回期间，其他教师仍可正常访问在架旧版；换版或重上架不覆写首次上架标记。</li>
</ul>
<hr>
<h2 id="doc-sec-33">四、智能应用广场与近 30 天双榜（F03 ~ F06）</h2>
<h3 id="doc-sec-34">F05 公开作品访问（沿用核对，无漏洞零开发）</h3>
<ul>
<li>沿用智能应用广场（智能应用、交互资源）与工具商店（工具）的详情、试用和下载入口，不新建页面；</li>
<li>重点核对 3 件事：① 作品改版待审期间，广场点开的是在架旧版而非待审新版；② 作品下架、失效或撤权后，直接打开旧链接会被服务端拦截并提示原因；③ 从广场/工具商店进详情再点「返回」，回到原来源页不跳错至「我的空间」。</li>
</ul>
<h3 id="doc-sec-35">F06 广场分类与筛选</h3>
<ul>
<li>保留广场「智能应用」与「交互资源」两类切换，以及原有关键词搜索、标签筛选与学段/年级/学科/版本/册次/教材筛选；</li>
<li>排序栏支持 <strong>综合热度、活跃应用榜/热度资源榜（近 30 天）、最多收藏、最新发布</strong> 切换，全量结果准确排序、翻页不重不漏，筛选区与顶部横幅高度稳定不抖动；</li>
<li><strong>常规排序卡片数值口径</strong>：在常规排序（综合热度 / 最多收藏 / 最新发布）下，卡片左下角的热度/使用量、收藏数、评论数<strong>继续读取现网既有字段，切勿切换至 1.1 新埋点字段</strong>，避免 1.1 刚上线当天广场存量作品数字归零。</li>
</ul>
<h4 id="doc-sec-36">验收标准</h4>
<ul>
<li><code>F05-AC01</code> 广场与工具商店的详情、试用、下载入口正常；改版待审期间访问到的是在架旧版；下架/撤权作品旧链接被拦截且返回路径正确。</li>
<li><code>F06-AC01</code> 智能应用/交互资源切换、标签与教材筛选、常规排序（综合热度/最多收藏/最新发布）翻页准确不抖动；常规排序下老作品卡片左下角数值沿用现网原值未归零。</li>
</ul>
<h3 id="doc-sec-37">F03 智能应用活跃榜 &amp; F04 交互资源热度榜</h3>
<ul>
<li><strong>统计口径（<code>Q11</code> 已定稿）</strong>：<ul>
<li><strong>统计窗口</strong>：按北京时间自然日滚动统计 <strong>近 30 天（含当天共 30 天）</strong> 内的有效「立即试用」点击次数（数据源 <code>J11</code>）；1.1 上线初期按实际已采集天数累计，不出现空榜；</li>
<li><strong>排除规则</strong>：排除作者本人试用、游客访问及同用户同作品 5 秒内重复点击；</li>
<li><strong>交互资源聚合（<code>F04</code>）</strong>：按 <strong>主课件（整组课件）</strong> 汇总近 30 天试用点击次数后统一排名；</li>
<li><strong>三级排序兜底（处理同分及上线冷启动）</strong>：① 近 30 天有效试用点击次数 降序 → ② <strong>含历史存量的全量当前有效收藏数（与现网收藏数一致）</strong> 降序 → ③ 作品发布时间 降序。收藏数与评论数仅展示，不参与第一顺位排名。</li>
<li><strong>刷新时效与分页</strong>：全量结果分页展示；近 30 天排行支持准实时更新（缓存延迟不超过 5 分钟，测试环境建议关闭缓存或提供即时刷新以便验收）。</li>
</ul>
</li>
<li><strong>交互与视图</strong>：<ul>
<li>复用 <code>F06</code> 的全部类型、学段、学科、年级、版本及教材筛选条件，<strong>每次筛选变更后榜单实时重新排名</strong>；</li>
<li>支持 <strong>卡片视图</strong>（前 3 名展示 <code>TOP 1/2/3</code> 角标，第 4 名起展示 <code>No.4…</code>）与 <strong>紧凑榜单表格视图</strong> 自由切换，切换视图时保留当前全部筛选条件；</li>
<li>榜单表格的作者列仅展示纯文字（1.1 暂不支持点击作者跳转教师主页，留 1.3 <code>F07</code>）。</li>
</ul>
</li>
</ul>
<h4 id="doc-sec-38">验收标准</h4>
<ul>
<li><code>F03-AC01</code> 切至「活跃应用榜（近30天）」，仅按近 30 天有效试用点击次数排序（排除作者自用与 5 秒连点），同分及冷启动按“收藏数 ↓ → 发布时间 ↓”兜底不空榜。</li>
<li><code>F04-AC01</code> 切至「热度资源榜（近30天）」，同一课件组下多个子课件的试用点击汇总计入主课件排名，按年级/学科/教材筛选后实时重排。</li>
<li><code>F03/F04-AC02</code> 卡片视图（含 <code>TOP 1/2/3</code> 角标）与榜单表格视图自由切换且保留筛选条件；榜单作者列为纯文字不可跳转。</li>
</ul>
<hr>
<h2 id="doc-sec-39">五、数据底座与核心埋点（J01, J08, J09, J11, J13~J15, H02）</h2>
<h3 id="doc-sec-40">1. 埋点底座建表与接口契约（<code>J01</code>，合并原 <code>J01~J03/J05/J07</code>）&amp; 存量衔接（<code>J08</code>）</h3>
<ul>
<li><strong><code>J01</code> 埋点底座建表与接口契约（12/23 下班前冻结，含 4 项具体后端落地规范）</strong>：<ol>
<li><strong>统一学校取数与交互资源归属</strong>：封装 <code>userId → 学校ID</code> 统一方法（确认现网 <code>customerId</code> / <code>organizationId</code> 映射）供各埋点复用；<code>ai_agent_interactive_resource</code> 仅在明确绑定教师 <code>userId</code> 时归入本人「我的作品」，第三方/后台公共资源不归入个人名下，代录时明确原作者不把管理员算作作者。</li>
<li><strong>作品稳定 ID 与主/子课件关联</strong>：同一作品换版共用同一个稳定作品标识并保留具体版本号；交互资源按主课件为 1 件作品单位，子课件行为归集至主课件同时保留子课件 ID。</li>
<li><strong>统一行为埋点表（支撑 <code>J11/J15/J14/H02</code>）</strong>：新建统一行为表与上报接口，同时记录 <code>actor_user_id</code>（行为执行人/使用人）与 <code>author_user_id</code>（作品作者）、<code>学校ID、作品稳定ID、版本号、事件类型、幂等操作编号、来源入口、发生时间</code>——查 <code>B08 最近使用</code> 按 <code>actor_user_id = 本人</code>，算 <code>F03/F04 双榜</code> 直接用 <code>actor_user_id != author_user_id</code> 剔除作者自刷；同操作按幂等编号去重。</li>
<li><strong>行为口径与服务端逐接口验权</strong>：对齐收藏/下载/评论口径（<strong>评论在 1.1 沿用现网评论表</strong>，仅排除作者本人与已删除评论，不新建埋点）；所有个人与管理接口服务端逐接口验权，防直达链接越权、无审核权调审核接口及切号缓存残留。</li>
</ol>
</li>
<li><strong><code>J08</code> 统计起点与存量衔接</strong>：<ul>
<li>以 <strong>1.1 生产正式上线时刻（2026-12-31）</strong> 为新埋点统计起点，上线前的旧浏览/试用/下载不回填；</li>
<li><strong>上线前存量初始化</strong>：盘点并固化两份存量底表——① 存量已正式上架作品清单、② 当前仍有效的存量收藏关系（标记为“历史已首次收藏”），确保 1.2 上线积分后不会对老作品重复发放首次上架或首次收藏奖励。</li>
</ul>
</li>
</ul>
<h3 id="doc-sec-41">2. 核心埋点与事件采集（<code>J11, J13, J14, J15, H02</code>）</h3>
<p><strong>通用前提（复用 <code>J01</code> 契约）</strong>：所有埋点均走 <code>J01</code> 统一字段与幂等去重；游客行为不计入教师个人数据，作者本人试用仍入库用于展示本人 <code>B08</code> 最近使用，在双榜及后续作品统计中按 <code>actor_user_id != author_user_id</code> 剔除。</p>
<div class="table-wrap"><div class="table-hint">左右滑动查看完整表格</div><table>
<thead>
<tr>
<th align="left">编号</th>
<th align="left">埋点对象</th>
<th align="left">上报时机</th>
<th align="left">去重与排除规则</th>
</tr>
</thead>
<tbody><tr>
<td align="left"><code>J11</code></td>
<td align="left"><strong>试用点击</strong></td>
<td align="left">首页、广场、详情、收藏、最近使用、工具商店点击「立即试用 / 立即使用 / 再次使用」</td>
<td align="left">排除预览与自动加载；同用户同作品 <strong>5 秒内防连点去重</strong>；入库同时驱动 <code>B08</code> 最近使用与 <code>F03/F04</code> 双榜</td>
</tr>
<tr>
<td align="left"><code>J15</code></td>
<td align="left"><strong>详情浏览</strong></td>
<td align="left">作品详情页真正打开并加载成功后记一次</td>
<td align="left"><strong>必须修复现网“看详情误报成试用”的问题</strong>；排除卡片曝光、直接点试用、跳转失败；同会话 <strong>30 秒内刷新去重</strong></td>
</tr>
<tr>
<td align="left"><code>J13</code></td>
<td align="left"><strong>有效收藏</strong></td>
<td align="left">收藏 / 取消收藏持久化写库成功后</td>
<td align="left">已收藏重复请求不产生新事件；<strong>取消收藏仅更新当前状态，必须保留“首次收藏依据”</strong>；移动收藏夹不触发新收藏</td>
</tr>
<tr>
<td align="left"><code>J14</code></td>
<td align="left"><strong>下载点击</strong></td>
<td align="left">权限及文件校验通过后，用户主动点击「下载文件」按钮即记一次</td>
<td align="left">同时记录子文件 ID 与主课件组 ID；用户取消保存或传输中断不回退；排除程序自动重试和按钮禁用期点击；无下载功能不记</td>
</tr>
<tr>
<td align="left"><code>H02</code></td>
<td align="left"><strong>生态跳转</strong></td>
<td align="left">教师从 AI会学 点击侧栏站外生态应用入口或 <code>A03</code> 开发页外部创作平台卡片（豆包工作、讯飞星光、Dify、飞象老师、OpenMAIC、甬上云校）实际发起跳转时记录</td>
<td align="left">记录 <code>教师ID、学校ID、平台标识、跳转时间</code>（平台标识枚举值于 12/23 接口契约冻结），不依赖合作方回调，保留原有授权跳转顺序</td>
</tr>
</tbody></table></div>
<h4 id="doc-sec-42">验收标准</h4>
<ul>
<li><code>J-AC01</code> <strong>身份、版本与权限（<code>J01/J08</code>）</strong>：公共资源不归个人名下；换版作品共用稳定 ID，子课件归集至主课件；越权查他人私有数据或调审核接口均被服务端拒绝；上线前存量已上架与有效收藏底表初始化完成。</li>
<li><code>J-AC02</code> <strong>浏览与试用分离（<code>J15/J11</code>）</strong>：教师乙从首页点甲作品详情再点试用，库中恰好生成 <code>1 条 J15 + 1 条 J11</code>；5 秒内连点试用、30 秒内刷新详情均正确去重；甲本人试用计入本人最近使用但不计入双榜。</li>
<li><code>J-AC03</code> <strong>收藏、下载与生态跳转（<code>J13/J14/H02</code>）</strong>：乙收藏→取消→再收藏，当前收藏为 1 且首次收藏依据保留；乙点下载按钮后取消保存仍记 <code>1 条 J14</code>（带子文件 ID 与主课件 ID）；点击外部生态平台记 <code>1 条 H02</code>。</li>
</ul>
<hr>
<h2 id="doc-sec-43">六、测试准备与上线回归（J09, A05）</h2>
<h3 id="doc-sec-44">测试准备（<code>J09</code> · 12/22 完成）</h3>
<p>在测试环境准备以下基准样本（禁止向生产写入测试数据）：</p>
<ul>
<li><strong>教师甲</strong>：有项目、三类作品（覆盖审核中/已上架/已下架/交互资源课件组）及三类历史收藏；</li>
<li><strong>教师乙</strong>：有权查看、试用、收藏甲的作品并下载甲的授权课件；</li>
<li><strong>管理员</strong>：具备审核上架权限，另准备无审核权限账号用于越权拦截测试。</li>
</ul>
<h3 id="doc-sec-45">1.1 回归验收重点（<code>A05</code> · 12/30 ~ 12/31）</h3>
<ol>
<li><strong>名称与入口</strong>：<code>A01~A04</code> 全量核对，五类旧链接直达与详情返回恢复筛选全部通过；PC 常规屏与窄屏无横向溢出，移动端访问个人空间统一拦截至暂不支持页。</li>
<li><strong>我的空间全链路</strong>：我的项目申请上架、我的作品三类切换及交互资源跳转完整详情页（含已上架与未上架两种状态）、我的收藏与收藏夹增删改移、最近使用去重/移除/失效拦截全部通过。</li>
<li><strong>广场双榜与审核权限</strong>：双榜筛选实时重排、卡片/榜单视图切换、常规排序卡片数字未归零；新版待审时旧版仍可用；下架/撤权后乙用旧链接无法查看、试用或下载；换号刷新不串数据。</li>
<li><strong>埋点数据核对</strong>：乙从首页点甲作品详情再点试用，库中恰好产生 <code>1 次 J15 + 1 次 J11</code>；乙收藏→取消→再收藏，当前收藏为 1 且首次依据保留；乙点下载后取消保存仍记 <code>1 次 J14</code>；点击外部生态入口记 <code>1 次 H02</code>。</li>
</ol>
<hr>
<h2 id="doc-sec-46">附录：1.1 研发先核实的代码位置</h2>
<blockquote>
<p>以下为本地代码参考线索，编码前请核对实际开发分支（<code>release/1.1</code>）与测试环境版本。</p>
</blockquote>
<div class="table-wrap"><div class="table-hint">左右滑动查看完整表格</div><table>
<thead>
<tr>
<th align="left">核实项</th>
<th align="left">现有代码线索</th>
<th align="left">12/23 前需给出的结论</th>
</tr>
</thead>
<tbody><tr>
<td align="left">作品标识、换版与首次上架（<code>J01/B07</code>）</td>
<td align="left">服务端 <code>AgentServiceImpl.auditAgent / onlineAgent</code>、<code>InteractiveResourceServiceImpl</code></td>
<td align="left">确认换版前后 <code>agentId</code> 变化规律与父子课件关系，定死稳定作品 ID 与首次正式上架标记方案</td>
</tr>
<tr>
<td align="left">收藏、取消与收藏夹（<code>J13/B04/B09</code>）</td>
<td align="left">服务端 <code>AgentServiceImpl.collectAgent / cancelCollectAgent</code></td>
<td align="left">确认取消收藏后如何保留首次收藏依据，以及个人收藏夹表结构</td>
</tr>
<tr>
<td align="left">详情浏览与试用分离（<code>J15/J11</code>）</td>
<td align="left">用户端 <code>src/views/ailearn/home/components/HotRecommendations.vue</code>（当前详情和试用均可能触发 <code>trackUseAgentEvent</code>）、<code>src/utils/umami-analytics.js</code>、<code>src/utils/analytics.js</code></td>
<td align="left">拆离详情与试用误报，验证首页/广场/详情/收藏四入口的上报字段与防重</td>
</tr>
<tr>
<td align="left">下载点击记录（<code>J14</code>）</td>
<td align="left">用户端 <code>agent-tool-detail/components/InteractiveCoursewareSection.vue</code> 的 <code>handleDownload</code></td>
<td align="left">在鉴权与防连点通过后上报点击，确认子文件 ID 与主课件组 ID 关联正确</td>
</tr>
<tr>
<td align="left">同步缺配置误报成功（<code>A03</code>）</td>
<td align="left">服务端 <code>microservice/ai-agent</code> 同步接口</td>
<td align="left">定位缺配置返回成功的分支，修正为明确失败错误码与提示</td>
</tr>
<tr>
<td align="left">审核详情高亮回跳与动态菜单（<code>A04/B01</code>）</td>
<td align="left">用户端 <code>src/layout/ailearn-layout/components/sidebar.vue</code>（L201～214 审核详情绑定与 <code>ui-list</code> 动态菜单）</td>
<td align="left">将「我的作品 → 审核详情」高亮与返回切至「我的空间」；后台菜单配置采用增量更新，保留工具商店、模型广场、数据集及站外入口</td>
</tr>
</tbody></table></div>
<p><em>参考仓库版本：用户端 <code>model-platform-front-web@07cf281c</code>、管理端 <code>model-platform-web@e291be4</code>、服务端 <code>model-platform-api@a1d0b218</code>。</em></p>
</article>
      <footer class="doc-foot">
        <span>来源：微信文件 · AI会学_1.1_需求规格说明书_v1.0.md</span>
        <span>原件位置：Attachments/AI会学/资料原件/AI会学_1.1_需求规格说明书_v1.0.md</span>
      </footer>
    </main>
  </div>

  <button type="button" class="to-top" id="doc-to-top" aria-label="回到顶部" title="回到顶部">
    <svg width="15" height="15" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M8 12V4M4.5 7.5 8 4l3.5 3.5"/></svg>
  </button>
</div>

<script>
(function () {
  var root = document.getElementById('docpage');
  if (!root) return;
  var links = Array.prototype.slice.call(root.querySelectorAll('.toc-link'));
  var headings = [];
  var seen = {};
  links.forEach(function (link) {
    var id = decodeURIComponent((link.getAttribute('href') || '').replace(/^#/, ''));
    if (!id || seen[id]) return;
    var el = document.getElementById(id);
    if (!el) return;
    seen[id] = true;
    headings.push(el);
  });

  function setActive() {
    if (!headings.length) return;
    var current = headings[0];
    for (var i = 0; i < headings.length; i += 1) {
      if (headings[i].getBoundingClientRect().top <= 130) current = headings[i];
      else break;
    }
    links.forEach(function (link) {
      link.classList.toggle('is-active', link.getAttribute('href') === '#' + current.id);
    });
  }

  function updateTopButton() {
    var top = window.scrollY || document.documentElement.scrollTop || 0;
    document.getElementById('doc-to-top').classList.toggle('show', top > 520);
  }

  function updateTables() {
    root.querySelectorAll('.table-wrap').forEach(function (wrap) {
      wrap.classList.toggle('has-scroll', wrap.scrollWidth > wrap.clientWidth + 2);
    });
  }

  var ticking = false;
  function onScroll() {
    if (ticking) return;
    ticking = true;
    window.requestAnimationFrame(function () {
      ticking = false;
      setActive();
      updateTopButton();
    });
  }

  links.forEach(function (link) {
    link.addEventListener('click', function (event) {
      var id = decodeURIComponent((link.getAttribute('href') || '').replace(/^#/, ''));
      var target = id ? document.getElementById(id) : null;
      if (!target) return;
      event.preventDefault();
      var reduce = window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches;
      target.scrollIntoView({ behavior: reduce ? 'auto' : 'smooth', block: 'start' });
      var details = link.closest('details');
      if (details) details.open = false;
    });
  });

  document.getElementById('doc-to-top').addEventListener('click', function () {
    var reduce = window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    window.scrollTo({ top: 0, behavior: reduce ? 'auto' : 'smooth' });
  });

  window.addEventListener('scroll', onScroll, { passive: true });
  window.addEventListener('resize', function () {
    updateTables();
    onScroll();
  });

  updateTables();
  updateTopButton();
  setActive();
})();
</script>
