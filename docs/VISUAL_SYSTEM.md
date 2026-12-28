# 笔记配图系统（P332）

> 2026-12-03。目标不是让模型“画一张图”，而是把 **内容判断 → 结构化规格 → 确定性版式 → 真实浏览器几何验收 → 截图审美评审 → 有界重排** 连成闭环。
> P328 建了几何闭环；P329 补上独立视觉评审；P330 把版式、数据归一和评审回滚收紧到编辑级；P332 用真实旧稿复测修掉单位换行、时间线日期断行和窄栏安全区问题；P370 修复名单型 `compare` 在 575px 被误拆成卡片、长名单被截断的问题。真实数字见 `docs/experiment-log.txt`；复测入口见本文第 8 节。
>
> 可插拔的外部 / 自研视觉 Skill 见 [`VISUAL_SKILLS.md`](VISUAL_SKILLS.md)：它们拥有独立工作区与自由 HTML/SVG/位图输出，不强制套用本文的八种 `VisualSpec`；不选 Skill 时仍走本文默认导演。
>
> **2026-12-28 视觉块 V2 黑白灰重构**：8 种图型已全部换成黑白灰编辑部图表语言；样式在 `visual_style.rs` 的 `VISUAL_CSS` 末尾 V2 段，归档笔记见 [`sample-vault/开发测试/笔记视觉块 V2 黑白灰重构归档.md`](../sample-vault/开发测试/笔记视觉块%20V2%20黑白灰重构归档.md)，总览画廊为 `demo/visual-block-v2/index.html`。已迁移的 103 篇用 `production_refresh_visual_style` 原地刷新 CSS（不重新调用 AI）。修改嵌入 CSS 时注意：`visualBlock.ts::sanitizeCss()` 会删除 `<` 和 `>`，不要使用 `>` 子选择器。

## 1. 为什么重做

旧链路让正文 Agent 直接在 `note.md` 里写自包含 HTML/CSS。它有三个结构性问题：

1. **每次重新发明版式**：同一个模型在不同任务里会写出不同字号、间距、卡片列数和配色，没有稳定的设计下限。
2. **生成与验收脱节**：HTML 写出来就入库，没有真实浏览器检查溢出、裁切和窄栏可读性。
3. **失败无法局部处理**：一张图写坏了，只能整篇重跑或人工修；提示词再长也不能保证 CSS 不塌。

因此 P328 把图从“正文写作”里拆出来，变成独立的后处理阶段。

## 2. 五层链路

| 层 | 责任 | 不做什么 |
| --- | --- | --- |
| 正文 Agent | 只写可阅读的 Markdown：标题、段落、列表、表格、claims | 不写 HTML/CSS/SVG，不决定图型或配色 |
| 视觉导演 | 读完成稿，判断哪些结构值得画，输出 0–3 个 JSON spec | 不写 HTML，不引入正文没有的事实 |
| Rust 渲染器 | 把 spec 渲染成固定设计系统的 HTML；负责字体、间距、主题、窄栏 | 不做内容判断，不接受模型自由 CSS |
| Edge QA | 在真实 Chromium/Edge 中量几何、字号、溢出和裁切 | 不做审美判断；审美交给下一层 |
| 视觉评审 | 把真实截图交给 VL 模型做六维审美检查，驱动有界重排或剔除 | 只改 JSON spec，不写 HTML/CSS/SVG，不补造事实 |

流水线位置：`agent_note → visual → publish`。视觉阶段失败只标记 `skipped`，正文照常入库。

## 3. 视觉 DSL

顶层结构：

```json
{
  "visuals": [
    {
      "anchor": "## 二级标题原文",
      "spec": {
        "kind": "timeline",
        "title": "一句能独立成立的标题",
        "subtitle": "可选说明",
        "tone": "blue",
        "items": []
      }
    }
  ]
}
```

`anchor` 必须逐字复制正文里的一个二级标题（含 `##`）或完整段落；插入位置是该节末尾。重复锚点按顺序插入，视觉块永远放在 `<!-- yebian-claims -->` 之前。

