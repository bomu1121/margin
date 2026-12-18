---
id: "yn-a4fad7309dc28879ad667e09"
标题: "同事 Skill 的项目地址是 github.com/titanwings/distilly：它已改名 Distilly，素材里写作“Bistily”的正是这个名字"
类型: "拓展笔记"
来源: "知识拓展"
创建日期: "2026-12-16"
tags:
  - "领域/技术"
  - "主题/AI Skill"
  - "主题/开源项目"
父笔记ID: "yn-9bf20bb80e75a0f676d395fd"
父笔记: "2026 年 GitHub 上十个高星 AI Skill 盘点"
根笔记ID: "yn-9bf20bb80e75a0f676d395fd"
根笔记标题: "2026 年 GitHub 上十个高星 AI Skill 盘点"
分支问题: "找一下对应的项目地址"
分支引用: "同事 Skill（素材写作“Bistily”，转写如此），素材称它在 GitHub 上有两万七千多颗星，并称榜单最低的都有近三万颗星。做法是通过聊天记录、工作文档、邮件、项目资料等信息，提炼一个人的专业知识、工作流程、判断方式甚至说话习惯，再封装成一个可以被 AI 反复调用的 Skill。网友给它起的外号是“炼化同事”。"
分支引用块: "b27c9256b"
分支层级: 1
来源任务: "run_8018a3ec62074c90929f7f05dfbf9403"
---

# 同事 Skill 的项目地址是 github.com/titanwings/distilly：它已改名 Distilly，素材里写作“Bistily”的正是这个名字

这个仓库现在叫 **Distilly**，地址是 `https://github.com/titanwings/distilly`，旧地址 `https://github.com/titanwings/colleague-skill` 仍然能打开并自动跳转（<https://api.github.com/repos/titanwings/distilly>）。改名不是笔误：项目在 2026 年 8 月把创建器统一改叫 Distilly，仓库简介就写着“Formerly Colleague Skill（原同事 Skill）”（<https://github.com/titanwings/distilly>）。星数也对得上：本次读取 GitHub API 时是 27,188 颗星，与素材的“两万七千多颗星”吻合，所以素材口播的“Bistily”基本可以认定是 Distilly 的误听，不必再另找同名项目。

## 父笔记已有的事实

- 同事 Skill 排在榜单第 1 项，素材称它有两万七千多颗星，属于榜单里星数最低的一档。
- 做法是把聊天记录、工作文档、邮件、项目资料等喂给 AI，提炼一个人的专业知识、工作流程、判断方式和说话习惯，封装成可被 AI 反复调用的 Skill。
- 网友给它的外号是“炼化同事”；父笔记只标注了“Bistily”这个拼写需要核对，没有给出仓库地址。

这一支要解决的只有一件事：找到仓库地址，并顺手把那个拼写对上。

## 本次核实到的内容（截至 2026-12-16）

| 项目 | 情况 |
| --- | --- |
| 现用地址 | <https://github.com/titanwings/distilly> |
| 原地址 | <https://github.com/titanwings/colleague-skill>（跳转） |
| 星数 / Fork | 27,188 / 2,304 |
| 许可证 / 语言 | MIT / Python |
| 建库时间 | 2026-03-30 |

以上均取自 GitHub API 返回值（<https://api.github.com/repos/titanwings/distilly>）。仓库简介写的是“Distill how they think into reusable Skills for any Agent or Bot. Formerly Colleague Skill（原同事 Skill）”，即它自报的旧名就是“同事 Skill”（<https://github.com/titanwings/distilly>）。

