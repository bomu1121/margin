---
id: "yn-538679b37efc647b024874a6"
标题: "我觉得 xqc 有些地方甚至比我做得好"
类型: "视频笔记"
来源: "B站"
作者: "降星驰"
原始链接: "https://www.bilibili.com/video/BV1w6mQz9ECM"
发布日期: "2026-12-17"
创建日期: "2026-12-22"
tags:
  - "领域/技术"
  - "主题/vibe coding"
  - "主题/人机意图对齐"
---

# 决定 XQC 这类项目成败的不是提示词，而是 AI 与人的对齐

作者认为，XQC 的 vibe coding 能力并没有大家想的那么差，被批评的“胡言乱语式 prompt”根本不是关键。最强的理由是他把混乱、不加掩饰的思考过程直接暴露给 AI，比丢一个结论让 AI 执行收益更高：AI 的能力已经不是问题，缺的是它不知道你想要什么。最大的限定是这段评价本身有滞后性，作者说做视频的三四天里 XQC 的编程能力突飞猛进，后面的一些评价可能不再适用于现在的 XQC。

## 胡言乱语的 prompt 不是瓶颈，AI 与人意图的对齐才是

作者认为现在 vibe coding 的很多问题是对齐问题，而不是提示词工程问题。提示词确实有用，但它不重要；这意味着瓶颈已经从“怎么说清楚”转移到了“AI 能不能读懂你”。

他的观察起点是程序员的集体恐慌：程序员群里哀嚎一片，还诞生了梗图。他说原本以为程序员不会被这种事震到，因为程序员脚下的土地已经被炸成废墟——如果说数学正在遭受核弹的洗礼，那么程序员就已经是核冬天了。而他刷到 XQC 切片的第一个反应是“天塌了”：哥布林也能学会编程了。但越看后面他越心凉，因为 XQC 跟 AI 聊天的方式，跟他自己平时跟 AI 聊天的方式很像。按他的说法，AI 现在对意图识别、意图理解已经达到了非常好的水平，把混乱的思考暴露给 AI，反而比最终给一个结论让它去执行收益更好。

## 语音输入之所以关键，是因为打字会过滤掉人的思维链

作者认为 XQC 做的最对的一件事是采用语音输入。既然对齐的门槛不是提示词，而是让 AI 的思维和人的思维尽可能对齐，那么人类的思维链（chain of thought，COT）就非常关键——它能帮 AI 更懂你。

他的类比是：人类的思考很多时候本来就接近胡言乱语。人创造东西时不是拿着完整的需求清单和规格说明书才开始执行的，而是通过不断尝试、不断表达，才逐渐明白自己真的需要什么。软件工程最大的困难来自需求的不断变化，它现在会变，将来也会变；你是否是专业的软件工程师，很大程度上取决于你对需求的预言能力，也就是知道需求会怎么变，从而把代码调成适合变化的样子。所以他反问：大厂里产品经理写很长的 PRD、拉一群人开完需求评审会，写到一半 PRD 就不变了吗？而且产品经理有时甚至不解释为什么，XQC 好歹把前因后果都讲了，AI 刚刚对齐的损耗相对较低。

