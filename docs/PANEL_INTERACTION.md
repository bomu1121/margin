# 侧栏宽度 / 收起 / 原生滚动条（2026-11-09，滚动条 2026-12-03 改原生）

> 目标：让左右栏像桌面应用一样可调、可收；滚动条保持 Codex 的常显细条，而不是隐藏后浮出。
> 2026-12-03 修订：自绘浮层滚动条退役，统一为原生 `scrollbar-width: thin` + 浅色 `scrollbar-color`。
> 入口：标题栏左侧按钮 / 左侧图标轨道底部（左栏）；标题栏页边按钮、笔记右栏标题的收起按钮或右边缘恢复胶囊（右栏）。

---

## 1. 左栏（笔记库）

- 宽度范围 **240–520px**；默认 274px（对齐 Codex `--codex-ui-app-sidebar-width: 17.125rem`；≤760px 上限 300px）。
- 鼠标移到左右分界，出现 1px 高亮线；拖动调整；双击复位；键盘 ←/→ 每次 16px，Home 复位。
- 顶栏「页边笔记」旁新增开关，一键收起/展开；收起后主区占满，开关仍在顶栏。
- 收起时 grid 轨道收窄，内容 140ms 渐隐 / 220ms 左移，动画结束后再 `visibility:hidden`；展开立即恢复，不再瞬切。
- 持久化：`yebian.shell.sidebar.width`、`yebian.shell.sidebar.collapsed`。
- 与 LibrarySidebar 的文件夹折叠状态分开存：`yebian.sidebar.collapsed` 仍归 LibrarySidebar；旧版本误写成 `"0"/"1"` 时启动修复成 `[]`。

## 2. 右栏（本页：事实/标注/关联/信息）

- 宽度范围 **320–560px**；默认 400px（存储键 `yebian.rail.width.v4`）。
- 左侧分界可拖动；双击复位；键盘 ←/→ 每次 16px，Home 复位（左箭头加宽，右箭头收窄）。
- 标题行「✕」或标题栏页边按钮收起；收起后正文占满，标题栏按钮保留恢复入口。
- 持久化：`yebian.rail.width.v4`、`yebian.rail.collapsed.v2`。
- ≤1080px 时右栏改为覆盖层，带 scrim；≤760px 仍保留同一覆盖层规则，不把正文再压成三列。

## 3. 原生滚动条（2026-12-03，P339；P341 颜色校准）

- 统一为 Codex 的原生细滚动条：`scrollbar-width: thin`，`scrollbar-color` 使用浅色 thumb + 透明轨道；常显，不再 hover 才出现。
- 浅色 thumb 为 `rgba(13, 13, 13, .12)`，深色为 `rgba(255, 255, 255, .12)`；WebKit 回退为 10px、3px 透明边、999px 圆角。
- WebView2 的 hover 由 Chromium 原生 overlay 处理，实测会加深到 `rgb(90,90,90)`；`.26` 的 hover token 只在 WebKit 回退路径生效，不能靠 `::-webkit-scrollbar-thumb:hover` 覆盖已声明 `scrollbar-color` 的 Chromium。
- P341 用当前安装的 Codex `26.1120.6357.0` 截图取样：聊天/侧栏静止 thumb 是 `rgb(228,228,229)`（约 10.6% 黑），对应 Codex `.scrollbar-on-hover` 的 12% 档；它的全局 `--alpha-30`（30%）不是实际看到的聊天条颜色。我们渲染实测 `226`，差 2 个灰阶。
- 自绘 `.yb-scrollbar`、隐藏原生的 `.yb-scroll` 和 `src/lib/overlayScrollbars.ts` 已删除；笔记树、正文、右栏、事实/史料/标签/弹窗/任务日志都走同一原生条。
- 文件树右侧取消侧栏的 8px 内边距（`margin-right:-8px`），滚动容器右缘贴到侧栏分隔线，可见 thumb 与分隔线约 3px，和正文滚动条一致；左侧仍是 -5px，保持表头对齐。
- 横向 tab 条仍由各自组件 `scrollbar-width: none` 隐藏，不强行显示。
- 原生条占 10px，因此可滚动容器 `offsetWidth - clientWidth` 约为 10px；这是常显滚动条的正常布局，不再用 overlay 盖住内容。

