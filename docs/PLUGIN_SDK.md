# 插件开发套件（P396）

- ZIP 旁若存在 `<name>.zip.sha256`，`plugins_install_zip` 会在打开 ZIP 前流式计算 SHA256 并强制比对；校验文件最多 4 KiB，取第一个 64 位十六进制值，大小写不敏感。不匹配返回明确错误并保留当前安装，不会进入覆盖或降级流程。
2026-12-08。目标：把“每个面板插件都要改宿主”变成“声明能力即可接入”，并给同时在开发的多个插件一条统一的对接路径。

> 后续里程碑、四个插件的迁移顺序和技术债见 [`PLUGIN_ROADMAP.md`](PLUGIN_ROADMAP.md)。

## 1. 两种面板协议

| 协议 | 判定 | 消息前缀 | 状态 |
| --- | --- | --- | --- |
| 旧协议 | `context` 是 `git-workbench` / `weekly-workbench` / `resource-workbench` / `commonpages-workbench` | `gitpane:` / `weekpane:` / `resourcepane:` / `commonpages:` | 冻结，只修 bug；不再新增分支 |
| 新协议 | `context: "workbench"` | `pane:` | 推荐；所有新插件都用这个 |

新协议的面板在清单里声明 `capabilities`，宿主按能力校验权限和方法。新增一个只用现有能力的插件，不需要改 `PluginPanelHost.vue`。

## 2. 清单

```json
{
  "id": "example.workbench",
  "name": "Example",
  "version": "0.1.0",
  "apiVersion": 2,
  "minAppVersion": "0.1.0",
  "main": "main.js",
  "permissions": ["git:read"],
  "panels": [
    {
      "id": "workbench",
      "title": "Example",
      "url": "https://example.invalid/",
      "local": "index.html",
      "width": 1280,
      "height": 800,
      "context": "workbench",
      "capabilities": ["git.read"],
      "fields": []
    }
  ]
}
```

规则：

- `context` 必须是 `workbench` 才能声明 `capabilities`；反过来，旧 context 声明能力会被拒绝。
- 每个能力要求的权限必须同时写进 `permissions`，否则清单报错，插件页直接显示原因。
- 未知能力直接报错，不再静默失败。
- `minAppVersion` 为空表示不限制；示例 `0.1.0` 表示必须文溯 0.1.0 或更高。
- `capabilities` 可以为空：纯展示面板仍然能用主题、`active`、`storage`、`browser.open`。
- 一个面板最多 8 个能力，`context`、`capabilities`、`permissions` 三者一起决定它能做什么。
- `devPaneUrl` 是 debug 专用的本地开发入口，只接受 `http://127.0.0.1:<port>` / `http://localhost:<port>`；release 构建会忽略。用法见 §7。

## 3. 能力表

宿主目前只开放以下能力。能力名和权限都由宿主定义，插件不能自定义。

| 能力 | 需要权限 | 允许的方法 |
| --- | --- | --- |
| `git.read` | `git:read` | `listRepos` `summary` `addRepo` `removeRepo` `status` `log` `branches` `diff` `commitFiles` `commitDiff` `gitOutput` `pickRepoFolder` |
| `git.write` | `git:write` | `stage` `unstage` `stageAll` `unstageAll` `commit` `fetch` `pull` `gitAction` |
| `week.read` | `git:read` | `listRecent` `listSelected` `saveSelection` `getAuthorFilter` `saveAuthorFilter` `inspect` `scan` `pickRepos` `pickRepo` `pickScheduleFiles` `previewScheduleImport` `saveScheduleSource` `listScheduleSources` `getScheduleSource` `updateScheduleSource` `deleteScheduleSource` `createScheduleItem` `updateScheduleItem` `deleteScheduleItem` `listNextWeekPlanCandidates` `listReports` `loadReport` `saveReportDraft` `updateReportMeta` `deleteReport` |
| `week.ai` | `git:read` + `ai:use` | `generate` |
| `week.archive` | `git:read` + `notes:write:week` | `listFolders` `saveArchive` |
| `resource.read` | `resources:read` | `snapshot` `metricsSummary` `metricsRecent` `panelSummary` `panelRecent` `plugins` |
| `resource.write` | `resources:write` | `clear` `baseline` `benchmark` |
| `groupferry.read` | `groupferry:read` | `health` `dashboard` `systemStatus` `clips` `assetData` `assetsData` `drafts` `draft` `groups` `batches` `batch` `events` `batchEvents` `agents` `harvest` `harvestMatches` |
| `groupferry.write` | `groupferry:write` | `addTextClip` `addImageClip` `addImageClips` `deleteClip` `createDraft` `draftFromClips` `updateDraft` `duplicateDraft` `deleteDraft` `createGroup` `updateGroup` `deleteGroup` `syncGroups` `createBatch` `send` `startBatch` `pauseBatch` `resumeBatch` `cancelBatch` `retryBatch` `rebuildBatch` `pauseAll` `addWatchGroup` `updateWatchGroup` `deleteWatchGroup` `setHarvestEnabled` `scanHarvest` `hideHarvestImage` `keepHarvestImage` `harvestToDraft` |
| `groupferry.runner` | `groupferry:runner` | `runnerInfo` `setAllowLive` `regenerateToken` `loginStatus` `loginStart` `loginCancel` `relayInfo` `configureRelay` `createPairing` |
| `pack.read` | `pack:read` | `projects` `branches` |
| `pack.run` | `pack:run` | `switchBranch` `build` `cancel` `openOutput` |
| `vibefather.read` | `vibefather:read` | `tutorials` `snapshot` `imports` `importDetail` `inspectFolder` `logs` |
| `vibefather.manage` | `vibefather:manage` | `pickFolder` `saveProject` `deleteProject` `saveImport` `deleteImport` |
| `vibefather.run` | `vibefather:run` | `start` `stop` `openPreview` `openFolder` |

新增能力的最小改动：在 `src/lib/pluginCapabilities.ts` 注册一条，并在 `src-tauri/src/plugins.rs` 的 `CAPABILITIES` 加同名条目（权限集合）。两处不一致会被 Rust 清单校验挡住。

### 3.1 笔记与联网权限

`notes:read` 现在拆成两档，旧权限仍保留：

| 权限 | 行为 |
| --- | --- |
| `notes:read:current` | 命令插件只能读取当前打开的笔记；`margin.notes.read` 传入其他 id 会被宿主直接拒绝，不弹确认 |
| `notes:read:all` | 可以读取任意笔记；每次读取当前笔记以外的内容，宿主都会弹一次“仅允许这一次”确认，拒绝后不会返回正文 |
| `notes:read` | 旧权限，等同 `notes:read:all`（含跨笔记一次性确认）；新插件请改用上面两档 |
| `notes:write:week` | 只给 `week.archive` 用：列出当前笔记库文件夹，并把一份周报归档写到指定文件夹；文件名去重、front matter 由宿主生成，不开放通用编辑 |

一次性确认只对那一次调用有效，不写入 `state.json`、不跨命令复用。内置「江山时序」已改为 `notes:read:current`（1.0.15）。

面板联网按域名声明：

```json
"permissions": ["network:api.example.com", "network:*.example.com"]
```

