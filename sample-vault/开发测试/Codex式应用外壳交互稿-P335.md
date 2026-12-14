---
id: f2fa8fe2-4a2b-4775-8689-ca8ede99d1cd
标题: Codex 式应用外壳交互稿（P335）
类型: HTML
来源: 本地
作者: 页边笔记
创建日期: 2026-12-03
tags:
  - 领域/技术
  - 主题/UI
  - 主题/交互设计
  - 项目/页边笔记
  - 格式/HTML
---

<div id="p335-shell">
  <style>
    #p335-shell {
      --p335-paper: var(--paper, #f4f1e8);
      --p335-surface: var(--surface, #fffdf8);
      --p335-ink: var(--ink, #1b1813);
      --p335-ink-2: var(--ink-2, #514a3f);
      --p335-ink-3: var(--ink-3, #686055);
      --p335-line: var(--line, #e2dccf);
      --p335-line-2: var(--line-2, #c9c0ae);
      --p335-blue: var(--blue, #1f4fd8);
      --p335-green: var(--green, #187a4d);
      --p335-serif: var(--serif, "Newsreader", "Noto Serif SC", "Songti SC", serif);
      --p335-sans: var(--sans, "Sora", "PingFang SC", "Microsoft YaHei", sans-serif);
      --p335-mono: var(--mono, "Cascadia Code", Consolas, monospace);
      box-sizing: border-box;
      width: 100%;
      max-width: 1180px;
      margin: 0 auto;
      padding: 38px 24px 72px;
      color: var(--p335-ink);
      font-family: var(--p335-sans);
    }
    #p335-shell *, #p335-shell *::before, #p335-shell *::after { box-sizing: border-box; }
    #p335-shell button { font: inherit; color: inherit; }
    #p335-shell .p335-kicker {
      display: flex; align-items: center; gap: 9px;
      color: var(--p335-ink-3); font: 600 10px/1 var(--p335-mono);
      letter-spacing: .14em; text-transform: uppercase;
    }
    #p335-shell .p335-kicker::before { content: ""; width: 18px; height: 1px; background: var(--p335-ink); }
    #p335-shell h1 { margin: 14px 0 10px; font: 500 42px/1.12 var(--p335-serif); letter-spacing: -.035em; }
    #p335-shell .p335-lede { max-width: 760px; margin: 0; color: var(--p335-ink-2); font: 400 15px/1.85 var(--p335-serif); }
    #p335-shell .p335-meta, #p335-shell .p335-toolbar { display: flex; align-items: center; flex-wrap: wrap; gap: 7px; }
    #p335-shell .p335-meta { margin-top: 18px; }
    #p335-shell .p335-meta span {
      padding: 4px 8px; border: 1px solid var(--p335-line); border-radius: 999px;
      color: var(--p335-ink-3); font: 500 9px/1 var(--p335-mono);
      background: color-mix(in srgb, var(--p335-surface) 72%, transparent);
    }
    #p335-shell .p335-toolbar { margin: 28px 0 12px; }
    #p335-shell .p335-toolbar > span { margin-right: 4px; color: var(--p335-ink-3); font: 500 9px/1 var(--p335-mono); letter-spacing: .08em; text-transform: uppercase; }
    #p335-shell .p335-tool {
      height: 29px; padding: 0 11px; border: 1px solid var(--p335-line); border-radius: 7px;
      background: var(--p335-surface); color: var(--p335-ink-2); cursor: pointer; font-size: 10.5px; transition: .15s ease;
    }
    #p335-shell .p335-tool:hover { border-color: var(--p335-line-2); color: var(--p335-ink); }
    #p335-shell .p335-tool[aria-pressed="true"] { border-color: color-mix(in srgb, var(--p335-blue) 36%, var(--p335-line)); background: color-mix(in srgb, var(--p335-blue) 8%, var(--p335-surface)); color: var(--p335-blue); }
    #p335-shell .p335-stage-wrap {
      padding: 14px; border: 1px solid var(--p335-line); border-radius: 16px;
      background:
        linear-gradient(90deg, color-mix(in srgb, var(--p335-line) 35%, transparent) 1px, transparent 1px) 0 0 / 24px 24px,
        linear-gradient(color-mix(in srgb, var(--p335-line) 35%, transparent) 1px, transparent 1px) 0 0 / 24px 24px,
        color-mix(in srgb, var(--p335-paper) 62%, var(--p335-surface));
      box-shadow: 0 18px 50px rgb(0 0 0 / .045);
    }
    #p335-shell .p335-stage {
      --demo-rail: 48px; --demo-sidebar: 218px; --demo-rail-width: 252px;
      position: relative; overflow: hidden; width: 100%; height: 570px;
      border: 1px solid color-mix(in srgb, var(--p335-line-2) 62%, transparent); border-radius: 11px;
      background: color-mix(in srgb, var(--p335-paper) 72%, var(--p335-surface));
      box-shadow: 0 2px 6px rgb(0 0 0 / .06), 0 20px 60px rgb(0 0 0 / .09);
      transition: width .22s ease;
    }
    #p335-shell .p335-stage.is-narrow-demo { max-width: 760px; margin-inline: auto; }
    #p335-shell .demo-titlebar {
      display: flex; align-items: center; justify-content: space-between; gap: 12px; height: 40px; padding: 0 9px;
      border-bottom: 1px solid color-mix(in srgb, var(--p335-line) 48%, transparent);
      background: color-mix(in srgb, var(--p335-paper) 92%, transparent); user-select: none;
    }
    #p335-shell .demo-title-left, #p335-shell .demo-title-right { display: flex; align-items: center; gap: 4px; min-width: 0; }
    #p335-shell .demo-icon {
      display: inline-grid; place-items: center; width: 27px; height: 27px; padding: 0;
      border: 0; border-radius: 6px; background: transparent; color: var(--p335-ink-3); cursor: pointer;
    }
    #p335-shell .demo-icon:hover, #p335-shell .demo-icon.is-on { background: color-mix(in srgb, var(--p335-ink) 6%, transparent); color: var(--p335-ink); }
    #p335-shell .demo-icon svg { width: 14px; height: 14px; fill: none; stroke: currentColor; stroke-width: 1.7; }
    #p335-shell .demo-wordmark { display: inline-flex; align-items: center; gap: 5px; padding: 0 3px; font-size: 11px; font-weight: 600; white-space: nowrap; }
    #p335-shell .demo-wordmark i { width: 6px; height: 6px; border-radius: 2px; background: var(--p335-ink); }
    #p335-shell .demo-crumbs { display: flex; align-items: center; gap: 3px; min-width: 0; color: var(--p335-ink-3); font-size: 9.5px; white-space: nowrap; }
    #p335-shell .demo-crumbs b { color: var(--p335-ink); font-weight: 500; }
    #p335-shell .demo-crumbs em { font-style: normal; opacity: .45; font-size: 9px; }
    #p335-shell .demo-body {
      display: grid; grid-template-columns: var(--demo-rail) var(--demo-sidebar) minmax(0, 1fr);
      height: calc(100% - 40px); min-height: 0; transition: grid-template-columns .24s cubic-bezier(.22, 1, .36, 1);
    }
    #p335-shell .p335-stage.side-hidden .demo-body { grid-template-columns: var(--demo-rail) 0 minmax(0, 1fr); }
    #p335-shell .demo-rail { display: flex; flex-direction: column; align-items: center; gap: 3px; min-height: 0; padding: 5px 5px 7px; background: color-mix(in srgb, var(--p335-paper) 84%, transparent); }
    #p335-shell .demo-logo { display: grid; place-items: center; width: 29px; height: 29px; margin: 1px 0 6px; border: 0; border-radius: 8px; background: var(--p335-ink); color: var(--p335-surface); cursor: pointer; }
    #p335-shell .demo-logo svg { width: 15px; height: 15px; }
    #p335-shell .demo-new { display: grid; place-items: center; width: 29px; height: 26px; margin-bottom: 5px; border: 1px solid var(--p335-line); border-radius: 7px; background: color-mix(in srgb, var(--p335-surface) 64%, transparent); color: var(--p335-ink-2); cursor: pointer; font-size: 16px; line-height: 1; }
    #p335-shell .demo-nav-group { display: flex; flex-direction: column; gap: 3px; }
    #p335-shell .demo-nav { position: relative; display: grid; place-items: center; width: 30px; height: 30px; padding: 0; border: 0; border-radius: 8px; background: transparent; color: var(--p335-ink-3); cursor: pointer; }
    #p335-shell .demo-nav:hover { background: color-mix(in srgb, var(--p335-ink) 6%, transparent); color: var(--p335-ink); }
    #p335-shell .demo-nav.is-on { background: color-mix(in srgb, var(--p335-ink) 8%, transparent); color: var(--p335-ink); }
    #p335-shell .demo-nav.is-on::before { content: ""; position: absolute; left: -6px; top: 8px; bottom: 8px; width: 2px; border-radius: 2px; background: var(--p335-ink); }
    #p335-shell .demo-nav svg { width: 15px; height: 15px; fill: none; stroke: currentColor; stroke-width: 1.7; }
    #p335-shell .demo-rail-fill { flex: 1; min-height: 8px; }
    #p335-shell .demo-rail-sep { width: 18px; height: 1px; margin: 4px 0; background: var(--p335-line); }
    #p335-shell .demo-sidebar { min-width: 0; min-height: 0; overflow: hidden; border-right: 1px solid color-mix(in srgb, var(--p335-line) 56%, transparent); background: color-mix(in srgb, var(--p335-paper) 74%, var(--p335-surface)); }
    #p335-shell .demo-sidebar-inner { display: flex; flex-direction: column; width: var(--demo-sidebar); height: 100%; padding: 10px 9px 0; transition: opacity .16s ease, transform .24s ease; }
    #p335-shell .p335-stage.side-hidden .demo-sidebar { visibility: hidden; opacity: 0; }
    #p335-shell .p335-stage.side-hidden .demo-sidebar-inner { transform: translateX(-12px); }
    #p335-shell .demo-lib-head { display: flex; align-items: center; gap: 6px; padding: 1px 2px 7px; }
    #p335-shell .demo-lib-copy { flex: 1; min-width: 0; }
    #p335-shell .demo-lib-copy small { display: block; color: var(--p335-ink-3); font: 600 7.5px/1 var(--p335-mono); letter-spacing: .13em; }
    #p335-shell .demo-lib-copy strong { display: block; margin-top: 4px; font: 600 12px/1 var(--p335-sans); }
    #p335-shell .demo-lib-copy span { margin-left: 4px; color: var(--p335-ink-3); font: 400 9px/1 var(--p335-mono); }
    #p335-shell .demo-new-btn { height: 25px; padding: 0 8px; border: 0; border-radius: 6px; background: var(--p335-ink); color: var(--p335-surface); cursor: pointer; font-size: 9.5px; }
    #p335-shell .demo-context { display: flex; align-items: center; gap: 5px; margin: 1px 1px 9px; color: var(--p335-ink-3); font-size: 9px; white-space: nowrap; overflow: hidden; }
    #p335-shell .demo-context b { color: var(--p335-ink-2); font-weight: 500; }
    #p335-shell .demo-context span { margin-left: auto; font: 400 8.5px/1 var(--p335-mono); }
    #p335-shell .demo-search { display: flex; align-items: center; gap: 6px; height: 29px; padding: 0 8px; border: 1px solid var(--p335-line); border-radius: 6px; background: color-mix(in srgb, var(--p335-surface) 80%, transparent); color: var(--p335-ink-3); font-size: 9px; }
    #p335-shell .demo-search svg { width: 12px; height: 12px; fill: none; stroke: currentColor; stroke-width: 1.7; }
    #p335-shell .demo-search kbd { margin-left: auto; font: 400 8px/1 var(--p335-mono); opacity: .72; }
    #p335-shell .demo-viewbar { display: flex; align-items: center; gap: 3px; padding: 8px 1px 6px; }
    #p335-shell .demo-view { height: 24px; padding: 0 7px; border: 0; border-radius: 5px; background: transparent; color: var(--p335-ink-3); cursor: pointer; font-size: 9px; }
    #p335-shell .demo-view.is-on { background: color-mix(in srgb, var(--p335-blue) 10%, transparent); color: var(--p335-blue); }
    #p335-shell .demo-tree { min-height: 0; overflow: hidden; padding-top: 2px; }
    #p335-shell .demo-tree-label { display: flex; align-items: center; justify-content: space-between; padding: 3px 4px 6px; color: var(--p335-ink-3); font-size: 8.5px; }
    #p335-shell .demo-row { display: flex; align-items: center; gap: 6px; width: 100%; height: 28px; padding: 0 5px 0 calc(5px + var(--pad, 0px)); border: 0; border-left: 2px solid transparent; border-radius: 5px; background: transparent; color: var(--p335-ink-2); text-align: left; cursor: pointer; font-size: 10px; }
    #p335-shell .demo-row:hover { background: color-mix(in srgb, var(--p335-ink) 5%, transparent); }
    #p335-shell .demo-row.is-on { border-left-color: var(--p335-blue); background: color-mix(in srgb, var(--p335-blue) 10%, transparent); color: var(--p335-ink); }
    #p335-shell .demo-row svg { width: 12px; height: 12px; flex: none; fill: none; stroke: currentColor; stroke-width: 1.6; opacity: .74; }
    #p335-shell .demo-row span { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
    #p335-shell .demo-row em { margin-left: auto; color: var(--p335-ink-3); font: 400 8px/1 var(--p335-mono); font-style: normal; }
    #p335-shell .demo-status { display: flex; align-items: center; gap: 5px; margin-top: auto; padding: 8px 4px; border-top: 1px solid var(--p335-line); color: var(--p335-ink-3); font-size: 8.5px; }
    #p335-shell .demo-status i { width: 5px; height: 5px; border-radius: 50%; background: var(--p335-green); }
    #p335-shell .demo-main { position: relative; min-width: 0; min-height: 0; padding: 0 7px 7px 0; }
    #p335-shell .demo-paper { position: relative; display: flex; flex-direction: column; width: 100%; height: 100%; overflow: hidden; border: 1px solid var(--p335-line); border-radius: 10px; background: var(--p335-surface); box-shadow: 0 1px 2px rgb(0 0 0 / .035), 0 8px 28px rgb(0 0 0 / .035); }
    #p335-shell .demo-doc { flex: 1; min-width: 0; overflow: hidden; padding: 24px 30px; }
    #p335-shell .demo-doc .eyebrow { color: var(--p335-blue); font: 500 8px/1 var(--p335-mono); letter-spacing: .1em; }
    #p335-shell .demo-doc h2 { margin: 8px 0 4px; font: 500 26px/1.2 var(--p335-serif); letter-spacing: -.025em; }
    #p335-shell .demo-doc .count { color: var(--p335-ink-3); font: 400 8px/1 var(--p335-mono); }
    #p335-shell .demo-doc hr { margin: 15px 0 13px; border: 0; border-top: 1px solid var(--p335-line); }
    #p335-shell .demo-doc h3 { margin: 0 0 6px; font: 600 13px/1.4 var(--p335-serif); }
    #p335-shell .demo-doc p { margin: 0 0 10px; color: var(--p335-ink-2); font: 400 10.5px/1.8 var(--p335-serif); }
    #p335-shell .demo-doc .quote { margin: 13px 0; padding: 9px 11px; border-left: 2px solid var(--p335-blue); background: color-mix(in srgb, var(--p335-blue) 5%, transparent); color: var(--p335-ink-2); font-size: 10px; line-height: 1.75; }
    #p335-shell .demo-doc-list { margin: 8px 0 0; padding: 0; list-style: none; }
    #p335-shell .demo-doc-list li { display: flex; gap: 7px; padding: 4px 0; color: var(--p335-ink-2); font-size: 9.5px; line-height: 1.55; }
    #p335-shell .demo-doc-list b { color: var(--p335-ink-3); font: 500 8px/1.7 var(--p335-mono); }
    #p335-shell .demo-rail-panel { display: flex; flex: 0 0 var(--demo-rail-width); flex-direction: column; width: var(--demo-rail-width); min-width: 0; margin: 7px 7px 7px 0; overflow: hidden; border: 1px solid var(--p335-line); border-radius: 10px; background: color-mix(in srgb, var(--p335-surface) 96%, var(--p335-paper)); box-shadow: 0 1px 2px rgb(0 0 0 / .03), 0 8px 26px rgb(0 0 0 / .04); transition: flex-basis .24s cubic-bezier(.22, 1, .36, 1), width .24s cubic-bezier(.22, 1, .36, 1), margin .24s, opacity .16s; }
    #p335-shell .demo-paper.rail-hidden .demo-rail-panel { flex-basis: 0; width: 0; margin: 7px 0; border-width: 0; opacity: 0; transform: translateX(10px); }
    #p335-shell .demo-rail-head { flex: none; padding: 8px 9px 7px; border-bottom: 1px solid var(--p335-line); }
    #p335-shell .demo-rail-title { display: flex; align-items: center; gap: 5px; font-size: 9px; font-weight: 600; }
    #p335-shell .demo-rail-title small { color: var(--p335-ink-3); font: 400 8px/1 var(--p335-mono); }
    #p335-shell .demo-rail-title button { margin-left: auto; }
    #p335-shell .demo-tabs { display: flex; gap: 2px; margin-top: 6px; }
    #p335-shell .demo-tab { height: 21px; padding: 0 6px; border: 0; border-radius: 4px; background: transparent; color: var(--p335-ink-3); cursor: pointer; font-size: 8px; }
    #p335-shell .demo-tab.is-on { background: color-mix(in srgb, var(--p335-ink) 8%, transparent); color: var(--p335-ink); }
    #p335-shell .demo-rail-body { flex: 1; min-height: 0; overflow: hidden; padding: 10px 9px; }
    #p335-shell .demo-empty { color: var(--p335-ink-3); font: 400 8.5px/1.65 var(--p335-sans); }
    #p335-shell .demo-note-card { margin-top: 9px; padding: 8px; border-left: 2px solid #c79a32; background: color-mix(in srgb, #c79a32 7%, transparent); border-radius: 0 5px 5px 0; }
    #p335-shell .demo-note-card b { display: block; color: var(--p335-ink-2); font: 600 8.5px/1.5 var(--p335-sans); }
    #p335-shell .demo-note-card p { margin-top: 3px; color: var(--p335-ink-3); font: 400 8px/1.6 var(--p335-sans); }
    #p335-shell .demo-reopen { position: absolute; top: 9px; right: 13px; z-index: 3; display: inline-flex; align-items: center; gap: 4px; height: 24px; padding: 0 7px; border: 1px solid var(--p335-line-2); border-radius: 6px; background: color-mix(in srgb, var(--p335-surface) 88%, transparent); color: var(--p335-ink-2); cursor: pointer; font-size: 8px; backdrop-filter: blur(8px); }
    #p335-shell .demo-paper:not(.rail-hidden) .demo-reopen { display: none; }
    #p335-shell .p335-contract { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 1px; margin-top: 24px; border: 1px solid var(--p335-line); border-radius: 11px; overflow: hidden; background: var(--p335-line); }
    #p335-shell .p335-contract article { padding: 17px 15px 16px; background: var(--p335-surface); }
    #p335-shell .p335-contract small { color: var(--p335-ink-3); font: 600 8.5px/1 var(--p335-mono); letter-spacing: .1em; }
    #p335-shell .p335-contract b { display: block; margin: 8px 0 5px; font-size: 12px; }
    #p335-shell .p335-contract p { margin: 0; color: var(--p335-ink-2); font-size: 10px; line-height: 1.7; }
    #p335-shell .p335-footer { display: flex; justify-content: space-between; gap: 16px; margin-top: 18px; color: var(--p335-ink-3); font: 400 9px/1.6 var(--p335-mono); }
    @media (max-width: 900px) {
      #p335-shell { padding: 28px 14px 50px; }
      #p335-shell h1 { font-size: 32px; }
      #p335-shell .p335-stage { height: 520px; --demo-sidebar: 196px; --demo-rail-width: 236px; }
      #p335-shell .p335-contract { grid-template-columns: repeat(2, minmax(0, 1fr)); }
    }
    @media (max-width: 640px) {
      #p335-shell .p335-stage { --demo-sidebar: 180px; --demo-rail-width: 220px; }
      #p335-shell .demo-crumbs { display: none; }
      #p335-shell .p335-contract { grid-template-columns: 1fr; }
      #p335-shell .demo-doc { padding: 18px; }
    }
  </style>
  <svg width="0" height="0" style="position:absolute" aria-hidden="true">
    <symbol id="i-book" viewBox="0 0 24 24"><path d="M4 5.5A2.5 2.5 0 0 1 6.5 3H20v16H6.5A2.5 2.5 0 0 0 4 21.5V5.5Z"/><path d="M4 5.5V21.5M8 7h8M8 11h6"/></symbol>
    <symbol id="i-graph" viewBox="0 0 24 24"><circle cx="6" cy="6" r="2"/><circle cx="18" cy="7" r="2"/><circle cx="12" cy="18" r="2"/><path d="m8 7 8 0M7 8l4 8M17 9l-4 7"/></symbol>
    <symbol id="i-tag" viewBox="0 0 24 24"><path d="M3 12V5a2 2 0 0 1 2-2h7l9 9-9 9-9-9Z"/><circle cx="8" cy="8" r="1"/></symbol>
    <symbol id="i-landmark" viewBox="0 0 24 24"><path d="m3 9 9-6 9 6M4 21h16M6 10v8M10 10v8M14 10v8M18 10v8"/></symbol>
    <symbol id="i-film" viewBox="0 0 24 24"><rect x="3" y="4" width="18" height="16" rx="2"/><path d="M7 4v16M17 4v16M3 9h4M17 9h4M3 15h4M17 15h4"/></symbol>
    <symbol id="i-puzzle" viewBox="0 0 24 24"><path d="M8 4h4a2 2 0 1 0 4 0h4v4a2 2 0 1 0 0 4v4h-4a2 2 0 1 0-4 0H8v-4a2 2 0 1 0 0-4V4Z"/></symbol>
    <symbol id="i-settings" viewBox="0 0 24 24"><circle cx="12" cy="12" r="3"/><path d="M12 2v3M12 19v3M2 12h3M19 12h3M4.9 4.9 7 7M17 17l2.1 2.1M19.1 4.9 17 7M7 17l-2.1 2.1"/></symbol>
    <symbol id="i-search" viewBox="0 0 24 24"><circle cx="10" cy="10" r="6"/><path d="m15 15 5 5"/></symbol>
    <symbol id="i-folder" viewBox="0 0 24 24"><path d="M3 6h7l2 2h9v11H3z"/></symbol>
    <symbol id="i-file" viewBox="0 0 24 24"><path d="M6 3h8l4 4v14H6zM14 3v5h5"/></symbol>
    <symbol id="i-panel" viewBox="0 0 24 24"><rect x="3" y="4" width="18" height="16" rx="2"/><path d="M15 4v16"/></symbol>
    <symbol id="i-more" viewBox="0 0 24 24"><circle cx="5" cy="12" r="1"/><circle cx="12" cy="12" r="1"/><circle cx="19" cy="12" r="1"/></symbol>
    <symbol id="i-sticky" viewBox="0 0 24 24"><path d="M4 4h16v10l-6 6H4zM14 20v-6h6"/></symbol>
    <symbol id="i-cloud" viewBox="0 0 24 24"><path d="M7 18h10a4 4 0 0 0 .8-7.9A6 6 0 0 0 6.2 9 4.5 4.5 0 0 0 7 18Z"/></symbol>
  </svg>

  <div class="p335-kicker">P335 · APPLICATION SHELL</div>
  <h1>Codex 式应用外壳</h1>
  <p class="p335-lede">
    顶部导航不再和标题抢一行。主导航进入左侧图标轨道，文件工作区成为一块连续的侧栏，正文是一张独立内容卡片；
    设置、同步、当前库固定在左下角。右侧页边按需展开，收起后正文立即拿回宽度。
  </p>
  <div class="p335-meta">
    <span>实测基线 1440 / 1040 px</span><span>Ctrl 1–6 导航</span><span>Ctrl B 左栏</span>
    <span>Ctrl Alt R 页边</span><span>Ctrl K 搜索</span><span>Ctrl , 设置</span>
  </div>

  <div class="p335-toolbar">
    <span>Live prototype</span>
    <button class="p335-tool" type="button" data-action="left" aria-pressed="false">收起文件树</button>
    <button class="p335-tool" type="button" data-action="right" aria-pressed="true">收起页边</button>
    <button class="p335-tool" type="button" data-action="narrow" aria-pressed="false">1040 窄屏</button>
    <button class="p335-tool" type="button" data-action="reset">复位</button>
  </div>

  <div class="p335-stage-wrap">
    <div class="p335-stage" id="p335-demo">
      <div class="demo-titlebar">
        <div class="demo-title-left">
          <button class="demo-icon" type="button" data-action="left" title="收起文件树 (Ctrl+B)" aria-label="收起文件树"><svg><use href="#i-panel"/></svg></button>
          <span class="demo-wordmark"><i></i>页边</span>
          <span class="demo-crumbs">笔记库 <em>›</em> 开发测试 <em>›</em> <b>外壳重做</b></span>
        </div>
        <div class="demo-title-right">
          <button class="demo-icon" type="button" title="搜索 (Ctrl+K)" aria-label="搜索"><svg><use href="#i-search"/></svg></button>
          <button class="demo-icon is-on" type="button" data-action="right" title="收起页边 (Ctrl+Alt+R)" aria-label="收起页边"><svg><use href="#i-panel"/></svg></button>
          <button class="demo-icon" type="button" title="更多" aria-label="更多"><svg><use href="#i-more"/></svg></button>
        </div>
      </div>

      <div class="demo-body">
        <nav class="demo-rail" aria-label="主导航">
          <button class="demo-logo" type="button" title="回到笔记"><svg><use href="#i-book"/></svg></button>
          <button class="demo-new" type="button" title="新建笔记 (Ctrl+N)">+</button>
          <div class="demo-nav-group">
            <button class="demo-nav is-on" type="button" data-nav="笔记" aria-label="笔记"><svg><use href="#i-book"/></svg></button>
            <button class="demo-nav" type="button" data-nav="图谱" aria-label="图谱"><svg><use href="#i-graph"/></svg></button>
            <button class="demo-nav" type="button" data-nav="标签" aria-label="标签"><svg><use href="#i-tag"/></svg></button>
            <button class="demo-nav" type="button" data-nav="史料" aria-label="史料"><svg><use href="#i-landmark"/></svg></button>
            <button class="demo-nav" type="button" data-nav="制作" aria-label="制作"><svg><use href="#i-film"/></svg></button>
            <button class="demo-nav" type="button" data-nav="插件" aria-label="插件"><svg><use href="#i-puzzle"/></svg></button>
          </div>
          <div class="demo-rail-fill"></div>
          <div class="demo-rail-sep"></div>
          <button class="demo-nav" type="button" title="打开白板"><svg><use href="#i-sticky"/></svg></button>
          <button class="demo-nav" type="button" title="同步正常"><svg><use href="#i-cloud"/></svg></button>
          <button class="demo-nav" type="button" title="设置 (Ctrl+,)" data-settings><svg><use href="#i-settings"/></svg></button>
          <button class="demo-nav" type="button" title="当前库：sample-vault" aria-label="当前库">
            <span style="display:grid;place-items:center;width:19px;height:19px;border-radius:5px;background:color-mix(in srgb,var(--p335-ink) 9%,transparent);font-size:8px;font-weight:600">S</span>
          </button>
        </nav>

        <aside class="demo-sidebar" aria-label="笔记库">
          <div class="demo-sidebar-inner">
            <div class="demo-lib-head">
              <div class="demo-lib-copy"><small>LIBRARY</small><strong>笔记库 <span>185</span></strong></div>
              <button class="demo-new-btn" type="button">＋ 新建</button>
            </div>
            <div class="demo-context"><svg style="width:9px;height:9px;fill:none;stroke:currentColor"><use href="#i-search"/></svg><b>笔记库</b><em>›</em><b>开发测试</b><span>33 篇</span></div>
            <div class="demo-search"><svg><use href="#i-search"/></svg><span>搜索标题、路径或正文…</span><kbd>Ctrl K</kbd></div>
            <div class="demo-viewbar"><button class="demo-view is-on" type="button">文件</button><button class="demo-view" type="button">UP 主</button><span style="margin-left:auto;color:var(--p335-ink-3);font-size:8px">时间⌄</span></div>
            <div class="demo-tree">
              <div class="demo-tree-label"><span>全部文件</span><span>185</span></div>
              <button class="demo-row" type="button" data-nav="历史"><svg><use href="#i-folder"/></svg><span>历史</span><em>62</em></button>
              <button class="demo-row" type="button" data-nav="科技"><svg><use href="#i-folder"/></svg><span>科技</span><em>37</em></button>
              <button class="demo-row" type="button" data-nav="开发测试" style="--pad:13px"><svg><use href="#i-folder"/></svg><span>开发测试</span><em>33</em></button>
              <button class="demo-row is-on" type="button" data-nav="外壳重做" style="--pad:26px"><svg><use href="#i-file"/></svg><span>Codex 式应用外壳重做</span></button>
              <button class="demo-row" type="button" data-nav="交互稿" style="--pad:26px"><svg><use href="#i-file"/></svg><span>交互稿与验收</span></button>
              <button class="demo-row" type="button" data-nav="文件操作" style="--pad:26px"><svg><use href="#i-file"/></svg><span>文件操作说明</span></button>
            </div>
            <div class="demo-status"><i></i><span>sample-vault · 185 篇</span></div>
          </div>
        </aside>

        <main class="demo-main">
          <div class="demo-paper" id="p335-paper">
            <button class="demo-reopen" type="button" data-action="right">◧ 页边 2</button>
            <div class="demo-doc">
              <div class="eyebrow" id="p335-eyebrow">制作台 / 应用外壳</div>
              <h2 id="p335-title">把导航收进侧栏，把注意力留给正文</h2>
              <div class="count">2,350 字 · 3 条批注</div>
              <hr>
              <h3>结论</h3>
              <p>旧顶栏把品牌、导航、搜索、设置和页面动作挤在同一行，层级互相打架。新外壳只保留「当前位置」和少量全局动作，导航垂直化之后，所有页面共享同一套几何。</p>
              <div class="quote">左栏 216–400 px；右栏 360–560 px。窄屏打开页边时自动让出左栏，关闭页边后恢复。</div>
              <h3>交互契约</h3>
              <ul class="demo-doc-list">
                <li><b>01</b><span>图标轨道负责一级导航；设置、同步、白板和当前笔记库固定在底部。</span></li>
                <li><b>02</b><span>标题栏面包屑可点击，点击后在文件树中展开并定位目录。</span></li>
                <li><b>03</b><span>右侧页边是可拖宽的浮卡，收起时宽度和边距同时过渡，不瞬切。</span></li>
                <li><b>04</b><span>文件树保留完整操作：新建、重命名、移动、复制、剪切、粘贴、删除与撤销。</span></li>
              </ul>
            </div>
            <aside class="demo-rail-panel">
              <div class="demo-rail-head">
                <div class="demo-rail-title">页边 <small>2 标注</small><button class="demo-icon" type="button" data-action="right" title="收起页边">◧</button></div>
                <div class="demo-tabs"><button class="demo-tab is-on" type="button">批注 2</button><button class="demo-tab" type="button">出处 1</button><button class="demo-tab" type="button">目录</button><button class="demo-tab" type="button">信息</button></div>
              </div>
              <div class="demo-rail-body">
                <div class="demo-empty">选中正文里的一句话，写下的批注会出现在这条页边。</div>
                <div class="demo-note-card"><b>窄屏不是把三列硬挤在一起</b><p>1040 px 下打开页边时，左栏自动收起；正文仍有约 595 px，不出现每行四五个字的碎行。</p></div>
              </div>
            </aside>
          </div>
        </main>
      </div>
    </div>
  </div>

  <div class="p335-contract">
    <article><small>01 · NAVIGATION</small><b>导航垂直化</b><p>笔记、图谱、标签、史料、制作、插件进入 54 px 图标轨道；一级动作不再占用正文标题行。</p></article>
    <article><small>02 · FILE WORKSPACE</small><b>文件操作优先</b><p>右键菜单、批量选择、拖拽、复制粘贴、删除和 8 秒撤销都在同一棵 34 px 虚拟树里。</p></article>
    <article><small>03 · RIGHT MARGIN</small><b>页边自然开合</b><p>右侧不是第二张网页，而是独立圆角卡片；用 flex-basis、宽度、边距和透明度一起收起。</p></article>
    <article><small>04 · RESPONSIVE</small><b>窄屏单一辅助栏</b><p>≤1180 px 打开页边会自动收起文件树；关闭页边再还原。桌面宽屏仍可两侧同开。</p></article>
  </div>

  <div class="p335-footer"><span>P335 · 页边笔记</span><span>原型为交互说明，使用模拟数据，不连接 Tauri IPC。</span></div>
