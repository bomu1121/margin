# Codex 式应用外壳重做（P336）

## 结论

P336 不再继续修补旧顶栏，而是把「窗口 chrome + 一级导航 + 文件侧栏 + 正文卡片 + 右侧页边 + 设置入口」当成一个完整 AppShell 重写。当前 dev WebView2 里的实现是：

- **46px 自绘标题栏**：品牌、可点击面包屑、搜索/命令、页边开关、更多菜单、最小化/最大化/关闭。
- **52px 一级导航轨**：笔记、图谱、标签、史料、制作、插件；白板、同步、设置、当前笔记库固定在底部。
- **270px 文件侧栏（240–520 可拖）**：完整文件树，不再是旧版顶部导航的附属品。
- **370px 右侧页边（320–520 可拖）**：问、标注、出处、关联、目录、信息六个工作区；默认显示文字标签，窄到 350px 以下才退成图标。
- **圆角正文卡片**：侧栏与正文之间是画布底色，正文是一张独立 surface，而不是被竖线切开的整页。
- **无边框窗口**：标题栏拖动、双击最大化/还原、最大化状态拖动先还原再跟手，全部走 Tauri 窗口 API。
- **左下角账户/笔记库菜单**：当前库名、路径、切换库、重建索引、命令面板、白板、深浅色、设置。
- **`Ctrl+K` 命令面板**：命令 + 最近笔记 + 全文搜索；`>` 只搜命令；上下键/Home/End/Enter/Esc 完整可用。

整页交互原型：[`Codex 式应用外壳交互稿（P336）`](Codex式应用外壳交互稿-P336.md)。

## 调研：到底能拿到什么

这一轮实际 clone、解包和阅读了以下来源，不是只照着截图猜。

