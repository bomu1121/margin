# 文溯（Wensu）

文溯是一个**本地桌面笔记工作区**：中间读正文，右侧看一跳关系与标注；内置制作台可以从 B站链接、本地音视频或文稿直接生成可标注的笔记，不再跳转外部平台。标注锚点丢了会**明确显示「锚点失效」**，不会静默消失。

> 2026-12-04 起显示名改为「文溯」。包名、数据库路径、`localStorage` 的 `yebian.*`、笔记库内 `.yebian/` 和同步协议仍是 `yebian`，避免旧数据失联；下面的历史验收条目保留当时名称和路径。

**制作在文溯进程内完成**：Rust 任务引擎负责来源、转写、AI 加工和入库；ScribeFlow 只保留为旧 Artifact/outbox 协议的参考实现，不再是产品入口。

技术栈：**Tauri 2 + Vue 3 + TypeScript + Rust + SQLite(FTS5)**。Windows 安装包 18.19 MiB（P255 含 MCP 客户端），冷启动到首篇笔记渲染中位 0.68s。

> 这是 `D:\Develop\scribe-notes-lab` 里 09 笔记页原型的桌面化版本。标签台（08）、局部关系图和全库力场（07）都进来了，并带 BFS 找路径；06 那种按主题串讲的链式叙事还没移植，见「没做完的」。

---

## 1. 现在能做什么

