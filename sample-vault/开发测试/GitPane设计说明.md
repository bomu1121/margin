# GitPane 设计说明

日期：2026-12-08

状态：可用，样式已对齐文溯外壳并通过无头验收；目前只在 Windows 上验收。

## 结论

GitPane 是文溯的多仓库 Git 工作台插件，独立仓库位于 `D:\Develop\gitpane`，通过文溯插件协议加载。它在文溯左侧导航栏有一个常驻入口，点击后进入 `/gitpane` 路由，插件内容直接占据右侧主工作区，不再以全屏弹窗覆盖笔记。它解决的是“为了看提交记录、暂存提交、执行拉取而打开 Cursor”的日常动作，不替代文溯自身的笔记与同步能力。

交互逻辑参考 Cursor 的源码管理面板；GitDeck 只作为 Git 操作流程的参考，没有沿用它的视觉样式。视觉不再复刻 Cursor：宿主在 iframe 加载时把文溯当前主题计算后的 CSS 变量注入，插件静态 token 只做首屏回退。

## 功能范围

- 左栏入口 + 右侧工作区：宿主左栏提供 GitPane 入口，内容在右侧主区域渲染；宿主保活 iframe，离开路由后停止刷新与时钟。
- 多仓库同窗：GitPane 内部左侧仓库栏同时挂多个项目，分别显示分支、ahead/behind 与工作区状态。
- 改动列表：按文件暂存、取消暂存、暂存全部，填写提交信息后 `Ctrl+Enter` 提交。
- 提交历史：读取全部引用（`git log --all --date-order`），显示多泳道提交图、引用标签、作者和相对时间。
- 提交详情：查看某次提交的文件列表，再点单个文件查看该提交的 diff。
- 同步：标准 `fetch` 与 `pull`（当前分支上游），以及“拉取自…”（先 fetch，再 `merge --no-edit` 指定远端分支到当前分支）。
- 窄窗口：仓库栏收成图标列，diff 与提交详情按层级变成覆盖抽屉。

## 架构

```text
文溯左侧栏 GitPane 入口
  │  router: /gitpane
  ▼
GitPaneView.vue
  │  按需加载插件清单，校验启用状态与权限
  ▼
GitPane iframe (Preact + Vite)
  │  postMessage: gitpane:rpc { id, method, params }
  ▼
文溯宿主 Vue (PluginPanelHost.vue)
  │  invoke: gitpane_rpc
  ▼
Rust gitpane.rs
  │  Command::new("git") + 参数数组，不经 shell
  ▼
系统 git.exe
```

