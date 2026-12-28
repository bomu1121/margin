---
id: "yn-e4aebccd96213f4c8d5ee56c"
标题: "Agent到底怎么选？Codex、Claude Code、Hermes、WorkBuddy一个视频讲清楚"
类型: "视频笔记"
来源: "B站"
作者: "乔巴大战Comfyui"
原始链接: "https://www.bilibili.com/video/BV16yWy6sEhU/?share_source=copy_web&vd_source=5e0d55e45a9f0e44256b7ca35bc7a934"
发布日期: "2026-11-11"
创建日期: "2026-12-06"
tags:
  - "领域/AI"
  - "主题/AI Agent 工具选型"
  - "主题/使用门槛"
---

# 四款 Agent 的选择起点不是能力，而是你过不过得了网络和支付这道硬门槛

作者认为，在 Codex、Claude Code、Hermes、WorkBuddy 之间挑工具，第一步不是比较谁更强，而是先确认自己过不过得了使用门槛。理由是这四款 Agent 工具本身都免费，配置难度这类软门槛各家都在往下压，真正会把“折腾半天”的人筛掉的只有网络和支付这两种硬门槛。最大的限定是这种平列比较本身就不严格：作者自己承认四款放一起并不合适，因为 Hermes 是常驻型，其余三款才是任务型。

## 四款 Agent 都出了桌面端，真正筛人的是网络和支付这两道硬门槛

作者把门槛拆成软硬两种：软门槛是工具配置和上手有多难，硬门槛是要不要魔法、要不要付费、付费难不难。他的提醒是很多人会忽略这一步、直接进入选择阶段，结果很可能是折腾半天才发现自己根本达不到使用门槛，纯浪费时间；而软门槛是四款都在主动解决的问题，硬门槛才是会挡住人的那一道。

软门槛方面，四款目前都有官方桌面端：Claude Code 内置在 Claude Desktop 里，Codex 内置在新版 ChatGPT 桌面端，Hermes Agent 和 WorkBuddy 都提供 Windows 版和 Mac 版官方下载。唯一的例外是 Hermes，桌面端安装过程中需要部署一些环境，虽然整个过程是自动的，但相比其他几款没有那么丝滑。

硬门槛的第一项是网络。Claude Code、Codex、Hermes 都是海外公司开发的 agent 工具，最初的下载和后期使用都要保证网络没有问题；其中 Codex 和 Hermes 对网络的要求没有那么严格，能解决网络就能正常使用，而 Claude Code 因为有严格的风控政策，作者的原话是“对网络要求极高”。WorkBuddy 是腾讯开发的，对网络没有任何要求，只要能正常上网就能正常使用。

硬门槛的第二项是支付，这里作者先给了一个前提：所有的 agent 工具都是免费的。使用中要花钱只有两种可能，一种是正常的，付费的是过程中搭配的模型而不是 agent 本身；另一种是不正常的，用的是非官方 agent 工具，钱被别人收走了，俗称被割韭菜。这四款里一般需要付费的是 Codex 和 Claude Code，Hermes 和 WorkBuddy 绝大多数时候都是免费的。Claude Code 按任务搭配自研模型：简单任务用 Sonnet 系列，复杂任务或强文本任务用 Opus 系列，大型项目用最新的“费博五”（转写如此），其中 Opus 和费博五必须付费，长期使用或频繁调用一般要订阅会员或通过 API 付费。国内用户可以用 Apple ID 加礼品卡，或者谷歌商店加信用卡来解决支付门槛。WorkBuddy 目前免费，内置了一些国产模型，也可以通过 API 调用其他模型但要符合 OpenAI 的相关协议，想深度使用可以订阅会员，这个路数跟字节的豆包有一点类似；因为背后是国内公司，微信和支付宝都能直接扫码支付。

