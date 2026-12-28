---
id: "yn-9bf20bb80e75a0f676d395fd"
标题: "2026 年 GitHub 上十个高星 AI Skill 盘点"
类型: "技术笔记"
来源: "B站"
作者: "薛定谔船长"
原始链接: "https://www.bilibili.com/video/BV1CsCDzgEXC"
发布日期: "2026-12-14"
创建日期: "2026-12-16"
tags:
  - "领域/技术"
  - "主题/AI Skill"
  - "主题/GitHub 开源项目"
---

# 2026 年 GitHub 上十个高星 AI Skill 盘点

素材是一期按 GitHub 星数从低到高排列的盘点视频，主题是 2026 年 GitHub 上流行的十个 AI Skill，有些偏实用，有些偏脑洞。榜单最低的也有近三万颗星，第一名突破三十三万颗星。视频简介补充说，上一期盘点的是免费开源 AI 神器，这一期的说法是给 AI“开外挂”。

需要先说明两点。第一，素材口播里几乎把 Skill 一律转写成“SQL”，而简介和末尾总结写的是 Skill，本文统一按 Skill 来写；同理，视频末尾冒出的“2020 年”与开头和简介里的 2026 年不一致，本文按 2026 年处理。第二，十个项目的英文名大多是口播音译，下面凡标了“转写如此”的，拼写都需要另行核对。

## 榜单项目

1. **同事 Skill（素材写作“Bistily”，转写如此）**，素材称它在 GitHub 上有两万七千多颗星，并称榜单最低的都有近三万颗星。做法是通过聊天记录、工作文档、邮件、项目资料等信息，提炼一个人的专业知识、工作流程、判断方式甚至说话习惯，再封装成一个可以被 AI 反复调用的 Skill。网友给它起的外号是“炼化同事”。

2. **名人思维 Skill（素材先后写作“Riva SQL”和“Rasa SQ”，转写如此）**，约四万颗星。使用时只要给一个名字，例如查理芒格、马斯克、物理学家费曼，它就去研究这个人的著作、演讲、访谈等公开资料，提炼核心观点、思维模型和决策方法，封装成可反复调用的 Skill。素材强调它和普通 AI 那种“你扮演某某某”的模仿方式不同。

3. **CLI Anix（转写如此）**，由香港大学数据智能实验室开源，素材称已拿下七万多颗星。过去让 AI 操作电脑上的传统软件，常见做法是让 AI 识别屏幕、移动鼠标逐个点按钮，慢且容易点歪；这个项目的思路是给传统软件开一条 AI 专用直连通道，把软件功能封装成命令行指令，并配套生成 Skill，AI 直接调用软件功能而不是盯着画面摸索，最后输出一个可以二次编辑的工程文件。

4. **Homelander**，一键扒掉“AI 味”，八万多颗星。它把维基百科编辑团队总结出来的 AI 写作特征清单做成一个 Skill，识别过度使用排比句、空洞的形容词、刻意升华主题以及不符合人类表达习惯的措辞，在保留原文含义的前提下让文字读起来更自然。素材也提到它的缺点：自己精心提炼的一句话，被它改完意思没变，但原来的冲击力没有了。

5. **DALL-E 3（转写如此）**，专门做专业图解，超八万颗星。内置 54 种专业图解类型，从流程图、时间线、数据图表到系统框架图、立体结构拆解图，AI 会根据内容选择合适的图解形式，自动完成布局、配色和排版；也可以直接给它一个公司网站地址，让它按公司的品牌配色和字体来设计。生成结果能在浏览器中直接打开，并可导出 SVG、PNG 和 PDF，用于汇报、教学、文章配图或视频制作。

6. **OpenDallE（转写如此，正文另一处又写作 Openai）**，素材称其想把整个视频制作流程交给 AI，将近八万七千颗星。它集成了 12 套视频制作工作流、100 多种工具以及 700 多个技能和制作知识文件，覆盖科普讲解、纪录片、产品宣传片甚至科幻预告片。用户只要说明想要什么样的视频，它就可以依次做资料调研、写脚本、找素材、生成画面、配音配乐、加字幕，直到剪辑和渲染输出；既能调用商业 AI 模型，也能用开源工具和免费素材。限制在于，调用商业模型的部分仍要消耗额度和积分。素材还提到此前介绍过 Remotion 和 Hyperverse 这两个做动画的项目。

7. **Agent Reach（正文另一处写作 Agent Research）**，定位是补齐 AI 的信息获取能力，将近十二万颗星。很多 AI 虽然有联网搜索能力，但到了小红书、B站、X 等社交平台，常因登录限制、平台接口等原因拿不到完整内容；这个项目把不同平台的信息获取工具整合到一起，让 AI 能搜索帖子、读取评论、获取视频字幕，而且不需要单独购买这些平台的付费 API。素材举的例子是买相机：让 AI 去小红书看真实用户的体验，去 B 站和 YouTube 找评测，最后整理出购买建议。