- 插件仓库：`D:\Develop\gitpane`
- 插件入口：`plugin\plugin.json`、`plugin\main.js`
- 前端产物：`site\`（整体替换安装，不能只覆盖 `index.html`）
- 宿主入口：`src\App.vue` 的左栏按钮、`src\router.ts` 的 `/gitpane`、`src\views\GitPaneView.vue`
- 面板承载：`src\components\PluginPanelHost.vue` 的 `embedded` 模式
- 宿主接入：`D:\Develop\yebian\src-tauri\src\gitpane.rs`、`plugins.rs`、`lib.rs`、`plugin_site.rs`
- 安装目录：`%APPDATA%\com.yebian.notes\plugins\gitpane.workbench\`
- 仓库注册表：`%APPDATA%\com.yebian.notes\gitpane\repos.json`

安全边界：

- RPC 方法走白名单，只允许 status、diff、log、show、fetch、merge、commit 与暂存类操作。
- 宿主校验消息来源、iframe origin 和插件权限。
- 文件路径解析后必须落在仓库目录内，拒绝路径穿越。
- 所有 Git 命令使用参数数组，不把用户输入拼进 shell。

## 按需运行

- 插件清单不注册常驻命令；左栏入口只负责路由跳转，只有进入 `/gitpane` 才加载插件清单和 iframe。
- 面板挂载后只在用户操作时发起 RPC；每次 Git 命令执行完即退出。
- 关闭入口或切到其他路由后宿主隐藏 iframe 并停止刷新，不保留 `git` 进程、轮询或后台定时器；iframe 本身在本次应用进程内保活。
- 实测：离开 `/gitpane` 后，系统中 `git.exe` 数量为 0，命令含 `gitpane` 的 Node 进程为 0。

## 性能边界

- 最多 40 个仓库。
- 默认读取 160 条提交。
- 单次 Git 输出上限 4 MiB。
- diff 文本上限 42 万字符。
- 提交信息上限 8000 字符。
- 历史与状态都是按需读取，不做常驻增量索引。

这些上限是当前的显式边界，不是待修复的 bug。

## 文溯视觉映射

插件不再维护一套独立的深色调色板，而是跟随文溯外壳：

| 用途 | 来源 |
| --- | --- |
| 画布 / 主区 / 仓库栏 | `--shell-canvas` / `--shell-surface` / `--shell-sidebar-bg` |
| 文字 / 次级文字 | `--shell-ink` / `--shell-ink-2` / `--shell-ink-3` |
| 边框 / hover / 选中 | `--shell-border*` / `--shell-hover` / `--shell-selected` |
| 强调 / 警告 / 增删 | `--blue` / `--gold` / `--green` / `--red` |
| 界面 / 标题 / 代码字体 | `--sans`（外壳 Segoe UI Variable Text）/ Newsreader + Noto Serif SC / Bricolage Grotesque |

宿主在 `PluginPanelHost.vue` 中读取 `.shell-app` 与根元素的 `getComputedStyle`，把 `--shell-*`、语义色和字体族通过 `gitpane:theme` 的 `tokens` 字段发给 iframe；插件用 `applyTokens()` 写成内联 CSS 变量。这样文溯换主题、改外壳 token 时，插件不需要重新抄色值。

文件状态色跟随语义 token：修改 = warning，新增/未跟踪 = green，删除/冲突 = red，重命名/子模块 = blue；图谱泳道由这些 token 混合生成，不再维护独立的紫/青硬编码色板。

布局断点：

- `> 1280px`：仓库栏、历史/改动、提交详情或 diff 并排。
- `<= 1280px`：仓库栏收成 64px 图标列，diff 变成覆盖抽屉。
- `<= 980px`：提交详情也变成覆盖抽屉。

## 已验证流程

- 左侧栏 GitPane 入口可进入右侧工作区；笔记页不再显示重复的“打开 GitPane”按钮。
- 从左侧栏收起 GitPane 后返回笔记，路由和 iframe 正常卸载（插件标题栏不再放关闭按钮）。
- 应用窗口 1040×760：左栏保留，GitPane 在右侧区域自适应；内部仓库栏收成 64px 图标列。
- 1480×940：仓库栏、提交列表、提交详情三栏显示；点击提交文件能打开该提交 diff。
- 1040×760：仓库栏收成图标列；提交详情为覆盖抽屉；点击文件后 diff 为更高层抽屉；关闭 diff 回到提交详情。
- 按文件暂存、取消暂存、暂存全部。
- 提交并刷新历史。
- 提交详情与提交文件列表。
- `fetch`。
- 从 `origin/develop` fetch 后 merge 到当前分支。
- 离开 GitPane 后无 GitPane 发起的常驻进程。

## 回归结果

- `cargo test --lib --no-default-features`：431 passed，0 failed，12 ignored。
- 文溯前端 `npm run build`：通过。
- GitPane 前端 `npm run verify`：类型检查、生产构建、无头截图全部通过；当前产物为 `site/assets/index-D-N4cZKJ.css` 与 `site/assets/index-Dlu2d2AD.js`。
- 无头验收：14 个场景（8 套主题/模式 + 历史、提交详情、diff、拉取弹窗、运行时切主题、1040 窄屏）全部 `overflow=0`；界面字体为 Segoe UI Variable Text；`--gp-bg` 与 `--shell-canvas` 一致；宿主 token 注入探针通过。整个过程不打开可见窗口、不抢焦点，使用独立临时浏览器目录并在结束后删除。

## 第二轮代码走查（样式与测试基座）

- 删除插件内 8 套手抄色板（`styles.css` 原有约 150 行 `--paper/--ink/--blue...` 定义），改为单一中性兜底；真实颜色只由宿主注入。
- 修复生产环境隐性失效：`--ink`、`--surface`、`--line`、`--blue` 等变量宿主并不下发，但插件有 60 余处直接引用，`color-mix()` 会整条声明失效。现已全部改走 `--gp-*` 映射（`--gp-fg`、`--gp-surface`、`--gp-border`、`--gp-green` 等）。
- 选区高亮从蓝色 24% 改为文溯的金色 24%；滚动条改吃宿主 `--scrollbar-thumb` / `--scrollbar-thumb-hover`，并补上 `scrollbar-width: thin`。
- 次级按钮对齐设置页 `.settings-ghost-btn`：1px `--shell-border`、7px 圆角、11.5px 字号、hover 用 `--shell-hover` 填充。
- 搜索框对齐 `.settings-search`：静止态 `--shell-hover` 底、透明边框、聚焦转 `--shell-surface` + 2px `--shell-border-light` 光环。
- 弹窗阴影换成文溯用的双层 `0 18px 50px / 0 2px 6px`。
- 无头脚本改为注入文溯真实主题 CSS 并按其变量清单下发 token；新增断言：语义 token 全部有值、前景/表面与外壳一致、`styles.css` 不得再直接读宿主变量。
## 第三轮修正（切换闪烁 / 关闭入口）

- 切换仓库不再把右侧清空：`status` 与提交历史按仓库 id 缓存，切回已看过的仓库会在同一帧直接渲染缓存，同时后台刷新。
- 首次打开某个仓库时用与文件列表同几何的骨架占位（32px 行高、同样留出提交框高度），内容区高度不跳变；不再用居中转圈替换整块区域。
- 切换仓库的竞态用 `activeIdRef` 同步更新，旧仓库迟到的 `status` 只写入缓存，不会覆盖当前仓库。
- 读取失败时显示「暂时读不到仓库状态」+ 重试，而不是永久骨架。
- 移除插件标题栏右上角的关闭按钮；离开 GitPane 改用左侧栏入口切换，宿主窗口本身的关闭不受影响。
- 无头回归新增 4 个场景：切换时逐帧采样（内容区高度恒为 764px、从不空白、无居中转圈）、切回缓存仓库当帧直出、骨架态截图、历史页切换不闪“还没有提交记录”。
## 第四轮修正（重开闪动）

重开 GitPane 时原本要连续经历三次整屏替换：宿主的「正在读取 GitPane」居中文案 → 宿主「正在加载 GitPane…」纸色遮罩 → 插件首帧的「正在读取仓库…」欢迎页。现在统一成同一套骨架：

- 宿主侧 `GitPaneView.vue` 的启动态改为 274px 仓库栏 + 主区骨架，标题栏 46px、行高 32px，与插件几何一致。
- 嵌入模式下隐藏宿主的加载遮罩（iframe 自己会画骨架），也不再使用笔记纸色 `--paper` 当底色。
- 插件首帧不再是整屏欢迎页：`loadingRepos` 期间渲染 `StartupSkeleton`（左侧 4 条仓库占位 + 右侧仓库头/标签/文件行/提交框），只有确认没有任何仓库时才显示欢迎页。
- `index.html` 的启动脚本在样式表到达前就按 `mode` 给 `html` 上底色（`#0d0d0d` / `#f3f3f3`），避免 iframe 重建时先闪一帧浏览器白底。