```html
<style>
.ybw{container-type:inline-size;margin:0}
.ybv{
  --ybv-surface:var(--surface,#fff);
  --ybv-paper:var(--paper,#f6f8fa);
  --ybv-ink:var(--ink,#1f2328);
  --ybv-ink-2:var(--ink-2,#57606a);
  --ybv-ink-3:var(--ink-3,#5f6b76);
  --ybv-line:var(--line,#d8dee4);
  --ybv-line-2:var(--line-2,#afb8c1);
  --ybv-blue:var(--blue,#0969da);
  --ybv-gold:var(--gold,#9a6700);
  --ybv-green:var(--green,#1a7f37);
  --ybv-red:var(--red,#cf222e);
  --ybv-accent:var(--ybv-blue);
  --ybv-accent-soft:color-mix(in srgb,var(--ybv-accent) 8%,transparent);
  --ybv-accent-text:color-mix(in srgb,var(--ybv-accent) 70%,var(--ybv-ink));
  --ybv-hair:color-mix(in srgb,var(--ybv-line) 88%,transparent);
  --ybv-sans:"Sora","Noto Sans SC","PingFang SC","Microsoft YaHei",system-ui,sans-serif;
  --ybv-serif:"Newsreader","Noto Serif SC","Songti SC","SimSun",serif;
  --ybv-mono:"Bricolage Grotesque","Cascadia Code",Consolas,"SFMono-Regular",monospace;
  position:relative;
  padding:clamp(16px,2.4cqw,30px) 4px 0;
  border-top:1px solid var(--ybv-ink);
  color:var(--ybv-ink);
  font-family:var(--ybv-sans);
  font-size:15px;
  line-height:1.65;
  text-align:left;
  -webkit-print-color-adjust:exact;
  print-color-adjust:exact;
}
.ybv::before{content:"";position:absolute;left:0;top:-1px;width:clamp(64px,8cqw,104px);height:3px;background:var(--ybv-accent)}
.ybv.is-gold{--ybv-accent:var(--ybv-gold)}
.ybv.is-green{--ybv-accent:var(--ybv-green)}
.ybv.is-red{--ybv-accent:var(--ybv-red)}
.ybv.is-ink{--ybv-accent:var(--ybv-ink-2)}

.ybv-mast{display:grid;grid-template-columns:auto auto minmax(24px,1fr);align-items:center;gap:10px;padding:10px 0 11px;border-bottom:1px solid var(--ybv-hair)}
.ybv-fig{font:600 10.5px/1 var(--ybv-mono);letter-spacing:.16em;color:var(--ybv-ink-3);text-transform:uppercase;white-space:nowrap}
.ybv-kicker{font:600 10.5px/1 var(--ybv-mono);letter-spacing:.16em;color:var(--ybv-accent-text);text-transform:uppercase;white-space:nowrap}
.ybv-mast-rule{height:1px;background:linear-gradient(90deg,color-mix(in srgb,var(--ybv-accent) 38%,transparent),transparent)}

.ybv-head{display:grid;grid-template-columns:minmax(0,1.7fr) minmax(180px,.8fr);gap:clamp(18px,3.2cqw,44px);align-items:end;padding:clamp(18px,2.6cqw,30px) 0 0}
.ybv-head.is-short{grid-template-columns:minmax(0,1fr)}
.ybv-title{margin:0;max-width:23em;font-family:var(--ybv-serif);font-size:clamp(25px,3.1cqw,38px);font-weight:600;line-height:1.32;letter-spacing:-.012em;line-break:strict;word-break:keep-all;overflow-wrap:anywhere;text-wrap:balance}
.ybv-sub{margin:0;padding:10px 0 0;border-top:1px solid var(--ybv-hair);font-size:clamp(13.5px,1.25cqw,15px);line-height:1.68;color:var(--ybv-ink-2);max-width:38ch}
.ybv-sub,.ybv-tl-text,.ybv-step-text,.ybv-layer-text,.ybv-cmp-text,.ybv-cmp-val,.ybv-mx-text,.ybv-bar-label,.ybv-metric-text,.ybv-quote-text{line-break:strict;word-break:normal;word-break:auto-phrase;text-wrap:pretty}
.ybv-title,.ybv-sub{text-wrap:balance}
.ybv-body{margin-top:clamp(20px,2.6cqw,32px)}
.ybv-foot{display:grid;grid-template-columns:auto minmax(0,1fr);gap:10px;margin-top:clamp(16px,2.2cqw,26px);padding:10px 0 0;border-top:1px solid var(--ybv-hair);font-size:12.5px;line-height:1.6;color:var(--ybv-ink-3)}
.ybv-foot::before{content:"注";padding-top:1px;font:600 10.5px/1.4 var(--ybv-mono);letter-spacing:.12em;color:var(--ybv-accent-text)}

.ybv-timeline{display:grid}
.ybv-tl-item{display:grid;grid-template-columns:max-content minmax(0,1fr);gap:16px;padding-bottom:20px;--ybv-dot:var(--ybv-item-accent,var(--ybv-accent))}
.ybv-tl-item:last-child{padding-bottom:0}
.ybv-tl-date{padding-top:2px;text-align:right;font:600 11px/1.45 var(--ybv-mono);letter-spacing:.05em;color:var(--ybv-ink-3);white-space:nowrap}
.ybv-tl-content{position:relative;padding-left:18px}
.ybv-tl-content::before{content:"";position:absolute;left:-1px;top:1px;bottom:-20px;width:1px;background:var(--ybv-hair)}
.ybv-tl-item:last-child .ybv-tl-content::before{bottom:0}
.ybv-tl-dot{position:absolute;left:-5px;top:4px;width:9px;height:9px;border-radius:50%;background:var(--ybv-surface);border:2px solid var(--ybv-dot);box-shadow:0 0 0 3px var(--ybv-accent-soft)}
.ybv-tl-item.is-key .ybv-tl-dot{background:var(--ybv-dot);box-shadow:0 0 0 4px var(--ybv-accent-soft)}
.ybv-tl-item.is-key .ybv-tl-title{color:color-mix(in srgb,var(--ybv-dot) 70%,var(--ybv-ink))}
.ybv-tl-title{font-size:15px;line-height:1.45;font-weight:600;letter-spacing:-.005em}
.ybv-tl-text{margin-top:4px;font-size:14px;line-height:1.68;color:var(--ybv-ink-2)}
.ybv-tl-meta{margin-top:5px;font:600 11px/1.45 var(--ybv-mono);color:var(--ybv-ink-3);letter-spacing:.05em}

.ybv-process{display:grid}
.ybv-step{display:grid;grid-template-columns:30px minmax(0,1fr);gap:14px;position:relative;padding-bottom:18px}
.ybv-step:last-child{padding-bottom:0}
.ybv-step::before{content:"";position:absolute;left:14px;top:30px;bottom:0;width:1px;background:var(--ybv-hair)}
.ybv-step:last-child::before{display:none}
.ybv-step-num{position:relative;z-index:1;width:30px;height:30px;border-radius:2px;background:var(--ybv-accent-soft);color:var(--ybv-accent-text);font:600 11px/30px var(--ybv-mono);text-align:center}
.ybv-step.is-key .ybv-step-num{background:var(--ybv-accent);color:var(--ybv-surface);box-shadow:0 0 0 4px var(--ybv-accent-soft)}
.ybv-step.is-key .ybv-step-title{color:var(--ybv-accent-text)}
.ybv-step-title{font-size:15px;line-height:1.45;font-weight:600;padding-top:4px}
.ybv-step-text{margin-top:6px;font-size:14px;line-height:1.68;color:var(--ybv-ink-2);max-width:38ch}

.ybv-layers{display:grid;gap:0}
.ybv-layer{position:relative;display:grid;grid-template-columns:118px minmax(0,1fr);gap:18px;padding:14px 18px;border-top:1px solid var(--ybv-hair);border-left:3px solid var(--ybv-item-accent,var(--ybv-accent));background:linear-gradient(90deg,color-mix(in srgb,var(--ybv-item-accent,var(--ybv-accent)) 7%,transparent),transparent 58%)}
.ybv-layer:last-child{border-bottom:1px solid var(--ybv-hair)}
.ybv-layer::before{content:attr(data-layer);position:absolute;right:10px;top:8px;font:600 30px/1 var(--ybv-mono);color:color-mix(in srgb,var(--ybv-item-accent,var(--ybv-accent)) 14%,transparent);pointer-events:none}
.ybv-layer-label{padding-top:3px;font:600 11px/1.45 var(--ybv-mono);letter-spacing:.06em;color:color-mix(in srgb,var(--ybv-item-accent,var(--ybv-accent)) 70%,var(--ybv-ink))}
.ybv-layer-title{position:relative;font-size:16px;line-height:1.45;font-weight:600}
.ybv-layer-text{position:relative;margin-top:3px;font-size:14px;line-height:1.68;color:var(--ybv-ink-2);max-width:60ch}

.ybv-compare{display:grid;gap:0}
.ybv-cmp-head{display:grid;grid-template-columns:110px repeat(var(--cols,2),minmax(0,1fr));gap:14px;border-top:2px solid var(--ybv-ink);background:transparent}
.ybv-cmp-corner{position:relative;border-top:2px solid transparent}
.ybv-cmp-corner span{position:absolute;left:2px;top:19px;font:600 10.5px/1.4 var(--ybv-mono);letter-spacing:.12em;color:var(--ybv-ink-3)}
.ybv-cmp-col{--ybv-col-strong:color-mix(in srgb,var(--col-accent,var(--ybv-accent)) 72%,var(--ybv-ink));padding:17px 19px 19px;border-top:2px solid var(--ybv-col-strong);background:linear-gradient(180deg,color-mix(in srgb,var(--col-accent,var(--ybv-accent)) 8%,var(--ybv-surface)),var(--ybv-surface) 78%)}
.ybv-cmp-label{font:600 10.5px/1.4 var(--ybv-mono);letter-spacing:.1em;color:color-mix(in srgb,var(--col-accent,var(--ybv-accent)) 70%,var(--ybv-ink));text-transform:uppercase}
.ybv-cmp-title{margin-top:7px;font-family:var(--ybv-serif);font-size:20px;line-height:1.35;font-weight:600;letter-spacing:-.01em}
.ybv-cmp-text{margin-top:6px;font-size:13.5px;line-height:1.62;color:var(--ybv-ink-2)}
.ybv-cmp-rows{border-top:1px solid var(--ybv-hair)}
.ybv-cmp-row{display:grid;grid-template-columns:110px repeat(var(--cols,2),minmax(0,1fr));gap:14px;align-items:start;padding:10px 0;border-bottom:1px solid var(--ybv-hair)}
.ybv-cmp-row:nth-child(even){background:color-mix(in srgb,var(--ybv-paper) 46%,transparent)}
.ybv-cmp-row:last-child{border-bottom:0}
.ybv-cmp-dim{padding-left:2px;font:600 11px/1.55 var(--ybv-mono);letter-spacing:.04em;color:var(--ybv-ink-3)}
.ybv-cmp-val{font-size:13.5px;line-height:1.6;color:var(--ybv-ink-2);overflow-wrap:anywhere}
.ybv-cmp-narrow{display:none}
.ybv-cmp-card{--ybv-col-strong:color-mix(in srgb,var(--col-accent,var(--ybv-accent)) 72%,var(--ybv-ink));padding:13px 14px;border-left:3px solid var(--ybv-col-strong);background:linear-gradient(90deg,color-mix(in srgb,var(--col-accent,var(--ybv-accent)) 7%,transparent),transparent 72%)}
.ybv-cmp-pair{display:grid;grid-template-columns:82px minmax(0,1fr);gap:8px;padding:5px 0;border-top:1px solid var(--ybv-hair);font-size:13px;line-height:1.55}
.ybv-cmp-pair b{font:600 10.5px/1.55 var(--ybv-mono);color:var(--ybv-ink-3);letter-spacing:.03em}
.ybv-cmp-pair span{color:var(--ybv-ink-2);overflow-wrap:anywhere}

.ybv-matrix{display:grid;grid-template-columns:minmax(0,1fr);grid-template-rows:auto auto 24px;gap:0}
.ybv-mx-axis-y{grid-row:1;grid-column:1;padding:0 0 8px 3px;text-align:left;font:600 10.5px/1.4 var(--ybv-mono);letter-spacing:.08em;color:var(--ybv-ink-3)}
.ybv-mx-grid{grid-row:2;grid-column:1;display:grid;grid-template-columns:1fr 1fr;gap:1px;border:1px solid var(--ybv-hair);background:var(--ybv-hair)}
.ybv-mx-cell{position:relative;min-height:146px;padding:17px 19px;background:var(--ybv-surface);--cell-accent:var(--ybv-accent)}
.ybv-mx-cell:nth-child(1){background:linear-gradient(135deg,color-mix(in srgb,var(--cell-accent) 7%,var(--ybv-surface)),var(--ybv-surface) 72%)}
.ybv-mx-cell:nth-child(2){background:linear-gradient(225deg,color-mix(in srgb,var(--ybv-paper) 64%,var(--ybv-surface)),var(--ybv-surface) 72%)}
.ybv-mx-cell:nth-child(3){background:linear-gradient(45deg,color-mix(in srgb,var(--ybv-paper) 64%,var(--ybv-surface)),var(--ybv-surface) 72%)}
.ybv-mx-cell:nth-child(4){background:linear-gradient(315deg,color-mix(in srgb,var(--cell-accent) 5%,var(--ybv-surface)),var(--ybv-surface) 72%)}
.ybv-mx-cell.is-key{box-shadow:inset 0 0 0 2px color-mix(in srgb,var(--cell-accent) 60%,transparent)}
.ybv-mx-label{font:600 10.5px/1.4 var(--ybv-mono);letter-spacing:.09em;color:color-mix(in srgb,var(--cell-accent) 70%,var(--ybv-ink));text-transform:uppercase}
.ybv-mx-title{margin-top:7px;font-size:16px;line-height:1.42;font-weight:600}
.ybv-mx-text{margin-top:5px;font-size:13.5px;line-height:1.62;color:var(--ybv-ink-2)}
.ybv-mx-axis-x{grid-row:3;grid-column:1;padding-top:8px;text-align:right;font:600 10.5px/1.4 var(--ybv-mono);letter-spacing:.08em;color:var(--ybv-ink-3)}

.ybv-bars{display:grid}
.ybv-bar-scale{display:grid;grid-template-columns:140px minmax(0,1fr) 82px;gap:16px;align-items:end;padding-bottom:4px}
.ybv-bar-scale-track{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));padding-right:10px;font:500 10.5px/1.3 var(--ybv-mono);letter-spacing:.04em;color:var(--ybv-ink-3);font-variant-numeric:tabular-nums}
.ybv-bar-scale-track span:nth-child(2){text-align:center}
.ybv-bar-scale-track span:last-child{text-align:right}
.ybv-bar-row{display:grid;grid-template-columns:140px minmax(0,1fr) 82px;gap:16px;align-items:center;padding:12px 0;border-top:1px solid var(--ybv-hair)}
.ybv-bar-row:first-child{border-top:0}
.ybv-bar-label{font-size:14.5px;line-height:1.45;font-weight:500}
.ybv-bar-row.is-key .ybv-bar-label{color:var(--ybv-accent-text);font-weight:600}
.ybv-bar-track{height:12px;border-left:1px solid var(--ybv-line-2);background:repeating-linear-gradient(90deg,color-mix(in srgb,var(--ybv-line) 82%,transparent) 0 1px,transparent 1px 25%);overflow:hidden}
.ybv-bar-fill{height:100%;background:linear-gradient(90deg,var(--ybv-accent),color-mix(in srgb,var(--ybv-accent) 60%,var(--ybv-gold)));box-shadow:inset 0 1px 0 color-mix(in srgb,#fff 20%,transparent)}
.ybv-bar-row.is-key .ybv-bar-fill{background:linear-gradient(90deg,var(--ybv-accent),color-mix(in srgb,var(--ybv-accent) 66%,var(--ybv-ink)))}
.ybv-bar-value{text-align:right;white-space:nowrap;padding-right:10px;font:600 12px/1.4 var(--ybv-mono);color:var(--ybv-ink);font-variant-numeric:tabular-nums}
.ybv-bar-note{margin:-2px 0 10px 156px;font-size:12.5px;line-height:1.55;color:var(--ybv-ink-3)}

.ybv-metrics{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));border-top:1px solid var(--ybv-hair)}
.ybv-metrics.is-count-3{grid-template-columns:repeat(2,minmax(0,1fr))}
.ybv-metrics.is-count-4{grid-template-columns:repeat(3,minmax(0,1fr))}
.ybv-metric{padding:17px 19px;border-bottom:1px solid var(--ybv-hair);border-right:1px solid var(--ybv-hair)}
.ybv-metric:last-child{border-right:0}
.ybv-metric:first-child{grid-column:1/-1;display:grid;grid-template-columns:minmax(0,auto) minmax(0,1fr);grid-template-areas:"value label" "value text";column-gap:22px;align-items:end;padding:22px 19px;border-right:0}
.ybv-metric-value{display:flex;align-items:baseline;flex-wrap:nowrap;min-width:0;font-family:var(--ybv-serif);font-size:clamp(28px,2.9cqw,36px);font-weight:600;line-height:1.05;letter-spacing:-.04em;color:var(--ybv-ink);font-variant-numeric:tabular-nums;white-space:nowrap}
.ybv-metric-number{min-width:0;overflow-wrap:anywhere}
.ybv-metric-unit{flex:none;margin-left:.16em;font-family:var(--ybv-mono);font-size:clamp(12px,.28em,20px);font-weight:600;line-height:1;letter-spacing:.04em;color:var(--ybv-ink-2);white-space:nowrap}
.ybv-metric:first-child .ybv-metric-value{grid-area:value;font-size:clamp(38px,5.2cqw,64px);line-height:.98;color:var(--ybv-accent-text)}
.ybv-metric-label{margin-top:7px;font:600 11px/1.45 var(--ybv-mono);letter-spacing:.04em;color:color-mix(in srgb,var(--ybv-ink-3) 78%,var(--ybv-ink));text-transform:uppercase;text-wrap:pretty}
.ybv-metric:first-child .ybv-metric-label{grid-area:label;margin-top:0}
.ybv-metric-text{margin-top:4px;font-size:13px;line-height:1.58;color:var(--ybv-ink-2);max-width:30ch}
.ybv-metric:first-child .ybv-metric-text{grid-area:text;margin-top:4px;max-width:36ch}
.ybv-metrics.is-count-2{grid-template-columns:minmax(0,1.18fr) minmax(0,.82fr)}
.ybv-metrics.is-count-2 .ybv-metric:first-child{grid-column:auto;grid-template-columns:minmax(0,1fr);grid-template-areas:"value" "label" "text";align-items:start;padding:24px 22px;border-right:1px solid var(--ybv-hair)}
.ybv-metrics.is-count-2 .ybv-metric:first-child .ybv-metric-value{font-size:clamp(52px,7cqw,86px)}
.ybv-metrics.is-count-2 .ybv-metric:first-child .ybv-metric-label{margin-top:9px}
.ybv-metrics.is-count-2 .ybv-metric:last-child{display:flex;flex-direction:column;justify-content:flex-end;padding:24px 22px}
.ybv-metrics.is-count-2 .ybv-metric:last-child .ybv-metric-value{font-size:clamp(32px,4.2cqw,48px)}
.ybv-metrics.is-count-3{grid-template-columns:minmax(0,1.24fr) minmax(0,.76fr);grid-template-rows:repeat(2,minmax(0,1fr))}
.ybv-metrics.is-count-4{grid-template-columns:minmax(0,1.12fr) minmax(0,1fr);grid-template-rows:repeat(3,minmax(0,1fr))}
.ybv-metrics.is-count-3 .ybv-metric:first-child,.ybv-metrics.is-count-4 .ybv-metric:first-child{grid-column:1;grid-row:1/-1;grid-template-columns:minmax(0,1fr);grid-template-areas:"value" "label" "text";grid-template-rows:minmax(0,1fr) auto auto;align-content:stretch;align-items:start;padding:24px 24px 22px;border-right:1px solid var(--ybv-hair)}
.ybv-metrics.is-count-3 .ybv-metric:first-child .ybv-metric-value,.ybv-metrics.is-count-4 .ybv-metric:first-child .ybv-metric-value{align-self:center;font-size:clamp(54px,8.8cqw,112px)}
.ybv-metrics.is-count-3 .ybv-metric:first-child .ybv-metric-label,.ybv-metrics.is-count-4 .ybv-metric:first-child .ybv-metric-label{margin-top:8px}
.ybv-metrics.is-count-3 .ybv-metric:first-child .ybv-metric-text,.ybv-metrics.is-count-4 .ybv-metric:first-child .ybv-metric-text{max-width:34ch}
.ybv-metrics.is-count-3 .ybv-metric:not(:first-child),.ybv-metrics.is-count-4 .ybv-metric:not(:first-child){display:flex;flex-direction:column;justify-content:center;padding:15px 22px;border-right:0}
.ybv-metrics.is-count-3 .ybv-metric:not(:first-child) .ybv-metric-value,.ybv-metrics.is-count-4 .ybv-metric:not(:first-child) .ybv-metric-value{font-size:clamp(28px,3.4cqw,42px)}

.ybv-quote{position:relative;padding:10px 0 4px}
.ybv-quote::before{content:"“";position:absolute;right:10px;top:-54px;font:700 clamp(110px,13cqw,190px)/1 var(--ybv-serif);color:color-mix(in srgb,var(--ybv-accent) 11%,transparent);pointer-events:none}
.ybv-quote blockquote{position:relative;margin:0;max-width:24em;font-family:var(--ybv-serif);font-size:clamp(25px,3.1cqw,40px);line-height:1.52;font-weight:500;letter-spacing:-.01em;color:var(--ybv-ink);line-break:strict;word-break:keep-all;overflow-wrap:anywhere;text-wrap:pretty}
.ybv-quote-attr{margin-top:14px;font:600 11px/1.5 var(--ybv-mono);letter-spacing:.08em;color:var(--ybv-ink-3)}
.ybv-quote-text{margin:13px 0 0;max-width:60ch;font-size:13.5px;line-height:1.7;color:var(--ybv-ink-2)}

.ybv.is-kind-quote .ybv-head{padding-top:clamp(14px,2cqw,24px)}
.ybv.is-kind-quote .ybv-title{max-width:34em;padding-left:0;font-family:var(--ybv-sans);font-size:clamp(17px,1.55cqw,19px);font-weight:500;line-height:1.55;letter-spacing:0;color:var(--ybv-ink-2)}
.ybv.is-kind-quote .ybv-body{margin-top:clamp(10px,1.4cqw,18px)}

@container (min-width:720px){
  .ybv-timeline{grid-auto-flow:column;grid-auto-columns:minmax(0,1fr);position:relative}
  .ybv-timeline::before{content:"";position:absolute;left:0;right:0;top:35px;height:1px;background:var(--ybv-hair)}
  .ybv-tl-item{grid-template-columns:minmax(0,1fr);gap:0;padding:0 24px 0 0}
  .ybv-tl-item+.ybv-tl-item{padding-left:24px;border-left:1px solid var(--ybv-hair)}
  .ybv-tl-date{margin-bottom:18px;padding-top:0;text-align:left;font-size:12px}
  .ybv-tl-content{padding-left:0;padding-top:18px}
  .ybv-tl-content::before{display:none}
  .ybv-tl-dot{left:0;top:0;width:10px;height:10px}
  .ybv-tl-title{margin-top:20px;font-size:16px}
  .ybv-tl-text{font-size:14px;max-width:27ch}
  .ybv-tl-meta{font-size:11px}
  .ybv-tl-item.is-key .ybv-tl-dot{box-shadow:0 0 0 5px var(--ybv-accent-soft)}

  .ybv-process{grid-auto-flow:column;grid-auto-columns:minmax(0,1fr);gap:0}
  .ybv-step{grid-template-columns:minmax(0,1fr);gap:0;padding:0 26px 0 0}
  .ybv-step::before{left:34px;right:0;top:15px;bottom:auto;width:auto;height:1px}
  .ybv-step::after{content:"";position:absolute;right:9px;top:11px;width:6px;height:6px;border-top:1px solid var(--ybv-line-2);border-right:1px solid var(--ybv-line-2);transform:rotate(45deg)}
  .ybv-step:last-child::after{display:none}
  .ybv-step-num{width:32px;height:32px;line-height:32px;font-size:11px}
  .ybv-step-title{margin-top:20px;padding-top:0;font-size:16px}
  .ybv-step-text{font-size:14px;max-width:27ch}

  .ybv-layer{grid-template-columns:132px minmax(0,1fr);padding:15px 19px}
  .ybv-layer:nth-child(2){margin-left:14px}
  .ybv-layer:nth-child(3){margin-left:28px}
  .ybv-layer:nth-child(4){margin-left:42px}
  .ybv-layer:nth-child(5){margin-left:56px}
  .ybv-layer-title{font-size:17px}
  .ybv-layer-text{font-size:14px;max-width:56ch}

  .ybv-cmp-head{gap:1px}
  .ybv-cmp-col{padding:19px 21px 21px}
  .ybv-cmp-title{font-size:22px}
  .ybv-cmp-text{font-size:14px;max-width:38ch}
  .ybv-cmp-row{grid-template-columns:120px repeat(var(--cols,2),minmax(0,1fr));gap:16px;padding:11px 0}
  .ybv-cmp-dim{font-size:11.5px}
  .ybv-cmp-val{font-size:14px}

  .ybv-mx-cell{min-height:156px;padding:18px 20px}
  .ybv-mx-title{font-size:17px}
  .ybv-mx-text{font-size:14px;margin-top:5px}

  .ybv-bar-row{grid-template-columns:150px minmax(0,1fr) 88px;gap:18px;padding:13px 0}
  .ybv-bar-scale{grid-template-columns:150px minmax(0,1fr) 88px;gap:18px}
  .ybv-bar-track{height:14px}
  .ybv-bar-label{font-size:15px}
  .ybv-bar-value{font-size:13px}
  .ybv-bar-note{margin-left:168px;font-size:13px}
}

@container (max-width:719px){
  .ybv-head{grid-template-columns:minmax(0,1fr);gap:12px}
  .ybv-title{font-size:clamp(23px,6.2cqw,30px)}
  .ybv-sub{padding-top:0;border-top:0;max-width:100%}
  .ybv-layer{grid-template-columns:96px minmax(0,1fr);gap:12px;padding:12px 14px}
  .ybv-layer-title,.ybv-layer-text{padding-right:44px}
  .ybv-mx-grid{grid-template-columns:1fr 1fr}
  .ybv-mx-cell{min-height:124px;padding:12px 13px}
  .ybv-mx-title{font-size:15px}
  .ybv-mx-text{font-size:13px}
  .ybv-metric:first-child{grid-template-columns:minmax(0,auto) minmax(0,1fr);column-gap:14px;padding:18px 14px}
  .ybv-metric:first-child .ybv-metric-value{font-size:clamp(32px,8cqw,46px)}
  .ybv-metric{padding:14px}
  .ybv-metrics.is-count-3{grid-template-columns:repeat(2,minmax(0,1fr));grid-template-rows:auto}
  .ybv-metrics.is-count-4{grid-template-columns:repeat(3,minmax(0,1fr));grid-template-rows:auto}
  .ybv-metrics.is-count-3 .ybv-metric:first-child,.ybv-metrics.is-count-4 .ybv-metric:first-child{grid-column:1/-1;grid-row:auto;grid-template-columns:minmax(0,auto) minmax(0,1fr);grid-template-areas:"value label" "value text";grid-template-rows:auto;align-items:end;padding:18px 14px;border-right:0}
  .ybv-metrics.is-count-3 .ybv-metric:first-child .ybv-metric-value,.ybv-metrics.is-count-4 .ybv-metric:first-child .ybv-metric-value{align-self:end;font-size:clamp(32px,8cqw,46px)}
  .ybv-metrics.is-count-3 .ybv-metric:not(:first-child),.ybv-metrics.is-count-4 .ybv-metric:not(:first-child){display:block;padding:14px;border-right:1px solid var(--ybv-hair)}
  .ybv-metrics.is-count-3 .ybv-metric:not(:first-child) .ybv-metric-value,.ybv-metrics.is-count-4 .ybv-metric:not(:first-child) .ybv-metric-value{font-size:clamp(26px,4.6cqw,34px)}
  .ybv-metrics.is-count-3 .ybv-metric:last-child,.ybv-metrics.is-count-4 .ybv-metric:last-child{border-right:0}
  .ybv-bar-row{grid-template-columns:104px minmax(0,1fr) 78px;gap:10px}
  .ybv-bar-scale{grid-template-columns:104px minmax(0,1fr) 78px;gap:10px}
  .ybv-bar-note{margin-left:114px}
}

@container (max-width:479px){
  .ybv-cmp-head,.ybv-cmp-rows{display:none}
  .ybv-cmp-narrow{display:grid;gap:10px}
}

@container (max-width:430px){
  .ybv{padding-top:14px}
  .ybv-mast{grid-template-columns:auto auto minmax(8px,1fr);gap:7px}
  .ybv-fig,.ybv-kicker{font-size:10.5px;letter-spacing:.08em}
  .ybv-title{font-size:22px}
  .ybv-tl-item{grid-template-columns:max-content minmax(0,1fr);gap:10px}
  .ybv-tl-content{padding-left:16px}
  .ybv-layer{grid-template-columns:78px minmax(0,1fr);gap:9px;padding:10px 11px}
  .ybv-layer-label{font-size:10.5px}
  .ybv-cmp-card{padding:11px}
  .ybv-mx-axis-y{font-size:10.5px}
  .ybv-mx-cell{padding:9px;min-height:112px}
  .ybv-mx-label{font-size:10.5px}
  .ybv-mx-title{font-size:14px}
  .ybv-mx-text{font-size:12.5px}
  .ybv-bar-row{grid-template-columns:82px minmax(0,1fr) 62px;gap:8px}
  .ybv-bar-scale{grid-template-columns:82px minmax(0,1fr) 62px;gap:8px}
  .ybv-bar-label{font-size:13px}
  .ybv-bar-value{font-size:11px}
  .ybv-bar-note{margin-left:90px;font-size:12px}
  .ybv-metrics{grid-template-columns:1fr}
  .ybv-metrics.is-count-2{grid-template-columns:1fr}
  .ybv-metrics.is-count-3,.ybv-metrics.is-count-4{grid-template-columns:1fr}
  .ybv-metrics.is-count-3 .ybv-metric:first-child,.ybv-metrics.is-count-4 .ybv-metric:first-child{grid-column:auto;grid-row:auto}
  .ybv-metrics.is-count-3 .ybv-metric:not(:first-child),.ybv-metrics.is-count-4 .ybv-metric:not(:first-child){display:block;padding:14px;border-right:0}
  .ybv-metrics.is-count-2 .ybv-metric:first-child{border-right:0}
  .ybv-metrics.is-count-2 .ybv-metric:first-child .ybv-metric-value{font-size:38px}
  .ybv-metric{border-right:0}
  .ybv-metric:first-child{grid-template-columns:minmax(0,1fr);grid-template-areas:"value" "label" "text";gap:0}
  .ybv-metric:first-child .ybv-metric-value{font-size:38px}
  .ybv-quote blockquote{font-size:22px}
}

@media print{.ybw{break-inside:avoid}}

/* V2: black / white / grey editorial skin + aligned compare + pillar layers. */
.ybv,
.ybv.is-gold,
.ybv.is-green,
.ybv.is-red,
.ybv.is-ink{
  --ybv-surface:#ffffff;
  --ybv-paper:#f5f5f5;
  --ybv-ink:#1a1a1a;
  --ybv-ink-2:#4a4a4a;
  --ybv-ink-3:#707070;
  --ybv-line:#e3e3e3;
  --ybv-line-2:#cacaca;
  --ybv-blue:#1a1a1a;
  --ybv-gold:#1a1a1a;
  --ybv-green:#1a1a1a;
  --ybv-red:#1a1a1a;
  --ybv-accent:#1a1a1a;
  --ybv-accent-soft:rgb(26 26 26 / .07);
  --ybv-accent-text:#1a1a1a;
  --ybv-hair:#e3e3e3;
}

html[data-mode="dark"] .ybv,
html[data-mode="dark"] .ybv.is-gold,
html[data-mode="dark"] .ybv.is-green,
html[data-mode="dark"] .ybv.is-red,
html[data-mode="dark"] .ybv.is-ink{
  --ybv-surface:#161616;
  --ybv-paper:#1d1d1d;
  --ybv-ink:#ededed;
  --ybv-ink-2:#b8b8b8;
  --ybv-ink-3:#878787;
  --ybv-line:#2a2a2a;
  --ybv-line-2:#444444;
  --ybv-blue:#ededed;
  --ybv-gold:#ededed;
  --ybv-green:#ededed;
  --ybv-red:#ededed;
  --ybv-accent:#ededed;
  --ybv-accent-soft:rgb(237 237 237 / .08);
  --ybv-accent-text:#ededed;
  --ybv-hair:#2a2a2a;
}

.ybv .ybv-fig,
.ybv .ybv-kicker{
  color:var(--ybv-ink-2);
  font:600 12px/1.2 var(--ybv-sans);
  letter-spacing:.04em;
}

.ybv .ybv-kicker{color:var(--ybv-accent-text)}

.ybv .ybv-title{
  font-size:clamp(20px,2.3cqw,26px);
  line-height:1.34;
  letter-spacing:0;
}

.ybv .ybv-tl-date,
.ybv .ybv-tl-meta,
.ybv .ybv-step-num,
.ybv .ybv-layer-label,
.ybv .ybv-cmp-corner span,
.ybv .ybv-cmp-label,
.ybv .ybv-cmp-dim,
.ybv .ybv-cmp-pair b,
.ybv .ybv-mx-axis-y,
.ybv .ybv-mx-label,
.ybv .ybv-mx-axis-x,
.ybv .ybv-bar-scale-track,
.ybv .ybv-metric-label,
.ybv .ybv-quote-attr{
  font-size:12px;
  letter-spacing:.02em;
}

/* Layers: three parallel pillars resting on one shared baseline. */
.ybv .ybv-layers{
  display:grid;
  grid-template-columns:repeat(3,minmax(0,1fr));
  gap:0 28px;
  padding-bottom:16px;
  border-bottom:1px solid var(--ybv-line-2);
  counter-reset:ybv-pillar;
}

.ybv .ybv-layer{
  display:block;
  min-width:0;
  margin-left:0;
  padding:14px 0 0;
  border:0;
  border-top:2px solid var(--ybv-ink);
  border-radius:0;
  background:transparent;
  counter-increment:ybv-pillar;
}

.ybv .ybv-layer::before{
  content:counter(ybv-pillar,decimal-leading-zero);
  position:static;
  display:block;
  margin-bottom:8px;
  color:var(--ybv-ink-3);
  font:600 12px/1.2 var(--ybv-mono);
  letter-spacing:.06em;
}

.ybv .ybv-layer-label{
  display:block;
  margin:0 0 6px;
  color:var(--ybv-ink-2);
  font:600 13px/1.4 var(--ybv-sans);
  letter-spacing:.04em;
}

.ybv .ybv-layer-title{
  margin:0 0 8px;
  padding:0;
  color:var(--ybv-ink);
  font-family:var(--ybv-serif);
  font-size:21px;
  font-weight:600;
  line-height:1.35;
  letter-spacing:0;
}

.ybv .ybv-layer-text{
  margin:0;
  padding:0;
  max-width:none;
  color:var(--ybv-ink-2);
  font-size:14px;
  line-height:1.72;
}

.ybv .ybv-layer.is-key{border-top-color:var(--ybv-ink)}

/* Compare: one shared rail + two aligned lanes + a continuous centre rule. */
.ybv .ybv-cmp-head{
  grid-template-columns:96px repeat(var(--cols,2),minmax(0,1fr));
  gap:0 22px;
  border-top:1px solid var(--ybv-ink);
  background:transparent;
}

.ybv .ybv-cmp-corner{
  display:flex;
  align-items:flex-end;
  border-top:0;
}

.ybv .ybv-cmp-corner span{
  position:static;
  padding-bottom:2px;
  color:var(--ybv-ink-3);
  font:600 12px/1.2 var(--ybv-sans);
  letter-spacing:.04em;
}

.ybv .ybv-cmp-col{
  padding:16px 0 18px;
  border-top:0;
  background:transparent;
}

.ybv .ybv-cmp-col:nth-child(2){padding-right:22px}

.ybv .ybv-cmp-col:nth-child(3){
  padding-left:22px;
  border-left:1px solid var(--ybv-line);
}

.ybv .ybv-cmp-label{
  color:var(--ybv-ink-2);
  font:600 12px/1.4 var(--ybv-sans);
  letter-spacing:.04em;
  text-transform:none;
}

.ybv .ybv-cmp-title{
  margin-top:8px;
  font-family:var(--ybv-serif);
  font-size:24px;
  font-weight:600;
  line-height:1.32;
  letter-spacing:0;
}

.ybv .ybv-cmp-text{
  margin-top:8px;
  max-width:none;
  color:var(--ybv-ink-2);
  font-size:14px;
  line-height:1.65;
}

.ybv .ybv-cmp-rows{border-top:1px solid var(--ybv-ink-2)}

.ybv .ybv-cmp-row{
  grid-template-columns:96px repeat(var(--cols,2),minmax(0,1fr));
  gap:0 22px;
  align-items:start;
  padding:13px 0;
  border-bottom:1px solid var(--ybv-line);
  background:transparent;
}

.ybv .ybv-cmp-row:nth-child(even){background:transparent}
.ybv .ybv-cmp-row:last-child{border-bottom:0}
.ybv .ybv-cmp-row > .ybv-cmp-val:nth-child(2){padding-right:22px}

.ybv .ybv-cmp-row > .ybv-cmp-val:nth-child(3){
  padding-left:22px;
  border-left:1px solid var(--ybv-line);
}

.ybv .ybv-cmp-dim{
  padding-left:0;
  color:var(--ybv-ink-3);
  font:500 12px/1.7 var(--ybv-sans);
  letter-spacing:.02em;
}

.ybv .ybv-cmp-val{
  color:var(--ybv-ink);
  font-size:15px;
  line-height:1.65;
}

@container (max-width:719px){
  .ybv .ybv-layers{
    grid-template-columns:1fr;
    gap:0;
    padding-bottom:0;
    border-bottom:0;
  }

  .ybv .ybv-layer{
    padding:14px 0 16px;
    border-top:1px solid var(--ybv-line-2);
  }

  .ybv .ybv-layer:first-child{border-top:2px solid var(--ybv-ink)}
}

/* V2 process: sequential stage ledger rows, distinct from parallel layer pillars. */
.ybv .ybv-process{
  display:grid;
  grid-auto-flow:row;
  grid-auto-columns:auto;
  gap:0;
  border:0;
}

.ybv .ybv-step,
.ybv .ybv-step:last-child{
  position:relative;
  display:grid;
  grid-template-columns:128px minmax(0,1fr);
  column-gap:clamp(18px,2.4cqw,28px);
  align-items:start;
  padding:14px 0;
  border:0;
  border-left:0;
}

.ybv .ybv-step:first-child{padding-top:2px}
.ybv .ybv-step:last-child{padding-bottom:2px}
.ybv .ybv-step.is-key{padding-top:14px}
.ybv .ybv-step::before,
.ybv .ybv-step::after{display:none}

.ybv .ybv-step-num + div{
  display:grid;
  grid-template-columns:minmax(0,.82fr) minmax(0,1.18fr);
  column-gap:clamp(20px,3.2cqw,44px);
  align-items:start;
  min-width:0;
}

.ybv .ybv-step-num,
.ybv .ybv-step.is-key .ybv-step-num{
  position:relative;
  z-index:auto;
  display:flex;
  align-items:center;
  gap:8px;
  width:auto;
  height:auto;
  margin:0;
  padding:2px 0 0;
  background:transparent;
  color:var(--ybv-ink-3);
  font:600 12px/1.3 var(--ybv-sans);
  letter-spacing:.04em;
  text-align:left;
  box-shadow:none;
}

.ybv .ybv-step.is-key .ybv-step-num{color:var(--ybv-ink)}

.ybv .ybv-step-num::before{
  content:"";
  flex:none;
  width:6px;
  height:6px;
  border:1px solid var(--ybv-line-2);
  background:transparent;
}

.ybv .ybv-step.is-key .ybv-step-num::before{
  border-color:var(--ybv-ink);
  background:var(--ybv-ink);
}

.ybv .ybv-step-num::after{display:none}

.ybv .ybv-step-title{
  margin:0;
  padding:0;
  color:var(--ybv-ink-2);
  font-family:var(--ybv-serif);
  font-size:clamp(19px,1.95cqw,21px);
  font-weight:600;
  line-height:1.38;
  letter-spacing:0;
}

.ybv .ybv-step.is-key .ybv-step-title{color:var(--ybv-ink)}

.ybv .ybv-step-text{
  margin:0;
  padding:2px 0 0;
  max-width:none;
  color:var(--ybv-ink-2);
  font-size:14px;
  line-height:1.72;
}

@container (max-width:719px){
  .ybv .ybv-step,
  .ybv .ybv-step:last-child{
    grid-template-columns:88px minmax(0,1fr);
    column-gap:14px;
    padding:12px 0;
  }

  .ybv .ybv-step:first-child{padding-top:2px}
  .ybv .ybv-step:last-child{padding-bottom:2px}
  .ybv .ybv-step.is-key{padding-top:12px}
  .ybv .ybv-step-num + div{display:block}
  .ybv .ybv-step-num,
  .ybv .ybv-step.is-key .ybv-step-num{padding-top:3px}
  .ybv .ybv-step-title{margin-bottom:6px}
}

/* V2 metrics: one figure per ledger row, aligned like an editorial stat sheet. */
.ybv .ybv-metrics,
.ybv .ybv-metrics.is-count-2,
.ybv .ybv-metrics.is-count-3,
.ybv .ybv-metrics.is-count-4{
  display:block;
  border-top:1px solid var(--ybv-ink);
  border-bottom:1px solid var(--ybv-line-2);
}

.ybv .ybv-metrics .ybv-metric,
.ybv .ybv-metrics .ybv-metric:first-child,
.ybv .ybv-metrics .ybv-metric:last-child,
.ybv .ybv-metrics .ybv-metric:not(:first-child){
  display:grid;
  grid-template-columns:minmax(0,46fr) minmax(0,54fr);
  grid-template-areas:"value label" "value text";
  grid-template-rows:auto auto;
  align-items:center;
  column-gap:clamp(24px,3.8cqw,52px);
  row-gap:0;
  padding:16px 0;
  border:0;
  border-top:1px solid var(--ybv-line);
  background:transparent;
}

.ybv .ybv-metrics .ybv-metric:first-child{
  grid-column:auto;
  grid-row:auto;
  padding-top:20px;
  padding-bottom:20px;
  border-top:0;
}

.ybv .ybv-metrics .ybv-metric:last-child{padding-bottom:20px}

.ybv .ybv-metrics .ybv-metric .ybv-metric-value,
.ybv .ybv-metrics .ybv-metric:first-child .ybv-metric-value,
.ybv .ybv-metrics .ybv-metric:last-child .ybv-metric-value,
.ybv .ybv-metrics .ybv-metric:not(:first-child) .ybv-metric-value{
  grid-area:value;
  align-self:center;
  justify-self:start;
  color:var(--ybv-ink);
  font-family:var(--ybv-serif);
  font-size:clamp(26px,3.3cqw,42px);
  font-weight:600;
  line-height:1.04;
  letter-spacing:-.02em;
  white-space:nowrap;
}

.ybv .ybv-metrics .ybv-metric:first-child .ybv-metric-value{
  font-size:clamp(36px,4.8cqw,56px);
}

.ybv .ybv-metrics .ybv-metric .ybv-metric-unit{
  margin-left:.16em;
  color:var(--ybv-ink-2);
  font-family:var(--ybv-mono);
  font-size:clamp(12px,.34em,18px);
  font-weight:600;
  line-height:1;
  letter-spacing:.03em;
}

.ybv .ybv-metrics .ybv-metric .ybv-metric-label,
.ybv .ybv-metrics .ybv-metric:first-child .ybv-metric-label,
.ybv .ybv-metrics .ybv-metric:last-child .ybv-metric-label,
.ybv .ybv-metrics .ybv-metric:not(:first-child) .ybv-metric-label{
  grid-area:label;
  margin:0 0 5px;
  color:var(--ybv-ink-2);
  font:600 12px/1.45 var(--ybv-sans);
  letter-spacing:.04em;
  text-align:left;
  text-transform:none;
}

.ybv .ybv-metrics .ybv-metric .ybv-metric-text,
.ybv .ybv-metrics .ybv-metric:first-child .ybv-metric-text,
.ybv .ybv-metrics .ybv-metric:last-child .ybv-metric-text,
.ybv .ybv-metrics .ybv-metric:not(:first-child) .ybv-metric-text{
  grid-area:text;
  margin:0;
  max-width:46ch;
  color:var(--ybv-ink-2);
  font-size:14px;
  line-height:1.68;
}

@container (max-width:719px){
  .ybv .ybv-metrics .ybv-metric,
  .ybv .ybv-metrics .ybv-metric:first-child,
  .ybv .ybv-metrics .ybv-metric:last-child,
  .ybv .ybv-metrics .ybv-metric:not(:first-child){
    grid-template-columns:minmax(0,1fr);
    grid-template-areas:"value" "label" "text";
    grid-template-rows:auto;
    align-items:start;
    column-gap:0;
    padding:14px 0;
  }

  .ybv .ybv-metrics .ybv-metric:first-child{padding-top:16px;padding-bottom:16px}
  .ybv .ybv-metrics .ybv-metric:last-child{padding-bottom:18px}

  .ybv .ybv-metrics .ybv-metric .ybv-metric-value,
  .ybv .ybv-metrics .ybv-metric:first-child .ybv-metric-value,
  .ybv .ybv-metrics .ybv-metric:last-child .ybv-metric-value,
  .ybv .ybv-metrics .ybv-metric:not(:first-child) .ybv-metric-value{
    align-self:start;
    margin-bottom:8px;
    font-size:clamp(26px,7cqw,38px);
  }

  .ybv .ybv-metrics .ybv-metric:first-child .ybv-metric-value{
    font-size:clamp(36px,10cqw,52px);
  }

  .ybv .ybv-metrics .ybv-metric .ybv-metric-label,
  .ybv .ybv-metrics .ybv-metric:first-child .ybv-metric-label,
  .ybv .ybv-metrics .ybv-metric:last-child .ybv-metric-label,
  .ybv .ybv-metrics .ybv-metric:not(:first-child) .ybv-metric-label{
    margin-bottom:4px;
  }

  .ybv .ybv-metrics .ybv-metric .ybv-metric-text,
  .ybv .ybv-metrics .ybv-metric:first-child .ybv-metric-text,
  .ybv .ybv-metrics .ybv-metric:last-child .ybv-metric-text,
  .ybv .ybv-metrics .ybv-metric:not(:first-child) .ybv-metric-text{
    max-width:none;
  }
}

/* V2 timeline: one continuous axis with square nodes, no column dividers. */
.ybv .ybv-timeline{
  display:grid;
  grid-auto-flow:row;
  grid-auto-columns:auto;
  gap:0;
  position:relative;
}

.ybv .ybv-tl-item,
.ybv .ybv-tl-item:last-child{
  display:grid;
  grid-template-columns:max-content minmax(0,1fr);
  gap:16px;
  padding:0 0 22px;
  border-left:0;
}

.ybv .ybv-tl-item:last-child{padding-bottom:0}

.ybv .ybv-tl-date{
  padding-top:3px;
  text-align:right;
  font:600 12px/1.45 var(--ybv-mono);
  letter-spacing:.04em;
  color:var(--ybv-ink-3);
  white-space:nowrap;
}

.ybv .ybv-tl-item.is-key .ybv-tl-date{color:var(--ybv-ink)}

.ybv .ybv-tl-content{
  position:relative;
  padding-left:18px;
}

.ybv .ybv-tl-content::before{
  content:"";
  position:absolute;
  left:-1px;
  top:2px;
  bottom:-22px;
  width:1px;
  background:var(--ybv-line);
}

.ybv .ybv-tl-item:last-child .ybv-tl-content::before{bottom:0}

.ybv .ybv-tl-dot{
  position:absolute;
  left:-4px;
  top:6px;
  width:7px;
  height:7px;
  border-radius:0;
  background:var(--ybv-surface);
  border:1px solid var(--ybv-line-2);
  box-shadow:none;
}

.ybv .ybv-tl-item.is-key .ybv-tl-dot{
  left:-5px;
  top:5px;
  width:9px;
  height:9px;
  background:var(--ybv-ink);
  border-color:var(--ybv-ink);
  box-shadow:none;
}

.ybv .ybv-tl-title{
  margin-top:0;
  font-family:var(--ybv-serif);
  font-size:19px;
  font-weight:600;
  line-height:1.38;
  letter-spacing:0;
  color:var(--ybv-ink-2);
}

.ybv .ybv-tl-item.is-key .ybv-tl-title{color:var(--ybv-ink)}

.ybv .ybv-tl-text{
  margin-top:5px;
  max-width:none;
  font-size:14px;
  line-height:1.7;
  color:var(--ybv-ink-2);
}

.ybv .ybv-tl-meta{
  margin-top:6px;
  font:600 12px/1.45 var(--ybv-sans);
  letter-spacing:.04em;
  color:var(--ybv-ink-3);
}

@container (min-width:720px){
  .ybv .ybv-timeline{
    grid-auto-flow:column;
    grid-auto-columns:minmax(0,1fr);
    column-gap:26px;
  }

  .ybv .ybv-timeline::before{
    content:"";
    position:absolute;
    left:0;
    right:0;
    top:39px;
    height:1px;
    background:var(--ybv-line-2);
  }

  .ybv .ybv-tl-item,
  .ybv .ybv-tl-item:last-child{
    display:block;
    padding:0;
    border-left:0;
  }

  .ybv .ybv-tl-date{
    margin:0 0 22px;
    padding:0;
    text-align:left;
    font-size:12px;
  }

  .ybv .ybv-tl-content{padding:18px 0 0}
  .ybv .ybv-tl-content::before{display:none}

  .ybv .ybv-tl-dot{
    left:0;
    top:-4px;
    width:7px;
    height:7px;
  }

  .ybv .ybv-tl-item.is-key .ybv-tl-dot{
    left:-1px;
    top:-5px;
    width:9px;
    height:9px;
  }

  .ybv .ybv-tl-title{
    margin-top:10px;
    font-size:clamp(19px,2cqw,21px);
  }
}

/* V2 bars: clean solid bars, no grid stripes or row rules. */
.ybv .ybv-bars{display:grid}

.ybv .ybv-bar-scale{
  display:grid;
  grid-template-columns:104px minmax(0,1fr) 78px;
  gap:10px;
  align-items:end;
  padding:0 0 8px;
  border:0;
}

.ybv .ybv-bar-scale-track{
  padding-right:0;
  font:500 12px/1.3 var(--ybv-mono);
  letter-spacing:.02em;
  color:var(--ybv-ink-3);
}

.ybv .ybv-bar-row{
  display:grid;
  grid-template-columns:104px minmax(0,1fr) 78px;
  gap:10px;
  align-items:center;
  padding:11px 0;
  border:0;
  background:transparent;
}

.ybv .ybv-bar-label{
  font-size:14px;
  line-height:1.45;
  font-weight:500;
  color:var(--ybv-ink);
}

.ybv .ybv-bar-row.is-key .ybv-bar-label{
  color:var(--ybv-ink);
  font-weight:600;
}

.ybv .ybv-bar-track{
  height:10px;
  border:0;
  background:transparent;
  overflow:hidden;
}

.ybv .ybv-bar-fill{
  height:100%;
  background:var(--ybv-ink-2);
  box-shadow:none;
}

.ybv .ybv-bar-row.is-key .ybv-bar-fill{background:var(--ybv-ink)}

.ybv .ybv-bar-value{
  padding-right:0;
  text-align:right;
  font:600 12.5px/1.4 var(--ybv-mono);
  color:var(--ybv-ink);
  font-variant-numeric:tabular-nums;
}

.ybv .ybv-bar-note{
  margin:-2px 0 12px 114px;
  font-size:12.5px;
  line-height:1.55;
  color:var(--ybv-ink-3);
}

@container (min-width:720px){
  .ybv .ybv-bar-scale,
  .ybv .ybv-bar-row{
    grid-template-columns:140px minmax(0,1fr) 84px;
    gap:18px;
  }

  .ybv .ybv-bar-scale{padding-bottom:10px}
  .ybv .ybv-bar-row{padding:13px 0}
  .ybv .ybv-bar-track{height:11px}
  .ybv .ybv-bar-label{font-size:15px}
  .ybv .ybv-bar-value{font-size:13px}
  .ybv .ybv-bar-note{margin-left:158px;font-size:13px}
}

@container (max-width:430px){
  .ybv .ybv-bar-scale,
  .ybv .ybv-bar-row{
    grid-template-columns:86px minmax(0,1fr) 72px;
    gap:8px;
  }

  .ybv .ybv-bar-note{margin-left:94px}
}

/* V2 matrix: bare crosshair board with square markers, no outer box. */
.ybv .ybv-mx-axis-y{
  grid-row:1;
  grid-column:1;
  padding:0 0 10px;
  text-align:left;
  font:600 12px/1.4 var(--ybv-sans);
  letter-spacing:.04em;
  color:var(--ybv-ink-3);
}

.ybv .ybv-mx-axis-x{
  grid-row:3;
  grid-column:1;
  padding:10px 0 0;
  text-align:right;
  font:600 12px/1.4 var(--ybv-sans);
  letter-spacing:.04em;
  color:var(--ybv-ink-3);
}

.ybv .ybv-mx-grid{
  grid-row:2;
  grid-column:1;
  display:grid;
  grid-template-columns:minmax(0,1fr) minmax(0,1fr);
  gap:1px;
  border:0;
  background:var(--ybv-line);
}

.ybv .ybv-mx-grid .ybv-mx-cell{
  min-height:146px;
  padding:16px 20px 18px;
  background:var(--ybv-surface);
  border:0;
  box-shadow:none;
}

.ybv .ybv-mx-grid .ybv-mx-cell:nth-child(odd){padding-left:0}
.ybv .ybv-mx-grid .ybv-mx-cell:nth-child(even){padding-right:0}
.ybv .ybv-mx-grid .ybv-mx-cell.is-key{box-shadow:none}

.ybv .ybv-mx-label{
  display:flex;
  align-items:center;
  gap:8px;
  font:600 12px/1.4 var(--ybv-sans);
  letter-spacing:.04em;
  color:var(--ybv-ink-3);
  text-transform:none;
}

.ybv .ybv-mx-label::before{
  content:"";
  flex:none;
  width:6px;
  height:6px;
  border:1px solid var(--ybv-line-2);
  background:transparent;
}

.ybv .ybv-mx-cell.is-key .ybv-mx-label{color:var(--ybv-ink)}

.ybv .ybv-mx-cell.is-key .ybv-mx-label::before{
  border-color:var(--ybv-ink);
  background:var(--ybv-ink);
}

.ybv .ybv-mx-title{
  margin-top:8px;
  font-family:var(--ybv-serif);
  font-size:20px;
  line-height:1.38;
  font-weight:600;
  letter-spacing:0;
  color:var(--ybv-ink-2);
}

.ybv .ybv-mx-cell.is-key .ybv-mx-title{color:var(--ybv-ink)}

.ybv .ybv-mx-text{
  margin-top:6px;
  max-width:34ch;
  font-size:14px;
  line-height:1.68;
  color:var(--ybv-ink-2);
}

@container (max-width:719px){
  .ybv .ybv-mx-grid .ybv-mx-cell{
    min-height:0;
    padding:12px 14px 14px;
  }

  .ybv .ybv-mx-grid .ybv-mx-cell:nth-child(odd){padding-left:0}
  .ybv .ybv-mx-grid .ybv-mx-cell:nth-child(even){padding-right:0}
  .ybv .ybv-mx-title{font-size:18px}
}

/* V2 quote: epigraph hanging from a vertical rule, no oversized quote glyph. */
.ybv .ybv-quote{
  position:relative;
  padding:8px 0 6px 26px;
  border-left:2px solid var(--ybv-ink);
}

.ybv .ybv-quote::before{display:none}

.ybv .ybv-quote blockquote{
  position:relative;
  margin:0;
  max-width:24em;
  font-family:var(--ybv-serif);
  font-size:clamp(24px,3.3cqw,36px);
  line-height:1.48;
  font-weight:500;
  letter-spacing:0;
  color:var(--ybv-ink);
}

.ybv .ybv-quote-attr{
  margin-top:16px;
  font:600 12px/1.5 var(--ybv-sans);
  letter-spacing:.04em;
  color:var(--ybv-ink-3);
}

.ybv .ybv-quote-text{
  margin:10px 0 0;
  max-width:56ch;
  font-size:14px;
  line-height:1.7;
  color:var(--ybv-ink-2);
}

.ybv.is-kind-quote .ybv-head{padding-top:clamp(14px,2cqw,24px)}

.ybv.is-kind-quote .ybv-title{
  max-width:32em;
  padding-left:0;
  font-family:var(--ybv-serif);
  font-size:clamp(19px,2cqw,22px);
  font-weight:600;
  line-height:1.38;
  letter-spacing:0;
  color:var(--ybv-ink-2);
}

.ybv.is-kind-quote .ybv-body{margin-top:clamp(12px,1.6cqw,20px)}

@container (max-width:430px){
  .ybv .ybv-quote{padding-left:18px}
}
</style><div class="ybw"><div class="ybv is-kind-matrix"><div class="ybv-mast"><span class="ybv-fig">图 01</span><span class="ybv-kicker">矩阵</span><span class="ybv-mast-rule"></span></div><div class="ybv-head"><h3 class="ybv-title">筛人靠网络和支付，不靠配置难度</h3><p class="ybv-sub">四款工具都免费，软门槛各家都在往下压</p></div><div class="ybv-body ybv-matrix"><div class="ybv-mx-axis-y">↑ 支付门槛 低→高</div><div class="ybv-mx-grid"><div class="ybv-mx-cell" style="--cell-accent:var(--ybv-green)"><div class="ybv-mx-label">WorkBuddy</div><div class="ybv-mx-title">两道门槛都最低</div><div class="ybv-mx-text">腾讯出品，网络无要求，微信、支付宝可直接扫码支付</div></div><div class="ybv-mx-cell" style="--cell-accent:var(--ybv-blue)"><div class="ybv-mx-label">Hermes</div><div class="ybv-mx-title">网络能解决，多数免费</div><div class="ybv-mx-text">网络能解决就能用，绝大多数时候免费，安装需部署环境</div></div><div class="ybv-mx-cell" style="--cell-accent:var(--ybv-gold)"><div class="ybv-mx-label">Codex</div><div class="ybv-mx-title">网络可解决，但要为模型付费</div><div class="ybv-mx-text">网络能解决即可正常使用，搭配的模型需要付费</div></div><div class="ybv-mx-cell" style="--cell-accent:var(--ybv-red)"><div class="ybv-mx-label">Claude Code</div><div class="ybv-mx-title">网络与支付都最难</div><div class="ybv-mx-text">风控严格、对网络要求极高，Opus 等模型必须付费</div></div></div><div class="ybv-mx-axis-x">网络要求 低→高 →</div></div><div class="ybv-foot">位置按作者对硬门槛的描述作相对示意，不是精确打分。</div></div></div>
```