## 4. 代码位置

- `src/styles/shell.css`：全局浅色原生滚动条、`scrollbar-width/color`、WebKit 回退。
- `src/styles/sidebar.css`：文件树滚动区沿用 `--scrollbar-thumb`。
- `src/styles/panels.css`：左右栏宽度变量、拖拽手柄、收起边缘；不再包含浮层 thumb。
- `src/App.vue`：左栏宽度/收起、顶栏开关、拖拽与键盘、持久化。
- `src/views/NoteView.vue`：右栏宽度/收起、边缘展开条、拖拽与键盘、持久化。

## 5. 实测（2026-12-03）

- `node tools/verify-scrollbars.mjs` 通过：笔记树 `412/402`、正文 `1192/1182`（offset/client，均含 10px 原生条）；`scrollbar-width=thin`，浅色 `rgba(13,13,13,0.12)`、深色 `rgba(255,255,255,0.12)`，脚本断言 alpha 在 0.10–0.14，自定义 `.yb-scrollbar` 数量为 0；`sidebarGap=0`，树滚动容器右缘与侧栏边界齐平；事实库 `.facts-page`、标签台 `.tag-board/.tag-main`、史料库 `.sources-page` 抽查也都是同一细条。
- `node tools/verify-shell.mjs` **43/43**，含 1040px 覆盖层与正文可读宽度；`verify-sidebar` **20/20**。
- `npm run build`：main **792.48 kB / gzip 263.91 kB**、CSS **413.56 kB / gzip 63.43 kB**。
- 浅色与深色截图：`shots/p341-scrollbar-light.png`（thumb 实测 `226`）、`shots/p341-scrollbar-dark.png`（`52` on `24`）；P339 的 22% 旧稿保留为 `shots/p339-scrollbar-*.png`。
- 旧浮层滚动条的 90ms 延迟、900ms 自动淡出、`yb-scroll-rescan` 和 graph overlay 抑制逻辑全部退役。

## 6. 诚实边界

- 只做了鼠标/触控板 + 键盘；没有在真实触屏上验收拖拽，`touch-action:none` 的触屏体验未验证。
- 原生细条依赖 Chromium 的 `scrollbar-color` / `scrollbar-width`；系统强制显示经典滚动条时会退回系统外观，不再由应用自绘。
- 横向 tab 条继续隐藏；主滚动区不再用 overlay，原生横向条也不做额外美化。
- 原生条可见宽度由 Chromium 的 `thin` 决定（当前为 10px），不同 WebView2 版本可能有 1px 级差异。
- 没有做多窗口/多 WebView 的宽度同步；localStorage 只在本机当前 WebView 生效。
- 1040 只验了笔记页；事实/史料/队列 1040 在上一轮 UI 整改中验过，但左右栏新宽度组合没有逐页重拍。

---

## 7. Codex 式应用外壳（2026-12-03，P335）

### 7.1 几何

| 区域 | 取值 |
| --- | --- |
| 标题栏 | 46px；侧栏开关、品牌、可点击面包屑、搜索、页边、更多 |
| 主导航轨道 | 52px 宽、36px 控件、8px 间距；笔记、图谱、标签、史料、制作、插件；底部白板/同步/设置/当前库 |
| 文件侧栏 | 240–520px；默认 274px；≤760px 改为抽屉 |
| 正文 | 平面内容面，与侧栏共用一条 1px 分隔线，不再做悬浮圆角卡片 |
| 右侧页边 | 320–560px、默认 400px；grid 轨道收放，≤1080px 改为覆盖层 |

### 7.2 导航与快捷键