| 能力 | 状态 | 说明 |
| --- | --- | --- |
| 读 ScribeFlow 的 Markdown | 已实现 | 解析中文 front matter；索引不改写文件，只有侧栏里的显式操作才会写 |
| 笔记页 | 已实现 | 标题 / 导语 / 速览 / 分节正文 / 速查表；本地衬线字体 |
| 笔记右栏重制 | 已实现（P359 / P361 / P371） | B 站来源笔记在「信息 → 来源」新增「重新生成」：默认沿用这篇笔记上次的引擎，也可在右栏切「AI 成稿 / 技术笔记」；科技文章切到技术笔记后走转写 + 画面识别 + 术语校正，不再需要绕去制作台。点击后直接用快速制作重跑并写回同一篇，不再展开确认面板；运行中在原位显示进度与「停止」。手改过的笔记复用现有冲突弹窗选择「覆盖并备份 / 另存为新笔记」。`verify-shell.mjs` 58/58、`verify-panels.mjs` 27/27 |
| 事实溯源 | 已实现 | 笔记右栏事实为空或已有事实时都可「跑溯源」；后台任务读取笔记正文抽取主张、联网核验，只更新事实库、不改写笔记；任务卡显示进度/步骤/错误，可查看或取消 |
| 标签检索 | 已实现 | 32 个标签/属性，AND / OR，点结果直接开笔记 |
| 侧栏整理 | 已实现 | 新建笔记/文件夹、重命名、拖拽移动、复制/剪切/粘贴、创建副本、删除进 `.trash`（8 秒内可撤销）；移动/剪切保留 `id` 并全库改写 `[[链接]]` 与相对路径链接，复制生成新 `id` |
| 后台索引 | 已实现 | notes/FTS 独立索引库，启动/切库/重建由独立线程构建，侧栏显示 done/total 进度；切库是文件替换；文件操作和监听只更新变化的笔记 |
| 侧栏目录树 | 已实现 | 按笔记库的物理文件夹生成，可折叠；收藏置顶、就地搜索、排序切换；2026-12-03 重做为 `LibrarySidebar`（32px 行、240–520px、虚拟滚动、多选、完整文件操作、右键菜单与 8 秒撤销）；2026-12-04 P345–P350 对齐 Codex 行态（文件夹展开 glyph、笔记名对齐文件夹名、按下不变色、轻量标注计数、库头 baseline 对齐、UP 分组重做），`verify-sidebar.mjs` 回归 48/48，见 [`docs/SIDEBAR.md`](docs/SIDEBAR.md) §12 |
| 应用外壳 | 已实现 | 2026-12-03 按 Codex 公开几何重做为平面 AppShell：46px 标题栏、52px 主导航轨道、240–520px 文件侧栏（默认 274）、正文与侧栏共用 1px 分隔线；设置/同步/白板/当前库固定在左下角；`Ctrl+1..8` 切页，`Ctrl+B` 左栏，`Ctrl+Alt+R` 页边，`Ctrl+K` 命令面板。右侧页边默认 400px、可拖到 320–560px，默认收起，打开另一篇笔记时再次收起；≤1080px 改为覆盖层且保留左文件树；无边框窗口使用自绘最小化/最大化/关闭按钮，标题栏支持拖动与双击最大化，最大化后可拖动还原并继续跟手；空 `#/note` 会回到最后阅读的笔记。CDP 外壳回归 58/59，唯一失败为既有 `sidebar-click-keeps-scroll` fixture 无可见笔记行，见 [`docs/PANEL_INTERACTION.md`](docs/PANEL_INTERACTION.md) §7 |
| 设置中心 | 已实现（P357） | 唯一入口 `#/settings`，九节四组：通用（外观/阅读/快捷键/存储）、制作（默认任务/模型与检索/自动化）、连接（B站账号/云同步/MCP）、应用信息（关于）。模型、自动化、连接使用内嵌 tab；旧地址全部映射到新路由。左栏 264px 列表 + 无卡片内容区，开关统一为 30×18 `role=switch`，术语校正改一行一个术语；B站账号、同步范围、通知和存储清理都有真实保存/操作。制作台不再渲染设置页，所有设置入口跳这里；切换分类/内嵌 tab 会滚回顶部。`verify-settings.mjs` 33/33，见 [`docs/SETTINGS.md`](docs/SETTINGS.md) |
| 同步状态面板 | 已实现 | P353 把左栏云图标从「跳设置」改成 Codex 风格状态 popover：正常/同步中/异常/未配置 pill，上次同步相对时间，已跟踪项与自动合并计数，服务器地址/可达性/延迟/提示，自动拉取间隔，笔记库与设备短 ID（点击复制），本次手动同步的推送/拉取/应用/冲突计数，以及「立即同步」「重新体检」「同步设置」。面板打开时 5 秒刷新状态、20 秒探针一次；Token 只显示“已保存/未保存”，不渲染、不回显。后端 `sync_status` 新增 `knownEntities / conflictRecords / running`。同时移除左栏按钮的原生 `title`，只保留自定义 tooltip，修掉 hover 双层气泡。`verify-shell.mjs` 55/55，见 [`docs/SYNC_STATE.md`](docs/SYNC_STATE.md) |
| 页边内置浏览器与问笔记 | 已实现 | P350 把文章外链改为在右侧页边的「浏览」tab 内打开：不是 iframe，而是 WebView2 子视图，绕过 `X-Frame-Options`；普通点击进内置浏览器，Ctrl/Meta/Shift 仍走系统浏览器，B 站原视频仍走应用内播放器，非 B 站来源视频与引用「打开来源」走内置浏览器。P351 把问笔记的会话主体按 Codex turn 结构重做：38px 轻量头、历史弹层、空态建议、`fit-content` 右侧用户气泡（16px/20px、16px 圆角、8×12 内边距、max 456px/86%）、裸文本助手（16px/22px，字距 -0.01em）、上标引用、可展开的「已检索 N 步」活动行与「依据 N 段」来源行、hover 复制、代码块复制、运行中步骤、贴底 composer、回到最新；回答内链接也进内置浏览器。附件、模型选择、分支、编辑、重新生成未做。`verify-panels.mjs` 27/27，真实维基百科页、地址栏输入、后退/前进已实测，见 [`docs/BROWSER.md`](docs/BROWSER.md) |
| 常用页（独立插件） | 已实现（P396 / P442 / P446 / P447 / P479 / P480 / P481 / P482 / P483 / P484 / P485 / P486 / P490 / P491） | 左侧轨道「常用」/ `Ctrl+8` 打开独立仓库 `D:\Develop\commonpages` 的 `commonpages.workbench`：左侧是浏览器书签式固定页栏，顶部是按 Chromium 当前实现（`tab_style.cc` / `layout_constants.cc`）复原的连续标签带：41px 标签条、256px 标签（232 主体 + 两侧 12px 底部延伸）、顶部圆角 10 / 底部 12、2×16 分隔线；固定页与普通页都显示为同一种可变标签（完整标题、可关闭），固定入口只保留在左侧栏；活动标签带底部延伸并与地址栏连成一体、hover 标签是独立的 232×28 圆角块、`+` 紧跟最后一个标签，右侧每个标签各自挂载宿主原生 WebView；固定页打开/复用图钉标签，普通网址进入可变标签，切换网页不卸载左侧固定页。P447 新增宿主 `browser_sync_common`，切换左侧功能区时遍历 `app.webviews()` 只显示当前 `common-browser-*`，其余统一隐藏，避免 WebView2 子视图残留盖住其他页面。P479 把固定页栏收敛为「标题 + 列表 + 右上角新增」：去掉三重计数、分组筛选、排序切换、成功后提示和底部添加入口；超过 12 条才出现搜索。P480 把活动固定页匹配从 `origin` 改为完整页面地址，避免同一 GitLab 实例下的不同项目同时高亮。P481 把固定页选中态改为中性灰 `--shell-selected`，标题统一 `400`，不再用蓝色底、蓝色偏色文字或选中加粗。P482 让当前活动固定页不可重复触发：按钮 `disabled`、光标默认，活动行 hover 不再加深，仅保留编辑/删除动作。P483 把常用页切换改成先显示目标原生视图、等 120ms 再隐藏旧视图，切换时不再闪白。P484 去掉固定页打开期间整行 `opacity: 0.6` 的 busy 压暗，标题不再跟着闪。P485 移除分组数据、分组头和分组字段，添加/编辑改为列表内 68px 两行块：第一行网址，第二行标题与取消/保存；新增置顶、编辑替换原行。P486 编辑态聚焦标题时只把光标放到末尾，不再整段选中，打开编辑块不会出现蓝色文字选区。P490 常用页首帧先绘制真实浏览器外壳和空白标签，只给左栏盖骨架；骨架收敛为 42px 标题 + 34px 单行 + 16px 图标，与插件内部 `.cp-rail-skeleton` 几何一致，不再先画搜索/筛选再塌缩。P491 修复大页面图标回退：HTML 超过 512 KiB 时只扫描前 512 KiB 并解析已读前缀，不再整页丢弃；腾讯文档表格的绿色表格图标恢复显示。收藏通过宿主 `storage:readwrite` 私有存储按 ≤180KiB 分块保存（上限 1MiB，不同步）。1000 条旧卡片布局实测首载/重进入 184–187ms、搜索 3.0ms；5000 条 275–280ms、挂载 28–45 行、DOM 575–864、搜索 5.1ms；34px 行高的新布局未重跑基准。只保存链接、不抓正文；站点图标由宿主 `favicon:read` 读取，只返回小尺寸 `data:` URL；标签会话恢复和下载仍不做；内置浏览器已加独立 WebView2 配置、弹窗拦截、资源保护和页面无响应/崩溃自动恢复（见 [`docs/BROWSER.md`](docs/BROWSER.md) §4.1）。详见独立仓库 README、[`docs/experiment-log.txt`](docs/experiment-log.txt) P396/P442/P446/P447/P479/P480/P481/P482/P483/P484/P485/P486/P490/P491 与 vault `开发测试/常用页Chrome式固定页重做-P442.md` |
| 打包台（私有插件） | 已实现（P434） | 左侧轨道「打包」/ `Ctrl+9` 打开独立仓库 `D:\Develop\packrunner` 的 `packrunner.workbench` 0.2.0：固定管理端、算力端两个项目，提供各 5 个常用打包预设、本机分支切换、实时日志/进度/取消和 `dist.zip` 整理。管理端固定 Node 16.20.2、算力端固定 Node 22.12.0，构建子进程临时改 PATH，不改 nvm 全局版本。管理端可把 `production-193` / `production-187` 改名为 `production` 并只保留本次产物；算力端保留扁平 `dist/`。默认构建前清理上次产物：193 测试复用 `build:test-193:clean`（`rimraf node_modules/.cache dist/test`），其他预设只删目标目录、保留 HardSource 缓存。需要改名的目标目录已存在时先备份到 `%APPDATA%\com.yebian.notes\packrunner\backups\`；直接构建到同名目录则由构建工具覆盖。算力端 193 打包同时生成 `dist.zip` 和 `dist-portal-auth-sdk.zip`，发布时主站与同级 `portal-auth-sdk/` 逐文件回读校验后直接覆盖目标目录；常规 `test` / `prod` 只发布主包，不创建服务器备份或回滚目录。项目路径、脚本、清理和 ZIP 布局全部硬编码在宿主，不接受任意目录或 shell；工作区有未提交改动时拒绝切分支，不自动 stash。只验证了真实 dev 读回和既有 `dist.zip`，未由插件实际跑过一次构建。见 [`docs/PLUGIN_SDK.md`](docs/PLUGIN_SDK.md) §13、[`docs/PLUGIN_SYSTEM.md`](docs/PLUGIN_SYSTEM.md) §36 |
| 制作台（原生） | 已实现 | 左侧轨道「制作」：B站链接/收藏/本地音视频/粘贴文稿 → 引擎模式（AI 成稿 / 技术笔记）主链为转写 / 画面 OCR / 术语校正 → Agent 成稿；旧式流水线折叠为兼容区（视频笔记、文稿笔记、速览与溯源，仍走转写 / 校对 / 加工 / 导图 / 练一练 / 攻略 / 溯源）→ Artifact v2 outbox → 笔记 + 索引 + 注册表；模型接入支持 13 个 provider、自动拉模型和 models.dev 参考价（CNY），不用手填单价；UP 订阅和 B 站收藏夹订阅能在更新后自动建任务（收藏夹多选、按 `fav_time` 建基线，可用大模型在 AI 成稿/技术笔记间自动选择，开关按订阅独立），失败/中断自动重试并持久保留积压，订阅页显示健康面板，结果先到 `待整理`，托盘/开机自启可选；任务详情改成编辑式工作区，步骤、运行日志和右栏信息分层；溯源事实已独立入库并可单独重新核验；无 Node sidecar、无端口；侧栏改为 开始 / 任务 / 引擎 / 自动化，设置移到应用级设置中心；「引擎」下分 框架 / 模式 / 配方 / 能力，框架页是可拖动旋转的 3D 六层 Agent 积木塔 + 实体循环飞轮，切换 ZCode 参照物 / AI 成稿 / 技术笔记；每层继续拆成新增 / 移除 / 替换 / 继承的小部件，右侧差异面板逐项展示，不再只标整层改动。详见 [`docs/PRODUCTION.md`](docs/PRODUCTION.md)、[`docs/SUBSCRIPTION_RELIABILITY.md`](docs/SUBSCRIPTION_RELIABILITY.md) |
| 操作稿（P307） | 已实现（P0，可读性重做） | 制作台同一套转写/校对流水线，向导可选「分析稿/操作稿」；按 Diátaxis / Microsoft / Google / Stripe 的 how-to 共识，正文是「开始前 → 短标题步骤 → 验证 → 没讲清楚 → 来源与核对」，每步最多三行，缺口不塞进步骤。真实视频最终稿 12 步 / 3 URL / 0 命令 / 2,800 字（含画面 OCR），158s、¥0.1526；6 个操作类视频 eval 平均 2,292 字 / 12 步、合计 ¥0.6289，全部通过结构校验。阅读器把 `### N.` 步骤和 `做/看到/注意` 收成紧凑组，不再把每步拉成整节；validator 挡编造链接/命令、旧式长段步骤、步骤里的“素材未说明”和“看到”里的操作，但不保证步骤在真实环境可执行。详见 [`docs/OPERATION_NOTE_DESIGN.md`](docs/OPERATION_NOTE_DESIGN.md) §16–§17 |
| 技术笔记（P308） | 已实现 | **独立引擎模式 `tech-note`**，和 AI 成稿并列；旧式流水线仍保留兼容；固定链路「来源 → 转写 → 画面识别 → 术语校正 → Agent 成稿 → 入库」，技术要求只进 user 消息，复用 AI 成稿的 Rust Agent 循环，新增 `类型: 技术笔记`。画面链路为 B 站 1080p → `PySceneDetect` 场景抽帧 → `RapidOCR`（本地 Python，失败回退 Windows OCR），只有转写出现“这里/按钮/二维码/链接”等线索才触发；文本源跳过转写与画面，只做术语校正。收藏夹 4 个技术视频实测：77s/250s/156s/347s，正文 2,478–3,632 字，全部成功；347s 游戏工具链稿按引擎/美术/声音/NPC 组织，不再是操作卡。见 [`docs/TECHNICAL_NOTE_DESIGN.md`](docs/TECHNICAL_NOTE_DESIGN.md) |
| 全文搜索 | 已实现 | SQLite FTS5 + 自写 CJK bigram；`养老金` 能命中正文 |
| 局部关系图 | 已实现 | Canvas 力导图：悬停高亮 + 粒子流、拖拽、全屏展开；点邻居换篇、点标签去检索 |
| 全库力场（图谱） | 已实现 | 左侧轨道「图谱」：DOM/SVG 力场；语义缩放（远景点阵 / 近景卡片）、点击聚焦面板、筛选、搜索、BFS 找路径；默认最近 40 篇，可切全部（上限 200） |
| AI 成稿 | 实验 | 当前主推的 AI 笔记模式：文本源 `source → terms → agent_note → visual → publish → cites`（不转写、不校对），视频源只做 ASR 后直接进 Agent。Rust Agent 循环用原生 tool calling + 6 个基础工具（`read_file/write_file/edit_file/list_dir/bash/fetch_url`）写 note.md；白板研究模板另加 `search_web`。P255 起可在设置里配置外部 MCP server，工具以 `mcp__<server>__<tool>` 追加到同一张工具表；没有 `mcp.json` 时仍是这 6 个本地工具。**配图不再由正文模型写 HTML**：P328 起独立的视觉导演只输出 JSON spec，Rust 确定性渲染 8 种图型，再由 Edge 在 1120/575/350px × 明暗下验收；P329 再把 1120 桌面浅色、575 阅读栏浅色/深色三张真实截图交给 VL 模型做六维审美评审；P330 把版式收成编辑级，P331/P332 用真实旧稿修掉单位换行、时间线日期断行和窄栏安全区，并修正 bars 混量纲、空 compare、评审 3.2 分放行和指标卡行宽。失败最多修两轮，仍失败就剔除该图，不阻断入库。P370 修复名单型 `compare`：575px 阅读栏保持两列对照，rows 单元放宽到 42 字，可完整放下 6 人名单；bars 不再用于同一阵容的角色构成。一次任务，不需要制作页或窗口 worker；默认写作配方来自设置（新装为「速览版」，可换成自定义配方）；任务可再追加额外要求。P152 起默认没有门禁/repair/anti-thrash，模型不调工具即结束。见 [`docs/VISUAL_SYSTEM.md`](docs/VISUAL_SYSTEM.md)、[`docs/ZCODE_ENGINE_SPEC.md`](docs/ZCODE_ENGINE_SPEC.md)、[`docs/MCP_DESIGN.md`](docs/MCP_DESIGN.md) |
| 白板 | 实验 | 独立无边框浮窗（可置顶，`Ctrl+Alt+B`/托盘/顶栏打开）：快速记便签、待办、链接、图片；粘贴/拖入图片；选中 1–N 张卡跑 `whiteboard-research`，按需链接抓取 + 可选联网检索，生成可回链的笔记。图片卡图片优先，点「查来源/搜相似」会直接走 360 识图 + trace.moe + 模型 OCR + 联网检索的自动调查，返回来源候选/相似图/证据；不写回卡片、不做常驻说明。数据进 SQLite 并同步，图片走 `whiteboard/assets` blob；支持多工作区、只加载当前板；不做自由画笔/协作。见 [`docs/WHITEBOARD_DESIGN.md`](docs/WHITEBOARD_DESIGN.md) |
| 插件（实验） | 实验 | 本地插件目录 + `plugin.json` manifest；插件在独立 Web Worker 里运行，拿不到 DOM/Tauri IPC/Node，只能通过宿主 `margin` API 读当前笔记，或凭 `browser:open` 请求页边浏览器打开 http/https 链接；命令从笔记标题下的「插件」菜单运行，结果按 Markdown 渲染或打开跨域 sandbox 面板。支持启用/禁用、权限授权、设置表单、`optionLabels`、内置版本升级、卸载；内置只保留“江山时序”历史地图面板（三个测试示例已于 P254 移除）。**命令只读；面板只接收 URL 参数；插件系统已有统一索引、市场安装与 Ed25519 索引/发布签名（P419/P420），公开索引与四插件发布签名已托管（P423），面板加载失败/无首帧握手会自动恢复一次（P422），统一能力 RPC 会写入进程内审计环并在插件页查看（P424），笔记权限分当前/跨笔记两档且跨笔记逐次确认、面板联网按域名 CSP 白名单（P425），旧 registry 一键更新仍只验 SHA256；插件面板仍共享 renderer，单插件归因已完成评估、尚未改运行时（P426，见 [`docs/PLUGIN_ATTRIBUTION_EVAL.md`](docs/PLUGIN_ATTRIBUTION_EVAL.md)）**（Agent 侧的 MCP 客户端是独立通道，见上一行）；详见 [`docs/PLUGIN_SYSTEM.md`](docs/PLUGIN_SYSTEM.md)、[`docs/JIANGSHAN_INTEGRATION.md`](docs/JIANGSHAN_INTEGRATION.md) |
| MCP 客户端（实验） | 实验 | 设置页「MCP 连接」编辑应用数据目录下的 `mcp.json`，测试连接并发现工具；支持 stdio 子进程与 Streamable HTTP。工具名加 `mcp__<server>__<tool>` 前缀，`tools.allow` 为空不暴露工具、`"*"` 才放行全部，单 server 最多 20 个工具，结果截断 20,000 字符。没有配置文件时任务行为与旧版一致；服务端（外部 agent 查页边）**未实现**。见 [`docs/MCP_DESIGN.md`](docs/MCP_DESIGN.md) |
| 段落标注 | 已实现 | 标记 / 存疑 / 待办；存 SQLite；刷新/重启后仍在 |
| 锚点失效提示 | 已实现 | 正文改动后块 ID 变了，右栏显示「锚点失效」，保留原文引用可删 |
| 文件监听 | 已实现 | `notify` + 450ms 防抖，外部改文件后自动增量索引 |
| 单实例 / 窗口状态 / 日志 | 已实现 | 第二次启动聚焦已有窗口；窗口几何持久化；日志在 app data |
| 安装包 | 已实现 | NSIS `currentUser` 简体中文；静默安装/卸载已验收 |

