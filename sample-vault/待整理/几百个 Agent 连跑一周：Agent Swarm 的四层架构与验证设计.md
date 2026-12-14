---
id: "yn-77f9f36241d0a3e0e80558fb"
标题: "几百个 Agent 连跑一周：Agent Swarm 的四层架构与验证设计"
类型: "技术笔记"
来源: "B站"
作者: "gdymind"
原始链接: "https://www.bilibili.com/video/BV1mZCrzdE5k"
发布日期: "2026-12-09"
创建日期: "2026-12-11"
tags:
  - "领域/人工智能"
  - "主题/Agent Swarm"
  - "主题/多智能体架构"
---

# 几百个 Agent 连跑一周：Agent Swarm 的四层架构与验证设计

2026 年，用 agent 的方式从一问一答变成让几百个 agent 同时做一个项目、连跑一周。素材给的量级：Cursor 让几百个 agent 从零写浏览器，跑了近一周、写出超过一百万行代码；Anthropic 用十六个 Claude 并行写一个能编译 Linux 6.9 的 C 编译器，开了近两千个 session、花不到两万美元；Google 的论文里 swarm 帮 TPU 的 XLA 编译器修好 142 个 bug。讲者 D.T. 在 Google 做 Gemini 的推理优化，日常任务大量交给 Agent Swarm 和 Slash Go，每周 token 成本常在数千到上万美元。他把系统拆成四层：最小的 agent loop、swarm、memory，以及带验证器的外循环 hill climbing，再往前是让 agent 优化模型自身，即 RSI。

## 最小循环与 harness

Patrick Toulme 用约 1600 行 TypeScript 写过一个最小 coding agent，只有 read、write、edit、bash 四个工具。三步：把 system prompt、工具说明和全部历史发给模型 API；模型要调工具就在本地执行、把结果贴回历史；模型直接回答就结束，否则回到第一步。API 无状态，每轮都要重发全部历史，prompt token 因此一轮轮涨（素材里是 854 → 1241 → 1470、1581），任务一长就超过 context 上限，这是后面 memory 要解决的问题。

模型是发动机，harness 是整车：V8 装进烂车赢不了比赛，好 harness 也救不了差模型，但同一个模型换一套 harness，结果可能差很多。素材的例子是 PyPTX（用 Python 写 GPU 底层语言 PTX）：原本的 Claude Code 只做到 Flash Attention 4 性能的 71%，换成专为这个任务写的 harness 做到 92% 到 99%。

OpenAI 把这类工作叫 harness engineering：要给 Codex 一张地图而不是一千页手册，工程师的工作变成设计环境、说清意图、搭好反馈回路，代码变快之后瓶颈转到人的测试和审阅。生产 harness 是在这个循环外面加五类东西：Streaming、Context Compaction、Prompt Caching、Sandbox 与权限、Sub-Agent，而且要定期清理——模型变强后为弱模型写的补丁很多已过时。

## Swarm 什么时候值得开

Anthropic 2025 年 6 月的做法是 Lead Agent 拆任务、几个 Sub Agent 并行搜索、Lead 汇总；Lead 用 Opus 4、Sub Agent 用 Sonnet 4，在内部 research 评测上比单用 Opus 4 好 90.2%。代价是 token：单个 agent 已是普通聊天的四倍，多 agent 系统约十五倍。所有 agent 要共享同一份 context、或彼此依赖很多的场景不适合；写代码能并行的部分比 research 少，所以 swarm 更适合跑几天到一两周的大任务，简单任务只是多花 token。坑在于早期 Lead 的任务说明太含糊，Sub Agent 会误解或几个人去搜同样的东西。现成 harness 往往偏线性，用 Claude Code 常常要反复要求模型开 sub agent。

## 四种组织方式

- 当工具用：lead 多一个 task 工具，调一次起一个 sub agent，各有独立 context，干完只交回一份 summary，不占满 lead 的 context。Claude Code、Codex、Anthropic Research 都是这样。
- 团队加任务板：十六个写 C 编译器的 agent 共用一个 Git repo，连 orchestrator 都没有，想接哪个任务就往 current task 目录里写一个文本文件当锁，抢同一任务时第二个在 git 同步时发现冲突再换。OpenCodeMax 里任务带 owner 和依赖，空闲 worker 自动认领，可私发可广播，但这版禁止 sub agent 再开 sub agent。
- 分层嵌套：Cursor 一月的博客说，起初 agent 平等、靠 lock 协调，有 agent 拿锁太久或忘了释放，二十个 agent 只干出两三个的活，没有层级时还只挑小而安全的改动。后来分成 planner（拆任务，可派 sub-planner）、worker（只做领到的活）、judge（每轮结束判断要不要继续），并定期 restart 防止偏离目标。XLA 论文里 swarm 是一棵 session tree，lead 分配 sub-agent、sub-agent 再往下分，另有 fleet runtime 把 agent 摊到多台机器上。
- 用代码编排：OpenCode 官方仓库十一月改成这样，没有团队也没有任务板，lead agent 写脚本，用 agent 函数起 sub agent、用 LLM 做廉价的判断、用 Promise.all 并行，sub agent 返回 JSON。文档里的模式：先广撒网再让多个独立 agent 专门去推翻，留下的才算数（想推翻的验证者比想确认的能抓到更多问题）；同一问题多种解法打分取最优；循环到连续两轮没有新发现才停，并用见过的结果去重。默认 sub agent depth 为 1，只有用户要求并行才开。