无头回归新增 `startup-first-paint`：在 220ms 模拟延迟下逐帧采样，断言欢迎页从不出现、仓库栏首帧就在、栏宽恒为 274px、最终落到仓库视图。
## 诚实边界

- 不支持 push、rebase、cherry-pick、冲突编辑器、子模块递归。
- merge 冲突不会自动解决；命令失败时原样显示 Git 输出，由用户在外部处理。
- 依赖系统 `PATH` 中的 `git`。
- 目前只在 Windows 上验收。
- 四套主题 × 明暗已通过无头截图；没有做独立的自定义主题编辑器。
- 中文衬线标题新增 Noto Serif SC 400（约 1.5MB），只在首次渲染中文衬线内容时本地加载；如果更在意包体可以移除，但中文标题会回落到宋体。
- 插件不再保存主题色板副本；只在 `styles.css` 里留一套中性浅/深兜底。无头测试直接读文溯的 `shell.css` / `themes.css`，因此主题漂移会立刻暴露。
- 窄栏图标模式隐藏删除按钮，暂时没有右键菜单或悬停删除入口。
- 不做提交签名、hooks 管理、分支重命名或远端管理。

## 后续可做

- 窄栏仓库删除入口（右键菜单或悬停操作）。
- 提交详情里的“复制哈希”反馈与键盘可达性补强。
- 让插件站点直接复用宿主字体资源，去掉重复的字体文件。
- 更细的冲突状态展示与外部合并工具跳转。

