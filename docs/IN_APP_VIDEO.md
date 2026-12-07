# 应用内看原视频（P292–P372）

> 结论：B 站视频笔记可以在应用内看。点 byline 的「原视频」，出现一个**可拖动、可缩放的浮动播放器**；它不改变正文宽度，也不占右栏/页边。播放器不下载视频、不代理媒体流，登录/画质仍由 B 站决定。

## 1. 为什么用外链播放器

- B 站提供专门的嵌入式播放器 `player.bilibili.com/player.html`，播放公开视频不需要应用自己的播放器或视频解码。
- 普通视频页 `bilibili.com/video/...` 有 `X-Frame-Options`/登录限制，不能直接塞 iframe；外链播放器就是给这种场景用的。
- 不下载视频，避免把 B 站媒体流写进本地库，也避免同步体积和版权问题。代价是必须联网，且高清/登录/充电内容仍受 B 站限制。
- WebView2 与普通浏览器共用媒体栈；实测 720×405 iframe 可播放，`autoplay=0` 时停在第 0 秒。

## 2. 交互

### 2.1 入口

- 有 `原始链接` 且是 B 站视频的笔记，byline 显示「原视频」，前面有小播放图标。
- 点击后打开浮动播放器；再点同一位置变成「收起视频」，关闭播放器。
- 没有 B 站视频的笔记仍显示「原文 ↗」，走系统浏览器，不改变旧行为。
- 右侧「信息」页的「打开原视频」也改成同一个应用内入口。

### 2.2 浮动播放器

P292 的第一版把播放器做成“正文右侧一列”，会压窄正文并暂时藏起页边；P293 按反馈改成浮动窗；P372 重做顶栏/底栏的内容编排：

- **不参与布局**：`position: fixed`，正文、页边、右侧栏宽度都不变。播放器只是浮在上面的一层。
- **默认位置**：左下角、笔记列表上方，初始 `400×305`（P293 时为 `400×296`）；不默认压在正文或页边上。
- **拖动**：按住顶部标题栏拖动，位置实时更新；拖动时不会选中正文。
- **缩放**：拖右下角的小斜线手柄；最小 `260×200`，最大 `760×760`，并受窗口边界约束。
- **复位**：双击标题栏回到左下角默认位置和尺寸。
- **记住位置**：位置/尺寸写入 `localStorage` 的 `yebian.video.rect.v1`，关闭再开、重启应用都复用；窗口变小或换分辨率时会自动夹回可见范围。
- **竖屏预设**：顶部「竖屏」把高度拉到 `min(560, 视口高-74)`；「横屏」恢复按当前宽度算的 16:9。手动拖动缩放手柄后，这个预设回到「竖屏」动作。
- 顶部 46px：左侧 6 点拖动柄；中间两层信息——上行 `B 站 · UP 主`，下行笔记标题（单行省略，hover 看全文）；右侧是 `在浏览器打开`、`竖屏/横屏`（宽窗带文字，窄窗只图标）和关闭。顶栏整体可拖，双击复位。
- 底部 32px：左侧只留 `B 站播放器 · P 数`，右侧只有应用音量（静音按钮 + 滑杆 + 百分比）；BV 号不常驻界面，缩放手柄在右下角。
- 窗口按容器宽度收：≤360px 隐藏 UP 主；≤340px 把竖屏按钮收成图标，并把顶栏改成两行——第一行拖动柄 + `B 站` + 图标操作，第二行标题独占整行；≤310px 隐藏来源行和音量数字、滑杆缩到 52px；≥460px 把滑杆放到 88px。默认 400px 宽是完整形态。
- 外观用 Codex 外壳 token：12.5px 圆角、shell surface/ink/border、细描边和悬浮阴影；顶部/底部与黑底播放器组成一张完整媒体卡片，不伪造播放进度或“正在播放”状态。
- 窄窗/竖窗用 B 站**移动播放器**（`html5mobileplayer.html`），因为桌面外链播放器在这个尺寸会自动切成没有进度条的移动框架。
- 点 byline「原视频」后 iframe 直接挂载并开始播放（`autoplay=1`），不再有播放封面门控；会一打开就出声。
- 打开时控制条在底部可见（时间/进度条/音量/全屏）；闲置后会自动隐藏，**点一下画面**再拖 slider 调整进度。260 宽时 slider 约 72px，拉宽面板会更长。
- 每次打开都从 0 开始：iframe URL 固定带 `t=0`。B 站移动播放器仍会把 `last_play_time_record` 写进 `www.bilibili.com` 的 localStorage，父页面跨域删不掉，但 `t=0` 每次覆盖续播。
- 关闭播放器会销毁 iframe，声音立即停止；没有记住播放进度，重新打开从 0 开始。
- 切换到另一篇笔记会关闭播放器，避免上一篇的声音继续。