## Hermes 是常驻型，其余三款是任务型，四款放在一起比并不严格合适

作者明确说，严格一点讲这四个 agent 放一起并不是特别合适：Claude Code、Codex、WorkBuddy 都属于典型的任务型 agent，“来活了就干，干完就交付，用完可以关掉”，彼此的区别只在于擅长的工种不同、门槛高低不同；Hermes 更像常驻型 agent，它也能干活，但更像排球场的自由球员，或者说一个管家，自己当然能干活，却更倾向于去指挥别人干活。定位不同，使用场景就会偏得很远。

为了说明同类工具之间不存在绝对优劣、匹配场景才有意义，作者用酒局做了个类比：大家都是酒水，但茅台更适合商务局，二锅头更适合北京大爷，雪花则更适合喝多以后勇闯天涯，可哪个酒局喝多以后头都迷糊。所以选 agent 主要看自己在什么局。这个类比并不否认差异，它要说明的是差异该按场合读，而不是按高下读。

按这个思路，他给四个工具各给了一个定位：

| 工具 | 作者的定位 |
| --- | --- |
| Codex | 工程交付型 agent |
| WorkBuddy | 办公生产力型 agent |
| Claude Code | 代码库执行型 agent |
| Hermes | 常驻成长型 agent |

作者也补了一句限定：Hermes 虽然是常驻型，并不是说它做不了其他 agent 也能做的事情，只是术业有专攻。

## 编程上 Codex 像严谨的程序员，Claude Code 像有用户思维的产品经理，作者的做法是两者搭配

作者认为 agent 之所以出圈，主要就是因为强大的编程能力，而这项能力的意义不是让程序员变得更强，而是让一个不懂代码的小白也能做一些类似的任务。他自己就围绕实际需求开发了一些小工具，效果很不错，这些工具一直在用，有一些还在继续开发和优化，其中一篇实战文章的标题就是“一个代码没写过，但我用 Claude Code 一晚上做了个便签”。

就他的体验而言，Codex 和 Claude Code 在编程方面没有明显的强弱之分，都很强，不同的是具体使用体验。Codex 更像一个传统的程序员：用 Codex 做开发时，尤其在项目初期的规划阶段，它会反复跟你确认每一个需求是否符合逻辑，然后跟你进行非常严谨的探讨和分析；这些事情有意义也有必要，但对没有编程经验的小白来说过于严谨、过于繁琐，会让人觉得烦，效率也低。Claude Code 更像一个有用户思维的产品经理：它给的项目规划更从你个人出发，站在你的角度去思考这个产品应该是什么样子，做规划时说的话往往更符合你的心意，使用体验相对更好。

所以两者不必二选一。作者常用的一种搭配是：项目规划、思路梳理、方案撰写交给 Claude Code，执行文案、跑代码交给 Codex。Hermes 和 WorkBuddy 也有代码编程能力，但相对弱一些，他日常用得不多；轻量级任务比如写网页、设计 UI 可以考虑这两款，比较复杂的任务比如项目开发或者做一个能落地的应用，就推荐 Codex 或 Claude Code。