本说明保存在笔记库 `开发测试/`，不提交到代码仓库。

## 第五轮修正（重开闪动的最后一帧）

上一轮把三处加载态都改成了骨架，但重开时仍会闪过一行文字。逐帧采样后确认：骨架本身没问题，问题在「骨架 → iframe」的交接——iframe 重新创建时先是一帧空/白底，旧插件产物还会在状态栏显示「正在读取…」。

现在把交接收敛成一次不可见的替换：

- 宿主新增 `GitPaneBoot.vue`，冷启动和重开共用同一套骨架：46px 标题栏、38px 仓库栏头、68px 仓库头、34px 标签栏、32px 文件行、28px 状态栏，尺寸与插件首帧一致。
- `PluginPanelHost` 把这套骨架作为 `overlay` 盖在 iframe 上，直到插件通过 `gitpane:painted` 报告「React 已经画出第一帧」才移除。旧插件没有这条消息时，用 iframe 的 `load` + 两帧 rAF 兜底；2.5 秒仍未画出也会自动揭开，不会卡死。
- 插件入口改成「先拿宿主 token，再 render」：嵌入模式下最多等 150ms，收到 `gitpane:theme` 立即启动，避免第一帧用兜底色板再跳成主题色。
- 插件启动骨架的状态栏不再写「正在读取…」，改用与终态同高的占位条；屏幕阅读器仍能读到 `aria-live` 文案。
- 解析后的本地站点 URL 按「插件 + 面板 + 主题 + 模式」缓存在宿主模块级 Map 里，重开时第一帧就能创建 iframe，不再等待异步 `plugins_site_url`。

验证方式：无头 Edge 逐帧 screencast，真实 `GitPaneView + PluginPanelHost + 安装目录里的插件产物`，在 remount 后核对每一帧。明暗两套主题下，宿主骨架与插件骨架的栏宽、行高、分栏位置一致（截图 `shots/gitpane-reopen-boot-dark.png`、`gitpane-reopen-boot-light.png`、`gitpane-reopen-handoff-dark.png`；交接前后只剩标题文字和 3–4px 的行内缩差异），从 remount 到业务数据返回之间没有空白帧、没有白底帧、没有文字加载行。插件侧 `npm run verify` 全部通过（20 个场景）。

## 第六轮修正（重开即保活）

