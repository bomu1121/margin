# 页边内置浏览器与问笔记（P350–P352）

> 目标：文章外链不再跳出应用，而是在笔记页右侧的同一块页边里阅读；问笔记的操作面继续沿用 Codex 的对话语法，让「读正文 / 查资料 / 问库」共用一套外壳。
> 基线：本机 Codex `26.1120.6357.0` 的右侧页边与对话表面。没有官方 React 源码，几何、颜色和层级按打包 CSS 变量与逐帧目检校准。

---

## 1. 为什么不是 iframe

第一版最容易想到的是在 `.browser-host` 里放 `<iframe>`，但新闻站、百科、博客普遍设置 `X-Frame-Options: DENY/SAMEORIGIN` 或 `frame-ancestors`，会直接白屏。P350 改用 **Tauri + WebView2 的原生子视图**：

- 子视图 label 固定为 `note-browser`，挂在主窗口 `main` 下；
- 它覆盖在 Vue 的 `.browser-host` 矩形上，工具条仍由 Vue 绘制；
- 页面是正常顶层导航，不受 iframe frame 策略限制；
- Rust 侧只接受 `http/https`，拒绝 `file:`、`javascript:` 等协议。

它仍是挂在主窗口里的 WebView2 子视图，不是第二个浏览器窗口。现在内置浏览器使用独立配置目录 `%LOCALAPPDATA%\com.yebian.notes\embedded-browser`，因此与主界面壳层的 WebView2 浏览器进程隔离：恶意网页即使把渲染进程或浏览器进程拖死，宿主界面和笔记数据仍在自己的进程里。

## 2. 代码位置

| 层 | 文件 | 职责 |
| --- | --- | --- |
| Rust 原生视图 | `src-tauri/src/browser.rs` | 创建/定位/显示隐藏/导航/刷新/前进后退/读 URL/关闭 |
| Tauri 注册 | `src-tauri/src/lib.rs` | 注册 8 个 `browser_*` command |
| Tauri feature | `src-tauri/Cargo.toml` | 打开 Tauri `unstable` feature（`add_child` 需要） |
| 前端封装 | `src/lib/api.ts` | `BrowserBounds` 与 8 个 invoke 包装 |
| 页边面板 | `src/components/BrowserPanel.vue` | 工具条、地址栏、bounds 同步、原生/iframe 状态机 |
| 视觉 | `src/styles/browser.css` | 42px 工具条、26px 地址栏、shell token |
| 笔记页 | `src/views/NoteView.vue` | 「浏览」tab、外链拦截、引用/来源分发、关闭回退 |
| 对话 | `src/components/NoteChatPanel.vue`、`src/styles/chat.css` | Codex 式问笔记表面 |
| 回归 | `tools/verify-panels.mjs` | 13 项 DOM/原生视图交互检查 |

### 2.1 八个命令

```text
browser_open(url, bounds, visible)
browser_set_bounds(bounds)
browser_set_visible(visible)
browser_navigate(url)
browser_reload()
browser_go(delta)
browser_url() -> string | null
browser_close()
```

`BrowserBounds` 为逻辑坐标 `{ x, y, width, height }`。前端只把落在 `.rail` 内、且宽高大于 160×120 的矩形交给 Rust；Rust 再把负坐标钳到 0、最小宽高钳到 1，避免折叠动画或窗口恢复时把原生视图放到屏幕外。

### 2.2 事件

- `browser-page`：页面开始/完成加载时回传当前 URL 和 loading；
- `browser-title`：文档标题变化；
- `browser-new-window`：页面请求新窗口；
- `browser-process-failed`：WebView2 报告渲染进程无响应、渲染进程退出或浏览器进程退出，携带 `kind` 与 `reason`；
- `browser-dialog-blocked`：拦截了 `alert` / `confirm` / `prompt` 弹窗（2 秒内最多提示一次）；
- `on_new_window` 返回 `Deny`，前端收到 URL 后在**同一视图**里导航，不创建第二个窗口。

## 3. 打开规则

| 入口 | 行为 |
| --- | --- |
| 正文里的普通 `<a href="https://…">` | 打开/复用右侧「浏览」tab |
| 正文链接 + Ctrl / Meta / Shift | 仍交给系统默认浏览器 |
| 引用「打开来源」 | 打开「浏览」tab |
| 来源视频是 B 站 | 保留应用内浮动播放器 |
| 来源视频不是 B 站 | 打开「浏览」tab |
| `mailto:`、`#/note/...` | 维持原行为，不进浏览器 |

