---
id: "yn-952c30dbb0fb627f2ec3c8a0"
标题: "Orca 多智能体编排实操：安装、五种编排模式、bot 团队与手机远程"
类型: "技术笔记"
来源: "B站"
作者: "AI大头兵"
原始链接: "【开源多 Agent 开发神器 Orca 彻底玩明白！Worktree 并行+5大编排模式+从0搭建 Bot 团队【基础教程】】 https://www.bilibili.com/video/BV1TWC3zBEdA/?share_source=copy_web&vd_source=5e0d55e45a9f0e44256b7ca35bc7a934"
发布日期: "2026-12-06"
创建日期: "2026-12-08"
tags:
  - "领域/技术"
  - "主题/多智能体编排"
  - "主题/Orca"
---

# Orca 多智能体编排实操：安装、五种编排模式、bot 团队与手机远程

素材是一期 Orca 的基础教程。Orca 是开源编辑器，可以接入电脑里已有的主流模型，演示里出现了 Codex、Gemini 和 Antigravity。推进顺序是：装完先过一遍初始化设置，导入项目前先理解工作树，然后用一个“极简番茄钟”网页演示五种编排模式，接着搭 bot 团队，最后是手机远程。作者称不需要额外买订阅，直接复用现有模型即可。

## 安装后的几个关键开关

新装打开如果不是中文，路径是左下角设置 → 外观 → 语言，改成简体中文。同一个设置页往下滑能找到“隐私与遥测”，把“共享匿名数据”关掉。

左上角有“入门清单”，新手可以整体过一遍。其中几项值得单独说清楚：

- 通知：先打开，AI 完成任务时会有通知。
- 默认代理：平时用 Codex 桌面端的选聊天界面，习惯命令行的选终端界面。作者称 Orca 实际全部走终端，聊天界面只是一层美化效果。
- 代理终端：这里列出之前装过的代理终端；一直用桌面端的话列表可能是空的，需要到下面按厂商选择，点厂商会跳到对应安装页，用过 Codex 的重新装完可以复用现有登录配置。
- 技能：Orca 附一套技能，核心是代理编排技能，作者建议浏览器和计算器控制也装上。
- 连接集成：用 GitHub 的可以在这里连。
- 自动完成工作区准备：定义每次打开新工作区时自动执行的命令，新手可以先忽略。

导入项目前还要确认装了 Git，没装就去官网下载，一路点安装即可。

## 工作树是多 AI 并行改代码的前提

必须装 Git 是因为 Orca 以工作树为主：多个 AI 同时改一个文件很容易互相覆盖，工作树会把项目文件复制到另一个位置，每个 AI 在独立文件夹里改自己的代码，最后用 Git 的合并功能合回主分支。这是多 AI 同时开发的前提。