第五轮把三处加载态都做成骨架后，重开仍会闪过加载行。继续逐帧对照后确认：问题不在骨架尺寸，而在**每次进入 `/gitpane` 都在重建 iframe 和整个 Preact 应用**。只要重建，就必然经历「骨架 → WebView2 合成 → 插件重新跑 `summary`/`status`」，任何像素级对齐都只能缩短、不能消除这段替换。

这一轮改成结构上不重建：

- `App.vue` 把 `GitPaneView` 作为 `.shell-main-frame` 的常驻层，第一次访问才挂载；离开 `/gitpane` 只 `v-show` 隐藏，不再随路由销毁。iframe 因此不销毁、不重载、不重新执行 git。
- 重新进入时宿主发 `gitpane:active`，插件保留上次的画面、滚动位置和当前仓库，静默刷新 `summary`/`status`；刷新在已有内容上原地更新，不会回到启动骨架。隐藏期间暂停 30 秒时钟。
- 插件打开 500ms 后顺序预取其他仓库的 `status`；切换仓库命中 `statusCache` 时直接出内容，不再整块换成骨架。第一次访问某个仓库时仍保留骨架，但内容区高度不变、不会空白。
- 宿主把 `message` 监听从 `onMounted` 提到 `setup` 同步注册，缓存文档的 `gitpane:ready` 不会早于监听器；骨架揭开的 120ms 定时器加了 generation 号，重载期间旧定时器不会误揭。

验证方式：新增 `tools/verify-gitpane-reopen.mjs`，无头 Edge 加载真实 dev 外壳与安装版插件产物（Tauri bridge 用固定数据 stub），临时 profile、`windowsHide`、结束即删，不弹窗、不抢焦点。`/note → /gitpane` 往返后逐帧采样 87 帧，断言：

- `.gitpane-boot` 出现 0 次；
- `.plugin-panel-iframe` 在 87 帧里全部存在；
- CDP 的 iframe target id 往返前后完全一致（`9822E2FC…`），证明确实没有重建或重载。

插件侧 `npm run verify`（typecheck + build + 20 个截图场景）通过；宿主 `npx vue-tsc -b` 与 `npm run build` 通过。插件产物已同步到 `%APPDATA%\com.yebian.notes\plugins\gitpane.workbench\site`（`index-D7q494_9.js`）。

诚实边界：保活意味着面板第一次打开后，iframe 会在本次应用进程内常驻；隐藏时没有 git 命令、没有轮询、时钟暂停，但内存不会立刻归还，彻底释放需要重启应用。这是为了「重开零闪动」做的明确取舍。冷启动后第一次打开仍走第五轮骨架。验证跑在无头 Chromium（Edge），与 WebView2 同引擎但未在用户当前运行的实例里复测。

## 第七轮修正（子容器闪动）

这一轮不改 Git 协议，只处理“操作后图示区域内的子容器仍会闪动”。逐帧探针在 1480×940、真实滚动条、60ms 模拟 git 延迟下采样，确认并修掉以下来源：

- **切换文件时的加载态整块替换**：`openFile` 现在保留上一份 patch，`DiffPane` 的标题也跟随 patch；新 diff 返回后标题、路径、正文一次原子换掉。骨架只在“当前完全没有内容”的首次打开出现。
- **骨架与正文的滚动条宽度不一致**：骨架从 14 行改成填满面板的 40 行，并使用与 `.gp-diff-code` 相同的 `overflow-x: scroll`、`overflow-y: auto`、`scrollbar-gutter: stable`。长 diff 实测两边 `clientWidth` 都是 **606px**，不会因纵向滚动条出现而横向抽动。
- **暂存 / 取消暂存 / 全部暂存 / 提交把右栏关掉**：`stageAll`、`unstageAll`、`commit` 改为先刷新 status，再按同一路径在 staged / worktree 两侧找目标并 `loadDiff(..., keepContent)`；找不到才关闭。提交后文件清空时右栏落到同宽占位，不再把列表弹回全宽。
- **标签徽标 / 状态栏文字 / 提交 hint 的宽度变化**：徽标常驻 20px（0 时透明）；状态栏数量与刷新时间固定 84px / 96px 并右对齐；提交 hint、分组计数、历史计数加 `tabular-nums`。
- **暂存请求与文件切换的竞态**：`syncOpenDiff` 读取实时 `selectedFileRef`。如果暂存 / 取消暂存的 status 在用户已经切到另一个文件后才返回，它不会再按旧闭包把右栏抢回上一个文件，也不会误关详情。
- **滚动位置串仓 / 串文件**：差异正文按 `path:staged` 重建，切换文件或暂存侧时从顶部开始；改动列表和历史页按仓库 id 重建，不把上一个仓库的滚动位置带过来。`CommitDetail` 也按 hash 重置正文滚动。
- **两个详情面板同时挂载**：从提交详情点文件时先清 `selectedCommit`，渲染层改成 `selectedFile ? DiffPane : selectedCommit ? CommitDetail : 占位`，避免两个 52% 面板横向溢出。