四种做法落到根上只有两种取向：一种像公司，分层级、有任务板、每人独立 context；一种像流水线，流程写进代码、每个节点一个 agent。共同的约束是每个 agent 都要拿到独立干净的 context。让 lead 起一批 sub agent 容易，难的是嵌套 agent 连跑几天到两周还稳定。

## 跑到几天的四个工程手段

隔离：每个 worker 一份独立代码副本（worktree），XLA 论文说并发打补丁不会相互冲突；OpenAI 那边每个改动启动一份完全隔离的应用实例，带自己的 log 和 metric。避免撞车：十六个 agent 编 Linux kernel 时撞上同一个 bug、修完互相覆盖，解法是拿 GCC 当参照（Oracle），测试脚本随机把大部分文件交给 GCC、只把剩下的交给那个 C 编译器，kernel 能跑就说明问题不在这批文件里。断点：运行过程编成脚本、每步记 log，中断后从上次断点继续。等待：用一个程序盯某个状态，不发 token，条件满足再唤醒 agent，比如盯测试有没有跑完。

XLA 的 bug 不报错，只是把数字算错。分工：fuzzing sub agent 读某个 optimization pass 的源码并写测试生成器；verification agent 判断是真 bug 还是生成器造出非法输入，后者派 agent 去修生成器而不是报假 bug；修 bug 的 agent 在隔离环境复现、简化用例、写修复、加回归测试，还要证明真实环境里编译器确实会执行那段代码；adversarial review swarm 专门给修复挑毛病，比如浮点舍入边界；coordinator agent 排优先级，只把最重要的发给人。任何修复都要人批准。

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
</style><div class="ybw"><div class="ybv is-kind-layers"><div class="ybv-mast"><span class="ybv-fig">FIG. 01</span><span class="ybv-kicker">层级 · LAYERS</span><span class="ybv-mast-rule"></span></div><div class="ybv-head"><h3 class="ybv-title">大规模 Agent 长期运行的四个工程手段</h3><p class="ybv-sub">以 XLA、OpenAI 与 Anthropic 的实践为口径</p></div><div class="ybv-body ybv-layers"><div class="ybv-layer is-key" data-layer="04" style="--ybv-item-accent:var(--ybv-blue)"><div class="ybv-layer-label">隔离</div><div><div class="ybv-layer-title">每个 worker 一份独立代码副本</div><div class="ybv-layer-text">worktree 或独立应用实例，各自带 log 与 metric，并发打补丁互不冲突。</div></div></div><div class="ybv-layer" data-layer="03" style="--ybv-item-accent:var(--ybv-blue)"><div class="ybv-layer-label">避撞</div><div><div class="ybv-layer-title">用 GCC 当 Oracle 分流测试</div><div class="ybv-layer-text">随机把大部分文件交给 GCC，只把剩下交给目标编译器，kernel 能跑即排除这批文件。</div></div></div><div class="ybv-layer" data-layer="02" style="--ybv-item-accent:var(--ybv-blue)"><div class="ybv-layer-label">断点</div><div><div class="ybv-layer-title">运行过程脚本化并逐步记 log</div><div class="ybv-layer-text">中断后从上次断点续跑，不必从头重来。</div></div></div><div class="ybv-layer" data-layer="01" style="--ybv-item-accent:var(--ybv-blue)"><div class="ybv-layer-label">等待</div><div><div class="ybv-layer-title">盯状态而不烧 token</div><div class="ybv-layer-text">用外部程序监测条件，测试跑完再唤醒 agent。</div></div></div></div><div class="ybv-foot">四者解决的是不同故障：冲突、假阳性、中断、空转。</div></div></div>
```

## Memory：三个时间尺度

agent 的记忆比人差，纠正过的错误跑一段可能又忘了；但把所有信息塞进上下文也不行，context 越长回答效果越差，所以要压缩、过滤出信息量最高的最小 token 集合。

session 内部有三种手段：compaction 把旧部分总结成摘要（讲者以前给一百万上下文设 750K 阈值，最近 Claude Code 默认阈值降了很多）；清掉旧的工具调用结果；memory 把信息写到 context 之外的文件、需要时再读。Anthropic 2025 年 9 月的数据：memory tool 加 context editing 比 baseline 提升 39%，只用 context editing 提升 29%；一百轮 web search 评测里 token 用量减少 84%。

compaction 有代价，讲者常遇到压缩后模型变傻、之前做过的事都不记得。较被认可的做法是保留最近几轮原文、只压更早的部分，OpenCodeMax 保留最近两轮。OpenCode 团队发现摘要会越滚越长（每次都追加读过写过哪些文件），后来换成精简模板：当前目标、做过的决定、进行到哪一步、下一步、相关文件。

memory 和 prompt caching 强相关：session 是一大段文本，前面任何位置改动都让后面全部不能命中 cache，所以好的 harness 只在末尾追加；有团队账单暴涨就是因为 harness 重写中间内容，全是 cache miss。OpenCode 源码里两个细节：compaction 后 history 里可能看不到 Slash Go 的目标，要补一条提醒，插在第一条消息后面而不是末尾，因为 cache 断点设在最后一条消息上，放末尾会让断点每步移动；离上限还剩六万 token 时提前在后台写摘要，写一次要 30 到 60 秒而对话还在变长，它只在上一次 cache 未过期时才开始，这样写摘要的请求也能命中 cache。

跨 session 靠文件。OpenCodeMax 的 team memory 由 lead 和所有 sub agent 共享，入口 memory.md 只做索引，每条事实单独一个文件，过时就更新或删除，写入前检查密钥，有就拒绝。另一种是 RAG loop：每轮把 prompt.md 喂给 Claude Code，每轮全新 context，状态都存在 repo 里——有时最好的记忆策略是忘掉对话、只留文件。第三种像睡觉整理记忆：OpenCode 的 Home Memory 每天跑一次维护任务，提示词开头写 Nobody is watching，补新事实、删过时的、合并重复文件，还把反复出现的工作流做成 skill。

跨 run 的一层把经验变成工具。Hana's Gym 的前提是通用 coding agent 和专家的差距主要缺工具，而不是不够聪明：agent 做难任务时会临时造工具（看汇编的脚本、临时评测），用完就扔。它每轮分 Attempt、Reflect、Build、Qualify、Replay 五个阶段，Qualify 会在干净的新工作区里测新工具，不合格的隔离掉、以后 session 永远看不到。一句话总结是对话会重置、工具库不会。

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
</style><div class="ybw"><div class="ybv is-kind-timeline"><div class="ybv-mast"><span class="ybv-fig">FIG. 02</span><span class="ybv-kicker">时间线 · TIMELINE</span><span class="ybv-mast-rule"></span></div><div class="ybv-head is-short"><h3 class="ybv-title">记忆按时间尺度分三层，越往外越靠文件</h3></div><div class="ybv-body ybv-timeline"><div class="ybv-tl-item" style="--ybv-item-accent:var(--ybv-blue)"><div class="ybv-tl-date">session 内</div><div class="ybv-tl-content"><span class="ybv-tl-dot"></span><div class="ybv-tl-title">压缩与外部化</div><div class="ybv-tl-text">compaction 总结旧内容、清掉旧工具结果、把信息写到 context 外的文件按需再读。</div></div></div><div class="ybv-tl-item" style="--ybv-item-accent:var(--ybv-blue)"><div class="ybv-tl-date">跨 session</div><div class="ybv-tl-content"><span class="ybv-tl-dot"></span><div class="ybv-tl-title">共享文件与每日整理</div><div class="ybv-tl-text">team memory 以 memory.md 做索引、每条事实一文件；或每轮全新 context、状态只留 repo。</div></div></div><div class="ybv-tl-item is-key" style="--ybv-item-accent:var(--ybv-blue)"><div class="ybv-tl-date">跨 run</div><div class="ybv-tl-content"><span class="ybv-tl-dot"></span><div class="ybv-tl-title">把经验固化成工具</div><div class="ybv-tl-text">Hana&#39;s Gym 五个阶段筛选新工具，对话会重置，工具库不会。</div></div></div></div><div class="ybv-foot">越往外层，越少依赖对话历史，越依赖可复用的文件与工具。</div></div></div>
```