- `network:<host>` 只接受小写 DNS 域名；可写 `*.example.com`（至少两级域名，不能 `*.com`），或 `network:*` 表示任意域名。
- 不允许 IP 字面量、`localhost`、`.local` / `.internal`、scheme、端口和路径。
- 宿主给插件站点加 CSP：未声明联网时 `connect-src 'self'`；声明后只放行对应域名的 `https/wss` 连接、图片和媒体。远程脚本仍被 `script-src 'self'` 拦截。
- CSP 同时禁止嵌套 frame、`object`、表单提交和 `<base>` 改写；面板应是单页应用，不要依赖 iframe 或表单跳转。
- 命令 Worker 仍然完全禁止联网（`fetch` / XHR / WebSocket / `importScripts` / 子 Worker 都在运行前被锁掉），`network:` 只影响面板站点。
- `permissions` 最多 16 项。

## 4. 消息协议

iframe → 宿主：

| 消息 | 字段 | 说明 |
| --- | --- | --- |
| `pane:ready` | 无 | 页面已加载，请求主题和 active 状态 |
| `pane:painted` | 无 | 插件真实外壳（标题栏、导航、局部 QuietLoad）首帧已绘制，宿主撤掉 Boot 浮层 |
| `pane:hydrated` | 无 | 首份真实数据已渲染；只用于性能指标和诊断，不控制宿主浮层 |
| `pane:rpc` | `{ id, capability, method, params }` | 调用能力；`id` 由插件生成，≤128 字符 |
| `pane:cancel` | `{ id }` | 取消对应调用；宿主会终止后端任务（`week.ai` 可用） |
| `pane:close` | 无 | 请求关闭面板 |

宿主 → iframe：

| 消息 | 字段 | 说明 |
| --- | --- | --- |
| `pane:theme` | `{ theme, mode, tokens }` | 主题名、明暗和宿主 CSS 变量 |
| `pane:active` | `{ active }` | 面板是否可见 |
| `pane:rpc-progress` | `{ id, stage, percent, message }` | 长任务阶段进度；`percent` 0–100 |
| `pane:rpc-result` | `{ id, ok, result }` 或 `{ id, ok: false, error }` | 能力调用结果 |

宿主只接受当前 iframe 的消息，并校验 `event.origin`；能力、方法、权限三层都通过才会执行。错误文本会原样回到插件，便于在界面上显示“缺少权限：git:write”而不是空白。

存储、浏览器和站点图标是独立于能力的通用消息，所有面板都能用：

- `host:storage-get` / `host:storage-set` → `host:storage-result`，需要 `storage:readwrite`
- `host:browser-open` → `host:browser-result`，需要 `browser:open`
- `host:favicon-get` → `host:favicon-result`，需要 `favicon:read`。payload 为 `{ id, url }`，成功时 `value` 是图片 `data:` URL；只接受 http/https 页面 URL，宿主先读页面声明的 icon / apple-touch-icon，再回退 `/favicon.ico`、`/favicon.png`，不返回正文。共享 SDK 目前没有封装这个方法（CommonPages 使用手写 transport），面板可以直接 `postMessage`。
- `host:open-note` → `host:open-note-result`，payload 为 `{ id, noteId }`；宿主只允许跳到当前笔记库中存在的笔记，不返回正文。

## 5. SDK

`plugin-sdk/wensu-pane.ts` 是零依赖客户端，直接复制进插件即可。

```ts
import { applyThemeTokens, createPaneClient } from './wensu-pane'

const pane = createPaneClient()

const theme = await pane.ready()
applyThemeTokens(theme)

pane.onActive((active) => {
  if (active) void refresh()
})

const status = await pane.call<{ branch: string }>('git.read', 'status', { repo })

// 长任务：进度 + 取消。abort 会发 pane:cancel，宿主会停掉后端任务。
const controller = new AbortController()
const report = await pane.call('week.ai', 'generate', params, {
  timeoutMs: 120_000,
  signal: controller.signal,
  onProgress: (progress) => {
    console.log(progress.stage, progress.percent, progress.message)
  },
})
// controller.abort()

// 插件私有存储与宿主浏览器；分别需要 storage:readwrite / browser:open。
await pane.storage.set('reading.items.v1', JSON.stringify(items))
const raw = await pane.storage.get('reading.items.v1')
await pane.browser.open('https://example.com')

pane.markPainted()

// 首份真实数据渲染后再报告 hydrated；它只进入指标，不影响宿主浮层。
// 例如在数据 setState / DOM 更新之后：
pane.markHydrated()
```

- `call()` 默认 20s 超时；宿主默认 120s 看门狗，`week.ai` 为 300s；任一超时都会发 `pane:cancel`，不是只丢弃前端 Promise。
- SDK 文件顶部导出 `SDK_VERSION`（当前 **1.3.0**）。它跟踪 SDK 文件本身，不等同宿主版本；宿主 `apiVersion: 2` 接受 SDK 1.x。插件不要手改这份文件，同步与校验见下一节。
- `markPainted()` / `markHydrated()` 都是幂等的，并由 SDK 延后两帧发送，避免抢在 React/Preact 首次提交之前上报。`pane:painted` 控制宿主 Boot 撤除；`pane:hydrated` 只用于指标，宿主对未发送 `hydrated` 的旧插件会用会话总时长兜底。
- `pane:rpc-progress` 只对声明了长任务的宿主能力出现；`week.ai.generate` 当前阶段是 `scan / prompt / ai / validate / save / done`。
- `pane:cancel` 对不支持取消的能力只结束这次调用的等待；`week.ai.generate` 会真正取消 Git 扫描与模型 HTTP 请求。
- 不在 iframe 里（本地 `vite dev` 夹具模式）时，`ready()` 返回中性主题，`call()` 直接报错，不会卡住。
- `pane.storage.get(key)` / `pane.storage.set(key, value)` 读写当前插件私有存储；需要 `storage:readwrite`。key 为 1–128 字节，value 必须是字符串；宿主落在 `.storage/<plugin-id>.json`，不同插件互相隔离。
- `pane.browser.open(url)` 交给宿主在页边浏览器打开；需要 `browser:open`。非嵌入面板退化为 `window.open`。
- 站点图标没有 SDK 包装：直接发 `host:favicon-get`，需要 `favicon:read`；失败时宿主返回 `ok: false`，面板应回退到首字母或默认图标。
- SDK 不绑定框架；Preact、Vue、原生 TS 都能用。

### 5.1 同步 SDK 与漂移检查

宿主仓库是唯一源文件：`plugin-sdk/wensu-pane.ts`。插件仓库不要手工复制或修改，统一用宿主工具：

```bash
# 在 margin 仓库：把 SDK 拷到同级的 gitpane / resourcepane / weekpane
npm run sdk:sync

# 只同步一个
node tools/sync-plugin-sdk.mjs --only=weekpane

# CI / 发布前：只校验，不改文件
npm run sdk:check
```

`sync` 会同时写插件仓库根目录的 `sdk.lock.json`：

```json
{ "version": "1.3.0", "sha256": "<64 位>", "source": "margin/plugin-sdk/wensu-pane.ts" }
```

插件仓库的 `tools/check-sdk.mjs` 校验 `src/lib/wensu-pane.ts` 的字节哈希与 `SDK_VERSION` 是否匹配锁文件；三个仓库的 `npm run verify` 已包含 `sdk:check`，所以 CI 会在构建前失败。改 SDK 的正常流程是：在宿主改文件并升 `SDK_VERSION` → `npm run sdk:sync` → 各插件仓库跑 `npm run verify` → 分别提交。手改插件里的副本会直接报 `SDK bytes drifted`。

诚实边界：CommonPages 目前是手写 `transport.ts`（只有主题/存储/浏览器，没有能力 RPC），没有引入 `wensu-pane.ts`，因此**不在**同步清单里；等它实际使用共享 SDK 后再加入，不用空锁文件冒充已接入。

### 5.2 视觉基底：消费同一份 `workbench-base.css`

