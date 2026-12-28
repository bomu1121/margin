---
id: "yn-31e3eaead2d0c8dac26285b5"
标题: "claude闭源再封号，美国开发者也炸了。"
类型: "视频笔记"
来源: "B站"
作者: "小丑朱迪"
原始链接: "https://www.bilibili.com/video/BV1WsSAz4E98"
发布日期: "2026-12-21"
创建日期: "2026-12-22"
tags:
  - "领域/人工智能"
  - "主题/Anthropic 封锁外部模型蒸馏"
  - "主题/DeepSeek 低价替代"
人物:
  - "达里奥·阿莫代伊"
---

# Claude 禁止外部用户做模型研究，护城河不在模型能力而在蒸馏资格

作者认为，Anthropic 从下一代 Claude 模型开始全面拦截外部用户的相关研究，守的不是模型能力，而是“我能蒸馏别人、别人不能蒸馏我”这种单向地位。最有力的理由是它自己披露的训练方法里就包含从其他模型蒸馏，如今却把这条对外的学习通道直接锁死，连付费大客户也没有豁免。最大的限定是：节目给出的债务、市值、价格等数字都没有标注来源，判断的另一半要看开发者与市场能不能真的把它顶回去。

## 作者认定的护城河是“能蒸馏，但不让你蒸”

节目把争议从模型强弱挪到了准入资格上：真正的壁垒不是做出能力，而是等自己用别人的数据把能力做出来之后，再把后来者学习同一套体系的通道关上，从而形成事实上的垄断。

