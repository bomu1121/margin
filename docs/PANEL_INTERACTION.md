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

## 2. 右栏（本页：问笔记/标注/出处/关联/浏览/目录/信息）

- 宽度范围 **320–560px**；默认 400px（存储键 `yebian.rail.width.v4`）。
- 左侧分界可拖动；双击复位；键盘 ←/→ 每次 16px，Home 复位（左箭头加宽，右箭头收窄）。
- 标题行「✕」或标题栏页边按钮收起；收起后正文占满，标题栏按钮保留恢复入口。
- 持久化：只有宽度写入 `yebian.rail.width.v4`；开合状态不跨笔记或重启保留，打开另一篇笔记时回到收起。
- 开合是显式偏好：用户打开后切笔记保持打开，用户收起后切笔记保持收起；不再在每次笔记加载后异步“自动打开”，也不因新笔记没有标注而自动关回。宽屏首次启动默认打开，但会等首个笔记加载完成后再展开，避免闪出空面板；≤1080px 覆盖层在新挂载时始终收起，避免一进来就盖住正文；显式打开后切笔记仍保持覆盖层。选择任一 tab、点击标注定位或快捷键开合都会写入偏好。
- ≤1080px 时右栏改为覆盖层，带 scrim；≤760px 仍保留同一覆盖层规则，不把正文再压成三列。
- P350 起，「浏览」tab 里是真实 WebView2 子视图 `note-browser`；它不是 iframe，bounds 跟随 `.browser-host`，切 tab/折叠页边时隐藏，拖宽/覆盖层/窗口恢复时重新定位。见 [`BROWSER.md`](BROWSER.md)。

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
- 拖动起点不能用 `window.screenX/screenY`：Tauri `setPosition` 移动原生窗口后，WebView2 报告的 screen 坐标会停在旧值（实测原生 x 从 380 移到 150/450，页面一直报 283），首帧会把窗口拉回旧起点。现在越过 4px 阈值时用 `outerPosition()` + `scaleFactor()` 读取原生窗口位置作为基线，再按指针 screen 位移跟手。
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
- 原生窗口拖动（P464，2026-12-10，150% 缩放 / dpr 1.5）：`pointerdown` 后 0 位移；左拖 10 logical px 后原生 x 380 → 365（−15 physical）；连续两次拖动累计 30 logical px 后 x 320（−45 physical）；最大化拖动先还原到 2667×1406 physical 原尺寸再继续移动。
- `npm run build`：main 948.76 kB / gzip 307.58 kB；CSS 492.50 kB / gzip 75.65 kB。
- `cargo test --lib`：412 passed / 0 failed / 12 ignored。

### 7.8 边界

- 未重打安装包；所有截图来自 dev WebView2 + CDP Emulation。
- 已在 150% 单显示器、dpr 1.5 下复测；125%、真实触屏、多显示器跨屏拖动仍未验收。
- 最大化拖动已在单显示器 150% 下复测；多显示器/混合 DPI 的还原位置仍需要真机复测。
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

### 7.10 同步状态面板与提示去重（2026-12-04，P353）

- 左栏同步图标现在打开 `src/components/SyncStatusPopover.vue`，不再直接跳设置。面板是 340px 宽的状态卡，定位在左栏右侧、云图标上方；`Esc`、点击外部、再次点云图标都能关闭。
- 视觉分层按 Codex 菜单密度：32px 图标头、状态 pill、tinted hero、3 列统计、服务器行、ID 复制行、深色主按钮 + 两个次按钮、Token 状态 footer。浅色/暗色都使用 `--shell-*` token，不引入新的品牌色。
- 信息层：上次同步相对时间；`sync_shadow` 已跟踪项；`sync_conflicts` 自动合并归档数；自动拉取分钟数；服务器 URL、可达性、延迟、错误/旧端口提示；本次手动同步的推送/拉取/应用/冲突/文件计数。`knownEntities / conflictRecords / running` 由后端 `sync_status` 新增返回。
- 交互：打开时立即拉一次 `sync_status + sync_health`，之后状态 5 秒、探针 20 秒刷新；`立即同步` 调 `sync_now` 并在面板里显示报告，不跳页；`重新体检` 调 `sync_health`；`同步设置` 复用 `openSyncSettings()`，进入制作台设置并定位 `云同步`。
- 安全：面板不渲染 Token、不生成密码框；只显示「已保存 / 未保存」。
- 修掉 tooltip 双层：左栏所有带 `.shell-rail-tip` 的按钮和 logo 移除原生 `title`，只保留自定义提示；`aria-label` 继续承担可访问名称。`verify-shell` 新增 `rail-tooltip-single-source`，扫描所有 rail 按钮断言 `title` 为 `null`。
- 验证：`verify-shell` **53/53**（新增同步面板打开、状态层、动作、无 Token、视口内、Esc、外部关闭）；`verify-sidebar` **48/48**；`verify-panels` **25/25**；`verify-scrollbars` 通过；`probe-codex-shell --diff` 无差异；`npm run build` main **818.04 kB / gzip 271.62 kB**、CSS **434.24 kB / gzip 67.18 kB**；`cargo test --lib` **412 passed / 0 failed / 12 ignored**；`cargo check --no-default-features` 通过（50 条既有 warning）。
- 截图：`shots/p353-sync-popover-light.png`、`shots/p353-sync-popover-dark.png`。
- 边界：这是状态面板，不是完整同步控制台；完整配置仍在制作台设置页。没有账号/扫码登录，服务端是 vault ID + token 模式。健康探针只打 `/v1/health`，不校验 token 权限；冲突归档数不代表待办数量。