插件面板首先是文溯的一块工作区，不是独立产品。颜色、字体、密度和控件状态必须来自同一份公开基底：`plugin-sdk/workbench-base.css`。主窗口 `src/main.ts` 先导入它，`src/styles/shell.css` 不再保存第二份 token；插件、模板和示例也同步同一个文件。不要再从截图或旧页面里抄一份相似数值。

#### 统一视觉骨架：先分清归属，再选形态

可直接查看两份由真实共享样式驱动的设计预览：

- [插件统一骨架总览](design/plugin-skeleton.html)（桌面六种形态）：[截图](../shots/plugin-skeleton-overview.png)
- [插件骨架窄屏形态](design/plugin-skeleton-narrow.html)：[截图](../shots/plugin-skeleton-narrow.png)

插件面板不是一个独立产品，而是宿主壳里的一块工作区。顶栏和侧栏之所以曾经显得杂乱，是因为同一段像素被两个层同时解释。统一骨架按**所有权**划界，而不是按页面看起来需要几个栏来划界：

| 层 | 尺寸与位置 | 负责 | 不负责 |
| --- | --- | --- | --- |
| 宿主窗口壳 | `46px` 标题栏、`52px` 全局活动轨、`274px` 宿主侧栏（仅需要它的路由出现） | 应用标识、窗口拖动、全局命令、跨插件保留的全局导航、窗口控制、笔记库或制作台上下文 | 某个插件工作区内部的筛选、分组和列表 |
| 宿主 chrome / 模态外框 | 标签条、地址栏、分栏拖手；`46px` 模态标题与字段区 | CommonPages 的页面切换、地址与工具栏；历史地图等宿主管辖面板的标题、域名、沙箱标记、重载、关闭、字段、加载与恢复 | 让 iframe 再画一条应用标题栏、品牌、窗口按钮或第二个外框 |
| 插件工作区骨架 | iframe 从宿主 chrome 之后开始 | 当前工作区的命令栏、工作区内部导航、主内容、连续画布、检查器与 dock | 复制宿主标题栏、全局活动轨、宿主侧栏或窗口壳 |
| 插件业务内容 | `.wf-main` / `.wf-canvas-stage` / `.wf-inspector` / `.wf-dock` 内 | 当前工作区的列表、表单、详情、空状态、业务工具 | 再定义一套顶栏、侧栏、外层滚动容器或骨架尺寸 |

判断归属只需要问一句：**切换插件时，这段导航或外框会不会保留？** 会保留的应用级目的地属于 `52px` 全局活动轨；只在某个宿主路由出现的笔记树或上下文属于宿主侧栏；跟随当前工作区内容一起切换的筛选、分组或列表，才属于插件里的 `.wf-sidebar`。

插件内部的三个基本角色：

- `.wf-commandbar`：当前工作区标题、上下文、局部状态与工作区级操作。固定 `38px`，低于且轻于宿主 `46px` 标题栏。`.wf-topbar` 及 `.wf-topbar-*` 只保留为旧插件的兼容别名；新代码必须使用 `.wf-commandbar`、`.wf-commandbar-title`、`.wf-commandbar-context`、`.wf-commandbar-actions`。
- `.wf-sidebar`：仅属于当前工作区的目的地、筛选或列表。固定 `232px`、独立滚动、行高 `32px`、分组标题 `24px`。底色使用从宿主 `--shell-sidebar-bg` 再向 canvas 内收的 `--wf-workspace-rail`，所以在视觉上明确低于全局活动轨与宿主侧栏。
- `.wf-main`：唯一的主要滚动容器（`overflow: auto` + `scrollbar-gutter: stable`）。侧栏只滚自己的导航列表，页面内不要再套第二个纵向滚动区。

标准双栏骨架：

```tsx
<main class="wf-workbench wf-pane">
  <header class="wf-commandbar">
    <h1 class="wf-commandbar-title">工作区标题</h1>
    <div class="wf-commandbar-context">当前上下文 · 状态</div>
    <div class="wf-commandbar-actions">
      <button type="button" class="wf-btn wf-btn-sm">工作区操作</button>
    </div>
  </header>

  <aside class="wf-sidebar" aria-label="工作区导航">
    <div class="wf-sidebar-head">工作区目录</div>
    <div class="wf-sidebar-label">视图</div>
    <nav class="wf-sidebar-nav">
      <button type="button" class="wf-sidebar-row is-active" aria-current="page">全部</button>
    </nav>
    <div class="wf-sidebar-footer">辅助状态</div>
  </aside>

  <section class="wf-main">
    <div class="wf-page">
      <div class="wf-page-head">
        <div>
          <h2>页面标题</h2>
          <p>页面说明</p>
        </div>
      </div>
      <section class="wf-workspace-section">…</section>
    </div>
  </section>
</main>
```

同一条命令栏下，只选工作区真实需要的内容结构：

| 形态 | 根节点 | 结构 |
| --- | --- | --- |
| 标准双栏 | `.wf-workbench` | `commandbar` → 左 `232px` `.wf-sidebar` + 右 `.wf-main`；带全宽底栏时加 `.has-dock` 与 `.wf-dock` |
| 单栏仪表盘 | `.wf-workbench.is-single` | `commandbar` → `.wf-main`；没有内部导航就不留空侧栏 |
| 连续画布 | `.wf-workbench.is-canvas` | `commandbar` → `.wf-canvas-stage` → 可选 `.wf-dock`；可带 `248px` `.wf-inspector`（直接子元素会自动触发 `:has`，也可显式加 `.has-inspector`） |
| 宿主 chrome 主导的嵌入导航 | `.wf-embed-rail` | 宿主已有标签条、地址栏和页面切换时，iframe 内只画可拖宽的固定页列表；无命令栏、无品牌、无窗口外框、无第二道边框 |

宿主托管的插件模态复用同一套外框语义：`.plugin-panel` 非嵌入态统一为 `46px` 标题栏、`12.5px` 宿主字体、同一组圆角、边框与图标按钮；标题、域名、沙箱标记、重载、外部打开、关闭都在宿主侧。iframe 内只渲染业务内容，不再声明第二条标题栏。

窄屏 `680px` 以下只改变排列，不改变归属。宿主 `46px` 标题栏与 `52px` 全局活动轨始终保留；标准双栏改为「命令栏 → 侧栏条带 → 主区」，侧栏条带限高 `min(34vh, 220px)` 并只滚自己的导航；单栏保持「命令栏 → 主区」；带 `.has-dock` 时把全宽 dock 放在主区之后；画布改为「命令栏 → 画布 → dock → 检查器」，检查器限高 `min(32vh, 210px)` 并保留自己的滚动，不覆盖画布。`.wf-workbench` 负责给各区域分配剩余高度，页面不要自己写 `height: 100vh` 或重复声明骨架尺寸。业务样式只保留卡片、表单、列表、空状态等排版，token、骨架和控件规则全部来自公共层。

同步命令：

```bash
npm run styles:sync    # 写入六个插件仓库、脚手架模板和示例
npm run styles:check   # CI / 发布前检查字节漂移
```

每个目标仓库会有：

- `src/styles/workbench-base.css`：与主站同字节的公共层；
- `workbench-style.lock.json`：SHA256 锁；
- `tools/check-workbench-style.mjs`：独立校验器，接入 `npm run verify`。

公共层不只导出变量，还提供实际控件。插件优先使用这些类，不要再为按钮、输入框、Tab 各写一套：