**它不是什么**：不是 Markdown 编辑器，不双向链接，不依赖第三方云（同步走自建 op log），不是 Obsidian 替代品。它只负责「把 ScribeFlow 导出的东西读好、标好、连起来」。

---

## 2. 怎么跑

前置：

- Node 22+
- Rust 1.96+，MSVC Build Tools
- Windows 10/11 + WebView2 Runtime（Win11 自带）

```bash
cd D:\Develop\yebian
npm install
npm run dev:app          # 人工前台开发：Vite 1420 + 原生窗口 + CDP 9222
npm run dev:quiet        # 后台静默开发：窗口启动时隐藏、CDP 仍可渲染截图，不抢前台焦点
npm run tauri build      # 产物：src-tauri/target/release/bundle/nsis/*.exe
```

自动化调试默认用 `dev:quiet`（`WENSU_DEV_NO_ACTIVATE=1` + CDP 9222）；需要亲眼看界面时运行 `npm run dev:show`，或点托盘「打开文溯」。静默模式启动时不显示窗口，但 Vite HMR、CDP 渲染截图和断言不受影响。`dev:quiet` 会把已有实例经 CDP 收进静默并沿用其监听；被 park 的状态写在 `com.yebian.notes/dev-parked`，Rust 热重启和换会话后仍然有效。`dev:app` 是人工前台模式，会清掉该标记并保留 CDP 9222。

