---
id: b0b42482-a105-4a14-8829-17a7aaae4e79
标题: GitPane 加载态调研与 demo：骨架、进度条、状态栏与延迟指示
类型: HTML
来源: 本地
作者: 页边笔记
创建日期: 2026-12-11
tags:
  - 领域/技术
  - 主题/UI
  - 主题/交互设计
  - 项目/页边笔记
  - 格式/HTML
---

<div class="lp-note">
<style>

  .lp-note {
    --bg: #f3f3f3;
    --surface: #ffffff;
    --surface-2: #fafafa;
    --ink: #1a1c1f;
    --ink-2: #5b5d61;
    --ink-3: #8b8d91;
    --line: rgba(26, 28, 31, .09);
    --line-strong: rgba(26, 28, 31, .16);
    --green: #1a7f37;
    --gold: #9a6700;
    --red: #cf222e;
    --blue: #0969da;
    --radius: 12px;
    --sans: "Segoe UI Variable Text", "Segoe UI", "Microsoft YaHei", sans-serif;
    --mono: "Cascadia Code", "SFMono-Regular", Consolas, monospace;
  }

  .lp-note, .lp-note * { box-sizing: border-box; }

  .lp-note, .lp-note { margin: 0; background: var(--bg); color: var(--ink); font-family: var(--sans); }

  .lp-note { padding: 34px 28px 64px; }

  .lp-note button { font: inherit; }

  .lp-note .lp-page { max-width: 1480px; margin: 0 auto; }

  .lp-note .lp-hero { display: flex; justify-content: space-between; gap: 32px; align-items: flex-end; padding: 4px 2px 26px; border-bottom: 1px solid var(--line-strong); }

  .lp-note .lp-kicker { margin: 0 0 8px; color: var(--ink-3); font-size: 11px; letter-spacing: .16em; text-transform: uppercase; }

  .lp-note h1 { margin: 0; font-size: clamp(28px, 3vw, 44px); line-height: 1.1; letter-spacing: -.035em; font-weight: 620; }

  .lp-note .lp-sub { margin: 12px 0 0; max-width: 760px; color: var(--ink-2); font-size: 15px; line-height: 1.7; }

  .lp-note .lp-hero-note { flex: none; width: 280px; padding: 14px 16px; border: 1px solid var(--line); border-radius: var(--radius); background: var(--surface); color: var(--ink-2); font-size: 12px; line-height: 1.65; }

  .lp-note .lp-hero-note b { display: block; color: var(--ink); font-size: 13px; margin-bottom: 4px; }

  .lp-note .lp-section { padding-top: 34px; }

  .lp-note .lp-section-head { display: flex; align-items: baseline; justify-content: space-between; gap: 18px; margin-bottom: 14px; }

  .lp-note .lp-section-head h2 { margin: 0; font-size: 20px; letter-spacing: -.02em; }

  .lp-note .lp-section-head p { margin: 0; color: var(--ink-3); font-size: 12px; }

  .lp-note .lp-findings { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 12px; }

  .lp-note .lp-finding { padding: 18px 18px 16px; border: 1px solid var(--line); border-radius: var(--radius); background: var(--surface); }

  .lp-note .lp-finding .num { display: inline-grid; place-items: center; width: 24px; height: 24px; border-radius: 999px; background: var(--ink); color: #fff; font: 600 12px/1 var(--mono); margin-bottom: 12px; }

  .lp-note .lp-finding h3 { margin: 0 0 7px; font-size: 14px; }

  .lp-note .lp-finding p { margin: 0; color: var(--ink-2); font-size: 12.5px; line-height: 1.65; }

  .lp-note .lp-finding small { display: block; margin-top: 10px; color: var(--ink-3); font-size: 11px; line-height: 1.5; }

  .lp-note .lp-lab { margin-top: 10px; }

  .lp-note .lp-toolbar { display: flex; flex-wrap: wrap; gap: 8px; align-items: center; padding: 12px; border: 1px solid var(--line); border-bottom: 0; border-radius: var(--radius) var(--radius) 0 0; background: var(--surface-2); }

  .lp-note .lp-toolbar-label { margin-right: 4px; color: var(--ink-3); font-size: 12px; }

  .lp-note .lp-btn { border: 1px solid var(--line-strong); background: var(--surface); color: var(--ink); border-radius: 8px; padding: 7px 12px; font-size: 12px; cursor: pointer; transition: background .15s ease, border-color .15s ease, transform .15s ease; }

  .lp-note .lp-btn:hover { background: #f7f7f7; border-color: rgba(26,28,31,.28); }

  .lp-note .lp-btn:active { transform: translateY(1px); }

  .lp-note .lp-btn.is-primary { background: var(--ink); border-color: var(--ink); color: #fff; }

  .lp-note .lp-btn.is-primary:hover { background: #2d3035; }

  .lp-note .lp-hint { margin-left: auto; color: var(--ink-3); font-size: 11px; }

  .lp-note .lp-variants { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 0; border: 1px solid var(--line); border-radius: 0 0 var(--radius) var(--radius); overflow: hidden; background: var(--line); }

  .lp-note .lp-card { background: var(--surface); padding: 16px; min-width: 0; }

  .lp-note .lp-card + .lp-card { border-left: 1px solid var(--line); }

  .lp-note .lp-card:nth-child(3), .lp-note .lp-card:nth-child(4) { border-top: 1px solid var(--line); }

  .lp-note .lp-card-head { display: flex; align-items: flex-start; justify-content: space-between; gap: 12px; margin-bottom: 12px; }

  .lp-note .lp-card-title { display: flex; align-items: center; gap: 8px; margin: 0; font-size: 14px; }

  .lp-note .lp-tag { padding: 2px 6px; border-radius: 5px; background: color-mix(in srgb, var(--ink) 6%, transparent); color: var(--ink-2); font-size: 10px; font-weight: 500; }

  .lp-note .lp-tag.now { background: color-mix(in srgb, var(--red) 10%, transparent); color: var(--red); }

  .lp-note .lp-tag.best { background: color-mix(in srgb, var(--green) 10%, transparent); color: var(--green); }

  .lp-note .lp-card-desc { margin: 0 0 12px; color: var(--ink-2); font-size: 12px; line-height: 1.6; min-height: 38px; }

  .lp-note .lp-card-desc b { color: var(--ink); font-weight: 600; }

  .lp-note .gp { border: 1px solid var(--line-strong); border-radius: 10px; background: var(--surface); overflow: hidden; box-shadow: 0 10px 26px rgba(26,28,31,.045); }

  .lp-note .gp-head { display: flex; align-items: center; gap: 8px; height: 38px; padding: 0 10px; border-bottom: 1px solid var(--line); background: var(--surface-2); }

  .lp-note .gp-branch { display: inline-flex; align-items: center; gap: 5px; min-width: 0; color: var(--ink-2); font-size: 11px; }

  .lp-note .gp-branch svg { flex: none; color: var(--ink-3); }

  .lp-note .gp-repo { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-weight: 600; color: var(--ink); }

  .lp-note .gp-sep { color: var(--ink-3); }

  .lp-note .gp-actions { margin-left: auto; display: flex; gap: 6px; }

  .lp-note .gp-icon { display: inline-grid; place-items: center; width: 24px; height: 24px; border: 0; border-radius: 6px; background: transparent; color: var(--ink-2); cursor: default; }

  .lp-note .gp-icon svg { width: 14px; height: 14px; }

  .lp-note .gp-icon.is-spinning svg { animation: gp-spin .8s linear infinite; }

  .lp-note .gp-tabs { display: flex; align-items: center; gap: 4px; height: 34px; padding: 0 8px; border-bottom: 1px solid var(--line); }

  .lp-note .gp-tab { padding: 5px 7px; border-radius: 6px; color: var(--ink-3); font-size: 11px; }

  .lp-note .gp-tab.is-active { background: color-mix(in srgb, var(--ink) 7%, transparent); color: var(--ink); }

  .lp-note .gp-tab-count { margin-left: 4px; font: 10px var(--mono); color: var(--ink-3); }

  .lp-note .gp-progress { height: 2px; background: transparent; overflow: hidden; }

  .lp-note .gp-progress::after { content: ""; display: block; width: 38%; height: 100%; background: var(--blue); transform: translateX(-120%); }

  .lp-note .gp.is-loading .gp-progress::after { animation: gp-progress 1.1s cubic-bezier(.4,0,.2,1) infinite; }

  .lp-note .gp-body { height: 245px; overflow: hidden; }

  .lp-note .gp-list { padding: 4px 0; }

  .lp-note .gp-row { display: grid; grid-template-columns: 14px minmax(0,1fr) 44px; gap: 6px; align-items: center; height: 27px; padding: 0 9px; font-size: 11.5px; }

  .lp-note .gp-row:hover { background: color-mix(in srgb, var(--ink) 3.5%, transparent); }

  .lp-note .gp-dot { width: 7px; height: 7px; border-radius: 50%; background: var(--green); box-shadow: 0 0 0 2px color-mix(in srgb, var(--green) 12%, transparent); }

  .lp-note .gp-dot.is-gold { background: var(--gold); box-shadow: 0 0 0 2px color-mix(in srgb, var(--gold) 12%, transparent); }

  .lp-note .gp-dot.is-red { background: var(--red); box-shadow: 0 0 0 2px color-mix(in srgb, var(--red) 12%, transparent); }

  .lp-note .gp-subject { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; color: var(--ink); }

  .lp-note .gp-time { color: var(--ink-3); font: 10px var(--mono); text-align: right; }

  .lp-note .gp-skel { display: none; padding: 6px 9px; }

  .lp-note .gp.is-skeleton .gp-rows { display: none; }

  .lp-note .gp.is-skeleton .gp-skel { display: block; }

  .lp-note .gp-skel-row { display: grid; grid-template-columns: 7px minmax(0,1fr) 44px; gap: 8px; align-items: center; height: 27px; }

  .lp-note .gp-skel-dot, .lp-note .gp-skel-line { border-radius: 3px; background: linear-gradient(90deg, rgba(26,28,31,.055), rgba(26,28,31,.11), rgba(26,28,31,.055)); background-size: 200% 100%; animation: gp-shimmer 1.25s linear infinite; }

  .lp-note .gp-skel-dot { width: 7px; height: 7px; border-radius: 50%; }

  .lp-note .gp-skel-line { height: 8px; }

  .lp-note .gp-skel-line.is-meta { width: 34px; justify-self: end; }

  .lp-note .gp-status { display: flex; align-items: center; gap: 6px; height: 26px; padding: 0 10px; border-top: 1px solid var(--line); background: var(--surface-2); color: var(--ink-3); font-size: 10px; }

  .lp-note .gp-status .live { margin-left: auto; display: inline-flex; align-items: center; gap: 5px; }

  .lp-note .gp-status .live::before { content: ""; width: 5px; height: 5px; border-radius: 50%; background: var(--green); }

  .lp-note .gp-status .busy-text { display: none; color: var(--blue); }

  .lp-note .gp.is-status-loading .busy-text { display: inline; }

  .lp-note .gp-chip { display: none; align-items: center; gap: 5px; height: 18px; padding: 0 6px; border-radius: 5px; background: color-mix(in srgb, var(--blue) 8%, transparent); color: var(--blue); font-size: 10px; }

  .lp-note .gp-chip.is-visible { display: inline-flex; }

  .lp-note .gp-chip::before { content: ""; width: 5px; height: 5px; border-radius: 50%; background: currentColor; animation: gp-pulse 1s ease-in-out infinite; }

  .lp-note .lp-restore { display: grid; grid-template-columns: 1.1fr .9fr; gap: 12px; }

  .lp-note .lp-restore-copy, .lp-note .lp-restore-stage { border: 1px solid var(--line); border-radius: var(--radius); background: var(--surface); padding: 18px; }

  .lp-note .lp-restore-copy h3 { margin: 0 0 8px; font-size: 14px; }

  .lp-note .lp-restore-copy p { margin: 0; color: var(--ink-2); font-size: 12.5px; line-height: 1.7; }

  .lp-note .lp-restore-copy code { font: 11px var(--mono); background: color-mix(in srgb, var(--ink) 5%, transparent); padding: 1px 4px; border-radius: 4px; }

  .lp-note .lp-restore-copy .lp-btn { margin-top: 14px; }

  .lp-note .lp-restore-stage { display: grid; grid-template-columns: 1fr 1fr; gap: 10px; align-items: start; overflow: hidden; }

  .lp-note .lp-restore-item { min-width: 0; }

  .lp-note .lp-restore-label { display: flex; justify-content: space-between; gap: 6px; margin-bottom: 7px; color: var(--ink-2); font-size: 11px; }

  .lp-note .lp-restore-label b { color: var(--ink); }

  .lp-note .lp-pane-wrap { width: 100%; overflow: hidden; border: 1px solid var(--line); border-radius: 8px; background: var(--surface); transition: width .12s linear; }

  .lp-note .lp-pane { width: 100%; padding: 8px; }

  .lp-note .lp-pane.freeze { width: 620px; }

  .lp-note .lp-pane-row { display: grid; grid-template-columns: 12px minmax(0,1fr) 34px; gap: 6px; align-items: center; height: 23px; font-size: 10.5px; }

  .lp-note .lp-pane-dot { width: 6px; height: 6px; border-radius: 50%; background: var(--green); }

  .lp-note .lp-pane-bar { height: 7px; border-radius: 3px; background: color-mix(in srgb, var(--ink) 9%, transparent); }

  .lp-note .lp-pane-bar.short { width: 28px; justify-self: end; }

  .lp-note .lp-pane-wrap.is-moving { border-color: color-mix(in srgb, var(--blue) 55%, transparent); box-shadow: 0 0 0 2px color-mix(in srgb, var(--blue) 10%, transparent); }

  .lp-note .lp-restore-ticker { margin-top: 8px; color: var(--ink-3); font: 10px var(--mono); }

  .lp-note .lp-reco { display: grid; grid-template-columns: 1.1fr .9fr; gap: 12px; }

  .lp-note .lp-reco-card { border: 1px solid var(--line); border-radius: var(--radius); background: var(--surface); padding: 18px; }

  .lp-note .lp-reco-card h3 { margin: 0 0 10px; font-size: 14px; }

  .lp-note .lp-reco-card ol { margin: 0; padding-left: 18px; color: var(--ink-2); font-size: 12.5px; line-height: 1.8; }

  .lp-note .lp-reco-card li::marker { color: var(--ink-3); font-family: var(--mono); }

  .lp-note .lp-reco-card b { color: var(--ink); }

  .lp-note .lp-sources { margin: 10px 0 0; padding: 0; list-style: none; }

  .lp-note .lp-sources li { padding: 7px 0; border-top: 1px solid var(--line); font-size: 11.5px; line-height: 1.55; }

  .lp-note .lp-sources a { color: var(--ink); text-decoration: none; border-bottom: 1px solid var(--line-strong); }

  .lp-note .lp-sources a:hover { border-color: var(--ink); }

  .lp-note .lp-sources span { display: block; color: var(--ink-3); font-size: 10.5px; margin-top: 2px; }

  @keyframes gp-spin { to { transform: rotate(360deg); } }

  @keyframes gp-progress { 0% { transform: translateX(-120%); } 100% { transform: translateX(360%); } }

  @keyframes gp-shimmer { 0% { background-position: 180% 0; } 100% { background-position: -80% 0; } }

  @keyframes gp-pulse { 0%,100% { opacity: .35; transform: scale(.8); } 50% { opacity: 1; transform: scale(1); } }

  @media (max-width: 980px) {

    .lp-note { padding: 22px 14px 48px; }

    .lp-note .lp-hero, .lp-note .lp-section-head { display: block; }

    .lp-note .lp-hero-note { width: auto; margin-top: 18px; }

    .lp-note .lp-findings, .lp-note .lp-variants, .lp-note .lp-restore, .lp-note .lp-reco { grid-template-columns: 1fr; }

    .lp-note .lp-card + .lp-card { border-left: 0; border-top: 1px solid var(--line); }

    .lp-note .lp-hint { width: 100%; margin: 4px 0 0; }

  
}
  @media (prefers-reduced-motion: reduce) {

    .lp-note, .lp-note *, .lp-note *::before, .lp-note *::after { animation-duration: .01ms !important; animation-iteration-count: 1 !important; transition-duration: .01ms !important; }

  
}

</style>
<div class="lp-page">
  <header class="lp-hero">
    <div>
      <p class="lp-kicker">GitPane · Loading UX study · 2026-12-11</p>
      <h1>加载态不是<br>“每次都画一排骨架”</h1>
      <p class="lp-sub">同一个刷新动作，用户需要的是“系统还活着”，不是整块内容重新长出来。下面四种做法可以同时播放，直接比较哪种最不像闪屏。</p>
    </div>
    <div class="lp-hero-note">
      <b>先看结论</b>
      首次进入、确实没有内容时才用骨架；刷新、切回、最小化恢复都应保留旧内容，只给轻量状态。少于 1 秒的操作最好完全不显示加载态。
    </div>
  </header>

  <section class="lp-section">
    <div class="lp-section-head">
      <h2>主流怎么分工</h2>
      <p>NN/g + GitHub Primer 的共同点</p>
    </div>
    <div class="lp-findings">
      <article class="lp-finding">
        <span class="num">01</span>
        <h3>首次加载：骨架只在“没有内容”时出现</h3>
        <p>骨架的作用是提前告诉用户页面结构，适合整页第一次进入；它不是刷新动画。已经有内容时把内容抽走，会制造第二次“页面加载”的错觉。</p>
        <small>NN/g：骨架屏用于 full-page loads；快速闪烁反而让人跟不上。</small>
      </article>
      <article class="lp-finding">
        <span class="num">02</span>
        <h3>1 秒内：不要给加载指示</h3>
        <p>Git 状态、diff、提交列表大多数都在几百毫秒内返回。低于 1 秒还闪一下 spinner 或骨架，产品会显得更慢。</p>
        <small>GitHub Primer：less than 1 second — don’t show a loading state.</small>
      </article>
      <article class="lp-finding">
        <span class="num">03</span>
        <h3>刷新/恢复：旧内容不动，状态靠近内容</h3>
        <p>桌面 Git 工具通常保留列表，只在标题栏、刷新按钮或状态栏显示活动。内容不位移，用户就不会觉得“整块闪了一下”。</p>
        <small>Primer：loading indicator 应靠近它替代的内容，避免 layout shift。</small>
      </article>
    </div>
  </section>

  <section class="lp-section lp-lab">
    <div class="lp-section-head">
      <h2>四种做法，同一个 700ms 刷新</h2>
      <p>点一次，四个面板同时开始</p>
    </div>
    <div class="lp-toolbar">
      <span class="lp-toolbar-label">模拟</span>
      <button class="lp-btn is-primary" type="button" data-run="700">刷新 700ms</button>
      <button class="lp-btn" type="button" data-run="2600">慢速 2.6s</button>
      <button class="lp-btn" type="button" data-run="reset">重置</button>
      <span class="lp-hint">A 是当前实现；D 是“防闪”推荐起点。</span>
    </div>
    <div class="lp-variants">
      <article class="lp-card">
        <div class="lp-card-head">
          <h3 class="lp-card-title">A. 整块骨架替换 <span class="lp-tag now">当前</span></h3>
        </div>
        <p class="lp-card-desc"><b>问题不在骨架本身，而在“每次刷新都重播”。</b>列表被抽走，内容和滚动位置一起消失，视觉上就是闪一下。</p>
        <div class="gp" data-variant="skeleton">
          <div class="gp-head">
            <span class="gp-branch"><svg viewBox="0 0 16 16" width="12" height="12" fill="none" stroke="currentColor" stroke-width="1.4"><circle cx="5" cy="3.6" r="1.7"/><circle cx="5" cy="12.4" r="1.7"/><circle cx="11" cy="6.2" r="1.7"/><path d="M5 5.3v5.4M6.7 6.2h1.8c1.3 0 2.5 1.1 2.5 2.5v2.1"/></svg><span class="gp-repo">gitpane</span><span class="gp-sep">/</span><span>main</span></span>
            <span class="gp-actions"><span class="gp-icon" data-spin><svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4"><path d="M13 7a5 5 0 1 1-1.5-3.5"/><path d="M13 2.8V7H8.8"/></svg></span></span>
          </div>
          <div class="gp-tabs"><span class="gp-tab is-active">更改 <span class="gp-tab-count">16</span></span><span class="gp-tab">历史记录</span></div>
          <div class="gp-progress"></div>
          <div class="gp-body">
            <div class="gp-rows">
              <div class="gp-row"><i class="gp-dot"></i><span class="gp-subject">feat(财务): 接入真实账单接口</span><span class="gp-time">18 小时</span></div>
              <div class="gp-row"><i class="gp-dot is-gold"></i><span class="gp-subject">fix(监控): 修正折线图空值</span><span class="gp-time">1 天</span></div>
              <div class="gp-row"><i class="gp-dot is-red"></i><span class="gp-subject">style(菜单): 接入新图标</span><span class="gp-time">6 天</span></div>
              <div class="gp-row"><i class="gp-dot"></i><span class="gp-subject">refactor(订单): 拆分详情弹窗</span><span class="gp-time">13 天</span></div>
              <div class="gp-row"><i class="gp-dot is-gold"></i><span class="gp-subject">Merge branch 'ai_learn/develop'</span><span class="gp-time">14 天</span></div>
              <div class="gp-row"><i class="gp-dot"></i><span class="gp-subject">build(构建): 忽略本地开发目录</span><span class="gp-time">15 天</span></div>
            </div>
            <div class="gp-skel">
              <div class="gp-skel-row"><span class="gp-skel-dot"></span><span class="gp-skel-line"></span><span class="gp-skel-line is-meta"></span></div>
              <div class="gp-skel-row"><span class="gp-skel-dot"></span><span class="gp-skel-line"></span><span class="gp-skel-line is-meta"></span></div>
              <div class="gp-skel-row"><span class="gp-skel-dot"></span><span class="gp-skel-line"></span><span class="gp-skel-line is-meta"></span></div>
              <div class="gp-skel-row"><span class="gp-skel-dot"></span><span class="gp-skel-line"></span><span class="gp-skel-line is-meta"></span></div>
              <div class="gp-skel-row"><span class="gp-skel-dot"></span><span class="gp-skel-line"></span><span class="gp-skel-line is-meta"></span></div>
              <div class="gp-skel-row"><span class="gp-skel-dot"></span><span class="gp-skel-line"></span><span class="gp-skel-line is-meta"></span></div>
              <div class="gp-skel-row"><span class="gp-skel-dot"></span><span class="gp-skel-line"></span><span class="gp-skel-line is-meta"></span></div>
              <div class="gp-skel-row"><span class="gp-skel-dot"></span><span class="gp-skel-line"></span><span class="gp-skel-line is-meta"></span></div>
            </div>
          </div>
          <div class="gp-status"><span>16 项未提交</span><span class="live">无后台监听</span></div>
        </div>
      </article>

      <article class="lp-card">
        <div class="lp-card-head">
          <h3 class="lp-card-title">B. 保留内容 + 顶部进度条 <span class="lp-tag best">稳</span></h3>
        </div>
        <p class="lp-card-desc"><b>内容、滚动位置、选中项全部不动。</b>只在列表顶部出现 2px 的 indeterminate 线，适合 1–3 秒的刷新。</p>
        <div class="gp" data-variant="topbar">
          <div class="gp-head">
            <span class="gp-branch"><svg viewBox="0 0 16 16" width="12" height="12" fill="none" stroke="currentColor" stroke-width="1.4"><circle cx="5" cy="3.6" r="1.7"/><circle cx="5" cy="12.4" r="1.7"/><circle cx="11" cy="6.2" r="1.7"/><path d="M5 5.3v5.4M6.7 6.2h1.8c1.3 0 2.5 1.1 2.5 2.5v2.1"/></svg><span class="gp-repo">gitpane</span><span class="gp-sep">/</span><span>main</span></span>
            <span class="gp-actions"><span class="gp-icon" data-spin><svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4"><path d="M13 7a5 5 0 1 1-1.5-3.5"/><path d="M13 2.8V7H8.8"/></svg></span></span>
          </div>
          <div class="gp-tabs"><span class="gp-tab is-active">更改 <span class="gp-tab-count">16</span></span><span class="gp-tab">历史记录</span></div>
          <div class="gp-progress"></div>
          <div class="gp-body">
            <div class="gp-rows">
              <div class="gp-row"><i class="gp-dot"></i><span class="gp-subject">feat(财务): 接入真实账单接口</span><span class="gp-time">18 小时</span></div>
              <div class="gp-row"><i class="gp-dot is-gold"></i><span class="gp-subject">fix(监控): 修正折线图空值</span><span class="gp-time">1 天</span></div>
              <div class="gp-row"><i class="gp-dot is-red"></i><span class="gp-subject">style(菜单): 接入新图标</span><span class="gp-time">6 天</span></div>
              <div class="gp-row"><i class="gp-dot"></i><span class="gp-subject">refactor(订单): 拆分详情弹窗</span><span class="gp-time">13 天</span></div>
              <div class="gp-row"><i class="gp-dot is-gold"></i><span class="gp-subject">Merge branch 'ai_learn/develop'</span><span class="gp-time">14 天</span></div>
              <div class="gp-row"><i class="gp-dot"></i><span class="gp-subject">build(构建): 忽略本地开发目录</span><span class="gp-time">15 天</span></div>
            </div>
          </div>
          <div class="gp-status"><span>16 项未提交</span><span class="live">无后台监听</span></div>
        </div>
      </article>

      <article class="lp-card">
        <div class="lp-card-head">
          <h3 class="lp-card-title">C. 刷新图标 + 状态栏 <span class="lp-tag">桌面工具感</span></h3>
        </div>
        <p class="lp-card-desc"><b>最克制，也最像 GitHub Desktop / VS Code。</b>列表完全不动，只在刷新图标和底部状态栏提示“正在刷新”。</p>
        <div class="gp" data-variant="spinner">
          <div class="gp-head">
            <span class="gp-branch"><svg viewBox="0 0 16 16" width="12" height="12" fill="none" stroke="currentColor" stroke-width="1.4"><circle cx="5" cy="3.6" r="1.7"/><circle cx="5" cy="12.4" r="1.7"/><circle cx="11" cy="6.2" r="1.7"/><path d="M5 5.3v5.4M6.7 6.2h1.8c1.3 0 2.5 1.1 2.5 2.5v2.1"/></svg><span class="gp-repo">gitpane</span><span class="gp-sep">/</span><span>main</span></span>
            <span class="gp-actions"><span class="gp-icon" data-spin><svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4"><path d="M13 7a5 5 0 1 1-1.5-3.5"/><path d="M13 2.8V7H8.8"/></svg></span></span>
          </div>
          <div class="gp-tabs"><span class="gp-tab is-active">更改 <span class="gp-tab-count">16</span></span><span class="gp-tab">历史记录</span></div>
          <div class="gp-progress"></div>
          <div class="gp-body">
            <div class="gp-rows">
              <div class="gp-row"><i class="gp-dot"></i><span class="gp-subject">feat(财务): 接入真实账单接口</span><span class="gp-time">18 小时</span></div>
              <div class="gp-row"><i class="gp-dot is-gold"></i><span class="gp-subject">fix(监控): 修正折线图空值</span><span class="gp-time">1 天</span></div>
              <div class="gp-row"><i class="gp-dot is-red"></i><span class="gp-subject">style(菜单): 接入新图标</span><span class="gp-time">6 天</span></div>
              <div class="gp-row"><i class="gp-dot"></i><span class="gp-subject">refactor(订单): 拆分详情弹窗</span><span class="gp-time">13 天</span></div>
              <div class="gp-row"><i class="gp-dot is-gold"></i><span class="gp-subject">Merge branch 'ai_learn/develop'</span><span class="gp-time">14 天</span></div>
              <div class="gp-row"><i class="gp-dot"></i><span class="gp-subject">build(构建): 忽略本地开发目录</span><span class="gp-time">15 天</span></div>
            </div>
          </div>
          <div class="gp-status"><span class="busy-text">正在刷新历史…</span><span>16 项未提交</span><span class="live">无后台监听</span></div>
        </div>
      </article>

      <article class="lp-card">
        <div class="lp-card-head">
          <h3 class="lp-card-title">D. 延迟 250ms 才显示 <span class="lp-tag best">推荐起点</span></h3>
        </div>
        <p class="lp-card-desc"><b>先给操作 250ms 的机会。</b>如果已经完成，就完全不出现加载态；超过 250ms 才显示一个很小的“刷新中”chip。</p>
        <div class="gp" data-variant="delayed">
          <div class="gp-head">
            <span class="gp-branch"><svg viewBox="0 0 16 16" width="12" height="12" fill="none" stroke="currentColor" stroke-width="1.4"><circle cx="5" cy="3.6" r="1.7"/><circle cx="5" cy="12.4" r="1.7"/><circle cx="11" cy="6.2" r="1.7"/><path d="M5 5.3v5.4M6.7 6.2h1.8c1.3 0 2.5 1.1 2.5 2.5v2.1"/></svg><span class="gp-repo">gitpane</span><span class="gp-sep">/</span><span>main</span></span>
            <span class="gp-actions"><span class="gp-chip" data-chip>刷新中</span><span class="gp-icon" data-spin><svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4"><path d="M13 7a5 5 0 1 1-1.5-3.5"/><path d="M13 2.8V7H8.8"/></svg></span></span>
          </div>
          <div class="gp-tabs"><span class="gp-tab is-active">更改 <span class="gp-tab-count">16</span></span><span class="gp-tab">历史记录</span></div>
          <div class="gp-progress"></div>
          <div class="gp-body">
            <div class="gp-rows">
              <div class="gp-row"><i class="gp-dot"></i><span class="gp-subject">feat(财务): 接入真实账单接口</span><span class="gp-time">18 小时</span></div>
              <div class="gp-row"><i class="gp-dot is-gold"></i><span class="gp-subject">fix(监控): 修正折线图空值</span><span class="gp-time">1 天</span></div>
              <div class="gp-row"><i class="gp-dot is-red"></i><span class="gp-subject">style(菜单): 接入新图标</span><span class="gp-time">6 天</span></div>
              <div class="gp-row"><i class="gp-dot"></i><span class="gp-subject">refactor(订单): 拆分详情弹窗</span><span class="gp-time">13 天</span></div>
              <div class="gp-row"><i class="gp-dot is-gold"></i><span class="gp-subject">Merge branch 'ai_learn/develop'</span><span class="gp-time">14 天</span></div>
              <div class="gp-row"><i class="gp-dot"></i><span class="gp-subject">build(构建): 忽略本地开发目录</span><span class="gp-time">15 天</span></div>
            </div>
          </div>
          <div class="gp-status"><span>16 项未提交</span><span class="live">无后台监听</span></div>
        </div>
      </article>
    </div>
  </section>

  <section class="lp-section">
    <div class="lp-section-head">
      <h2>最小化恢复：为什么还会“闪一下”</h2>
      <p>不是只有骨架才会闪，中间视口重排也会</p>
    </div>
    <div class="lp-restore">
      <div class="lp-restore-copy">
        <h3>Windows 恢复动画会经过中间尺寸</h3>
        <p>窗口从最小化恢复时，WebView 可能先拿到 <code>1071px</code>、甚至 <code>35×14</code> 的瞬时视口，再回到真实宽度。若此时重算分栏、列表和详情，就会看到一次“缩一下再弹回”。</p>
        <p style="margin-top:10px">更稳的做法是：恢复期间保留最后稳定布局，等视口稳定 <code>200–300ms</code> 后再排版；刷新数据仍然保留旧内容。</p>
        <button class="lp-btn is-primary" type="button" id="runRestore">播放恢复过程</button>
        <div class="lp-restore-ticker" id="restoreTicker">视口：620px · 稳定</div>
      </div>
      <div class="lp-restore-stage">
        <div class="lp-restore-item">
          <div class="lp-restore-label"><b>跟随中间帧</b><span>内容重排</span></div>
          <div class="lp-pane-wrap" data-pane="follow"><div class="lp-pane" data-pane-inner="follow">
            <div class="lp-pane-row"><i class="lp-pane-dot"></i><span class="lp-pane-bar"></span><span class="lp-pane-bar short"></span></div>
            <div class="lp-pane-row"><i class="lp-pane-dot"></i><span class="lp-pane-bar"></span><span class="lp-pane-bar short"></span></div>
            <div class="lp-pane-row"><i class="lp-pane-dot"></i><span class="lp-pane-bar"></span><span class="lp-pane-bar short"></span></div>
            <div class="lp-pane-row"><i class="lp-pane-dot"></i><span class="lp-pane-bar"></span><span class="lp-pane-bar short"></span></div>
            <div class="lp-pane-row"><i class="lp-pane-dot"></i><span class="lp-pane-bar"></span><span class="lp-pane-bar short"></span></div>
          </div></div>
        </div>
        <div class="lp-restore-item">
          <div class="lp-restore-label"><b>冻结布局</b><span>保持稳定</span></div>
          <div class="lp-pane-wrap" data-pane="freeze"><div class="lp-pane freeze" data-pane-inner="freeze">
            <div class="lp-pane-row"><i class="lp-pane-dot"></i><span class="lp-pane-bar"></span><span class="lp-pane-bar short"></span></div>
            <div class="lp-pane-row"><i class="lp-pane-dot"></i><span class="lp-pane-bar"></span><span class="lp-pane-bar short"></span></div>
            <div class="lp-pane-row"><i class="lp-pane-dot"></i><span class="lp-pane-bar"></span><span class="lp-pane-bar short"></span></div>
            <div class="lp-pane-row"><i class="lp-pane-dot"></i><span class="lp-pane-bar"></span><span class="lp-pane-bar short"></span></div>
            <div class="lp-pane-row"><i class="lp-pane-dot"></i><span class="lp-pane-bar"></span><span class="lp-pane-bar short"></span></div>
          </div></div>
        </div>
      </div>
    </div>
  </section>

  <section class="lp-section">
    <div class="lp-section-head">
      <h2>落到 GitPane 的建议</h2>
      <p>把“首次进入”和“刷新/恢复”彻底分开</p>
    </div>
    <div class="lp-reco">
      <div class="lp-reco-card">
        <h3>推荐组合</h3>
        <ol>
          <li><b>首次进入：</b>保留一个安静的空壳，最多一条顶部进度线；不要再画 4 行仓库 + 6 行文件。</li>
          <li><b>刷新/切回：</b>保留当前列表和滚动位置，只让刷新图标转、状态栏写“正在刷新”。</li>
          <li><b>低于 250ms：</b>什么都不显示，避免指示器闪一下又消失。</li>
          <li><b>最小化恢复：</b>忽略瞬时小视口，等稳定 200–300ms 再提交分栏/列表宽度。</li>
          <li><b>真正换仓库：</b>才允许骨架，因为此时内容确实不属于当前上下文。</li>
        </ol>
      </div>
      <div class="lp-reco-card">
        <h3>参考</h3>
        <ul class="lp-sources">
          <li><a href="https://www.nngroup.com/articles/skeleton-screens/" target="_blank" rel="noreferrer">NN/g · Skeleton Screens 101</a><span>骨架用于 full-page loads；少于 1 秒不要用；动画可能令人烦躁。</span></li>
          <li><a href="https://www.nngroup.com/articles/response-times-3-important-limits/" target="_blank" rel="noreferrer">NN/g · Response Times: The 3 Important Limits</a><span>0.1s 瞬时、1s 保持思路、10s 保持注意力。</span></li>
          <li><a href="https://primer.style/design/ui-patterns/loading" target="_blank" rel="noreferrer">GitHub Primer · Loading</a><span>&lt;1s 不显示；1–3s indeterminate；指示器靠近内容，避免 layout shift。</span></li>
          <li><a href="https://web.dev/articles/stale-while-revalidate" target="_blank" rel="noreferrer">web.dev · stale-while-revalidate</a><span>先显示缓存内容，再后台更新；对应到 UI 就是“旧内容不动，静默刷新”。</span></li>
        </ul>
      </div>
    </div>
  </section>
</div>
<script>
  const cards = Array.from(document.querySelectorAll('.gp'));
  const timers = new Map();
  function clearCard(card) {
    const id = card.dataset.variant;
    const current = timers.get(id);
    if (current) {
      current.forEach((timer) => clearTimeout(timer));
      timers.delete(id);
    }
    card.classList.remove('is-loading', 'is-skeleton', 'is-status-loading');
    card.querySelector('[data-spin]')?.classList.remove('is-spinning');
    card.querySelector('[data-chip]')?.classList.remove('is-visible');
  }
  function reset() {
    cards.forEach(clearCard);
  }
  function runCard(card, duration) {
    clearCard(card);
    const variant = card.dataset.variant;
    const timersForCard = [];
    timers.set(variant, timersForCard);
    if (variant === 'skeleton') {
      card.classList.add('is-skeleton');
      card.classList.add('is-loading');
    }
    if (variant === 'topbar') {
      card.classList.add('is-loading');
      card.querySelector('[data-spin]')?.classList.add('is-spinning');
    }
    if (variant === 'spinner') {
      card.classList.add('is-status-loading');
      card.querySelector('[data-spin]')?.classList.add('is-spinning');
    }
    if (variant === 'delayed') {
      card.querySelector('[data-spin]')?.classList.add('is-spinning');
      timersForCard.push(setTimeout(() => {
        card.classList.add('is-loading');
        card.querySelector('[data-chip]')?.classList.add('is-visible');
      }, 250));
    }
    timersForCard.push(setTimeout(() => clearCard(card), duration));
  }
  document.querySelectorAll('[data-run]').forEach((button) => {
    button.addEventListener('click', () => {
      const value = button.dataset.run;
      if (value === 'reset') {
        reset();
        return;
      }
      const duration = Number(value);
      cards.forEach((card) => runCard(card, duration));
    });
  });
  reset();
  const autoPlay = Number(new URLSearchParams(location.search).get('play') || 0);
  if (autoPlay) {
    setTimeout(() => document.querySelector('[data-run="' + autoPlay + '"]')?.click(), 350);
  }

  const paneFollow = document.querySelector('[data-pane="follow"]');
  const paneFreeze = document.querySelector('[data-pane="freeze"]');
  const ticker = document.getElementById('restoreTicker');
  const restoreButton = document.getElementById('runRestore');
  let restoreBusy = false;
  const wait = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
  async function setWidth(width) {
    paneFollow.style.width = width + '%';
    paneFreeze.style.width = width + '%';
    ticker.textContent = '视口：' + Math.round(width * 6.2) + 'px · ' + (width === 100 ? '稳定' : '中间帧');
  }
  restoreButton.addEventListener('click', async () => {
    if (restoreBusy) return;
    restoreBusy = true;
    restoreButton.disabled = true;
    paneFollow.classList.add('is-moving');
    paneFreeze.classList.add('is-moving');
    await setWidth(100);
    await wait(220);
    await setWidth(68);
    await wait(220);
    await setWidth(100);
    await wait(340);
    paneFollow.classList.remove('is-moving');
    paneFreeze.classList.remove('is-moving');
    restoreButton.disabled = false;
    restoreBusy = false;
    ticker.textContent = '视口：620px · 稳定';
  });
</script>
</div>