| 控件 | 类名 | 基准 |
| --- | --- | --- |
| 输入 / 选择 / 多行 | `.wf-input` `.wf-select` `.wf-textarea` | 32px 高，7px 圆角，surface 底 |
| 字段容器 | `.wf-field` | 11.5px 标签，5px 间距 |
| 搜索框 | `.wf-search` | 32px 高，focus-within 2px 光晕 |
| 普通 / 主 / 幽灵 / 危险按钮 | `.wf-btn` `.wf-btn-primary` `.wf-btn-ghost` `.wf-btn-danger` | 30px 高，7px 圆角，0.13s |
| 图标按钮 | `.wf-icon-btn` | 28×28，7px 圆角 |
| 下划线 Tab | `.wf-tabs` + `.wf-tab` | 34px 高，active 为 ink 下划线，不是蓝色胶囊 |
| 分段控制 | `.wf-seg` | 中性底，active 为 surface 小块 |
| 复选框 | `.wf-check` | `accent-color: var(--shell-ink)` |
| 卡片 / 菜单 | `.wf-card` `.wf-menu` | 8px 圆角，shell 边框 |

宿主会在 `pane:ready` / `pane:theme` 的 `tokens` 里下发这些 CSS 变量，`applyThemeTokens()` 会把它们写到面板根节点：

| 用途 | 变量 | 浅色 fallback | 深色 fallback |
| --- | --- | --- | --- |
| 画布 | `--shell-canvas` | `#f3f3f3` | `#0d0d0d` |
| 侧栏 / 次级底 | `--shell-sidebar-bg` | `#f9f9f9` | `#131313` |
| 卡片 / 输入面 | `--shell-surface` | `#ffffff` | `#181818` |
| 正文 | `--shell-ink` | `#1a1c1f` | `#f4f4f4` |
| 次级正文 | `--shell-ink-2` | `#5b5d61` | `#b8b8b8` |
| 说明 / 占位 | `--shell-ink-3` | `#8b8d91` | `#8c8c8c` |
| 分隔线 | `--shell-border` | `rgb(26 28 31 / .085)` | `rgb(255 255 255 / .08)` |
| 悬停 / 选中 | `--shell-hover` / `--shell-selected` | `rgb(26 28 31 / .055)` / `.075` | `rgb(255 255 255 / .06)` / `.085` |

其他约束：

- 字体优先 `--shell-font`，不要硬编码 `Sora` 或其他展示字体。正文 `13px`；主 UI `12–12.5px`；辅助文字不低于 `10px`；代码 `10.5–11px`。
- 控件统一使用公共层的 `30px` 按钮 / `32px` 字段 / `34px` Tab；不要再写 `20–27px` 的迷你输入框。卡片圆角 `8px`。不要把所有按钮和输入框做成 `999px` 胶囊。
- 选中态用中性灰（`--shell-selected`）或 ink 下划线；蓝色只用于焦点环和语义链接。不要再做蓝色 active 胶囊。
- 页面标题 `20–22px / 600`，面板内区块标题 `13–15px / 600`。禁止 `30px+` 的营销页式大标题。
- 引入业务色时优先 `var(--blue)`、`var(--gold)`、`var(--green)`、`var(--red)`，不要再定义一套近似色。
- `index.html` 必须给 `html/body/#app` 预置中性首帧背景，并读取 `?mode=dark|light` 设置 `data-mode`，避免深色模式白闪。
- 窄屏先收间距和列数，不要靠缩小字号硬塞；`680px` 以下切到上述窄屏骨架，并保证操作仍可点、正文仍可读。

脚手架 `create-wensu-plugin/template` 和 `examples/example.workbench` 已自带 `src/styles/workbench-base.css`、锁和 `styles:check`；生成的新插件默认就有这套控件。校验器会检查导入路径是否真的能解析，而不仅是字符串存在，所以 `import './workbench-base.css'` 这种少一层目录的写法会直接失败。旧插件若仍有 `#f6f1e7`、`#fffaf0`、`Sora`、`clamp(30px, 5vw, 52px)`、大面积 `999px`，或自己重新定义 `20–27px` 输入框，应视为视觉漂移。

### 5.3 加载态：`QuietLoad` + `.wf-quiet`

插件不得再自己画多行骨架。统一使用 `plugin-sdk/quiet-load.tsx`（React 面板用 `quiet-load.react.tsx`），复制到插件仓库 `src/lib/quiet-load.tsx`；样式已在 `workbench-base.css` 的 `.wf-quiet` 里，不要在每个插件重复声明。

```tsx
import { QuietLoad } from './lib/quiet-load'

{loading && <QuietLoad label="正在读取仓库…" />}
{railLoading && <QuietLoad label="正在读取列表…" compact />}
```

固定规则：

- **原地刷新 / 切 tab / 切仓库 / 最小化恢复**：保留旧内容、选中项和滚动位置；加载超过 250ms 才出现一条 **2px 不确定进度线** + 一行低对比状态文字。不得重播骨架，也不得先清空再重画。
- **冷启动首次进入**：宿主 Boot 必须**第一帧就不透明显示**，并和插件真实外壳同头高、同底色；插件的真实外壳（标题栏 + 导航 + 局部 `QuietLoad`/本地状态文字）也必须在第一帧就位，不要延迟显示，更不要等数据加载完才画外壳。
- 加载态只允许一条 2px 线 + 一行低对比文字。没有多行灰条、没有居中转圈、没有整页遮罩。
- 宿主 Boot 在 `pane.markPainted()`（真实外壳首帧已提交）之后立即撤除；挂载后即可调用，SDK 会幂等并延后两帧，不要求等首份数据。数据加载永远留在插件内部，由局部 `QuietLoad` 或单行状态表达。
- 首份真实数据渲染完成后调用 `pane.markHydrated()`；它只写性能指标/诊断，不重新显示宿主 Boot，也不改变用户看到的加载态。
- 滚动容器保留 `scrollbar-gutter: stable`，避免滚动条出现时内容和右侧边缘横向跳动。
- 表格单元格、按钮等**局部单行状态**可以继续用文字（如“读取中…”），不需要塞一个块级加载态。
- 后台刷新、轮询、切 tab 不应再次发 `painted` 或重新挡住已经画好的面板；已经渲染过的面板不需要重复报告 `hydrated`。

## 6. 现有插件怎么接

