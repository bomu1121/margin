# Codex 式应用外壳视觉校准（P337）

## 结论

P336 把旧顶栏拆成了「标题栏 + 导航轨 + 文件侧栏 + 右侧页边」，方向是对的，但视觉上仍像在旧壳上贴了一层新皮肤：正文是悬浮圆角卡片、侧栏与正文之间有 8px 画布缝、Shell 仍在用 Sora、右栏默认 370px 且只有存在标注时才自动展开。P337 不再改结构，而是按 Codex 的公开几何做一次“拆皮重贴”：

- 46px 标题栏、52px 导航轨、274px 文件侧栏。
- 平面面板：侧栏与正文共用一条 1px 分隔线，去掉悬浮卡片、外投影和画布缝。
- Shell 字体切到 Segoe UI 系统栈，正文继续用阅读字体。
- 文件树 32px 行、13px 字号、10px 圆角、5.5% hover、8% selected。
- 右侧页边 48px 单行头部、28px pill tab、400px 默认宽、320–560px 可拖、220ms 收放。
- 宽屏默认展开右栏；没有标注时默认落在“目录”，不再打开一个空标注盘。
- 文件操作、右键菜单、多选、拖拽、撤销全部保留。

## 这次实际拿到了什么

| 来源 | 实际拿到 | 没拿到 |
| --- | --- | --- |
| 本机 Codex `app.asar` | 打包后的 renderer CSS、`--height-toolbar: 46px`、`--app-shell-*` 几何变量、侧栏底色/边界/圆角 | React/TypeScript 业务源码、sourcemap、组件边界 |
| [JaminZhou/codex-ui-kit](https://github.com/JaminZhou/codex-ui-kit) | **MIT** 的完整 AppShell、Sidebar、WorkspacePanel、tokens.css，和官方几何高度一致 | 官方实现；它仍是独立复刻 |
| [Suk1u/codex-clone](https://github.com/Suk1u/codex-clone) | 聊天区与外壳整体布局 | 许可证不明确，只做行为研究 |
| [Yrd980/codex-web-ui-clone](https://github.com/Yrd980/codex-web-ui-clone) | TopMenu / Sidebar / 命令面板原型 | 许可证不明确，只做交互对照 |
| [MichengAI/dsh-codex-ui](https://github.com/MichengAI/dsh-codex-ui) | Apache-2.0 的侧栏拖拽与边界安全处理 | 不是完整外壳 |
| [codecnmc/codex-theme-inject](https://github.com/codecnmc/codex-theme-inject) | 官方 DOM 选择器/CDP 注入证据 | 不是源码，也没有稳定插件 API |
| [JiaYang-BUAA/Codex-Desktop-Usage-Monitor-Windows](https://github.com/JiaYang-BUAA/Codex-Desktop-Usage-Monitor-Windows) | 官方 DOM/CDP 观测的交叉证据 | 同样不是外壳源码 |

**诚实边界：没有拿到官方 React 业务源码。** `app.asar` 里是编译后的 bundle，没有 sourcemap；能可靠复用的是打包 CSS 的设计 token、几何和可观测 DOM。P337 的 Vue 实现按这些公开量重写，不复制官方专有组件，也不把 `codex-ui-kit` 的 React 代码直接搬进项目。

## 对齐到哪些具体数

| 部位 | P337 采用值 | 依据 |
| --- | --- | --- |
| 窗口 chrome | 46px | Codex `--height-toolbar: 46px` / `--app-shell-titlebar-height` |
| 导航轨 | 52px；item 36px；icon 20px；gap 8px | `--app-shell-navigation-rail-width` |
| 文件侧栏 | 274px 默认，240–520px 可拖 | `--codex-ui-app-sidebar-width: 17.125rem` |
| 文件行 | 32px；13px；10px 圆角 | Codex item 30px / 13px / 12.5px 的本地化取值 |
| 分区头 | 24–25px；12–14px medium | Codex section header 25px |
| 侧栏底部 | 28px 同步状态，不再重复库名 | Codex sidebar footer 45px 的精简版 |
| 右栏头部 | 48px 单行；28px pill tab | Codex WorkspacePanel header |
| 右栏宽度 | 400px 默认，320–560px 可拖 | Codex trailing panel 默认更宽；这里按标注阅读场景收窄 |
| 收放 | 220ms `cubic-bezier(.22,1,.36,1)` + 110–130ms 淡出 | Codex `--codex-ui-transition` 的 150ms 体系 |
| 边界 | `rgb(26 28 31 / 8.5%)`；浅边界 5% | Codex `color-mix(text 8%, transparent)` |

## 改了哪些文件

- `src/styles/shell.css`：平面面板、Shell 字体栈、精确几何、右栏 48px 头部和 220ms 收放；末尾新增 Codex fidelity pass，覆盖旧的分层样式。
- `src/components/LibrarySidebar.vue`：底部从重复的「库名 + 状态」改成单一的「已同步 / 正在整理索引 + 篇数」，删掉不再使用的 `vaultName` computed。
- `src/views/NoteView.vue`：右栏默认 400px、最大 560px、双击/Home 复位 400；宽屏默认展开；无标注时默认目录；首个 tab 文案改为“问笔记”。
- `src/App.vue`：侧栏默认/复位 274；笔记导航改用 `NotebookText`，避免和品牌书标重复；新建按钮改用 Lucide `Plus`。
- `tools/verify-shell.mjs`：默认宽度改为 274/400；动效检查从硬编码 0.28s 改成“存在 transform 过渡”；头部检查改为读取当前选中 tab。

## 交互与文件操作

这轮没有删任何文件操作，回归脚本覆盖：

- 新建笔记 / 文件夹、重命名 `F2`、拖拽移动、复制 / 剪切 / 粘贴、创建副本、删除进 `.trash`、8 秒撤销。
- `Ctrl` / `Shift` 多选、方向键 / Home / End、空格选中、`Delete`、拖拽多选。
- 右键菜单 11 项：打开、重命名、收藏、创建副本、复制、剪切、粘贴、移动到、复制路径、在资源管理器中显示、删除。
- 跨文件夹复制保留原名；原地或同名冲突才生成「副本」；复制生成新 id，剪切保留 id 并改写链接。
- `Ctrl+K` 命令面板、`Ctrl+B` 左栏、`Ctrl+Alt+R` 页边、`Ctrl+,` 设置、`Ctrl+N` 新建、`Ctrl+Alt+B` 白板。

## 验证

- `npm run build`：通过；main **798.86 kB / gzip 266.01 kB**，CSS **411.46 kB / gzip 63.08 kB**。
- `node --no-warnings tools/verify-shell.mjs`：**36/36**。
- `node --experimental-sqlite --no-warnings tools/verify-sidebar.mjs`：**20/20**。
- `node --no-warnings tools/verify-context-menu.mjs`：通过，11 项菜单在视口内翻转。
- 目检：1680 宽平面外壳、1040 宽右栏覆盖层、命令面板、右键菜单、深色、目录/标注 tab。

## 仍然做不到 / 还没做

- 没有官方 React 源码，无法逐组件 1:1 复刻；当前是 Vue 自研的“同几何、同气质”实现。
- `app.asar` 只有编译产物，官方升级后变量和 DOM 可能变化，不把选择器当稳定 API。
- 未重打安装包，只验 dev WebView2；1040px 是 CDP Emulation，不是系统 125%/150% 缩放或真实触屏。
- 暂不支持从 Windows 资源管理器直接拖文件进侧栏、永久删除、手动排序、文件夹颜色；剪贴板是应用内存态。
- 多窗口同步、跨屏拖拽、10k/50k 条目重压测未做。

P336 的整页交互稿仍然有效，保留为交互参考：[`Codex 式应用外壳交互稿（P336）`](Codex式应用外壳交互稿-P336.md)。P337 只校正视觉几何与默认状态，不改文件操作契约。