```html
<style>
.ybw{container-type:inline-size;margin:0}
.ybv{
  --ybv-surface:var(--surface,#fff);
  --ybv-paper:var(--paper,#f6f8fa);
  --ybv-ink:var(--ink,#1f2328);
  --ybv-ink-2:var(--ink-2,#57606a);
  --ybv-ink-3:var(--ink-3,#5f6b76);
  --ybv-line:var(--line,#d8dee4);
  --ybv-line-2:var(--line-2,#afb8c1);
  --ybv-blue:var(--blue,#0969da);
  --ybv-gold:var(--gold,#9a6700);
  --ybv-green:var(--green,#1a7f37);
  --ybv-red:var(--red,#cf222e);
  --ybv-accent:var(--ybv-blue);
  --ybv-accent-soft:color-mix(in srgb,var(--ybv-accent) 8%,transparent);
  --ybv-accent-text:color-mix(in srgb,var(--ybv-accent) 70%,var(--ybv-ink));
  --ybv-hair:color-mix(in srgb,var(--ybv-line) 88%,transparent);
  --ybv-sans:"Sora","Noto Sans SC","PingFang SC","Microsoft YaHei",system-ui,sans-serif;
  --ybv-serif:"Newsreader","Noto Serif SC","Songti SC","SimSun",serif;
  --ybv-mono:"Bricolage Grotesque","Cascadia Code",Consolas,"SFMono-Regular",monospace;
  position:relative;
  padding:clamp(16px,2.4cqw,30px) 4px 0;
  border-top:1px solid var(--ybv-ink);
  color:var(--ybv-ink);
  font-family:var(--ybv-sans);
  font-size:15px;
  line-height:1.65;
  text-align:left;
  -webkit-print-color-adjust:exact;
  print-color-adjust:exact;
}
.ybv::before{content:"";position:absolute;left:0;top:-1px;width:clamp(64px,8cqw,104px);height:3px;background:var(--ybv-accent)}
.ybv.is-gold{--ybv-accent:var(--ybv-gold)}
.ybv.is-green{--ybv-accent:var(--ybv-green)}
.ybv.is-red{--ybv-accent:var(--ybv-red)}
.ybv.is-ink{--ybv-accent:var(--ybv-ink-2)}

.ybv-mast{display:grid;grid-template-columns:auto auto minmax(24px,1fr);align-items:center;gap:10px;padding:10px 0 11px;border-bottom:1px solid var(--ybv-hair)}
.ybv-fig{font:600 10.5px/1 var(--ybv-mono);letter-spacing:.16em;color:var(--ybv-ink-3);text-transform:uppercase;white-space:nowrap}
.ybv-kicker{font:600 10.5px/1 var(--ybv-mono);letter-spacing:.16em;color:var(--ybv-accent-text);text-transform:uppercase;white-space:nowrap}
.ybv-mast-rule{height:1px;background:linear-gradient(90deg,color-mix(in srgb,var(--ybv-accent) 38%,transparent),transparent)}

.ybv-head{display:grid;grid-template-columns:minmax(0,1.7fr) minmax(180px,.8fr);gap:clamp(18px,3.2cqw,44px);align-items:end;padding:clamp(18px,2.6cqw,30px) 0 0}
.ybv-head.is-short{grid-template-columns:minmax(0,1fr)}
.ybv-title{margin:0;max-width:23em;font-family:var(--ybv-serif);font-size:clamp(25px,3.1cqw,38px);font-weight:600;line-height:1.32;letter-spacing:-.012em;line-break:strict;word-break:keep-all;overflow-wrap:anywhere;text-wrap:balance}
.ybv-sub{margin:0;padding:10px 0 0;border-top:1px solid var(--ybv-hair);font-size:clamp(13.5px,1.25cqw,15px);line-height:1.68;color:var(--ybv-ink-2);max-width:38ch}
.ybv-sub,.ybv-tl-text,.ybv-step-text,.ybv-layer-text,.ybv-cmp-text,.ybv-cmp-val,.ybv-mx-text,.ybv-bar-label,.ybv-metric-text,.ybv-quote-text{line-break:strict;word-break:normal;word-break:auto-phrase;text-wrap:pretty}
.ybv-title,.ybv-sub{text-wrap:balance}
.ybv-body{margin-top:clamp(20px,2.6cqw,32px)}
.ybv-foot{display:grid;grid-template-columns:auto minmax(0,1fr);gap:10px;margin-top:clamp(16px,2.2cqw,26px);padding:10px 0 0;border-top:1px solid var(--ybv-hair);font-size:12.5px;line-height:1.6;color:var(--ybv-ink-3)}
.ybv-foot::before{content:"注";padding-top:1px;font:600 10.5px/1.4 var(--ybv-mono);letter-spacing:.12em;color:var(--ybv-accent-text)}

.ybv-timeline{display:grid}
.ybv-tl-item{display:grid;grid-template-columns:max-content minmax(0,1fr);gap:16px;padding-bottom:20px;--ybv-dot:var(--ybv-item-accent,var(--ybv-accent))}
.ybv-tl-item:last-child{padding-bottom:0}
.ybv-tl-date{padding-top:2px;text-align:right;font:600 11px/1.45 var(--ybv-mono);letter-spacing:.05em;color:var(--ybv-ink-3);white-space:nowrap}
.ybv-tl-content{position:relative;padding-left:18px}
.ybv-tl-content::before{content:"";position:absolute;left:-1px;top:1px;bottom:-20px;width:1px;background:var(--ybv-hair)}
.ybv-tl-item:last-child .ybv-tl-content::before{bottom:0}
.ybv-tl-dot{position:absolute;left:-5px;top:4px;width:9px;height:9px;border-radius:50%;background:var(--ybv-surface);border:2px solid var(--ybv-dot);box-shadow:0 0 0 3px var(--ybv-accent-soft)}
.ybv-tl-item.is-key .ybv-tl-dot{background:var(--ybv-dot);box-shadow:0 0 0 4px var(--ybv-accent-soft)}
.ybv-tl-item.is-key .ybv-tl-title{color:color-mix(in srgb,var(--ybv-dot) 70%,var(--ybv-ink))}
.ybv-tl-title{font-size:15px;line-height:1.45;font-weight:600;letter-spacing:-.005em}
.ybv-tl-text{margin-top:4px;font-size:14px;line-height:1.68;color:var(--ybv-ink-2)}
.ybv-tl-meta{margin-top:5px;font:600 11px/1.45 var(--ybv-mono);color:var(--ybv-ink-3);letter-spacing:.05em}

.ybv-process{display:grid}
.ybv-step{display:grid;grid-template-columns:30px minmax(0,1fr);gap:14px;position:relative;padding-bottom:18px}
.ybv-step:last-child{padding-bottom:0}
.ybv-step::before{content:"";position:absolute;left:14px;top:30px;bottom:0;width:1px;background:var(--ybv-hair)}
.ybv-step:last-child::before{display:none}
.ybv-step-num{position:relative;z-index:1;width:30px;height:30px;border-radius:2px;background:var(--ybv-accent-soft);color:var(--ybv-accent-text);font:600 11px/30px var(--ybv-mono);text-align:center}
.ybv-step.is-key .ybv-step-num{background:var(--ybv-accent);color:var(--ybv-surface);box-shadow:0 0 0 4px var(--ybv-accent-soft)}
.ybv-step.is-key .ybv-step-title{color:var(--ybv-accent-text)}
.ybv-step-title{font-size:15px;line-height:1.45;font-weight:600;padding-top:4px}
.ybv-step-text{margin-top:6px;font-size:14px;line-height:1.68;color:var(--ybv-ink-2);max-width:38ch}

.ybv-layers{display:grid;gap:0}
.ybv-layer{position:relative;display:grid;grid-template-columns:118px minmax(0,1fr);gap:18px;padding:14px 18px;border-top:1px solid var(--ybv-hair);border-left:3px solid var(--ybv-item-accent,var(--ybv-accent));background:linear-gradient(90deg,color-mix(in srgb,var(--ybv-item-accent,var(--ybv-accent)) 7%,transparent),transparent 58%)}
.ybv-layer:last-child{border-bottom:1px solid var(--ybv-hair)}
.ybv-layer::before{content:attr(data-layer);position:absolute;right:10px;top:8px;font:600 30px/1 var(--ybv-mono);color:color-mix(in srgb,var(--ybv-item-accent,var(--ybv-accent)) 14%,transparent);pointer-events:none}
.ybv-layer-label{padding-top:3px;font:600 11px/1.45 var(--ybv-mono);letter-spacing:.06em;color:color-mix(in srgb,var(--ybv-item-accent,var(--ybv-accent)) 70%,var(--ybv-ink))}
.ybv-layer-title{position:relative;font-size:16px;line-height:1.45;font-weight:600}
.ybv-layer-text{position:relative;margin-top:3px;font-size:14px;line-height:1.68;color:var(--ybv-ink-2);max-width:60ch}

.ybv-compare{display:grid;gap:0}
.ybv-cmp-head{display:grid;grid-template-columns:110px repeat(var(--cols,2),minmax(0,1fr));gap:14px;border-top:2px solid var(--ybv-ink);background:transparent}
.ybv-cmp-corner{position:relative;border-top:2px solid transparent}
.ybv-cmp-corner span{position:absolute;left:2px;top:19px;font:600 10.5px/1.4 var(--ybv-mono);letter-spacing:.12em;color:var(--ybv-ink-3)}
.ybv-cmp-col{--ybv-col-strong:color-mix(in srgb,var(--col-accent,var(--ybv-accent)) 72%,var(--ybv-ink));padding:17px 19px 19px;border-top:2px solid var(--ybv-col-strong);background:linear-gradient(180deg,color-mix(in srgb,var(--col-accent,var(--ybv-accent)) 8%,var(--ybv-surface)),var(--ybv-surface) 78%)}
.ybv-cmp-label{font:600 10.5px/1.4 var(--ybv-mono);letter-spacing:.1em;color:color-mix(in srgb,var(--col-accent,var(--ybv-accent)) 70%,var(--ybv-ink));text-transform:uppercase}
.ybv-cmp-title{margin-top:7px;font-family:var(--ybv-serif);font-size:20px;line-height:1.35;font-weight:600;letter-spacing:-.01em}
.ybv-cmp-text{margin-top:6px;font-size:13.5px;line-height:1.62;color:var(--ybv-ink-2)}
.ybv-cmp-rows{border-top:1px solid var(--ybv-hair)}
.ybv-cmp-row{display:grid;grid-template-columns:110px repeat(var(--cols,2),minmax(0,1fr));gap:14px;align-items:start;padding:10px 0;border-bottom:1px solid var(--ybv-hair)}
.ybv-cmp-row:nth-child(even){background:color-mix(in srgb,var(--ybv-paper) 46%,transparent)}
.ybv-cmp-row:last-child{border-bottom:0}
.ybv-cmp-dim{padding-left:2px;font:600 11px/1.55 var(--ybv-mono);letter-spacing:.04em;color:var(--ybv-ink-3)}
.ybv-cmp-val{font-size:13.5px;line-height:1.6;color:var(--ybv-ink-2);overflow-wrap:anywhere}
.ybv-cmp-narrow{display:none}
.ybv-cmp-card{--ybv-col-strong:color-mix(in srgb,var(--col-accent,var(--ybv-accent)) 72%,var(--ybv-ink));padding:13px 14px;border-left:3px solid var(--ybv-col-strong);background:linear-gradient(90deg,color-mix(in srgb,var(--col-accent,var(--ybv-accent)) 7%,transparent),transparent 72%)}
.ybv-cmp-pair{display:grid;grid-template-columns:82px minmax(0,1fr);gap:8px;padding:5px 0;border-top:1px solid var(--ybv-hair);font-size:13px;line-height:1.55}
.ybv-cmp-pair b{font:600 10.5px/1.55 var(--ybv-mono);color:var(--ybv-ink-3);letter-spacing:.03em}
.ybv-cmp-pair span{color:var(--ybv-ink-2);overflow-wrap:anywhere}

.ybv-matrix{display:grid;grid-template-columns:minmax(0,1fr);grid-template-rows:auto auto 24px;gap:0}
.ybv-mx-axis-y{grid-row:1;grid-column:1;padding:0 0 8px 3px;text-align:left;font:600 10.5px/1.4 var(--ybv-mono);letter-spacing:.08em;color:var(--ybv-ink-3)}
.ybv-mx-grid{grid-row:2;grid-column:1;display:grid;grid-template-columns:1fr 1fr;gap:1px;border:1px solid var(--ybv-hair);background:var(--ybv-hair)}
.ybv-mx-cell{position:relative;min-height:146px;padding:17px 19px;background:var(--ybv-surface);--cell-accent:var(--ybv-accent)}
.ybv-mx-cell:nth-child(1){background:linear-gradient(135deg,color-mix(in srgb,var(--cell-accent) 7%,var(--ybv-surface)),var(--ybv-surface) 72%)}
.ybv-mx-cell:nth-child(2){background:linear-gradient(225deg,color-mix(in srgb,var(--ybv-paper) 64%,var(--ybv-surface)),var(--ybv-surface) 72%)}
.ybv-mx-cell:nth-child(3){background:linear-gradient(45deg,color-mix(in srgb,var(--ybv-paper) 64%,var(--ybv-surface)),var(--ybv-surface) 72%)}
.ybv-mx-cell:nth-child(4){background:linear-gradient(315deg,color-mix(in srgb,var(--cell-accent) 5%,var(--ybv-surface)),var(--ybv-surface) 72%)}
.ybv-mx-cell.is-key{box-shadow:inset 0 0 0 2px color-mix(in srgb,var(--cell-accent) 60%,transparent)}
.ybv-mx-label{font:600 10.5px/1.4 var(--ybv-mono);letter-spacing:.09em;color:color-mix(in srgb,var(--cell-accent) 70%,var(--ybv-ink));text-transform:uppercase}
.ybv-mx-title{margin-top:7px;font-size:16px;line-height:1.42;font-weight:600}
.ybv-mx-text{margin-top:5px;font-size:13.5px;line-height:1.62;color:var(--ybv-ink-2)}
.ybv-mx-axis-x{grid-row:3;grid-column:1;padding-top:8px;text-align:right;font:600 10.5px/1.4 var(--ybv-mono);letter-spacing:.08em;color:var(--ybv-ink-3)}

.ybv-bars{display:grid}
.ybv-bar-scale{display:grid;grid-template-columns:140px minmax(0,1fr) 82px;gap:16px;align-items:end;padding-bottom:4px}
.ybv-bar-scale-track{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));padding-right:10px;font:500 10.5px/1.3 var(--ybv-mono);letter-spacing:.04em;color:var(--ybv-ink-3);font-variant-numeric:tabular-nums}
.ybv-bar-scale-track span:nth-child(2){text-align:center}
.ybv-bar-scale-track span:last-child{text-align:right}
.ybv-bar-row{display:grid;grid-template-columns:140px minmax(0,1fr) 82px;gap:16px;align-items:center;padding:12px 0;border-top:1px solid var(--ybv-hair)}
.ybv-bar-row:first-child{border-top:0}
.ybv-bar-label{font-size:14.5px;line-height:1.45;font-weight:500}
.ybv-bar-row.is-key .ybv-bar-label{color:var(--ybv-accent-text);font-weight:600}
.ybv-bar-track{height:12px;border-left:1px solid var(--ybv-line-2);background:repeating-linear-gradient(90deg,color-mix(in srgb,var(--ybv-line) 82%,transparent) 0 1px,transparent 1px 25%);overflow:hidden}
.ybv-bar-fill{height:100%;background:linear-gradient(90deg,var(--ybv-accent),color-mix(in srgb,var(--ybv-accent) 60%,var(--ybv-gold)));box-shadow:inset 0 1px 0 color-mix(in srgb,#fff 20%,transparent)}
.ybv-bar-row.is-key .ybv-bar-fill{background:linear-gradient(90deg,var(--ybv-accent),color-mix(in srgb,var(--ybv-accent) 66%,var(--ybv-ink)))}
.ybv-bar-value{text-align:right;white-space:nowrap;padding-right:10px;font:600 12px/1.4 var(--ybv-mono);color:var(--ybv-ink);font-variant-numeric:tabular-nums}
.ybv-bar-note{margin:-2px 0 10px 156px;font-size:12.5px;line-height:1.55;color:var(--ybv-ink-3)}

.ybv-metrics{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));border-top:1px solid var(--ybv-hair)}
.ybv-metrics.is-count-3{grid-template-columns:repeat(2,minmax(0,1fr))}
.ybv-metrics.is-count-4{grid-template-columns:repeat(3,minmax(0,1fr))}
.ybv-metric{padding:17px 19px;border-bottom:1px solid var(--ybv-hair);border-right:1px solid var(--ybv-hair)}
.ybv-metric:last-child{border-right:0}
.ybv-metric:first-child{grid-column:1/-1;display:grid;grid-template-columns:minmax(0,auto) minmax(0,1fr);grid-template-areas:"value label" "value text";column-gap:22px;align-items:end;padding:22px 19px;border-right:0}
.ybv-metric-value{display:flex;align-items:baseline;flex-wrap:nowrap;min-width:0;font-family:var(--ybv-serif);font-size:clamp(28px,2.9cqw,36px);font-weight:600;line-height:1.05;letter-spacing:-.04em;color:var(--ybv-ink);font-variant-numeric:tabular-nums;white-space:nowrap}
.ybv-metric-number{min-width:0;overflow-wrap:anywhere}
.ybv-metric-unit{flex:none;margin-left:.16em;font-family:var(--ybv-mono);font-size:clamp(12px,.28em,20px);font-weight:600;line-height:1;letter-spacing:.04em;color:var(--ybv-ink-2);white-space:nowrap}
.ybv-metric:first-child .ybv-metric-value{grid-area:value;font-size:clamp(38px,5.2cqw,64px);line-height:.98;color:var(--ybv-accent-text)}
.ybv-metric-label{margin-top:7px;font:600 11px/1.45 var(--ybv-mono);letter-spacing:.04em;color:color-mix(in srgb,var(--ybv-ink-3) 78%,var(--ybv-ink));text-transform:uppercase;text-wrap:pretty}
.ybv-metric:first-child .ybv-metric-label{grid-area:label;margin-top:0}
.ybv-metric-text{margin-top:4px;font-size:13px;line-height:1.58;color:var(--ybv-ink-2);max-width:30ch}
.ybv-metric:first-child .ybv-metric-text{grid-area:text;margin-top:4px;max-width:36ch}
.ybv-metrics.is-count-2{grid-template-columns:minmax(0,1.18fr) minmax(0,.82fr)}
.ybv-metrics.is-count-2 .ybv-metric:first-child{grid-column:auto;grid-template-columns:minmax(0,1fr);grid-template-areas:"value" "label" "text";align-items:start;padding:24px 22px;border-right:1px solid var(--ybv-hair)}
.ybv-metrics.is-count-2 .ybv-metric:first-child .ybv-metric-value{font-size:clamp(52px,7cqw,86px)}
.ybv-metrics.is-count-2 .ybv-metric:first-child .ybv-metric-label{margin-top:9px}
.ybv-metrics.is-count-2 .ybv-metric:last-child{display:flex;flex-direction:column;justify-content:flex-end;padding:24px 22px}
.ybv-metrics.is-count-2 .ybv-metric:last-child .ybv-metric-value{font-size:clamp(32px,4.2cqw,48px)}
.ybv-metrics.is-count-3{grid-template-columns:minmax(0,1.24fr) minmax(0,.76fr);grid-template-rows:repeat(2,minmax(0,1fr))}
.ybv-metrics.is-count-4{grid-template-columns:minmax(0,1.12fr) minmax(0,1fr);grid-template-rows:repeat(3,minmax(0,1fr))}
.ybv-metrics.is-count-3 .ybv-metric:first-child,.ybv-metrics.is-count-4 .ybv-metric:first-child{grid-column:1;grid-row:1/-1;grid-template-columns:minmax(0,1fr);grid-template-areas:"value" "label" "text";grid-template-rows:minmax(0,1fr) auto auto;align-content:stretch;align-items:start;padding:24px 24px 22px;border-right:1px solid var(--ybv-hair)}
.ybv-metrics.is-count-3 .ybv-metric:first-child .ybv-metric-value,.ybv-metrics.is-count-4 .ybv-metric:first-child .ybv-metric-value{align-self:center;font-size:clamp(54px,8.8cqw,112px)}
.ybv-metrics.is-count-3 .ybv-metric:first-child .ybv-metric-label,.ybv-metrics.is-count-4 .ybv-metric:first-child .ybv-metric-label{margin-top:8px}
.ybv-metrics.is-count-3 .ybv-metric:first-child .ybv-metric-text,.ybv-metrics.is-count-4 .ybv-metric:first-child .ybv-metric-text{max-width:34ch}
.ybv-metrics.is-count-3 .ybv-metric:not(:first-child),.ybv-metrics.is-count-4 .ybv-metric:not(:first-child){display:flex;flex-direction:column;justify-content:center;padding:15px 22px;border-right:0}
.ybv-metrics.is-count-3 .ybv-metric:not(:first-child) .ybv-metric-value,.ybv-metrics.is-count-4 .ybv-metric:not(:first-child) .ybv-metric-value{font-size:clamp(28px,3.4cqw,42px)}

.ybv-quote{position:relative;padding:10px 0 4px}
.ybv-quote::before{content:"“";position:absolute;right:10px;top:-54px;font:700 clamp(110px,13cqw,190px)/1 var(--ybv-serif);color:color-mix(in srgb,var(--ybv-accent) 11%,transparent);pointer-events:none}
.ybv-quote blockquote{position:relative;margin:0;max-width:24em;font-family:var(--ybv-serif);font-size:clamp(25px,3.1cqw,40px);line-height:1.52;font-weight:500;letter-spacing:-.01em;color:var(--ybv-ink);line-break:strict;word-break:keep-all;overflow-wrap:anywhere;text-wrap:pretty}
.ybv-quote-attr{margin-top:14px;font:600 11px/1.5 var(--ybv-mono);letter-spacing:.08em;color:var(--ybv-ink-3)}
.ybv-quote-text{margin:13px 0 0;max-width:60ch;font-size:13.5px;line-height:1.7;color:var(--ybv-ink-2)}

.ybv.is-kind-quote .ybv-head{padding-top:clamp(14px,2cqw,24px)}
.ybv.is-kind-quote .ybv-title{max-width:34em;padding-left:0;font-family:var(--ybv-sans);font-size:clamp(17px,1.55cqw,19px);font-weight:500;line-height:1.55;letter-spacing:0;color:var(--ybv-ink-2)}
.ybv.is-kind-quote .ybv-body{margin-top:clamp(10px,1.4cqw,18px)}

@container (min-width:720px){
  .ybv-timeline{grid-auto-flow:column;grid-auto-columns:minmax(0,1fr);position:relative}
  .ybv-timeline::before{content:"";position:absolute;left:0;right:0;top:35px;height:1px;background:var(--ybv-hair)}
  .ybv-tl-item{grid-template-columns:minmax(0,1fr);gap:0;padding:0 24px 0 0}
  .ybv-tl-item+.ybv-tl-item{padding-left:24px;border-left:1px solid var(--ybv-hair)}
  .ybv-tl-date{margin-bottom:18px;padding-top:0;text-align:left;font-size:12px}
  .ybv-tl-content{padding-left:0;padding-top:18px}
  .ybv-tl-content::before{display:none}
  .ybv-tl-dot{left:0;top:0;width:10px;height:10px}
  .ybv-tl-title{margin-top:20px;font-size:16px}
  .ybv-tl-text{font-size:14px;max-width:27ch}
  .ybv-tl-meta{font-size:11px}
  .ybv-tl-item.is-key .ybv-tl-dot{box-shadow:0 0 0 5px var(--ybv-accent-soft)}

  .ybv-process{grid-auto-flow:column;grid-auto-columns:minmax(0,1fr);gap:0}
  .ybv-step{grid-template-columns:minmax(0,1fr);gap:0;padding:0 26px 0 0}
  .ybv-step::before{left:34px;right:0;top:15px;bottom:auto;width:auto;height:1px}
  .ybv-step::after{content:"";position:absolute;right:9px;top:11px;width:6px;height:6px;border-top:1px solid var(--ybv-line-2);border-right:1px solid var(--ybv-line-2);transform:rotate(45deg)}
  .ybv-step:last-child::after{display:none}
  .ybv-step-num{width:32px;height:32px;line-height:32px;font-size:11px}
  .ybv-step-title{margin-top:20px;padding-top:0;font-size:16px}
  .ybv-step-text{font-size:14px;max-width:27ch}

  .ybv-layer{grid-template-columns:132px minmax(0,1fr);padding:15px 19px}
  .ybv-layer:nth-child(2){margin-left:14px}
  .ybv-layer:nth-child(3){margin-left:28px}
  .ybv-layer:nth-child(4){margin-left:42px}
  .ybv-layer:nth-child(5){margin-left:56px}
  .ybv-layer-title{font-size:17px}
  .ybv-layer-text{font-size:14px;max-width:56ch}

  .ybv-cmp-head{gap:1px}
  .ybv-cmp-col{padding:19px 21px 21px}
  .ybv-cmp-title{font-size:22px}
  .ybv-cmp-text{font-size:14px;max-width:38ch}
  .ybv-cmp-row{grid-template-columns:120px repeat(var(--cols,2),minmax(0,1fr));gap:16px;padding:11px 0}
  .ybv-cmp-dim{font-size:11.5px}
  .ybv-cmp-val{font-size:14px}

  .ybv-mx-cell{min-height:156px;padding:18px 20px}
  .ybv-mx-title{font-size:17px}
  .ybv-mx-text{font-size:14px;margin-top:5px}

  .ybv-bar-row{grid-template-columns:150px minmax(0,1fr) 88px;gap:18px;padding:13px 0}
  .ybv-bar-scale{grid-template-columns:150px minmax(0,1fr) 88px;gap:18px}
  .ybv-bar-track{height:14px}
  .ybv-bar-label{font-size:15px}
  .ybv-bar-value{font-size:13px}
  .ybv-bar-note{margin-left:168px;font-size:13px}
}

@container (max-width:719px){
  .ybv-head{grid-template-columns:minmax(0,1fr);gap:12px}
  .ybv-title{font-size:clamp(23px,6.2cqw,30px)}
  .ybv-sub{padding-top:0;border-top:0;max-width:100%}
  .ybv-layer{grid-template-columns:96px minmax(0,1fr);gap:12px;padding:12px 14px}
  .ybv-layer-title,.ybv-layer-text{padding-right:44px}
  .ybv-mx-grid{grid-template-columns:1fr 1fr}
  .ybv-mx-cell{min-height:124px;padding:12px 13px}
  .ybv-mx-title{font-size:15px}
  .ybv-mx-text{font-size:13px}
  .ybv-metric:first-child{grid-template-columns:minmax(0,auto) minmax(0,1fr);column-gap:14px;padding:18px 14px}
  .ybv-metric:first-child .ybv-metric-value{font-size:clamp(32px,8cqw,46px)}
  .ybv-metric{padding:14px}
  .ybv-metrics.is-count-3{grid-template-columns:repeat(2,minmax(0,1fr));grid-template-rows:auto}
  .ybv-metrics.is-count-4{grid-template-columns:repeat(3,minmax(0,1fr));grid-template-rows:auto}
  .ybv-metrics.is-count-3 .ybv-metric:first-child,.ybv-metrics.is-count-4 .ybv-metric:first-child{grid-column:1/-1;grid-row:auto;grid-template-columns:minmax(0,auto) minmax(0,1fr);grid-template-areas:"value label" "value text";grid-template-rows:auto;align-items:end;padding:18px 14px;border-right:0}
  .ybv-metrics.is-count-3 .ybv-metric:first-child .ybv-metric-value,.ybv-metrics.is-count-4 .ybv-metric:first-child .ybv-metric-value{align-self:end;font-size:clamp(32px,8cqw,46px)}
  .ybv-metrics.is-count-3 .ybv-metric:not(:first-child),.ybv-metrics.is-count-4 .ybv-metric:not(:first-child){display:block;padding:14px;border-right:1px solid var(--ybv-hair)}
  .ybv-metrics.is-count-3 .ybv-metric:not(:first-child) .ybv-metric-value,.ybv-metrics.is-count-4 .ybv-metric:not(:first-child) .ybv-metric-value{font-size:clamp(26px,4.6cqw,34px)}
  .ybv-metrics.is-count-3 .ybv-metric:last-child,.ybv-metrics.is-count-4 .ybv-metric:last-child{border-right:0}
  .ybv-bar-row{grid-template-columns:104px minmax(0,1fr) 78px;gap:10px}
  .ybv-bar-scale{grid-template-columns:104px minmax(0,1fr) 78px;gap:10px}
  .ybv-bar-note{margin-left:114px}
}

@container (max-width:479px){
  .ybv-cmp-head,.ybv-cmp-rows{display:none}
  .ybv-cmp-narrow{display:grid;gap:10px}
}

@container (max-width:430px){
  .ybv{padding-top:14px}
  .ybv-mast{grid-template-columns:auto auto minmax(8px,1fr);gap:7px}
  .ybv-fig,.ybv-kicker{font-size:10.5px;letter-spacing:.08em}
  .ybv-title{font-size:22px}
  .ybv-tl-item{grid-template-columns:max-content minmax(0,1fr);gap:10px}
  .ybv-tl-content{padding-left:16px}
  .ybv-layer{grid-template-columns:78px minmax(0,1fr);gap:9px;padding:10px 11px}
  .ybv-layer-label{font-size:10.5px}
  .ybv-cmp-card{padding:11px}
  .ybv-mx-axis-y{font-size:10.5px}
  .ybv-mx-cell{padding:9px;min-height:112px}
  .ybv-mx-label{font-size:10.5px}
  .ybv-mx-title{font-size:14px}
  .ybv-mx-text{font-size:12.5px}
  .ybv-bar-row{grid-template-columns:82px minmax(0,1fr) 62px;gap:8px}
  .ybv-bar-scale{grid-template-columns:82px minmax(0,1fr) 62px;gap:8px}
  .ybv-bar-label{font-size:13px}
  .ybv-bar-value{font-size:11px}
  .ybv-bar-note{margin-left:90px;font-size:12px}
  .ybv-metrics{grid-template-columns:1fr}
  .ybv-metrics.is-count-2{grid-template-columns:1fr}
  .ybv-metrics.is-count-3,.ybv-metrics.is-count-4{grid-template-columns:1fr}
  .ybv-metrics.is-count-3 .ybv-metric:first-child,.ybv-metrics.is-count-4 .ybv-metric:first-child{grid-column:auto;grid-row:auto}
  .ybv-metrics.is-count-3 .ybv-metric:not(:first-child),.ybv-metrics.is-count-4 .ybv-metric:not(:first-child){display:block;padding:14px;border-right:0}
  .ybv-metrics.is-count-2 .ybv-metric:first-child{border-right:0}
  .ybv-metrics.is-count-2 .ybv-metric:first-child .ybv-metric-value{font-size:38px}
  .ybv-metric{border-right:0}
  .ybv-metric:first-child{grid-template-columns:minmax(0,1fr);grid-template-areas:"value" "label" "text";gap:0}
  .ybv-metric:first-child .ybv-metric-value{font-size:38px}
  .ybv-quote blockquote{font-size:22px}
}

@media print{.ybw{break-inside:avoid}}

/* V2: black / white / grey editorial skin + aligned compare + pillar layers. */
.ybv,
.ybv.is-gold,
.ybv.is-green,
.ybv.is-red,
.ybv.is-ink{
  --ybv-surface:#ffffff;
  --ybv-paper:#f5f5f5;
  --ybv-ink:#1a1a1a;
  --ybv-ink-2:#4a4a4a;
  --ybv-ink-3:#707070;
  --ybv-line:#e3e3e3;
  --ybv-line-2:#cacaca;
  --ybv-blue:#1a1a1a;
  --ybv-gold:#1a1a1a;
  --ybv-green:#1a1a1a;
  --ybv-red:#1a1a1a;
  --ybv-accent:#1a1a1a;
  --ybv-accent-soft:rgb(26 26 26 / .07);
  --ybv-accent-text:#1a1a1a;
  --ybv-hair:#e3e3e3;
}

html[data-mode="dark"] .ybv,
html[data-mode="dark"] .ybv.is-gold,
html[data-mode="dark"] .ybv.is-green,
html[data-mode="dark"] .ybv.is-red,
html[data-mode="dark"] .ybv.is-ink{
  --ybv-surface:#161616;
  --ybv-paper:#1d1d1d;
  --ybv-ink:#ededed;
  --ybv-ink-2:#b8b8b8;
  --ybv-ink-3:#878787;
  --ybv-line:#2a2a2a;
  --ybv-line-2:#444444;
  --ybv-blue:#ededed;
  --ybv-gold:#ededed;
  --ybv-green:#ededed;
  --ybv-red:#ededed;
  --ybv-accent:#ededed;
  --ybv-accent-soft:rgb(237 237 237 / .08);
  --ybv-accent-text:#ededed;
  --ybv-hair:#2a2a2a;
}

.ybv .ybv-fig,
.ybv .ybv-kicker{
  color:var(--ybv-ink-2);
  font:600 12px/1.2 var(--ybv-sans);
  letter-spacing:.04em;
}

.ybv .ybv-kicker{color:var(--ybv-accent-text)}

.ybv .ybv-title{
  font-size:clamp(20px,2.3cqw,26px);
  line-height:1.34;
  letter-spacing:0;
}

.ybv .ybv-tl-date,
.ybv .ybv-tl-meta,
.ybv .ybv-step-num,
.ybv .ybv-layer-label,
.ybv .ybv-cmp-corner span,
.ybv .ybv-cmp-label,
.ybv .ybv-cmp-dim,
.ybv .ybv-cmp-pair b,
.ybv .ybv-mx-axis-y,
.ybv .ybv-mx-label,
.ybv .ybv-mx-axis-x,
.ybv .ybv-bar-scale-track,
.ybv .ybv-metric-label,
.ybv .ybv-quote-attr{
  font-size:12px;
  letter-spacing:.02em;
}

/* Layers: three parallel pillars resting on one shared baseline. */
.ybv .ybv-layers{
  display:grid;
  grid-template-columns:repeat(3,minmax(0,1fr));
  gap:0 28px;
  padding-bottom:16px;
  border-bottom:1px solid var(--ybv-line-2);
  counter-reset:ybv-pillar;
}

.ybv .ybv-layer{
  display:block;
  min-width:0;
  margin-left:0;
  padding:14px 0 0;
  border:0;
  border-top:2px solid var(--ybv-ink);
  border-radius:0;
  background:transparent;
  counter-increment:ybv-pillar;
}

.ybv .ybv-layer::before{
  content:counter(ybv-pillar,decimal-leading-zero);
  position:static;
  display:block;
  margin-bottom:8px;
  color:var(--ybv-ink-3);
  font:600 12px/1.2 var(--ybv-mono);
  letter-spacing:.06em;
}

.ybv .ybv-layer-label{
  display:block;
  margin:0 0 6px;
  color:var(--ybv-ink-2);
  font:600 13px/1.4 var(--ybv-sans);
  letter-spacing:.04em;
}

.ybv .ybv-layer-title{
  margin:0 0 8px;
  padding:0;
  color:var(--ybv-ink);
  font-family:var(--ybv-serif);
  font-size:21px;
  font-weight:600;
  line-height:1.35;
  letter-spacing:0;
}

.ybv .ybv-layer-text{
  margin:0;
  padding:0;
  max-width:none;
  color:var(--ybv-ink-2);
  font-size:14px;
  line-height:1.72;
}

.ybv .ybv-layer.is-key{border-top-color:var(--ybv-ink)}

/* Compare: one shared rail + two aligned lanes + a continuous centre rule. */
.ybv .ybv-cmp-head{
  grid-template-columns:96px repeat(var(--cols,2),minmax(0,1fr));
  gap:0 22px;
  border-top:1px solid var(--ybv-ink);
  background:transparent;
}

.ybv .ybv-cmp-corner{
  display:flex;
  align-items:flex-end;
  border-top:0;
}

.ybv .ybv-cmp-corner span{
  position:static;
  padding-bottom:2px;
  color:var(--ybv-ink-3);
  font:600 12px/1.2 var(--ybv-sans);
  letter-spacing:.04em;
}

.ybv .ybv-cmp-col{
  padding:16px 0 18px;
  border-top:0;
  background:transparent;
}

.ybv .ybv-cmp-col:nth-child(2){padding-right:22px}

.ybv .ybv-cmp-col:nth-child(3){
  padding-left:22px;
  border-left:1px solid var(--ybv-line);
}

.ybv .ybv-cmp-label{
  color:var(--ybv-ink-2);
  font:600 12px/1.4 var(--ybv-sans);
  letter-spacing:.04em;
  text-transform:none;
}

.ybv .ybv-cmp-title{
  margin-top:8px;
  font-family:var(--ybv-serif);
  font-size:24px;
  font-weight:600;
  line-height:1.32;
  letter-spacing:0;
}

.ybv .ybv-cmp-text{
  margin-top:8px;
  max-width:none;
  color:var(--ybv-ink-2);
  font-size:14px;
  line-height:1.65;
}

.ybv .ybv-cmp-rows{border-top:1px solid var(--ybv-ink-2)}

.ybv .ybv-cmp-row{
  grid-template-columns:96px repeat(var(--cols,2),minmax(0,1fr));
  gap:0 22px;
  align-items:start;
  padding:13px 0;
  border-bottom:1px solid var(--ybv-line);
  background:transparent;
}

.ybv .ybv-cmp-row:nth-child(even){background:transparent}
.ybv .ybv-cmp-row:last-child{border-bottom:0}
.ybv .ybv-cmp-row > .ybv-cmp-val:nth-child(2){padding-right:22px}

.ybv .ybv-cmp-row > .ybv-cmp-val:nth-child(3){
  padding-left:22px;
  border-left:1px solid var(--ybv-line);
}

.ybv .ybv-cmp-dim{
  padding-left:0;
  color:var(--ybv-ink-3);
  font:500 12px/1.7 var(--ybv-sans);
  letter-spacing:.02em;
}

.ybv .ybv-cmp-val{
  color:var(--ybv-ink);
  font-size:15px;
  line-height:1.65;
}

@container (max-width:719px){
  .ybv .ybv-layers{
    grid-template-columns:1fr;
    gap:0;
    padding-bottom:0;
    border-bottom:0;
  }

  .ybv .ybv-layer{
    padding:14px 0 16px;
    border-top:1px solid var(--ybv-line-2);
  }

  .ybv .ybv-layer:first-child{border-top:2px solid var(--ybv-ink)}
}

/* V2 process: sequential stage ledger rows, distinct from parallel layer pillars. */
.ybv .ybv-process{
  display:grid;
  grid-auto-flow:row;
  grid-auto-columns:auto;
  gap:0;
  border:0;
}

.ybv .ybv-step,
.ybv .ybv-step:last-child{
  position:relative;
  display:grid;
  grid-template-columns:128px minmax(0,1fr);
  column-gap:clamp(18px,2.4cqw,28px);
  align-items:start;
  padding:14px 0;
  border:0;
  border-left:0;
}

.ybv .ybv-step:first-child{padding-top:2px}
.ybv .ybv-step:last-child{padding-bottom:2px}
.ybv .ybv-step.is-key{padding-top:14px}
.ybv .ybv-step::before,
.ybv .ybv-step::after{display:none}

.ybv .ybv-step-num + div{
  display:grid;
  grid-template-columns:minmax(0,.82fr) minmax(0,1.18fr);
  column-gap:clamp(20px,3.2cqw,44px);
  align-items:start;
  min-width:0;
}

.ybv .ybv-step-num,
.ybv .ybv-step.is-key .ybv-step-num{
  position:relative;
  z-index:auto;
  display:flex;
  align-items:center;
  gap:8px;
  width:auto;
  height:auto;
  margin:0;
  padding:2px 0 0;
  background:transparent;
  color:var(--ybv-ink-3);
  font:600 12px/1.3 var(--ybv-sans);
  letter-spacing:.04em;
  text-align:left;
  box-shadow:none;
}

.ybv .ybv-step.is-key .ybv-step-num{color:var(--ybv-ink)}

.ybv .ybv-step-num::before{
  content:"";
  flex:none;
  width:6px;
  height:6px;
  border:1px solid var(--ybv-line-2);
  background:transparent;
}

.ybv .ybv-step.is-key .ybv-step-num::before{
  border-color:var(--ybv-ink);
  background:var(--ybv-ink);
}

.ybv .ybv-step-num::after{display:none}

.ybv .ybv-step-title{
  margin:0;
  padding:0;
  color:var(--ybv-ink-2);
  font-family:var(--ybv-serif);
  font-size:clamp(19px,1.95cqw,21px);
  font-weight:600;
  line-height:1.38;
  letter-spacing:0;
}

.ybv .ybv-step.is-key .ybv-step-title{color:var(--ybv-ink)}

.ybv .ybv-step-text{
  margin:0;
  padding:2px 0 0;
  max-width:none;
  color:var(--ybv-ink-2);
  font-size:14px;
  line-height:1.72;
}

@container (max-width:719px){
  .ybv .ybv-step,
  .ybv .ybv-step:last-child{
    grid-template-columns:88px minmax(0,1fr);
    column-gap:14px;
    padding:12px 0;
  }

  .ybv .ybv-step:first-child{padding-top:2px}
  .ybv .ybv-step:last-child{padding-bottom:2px}
  .ybv .ybv-step.is-key{padding-top:12px}
  .ybv .ybv-step-num + div{display:block}
  .ybv .ybv-step-num,
  .ybv .ybv-step.is-key .ybv-step-num{padding-top:3px}
  .ybv .ybv-step-title{margin-bottom:6px}
}

/* V2 metrics: one figure per ledger row, aligned like an editorial stat sheet. */
.ybv .ybv-metrics,
.ybv .ybv-metrics.is-count-2,
.ybv .ybv-metrics.is-count-3,
.ybv .ybv-metrics.is-count-4{
  display:block;
  border-top:1px solid var(--ybv-ink);
  border-bottom:1px solid var(--ybv-line-2);
}

.ybv .ybv-metrics .ybv-metric,
.ybv .ybv-metrics .ybv-metric:first-child,
.ybv .ybv-metrics .ybv-metric:last-child,
.ybv .ybv-metrics .ybv-metric:not(:first-child){
  display:grid;
  grid-template-columns:minmax(0,46fr) minmax(0,54fr);
  grid-template-areas:"value label" "value text";
  grid-template-rows:auto auto;
  align-items:center;
  column-gap:clamp(24px,3.8cqw,52px);
  row-gap:0;
  padding:16px 0;
  border:0;
  border-top:1px solid var(--ybv-line);
  background:transparent;
}

.ybv .ybv-metrics .ybv-metric:first-child{
  grid-column:auto;
  grid-row:auto;
  padding-top:20px;
  padding-bottom:20px;
  border-top:0;
}

.ybv .ybv-metrics .ybv-metric:last-child{padding-bottom:20px}

.ybv .ybv-metrics .ybv-metric .ybv-metric-value,
.ybv .ybv-metrics .ybv-metric:first-child .ybv-metric-value,
.ybv .ybv-metrics .ybv-metric:last-child .ybv-metric-value,
.ybv .ybv-metrics .ybv-metric:not(:first-child) .ybv-metric-value{
  grid-area:value;
  align-self:center;
  justify-self:start;
  color:var(--ybv-ink);
  font-family:var(--ybv-serif);
  font-size:clamp(26px,3.3cqw,42px);
  font-weight:600;
  line-height:1.04;
  letter-spacing:-.02em;
  white-space:nowrap;
}

.ybv .ybv-metrics .ybv-metric:first-child .ybv-metric-value{
  font-size:clamp(36px,4.8cqw,56px);
}

.ybv .ybv-metrics .ybv-metric .ybv-metric-unit{
  margin-left:.16em;
  color:var(--ybv-ink-2);
  font-family:var(--ybv-mono);
  font-size:clamp(12px,.34em,18px);
  font-weight:600;
  line-height:1;
  letter-spacing:.03em;
}

.ybv .ybv-metrics .ybv-metric .ybv-metric-label,
.ybv .ybv-metrics .ybv-metric:first-child .ybv-metric-label,
.ybv .ybv-metrics .ybv-metric:last-child .ybv-metric-label,
.ybv .ybv-metrics .ybv-metric:not(:first-child) .ybv-metric-label{
  grid-area:label;
  margin:0 0 5px;
  color:var(--ybv-ink-2);
  font:600 12px/1.45 var(--ybv-sans);
  letter-spacing:.04em;
  text-align:left;
  text-transform:none;
}

.ybv .ybv-metrics .ybv-metric .ybv-metric-text,
.ybv .ybv-metrics .ybv-metric:first-child .ybv-metric-text,
.ybv .ybv-metrics .ybv-metric:last-child .ybv-metric-text,
.ybv .ybv-metrics .ybv-metric:not(:first-child) .ybv-metric-text{
  grid-area:text;
  margin:0;
  max-width:46ch;
  color:var(--ybv-ink-2);
  font-size:14px;
  line-height:1.68;
}

@container (max-width:719px){
  .ybv .ybv-metrics .ybv-metric,
  .ybv .ybv-metrics .ybv-metric:first-child,
  .ybv .ybv-metrics .ybv-metric:last-child,
  .ybv .ybv-metrics .ybv-metric:not(:first-child){
    grid-template-columns:minmax(0,1fr);
    grid-template-areas:"value" "label" "text";
    grid-template-rows:auto;
    align-items:start;
    column-gap:0;
    padding:14px 0;
  }

  .ybv .ybv-metrics .ybv-metric:first-child{padding-top:16px;padding-bottom:16px}
  .ybv .ybv-metrics .ybv-metric:last-child{padding-bottom:18px}

  .ybv .ybv-metrics .ybv-metric .ybv-metric-value,
  .ybv .ybv-metrics .ybv-metric:first-child .ybv-metric-value,
  .ybv .ybv-metrics .ybv-metric:last-child .ybv-metric-value,
  .ybv .ybv-metrics .ybv-metric:not(:first-child) .ybv-metric-value{
    align-self:start;
    margin-bottom:8px;
    font-size:clamp(26px,7cqw,38px);
  }

  .ybv .ybv-metrics .ybv-metric:first-child .ybv-metric-value{
    font-size:clamp(36px,10cqw,52px);
  }

  .ybv .ybv-metrics .ybv-metric .ybv-metric-label,
  .ybv .ybv-metrics .ybv-metric:first-child .ybv-metric-label,
  .ybv .ybv-metrics .ybv-metric:last-child .ybv-metric-label,
  .ybv .ybv-metrics .ybv-metric:not(:first-child) .ybv-metric-label{
    margin-bottom:4px;
  }

  .ybv .ybv-metrics .ybv-metric .ybv-metric-text,
  .ybv .ybv-metrics .ybv-metric:first-child .ybv-metric-text,
  .ybv .ybv-metrics .ybv-metric:last-child .ybv-metric-text,
  .ybv .ybv-metrics .ybv-metric:not(:first-child) .ybv-metric-text{
    max-width:none;
  }
}

/* V2 timeline: one continuous axis with square nodes, no column dividers. */
.ybv .ybv-timeline{
  display:grid;
  grid-auto-flow:row;
  grid-auto-columns:auto;
  gap:0;
  position:relative;
}

.ybv .ybv-tl-item,
.ybv .ybv-tl-item:last-child{
  display:grid;
  grid-template-columns:max-content minmax(0,1fr);
  gap:16px;
  padding:0 0 22px;
  border-left:0;
}

.ybv .ybv-tl-item:last-child{padding-bottom:0}

.ybv .ybv-tl-date{
  padding-top:3px;
  text-align:right;
  font:600 12px/1.45 var(--ybv-mono);
  letter-spacing:.04em;
  color:var(--ybv-ink-3);
  white-space:nowrap;
}

.ybv .ybv-tl-item.is-key .ybv-tl-date{color:var(--ybv-ink)}

.ybv .ybv-tl-content{
  position:relative;
  padding-left:18px;
}

.ybv .ybv-tl-content::before{
  content:"";
  position:absolute;
  left:-1px;
  top:2px;
  bottom:-22px;
  width:1px;
  background:var(--ybv-line);
}

.ybv .ybv-tl-item:last-child .ybv-tl-content::before{bottom:0}

.ybv .ybv-tl-dot{
  position:absolute;
  left:-4px;
  top:6px;
  width:7px;
  height:7px;
  border-radius:0;
  background:var(--ybv-surface);
  border:1px solid var(--ybv-line-2);
  box-shadow:none;
}

.ybv .ybv-tl-item.is-key .ybv-tl-dot{
  left:-5px;
  top:5px;
  width:9px;
  height:9px;
  background:var(--ybv-ink);
  border-color:var(--ybv-ink);
  box-shadow:none;
}

.ybv .ybv-tl-title{
  margin-top:0;
  font-family:var(--ybv-serif);
  font-size:19px;
  font-weight:600;
  line-height:1.38;
  letter-spacing:0;
  color:var(--ybv-ink-2);
}

.ybv .ybv-tl-item.is-key .ybv-tl-title{color:var(--ybv-ink)}

.ybv .ybv-tl-text{
  margin-top:5px;
  max-width:none;
  font-size:14px;
  line-height:1.7;
  color:var(--ybv-ink-2);
}

.ybv .ybv-tl-meta{
  margin-top:6px;
  font:600 12px/1.45 var(--ybv-sans);
  letter-spacing:.04em;
  color:var(--ybv-ink-3);
}

@container (min-width:720px){
  .ybv .ybv-timeline{
    grid-auto-flow:column;
    grid-auto-columns:minmax(0,1fr);
    column-gap:26px;
  }

  .ybv .ybv-timeline::before{
    content:"";
    position:absolute;
    left:0;
    right:0;
    top:39px;
    height:1px;
    background:var(--ybv-line-2);
  }

  .ybv .ybv-tl-item,
  .ybv .ybv-tl-item:last-child{
    display:block;
    padding:0;
    border-left:0;
  }

  .ybv .ybv-tl-date{
    margin:0 0 22px;
    padding:0;
    text-align:left;
    font-size:12px;
  }

  .ybv .ybv-tl-content{padding:18px 0 0}
  .ybv .ybv-tl-content::before{display:none}

  .ybv .ybv-tl-dot{
    left:0;
    top:-4px;
    width:7px;
    height:7px;
  }

  .ybv .ybv-tl-item.is-key .ybv-tl-dot{
    left:-1px;
    top:-5px;
    width:9px;
    height:9px;
  }

  .ybv .ybv-tl-title{
    margin-top:10px;
    font-size:clamp(19px,2cqw,21px);
  }
}

/* V2 bars: clean solid bars, no grid stripes or row rules. */
.ybv .ybv-bars{display:grid}

.ybv .ybv-bar-scale{
  display:grid;
  grid-template-columns:104px minmax(0,1fr) 78px;
  gap:10px;
  align-items:end;
  padding:0 0 8px;
  border:0;
}

.ybv .ybv-bar-scale-track{
  padding-right:0;
  font:500 12px/1.3 var(--ybv-mono);
  letter-spacing:.02em;
  color:var(--ybv-ink-3);
}

.ybv .ybv-bar-row{
  display:grid;
  grid-template-columns:104px minmax(0,1fr) 78px;
  gap:10px;
  align-items:center;
  padding:11px 0;
  border:0;
  background:transparent;
}

.ybv .ybv-bar-label{
  font-size:14px;
  line-height:1.45;
  font-weight:500;
  color:var(--ybv-ink);
}

.ybv .ybv-bar-row.is-key .ybv-bar-label{
  color:var(--ybv-ink);
  font-weight:600;
}

.ybv .ybv-bar-track{
  height:10px;
  border:0;
  background:transparent;
  overflow:hidden;
}

.ybv .ybv-bar-fill{
  height:100%;
  background:var(--ybv-ink-2);
  box-shadow:none;
}

.ybv .ybv-bar-row.is-key .ybv-bar-fill{background:var(--ybv-ink)}

.ybv .ybv-bar-value{
  padding-right:0;
  text-align:right;
  font:600 12.5px/1.4 var(--ybv-mono);
  color:var(--ybv-ink);
  font-variant-numeric:tabular-nums;
}

.ybv .ybv-bar-note{
  margin:-2px 0 12px 114px;
  font-size:12.5px;
  line-height:1.55;
  color:var(--ybv-ink-3);
}

@container (min-width:720px){
  .ybv .ybv-bar-scale,
  .ybv .ybv-bar-row{
    grid-template-columns:140px minmax(0,1fr) 84px;
    gap:18px;
  }

  .ybv .ybv-bar-scale{padding-bottom:10px}
  .ybv .ybv-bar-row{padding:13px 0}
  .ybv .ybv-bar-track{height:11px}
  .ybv .ybv-bar-label{font-size:15px}
  .ybv .ybv-bar-value{font-size:13px}
  .ybv .ybv-bar-note{margin-left:158px;font-size:13px}
}

@container (max-width:430px){
  .ybv .ybv-bar-scale,
  .ybv .ybv-bar-row{
    grid-template-columns:86px minmax(0,1fr) 72px;
    gap:8px;
  }

  .ybv .ybv-bar-note{margin-left:94px}
}

/* V2 matrix: bare crosshair board with square markers, no outer box. */
.ybv .ybv-mx-axis-y{
  grid-row:1;
  grid-column:1;
  padding:0 0 10px;
  text-align:left;
  font:600 12px/1.4 var(--ybv-sans);
  letter-spacing:.04em;
  color:var(--ybv-ink-3);
}

.ybv .ybv-mx-axis-x{
  grid-row:3;
  grid-column:1;
  padding:10px 0 0;
  text-align:right;
  font:600 12px/1.4 var(--ybv-sans);
  letter-spacing:.04em;
  color:var(--ybv-ink-3);
}

.ybv .ybv-mx-grid{
  grid-row:2;
  grid-column:1;
  display:grid;
  grid-template-columns:minmax(0,1fr) minmax(0,1fr);
  gap:1px;
  border:0;
  background:var(--ybv-line);
}

.ybv .ybv-mx-grid .ybv-mx-cell{
  min-height:146px;
  padding:16px 20px 18px;
  background:var(--ybv-surface);
  border:0;
  box-shadow:none;
}

.ybv .ybv-mx-grid .ybv-mx-cell:nth-child(odd){padding-left:0}
.ybv .ybv-mx-grid .ybv-mx-cell:nth-child(even){padding-right:0}
.ybv .ybv-mx-grid .ybv-mx-cell.is-key{box-shadow:none}

.ybv .ybv-mx-label{
  display:flex;
  align-items:center;
  gap:8px;
  font:600 12px/1.4 var(--ybv-sans);
  letter-spacing:.04em;
  color:var(--ybv-ink-3);
  text-transform:none;
}

.ybv .ybv-mx-label::before{
  content:"";
  flex:none;
  width:6px;
  height:6px;
  border:1px solid var(--ybv-line-2);
  background:transparent;
}

.ybv .ybv-mx-cell.is-key .ybv-mx-label{color:var(--ybv-ink)}

.ybv .ybv-mx-cell.is-key .ybv-mx-label::before{
  border-color:var(--ybv-ink);
  background:var(--ybv-ink);
}

.ybv .ybv-mx-title{
  margin-top:8px;
  font-family:var(--ybv-serif);
  font-size:20px;
  line-height:1.38;
  font-weight:600;
  letter-spacing:0;
  color:var(--ybv-ink-2);
}

.ybv .ybv-mx-cell.is-key .ybv-mx-title{color:var(--ybv-ink)}

.ybv .ybv-mx-text{
  margin-top:6px;
  max-width:34ch;
  font-size:14px;
  line-height:1.68;
  color:var(--ybv-ink-2);
}

@container (max-width:719px){
  .ybv .ybv-mx-grid .ybv-mx-cell{
    min-height:0;
    padding:12px 14px 14px;
  }

  .ybv .ybv-mx-grid .ybv-mx-cell:nth-child(odd){padding-left:0}
  .ybv .ybv-mx-grid .ybv-mx-cell:nth-child(even){padding-right:0}
  .ybv .ybv-mx-title{font-size:18px}
}

/* V2 quote: epigraph hanging from a vertical rule, no oversized quote glyph. */
.ybv .ybv-quote{
  position:relative;
  padding:8px 0 6px 26px;
  border-left:2px solid var(--ybv-ink);
}

.ybv .ybv-quote::before{display:none}

.ybv .ybv-quote blockquote{
  position:relative;
  margin:0;
  max-width:24em;
  font-family:var(--ybv-serif);
  font-size:clamp(24px,3.3cqw,36px);
  line-height:1.48;
  font-weight:500;
  letter-spacing:0;
  color:var(--ybv-ink);
}

.ybv .ybv-quote-attr{
  margin-top:16px;
  font:600 12px/1.5 var(--ybv-sans);
  letter-spacing:.04em;
  color:var(--ybv-ink-3);
}

.ybv .ybv-quote-text{
  margin:10px 0 0;
  max-width:56ch;
  font-size:14px;
  line-height:1.7;
  color:var(--ybv-ink-2);
}

.ybv.is-kind-quote .ybv-head{padding-top:clamp(14px,2cqw,24px)}

.ybv.is-kind-quote .ybv-title{
  max-width:32em;
  padding-left:0;
  font-family:var(--ybv-serif);
  font-size:clamp(19px,2cqw,22px);
  font-weight:600;
  line-height:1.38;
  letter-spacing:0;
  color:var(--ybv-ink-2);
}

.ybv.is-kind-quote .ybv-body{margin-top:clamp(12px,1.6cqw,20px)}

@container (max-width:430px){
  .ybv .ybv-quote{padding-left:18px}
}
</style><div class="ybw"><div class="ybv is-kind-compare"><div class="ybv-mast"><span class="ybv-fig">图 02</span><span class="ybv-kicker">对照</span><span class="ybv-mast-rule"></span></div><div class="ybv-head"><h3 class="ybv-title">Codex 严谨如程序员，Claude Code 更懂用户</h3><p class="ybv-sub">编程能力没有明显强弱之分，差别在使用体验</p></div><div class="ybv-body ybv-compare" style="--cols:2"><div class="ybv-cmp-head"><div class="ybv-cmp-corner"><span>对照</span></div><div class="ybv-cmp-col" style="--col-accent:var(--ybv-blue)"><div class="ybv-cmp-label">Codex</div><div class="ybv-cmp-title">严谨的传统程序员</div><div class="ybv-cmp-text">项目初期反复确认每个需求是否符合逻辑，再严谨探讨</div></div><div class="ybv-cmp-col" style="--col-accent:var(--ybv-gold)"><div class="ybv-cmp-label">Claude Code</div><div class="ybv-cmp-title">有用户思维的产品经理</div><div class="ybv-cmp-text">站在你的角度思考产品该是什么样子，规划更合心意</div></div></div><div class="ybv-cmp-rows"><div class="ybv-cmp-row"><div class="ybv-cmp-dim">规划阶段</div><div class="ybv-cmp-val">反复确认需求是否合理</div><div class="ybv-cmp-val">从你个人角度给规划</div></div><div class="ybv-cmp-row"><div class="ybv-cmp-dim">使用体验</div><div class="ybv-cmp-val">严谨但繁琐，易觉烦</div><div class="ybv-cmp-val">更符合心意，体验更好</div></div><div class="ybv-cmp-row"><div class="ybv-cmp-dim">作者分工</div><div class="ybv-cmp-val">执行文案、跑代码</div><div class="ybv-cmp-val">规划、梳理、写方案</div></div></div><div class="ybv-cmp-narrow"><div class="ybv-cmp-card" style="--col-accent:var(--ybv-blue)"><div class="ybv-cmp-label">Codex</div><div class="ybv-cmp-title">严谨的传统程序员</div><div class="ybv-cmp-text">项目初期反复确认每个需求是否符合逻辑，再严谨探讨</div><div class="ybv-cmp-pair"><b>规划阶段</b><span>反复确认需求是否合理</span></div><div class="ybv-cmp-pair"><b>使用体验</b><span>严谨但繁琐，易觉烦</span></div><div class="ybv-cmp-pair"><b>作者分工</b><span>执行文案、跑代码</span></div></div><div class="ybv-cmp-card" style="--col-accent:var(--ybv-gold)"><div class="ybv-cmp-label">Claude Code</div><div class="ybv-cmp-title">有用户思维的产品经理</div><div class="ybv-cmp-text">站在你的角度思考产品该是什么样子，规划更合心意</div><div class="ybv-cmp-pair"><b>规划阶段</b><span>从你个人角度给规划</span></div><div class="ybv-cmp-pair"><b>使用体验</b><span>更符合心意，体验更好</span></div><div class="ybv-cmp-pair"><b>作者分工</b><span>规划、梳理、写方案</span></div></div></div></div><div class="ybv-foot">两者不必二选一，作者的做法是搭配使用。</div></div></div>
```