首次启动自带 29 篇按话题整理的样例（历史 / 时事 / 科技 / 社会 / 游戏 / 开发测试）。点右上角「选择库」，选 ScribeFlow 的导出目录（例如 `D:\Develop\scribe-flow\apps\server\data\outputs` 下的某个 `run_*`，或它的上级目录）。

数据位置：

- 笔记：索引阶段只读；侧栏的新建/重命名/移动/删除会写文件（删除进 `.trash/`，可撤销）
- 标注 + 设置：`%APPDATA%\com.yebian.notes\yebian.sqlite`
- 索引（可删，重启重建）：`%APPDATA%\com.yebian.notes\yebian-index.sqlite`
- 日志：`%LOCALAPPDATA%\com.yebian.notes\logs\yebian.log`

> 改名前（Scribe Notes）的测试数据在 `%APPDATA%\com.scribeflow.notes`，文溯不再读取；那里面只有 4 篇样例、0 条标注，没有迁移。

想恢复出厂：退出应用，删掉上面的 `yebian.sqlite*` 和 `yebian-index.sqlite*`，再启动。只删索引文件会保留标注并按笔记库重建索引。

---

## 3. 输入格式

一篇笔记就是一个 `.md`，开头是 ScribeFlow 的中文 front matter：

```markdown
---
标题: 中国社保的累退、体制内外差距与“法币时代”养老生产力论
类型: 视频笔记
来源: B站
作者: 内部看美国
原始链接: https://www.bilibili.com/video/BV...
创建日期: 2026-10-14
人物:
- 马斯克
事件:
- 养老金改革
时期:
- 当代
tags:
- 来源/B站
- UP主/内部看美国
- 领域/财经
- 类型/视频笔记
---

# 标题

## 速览

- 一条判断

## 正文

### 小节

正文段落……
```

