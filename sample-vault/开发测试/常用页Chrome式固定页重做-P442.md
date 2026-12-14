# 常用页 Chrome 式固定页重做（P442）

日期：2026-12-09

## 结论

这次不是继续修上一版“图标瓦片 + 应用卡片”的风格，而是把常用页整体推翻为浏览器模型：

- 顶部是连续标签带：固定页显示为 38px 宽的图钉标签，只有站点图标和右下角蓝色图钉标记；普通网址显示为 232px 宽的可变标签，带标题和关闭按钮。两类标签之间有分隔线。
- 第二行是地址工具条：后退、前进、刷新、地址栏、系统浏览器打开、关闭当前标签。
- 下方左侧是常驻固定页栏，右侧是当前标签的网页窗口。固定页栏不会被网页替换，切到普通标签时仍然保留。
- 每个标签各自挂载一个宿主原生 WebView；切换标签时只显示当前 WebView，其他 WebView 隐藏，不销毁。

固定页栏改成浏览器书签式密度：34px 行高、16px 站点图标、单行标题；分组头 24px，搜索、分组筛选和排序压在同一列。背景和文字仍使用文溯外壳 token，没有照搬 Chrome 的配色。

## 关键交互

- 点左侧固定页：打开或复用图钉标签。固定页被站点重定向到登录页后，再次点击仍按最初的收藏 URL 复用，不会反复新建标签。
- 点顶部 `+`：新建空白普通标签；在地址栏输入网址后变成可变网页标签。
- 关闭图钉标签：只关闭网页视图，左侧固定页入口仍在。
- 切换普通标签：当前固定页 WebView 和普通页 WebView 都按 active 状态显示/隐藏。
- 固定页搜索、分组筛选、最近排序、编辑/删除弹窗仍保留。

## 修复的真实问题

嵌入态插件面板沿用了旧弹窗的 `display:flex; place-items:center` 规则，导致插件 iframe 的高度超过固定页栏并被垂直居中，向上溢出盖住标签栏和地址栏。现在对嵌入态显式设置 `align-items: stretch`、`justify-content: flex-start`、`height/max-height: 100%`，iframe 严格贴合固定页栏。

## 验证

- 插件 `npm run verify` 通过；`npm run install:local` 安装到 `%APPDATA%\com.yebian.notes\plugins\commonpages.workbench`。
- 主仓 `npm run build` 通过。
- 真实 dev Tauri 窗口用 Win32 `PrintWindow` 验收，子 WebView 能正确合成进窗口截图；不是只看 CDP 页面截图。
- 900、760、520 CSS 宽度下 `scrollWidth == innerWidth`，无横向溢出；520 宽时固定页栏自动收至 224px，右侧网页约 234px。
- 浅色、深色各截一张；固定页内网站点图标实际显示为图片，不是首字母。
- 打开内网固定页后被重定向到 `/users/sign_in`，再次打开同一固定页仍只有 1 个图钉标签、1 个普通标签。
- 固定页搜索“数据”返回 1 条；清空后恢复全部。

截图：

- `shots/commonpages-v2-native-900.png`
- `shots/commonpages-v2-native-520.png`
- `shots/commonpages-v2-native-dark-900.png`
- `shots/commonpages-v2-900-light.png`
- `shots/commonpages-v2-900.png`
- `shots/commonpages-v2-760.png`
- `shots/commonpages-v2-520.png`

## 诚实边界

- 没有重跑 1000/5000 条性能基准；旧数字属于 96px 卡片布局。当前 34px 行高仍使用同一套虚拟滚动与分块存储。
- 图钉标签的蓝色角标是文溯自己的固定页语义，不是 Chrome 原生图钉标签的逐像素复刻。
- 没有标签会话恢复、下载管理、登录态隔离或崩溃恢复；关闭标签会关闭对应 WebView。
- 站点图标仍依赖宿主 `favicon:read`，登录后才有图标、脚本生成图标或返回不支持格式的站点会回退首字母。
- 窄窗 520px 下可用但网页区域只有约 234px，不把双栏强行折叠成单栏；这是保留固定页常驻入口的取舍。
## P443：标签栏改用开源 chrome-tabs 几何（2026-12-09）

