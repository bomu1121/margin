---
标题: Codex 式左侧文件树交互（P345）
类型: 开发记录
创建日期: 2026-12-04
领域: 交互
tags:
- 领域/交互
- 格式/Markdown
---

# Codex 式左侧文件树交互（P345）

## 结论

左侧文件树的三个问题已经按本机 Codex `26.1120.6357.0` 对齐：

- 文件夹只有一个前置图标槽：静止是文件夹图标，hover/focus 时同一槽位换成箭头，展开旋转 90°；笔记行不再有前置文件图标，标题与父文件夹图标左对齐。
- 点击文件夹只切换展开，不再进入持久选中；展开用 300ms FLIP + 240ms 入场，收起用克隆行幽灵层做 300ms 高度/透明度收缩，连续点击会取消上一轮动画。
- 笔记 hover 时右侧元信息淡出，正文预留 62px；超长标题在收藏/更多按钮左侧截断，实测保留 7px 空隙，不再压字。

## 验证

- `npm run build`：main 794.17 kB / gzip 264.75 kB；CSS 413.26 kB / gzip 63.48 kB。
- `verify-sidebar`：25/25，新增五项树交互断言。
- `verify-shell`：43/43。
- 明暗截图：`shots/p345-tree-light.png`、`p345-folder-hover-light.png`、`p345-note-hover-light.png`、`p345-folder-hover-dark.png`、`p345-note-hover-dark.png`、`p345-collapse-ghost-dark.png`。

## P346 修正（2026-12-04）

用户随后指出三处更严重的问题，已按根因修掉：

- **操作栏常驻**：旧规则包含 `.tree-row:focus-within`，鼠标点击文件夹后焦点留在行上，按钮就一直显示。现在只在行 hover、行 `:focus-visible` 或动作按钮 `:focus-visible` 时显示；点击后把鼠标移开，按钮 opacity 回到 0。
- **文件夹异常选中**：普通点击、右键临时目标、重命名、拖拽都会写入单选中，但清理不完整。现在文件夹只有显式 Ctrl/Shift 多选才画 `is-selected` 和 `aria-selected`；普通点击先清选择再切换展开，关菜单清临时目标，拖拽结束清不可见单选中。
- **操作栏内层包框**：`.tree-actions` 自带渐变背景和左 padding，叠在行 hover 上形成“容器套容器”。现在去掉背景与 padding，容器 `50×24`，两个按钮 `24 + 2 + 24` 恰好贴合，放大图只剩行 hover 的单层底。

验证：`verify-sidebar` **30/30**，包含点击后按钮不常驻、操作栏单层几何、菜单/拖拽清理和 Ctrl 多选语义。`verify-shell` **43/43**。`npm run build` main **794.37 kB / gzip 264.82 kB**、CSS **413.35 kB / gzip 63.47 kB**。截图 `shots/p346-folder-hover-light.png`、`p346-folder-click-away-light.png`、`p346-folder-hover-dark.png`、`p346-folder-click-away-dark.png`、`p346-actions-zoom-light.png`、`p346-actions-zoom-dark.png`。

边界不变：这是 hover/focus-visible 模型，触屏没有 hover 时用键盘焦点或右键菜单；未移植 Codex 的标题横向滚动；只验 dev WebView2 100% 缩放，未重打安装包。

## P347 行态与标注细化（2026-12-04）

用户继续对照本机 Codex 指出六处细节，已按根因修掉：

- **按下不再加深**：旧 `.tree-row:active` 用 `--sb-press`（比 hover 更深），点击已选中的文件夹会闪一下深色。现在删除 `:active` 规则和 `--sb-press`，CDP 强制 `hover` + `active` 实测背景同为 `rgba(26, 28, 31, 0.055)`。
- **hover 不换箭头**：文件夹展开显示 `FolderOpen`，收起显示 `Folder`；hover 只把图标从 `ink-3` 提到 `ink-2`，不再交叉淡入 `ChevronRight`。
- **笔记名对齐文件夹名**：笔记行左内边距改为 `4px + max(0, depth - 1) * indent + 24px + 6px`，把父文件夹的图标槽也算进去。实测父文件夹名 `left=94`、笔记标题 `left=94`。
- **文件夹尾注移除**：不再渲染「空」或篇数；`row.folder.count` 仍保留在 `note-tree.ts` 数据里供移动选择器使用。`tools/ui-shots.mjs` 找空文件夹改为按 `[data-folder="02 研究/空文件夹"]` 定位。
- **标注计数重做**：从带边框/底色的胶囊改为行尾轻量标记：`4px` 金点 + `9.5px` tabular 数字，无边框、无底色，右缘距行边 7px；hover 时整组淡出让位给操作按钮。