### 3.1 通用字段

| 字段 | 用途 | 约束 |
| --- | --- | --- |
| `kind` | 图型 | 八种之一，支持中英文别名归一 |
| `eyebrow` | 等宽小标签 | 不填时由图型自动生成 |
| `title` | 图的主判断 | 渲染器裁剪到约 42 字；导演提示要求 ≤34 字 |
| `subtitle` | 一句口径/边界 | ≤42 字，只写一层补充 |
| `tone` | 强调色 | `blue / gold / green / red / ink` |
| `note` | 底部读法/边界 | 约 140 字 |
| `items` | 节点、步骤、指标、格子 | 视图型裁剪 |
| `columns` | 对照列 | 2–3 列 |
| `rows` | 对照维度 | 最多 6 行，每格短文本；名单型最多 36 字，用「、」列 2–6 个短名 |
| `quote` | 引语 | 最多约 140 字 |
| `xAxis / yAxis` | 2×2 矩阵轴名 | 约 18 字 |

每张图最多一个 `emphasis: true`，用来标最关键节点；渲染器不会让所有节点同时抢强调色。

### 3.2 八种图型

| kind | 适合的内容 | 关键字段 | 结构下限 |
| --- | --- | --- | --- |
| `timeline` | 时间、阶段、前后变化 | `items[{label,title,body,tone,emphasis}]` | ≥2 项 |
| `compare` | 2–3 个方案/立场/时期/阵容对照 | `columns` + `rows` | ≥2 列 |
| `process` | 3–6 步流程、因果链 | `items[{label,title,body}]` | ≥2 项 |
| `layers` | 2–5 层结构、技术栈、制度层级 | `items[{label,title,body}]` | ≥2 项 |
| `matrix` | 2×2 分类/优先级 | `xAxis`、`yAxis`、4 个 `items` | 正好 4 项 |
| `bars` | 2–6 个可独立比较对象的量值排名/占比 | `items[{label,value,display}]` | ≥2 个有数值 |
| `metrics` | 2–4 个关键数字 | `items[{value,label,title,body}]`；`value` 可带单位，`label` 只放单位或极短标签，`title` 写数字含义 | ≥2 个数字 |
| `quote` | 一句正文里的核心判断 | `quote`、`attribution` | 非空 |

渲染器对过长文本做保守裁剪，并在裁断处加 `…`。裁剪是兜底，不是鼓励模型写长。

## 4. 出图数量

按正文 CJK 数量做上限，不是配额：

| 正文 CJK | 最多图数 |
| --- | --- |
| < 240 | 0 |
| 240–899 | 1 |
| 900–2199 | 2 |
| ≥ 2200 | 3 |

视觉导演可以少出或不出。纯观点、抒情、重复正文不画；只有关系、顺序、对比、层级、分类或量化才画。

## 5. 渲染与主题