编排本身的核心逻辑很简单：上面放一个更强的模型当项目经理，负责拆任务、管进度；下面让其他模型（比如 Codex）执行。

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
</style><div class="ybw"><div class="ybv is-kind-process"><div class="ybv-mast"><span class="ybv-fig">图 01</span><span class="ybv-kicker">流程</span><span class="ybv-mast-rule"></span></div><div class="ybv-head"><h3 class="ybv-title">工作树让多个 AI 各改一份再合并</h3><p class="ybv-sub">以 Git 为基础，适合可能改到同一文件的任务</p></div><div class="ybv-body ybv-process"><div class="ybv-step"><div class="ybv-step-num">1</div><div><div class="ybv-step-title">复制项目</div><div class="ybv-step-text">Orca 把项目文件复制到另一个位置，生成独立工作树。</div></div></div><div class="ybv-step is-key"><div class="ybv-step-num">2</div><div><div class="ybv-step-title">各改各的</div><div class="ybv-step-text">每个 AI 在自己的文件夹里改自己的代码，互不覆盖。</div></div></div><div class="ybv-step"><div class="ybv-step-num">3</div><div><div class="ybv-step-title">逐个验收</div><div class="ybv-step-text">工作树不会自动合并，逐个点开查看改动，确认后暂存并提交。</div></div></div><div class="ybv-step"><div class="ybv-step-num">4</div><div><div class="ybv-step-title">合并回主分支</div><div class="ybv-step-text">用 Git 的合并功能合回主分支，合并完成后工作树被清空。</div></div></div></div><div class="ybv-foot">走 PR 流程时，提交后界面会出现 PR 功能；不走 PR 也可直接在主分支合并。</div></div></div>
```

## 五种编排模式

整套演示都围绕同一个项目：一个极简番茄钟网页，先跑出初版，再逐步往上加功能。

### 移交（Handoff）

两个典型场景：在一个模型里聊需求、再把任务交给另一个模型去执行；或者某个 AI 的额度用完了，把任务移交给另一个模型接着做。

操作路径是左上角“项目”里添加项目并启动，先用 Gemini 聊需求，方案确认后输入斜杠调用 Orca 的编排 skill（Orchestrator），填入需求，把当前上下文移交给 Codex。右侧“活动”面板能看到有哪些工作在跑，Codex 完成后会把“已完成”回报给主管模型，可以直接用内置功能验收。作者的解释是，这一步本质上是主管模型把需求整理成标准化提示词再交给 Codex。

### 并行（Parallel）：先分清两种并行

最容易混淆的是同目录的子代理并行和分工作树的并行，分界标准只有一条：

- 任务能拆成完全不同的部分，就直接用子代理并行。速度快，不需要合并分支，改完直接生效。
- 任务比较复杂、可能改到同一个文件，或者团队走 GitHub 的 PR 流程，就用工作树模式。物理目录完全隔离，改动落在各自的分支上，验收之后再由人决定是否合并到主分支。

同目录子代理并行的演示：第一条需求让 Codex 新建一个音频文件，第二条让 Antigravity 更新项目文档，右侧“工作者”面板能看到两个模型已经在同时工作。用 Git 的源代码控制可以看清改了什么，先把改动暂存，Orca 支持自动生成 Git 提交信息，然后提交。

分工作树并行的演示：让两个模型同时改同一个文件，一个用 Codex，一个用 Antigravity。项目目录下会出现两个工作区，对应两个工作树，实际就是把项目复制成两份。工作树做完不会自动合并，要逐个点开看改了什么：这一轮第一个没有修改，第二个改了两行代码。确认后暂存、提交；提交后界面上会出现 PR 功能，不走 PR 也可以直接在主分支上让它合并。合并完成后工作树被清空，代码合了过来，这轮验证的是暗黑模式。

### 循环（Loop）

用来收尾清小 bug。指定一个模型修改、另一个模型验收，并限制循环次数。做法是新建一个对话，输入命令指明使用 loop 模式并设定最大轮数，让 Codex 执行修复、Antigravity 验收。演示里只走了一轮就结束，因为第一轮就修好并通过验收；如果第一轮验收发现别的问题，会继续走第二轮。

### 委派（Delegate）

并行还要自己切窗口、分配谁写什么。委派模式只对顶部的项目经理说一句总需求，全程不干预，由它自己分活、自动派给下面的代理，干完汇报，人只管最后验收。操作是新建对话，说明使用委派模式并让它担任协调者；可以告诉它你有哪些模型、想用多强的，也可以不说，它会自己去查。演示里它把自适应和全屏模式派给 Antigravity，把下载功能派给 Codex，派出去的子代理会在一段时间后自动关闭。最后验收的是暗黑模式、自适应和下载三项。

### 评审对比（Review）

这一种治选择困难，也适合代码上线前把关：让两个不同模型同时出方案。演示里指定使用工作树评审对比模式，工作树 A 用 Codex，工作树 B 用 Antigravity，两个工作树同时开工。分别验收后作者认为 Antigravity 做得更好，就采用它的版本，合并到主分支并提交到 Git，工作树交给它自动删除。

工作树一多，逐个手删就麻烦。设置里有“工作区清理”：可以手动清理，也可以设成自动清理，勾上“删除已合并的工作区”之后，已合并的工作区会自动删除。

## 用 bot 搭团队

机器人的定位是常驻的专属 agent：能写人设和预设规则，能接入本地工具或外部能力，也能设定时任务和长期记忆。Orca 里也提供了把任务直接移交给机器人的操作。

从零建一个 bot 不需要手写配置。先新建空白机器人并选好模型，有 Codex 或 Gemini 的可以用它们的聊天模式；然后用大白话告诉它“我要创建一个 Orca 机器人，它负责什么、有哪些规则”，让它生成提示词，复制给默认的 bot。目前的规则是只能用 bot 触发创建 bot，会弹窗，点创建即可。作者用的模型能力偏低，生成时没把“灵魂文件”填进去，所以建完一定要检查：点开机器人右侧的设置，进“灵魂”看文件是否真的保存，没保存就自己编辑。

同一条设置链路上还有几项要确认：

- 智能体：是不是你想要的智能体。bot 可以建在本地电脑，也可以建在自己的服务器上，建在服务器上才能把 bot 和记忆分享给别人。
- 记忆：默认每晚整合对话、提炼成记忆存下来，可以点开看它已经记住了什么。
- 连接器和工具：都可以理解为 MCP，既可以接线上服务（比如 GitHub），也可以接自己做的 MCP 服务器或 Webhook 脚本。
- 技能：选择关联哪些项目里的技能。

机器人分享很方便：拿到分享链接后，在右侧新建 bot 时用链接创建。作者用这套方法搭了两套团队。

程序员团队是技术主管 Gemini 指挥 Codex 干活。技术主管的灵魂负责沟通、调度、方案设计和任务拆解，把任务并行派发出去，最后由 Codex 写代码。演示里它派发十个 Codex 分别计算不同的高数题并检验答案，十个线程各自计算、回传，再由 Antigravity 验证。

垂直化的机器人只做一件事，比如只做测试，或者只负责读取错误日志，具体怎么切要看实际使用场景。作者的音效师机器人就是垂直的：只接收需求，然后启动本地的一个音效制作工作台去做音效。别的机器人可以 @ 它，也可以在项目任务里把它加进去。

第三种用法是把不同机器人拉进群聊：在机器人页面点加号新建群组，把技术主管和音效师拉进来。群里既可以只和某一个机器人说话，也可以 @ 所有机器人，被 @ 到的会同时接收消息、同时干活。

作者的自媒体团队是三个 bot 串成流水线：采集 bot 接了开源 RAG 工具 Folo，配合自己服务器上搭的推文采集 MCP，每天按需采集文章，加工后生成日报、周报；写稿 bot 挂了去 AI 味道的写稿 skill，发选题过去，沟通出文稿和 HTML 互动页面的提示词，再生成各平台的简介、标题、文案和封面提示词；第三个 bot 部署在本地，因为要用本地显卡和工具，只做高确定性的工程和交付，比如视频粗剪、封面制作，再用本地工作台批量发布到多个平台。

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
</style><div class="ybw"><div class="ybv is-kind-compare"><div class="ybv-mast"><span class="ybv-fig">图 02</span><span class="ybv-kicker">对照</span><span class="ybv-mast-rule"></span></div><div class="ybv-head"><h3 class="ybv-title">两套 bot 团队：主管调度与串行流水线</h3><p class="ybv-sub">同样是多个机器人协作，组织方式不同</p></div><div class="ybv-body ybv-compare" style="--cols:2"><div class="ybv-cmp-head"><div class="ybv-cmp-corner"><span>对照</span></div><div class="ybv-cmp-col" style="--col-accent:var(--ybv-blue)"><div class="ybv-cmp-label">程序员团队</div><div class="ybv-cmp-title">主管指挥，代理并行算题</div><div class="ybv-cmp-text">Gemini 当技术主管拆解调度，Codex 执行，Antigravity 验证。</div></div><div class="ybv-cmp-col" style="--col-accent:var(--ybv-green)"><div class="ybv-cmp-label">自媒体团队</div><div class="ybv-cmp-title">三个 bot 串成流水线</div><div class="ybv-cmp-text">采集、写稿、本地工程依次衔接，第三个 bot 依赖本地显卡。</div></div></div><div class="ybv-cmp-rows"><div class="ybv-cmp-row"><div class="ybv-cmp-dim">角色</div><div class="ybv-cmp-val">Gemini、Codex、Antigravity</div><div class="ybv-cmp-val">采集 bot、写稿 bot、本地工程 bot</div></div><div class="ybv-cmp-row"><div class="ybv-cmp-dim">关键工具</div><div class="ybv-cmp-val">Codex、Antigravity</div><div class="ybv-cmp-val">Folo、推文采集 MCP、去 AI 味 skill、本地工作台</div></div><div class="ybv-cmp-row"><div class="ybv-cmp-dim">产出</div><div class="ybv-cmp-val">十个线程算题并检验</div><div class="ybv-cmp-val">日报周报、文稿、封面、批量发布</div></div><div class="ybv-cmp-row"><div class="ybv-cmp-dim">协作方式</div><div class="ybv-cmp-val">主管并行派发</div><div class="ybv-cmp-val">按顺序串行交接</div></div></div><div class="ybv-cmp-narrow"><div class="ybv-cmp-card" style="--col-accent:var(--ybv-blue)"><div class="ybv-cmp-label">程序员团队</div><div class="ybv-cmp-title">主管指挥，代理并行算题</div><div class="ybv-cmp-text">Gemini 当技术主管拆解调度，Codex 执行，Antigravity 验证。</div><div class="ybv-cmp-pair"><b>角色</b><span>Gemini、Codex、Antigravity</span></div><div class="ybv-cmp-pair"><b>关键工具</b><span>Codex、Antigravity</span></div><div class="ybv-cmp-pair"><b>产出</b><span>十个线程算题并检验</span></div><div class="ybv-cmp-pair"><b>协作方式</b><span>主管并行派发</span></div></div><div class="ybv-cmp-card" style="--col-accent:var(--ybv-green)"><div class="ybv-cmp-label">自媒体团队</div><div class="ybv-cmp-title">三个 bot 串成流水线</div><div class="ybv-cmp-text">采集、写稿、本地工程依次衔接，第三个 bot 依赖本地显卡。</div><div class="ybv-cmp-pair"><b>角色</b><span>采集 bot、写稿 bot、本地工程 bot</span></div><div class="ybv-cmp-pair"><b>关键工具</b><span>Folo、推文采集 MCP、去 AI 味 skill、本地工作台</span></div><div class="ybv-cmp-pair"><b>产出</b><span>日报周报、文稿、封面、批量发布</span></div><div class="ybv-cmp-pair"><b>协作方式</b><span>按顺序串行交接</span></div></div></div></div></div></div>
```