验证：`verify-sidebar` **33/33**（新增 `tree-note-aligns-folder-name`、`tree-folder-trailing-meta-removed`、`tree-folder-hover-keeps-folder-glyph`、`tree-folder-press-keeps-tint`、`tree-anno-lightweight`）；`verify-shell` **43/43**；`npm run build` main **794.34 kB / gzip 264.77 kB**、CSS **412.43 kB / gzip 63.33 kB**。截图 `shots/p347-sidebar-light.png`、`p347-sidebar-dark.png`、`p347-folder-hover-zoom-light.png`、`p347-folder-press-zoom-light.png`、`p347-anno-zoom-light.png`、`p347-dark-rows.png`。

## P348 头部、未读与 UP 分组重做（2026-12-04）

用户截图指出四处问题，已按根因修掉：

- **库头 baseline**：`.side-total` 原来是有 `padding: 2px 5px` 的胶囊，flex `center` 只对齐盒子中心，数字看起来偏低。现在库头只保留一行「笔记库 + N 篇」，`.side-title-row` 改 `align-items: baseline`，数字去掉固定高度和内边距；实测标题与数字的文字底边同为 `71.40625`。
- **当前位置整块移除**：删除 `.side-context` 模板、`Crosshair` import、`contextSegments/contextCount` 和全部 CSS。定位文件夹只走 shell 面包屑；点击后会在树里展开并滚动到目标行，不再显示侧栏副本。
- **未读与 section header 合并**：不再有独立 pill 行 + 独立 section header。现在「全部文件」标题、篇数、右侧「未读 N」在同一行；点未读后同一行变成「未读笔记 + 数量 + 显示全部」，下面直接是 32px 树行。
- **UP 抖动与分组**：旧 UP 工具栏 `40.14px`、文件工具栏 `33px`，滚动条出现又让 `.side-scroll` 的 `clientWidth` 从 `375` 变 `365`，切换时首行整体跳 3px。现在 `.side-view-bar` 固定 34px，`.side-scroll` 加 `scrollbar-gutter: stable`；UP 顶部统一「全部 UP 主 + 组数」，组头复用树行语法（32px、单图标槽、无重复文件图标、笔记标题与 UP 名同左缘 `95/95`），组间 10px，组头吸顶；收起时显示「N 篇」+ 右向 chevron。

验证：`verify-sidebar` **39/39**（新增 `side-title-total-aligned`、`sidebar-context-removed`、`grouping-switch-no-layout-jump`、`up-groups-use-tree-rows`、`up-group-collapses`、`up-date-aligned`）；`verify-shell` **44/44**（面包屑断言改为定位树行）；`npm run build` main **794.88 kB / gzip 264.75 kB**、CSS **415.31 kB / gzip 63.90 kB**。截图 `shots/p348-final-file.png`、`p348-final-up.png`、`p348-final-up-dark.png`、`p348-up-scrolled.png`、`p348-up-collapsed.png`、`p348-unread-after.png`。

## P349 搜索视图与 UP 日期收敛（2026-12-04）

用户截图指出两处职责错位，已按根因重做：

- **视频日期收回笔记**：UP 行不再渲染日期列，删除 `formatVideoDate()`；`NoteView` 署名行显示「视频 2026-11-27」，hover 说明「视频发布日期」。列表只保留未读点、标注数和 hover 操作。
- **搜索接替视图条**：搜索激活时整条「文件 / UP 主 + 排序 + 展开 + 刷新」隐藏，由同高 34px 的「N 条结果 / 含正文」栏接替，不再出现两层工具栏。
- **结果列表重做**：按父文件夹折叠分组，组头 26px；结果行 32px、无前置图标、标题与组名同左缘；只保留标题、未读点、标注数和一个更多菜单。旧卡片里的路径、正文命中、地图插件入口全部移除。
- **搜索体感**：4 行骨架；空态显示查询词与提示；`↑`/`↓` 移动高亮、`Enter` 打开、`Esc` 清空（搜索行也支持）；查询变化重置高亮和分组折叠。

验证：`verify-sidebar` **48/48**（新增 10 项搜索与署名断言）；`verify-shell` **44/44**；`verify-scrollbars` `sidebarGap=0`；`npm run build` main **796.94 kB / gzip 265.25 kB**、CSS **415.72 kB / gzip 63.99 kB**。截图 `shots/p349-search-final.png`、`p349-search-final-dark.png`、`p349-up.png`、`p349-up-final.png`、`p349-up-byline.png`、`p349-up-light.png`、`p349-up-dark.png`。

## 诚实边界

- Codex hover 时标题横向滚动（跑马灯）暂未实现，用户已同意先不做。
- 文件夹树和 UP 分组共用树行语法；UP 分组是自行设计，Codex 没有对应结构，组头吸顶用实色而不是毛玻璃。
- 只验 dev WebView2 100% 缩放，未重打安装包，未做真实触屏与高 DPI 逐帧采样。
- 没有 Codex 官方 React 组件源码；几何与动效来自本机 `app.asar` 的打包 CSS 变量、当前安装版截图和逐帧目检。