| 插件 | 目标 context | 能力 | 要改的地方 |
| --- | --- | --- | --- |
| GitPane | `workbench` | `git.read` + `git.write` | 0.2.0 已迁移；消息前缀 `pane:`，RPC 带 `capability` |
| WeekPane | `workbench` | `week.read` + `week.ai` + `week.archive` | 同上；`generate` 要同时有 `git:read` 和 `ai:use`；归档保存要同时有 `git:read` 和 `notes:write:week`；0.3.1 起支持直接写入笔记库 |
| ResourcePane | `workbench` | `resource.read` + `resource.write` | 同上；0.2.0 已迁移，可作参考实现 |
| 常用页 / CommonPages | `workbench` | 留空 | 只用 `pane:` 主题/active/painted/hydrated；存储走通用消息 |
| 群渡 / GroupFerry | `workbench` | `groupferry.read` + `groupferry.write` + `groupferry.runner` | 0.3.0；面板只做素材、编排、群、记录和远程登录，数据在宿主；真实微信仍由独立 Python 执行端完成；[GitHub](https://github.com/bomu1121/groupferry)，已收录签名市场 |

迁移顺序（单个插件约 30 分钟）：

1. 清单：`context` 改成 `workbench`，加 `capabilities` 和 `minAppVersion`；权限保持不变。
2. 页面：前缀换成 `pane`，`ready` / `painted` / `hydrated` / `theme` / `active` 的消息名跟着换；首帧先画外壳并 `markPainted()`，数据就绪再 `markHydrated()`。
3. RPC：`{ type: 'pane:rpc', id, capability, method, params }`；把原来的方法名搬到 `method`。
4. 用 `npm run install:local` 或插件页「从 ZIP 安装」覆盖安装；`state.json` 里的启用状态、权限和设置不会丢，上一版会保存在隐藏目录。
5. 打开面板确认：主题生效、`pane:painted` 后宿主 Boot 消失且插件外壳已完整可见、首份数据到达后发 `pane:hydrated`、每个能力调用都有结果或明确错误。

旧协议不会立刻删除：已安装的 GitPane / CommonPages 和 WeekPane / ResourcePane 0.1.x 仍能用旧前缀运行，宿主保留兼容分支。等四个插件都迁移完，再删旧分支。

## 7. 安装与打包

- 本地开发：`npm run install:local`，或直接替换 `%APPDATA%\com.yebian.notes\plugins\<id>\`。
- 交付：GitHub Release 上传 `resourcepane.workbench-<version>.zip`、对应的 `.sha256` 和 `registry.json`；插件页「从 ZIP 安装」会校验路径、大小、清单和 id。
- ZIP 可以根目录放 `plugin.json`，也可以套一层目录；套层时只允许一个顶层目录。
- 覆盖安装只替换插件目录，保留 `state.json`；被替换的版本保存在 `plugins/.previous-<id>/`（`scan()` 跳过隐藏目录，不会当成第二个插件）。
- 新版本号低于当前版本时，`plugins_install_zip` 默认拒绝并返回 `检测到降级：A → B`。插件页捕获后显示行内「确认降级安装」，只有用户确认才以 `allowDowngrade: true` 重试。
- `plugins_rollback` 把当前目录与 `.previous-<id>` 交换；回滚后原当前版本变成新的上一版，所以可以再次切回。启用状态、权限和设置都在 `state.json`，不随目录交换丢失。
- 卸载会同时删除当前目录和 `.previous-<id>`；插件私有存储（`.storage/<id>.json`）**默认保留**，因为里面可能是用户唯一的数据。插件详情会显示存储占用；存在存储时卸载区提供「同时删除私有存储（大小）」，只有勾选才以 `removeStorage: true` 调用 `plugins_uninstall`。若插件目录已删除但存储文件清理失败，错误会明确说明“插件已卸载，存储清理失败”并给出路径，不会误报成整个卸载失败。
- `scan()` 会统计插件安装目录体积和私有存储体积（`sizeBytes` / `storageBytes`），插件页在「维护与详细信息」显示「安装体积」和「私有存储」；无存储时显示「无」。目录统计跳过符号链接，不跟随到插件目录外。
- 覆盖安装结果包含 `addedPermissions` / `removedPermissions`。插件页会保留一条权限变更提示；新增权限未授权时插件状态为「缺少权限」并暂停运行，用户点「授权并启用」后才恢复。只移除权限时保持原启用状态。

- 更新源：`plugin.json` 可选 `registry`，必须是 HTTPS；宿主「检查更新」只读取它，只有用户点「更新到 vX」才会下载并安装。推荐稳定地址 `https://github.com/<owner>/<repo>/releases/latest/download/registry.json`。最小格式：

```json
{
  "plugins": [
    {
      "id": "resourcepane.workbench",
      "version": "0.2.0",
      "zip": "https://github.com/bomu1121/resourcepane/releases/download/v0.2.0/resourcepane.workbench-0.2.0.zip",
      "sha256": "<64 位十六进制>",
      "minAppVersion": "0.1.0"
    }
  ]
}
```

- registry 也接受顶层数组或单对象。宿主最多读 64 KiB、8 秒超时，校验 id、`x.y.z` 版本、HTTPS ZIP、64 位 SHA256 和可选 `minAppVersion`；单个插件失败只写该条 `error`，不影响其他插件。
- 一键更新由 `plugins_install_registry_update` 执行：重新读取 registry，只接受 HTTPS ZIP（拒绝非 HTTPS 重定向），180s 超时，单包最多 64 MiB；流式下载并同步计算 SHA256。下载完成后要求 ZIP 内 `plugin.json` 的 id 与已安装插件一致、version 与 registry 声明一致，才调用 `install_zip`。任何一步失败都不改变当前版本和上一版。

### 市场索引（P419）

- 插件页「市场」读取统一 `catalog.json`，而不是每个插件各自的 `registry.json`。索引条目声明展示元数据和 `latest` 发布信息；安装仍走 `install_zip` 的路径/清单/权限校验。
- `plugins_catalog` 拉取索引：8s 超时、512 KiB 上限、`schemaVersion` 只接受 1、重复 id 整份拒绝；ZIP 必须 HTTPS，SHA256 必须 64 位十六进制，权限/能力必须是宿主已知名称。
- `plugins_install_catalog` 下载 ZIP 后校验 SHA256、实际大小和 ZIP 内 id/version，才调用 `install_zip`。失败不替换当前版本，临时文件会删除。
- 公开索引在 `https://github.com/bomu1121/wensu-plugins`，`main` 包含 `catalog.json` / `catalog.json.sig`。宿主默认读取 `https://cdn.jsdelivr.net/gh/bomu1121/wensu-plugins@main/catalog.json`；GitHub raw 仍是规范源，jsDelivr 只做镜像。
- debug 构建可用 `WENSU_CATALOG_URL=http://127.0.0.1:<port>/catalog.json` 联调；release 忽略该变量并强制默认 HTTPS 索引。
- 索引生成工具：`node tools/build-catalog.mjs --repos <dir> --out <catalog.json>`。它只聚合已有 `dist/registry.json` 和 `dist/<zip>.sig.json`，不重新打包；缺 release 签名默认报错，离线联调可加 `--allow-unsigned`。
- 已发布 catalog 用的是四个线上 release ZIP 的真实字节；catalog 内联 `signature`，release 资产不发布 `.sig.json`。更新 catalog 后要 purge jsDelivr 的 `catalog.json` 与 `catalog.json.sig`。

### Ed25519 签名（P420）

- 算法与载荷：Ed25519，标准 Base64。release 签名覆盖固定域分隔字节串：

```text
"wensu-plugin-v1\0" + id + "\0" + version + "\0" + sha256 + "\0" + minAppVersion
```

- `sha256` 必须是小写十六进制；`minAppVersion` 为空也保留末尾分隔符。索引签名覆盖 `catalog.json` 的原始字节，不能用格式化后的 JSON 重签。
- release 条目新增 `signature: { keyId, value }`；索引旁放 `catalog.json.sig`，格式同样是 `{ keyId, value }`。宿主只把验签结果写入 `signatureVerified` / `signatureError` / `verified`，不接受索引自称已验证。
- 宿主密钥环在 `src-tauri/src/plugin_signing.rs`，当前公钥 keyId 为 `wensu-plugins-2026`；未知 keyId、撤销 key、签名长度/Base64 错误和 Ed25519 验证失败都拒绝。
- 市场安装顺序：索引签名 → 条目字段 → 下载 → SHA256/大小 → release 签名 → ZIP 内 id/version → `install_zip`。release 签名缺失时市场安装直接拒绝；手动 ZIP 安装仍允许未签名包，详情标「未签名（手动安装）」。
- 工具：`tools/plugin-signing/generate-key.mjs`、`sign-release.mjs`、`verify-release.mjs`、`sign-catalog.mjs`、`verify-catalog.mjs`。私钥只放本机密钥目录或 CI Secret，不提交。
- debug 构建仍允许没有 `catalog.json.sig` 的本地索引，UI 显示「未签名（开发期）」；release 构建要求索引签名文件。P423 已发布真实索引与四个插件的线上签名；发布仍依赖本机私钥手工签署，未接 CI 自动签名。
- 边界：索引不缓存，每次进入市场重新拉取；不展示评分、下载量或远程截图。

### debug 开发入口（devPaneUrl）

在 `panels[]` 上设置 `devPaneUrl`，debug 构建会直接加载这个地址，跳过内置站点和 URL 模板，Vite / React 的 HMR 会直接在面板里生效，不用每次重打 ZIP：

```json
{
  "id": "workbench",
  "title": "WeekPane",
  "url": "https://example.invalid/",
  "local": "index.html",
  "context": "workbench",
  "capabilities": ["week.read"],
  "devPaneUrl": "http://127.0.0.1:5173"
}
```

- 只接受 `http://127.0.0.1:<port>` 或 `http://localhost:<port>`，必须显式带端口，最长 300 字符；不接受 https、用户名密码或其他主机。
- 只在 `cargo tauri dev` / debug 构建生效；release 构建读取清单时会清空该字段，仍然只加载 ZIP 内的本地站点。
- 修改清单后刷新插件页或重开面板；`devPaneUrl` 参与面板缓存 key，切换开发入口会重建 iframe。
- 正式发布包不要带 `devPaneUrl`。它是开发期开关，不是“允许远程 HTTP 站点”的通用能力。

## 8. 诚实边界

- 能力是宿主定义的白名单，不是任意 RPC。插件不能自己发明能力名。
- 能力校验在宿主前端完成；Rust 侧仍然只暴露固定的 Tauri 命令，插件拿不到 `invoke`。
- `git.write` / `week.ai` 这类能力会真实改动仓库或消耗模型额度，授权文案必须让用户看懂。
- 市场安装已有 Ed25519 索引/release 验签；旧 registry 一键更新仍然只校验 SHA256，不读取签名 sidecar。「检查更新」只提示版本差，更新只在用户点击后下载并安装。手动 ZIP 安装仍只校验用户放在同目录的 `.sha256`，允许未签名包。
- 回滚只保证插件目录和 `state.json`；如果新版本已经改过插件私有存储的格式，回滚后的旧代码仍会看到新数据，插件需要自己做兼容或迁移。
- 权限差集按新旧 manifest 的 `permissions` 声明比较，不按用户已授权集合比较；移除权限不会删除 `state.json` 里的历史授权项，但新 manifest 没有声明就不会生效。
- 失败保护保证当前版本和上一版不被半写入破坏，但 Windows 上如果旧面板仍占用文件，替换阶段仍可能报错；此时需要关闭对应面板后重试。
- 面板仍是 iframe + postMessage，不是 sidecar；单插件独立进程 CPU/IO 归因还做不到。
- `network:<domain>` 用 CSP 限制 `fetch` / XHR / WebSocket / 图片 / 媒体和远程脚本，但浏览器没有可用的 `navigate-to` 实现；恶意面板仍可能用整页跳转把数据拼进 URL。它不是网络隔离沙箱。
- 一次性授权只覆盖“命令插件读取当前笔记以外的内容”；面板能力、命令写操作和 `browser:open` 仍按安装时授权执行。
- `minAppVersion` 只比较 `x.y.z` 数字段，不支持预发布标记和范围表达式。

## 9. 脚手架（create-wensu-plugin）

本地生成器在 `plugin-sdk/create-wensu-plugin`，生成 Vite + Preact 面板插件：

```powershell
npm run create:plugin -- D:\Develop\my-plugin --id=my.plugin --name="My Plugin" --author="Me"
cd D:\Develop\my-plugin
npm install
npm run verify
npm run dev
```

生成内容：`plugin/plugin.json`（`apiVersion: 2`、`context: "workbench"`）、`plugin/main.js`、`src/`（主题 + fixture + 本地交互）、`src/lib/wensu-pane.ts` 与 `sdk.lock.json`，以及 `tools/check-sdk.mjs`、`verify.mjs`、`package.mjs`、`install-local.mjs`。`npm run verify` 会串行跑 typecheck、SDK 字节校验、生产构建和站点/清单断言。

开发时在 `plugin/plugin.json` 的 panel 上临时加 `"devPaneUrl": "http://127.0.0.1:3944"`，`npm run install:local` 一次后直接用 debug 宿主的 HMR；发布前删除该字段。

边界：当前是仓库内生成器，尚未发布 npm 包；模板固定 3944 端口；已包含能力 mock（P415，见 §10），但没有 GitHub Release 工作流；生成后仍需 `npm install` 和一次本地安装。

## 10. 离线能力 mock

`plugin-sdk/wensu-pane-mock.ts` 与 `plugin-sdk/fixtures/` 提供面板开发用的稳定数据，不需要宿主、网络或真实仓库：

```ts
import { createDevPaneClient } from './lib/wensu-pane-mock'

const pane = createDevPaneClient()
const repos = await pane.call('git.read', 'listRepos')
const report = await pane.call('week.ai', 'generate', {}, {
  onProgress: ({ stage, percent }) => console.log(stage, percent),
})
```

- `createDevPaneClient()` 在 iframe 内返回真实宿主客户端，在独立页面返回 mock。
- fixtures 分三组：`fixtures/gitpane.ts`、`fixtures/weekpane.ts`、`fixtures/resourcepane.ts`，覆盖 `git.read` / `git.write`、`week.read` / `week.ai`、`resource.read` / `resource.write` 的全部方法。
- `createMockPaneClient({ latencyMs, theme })` 可调延迟和主题；`week.ai.generate` 会发阶段进度并响应 `AbortSignal`。
- 脚手架生成器会把 mock 和 fixtures 复制到 `src/lib/`，模板可直接切换到 `createDevPaneClient`。

边界：fixtures 是稳定假数据，不会验证真实协议兼容性；mock 不模拟调用超时，只模拟延迟、进度和取消；mock 是开发工具，不进入 `sdk.lock.json`，也不应被正式插件用于生产路径。

## 11. 最小示例插件（example.workbench）

`plugin-sdk/examples/example.workbench` 是可运行的最小面板，适合作为新插件的对照实现：

```powershell
cd plugin-sdk/examples/example.workbench
npm install
npm run verify
npm run install:local
```

它只声明 `storage:readwrite`，演示主题、`onActive()`、`pane.storage.get/set()` 和 `createDevPaneClient()`；默认数据在 `src/fixture.ts`，存储 key 为 `reading.items.v1`。开发时按 §7 临时加 `devPaneUrl: "http://127.0.0.1:3945"`，发布前删除。

验证记录：真实 dev WebView2 分别走开发入口和打包后的 `site/index.html`，添加条目、写入 `.storage/example.workbench.json`、关闭面板再打开后恢复计数和内容都通过；生产构建 JS 36.40 kB / gzip 14.19 kB，CSS 2.57 kB / gzip 0.92 kB。

边界：示例不覆盖命令 worker、Git、AI、资源监控或网络；也不包含 registry/签名，不能当作市场分发包。

## 12. 群渡 GroupFerry（0.3.0）

群渡是第一批“业务工具型”插件：它不复用宿主笔记数据，也不把微信群操作塞进 renderer。面板是 `workbench` 静态站点，宿主 Rust 负责 SQLite、图片、批次状态机和回环 HTTP，Python 执行端只负责操作微信。

```text
插件面板（静态站点）
   │ groupferry.read / write / runner
   ▼
宿主 groupferry_rpc（Rust + SQLite + app_data/groupferry）
   │ X-Agent-Token, 127.0.0.1:8788（冲突时随机端口）
   ▼
groupferry-runner（Windows 微信 4.2.1 视觉执行端）
```

远程登录时链路改为：

```text
群渡面板 ── groupferry.runner ── 宿主（登录会话，二维码只在内存）
                                      │ 主动出站 /v1/groupferry/rooms/<room>/poll
                                      ▼
                              同步服务器请求中继（内存队列，12h 房间）
                                      ▲ 主动出站 call
                                      │
                              远端 groupferry-runner → 微信登录窗截图 / OCR
```

关键边界：

- 真实发送总开关 `allow_live_send` 默认关闭；关闭时面板仍可创建模拟批次，不会操作微信。
- 执行端令牌只经 `groupferry.runner` 返回；`groupferry.read` 的 `systemStatus` 不返回 token 和真实数据目录。
- 图片以 base64 进入宿主，列表只用 480px JPEG 缩略图；完整图只在预览时按 asset id 取回。
- 草稿篮、选群和已折叠批次通过 `pane.storage` 保存，声明 `storage:readwrite`；只存 asset id 和 trimmed URL，不存 base64，总量上限 1 MiB。
- 本地微信群库同步尚未迁移，`syncGroups` / `wechatLocal` 明确返回 `disabled`，不是静默失败。
- 执行端源码随插件仓库提供：`runner/` + `scripts/install-runner.ps1 -Live`；未安装时「群」页会同时显示安装命令和启动命令。
- 真实微信仍要求同一桌面会话、微信 4.2.1、执行端 `-Mode live -ConfirmLive`；会话锁屏和 RDP 断开仍可能让截图变黑。
- 微信未登录时，执行端可截取登录窗并通过 `/api/runner/login/update` 回报状态；二维码不落 SQLite、素材库或日志，扫码完成、登录成功或取消即清空。远程执行端经同步服务器中继访问宿主，中继只转发 `/api/runner/*`，不持有宿主令牌。
- 远程登录面板现在区分四层状态：中继地址已保存、宿主中继轮询在线、远端执行端心跳在线、登录二维码会话状态。`relayInfo` / `runnerInfo.relay` 返回 `connected`、`agent_online`、`agent_mode`、`agent_login`、`agent_name`、`expires_at` 和 `last_error`；只有 `mode=live` 且 `capabilities.login=true` 的执行端才允许抓二维码，避免演练模式把登录会话卡在等待。
- 执行端只把横屏大窗口当已登录主窗；竖屏候选还要 OCR 命中扫码/登录文案才当登录卡，浮动聊天窗不会被误判，也不会在已有主窗时点击“进入微信”。二维码失效会先点一次登录卡刷新；锁屏黑屏直接报 `failed`。
- 登录 HTTP 响应带 `Cache-Control: no-store`；执行端拉取远程素材也走中继，避免远端把 `127.0.0.1:8788` 指向自己。
- 部署要求：同步服务器必须是包含 `/v1/groupferry/*` 的新 `yebian-sync-server.exe`。旧二进制返回 404，面板会显示“中继拒绝创建房间：HTTP 404”。
- 宿主左侧轨道提供「群渡」入口（`/groupferry`）。这个 rail 入口目前和 GitPane/WeekPane 一样硬编码在宿主 `App.vue`，插件清单还不能声明图标或导航位；面板本身仍按 `workbench` + 能力发现。

## 13. 打包台 PackRunner（0.2.0，私有）

打包台不是通用打包器，也不是通用 SSH 客户端，而是为当前机器上两个固定项目写死的私人工作面板。宿主在 `src-tauri/src/packrunner.rs` / `src-tauri/src/deploy.rs` 里硬编码项目路径、npm 脚本和部署不变量；插件只能选择项目、预设、分支和已保存的部署目标，不接收任意目录、任意脚本、任意 ZIP 或 shell 字符串。

```text
插件面板（packrunner.workbench）
   │ pack.read / pack.run
   ▼
宿主 packrunner_rpc（固定路径 + npm 脚本白名单 + dist 整理）
   │ 临时 PATH → nvm/v<version>；cmd /C npm run <preset>
   ▼
项目 dist/（+ 算力端 193 的 dist-portal-auth-sdk/）→ 清理/改名
   → 项目根目录 dist.zip + dist-portal-auth-sdk.zip
   │ deploy.read / deploy.run
   ▼
宿主 deploy_rpc（固定产物 + 主机指纹 + SFTP）
   │ 直接读取本地 ZIP → SFTP 覆盖目标文件 → 逐文件 SHA256 → 可选 .sh
   ▼
远端主站目录 + 同级 portal-auth-sdk（不创建备份或临时目录）
```

固定项目与常用的打包预设：

- `data-element-admin-web`（管理端，Vue CLI）：`build:test`、`build:test-193`、`build:prod-193`、`build:prod`、`build:prod-187`。
  - 固定 Node **16.20.2**，等价于原来的 `node16 npm run ...`；只改构建子进程的 `PATH`，不执行 `nvm use`。
- `data-element-computing-web`（算力端，Vite）：同样五个脚本。
  - 固定 Node **22.12.0**，来自项目 `.nvmrc`。

整理规则：

- 管理端输出 `dist/<env>`。`production-193` / `production-187` 可按面板设置改名为 `production`，因为服务器脚本只认这个名称；默认清理 `dist` 中其他环境目录，只保留本次产物。ZIP 内保留 `dist/<env>/...`。
- 算力端主包是扁平 `dist/`，多个子包并行构建；构建后不再裁剪 `dist`，直接生成 `dist.zip`，ZIP 内保留 `dist/...`。
- 算力端 `build:test-193` / `build:prod-193` 还会把 `dist-portal-auth-sdk/` 压成项目根目录的 `dist-portal-auth-sdk.zip`，ZIP 内保留 `dist-portal-auth-sdk/` 一层。打包前会校验 `portal-auth-sdk.js`、`portal-auth-sdk.css`、`version.json` 三个入口文件；少一个就拒绝生成发布产物。
- 每次构建会在 `%APPDATA%\com.yebian.notes\packrunner\artifacts\<project>.json` 记录主包和 SDK 包的大小/修改时间。发布前按这份清单检查两份 ZIP 是否仍来自同一次构建；任一 ZIP 被替换或缺失都会显示“SDK 包已过期/未同步”，不会把新主包和旧 SDK 混发。
- 需要改名的目标目录已存在时，先备份到 `%APPDATA%\com.yebian.notes\packrunner\backups\<project>\`；直接构建到同名目录（如 `build:prod` → `dist/production`）由构建工具覆盖，不再另备份。构建日志写入 `logs\`，新 `dist.zip` 写入项目根目录。

构建前清理（默认开启，和构建后“只保留本次环境”是两个开关）：

- 管理端 `test-193` 直接运行项目已有的 `build:test-193:clean`，实际是 `rimraf node_modules/.cache dist/test && npm run build:test-193`。原因来自项目配置：Webpack 使用 HardSource 缓存，且 `test-193` 当前输出到 `dist/test`，先清缓存和旧产物可避免复用脏构建。
- 管理端其他预设由宿主只删除本次目标环境目录（如 `dist/production-193`），保留 `node_modules/.cache`；项目 `vue.config.js` 已按构建命令隔离 HardSource 缓存，不需要每次清空。
- 算力端普通预设由宿主删除 `dist`、`dist-embed`、`dist-workOrder`；193 预设再额外删除 `dist-portal-auth-sdk`。这是完整清理，不是只清主包。

分支与运行边界：

- `branches` 只列本机分支；工作区有未提交改动时 `switchBranch` 直接拒绝，不自动 stash、不覆盖用户改动。
- `build` 通过宿主事件 `packrunner-progress` 回报阶段、百分比和日志，支持 `cancel` 杀掉整个进程树；完成后 `openOutput` 在资源管理器中选中 `dist.zip`。
- 仓库路径、预设脚本、ZIP 布局和清理策略都由宿主决定；插件拿到的是结构化状态，不是文件系统或命令执行权限。

### 13.1 SSH 发布（0.2.0）

部署能力是打包台的延伸，不单独做完整终端。宿主新增两个窄能力：

- `deploy.read`：读取部署目标与部署历史，对应 Rust 方法 `targets` / `history`。
- `deploy.run`：保存/复制/删除目标、探测主机指纹、部署和取消，对应 `saveTarget` / `duplicateTarget` / `deleteTarget` / `probe` / `deploy` / `cancel`；`rollback` 已停用并返回明确错误。

面板仍然只通过 `pane.call` 调用能力，不接触 Tauri、私钥文件、已保存密码或任意 shell。密码和私钥口令只作为一次 RPC 参数进入宿主，保存时用 Windows DPAPI 加密到 `%APPDATA%\com.yebian.notes\deploy\secrets\<target>.dpapi`；读取目标列表不会返回明文。目标与历史分别在 `targets.json` / `history.json`，日志在 `logs\`。

固定安全边界：

- 只能发布 `data-element-admin-web` / `data-element-computing-web` 根目录下的固定产物。管理端只读 `dist.zip`；算力端同时要求 `dist.zip` 与 `dist-portal-auth-sdk.zip`。面板传 `projectId`，宿主自己解析路径；不接受任意本地文件、任意 ZIP 或任意命令。
- 部署目标可绑定 `admin`（管理端）或 `computing`（算力端）。算力端必须使用绑定 `computing` 的目标；未绑定的旧目标只兼容管理端。算力端目标保存时会清空 `zipPrefix`（宿主也会忽略遗留值），按扁平 ZIP 自动识别 `dist/`，避免误套管理端的 `dist/test` 前缀。面板支持复制已有目标，连接参数和 DPAPI 凭据只在宿主内复制，不向面板回传明文；复制到其他项目时必须提供新的远端目录，不会沿用原项目路径。发布站遇到不匹配目标时会给出「复制为当前项目目标」入口并预填项目默认目录（管理端 `/docker/site/model-management`、算力端 `/docker/site/model`），用户确认后可保存。
- 算力端 SDK 配对优先使用打包台写入的产物清单；如果两份 ZIP 在打包台之外被同时重建、清单已过期，则回退比较 `dist/index.html` 的 ZIP 时间与 SDK `version.json` 的 `builtAt`，相差不超过 10 分钟才视为同一次构建；只有一份 ZIP 与旧清单不符时仍判定过期。
- 远端目录必须是绝对路径，拒绝 `/`、`..`、空片段和非 ASCII 路径；发布后脚本只能是远端目录内的相对 `.sh` 文件。
- 必须先通过 `probe` 读取并保存 SSH 主机指纹（只握手、不认证），部署时指纹不匹配直接拒绝。
- 部署目标目录必须已经在服务器上存在；宿主不创建备份目录、临时解压目录或任何额外站点目录。宿主只解析本地 ZIP，并把文件直接写入目标目录及其子目录，结束后不在服务器留下 ZIP、备份或临时文件。
- 每个文件写入后都会通过 SFTP 回读并计算 SHA256 与本地内容比对；先写静态资源，最后才写主包 `index.html` 与 SDK `version.json`，避免入口指向尚未上传完成的资源。资源上传或校验失败时不会覆盖入口文件。
- 算力端只有 193 预设（或清单 / 残留 SDK ZIP 表明的 SDK 构建）才要求 SDK 包，并固定直接写入主站远端目录的父目录下，例如主站 `/docker/site/model` → SDK `/docker/site/portal-auth-sdk`；不会并进主站 `dist/`。常规 `test` / `prod` 构建只发布主包，旧 SDK ZIP 不会跟着常规构建发布。
- 部署不保留服务器备份，因此不支持回滚；发布后脚本失败只如实报错，不再恢复旧版本。重复发布会覆盖同名文件，旧哈希资源不会被主动删除。
- ZIP 内目录：自动模式会找最浅的 `index.html` 作为部署根。若管理端 ZIP 里有多个环境（如 `dist/development`、`dist/production`、`dist/test` 各有 `index.html`），宿主会报错并列出候选，不会擅自选一个；面板在「ZIP 内目录」里填 `dist/production` 即可只发布该目录，其余环境忽略。算力端始终按自动模式处理扁平 ZIP。
- ZIP 中如果包含符号链接条目直接拒绝；文件只会写入已经确认存在的目标目录，不允许借 `../` 或绝对路径逃逸。

真实限制：

- 本轮只做了本地 Rust 单元测试/编译、前端构建校验和本机插件更新，**尚未对真实 SSH 服务器完成一次 live 部署**；SFTP 回读校验、真实远端文件权限和已有站点文件的兼容性仍需首次联调确认。
- 已用默认 `#[ignore]` 的网络冒烟测试对 `github.com:22` 完成一次真实 SSH 握手并读回 `SHA256:` 指纹（不认证、不上传），证明 `russh` / aws-lc 在 Windows 能运行；这不等于发布链路已验证。
- 依赖远端存在可写的站点目录与 SFTP 子系统；发布后脚本仍依赖 POSIX `/bin/sh`。不支持没有 SFTP 子系统的环境。
- `russh` 0.66 默认使用 aws-lc-rs。此前仓库级 `.cargo/config.toml` 全局设置 `AWS_LC_SYS_NO_ASM=1`，但 `aws-lc-sys` 只允许该开关用于 debug，导致 Windows release 安装包无法构建。该全局配置已移除；发布构建需要 NASM，本机已通过 `winget` 安装的 WinLibs 提供。只有临时 debug 环境缺 NASM 时，才应在单个进程设置该变量。
- 部署运行被宿主串行化，同一时间只允许一个部署；面板不提供并发发布。

验证记录：插件 `npm run verify` 通过（0.2.0，JS **100.76 kB / gzip 31.25 kB**，CSS **59.58 kB / gzip 10.07 kB**，SDK **1.2.0 / `4e20c9984765`**）；宿主 `cargo check --lib --no-default-features` 通过。`packrunner` 相关过滤测试 **10/10** 通过，覆盖改名/只保留目标环境、保留其他环境、ZIP 外层、目录名穿越、Node 版本固定、预清理范围、扁平布局仅 193 预设清理 `dist-portal-auth-sdk`，以及 SDK ZIP 与配对清单、清单过期后的 ZIP 构建时间回退；`deploy` 相关过滤测试 **21 passed / 1 ignored** 通过，覆盖 ZIP 路径安全、符号链接拒绝、ZIP 层级、远端目录、脚本路径、DPAPI 往返、SDK 同级目录、目标复制、目标项目绑定、算力端忽略旧 `zipPrefix`、目标目录预检、直接覆盖双包与入口最后写入、上传失败/校验失败不覆盖入口、不创建 `.wensu-*` 或 `/docker/backups` 目录，以及发布后脚本失败报告；被 ignored 的是真实 SSH 网络冒烟，本次未运行。`npx vue-tsc -b` 因工作区移动端依赖未安装而失败（`dexie`、`@capacitor/core`、`yaml`、`minisearch`、`@capacitor/cli`、`vite-plugin-pwa`），与本次改动无关。**本轮没有执行真实 SSH 连接或任何发布/回滚操作。**