P442 的标签栏仍是自搓的“圆角白卡”，固定页和普通标签叠在一起像悬浮卡片。这一轮不再手调，直接采用 [`chrome-tabs`](https://github.com/adamschwartz/chrome-tabs)（MIT，1.8k stars）的几何参数：

- 36px 标签高、9px 内容边距、19px 相邻标签重叠、52% 宽的左右 SVG 肩部（固定曲率，不随标签宽度拉伸）。
- 1px 分隔线；active 标签填 surface 色，未激活标签保持透明，hover 才显示浅填色。
- 4px 工具条色底边，让 active 标签和地址栏连成一体，而不是浮在标签带上。
- `+` 紧跟最后一个标签；标签多时先按 flex 收缩到 76–86px，再横向滚动。
- 固定页仍是 40px 图标标签 + 蓝色图钉角标，作为与普通标签的区分。

实现上没有把 chrome-tabs 的 DOM 组件直接塞进 Vue：它在内部用绝对定位和 Draggabilly 管理标签，会和 Vue 的标签状态、原生 WebView 生命周期抢 DOM。这里只移植 MIT 的几何常量和 SVG 形状，状态仍由 `CommonPagesPaneView.vue` 管理。同时删掉了 `plugins.css` 里旧的 `.cp-tab*` 规则（约 3.4KB），标签样式只剩 `commonpages.css` 一处来源。

验证：

- `npm run build` 通过（main 947.75kB / gzip 307.01kB，CSS 492.50kB / gzip 75.65kB）。
- 1607px 宽、9 个标签时每个收缩到 205px，`+` 紧跟末尾。
- 520px 窗口下 3 个标签无横向溢出。
- hover 有浅填色和关闭按钮；active 标签与地址栏连成一体；固定页复用仍只有 2 个标签；关闭标签后 active 落到相邻标签。
- 截图：`shots/commonpages-v4-final.png`、`commonpages-v4-tabs-many.png`、`commonpages-v4-tabs-hover.png`、`commonpages-v4-tabs-dark.png`、`commonpages-v4-520.png`。

诚实边界：

- 没有标签拖拽排序、标签会话恢复、下载、登录态隔离或崩溃恢复。
- 这是 chrome-tabs 的经典 Chrome 形态，不是对 2026 年当前 Chrome 版本的逐像素复刻。
- 标题仍用省略号截断，没有做 Chrome 的渐变遮罩。
- 未重跑 1000/5000 条性能基准。
## P444：取消顶部图钉窄标签（2026-12-09）

左侧栏已经承担固定入口，顶部再缩成 40px 图标图钉属于重复，而且看不到标题。现在：

- 顶部只保留一种标签：固定页和普通页都是 250px 可变标签，显示 16px 站点图标、完整标题（超长省略号）和关闭按钮。
- 删除 `.is-pinned`、蓝色图钉角标、固定页专用关闭态和对应媒体查询。
- 点击左侧固定页仍复用同一个标签（`fixedKey` 逻辑不变），不会重复开。
- 新标签页提示改为「固定页入口常驻左侧栏 / 打开的网页都是普通标签」。

验证：`npm run build` 通过；真实 dev 窗口里「数据要素算力平台」以 250px 普通标签完整显示，再次点击左侧固定页仍只有 2 个标签。截图 `shots/commonpages-v5-normal-tabs.png`。

边界：标签仍无拖拽排序和会话恢复；固定页语义只存在于左侧栏和复用逻辑中。
## P445：按 chrome-tabs 实测值校正标签内边距（2026-12-09）

P444 统一标签后仍有手调痕迹：favicon 距标签左边只有 9px、关闭按钮距右边 9px、标签 250px。这一轮不靠目测，直接把 `chrome-tabs` 原库下载下来，用 headless Chrome 以同样两条标签渲染并读取真实几何：

| 指标 | chrome-tabs 实测 | 修正前 | 现在 |
| --- | --- | --- | --- |
| 标签宽度 | 258px（240 内容 + 2×9 边距） | 250px | 258px |
| favicon 距左 | 21px（9 边距 + 8 padding + 4 margin） | 9px | 21px |
| 标题距左 | 45px | 33px | 45px |
| 关闭按钮距右 | 17px（9 边距 + 8 padding） | 9px | 17px |
| 分隔线上下 | 7px | 8px | 7px |

同时把标题截断从省略号改为 chrome-tabs 的右侧 24px 渐变遮罩，active 标题色改为接近 Chrome `#45474a` 的 `rgb(74,76,80)`，inactive hover 填充改为 `surface 64% + 标签带底色`。

验证：dev 实测 `258 / 21 / 45 / 17`；`npm run build` 通过。对照图 `shots/commonpages-v6-tabs-reference-compare.png`（上：chrome-tabs 原库；下：文溯），完整窗口 `shots/commonpages-v6-tabs-aligned.png`。

边界：inactive 标签的关闭按钮仍只在 hover 时出现（现代 Chrome 行为；原库常显 0.8）；没有拖拽排序与会话恢复；不是对 2026 版 Chrome 的逐像素复刻。
## P446：改用当前 Chromium 几何（2026-12-09）

P445 的参考对象是 2019 年的 `chrome-tabs` 演示库，不是当前 Chrome。最直接的证据是它只有 36px 标签高、9px 内容边距、4px 白色底条，而 Chromium 现在用的是 41px 标签条和 256px 标签。另一个实际问题是关闭 X 用 Lucide 的 24 视框缩到 10px，真正画出来的笔画只有约 5px，所以又小又淡。

这一轮不再参考第三方演示库，直接对照 Chromium 源码：

| 来源 | 还原的数值 |
| --- | --- |
| `chrome/browser/ui/tabs/tab_style.cc` | 标签 256px = 232 主体 + 两侧各 12px 底部延伸；顶角 10、底角 12；重叠 18px；分隔线 2×16 |
| `chrome/browser/ui/layout_constants.cc` | 标签条 41px；strip padding 6；toolbar overlap 1；内容左右内缩 20px；关闭按钮 14px |
| `chrome/browser/ui/views/tabs/common/horizontal_tab_style_views.cc` | active 为带脚轮廓；hover 为独立的 232×28 圆角块 |

实现结果：

- active 标签用自绘 SVG 填充和描边，底部延伸盖住 1px 工具条分隔线；inactive hover 是独立圆角块，不再有旧版肩部。
- favicon 距标签左边 20px、标题距左 44px、关闭按钮距右 20px；标题用 Chrome UI 字体栈和 24px 渐变遮罩。
- 关闭按钮改为 14×14 自绘 X（笔画 1.4），`+` 改为 18px 图标和 28px 圆形 hover。
- 颜色仍走文溯 `--shell-*` token，没有照搬 Chrome 的固定色值。

验证：dev WebView2 实测标签 `256×41`、favicon 左距 20、标题左距 44、关闭按钮右距 20 且为 `14×14`；`npm run build` 通过（main 946.86kB / gzip 306.81kB，CSS 492.50kB / gzip 75.65kB）。截图 `shots/commonpages-v7-chrome-metrics.png`、`commonpages-v7-tabbar.png`、`commonpages-v7-hover-tabbar.png`、`commonpages-v7-final.png`。

诚实边界：

- 标签宽度仍是 flex 收缩到最小 86px，没有实现 Chromium 的逐标签宽度分配；标签很多时会先缩再滚动，和 Chrome 的分配结果不完全一致。
- inactive 标签的关闭按钮只在 hover 时出现；没有拖拽排序、会话恢复、下载、登录态隔离或崩溃恢复。
- 未重跑 1000/5000 条性能基准。

## P447：路由切换时隐藏全部常用页原生 WebView（2026-12-09）

现象：从「常用」切到「打包」后，GitLab 页面仍覆盖在打包页上。CommonPages 在 App 中常驻 `v-show`，每个网页标签各挂一个 `common-browser-*` WebView2 子视图；`BrowserPanel` 的 `active` 只知道自己当前实例的 label，HMR/重载或旧实例留下的子视图脱离 Vue 生命周期，因此单靠前端状态隐藏不掉。

修复：宿主新增 `browser_sync_common(active)`，遍历 `app.webviews()`，只显示指定 `common-browser-*`，其余全部隐藏；CommonPages 在进入/离开、活动标签变化和卸载时调用。单个 hide 失败不会中断其余 view 的清理。

验证：真实 dev 1400×900 复现残留后修复；两个标签从「常用」切到「打包」无残影，返回「常用」后活动标签正常恢复；新建标签正常加载。`npm run build` 通过，宿主 `cargo check --lib --no-default-features` 通过。截图 `shots/commonpages-after-pack-fixed.png`、`shots/commonpages-pack-two-tabs-fixed.png`、`shots/commonpages-return-fixed.png`。

诚实边界：孤儿 WebView 只是被隐藏，仍占用 WebView2 进程和内存，没有按当前标签集合主动 close 未知 label；标签会话恢复、拖拽排序、下载和登录态隔离仍未做。