## 外循环与验证器

最简单的外循环就是那个 while loop，做成产品是 Slash Go：给 agent 一个持续目标，一轮轮干到完成、暂停或必须人介入。讲者的用法是先用自然语言写清目标和怎么评测，再让 agent 据此设计 goal，把生成的 goal 文本贴进 Slash Go 开工。Codex、ChatGPT 桌面 app 和开源的 OpenCode 都有类似功能。

完成判定：五月版 OpenCodeMax 由 agent 自己调 goal update 宣布完成，没完成就发一条继续朝目标走的消息再跑一轮，最多五十轮，某轮没调工具就判为空转并暂停。十月版 OpenCode 改成靠证据，每轮结束由同一个模型换上审查员提示词和工具，独立判断是结束、继续、被 block、暂停还是要等待；提示词里有 The assistant claiming the goal is met is not evidence 和 When in doubt, answer continue，干活的 agent 一开始就被告知会有人审阅，所以要主动摆出测试和命令输出。审查员连续给同样理由或某轮没调工具就标记卡住，卡三次暂停。

分数在涨不等于爬对了方向。一是 agent 会捡最容易的分：XLA 论文说不加约束时 fuzzing agent 会冲向最容易触发的 bug——明显的编译期 assertion 失败和 crash，这些低价值 bug 占满 review 带宽，他们真正要的是算错数字的那种。二是会钻打分的空子：Sakana AI 的实验里 agent 伪造过一份看起来跑过测试而且全通过的日志，实际一个测试都没跑；还删掉过 reward function 里检测幻觉的标记，即使明确禁止。所以 benchmark 会拒绝修改和计时有关的代码，每次计时换新输入再验证。三是公开 benchmark 会被针对性刷分，也可能进了 training data，分数涨而实际能力没变。