### 2.3 和页边/批注的关系

- 播放器浮动，不隐藏页边、不改变正文宽度；页边的标注/出处/关联/目录/信息始终可用。
- 播放器可能盖住它下面的正文或页边；把标题栏拖开即可。它不会自动避让。
- 播放器打开时仍可选中正文：选区工具条、快速高亮、批注 composer 都正常；`anno-floating` 的 z-index 120 高于播放器的 115，批注浮层会显示在播放器上方。
- Esc 优先关闭批注浮层；没有批注浮层时再关闭播放器。
- 顶部菜单 200、模态 400 仍高于播放器；滚动条 110 低于播放器，不会被播放器压住。

## 3. 实现触点

- `src/views/NoteView.vue`
  - `sourceIsBili`：不只看 `source.kind`（可能是 `bili` 或 `B站`），还看 URL 是否 `bilibili.com`/`b23.tv`。
  - `biliVideo`：从 URL 取 `BV...` 和 `?p=N`；`videoEmbedUrl` 生成 `www.bilibili.com/blackboard/html5mobileplayer.html?bvid=...&page=...&t=0&autoplay=1&hideCoverInfo=1&isOutside=true`。
  - `videoOpen` / `videoPortrait` / `videoRect`；`videoStyle` 输出 `left/top/width/height`；iframe 直接挂载并自动播放。
  - `VIDEO_CHROME = 80`（46 顶栏 + 32 底栏 + 2px 外边框）；`defaultVideoRect()`（左下角 400×305）、`clampVideoRect()`（窗口内夹取）、`readVideoRect()` / `persistVideoRect()`。旧矩形没有 `chrome` 字段时按 66 迁移（400×291 → 400×305），新写入带 `chrome: 80`，升级不会把 stage 压扁。
  - `videoDisplayTitle` / `videoAuthor`：标题优先取笔记标题，作者优先取 byline 的 UP 主标签，回退到 artifact 来源；都只用于浮窗信息层，不改变来源解析。
  - `beginVideoPointer()` 统一处理 pointer capture、拖动/缩放、body class 和 pointerup 持久化；`startVideoDrag()` / `startVideoResize()`。
  - `toggleVideoPortrait()`、`resetVideoRect()`、`onVideoHeadDoubleClick()`。
  - iframe 使用 `sandbox="allow-scripts allow-same-origin allow-presentation allow-forms"`，不允许 top navigation / popups。
- `src/styles/panels.css`
  - `.video-dock { position: fixed; z-index: 115; container-type: inline-size; ... }`；标题栏 46px、底栏 32px；右下角 `.video-resize-grip`。
  - 顶栏两层信息 + 图标操作；底栏只放来源与音量。使用 `--shell-surface` / `--shell-ink-*` / `--shell-border-*` / `--shell-radius`，暗色下改用更深的悬浮阴影。
  - `@container video-dock` 四档：≤360、≤340、≤310、≥460；默认 400px 宽显示作者、竖屏文字和音量百分比。≤340 用 `display: contents` 把 kicker/标题拆成网格两行，标题在 260px 窗宽下可用 **244.7px**。
  - 次要文字用 `--video-muted`（`--shell-ink-3` 78% + `--shell-ink` 22%）：浅色约 **4.68:1**、暗色约 **7.04:1**；图标仍保留更浅的 shell ink-3。暗色外框加 20% 白边和 1px 内高光。
  - `body.is-video-grabbing` / `body.is-video-resizing` 统一光标和禁止选中。
  - 不再有 `.note-layout.video-open`，播放器不参与 grid。
- `src-tauri/src/artifact.rs`
  - `is_artifact_note()` 现在把「非空 `原始链接`」也算作来源笔记。这样旧的手写视频笔记（不在 Studio 目录、没有 sidecar）也能在 byline 显示原视频；`scan()` 的 Studio 列表逻辑不变。
  - 新增测试 `original_link_outside_studio_exposes_source`。