- 设计系统在 `src-tauri/src/production/visual_style.rs`，HTML 结构在 `visual_render.rs`，所有文本都转义。旧 P328 CSS 保留在 `visual_render.rs` 的注释里作对照，不再参与渲染。
- P330 的版式是**出版物信息图**，不是仪表盘卡片：无外框、无圆角、无嵌套卡片；顶部是等宽 kicker + 发丝线，正文用大衬线判断句，底部用短注释收口。
- 只使用主题变量：`--surface / --paper / --ink / --ink-2 / --ink-3 / --line / --blue / --gold / --green / --red`；强调文字统一由 `--ybv-accent-text` 生成（约 70% 强调色 + 墨色），暗色主题下不靠硬编码色值。
- 1120px 下标题左、说明右，时间线和流程切成横排轨道；对照表固定 `110px` 行头 + 等宽数据列；矩阵轴移到顶部/底部，避免竖排文字裁切；指标卡 2 项左右分栏，3/4 项用「主数字跨行 + 右侧纵向堆叠」，窄栏回落为首项通栏、下方并列。
- 整块保留 4px 内侧安全边。iframe 会裁掉超出视口的字形，CJK 的左/右侧字面一旦贴到 0px 就会被削掉一截；4px 既够避开字形外扩，也不会让图块相对正文明显内缩。
- P331/P332 复测补了窄栏细节：标题/导语用 `text-wrap:balance`，正文用 `text-wrap:pretty`；时间线日期列 `max-content + nowrap`；metric value 用 flex 基线布局，`327亿欧元` 自动拆成 `327` + 小字号 `亿欧元`，`33%` 拆成 `33` + `%`；575px 下 layers 标题/正文右侧留 `44px`，避开大号装饰序号。
- 字体在 iframe 和 Edge QA 中使用同一组本地文件：Sora、Newsreader、Bricolage Grotesque、Noto Serif SC。QA 不依赖系统字体回退，因此验收图和应用内成图一致。
- 窄栏通过容器查询切换：`compare` 在 **≤479px** 才改成纵向卡片，575px 阅读栏保持两列对照；其他图型仍按 ≤719px 收紧。≤430px 时继续压缩内边距、字号和条形图数值列。名单型对照的 6 人名单在 575px 会自然折成两行，不再被截成 5 人 + 省略号。
- 前端 `src/lib/visualBlock.ts` 把 HTML 放进 sandbox iframe。**关键细节**：DOMPurify 会丢掉 `<style>`（即使 `ADD_TAGS`），所以 iframe 宿主先从片段抽取 CSS，清理 `@import / url() / javascript:` 等风险后注入 `<head>`；结构仍走 DOMPurify，iframe 内禁止脚本。
- 视觉块高度由父页直接读 `contentDocument.documentElement.scrollHeight`，并用 `ResizeObserver` 重算；主题切换直接改 iframe 的 CSS 变量。

## 6. 真实浏览器 QA

`src-tauri/src/production/visual_qa.rs` 启动 Microsoft Edge headless，在 **1120 / 575 / 350px** 三个宽度、浅色和深色两个主题下测量。

硬错误：

- 元素超出图块左右边界；
- `overflow-x: hidden/clip` 下 `scrollWidth > clientWidth`；
- `Range.getBoundingClientRect()` 报告文字实际范围越界（元素盒在边界内、但字形被裁掉也算失败）；
- 文字 Range 距图块左右边缘不足 1px（贴边会裁字形）；
- 正文字号 < 12.5px；
- 标签字号 < 10.5px。

警告：

- 图块高度 > 1200px（不一定错，但会提示是否该拆）。

每个宽度都会独立启动一次 Edge；任何一次 QA 失败都不会被静默吞掉。找不到 Edge 时，任务保留 spec 与渲染结果，但标记「未做真实渲染验收」。

QA 页和截图页与应用 iframe 使用同一套盒模型（`box-sizing: border-box`），并在 `document.fonts.ready` 之后才测量。之前 QA 页缺 `border-box`、又在本地字体加载前取高度，导致流程/矩阵截图底部多出上百像素空白，评审看到的是另一套版面；这两处已经由单测锁住。

### 6.1 截图审美评审（P329）

`src-tauri/src/production/visual_judge.rs` 在几何 QA 之后运行。每张通过几何的图会重新渲染三张评审截图：

1. **1120px 桌面 · 浅色**：看宽屏版式、横排轨道和留白。
2. **575px 阅读栏 · 浅色**：看笔记正文列的真实宽度。
3. **575px 阅读栏 · 深色**：看暗色主题下的对比度和层级。

三张图一次性发给 OpenAI 兼容的 `image_url` 视觉模型，要求只输出一个 JSON：

```json
{
  "overall": 4.2,
  "verdict": "keep",
  "scores": {
    "hierarchy": 5,
    "breathing": 4,
    "focus": 4,
    "density": 4,
    "fidelity": 5,
    "polish": 4
  },
  "summary": "一句话结论",
  "issues": ["最多 3 条截图可见的问题"],
  "fix": "一条可执行的结构修改"
}
```

六维都是 1–5 分：`hierarchy`（第一眼先看什么）、`breathing`（留白）、`focus`（单一重点与强调克制）、`density`（每屏信息量）、`fidelity`（是否忠于正文与规格）、`polish`（边框、对齐、节奏、数字排版）。

