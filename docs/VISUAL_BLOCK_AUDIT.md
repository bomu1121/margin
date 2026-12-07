# 视觉块回归测试（可复用）

> **2026-12-03 P332：当前实现已不再是“正文模型写 HTML”。** 正文 Agent 只写 Markdown；独立视觉导演输出 JSON spec；Rust 渲染 8 种图型；Edge 做几何 QA；VL 评审再做截图审美与有界重排。P331/P332 已用真实旧稿复测并修掉窄栏细节。完整设计见 [`VISUAL_SYSTEM.md`](VISUAL_SYSTEM.md)。下面 P159/P213 的记录保留为历史，不要按旧提示词或旧 HTML 设计复测。

## 0. 当前链路（P330）

- 入口：`pipeline.rs` 在自动归类之后、入库之前调用 `visual::apply`，只作用于 `ai-note / tech-note / whiteboard-research`。
- 视觉导演：`visual.rs`，输出 0–3 个 `{anchor, spec}`；短于 240 CJK 不出图，<900 最多 1 张，<2200 最多 2 张，否则最多 3 张。
- 渲染：`visual_render.rs`，八种图型 `timeline / compare / process / layers / matrix / bars / metrics / quote`；所有文本 HTML 转义；每图最多一个 emphasis。
- 验收：`visual_qa.rs`，Edge headless 在 **1120 / 575 / 350px × 明暗** 检查溢出、裁切、文字实际 Range 越界、正文字号 <12.5px、标签 <10.5px；最多修 2 轮，仍失败则剔除该图。
- 审美：`visual_judge.rs` 把 1120 浅色 / 575 浅色 / 575 深色三张截图交给 VL 模型做六维评审；`revise` 只改 spec，最多两轮；`final_keep` 不再让 3.2 分 revise 图入库。
- 前端：`visualBlock.ts` 先从片段抽 `<style>` 再清理注入 iframe；DOMPurify 会丢 `<style>`，不能再假设 `ADD_TAGS` 能保留。结构仍走 DOMPurify，iframe 内禁止脚本。
- 数据：bars 解析并归一同量纲，metrics / bars 去掉重复数值，compare 拒绝只有列名的空表。
- 锚点：标题按文本匹配，`##`/`###` 级别不一致也能落到真实小节；同名标题取第一个；锚点缺失直接跳过并写警告，不再落到文末。旧 HTML 图只清理带 `ybv/ybw/yb-visual` 等本系统签名的代码块。
- 产物：`visual/plan.json`、`visual/render.html`、`visual/qa.json`、`visual/judge.json`；失败只显示 `skipped`，正文照常入库。

### 0.1 P330–P370 逐图审查