| 来源 | 能拿到什么 | 不能拿到什么 | 本项目怎么用 |
| --- | --- | --- | --- |
| 本机 Codex `app.asar` | 打包后的 renderer CSS、真实设计变量、DOM 结构线索 | TypeScript/React 业务源码、sourcemap、组件边界 | 校准 46px 标题栏、52px 轨道、侧栏底色、卡片圆角等几何 |
| [JaminZhou/codex-ui-kit](https://github.com/JaminZhou/codex-ui-kit) | **MIT** 的 React AppShell、tokens、焦点回退、overlay 行为 | 官方实现，仍是一个独立复刻 | 作为最接近的**可合法参考实现**，校验分层与交互契约 |
| [Suk1u/codex-clone](https://github.com/Suk1u/codex-clone) | 聊天区与外壳的整体布局思路 | 许可证不明确 | 只做行为研究，不复制代码 |
| [Yrd980/codex-web-ui-clone](https://github.com/Yrd980/codex-web-ui-clone) | TopMenu、Sidebar、命令面板原型 | 许可证不明确 | 只做交互对照 |
| [MichengAI/dsh-codex-ui](https://github.com/MichengAI/dsh-codex-ui) | Apache-2.0 的侧栏拖拽与安全处理 | 不是完整官方外壳 | 参考拖拽/边界处理 |
| [codecnmc/codex-theme-inject](https://github.com/codecnmc/codex-theme-inject) | 官方界面可通过 DOM/CDP 观察和注入 | 不是源码，也没有稳定的插件 API | 证明选择器和运行时结构，但不据此做脆弱依赖 |
| [JiaYang-BUAA/Codex-Desktop-Usage-Monitor-Windows](https://github.com/JiaYang-BUAA/Codex-Desktop-Usage-Monitor-Windows) | 官方 DOM/CDP 观测的另一个证据 | 同样不是外壳源码 | 交叉验证 |
| [STEVOHCODER/codex-desktop-recreation](https://github.com/STEVOHCODER/codex-desktop-recreation) | Ghidra/REA 逆向聊天应用的流程 | 不是完整 AppShell | 了解逆向能做到哪一步 |

从 `app.asar` 里确认到的变量包括：

- `--height-toolbar: 46px`
- `--app-shell-titlebar-height`
- `--app-shell-navigation-rail-width`
- `--app-shell-left-panel-width`
- `--app-shell-trailing-sidebar-width`
- `--app-shell-main-surface-clip-radius`

**诚实结论：没有拿到官方 React 业务源码。** ASAR 里是编译后的 bundle，没有 sourcemap；能可靠拿到的是打包 CSS、设计 token 和可观测 DOM。当前实现是 Vue 自研，按这些几何和交互契约重新写，不是把官方专有 CSS 或组件整段搬过来。

## 这轮真正改了什么

### 1. 窗口 chrome

- `tauri.conf.json` 改为 `decorations: false`、`shadow: true`，`lib.rs` setup 里再显式 `set_decorations(false)`，避免 dev 配置缓存把原生标题栏带回来。
- 标题栏拖动用 `LogicalPosition + setPosition`，4px 阈值、`requestAnimationFrame` 合并移动、pointer capture。
- 最大化时拖动会先 `unmaximize()`，等两帧拿到还原后的窗口框，再按抓取点横向比例重算位置，继续跟手。
- 双击最大化/还原；拖动结束后 300ms 内抑制误双击。
- 最小化/最大化/关闭走 Tauri capability，不伪造按钮。

### 2. 一级导航与设置

- 旧的页面内顶栏导航删除，六个一级入口进入左侧轨道。
- 设置固定在左下角，不再和正文动作抢同一行。
- 当前笔记库、切换库、重建索引、白板、深浅色、命令面板进入左下角账户菜单。
- `Ctrl+1` 到 `Ctrl+6` 切一级页面，`Ctrl+,` 开设置，`Ctrl+B` 收左栏，`Ctrl+Alt+R` 收页边，`Ctrl+Alt+B` 开白板。

### 3. 文件侧栏

`src/components/LibrarySidebar.vue` 保留并补齐了真实文件操作：

- 新建笔记、新建文件夹、重命名（`F2`）、拖拽移动、复制/剪切/粘贴、创建副本、删除进 `.trash`、8 秒撤销。
- 多选（`Ctrl`/`Shift`）、方向键/Home/End、空格选中、`Delete` 删除、拖拽多选。
- 右键菜单 + 底部剩余操作条；「在资源管理器中显示」走后端。
- 跨文件夹复制保留原名，原地重复才生成「副本」；复制生成新 id，剪切保留原 id 并改写链接。
- 所有文件操作按稳定 `noteId` 在入口重新解析当前 `relPath`，避免右键菜单持着移动前的旧快照。

### 4. 右侧页边

- 48px 单行 workspace header，六个 tab：问、标注、出处、关联、目录、信息。
- tablist 支持方向键/Home/End；收起时宽度、margin、opacity、transform 一起过渡。
- 默认 370px 显示文字标签；`<=350px` 退成图标；`<=1080px` 变成覆盖层 + scrim，左文件树保持展开。
- 正文右上角保留恢复胶囊；`Esc` 可收起；分隔线可拖拽，双击复位。

## 交互契约

| 操作 | 入口 |
| --- | --- |
| 一级导航 | 左侧轨道；`Ctrl+1`–`Ctrl+6` |
| 新建笔记 | 轨道 `+`、侧栏「新建」、`Ctrl+N` |
| 搜索与命令 | 标题栏搜索、`Ctrl+K` |
| 左栏开关 | 标题栏按钮、`Ctrl+B`、轨道底部状态 |
| 右栏开关 | 标题栏页边按钮、`Ctrl+Alt+R`、页边内收起、正文恢复胶囊 |
| 设置 | 轨道左下角、账户菜单、更多菜单、`Ctrl+,` |
| 白板 | 轨道底部、账户菜单、`Ctrl+Alt+B` |
| 当前位置 | 标题栏面包屑；点击目录会在文件树中展开并定位 |
| 宽度 | 左栏拖拽 240–520px；右栏拖拽 320–520px；双击分隔线复位 |

## 验证

- `npm run build`：通过。main **798.72 kB / gzip 266.02 kB**，CSS **407.23 kB / gzip 62.44 kB**。
- `node --no-warnings tools/verify-shell.mjs`：**36/36**。
- `node --experimental-sqlite --no-warnings tools/verify-sidebar.mjs`：**20/20**。
- `node --no-warnings tools/verify-context-menu.mjs`：**PASS**。
- dev WebView2 实测：标题栏拖动位移与指针一致；最大化后拖动会先还原并继续跟手；双击最大化/还原通过。
- 视觉目检：1660 宽浅色/深色、370 右栏、270 左栏、1040 覆盖层、设置、图谱、标签、制作、插件、史料、账户菜单、命令面板。

## 诚实边界

- 只验收 dev WebView2，没有重新 `tauri build`，没有制作安装包。
- 多显示器、125%/150% DPI 缩放、macOS/Linux 窗口 chrome 未实测；最大化拖动只在单屏 100% 下验证。
- 没有做 10k/50k 笔记的侧栏重压测，也没有做真实鼠标逐帧动效和屏幕阅读器逐步朗读。
- 官方业务源码不可得；MIT `codex-ui-kit` 是独立复刻，不是官方代码。当前实现参考的是公开可用的几何/交互，不是复制专有实现。
- 右侧页边默认 370px，是按笔记批注场景做的取舍；Codex 官方的 trailing sidebar 在聊天场景里更宽，两者不是同一个产品需求。
- HTML 交互稿使用模拟数据，只演示外壳和交互，不调用 Tauri IPC，也不代表完整产品状态。