解析规则：

- `标题` 为空时取第一个 `#`；再没有就用文件名
- `作者` 为空时从 `UP主/xxx` 或 `UP主名称/xxx` 标签提取
- `领域/xxx` 是笔记的领域分类（标签台、图谱用）；笔记页不再在标题上方展示分类
- 左侧栏是**笔记库的目录树**，按文件实际所在的文件夹生成，与 front matter 无关——在资源管理器里移动文件，侧栏就跟着变
- `人物` / `事件` / `时期` / `tags` 支持 YAML 列表
- 正文里的 `**术语**（解释）：说明` 会进「速查」区
- `来源/` 标签参与全局图，但**不算实质邻居**——否则所有 B 站笔记会连成一团

---

## 4. 性能（本机实测）

机器：Intel Core Ultra 9 275HX / 63.4GB / Windows 11 26200 / WebView2 156 / Rust 1.96.1。  
所有数字都是**实测**，原始输出见 [`docs/experiment-log.txt`](docs/experiment-log.txt)，结构化数据见 [`docs/measured.json`](docs/measured.json)。

| 指标 | 实测 |
| --- | --- |
| 安装包 | **9,067,723 B（8.65 MiB）** |
| 主程序 | 23,235,072 B（22.16 MiB） |
| 冷启动 → 窗口可见 | 49–321ms（中位 62ms，5 次，1456×939；321ms 为进程启动抖动） |
| 冷启动 → 首篇笔记 DOM | **657–697ms**（中位 676ms，1456×939） |
| 空闲私有内存（整棵树） | **258.3–278.1MB**（5 次，1456×939，启动后 4s，中位 261.2） |
| 空闲工作集（整棵树） | 467.5–490.9MB（重复计共享 DLL，仅参考） |
| 空闲 CPU | 0–0.39%（其中一次 0.39 为启动采样离群；其余 0–0.03%） |
| 10k 切库/重建（staging + 文件级 swap） | 3.4–5.7s（后台，带进度；swap 前旧内容可读） |
| 10k 切回 4 篇 | 0.23–1.3s（后台） |
| 单文件外部修改 → 索引可见（4 篇） | 488ms（450ms 防抖 + 38ms） |
| 切库 swap 期间读延迟（10k） | list p95 5–183ms、最长 0.19–0.32s；search p95 3–118ms、最长 0.17–0.18s |
| 10k 侧栏实际挂载行数 | **27–38 行**（总 10,001 行；虚拟滚动，视口 780px + 上下各 480px 预渲染） |
| 50k 切库/重建 | **13.1–15.5s**（contentless 索引；后台，进度含“writing”阶段） |
| 50k 切回 4 篇 | 0.73–0.74s |
| 50k 侧栏实际挂载行数 | **28 行**（总 50,001；scrollHeight 2,400,008px） |
| 50k list / search | **0.92–0.94s** / **20–40ms** |
| 50k 索引文件 | **271,331,328 B（259MiB）**；其中 FTS 34MB、notes 表 230MB；源文件 227MB 实际字节 |
| 50k 加载后私有内存 | 切换完成瞬间 631MB，空闲 8s 后 **358.7MB**（7 个进程；4 篇空闲 261.2MB） |
| Store 层 1k / 10k 首次写入（旧微基准，不含调度） | 336–368ms / 4.1–4.2s |
| 搜索 1k 篇（FTS p50/p95） | 1.27–1.32ms / 1.31–1.45ms |
| 搜索 10k 篇（FTS p50/p95） | 5.74–5.97ms / 6.94–7.09ms |
| 搜索无命中 → LIKE 兜底 10k | 68–82ms |
| 打开笔记（Rust 取正文） | 69–167µs |
| 标注写入（SQLite p50/p95） | 21–38µs / 27–59µs |
| 局部图数据构建 1k / 10k（p50） | 0.85ms / 10.28ms |
| 局部图布局（10 节点，p50/p95） | 0.27–0.54ms / 0.68–2.07ms |
| 关系图静止时 rAF | 0（仅入场 620ms + 悬停/拖动重绘） |
| 图谱构建 4 篇（36 节点 / 37 边） | **9ms**（8–12ms，5 次 release） |
| 图谱构建最近 40 篇（122 / 320） | **58ms**（55–62ms，5 次 release） |
| 图谱构建全部 80 篇（168 / 640） | **97ms**（96–97ms，3 次 release） |
| 图谱构建全部 200 篇（288 / 1600） | **263ms**（262–267ms，3 次 release） |
| 图谱静止时 rAF | 0（构建后无循环；缩放/拖动才改 transform） |

Store 微基准每篇正文 1521 个中文字符（真实样例正文）。切库/监听数字来自 `tools/probe-swap-reads.mjs`、`tools/probe-index-lock.mjs` 的 release 实测：10k 语料是真实样例正文复制（81MB），多轮；swap 期间读不是零阻塞，见 §8。**本轮只更新了安装包/主程序大小；冷启动、内存和图性能数字仍来自 2026-11-05~06 构建，没有在 8.38 MiB 的当前构建上重测。**2026-11-05 的虚拟滚动复测（`docs/measured.json` → `sidebar_virtualization`）记录了 10k 侧栏只挂载 27–38 行、搜索最长 184ms；此前 1.28–1.53s 的「首次搜索」是 10k 行 DOM 渲染，不是 FTS 冷缓存。