## 手机远程

手机装好 Orca App 后看侧边栏，如果没有手机图标，它收在“自定义”里面，打开后选择配对，用 Orca Remote 模式配对。配对之后出门在外也能看任务进度、派新任务。作者的提醒是记得关掉电脑的自动休眠，否则远程连不上。

## 限制

- 作者的三条经验：从小做起，先跑通一到两个工作流和一个机器人，不要一上来开很多窗口；不要过度编排，普通小功能直接交给一个 bot 或一个任务，只有复杂任务或可批量并行的确定性任务才上编排；Windows 上跑多个 AI 会明显变卡，作者的做法是虚拟机加 Linux 和 Docker，并称在公司同时跑二十多个 AI 也没问题。
- 素材没有给出 Orca 的版本号、系统要求和视频时长，安装向导里的具体按钮文案以实际界面为准；演示用的项目名和工作区都是演示值，不要照用。
- 编排效果对模型能力依赖很大：作者用较弱模型生成 bot 提示词时，“灵魂文件”没被写进去，只能手动补。建完 bot 必须逐项核对灵魂、智能体、记忆、连接器和技能。
- 素材提到的地址只有三个：Orca 官网 `https://orca.dev`、Orca 仓库 `https://github.com/stablyai/orca`、采集工具 Folo `https://github.com/RSSNext/folo`；其余配置项没有给出可用命令或字段名。
- 作者称编排提示词、演示和 bot 创建思路模板已整理成套，需要通过首页加群或置顶评论区获取，这部分是作者的说法，素材里没有可直接使用的内容。
