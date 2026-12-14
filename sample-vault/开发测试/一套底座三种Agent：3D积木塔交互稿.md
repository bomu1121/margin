---
id: b62b3d61-7e40-47f2-a866-9ad6418205f3
标题: "一套底座，三种 Agent：3D 积木塔交互稿"
类型: HTML
来源: 本地
作者: 页边笔记
创建日期: 2026-12-02
tags:
  - 领域/技术
  - 主题/制作台
  - 主题/Agent 架构
  - 项目/页边笔记
  - 格式/HTML
---

<div id="en3d">
<style>
#en3d{--fg:#1d1b18;--muted:#6f6a61;--faint:#938b80;--line:#ddd6ca;--card:#fffdf8;--paper:#f5f0e6;--top:#fbf7ef;--front:#f1ebdf;--side:#e4dbcb;--a:#b7791f;--s:rgba(183,121,31,.13);--green:#2f7d4a;--red:#b24a3a;box-sizing:border-box;width:100%;max-width:1120px;margin:0 auto;color:var(--fg);font-family:"Noto Serif SC","Songti SC","STSong",serif}
#en3d *,#en3d *::before,#en3d *::after{box-sizing:border-box}
html.theme-dark #en3d,body.theme-dark #en3d{--fg:#eee8dd;--muted:#b8b0a2;--faint:#8d867a;--line:#3d372e;--card:#171512;--paper:#100f0d;--top:#24211c;--front:#1b1915;--side:#12110e;--a:#e4ad47;--s:rgba(228,173,71,.12);--green:#7fc69a;--red:#e08371}
@media(prefers-color-scheme:dark){html:not(.theme-light) #en3d{--fg:#eee8dd;--muted:#b8b0a2;--faint:#8d867a;--line:#3d372e;--card:#171512;--paper:#100f0d;--top:#24211c;--front:#1b1915;--side:#12110e;--a:#e4ad47;--s:rgba(228,173,71,.12);--green:#7fc69a;--red:#e08371}}
#en3d .hero{display:flex;align-items:flex-end;justify-content:space-between;gap:20px;margin-bottom:14px}
#en3d .eyebrow{color:var(--a);font-family:system-ui,sans-serif;font-size:10px;letter-spacing:.14em;text-transform:uppercase}
#en3d h1{margin:7px 0 8px;font-size:clamp(32px,5vw,50px);font-weight:400;letter-spacing:-.045em;line-height:1.05}
#en3d .lead{max-width:760px;margin:0;color:var(--muted);font-size:14px;line-height:1.75}
#en3d .lead b{color:var(--fg);font-weight:600}
#en3d .chips{display:flex;flex-wrap:wrap;gap:6px;margin-top:11px}
#en3d .chips span{padding:3px 8px;border:1px solid var(--line);border-radius:999px;background:var(--card);color:var(--muted);font-family:system-ui,sans-serif;font-size:10px}
#en3d .passport{flex:none;min-width:172px;padding:10px 12px;border:1px solid var(--line);border-radius:12px;background:var(--card)}
#en3d .ptop{display:flex;align-items:center;gap:6px;padding-bottom:7px;border-bottom:1px solid var(--line);color:var(--muted);font-family:system-ui,sans-serif;font-size:10px}
#en3d .ptop i{width:6px;height:6px;border-radius:50%;background:var(--green);box-shadow:0 0 0 3px rgba(47,125,74,.14)}
#en3d .pgrid{display:grid;grid-template-columns:1fr 1fr;gap:6px 12px;padding-top:7px}
#en3d .pgrid b{display:block;font-family:ui-monospace,monospace;font-size:13px;font-weight:500}
#en3d .pgrid small{display:block;margin-top:1px;color:var(--faint);font-family:system-ui,sans-serif;font-size:8.5px}
#en3d .tabs{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:8px;margin:13px 0 12px}
#en3d .tab{display:grid;grid-template-columns:28px minmax(0,1fr) auto;gap:9px;align-items:center;min-height:62px;padding:9px 11px;border:1px solid var(--line);border-radius:12px;background:var(--card);color:var(--fg);text-align:left;cursor:pointer;transition:border-color .2s,background .2s,transform .2s}
#en3d .tab:hover{transform:translateY(-1px);border-color:var(--faint)}
#en3d .tab[aria-selected="true"]{border-color:var(--a);background:var(--s)}
#en3d .tab.ref{border-style:dashed}
#en3d .ticon{display:grid;place-items:center;width:27px;height:27px;border:1px solid var(--line);border-radius:8px;background:var(--paper);color:var(--muted);font-family:system-ui,sans-serif;font-size:13px}
#en3d .tab[aria-selected="true"] .ticon{border-color:var(--a);color:var(--a);background:var(--s)}
#en3d .tc{display:grid;gap:2px;min-width:0}
#en3d .tc b{font-family:system-ui,sans-serif;font-size:12px;font-weight:500}
#en3d .tc small{color:var(--muted);font-family:system-ui,sans-serif;font-size:9px}
#en3d .tc em{overflow:hidden;color:var(--muted);font-size:10px;font-style:normal;text-overflow:ellipsis;white-space:nowrap}
#en3d .tn{display:grid;justify-items:end;gap:2px;color:var(--faint);font-family:system-ui,sans-serif;font-size:8.5px;white-space:nowrap}
#en3d .tn b{color:var(--a);font-family:ui-monospace,monospace;font-size:10.5px;font-weight:500}
#en3d .tab.ref .tn b{color:var(--faint)}
#en3d .main{display:grid;grid-template-columns:260px minmax(0,1fr);gap:12px;align-items:start}
#en3d .feed{padding:12px 13px 10px;border:1px solid var(--line);border-top:2px solid var(--a);border-radius:13px;background:var(--card);box-shadow:0 12px 28px rgba(38,29,17,.05)}
#en3d .fh{display:flex;align-items:flex-start;justify-content:space-between;gap:8px;padding-bottom:7px;border-bottom:1px solid var(--line)}
#en3d .fh span{display:block;color:var(--faint);font-family:system-ui,sans-serif;font-size:8px;letter-spacing:.12em;text-transform:uppercase}
#en3d .fh b{display:block;margin-top:2px;font-size:15px;font-weight:400}
#en3d .badge{flex:none;margin-top:1px;padding:2px 5px;border:1px solid var(--a);border-radius:999px;background:var(--s);color:var(--a);font-family:system-ui,sans-serif;font-size:8px;white-space:nowrap}
#en3d .badge.n{border-color:var(--line);background:var(--paper);color:var(--muted)}
#en3d .steps{display:grid;margin-top:4px}
#en3d .steps.g{grid-template-columns:1fr 1fr;gap:0 8px}
#en3d .step{position:relative;display:grid;grid-template-columns:18px minmax(0,1fr);gap:7px;align-items:start;padding:5px 0}
#en3d .step:not(:last-child)::after{content:"";position:absolute;left:8px;top:23px;bottom:-1px;width:1px;background:var(--line)}
#en3d .steps.g .step::after{display:none}
#en3d .dot{position:relative;z-index:1;display:grid;place-items:center;width:16px;height:16px;border:1px solid var(--line);border-radius:50%;background:var(--card);color:var(--faint);font-family:ui-monospace,monospace;font-size:8px}
#en3d .step.key .dot{border-color:var(--a);background:var(--s);color:var(--a)}
#en3d .sc{display:grid;gap:1px;min-width:0}
#en3d .sc b{font-family:system-ui,sans-serif;font-size:10px;font-weight:500;line-height:1.3}
#en3d .sc small{color:var(--muted);font-size:9px;line-height:1.45}
#en3d .gate{display:flex;align-items:center;gap:5px;margin-top:5px;padding-top:5px;border-top:1px dashed var(--line);color:var(--muted);font-family:system-ui,sans-serif;font-size:8px;line-height:1.3}
#en3d .gate span{font-size:7px;letter-spacing:.08em;text-transform:uppercase}
#en3d .gate b{color:var(--a);font-size:8.5px;font-weight:500}
#en3d .gate i{margin-left:auto;color:var(--a);font-size:11px;font-style:normal}
#en3d .refc{margin-top:5px;padding:7px 8px;border:1px solid var(--line);border-radius:7px;background:var(--paper)}
#en3d .refc.ghost{border-style:dashed;opacity:.72}
#en3d .refc b{display:block;color:var(--muted);font-family:system-ui,sans-serif;font-size:9.5px;font-weight:500}
#en3d .refc small{display:block;margin-top:2px;color:var(--faint);font-size:9px;line-height:1.45}
#en3d .strike{text-decoration:line-through;text-decoration-color:color-mix(in srgb,var(--red) 55%,transparent)}
#en3d .stagewrap{min-width:0}
#en3d .sh{display:flex;align-items:baseline;justify-content:space-between;gap:8px;margin:0 0 7px 4px}
#en3d .sh span{color:var(--faint);font-family:system-ui,sans-serif;font-size:8.5px;letter-spacing:.1em;text-transform:uppercase}
#en3d .sh b{font-size:17px;font-weight:400}
#en3d .box{position:relative;aspect-ratio:760/430;overflow:hidden;border:1px solid var(--line);border-radius:16px;background:radial-gradient(560px 330px at 55% 45%,var(--s),transparent 70%),linear-gradient(180deg,color-mix(in srgb,var(--card) 85%,var(--paper)),var(--paper))}
#en3d #scene{display:block;width:100%;height:100%;touch-action:none;cursor:grab;user-select:none}
#en3d #scene.drag{cursor:grabbing}
#en3d .tools{position:absolute;right:10px;top:10px;display:flex;gap:5px}
#en3d .tools button{height:25px;padding:0 8px;border:1px solid var(--line);border-radius:7px;background:color-mix(in srgb,var(--card) 88%,transparent);color:var(--muted);font-family:system-ui,sans-serif;font-size:9px;cursor:pointer}
#en3d .tools button:hover{color:var(--fg);border-color:var(--faint)}
#en3d .hint{position:absolute;left:12px;bottom:9px;color:var(--faint);font-family:system-ui,sans-serif;font-size:8.5px;pointer-events:none}
#en3d .loopstrip{display:none;flex-wrap:wrap;align-items:center;gap:5px;margin-top:8px;padding:7px 9px;border:1px solid var(--line);border-radius:9px;background:var(--card);color:var(--muted);font-family:system-ui,sans-serif;font-size:9px}
#en3d .loopstrip i{color:var(--a);font-style:normal}
#en3d .layers{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));margin-top:8px;border:1px solid var(--line);border-radius:10px;background:var(--card);overflow:hidden}
#en3d .layer{display:grid;grid-template-columns:24px minmax(0,1fr) auto;gap:7px;align-items:center;padding:7px 9px;border:0;border-bottom:1px solid var(--line);background:transparent;color:var(--fg);text-align:left;cursor:pointer}
#en3d .layer:nth-child(odd){border-right:1px solid var(--line)}
#en3d .layer:hover,#en3d .layer.sel{background:var(--s)}
#en3d .layer.ch{border-left:3px solid var(--a)}
#en3d .layer.rf{border-left:2px dashed var(--faint)}
#en3d .layer .no{color:var(--faint);font-family:ui-monospace,monospace;font-size:9px;text-align:right}
#en3d .layer .lc{display:grid;gap:1px;min-width:0}
#en3d .layer .lc b{font-family:system-ui,sans-serif;font-size:10px;font-weight:500}
#en3d .layer .lc small{overflow:hidden;color:var(--muted);font-size:9px;line-height:1.35;text-overflow:ellipsis;white-space:nowrap}
#en3d .layer .tag{padding:1px 5px;border:1px solid var(--line);border-radius:999px;color:var(--muted);font-family:system-ui,sans-serif;font-size:8px;white-space:nowrap}
#en3d .parts{display:flex;flex-wrap:wrap;gap:2px;margin-top:3px}
#en3d .pc{display:inline-flex;align-items:center;gap:2px;max-width:100%;padding:1px 4px;border:1px solid var(--line);border-radius:4px;background:var(--paper);color:var(--muted);font-family:system-ui,sans-serif;font-size:7.5px;line-height:1.45}
#en3d .pc i{flex:none;color:var(--faint);font-family:ui-monospace,monospace;font-style:normal}
#en3d .pc b{overflow:hidden;font-weight:400;text-overflow:ellipsis;white-space:nowrap}
#en3d .pc em{flex:none;padding:0 2px;border-radius:2px;background:var(--s);color:var(--a);font-size:6.5px;font-style:normal}
#en3d .pc.is-add{border-color:color-mix(in srgb,var(--green) 36%,var(--line));background:color-mix(in srgb,var(--green) 9%,var(--card));color:color-mix(in srgb,var(--green) 72%,var(--fg))}
#en3d .pc.is-add i{color:var(--green)}
#en3d .pc.is-remove{border-color:color-mix(in srgb,var(--red) 32%,var(--line));background:color-mix(in srgb,var(--red) 6%,var(--card));color:color-mix(in srgb,var(--red) 64%,var(--fg))}
#en3d .pc.is-remove i{color:var(--red)}
#en3d .pc.is-remove b{text-decoration:line-through;text-decoration-color:color-mix(in srgb,var(--red) 48%,transparent)}
#en3d .pc.is-change{border-color:var(--a);background:var(--s);color:var(--a)}
#en3d .pc.is-change i{color:var(--a)}
#en3d .pc.is-ref{border-style:dashed;background:transparent;color:var(--faint)}
#en3d .layer.ch .tag{border-color:var(--a);background:var(--s);color:var(--a)}
#en3d .bottom{display:grid;grid-template-columns:.9fr 2.1fr;gap:12px;margin-top:12px;align-items:start}
#en3d .panel{padding:14px 15px;border:1px solid var(--line);border-radius:14px;background:var(--card);box-shadow:0 12px 28px rgba(38,29,17,.04)}
#en3d .inspect .role{color:var(--faint);font-family:system-ui,sans-serif;font-size:8px;letter-spacing:.12em;text-transform:uppercase}
#en3d .inspect h2{margin:3px 0 0;font-size:24px;font-weight:400;letter-spacing:-.02em;line-height:1.1}
#en3d .inspect .sum{margin:6px 0 0;color:var(--muted);font-size:10.5px;line-height:1.65}
#en3d .inspect .head{display:flex;align-items:flex-start;justify-content:space-between;gap:8px}
#en3d .inspect .count{flex:none;padding:2px 6px;border:1px solid var(--a);border-radius:999px;background:var(--s);color:var(--a);font-family:system-ui,sans-serif;font-size:8px;white-space:nowrap}
#en3d .inspect .sec{margin-top:10px;padding-top:9px;border-top:1px solid var(--line)}
#en3d .inspect .lab{display:flex;justify-content:space-between;gap:8px;color:var(--faint);font-family:system-ui,sans-serif;font-size:8px;letter-spacing:.06em;text-transform:uppercase}
#en3d .inspect .lab b{color:var(--muted);font-weight:500;letter-spacing:0;text-transform:none}
#en3d .inspect h3{display:flex;align-items:center;gap:5px;margin:6px 0 3px;font-family:system-ui,sans-serif;font-size:11.5px;font-weight:500}
#en3d .inspect h3 span{padding:1px 5px;border:1px solid var(--line);border-radius:999px;color:var(--muted);font-size:8px;font-weight:400}
#en3d .inspect h3 span.ch{border-color:var(--a);background:var(--s);color:var(--a)}
#en3d .inspect .val{margin:0;color:var(--muted);font-size:10.5px;line-height:1.6}
#en3d .mchips{display:flex;flex-wrap:wrap;gap:4px;margin-top:6px}
#en3d .mchips button{padding:2px 6px;border:1px solid var(--a);border-radius:5px;background:var(--s);color:var(--a);font-family:system-ui,sans-serif;font-size:8px;cursor:pointer}
#en3d .inspect .note{margin:10px 0 0;padding-top:9px;border-top:1px solid var(--line);color:var(--faint);font-family:system-ui,sans-serif;font-size:8.5px;line-height:1.55}
#en3d .ledger h2{margin:0;font-size:20px;font-weight:400;letter-spacing:-.015em}
#en3d .ledger .sub{margin:3px 0 9px;color:var(--faint);font-family:system-ui,sans-serif;font-size:9px}
#en3d .lgrid{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));border-top:1px solid var(--line)}
#en3d .lcol{padding:9px 12px 0 0}
#en3d .lcol+.lcol{padding-left:12px;border-left:1px solid var(--line)}
#en3d .lcol h3{margin:0 0 5px;color:var(--muted);font-family:system-ui,sans-serif;font-size:9px;font-weight:500;letter-spacing:.08em;text-transform:uppercase}
#en3d .lcol.keep h3{color:var(--green)}
#en3d .lcol.change h3{color:var(--a)}
#en3d .lcol ul{display:grid;gap:3px;margin:0;padding:0;list-style:none}
#en3d .lcol li{position:relative;padding-left:8px;color:var(--muted);font-size:10px;line-height:1.5}
#en3d .lcol li::before{content:"";position:absolute;left:0;top:6px;width:3px;height:3px;border-radius:50%;background:var(--line)}
#en3d .lcol.keep li::before{background:var(--green)}
#en3d .lcol.change li::before{background:var(--a)}
#en3d .lcol.skip li{color:var(--faint);text-decoration:line-through;text-decoration-color:color-mix(in srgb,var(--red) 40%,transparent)}
#en3d .lfoot{display:flex;justify-content:space-between;gap:10px;margin-top:9px;padding-top:7px;border-top:1px solid var(--line);color:var(--faint);font-family:system-ui,sans-serif;font-size:8px}
#en3d .lfoot b{color:var(--muted);font-weight:500}
#en3d .legend{display:flex;gap:10px;margin-top:8px;color:var(--faint);font-family:system-ui,sans-serif;font-size:8px}
#en3d .legend i{display:inline-block;width:6px;height:6px;margin-right:3px;border-radius:50%;vertical-align:1px}
#en3d .legend .i{background:var(--line)}#en3d .legend .c{background:var(--a)}#en3d .legend .r{background:var(--faint)}
#scene .floor line{stroke:var(--line);stroke-width:.6;opacity:.35}
#scene .post{stroke:var(--line);stroke-width:2;opacity:.5}
#scene .base .top{fill:var(--top);stroke:var(--line);stroke-width:.8}
#scene .base .front{fill:var(--front);stroke:var(--line);stroke-width:.7}
#scene .base .side{fill:var(--side);stroke:var(--line);stroke-width:.7}
#scene .slab .top{fill:var(--top);stroke:var(--line);stroke-width:.8;transition:fill .25s,stroke .25s}
#scene .slab .front{fill:var(--front);stroke:var(--line);stroke-width:.7;transition:fill .25s,stroke .25s}
#scene .slab .side{fill:var(--side);stroke:var(--line);stroke-width:.7;transition:fill .25s,stroke .25s}
#scene .slab.ch .top{fill:var(--s);stroke:var(--a);stroke-width:1.2}
#scene .slab.ch .front{fill:var(--a);fill-opacity:.13;stroke:var(--a);stroke-opacity:.35}
#scene .slab.ch .side{fill:var(--a);fill-opacity:.24;stroke:var(--a);stroke-opacity:.3}
#scene .slab.rf .top,#scene .slab.rf .front,#scene .slab.rf .side{stroke:var(--faint);stroke-dasharray:3 3}
#scene .slab.sel{filter:drop-shadow(0 7px 9px rgba(40,28,12,.16))}
#scene .sno{fill:var(--faint);font-family:ui-monospace,monospace;font-size:8px;pointer-events:none}
#scene .slab.ch .sno{fill:var(--a)}
#scene .screw{fill:var(--card);stroke:var(--line);stroke-width:.7}
#scene .lshadow{fill:rgba(0,0,0,.16)}
#scene .lband{fill:var(--s);stroke:var(--a);stroke-width:1}
#scene .ltick{stroke:var(--a);stroke-width:.7;opacity:.35}
#scene .lflow{fill:none;stroke:var(--a);stroke-width:2;stroke-linecap:round;stroke-dasharray:3 9;animation:enflow 2.4s linear infinite}
#scene .larrow{fill:var(--a);opacity:.9}
#scene .hubtop{fill:var(--card);stroke:var(--line);stroke-width:.9}
#scene .hubside{fill:var(--side);stroke:var(--line);stroke-width:.8}
#scene .hubtext{fill:var(--muted);font-family:system-ui,sans-serif;font-size:7px;letter-spacing:.12em}
#scene .node{fill:var(--card);stroke:var(--a);stroke-width:1}
#scene .core{fill:var(--a)}
#scene .trail{fill:var(--a);opacity:.2}
#scene .token{fill:var(--a);filter:drop-shadow(0 0 5px var(--a))}
#scene .link{fill:none;stroke:var(--line);stroke-width:.9;stroke-dasharray:3 5;opacity:.7}
#scene .station{cursor:pointer}
#scene .station rect{fill:var(--card);stroke:var(--line);stroke-width:.8}
#scene .station text{fill:var(--muted);font-family:system-ui,sans-serif;font-size:8px}
#scene .station circle{fill:var(--muted);opacity:.7}
#scene .station.on rect{fill:var(--s);stroke:var(--a)}
#scene .station.on text{fill:var(--a)}
#scene .station.on circle{fill:var(--a);opacity:1}
#scene .mod{stroke-width:.7}
#scene .mod.is-keep{fill:var(--card);stroke:var(--line)}
#scene .mod.is-add{fill:color-mix(in srgb,var(--green) 16%,var(--card));stroke:var(--green)}
#scene .mod.is-remove{fill:color-mix(in srgb,var(--red) 9%,var(--card));stroke:var(--red)}
#scene .mod.is-change{fill:var(--s);stroke:var(--a)}
#scene .mod.is-ref{fill:var(--paper);stroke:var(--faint);stroke-dasharray:2 2}
@keyframes enflow{to{stroke-dashoffset:-24}}
#en3d .empty{color:var(--faint);font-family:system-ui,sans-serif;font-size:9px;line-height:1.5}
@media(max-width:900px){#en3d .main{grid-template-columns:1fr}#en3d .feed{order:-1}#en3d .bottom{grid-template-columns:1fr}}
@media(max-width:860px){#en3d .hero{flex-direction:column;align-items:flex-start}#en3d .passport{width:100%}#en3d .tabs{grid-template-columns:1fr}#en3d .tab{min-height:55px}#en3d .loopstrip{display:flex}#scene .station{display:none}}
@media(max-width:720px){#en3d .layers{grid-template-columns:1fr}#en3d .layer:nth-child(odd){border-right:0}#en3d .lgrid{grid-template-columns:1fr}#en3d .lcol{padding:8px 0 0}#en3d .lcol+.lcol{padding-left:0;border-left:0;border-top:1px solid var(--line)}}
@media(max-width:520px){#en3d h1{font-size:31px}#en3d .lead{font-size:12.5px}#en3d .steps.g{grid-template-columns:1fr}}
@media(prefers-reduced-motion:reduce){#en3d *,#en3d *::before,#en3d *::after{animation-duration:.001ms!important;transition-duration:.001ms!important}}
</style>
<header class="hero">
  <div>
    <div class="eyebrow">制作 / 引擎 · 交互稿</div>
    <h1>一套底座，三种 Agent</h1>
    <p class="lead">ZCode 是参照原型。<b>AI 成稿</b>和<b>技术笔记</b>共用同一座六层积木塔、同一个 Agent 循环；切换时塔不动，只换进料口和几块插件。改层继续拆到层内小部件，新增、移除、替换、继承逐项可见。</p>
    <div class="chips"><span>同一座塔</span><span>同一个环</span><span>只换插件</span><span>Rust 进程内</span></div>
  </div>
  <div class="passport"><div class="ptop"><i></i><span>本地引擎 · 当前可控</span></div><div class="pgrid"><div><b>6</b><small>本地工具</small></div><div><b>100</b><small>回合上限</small></div><div><b>0</b><small>finish 工具</small></div><div><b>1</b><small>Rust 进程</small></div></div></div>
</header>
<nav class="tabs" role="tablist" aria-label="选择要对照的 Agent">
  <button class="tab ref" data-mode="zcode" role="tab" aria-selected="false"><span class="ticon">⌘</span><span class="tc"><b>ZCode Agent</b><small>参照原型</small><em>短提示 · 全工具 · 多回合</em></span><span class="tn"><b>14 个参照部件</b><small>不是模板</small></span></button>
  <button class="tab" data-mode="ai" role="tab" aria-selected="false"><span class="ticon">✎</span><span class="tc"><b>AI 成稿</b><small>模板 A</small><em>校对稿直入 · 无画面准备</em></span><span class="tn"><b>4 层 · +7 −3 ~2</b><small>同一底座</small></span></button>
  <button class="tab" data-mode="tech" role="tab" aria-selected="true"><span class="ticon">▣</span><span class="tc"><b>技术笔记</b><small>模板 B</small><em>先看画面 · 再走同一个 Agent</em></span><span class="tn"><b>3 层 · +7 ~0</b><small>同一底座</small></span></button>
</nav>
<div class="main">
  <aside class="feed" id="feed"></aside>
  <section class="stagewrap">
    <div class="sh"><span>同一套框架 / 六个切面</span><b>Agent 积木</b></div>
    <div class="box"><svg id="scene" viewBox="0 0 760 430" role="img" aria-label="六层 Agent 积木塔与循环飞轮：模型调用、tool_calls、工具执行、观察结果、回到模型"></svg><div class="tools"><button type="button" id="play">暂停循环</button><button type="button" id="reset">复位视角</button></div><div class="hint">拖动旋转 · 点击层查看</div></div>
    <div class="loopstrip"><span>模型调用</span><i>→</i><span>tool_calls</span><i>→</i><span>工具执行</span><i>→</i><span>观察结果</span><i>↺</i><span>回到模型</span></div>
    <div class="layers" id="layers"></div>
  </section>
</div>
<div class="bottom">
  <section class="panel inspect" id="inspect"></section>
  <section class="panel ledger"><h2>ZCode 对照账本</h2><p class="sub">抄了骨架，换了外骨骼，没搬主会话那层壳。</p><div class="lgrid"><div class="lcol keep"><h3>✓ 抄了</h3><ul><li>短系统提示，原样沿用</li><li>原生 tool calling</li><li>多回合；模型不调工具就结束</li><li>写文件产出 note.md</li></ul></div><div class="lcol change"><h3>↗ 改了</h3><ul><li>运行时：Electron / Node → Rust 进程内</li><li>工具：全部工具 → 6 个本地工具</li><li>上下文：收窄到任务 workspace</li><li>产物：Outbox + 成本 + 断点</li></ul></div><div class="lcol skip"><h3>✕ 没抄</h3><ul><li>110KB 主会话提示</li><li>聊天层 / 后续对话</li><li>AGENTS.md / skills 注入体系</li></ul></div></div><div class="lfoot"><span><b>一句话：</b>只保留通用文件代理的骨架，把外骨骼换成制作台自己的零件。</span><span>Rust in-process</span></div></section>
</div>
<div class="legend"><span><i class="i"></i>继承 =</span><span><i class="c"></i>改动 ~</span><span><i class="r"></i>参照 ·</span><span>+ 新增</span><span>− 移除</span></div>
</div>
<script>
(() => {
  const root = document.getElementById('en3d');
  if (!root) return;
  const LAYERS = [
    { key: 'runtime', no: '01', name: '运行时' },
    { key: 'prompt', no: '02', name: '指令' },
    { key: 'loop', no: '03', name: '循环' },
    { key: 'context', no: '04', name: '上下文' },
    { key: 'tools', no: '05', name: '工具' },
    { key: 'output', no: '06', name: '产物' }
  ];
  const MODES = {
    zcode: {
      label: 'ZCode Agent', role: '参照原型', count: '14 个参照部件', signature: 'prompt', changed: [], accent: '#7c756b', soft: 'rgba(124,117,107,.13)',
      summary: '只对照这次写笔记实际跑的 general-purpose 子代理：短提示、全部工具、多回合、文件产出。它不是我们的模板。',
      note: 'ZCode 只作为 reference；主会话 110KB、聊天层、AGENTS/skills 注入都没有搬。',
      layers: { runtime: 'Electron / Node CLI', prompt: 'general-purpose 子代理短提示', loop: '原生 tool calling · 多回合 · 无 finish', context: '任务 + 文件；不继承主会话 110KB', tools: '全部工具 tools:["*"]', output: '写文件，调用方读取' },
      parts: {
        runtime: [{ label: 'Electron / Node 宿主', status: 'ref' }, { label: '本地 CLI 进程', status: 'ref' }],
        prompt: [{ label: 'general-purpose 短提示', status: 'ref' }, { label: '任务直接进入', status: 'ref' }],
        loop: [{ label: '原生 tool calling', status: 'ref' }, { label: '多回合', status: 'ref' }, { label: '无 finish', status: 'ref' }, { label: '不调工具即结束', status: 'ref' }],
        context: [{ label: '任务 + 文件', status: 'ref' }, { label: '不继承 110KB 主会话', status: 'ref' }],
        tools: [{ label: 'tools:["*"] 全部工具', status: 'ref' }, { label: '由模型选择', status: 'ref' }],
        output: [{ label: '写文件 note.md', status: 'ref' }, { label: '调用方读取', status: 'ref' }]
      },
      feed: '<div class="fh"><div><span>参照原型</span><b>只看子代理</b></div><span class="badge n">不是模板</span></div><div class="refc ghost"><b class="strike">主会话 110KB 提示</b><small class="strike">聊天层 / AGENTS / skills 注入</small></div><div class="refc"><b>general-purpose 子代理</b><small>短提示 + tools:["*"] + 多回合 + 文件产出</small></div><div class="gate"><span>任务入口</span><b>任务 + workspace</b><i>→</i></div>'
    },
    ai: {
      label: 'AI 成稿', role: '模板 A', count: '4 层 · +7 −3 ~2', signature: 'context', changed: ['runtime', 'context', 'tools', 'output'], accent: '#2563eb', soft: 'rgba(37,99,235,.12)',
      summary: '把写作交给同一个 Agent。校对稿直接进循环，不再为每个模板写一套新的执行器。',
      note: '校对稿直接进 workspace；没有画面识别，也没有 AGENTS/skills 注入。进入 Agent 后由模型自己决定读什么、写什么。',
      layers: { runtime: 'Rust 进程内 · 无 Node sidecar', prompt: '同一份短提示 + 任务（无 AGENTS / skills 注入）', loop: '同一循环 · 100 回合 / 预算 / 取消', context: 'workspace：material.md + note.md', tools: '6 个本地工具 + 可选 search / MCP', output: 'note.md + Outbox + 成本 / 断点' },
      parts: {
        runtime: [{ label: 'Electron / Node sidecar', status: 'remove' }, { label: 'Rust 进程内', status: 'add' }, { label: '单进程本地引擎', status: 'keep' }],
        prompt: [{ label: '短系统提示', status: 'keep' }, { label: '任务直接进入', status: 'keep' }, { label: '无 AGENTS / skills 注入', status: 'keep' }],
        loop: [{ label: '原生 tool_calls', status: 'keep' }, { label: '观察后回到模型', status: 'keep' }, { label: '100 回合 / 预算 / 取消', status: 'keep' }, { label: '无 finish', status: 'keep' }],
        context: [{ label: '主会话 110KB 提示', status: 'remove' }, { label: '输入收窄至 workspace', status: 'change' }, { label: 'material.md 直入', status: 'add' }, { label: '任务描述', status: 'keep' }],
        tools: [{ label: 'tools:["*"] 全工具', status: 'remove' }, { label: '6 个本地文件工具', status: 'add' }, { label: '可选 search / MCP', status: 'add' }, { label: '原生 tool calling', status: 'keep' }],
        output: [{ label: 'note.md', status: 'add' }, { label: 'Outbox 入库', status: 'add' }, { label: '成本 / 断点', status: 'add' }, { label: '模型自主读写', status: 'change' }]
      },
      feed: '<div class="fh"><div><span>进料</span><b>校对稿直入</b></div><span class="badge n">无画面准备</span></div><div class="steps"><div class="step"><span class="dot">1</span><span class="sc"><b>转写 / 文稿</b><small>声音或已有文字变成可读素材</small></span></div><div class="step key"><span class="dot">2</span><span class="sc"><b>AI 校对</b><small>整理成校对稿；不做画面识别，也不单独跑术语校正</small></span></div><div class="step"><span class="dot">3</span><span class="sc"><b>material.md</b><small>校对稿直接进 workspace；模型自己决定读什么、写什么</small></span></div></div><div class="gate"><span>AGENT_NOTE 入口</span><b>material.md</b><i>→</i></div>'
    },
    tech: {
      label: '技术笔记', role: '模板 B', count: '3 层 · +7 ~0', signature: 'context', changed: ['prompt', 'context', 'output'], accent: '#b7791f', soft: 'rgba(183,121,31,.13)',
      summary: '先把画面变成证据，再交给同一个 Agent 成稿。画面工具固定在链路里，不交给模型。',
      note: '画面识别、术语校正、校对都在 agent_note 之前完成；进入 Agent 后仍是同一套 6 个文件工具和同一个循环。',
      layers: { runtime: 'Rust 进程内 · 同一引擎', prompt: 'TECHNICAL_NOTE 技术写作', loop: '同一循环；画面工具不在循环里', context: '转写 + 画面 OCR 证据 + 术语 / 校对', tools: '同一 6 个文件工具（画面工具在外）', output: 'note.md + 技术校验 + 类型: 技术笔记' },
      parts: {
        runtime: [{ label: 'Rust 进程内', status: 'keep' }, { label: '无 Node sidecar', status: 'keep' }, { label: '同一引擎', status: 'keep' }],
        prompt: [{ label: 'TECHNICAL_NOTE 写作契约', status: 'add' }, { label: '短系统提示', status: 'keep' }, { label: '任务直接进入', status: 'keep' }],
        loop: [{ label: '同一循环', status: 'keep' }, { label: '原生 tool_calls', status: 'keep' }, { label: '100 回合 / 预算 / 取消', status: 'keep' }, { label: '无 finish', status: 'keep' }],
        context: [{ label: '转写稿', status: 'add', phase: 'pre' }, { label: '画面 OCR 证据', status: 'add', phase: 'pre' }, { label: '术语校正', status: 'add', phase: 'pre' }, { label: '校对稿', status: 'add', phase: 'pre' }, { label: 'workspace 沙箱', status: 'keep' }],
        tools: [{ label: '6 个本地文件工具', status: 'keep' }, { label: '可选 search / MCP', status: 'keep' }, { label: '画面工具固定在链路外', status: 'keep' }, { label: '原生 tool_calls', status: 'keep' }],
        output: [{ label: '技术校验', status: 'add' }, { label: '类型：技术笔记', status: 'add' }, { label: 'note.md', status: 'keep' }, { label: 'Outbox / 成本 / 断点', status: 'keep' }]
      },
      feed: '<div class="fh"><div><span>进入 Agent 前</span><b>画面准备链</b></div><span class="badge">不占回合</span></div><div class="steps g"><div class="step"><span class="dot">1</span><span class="sc"><b>转写</b><small>声音 → 可校对文字</small></span></div><div class="step key"><span class="dot">2</span><span class="sc"><b>画面识别</b><small>PySceneDetect + RapidOCR</small></span></div><div class="step"><span class="dot">3</span><span class="sc"><b>术语校正</b><small>词表纠正，保留待确认</small></span></div><div class="step"><span class="dot">4</span><span class="sc"><b>校对</b><small>整理成校对稿</small></span></div></div><div class="gate"><span>AGENT_NOTE 入口</span><b>校对稿 + OCR</b><i>→</i></div>'
    }
  };
  const st = { mode: 'tech', selected: 'context', view: { yaw: -34, pitch: 30 }, playing: true, angle: 300, last: 0, dragged: false };
  const STAGE = { ox: 400, oy: 330 };
  const TOWER = { w: 230, d: 130, t: 26, gap: 37, firstZ: 26, baseW: 290, baseD: 200, baseT: 16, baseZ: 2 };
  const LOOP = { cx: -150, cy: -215, r: 72, z: 95, tube: 6 };
  const svg = document.getElementById('scene');
  const feed = document.getElementById('feed');
  const layersEl = document.getElementById('layers');
  const inspect = document.getElementById('inspect');
  let tokenEl = null, trailEl = null;
  const rad = d => d * Math.PI / 180;
  const clamp = (v, a, b) => Math.max(a, Math.min(b, v));
  const pts = a => a.map(p => p.x.toFixed(1) + ',' + p.y.toFixed(1)).join(' ');
  const esc = s => String(s).replace(/[&<>"]/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c]));
  const PM = { keep: '=', add: '+', change: '~', remove: '−', ref: '·' };
  const PN = { keep: '继承', add: '新增', change: '替换', remove: '移除', ref: '参照' };
  const partChips = parts => '<div class="parts">' + (parts || []).map(p => '<span class="pc is-' + p.status + '" title="' + PN[p.status] + '"><i>' + PM[p.status] + '</i><b>' + esc(p.label) + '</b>' + (p.phase === 'pre' ? '<em>前置</em>' : '') + '</span>').join('') + '</div>';
  function project(p, v) {
    const yaw = rad(v.yaw), pitch = rad(v.pitch);
    const x1 = p.x * Math.cos(yaw) - p.y * Math.sin(yaw);
    const y1 = p.x * Math.sin(yaw) + p.y * Math.cos(yaw);
    return { x: STAGE.ox + x1, y: STAGE.oy - p.z * Math.cos(pitch) - y1 * Math.sin(pitch) };
  }
  function faces(cx, cy, cz, w, d, t, v) {
    const x0 = cx - w / 2, x1 = cx + w / 2, y0 = cy - d / 2, y1 = cy + d / 2, zb = cz - t / 2, zt = cz + t / 2;
    return {
      top: [project({ x: x0, y: y0, z: zt }, v), project({ x: x1, y: y0, z: zt }, v), project({ x: x1, y: y1, z: zt }, v), project({ x: x0, y: y1, z: zt }, v)],
      front: [project({ x: x0, y: y0, z: zb }, v), project({ x: x1, y: y0, z: zb }, v), project({ x: x1, y: y0, z: zt }, v), project({ x: x0, y: y0, z: zt }, v)],
      side: [project({ x: x1, y: y0, z: zb }, v), project({ x: x1, y: y1, z: zb }, v), project({ x: x1, y: y1, z: zt }, v), project({ x: x1, y: y0, z: zt }, v)]
    };
  }
  const layerZ = i => TOWER.firstZ + i * TOWER.gap;
  function lp(deg, r, z, v) { const a = rad(deg); return project({ x: LOOP.cx + r * Math.cos(a), y: LOOP.cy, z: z + r * Math.sin(a) }, v); }
  function lpath(r, z, v) { const a = []; for (let i = 0; i < 72; i++) a.push(lp(360 * i / 72, r, z, v)); return 'M ' + a.map(p => p.x.toFixed(1) + ' ' + p.y.toFixed(1)).join(' L ') + ' Z'; }
  const band = v => lpath(LOOP.r + LOOP.tube, LOOP.z, v) + ' ' + lpath(LOOP.r - LOOP.tube, LOOP.z, v);
  const poly = (a, c) => '<polygon class="' + c + '" points="' + pts(a) + '"/>';
  const mid = a => ({ x: a.reduce((s, p) => s + p.x, 0) / a.length, y: a.reduce((s, p) => s + p.y, 0) / a.length });
  function draw() {
    const v = st.view;
    let o = '<g class="floor">';
    for (let x = -320; x <= 320; x += 80) { const a = project({ x, y: -260, z: 0 }, v), b = project({ x, y: 260, z: 0 }, v); o += '<line x1="' + a.x.toFixed(1) + '" y1="' + a.y.toFixed(1) + '" x2="' + b.x.toFixed(1) + '" y2="' + b.y.toFixed(1) + '"/>'; }
    for (let y = -260; y <= 260; y += 80) { const a = project({ x: -320, y, z: 0 }, v), b = project({ x: 320, y, z: 0 }, v); o += '<line x1="' + a.x.toFixed(1) + '" y1="' + a.y.toFixed(1) + '" x2="' + b.x.toFixed(1) + '" y2="' + b.y.toFixed(1) + '"/>'; }
    o += '</g><ellipse cx="420" cy="348" rx="250" ry="76" fill="rgba(27,24,19,.1)"/>';
    const topZ = layerZ(5) + TOWER.t / 2 + 4;
    [-1, 1].forEach(sx => { const x = sx * (TOWER.w / 2 + 7), y = TOWER.d / 2 + 7, a = project({ x, y, z: 0 }, v), b = project({ x, y, z: topZ }, v); o += '<line class="post" x1="' + a.x.toFixed(1) + '" y1="' + a.y.toFixed(1) + '" x2="' + b.x.toFixed(1) + '" y2="' + b.y.toFixed(1) + '"/>'; });
    const base = faces(0, 0, TOWER.baseZ, TOWER.baseW, TOWER.baseD, TOWER.baseT, v);
    o += '<g class="base">' + poly(base.side, 'side') + poly(base.front, 'front') + poly(base.top, 'top') + '</g><g class="tower">';
    LAYERS.forEach((l, i) => {
      const z = layerZ(i), f = faces(0, 0, z, TOWER.w, TOWER.d, TOWER.t, v), c = mid(f.top);
      o += '<g class="slab" data-layer="' + l.key + '">' + poly(f.side, 'side') + poly(f.front, 'front') + poly(f.top, 'top');
      o += '<circle class="screw" cx="' + project({ x: -TOWER.w / 2 + 18, y: -TOWER.d / 2 + 14, z: z + TOWER.t / 2 + 0.4 }, v).x.toFixed(1) + '" cy="' + project({ x: -TOWER.w / 2 + 18, y: -TOWER.d / 2 + 14, z: z + TOWER.t / 2 + 0.4 }, v).y.toFixed(1) + '" r="1.4"/>';
      o += '<circle class="screw" cx="' + project({ x: TOWER.w / 2 - 18, y: -TOWER.d / 2 + 14, z: z + TOWER.t / 2 + 0.4 }, v).x.toFixed(1) + '" cy="' + project({ x: TOWER.w / 2 - 18, y: -TOWER.d / 2 + 14, z: z + TOWER.t / 2 + 0.4 }, v).y.toFixed(1) + '" r="1.4"/>';
      const parts = MODES[st.mode].parts[l.key] || [];
      const moduleGap = 2, moduleSpan = TOWER.w - 34, moduleW = (moduleSpan - moduleGap * (parts.length - 1)) / parts.length, moduleY = -TOWER.d / 2 - 10, moduleZ = z + 1;
      parts.forEach((part, j) => {
        const cx = -moduleSpan / 2 + moduleW / 2 + j * (moduleW + moduleGap);
        const mf = faces(cx, moduleY, moduleZ, moduleW, 14, 10, v), cls = 'mod is-' + part.status;
        o += poly(mf.side, cls) + poly(mf.front, cls) + poly(mf.top, cls);
      });
      o += '<text class="sno" x="' + c.x.toFixed(1) + '" y="' + (c.y + 3).toFixed(1) + '" text-anchor="middle">' + l.no + '</text></g>';
    });
    o += '</g>';
    const hc = project({ x: LOOP.cx, y: LOOP.cy, z: LOOP.z }, v);
    o += '<g class="loop"><path class="lshadow" d="' + band(v) + '" fill-rule="evenodd" transform="translate(7 11)"/><path class="lband" d="' + band(v) + '" fill-rule="evenodd"/>';
    for (let d = 0; d < 360; d += 15) { const a = lp(d, LOOP.r + LOOP.tube - 1, LOOP.z, v), b = lp(d, LOOP.r - LOOP.tube + 1, LOOP.z, v); o += '<line class="ltick" x1="' + a.x.toFixed(1) + '" y1="' + a.y.toFixed(1) + '" x2="' + b.x.toFixed(1) + '" y2="' + b.y.toFixed(1) + '"/>'; }
    o += '<path class="lflow" d="' + lpath(LOOP.r, LOOP.z, v) + '"/>';
    [45, 135, 225, 315].forEach(d => { const p = lp(d, LOOP.r, LOOP.z, v), a = lp(d - 4, LOOP.r, LOOP.z, v), b = lp(d + 4, LOOP.r, LOOP.z, v), len = Math.hypot(b.x - a.x, b.y - a.y) || 1, ux = (b.x - a.x) / len, uy = (b.y - a.y) / len, nx = -uy, ny = ux; o += '<path class="larrow" d="M ' + (p.x + ux * 6).toFixed(1) + ' ' + (p.y + uy * 6).toFixed(1) + ' L ' + (p.x - ux * 3 + nx * 3).toFixed(1) + ' ' + (p.y - uy * 3 + ny * 3).toFixed(1) + ' L ' + (p.x - ux * 3 - nx * 3).toFixed(1) + ' ' + (p.y - uy * 3 - ny * 3).toFixed(1) + ' Z"/>'; });
    o += '<ellipse class="hubside" cx="' + hc.x.toFixed(1) + '" cy="' + (hc.y + 7).toFixed(1) + '" rx="34" ry="13"/><path class="hubside" d="M ' + (hc.x - 34).toFixed(1) + ' ' + (hc.y - 7).toFixed(1) + ' L ' + (hc.x - 34).toFixed(1) + ' ' + (hc.y + 7).toFixed(1) + ' A 34 13 0 0 0 ' + (hc.x + 34).toFixed(1) + ' ' + (hc.y + 7).toFixed(1) + ' L ' + (hc.x + 34).toFixed(1) + ' ' + (hc.y - 7).toFixed(1) + '"/><ellipse class="hubtop" cx="' + hc.x.toFixed(1) + '" cy="' + (hc.y - 7).toFixed(1) + '" rx="34" ry="13"/><text class="hubtext" x="' + hc.x.toFixed(1) + '" y="' + (hc.y - 4).toFixed(1) + '" text-anchor="middle">AGENT</text>';
    const stations = [{ d: -90, n: '模型调用', l: 'prompt' }, { d: 0, n: 'tool_calls', l: 'tools' }, { d: 90, n: '工具执行', l: 'tools' }, { d: 180, n: '观察结果', l: 'context' }];
    stations.forEach(s => {
      const p = lp(s.d, LOOP.r, LOOP.z, v), dx = p.x - hc.x, dy = p.y - hc.y, len = Math.hypot(dx, dy) || 1;
      o += '<ellipse class="node" cx="' + p.x.toFixed(1) + '" cy="' + p.y.toFixed(1) + '" rx="8" ry="5"/><circle class="core" cx="' + p.x.toFixed(1) + '" cy="' + (p.y - 1.5).toFixed(1) + '" r="2"/>';
      const lx = clamp(p.x + dx / len * 34, 42, 718), ly = p.y + dy / len * 28, w = [...s.n].reduce((a, ch) => a + (/[\u4e00-\u9fa5]/.test(ch) ? 9 : 5.4), 0) + 18;
      o += '<g class="station" data-layer="' + s.l + '" transform="translate(' + lx.toFixed(1) + ' ' + ly.toFixed(1) + ')"><rect x="' + (-w / 2).toFixed(1) + '" y="-8" width="' + w.toFixed(1) + '" height="16" rx="8"/><circle cx="' + (-w / 2 + 8).toFixed(1) + '" cy="0" r="2"/><text x="' + (-w / 2 + 13).toFixed(1) + '" y="2.8">' + s.n + '</text></g>';
    });
    const right = lp(0, LOOP.r, LOOP.z, v), left = project({ x: -TOWER.baseW / 2, y: 0, z: TOWER.baseZ + TOWER.baseT / 2 }, v);
    o += '<path class="link" d="M ' + right.x.toFixed(1) + ' ' + right.y.toFixed(1) + ' C ' + (right.x + 25).toFixed(1) + ' ' + right.y.toFixed(1) + ' ' + (left.x - 22).toFixed(1) + ' ' + left.y.toFixed(1) + ' ' + left.x.toFixed(1) + ' ' + left.y.toFixed(1) + '"/><circle class="trail" id="trail" r="2.6"/><circle class="token" id="token" r="4"/></g>';
    svg.innerHTML = o;
    tokenEl = svg.querySelector('#token');
    trailEl = svg.querySelector('#trail');
    updateToken();
    classes();
  }
  function updateToken() {
    if (!tokenEl) return;
    const p = lp(st.angle, LOOP.r, LOOP.z + 2, st.view), t = lp(st.angle - 16, LOOP.r, LOOP.z + 2, st.view);
    tokenEl.setAttribute('cx', p.x.toFixed(1)); tokenEl.setAttribute('cy', p.y.toFixed(1));
    if (trailEl) { trailEl.setAttribute('cx', t.x.toFixed(1)); trailEl.setAttribute('cy', t.y.toFixed(1)); }
  }
  function classes() {
    const m = MODES[st.mode];
    root.style.setProperty('--a', m.accent); root.style.setProperty('--s', m.soft); root.dataset.mode = st.mode;
    svg.querySelectorAll('.slab').forEach(g => { g.classList.toggle('ch', m.changed.includes(g.dataset.layer)); g.classList.toggle('rf', st.mode === 'zcode'); g.classList.toggle('sel', g.dataset.layer === st.selected); });
    svg.querySelectorAll('.station').forEach(g => g.classList.toggle('on', g.dataset.layer === st.selected));
  }
  const tag = k => st.mode === 'zcode' ? '参照' : MODES[st.mode].changed.includes(k) ? '改动' : '继承';
  function chrome() {
    const m = MODES[st.mode];
    document.querySelectorAll('.tab').forEach(t => t.setAttribute('aria-selected', String(t.dataset.mode === st.mode)));
    feed.innerHTML = m.feed;
    layersEl.innerHTML = LAYERS.map(l => {
      const cls = ['layer', st.mode === 'zcode' ? 'rf' : m.changed.includes(l.key) ? 'ch' : '', l.key === st.selected ? 'sel' : ''].join(' ');
      return '<button type="button" class="' + cls + '" data-layer="' + l.key + '"><span class="no">' + l.no + '</span><span class="lc"><b>' + l.name + '</b><small>' + esc(m.layers[l.key]) + '</small>' + partChips(m.parts[l.key]) + '</span><span class="tag">' + tag(l.key) + '</span></button>';
    }).join('');
    const sel = LAYERS.find(l => l.key === st.selected) || LAYERS[0], ch = LAYERS.filter(l => m.changed.includes(l.key));
    const chips = ch.length ? '<div class="mchips">' + ch.map(l => '<button type="button" data-layer="' + l.key + '">' + l.name + '</button>').join('') + '</div>' : '<p class="empty">全部按参照原样展示；这套只作为对照，不是我们的模板。</p>';
    inspect.innerHTML = '<div class="head"><div><div class="role">' + m.role + ' / 当前模板</div><h2>' + m.label + '</h2><p class="sum">' + m.summary + '</p></div><span class="count">' + m.count + '</span></div><div class="sec"><div class="lab"><span>当前切面</span><b>' + sel.no + ' / ' + sel.name + '</b></div><h3>' + sel.name + ' <span class="' + (m.changed.includes(sel.key) ? 'ch' : '') + '">' + tag(sel.key) + '</span></h3><p class="val">' + esc(m.layers[sel.key]) + '</p><div class="lab" style="margin-top:6px"><span>层内部件</span><b>' + (m.parts[sel.key] || []).length + '</b></div>' + partChips(m.parts[sel.key]) + '</div><div class="sec"><div class="lab"><span>这套模板改掉的层</span><b>' + (ch.length || '无') + '</b></div>' + chips + '</div><p class="note">' + m.note + '</p>';
  }
  const select = k => { st.selected = k; classes(); chrome(); };
  const setMode = m => { st.mode = m; st.selected = MODES[m].signature; classes(); chrome(); };
  document.querySelectorAll('.tab').forEach(t => t.addEventListener('click', () => setMode(t.dataset.mode)));
  layersEl.addEventListener('click', e => { const b = e.target.closest('[data-layer]'); if (b) select(b.dataset.layer); });
  inspect.addEventListener('click', e => { const b = e.target.closest('[data-layer]'); if (b) select(b.dataset.layer); });
  svg.addEventListener('click', e => { if (st.dragged) return; const b = e.target.closest('[data-layer]'); if (b) select(b.dataset.layer); });
  let drag = null;
  svg.addEventListener('pointerdown', e => { if (e.target.closest('.station')) return; drag = { x: e.clientX, y: e.clientY, yaw: st.view.yaw, pitch: st.view.pitch }; st.dragged = false; svg.classList.add('drag'); svg.setPointerCapture(e.pointerId); });
  svg.addEventListener('pointermove', e => { if (!drag) return; const dx = e.clientX - drag.x, dy = e.clientY - drag.y; if (Math.hypot(dx, dy) > 4) st.dragged = true; st.view = { yaw: clamp(drag.yaw + dx * .14, -60, -8), pitch: clamp(drag.pitch - dy * .1, 22, 38) }; draw(); });
  function end(e) { if (!drag) return; drag = null; svg.classList.remove('drag'); try { svg.releasePointerCapture(e.pointerId); } catch (_) {} setTimeout(() => { st.dragged = false; }, 0); }
  svg.addEventListener('pointerup', end); svg.addEventListener('pointercancel', end);
  document.getElementById('reset').addEventListener('click', () => { st.view = { yaw: -34, pitch: 30 }; draw(); });
  const play = document.getElementById('play');
  play.addEventListener('click', () => { st.playing = !st.playing; play.textContent = st.playing ? '暂停循环' : '播放循环'; });
  const reduced = window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  if (reduced) { st.playing = false; play.textContent = '播放循环'; }
  function tick(t) { if (st.playing && !reduced && !document.hidden) { if (!st.last) st.last = t; const dt = Math.min(64, t - st.last); st.last = t; st.angle = (st.angle + dt * .045) % 360; updateToken(); } else st.last = 0; requestAnimationFrame(tick); }
  draw(); chrome(); requestAnimationFrame(tick);
})();
</script>