语音还胜过打字本身：人打字再快也比不过语音，打字会强迫大脑再把思考过滤一遍，一过滤就会丢掉一些东西，而口头表述更接近原始的思维链。作者认为人机交互已经从“我告诉你怎么做”变成“我想要做什么”，从指令式编程走到了许愿式编程，语音输入是这一切的前提。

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
</style><div class="ybw"><div class="ybv is-kind-compare"><div class="ybv-mast"><span class="ybv-fig">图 01</span><span class="ybv-kicker">对照</span><span class="ybv-mast-rule"></span></div><div class="ybv-head"><h3 class="ybv-title">语音留住原始思维链，打字会先过滤一遍</h3><p class="ybv-sub">作者对语音输入与打字输入的对照</p></div><div class="ybv-body ybv-compare" style="--cols:2"><div class="ybv-cmp-head"><div class="ybv-cmp-corner"><span>对照</span></div><div class="ybv-cmp-col" style="--col-accent:var(--ybv-ink-2)"><div class="ybv-cmp-label">打字输入</div><div class="ybv-cmp-title">先过滤，再表达</div><div class="ybv-cmp-text">打字强迫大脑把思考过滤一遍，过滤就会丢掉一些东西</div></div><div class="ybv-cmp-col" style="--col-accent:var(--ybv-green)"><div class="ybv-cmp-label">语音输入</div><div class="ybv-cmp-title">更接近原始思考</div><div class="ybv-cmp-text">口头表述更接近人的原始思维链，AI 更容易读懂你</div></div></div><div class="ybv-cmp-rows"><div class="ybv-cmp-row"><div class="ybv-cmp-dim">速度</div><div class="ybv-cmp-val">再快也比不过语音</div><div class="ybv-cmp-val">天然更快</div></div><div class="ybv-cmp-row"><div class="ybv-cmp-dim">过滤</div><div class="ybv-cmp-val">强行再整理一遍</div><div class="ybv-cmp-val">不额外整理</div></div><div class="ybv-cmp-row"><div class="ybv-cmp-dim">损耗</div><div class="ybv-cmp-val">丢掉部分思考</div><div class="ybv-cmp-val">保留更多原始想法</div></div><div class="ybv-cmp-row"><div class="ybv-cmp-dim">作用</div><div class="ybv-cmp-val">考验怎么说清楚</div><div class="ybv-cmp-val">让 AI 读懂你</div></div></div><div class="ybv-cmp-narrow"><div class="ybv-cmp-card" style="--col-accent:var(--ybv-ink-2)"><div class="ybv-cmp-label">打字输入</div><div class="ybv-cmp-title">先过滤，再表达</div><div class="ybv-cmp-text">打字强迫大脑把思考过滤一遍，过滤就会丢掉一些东西</div><div class="ybv-cmp-pair"><b>速度</b><span>再快也比不过语音</span></div><div class="ybv-cmp-pair"><b>过滤</b><span>强行再整理一遍</span></div><div class="ybv-cmp-pair"><b>损耗</b><span>丢掉部分思考</span></div><div class="ybv-cmp-pair"><b>作用</b><span>考验怎么说清楚</span></div></div><div class="ybv-cmp-card" style="--col-accent:var(--ybv-green)"><div class="ybv-cmp-label">语音输入</div><div class="ybv-cmp-title">更接近原始思考</div><div class="ybv-cmp-text">口头表述更接近人的原始思维链，AI 更容易读懂你</div><div class="ybv-cmp-pair"><b>速度</b><span>天然更快</span></div><div class="ybv-cmp-pair"><b>过滤</b><span>不额外整理</span></div><div class="ybv-cmp-pair"><b>损耗</b><span>保留更多原始想法</span></div><div class="ybv-cmp-pair"><b>作用</b><span>让 AI 读懂你</span></div></div></div></div><div class="ybv-foot">作者把语音看作人机交互从指令式走向许愿式的前提。</div></div></div>
```

## 这类项目真正缺的不是代码质量，而是产品创造与 AI 驾驭能力

作者认为 XQC 这种形式相比 vibe coding，称之为独立开发更准确，而独立开发最关键的要素已经不是编程能力——你根本不需要非常 nice、非常 clean、非常 fancy 的代码，只要能实现功能就够了。据此他把这种能力粗浅地分成三类：

| 能力层次 | 作者对 XQC 的判断 |
| --- | --- |
| 产品创造能力 | 非常强 |
| AI 驾驭能力 | 正在快速提升 |
| 编程能力 | 几乎等于不存在 |

他进一步说，现在 vibe coding 里的 coding 相比编写代码更偏向验证代码：写完一个玩法，它会不会出错，可能要求你实际游玩一下游戏。XQC 这样的主播更该考虑的是游戏好不好玩，而好玩是非常难验证的东西，AI 目前至少还没有成熟的方法论去造出让所有人都上瘾的游戏。作者认为 XQC 作为产品经理虽然稚嫩，但能非常明确地表达自己想要什么、怎样算好、什么样的游戏好玩，而且会实际进游戏游玩；他认识的一些游戏策划连自己设计的游戏都不玩，从这点看 XQC 明显要好得多。

## 能被清楚验证的工作，AI 已经比程序员做得更好

作者认为大厂干活一般不让一个 AI 干到底，而是让不同模型交叉审核：ChatGPT 写一份代码，Gemini 来审核，两个模型互相挑刺、互相喷，喷完再看具体代码，代码质量会高不少。清晰、容易验证对错的东西，正是 AI 非常擅长的。

他的例子是性能。过去大家认为写出性能好的代码一定是好代码，但性能可能恰恰是非常容易被 verify 的东西——你可以明确知道代码写得好不好、内核跑得快不快。以前以为只有很厉害的程序员才能做的调优工作，现在交给 AI 非常容易、非常方便，有哪些热点函数、有哪些冗余开销，AI 都能找出来。他说这听着可能比较玄乎，但它确实是很容易被验证的东西；所以在性能优化、性能测试这类任务上，程序员对 AI 在局部战争中几乎可以说是完败。

## 传统工程里“加人更慢”，在 AI 身上不成立

XQC 的 swarm it 在传统软件工程里不存在，指的是加更多 AI 去做同一个任务并把它做成功。《人月神话》在软件工程里基本是圣经级的读物，里面的观点是往进度落后的项目里加人，只会让整个项目的开发进度更加落后；作者认为这在 AI 这里是成立的。

原因是 AI 同构：它像复制人，用 Astra（转写如此）开一个子代理，那个子代理也是 Astra。逻辑上它们上下文类似、在同一个项目工作、知识和代码也类似，而 AI 的上下文基本就是它的一切，所以这基本等于把自己复制粘贴出去。传统软件工程里人与人之间的交流非常困难，AI 却可以无缝地把你的所思所想所做所为 copy paste 过来，于是人与人之间的协作管理问题变成了一个纯粹的技术问题，而技术问题好解决。作者说工程的复杂很大程度上来源于人的复杂度：每个人状态会波动，今天开心明天不开心，想离职了，离职之后怎么填，传统软件工程里到处都是这样的破事。

因此作者判断，再往下迭代，软件工程可能就没有管理问题了，一个人带着 AI 就把活干完，只剩技术问题；但再这样迭代下去，程序员就完了。他说 XQC 作为一个完全不懂编程的素人，能在这么短的时间内做出这样的成果，甚至已经让人感受到一些非常专业的属性，实在难以想象——“也许我在一年或者两年之内就能见识到传统程序员行业的崩溃。”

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
</style><div class="ybw"><div class="ybv is-kind-process"><div class="ybv-mast"><span class="ybv-fig">图 02</span><span class="ybv-kicker">流程</span><span class="ybv-mast-rule"></span></div><div class="ybv-head"><h3 class="ybv-title">AI 同构：协作管理问题变成技术问题</h3><p class="ybv-sub">作者解释 swarm it 为何成立的推理链</p></div><div class="ybv-body ybv-process"><div class="ybv-step"><div class="ybv-step-num">前提</div><div><div class="ybv-step-title">加人只会更慢</div><div class="ybv-step-text">《人月神话》：往进度落后的项目里加人，进度只会更落后</div></div></div><div class="ybv-step"><div class="ybv-step-num">同构</div><div><div class="ybv-step-title">AI 像复制人</div><div class="ybv-step-text">子代理与主代理上下文、知识、代码类似，等于把自己复制粘贴出去</div></div></div><div class="ybv-step"><div class="ybv-step-num">转变</div><div><div class="ybv-step-title">管理问题变技术问题</div><div class="ybv-step-text">人与人沟通难、状态会波动；AI 之间可以无缝同步所思所想</div></div></div><div class="ybv-step is-key"><div class="ybv-step-num">结果</div><div><div class="ybv-step-title">只剩技术问题</div><div class="ybv-step-text">一个人带着 AI 就能把活干完，管理复杂度被消掉</div></div></div></div><div class="ybv-foot">作者据此预判：软件工程可能不再有管理问题，而只剩技术问题。</div></div></div>
```

<!-- yebian-claims
[{"quote":"《人月神话》在软件工程里基本是圣经级的读物，里面的观点是往进度落后的项目里加人，只会让整个项目的开发进度更加落后","kind":"转述","work":"《人月神话》","section":"","original":"","url":""}]
-->