</div>

<script>
(() => {
  const root = document.getElementById('p335-shell')
  if (!root) return
  const stage = root.querySelector('#p335-demo')
  const paper = root.querySelector('#p335-paper')
  const title = root.querySelector('#p335-title')
  const eyebrow = root.querySelector('#p335-eyebrow')
  const tools = [...root.querySelectorAll('.p335-tool')]
  const syncPills = () => {
    root.querySelector('.p335-tool[data-action="left"]').setAttribute('aria-pressed', String(stage.classList.contains('side-hidden')))
    const rightClosed = paper.classList.contains('rail-hidden')
    root.querySelectorAll('[data-action="right"]').forEach((button) => {
      if (button.classList.contains('p335-tool')) button.setAttribute('aria-pressed', String(!rightClosed))
      if (button.classList.contains('demo-icon')) button.classList.toggle('is-on', !rightClosed)
    })
    tools.find((button) => button.dataset.action === 'narrow')?.setAttribute('aria-pressed', String(stage.classList.contains('is-narrow-demo')))
  }
  const toggleLeft = () => { stage.classList.toggle('side-hidden'); syncPills() }
  const toggleRight = () => { paper.classList.toggle('rail-hidden'); syncPills() }
  root.addEventListener('click', (event) => {
    const action = event.target.closest('[data-action]')?.dataset.action
    if (action === 'left') toggleLeft()
    if (action === 'right') toggleRight()
    if (action === 'narrow') { stage.classList.toggle('is-narrow-demo'); syncPills() }
    if (action === 'reset') {
      stage.classList.remove('side-hidden', 'is-narrow-demo')
      paper.classList.remove('rail-hidden')
      syncPills()
    }
    const nav = event.target.closest('[data-nav]')
    if (nav) {
      root.querySelectorAll('[data-nav]').forEach((item) => item.classList.toggle('is-on', item === nav))
      const label = nav.dataset.nav
      if (label && !['历史', '科技', '开发测试'].includes(label)) {
        eyebrow.textContent = `${label} / 统一外壳`
        title.textContent = `${label}也共享同一套几何`
      }
    }
    if (event.target.closest('[data-settings]')) {
      root.querySelectorAll('.demo-nav').forEach((item) => item.classList.remove('is-on'))
      event.target.closest('[data-settings]').classList.add('is-on')
      eyebrow.textContent = 'SETTINGS / 统一外壳'
      title.textContent = '设置放在左下角，不再抢占正文'
    }
  })
  root.addEventListener('keydown', (event) => {
    if (!(event.ctrlKey || event.metaKey)) return
    if (event.key.toLowerCase() === 'b') { event.preventDefault(); toggleLeft() }
    if (event.key.toLowerCase() === 'r' && event.altKey) { event.preventDefault(); toggleRight() }
  })
  syncPills()
})()
</script>