「浏览」tab 只在已经有 URL 时出现；关闭后如果当前正停在该 tab，会回到「标注」。

### 3.1 登录持久化

- 旧版内置浏览器和主窗口共用 WebView2 配置目录 `%LOCALAPPDATA%\com.yebian.notes\EBWebView`。现在内置浏览器改用独立配置 `embedded-browser\EBWebView`，Cookie 不随标签关闭或应用重启清空。
- 升级后的第一次创建内置浏览器时，先以 `about:blank` 创建隔离视图，再通过 WebView2 Cookie API 从主窗口旧配置一次性导出全部 Cookie（含 HttpOnly / Secure / remember token），逐条写入隔离配置；成功后在配置目录写入 `legacy-cookies-imported` 标记，失败会在下次创建时重试。WebView2 运行时独占锁定磁盘上的 `Cookies` 文件，直接复制 SQLite 会被拒绝，所以改用官方 API 迁移。旧配置里的 localStorage / IndexedDB 会话不会迁移，依赖它们的站点可能需要重新登录一次。
- GitLab 自建实例的 `/users/sign_in` 登录页会自动勾选 `Remember me`。脚本只在登录页查找 `input[name="user[remember_me]"]`，只改复选框状态，不读取、不保存用户名或密码。
- 原因：GitLab 未勾选 `Remember me` 时只发短会话 `_gitlab_session`；即使 Cookie 还在，项目页也会返回 `302 /users/sign_in`。勾选后由 GitLab 发长期 remember token，应用重启仍可沿用。
- 2026-12-10 dev 实测：登录页复选框为 `checked=true`（hidden `0` + checkbox `1`）；用真实账号登录后，`remember_user_token`、`known_sign_in` 的到期时间为 2026-12-24。完整重启宿主后直接打开项目页，标题和项目内容正常，未跳回 `/users/sign_in`（截图 `shots/gitlab-persist-after-restart.png`）。
- 边界：实际有效期由 GitLab 的 `remember_for` 配置决定（默认通常 2 周）；应用不保存账号密码。清除 `embedded-browser\EBWebView` 目录、GitLab 服务端失效或管理员关闭 remember me 后仍需要重新登录。

## 4. 尺寸与生命周期

- **切 tab**：不销毁原生视图，只 `hide()`；切回「浏览」时重新校验 URL 并 `show()`，避免每次切换都丢页面状态。
- **折叠右栏**：原生视图必须隐藏，否则它会浮在已经收起的 rail 之上；展开后按当前 bounds 恢复。
- **拖宽右栏**：`ResizeObserver` + `requestAnimationFrame` 连续推送 bounds；拖动结束后的 1200ms 内继续跟帧，覆盖 CSS 过渡。
- **≤1080px 覆盖层**：仍然使用 rail 的实际矩形，不假设固定 400px；scrim 关闭页边时同步隐藏。
- **HMR / 原生视图被外部关闭**：切回时先调用 `browser_url()`；返回 `null` 说明视图已不存在，重置 `opened` 并重建，避免出现「tab 还在、页面是空」的幽灵状态。
- **窗口恢复/异常矩形**：bounds 不在 rail 内时直接拒绝，不把页面甩到窗口另一侧。

### 4.1 防卡死与恢复