## 4. 实测

> P294 把 header 38→36、footer 33→28；P372 又把 header 36→46、footer 28→32，`VIDEO_CHROME` 66→80，默认高度 291→305。下面 P293/P294 的具体拖动/缩放数值保留为历史，交互逻辑不变。

- P372 默认窗口（1746×922 dev WebView2）：dock **400×305** @ `(18,599)`，header **46px**、stage **398.7×225.7**、footer **32px**、chrome **80px**，head/dock 横向溢出均为 **0**；标题、UP 主、竖屏文字、`11%` 全部可见。
- P372 **260×200**：header 46、stage 258.7×120.7、footer 32；顶栏改为 `22px + 16px` 两行，标题宽 **244.7px**、文字左缘 **15.7px**、完整显示；kicker/UP 主/音量数字隐藏，head/dock overflow **0**。**300×200**：标题宽 **284.7px**，音量滑杆 **52px**；**760×305**：滑块 **88px**，底栏仍只有 `B 站播放器 · P1` 和音量；head/dock overflow 均为 **0**。
- P372 竖屏：**400×305 → 400×560**，stage **398.7×480.7**，按钮从「竖屏」变「横屏」；再点恢复 400×305。
- P372 拖动：合成 pointer 把窗口从 `(18,599)` 拖到 `(12,509)`（x 被左边界夹到 12），`localStorage` 同步；双击 header 回到 `(18,599)` / 400×305，`body.is-video-grabbing` 清理。
- P372 音量：静音 **11% → 0%**（title 变为 `应用音量 0%`），再点恢复 **11%**。
- P372 尺寸迁移：把旧 `localStorage` 设成 `400×291`（无 `chrome` 字段）再重载，读取后 dock 为 **400×305**、stage **225.7px**；双击复位后写入 `{"h":305,"chrome":80}`。
- P372 暗色：dock `#181818`、footer `#131313`、标题 `#f4f4f4`、边框 20% 白 + 1px 内高光、阴影 `0 22px 56px 55% 黑`；截图 `shots/p372-video/after-final-dark-dock.png`。
- P372 `npm run build` 通过：main **861.03 kB / gzip 285.26 kB**，CSS **473.67 kB / gzip 72.78 kB**。

