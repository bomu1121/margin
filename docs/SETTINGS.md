# 设置中心（P357）

> 目标：把设置从「制作台里的附加面板 + 一堆平铺表单」改成和 Codex 外壳同一套语言的应用级设置中心。
> 本文记录信息架构、交互契约、视觉规则和验收命令；具体数值以 `settings.css` 和 `measured.json` 为准。

## 1. 一个入口，九节四组

唯一入口是 `#/settings`；左栏是设置专属列表，不再复用制作台侧栏。

| 分组 | 一级节 | 说明 |
| --- | --- | --- |
| 通用 | 外观 | 明暗模式、主题 |
| 通用 | 阅读 | 字号、行距、版心、正文字体、划词底色、预览 |
| 通用 | 快捷键 | 当前版本真实键位，可筛选 |
| 通用 | 存储 | 笔记库、索引、本地任务数据、清理 |
| 制作 | 默认任务 | 默认模式、失败重试、默认写作配方 |
| 制作 | 模型与检索 | AI 模型 / 语音识别 / 联网检索 / RAG / 视觉评审 / 术语校正 |
| 制作 | 自动化 | 自动检查 / 通知 |
| 连接 | 账号与连接 | B站账号 / 云同步 / MCP 连接 |
| 应用信息 | 关于 | 版本、环境、产品边界 |

制作台不再渲染 `ProductionSettings`。制作台的设置按钮、侧栏设置按钮、同步 popover 的「同步设置」、B站登录入口都跳到这里，保存逻辑仍走原来的 Rust 命令，没有第二套假设置。

## 2. 路由与兼容

- 无内嵌 tab：`#/settings/appearance`、`#/settings/reading`、`#/settings/shortcuts`、`#/settings/storage`、`#/settings/studio`、`#/settings/about`
- 有内嵌 tab：`#/settings/models?tab=ai`、`#/settings/automation?tab=auto`、`#/settings/connections?tab=bili`
- 旧地址全部做别名并 `router.replace` 到新地址，避免历史深链失效：

| 旧地址 | 新地址 |
| --- | --- |
| `production / ai / asr / search / rag / visual / glossary` | `models?tab=…` |
| `make` | `studio` |
| `auto / automation / notify` | `automation?tab=…` |
| `bili / accounts / sync / mcp` | `connections?tab=…` |
| `data` | `storage` |
| `editor` | `reading` |
| `advanced` | `about` |

## 3. 视觉规则

- 左栏 264px：`--shell-sidebar-bg` 底、1px `--shell-border` 右分隔线、31px 行高、7px 圆角；分组标题 10.5px / 600；选中 `--shell-selected`，hover `--shell-hover`。
- 内容区：`max-width: 900px`、`padding: 44px 52px 120px`，居中于主区；无卡片、无阴影、无衬线大标题。
- 标题：一级 24px / 600，组标题 13.5px / 600，正文 12.5px / 1.65，说明 11.5px / 1.55。
- 控件：输入框 34px 高，按钮 30px 高，开关 30×18，统一 7–8px 圆角；颜色全部映射到 `--shell-*` token，明暗两套只改 token。
- 长说明收进 `<details class="prod-notes">` 或 `.settings-note-disclosure`；页面上先给结论和控件，再给边界。

## 4. 交互契约

- 搜索：左栏搜索框过滤左侧分类，并在内容区列出跨分类结果；`↑/↓` 选择、`Enter` 打开、`Esc` 清空；结果带「分类 / 子分类 / 标题 / 说明」。
- 内嵌 tab：下划线式 tab bar；切换只改 query，不卸载一级页面；`models` 有 6 个 tab，`automation` 2 个，`connections` 3 个。
- 切换一级节或内嵌 tab 时，内容区滚回顶部；搜索、旧路由别名、窄屏下拉不受影响。
- 开关：使用 `role="switch"` 的 30×18 按钮，不再使用原生 checkbox；开启态黑底（深色主题白底 + 深色圆点），关闭态半透明轨道。
- 开关行：左侧标题 + 一句解释，右侧开关；行高 56px，行间 1px `--shell-border-light`。
- 术语校正：每个术语一行五列（规范名 / 别名 / 上下文 / 歧义 / 删除），去掉一张术语一张卡片的布局。
- 危险操作：清理失败任务保留二次确认；删除术语即时生效但仍在保存时落盘。
- 窄屏：≤760px 左栏变成「设置 + 关闭 + 下拉选择」；≤560px 开关行改为纵向，账号动作换行。