- **矩阵竖排轴被裁**：旧实现用 `writing-mode` 把纵轴放在左侧，575/350px 下字形被图块裁掉，但元素盒仍在边界内，旧 QA 漏检。改为顶部横轴 + 中部 2×2 + 底部横轴，并新增 `Range.getBoundingClientRect()` 文字范围检测。
- **对照表头错位**：P329 的列头没有为左侧行头留出 `110px`，列与数据行对不齐。P330 让表头和数据行使用同一套栅格，并补左上角“对照”占位。
- **指标卡只铺三分之二**：3 项指标时，首项跨行后剩余两项仍按三列网格排，右侧空一整列。P330 先改成“首项通栏 + 下方 N 列”，但 1120px 下首项仍是一整条空白；最终 3/4 项改为主数字跨行 + 右侧纵向堆叠，2 项保持左右分栏，窄栏回落为首项通栏、下方并列。
- **条形图混量纲**：`2.4 亿部 / 3500 万部 / 81.6%` 曾在同一根轴上，刻度被算成 `12000亿部`。现在按单位族分组，剔除少数族，刻度使用展示单位。
- **空对照表被保留**：只有“中国/美国”列名、没有内容的 compare 曾在 3.2 分下入库。现在空列被移除；columns 失效时从唯一 items 重建；仍无内容就整图丢弃。
- **3.2 分 revise 图不再入库**：`final_keep` 要求不触发 `must_drop` / `needs_revision`；`needs_revision` 已含 `overall` ≥ 3.7、`fidelity` ≥ 3.8，`final_keep` 另有 `overall` ≥ 3.2、`fidelity` ≥ 3.0 的兜底。评审重排按最低分优先的方案分回滚，不按轮次猜测。
- **条形图数值贴边**：575px 深色下数值列距离右缘只有约 3px；P330 补 10px 安全留白。
- **左侧字形被 iframe 削掉**：时间线日期 `1901`、条形图标签“事实与出处”在 0px 处起排，CJK/数字字面外扩被 iframe 裁掉一截。整块补 4px 内侧安全边，并把标题/引文的 `0.3em` 缩进去掉，让标题与正文同一边线。
- **QA 盒模型与应用不一致**：应用 iframe 有 `box-sizing: border-box`，QA/截图页没有；矩阵 `min-height + padding`、网格项 padding 都按另一套模型计算，截图和评审看到的不是应用内版面。现在 `build_page` / `build_shot_page` 与 iframe 统一 `border-box`。
- **字体加载竞态**：QA 脚本在 `document.fonts.ready` 之前取高度，575px 流程记录 513px，字体就绪后实际 402px；截图按 513px 裁，底部多出 111px 空白。现在等字体就绪再测，截图高度与成图一致。
- **坏锚点静默落文末**：旧 `insert_visuals` 用 `unwrap_or(claims)` 兜底，导演给错标题时图会被塞到正文末尾，截图评审看不到这个错误。现在规划、几何修正、审美重排三个入口都过滤坏锚点并写警告；`insert_visuals` 自身也跳过无锚点项。
- **旧图清理误删正文**：旧 `looks_like_visual_html` 只要块里出现 `<div>` 就删，会误删讲 HTML 的笔记里的普通示例。现在只认本系统签名，新增单测锁住“旧视觉块删除、普通 `<div>` 示例保留”。
- **暗色金边对比不足**：对照列头和窄栏卡片的金边直接使用暗金 token，在深色主题下发闷。现在改为 `accent 72% + ink`，深浅两套都保留足够的边线对比。
- **副标题孤行**：1120px 右侧 subtitle 会出现单字掉到第二行。标题/导语改 `text-wrap:balance`、正文 `pretty`；导演 subtitle 收至 ≤42 字，只写一句口径。
- **时间线日期断行**：575px 的日期列被正文挤压，`贞观3年` 会拆成两行。日期列改 `max-content + nowrap`。
- **指标单位掉行/整体巨号**：`33` 与 `%` 曾分行；`327亿欧元` 又把单位一起放大。现在 metric value 用 flex 基线布局，`split_embedded_metric_unit` 拆出小字号单位，货币符号仍留在数字上。
- **layers 正文压装饰序号**：575px 下正文会贴住右侧大号 `03/02/01`。`.ybv-layer-title/.ybv-layer-text` 补 `padding-right:44px`。
- **瞬时 5xx 没重试**：旧逻辑只匹配 `HTTP 5`，实际是 `AI 接口 500`。现在识别 AI 接口 5xx/429、超时、连接重置和响应解析失败；400/401/403 不重试。评审尝试次数改为 2。
- **名单型对照被窄栏误拆**：`compare` 原先在 ≤719px 就切成纵向卡片，575px 阅读栏正是这个断点；每个队伍卡又重复渲染君主/文臣/武将行标签，VL 评审把它判成“标签重复”并剔除了真正有用的南北名单图。现在 `compare` 只在 **≤479px** 才折叠，575px 保持两列对照；350px 才用卡片。
- **6 人名单被截成 5 人**：`compare` 的 rows 单元上限是 22 字，`檀道济、韦睿、陈庆之、王镇恶、萧摩诃、王僧辩` 正好 23 字，会被裁成省略号。现在上限放宽到 42 字，导演提示允许名单型单元最多 36 字、用「、」列 2–6 个短名；同时新增单测 `compare_keeps_full_roster_names` 锁住完整 6 人名单。
- **条形图误画阵容构成**：这篇的南朝阵容是 6 武将 / 3 文臣 / 1 君主，旧导演把它画成 BARS，读者会误以为这是三个对象的排名。现在提示明确：bars 的每一项必须是可独立比较的对象，不要用 bars 画同一整体内部的构成；两队名单用 `compare` 的 columns + rows。