**一个必须说清的结论**：Tauri 的内存优势被夸大了。这个应用启动 4 秒时私有内存 258–278MB（2026-11-05 构建，5 次中位 261.2MB；上一构建为 234–245MB）；Tauri 本体约 7MB，其余是 WebView2 的浏览器/GPU/渲染进程。Tauri 真正赢的是安装包和启动，不是内存。详细口径和限制见 [`DESKTOP.md` §7](DESKTOP.md#7-性能预算-vs-实测)。

---

## 5. 标注是怎么锚定的

1. 前端把 Markdown 解析成块（段落 / 引用 / 列表 / 表格 / 代码）。
2. 每个块用**归一化文本**算 FNV-1a 哈希，作为 `block_id`；同一篇里重复文本加 `-2`。
3. 标注存 `(note_id, block_id, quote, body, kind, created_at)`。
4. 重新渲染同一份 Markdown，块 ID 不变 → 标注自动回到原位。
5. 段落文字改了 → 块 ID 变了 → 右栏出现「锚点失效」，保留 `quote`，只给删除，不假装还在。
6. 还原文字 → 块 ID 回来 → 标注重新锚定（已实测）。

代价：**改一个字就会失效**，这是内容哈希的必然结果，不是 bug。想要「改文字仍跟随」需要位置锚点 + 文本相似度回退，v1 没做。

身份模型：笔记的 `id` 优先取 front matter 里的 `id:`；没有的话回退到**相对路径的 SHA-256**。应用内的移动/重命名会先把当前 id 写进 front matter，再改路径，所以标注不会丢；在资源管理器里移动的旧笔记，会用正文指纹做一次配对回填（仅在不歧义时）。

---

## 5.5 关系地图

右侧不是静态 SVG，而是一块 Canvas「关系地图」：

- **颜色即类型**：金色=笔记、蓝色=标签/领域/UP 主、绿色=人物、灰色=时期；相邻笔记连到共同属性。
- **悬停**：节点放大、相关边高亮、粒子沿边流动，并显示完整标签；其余边与节点自动变暗。
- **交互**：节点可拖动；点相邻笔记直接换篇，点标签/人物/时期进标签台检索。
- **全屏**：右上角按钮打开 overlay，可滚轮缩放、拖背景平移、重置视图；Esc/× 关闭。
- **性能**：布局只算一次（10 个节点，p50 0.27–0.54ms），入场动画 620ms；**静止后没有 rAF 循环**，只有悬停/拖动时重绘。没有用 DOM 节点堆图。

局限：这个卡片只是**当前笔记的一跳关系**；全局/最近范围的知识图在顶栏「图谱」（默认最近 40 篇，可切全部）。拖动位置只保留到换篇/刷新。

---

## 5.6 全库力场（图谱页）

顶栏「图谱」打开 `/graph`。这不是旧的 Canvas 小球图，而是 07-force 原型的 DOM/SVG 重写：笔记是卡片，标签是胶囊，边是 SVG 线，光晕完全去掉。

**布局**

- 自写力导（斥力 + 弹簧 + 向心），不是 d3；笔记卡片按 184×56 的**矩形**做碰撞，标签/人物按圆做碰撞。
- 初始位置用黄金角螺旋；标签按连接度给一个外扩轨道，避免所有公共标签叠在中心；收尾做一次压缩 + 24 轮碰撞松弛。
- 结果是标签和卡片不重叠；40 篇笔记的构图是横向有机形状，不再是一列列小点。

**语义缩放**

- 远景（<78%）：笔记是 14px 点（反向缩放，屏幕上始终 14px），只显示连接度最高的 7 个标签名；这是一张“知识地图”。
- 近景（≥102%）：点展开成 184×56 卡片，标题/作者/日期可读；点击/搜索会自动飞到 108%。
- 中间档只显示点，避免半大不小的卡片挤在一起。

**交互**

- 悬停：邻居高亮、其余变暗、tooltip 显示完整标题。
- 点击笔记：**不跳转**；聚焦它、飞到 108%、打开右侧面板。面板里有元信息、标签（可继续聚焦）、速览前 3 条、经标签/人物连到的笔记，以及显式的「打开笔记 →」。
- 点击标签/人物/时期：面板列出用它连到的笔记；「在标签台查看 →」跳到标签检索。
- 找路径：点两篇笔记，BFS 最短关系；路径边流动虚线，底部显示链条。BFS 跳过 `来源/` 公共 hub 和当前隐藏的类型。
- 筛选：笔记/标签/人物/时期四类开关；人物/时期默认隐藏。
- 搜索：只搜当前图谱范围（最近 40 或全部）；回车聚焦第一条。
- 缩放/平移/适配：滚轮以鼠标为中心缩放，拖背景平移，右下角缩放条。

**规模**

- 默认只画**最近 40 篇**（按日期），HUD 明示「仅画最近 40 篇 / 共 N 篇」；「全部」按钮切到全部，硬上限 200 篇。
- 这不是性能上限，是可读性上限：40 篇的远景点阵已经需要 300+ 条边，80 篇开始变成毛球；200 篇只用来看分布/搜索定位。
- 全部 200 篇 288 节点 / 1600 边，构建 263ms（release，3 次）；这 263ms 是同步的，点击「全部」时会卡这一下，之后没有 rAF。

实测（release WebView2，`GraphView.build()` 内 `performance.now()`，5/5/3/3 次）：

| 范围 | 节点 / 边 | 构建 p50 | 范围 |
| --- | --- | --- | --- |
| 4 篇样例 | 36 / 37 | **9ms** | 8–12ms |
| 最近 40 / 共 80 | 122 / 320 | **58ms** | 55–62ms |
| 全部 80 | 168 / 640 | **97ms** | 96–97ms |
| 全部 200 | 288 / 1600 | **263ms** | 262–267ms |

计时包含力导 320 拍 + 碰撞松弛 + DOM 构建 + 首次适配；**不含 CSS 首帧绘制**。所以它不是“点击到看见”的端到端时间，页面可能再多 1–2 帧。数据来自 [`tools/measure-force-many.mjs`](tools/measure-force-many.mjs)，语料由 [`tools/make-bench-vault.mjs`](tools/make-bench-vault.mjs) 生成。

---

## 6. 桌面端问题怎么处理的

只列结论，依据和版本号在 [`DESKTOP.md`](DESKTOP.md)：

| 问题 | 处理 |
| --- | --- |
| 多开 | `tauri-plugin-single-instance` 第一个注册；第二次启动 1.08s 退出并聚焦已有窗口 |
| 窗口尺寸爆炸（混合 DPI） | window-state ≥2.2.2 + 自定义 clamp：<800×560 或 >最大屏×2 就重置 1440×900 居中 |
| WebView2 resize 后中文输入法候选框跑左上角 | resize 时 blur 焦点，160ms 后恢复 |
| 隐藏到托盘仍合成、空闲 CPU 高 | 不做托盘，关闭即退出 |
| 路径含中文/括号 | 全程 `PathBuf`/UTF-8；`\\?\` 前缀统一剥掉 |
| 库路径被移动/删除 | 启动校验，回退到内置样例并重写设置 |
| 中文搜索 | FTS5 `unicode61` + 自写 bigram；ASCII 整词小写；无命中再 LIKE |
| 权限过大 | 所有写操作都走 Rust 命令并限制在笔记库内；不开 shell/fs 插件；capabilities 只有 `core:default` + `dialog:default` |
| CSP / 离线 | `script-src 'self'`，无远程资源；字体本地 WOFF2 |
| 日志 | stdout + LogDir；启动、索引、监听、回退都有记录 |

---

## 7. 验收记录

原生窗口（release 构建）里实际点过：

- 笔记页 / 标签台 / 从标签结果打开笔记：正常
- 搜索「养老金」：返回社保笔记
- 图谱搜索「社保」→ 聚焦面板 → 点「打开笔记」才跳到笔记页：正常
- 图谱找路径：沙利文 → 类型/学习笔记 → AI Infra，3 步；路径边虚线流动：正常
- 选择库：原生文件夹对话框打开，Esc 取消正常
- 标注：新增 → SQLite 1 行 → 刷新仍在 → 改正文显示「锚点失效」→ 还原后重新锚定 → 删除后 SQLite 0 行
- 第二次启动：进程数保持 1
- 保存的库路径不存在：回退到 sample-vault，路径显示正常
- 静默安装 → 启动安装版 → 静默卸载：退出码 0，目录删除
- 侧栏整理：新建笔记/文件夹 → 重命名 → 拖拽移动（含链接源）→ 删除进 `.trash` → 8 秒内撤销：重做后的 release 构建上仍 20/20；wikilink 与相对链接按预期改写，标注在改名+移动后仍锚定（`shots/accept-01-start.png` … `accept-05-final.png`，脚本 `tools/verify-sidebar.mjs`）
- 侧栏交互重做：方向键/Home/End/Enter/F2/M/Delete/Esc、拖拽 650ms 自动展开、源行变暗与「移入」、移动 toast 撤销：走查通过；笔记/图谱 × 明/暗四组可读性审计 0 违规（`docs/SIDEBAR.md` §11，`shots/ui-after-*.png`）
- 侧栏虚拟滚动：10k 扁平库实际挂载 27–38 行（总 10,001），搜索最长 174–184ms，滚到底和键盘 End 正常，同一套侧栏回归 20/20（`docs/SIDEBAR.md` §11.6，`docs/measured.json` → `sidebarVirtualization`）
- ScribeFlow 制作台：夹具 3 个 artifact + 1 篇普通笔记；侧栏、详情、preview、打开笔记、来源条、右侧来源卡、待入库状态 **9/9** 通过（`tools/verify-studio.mjs`，截图 `shots/studio-01-overview.png`、`shots/studio-02-note-provenance.png`）
- 从页边笔记新建制作：打包版点「新建制作」后，Chrome 地址栏完整保留 `?new=1&yebianVault=D:/Develop/yebian-e2e-fixture`；连接后弹「新建制作」，空白工程隐藏、页边笔记链路排第一；建出的画布是 `文本 → AI 校对 → AI 加工 → 入库：页边笔记`（4 节点 3 连线，`shots/studio-03-canvas.png`），不再落到空的「未命名工程」
- 索引流水线：10k 切库/重建时进度条正常、旧内容可读；`tools/verify-sidebar.mjs` 20/20 回归通过；kill 中断后重启回到旧索引并清理 staging；单文件外部修改 488ms 可见（`docs/INDEXING.md`）

> 标注流程的截图和数字来自改名前的同一份代码；改名只动了品牌、bundle id、数据目录和可执行文件名，没有改标注逻辑。
>
> 侧栏这组是通过 CDP 在 release 原生窗口里派发 DOM 事件完成的，不是物理鼠标；限制见 §8。

截图在 [`shots/`](shots/)：`release-note-final.png`（最终笔记页）、`release-force-final.png`（4 篇卡片图）、`force-panel-final.png`（点击聚焦面板）、`force-40-stretch.png`（80 篇合成库的最近 40 篇点阵）、`force-40-focus.png`（同一合成库的近景卡片）、`force-search-final.png`、`force-people-final.png`、`force-path-final.png`、`anno-08.png`、`anno-11-orphan.png`、`anno-12-reanchored.png` 等。

---

## 8. 没做完的 / 已知限制

> 本节只记录当前仍然有效的限制。2026-12-12 之前的 273,659 B 历史验收条目已归档到 [`docs/archive/README-known-limits-2026-12-12.md`](docs/archive/README-known-limits-2026-12-12.md)，具体历史数字继续以 `docs/experiment-log.txt` 和 `docs/measured.json` 为准。

- **智能体上下文治理（P513，2026-12-12）**：真实 A/B/C 实验完成 **18/18** 次运行，客观检查 **36/36** 通过。`wikilink-rename` 的 full/domain/minimal 中位数为 **10/10/9**，`quick-link-extraction` 为 **10/10/10**；完整活动包相对较强短组均提升 **0**，没有达到预登记 2 分门槛，因此根 `AGENTS.md` 已收缩为 **301 B / 4 条规则**，交接卡与会话入口退出默认活动层。`agent:baseline`、`verify:agent`、pre-push、GitHub Actions 与 dev/install 双运行性能棘轮继续执行。**边界**：两类代码任务不能证明这些规则对所有工作都有收益；当前结论只支持删除完整活动包。
- **制作台 P509–P512 安装版边界**：三屏重设计、自动化页和右下角通知已通过 dev/CDP 的 1440 / 1040 检查；新 NSIS 包也在真实 1040×680 逻辑窗口复核首页、任务、自动化、编辑弹窗和检查通知。空订阅与依赖阻断的生产构建没有残留 Vue 调试句柄，因此只在 dev 中用隔离 UI 状态复核。P510 的独立视觉评审曾连续返回 `429`；760 档不是真实窗口验收。
- **外壳数值必须重新取证**：当前 Codex 版本下 `probe-codex-shell.mjs` 曾返回 `css: 0 files`。没有当前探针输出时不能沿用旧版 Codex 颜色、间距或 token。
- **链式叙事尚未实现**：全库关系图和 BFS 找路径已落地，但 06 原型里的主题串联、链式讲解还没移植。
- **索引大库仍未收口**：50k 已验证；100k 压测、列表懒加载/压缩 IPC、FTS 增量 merge 和 10k 单文件 watcher 隔离仍未完成。大库切换和搜索实测见 [`docs/INDEXING.md`](docs/INDEXING.md)。
- **全局孤儿标注视图未做**：当前只剩“外部移动且指纹不唯一”会产生孤儿，尚无统一入口集中处理。
- **制作链仍有领域边界**：系列综述分篇语义、三方合并、真实检索、云端执行、供应商实报账单核验和 UP 订阅长期风控仍未验收。详见 [`docs/PRODUCTION.md`](docs/PRODUCTION.md) §6。
- **桌面真机组合未覆盖**：中文输入法、GDI、长路径、双屏与不同 DPI 缩放仍需真机矩阵验收；CDP 设备模拟不能替代。
- **插件市场仍以开发期分发为主**：已支持本地 ZIP、统一索引、SHA256 和签名校验，但自动更新、跨版本数据迁移、更多真实市场状态和长期兼容矩阵仍未完成。
- **代码签名与自动更新未完成**：安装包当前仍缺正式代码签名和自动更新链路，需要证书、发布密钥和升级回滚策略。
- **Windows release 需要 NASM**：全局 `AWS_LC_SYS_NO_ASM=1` 只允许 debug，会阻止 `aws-lc-sys` 的 release 构建。仓库不再全局关闭汇编；构建机需安装 NASM，本机由 WinLibs 提供。
- **运行产物不能当提交内容**：`sample-vault/`、临时截图、`.agent-eval/`、`dist/` 和 `src-tauri/target/` 属于本机验证产物。需要提交的截图、数据和报告应先确认范围并单独归档。

## 9. 目录

```
yebian/
├── src/                         Vue 前端
│   ├── views/NoteView.vue       笔记页：正文 / 局部图 / 标注
│   ├── views/TagsView.vue       标签台：AND/OR、结果
│   ├── views/GraphView.vue      图谱页：DOM/SVG 力场 / 语义缩放 / 找路径
│   ├── components/              LibrarySidebar（文件树/收藏/搜索/文件操作）/ NoteBlock / RelationGraph
│   ├── lib/                     api / markdown 解析 / 图模型 / note-tree
│   └── styles/                  本地字体 + 笔记页 + force.css + sidebar.css
├── src-tauri/
│   ├── src/lib.rs               commands、watcher、启动、单实例
│   ├── src/db.rs                SQLite、FTS5、bigram、增量索引、身份迁移
│   ├── src/ops.rs               新建/重命名/移动/删除、路径校验、回收站
│   ├── src/links.rs             wikilink / Markdown 链接解析与改写
│   ├── src/vault.rs             扫描、front matter、id、原子写
│   ├── src/window.rs            clamp / DPI
│   ├── tauri.conf.json          窗口、CSP、bundle
│   └── capabilities/default.json
├── sample-vault/                本地个人 vault（不提交代码库）
├── tools/                       measured / shot / click / db 脚本
├── docs/                        measured.json + experiment-log.txt + INTEGRATION_RESEARCH.md + MCP_DESIGN.md + MARGIN_READING.md + ANNOTATION_FLOATING.md + INDEXING.md + INDEXING-SPLIT.md + SIDEBAR.md + PRODUCTION.md + PRODUCTION_BACKLOG.md + MODEL_PROVIDER_DESIGN.md + SCRIBEFLOW.md + HISTORY_SOURCES_DESIGN.md
├── shots/                       原生窗口截图
├── DESKTOP.md                   选型、桌面坑、性能口径、诚实清单
└── README.md
```

---

## 10. 下一步

按优先级：

1. 06 的链式叙事 / 主题聚焦视图（全库力场和找路径已经落地）。
2. 索引流水线：A（actor/读写分离/批量/定向增量/进度）+ B（索引库拆分 + staging 文件替换/崩溃恢复）+ 侧栏虚拟滚动 + contentless FTS 已落地；50k 已测（索引 259MiB、切库 13.1–15.5s、list 0.92s、search 20–40ms），剩余是 100k 压测、列表懒加载/压缩 IPC、FTS 增量 merge、10k 单文件 watcher 隔离。设计与实测见 [`docs/INDEXING.md`](docs/INDEXING.md)。
3. 原生制作台：B站/本地文件/文稿来源、10 个内置模板、扫码登录/收藏夹、AI/ASR/检索、Artifact v2 Outbox/ACK 都已落进文溯；Rust 101/101、前端 build 通过，文本与真实 B站音轨的 mock 端到端已跑通；模型接入/自动计价首版已落地（13 provider、models.dev 636 模型、CNY 汇率、预算提醒）；UP 订阅自动制作首版已通过真实 B站空间 + 本地 mock 端到端。收藏夹/稍后/历史、多选建任务、取消/中断/重试已真机验收；剩余边界（系列综述分篇语义、三方合并、真实检索、云端、服务商实报账单核验、UP 订阅长期风控）见 [`docs/PRODUCTION.md`](docs/PRODUCTION.md) §6。旧 ScribeFlow 协议历史见 [`docs/SCRIBEFLOW.md`](docs/SCRIBEFLOW.md)。
3. 全局孤儿标注视图（只剩「外部移动且指纹不唯一」这一种情况会产生孤儿）。
4. 中文输入法、GDI、长路径、双屏 DPI 的真机验收。
5. 代码签名 + 自动更新（要证书/密钥，最后做）。