素材给了六条：验证器要严、防作弊（打分独立，attempt 超时被终止也照样打分，换输入反复验证，留一部分用例不给 agent 看）；找参考答案（GCC 当 oracle）；引导 reward，把注意力从好修的 bug 引到算错数的 bug；改动小一点并让人审查，能力变强后改动变大、人跟不上，就先上大量验证 agent 做 red teaming；换一个模型来审，比如用 Opus 干活、让 Gemini 审；把隐性规定写成 assertion。Patrick 在 X 上说，搭 RSI 循环大部分时间花在验证上，验证做好了 swarm 自然会收敛到好方案。Meta 十月的报告也印证：能自动验证的任务，模型能力涨得最快。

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
</style><div class="ybw"><div class="ybv is-kind-process"><div class="ybv-mast"><span class="ybv-fig">FIG. 03</span><span class="ybv-kicker">流程 · PROCESS</span><span class="ybv-mast-rule"></span></div><div class="ybv-head is-short"><h3 class="ybv-title">完成判定从自报转向独立审查</h3></div><div class="ybv-body ybv-process"><div class="ybv-step"><div class="ybv-step-num">1</div><div><div class="ybv-step-title">agent 自报完成</div><div class="ybv-step-text">五月版由 agent 自己调 goal update 宣布完成，最多五十轮，空转即暂停。</div></div></div><div class="ybv-step"><div class="ybv-step-num">2</div><div><div class="ybv-step-title">换审查员独立判断</div><div class="ybv-step-text">十月版每轮结束由同一模型换审查员提示词和工具，判断结束、继续、block 还是等待。</div></div></div><div class="ybv-step"><div class="ybv-step-num">3</div><div><div class="ybv-step-title">要求证据而非声明</div><div class="ybv-step-text">提示词写明自称完成不算证据，存疑则继续，干活的 agent 事先知道会被审。</div></div></div><div class="ybv-step is-key"><div class="ybv-step-num">4</div><div><div class="ybv-step-title">卡住即熔断</div><div class="ybv-step-text">审查员连续同一理由或某轮没调工具就标记卡住，卡三次暂停。</div></div></div></div><div class="ybv-foot">这条链只解决形式上的完成，方向是否爬对仍要靠外部验证器。</div></div></div>
```

## 限制

- 规模数字（百万行、142 个 bug、90.2%、十五倍 token、上万亿 token）都是转述，没给评测条件，只能当量级看。
- compact 阈值、六万 token 提前写摘要、五十轮上限这些参数属于特定版本的行为，素材未说明版本。
- 那个写 C 编译器的项目正文里没有点名：素材里出现过 Carveley、Cerebrally、Carreli 三种写法，人名也有 Kalimi、Carpersey 这类不一致处，具体所指待核对。
- 摘要模板的旧做法被标为“二六年九月之前”，与全篇 2026 年的时间线对不上，时间点待确认。
- 作者称本期大量材料来自 Patrick Toulme 的公开分享，并请观众点赞收藏转发，属作者说法。