验证：`npm run verify` 通过（typecheck + build + 26 个场景）。新增 `operation-stability` 逐帧断言：文件切换、暂存、取消暂存、全部暂存、全部取消、提交、历史详情期间，`.gp-content` 恒 `1206×764`、`.gp-content-main` 恒 `578.9`、`.gp-detail` 恒 `627.1`、提交框恒 `137.3` 高、状态栏恒 `28`、标签宽恒 `96|95`、徽标恒 `20×16`、状态栏三项 x 恒定；切换/暂存阶段骨架 **0** 帧；提交后行数 **0** 且右栏同宽占位。`switch-repo-detail-stable` 打开 diff 后切仓库，详情列等几何逐帧不变，标题行不出现「正在切换仓库」或转圈，旧 diff 保持到目标 diff 返回后一次替换；`file-switch-stable` 在慢 diff 下切文件，旧 patch 保持、不出现骨架/空占位，也不画转圈；`commit-switch-stable` 在提交详情里切提交，哈希区/文件标题逐帧不动，加载态只有三点脉冲且没有文字/旧骨架，已看过的提交命中缓存即时出文件；`operation-race` 在暂存返回前切文件，迟到 status 不抢选择。`neutral-light-empty-detail.png` 是关闭 diff 后的占位截图。宿主 `verify-gitpane-reopen` 仍通过：87 帧（可见 85）boot 0、iframe target 不变。

诚实边界：干净状态第一次点文件仍会一次性展开右侧分栏（这是明确的“打开 diff”动作），之后用 `localStorage` 记住占位，不再横向跳。只验无头 Edge；用户正在运行的保活 iframe 需要重启应用才会加载新产物。没有在真实 WebView2 里复测 60ms 延迟与长 diff 的逐帧表现。

## 第八轮：拉取语义标准化

这一轮把「拉取自」从个人工作流命名恢复成主流 Git 客户端语义，同时保留“从任意远端分支拉取”的能力：

- **顶部动作**：恢复「获取 / 拉取」。主「拉取」执行标准 `git pull`，拉当前分支的 upstream；不再把「拉取稳定分支」当成主按钮。
- **拉取菜单**：主按钮右侧箭头打开菜单，包含标准「拉取」和「拉取自…」。菜单里显示当前 upstream，例如 `origin/feat/gitpane-shell`。
- **拉取自弹窗**：标题改为「拉取自」，列出所有远端分支；默认选中当前 upstream，也允许选其他分支；移除强制 `origin/main` 默认值和「稳定」徽标，改用中性的「上游」标记。
- **宿主 RPC**：`pull` 的 `remote` / `branch` 改为可选。无参数执行 `git pull`，设置 `GIT_MERGE_AUTOEDIT=no`，遵循仓库已有的 `pull.rebase` / `pull.ff`；有参数则先 fetch 指定远端，再 `merge --no-edit` 选中的远端分支。
- **错误与空状态**：当前分支没有 upstream 时，主拉取按钮禁用并提示使用「拉取自…」；detached HEAD 同样禁用；不再出现只有个人场景才懂的文案。