判定：

- `keep`：总分 ≥ 3.8，所有维度 ≥ 3，`fidelity` ≥ 4；允许不影响阅读的小瑕疵。
- `revise`：结构成立，但重点、密度或留白有明确问题；约 2.6–3.7。
- `drop`：< 2.6，或事实/关系画错，或对正文没有增量，或截图不可读。
- 最终保留：不触发 `must_drop` / `needs_revision`，即 `overall` ≥ 3.7、`hierarchy/focus` ≥ 3.2、`breathing/density` ≥ 2.8、`fidelity` ≥ 3.8；否则只能作为重排或剔除对象，不能以 3.2 分蒙混入库。

评审失败项会带着截图回到视觉编辑，只输出修正后的完整 JSON plan；不能写 HTML/CSS/SVG，不能增加图数，不能引入正文没有的事实。修完重新渲染、重新几何 QA；最多两轮。

配置在「设置 → 引擎能力 → 视觉评审」：

- Base URL / API Key 留空时复用 `production.screen.*` 或 `production.rag.*`；两者都没有则评审不启用。
- 模型留空时，SiliconFlow 默认 `Qwen/Qwen3-VL-32B-Instruct`；DashScope 默认 `qwen-vl-max`；OpenAI 默认 `gpt-4.1-mini`。
- `production.visual.judge.enabled=0` 时只做几何验收。
- 评审模型有独立价格；检查点按单次调用 delta 计价，不会把主写作模型的价格覆盖到视觉评审上。

评审截图、`plan.json`、`render.html`、`qa.json`、`judge.json` 都会作为任务产物落盘；`judge.json` 记录模型、六维分数、问题、修改建议、被剔除的图和告警。

评审重排不按“第几轮”判断好坏，而按方案分数组回滚：每张图取最低 `overall` 作为方案底线，平均分只做同底线时的决胜；分数下降或重排后失去评审结论，就恢复上一版 plan、HTML、几何结果和评审报告。

### 6.2 数据完整性归一（P330）

- **bars 同量纲**：先解析 `万亿 / 亿 / 万 / 千 / KB / MB / GB / TB / K / M / B` 和显示单位，按单位族分组；一张图出现多个量纲时只保留数量最多的一组，避免把 `2.4 亿部 / 3500 万部 / 81.6%` 画在同一根轴上。
- **刻度用显示单位**：刻度从归一后的真实值与显示单位生成，例如 `1.2亿部 / 2.4亿部`，不会出现 `12000亿部`。
- **字段去重**：bars / metrics 的 `body` 若等于 `display` 或 `value` 就清空；没有 body 且 title 有独立含义时，把 title 提升为 body，避免指标卡重复写同一个数字。
- **compare 有效性**：只有列名、没有 title/body 的空列会被丢弃；columns 不足但 items 有至少两个唯一对象及内容时从 items 重建；仍然没有内容就不渲染空表。

## 7. 修复与降级

1. 首次渲染后跑几何 QA。
2. 有几何失败图时，把失败项、诊断和当前 plan 交给视觉导演修，最多 2 轮。
3. 几何通过后跑截图审美评审；`revise` 项交给视觉编辑重排，最多 2 轮。
4. 审美修图后重新渲染、重新几何 QA；最后按几何 + 审美共同筛选。
5. 重排后的方案按评审分数组回滚，不保留“改完更差”的版本；分数相同不误回滚。
6. 仍失败的图从正文中剔除；通过的图保留，正文继续入库。
7. 评审没有结论的图会明确记为“未评审”，按几何结果保留并写告警；截图不完整则按 `drop` 处理，不会静默放行。
8. 视觉导演 JSON 不可解析时最多重试一次；仍失败则整步 `skipped`，不影响正文。

任务详情会显示 `N 张图 · 1120/575/350 明暗通过 · 审美 4.2/5`；有剔除时加 `，剔除 N 张`。没有 QA 时显示 `未做真实渲染验收`；没有评审时显示 `审美未评审`，不会把几何通过说成审美通过。