## 日常任务和文案上，工具之间的强弱不是关键变量

作者认为，虽然 agent 的编程能力很强，但程序员是少数、有这个需求的人也很少，绝大多数人用它还是为了解决日常工作中的需求，比如写 PPT、写文案、写报告，或者完成批量任务，比如把商品批量上架、自动回复用户留言。这类任务技术难度并不高，四个 agent 都能实现，差别只在哪个最顺手、哪个门槛最适合你。所以他的判断是：日常任务的关键不在于选一个能力强的 agent，而在于清晰表达自己的需求，这是所有想用 AI 的人必须要学会的一门课；只要需求表达清楚，这几个 agent 的执行效果不会有太多偏差。

他常用的技巧叫“用魔法打败魔法，用 AI 对话 AI”：当你无法清晰表达需求，或者不确定自己有没有表达清楚时，先把内容发给 AI 让它帮你梳理。具体做法是把想法和核心需求说给豆包、ChatGPT 或 Gemini 这类模型，反复跟它确认；确认没有问题后，明确告诉它你将会用某一个 agent 工具来执行，让它帮你生成一个操作文档；最后把这份操作文档发给 agent，让它按文档内容执行，这样效果会比简单跟它说要好很多。

文案撰写则更多依靠模型本身的能力，基本用不上 agent。之前很多人用 agent 写文案，主要是因为 agent 可以直接生成文档、省下复制粘贴这一步，而现在很多模型本身就有这个能力。至于选哪个模型，看具体要写的东西：文案方面的综合能力 Claude 最强，Claude 刚发布时文案撰写就是它标榜的能力之一，但就目前的模型发展来说其他模型也很优秀。作者的个人体验是：