验证：`npm run verify` 通过（typecheck + build + **27** 个截图场景）。新增 `neutral-light-pull-menu` 截拉取菜单，`neutral-light-pull` 从菜单进入「拉取自…」弹窗；所有场景断言头部动作只有「获取 / 拉取」、不含「稳定」。Rust `gitpane::tests` **6/6**，新增真实临时仓库快进测试：bare remote + work clone + upstream 更新后，`pull_upstream` 返回成功且工作区文件更新。构建 `index-CkPOcyZa.js` 61.89 kB / gzip 20.47 kB，`index-BkDpW6Bx.css` 37.82 kB / gzip 7.28 kB。

诚实边界：仍不做 push / rebase / cherry-pick / 冲突编辑；标准 pull 遇到本地与远端分叉时，是否 merge 或 rebase 交给仓库的 Git 配置，未配置时 Git 会按自己的策略报错；插件产物需要完全重启文溯后加载。

## 第九轮：SCM 菜单按 VS Code 源码对齐

这一轮不再从截图猜菜单，而是直接使用 VS Code 内置 Git 扩展的菜单契约：

- **来源**：`extensions/git/package.json` 的 `contributes.menus["scm/title"]` 定义 `1_header@1..5`（拉取、推送、克隆、签出到...、抓取）、`2_main@1..8`（提交、更改、拉取，推送、分支、远程、存储、标记、工作树）和 `3_footer`（显示 GIT 输出）。中文文案来自 `vscode-loc` 的官方简体中文语言包，例如 `command.checkout = 签出到...`、`submenu.pullpush = 拉取，推送`。
- **实现**：`src/lib/gitMenu.ts` 以数据描述这份菜单，命令 id 保留上游 `git.*`；`ContextMenu.tsx` 负责分组分隔线、120ms 延迟展开子菜单、靠近窗口右缘时向左翻转、方向键和 Escape；`GitDialogs.tsx` 提供通用的文本输入、列表选择、确认和输出对话框。
- **真实能力**：宿主新增 `gitAction` 白名单（push、sync、checkout、merge、rebase、branch、tag、stash、remote、worktree、clone、discardAll、undoCommit、rebaseAbort 等），`commit` 支持 all/amend/noVerify/signoff，`fetch` 支持 prune/all，`pull` 支持 rebase；`run_git` 记录最近 200 条命令，供「显示 GIT 输出」查看。所有参数都按白名单校验，拒绝 `-` 开头的引用，避免把用户输入当 git 选项。
- **状态驱动禁用**：无 upstream 时拉取禁用，无暂存时「提交已暂存文件」禁用，非 rebase 时「中止变基」禁用；「在新窗口中打开工作树」在文溯中没有对应模型，明确禁用而不是假装可用。

验证：`npm run verify` 通过（typecheck + build + **29** 个截图场景）；`neutral-light-more-menu` 逐项断言 14 个主菜单标签，`neutral-light-more-pullpush` 断言 12 个子菜单标签与顺序。Rust `gitpane::tests` **7/7**，新增真实临时仓库测试：储藏、恢复、创建分支，以及选项注入拒绝。构建 `index-CNSlVriw.js` 86.14 kB / gzip 26.66 kB，`index-LY-VEdRA.css` 39.45 kB / gzip 7.59 kB，插件版本 **0.1.3**。

诚实边界：不做 cherry-pick、冲突编辑器、子模块递归和交互式 rebase；克隆、工作树、储藏、标记等命令直接执行真实 git，失败时原样回显 Git 输出；无头测试使用 Edge，与 WebView2 同引擎但未在用户当前运行的实例里逐项复测；保活 iframe 需要完全重启文溯才能加载新产物。