### 7.11 侧栏拖拽跟手（2026-12-04，P354）

- 现象：快速拖动左栏分隔条时，1px 分隔线会跑到侧栏底色边缘前面，松手前两者才对上；Codex 没有这种“线先走、底色追”的分离感。
- 根因：`.shell-body` 为折叠/展开保留了 `grid-template-columns 0.22s` 过渡，拖拽时 `--shell-sidebar-width` 每帧都变，轨道却仍在 220ms 内追目标；分隔线用内联 `left` 即时定位，于是线领先轨道。CDP 强制该过渡时，移动 -120px 后第 2 帧线在轨道右缘左侧 **82.2px**，把现象量化了。
- 修复：`body.is-resizing-panel .shell-body { transition: none; }`。拖拽期间轨道、`.shell-sidebar-inner` 与线同帧更新，折叠/展开动画保持不变。右栏本来就有同一条规则（`panels.css`），实测左右两侧都逐帧贴合。
- 验证：合成拖拽逐帧采样 4 帧 `track/inner/gap = 286/286/0.00、298/298/0.00、310/310/0.00、322/322/0.00`；`verify-shell` 新增 `sidebar-resize-tracks-divider`，**53/53**。
- 边界：只消除布局过渡造成的延迟，不改指针采样频率；极低帧率环境下位置仍取决于当帧 pointermove 到达时间。

### 7.12 点击可见项不滚动（2026-12-04，P354）

- 现象：点击左栏已经可见的笔记，列表会把该行重新居中到约 38% 视口高度，视觉上像整屏内容换位；用户期望只切换选中态。
- 根因：`revealActiveNote()` 对每次 `activeId` 变化都调用 `ensureRowVisible(key, true)`，没有区分“用户点击可见行”和“搜索/命令面板/深链外部导航”。
- 修复：`LibrarySidebar.vue` 新增 `isRowVisible()`，按虚拟滚动的 `rowOffsets + displayRowHeight` 判断行是否已有任意部分落在视口内；只有不可见时才居中 reveal。可见行只切换选中态，外部导航保持原行为。
- 验证：点击可视行 `scrollTop` 与行 `top` 变化均为 0；外部导航到屏外行仍居中到 38%。`verify-shell` 新增 `sidebar-click-keeps-scroll`，**54/54**。
- 边界：可见性依赖固定行高常量，CSS 行高变化时必须同步；文件夹展开/收起会主动改变列表长度，不属于本规则。

### 7.13 右栏收起入口去重与页内动作按钮（2026-12-04，P355）