## 5. 页面要点

- **外观**：明暗模式 segmented control；主题列表四行，只靠右侧 check 表示选中，不再整行铺色。
- **阅读**：字号 / 行距 / 版心 / 正文字体四组 segmented control；新增「划词底色」，可选赭石（跟随主题）、石青、陶红、黛绿或自定义取色，默认石青，只改正文与史料阅读器的 `::selection`，不改变已有标注颜色；选择写入 `yebian.reading.v1`，恢复默认回到石青。
- **存储**：笔记库路径 + 打开文件夹；索引四格统计 + 重建；本地任务四格统计 + 三条清理；底部存储边界。
- **B站账号**：单行账号卡（头像 / 昵称 / UID / 状态 / 重新登录 / 退出）+「登录后可做什么」三行说明 + 管理 UP 订阅。
- **云同步**：服务器与身份、健康探针、自动同步开关 + 拉取间隔、保存 / 手动同步、设备游标、同步范围。
- **自动化**：预算条 + 检查开关 2 行 + 频率与上限 3 列 + 托盘与启动 2 行 + 退避规则折叠。
- **通知**：系统通知、提示音两个开关行，保存写入原有偏好。
- **MCP**：配置文件路径、JSON 编辑器、撤销 / 测试 / 保存；边界与风险收进折叠区。
- **关于**：黑色应用标记、主题 / 笔记库 / 笔记与标注、边界说明。

## 6. 验收

前置：`npm run dev:app` 正在运行，窗口未最小化，CDP `9222` 可用。

```powershell
$env:CDP_TARGET='localhost:1420'
node --no-warnings tools/verify-settings.mjs
node --no-warnings tools/verify-shell.mjs
node --no-warnings tools/verify-panels.mjs   # 需要先打开一篇有对话历史的笔记
node --experimental-sqlite --no-warnings tools/verify-sidebar.mjs
node --no-warnings tools/verify-scrollbars.mjs
node tools/probe-codex-shell.mjs --diff docs/codex-shell-baseline.json
npm run build
cargo check --manifest-path src-tauri/Cargo.toml --no-default-features
cargo test --manifest-path src-tauri/Cargo.toml --lib --no-default-features
```

`verify-settings` 当前 33 项：默认路由、九节四组、无「规划中」、八个导航目标、模型 6 tab、tab 切换、术语平铺、切换分类滚回顶部、搜索「同步」只命中云同步、B站行布局、自动化 4 开关、通知 2 开关、RAG/视觉开关行、MCP 编辑器、四个旧别名、760px 移动端下拉、存储统计与清理。

## 7. 诚实边界

- 设置只在本机；云同步没有账号/扫码登录，仍是服务器地址 + 笔记库 ID + Token。
- 通知偏好是真实保存，但没有「发送测试通知」按钮，避免做一个没有后端契约的假动作。
- MCP server 不是沙箱；页面只做说明，不改变权限模型。
- 制作类页面仍暴露服务商、模型、价格等引擎内部字段；这轮做的是重组、降噪和统一控件，不是把引擎能力删掉。
- 未重打安装包；本轮验收是 dev WebView2 + CDP 截图。

## 8. 文件地图

- 路由与壳：`src/views/SettingsView.vue`、`src/lib/settingsSections.ts`
- 通用页：`src/components/settings/SettingsAppearance.vue`、`SettingsReading.vue`、`SettingsShortcuts.vue`、`SettingsData.vue`、`SettingsAbout.vue`
- 连接页：`src/components/settings/SettingsBili.vue`、`SettingsMcp.vue`
- 共用控件：`src/components/settings/SettingsSwitch.vue`、`SettingsTabBar.vue`
- 制作表单：`src/components/production/ProductionSettings.vue`（`embedded` 模式）
- 样式：`src/styles/settings.css`（设置专属）、`src/styles/shell.css`（外壳 token）
- 回归：`tools/verify-settings.mjs`