画廊复验：`shots/visual-roster/`，8 图型 + 2 个指标变体 + 1 个名单对照 = 11 块样张 × 1120/575 × 浅/深 = 33 张成图；几何 QA **66/66 pass**。另在 350px 宽、明暗两套下测量，0 溢出、0 裁切、0 贴边。P370 真实旧稿复跑：2 张 `compare`、均 4.2/5 keep，575px 明暗 + 350px 共 12 项几何检查 0 失败。P331–P333 真实任务另测：荷兰最终 metrics 12 项、P333 三篇共 36 项，均 0 失败。

### 0.1 新增回归：沙箱丢样式

2026-12-03 在真实应用内发现首图 1120px 高 882px、所有图型退化成裸 div。根因不是渲染器，而是 DOMPurify 3.4.17 丢弃 `<style>`；QA 页直接渲染 HTML 所以全部通过，形成“验收页通过、应用内不生效”的断链。修复后同一张图从 882px 回到 437px，三类图 `.ybv-body` computed display 恢复 `grid`。

排查命令：

```powershell
node tools/cdp-eval.mjs "[...document.querySelectorAll('iframe.yb-visual-frame')].map((f,i)=>{const d=f.contentDocument;const b=d?.querySelector('.ybv');return {i,h:f.dataset.ybVisualHeight,w:f.dataset.ybVisualWidth,styles:[...d.querySelectorAll('style')].map(s=>s.textContent.length),body:b?getComputedStyle(d.querySelector('.ybv-body')).display:null}})"
```

正常结果应同时满足：`styles` 里有约 10KB 的渲染器 CSS、`.ybv-body` 为 `grid`、`data-yb-visual-overflow=0`。

### 0.2 字数口径

`pipeline.rs` 的 `JobResult.summary` 已改为 `visible_char_count()`：剥掉 `<style>/<script>`、HTML 注释和标签，再统计非空白字符。否则每张图约 10KB CSS 会把 `3392 字` 放大成数万字。FTS/前端 `visualText()` 是另一条独立路径，不能只修一边。

## 历史记录（P159 / P213）