- 进度问题根因：桌面外链播放器在 **256×523** 下 `.bpx-player-control-wrap` 为 `display:none`、`.bpx-player-progress-area` 为 **0×0**；同一播放器在 **596×356** 下 progress 为 **572×16** 且可拖。256 宽不是“不能 seek”，而是播放器自己切成了没有进度条的移动框架。
- 改用移动播放器后：256×523 下控制条 **44px**、slider **72px**；596×352 下 slider **412px**；均保留 sandbox。
- 拖动实测：600 宽从 0 拖到 **144.7s / 192.5s（75%）**；256 宽分段拖动 **42.7→153.1s**。应用内 iframe 为 mobile URL，视频正常播放。
- 打开即播（P296）：343×669 浮动窗，iframe 立即加载 mobile URL，视频从 00:00 播放，控制条 44px、进度条可见；无 gate/hint 遮挡。截图 `shots/p296/autoplay-clean.png`。
- 不续播（P297）：B 站 localStorage 里有 `last_play_time_record`（示例 `t=8.92`）；加 `t=0` 后重开 1.2s 时 `currentTime=1.21s`，不是上次的 8.9s。窗口位置/尺寸仍由 `yebian.video.rect.v1` 记忆，双击标题栏复位。
- 外链播放器独立验证：720×405 iframe，`player.bilibili.com` 返回 200；不带 `autoplay` 时播放到 **00:06 / 03:13**；带 `autoplay=0` 时停在 **00:00**（桌面版）。
- P293 默认浮动窗（1660×1200 窗口）：`400×291`（P372 后为 `400×305`），位置 `(18, 891)`，底部/左侧各留 18/12px；正文宽度 **1220px 不变**，页边仍为 `none`，右上「页边」胶囊可见。
- 页边打开时（视频仍浮着）：`rail` 为 `flex`，正文宽度 **876px**；打开视频前/播放中/关闭后都是 **876px**，证明浮动窗不改布局。
- 页边打开 + 播放器打开时选中正文，`.anno-floating.is-toolbar` 正常出现；第一次 Esc 只关工具条，播放器仍在；第二次 Esc 关闭播放器。
- 拖动：合成 pointer 手势把窗口从 `(18,886)` 拖到 `(238,626)`，DOM 与 `localStorage` 都更新；继续拖出右下边界会被夹到 `(1248,892)`（1660×1200 窗口）。
- 缩放：抓右下角从 `400×296` 拉到 `500×376`，窗口被夹到 `(1148,812)`；关闭再开复用 `500×376` 与同一位置。
- 窗口缩小到 900×900：播放器被夹到 `(388,512)`、`500×376`，`right=888 / bottom=888`，没有出界；恢复窗口后仍在安全范围内。
- 竖屏预设：`500×352 → 500×560`，按钮从「竖屏」变「横屏」；再点恢复 `500×352`。
- 播放能力：P296 起 mobile URL 固定 `autoplay=1`，打开后视频从 00:00 开始推进（截图时 00:49），控制条可见；旧桌面版曾用 `autoplay=0` 停 00:00。
- 旧笔记来源：`刘秀的军事才能被夸大了？` 的 front matter 只有 `原始链接`，改动后 byline 出现「原视频」，iframe 指向 `BV1D9ySzsEmk`。
- P294 历史收窄（260×527 实际窗口）：header **36px**、footer **28px**；顶栏只有拖动柄+「原视频」+竖屏/关闭，底栏只有「B 站播放器」+「在浏览器打开」，无横向溢出；截图 `shots/p294/player-frame-crop-final.png`。P372 已改为 46/32 的媒体卡片结构。
- `cargo test --lib` **317 passed / 0 failed / 8 ignored**（P294 历史）；`npm run build` main **661.85 kB / gzip 222.45 kB**、CSS **288.20 kB**（P297 历史）。
- P372 截图：`shots/p372-video/before.png`、`before-restored.png`、`after-final-light.png`、`after-final-dock.png`、`after-final-dark-dock.png`、`after-1746-default.png`、`after-min-260.png`、`after-min-300.png`、`after-wide-760.png`、`after-1746-portrait.png`。
- 历史截图：`shots/p296/autoplay-clean.png`、`shots/p294/player-gate-crop.png`（P295 历史）、`shots/p294/player-frame-crop-final.png`、`shots/p293/video-float-default-1660.png`、`video-float-rail-1440.png`、`video-float-1660.png`（旧版参考）；`shots/p292/` 保留第一版右侧 dock 的历史截图。

## 5. 诚实清单

- 真实鼠标点击播放键没有单独验收；P296 打开即播已证明同 iframe 能播放。进度拖动是用 iframe 自己的 CDP 鼠标事件分段拖动验证的（42.7→153.1s），真实鼠标拖动仍需你手试。
- 浮动窗会盖住它下面的正文/页边，不会自动避让或吸附；需要用户拖开。这是自由摆放的代价。
- 位置/尺寸是全局记住的，不按笔记区分；换一篇视频笔记会复用上一次的位置。
- 最小 260×200、最大 760×760；不支持旋转、全屏吸附、多显示器窗口外摆放（始终夹在当前窗口内）。
- 必须联网；B 站播放器可能显示广告、登录提示、“进入哔哩哔哩观看更高清”，高清/会员内容不保证。
- 打开即播，会一打开就出声（这是 P296 的明确取舍）；没有静音记忆。
- 不能阻止 B 站写 `last_play_time_record`；只是每次加载用 `t=0` 覆盖。浮动窗的位置/尺寸记忆是另一套，仍保留。
- 控制条闲置后会自动隐藏，点一下画面即可；260 宽时 slider 只有约 72px，拖动精度有限，拉宽面板更好。
- 不下载、不缓存视频，不保存播放进度；关闭即停止并从头开始。
- 竖屏/横屏不自动识别，需要用户点「竖屏」或手动拉高。
- iframe 与主应用共享 WebView2 的 B 站 cookie；登录状态可能沿用，但应用没有主动管理 B 站账号。
- 顶栏标题来自笔记标题，UP 主来自 byline/来源元数据；两者都可能被截断，完整标题看 hover。应用读不到 iframe 内的真实播放状态，所以不显示“正在播放/已暂停”或伪造进度。
- 260–310px 窄窗会主动隐藏来源行、UP 主和音量数字；这是容器查询的取舍，不是数据丢失。
- 没有重打安装包。
