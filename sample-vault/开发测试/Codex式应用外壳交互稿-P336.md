---
id: 7f3a2c90-6d1e-4b8a-9c52-0e4d6a1b8f36
标题: Codex 式应用外壳交互稿（P336）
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

<div id="p336-shell">
  <style>
    #p336-shell {
      --p336-accent: var(--blue, #2563eb);
      --p336-green: var(--green, #0f8a55);
      --p336-serif: var(--serif, "Newsreader", "Noto Serif SC", "Songti SC", serif);
      --p336-sans: var(--sans, "Sora", "PingFang SC", "Microsoft YaHei", sans-serif);
      --p336-mono: var(--mono, "Cascadia Code", Consolas, monospace);
      box-sizing: border-box;
      width: 100%;
      max-width: 1180px;
      margin: 0 auto;
      padding: 8px 0 64px;
      color: var(--ink, #1b1813);
      font-family: var(--p336-sans);
    }
    #p336-shell *, #p336-shell *::before, #p336-shell *::after { box-sizing: border-box; }
    #p336-shell button {
      margin: 0; padding: 0; border: 0; background: none; color: inherit;
      font: inherit; text-align: inherit; cursor: pointer;
    }
    #p336-shell svg { display: block; flex: none; }
    #p336-shell [hidden] { display: none !important; }
    #p336-shell .p336-ic { width: 16px; height: 16px; }

    #p336-shell .p336-kicker {
      display: flex; align-items: center; gap: 9px;
      color: var(--ink-3, #686055); font: 600 10px/1 var(--p336-mono);
      letter-spacing: .14em; text-transform: uppercase;
    }
    #p336-shell .p336-kicker::before { content: ""; width: 18px; height: 1px; background: currentColor; }
    #p336-shell h1 {
      margin: 14px 0 10px; max-width: 850px;
      font: 500 40px/1.12 var(--p336-serif); letter-spacing: -.035em;
    }
    #p336-shell .p336-lede {
      max-width: 790px; margin: 0; color: var(--ink-2, #514a3f);
      font: 400 15px/1.85 var(--p336-serif);
    }
    #p336-shell .p336-meta { display: flex; flex-wrap: wrap; gap: 7px; margin-top: 16px; }
    #p336-shell .p336-meta span {
      padding: 4px 8px; border: 1px solid var(--line, #e2dccf); border-radius: 999px;
      color: var(--ink-3, #686055); font: 500 9px/1 var(--p336-mono);
      background: color-mix(in srgb, var(--surface, #fffdf8) 72%, transparent);
    }
    #p336-shell .p336-toolbar {
      display: flex; align-items: center; flex-wrap: wrap; gap: 7px;
      margin: 24px 0 12px; padding-bottom: 12px; border-bottom: 1px solid var(--line, #e2dccf);
    }
    #p336-shell .p336-tool {
      display: inline-flex; align-items: center; gap: 6px;
      height: 30px; padding: 0 10px; border: 1px solid var(--line, #e2dccf);
      border-radius: 7px; background: var(--surface, #fffdf8); color: var(--ink-2, #514a3f);
      font-size: 11px; transition: border-color .15s ease, background .15s ease, color .15s ease;
    }
    #p336-shell .p336-tool:hover { border-color: var(--line-2, #c9c0ae); color: var(--ink, #1b1813); }
    #p336-shell .p336-tool[aria-pressed="true"] {
      border-color: color-mix(in srgb, var(--p336-accent) 38%, var(--line, #e2dccf));
      background: color-mix(in srgb, var(--p336-accent) 9%, var(--surface, #fffdf8));
      color: var(--p336-accent);
    }
    #p336-shell .p336-tool kbd {
      font: 500 9px/1 var(--p336-mono); color: var(--ink-3, #686055);
      padding-left: 2px;
    }
    #p336-shell .p336-toolbar-note {
      margin-left: auto; color: var(--ink-3, #686055);
      font: 500 9px/1.55 var(--p336-mono); text-align: right;
    }

    #p336-shell .p336-viewport {
      position: relative; height: 704px; padding: 12px; overflow: hidden;
      border: 1px solid var(--line, #e2dccf); border-radius: 16px;
      background:
        linear-gradient(90deg, color-mix(in srgb, var(--line, #e2dccf) 34%, transparent) 1px, transparent 1px) 0 0 / 24px 24px,
        linear-gradient(color-mix(in srgb, var(--line, #e2dccf) 34%, transparent) 1px, transparent 1px) 0 0 / 24px 24px,
        color-mix(in srgb, var(--paper, #f4f1e8) 62%, var(--surface, #fffdf8));
      box-shadow: 0 18px 50px rgb(0 0 0 / .045);
      transition: height .18s ease;
    }

    #p336-shell .p336-stage {
      --p336-bg: #f2f2ef;
      --p336-chrome: #f9f9f7;
      --p336-side: #fbfbf9;
      --p336-surface: #ffffff;
      --p336-text: #1d1d1b;
      --p336-muted: #6f6f6a;
      --p336-muted-2: #93938d;
      --p336-line: #e7e7e3;
      --p336-line-2: #dcdcd7;
      --p336-hover: #efefec;
      --p336-active: #e8e8e4;
      --p336-chip: #f0f0ed;
      --p336-shadow: 0 2px 6px rgb(0 0 0 / .06), 0 24px 64px rgb(0 0 0 / .12);
      position: absolute; top: 12px; left: 12px;
      display: grid; grid-template-rows: 46px minmax(0, 1fr);
      width: 1320px; height: 680px; overflow: hidden;
      transform-origin: top left;
      border: 1px solid #d8d8d3; border-radius: 12px;
      background: var(--p336-bg); color: var(--p336-text);
      font-family: var(--p336-sans); font-size: 13px; line-height: 1.45;
      box-shadow: var(--p336-shadow);
    }
    #p336-shell .p336-stage.is-dark {
      --p336-bg: #0f0f0e;
      --p336-chrome: #0c0c0c;
      --p336-side: #151514;
      --p336-surface: #1c1c1b;
      --p336-text: #ededeb;
      --p336-muted: #a5a59f;
      --p336-muted-2: #7e7e78;
      --p336-line: #2a2a27;
      --p336-line-2: #383834;
      --p336-hover: #252523;
      --p336-active: #2e2e2b;
      --p336-chip: #242422;
      --p336-shadow: 0 2px 6px rgb(0 0 0 / .3), 0 28px 70px rgb(0 0 0 / .46);
      border-color: #343430;
    }
    #p336-shell .p336-stage.is-narrow { width: 1040px; }

    /* ---------- titlebar ---------- */
    #p336-shell .p336-titlebar {
      position: relative; z-index: 40;
      display: flex; align-items: center; min-width: 0;
      height: 46px; background: var(--p336-chrome);
      border-bottom: 1px solid var(--p336-line);
    }
    #p336-shell .p336-tb-left {
      display: flex; align-items: center; gap: 9px; min-width: 0; flex: 1;
      padding-left: 8px;
    }
    #p336-shell .p336-tb-right {
      display: flex; align-items: center; gap: 2px; height: 100%; padding-right: 4px;
    }
    #p336-shell .p336-icon-btn {
      display: grid; place-items: center; width: 30px; height: 30px;
      border-radius: 7px; color: var(--p336-muted);
      transition: background .13s ease, color .13s ease;
    }
    #p336-shell .p336-icon-btn:hover { background: var(--p336-hover); color: var(--p336-text); }
    #p336-shell .p336-icon-btn.is-on { background: var(--p336-active); color: var(--p336-text); }
    #p336-shell .p336-brand {
      display: inline-flex; align-items: center; gap: 8px; flex: none;
      font-size: 13px; font-weight: 600; letter-spacing: -.01em;
    }
    #p336-shell .p336-brand-mark {
      display: grid; grid-template-columns: 1fr 1fr; gap: 2px;
      width: 20px; height: 20px; padding: 4px; border-radius: 6px;
      background: var(--p336-text); color: var(--p336-surface);
    }
    #p336-shell .p336-brand-mark i { display: block; width: 4px; height: 4px; border-radius: 1px; background: currentColor; }
    #p336-shell .p336-crumbs {
      display: flex; align-items: center; gap: 2px; min-width: 0;
      color: var(--p336-muted); font-size: 11.5px; white-space: nowrap;
    }
    #p336-shell .p336-crumbs button, #p336-shell .p336-crumbs b {
      max-width: 190px; overflow: hidden; text-overflow: ellipsis; font-weight: 500;
    }
    #p336-shell .p336-crumbs button { padding: 3px 4px; border-radius: 4px; color: var(--p336-muted); }
    #p336-shell .p336-crumbs button:hover { background: var(--p336-hover); color: var(--p336-text); }
    #p336-shell .p336-crumbs b { color: var(--p336-text); font-weight: 500; }
    #p336-shell .p336-crumbs .p336-crumb-sep { color: var(--p336-muted-2); font-size: 12px; padding: 0 1px; }
    #p336-shell .p336-window-controls { display: flex; align-items: stretch; align-self: stretch; margin-left: 2px; }
    #p336-shell .p336-window-btn {
      display: grid; place-items: center; width: 46px; height: 45px;
      color: var(--p336-muted); transition: background .12s ease, color .12s ease;
    }
    #p336-shell .p336-window-btn:hover { background: var(--p336-hover); color: var(--p336-text); }
    #p336-shell .p336-window-btn.is-close:hover { background: #e81123; color: #fff; }
    #p336-shell .p336-window-btn .p336-ic { width: 11px; height: 11px; }
    #p336-shell .p336-more-wrap { position: relative; }
    #p336-shell .p336-more-menu {
      position: absolute; top: 36px; right: 0; z-index: 72; width: 232px; padding: 6px;
      border: 1px solid var(--p336-line-2); border-radius: 10px;
      background: var(--p336-surface); box-shadow: 0 16px 44px rgb(0 0 0 / .18);
    }
    #p336-shell .p336-menu-label {
      padding: 7px 8px 5px; color: var(--p336-muted-2);
      font: 600 8.5px/1 var(--p336-mono); letter-spacing: .12em; text-transform: uppercase;
    }
    #p336-shell .p336-menu-item {
      display: flex; align-items: center; gap: 9px; width: 100%; height: 32px;
      padding: 0 8px; border-radius: 6px; color: var(--p336-text); font-size: 12px;
    }
    #p336-shell .p336-menu-item:hover { background: var(--p336-hover); }
    #p336-shell .p336-menu-item kbd { margin-left: auto; color: var(--p336-muted-2); font: 500 9px/1 var(--p336-mono); }
    #p336-shell .p336-menu-sep { height: 1px; margin: 5px 4px; background: var(--p336-line); }

    /* ---------- rail ---------- */
    #p336-shell .p336-body {
      display: grid; grid-template-columns: 52px var(--p336-sidew, 270px) minmax(0, 1fr);
      min-height: 0; position: relative;
      transition: grid-template-columns .24s cubic-bezier(.22, 1, .36, 1);
    }
    #p336-shell .p336-stage.is-left-closed .p336-body { grid-template-columns: 52px 0 minmax(0, 1fr); }
    #p336-shell .p336-rail {
      position: relative; z-index: 35;
      display: flex; flex-direction: column; align-items: center; gap: 3px;
      min-height: 0; padding: 6px 0 7px;
      background: var(--p336-chrome); border-right: 1px solid var(--p336-line);
    }
    #p336-shell .p336-logo {
      display: grid; place-items: center; width: 34px; height: 34px;
      margin-bottom: 2px; border-radius: 9px; background: var(--p336-text); color: var(--p336-surface);
    }
    #p336-shell .p336-logo .p336-mark {
      display: grid; grid-template-columns: 1fr 1fr; gap: 2.5px; width: 17px; height: 17px;
    }
    #p336-shell .p336-logo .p336-mark i { display: block; border-radius: 1.5px; background: currentColor; }
    #p336-shell .p336-logo .p336-mark i:nth-child(2), #p336-shell .p336-logo .p336-mark i:nth-child(3) { opacity: .45; }
    #p336-shell .p336-rail-new {
      display: grid; place-items: center; width: 34px; height: 34px; margin-bottom: 5px;
      border-radius: 9px; color: var(--p336-muted); transition: background .13s ease, color .13s ease;
    }
    #p336-shell .p336-rail-new:hover { background: var(--p336-hover); color: var(--p336-text); }
    #p336-shell .p336-rail-group { display: flex; flex-direction: column; gap: 3px; width: 100%; align-items: center; }
    #p336-shell .p336-rail-item {
      position: relative; display: grid; place-items: center; width: 36px; height: 36px;
      border-radius: 9px; color: var(--p336-muted);
      transition: background .13s ease, color .13s ease;
    }
    #p336-shell .p336-rail-item:hover { background: var(--p336-hover); color: var(--p336-text); }
    #p336-shell .p336-rail-item.is-on { background: var(--p336-active); color: var(--p336-text); }
    #p336-shell .p336-rail-item.is-on::before {
      content: ""; position: absolute; left: -8px; top: 9px; width: 2px; height: 18px;
      border-radius: 2px; background: var(--p336-text);
    }
    #p336-shell .p336-rail-item .p336-ic { width: 18px; height: 18px; }
    #p336-shell .p336-rail-tip {
      position: absolute; left: 44px; top: 50%; z-index: 90;
      display: flex; align-items: center; gap: 8px; padding: 5px 8px;
      border-radius: 6px; background: #202020; color: #fff;
      font-size: 10.5px; white-space: nowrap; pointer-events: none;
      opacity: 0; transform: translate(3px, -50%); transition: opacity .12s ease, transform .12s ease;
      box-shadow: 0 5px 16px rgb(0 0 0 / .24);
    }
    #p336-shell .p336-rail-tip kbd { color: rgb(255 255 255 / .55); font: 500 8.5px/1 var(--p336-mono); }
    #p336-shell .p336-rail-item:hover .p336-rail-tip, #p336-shell .p336-rail-item:focus-visible .p336-rail-tip {
      opacity: 1; transform: translate(0, -50%);
    }
    #p336-shell .p336-rail-fill { flex: 1; min-height: 8px; }
    #p336-shell .p336-rail-sep { width: 24px; height: 1px; margin: 3px 0 6px; background: var(--p336-line); }
    #p336-shell .p336-sync-dot {
      position: absolute; right: 7px; bottom: 7px; width: 6px; height: 6px;
      border-radius: 50%; background: #20a464; border: 1.5px solid var(--p336-chrome);
    }
    #p336-shell .p336-avatar {
      display: grid; place-items: center; width: 27px; height: 27px;
      border-radius: 50%; background: var(--p336-text); color: var(--p336-surface);
      font-size: 11px; font-weight: 600;
    }
    #p336-shell .p336-account-menu {
      position: absolute; left: 8px; bottom: 52px; z-index: 78; width: 282px; padding: 6px;
      border: 1px solid var(--p336-line-2); border-radius: 11px;
      background: var(--p336-surface); box-shadow: 0 18px 52px rgb(0 0 0 / .22);
    }
    #p336-shell .p336-account-head {
      display: flex; align-items: center; gap: 10px; padding: 9px 8px 10px;
    }
    #p336-shell .p336-account-head .p336-avatar { width: 34px; height: 34px; font-size: 13px; }
    #p336-shell .p336-account-copy { display: flex; flex-direction: column; gap: 2px; min-width: 0; }
    #p336-shell .p336-account-copy b { font-size: 12px; font-weight: 600; }
    #p336-shell .p336-account-copy small {
      max-width: 210px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
      color: var(--p336-muted); font: 500 8.5px/1.3 var(--p336-mono);
    }
    #p336-shell .p336-account-foot {
      display: flex; align-items: center; gap: 6px; padding: 9px 8px 5px;
      color: var(--p336-muted-2); font-size: 9.5px;
    }
    #p336-shell .p336-account-foot i { width: 5px; height: 5px; border-radius: 50%; background: #20a464; }

    /* ---------- sidebar ---------- */
    #p336-shell .p336-sidebar {
      position: relative; display: flex; flex-direction: column; min-width: 0;
      overflow: hidden; background: var(--p336-side); border-right: 1px solid var(--p336-line);
      transition: opacity .16s ease;
    }
    #p336-shell .p336-stage.is-left-closed .p336-sidebar {
      opacity: 0; pointer-events: none; border-right-color: transparent;
    }
    #p336-shell .p336-side-head {
      display: flex; align-items: center; gap: 6px; height: 46px; padding: 0 9px 0 13px; flex: none;
    }
    #p336-shell .p336-side-title {
      display: flex; align-items: baseline; gap: 6px; min-width: 0; flex: 1;
      font-size: 12.5px; font-weight: 600; white-space: nowrap;
    }
    #p336-shell .p336-side-title em {
      color: var(--p336-muted-2); font: 500 9px/1 var(--p336-mono); font-style: normal;
    }
    #p336-shell .p336-new-btn {
      display: inline-flex; align-items: center; gap: 4px; height: 26px; padding: 0 8px;
      border: 1px solid var(--p336-line-2); border-radius: 6px;
      background: var(--p336-surface); color: var(--p336-text); font-size: 10.5px;
      transition: background .13s ease, border-color .13s ease;
    }
    #p336-shell .p336-new-btn:hover { background: var(--p336-hover); border-color: var(--p336-muted-2); }
    #p336-shell .p336-new-btn .p336-ic { width: 11px; height: 11px; }
    #p336-shell .p336-side-context {
      display: flex; align-items: center; gap: 5px; height: 25px; padding: 0 13px;
      color: var(--p336-muted); font-size: 10px; white-space: nowrap; flex: none;
    }
    #p336-shell .p336-side-context b { color: var(--p336-text); font-weight: 500; }
    #p336-shell .p336-side-context em { color: var(--p336-muted-2); font-style: normal; }
    #p336-shell .p336-side-context span:last-child { margin-left: auto; color: var(--p336-muted-2); font: 500 8.5px/1 var(--p336-mono); }
    #p336-shell .p336-search {
      display: flex; align-items: center; gap: 7px; height: 30px; margin: 2px 10px 7px;
      padding: 0 8px; flex: none; border: 1px solid var(--p336-line); border-radius: 7px;
      background: var(--p336-chip); color: var(--p336-muted); font-size: 10.5px;
    }
    #p336-shell .p336-search .p336-ic { width: 13px; height: 13px; }
    #p336-shell .p336-search kbd {
      margin-left: auto; padding: 2px 4px; border: 1px solid var(--p336-line-2);
      border-radius: 3px; font: 500 8px/1 var(--p336-mono); color: var(--p336-muted-2);
    }
    #p336-shell .p336-viewbar {
      display: flex; align-items: center; gap: 3px; height: 29px; padding: 0 11px 5px; flex: none;
    }
    #p336-shell .p336-view {
      display: inline-flex; align-items: center; gap: 4px; height: 22px; padding: 0 6px;
      border-radius: 5px; color: var(--p336-muted); font-size: 9.5px;
    }
    #p336-shell .p336-view:hover { background: var(--p336-hover); color: var(--p336-text); }
    #p336-shell .p336-view.is-on { color: var(--p336-text); font-weight: 600; }
    #p336-shell .p336-view .p336-ic { width: 11px; height: 11px; }
    #p336-shell .p336-view-sort {
      display: flex; align-items: center; gap: 3px; margin-left: auto;
      color: var(--p336-muted-2); font-size: 9px;
    }
    #p336-shell .p336-tree {
      flex: 1; min-height: 0; overflow: auto; padding: 0 6px 8px;
      outline: none; scrollbar-width: thin; scrollbar-color: var(--p336-line-2) transparent;
    }
    #p336-shell .p336-tree::-webkit-scrollbar { width: 8px; }
    #p336-shell .p336-tree::-webkit-scrollbar-thumb { background: var(--p336-line-2); border-radius: 8px; border: 2px solid var(--p336-side); }
    #p336-shell .p336-tree-label {
      display: flex; align-items: center; justify-content: space-between;
      height: 25px; padding: 0 7px 0 8px; color: var(--p336-muted-2);
      font: 600 8px/1 var(--p336-mono); letter-spacing: .1em; text-transform: uppercase;
    }
    #p336-shell .p336-row {
      --pad: 8px;
      display: flex; align-items: center; gap: 6px; width: 100%; height: 30px;
      padding: 0 7px 0 var(--pad); border-radius: 6px;
      color: var(--p336-text); font-size: 11px; white-space: nowrap;
      transition: background .1s ease, color .1s ease;
    }
    #p336-shell .p336-row:hover { background: var(--p336-hover); }
    #p336-shell .p336-row.is-on { background: var(--p336-active); }
    #p336-shell .p336-row.is-cut { opacity: .45; }
    #p336-shell .p336-row .p336-ic { width: 13px; height: 13px; color: var(--p336-muted); }
    #p336-shell .p336-row.is-on .p336-ic { color: var(--p336-text); }
    #p336-shell .p336-row-label { min-width: 0; overflow: hidden; text-overflow: ellipsis; }
    #p336-shell .p336-row em {
      margin-left: auto; color: var(--p336-muted-2);
      font: 500 8.5px/1 var(--p336-mono); font-style: normal;
    }
    #p336-shell .p336-row .p336-row-caret { width: 10px; height: 10px; color: var(--p336-muted-2); }
    #p336-shell .p336-row-caret { transition: transform .15s ease; }
    #p336-shell .p336-row.is-collapsed .p336-row-caret { transform: rotate(-90deg); }
    #p336-shell .p336-row-folder .p336-row-label { font-weight: 500; }
    #p336-shell .p336-row input {
      min-width: 0; width: 100%; height: 22px; padding: 0 3px;
      border: 1px solid var(--p336-accent); border-radius: 3px;
      background: var(--p336-surface); color: var(--p336-text);
      font: inherit; outline: none;
    }
    #p336-shell .p336-side-foot {
      display: flex; align-items: center; gap: 6px; height: 30px; flex: none; padding: 0 13px;
      border-top: 1px solid var(--p336-line); color: var(--p336-muted);
      font-size: 9.5px; white-space: nowrap;
    }
    #p336-shell .p336-side-foot i { width: 5px; height: 5px; border-radius: 50%; background: #20a464; }
    #p336-shell .p336-side-foot em { margin-left: auto; color: var(--p336-muted-2); font: 500 8px/1 var(--p336-mono); font-style: normal; }
    #p336-shell .p336-side-resizer {
      position: absolute; z-index: 18; top: 0; right: -2px; width: 5px; height: 100%;
      cursor: col-resize; touch-action: none;
    }
    #p336-shell .p336-side-resizer:hover, #p336-shell .p336-side-resizer.is-dragging {
      background: color-mix(in srgb, var(--p336-accent) 42%, transparent);
    }

    /* ---------- main surface ---------- */
    #p336-shell .p336-main { min-width: 0; min-height: 0; padding: 12px 12px 12px 8px; background: var(--p336-bg); }
    #p336-shell .p336-paper {
      position: relative; display: grid;
      grid-template-columns: minmax(0, 1fr) var(--p336-railw, 370px);
      width: 100%; height: 100%; min-width: 0; overflow: hidden;
      border: 1px solid var(--p336-line-2); border-radius: 10px;
      background: var(--p336-surface);
      box-shadow: 0 1px 2px rgb(0 0 0 / .035);
      transition: grid-template-columns .28s cubic-bezier(.22, 1, .36, 1);
    }
    #p336-shell .p336-paper.is-rail-closed { grid-template-columns: minmax(0, 1fr) 0; }
    #p336-shell .p336-doc {
      min-width: 0; min-height: 0; overflow: auto; padding: 31px 40px 48px;
      scrollbar-width: thin; scrollbar-color: var(--p336-line-2) transparent;
    }
    #p336-shell .p336-doc::-webkit-scrollbar { width: 9px; }
    #p336-shell .p336-doc::-webkit-scrollbar-thumb { background: var(--p336-line-2); border-radius: 8px; border: 2px solid var(--p336-surface); }
    #p336-shell .p336-doc-crumb {
      color: var(--p336-muted-2); font: 500 8.5px/1.4 var(--p336-mono);
      letter-spacing: .04em;
    }
    #p336-shell .p336-doc h1 {
      margin: 13px 0 11px; font: 500 29px/1.15 var(--p336-serif);
      letter-spacing: -.02em; color: var(--p336-text);
    }
    #p336-shell .p336-doc-meta {
      display: flex; align-items: center; flex-wrap: wrap; gap: 7px;
      padding-bottom: 15px; border-bottom: 1px solid var(--p336-line);
      color: var(--p336-muted); font: 500 8.5px/1 var(--p336-mono);
    }
    #p336-shell .p336-doc-meta i {
      padding: 3px 6px; border: 1px solid var(--p336-line); border-radius: 999px;
      font-style: normal;
    }
    #p336-shell .p336-doc h2 {
      margin: 25px 0 10px; font: 500 17px/1.25 var(--p336-serif);
      letter-spacing: -.01em; color: var(--p336-text);
    }
    #p336-shell .p336-doc p {
      margin: 0 0 12px; color: var(--p336-text);
      font: 400 13px/1.9 var(--p336-serif);
    }
    #p336-shell .p336-doc p b { font-weight: 600; }
    #p336-shell .p336-doc code {
      padding: 1px 4px; border-radius: 3px; background: var(--p336-chip);
      color: var(--p336-text); font: 500 10px/1.5 var(--p336-mono);
    }
    #p336-shell .p336-quote {
      margin: 15px 0; padding: 11px 13px; border-left: 2px solid var(--p336-accent);
      border-radius: 0 6px 6px 0; background: color-mix(in srgb, var(--p336-accent) 7%, var(--p336-surface));
      color: var(--p336-muted); font: 400 11.5px/1.8 var(--p336-serif);
    }
    #p336-shell .p336-doc ul { margin: 9px 0 15px; padding-left: 17px; }
    #p336-shell .p336-doc li { margin: 5px 0; color: var(--p336-text); font: 400 12.5px/1.75 var(--p336-serif); }
    #p336-shell .p336-doc li::marker { color: var(--p336-muted-2); }
    #p336-shell .p336-table { width: 100%; margin: 11px 0 4px; border-collapse: collapse; font-size: 10.5px; }
    #p336-shell .p336-table th {
      padding: 6px 7px; border-bottom: 1px solid var(--p336-line-2);
      color: var(--p336-muted); font-weight: 500; text-align: left; white-space: nowrap;
    }
    #p336-shell .p336-table td {
      padding: 6px 7px; border-bottom: 1px solid var(--p336-line);
      color: var(--p336-text); font-family: var(--p336-mono); font-size: 9.5px;
    }
    #p336-shell .p336-table td:first-child { font-family: var(--p336-sans); font-size: 10.5px; }
    #p336-shell .p336-table tr:last-child td { border-bottom: 0; }
    #p336-shell .p336-reopen {
      position: absolute; top: 9px; right: 9px; z-index: 12;
      display: inline-flex; align-items: center; gap: 5px; height: 26px; padding: 0 9px;
      border: 1px solid var(--p336-line-2); border-radius: 7px;
      background: color-mix(in srgb, var(--p336-surface) 90%, transparent);
      color: var(--p336-muted); font-size: 10px; backdrop-filter: blur(8px);
      box-shadow: 0 4px 12px rgb(0 0 0 / .08);
      opacity: 0; pointer-events: none; transform: translateY(-3px);
      transition: opacity .16s ease, transform .16s ease;
    }
    #p336-shell .p336-paper.is-rail-closed .p336-reopen { opacity: 1; pointer-events: auto; transform: none; }
    #p336-shell .p336-reopen:hover { background: var(--p336-hover); color: var(--p336-text); }
    #p336-shell .p336-rail-resizer {
      position: absolute; z-index: 16; top: 0; bottom: 0; right: var(--p336-railw, 370px);
      width: 5px; cursor: col-resize; touch-action: none;
      transition: right .28s cubic-bezier(.22, 1, .36, 1);
    }
    #p336-shell .p336-rail-resizer:hover, #p336-shell .p336-rail-resizer.is-dragging {
      background: color-mix(in srgb, var(--p336-accent) 42%, transparent);
    }
    #p336-shell .p336-paper.is-rail-closed .p336-rail-resizer { display: none; }

    /* ---------- trailing panel ---------- */
    #p336-shell .p336-panel {
      display: flex; flex-direction: column; min-width: 0; min-height: 0;
      border-left: 1px solid var(--p336-line); background: var(--p336-surface);
      opacity: 1; transform: none;
      transition: opacity .18s ease, transform .28s cubic-bezier(.22, 1, .36, 1), border-color .18s ease;
    }
    #p336-shell .p336-paper.is-rail-closed .p336-panel {
      opacity: 0; transform: translateX(14px); pointer-events: none; border-left-color: transparent;
    }
    #p336-shell .p336-rail-top {
      display: flex; align-items: center; gap: 4px; flex: none;
      height: 48px; min-height: 48px; padding: 0 7px 0 8px;
      border-bottom: 1px solid var(--p336-line); background: var(--p336-surface);
    }
    #p336-shell .p336-tabs {
      display: flex; align-items: center; flex: 1; flex-wrap: nowrap; gap: 2px;
      min-width: 0; padding: 0; overflow-x: auto; scrollbar-width: none;
    }
    #p336-shell .p336-tabs::-webkit-scrollbar { display: none; }
    #p336-shell .p336-tab {
      position: relative; display: inline-flex; align-items: center; justify-content: center; gap: 4px;
      flex: none; min-width: 0; height: 28px; padding: 0 6px; border-radius: 7px;
      color: var(--p336-muted); font-size: 10.5px; white-space: nowrap;
    }
    #p336-shell .p336-tab .p336-ic { width: 11px; height: 11px; }
    #p336-shell .p336-tab:hover { background: var(--p336-hover); color: var(--p336-text); }
    #p336-shell .p336-tab.is-on { background: var(--p336-active); color: var(--p336-text); font-weight: 600; }
    #p336-shell .p336-rail-collapse {
      display: grid; place-items: center; width: 28px; height: 28px; flex: none;
      border-radius: 7px; color: var(--p336-muted);
    }
    #p336-shell .p336-rail-collapse:hover { background: var(--p336-hover); color: var(--p336-text); }
    #p336-shell .p336-paper.is-rail-narrow .p336-tab-text { display: none; }
    #p336-shell .p336-paper.is-rail-narrow .p336-tab { gap: 0; }
    #p336-shell .p336-rail-body {
      flex: 1; min-height: 0; overflow: auto; padding: 14px 13px 18px;
      scrollbar-width: thin; scrollbar-color: var(--p336-line-2) transparent;
    }
    #p336-shell .p336-rail-body::-webkit-scrollbar { width: 8px; }
    #p336-shell .p336-rail-body::-webkit-scrollbar-thumb { background: var(--p336-line-2); border-radius: 8px; border: 2px solid var(--p336-surface); }
    #p336-shell .p336-rail-kicker {
      margin-bottom: 9px; color: var(--p336-muted-2);
      font: 600 8px/1 var(--p336-mono); letter-spacing: .12em; text-transform: uppercase;
    }
    #p336-shell .p336-rail-empty {
      padding: 15px 13px; border: 1px dashed var(--p336-line-2); border-radius: 8px;
      color: var(--p336-muted); font: 400 10.5px/1.7 var(--p336-serif);
    }
    #p336-shell .p336-anno {
      margin-bottom: 9px; padding: 10px 11px;
      border: 1px solid var(--p336-line); border-radius: 8px; background: var(--p336-surface);
    }
    #p336-shell .p336-anno:hover { border-color: var(--p336-line-2); }
    #p336-shell .p336-anno b { display: block; margin-bottom: 5px; font: 600 10.5px/1.4 var(--p336-sans); }
    #p336-shell .p336-anno p { margin: 0; color: var(--p336-muted); font: 400 10px/1.65 var(--p336-serif); }
    #p336-shell .p336-anno-foot {
      display: flex; align-items: center; gap: 6px; margin-top: 8px;
      color: var(--p336-muted-2); font: 500 8px/1 var(--p336-mono);
    }
    #p336-shell .p336-anno-foot i { width: 5px; height: 5px; border-radius: 50%; background: var(--p336-accent); }
    #p336-shell .p336-rail-compose {
      display: flex; align-items: center; gap: 7px; margin-top: 12px; padding: 9px 10px;
      border: 1px solid var(--p336-line-2); border-radius: 8px;
      color: var(--p336-muted-2); font-size: 9.5px;
    }
    #p336-shell .p336-rail-compose kbd {
      margin-left: auto; color: var(--p336-muted); font: 500 8px/1 var(--p336-mono);
    }
    #p336-shell .p336-catalog { display: flex; flex-direction: column; gap: 1px; }
    #p336-shell .p336-catalog button {
      display: flex; align-items: center; gap: 7px; height: 28px; padding: 0 6px;
      border-radius: 5px; color: var(--p336-muted); font-size: 10px; text-align: left;
    }
    #p336-shell .p336-catalog button:hover { background: var(--p336-hover); color: var(--p336-text); }
    #p336-shell .p336-catalog em { margin-left: auto; color: var(--p336-muted-2); font: 500 8px/1 var(--p336-mono); font-style: normal; }
    #p336-shell .p336-info-row {
      display: flex; align-items: baseline; gap: 8px; padding: 7px 2px;
      border-bottom: 1px solid var(--p336-line); font-size: 9.5px;
    }
    #p336-shell .p336-info-row span { width: 56px; flex: none; color: var(--p336-muted-2); }
    #p336-shell .p336-info-row b { font-weight: 500; color: var(--p336-text); word-break: break-all; }

    #p336-shell .p336-scrim {
      position: absolute; z-index: 24; inset: 46px 0 0 0;
      background: rgb(20 20 20 / .2); backdrop-filter: blur(1px);
      animation: p336-fade .16s ease-out both;
    }
    #p336-shell .p336-stage.is-narrow .p336-paper { grid-template-columns: minmax(0, 1fr) 0 !important; }
    #p336-shell .p336-stage.is-narrow .p336-panel {
      position: absolute; z-index: 30; top: 9px; right: 9px; bottom: 9px;
      width: var(--p336-railw, 370px); max-width: calc(100% - 24px);
      border: 1px solid var(--p336-line-2); border-radius: 10px;
      box-shadow: -18px 0 46px rgb(0 0 0 / .18);
    }
    #p336-shell .p336-stage.is-narrow .p336-paper.is-rail-closed .p336-panel { display: none; }
    #p336-shell .p336-stage.is-narrow .p336-rail-resizer { display: none; }

    @keyframes p336-fade { from { opacity: 0; } to { opacity: 1; } }

    /* ---------- command palette ---------- */
    #p336-shell .p336-palette {
      position: absolute; z-index: 62; inset: 46px 0 0 0;
      display: flex; align-items: flex-start; justify-content: center;
      padding-top: 76px; background: rgb(18 18 18 / .2); backdrop-filter: blur(2px);
      animation: p336-fade .14s ease-out both;
    }
    #p336-shell .p336-palette-box {
      width: 520px; max-width: calc(100% - 48px); overflow: hidden;
      border: 1px solid var(--p336-line-2); border-radius: 12px;
      background: var(--p336-surface); box-shadow: 0 26px 80px rgb(0 0 0 / .32);
    }
    #p336-shell .p336-palette-input {
      display: flex; align-items: center; gap: 9px; height: 47px; padding: 0 13px;
      border-bottom: 1px solid var(--p336-line);
    }
    #p336-shell .p336-palette-input .p336-ic { width: 16px; height: 16px; color: var(--p336-muted); }
    #p336-shell .p336-palette-input input {
      flex: 1; min-width: 0; height: 100%; border: 0; outline: 0;
      background: transparent; color: var(--p336-text);
      font: 400 13px/1 var(--p336-sans);
    }
    #p336-shell .p336-palette-input input::placeholder { color: var(--p336-muted-2); }
    #p336-shell .p336-palette-input kbd {
      padding: 3px 5px; border: 1px solid var(--p336-line-2); border-radius: 4px;
      color: var(--p336-muted-2); font: 500 8px/1 var(--p336-mono);
    }
    #p336-shell .p336-palette-list { max-height: 326px; overflow: auto; padding: 5px; }
    #p336-shell .p336-palette-section {
      padding: 7px 8px 5px; color: var(--p336-muted-2);
      font: 600 8px/1 var(--p336-mono); letter-spacing: .12em; text-transform: uppercase;
    }
    #p336-shell .p336-palette-row {
      display: flex; align-items: center; gap: 9px; width: 100%; height: 42px;
      padding: 0 8px; border-radius: 7px; color: var(--p336-text); text-align: left;
    }
    #p336-shell .p336-palette-row:hover { background: var(--p336-hover); }
    #p336-shell .p336-palette-row.is-on { background: var(--p336-active); }
    #p336-shell .p336-palette-icon {
      display: grid; place-items: center; width: 26px; height: 26px; flex: none;
      border: 1px solid var(--p336-line); border-radius: 6px; color: var(--p336-muted);
      background: var(--p336-surface);
    }
    #p336-shell .p336-palette-icon .p336-ic { width: 13px; height: 13px; }
    #p336-shell .p336-palette-copy { display: flex; flex-direction: column; gap: 2px; min-width: 0; }
    #p336-shell .p336-palette-copy b { font-size: 11.5px; font-weight: 500; }
    #p336-shell .p336-palette-copy small {
      color: var(--p336-muted-2); font-size: 9px; white-space: nowrap;
      overflow: hidden; text-overflow: ellipsis;
    }
    #p336-shell .p336-palette-row kbd {
      margin-left: auto; color: var(--p336-muted-2); font: 500 8.5px/1 var(--p336-mono); white-space: nowrap;
    }
    #p336-shell .p336-palette-row .p336-enter { color: var(--p336-muted-2); }
    #p336-shell .p336-palette-empty { padding: 24px 12px; text-align: center; color: var(--p336-muted-2); font-size: 10px; }
    #p336-shell .p336-palette-foot {
      display: flex; align-items: center; gap: 10px; height: 30px; padding: 0 12px;
      border-top: 1px solid var(--p336-line); color: var(--p336-muted-2);
      font: 500 8px/1 var(--p336-mono);
    }
    #p336-shell .p336-palette-foot span:last-child { margin-left: auto; }

    /* ---------- context menu / toast ---------- */
    #p336-shell .p336-ctx {
      position: absolute; z-index: 76; width: 214px; padding: 5px;
      border: 1px solid var(--p336-line-2); border-radius: 9px;
      background: var(--p336-surface); box-shadow: 0 16px 44px rgb(0 0 0 / .22);
    }
    #p336-shell .p336-ctx-item {
      display: flex; align-items: center; gap: 8px; width: 100%; height: 29px;
      padding: 0 8px; border-radius: 5px; color: var(--p336-text); font-size: 10.5px;
    }
    #p336-shell .p336-ctx-item:hover { background: var(--p336-hover); }
    #p336-shell .p336-ctx-item.is-danger { color: #d33b32; }
    #p336-shell .p336-ctx-item.is-danger:hover { background: color-mix(in srgb, #d33b32 9%, var(--p336-surface)); }
    #p336-shell .p336-ctx-item kbd { margin-left: auto; color: var(--p336-muted-2); font: 500 8px/1 var(--p336-mono); }
    #p336-shell .p336-ctx-item[disabled] { opacity: .38; pointer-events: none; }
    #p336-shell .p336-ctx-sep { height: 1px; margin: 4px 4px; background: var(--p336-line); }
    #p336-shell .p336-toast {
      position: absolute; z-index: 82; left: 50%; bottom: 18px; transform: translateX(-50%);
      display: flex; align-items: center; gap: 14px; padding: 8px 9px 8px 13px;
      border-radius: 8px; background: #1e1e1c; color: #f6f6f2;
      box-shadow: 0 12px 34px rgb(0 0 0 / .28); font-size: 10.5px; white-space: nowrap;
      animation: p336-toast-in .18s ease-out both;
    }
    #p336-shell .p336-toast button {
      height: 24px; padding: 0 8px; border-radius: 5px;
      background: rgb(255 255 255 / .12); color: #fff; font-size: 9.5px;
    }
    #p336-shell .p336-toast button:hover { background: rgb(255 255 255 / .2); }
    @keyframes p336-toast-in { from { opacity: 0; transform: translate(-50%, 8px); } to { opacity: 1; transform: translate(-50%, 0); } }

    /* ---------- notes below the demo ---------- */
    #p336-shell .p336-contract {
      display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 10px;
      margin-top: 16px;
    }
    #p336-shell .p336-contract article {
      padding: 14px 14px 13px; border: 1px solid var(--line, #e2dccf); border-radius: 10px;
      background: color-mix(in srgb, var(--surface, #fffdf8) 72%, transparent);
    }
    #p336-shell .p336-contract small {
      color: var(--ink-3, #686055); font: 600 8px/1 var(--p336-mono);
      letter-spacing: .1em; text-transform: uppercase;
    }
    #p336-shell .p336-contract b { display: block; margin: 7px 0 5px; font-size: 12px; }
    #p336-shell .p336-contract p {
      margin: 0; color: var(--ink-2, #514a3f); font: 400 10.5px/1.65 var(--p336-serif);
    }
    #p336-shell .p336-footer {
      display: flex; justify-content: space-between; gap: 16px;
      margin-top: 14px; padding-top: 11px; border-top: 1px solid var(--line, #e2dccf);
      color: var(--ink-3, #686055); font: 500 8.5px/1.5 var(--p336-mono);
    }

    @media (max-width: 860px) {
      #p336-shell h1 { font-size: 31px; }
      #p336-shell .p336-contract { grid-template-columns: 1fr 1fr; }
      #p336-shell .p336-toolbar-note { width: 100%; margin-left: 0; text-align: left; }
    }
    @media (max-width: 520px) {
      #p336-shell .p336-contract { grid-template-columns: 1fr; }
      #p336-shell .p336-footer { flex-direction: column; gap: 5px; }
    }
    @media (prefers-reduced-motion: reduce) {
      #p336-shell *, #p336-shell *::before, #p336-shell *::after {
        animation-duration: .01ms !important; transition-duration: .01ms !important;
      }
    }
    #p336-shell .p336-sr { position: absolute; width: 1px; height: 1px; overflow: hidden; clip: rect(0 0 0 0); }
  </style>

  <svg width="0" height="0" style="position:absolute;overflow:hidden" aria-hidden="true">
    <defs>
      <symbol id="p336-i-chevron" viewBox="0 0 20 20"><path d="m7 4 5 6-5 6" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/></symbol>
      <symbol id="p336-i-folder" viewBox="0 0 20 20"><path d="M3.2 6.4a1.8 1.8 0 0 1 1.8-1.8h3.1l1.6 2h5.3a1.8 1.8 0 0 1 1.8 1.8v5.4a1.8 1.8 0 0 1-1.8 1.8H5a1.8 1.8 0 0 1-1.8-1.8z" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"/></symbol>
      <symbol id="p336-i-file" viewBox="0 0 20 20"><path d="M5 3.4h6l4 4v9.2H5z" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linejoin="round"/><path d="M11 3.4v4h4" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linejoin="round"/></symbol>
      <symbol id="p336-i-search" viewBox="0 0 20 20"><circle cx="8.7" cy="8.7" r="5.1" fill="none" stroke="currentColor" stroke-width="1.6"/><path d="m12.5 12.5 3.5 3.5" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"/></symbol>
      <symbol id="p336-i-plus" viewBox="0 0 20 20"><path d="M10 4.4v11.2M4.4 10h11.2" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"/></symbol>
      <symbol id="p336-i-note" viewBox="0 0 20 20"><rect x="4" y="3" width="12" height="14" rx="2" fill="none" stroke="currentColor" stroke-width="1.5"/><path d="M7 7h6M7 10h6M7 13h4" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round"/></symbol>
      <symbol id="p336-i-graph" viewBox="0 0 20 20"><circle cx="5" cy="10" r="2" fill="none" stroke="currentColor" stroke-width="1.4"/><circle cx="14.5" cy="5.2" r="1.8" fill="none" stroke="currentColor" stroke-width="1.4"/><circle cx="14.5" cy="14.8" r="1.8" fill="none" stroke="currentColor" stroke-width="1.4"/><path d="m6.8 9 6-3.2M6.8 11l6 3.2" fill="none" stroke="currentColor" stroke-width="1.3"/></symbol>
      <symbol id="p336-i-tags" viewBox="0 0 20 20"><path d="M3.6 9.1V4.4h4.7l7.8 7.8-4.7 4.7z" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linejoin="round"/><circle cx="6.3" cy="7" r=".9" fill="currentColor"/></symbol>
      <symbol id="p336-i-landmark" viewBox="0 0 20 20"><path d="M3.5 8h13M5 8v7M8 8v7M12 8v7M15 8v7M3 17h14M10 3 3.5 8h13z" fill="none" stroke="currentColor" stroke-width="1.35" stroke-linejoin="round"/></symbol>
      <symbol id="p336-i-clapper" viewBox="0 0 20 20"><rect x="3.5" y="6.5" width="13" height="9.5" rx="1.5" fill="none" stroke="currentColor" stroke-width="1.4"/><path d="m3.5 6.5 1-3 13 1.5-1 1.5zM8 4.2 7 6.4M12 4.6 11 6.8" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linejoin="round"/></symbol>
      <symbol id="p336-i-puzzle" viewBox="0 0 20 20"><path d="M8 4.2a2 2 0 1 1 4 0V5h1.7a1.8 1.8 0 0 1 1.8 1.8V10h-.7a2 2 0 1 0 0 4h.7v1.2a1.8 1.8 0 0 1-1.8 1.8H10v-1.2a2 2 0 1 0-4 0V17H4.5a1.8 1.8 0 0 1-1.8-1.8v-3.7h1.2a2 2 0 1 0 0-4H2.7V6.8A1.8 1.8 0 0 1 4.5 5H8z" fill="none" stroke="currentColor" stroke-width="1.35" stroke-linejoin="round"/></symbol>
      <symbol id="p336-i-sticky" viewBox="0 0 20 20"><path d="M4 4.5h12v7l-4 4H4z" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linejoin="round"/><path d="M12 15.5v-4h4" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linejoin="round"/></symbol>
      <symbol id="p336-i-cloud" viewBox="0 0 20 20"><path d="M6.4 15.5a3.4 3.4 0 0 1-.3-6.8 4.5 4.5 0 0 1 8.7-.6 3.2 3.2 0 0 1 .2 6.4z" fill="none" stroke="currentColor" stroke-width="1.45" stroke-linejoin="round"/></symbol>
      <symbol id="p336-i-settings" viewBox="0 0 20 20"><circle cx="10" cy="10" r="2.7" fill="none" stroke="currentColor" stroke-width="1.4"/><path d="M10 2.8v1.5M10 15.7v1.5M2.8 10h1.5M15.7 10h1.5M4.9 4.9l1 1M14.1 14.1l1 1M15.1 4.9l-1 1M5.9 14.1l-1 1" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linecap="round"/></symbol>
      <symbol id="p336-i-panel-left" viewBox="0 0 20 20"><rect x="3" y="4" width="14" height="12" rx="2" fill="none" stroke="currentColor" stroke-width="1.4"/><path d="M8 4v12" fill="none" stroke="currentColor" stroke-width="1.3"/></symbol>
      <symbol id="p336-i-panel-right" viewBox="0 0 20 20"><rect x="3" y="4" width="14" height="12" rx="2" fill="none" stroke="currentColor" stroke-width="1.4"/><path d="M12 4v12" fill="none" stroke="currentColor" stroke-width="1.3"/></symbol>
      <symbol id="p336-i-more" viewBox="0 0 20 20"><circle cx="4.5" cy="10" r="1.1" fill="currentColor"/><circle cx="10" cy="10" r="1.1" fill="currentColor"/><circle cx="15.5" cy="10" r="1.1" fill="currentColor"/></symbol>
      <symbol id="p336-i-min" viewBox="0 0 20 20"><path d="M4 10h12" fill="none" stroke="currentColor" stroke-width="1.3"/></symbol>
      <symbol id="p336-i-max" viewBox="0 0 20 20"><rect x="4.5" y="4.5" width="11" height="11" rx=".8" fill="none" stroke="currentColor" stroke-width="1.2"/></symbol>
      <symbol id="p336-i-close" viewBox="0 0 20 20"><path d="m5 5 10 10M15 5 5 15" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linecap="round"/></symbol>
      <symbol id="p336-i-edit" viewBox="0 0 20 20"><path d="m4 16 1-4 8.5-8.5 3 3L8 15z" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linejoin="round"/><path d="m12 5 3 3" fill="none" stroke="currentColor" stroke-width="1.3"/></symbol>
      <symbol id="p336-i-copy" viewBox="0 0 20 20"><rect x="7" y="7" width="9" height="9" rx="1.5" fill="none" stroke="currentColor" stroke-width="1.4"/><path d="M6 13H4.5A1.5 1.5 0 0 1 3 11.5v-7A1.5 1.5 0 0 1 4.5 3h7A1.5 1.5 0 0 1 13 4.5V6" fill="none" stroke="currentColor" stroke-width="1.4"/></symbol>
      <symbol id="p336-i-trash" viewBox="0 0 20 20"><path d="M4 6h12M8 6V4h4v2M6 6l.7 10h6.6L14 6M8.5 9v4M11.5 9v4" fill="none" stroke="currentColor" stroke-width="1.35" stroke-linecap="round"/></symbol>
      <symbol id="p336-i-external" viewBox="0 0 20 20"><path d="M11 4h5v5M16 4l-7 7" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round"/><path d="M14 11v4.5H5.5V7H10" fill="none" stroke="currentColor" stroke-width="1.35" stroke-linecap="round" stroke-linejoin="round"/></symbol>
      <symbol id="p336-i-bookmark" viewBox="0 0 20 20"><path d="M6 3.5h8v13l-4-3-4 3z" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linejoin="round"/></symbol>
      <symbol id="p336-i-move" viewBox="0 0 20 20"><path d="M10 3v14M3 10h14M7 6l3-3 3 3M7 14l3 3 3-3M6 7 3 10l3 3M14 7l3 3-3 3" fill="none" stroke="currentColor" stroke-width="1.25" stroke-linecap="round" stroke-linejoin="round"/></symbol>
      <symbol id="p336-i-link" viewBox="0 0 20 20"><path d="M8 12.5 12 8.5M7 9.5 5.5 11a2.5 2.5 0 0 0 3.5 3.5L10.5 13M13 10.5 14.5 9a2.5 2.5 0 0 0-3.5-3.5L9.5 7" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round"/></symbol>
      <symbol id="p336-i-moon" viewBox="0 0 20 20"><path d="M15.5 12.4A6 6 0 0 1 7.6 4.5 6.5 6.5 0 1 0 15.5 12.4z" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"/></symbol>
      <symbol id="p336-i-sun" viewBox="0 0 20 20"><circle cx="10" cy="10" r="3.2" fill="none" stroke="currentColor" stroke-width="1.4"/><path d="M10 2.5v1.7M10 15.8v1.7M2.5 10h1.7M15.8 10h1.7M4.7 4.7l1.2 1.2M14.1 14.1l1.2 1.2M15.3 4.7l-1.2 1.2M5.9 14.1l-1.2 1.2" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linecap="round"/></symbol>
      <symbol id="p336-i-info" viewBox="0 0 20 20"><circle cx="10" cy="10" r="6.5" fill="none" stroke="currentColor" stroke-width="1.4"/><path d="M10 9v4M10 6.6v.2" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"/></symbol>
      <symbol id="p336-i-list" viewBox="0 0 20 20"><path d="M4 5h12M4 10h12M4 15h8" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round"/></symbol>
      <symbol id="p336-i-quote" viewBox="0 0 20 20"><path d="M4.5 5.5h11v9h-11z" fill="none" stroke="currentColor" stroke-width="1.4"/><path d="M7.5 8h5M7.5 11h5" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linecap="round"/></symbol>
      <symbol id="p336-i-return" viewBox="0 0 20 20"><path d="M14.5 6v4.5H6" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/><path d="m8.5 8.5-2.5 2 2.5 2" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/></symbol>
    </defs>
  </svg>

  <header class="p336-intro">
    <div class="p336-kicker">P336 · AppShell / Interaction</div>
    <h1>不是换皮，是把窗口当成一个产品</h1>
    <p class="p336-lede">这一稿按 Codex 桌面端的几何重排：46px 自绘标题栏、52px 一级导航轨、270px 文件侧栏、370px 右侧页边。下面不是静态截图，左栏、页边、命令面板、文件树右键菜单、重命名、复制/剪切/删除撤销都能真实操作。</p>
    <div class="p336-meta">
      <span>46 PX TITLEBAR</span><span>52 PX RAIL</span><span>270 PX LIBRARY</span>
      <span>370 PX MARGIN</span><span>1040 PX OVERLAY</span><span>CTRL K</span>
    </div>
  </header>

  <div class="p336-toolbar" role="toolbar" aria-label="交互稿控制">
    <button class="p336-tool" type="button" data-p336-action="left" aria-pressed="true"><svg class="p336-ic"><use href="#p336-i-panel-left"/></svg>左栏 <kbd>Ctrl B</kbd></button>
    <button class="p336-tool" type="button" data-p336-action="right" aria-pressed="true"><svg class="p336-ic"><use href="#p336-i-panel-right"/></svg>页边 <kbd>Ctrl Alt R</kbd></button>
    <button class="p336-tool" type="button" data-p336-action="palette"><svg class="p336-ic"><use href="#p336-i-search"/></svg>命令面板 <kbd>Ctrl K</kbd></button>
    <button class="p336-tool" type="button" data-p336-action="narrow" aria-pressed="false">1040 窄屏</button>
    <button class="p336-tool" type="button" data-p336-action="theme"><svg class="p336-ic"><use href="#p336-i-moon"/></svg>深色</button>
    <button class="p336-tool" type="button" data-p336-action="reset">重置</button>
    <span class="p336-toolbar-note">拖动分隔线改宽 · 右键文件树<br>F2 重命名 · Del 删除 · Esc 关闭浮层</span>
  </div>

  <div class="p336-viewport" id="p336-viewport">
    <div class="p336-stage" id="p336-stage" style="--p336-sidew:270px;--p336-railw:370px">
      <header class="p336-titlebar">
        <div class="p336-tb-left">
          <button class="p336-icon-btn" type="button" data-p336-action="left" title="收起侧栏 (Ctrl+B)" aria-label="收起侧栏"><svg class="p336-ic"><use href="#p336-i-panel-left"/></svg></button>
          <span class="p336-brand"><span class="p336-brand-mark"><i></i><i></i><i></i><i></i></span>页边</span>
          <nav class="p336-crumbs" aria-label="当前位置">
            <button type="button" data-p336-crumb="root">笔记库</button>
            <span class="p336-crumb-sep">›</span>
            <button type="button" data-p336-crumb="dev">开发测试</button>
            <span class="p336-crumb-sep">›</span>
            <b>AI 成稿视频转写复跑（P314）</b>
          </nav>
        </div>
        <div class="p336-tb-right">
          <button class="p336-icon-btn" type="button" data-p336-action="palette" title="搜索与命令 (Ctrl+K)" aria-label="搜索与命令"><svg class="p336-ic"><use href="#p336-i-search"/></svg></button>
          <button class="p336-icon-btn is-on" type="button" data-p336-action="right" title="收起页边 (Ctrl+Alt+R)" aria-label="收起页边"><svg class="p336-ic"><use href="#p336-i-panel-right"/></svg></button>
          <div class="p336-more-wrap">
            <button class="p336-icon-btn" type="button" data-p336-action="more" title="更多操作" aria-label="更多操作" aria-expanded="false"><svg class="p336-ic"><use href="#p336-i-more"/></svg></button>
            <div class="p336-more-menu" data-p336-more hidden role="menu" aria-label="更多操作">
              <div class="p336-menu-label">工作区</div>
              <button class="p336-menu-item" type="button" role="menuitem" data-p336-action="palette"><svg class="p336-ic"><use href="#p336-i-search"/></svg><span>命令面板</span><kbd>Ctrl K</kbd></button>
              <button class="p336-menu-item" type="button" role="menuitem" data-p336-action="new-note"><svg class="p336-ic"><use href="#p336-i-plus"/></svg><span>新建笔记</span><kbd>Ctrl N</kbd></button>
              <button class="p336-menu-item" type="button" role="menuitem" data-p336-action="new-folder"><svg class="p336-ic"><use href="#p336-i-folder"/></svg><span>新建文件夹</span></button>
              <div class="p336-menu-sep"></div>
              <div class="p336-menu-label">界面</div>
              <button class="p336-menu-item" type="button" role="menuitem" data-p336-action="right"><svg class="p336-ic"><use href="#p336-i-panel-right"/></svg><span>收起/展开页边</span><kbd>Ctrl Alt R</kbd></button>
              <button class="p336-menu-item" type="button" role="menuitem" data-p336-action="theme"><svg class="p336-ic"><use href="#p336-i-moon"/></svg><span>切换深浅色</span></button>
              <button class="p336-menu-item" type="button" role="menuitem" data-p336-action="settings"><svg class="p336-ic"><use href="#p336-i-settings"/></svg><span>设置</span><kbd>Ctrl ,</kbd></button>
            </div>
          </div>
          <div class="p336-window-controls">
            <button class="p336-window-btn" type="button" data-p336-action="minimize" title="最小化" aria-label="最小化窗口"><svg class="p336-ic"><use href="#p336-i-min"/></svg></button>
            <button class="p336-window-btn" type="button" data-p336-action="maximize" title="最大化" aria-label="最大化窗口"><svg class="p336-ic"><use href="#p336-i-max"/></svg></button>
            <button class="p336-window-btn is-close" type="button" data-p336-action="close" title="关闭" aria-label="关闭窗口"><svg class="p336-ic"><use href="#p336-i-close"/></svg></button>
          </div>
        </div>
      </header>

      <div class="p336-body">
        <nav class="p336-rail" aria-label="一级导航">
          <button class="p336-logo" type="button" data-p336-action="palette" title="命令面板" aria-label="命令面板"><span class="p336-mark"><i></i><i></i><i></i><i></i></span></button>
          <button class="p336-rail-new" type="button" data-p336-action="new-note" title="新建笔记 (Ctrl+N)" aria-label="新建笔记"><svg class="p336-ic"><use href="#p336-i-plus"/></svg></button>
          <div class="p336-rail-group">
            <button class="p336-rail-item is-on" type="button" data-p336-nav="note" title="笔记" aria-label="笔记" aria-current="page"><svg class="p336-ic"><use href="#p336-i-note"/></svg><span class="p336-rail-tip">笔记 <kbd>Ctrl 1</kbd></span></button>
            <button class="p336-rail-item" type="button" data-p336-nav="graph" title="图谱" aria-label="图谱"><svg class="p336-ic"><use href="#p336-i-graph"/></svg><span class="p336-rail-tip">图谱 <kbd>Ctrl 2</kbd></span></button>
            <button class="p336-rail-item" type="button" data-p336-nav="tags" title="标签" aria-label="标签"><svg class="p336-ic"><use href="#p336-i-tags"/></svg><span class="p336-rail-tip">标签 <kbd>Ctrl 3</kbd></span></button>
            <button class="p336-rail-item" type="button" data-p336-nav="sources" title="史料" aria-label="史料"><svg class="p336-ic"><use href="#p336-i-landmark"/></svg><span class="p336-rail-tip">史料 <kbd>Ctrl 4</kbd></span></button>
            <button class="p336-rail-item" type="button" data-p336-nav="studio" title="制作" aria-label="制作"><svg class="p336-ic"><use href="#p336-i-clapper"/></svg><span class="p336-rail-tip">制作 <kbd>Ctrl 5</kbd></span></button>
            <button class="p336-rail-item" type="button" data-p336-nav="plugins" title="插件" aria-label="插件"><svg class="p336-ic"><use href="#p336-i-puzzle"/></svg><span class="p336-rail-tip">插件 <kbd>Ctrl 6</kbd></span></button>
          </div>
          <div class="p336-rail-fill"></div>
          <div class="p336-rail-sep"></div>
          <button class="p336-rail-item" type="button" data-p336-action="whiteboard" title="白板" aria-label="白板"><svg class="p336-ic"><use href="#p336-i-sticky"/></svg><span class="p336-rail-tip">白板 <kbd>Ctrl Alt B</kbd></span></button>
          <button class="p336-rail-item" type="button" data-p336-action="sync" title="同步正常" aria-label="同步正常"><svg class="p336-ic"><use href="#p336-i-cloud"/></svg><span class="p336-sync-dot" aria-hidden="true"></span><span class="p336-rail-tip">同步正常</span></button>
          <button class="p336-rail-item" type="button" data-p336-action="settings" title="设置 (Ctrl+,)" aria-label="设置"><svg class="p336-ic"><use href="#p336-i-settings"/></svg><span class="p336-rail-tip">设置 <kbd>Ctrl ,</kbd></span></button>
          <button class="p336-rail-item" type="button" data-p336-action="account" title="账户与笔记库" aria-label="账户与笔记库" aria-haspopup="menu" aria-expanded="false"><span class="p336-avatar">s</span><span class="p336-rail-tip">sample-vault</span></button>
          <div class="p336-account-menu" data-p336-account hidden role="menu" aria-label="账户与笔记库">
            <div class="p336-account-head">
              <span class="p336-avatar">s</span>
              <span class="p336-account-copy"><b>sample-vault</b><small>D:\Develop\yebian\sample-vault</small></span>
            </div>
            <div class="p336-menu-label">笔记库</div>
            <button class="p336-menu-item" type="button" role="menuitem" data-p336-action="vault"><svg class="p336-ic"><use href="#p336-i-folder"/></svg><span>切换笔记库</span></button>
            <button class="p336-menu-item" type="button" role="menuitem" data-p336-action="reindex"><svg class="p336-ic"><use href="#p336-i-search"/></svg><span>重建索引</span><kbd>FTS</kbd></button>
            <div class="p336-menu-sep"></div>
            <div class="p336-menu-label">工作区</div>
            <button class="p336-menu-item" type="button" role="menuitem" data-p336-action="palette"><svg class="p336-ic"><use href="#p336-i-search"/></svg><span>命令面板</span><kbd>Ctrl K</kbd></button>
            <button class="p336-menu-item" type="button" role="menuitem" data-p336-action="whiteboard"><svg class="p336-ic"><use href="#p336-i-sticky"/></svg><span>打开白板</span><kbd>Ctrl Alt B</kbd></button>
            <button class="p336-menu-item" type="button" role="menuitem" data-p336-action="theme"><svg class="p336-ic"><use href="#p336-i-moon"/></svg><span>切换深浅色</span><kbd>当前浅色</kbd></button>
            <div class="p336-menu-sep"></div>
            <button class="p336-menu-item" type="button" role="menuitem" data-p336-action="settings"><svg class="p336-ic"><use href="#p336-i-settings"/></svg><span>设置</span><kbd>Ctrl ,</kbd></button>
            <div class="p336-account-foot"><i></i>本地文件夹 · 索引与标注存在 SQLite</div>
          </div>
        </nav>

        <aside class="p336-sidebar" aria-label="文件侧栏">
          <div class="p336-side-head">
            <span class="p336-side-title">笔记库 <em data-p336-count>189</em></span>
            <button class="p336-new-btn" type="button" data-p336-action="new-note"><svg class="p336-ic"><use href="#p336-i-plus"/></svg>新建</button>
            <button class="p336-icon-btn" type="button" data-p336-action="sidebar-more" title="侧栏更多" aria-label="侧栏更多"><svg class="p336-ic"><use href="#p336-i-more"/></svg></button>
          </div>
          <div class="p336-side-context"><span>笔记库</span><em>›</em><b>开发测试</b><span>37 篇</span></div>
          <button class="p336-search" type="button" data-p336-action="palette"><svg class="p336-ic"><use href="#p336-i-search"/></svg><span>搜索标题、路径或正文…</span><kbd>Ctrl K</kbd></button>
          <div class="p336-viewbar">
            <button class="p336-view is-on" type="button"><svg class="p336-ic"><use href="#p336-i-file"/></svg>文件</button>
            <button class="p336-view" type="button"><svg class="p336-ic"><use href="#p336-i-tags"/></svg>UP 主</button>
            <button class="p336-view" type="button"><svg class="p336-ic"><use href="#p336-i-list"/></svg>时间</button>
            <span class="p336-view-sort">最近修改⌄</span>
          </div>
          <div class="p336-tree" data-p336-tree tabindex="0" role="tree" aria-label="文件树">
            <div class="p336-tree-label"><span>全部文件</span><span data-p336-count>189</span></div>
            <button class="p336-row p336-row-folder" type="button" role="treeitem" data-kind="folder" data-folder="f-dev" data-id="f-dev" data-label="开发测试" style="--pad:7px"><svg class="p336-row-caret"><use href="#p336-i-chevron"/></svg><svg class="p336-ic"><use href="#p336-i-folder"/></svg><span class="p336-row-label">开发测试</span><em>37</em></button>
            <button class="p336-row is-on" type="button" role="treeitem" aria-selected="true" data-kind="note" data-parent="f-dev" data-id="n-314" data-label="AI 成稿视频转写复跑（P314）" style="--pad:25px"><svg class="p336-ic"><use href="#p336-i-file"/></svg><span class="p336-row-label">AI 成稿视频转写复跑（P314）</span></button>
            <button class="p336-row" type="button" role="treeitem" data-kind="note" data-parent="f-dev" data-id="n-335" data-label="Codex 式应用外壳重做（P335）" style="--pad:25px"><svg class="p336-ic"><use href="#p336-i-file"/></svg><span class="p336-row-label">Codex 式应用外壳重做（P335）</span></button>
            <button class="p336-row" type="button" role="treeitem" data-kind="note" data-parent="f-dev" data-id="n-336" data-label="Codex 式应用外壳交互稿（P336）" style="--pad:25px"><svg class="p336-ic"><use href="#p336-i-file"/></svg><span class="p336-row-label">Codex 式应用外壳交互稿（P336）</span></button>
            <button class="p336-row" type="button" role="treeitem" data-kind="note" data-parent="f-dev" data-id="n-313e" data-label="引擎分区切换同轴（P313e）" style="--pad:25px"><svg class="p336-ic"><use href="#p336-i-file"/></svg><span class="p336-row-label">引擎分区切换同轴（P313e）</span></button>
            <button class="p336-row" type="button" role="treeitem" data-kind="note" data-parent="f-dev" data-id="n-313c" data-label="引擎页固定槽位（P313c）" style="--pad:25px"><svg class="p336-ic"><use href="#p336-i-file"/></svg><span class="p336-row-label">引擎页固定槽位（P313c）</span></button>
            <button class="p336-row" type="button" role="treeitem" data-kind="note" data-parent="f-dev" data-id="n-313d" data-label="引擎稳定层距（P313d）" style="--pad:25px"><svg class="p336-ic"><use href="#p336-i-file"/></svg><span class="p336-row-label">引擎稳定层距（P313d）</span></button>
            <button class="p336-row" type="button" role="treeitem" data-kind="note" data-parent="f-dev" data-id="n-313b" data-label="引擎页统一基线（P313b）" style="--pad:25px"><svg class="p336-ic"><use href="#p336-i-file"/></svg><span class="p336-row-label">引擎页统一基线（P313b）</span></button>
            <button class="p336-row p336-row-folder" type="button" role="treeitem" data-kind="folder" data-folder="f-history" data-id="f-history" data-label="历史" style="--pad:7px"><svg class="p336-row-caret"><use href="#p336-i-chevron"/></svg><svg class="p336-ic"><use href="#p336-i-folder"/></svg><span class="p336-row-label">历史</span><em>62</em></button>
            <button class="p336-row p336-row-folder" type="button" role="treeitem" data-kind="folder" data-folder="f-tech" data-id="f-tech" data-label="科技" style="--pad:7px"><svg class="p336-row-caret"><use href="#p336-i-chevron"/></svg><svg class="p336-ic"><use href="#p336-i-folder"/></svg><span class="p336-row-label">科技</span><em>37</em></button>
            <button class="p336-row p336-row-folder" type="button" role="treeitem" data-kind="folder" data-folder="f-arch" data-id="f-arch" data-label="架构" style="--pad:7px"><svg class="p336-row-caret"><use href="#p336-i-chevron"/></svg><svg class="p336-ic"><use href="#p336-i-folder"/></svg><span class="p336-row-label">架构</span><em>8</em></button>
            <button class="p336-row" type="button" role="treeitem" data-kind="note" data-id="n-1" data-label="文档侧栏交互重做（2026-12-03）" style="--pad:25px"><svg class="p336-ic"><use href="#p336-i-file"/></svg><span class="p336-row-label">文档侧栏交互重做（2026-12-03）</span></button>
            <button class="p336-row" type="button" role="treeitem" data-kind="note" data-id="n-2" data-label="未命名笔记" style="--pad:25px"><svg class="p336-ic"><use href="#p336-i-file"/></svg><span class="p336-row-label">未命名笔记</span></button>
            <button class="p336-row" type="button" role="treeitem" data-kind="note" data-id="n-3" data-label="一套底座，三种 Agent：3D 积木塔交互稿" style="--pad:25px"><svg class="p336-ic"><use href="#p336-i-file"/></svg><span class="p336-row-label">一套底座，三种 Agent：3D 积木塔交互稿</span></button>
            <button class="p336-row" type="button" role="treeitem" data-kind="note" data-id="n-4" data-label="全局 Agent RAG 长问题问答" style="--pad:25px"><svg class="p336-ic"><use href="#p336-i-file"/></svg><span class="p336-row-label">全局 Agent RAG 长问题问答</span></button>
            <button class="p336-row" type="button" role="treeitem" data-kind="note" data-id="n-5" data-label="问笔记怎么用：常见场景与验收清单" style="--pad:25px"><svg class="p336-ic"><use href="#p336-i-file"/></svg><span class="p336-row-label">问笔记怎么用：常见场景与验收清单</span></button>
          </div>
          <div class="p336-side-foot"><i></i>sample-vault · 189 篇<em>SQLite</em></div>
          <div class="p336-side-resizer" data-p336-resize="side" title="拖动调整侧栏宽度，双击复位"></div>
        </aside>

        <main class="p336-main">
          <div class="p336-paper" data-p336-paper>
            <button class="p336-reopen" type="button" data-p336-action="right"><svg class="p336-ic"><use href="#p336-i-panel-right"/></svg>页边</button>
            <article class="p336-doc" data-p336-doc tabindex="0">
              <div class="p336-doc-crumb">开发测试 / P314</div>
              <h1>AI 成稿视频转写复跑（P314）</h1>
              <div class="p336-doc-meta">2,305 字 <span>·</span> 5 条批注 <span>·</span> 2026-12-03 <span>·</span> 3 个来源 <i>问笔记</i></div>
              <h2>结论</h2>
              <p>3e77394 不是只改了技术笔记：<code>ai-note</code> 和 <code>tech-note</code> 都改成了共享的 ZCode 基座，差异只放在 <code>engine_mode.rs</code> 的 brief、能力开关和确定性预处理里。AI 成稿也删掉了 Agent 前的隐藏 refine，Agent 现在直接读原始转写。</p>
              <div class="p336-quote">旧链路：source → transcribe → refine → agent_note → publish → cites。<br>新链路：source → agent_note → publish → cites，没有 transcribe / refine / screen / terms。</div>
              <p>这次用旧视频笔记的同一份转写复跑，确认了新链路。新 <code>material.md</code> 与原始 <code>transcript-01.md</code> 完全相等：14,226 B / 4,762 字符。模型和配方保持为 <b>deepseek-v4-flash + 成稿 Agent</b>，因此这次主要验证 Agent 成稿语义，不验证视频下载和 ASR。</p>
              <h2>实测对比</h2>
              <table class="p336-table">
                <thead><tr><th>指标</th><th>旧链路</th><th>新链路</th><th>变化</th></tr></thead>
                <tbody>
                  <tr><td>Agent 回合</td><td>34</td><td>11</td><td>−23</td></tr>
                  <tr><td>任务总耗时</td><td>134.4s</td><td>72.1s</td><td>−46.4%</td></tr>
                  <tr><td>总 prompt tokens</td><td>721,168</td><td>162,999</td><td>−77.4%</td></tr>
                  <tr><td>总 completion tokens</td><td>33,599</td><td>12,417</td><td>−63.0%</td></tr>
                  <tr><td>估算成本</td><td>¥0.30078</td><td>¥0.07768</td><td>−74.2%</td></tr>
                </tbody>
              </table>
              <h2>交互契约</h2>
              <ul>
                <li>导航进左轨：笔记、图谱、标签、史料、制作、插件不再占用正文标题行。</li>
                <li>文件树是主工作区：右键、F2、Del、Ctrl C/X/V、拖拽和 8 秒撤销都在同一棵树里。</li>
                <li>右栏是可拖宽的页边：默认 370px 显示文字标签，≤350px 退图标，≤1080px 变覆盖层。</li>
                <li>账号与设置固定在左下角；命令面板用 Ctrl K，从任何页面都能到达。</li>
              </ul>
              <h2>这轮真正补上的地方</h2>
              <p>标题栏不再是装饰：它负责窗口拖动、双击最大化、最大化后拖动还原，以及最小化/最大化/关闭。右侧页边收起时不再瞬切，宽度、边距、透明度和位移一起过渡；正文同时拿回完整宽度。1040px 下打开页边，会覆盖正文而不是把文件树和正文一起挤碎。</p>
            </article>
            <div class="p336-rail-resizer" data-p336-resize="rail" title="拖动调整页边宽度，双击复位"></div>
            <aside class="p336-panel" data-p336-panel aria-label="右侧页边">
              <div class="p336-rail-top">
                <div class="p336-tabs" role="tablist" aria-label="页边工作区">
                  <button class="p336-tab" type="button" role="tab" data-p336-tab="ask" aria-selected="false"><svg class="p336-ic"><use href="#p336-i-search"/></svg><span class="p336-tab-text">问</span></button>
                  <button class="p336-tab is-on" type="button" role="tab" data-p336-tab="anno" aria-selected="true"><svg class="p336-ic"><use href="#p336-i-edit"/></svg><span class="p336-tab-text">标注</span><span class="p336-tab-text">2</span></button>
                  <button class="p336-tab" type="button" role="tab" data-p336-tab="cite" aria-selected="false"><svg class="p336-ic"><use href="#p336-i-quote"/></svg><span class="p336-tab-text">出处</span></button>
                  <button class="p336-tab" type="button" role="tab" data-p336-tab="link" aria-selected="false"><svg class="p336-ic"><use href="#p336-i-link"/></svg><span class="p336-tab-text">关联</span></button>
                  <button class="p336-tab" type="button" role="tab" data-p336-tab="toc" aria-selected="false"><svg class="p336-ic"><use href="#p336-i-list"/></svg><span class="p336-tab-text">目录</span></button>
                  <button class="p336-tab" type="button" role="tab" data-p336-tab="info" aria-selected="false"><svg class="p336-ic"><use href="#p336-i-info"/></svg><span class="p336-tab-text">信息</span></button>
                </div>
                <button class="p336-rail-collapse" type="button" data-p336-action="right" title="收起页边" aria-label="收起页边"><svg class="p336-ic"><use href="#p336-i-panel-right"/></svg></button>
              </div>
              <div class="p336-rail-body" data-p336-rail-body>
                <div class="p336-rail-kicker">Annotations</div>
                <div class="p336-anno"><b>窄屏不是把三列硬挤在一起</b><p>1040px 下打开页边时改为覆盖层，正文仍有 708px；关闭后文件树立即回来。</p><div class="p336-anno-foot"><i></i>2026-12-03 17:18 · P336</div></div>
                <div class="p336-anno"><b>命令面板的选择只跟真实指针</b><p>结果列表重排时，静止鼠标不会抢走键盘高亮，回车永远执行当前高亮项。</p><div class="p336-anno-foot"><i></i>2026-12-03 17:19 · P336</div></div>
                <div class="p336-rail-compose">选中正文里的一句话，写下的批注会出现在这条页边。<kbd>⌘ ↵</kbd></div>
              </div>
            </aside>
          </div>
        </main>
      </div>

      <div class="p336-scrim" data-p336-scrim hidden></div>

      <div class="p336-palette" data-p336-palette hidden>
        <div class="p336-palette-box" role="dialog" aria-modal="true" aria-label="命令面板">
          <div class="p336-palette-input">
            <svg class="p336-ic"><use href="#p336-i-search"/></svg>
            <input data-p336-cmd-input type="text" placeholder="搜索笔记，或输入命令…" aria-label="搜索笔记或命令" autocomplete="off" spellcheck="false">
            <kbd>Esc</kbd>
          </div>
          <div class="p336-palette-list" data-p336-cmd-list role="listbox" aria-label="结果"></div>
          <div class="p336-palette-foot"><span>↑↓ 选择</span><span>↵ 执行</span><span>Esc 关闭</span><span>输入 &gt; 只搜命令</span></div>
        </div>
      </div>

      <div class="p336-ctx" data-p336-ctx hidden role="menu" aria-label="文件操作">
        <button class="p336-ctx-item" type="button" role="menuitem" data-p336-ctx-action="open"><svg class="p336-ic"><use href="#p336-i-file"/></svg><span>打开</span><kbd>↵</kbd></button>
        <button class="p336-ctx-item" type="button" role="menuitem" data-p336-ctx-action="rename"><svg class="p336-ic"><use href="#p336-i-edit"/></svg><span>重命名</span><kbd>F2</kbd></button>
        <button class="p336-ctx-item" type="button" role="menuitem" data-p336-ctx-action="favorite"><svg class="p336-ic"><use href="#p336-i-bookmark"/></svg><span>收藏</span><kbd>P</kbd></button>
        <button class="p336-ctx-item" type="button" role="menuitem" data-p336-ctx-action="duplicate"><svg class="p336-ic"><use href="#p336-i-copy"/></svg><span>创建副本</span><kbd>Ctrl D</kbd></button>
        <div class="p336-ctx-sep"></div>
        <button class="p336-ctx-item" type="button" role="menuitem" data-p336-ctx-action="copy"><svg class="p336-ic"><use href="#p336-i-copy"/></svg><span>复制</span><kbd>Ctrl C</kbd></button>
        <button class="p336-ctx-item" type="button" role="menuitem" data-p336-ctx-action="cut"><svg class="p336-ic"><use href="#p336-i-edit"/></svg><span>剪切</span><kbd>Ctrl X</kbd></button>
        <button class="p336-ctx-item" type="button" role="menuitem" data-p336-ctx-action="paste"><svg class="p336-ic"><use href="#p336-i-plus"/></svg><span>粘贴到此处</span><kbd>Ctrl V</kbd></button>
        <button class="p336-ctx-item" type="button" role="menuitem" data-p336-ctx-action="move"><svg class="p336-ic"><use href="#p336-i-move"/></svg><span>移动到…</span><kbd>M</kbd></button>
        <div class="p336-ctx-sep"></div>
        <button class="p336-ctx-item" type="button" role="menuitem" data-p336-ctx-action="path"><svg class="p336-ic"><use href="#p336-i-link"/></svg><span>复制路径</span></button>
        <button class="p336-ctx-item" type="button" role="menuitem" data-p336-ctx-action="reveal"><svg class="p336-ic"><use href="#p336-i-external"/></svg><span>在资源管理器中显示</span></button>
        <div class="p336-ctx-sep"></div>
        <button class="p336-ctx-item is-danger" type="button" role="menuitem" data-p336-ctx-action="delete"><svg class="p336-ic"><use href="#p336-i-trash"/></svg><span>删除</span><kbd>Del</kbd></button>
      </div>

      <div class="p336-toast" data-p336-toast hidden role="status" aria-live="polite">
        <span data-p336-toast-text></span>
        <button type="button" data-p336-undo hidden>撤销</button>
      </div>
    </div>
  </div>

  <div class="p336-contract">
    <article><small>01 · WINDOW CHROME</small><b>窗口不再是装饰</b><p>46px 自绘标题栏；拖动、双击最大化、最大化后拖动还原，全部走 Tauri 窗口 API。</p></article>
    <article><small>02 · FILE WORKSPACE</small><b>文件操作是主路径</b><p>右键、F2、Del、Ctrl C/X/V、拖拽和 8 秒撤销都在同一棵树里；删除进 .trash。</p></article>
    <article><small>03 · TRAILING MARGIN</small><b>页边自然开合</b><p>370px 默认显示文字标签；≤350px 退图标；≤1080px 变覆盖层，不再挤碎正文。</p></article>
    <article><small>04 · COMMAND</small><b>一个入口到所有动作</b><p>Ctrl K 搜命令、最近笔记和全文；输入 &gt; 只搜命令，回车执行当前高亮项。</p></article>
  </div>

  <div class="p336-footer"><span>P336 · 页边笔记</span><span>原型使用模拟数据；真实文件操作由 Tauri 后端执行，不连接 IPC。</span></div>

  <script>
  (() => {
    const root = document.getElementById('p336-shell')
    if (!root) return
    const $ = (selector, scope = root) => scope.querySelector(selector)
    const $$ = (selector, scope = root) => [...scope.querySelectorAll(selector)]
    const stage = $('.p336-stage')
    const viewport = $('#p336-viewport')
    const paper = $('[data-p336-paper]')
    const tree = $('[data-p336-tree]')
    const railBody = $('[data-p336-rail-body]')
    const palette = $('[data-p336-palette]')
    const cmdInput = $('[data-p336-cmd-input]')
    const cmdList = $('[data-p336-cmd-list]')
    const ctx = $('[data-p336-ctx]')
    const toast = $('[data-p336-toast]')
    const toastText = $('[data-p336-toast-text]')
    const undoBtn = $('[data-p336-undo]')
    const account = $('[data-p336-account]')
    const more = $('[data-p336-more]')
    const scrim = $('[data-p336-scrim]')
    const sideResizer = $('[data-p336-resize="side"]')
    const railResizer = $('[data-p336-resize="rail"]')
    const annoHtml = railBody.innerHTML
    const state = {
      left: true, right: true, narrow: false, dark: false,
      tab: 'anno', account: false, more: false, ctxRow: null,
      clipboard: null, undo: null, count: 189,
      paletteRows: [], paletteIndex: 0, lastFocus: null, seq: 1,
    }
    let scale = 1
    let toastTimer = 0

    function fit() {
      const width = Math.max(280, viewport.clientWidth - 24)
      const stageWidth = stage.offsetWidth || 1320
      scale = Math.min(1, width / stageWidth)
      stage.style.transform = `scale(${scale})`
      viewport.style.height = `${Math.round(680 * scale + 24)}px`
    }

    function sync() {
      stage.classList.toggle('is-left-closed', !state.left)
      stage.classList.toggle('is-narrow', state.narrow)
      stage.classList.toggle('is-dark', state.dark)
      paper.classList.toggle('is-rail-closed', !state.right)
      scrim.hidden = !(state.narrow && state.right)
      account.hidden = !state.account
      more.hidden = !state.more
      $$('[data-p336-action="left"]').forEach((button) => {
        button.setAttribute('aria-pressed', String(state.left))
        button.setAttribute('aria-label', state.left ? '收起侧栏' : '展开侧栏')
        button.title = state.left ? '收起侧栏 (Ctrl+B)' : '展开侧栏 (Ctrl+B)'
      })
      $$('[data-p336-action="right"]').forEach((button) => {
        if (button.classList.contains('p336-tool')) button.setAttribute('aria-pressed', String(state.right))
        if (button.classList.contains('p336-icon-btn')) {
          button.classList.toggle('is-on', state.right)
          button.setAttribute('aria-label', state.right ? '收起页边' : '展开页边')
          button.title = state.right ? '收起页边 (Ctrl+Alt+R)' : '展开页边 (Ctrl+Alt+R)'
        }
      })
      $('[data-p336-action="narrow"]')?.setAttribute('aria-pressed', String(state.narrow))
      $('[data-p336-action="account"]')?.setAttribute('aria-expanded', String(state.account))
      $('[data-p336-action="more"]')?.setAttribute('aria-expanded', String(state.more))
      fit()
    }

    function hideCtx() {
      ctx.hidden = true
      state.ctxRow = null
    }

    function closeMenus() {
      state.account = false
      state.more = false
    }

    function toastMsg(text, undo) {
      toastText.textContent = text
      state.undo = undo || null
      undoBtn.hidden = !undo
      toast.hidden = false
      clearTimeout(toastTimer)
      toastTimer = window.setTimeout(() => {
        toast.hidden = true
        state.undo = null
      }, 8000)
    }

    function bumpCount(delta) {
      if (!delta) return
      state.count += delta
      $$('[data-p336-count]').forEach((node) => { node.textContent = String(state.count) })
    }

    function selectedRow() {
      return tree.querySelector('.p336-row.is-on')
    }

    function selectRow(row) {
      if (!row) return
      $$('.p336-row.is-on', tree).forEach((item) => {
        item.classList.remove('is-on')
        item.setAttribute('aria-selected', 'false')
      })
      row.classList.add('is-on')
      row.setAttribute('aria-selected', 'true')
      row.focus({ preventScroll: true })
    }

    function toggleFolder(row) {
      const id = row.dataset.folder
      const collapsed = row.classList.toggle('is-collapsed')
      row.setAttribute('aria-expanded', String(!collapsed))
      $$(`[data-parent="${id}"]`, tree).forEach((child) => { child.hidden = collapsed })
    }

    function rowLabel(row) {
      return row?.dataset.label || row?.querySelector('.p336-row-label')?.textContent || '未命名'
    }

    let rowSeq = 1
    function makeRow(kind, label, parent = '') {
      const row = document.createElement('button')
      row.type = 'button'
      row.className = kind === 'folder' ? 'p336-row p336-row-folder' : 'p336-row'
      row.setAttribute('role', 'treeitem')
      row.dataset.kind = kind
      row.dataset.id = `n-${kind}-${Date.now()}-${rowSeq++}`
      row.dataset.label = label
      if (parent) row.dataset.parent = parent
      row.style.setProperty('--pad', kind === 'folder' ? '7px' : '25px')
      row.innerHTML = kind === 'folder'
        ? '<svg class="p336-row-caret"><use href="#p336-i-chevron"/></svg><svg class="p336-ic"><use href="#p336-i-folder"/></svg><span class="p336-row-label"></span><em>0</em>'
        : '<svg class="p336-ic"><use href="#p336-i-file"/></svg><span class="p336-row-label"></span>'
      row.querySelector('.p336-row-label').textContent = label
      return row
    }

    function newNote() {
      const label = `未命名笔记 ${state.seq++}`
      const active = selectedRow()
      const parent = active?.dataset.kind === 'folder' ? active.dataset.folder : (active?.dataset.parent || '')
      const row = makeRow('note', label, parent)
      if (active) active.after(row)
      else tree.appendChild(row)
      selectRow(row)
      bumpCount(1)
      toastMsg(`已新建「${label}」`, () => {
        row.remove()
        bumpCount(-1)
      })
    }

    function newFolder() {
      const label = `新建文件夹 ${state.seq++}`
      const row = makeRow('folder', label)
      const active = selectedRow()
      if (active) active.after(row)
      else tree.appendChild(row)
      selectRow(row)
      toastMsg(`已新建文件夹「${label}」`, () => row.remove())
    }

    function startRename(row) {
      if (!row || row.querySelector('input')) return
      const labelEl = row.querySelector('.p336-row-label')
      if (!labelEl) return
      const old = rowLabel(row)
      const input = document.createElement('input')
      input.value = old
      input.setAttribute('aria-label', '重命名')
      labelEl.replaceWith(input)
      input.focus()
      input.select()
      let done = false
      const finish = (commit) => {
        if (done) return
        done = true
        const value = input.value.trim() || old
        const span = document.createElement('span')
        span.className = 'p336-row-label'
        span.textContent = value
        input.replaceWith(span)
        if (commit) {
          row.dataset.label = value
          toastMsg(`已重命名为「${value}」`)
        }
      }
      input.addEventListener('keydown', (event) => {
        event.stopPropagation()
        if (event.key === 'Enter') { event.preventDefault(); finish(true) }
        if (event.key === 'Escape') { event.preventDefault(); finish(false) }
      })
      input.addEventListener('blur', () => finish(true))
    }

    function duplicateRow(row) {
      if (!row) return
      const label = `${rowLabel(row)} 副本`
      const clone = row.cloneNode(true)
      clone.classList.remove('is-on', 'is-cut')
      clone.dataset.id = `${row.dataset.id}-copy-${Date.now()}`
      clone.dataset.label = label
      clone.removeAttribute('aria-selected')
      const labelEl = clone.querySelector('.p336-row-label')
      if (labelEl) labelEl.textContent = label
      row.after(clone)
      selectRow(clone)
      if (row.dataset.kind === 'note') bumpCount(1)
      toastMsg(`已创建「${label}」`, () => {
        clone.remove()
        if (row.dataset.kind === 'note') bumpCount(-1)
      })
    }

    function deleteRow(row) {
      if (!row) return
      const isNote = row.dataset.kind === 'note'
      const label = rowLabel(row)
      const parent = row.parentNode
      const removed = [row, ...(row.dataset.kind === 'folder' ? $$(`[data-parent="${row.dataset.id}"]`, tree) : [])]
      let anchor = row.nextElementSibling
      while (anchor && removed.includes(anchor)) anchor = anchor.nextElementSibling
      removed.forEach((item) => item.remove())
      const nextSelection = anchor?.classList.contains('p336-row') ? anchor : tree.querySelector('.p336-row:not([hidden])')
      if (isNote) bumpCount(-1)
      if (nextSelection) selectRow(nextSelection)
      toastMsg(`已把「${label}」移到回收站`, () => {
        removed.forEach((item) => parent.insertBefore(item, anchor))
        if (isNote) bumpCount(1)
        selectRow(row)
      })
    }

    function copyRow(row, mode) {
      if (!row) return
      state.clipboard = { row, mode }
      row.classList.toggle('is-cut', mode === 'cut')
      toastMsg(mode === 'cut' ? `已剪切「${rowLabel(row)}」` : `已复制「${rowLabel(row)}」`)
    }

    function pasteRow() {
      const clip = state.clipboard
      if (!clip) return
      const target = selectedRow()
      if (clip.mode === 'cut') {
        clip.row.classList.remove('is-cut')
        if (target && target !== clip.row) target.after(clip.row)
        selectRow(clip.row)
        state.clipboard = null
        toastMsg(`已移动「${rowLabel(clip.row)}」`)
        return
      }
      const label = `${rowLabel(clip.row)} 副本`
      const clone = clip.row.cloneNode(true)
      clone.classList.remove('is-on', 'is-cut')
      clone.dataset.id = `${clip.row.dataset.id}-paste-${Date.now()}`
      clone.dataset.label = label
      clone.querySelector('.p336-row-label').textContent = label
      if (target) target.after(clone)
      else tree.appendChild(clone)
      selectRow(clone)
      if (clone.dataset.kind === 'note') bumpCount(1)
      toastMsg(`已粘贴「${label}」`, () => {
        clone.remove()
        if (clone.dataset.kind === 'note') bumpCount(-1)
      })
    }

    function showCtx(row, event) {
      state.ctxRow = row
      const rect = stage.getBoundingClientRect()
      const width = stage.offsetWidth
      const x = (event.clientX - rect.left) / scale
      const y = (event.clientY - rect.top) / scale
      ctx.hidden = false
      ctx.style.left = `${Math.max(6, Math.min(x, width - 222))}px`
      ctx.style.top = `${Math.max(6, Math.min(y, 680 - 376))}px`
      $('[data-p336-ctx-action="paste"]').disabled = !state.clipboard
    }

    function runCtx(action) {
      const row = state.ctxRow
      if (!row) return
      hideCtx()
      if (action === 'open') toastMsg(`已打开「${rowLabel(row)}」`)
      if (action === 'rename') startRename(row)
      if (action === 'favorite') toastMsg(`已收藏「${rowLabel(row)}」`)
      if (action === 'duplicate') duplicateRow(row)
      if (action === 'copy') copyRow(row, 'copy')
      if (action === 'cut') copyRow(row, 'cut')
      if (action === 'paste') pasteRow()
      if (action === 'move') toastMsg('演示稿：真实实现会移动文件并改写 wikilink')
      if (action === 'path') toastMsg(`路径：开发测试/${rowLabel(row)}.md`)
      if (action === 'reveal') toastMsg('演示稿：真实实现会调用资源管理器定位')
      if (action === 'delete') deleteRow(row)
    }

    const COMMANDS = [
      { id: 'new-note', label: '新建笔记', detail: '在 开发测试/ 下创建', key: 'Ctrl N', icon: 'file', run: newNote },
      { id: 'new-folder', label: '新建文件夹', detail: '在 开发测试/ 下创建', key: '', icon: 'folder', run: newFolder },
      { id: 'settings', label: '打开设置', detail: '主题、快捷键、数据与高级设置', key: 'Ctrl ,', icon: 'settings', run: () => toastMsg('真实实现进入设置页；演示稿保留当前画布') },
      { id: 'left', label: '切换文件侧栏', detail: '显示或收起 270px 文件树', key: 'Ctrl B', icon: 'panel-left', run: () => toggleLeft() },
      { id: 'right', label: '切换右侧页边', detail: '显示或收起 370px 标注页边', key: 'Ctrl Alt R', icon: 'panel-right', run: () => toggleRight() },
      { id: 'theme', label: '切换深浅色', detail: '验证深色下的层级与对比度', key: '', icon: 'moon', run: () => toggleTheme() },
      { id: 'narrow', label: '切换 1040px 窄屏', detail: '验证页边覆盖层与正文宽度', key: '', icon: 'panel-right', run: () => toggleNarrow() },
      { id: 'whiteboard', label: '打开白板', detail: '独立窗口，不占用主画布', key: 'Ctrl Alt B', icon: 'sticky', run: () => toastMsg('演示稿：真实实现打开白板窗口') },
    ]

    function noteRows() {
      return $$('.p336-row[data-kind="note"]', tree).filter((row) => !row.hidden)
    }

    function renderPalette() {
      const query = cmdInput.value.trim()
      const commandOnly = query.startsWith('>')
      const needle = (commandOnly ? query.slice(1) : query).trim().toLowerCase().replace(/\s+/g, '')
      const commands = COMMANDS.filter((item) => `${item.label}${item.detail}`.toLowerCase().replace(/\s+/g, '').includes(needle))
      const notes = commandOnly ? [] : noteRows().filter((row) => rowLabel(row).toLowerCase().includes(needle)).slice(0, 5)
      cmdList.textContent = ''
      state.paletteRows = []
      const addSection = (label) => {
        const section = document.createElement('div')
        section.className = 'p336-palette-section'
        section.textContent = label
        cmdList.appendChild(section)
      }
      const addRow = (item, kind, row) => {
        const index = state.paletteRows.length
        const button = document.createElement('button')
        button.type = 'button'
        button.className = 'p336-palette-row'
        button.setAttribute('role', 'option')
        button.innerHTML = `<span class="p336-palette-icon"><svg class="p336-ic"><use href="#p336-i-${item.icon}"/></svg></span><span class="p336-palette-copy"><b></b><small></small></span><kbd></kbd>`
        button.querySelector('b').textContent = item.label
        button.querySelector('small').textContent = item.detail || ''
        button.querySelector('kbd').textContent = item.key || ''
        button.addEventListener('pointermove', () => {
          if (state.paletteIndex === index) return
          state.paletteIndex = index
          paintPalette()
        })
        button.addEventListener('click', () => executePaletteItem({ item, kind, row }))
        cmdList.appendChild(button)
        state.paletteRows.push({ el: button, item, kind, row })
      }
      if (commands.length) {
        addSection('命令')
        commands.forEach((item) => addRow(item, 'command', null))
      }
      if (notes.length) {
        addSection('最近笔记')
        notes.forEach((row) => addRow({
          label: rowLabel(row),
          detail: '开发测试 · 最近修改',
          key: '',
          icon: 'file',
        }, 'note', row))
      }
      if (!state.paletteRows.length) {
        const empty = document.createElement('div')
        empty.className = 'p336-palette-empty'
        empty.textContent = '没有匹配结果'
        cmdList.appendChild(empty)
      }
      state.paletteIndex = Math.max(0, Math.min(state.paletteIndex, state.paletteRows.length - 1))
      paintPalette()
    }

    function paintPalette() {
      state.paletteRows.forEach((entry, index) => {
        const active = index === state.paletteIndex
        entry.el.classList.toggle('is-on', active)
        entry.el.setAttribute('aria-selected', String(active))
      })
      state.paletteRows[state.paletteIndex]?.el.scrollIntoView({ block: 'nearest' })
    }

    function executePaletteItem(entry) {
      closePalette()
      if (entry.kind === 'note') {
        selectRow(entry.row)
        toastMsg(`已打开「${rowLabel(entry.row)}」`)
      } else {
        entry.item.run()
      }
    }

    function openPalette() {
      state.lastFocus = document.activeElement
      state.account = false
      state.more = false
      hideCtx()
      palette.hidden = false
      cmdInput.value = ''
      state.paletteIndex = 0
      renderPalette()
      sync()
      requestAnimationFrame(() => cmdInput.focus())
    }

    function closePalette() {
      if (palette.hidden) return
      palette.hidden = true
      cmdInput.value = ''
      if (state.lastFocus instanceof HTMLElement) state.lastFocus.focus({ preventScroll: true })
      state.lastFocus = null
    }

    function toggleLeft() {
      state.left = !state.left
      sync()
    }

    function toggleRight() {
      state.right = !state.right
      sync()
    }

    function toggleTheme() {
      state.dark = !state.dark
      sync()
    }

    function toggleNarrow() {
      state.narrow = !state.narrow
      sync()
      toastMsg(state.narrow ? '1040px：页边改为覆盖层' : '恢复 1320px 三栏布局')
    }

    function reset() {
      state.left = true
      state.right = true
      state.narrow = false
      state.dark = false
      state.tab = 'anno'
      stage.style.setProperty('--p336-sidew', '270px')
      stage.style.setProperty('--p336-railw', '370px')
      paper.classList.remove('is-rail-narrow')
      setTab('anno')
      sync()
      toastMsg('已恢复 46 / 52 / 270 / 370 的标准布局')
    }

    const TAB_CONTENT = {
      ask: `<div class="p336-rail-kicker">Ask this note</div><div class="p336-rail-empty">选中正文里的一句话提问。回答只引用本笔记与已标注的来源，不会把全文重新喂给模型。</div><div class="p336-rail-compose">问：这次复跑到底省在哪一步？<kbd>⌘ ↵</kbd></div><div class="p336-anno" style="margin-top:12px"><b>示例回答</b><p>省在 refine 和 transcribe 两个前置阶段；Agent 直接读原始转写，回合数从 34 降到 11。</p></div>`,
      cite: `<div class="p336-rail-kicker">Sources · 3</div><div class="p336-anno"><b>transcript-01.md</b><p>原始转写 · 14,226 B / 4,762 字符 · 新链路直接使用。</p><div class="p336-anno-foot"><i></i>本地文件</div></div><div class="p336-anno"><b>refined-01.md</b><p>旧链路的 refine 产物 · 14,271 B · 本轮未使用。</p><div class="p336-anno-foot"><i></i>历史文件</div></div><div class="p336-anno"><b>P313 引擎回归</b><p>引擎页基线、固定槽位与分区同轴三份验收记录。</p><div class="p336-anno-foot"><i></i>内部笔记</div></div>`,
      link: `<div class="p336-rail-kicker">Backlinks · 2</div><div class="p336-anno"><b>Codex 式应用外壳重做（P336）</b><p>引用了这次复跑作为“右栏默认 370px”的来源之一。</p><div class="p336-anno-foot"><i></i>反向链接</div></div><div class="p336-anno"><b>引擎分区切换同轴（P313e）</b><p>共享 engine_mode.rs 的 brief 与能力开关。</p><div class="p336-anno-foot"><i></i>相关笔记</div></div><div class="p336-rail-compose">未链接提及 5 条<kbd>查看</kbd></div>`,
      toc: `<div class="p336-rail-kicker">Outline</div><div class="p336-catalog"><button type="button">结论<em>H2</em></button><button type="button">实测对比<em>H2</em></button><button type="button">交互契约<em>H2</em></button><button type="button">这轮真正补上的地方<em>H2</em></button><button type="button">验证与边界<em>H2</em></button></div>`,
      info: `<div class="p336-rail-kicker">Note info</div><div class="p336-info-row"><span>路径</span><b>开发测试/AI成稿视频转写复跑-P314.md</b></div><div class="p336-info-row"><span>字数</span><b>2,305</b></div><div class="p336-info-row"><span>创建</span><b>2026-12-02 20:32</b></div><div class="p336-info-row"><span>修改</span><b>2026-12-03 01:18</b></div><div class="p336-info-row"><span>标注</span><b>5 条 · 1 条待确认</b></div><div class="p336-info-row"><span>模型</span><b>deepseek-v4-flash</b></div>`,
    }

    function setTab(id) {
      if (!TAB_CONTENT[id] && id !== 'anno') return
      state.tab = id
      $$('.p336-tab').forEach((tab) => {
        const active = tab.dataset.p336Tab === id
        tab.classList.toggle('is-on', active)
        tab.setAttribute('aria-selected', String(active))
        tab.tabIndex = active ? 0 : -1
      })
      railBody.innerHTML = id === 'anno' ? annoHtml : TAB_CONTENT[id]
    }

    function beginResize(kind, event) {
      if (state.narrow) return
      event.preventDefault()
      event.stopPropagation()
      const startX = event.clientX
      const sideStart = Number.parseFloat(getComputedStyle(stage).getPropertyValue('--p336-sidew')) || 270
      const railStart = Number.parseFloat(getComputedStyle(stage).getPropertyValue('--p336-railw')) || 370
      const target = event.currentTarget
      target.classList.add('is-dragging')
      const move = (moveEvent) => {
        const dx = (moveEvent.clientX - startX) / scale
        if (kind === 'side') {
          const width = Math.max(240, Math.min(400, sideStart + dx))
          stage.style.setProperty('--p336-sidew', `${width}px`)
        } else {
          const width = Math.max(320, Math.min(520, railStart - dx))
          stage.style.setProperty('--p336-railw', `${width}px`)
          paper.classList.toggle('is-rail-narrow', width < 350)
        }
      }
      const up = () => {
        target.classList.remove('is-dragging')
        window.removeEventListener('pointermove', move)
        window.removeEventListener('pointerup', up)
      }
      window.addEventListener('pointermove', move)
      window.addEventListener('pointerup', up, { once: true })
    }

    root.addEventListener('click', (event) => {
      const actionEl = event.target.closest('[data-p336-action]')
      if (actionEl) {
        const action = actionEl.dataset.p336Action
        if (action !== 'more' && action !== 'account') closeMenus()
        if (action === 'left') toggleLeft()
        else if (action === 'right') toggleRight()
        else if (action === 'palette') openPalette()
        else if (action === 'theme') toggleTheme()
        else if (action === 'narrow') toggleNarrow()
        else if (action === 'reset') reset()
        else if (action === 'new-note') newNote()
        else if (action === 'new-folder') newFolder()
        else if (action === 'account') { state.account = !state.account; state.more = false; sync() }
        else if (action === 'more') { state.more = !state.more; state.account = false; sync() }
        else if (action === 'settings') toastMsg('设置入口固定在左下角；真实实现进入 /settings/appearance')
        else if (action === 'whiteboard') toastMsg('演示稿：真实实现打开独立白板窗口')
        else if (action === 'sync') toastMsg('同步正常 · 索引与标注存在 SQLite')
        else if (action === 'vault') toastMsg('演示稿：真实实现打开文件夹选择器')
        else if (action === 'reindex') toastMsg('演示稿：真实实现重建 FTS 索引')
        else if (action === 'minimize') toastMsg('演示稿：真实窗口会调用 minimize()')
        else if (action === 'maximize') toastMsg('演示稿：真实窗口会调用 toggleMaximize()')
        else if (action === 'close') toastMsg('演示稿：真实窗口会调用 close()')
        else if (action === 'sidebar-more') toastMsg('侧栏更多：新建文件夹、刷新索引、折叠全部')
        return
      }
      const nav = event.target.closest('[data-p336-nav]')
      if (nav) {
        $$('[data-p336-nav]').forEach((item) => {
          item.classList.toggle('is-on', item === nav)
          if (item === nav) item.setAttribute('aria-current', 'page')
          else item.removeAttribute('aria-current')
        })
        toastMsg(`已切换到「${nav.getAttribute('aria-label')}」；演示稿保留当前正文`)
        return
      }
      const crumb = event.target.closest('[data-p336-crumb]')
      if (crumb) {
        toastMsg(crumb.dataset.p336Crumb === 'root' ? '已定位到笔记库根目录' : '已在文件树中展开 开发测试/')
        return
      }
      const tab = event.target.closest('[data-p336-tab]')
      if (tab) { setTab(tab.dataset.p336Tab); return }
      const catalog = event.target.closest('.p336-catalog button')
      if (catalog) { toastMsg(`已滚动到「${catalog.firstChild.textContent.trim()}」`); return }
      const ctxAction = event.target.closest('[data-p336-ctx-action]')
      if (ctxAction) { runCtx(ctxAction.dataset.p336CtxAction); return }
      const row = event.target.closest('.p336-row')
      if (row && !event.target.closest('input')) {
        selectRow(row)
        if (row.dataset.kind === 'folder') toggleFolder(row)
        return
      }
      if (event.target === palette) { closePalette(); return }
      if (event.target.closest('[data-p336-scrim]')) { toggleRight(); return }
    })

    tree.addEventListener('contextmenu', (event) => {
      const row = event.target.closest('.p336-row')
      if (!row) return
      event.preventDefault()
      selectRow(row)
      showCtx(row, event)
    })

    tree.addEventListener('keydown', (event) => {
      const row = event.target.closest('.p336-row') || selectedRow()
      if (!row) return
      const rows = $$('.p336-row', tree).filter((item) => !item.hidden)
      const index = rows.indexOf(row)
      if (event.key === 'ArrowDown') { event.preventDefault(); rows[Math.min(rows.length - 1, index + 1)]?.focus() }
      if (event.key === 'ArrowUp') { event.preventDefault(); rows[Math.max(0, index - 1)]?.focus() }
      if (event.key === 'Home') { event.preventDefault(); rows[0]?.focus() }
      if (event.key === 'End') { event.preventDefault(); rows[rows.length - 1]?.focus() }
      if (event.key === 'Enter') { event.preventDefault(); selectRow(row) }
      if (event.key === 'F2') { event.preventDefault(); startRename(row) }
      if (event.key === 'Delete') { event.preventDefault(); deleteRow(row) }
      if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'c') { event.preventDefault(); copyRow(row, 'copy') }
      if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'x') { event.preventDefault(); copyRow(row, 'cut') }
      if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'v') { event.preventDefault(); pasteRow() }
    })

    cmdInput.addEventListener('input', () => {
      state.paletteIndex = 0
      renderPalette()
    })

    cmdInput.addEventListener('keydown', (event) => {
      if (event.key === 'Escape') { event.preventDefault(); closePalette(); return }
      if (event.key === 'ArrowDown') {
        event.preventDefault()
        state.paletteIndex = Math.min(state.paletteRows.length - 1, state.paletteIndex + 1)
        paintPalette()
      }
      if (event.key === 'ArrowUp') {
        event.preventDefault()
        state.paletteIndex = Math.max(0, state.paletteIndex - 1)
        paintPalette()
      }
      if (event.key === 'Home') {
        event.preventDefault()
        state.paletteIndex = 0
        paintPalette()
      }
      if (event.key === 'End') {
        event.preventDefault()
        state.paletteIndex = Math.max(0, state.paletteRows.length - 1)
        paintPalette()
      }
      if (event.key === 'Enter') {
        event.preventDefault()
        const entry = state.paletteRows[state.paletteIndex]
        if (entry) executePaletteItem(entry)
      }
    })

    $$('.p336-tab').forEach((tab) => {
      tab.tabIndex = tab.classList.contains('is-on') ? 0 : -1
    })

    $('.p336-tabs').addEventListener('keydown', (event) => {
      const tabs = $$('.p336-tab')
      const index = tabs.indexOf(document.activeElement)
      if (index < 0) return
      if (event.key === 'ArrowRight' || event.key === 'ArrowLeft') {
        event.preventDefault()
        const next = (index + (event.key === 'ArrowRight' ? 1 : -1) + tabs.length) % tabs.length
        setTab(tabs[next].dataset.p336Tab)
        tabs[next].focus()
      }
      if (event.key === 'Home' || event.key === 'End') {
        event.preventDefault()
        const next = event.key === 'Home' ? 0 : tabs.length - 1
        setTab(tabs[next].dataset.p336Tab)
        tabs[next].focus()
      }
    })

    sideResizer.addEventListener('pointerdown', (event) => beginResize('side', event))
    railResizer.addEventListener('pointerdown', (event) => beginResize('rail', event))
    sideResizer.addEventListener('dblclick', () => {
      stage.style.setProperty('--p336-sidew', '270px')
      toastMsg('侧栏宽度复位为 270px')
    })
    railResizer.addEventListener('dblclick', () => {
      stage.style.setProperty('--p336-railw', '370px')
      paper.classList.remove('is-rail-narrow')
      toastMsg('页边宽度复位为 370px')
    })

    undoBtn.addEventListener('click', () => {
      const undo = state.undo
      state.undo = null
      toast.hidden = true
      if (undo) {
        undo()
        toastMsg('已撤销')
      }
    })

    stage.addEventListener('pointerdown', (event) => {
      let changed = false
      if (!event.target.closest('[data-p336-account]') && !event.target.closest('[data-p336-action="account"]')) {
        if (state.account) { state.account = false; changed = true }
      }
      if (!event.target.closest('[data-p336-more]') && !event.target.closest('[data-p336-action="more"]')) {
        if (state.more) { state.more = false; changed = true }
      }
      if (!event.target.closest('[data-p336-ctx]')) {
        if (!ctx.hidden) { hideCtx(); changed = true }
      }
      if (changed) sync()
    }, true)

    root.addEventListener('keydown', (event) => {
      if (event.target.closest('input')) return
      const mod = event.ctrlKey || event.metaKey
      if (mod && event.key.toLowerCase() === 'k') {
        event.preventDefault()
        event.stopPropagation()
        if (palette.hidden) openPalette()
        else closePalette()
        return
      }
      if (mod && !event.altKey && event.key.toLowerCase() === 'b') {
        event.preventDefault()
        event.stopPropagation()
        toggleLeft()
        return
      }
      if (mod && event.altKey && event.key.toLowerCase() === 'r') {
        event.preventDefault()
        event.stopPropagation()
        toggleRight()
        return
      }
      if (mod && !event.altKey && event.key.toLowerCase() === 'n') {
        event.preventDefault()
        event.stopPropagation()
        newNote()
        return
      }
      if (mod && event.key === ',') {
        event.preventDefault()
        event.stopPropagation()
        toastMsg('设置入口固定在左下角；真实实现进入 /settings/appearance')
        return
      }
      if (event.key === 'Escape') {
        if (!palette.hidden) closePalette()
        else if (!ctx.hidden) hideCtx()
        else if (state.account || state.more) { closeMenus(); sync() }
        else if (state.right) toggleRight()
      }
    })

    window.addEventListener('resize', fit)
    if ('ResizeObserver' in window) new ResizeObserver(fit).observe(viewport)
    sync()
    requestAnimationFrame(fit)
  })()
  </script>
</div>