封禁范围覆盖预训练数据、分词器、模型架构、优化器、扩展规律等核心环节。作者给出的蒸馏定义是：用一个已经训练好的老师模型去训练另一个学生模型，老师模型输出的不只有正确答案，而是一整套概率分布，里面藏着答案与答案之间的相似关系信息。他的结论是一句话——“蒸馏不是抄袭，也和道德不道德没有半毛钱关系”，并说黄仁勋、马斯克和美国各大高校教授都做过类似判定。类比也很直白：每个吃鸡选手想变强，就要看别人录像，这是个体层面的蒸馏；大模型的蒸馏等同于吃鸡战队把别家战队的对战录像、鼠标键盘配置存下来慢慢学，好的模仿，坏的丢弃。作者强调这已是业界普遍现象，Anthropic 科技实验室团队在 2025 年 12 月发布的论文中就写明训练方法包括从其他模型蒸馏。他同时引 2025 年 7 月微软 CEO 纳德拉的评价：头部厂商长期爬取公开数据训练模型，却单方面禁止同行用蒸馏学习，形成单向不公平的行业规则，“这不是反蒸馏，这是蒸馏前的垄断”。节目也反驳了一种辩护——称 Anthropic 是为闭源生态不得已，否则会被 DeepSeek 蒸馏干净；这些引述素材未给出出处。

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
</style><div class="ybw"><div class="ybv is-kind-compare"><div class="ybv-mast"><span class="ybv-fig">图 01</span><span class="ybv-kicker">对照</span><span class="ybv-mast-rule"></span></div><div class="ybv-head"><h3 class="ybv-title">护城河不是模型能力，而是蒸馏资格</h3><p class="ybv-sub">节目对Anthropic封禁逻辑的概括</p></div><div class="ybv-body ybv-compare" style="--cols:2"><div class="ybv-cmp-head"><div class="ybv-cmp-corner"><span>对照</span></div><div class="ybv-cmp-col" style="--col-accent:var(--ybv-gold)"><div class="ybv-cmp-label">Anthropic</div><div class="ybv-cmp-title">先学别人，再锁通道</div><div class="ybv-cmp-text">训练方法含从他模型蒸馏，却限制外部研究核心环节。</div></div><div class="ybv-cmp-col" style="--col-accent:var(--ybv-blue)"><div class="ybv-cmp-label">外部用户</div><div class="ybv-cmp-title">被挡在蒸馏资格外</div><div class="ybv-cmp-text">预训练数据、分词器、架构等均受封禁，付费大客户也无豁免。</div></div></div><div class="ybv-cmp-rows"><div class="ybv-cmp-row"><div class="ybv-cmp-dim">能否蒸馏</div><div class="ybv-cmp-val">可以，训练含蒸馏</div><div class="ybv-cmp-val">被禁，核心环节受限</div></div><div class="ybv-cmp-row"><div class="ybv-cmp-dim">付费豁免</div><div class="ybv-cmp-val">规则制定方</div><div class="ybv-cmp-val">Max与API大客户均无</div></div><div class="ybv-cmp-row"><div class="ybv-cmp-dim">规则结果</div><div class="ybv-cmp-val">单向壁垒</div><div class="ybv-cmp-val">后来者通道被关上</div></div></div><div class="ybv-cmp-narrow"><div class="ybv-cmp-card" style="--col-accent:var(--ybv-gold)"><div class="ybv-cmp-label">Anthropic</div><div class="ybv-cmp-title">先学别人，再锁通道</div><div class="ybv-cmp-text">训练方法含从他模型蒸馏，却限制外部研究核心环节。</div><div class="ybv-cmp-pair"><b>能否蒸馏</b><span>可以，训练含蒸馏</span></div><div class="ybv-cmp-pair"><b>付费豁免</b><span>规则制定方</span></div><div class="ybv-cmp-pair"><b>规则结果</b><span>单向壁垒</span></div></div><div class="ybv-cmp-card" style="--col-accent:var(--ybv-blue)"><div class="ybv-cmp-label">外部用户</div><div class="ybv-cmp-title">被挡在蒸馏资格外</div><div class="ybv-cmp-text">预训练数据、分词器、架构等均受封禁，付费大客户也无豁免。</div><div class="ybv-cmp-pair"><b>能否蒸馏</b><span>被禁，核心环节受限</span></div><div class="ybv-cmp-pair"><b>付费豁免</b><span>Max与API大客户均无</span></div><div class="ybv-cmp-pair"><b>规则结果</b><span>后来者通道被关上</span></div></div></div></div><div class="ybv-foot">作者引述的节目材料未标注来源。</div></div></div>
```

## 封禁没有豁免，公告还承认过悄悄削弱响应能力

作者强调这是一次全球范围的无差别打击，而且公告自己承认的部分比封禁本身更难辩解。

按他的复述，无论你是每月充 200 美元的 Max 会员，还是企业 API 大客户，都一律没有豁免，只要被检测到就被自动回退到旧版本模型；而企业 API 大客户的消费基本在 5000 美元以上。更要紧的是，公告承认公司曾经在未告知用户的情况下削弱 Claude 的响应能力，作者认为这就是“货不对板”。他用了两个类比钉住这种违和感：玩吃鸡时规定你不能捡装备、不能开枪，玩推塔游戏不让你点水晶，功能全不给用，还要直接判你输；另一个是“点的是小甜甜布兰妮，敲门进来的是佩洛西”。

## 作者认为 Anthropic 早就有知识垄断的前科

节目把这次封禁放进一条更长的线索里：在此之前，作者认为这家公司已经用别的方式囤积并封锁知识。

他提到的例子是代号“巴拿马计划”的操作——斥资数千万美元批量购入二手书，用液压机切开，高速扫描数字化，再把原书粉碎打成纸浆。按节目引述的法庭文件数据，预估有 200 万本实体书在此过程中被销毁，节目自己也说无法确认其中是否包含绝版或珍品；内部文件则显示要“破坏性扫描世界上所有书籍”，且不希望外界知道。作者还指出，创始人达里奥·阿莫代伊持续输出强烈的 AI 风险警告，谈 AI 末日、谈智能觉醒，在他看来这些都是为了方便垄断。

## 节目把这种强硬归因于美国只剩 AI 一条腿，而这条腿压着巨债

在作者看来，敢这样出规则的原因是宏观处境：产业上别无依靠，资本上又被 AI 债务绑住。

用作对照的是中国的产业链条——横跨 41 个工业大类、207 个中类、666 个小类，是全世界唯一拥有联合国产业分类全部工业门类的国家，制造业增加值占全球 32%，超过美国、德国、日本、韩国四国之和；而美国主要依靠 AI，AI 债务压力巨大。他给的数据是：截至 2026 年 12 月（原文如此），美国联邦债务总额突破 40.8 万亿美元，债务利息总支出 1.36 万亿美元，同比增长 12%，约占财政收入的四分之一，等于每挣四块就要还一块利息，而且只是利息不是本金；AI 相关债务规模已达 1.5 万亿美元，成为投资级债券市场最大的单一板块，超过美国银行业；2025 年四大云厂商累计发债约 3370 亿美元，期限超过十年的占四成以上；连马斯克也说 AI 债务危机近在眼前。作者的判断是美国处理债务的核心手段只有两个字——赖账，就像用别国货币换你的人民币，债务实际上就由你承担了。

市值上的对比被他算成一笔账：这两家 AI 公司市值已达 2.5 万亿美元，工农中建四大行加三桶油总市值 13 万亿人民币，换咱们全部，“咱还得倒找人家 4 万亿”。华尔街做梦都想换，可谁也不敢让这个雷在自己手里爆。

## DeepSeek 的低价和高调用量，才是开发者敢顶回去的原因

作者把全球开发者的反抗能否成立，落在一个具体变量上：有没有便宜的替代品可用。

价格上，他说 Claude 的 V5.2 输出价格和 GPT 一样都是 40 美元，而 DeepSeek 是人民币 4 元，两者相差 67 倍；若当年没有 DeepSeek，这个价格敢再翻十倍都不止。调用量上，按相关机构统计，12 月 14 日到 20 日全球 AI 大模型周调用总量为 308 万亿 token，其中 DeepSeek 新发布的模型 1214 为 110 万亿 token，占全球总量的三分之一以上。反制也在形成：图灵奖得主、开源社区、推特平台、卡内基梅隆大学等板块都站了出来。他形容这种规则的观感是“自己开挂、偷看别人屏幕，还利用关系封别人的号”，放在当年网吧里会直接引发真人吃鸡。

节目最后把话头交给 DeepSeek——“这也是全世界开发者感谢 DeepSeek 的原因”——剩下的，就是“咱们就等着看之后局面的发展吧”。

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
</style><div class="ybw"><div class="ybv is-kind-metrics"><div class="ybv-mast"><span class="ybv-fig">图 02</span><span class="ybv-kicker">指标</span><span class="ybv-mast-rule"></span></div><div class="ybv-head"><h3 class="ybv-title">低价和调用量，是开发者敢顶回去的底气</h3><p class="ybv-sub">节目给出的价格与周调用量对照</p></div><div class="ybv-body ybv-metrics is-count-2"><div class="ybv-metric"><div class="ybv-metric-value"><span class="ybv-metric-number">67</span><span class="ybv-metric-unit">倍</span></div><div class="ybv-metric-label">Claude与DeepSeek输出价格差</div><div class="ybv-metric-text">节目称Claude输出价40美元，DeepSeek为人民币4元。</div></div><div class="ybv-metric"><div class="ybv-metric-value"><span class="ybv-metric-number">110</span><span class="ybv-metric-unit">万亿</span></div><div class="ybv-metric-label">DeepSeek新模型周调用量</div><div class="ybv-metric-text">12月14日至20日，占全球周调用总量三分之一以上。</div></div></div><div class="ybv-foot">节目口径，相关统计未标注来源。</div></div></div>
```