- **名字的由来**：README 写明 2026-08-24 起创建器在端到端都叫 Distilly，原来的 Colleague Skill 名字保留下来，只为“方便搜索和历史延续”（<https://raw.githubusercontent.com/titanwings/distilly/dot-skill/README.md>）。
- **它早就不只做同事了**：现在分 colleague（同事、导师、上下游）、relationship（伴侣、家人、朋友）、celebrity（公众人物、虚构角色）三类人物，各有一套素材采集方式和分析维度；同事这一支仍是 Work Skill（工作能力层）加 Persona（性格与表达层）两层结构（同上 README）。
- **素材来源按官方口径是**：飞书可全自动采集，钉钉、Slack 自动采集（钉钉消息走浏览器，Slack 需要管理员装 Bot，免费版只保留 90 天）；微信聊天记录要先自己用 WeChatMsg 或 PyWxDump 导出；另外支持 PDF、截图、邮件 `.eml`/`.mbox`、Markdown 手动上传（同上 README）。
- **官方措辞比“炼化同事”保守**：README 说产出的是“有来源依据的 Person Profile”，明确表示“不声称克隆背后那个人”；还写着“素材质量等于成品质量”，同事一族的素材优先级是本人写的长文档（设计文档、评审意见）高于决策性回复，决策性回复又高于闲聊群聊（同上 README）。
- **有配套论文**：README 指向 arXiv 2605.31264《COLLEAGUE.SKILL: Automated AI Skill Generation via Expert Knowledge Distillation》，署名 Tianyi Zhou、Dongrui Liu、Leitao Yuan、Jing Shao、Xia Hu，讲的是旧版 colleague-skill 的 Work Skill + Persona 两层架构（<https://arxiv.org/abs/2605.31264>）。
- **社区画廊**：官方维护的成品 Skill 集合在 <https://titanwings.github.io/colleague-skill-site/>。
- **星数增长轨迹**：2026 年 3 月 30 日上线，媒体称三天约 6.7k 星、一周约 7.6k 星（<https://www.eet-china.com/mp/a488902.html>）；官方 8 月 13 日的里程碑是突破 20K（同 README）；今天是 27,188。素材里的“两万七千多”对应的是接近年底的数据点。

## 新推出的判断

- **推断**：榜单第 1 项就是 `titanwings/distilly`。三条证据互相印证——外号“炼化同事”正是这个项目在中文社区被叫出来的名字（<https://baike.baidu.com/item/%E5%90%8C%E4%BA%8Bskill/67581564>），星数 27,188 与“两万七千多”完全对上，“Bistily”与 Distilly 读音极近。不需要再考虑其他同名仓库。
- **推断**：素材说的“榜单最低的都有近三万颗星”是往上凑整的宽松说法。按 27,188 算，距离三万差约 2,800 颗，更准确的说法是“两万七千多”；父笔记里原样保留素材口径没问题，但不宜把它当精确门槛。
- **推断**：改名的原因就写在 README 的时间线里——4 月 13 日路线图说“不再局限于同事场景”，8 月 24 日彻底改名。因此见到“同事 Skill”“colleague-skill”“Distilly”三个名字时，指的是同一个仓库；旧链接和旧搜索词都还有效。
- **推断（有争议，非官方口径）**：媒体报道过山东一家游戏传媒公司用这个项目把离职员工的数据做成“AI 分身”继续上班，由此引出授权边界和个人信息权益的讨论（<https://www.sohu.com/a/1009620806_161795>）；另有第三方拆解认为它的原理只是“爬虫脚本加提示词模板”，产物是几个 Markdown 文件，不用向量库也不训练模型（<https://m.163.com/dy/article/KPPJ14VO051188EA.html>）。这两条是媒体和第三方分析，和 README 里“不声称克隆”的自我定位处在不同立场上，引用时要说明出处。

## 仍需核实的部分

- 素材录制时点待核实；从星数看它引用的应是 2026 年 8 月以后的快照，但无法确认具体月份。
- “近三万颗星”来自口播，是否存在另一种统计口径（比如把仓库网络内的 fork 也算进去），待核实。
- 第三方拆解描述的目录结构（`colleagues/` 下放 `Skill.md`、`work.md`、`persona.md`、`meta.json`）是 4 月的早期版本，改名之后是否仍是这套结构，待核实。
- 争议报道里涉事公司的具体名称、后续处理结果，待核实（我只看到媒体转述）。
- arXiv 论文编号摘自 README，未打开论文页面逐项核对标题与作者。

## 可以怎么用

1. **先确认链接再动手**。打开 `https://github.com/titanwings/distilly`，或直接读 `https://api.github.com/repos/titanwings/distilly` 看 `stargazers_count`；如果收藏的是旧的 `colleague-skill` 链接也仍然能通，但下次引用时建议写新地址。
2. **试同事这一支时按它的素材优先级来**。README 明确说本人写的长文档优于决策性回复、优于闲聊群聊，所以先拿公开的设计文档、评审意见试试，而不是直接灌群聊记录；真要用同事的聊天记录，先确认当事人知情同意——争议恰好出在这一步。
3. **想弄清它到底能做到什么，先看论文再试成品**。读 <https://arxiv.org/abs/2605.31264> 里的 Work Skill 与 Persona 两层设计，再去社区画廊 <https://titanwings.github.io/colleague-skill-site/> 挑一个成品对比，判断“提炼的是工作方法”还是被媒体夸成了“复刻灵魂”。