- **弹窗隔离**：注册 WebView2 `ScriptDialogOpening`，`alert` / `confirm` / `prompt` 不调用 `Accept`，由 WebView2 立即驳回（页面继续运行，confirm 得到 false、prompt 得到 null），因此不会出现原生模态框风暴或把键盘焦点锁死；`beforeunload` 则自动 `Accept`，避免网页用离开确认拦住刷新、导航和关闭。前端显示一条不阻塞操作的拦截提示。
- **脚本堆上限**：内置浏览器独立配置目录带 `--js-flags=--max-old-space-size=768`，单个 V8 堆上限 768 MiB，普通页面不受影响，死循环分配内存的脚本会被 V8 提前终止。
- **资源保护线程**：每 500ms 通过 WebView2 `ICoreWebView2Environment8::GetProcessInfos` 读取内置浏览器配置对应环境的精确进程清单（PID + 进程类型），不靠可空或被截断的命令行猜测。单个渲染进程私有内存超过 1.5 GiB、所有内置浏览器渲染进程合计超过 4 GiB，或内置浏览器主进程超过 1 GiB 时，直接终止对应进程；主界面和系统其他 WebView2 应用不在监视范围内。只在存在内置浏览器视图时运行。
- **心跳看门狗**：每 2 秒向每个内置浏览器页面注入一句极小的 `ExecuteScript` 并等待回调；5 秒内没有回调就判定主线程卡死，由后端直接关闭该子视图并发出 `browser-process-failed`（`reason=watchdog-timeout`）。这条路径不依赖 WebView2 自身较慢且不一定触发的 `RENDER_PROCESS_UNRESPONSIVE` 检测。
- **自动恢复**：收到心跳超时、WebView2 `RENDER_PROCESS_UNRESPONSIVE` / `RENDER_PROCESS_EXITED` 或资源保护终止事件时，前端关闭已失效的原生子视图并重新创建，最多 60 秒内自动恢复 2 次；连续 30 秒稳定后清零计数。超过上限就停在恢复浮层，提供「重新加载 / 在系统浏览器打开 / 关闭标签」，不再反复重载坏页面。`BROWSER_PROCESS_EXITED` 时会关闭全部内置浏览器子视图以释放失效环境，再重建当前活动标签。事件带实例序号，旧子视图迟到的事件会被忽略，不会误杀刚重建的新页面。
- **边界**：以上资源保护和进程失败事件是 Windows WebView2 路径；其他平台仍只得到 Tauri 的 `data_directory` 能力。保护阈值按整机内存安全优先设定，极少数合法重页面（>1.5 GiB 单渲染进程或 >4 GiB 合计）会被回收并触发恢复，页面内未保存状态会丢失；无法防御显卡驱动、操作系统级故障或 WebView2 自身漏洞。`iframe` 降级路径没有这套保护。

## 5. 工具条

从左到右：

1. 后退 / 前进（原生视图未就绪时禁用）；
2. 刷新；加载中显示旋转图标；
3. 地址栏：回车导航，Esc 还原，聚焦时全选；
4. 在系统浏览器打开；
5. 关闭浏览。

地址栏显示页面真实 URL。站内导航、`window.open` 重定向和 `history.go` 后，由 `browser-page` 事件回写。

## 6. iframe 降级

只有原生视图创建失败时才显示 `<iframe>`。降级路径的边界必须写清楚：

- 带 `X-Frame-Options` / `frame-ancestors` 的站点仍可能拒绝显示；
- 没有原生视图的历史、下载、登录态隔离；
- 降级只用于「至少给用户一个能看的页面」，不是等价实现。

## 7. 问笔记的 Codex 化

### 7.1 结构

- 顶部合并进统一的 48px 页边工具栏：左侧页边 tab（14px 图标，窄宽度只留图标 + 清晰计数角标），右侧在「问笔记」tab 下显示当前模式（`本篇/全库 · RAG/BM25`，≤360px 自动隐藏）与历史、新对话按钮；不再有独立的 `.chat-head`；
- 历史弹层：本篇 / 全部、线程行、删除；点击外部或 Esc 关闭；
- 空态：标题、说明、三张带 chevron 的建议行；标题和问题跟着「全库 / 本篇」切换；
- turn 是会话单位：user + assistant 成组，turn 之间 24px，用户→助手 12px；
- 用户消息：`width: fit-content`、max 456px / 86%、15px/22px、16px 圆角、8×12 内边距、`#f3f3f3` / 暗色 `#414141` 底；hover 复制在气泡左侧外侧，不覆盖文字；
- 助手消息：无气泡裸文本，15px / 25px、字距 0；首段加浅底 + 左侧强调线作为结论；分论点用 12–14px 小标题与 20px 缩进列表，列表项间距 10px；「我的推断」独立弱提示；长回答默认折叠为结论 + 前 3 条要点 + 推断，底部提供「展开全文 / 收起」；引用 3px 竖线，代码块 13.5px，表格 13.5px，均跟随 `.chat-answer`；
- 引用：连续引用合并为一个上标 chip（`[S2][S14]` → `[2,14]`），10.5px、`--ink-2` 对比度，点击跳回笔记；未核对的引用标红；
- 元信息行：默认折叠的「已检索 N 步」与「依据 N 段」合并在回答上方同一行，展开后分别显示左侧时间线（标签 + detail，运行中显示 spinner / 当前步骤）和编号来源行（标题 / 日期或章节 / 两行引文），点击打开出处；
- 助手 hover：纯图标复制 + 时间；代码块 hover 出现「复制」；用户消息同样可复制；
- composer：16px 圆角、细边框 + 轻阴影、左下「全库 / 本篇」pill、右侧发送/停止圆形按钮；
- 表面：聊天右栏与顶部工具条用 `--shell-sidebar-bg` 极浅中性底，回答区与输入框保持白色 `--surface`；
- 只有用户仍在底部时才自动跟随；离开底部时在输入区 footer 显示「回到最新」胶囊按钮，不覆盖正文。

