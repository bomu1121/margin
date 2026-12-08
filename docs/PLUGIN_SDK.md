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
| `week.read` | `git:read` | `listRecent` `inspect` `scan` `pickRepo` `listReports` `loadReport` `saveReportDraft` `deleteReport` |
| `week.ai` | `git:read` + `ai:use` | `generate` |
| `resource.read` | `resources:read` | `snapshot` `metricsSummary` `metricsRecent` `panelSummary` `panelRecent` `plugins` |
| `resource.write` | `resources:write` | `clear` `baseline` `benchmark` |

新增能力的最小改动：在 `src/lib/pluginCapabilities.ts` 注册一条，并在 `src-tauri/src/plugins.rs` 的 `CAPABILITIES` 加同名条目（权限集合）。两处不一致会被 Rust 清单校验挡住。

## 4. 消息协议

iframe → 宿主：

| 消息 | 字段 | 说明 |
| --- | --- | --- |
| `pane:ready` | 无 | 页面已加载，请求主题和 active 状态 |
| `pane:painted` | 无 | 首帧已绘制，宿主撤掉骨架屏 |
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

存储和浏览器是独立于能力的通用消息，所有面板都能用：

- `host:storage-get` / `host:storage-set` → `host:storage-result`，需要 `storage:readwrite`
- `host:browser-open` → `host:browser-result`，需要 `browser:open`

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
```

- `call()` 默认 20s 超时；宿主默认 120s 看门狗，`week.ai` 为 300s；任一超时都会发 `pane:cancel`，不是只丢弃前端 Promise。
- SDK 文件顶部导出 `SDK_VERSION`（当前 **1.2.0**）。它跟踪 SDK 文件本身，不等同宿主版本；宿主 `apiVersion: 2` 接受 SDK 1.x。插件不要手改这份文件，同步与校验见下一节。
- `pane:rpc-progress` 只对声明了长任务的宿主能力出现；`week.ai.generate` 当前阶段是 `scan / prompt / ai / validate / save / done`。
- `pane:cancel` 对不支持取消的能力只结束这次调用的等待；`week.ai.generate` 会真正取消 Git 扫描与模型 HTTP 请求。
- 不在 iframe 里（本地 `vite dev` 夹具模式）时，`ready()` 返回中性主题，`call()` 直接报错，不会卡住。
- `pane.storage.get(key)` / `pane.storage.set(key, value)` 读写当前插件私有存储；需要 `storage:readwrite`。key 为 1–128 字节，value 必须是字符串；宿主落在 `.storage/<plugin-id>.json`，不同插件互相隔离。
- `pane.browser.open(url)` 交给宿主在页边浏览器打开；需要 `browser:open`。非嵌入面板退化为 `window.open`。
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
{ "version": "1.2.0", "sha256": "<64 位>", "source": "margin/plugin-sdk/wensu-pane.ts" }
```

插件仓库的 `tools/check-sdk.mjs` 校验 `src/lib/wensu-pane.ts` 的字节哈希与 `SDK_VERSION` 是否匹配锁文件；三个仓库的 `npm run verify` 已包含 `sdk:check`，所以 CI 会在构建前失败。改 SDK 的正常流程是：在宿主改文件并升 `SDK_VERSION` → `npm run sdk:sync` → 各插件仓库跑 `npm run verify` → 分别提交。手改插件里的副本会直接报 `SDK bytes drifted`。

诚实边界：CommonPages 目前是手写 `transport.ts`（只有主题/存储/浏览器，没有能力 RPC），没有引入 `wensu-pane.ts`，因此**不在**同步清单里；等它实际使用共享 SDK 后再加入，不用空锁文件冒充已接入。

## 6. 现有插件怎么接

| 插件 | 目标 context | 能力 | 要改的地方 |
| --- | --- | --- | --- |
| GitPane | `workbench` | `git.read` + `git.write` | 0.2.0 已迁移；消息前缀 `pane:`，RPC 带 `capability` |
| WeekPane | `workbench` | `week.read` + `week.ai` | 同上；`generate` 要同时有 `git:read` 和 `ai:use`；0.2.0 已迁移（P398） |
| ResourcePane | `workbench` | `resource.read` + `resource.write` | 同上；0.2.0 已迁移，可作参考实现 |
| 常用页 / CommonPages | `workbench` | 留空 | 只用 `pane:` 主题/active/painted；存储走通用消息 |

迁移顺序（单个插件约 30 分钟）：

1. 清单：`context` 改成 `workbench`，加 `capabilities` 和 `minAppVersion`；权限保持不变。
2. 页面：前缀换成 `pane`，`ready` / `painted` / `theme` / `active` 的消息名跟着换。
3. RPC：`{ type: 'pane:rpc', id, capability, method, params }`；把原来的方法名搬到 `method`。
4. 用 `npm run install:local` 或插件页「从 ZIP 安装」覆盖安装；`state.json` 里的启用状态、权限和设置不会丢，上一版会保存在隐藏目录。
5. 打开面板确认：主题生效、`pane:painted` 后骨架消失、每个能力调用都有结果或明确错误。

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
- 目前没有签名、市场和下载量统计；「检查更新」只提示版本差，一键更新只在用户点击后下载并安装。手动 ZIP 安装仍只校验用户放在同目录的 `.sha256`；一键更新使用 registry 的 `sha256`，不会额外下载 sidecar。
- 回滚只保证插件目录和 `state.json`；如果新版本已经改过插件私有存储的格式，回滚后的旧代码仍会看到新数据，插件需要自己做兼容或迁移。
- 权限差集按新旧 manifest 的 `permissions` 声明比较，不按用户已授权集合比较；移除权限不会删除 `state.json` 里的历史授权项，但新 manifest 没有声明就不会生效。
- 失败保护保证当前版本和上一版不被半写入破坏，但 Windows 上如果旧面板仍占用文件，替换阶段仍可能报错；此时需要关闭对应面板后重试。
- 面板仍是 iframe + postMessage，不是 sidecar；单插件独立进程 CPU/IO 归因还做不到。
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