- 现象：右栏头部 tabs 右侧还有一个「收起」按钮，标题栏右侧已经有同一个 `Ctrl+Alt+R` 开关，收起状态下栏内按钮又不可见，属于重复入口；笔记署名行下方的「问笔记」「打开地图」仍是旧式描边胶囊，配金色/蓝色图标和蓝色 hover，和 Codex 外壳的安静动作层不一致。
- 修复：删除 `rail-top` 里的 `.rail-collapse` 及全部对应 CSS（含 `panels.css` 旧 `.rail-title .rail-collapse` 与 `shell.css` 三段规则），保留标题栏开关、`Ctrl+Alt+R`、`Esc` 和命令面板；右栏头部只留 tabs，实测 `5 buttons / 5 tabs / 0 in-rail collapse`。
- 按钮：`.note-chat-trigger`、`.plugin-action-btn`、`.plugin-command-trigger` 统一为 26px 高、7px 圆角、无边框、透明底、`--shell-ink-3` 文字与 `currentColor` 图标；hover 用 `--shell-hover` 背景 + `--shell-ink` 文字，激活用 `--shell-selected`，禁用降到 45% 不透明度；标签与动作之间的分隔线改用 `--shell-border`。浅色/暗色都走 shell token，不再出现金色图标或蓝色描边。
- 署名行的「原视频」也是同一套：22px 高、6px 圆角、无边框、`--shell-ink-2` 文字、`currentColor` 图标；hover 只加 `--shell-hover` 底，不再变蓝加下划线；播放器展开时加 `.is-open` 用 `--shell-selected`。这一条覆盖 B 站内嵌播放与非 B 站外链两种来源。
- 验证：`verify-shell` 新增 `right-rail-single-collapse`，**55/55**；`verify-panels` 新增 `note-meta-actions-are-quiet` 与 `byline-source-link-is-quiet`，**27/27**；`verify-sidebar` **48/48**；`verify-scrollbars` 通过；`probe-codex-shell --diff` 无差异；`npm run build` main **818.19 kB / gzip 271.66 kB**、CSS **433.80 kB / gzip 67.20 kB**。
- 截图：`shots/p355-rail-header.png`、`shots/p355-meta-actions.png`、`shots/p355-meta-hover.png`、`shots/p356-byline-light.png`、`shots/p356-byline-dark.png`。
- 边界：只做视觉与入口收敛，不给页内动作增加新功能；窄栏下 tabs 仍可能横向滚动，收起入口只在标题栏。

## 8. 内置浏览器与问笔记（2026-12-04，P350–P352）

- 正文里的 `http/https` 外链普通点击进右侧「浏览」tab；Ctrl/Meta/Shift 仍走系统浏览器。引用「打开来源」、非 B 站来源视频也走内置浏览器；B 站原视频仍走浮动播放器。
- 浏览是 WebView2 子视图，不是 iframe：`browser_open` 创建 `note-browser`，`browser_set_bounds` / `browser_set_visible` 跟随 rail 的折叠、拖宽和覆盖层，`browser_navigate` / `browser_reload` / `browser_go` 管理页面，`browser_url` 用于识别 HMR 后的幽灵视图，`browser_close` 销毁。原生创建失败才降级 iframe。
- 地址栏回车导航、Esc 还原、后退/前进、刷新、系统浏览器打开、关闭按钮都在 42px 工具条里；页面 URL/title 由 `browser-page` / `browser-title` 事件回写。`window.open` 被拒绝并在同一视图打开。
- 问笔记按 Codex 的 turn 结构重做：38px 轻量头、历史弹层、空态建议、`fit-content` 右侧用户气泡（16px/20px、16px 圆角、8×12 内边距、max 456px/86%）、裸文本助手（16px/22px、字距 -0.01em，标题/列表/引用/表格/代码块按 Codex Markdown token 校准）、上标引用、可展开的「已检索 N 步」活动行与「依据 N 段」来源行、hover 复制、代码块复制、运行中步骤、22px 圆角贴底 composer、全库/本篇 pill、离开底部后的「回到最新」。回答内链接进内置浏览器。附件、模型选择、分支、编辑、重新生成未做；回答仍是完整结果后逐字 reveal。
- 验证：`node --no-warnings tools/verify-panels.mjs` **25/25**；真实维基百科页在原生子视图渲染，地址栏输入第二条 URL 后回车、后退、前进均实测通过；`verify-sidebar` **48/48**、`verify-shell` **44/44**、`verify-scrollbars` 通过、`probe-codex-shell --diff` 无差异。
- 边界：WebView2 子视图不是独立浏览器进程；无标签页、下载管理、登录态隔离；iframe 降级仍受 `X-Frame-Options` / `frame-ancestors` 限制；HTML 笔记 iframe 内的链接不被 `.doc-main` 拦截；只验 dev WebView2 100% 缩放，未重打安装包。完整说明见 [`BROWSER.md`](BROWSER.md)。