> 适用：回顾旧 ` ```html ` 自由视觉块。以下内容已不是当前实现。

> 第一次成文：2026-11-20（P159），5 份现成转写稿 + 1 次重跑，发现“720px 设计宽度”错误。

## 1. 素材：用现成转写，不重新转写

```text
sample-vault/.yebian/runs/<runId>/transcribe/transcript-01.md
```

- 按 CJK 选不同长度：约 1.9k / 2.3k / 3.3k / 6.5k。
- 题材尽量分开（科技解释、新闻、经济数据、面试口语、概念对比）。
- brief 放 **`%TEMP%/visual-briefs/*.md`**，不要放 vault，否则会被当成笔记索引。
- 默认行为：brief 只写“把素材写成一篇给同事看的笔记。”
- 点状测试：brief 明确说“画一张时间线 / 排名图 / 四路线对比 / 2×2 卡片”。

## 2. 跑

```bash
NOTE_TASK="$TEMP/visual-briefs/<brief>.md" \
  node --no-warnings tools/probe-ai-note.mjs \
  "sample-vault/.yebian/runs/<runId>/transcribe/transcript-01.md" \
  "visual-<label>" "$TEMP/visual-runs/<label>"
```

- 每个 label 一个任务；结果落 `待整理`。
- 5 份约 3–5 分钟；单份 15–60 秒，长稿更久。
- probe 输出的 `visuals` 是 ` ```html ` 围栏数，不再是旧 `figure`。

## 3. 找任务和笔记

```js
const jobs = await window.__TAURI_INTERNALS__.invoke("production_list")
jobs.filter(j => j.title.startsWith("AI 成稿对照 · visual-"))
// 取 j.noteId / j.noteRelPath
```

也可以 `list_notes()` 按标题找。注意：同一来源重跑可能复用同一个 noteId、覆盖原笔记；测试时先记下路径。

## 4. 量（CDP 9222）

1440×900 下：

- 笔记正文列宽 **575px**；任务弹窗结果列 680px（iframe `max-width:600px`）。
- 1024 模拟笔记列只有 **346px**（低于 app `minWidth:1040`，只作边界参考）。
- 每个 `iframe.yb-visual-frame` 读：
  - `data-yb-visual-height`：内容高度
  - `data-yb-visual-overflow`：`1` = 横向溢出
  - `data-yb-visual-width`：`scrollWidth/clientWidth`
  - `data-yb-visual-clipped`：高度超过 4000px 被截
- 从 `srcdoc` 里取 `<div class="yb-visual">` 到 `</div><script>` 之间的片段，检查：
  - `#hex` / `rgb(` / `hsl(` 数量（中性色应被归一；强调色可以保留）
  - `position: fixed/sticky`、`100vh`、`@import`
  - `<a` / `<img` / `<button` / `<table` / `<svg` / `<style`
- 截图：对每个 frame `scrollIntoView({block:"center"})`，浅色 + 深色各一张；1024 只截最高/最窄的块。

**红灯**：

- `overflow=1` 或 `clipped=1`
- 高度 > 1000px（不一定错，但要看是否该拆）
- SVG `viewBox` 宽 > 700 且字号 < 12（575 宽下会缩到看不清）
- 硬编码中性色（尤其 `rgb(255,255,255)`/`#fff`/浅灰背景）
- 两列卡片行里只剩一张卡（2+1 空洞）
- 明确的链接/图片/按钮（会被 sanitizer 去掉，视觉上缺一块）

## 5. 判

- “好不好看”交给独立评审读 PNG，不给自己的输出打分。
- 区分 **必须修** 和 **建议**；必须修修完要复检。
- 默认任务应该能自然出图，但不要为了配图而配图。
- 结构问题优先改 **设计系统/渲染器**，不要又往提示词里塞“3 卡/4 卡必须几列”这种特例。

## 6. 清理

1. `production_delete` 所有 `AI 成稿对照 · visual-*` 任务。
2. 删除笔记文件：`sample-vault/待整理/<标题>.md`。
3. `reindex`；用 `list_notes` 搜测试标题，确认 `testLeft=[]`。
4. 截图保留在 `shots/audit/`，测试笔记不要留。

## 7. 当前基线（2026-11-20，P159）

- 5 份转写稿：default 2,397 CJK/2 图/10 表；gdp 1,084/1 图；timeline 1,635/1 图；interview 2,697/1 图/19 表；capitalism 1,883/1 图。
- 全部 success；1440 无横向溢出/裁切；默认任务也主动出 2 图。
- 已修：提示词设计宽度 720→575；`rgb()` 近灰度归一；iframe `resize` 重算；任务弹窗 `max-width:600px`。
- 已知未修：3 卡 2+1 空洞；`rgb()` 强调色不归一（深色脊线偏亮）；1024 笔记列 346px（低于 minWidth，不是真实窗口）；打印/其他主题未验收；安装包未重打。
- 证据：`docs/experiment-log.txt` P159、`docs/measured.json` 的 `visualBlock20261120`；截图 `shots/audit/540-555`。

## 8. 2026-11-24 修复：iframe 高度被 CSP 拦掉

- **现象**：研究笔记第一个 HTML 视觉块只显示到第 2 层，iframe 高度固定 240px；没有 `data-yb-visual-height`。
- **根因**：iframe 用 `sandbox="allow-scripts"`（无同源），srcdoc 里的内联高度脚本被父页 `script-src 'self'` 继承 CSP 拦截，postMessage 从未发出。
- **修法**：改为 `sandbox="allow-same-origin"`、iframe 内 `script-src 'none'`；父页直接量 `contentDocument.documentElement.scrollHeight`，`ResizeObserver` 观察 `html/body`；主题切换直接写 iframe CSS 变量。模型片段仍然没有脚本执行权限。
- **顺带**：`.doc .prose` 增加 `overflow-wrap:anywhere`，长来源 URL 不再把 1040 窗口撑出横向滚动。
- **实测**：720/517/430 正文宽下视觉块高度 443/309、648/365、917/554，`overflow=0`；两个表 421/362px 无横向溢出；1040 `.doc` `420/475 → 430/430`。
- **边界**：浅色、1280/1040 两宽；暗色/打印未复检；iframe 宽度 362px 时低于 575 设计宽，内容可读但密度偏紧。