- 对文学性、艺术性要求比较高，推荐 Claude；
- 对营销属性、逻辑严谨程度要求比较高，推荐 ChatGPT；
- 想写历史小说类的长篇内容，推荐 Kimi；
- 短视频平台的脚本文案，推荐豆包。

## 生态最好的是 Codex，但国内势头和作者看好的位置在 WorkBuddy 这边

作者认为目前生态最好的 agent 肯定是 Codex，“没有之一”。理由有两层：Codex 是世界上用户量最多的 agent 工具，而且用户覆盖全球，所以它的生态对其他工具来说是最完善的，无论是插件、MCP 还是 Scale，都是其他几个工具不能比拟的。Claude Code 虽然也很强，作者也经常推荐大家去尝试，但他承认它门槛确实很高、用户量也很少，而且“由于某些原因，它对中国用户非常不友好”，这意味着它可能不是很理解中国用户的一些需求；所以它的生态发展远远不如 Codex，甚至不如刚出生没多久的 WorkBuddy。

国内势头最好的则是腾讯推出的 WorkBuddy。它刚推出没多久但已经很出圈，作者给了两个原因：背后是腾讯，比较利于传播；上手门槛很低，对国内用户一些使用场景的开发也很完善。它的生态现在远远不如 Codex 完善，但作者相信随着用户越来越多，相关生态肯定会追上，而且发展路线会更符合国内用户的需求。至于 Hermes，他的评语是“不能说它是鸡肋，但确实有点食之无味，弃之可惜的感觉”，从生态位和工具定位的角度看，他觉得 WorkBuddy 未来很有可能会取代 Hermes。

## 拿不定主意时，按愿不愿意折腾排：Claude Code、Codex、WorkBuddy

作者把工具选择最后收敛成一条按“愿不愿意折腾”排序的路径：愿不愿意折腾本身就是一道筛选条件，它比逐项比能力更早决定你最后能用上哪一款。

他的原话是一条自称的暴论：如果愿意折腾，推荐使用 Claude Code；如果不愿意折腾，有条件用 Codex 就用 Codex；如果 Codex 也用不上，那就用 WorkBuddy。

这也是他自己工作流的排序方式。已经融入流程的三款工具角色分明：项目经理是 Claude 加 Claude Code，执行牛马是 Codex 加 GPT 5.6 或 DeepSeek，万能砖头是 Hermes。他最常用的肯定是 Codex 和 Claude Code，现在打开它们的频率已经远远超过微信和抖音；WorkBuddy 现在也在用，不过还处在测试阶段，并没有正式融入工作流程。