### 7.2 没有照搬的功能

| Codex 功能 | 当前状态 |
| --- | --- |
| 附件 / 图片上传 | 未做 |
| 模型选择 | 未做，使用设置里的问答模型 |
| 消息分支 | 未做 |
| 编辑已发送消息 | 未做 |
| 重新生成 | 未做 |
| token 级流式输出 | 未做；后端返回完整答案后前端逐字 reveal |

这些是明确的边界，不是隐藏入口。

## 8. 验证

### 8.1 自动回归

```powershell
$env:CDP_TARGET='localhost:1420'
node --no-warnings tools/verify-panels.mjs
```

`31/31`：

- 顶部统一为 48px 页边工具栏，历史 / 新对话位于右侧 `.rail-chat-tools`，不再有独立 `.chat-head`；用户气泡右对齐、16px 圆角、8×12 内边距、15px/22px、max 456px/86%（窄栏 92%）上限；
- 用户 hover 操作在气泡外侧，不覆盖正文；助手正文是 15px/25px、字距 0 的裸文本；
- turn 间距固定为用户→助手 12px、turn→turn 24px，不是统一消息列表间距；
- 活动行与来源行合并到回答上方同一 `.chat-meta-row` 并默认折叠；展开后步数与 trace 一致、来源行数与引用数一致；
- 长回答默认折叠为结论 + 前 3 条要点 + 推断，`展开全文 / 收起` 可完整展开；引用是 10.5px、`--ink-2` 的上标数字，连续引用合并为一个 chip；
- hover 才出现复制操作；代码块复制回调可用；没有假的重生成/点赞/编辑按钮；
- composer 16px 圆角、细边框与贴底、全库/本篇切换、历史打开与点击外部关闭；「回到最新」位于输入区 footer 内且不覆盖正文；
- 外链打开「浏览」tab、地址栏同步、host 在 rail 内；切走隐藏、切回恢复、关闭移除 tab。

### 8.2 真实页面补测

2026-12-04 用 `https://zh.wikipedia.org/wiki/北宋` 实测：

- 原生子视图正常渲染，带侧边栏和信息框；
- 地址栏输入 `https://zh.wikipedia.org/wiki/南宋` 后回车，URL 同步为南宋；
- `history.go(-1)` 回到北宋，`history.go(1)` 回到南宋。

截图：`shots/p350-browser-real-article.png`、`shots/p352-chat-final.png`、`shots/p352-chat-markdown.png`。

### 8.3 同一轮的其他回归

- `node --experimental-sqlite --no-warnings tools/verify-sidebar.mjs`：**48/48**
- `node --no-warnings tools/verify-shell.mjs`：**44/44**
- `node --no-warnings tools/verify-scrollbars.mjs`：通过，`sidebarGap=0`
- `node tools/probe-codex-shell.mjs --diff docs/codex-shell-baseline.json`：无差异
- `npm run build`：main **808.60 kB / gzip 268.76 kB**、CSS **425.58 kB / gzip 65.82 kB**
- `cargo check --manifest-path src-tauri/Cargo.toml --no-default-features`：通过（现有 50 条 warning）

## 9. 诚实边界

- 仍是 WebView2 子视图，不是独立 Chromium 进程；一个页面崩溃/卡顿仍可能影响宿主。
- 没有标签页、下载管理、登录态隔离、开发者工具入口、页面查找、缩放控制。
- 页面 `window.open` 会被拒绝并在同一视图打开；目标站点如果想开新窗口，体验会和系统浏览器不同。
- iframe 降级仍受 `X-Frame-Options` / `frame-ancestors` 限制，不能宣称「所有外链都能打开」。
- 正文外链拦截只覆盖 `.doc-main` 的点击；HTML 笔记 iframe 内部的链接仍由 iframe 自己处理。
- 问笔记没有附件、模型选择、分支、编辑、重新生成；回答是完整结果后逐字 reveal，不是 token streaming。
- `usage` 没有持久化，所以活动行不显示 token 数；历史里只能看到步骤与来源，不能还原当时的 token 用量。
- 引用仍以整篇笔记为出处，不保证逐字支持；引用校验只检查 ID 存在。
- 只验 dev WebView2 100% 缩放，没有重打安装包，也没有验 125%/150% 系统缩放、真实触屏、多显示器跨屏拖动。
- CDP 截图看不到原生子视图，真实页面证据必须用系统窗口截图；`shots/p350-browser-real-article.png` 是窗口截图，不是 CDP 截图。