## 8. 复测

```powershell
# 8 图型 + 2 个指标变体 + 1 个名单对照 = 11 块样张；1120/575/350 × 明暗 = 66 项
$env:YEBIAN_VISUAL_GALLERY='D:\Develop\yebian\shots\visual'
cargo test --lib production::visual_render::tests::rendered_gallery_passes_real_browser_qa -- --ignored --nocapture

# production 测试
cargo test --lib production::

# 单图真实视觉评审（需要真实 VL 端点）
$env:YEBIAN_VISUAL_TEST_API_KEY='...'
$env:YEBIAN_VISUAL_TEST_BASE_URL='https://api.siliconflow.cn/v1'
$env:YEBIAN_VISUAL_TEST_MODEL='Qwen/Qwen3-VL-32B-Instruct'
cargo test --lib production::visual_judge::tests::live_reviews_real_screenshot -- --ignored --nocapture

# 完整链路：真实导演 + 渲染 + 视觉评审
$env:YEBIAN_VISUAL_TEST_DIRECTOR_API_KEY='...'
$env:YEBIAN_VISUAL_TEST_DIRECTOR_BASE_URL='https://api.deepseek.com/v1'
$env:YEBIAN_VISUAL_TEST_DIRECTOR_MODEL='deepseek-v4-flash'
$env:YEBIAN_VISUAL_TEST_NOTE='D:\Develop\yebian\shots\visual\run-p328b\note.md'
$env:YEBIAN_VISUAL_TEST_OUT='D:\Develop\yebian\shots\visual\p329-live'
cargo test --lib production::visual::tests::live_apply_from_fixture -- --ignored --nocapture

# 前端构建
npm run build
```

截图与测试产物放 `shots/visual/`，不提交运行时 vault。

## 9. 实测基线（2026-12-03）