| 键 | 行为 |
| --- | --- |
| `Ctrl+1` … `Ctrl+6` | 笔记 / 图谱 / 标签 / 史料 / 制作 / 插件 |
| `Ctrl+N` | 新建笔记（由侧栏接管；App 全局监听尊重 `defaultPrevented`，不会重复创建） |
| `Ctrl+Shift+N` | 新建文件夹 |
| `Ctrl+K` | 打开/关闭命令面板；支持命令、最近笔记和全文搜索，输入 `>` 只搜命令 |
| `Ctrl+B` | 收起/展开文件侧栏 |
| `Ctrl+Alt+R` | 收起/展开当前笔记的右侧页边 |
| `Ctrl+,` | 设置 |
| `Ctrl+Alt+B` | 打开白板 |

标题栏面包屑只显示目录层级和当前文件名；点击目录会展开左栏并在虚拟树中定位该目录。空 `#/note` 会回到最后阅读的笔记；从图谱、标签、设置返回时会恢复同一篇笔记和完整面包屑。

### 7.3 窗口与命令面板

- 窗口无边框，最小化/最大化/关闭由标题栏右侧自绘按钮承担；`tauri.conf.json` 与运行时都关闭原生 decoration。
- 标题栏拖动不使用 `data-tauri-drag-region` 或 `-webkit-app-region`：WebView2 下这两者会吞指针事件。实现用 pointer capture + 4px 阈值 + `requestAnimationFrame` 合并位置更新，再调用 `setPosition(LogicalPosition)`。
- 最大化状态下首次拖动：先 `unmaximize`，等两帧让 WebView2 报告还原后的窗口框，再按抓取点的横向比例重算位置；随后继续跟手。双击标题栏仍切换最大化/还原，拖动结束后 300ms 内抑制误触双击。
- 命令面板默认聚焦输入框；`↑/↓`、`Tab`、`Home/End` 选择，`Enter` 执行，`Esc` 关闭并恢复原焦点。行高亮由 `pointermove` 触发，而不是 `mouseenter`，避免结果重排时静止鼠标抢占键盘选中项。

### 7.4 右栏动效

- `.note-layout` 保持 grid：宽屏是 `minmax(0, 1fr) var(--rail-width)`，收起后第二轨变 `0px`。
- 收起时 grid track、`opacity`、`transform` 同时过渡（280ms）；隐藏延迟到动画结束，不做 `display:none` 瞬切。
- 收起后正文单独占满内容面，标题栏页边按钮保留恢复入口。
- 右侧页边状态通过 `yb-rail-state` 广播给外壳，标题栏按钮的 `is-active` 与实际页边一致。

### 7.5 窄屏策略

- ≤760px 文件侧栏变成从轨道右侧滑出的抽屉，带 scrim；52px 图标轨道保留。
- ≤1080px 打开右侧页边时改为覆盖层，左文件树不再被强制收起；scrim 点击或 Esc 关闭。
- 1040×760 实测：右栏 400px、正文 `.doc-scroll` 仍保持 713px 可读宽度，左文件树保持展开。

### 7.6 文件操作回归

移动后立即右键操作时，菜单可能持着移动前的旧路径。`LibrarySidebar` 现在在 `normalizeTargets()` 中按稳定 `noteId` 重新解析当前 `relPath`，改名、移动、复制、剪切、删除都拿最新路径，不再出现“文件明明在、却报找不到条目”。

长菜单在视口上方空间不足时，先向上翻转再做双向 clamp；`verify-context-menu.mjs` 实测菜单 `top=235 / bottom=644`，未越出 1202px 高视口。

### 7.7 验证

- `node --no-warnings tools/verify-shell.mjs`：43/43（含空 `#/note` 返回同一篇、面包屑恢复、窄屏覆盖层、`manual-sidebar-toggle-wins`、命令面板回车执行与结果重排后的键盘高亮，以及折叠渐隐、16px 分隔条热区、tooltip 收展稳定性和旧新建入口移除）。
- `node --experimental-sqlite --no-warnings tools/verify-sidebar.mjs`：20/20。
- `node --no-warnings tools/verify-context-menu.mjs`：PASS。
- 原生窗口实测：最大化后拖动标题栏，窗口还原并继续移动；合成事件位移 40/30px，窗口实际位移 40/30px；双击最大化/还原通过。
- `npm run build`：main 798.36 kB / gzip 265.89 kB；CSS 416.46 kB / gzip 63.80 kB。
- `cargo test --lib`：412 passed / 0 failed / 12 ignored。