8. **原始人（素材写作“Quman”，后文又以“Calm Down”指代，转写如此）**，十二万六千多颗星。它要解决的是 AI 废话多的问题：只问一个问题，它要先客套、再铺垫、最后总结，而吐出的每个废字都在烧 token。这个项目把礼貌用语和修饰词剥掉，逼 AI 像原始人一样只讲核心短句，并分了普通、标准、原始人和极限压缩几个档位。根据项目早期公布的测试数据，在部分对话任务中输出的 token 平均减少约 65%。

9. **Graphify**，给 AI 一张知识地图，近十六万颗星。让 AI 处理涉及大量代码和文档的复杂项目时，它往往要反复读取文件、消耗大量 token；Graphify 的思路是把文件里的代码、PDF 文档、图片甚至音频和视频转化成一张可以交互查询的知识图谱，既分析单个文件的内容，也梳理不同知识点之间的关联。之后再向 AI 提问，它就能借这张图快速定位信息，不必每次从头翻阅大量文件。素材称这样做准确率大幅提升，无意义的消耗也被砍掉一大截；作者定位主要面向开发者，但有大量学习资料、研究文献和工作文档的普通用户同样可以试用。

10. **Superpowers**，以断层优势居首，超三十三万颗星。前面九个项目都在扩展 AI 的能力，它做的反而相反：给 AI 定一套更严格的开发流程，接到任务后先确认需求，再讨论方案、拆解任务，随后分步执行、测试和审查代码，发现问题及时修正，而不是闷头干到底。素材也讨论了代价：如果每件事都要问用户是否执行，对简单任务确实没必要走这么复杂的流程，但大型项目与其干半天再推倒重来，不如一开始多花几分钟把需求搞清楚。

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
</style><div class="ybw"><div class="ybv is-kind-bars"><div class="ybv-mast"><span class="ybv-fig">图 01</span><span class="ybv-kicker">排名</span><span class="ybv-mast-rule"></span></div><div class="ybv-head"><h3 class="ybv-title">星数集中在头部，Superpowers 以断层优势居首</h3><p class="ybv-sub">十个项目中星数最高的六项，单位：万颗星</p></div><div class="ybv-body ybv-bars"><div class="ybv-bar-scale" aria-hidden="true"><span></span><div class="ybv-bar-scale-track"><span>0</span><span>8万</span><span>16万</span></div><span></span></div><div class="ybv-bar-row" style="--ybv-accent:var(--ybv-blue)"><div class="ybv-bar-label">Graphify</div><div class="ybv-bar-track"><div class="ybv-bar-fill" style="width:100.0%"></div></div><div class="ybv-bar-value">近16万</div></div><div class="ybv-bar-note">把代码、文档转成可交互查询的知识图谱</div><div class="ybv-bar-row" style="--ybv-accent:var(--ybv-blue)"><div class="ybv-bar-label">原始人</div><div class="ybv-bar-track"><div class="ybv-bar-fill" style="width:78.8%"></div></div><div class="ybv-bar-value">12.6万</div></div><div class="ybv-bar-note">剥掉客套与修饰词，只讲核心短句</div><div class="ybv-bar-row" style="--ybv-accent:var(--ybv-blue)"><div class="ybv-bar-label">Agent Reach</div><div class="ybv-bar-track"><div class="ybv-bar-fill" style="width:75.0%"></div></div><div class="ybv-bar-value">近12万</div></div><div class="ybv-bar-note">整合各平台工具，补上社交平台信息获取</div><div class="ybv-bar-row" style="--ybv-accent:var(--ybv-blue)"><div class="ybv-bar-label">OpenDallE</div><div class="ybv-bar-track"><div class="ybv-bar-fill" style="width:54.4%"></div></div><div class="ybv-bar-value">近8.7万</div></div><div class="ybv-bar-note">从调研、脚本到渲染，一条龙承接视频制作</div></div><div class="ybv-foot">星数为素材口述约数，未说明统计时间；项目名按口播转写，需另行核对。</div></div></div>
```

## 收尾观点

素材最后的总结是：这一年的使用方式从研究提示词转向层出不穷的 Skill，同一个模型配上不同的技能和工作方法，产出可能完全不同。作者同时提醒不必贪多——与其在电脑里收藏几百个从来不用的 Skill，不如留下几个真正能解决自己问题的；素材还说，如果观众有好用的 Skill，可以在评论区分享，并附带了点赞关注的号召。

## 限制

- 十个项目的英文名基本来自口播，多数拼写无法确认，正式使用前需要自己按星数和描述去 GitHub 核对。
- 星数都是口述约数（如“近十二万”“十二万六千多”），素材没有说明统计时间，排名也只按口述顺序。
- “输出 token 减少约 65%”来自项目早期测试数据，Graphify 的准确率提升与消耗下降是作者转述的说法，素材均未给出验证方式。
- 素材结尾说成“2020 年”，与开头和简介的 2026 年冲突；画面 OCR 只有残缺片段，无法归属到具体项目，未采信。
- 文末的点赞关注和评论区互动属于作者宣传语，不构成对项目效果的依据。