- 画廊：11 块样张 × 3 宽度 × 明暗 = **66/66 pass**；P370 新增南朝/北朝十人名单对照，575px 浅色与深色各一张。P330 逐图修正矩阵轴、对照列头、指标卡行宽和条形图留白后仍全部通过；额外覆盖 2 项/4 项指标卡。
- P370 名单型对照：`compare` 的 `rows` 单元上限从 22 字放宽到 42 字，6 人名单不再被截成 5 人 + 省略号；`compare` 的纵向卡片断点从 719px 下移到 479px，575px 阅读栏保留两列，不再被 VL 评审误判为“行标签重复”。真实旧稿复跑：2 张 `compare`、均 **4.2/5 keep**；575px 明暗与 350px 共 12 项几何检查 0 失败；南朝/北朝各 6 名武将和 3 名文臣全部保留。
- QA 保真：`build_page` / `build_shot_page` 与应用 iframe 同为 `border-box`，并在字体就绪后测量；修掉“流程/矩阵截图底部多出 100+px、评审看到错版面”的假通过。
- P328 真实 AI 成稿复跑（`run_1d99f9eb2ed44339aed2002deb1cf801`）：2,843 CJK / 3 图 / 69.9s / **¥0.05552**；视觉节点 5,496 tokens / **¥0.01403**。
- P329 真实评审（同一份 `run-p328b/note.md`，DeepSeek 导演 + Qwen3-VL-32B 评审）：**3 张图全部 keep**；评审 20,356 prompt / 5,260 completion tokens，**¥0.027076**；端到端 115.7s（含 9 张评审截图与重渲染）。产物在 `shots/visual/p329-live/`。
- 评审提示词第一版把示例分数写死成 4.1，VL 模型三张图全部照抄 4.1；P329 已去掉数值锚点并加 2/3/4/5 分标尺，复测分数开始分化。
- P330 真实联调 `shots/visual/p330-live-final6/`：**3/3 keep、全部 4.2**；视觉节点 23,936 prompt / 4,595 completion tokens，**¥0.031671**；visual apply 测试 **153.88s**（不是整篇端到端）。
- P330 收口复跑 `shots/visual/p330-live-final7/`：导演选 `process / bars / metrics`，metrics 评审 3.7 后剔除，最终保留 2 张；47,035 prompt / 6,667 completion tokens，**¥0.072020**；测试 **286.16s**。final5 的 `4.2 / 4.2 / 3.7 revise → 3/3 keep` 保留为重排回路验证。
- P331 真实旧稿重跑 7 篇，**7/7 success**、**¥1.2271**；发现 subtitle 孤行、时间线日期断行、metric 单位掉行。P332 复测 4 篇 + 荷兰整篇复测，**4/4 success**、**¥0.7399 + ¥0.1520**；最终荷兰 2 图、审美 4.1/5，最终 metrics 在 2 图 × 1120/575/350 × 明暗 **12 项 0 失败**，`327` 与 `亿欧元` 已分层。P333 补 3 篇不同题材，**3/3 success**、**¥0.3772**，三篇各 2 图、共 **36 项 0 失败**；第 4 篇 B 站音轨 `HTTP 403`，成本 0。
- P331–P333 累计 **15 个成功任务 / 10 篇唯一成功源笔记 / 约 ¥2.4963**；P332 还补上了 `AI 接口 500` 等瞬时错误的重试（400/401/403 不重试），视觉评审最多尝试 2 次。
- **锚点保真**：标题锚点按标题文本匹配、同名标题取第一个小节；`###`/`##` 级别不一致仍能落到正确小节。锚点缺失直接跳过并写警告，不再把图静默塞到正文末尾；旧 HTML 图只清理带 `ybv/ybw/yb-visual` 等本系统签名的代码块，普通 `<div>` 示例不再误删。暗色对照金色边改为强调色混墨色，不再直接使用暗金 token 画细边。
- final6 三张图分别是 `compare / metrics / bars`，没有同型堆叠；条形图同为 TB/s 量纲，刻度与展示值一致。
- 真实任务 18 项 QA：0 溢出、0 裁切；575px 正文最小 13px，350px 最小 13px，标签最小 10.5px。
- 任务摘要修正为可见字数 **3392 字**；旧口径会把每张图的 10KB CSS 算进去，显示成数万字。
- `cargo test --lib` **409 passed / 0 failed / 12 ignored**；`cargo test --lib production::` **274 passed / 0 failed / 10 ignored**；`npm run build` main **749.69 kB / gzip 251.76 kB**、CSS **347.75 kB / gzip 53.07 kB**。

## 10. 诚实边界

- **几何 QA 不是审美判断**：它只能证明没有溢出、裁切和字号过小，不能证明图“好看”或有洞察。
- **模型评审不等于人类盲评**：Qwen3-VL 会漏看、误看，也会对暗色对比度过度敏感；它的价值是把明显拥挤、失焦、不忠于正文的图拦下来，不是替代编辑终审。
- **评审只改 spec，不改 CSS**：视觉编辑不能写 HTML/CSS/SVG；它能缩短文字、减少节点、换图型或删图，但修不了设计系统本身的缺陷。
- **无 Key / 关闭时只做几何验收**：任务详情会明确显示“审美未评审”，不会静默冒充完整验收。
- **截图会离开本机**：三张评审截图和对应正文片段会发到所配置的视觉端点；Key 不参与云同步。
- **不是每篇都出图**：短稿、纯观点和结构不足的稿会得到 0 图，这是正确行为。
- **名单型 compare 仍有上限**：每格最多 42 字、每图最多 6 行；超过这个长度仍会截断。它也不是专门的 roster 图型，导演仍可能把其他“构成”误选成 bars；P370 只修了本次暴露的阵容/名单场景。
- **不支持自由插画/复杂 SVG**：八种图型是信息结构图，不是海报生成器。需要品牌插画时应另做图像生成链路，而不是把任意 SVG 塞回正文 Agent。
- **Edge 依赖**：找不到 Edge 时只保存 spec/HTML，不做真实渲染验收；不同版本 Edge 的字体回退可能造成几像素差异。
- **没有重打安装包**：本轮用 `npm run dev:app` 验收；安装版仍是旧构建。