```html
<style>
.ybw{container-type:inline-size;margin:0}
.ybv{
  --ybv-surface:var(--surface,#fff);
  --ybv-paper:var(--paper,#f6f8fa);
  --ybv-ink:var(--ink,#1f2328);
  --ybv-ink-2:var(--ink-2,#57606a);
  --ybv-ink-3:var(--ink-3,#5f6b76);
  --ybv-line:var(--line,#d8dee4);
  --ybv-line-2:var(--line-2,#afb8c1);
  --ybv-blue:var(--blue,#0969da);
  --ybv-gold:var(--gold,#9a6700);
  --ybv-green:var(--green,#1a7f37);
  --ybv-red:var(--red,#cf222e);
  --ybv-accent:var(--ybv-blue);
  --ybv-accent-soft:color-mix(in srgb,var(--ybv-accent) 8%,transparent);
  --ybv-accent-text:color-mix(in srgb,var(--ybv-accent) 70%,var(--ybv-ink));
  --ybv-hair:color-mix(in srgb,var(--ybv-line) 88%,transparent);
  --ybv-sans:"Sora","Noto Sans SC","PingFang SC","Microsoft YaHei",system-ui,sans-serif;
  --ybv-serif:"Newsreader","Noto Serif SC","Songti SC","SimSun",serif;
  --ybv-mono:"Bricolage Grotesque","Cascadia Code",Consolas,"SFMono-Regular",monospace;
  position:relative;
  padding:clamp(16px,2.4cqw,30px) 4px 0;
  border-top:1px solid var(--ybv-ink);
  color:var(--ybv-ink);
  font-family:var(--ybv-sans);
  font-size:15px;
  line-height:1.65;
  text-align:left;
  -webkit-print-color-adjust:exact;
  print-color-adjust:exact;
}
.ybv::before{content:"";position:absolute;left:0;top:-1px;width:clamp(64px,8cqw,104px);height:3px;background:var(--ybv-accent)}
.ybv.is-gold{--ybv-accent:var(--ybv-gold)}
.ybv.is-green{--ybv-accent:var(--ybv-green)}
.ybv.is-red{--ybv-accent:var(--ybv-red)}
.ybv.is-ink{--ybv-accent:var(--ybv-ink-2)}

.ybv-mast{display:grid;grid-template-columns:auto auto minmax(24px,1fr);align-items:center;gap:10px;padding:10px 0 11px;border-bottom:1px solid var(--ybv-hair)}
.ybv-fig{font:600 10.5px/1 var(--ybv-mono);letter-spacing:.16em;color:var(--ybv-ink-3);text-transform:uppercase;white-space:nowrap}
.ybv-kicker{font:600 10.5px/1 var(--ybv-mono);letter-spacing:.16em;color:var(--ybv-accent-text);text-transform:uppercase;white-space:nowrap}
.ybv-mast-rule{height:1px;background:linear-gradient(90deg,color-mix(in srgb,var(--ybv-accent) 38%,transparent),transparent)}

.ybv-head{display:grid;grid-template-columns:minmax(0,1.7fr) minmax(180px,.8fr);gap:clamp(18px,3.2cqw,44px);align-items:end;padding:clamp(18px,2.6cqw,30px) 0 0}
.ybv-head.is-short{grid-template-columns:minmax(0,1fr)}
.ybv-title{margin:0;max-width:23em;font-family:var(--ybv-serif);font-size:clamp(25px,3.1cqw,38px);font-weight:600;line-height:1.32;letter-spacing:-.012em;line-break:strict;word-break:keep-all;overflow-wrap:anywhere;text-wrap:balance}
.ybv-sub{margin:0;padding:10px 0 0;border-top:1px solid var(--ybv-hair);font-size:clamp(13.5px,1.25cqw,15px);line-height:1.68;color:var(--ybv-ink-2);max-width:38ch}
.ybv-sub,.ybv-tl-text,.ybv-step-text,.ybv-layer-text,.ybv-cmp-text,.ybv-cmp-val,.ybv-mx-text,.ybv-bar-label,.ybv-metric-text,.ybv-quote-text{line-break:strict;word-break:normal;word-break:auto-phrase;text-wrap:pretty}
.ybv-title,.ybv-sub{text-wrap:balance}
.ybv-body{margin-top:clamp(20px,2.6cqw,32px)}
.ybv-foot{display:grid;grid-template-columns:auto minmax(0,1fr);gap:10px;margin-top:clamp(16px,2.2cqw,26px);padding:10px 0 0;border-top:1px solid var(--ybv-hair);font-size:12.5px;line-height:1.6;color:var(--ybv-ink-3)}
.ybv-foot::before{content:"注";padding-top:1px;font:600 10.5px/1.4 var(--ybv-mono);letter-spacing:.12em;color:var(--ybv-accent-text)}

.ybv-timeline{display:grid}
.ybv-tl-item{display:grid;grid-template-columns:max-content minmax(0,1fr);gap:16px;padding-bottom:20px;--ybv-dot:var(--ybv-item-accent,var(--ybv-accent))}
.ybv-tl-item:last-child{padding-bottom:0}
.ybv-tl-date{padding-top:2px;text-align:right;font:600 11px/1.45 var(--ybv-mono);letter-spacing:.05em;color:var(--ybv-ink-3);white-space:nowrap}
.ybv-tl-content{position:relative;padding-left:18px}
.ybv-tl-content::before{content:"";position:absolute;left:-1px;top:1px;bottom:-20px;width:1px;background:var(--ybv-hair)}
.ybv-tl-item:last-child .ybv-tl-content::before{bottom:0}
.ybv-tl-dot{position:absolute;left:-5px;top:4px;width:9px;height:9px;border-radius:50%;background:var(--ybv-surface);border:2px solid var(--ybv-dot);box-shadow:0 0 0 3px var(--ybv-accent-soft)}
.ybv-tl-item.is-key .ybv-tl-dot{background:var(--ybv-dot);box-shadow:0 0 0 4px var(--ybv-accent-soft)}
.ybv-tl-item.is-key .ybv-tl-title{color:color-mix(in srgb,var(--ybv-dot) 70%,var(--ybv-ink))}
.ybv-tl-title{font-size:15px;line-height:1.45;font-weight:600;letter-spacing:-.005em}
.ybv-tl-text{margin-top:4px;font-size:14px;line-height:1.68;color:var(--ybv-ink-2)}
.ybv-tl-meta{margin-top:5px;font:600 11px/1.45 var(--ybv-mono);color:var(--ybv-ink-3);letter-spacing:.05em}

.ybv-process{display:grid}
.ybv-step{display:grid;grid-template-columns:30px minmax(0,1fr);gap:14px;position:relative;padding-bottom:18px}
.ybv-step:last-child{padding-bottom:0}
.ybv-step::before{content:"";position:absolute;left:14px;top:30px;bottom:0;width:1px;background:var(--ybv-hair)}
.ybv-step:last-child::before{display:none}
.ybv-step-num{position:relative;z-index:1;width:30px;height:30px;border-radius:2px;background:var(--ybv-accent-soft);color:var(--ybv-accent-text);font:600 11px/30px var(--ybv-mono);text-align:center}
.ybv-step.is-key .ybv-step-num{background:var(--ybv-accent);color:var(--ybv-surface);box-shadow:0 0 0 4px var(--ybv-accent-soft)}
.ybv-step.is-key .ybv-step-title{color:var(--ybv-accent-text)}
.ybv-step-title{font-size:15px;line-height:1.45;font-weight:600;padding-top:4px}
.ybv-step-text{margin-top:6px;font-size:14px;line-height:1.68;color:var(--ybv-ink-2);max-width:38ch}

.ybv-layers{display:grid;gap:0}
.ybv-layer{position:relative;display:grid;grid-template-columns:118px minmax(0,1fr);gap:18px;padding:14px 18px;border-top:1px solid var(--ybv-hair);border-left:3px solid var(--ybv-item-accent,var(--ybv-accent));background:linear-gradient(90deg,color-mix(in srgb,var(--ybv-item-accent,var(--ybv-accent)) 7%,transparent),transparent 58%)}
.ybv-layer:last-child{border-bottom:1px solid var(--ybv-hair)}
.ybv-layer::before{content:attr(data-layer);position:absolute;right:10px;top:8px;font:600 30px/1 var(--ybv-mono);color:color-mix(in srgb,var(--ybv-item-accent,var(--ybv-accent)) 14%,transparent);pointer-events:none}
.ybv-layer-label{padding-top:3px;font:600 11px/1.45 var(--ybv-mono);letter-spacing:.06em;color:color-mix(in srgb,var(--ybv-item-accent,var(--ybv-accent)) 70%,var(--ybv-ink))}
.ybv-layer-title{position:relative;font-size:16px;line-height:1.45;font-weight:600}
.ybv-layer-text{position:relative;margin-top:3px;font-size:14px;line-height:1.68;color:var(--ybv-ink-2);max-width:60ch}

.ybv-compare{display:grid;gap:0}
.ybv-cmp-head{display:grid;grid-template-columns:110px repeat(var(--cols,2),minmax(0,1fr));gap:14px;border-top:2px solid var(--ybv-ink);background:transparent}
.ybv-cmp-corner{position:relative;border-top:2px solid transparent}
.ybv-cmp-corner span{position:absolute;left:2px;top:19px;font:600 10.5px/1.4 var(--ybv-mono);letter-spacing:.12em;color:var(--ybv-ink-3)}
.ybv-cmp-col{--ybv-col-strong:color-mix(in srgb,var(--col-accent,var(--ybv-accent)) 72%,var(--ybv-ink));padding:17px 19px 19px;border-top:2px solid var(--ybv-col-strong);background:linear-gradient(180deg,color-mix(in srgb,var(--col-accent,var(--ybv-accent)) 8%,var(--ybv-surface)),var(--ybv-surface) 78%)}
.ybv-cmp-label{font:600 10.5px/1.4 var(--ybv-mono);letter-spacing:.1em;color:color-mix(in srgb,var(--col-accent,var(--ybv-accent)) 70%,var(--ybv-ink));text-transform:uppercase}
.ybv-cmp-title{margin-top:7px;font-family:var(--ybv-serif);font-size:20px;line-height:1.35;font-weight:600;letter-spacing:-.01em}
.ybv-cmp-text{margin-top:6px;font-size:13.5px;line-height:1.62;color:var(--ybv-ink-2)}
.ybv-cmp-rows{border-top:1px solid var(--ybv-hair)}
.ybv-cmp-row{display:grid;grid-template-columns:110px repeat(var(--cols,2),minmax(0,1fr));gap:14px;align-items:start;padding:10px 0;border-bottom:1px solid var(--ybv-hair)}
.ybv-cmp-row:nth-child(even){background:color-mix(in srgb,var(--ybv-paper) 46%,transparent)}
.ybv-cmp-row:last-child{border-bottom:0}
.ybv-cmp-dim{padding-left:2px;font:600 11px/1.55 var(--ybv-mono);letter-spacing:.04em;color:var(--ybv-ink-3)}
.ybv-cmp-val{font-size:13.5px;line-height:1.6;color:var(--ybv-ink-2);overflow-wrap:anywhere}
.ybv-cmp-narrow{display:none}
.ybv-cmp-card{--ybv-col-strong:color-mix(in srgb,var(--col-accent,var(--ybv-accent)) 72%,var(--ybv-ink));padding:13px 14px;border-left:3px solid var(--ybv-col-strong);background:linear-gradient(90deg,color-mix(in srgb,var(--col-accent,var(--ybv-accent)) 7%,transparent),transparent 72%)}
.ybv-cmp-pair{display:grid;grid-template-columns:82px minmax(0,1fr);gap:8px;padding:5px 0;border-top:1px solid var(--ybv-hair);font-size:13px;line-height:1.55}
.ybv-cmp-pair b{font:600 10.5px/1.55 var(--ybv-mono);color:var(--ybv-ink-3);letter-spacing:.03em}
.ybv-cmp-pair span{color:var(--ybv-ink-2);overflow-wrap:anywhere}

.ybv-matrix{display:grid;grid-template-columns:minmax(0,1fr);grid-template-rows:auto auto 24px;gap:0}
.ybv-mx-axis-y{grid-row:1;grid-column:1;padding:0 0 8px 3px;text-align:left;font:600 10.5px/1.4 var(--ybv-mono);letter-spacing:.08em;color:var(--ybv-ink-3)}
.ybv-mx-grid{grid-row:2;grid-column:1;display:grid;grid-template-columns:1fr 1fr;gap:1px;border:1px solid var(--ybv-hair);background:var(--ybv-hair)}
.ybv-mx-cell{position:relative;min-height:146px;padding:17px 19px;background:var(--ybv-surface);--cell-accent:var(--ybv-accent)}
.ybv-mx-cell:nth-child(1){background:linear-gradient(135deg,color-mix(in srgb,var(--cell-accent) 7%,var(--ybv-surface)),var(--ybv-surface) 72%)}
.ybv-mx-cell:nth-child(2){background:linear-gradient(225deg,color-mix(in srgb,var(--ybv-paper) 64%,var(--ybv-surface)),var(--ybv-surface) 72%)}
.ybv-mx-cell:nth-child(3){background:linear-gradient(45deg,color-mix(in srgb,var(--ybv-paper) 64%,var(--ybv-surface)),var(--ybv-surface) 72%)}
.ybv-mx-cell:nth-child(4){background:linear-gradient(315deg,color-mix(in srgb,var(--cell-accent) 5%,var(--ybv-surface)),var(--ybv-surface) 72%)}
.ybv-mx-cell.is-key{box-shadow:inset 0 0 0 2px color-mix(in srgb,var(--cell-accent) 60%,transparent)}
.ybv-mx-label{font:600 10.5px/1.4 var(--ybv-mono);letter-spacing:.09em;color:color-mix(in srgb,var(--cell-accent) 70%,var(--ybv-ink));text-transform:uppercase}
.ybv-mx-title{margin-top:7px;font-size:16px;line-height:1.42;font-weight:600}
.ybv-mx-text{margin-top:5px;font-size:13.5px;line-height:1.62;color:var(--ybv-ink-2)}
.ybv-mx-axis-x{grid-row:3;grid-column:1;padding-top:8px;text-align:right;font:600 10.5px/1.4 var(--ybv-mono);letter-spacing:.08em;color:var(--ybv-ink-3)}

.ybv-bars{display:grid}
.ybv-bar-scale{display:grid;grid-template-columns:140px minmax(0,1fr) 82px;gap:16px;align-items:end;padding-bottom:4px}
.ybv-bar-scale-track{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));padding-right:10px;font:500 10.5px/1.3 var(--ybv-mono);letter-spacing:.04em;color:var(--ybv-ink-3);font-variant-numeric:tabular-nums}
.ybv-bar-scale-track span:nth-child(2){text-align:center}
.ybv-bar-scale-track span:last-child{text-align:right}
.ybv-bar-row{display:grid;grid-template-columns:140px minmax(0,1fr) 82px;gap:16px;align-items:center;padding:12px 0;border-top:1px solid var(--ybv-hair)}
.ybv-bar-row:first-child{border-top:0}
.ybv-bar-label{font-size:14.5px;line-height:1.45;font-weight:500}
.ybv-bar-row.is-key .ybv-bar-label{color:var(--ybv-accent-text);font-weight:600}
.ybv-bar-track{height:12px;border-left:1px solid var(--ybv-line-2);background:repeating-linear-gradient(90deg,color-mix(in srgb,var(--ybv-line) 82%,transparent) 0 1px,transparent 1px 25%);overflow:hidden}
.ybv-bar-fill{height:100%;background:linear-gradient(90deg,var(--ybv-accent),color-mix(in srgb,var(--ybv-accent) 60%,var(--ybv-gold)));box-shadow:inset 0 1px 0 color-mix(in srgb,#fff 20%,transparent)}
.ybv-bar-row.is-key .ybv-bar-fill{background:linear-gradient(90deg,var(--ybv-accent),color-mix(in srgb,var(--ybv-accent) 66%,var(--ybv-ink)))}
.ybv-bar-value{text-align:right;white-space:nowrap;padding-right:10px;font:600 12px/1.4 var(--ybv-mono);color:var(--ybv-ink);font-variant-numeric:tabular-nums}
.ybv-bar-note{margin:-2px 0 10px 156px;font-size:12.5px;line-height:1.55;color:var(--ybv-ink-3)}

.ybv-metrics{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));border-top:1px solid var(--ybv-hair)}
.ybv-metrics.is-count-3{grid-template-columns:repeat(2,minmax(0,1fr))}
.ybv-metrics.is-count-4{grid-template-columns:repeat(3,minmax(0,1fr))}
.ybv-metric{padding:17px 19px;border-bottom:1px solid var(--ybv-hair);border-right:1px solid var(--ybv-hair)}
.ybv-metric:last-child{border-right:0}
.ybv-metric:first-child{grid-column:1/-1;display:grid;grid-template-columns:minmax(0,auto) minmax(0,1fr);grid-template-areas:"value label" "value text";column-gap:22px;align-items:end;padding:22px 19px;border-right:0}
.ybv-metric-value{display:flex;align-items:baseline;flex-wrap:nowrap;min-width:0;font-family:var(--ybv-serif);font-size:clamp(28px,2.9cqw,36px);font-weight:600;line-height:1.05;letter-spacing:-.04em;color:var(--ybv-ink);font-variant-numeric:tabular-nums;white-space:nowrap}
.ybv-metric-number{min-width:0;overflow-wrap:anywhere}
.ybv-metric-unit{flex:none;margin-left:.16em;font-family:var(--ybv-mono);font-size:clamp(12px,.28em,20px);font-weight:600;line-height:1;letter-spacing:.04em;color:var(--ybv-ink-2);white-space:nowrap}
.ybv-metric:first-child .ybv-metric-value{grid-area:value;font-size:clamp(38px,5.2cqw,64px);line-height:.98;color:var(--ybv-accent-text)}
.ybv-metric-label{margin-top:7px;font:600 11px/1.45 var(--ybv-mono);letter-spacing:.04em;color:color-mix(in srgb,var(--ybv-ink-3) 78%,var(--ybv-ink));text-transform:uppercase;text-wrap:pretty}
.ybv-metric:first-child .ybv-metric-label{grid-area:label;margin-top:0}
.ybv-metric-text{margin-top:4px;font-size:13px;line-height:1.58;color:var(--ybv-ink-2);max-width:30ch}
.ybv-metric:first-child .ybv-metric-text{grid-area:text;margin-top:4px;max-width:36ch}
.ybv-metrics.is-count-2{grid-template-columns:minmax(0,1.18fr) minmax(0,.82fr)}
.ybv-metrics.is-count-2 .ybv-metric:first-child{grid-column:auto;grid-template-columns:minmax(0,1fr);grid-template-areas:"value" "label" "text";align-items:start;padding:24px 22px;border-right:1px solid var(--ybv-hair)}
.ybv-metrics.is-count-2 .ybv-metric:first-child .ybv-metric-value{font-size:clamp(52px,7cqw,86px)}
.ybv-metrics.is-count-2 .ybv-metric:first-child .ybv-metric-label{margin-top:9px}
.ybv-metrics.is-count-2 .ybv-metric:last-child{display:flex;flex-direction:column;justify-content:flex-end;padding:24px 22px}
.ybv-metrics.is-count-2 .ybv-metric:last-child .ybv-metric-value{font-size:clamp(32px,4.2cqw,48px)}
.ybv-metrics.is-count-3{grid-template-columns:minmax(0,1.24fr) minmax(0,.76fr);grid-template-rows:repeat(2,minmax(0,1fr))}
.ybv-metrics.is-count-4{grid-template-columns:minmax(0,1.12fr) minmax(0,1fr);grid-template-rows:repeat(3,minmax(0,1fr))}
.ybv-metrics.is-count-3 .ybv-metric:first-child,.ybv-metrics.is-count-4 .ybv-metric:first-child{grid-column:1;grid-row:1/-1;grid-template-columns:minmax(0,1fr);grid-template-areas:"value" "label" "text";grid-template-rows:minmax(0,1fr) auto auto;align-content:stretch;align-items:start;padding:24px 24px 22px;border-right:1px solid var(--ybv-hair)}
.ybv-metrics.is-count-3 .ybv-metric:first-child .ybv-metric-value,.ybv-metrics.is-count-4 .ybv-metric:first-child .ybv-metric-value{align-self:center;font-size:clamp(54px,8.8cqw,112px)}
.ybv-metrics.is-count-3 .ybv-metric:first-child .ybv-metric-label,.ybv-metrics.is-count-4 .ybv-metric:first-child .ybv-metric-label{margin-top:8px}
.ybv-metrics.is-count-3 .ybv-metric:first-child .ybv-metric-text,.ybv-metrics.is-count-4 .ybv-metric:first-child .ybv-metric-text{max-width:34ch}
.ybv-metrics.is-count-3 .ybv-metric:not(:first-child),.ybv-metrics.is-count-4 .ybv-metric:not(:first-child){display:flex;flex-direction:column;justify-content:center;padding:15px 22px;border-right:0}
.ybv-metrics.is-count-3 .ybv-metric:not(:first-child) .ybv-metric-value,.ybv-metrics.is-count-4 .ybv-metric:not(:first-child) .ybv-metric-value{font-size:clamp(28px,3.4cqw,42px)}

.ybv-quote{position:relative;padding:10px 0 4px}
.ybv-quote::before{content:"“";position:absolute;right:10px;top:-54px;font:700 clamp(110px,13cqw,190px)/1 var(--ybv-serif);color:color-mix(in srgb,var(--ybv-accent) 11%,transparent);pointer-events:none}
.ybv-quote blockquote{position:relative;margin:0;max-width:24em;font-family:var(--ybv-serif);font-size:clamp(25px,3.1cqw,40px);line-height:1.52;font-weight:500;letter-spacing:-.01em;color:var(--ybv-ink);line-break:strict;word-break:keep-all;overflow-wrap:anywhere;text-wrap:pretty}
.ybv-quote-attr{margin-top:14px;font:600 11px/1.5 var(--ybv-mono);letter-spacing:.08em;color:var(--ybv-ink-3)}
.ybv-quote-text{margin:13px 0 0;max-width:60ch;font-size:13.5px;line-height:1.7;color:var(--ybv-ink-2)}

.ybv.is-kind-quote .ybv-head{padding-top:clamp(14px,2cqw,24px)}
.ybv.is-kind-quote .ybv-title{max-width:34em;padding-left:0;font-family:var(--ybv-sans);font-size:clamp(17px,1.55cqw,19px);font-weight:500;line-height:1.55;letter-spacing:0;color:var(--ybv-ink-2)}
.ybv.is-kind-quote .ybv-body{margin-top:clamp(10px,1.4cqw,18px)}

@container (min-width:720px){
  .ybv-timeline{grid-auto-flow:column;grid-auto-columns:minmax(0,1fr);position:relative}
  .ybv-timeline::before{content:"";position:absolute;left:0;right:0;top:35px;height:1px;background:var(--ybv-hair)}
  .ybv-tl-item{grid-template-columns:minmax(0,1fr);gap:0;padding:0 24px 0 0}
  .ybv-tl-item+.ybv-tl-item{padding-left:24px;border-left:1px solid var(--ybv-hair)}
  .ybv-tl-date{margin-bottom:18px;padding-top:0;text-align:left;font-size:12px}
  .ybv-tl-content{padding-left:0;padding-top:18px}
  .ybv-tl-content::before{display:none}
  .ybv-tl-dot{left:0;top:0;width:10px;height:10px}
  .ybv-tl-title{margin-top:20px;font-size:16px}
  .ybv-tl-text{font-size:14px;max-width:27ch}
  .ybv-tl-meta{font-size:11px}
  .ybv-tl-item.is-key .ybv-tl-dot{box-shadow:0 0 0 5px var(--ybv-accent-soft)}

  .ybv-process{grid-auto-flow:column;grid-auto-columns:minmax(0,1fr);gap:0}
  .ybv-step{grid-template-columns:minmax(0,1fr);gap:0;padding:0 26px 0 0}
  .ybv-step::before{left:34px;right:0;top:15px;bottom:auto;width:auto;height:1px}
  .ybv-step::after{content:"";position:absolute;right:9px;top:11px;width:6px;height:6px;border-top:1px solid var(--ybv-line-2);border-right:1px solid var(--ybv-line-2);transform:rotate(45deg)}
  .ybv-step:last-child::after{display:none}
  .ybv-step-num{width:32px;height:32px;line-height:32px;font-size:11px}
  .ybv-step-title{margin-top:20px;padding-top:0;font-size:16px}
  .ybv-step-text{font-size:14px;max-width:27ch}

  .ybv-layer{grid-template-columns:132px minmax(0,1fr);padding:15px 19px}
  .ybv-layer:nth-child(2){margin-left:14px}
  .ybv-layer:nth-child(3){margin-left:28px}
  .ybv-layer:nth-child(4){margin-left:42px}
  .ybv-layer:nth-child(5){margin-left:56px}
  .ybv-layer-title{font-size:17px}
  .ybv-layer-text{font-size:14px;max-width:56ch}

  .ybv-cmp-head{gap:1px}
  .ybv-cmp-col{padding:19px 21px 21px}
  .ybv-cmp-title{font-size:22px}
  .ybv-cmp-text{font-size:14px;max-width:38ch}
  .ybv-cmp-row{grid-template-columns:120px repeat(var(--cols,2),minmax(0,1fr));gap:16px;padding:11px 0}
  .ybv-cmp-dim{font-size:11.5px}
  .ybv-cmp-val{font-size:14px}

  .ybv-mx-cell{min-height:156px;padding:18px 20px}
  .ybv-mx-title{font-size:17px}
  .ybv-mx-text{font-size:14px;margin-top:5px}

  .ybv-bar-row{grid-template-columns:150px minmax(0,1fr) 88px;gap:18px;padding:13px 0}
  .ybv-bar-scale{grid-template-columns:150px minmax(0,1fr) 88px;gap:18px}
  .ybv-bar-track{height:14px}
  .ybv-bar-label{font-size:15px}
  .ybv-bar-value{font-size:13px}
  .ybv-bar-note{margin-left:168px;font-size:13px}
}

@container (max-width:719px){
  .ybv-head{grid-template-columns:minmax(0,1fr);gap:12px}
  .ybv-title{font-size:clamp(23px,6.2cqw,30px)}
  .ybv-sub{padding-top:0;border-top:0;max-width:100%}
  .ybv-layer{grid-template-columns:96px minmax(0,1fr);gap:12px;padding:12px 14px}
  .ybv-layer-title,.ybv-layer-text{padding-right:44px}
  .ybv-mx-grid{grid-template-columns:1fr 1fr}
  .ybv-mx-cell{min-height:124px;padding:12px 13px}
  .ybv-mx-title{font-size:15px}
  .ybv-mx-text{font-size:13px}
  .ybv-metric:first-child{grid-template-columns:minmax(0,auto) minmax(0,1fr);column-gap:14px;padding:18px 14px}
  .ybv-metric:first-child .ybv-metric-value{font-size:clamp(32px,8cqw,46px)}
  .ybv-metric{padding:14px}
  .ybv-metrics.is-count-3{grid-template-columns:repeat(2,minmax(0,1fr));grid-template-rows:auto}
  .ybv-metrics.is-count-4{grid-template-columns:repeat(3,minmax(0,1fr));grid-template-rows:auto}
  .ybv-metrics.is-count-3 .ybv-metric:first-child,.ybv-metrics.is-count-4 .ybv-metric:first-child{grid-column:1/-1;grid-row:auto;grid-template-columns:minmax(0,auto) minmax(0,1fr);grid-template-areas:"value label" "value text";grid-template-rows:auto;align-items:end;padding:18px 14px;border-right:0}
  .ybv-metrics.is-count-3 .ybv-metric:first-child .ybv-metric-value,.ybv-metrics.is-count-4 .ybv-metric:first-child .ybv-metric-value{align-self:end;font-size:clamp(32px,8cqw,46px)}
  .ybv-metrics.is-count-3 .ybv-metric:not(:first-child),.ybv-metrics.is-count-4 .ybv-metric:not(:first-child){display:block;padding:14px;border-right:1px solid var(--ybv-hair)}
  .ybv-metrics.is-count-3 .ybv-metric:not(:first-child) .ybv-metric-value,.ybv-metrics.is-count-4 .ybv-metric:not(:first-child) .ybv-metric-value{font-size:clamp(26px,4.6cqw,34px)}
  .ybv-metrics.is-count-3 .ybv-metric:last-child,.ybv-metrics.is-count-4 .ybv-metric:last-child{border-right:0}
  .ybv-bar-row{grid-template-columns:104px minmax(0,1fr) 78px;gap:10px}
  .ybv-bar-scale{grid-template-columns:104px minmax(0,1fr) 78px;gap:10px}
  .ybv-bar-note{margin-left:114px}
}

@container (max-width:479px){
  .ybv-cmp-head,.ybv-cmp-rows{display:none}
  .ybv-cmp-narrow{display:grid;gap:10px}
}

@container (max-width:430px){
  .ybv{padding-top:14px}
  .ybv-mast{grid-template-columns:auto auto minmax(8px,1fr);gap:7px}
  .ybv-fig,.ybv-kicker{font-size:10.5px;letter-spacing:.08em}
  .ybv-title{font-size:22px}
  .ybv-tl-item{grid-template-columns:max-content minmax(0,1fr);gap:10px}
  .ybv-tl-content{padding-left:16px}
  .ybv-layer{grid-template-columns:78px minmax(0,1fr);gap:9px;padding:10px 11px}
  .ybv-layer-label{font-size:10.5px}
  .ybv-cmp-card{padding:11px}
  .ybv-mx-axis-y{font-size:10.5px}
  .ybv-mx-cell{padding:9px;min-height:112px}
  .ybv-mx-label{font-size:10.5px}
  .ybv-mx-title{font-size:14px}
  .ybv-mx-text{font-size:12.5px}
  .ybv-bar-row{grid-template-columns:82px minmax(0,1fr) 62px;gap:8px}
  .ybv-bar-scale{grid-template-columns:82px minmax(0,1fr) 62px;gap:8px}
  .ybv-bar-label{font-size:13px}
  .ybv-bar-value{font-size:11px}
  .ybv-bar-note{margin-left:90px;font-size:12px}
  .ybv-metrics{grid-template-columns:1fr}
  .ybv-metrics.is-count-2{grid-template-columns:1fr}
  .ybv-metrics.is-count-3,.ybv-metrics.is-count-4{grid-template-columns:1fr}
  .ybv-metrics.is-count-3 .ybv-metric:first-child,.ybv-metrics.is-count-4 .ybv-metric:first-child{grid-column:auto;grid-row:auto}
  .ybv-metrics.is-count-3 .ybv-metric:not(:first-child),.ybv-metrics.is-count-4 .ybv-metric:not(:first-child){display:block;padding:14px;border-right:0}
  .ybv-metrics.is-count-2 .ybv-metric:first-child{border-right:0}
  .ybv-metrics.is-count-2 .ybv-metric:first-child .ybv-metric-value{font-size:38px}
  .ybv-metric{border-right:0}
  .ybv-metric:first-child{grid-template-columns:minmax(0,1fr);grid-template-areas:"value" "label" "text";gap:0}
  .ybv-metric:first-child .ybv-metric-value{font-size:38px}
  .ybv-quote blockquote{font-size:22px}
}

@media print{.ybw{break-inside:avoid}}

/* V2: black / white / grey editorial skin + aligned compare + pillar layers. */
.ybv,
.ybv.is-gold,
.ybv.is-green,
.ybv.is-red,
.ybv.is-ink{
  --ybv-surface:#ffffff;
  --ybv-paper:#f5f5f5;
  --ybv-ink:#1a1a1a;
  --ybv-ink-2:#4a4a4a;
  --ybv-ink-3:#707070;
  --ybv-line:#e3e3e3;
  --ybv-line-2:#cacaca;
  --ybv-blue:#1a1a1a;
  --ybv-gold:#1a1a1a;
  --ybv-green:#1a1a1a;
  --ybv-red:#1a1a1a;
  --ybv-accent:#1a1a1a;
  --ybv-accent-soft:rgb(26 26 26 / .07);
  --ybv-accent-text:#1a1a1a;
  --ybv-hair:#e3e3e3;
}

html[data-mode="dark"] .ybv,
html[data-mode="dark"] .ybv.is-gold,
html[data-mode="dark"] .ybv.is-green,
html[data-mode="dark"] .ybv.is-red,
html[data-mode="dark"] .ybv.is-ink{
  --ybv-surface:#161616;
  --ybv-paper:#1d1d1d;
  --ybv-ink:#ededed;
  --ybv-ink-2:#b8b8b8;
  --ybv-ink-3:#878787;
  --ybv-line:#2a2a2a;
  --ybv-line-2:#444444;
  --ybv-blue:#ededed;
  --ybv-gold:#ededed;
  --ybv-green:#ededed;
  --ybv-red:#ededed;
  --ybv-accent:#ededed;
  --ybv-accent-soft:rgb(237 237 237 / .08);
  --ybv-accent-text:#ededed;
  --ybv-hair:#2a2a2a;
}

.ybv .ybv-fig,
.ybv .ybv-kicker{
  color:var(--ybv-ink-2);
  font:600 12px/1.2 var(--ybv-sans);
  letter-spacing:.04em;
}

.ybv .ybv-kicker{color:var(--ybv-accent-text)}

.ybv .ybv-title{
  font-size:clamp(20px,2.3cqw,26px);
  line-height:1.34;
  letter-spacing:0;
}

.ybv .ybv-tl-date,
.ybv .ybv-tl-meta,
.ybv .ybv-step-num,
.ybv .ybv-layer-label,
.ybv .ybv-cmp-corner span,
.ybv .ybv-cmp-label,
.ybv .ybv-cmp-dim,
.ybv .ybv-cmp-pair b,
.ybv .ybv-mx-axis-y,
.ybv .ybv-mx-label,
.ybv .ybv-mx-axis-x,
.ybv .ybv-bar-scale-track,
.ybv .ybv-metric-label,
.ybv .ybv-quote-attr{
  font-size:12px;
  letter-spacing:.02em;
}

/* Layers: three parallel pillars resting on one shared baseline. */
.ybv .ybv-layers{
  display:grid;
  grid-template-columns:repeat(3,minmax(0,1fr));
  gap:0 28px;
  padding-bottom:16px;
  border-bottom:1px solid var(--ybv-line-2);
  counter-reset:ybv-pillar;
}

.ybv .ybv-layer{
  display:block;
  min-width:0;
  margin-left:0;
  padding:14px 0 0;
  border:0;
  border-top:2px solid var(--ybv-ink);
  border-radius:0;
  background:transparent;
  counter-increment:ybv-pillar;
}

.ybv .ybv-layer::before{
  content:counter(ybv-pillar,decimal-leading-zero);
  position:static;
  display:block;
  margin-bottom:8px;
  color:var(--ybv-ink-3);
  font:600 12px/1.2 var(--ybv-mono);
  letter-spacing:.06em;
}

.ybv .ybv-layer-label{
  display:block;
  margin:0 0 6px;
  color:var(--ybv-ink-2);
  font:600 13px/1.4 var(--ybv-sans);
  letter-spacing:.04em;
}

.ybv .ybv-layer-title{
  margin:0 0 8px;
  padding:0;
  color:var(--ybv-ink);
  font-family:var(--ybv-serif);
  font-size:21px;
  font-weight:600;
  line-height:1.35;
  letter-spacing:0;
}

.ybv .ybv-layer-text{
  margin:0;
  padding:0;
  max-width:none;
  color:var(--ybv-ink-2);
  font-size:14px;
  line-height:1.72;
}

.ybv .ybv-layer.is-key{border-top-color:var(--ybv-ink)}

/* Compare: one shared rail + two aligned lanes + a continuous centre rule. */
.ybv .ybv-cmp-head{
  grid-template-columns:96px repeat(var(--cols,2),minmax(0,1fr));
  gap:0 22px;
  border-top:1px solid var(--ybv-ink);
  background:transparent;
}

.ybv .ybv-cmp-corner{
  display:flex;
  align-items:flex-end;
  border-top:0;
}

.ybv .ybv-cmp-corner span{
  position:static;
  padding-bottom:2px;
  color:var(--ybv-ink-3);
  font:600 12px/1.2 var(--ybv-sans);
  letter-spacing:.04em;
}

.ybv .ybv-cmp-col{
  padding:16px 0 18px;
  border-top:0;
  background:transparent;
}

.ybv .ybv-cmp-col:nth-child(2){padding-right:22px}

.ybv .ybv-cmp-col:nth-child(3){
  padding-left:22px;
  border-left:1px solid var(--ybv-line);
}

.ybv .ybv-cmp-label{
  color:var(--ybv-ink-2);
  font:600 12px/1.4 var(--ybv-sans);
  letter-spacing:.04em;
  text-transform:none;
}

.ybv .ybv-cmp-title{
  margin-top:8px;
  font-family:var(--ybv-serif);
  font-size:24px;
  font-weight:600;
  line-height:1.32;
  letter-spacing:0;
}

.ybv .ybv-cmp-text{
  margin-top:8px;
  max-width:none;
  color:var(--ybv-ink-2);
  font-size:14px;
  line-height:1.65;
}

.ybv .ybv-cmp-rows{border-top:1px solid var(--ybv-ink-2)}

.ybv .ybv-cmp-row{
  grid-template-columns:96px repeat(var(--cols,2),minmax(0,1fr));
  gap:0 22px;
  align-items:start;
  padding:13px 0;
  border-bottom:1px solid var(--ybv-line);
  background:transparent;
}

.ybv .ybv-cmp-row:nth-child(even){background:transparent}
.ybv .ybv-cmp-row:last-child{border-bottom:0}
.ybv .ybv-cmp-row > .ybv-cmp-val:nth-child(2){padding-right:22px}

.ybv .ybv-cmp-row > .ybv-cmp-val:nth-child(3){
  padding-left:22px;
  border-left:1px solid var(--ybv-line);
}

.ybv .ybv-cmp-dim{
  padding-left:0;
  color:var(--ybv-ink-3);
  font:500 12px/1.7 var(--ybv-sans);
  letter-spacing:.02em;
}

.ybv .ybv-cmp-val{
  color:var(--ybv-ink);
  font-size:15px;
  line-height:1.65;
}

@container (max-width:719px){
  .ybv .ybv-layers{
    grid-template-columns:1fr;
    gap:0;
    padding-bottom:0;
    border-bottom:0;
  }

  .ybv .ybv-layer{
    padding:14px 0 16px;
    border-top:1px solid var(--ybv-line-2);
  }

  .ybv .ybv-layer:first-child{border-top:2px solid var(--ybv-ink)}
}

/* V2 process: sequential stage ledger rows, distinct from parallel layer pillars. */
.ybv .ybv-process{
  display:grid;
  grid-auto-flow:row;
  grid-auto-columns:auto;
  gap:0;
  border:0;
}

.ybv .ybv-step,
.ybv .ybv-step:last-child{
  position:relative;
  display:grid;
  grid-template-columns:128px minmax(0,1fr);
  column-gap:clamp(18px,2.4cqw,28px);
  align-items:start;
  padding:14px 0;
  border:0;
  border-left:0;
}

.ybv .ybv-step:first-child{padding-top:2px}
.ybv .ybv-step:last-child{padding-bottom:2px}
.ybv .ybv-step.is-key{padding-top:14px}
.ybv .ybv-step::before,
.ybv .ybv-step::after{display:none}

.ybv .ybv-step-num + div{
  display:grid;
  grid-template-columns:minmax(0,.82fr) minmax(0,1.18fr);
  column-gap:clamp(20px,3.2cqw,44px);
  align-items:start;
  min-width:0;
}

.ybv .ybv-step-num,
.ybv .ybv-step.is-key .ybv-step-num{
  position:relative;
  z-index:auto;
  display:flex;
  align-items:center;
  gap:8px;
  width:auto;
  height:auto;
  margin:0;
  padding:2px 0 0;
  background:transparent;
  color:var(--ybv-ink-3);
  font:600 12px/1.3 var(--ybv-sans);
  letter-spacing:.04em;
  text-align:left;
  box-shadow:none;
}

.ybv .ybv-step.is-key .ybv-step-num{color:var(--ybv-ink)}

.ybv .ybv-step-num::before{
  content:"";
  flex:none;
  width:6px;
  height:6px;
  border:1px solid var(--ybv-line-2);
  background:transparent;
}

.ybv .ybv-step.is-key .ybv-step-num::before{
  border-color:var(--ybv-ink);
  background:var(--ybv-ink);
}

.ybv .ybv-step-num::after{display:none}

.ybv .ybv-step-title{
  margin:0;
  padding:0;
  color:var(--ybv-ink-2);
  font-family:var(--ybv-serif);
  font-size:clamp(19px,1.95cqw,21px);
  font-weight:600;
  line-height:1.38;
  letter-spacing:0;
}

.ybv .ybv-step.is-key .ybv-step-title{color:var(--ybv-ink)}

.ybv .ybv-step-text{
  margin:0;
  padding:2px 0 0;
  max-width:none;
  color:var(--ybv-ink-2);
  font-size:14px;
  line-height:1.72;
}

@container (max-width:719px){
  .ybv .ybv-step,
  .ybv .ybv-step:last-child{
    grid-template-columns:88px minmax(0,1fr);
    column-gap:14px;
    padding:12px 0;
  }

  .ybv .ybv-step:first-child{padding-top:2px}
  .ybv .ybv-step:last-child{padding-bottom:2px}
  .ybv .ybv-step.is-key{padding-top:12px}
  .ybv .ybv-step-num + div{display:block}
  .ybv .ybv-step-num,
  .ybv .ybv-step.is-key .ybv-step-num{padding-top:3px}
  .ybv .ybv-step-title{margin-bottom:6px}
}

/* V2 metrics: one figure per ledger row, aligned like an editorial stat sheet. */
.ybv .ybv-metrics,
.ybv .ybv-metrics.is-count-2,
.ybv .ybv-metrics.is-count-3,
.ybv .ybv-metrics.is-count-4{
  display:block;
  border-top:1px solid var(--ybv-ink);
  border-bottom:1px solid var(--ybv-line-2);
}

.ybv .ybv-metrics .ybv-metric,
.ybv .ybv-metrics .ybv-metric:first-child,
.ybv .ybv-metrics .ybv-metric:last-child,
.ybv .ybv-metrics .ybv-metric:not(:first-child){
  display:grid;
  grid-template-columns:minmax(0,46fr) minmax(0,54fr);
  grid-template-areas:"value label" "value text";
  grid-template-rows:auto auto;
  align-items:center;
  column-gap:clamp(24px,3.8cqw,52px);
  row-gap:0;
  padding:16px 0;
  border:0;
  border-top:1px solid var(--ybv-line);
  background:transparent;
}

.ybv .ybv-metrics .ybv-metric:first-child{
  grid-column:auto;
  grid-row:auto;
  padding-top:20px;
  padding-bottom:20px;
  border-top:0;
}

.ybv .ybv-metrics .ybv-metric:last-child{padding-bottom:20px}

.ybv .ybv-metrics .ybv-metric .ybv-metric-value,
.ybv .ybv-metrics .ybv-metric:first-child .ybv-metric-value,
.ybv .ybv-metrics .ybv-metric:last-child .ybv-metric-value,
.ybv .ybv-metrics .ybv-metric:not(:first-child) .ybv-metric-value{
  grid-area:value;
  align-self:center;
  justify-self:start;
  color:var(--ybv-ink);
  font-family:var(--ybv-serif);
  font-size:clamp(26px,3.3cqw,42px);
  font-weight:600;
  line-height:1.04;
  letter-spacing:-.02em;
  white-space:nowrap;
}

.ybv .ybv-metrics .ybv-metric:first-child .ybv-metric-value{
  font-size:clamp(36px,4.8cqw,56px);
}

.ybv .ybv-metrics .ybv-metric .ybv-metric-unit{
  margin-left:.16em;
  color:var(--ybv-ink-2);
  font-family:var(--ybv-mono);
  font-size:clamp(12px,.34em,18px);
  font-weight:600;
  line-height:1;
  letter-spacing:.03em;
}

.ybv .ybv-metrics .ybv-metric .ybv-metric-label,
.ybv .ybv-metrics .ybv-metric:first-child .ybv-metric-label,
.ybv .ybv-metrics .ybv-metric:last-child .ybv-metric-label,
.ybv .ybv-metrics .ybv-metric:not(:first-child) .ybv-metric-label{
  grid-area:label;
  margin:0 0 5px;
  color:var(--ybv-ink-2);
  font:600 12px/1.45 var(--ybv-sans);
  letter-spacing:.04em;
  text-align:left;
  text-transform:none;
}

.ybv .ybv-metrics .ybv-metric .ybv-metric-text,
.ybv .ybv-metrics .ybv-metric:first-child .ybv-metric-text,
.ybv .ybv-metrics .ybv-metric:last-child .ybv-metric-text,
.ybv .ybv-metrics .ybv-metric:not(:first-child) .ybv-metric-text{
  grid-area:text;
  margin:0;
  max-width:46ch;
  color:var(--ybv-ink-2);
  font-size:14px;
  line-height:1.68;
}

@container (max-width:719px){
  .ybv .ybv-metrics .ybv-metric,
  .ybv .ybv-metrics .ybv-metric:first-child,
  .ybv .ybv-metrics .ybv-metric:last-child,
  .ybv .ybv-metrics .ybv-metric:not(:first-child){
    grid-template-columns:minmax(0,1fr);
    grid-template-areas:"value" "label" "text";
    grid-template-rows:auto;
    align-items:start;
    column-gap:0;
    padding:14px 0;
  }

  .ybv .ybv-metrics .ybv-metric:first-child{padding-top:16px;padding-bottom:16px}
  .ybv .ybv-metrics .ybv-metric:last-child{padding-bottom:18px}

  .ybv .ybv-metrics .ybv-metric .ybv-metric-value,
  .ybv .ybv-metrics .ybv-metric:first-child .ybv-metric-value,
  .ybv .ybv-metrics .ybv-metric:last-child .ybv-metric-value,
  .ybv .ybv-metrics .ybv-metric:not(:first-child) .ybv-metric-value{
    align-self:start;
    margin-bottom:8px;
    font-size:clamp(26px,7cqw,38px);
  }

  .ybv .ybv-metrics .ybv-metric:first-child .ybv-metric-value{
    font-size:clamp(36px,10cqw,52px);
  }

  .ybv .ybv-metrics .ybv-metric .ybv-metric-label,
  .ybv .ybv-metrics .ybv-metric:first-child .ybv-metric-label,
  .ybv .ybv-metrics .ybv-metric:last-child .ybv-metric-label,
  .ybv .ybv-metrics .ybv-metric:not(:first-child) .ybv-metric-label{
    margin-bottom:4px;
  }

  .ybv .ybv-metrics .ybv-metric .ybv-metric-text,
  .ybv .ybv-metrics .ybv-metric:first-child .ybv-metric-text,
  .ybv .ybv-metrics .ybv-metric:last-child .ybv-metric-text,
  .ybv .ybv-metrics .ybv-metric:not(:first-child) .ybv-metric-text{
    max-width:none;
  }
}

/* V2 timeline: one continuous axis with square nodes, no column dividers. */
.ybv .ybv-timeline{
  display:grid;
  grid-auto-flow:row;
  grid-auto-columns:auto;
  gap:0;
  position:relative;
}

.ybv .ybv-tl-item,
.ybv .ybv-tl-item:last-child{
  display:grid;
  grid-template-columns:max-content minmax(0,1fr);
  gap:16px;
  padding:0 0 22px;
  border-left:0;
}

.ybv .ybv-tl-item:last-child{padding-bottom:0}

.ybv .ybv-tl-date{
  padding-top:3px;
  text-align:right;
  font:600 12px/1.45 var(--ybv-mono);
  letter-spacing:.04em;
  color:var(--ybv-ink-3);
  white-space:nowrap;
}

.ybv .ybv-tl-item.is-key .ybv-tl-date{color:var(--ybv-ink)}

.ybv .ybv-tl-content{
  position:relative;
  padding-left:18px;
}

.ybv .ybv-tl-content::before{
  content:"";
  position:absolute;
  left:-1px;
  top:2px;
  bottom:-22px;
  width:1px;
  background:var(--ybv-line);
}

.ybv .ybv-tl-item:last-child .ybv-tl-content::before{bottom:0}

.ybv .ybv-tl-dot{
  position:absolute;
  left:-4px;
  top:6px;
  width:7px;
  height:7px;
  border-radius:0;
  background:var(--ybv-surface);
  border:1px solid var(--ybv-line-2);
  box-shadow:none;
}

.ybv .ybv-tl-item.is-key .ybv-tl-dot{
  left:-5px;
  top:5px;
  width:9px;
  height:9px;
  background:var(--ybv-ink);
  border-color:var(--ybv-ink);
  box-shadow:none;
}

.ybv .ybv-tl-title{
  margin-top:0;
  font-family:var(--ybv-serif);
  font-size:19px;
  font-weight:600;
  line-height:1.38;
  letter-spacing:0;
  color:var(--ybv-ink-2);
}

.ybv .ybv-tl-item.is-key .ybv-tl-title{color:var(--ybv-ink)}

.ybv .ybv-tl-text{
  margin-top:5px;
  max-width:none;
  font-size:14px;
  line-height:1.7;
  color:var(--ybv-ink-2);
}

.ybv .ybv-tl-meta{
  margin-top:6px;
  font:600 12px/1.45 var(--ybv-sans);
  letter-spacing:.04em;
  color:var(--ybv-ink-3);
}

@container (min-width:720px){
  .ybv .ybv-timeline{
    grid-auto-flow:column;
    grid-auto-columns:minmax(0,1fr);
    column-gap:26px;
  }

  .ybv .ybv-timeline::before{
    content:"";
    position:absolute;
    left:0;
    right:0;
    top:39px;
    height:1px;
    background:var(--ybv-line-2);
  }

  .ybv .ybv-tl-item,
  .ybv .ybv-tl-item:last-child{
    display:block;
    padding:0;
    border-left:0;
  }

  .ybv .ybv-tl-date{
    margin:0 0 22px;
    padding:0;
    text-align:left;
    font-size:12px;
  }

  .ybv .ybv-tl-content{padding:18px 0 0}
  .ybv .ybv-tl-content::before{display:none}

  .ybv .ybv-tl-dot{
    left:0;
    top:-4px;
    width:7px;
    height:7px;
  }

  .ybv .ybv-tl-item.is-key .ybv-tl-dot{
    left:-1px;
    top:-5px;
    width:9px;
    height:9px;
  }

  .ybv .ybv-tl-title{
    margin-top:10px;
    font-size:clamp(19px,2cqw,21px);
  }
}

/* V2 bars: clean solid bars, no grid stripes or row rules. */
.ybv .ybv-bars{display:grid}

.ybv .ybv-bar-scale{
  display:grid;
  grid-template-columns:104px minmax(0,1fr) 78px;
  gap:10px;
  align-items:end;
  padding:0 0 8px;
  border:0;
}

.ybv .ybv-bar-scale-track{
  padding-right:0;
  font:500 12px/1.3 var(--ybv-mono);
  letter-spacing:.02em;
  color:var(--ybv-ink-3);
}

.ybv .ybv-bar-row{
  display:grid;
  grid-template-columns:104px minmax(0,1fr) 78px;
  gap:10px;
  align-items:center;
  padding:11px 0;
  border:0;
  background:transparent;
}

.ybv .ybv-bar-label{
  font-size:14px;
  line-height:1.45;
  font-weight:500;
  color:var(--ybv-ink);
}

.ybv .ybv-bar-row.is-key .ybv-bar-label{
  color:var(--ybv-ink);
  font-weight:600;
}

.ybv .ybv-bar-track{
  height:10px;
  border:0;
  background:transparent;
  overflow:hidden;
}

.ybv .ybv-bar-fill{
  height:100%;
  background:var(--ybv-ink-2);
  box-shadow:none;
}

.ybv .ybv-bar-row.is-key .ybv-bar-fill{background:var(--ybv-ink)}

.ybv .ybv-bar-value{
  padding-right:0;
  text-align:right;
  font:600 12.5px/1.4 var(--ybv-mono);
  color:var(--ybv-ink);
  font-variant-numeric:tabular-nums;
}

.ybv .ybv-bar-note{
  margin:-2px 0 12px 114px;
  font-size:12.5px;
  line-height:1.55;
  color:var(--ybv-ink-3);
}

@container (min-width:720px){
  .ybv .ybv-bar-scale,
  .ybv .ybv-bar-row{
    grid-template-columns:140px minmax(0,1fr) 84px;
    gap:18px;
  }

  .ybv .ybv-bar-scale{padding-bottom:10px}
  .ybv .ybv-bar-row{padding:13px 0}
  .ybv .ybv-bar-track{height:11px}
  .ybv .ybv-bar-label{font-size:15px}
  .ybv .ybv-bar-value{font-size:13px}
  .ybv .ybv-bar-note{margin-left:158px;font-size:13px}
}

@container (max-width:430px){
  .ybv .ybv-bar-scale,
  .ybv .ybv-bar-row{
    grid-template-columns:86px minmax(0,1fr) 72px;
    gap:8px;
  }

  .ybv .ybv-bar-note{margin-left:94px}
}

/* V2 matrix: bare crosshair board with square markers, no outer box. */
.ybv .ybv-mx-axis-y{
  grid-row:1;
  grid-column:1;
  padding:0 0 10px;
  text-align:left;
  font:600 12px/1.4 var(--ybv-sans);
  letter-spacing:.04em;
  color:var(--ybv-ink-3);
}

.ybv .ybv-mx-axis-x{
  grid-row:3;
  grid-column:1;
  padding:10px 0 0;
  text-align:right;
  font:600 12px/1.4 var(--ybv-sans);
  letter-spacing:.04em;
  color:var(--ybv-ink-3);
}

.ybv .ybv-mx-grid{
  grid-row:2;
  grid-column:1;
  display:grid;
  grid-template-columns:minmax(0,1fr) minmax(0,1fr);
  gap:1px;
  border:0;
  background:var(--ybv-line);
}

.ybv .ybv-mx-grid .ybv-mx-cell{
  min-height:146px;
  padding:16px 20px 18px;
  background:var(--ybv-surface);
  border:0;
  box-shadow:none;
}

.ybv .ybv-mx-grid .ybv-mx-cell:nth-child(odd){padding-left:0}
.ybv .ybv-mx-grid .ybv-mx-cell:nth-child(even){padding-right:0}
.ybv .ybv-mx-grid .ybv-mx-cell.is-key{box-shadow:none}

.ybv .ybv-mx-label{
  display:flex;
  align-items:center;
  gap:8px;
  font:600 12px/1.4 var(--ybv-sans);
  letter-spacing:.04em;
  color:var(--ybv-ink-3);
  text-transform:none;
}

.ybv .ybv-mx-label::before{
  content:"";
  flex:none;
  width:6px;
  height:6px;
  border:1px solid var(--ybv-line-2);
  background:transparent;
}

.ybv .ybv-mx-cell.is-key .ybv-mx-label{color:var(--ybv-ink)}

.ybv .ybv-mx-cell.is-key .ybv-mx-label::before{
  border-color:var(--ybv-ink);
  background:var(--ybv-ink);
}

.ybv .ybv-mx-title{
  margin-top:8px;
  font-family:var(--ybv-serif);
  font-size:20px;
  line-height:1.38;
  font-weight:600;
  letter-spacing:0;
  color:var(--ybv-ink-2);
}

.ybv .ybv-mx-cell.is-key .ybv-mx-title{color:var(--ybv-ink)}

.ybv .ybv-mx-text{
  margin-top:6px;
  max-width:34ch;
  font-size:14px;
  line-height:1.68;
  color:var(--ybv-ink-2);
}

@container (max-width:719px){
  .ybv .ybv-mx-grid .ybv-mx-cell{
    min-height:0;
    padding:12px 14px 14px;
  }

  .ybv .ybv-mx-grid .ybv-mx-cell:nth-child(odd){padding-left:0}
  .ybv .ybv-mx-grid .ybv-mx-cell:nth-child(even){padding-right:0}
  .ybv .ybv-mx-title{font-size:18px}
}

/* V2 quote: epigraph hanging from a vertical rule, no oversized quote glyph. */
.ybv .ybv-quote{
  position:relative;
  padding:8px 0 6px 26px;
  border-left:2px solid var(--ybv-ink);
}

.ybv .ybv-quote::before{display:none}

.ybv .ybv-quote blockquote{
  position:relative;
  margin:0;
  max-width:24em;
  font-family:var(--ybv-serif);
  font-size:clamp(24px,3.3cqw,36px);
  line-height:1.48;
  font-weight:500;
  letter-spacing:0;
  color:var(--ybv-ink);
}

.ybv .ybv-quote-attr{
  margin-top:16px;
  font:600 12px/1.5 var(--ybv-sans);
  letter-spacing:.04em;
  color:var(--ybv-ink-3);
}

.ybv .ybv-quote-text{
  margin:10px 0 0;
  max-width:56ch;
  font-size:14px;
  line-height:1.7;
  color:var(--ybv-ink-2);
}

.ybv.is-kind-quote .ybv-head{padding-top:clamp(14px,2cqw,24px)}

.ybv.is-kind-quote .ybv-title{
  max-width:32em;
  padding-left:0;
  font-family:var(--ybv-serif);
  font-size:clamp(19px,2cqw,22px);
  font-weight:600;
  line-height:1.38;
  letter-spacing:0;
  color:var(--ybv-ink-2);
}

.ybv.is-kind-quote .ybv-body{margin-top:clamp(12px,1.6cqw,20px)}

@container (max-width:430px){
  .ybv .ybv-quote{padding-left:18px}
}
</style><div class="ybw"><div class="ybv is-kind-process"><div class="ybv-mast"><span class="ybv-fig">图 03</span><span class="ybv-kicker">流程</span><span class="ybv-mast-rule"></span></div><div class="ybv-head"><h3 class="ybv-title">愿不愿意折腾，比逐项比能力更早决定选择</h3><p class="ybv-sub">限定条件只有一个：你愿不愿意折腾</p></div><div class="ybv-body ybv-process"><div class="ybv-step is-key"><div class="ybv-step-num">1</div><div><div class="ybv-step-title">愿意折腾：用 Claude Code</div><div class="ybv-step-text">能力强、经常被推荐，但网络与支付两道门槛最高</div></div></div><div class="ybv-step"><div class="ybv-step-num">2</div><div><div class="ybv-step-title">不愿折腾：有条件就用 Codex</div><div class="ybv-step-text">网络能解决即可正常使用，目前生态最完善</div></div></div><div class="ybv-step"><div class="ybv-step-num">3</div><div><div class="ybv-step-title">Codex 也用不上：用 WorkBuddy</div><div class="ybv-step-text">腾讯出品，网络无要求，微信支付宝可直接支付</div></div></div></div><div class="ybv-foot">作者自称的一条「暴论」，也是他自己工作流的排序方式。</div></div></div>
```