### 7.8 边界

- 未重打安装包；所有截图来自 dev WebView2 + CDP Emulation。
- 未在 125%/150% 系统缩放、真实触屏、多显示器跨屏拖动下验收。
- 最大化拖动只在单显示器、100% 缩放下实测；多显示器/高 DPI 的还原位置仍需要真机复测。
- Codex 的 React 组件源码不可直接还原；只从 `app.asar` 读取真实 CSS 变量，按几何与视觉语言重写，不复制其专有业务代码。
- 窄屏策略是“文件树保持 + 右侧页边覆盖”，不是移动端全屏导航；两侧同时存在时由用户主动关闭或切换。
- HTML 交互稿是模拟数据，不调用 Tauri IPC。

### 7.9 交互收尾（2026-12-03，P338）

- 文件侧栏收起不再瞬切：grid 轨道收窄的同时，内容在 140ms 内渐隐、220ms 内左移 12px；`visibility` 延迟到轨道归零后再隐藏，展开时立即恢复可聚焦状态。`verify-shell` 在 70ms 采样到中间态 `opacity=0.38`，确认不是首帧消失。
- 右栏收起的根因不在新外壳，而在 P278 遗留的 `.note-layout.rail-collapsed .rail { width: 0; display: none }` 与 `.rail-top/.rail-body { display: none }`：grid 轨道在动，内容却被首帧裁掉。现在这些规则被外壳覆盖，右栏宽度跟随轨道（80ms 采样 68px），透明度同步降到 0.24 再隐藏。- 左右分隔条热区统一为 16px，1px 高亮线严格落在边界中心；只在 hover / 拖动 / 键盘聚焦时出现。拖动期间 `body.is-resizing-panel` 同时锁定列宽光标和文本选择；双击或 `Home` 复位。
- 菜单的键盘焦点从浏览器蓝框改为与 hover 一致的填充；右键菜单正文 12.5px、行高 32px，和外壳菜单同密度。去掉了“更多”菜单底部的操作说明和被当成快捷键的 `FTS`。
- 文件树移除了重复的空目录占位行：空文件夹只在行尾显示一个“空”，不再同时出现“空文件夹”子行。
- 轨道悬浮提示延迟 320ms 出现，键盘聚焦时立即可见；关闭窗口按钮 hover 使用 Windows 红 `#c42b1c`。
- 轨道 tooltip 改为等效实色背景并用 `translate3d` + `will-change` 独立合成层；侧栏收/展时不再透出底下正在淡出的文件树文字。`verify-shell` 新增 `rail-tooltip-opaque` 与 `rail-tooltip-stable-during-sidebar-toggle`，**43/43**。
- 移除左侧轨道 `+` 与文件侧栏头部「+ 新建」：两者都只创建空白笔记，与制作/AI 成稿业务不符。新建仍可从 `Ctrl+N`、`Ctrl+Shift+N`、侧栏「…」菜单、文件夹行内按钮和右键菜单进入；`verify-shell` 断言旧按钮数量为 0。
- 树、页边正文和正文滚动区使用 Codex 式原生细滚动条：常显、浅色 thumb、透明轨道。
- 页边窄于 350px 时隐藏标签、恢复 13px 图标；修掉了此前“标签和图标同时隐藏”导致的空白 tab 按钮。
- `verify-sidebar` 在切回真实笔记库后显式 `reindex` 并等待 600ms；此前切回时索引器可能保留夹具扫描结果，让真实库只剩 3 篇测试笔记。
- 边界：没有对官方 Codex 做真实动效采样，时长/曲线来自公开 CSS 变量与逐帧目检；320px 页边只验证了图标态，未做真实触屏。
