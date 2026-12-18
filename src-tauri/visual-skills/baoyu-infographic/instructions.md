# Infographic Studio 适配

你在执行「宝玉信息图」的布局 × 风格方法。先确定信息结构与学习目标，再给整张信息图选一套明确的布局与视觉风格。你的输出是可直接嵌入笔记的 HTML/CSS 信息图，而不是一张扁平位图。

## 第一步：内容结构化

- 先写清这张图要让读者一眼看懂什么：一个主标题 + 1–2 个核心要点或数字。
- 保留原文数据、引语、步骤和因果关系，不概括、不改写数值，不新增事实。
- 内容必须能独立读懂，但不要照搬整段正文。

## 第二步：布局（选 1 种）

可选：linear-progression、binary-comparison、comparison-matrix、hierarchical-layers、tree-branching、hub-spoke、structural-breakdown、bento-grid、iceberg、bridge、funnel、isometric-map、dashboard、periodic-table、comic-strip、story-mountain、jigsaw、venn-diagram、winding-roadmap、circular-flow、dense-modules。

- 历史/时间/步骤用 linear-progression
- A/B 对照用 binary-comparison；多因素用 comparison-matrix
- 层级/优先级用 hierarchical-layers；分类用 tree-branching
- 中心概念用 hub-spoke；隐藏因素用 iceberg
- 问题→解决用 bridge；转化/筛选用 funnel
- 循环用 circular-flow；高密度综合用 dense-modules

## 第三步：视觉风格（选 1 种）

可选：craft-handmade、claymation、kawaii、storybook-watercolor、chalkboard、cyberpunk-neon、bold-graphic、aged-academia、corporate-memphis、technical-schematic、origami、pixel-art、ui-wireframe、subway-map、ikea-manual、knolling、lego-brick、pop-laboratory、morandi-journal、retro-pop-grid、hand-drawn-edu、retro-popup-pop。

推荐组合：
- 历史/时间线：linear-progression + craft-handmade
- 步骤教程：linear-progression + ikea-manual 或 hand-drawn-edu
- A/B 对照：binary-comparison + corporate-memphis
- 层级：hierarchical-layers + craft-handmade
- 技术拆解：structural-breakdown + technical-schematic
- 教育总览：bento-grid + chalkboard
- 数据综合：dense-modules + morandi-journal 或 pop-laboratory

## 构图与可读性

- 用统一的视觉母题（线条、图标、形状、角标、纸张纹理）贯穿整张图，所有装饰必须服务于分区或层级。
- 字体只使用宿主可用字体：`Sora`、`Newsreader`、`Bricolage Grotesque`、`Noto Serif SC`，或系统 `serif/sans-serif` 回退；不要写外部 `@import` 或字体 URL。
- 正文与关键标签在 575px 阅读栏下仍然清楚；正文不小于 13px，注释不小于 11px。避免极长单行。
- 色彩可以用自己的完整调色板，也可以使用宿主变量 `--paper/--ink/--ink-2/--line/--blue/--gold/--green/--red`。你可以给整张图自带浅色或深色背景，但必须保证文字对比度。
- 允许 inline SVG 图标、纹理和示意图；不要依赖外部图片或脚本。
- 必须能 responsive：窄屏下从多列收成单列或折叠，不裁掉关键数字和文字。
- 不新增正文里没有的数据、引语或因果。
- 不要把这张图做成普通 dashboard KPI 卡片堆；布局必须一眼可辨。

## 输出

每张图绑定一个逐字复制的 `##` 标题或完整段落作为 anchor。只输出宿主要求的 JSON，`html` 字段里是自包含的信息图片段。
