# 插件市场 M4 开发方案（2026-12-10 开工）

> 状态：**M4-01 已实现（P419）**，**M4-02 Ed25519 签名已实现（P420）**，**M4-03 权限细化已实现（P425）**，**M4-04 能力调用审计已实现（P424）**，**M4-05 面板崩溃恢复已实现（P422）**，**M4-07 单插件归因已评估（P426，仅评估）**，**M4-08 市场收口已验收（P421）**，**真实索引托管与四插件发布签名已上线（P423）**。当前进度快照看 [`HANDOFF.md`](HANDOFF.md)，长期待办看 [`PLUGIN_ROADMAP.md`](PLUGIN_ROADMAP.md)，协议细节看 [`PLUGIN_SDK.md`](PLUGIN_SDK.md)。

## 0. 开工前 15 分钟

### 0.1 拉代码

```powershell
cd D:\Develop\margin
git fetch origin
git switch feat/native-production-facts-ui
git pull --ff-only

cd D:\Develop\gitpane
git pull --ff-only
cd D:\Develop\resourcepane
git pull --ff-only
cd D:\Develop\weekpane
git pull --ff-only
```

预期基线：

- margin：功能基线 `cf54689`，`docs(plugin): 记录 SDK 1.2.0 与示例插件`；拉取后 HEAD 会多一个仅文档提交，以 `git log -1` 为准
- gitpane：`838ebab`，`chore(sdk): 同步 SDK 1.2.0`
- resourcepane：`ae7d8bd`，`chore(sdk): 同步 SDK 1.2.0`
- weekpane：`01f8b00`，`chore(sdk): 同步 SDK 1.2.0`
- SDK：`1.2.0 / 4e20c9984765`
- 当前安装插件 5 个：GitPane、ResourcePane、WeekPane、常用页、江山时序

### 0.2 基线验证

```powershell
cd D:\Develop\margin
npm run sdk:check
node plugin-sdk/test/mock-smoke.mjs
node plugin-sdk/create-wensu-plugin/test.mjs
npm run build
```

Rust 侧插件测试：

```powershell
cd D:\Develop\margin\src-tauri
cargo test --lib --no-default-features plugins::tests
```

gitpane 的 verify 需要显式指定宿主根目录，这是既有环境问题，不是新回归：

```powershell
cd D:\Develop\gitpane
$env:YEBIAN_ROOT='D:\Develop\margin'
npm run verify
```

resourcepane / weekpane 直接 `npm run verify`。

### 0.3 开发环境

```powershell
# 先关闭已安装版，避免 single-instance 把 dev 实例顶掉
cd D:\Develop\margin
npm run dev:app
```

本轮开发不需要反复打安装包；用 debug 宿主 + `devPaneUrl` + HMR。

## 1. 当前完成度

### 已完成（P413–P417）

| 项 | 结果 |
| --- | --- |
| P413 debug 开发入口 | `panels[].devPaneUrl` 仅 debug 生效，只接受 loopback + 显式端口；真实 WeekPane HMR 3 秒生效 |
| P414 插件脚手架 | `npm run create:plugin` 生成 Vite + Preact 插件；生成后 `verify` 通过；真实宿主 HMR 通过 |
| P415 离线 fixtures | git/week/resource 三组 fixtures + `createDevPaneClient()`；进度、取消、mock smoke 通过 |
| P416 SDK 1.2.0 | `pane.storage.get/set`、`pane.browser.open`；三个插件仓库已同步并推送 |
| P417 示例插件 | `example.workbench` 只声明 `storage:readwrite`；开发入口与打包站点都完成添加、落盘、关闭重开恢复 |

### 已完成（P419）

| 项 | 结果 |
| --- | --- |
| catalog v1 | `PluginCatalog` / `CatalogPlugin` / `CatalogRelease`，schemaVersion、重复 id、URL、SHA256、权限、能力、大小全部校验 |
| 拉取与安装 | `plugins_catalog` / `plugins_install_catalog`；debug 可用 `WENSU_CATALOG_URL`，release 强制默认 HTTPS |
| 市场 UI | 「已安装 / 市场」切换，列表、搜索、分类、详情、权限、更新说明、安装/更新/已安装状态 |
| 聚合脚本 | `tools/build-catalog.mjs` 读取四个仓库 `dist/registry.json`，输出按 id 排序的 `catalog.json` |
| 真机验收 | 本地索引安装临时插件 5 → 6；索引改 0.2.0 后更新成功并保留状态；卸载后回到 5 |

### 已完成（P420）

| 项 | 结果 |
| --- | --- |
| Ed25519 验签 | 新增 `src-tauri/src/plugin_signing.rs` 与 `ed25519-dalek`；固定域分隔 release 载荷，索引签名覆盖原始字节；未知/撤销/错 key/篡改/重放都拒绝 |
| 密钥环 | 内置公钥 `wensu-plugins-2026`，支持 `keyId`、`revoked`；私钥只在本机 `D:\Develop\wensu-keys`，不在仓库或构建产物 |
| 市场强制签名 | 索引 release 构建必须有 `catalog.json.sig`；市场安装必须有有效 release 签名；手动 ZIP 仍未签名兼容 |
| 签名工具 | `tools/plugin-signing/*`：生成密钥、签 release、验 release、签索引、验索引；`build-catalog.mjs` 默认读取 `dist/<zip>.sig.json`，缺签名直接报错 |
| 真机验收 | 本地签名索引 + 临时插件：安装 0.1.0 成功，改索引后更新 0.2.0 成功并保留启用状态；卸载后回到 5 个插件；CLI 改 1 字节/改版本/换错 key 均失败 |

### 已完成（P421）

| 项 | 结果 |
| --- | --- |
| 市场状态 | 首屏、搜索、空态、离线、HTTP 404、签名无效/坏索引、不兼容均实测；错误就地显示并可直接重试 |
| 断点/主题 | 1440/1100/960/700/480 × 浅色/深色共 10 组，`scrollWidth == innerWidth`，无横向溢出；截图 `shots/m4-market-*` 仅本地验收 |
| 状态保持 | 市场搜索词在「已安装 / 市场」切换后保留；清空后恢复列表；不兼容主按钮禁用并显示所需宿主版本 |
| 安装/更新 | 沿用 P420 本地签名索引验收：安装 0.1.0、更新 0.2.0、卸载回 5 个插件 |

### 已完成（P422）

| 项 | 结果 |
| --- | --- |
| 加载恢复 | iframe `error` 或 25s 加载超时自动重载一次；二次失败显示错误和「重新加载」 |
| 白屏检测 | iframe `load` 后 12s 内没有 `pane:ready` / `pane:painted` / RPC 任一握手时自动重载一次；二次仍无握手只显示非阻塞提示，不覆盖旧插件页面 |
| 真机验收 | GitPane / 常用页 / WeekPane 14s 内无恢复提示；临时空白 GitPane 首次显示自动重载提示，第二次显示「没有报告首帧」和按钮，还原后点击恢复；iframe 数始终为 1 |

### 已完成（P423）

| 项 | 结果 |
| --- | --- |
| 公开索引 | `https://github.com/bomu1121/wensu-plugins` 已上线，`main` 包含 `catalog.json`（5226 B）、`catalog.json.sig`（139 B）和 README；索引签名 keyId 为 `wensu-plugins-2026` |
| 默认地址 | 宿主默认改为 `https://cdn.jsdelivr.net/gh/bomu1121/wensu-plugins@main/catalog.json`；GitHub raw 仍是规范源，jsDelivr 只做镜像，签名决定内容真实性 |
| 发布签名 | 下载四个线上 release ZIP，核对包内 `plugin.json` 的 id/version 后按真实 ZIP 字节重签；catalog 内联 `signature`，release 资产不需要 `.sig.json` |
| release 处理 | GitPane / ResourcePane 保留已有 `v0.2.0` release，不覆盖；补齐 commonpages `v0.2.0` 与 weekpane `v0.2.1` tag/release |
| 网络 | `src-tauri/Cargo.toml` 的 `reqwest` 启用 `system-proxy`，让索引与插件包下载走 Windows 系统代理 |
| 验证 | jsDelivr catalog 与本地字节一致、`catalog.json.sig` 可取回并验签；四个线上 ZIP release 签名 4/4 通过；`plugins::tests` **42/42**、`plugin_signing::tests` **6/6**；真实 dev WebView2 显示 4 个插件，索引签名与四个发布签名均「已验证」，刷新市场无 4xx/5xx 和 JS 异常 |

### 已完成（P424）

| 项 | 结果 |
| --- | --- |
| 后端环形缓冲 | `PluginManager` 进程内 `VecDeque` 最多 200 条；默认查最近 50 条、最新在前；可按插件过滤和清空；重启即清空 |
| 记录字段 | 插件 id、能力、方法、耗时、成功/失败、错误文本；id 校验，能力/方法 1–64 字符，耗时上限 3,600,000 ms，错误截断 500 字符 |
| 覆盖范围 | 统一能力注册表的 `workbench` RPC：成功、后端失败、插件未启用、权限不足、未知方法、重复调用 id、取消/超时、未声明能力；审计写入失败不影响插件调用 |
| 插件页 | 已安装详情「维护与详细信息」新增「能力调用审计」；成功/失败、能力、方法、耗时、时间、错误；刷新、按插件清空，切插件重查 |
| 验证 | `plugins::tests` **43/43**；`vue-tsc`、`npm run build` 通过（main **923.93kB / gzip 301.83kB**，CSS **492.33kB / gzip 75.68kB**）；真实 dev WebView2 触发 `git.read` 后出现 4 条真实记录，清空后为空、重开 GitPane 再记录；1440/960/700/480 无横向溢出 |
| 边界 | 只到统一能力 RPC；旧 GitPane / WeekPane legacy 直连分支、Worker 命令、storage/browser helper 尚未审计；内存审计不是安全日志，无持久化/导出/筛选/保留策略 |

### 已完成（P425）

| 项 | 结果 |
| --- | --- |
| 笔记权限分档 | `notes:read:current` 只读当前笔记，跨笔记直接拒绝；`notes:read:all` 任意笔记，但跨笔记每次弹“仅允许这一次”；旧 `notes:read` 兼容为 all |
| 一次性授权 | 应用根节点的确认框，队列逐个询问；确认只对当次 `margin.notes.read` 有效，不写入 `state.json`，拒绝不返回正文 |
| 联网白名单 | `network:<host>` / `*.example.com` / `*`；拒绝 IP、localhost、`.local` / `.internal`、scheme、端口和路径；`permissions` 最多 16 项 |
| CSP | 插件站点无联网权限时 `connect-src 'self'`；声明后只放行对应 `https/wss` 连接、图片和媒体，`script-src 'self'` 拦截远程脚本 |
| 内置插件 | `jiangshan.atlas` 升到 1.0.15，权限收窄为 `notes:read:current`；旧安装不被静默改权限 |
| 验证 | `cargo test --lib --no-default-features plugin` **53/53**；`vue-tsc`、`npm run build` 通过（main **926.18kB / gzip 302.77kB**，CSS **492.33kB / gzip 75.68kB**）；真实 WebView2 验证拒绝/允许、current 拒绝、四个面板渲染、允许域名放行与未声明域名 CSP 拦截 |
| 边界 | 一次性授权只覆盖命令插件跨笔记读取；`browser:open`、命令写操作和面板能力仍按安装时授权；CSP 不限制整页跳转，命令 Worker 本来就完全禁网 |

### 已完成（P426）

| 项 | 结果 |
| --- | --- |
| 结论 | 当前所有插件面板同源，WebView2 把它们放进同一个 renderer；`Performance.getMetrics` 是进程级指标，按 target 读无法区分插件，`resourceDelta` 的“最忙 renderer”也会把并行面板的 CPU 记到错误会话 |
| 同源实测 | GitPane / WeekPane / ResourcePane 三个 target，忙循环只跑 GitPane：三个 target 的 `TaskDuration` 都约 **1500ms**、JS heap 都 **4.64MiB**；renderer 只有应用 UI + 插件群 2 个 |
| 独立 site | 注入 `https://example.com/` 后 renderer **+1**；注入 `<id>.localhost:<sitePort>` 后忙 target **+1201ms**、闲 target **0ms**，说明 `*.localhost` 子域按 site 隔离，可拆 renderer |
| 内存成本 | 新增 3 个空闲 renderer 私有内存 **26.4 / 23.7 / 23.8MiB**、工作集 **60.9 / 58.2 / 58.3MiB**；约每插件 **+24MiB 私有 / +58MiB 工作集** |
| 生产限制 | renderer 命令行没有 origin 或插件 id；生产不能常开 CDP，只能面板打开时对比 PID 集合，把唯一新增 PID 归给本次会话，多新增或无新增时标记“无法唯一归因” |
| 交付 | 新增可复现探针 `tools/probe-plugin-attribution.mjs` 与评估文档 [`PLUGIN_ATTRIBUTION_EVAL.md`](PLUGIN_ATTRIBUTION_EVAL.md)；**没有改运行时架构** |
| 边界 | 只测 Windows 11 + WebView2 158.0.4370.61 + dev 构建的合成负载；内存是空闲面板快照，含共享 V8/Blink 基础开销；PID 差分在并行打开多个插件时有天然歧义 |

M3 已闭环。现在开发者可以：

- 用脚手架生成插件；
- 用 fixtures 离线跑面板；
- 用 `devPaneUrl` 免 ZIP 开发；
- 用 `pane.storage` 保存插件私有数据；
- 用 `sdk:check` 检查 SDK 漂移。

### 还没完成

- 发布签名仍依赖 `D:\Develop\wensu-keys` 的本机私钥手工签署，尚未接 CI 自动签名；私钥丢失或泄露需要轮换 keyId 并重发 catalog。
- jsDelivr 分支缓存默认约 12 小时；每次更新 `catalog.json` 或 `catalog.json.sig` 后要 purge 这两个文件，否则市场可能继续读到旧索引。
- 市场没有在现有已安装用户上执行覆盖安装/卸载验收，避免破坏本机插件状态；四个线上 ZIP 已通过代理下载、核对大小和 SHA256 并验签。
- 没有下载量、评分、评论、审核、远程截图；这些不应在本轮伪造。
- M4-07 只完成评估：`/metrics` 仍是共享 renderer 口径，不能按插件归因；独立站点 + PID 差分的实施（站点 URL、会话 schema、DB 迁移、回退逻辑）尚未启动。

## 2. 本轮目标与明确不做

### 目标

普通用户打开「插件 → 市场」，不接触 ZIP 文件，完成：

1. 浏览索引中的插件；
2. 看到版本、权限、兼容性、更新说明和真实来源；
3. 一键安装；
4. 已安装后看到「已安装」或「可更新」；
5. 更新时保留启用状态、权限和设置；
6. 安装包 SHA256 与 Ed25519 签名都通过才落盘。

### 本轮不做

- 不做用户评分、评论、下载量统计：没有真实后端，先不展示假数字。
- 不做自动后台更新：仍由用户点击。
- 不做任意远程站点面板：面板仍只允许本地打包站点或 debug `devPaneUrl`。
- 不做 WASM / sidecar 单插件进程：M4-07 已在 P426 完成评估，结论是不值得为归因重做渲染层；独立 renderer 仍只作为后续可选路线。
- 不把 README 原样渲染成 HTML：避免引入不受控 Markdown/HTML；本轮只展示纯文本描述和结构化字段。

## 3. 端到端链路

```text
catalog.json (HTTPS)
      │  Rust 拉取，限制大小/超时
      ▼
校验索引签名（catalog.json.sig）
      │
      ▼
市场列表（元数据只用于展示）
      │  用户点安装
      ▼
下载 ZIP（HTTPS，流式，大小上限）
      │
      ├─ 同步计算 SHA256，与索引比对
      ├─ 校验 release 签名（id + version + sha256 + minAppVersion）
      ├─ 读取 ZIP 内 plugin.json，确认 id/version 与索引一致
      └─ 交给现有 install_zip：路径/符号链接/大小/清单校验
      ▼
替换插件目录；state.json 保留；.previous-<id> 可回滚
```

信任边界：

- HTTPS 只保证传输，不保证发布者。
- 索引和 ZIP 都不可信；Ed25519 签名是身份锚点。
- 索引元数据被篡改最多造成展示错误或拒绝安装；没有有效 release 签名不能安装。
- 面板运行时权限仍由现有 `permissions` / `capabilities` 白名单执行，签名不扩大权限。

## 4. M4-01 统一索引

### 4.1 索引格式 v1

新增 `catalog.json`，字段使用 camelCase：

```json
{
  "schemaVersion": 1,
  "generatedAt": "2026-12-10T09:00:00Z",
  "plugins": [
    {
      "id": "gitpane.workbench",
      "name": "GitPane",
      "summary": "多仓库源码管理面板",
      "description": "同时查看多个项目的改动、提交历史与分支图。",
      "author": "yebian",
      "license": "MIT",
      "repository": "https://github.com/bomu1121/gitpane",
      "categories": ["git", "developer"],
      "keywords": ["git", "diff", "commit"],
      "latest": {
        "version": "0.2.1",
        "minAppVersion": "0.1.0",
        "zip": "https://github.com/bomu1121/gitpane/releases/download/v0.2.1/gitpane.workbench-0.2.1.zip",
        "sha256": "64 位小写十六进制",
        "size": 123456,
        "publishedAt": "2026-12-10T08:00:00Z",
        "permissions": ["git:read", "git:write"],
        "capabilities": ["git.read", "git.write"],
        "changelog": "修复分支切换时的骨架闪烁。",
        "screenshots": [],
        "signature": {
          "keyId": "wensu-plugins-2026",
          "value": "base64 Ed25519 签名"
        }
      }
    }
  ]
}
```

规则：

- `schemaVersion` 只接受 `1`；未来不兼容变更升 2。
- 一个 id 只能出现一次；重复 id 整份索引拒绝，避免“后一个覆盖前一个”。
- `latest.zip` 必须是 HTTPS；debug 测试可对 `127.0.0.1` 放行，但只在 `cfg(test)` / `cfg(debug_assertions)`。
- `latest.sha256` 必须是 64 位十六进制；`size` 与实际下载字节一致才继续。
- `permissions` / `capabilities` 只用于展示和预检；安装后仍以 ZIP 内 `plugin.json` 为准。
- `changelog` 是纯文本，不做 Markdown 渲染。
- `screenshots` 先允许为空；非空时只接受 HTTPS 图片，具体展示见 M4-08。
- 索引本身用同目录 `catalog.json.sig` 做 detached Ed25519 签名，签名覆盖 `catalog.json` 原始字节。

### 4.2 索引托管

公开索引仓库已经上线：

```text
https://github.com/bomu1121/wensu-plugins
```

规范源是 GitHub raw：

```text
https://raw.githubusercontent.com/bomu1121/wensu-plugins/main/catalog.json
```

宿主默认读取 jsDelivr 镜像，因为 raw.githubusercontent.com 在部分大陆网络经常被重置：

```text
https://cdn.jsdelivr.net/gh/bomu1121/wensu-plugins@main/catalog.json
```

jsDelivr 与 GitHub raw 必须提供相同的 `catalog.json` 和 `catalog.json.sig`；镜像内容被替换时会被索引签名拒绝。jsDelivr 分支缓存默认约 12 小时，更新 catalog 后要 purge：

```text
https://purge.jsdelivr.net/gh/bomu1121/wensu-plugins@main/catalog.json
https://purge.jsdelivr.net/gh/bomu1121/wensu-plugins@main/catalog.json.sig
```

默认地址保存在 Rust 常量中；debug 构建允许环境变量覆盖：

```text
WENSU_CATALOG_URL=http://127.0.0.1:3950/catalog.json
```

只在 debug 放行 loopback，release 仍强制 HTTPS。这样本地联调不需要先搭 Cloudflare 隧道。

索引仓库当前手工维护。不要在宿主前端直接 `fetch` 索引：现有 CSP `connect-src` 只允许 IPC 和 dev server，网络必须走 Rust。

### 4.3 Rust 实现

新增/修改：

- `src-tauri/src/plugins.rs`
  - `PluginCatalog`、`CatalogPlugin`、`CatalogRelease`、`PluginSignature` 结构。
  - `CATALOG_MAX_BYTES`（建议 512 KiB）、`CATALOG_TIMEOUT`（8s）。
  - `fetch_catalog(url)`：拉取 `catalog.json` 和 `catalog.json.sig`，校验大小、UTF-8、schema、重复 id、字段合法性。
  - `validate_catalog_entry()`：id / version / HTTPS / SHA256 / `minAppVersion` / 权限名 / 能力名。
  - `install_catalog_entry(id)`：下载 ZIP → 校验 size / SHA256 / 签名 → 读取 ZIP 内 `plugin.json` 的 id/version → 调用 `install_zip(&temp, false)`。
  - 复用现有 `download_verified_zip` 的流式限制与临时文件清理；新增签名校验步骤。
  - 现有 `install_registry_update` 保留，作为已安装插件的 fallback，不立刻删除。
- `src-tauri/src/lib.rs`
  - 新增 `plugins_catalog`、`plugins_install_catalog` 两个 Tauri command，并注册到 `invoke_handler`。
- `src-tauri/Cargo.toml`
  - 新增 `ed25519-dalek = { version = "2", features = ["verify"] }`；`sha2` 已在依赖里。

错误语义要可直接展示：

- 索引不可达：`无法连接插件市场：...`
- 索引格式错：`插件索引格式错误：...`
- 索引签名错：`插件索引签名无效`
- 条目 id/version 不匹配：`插件包 ID/版本与索引不匹配`
- SHA 不匹配：`插件包 SHA256 校验失败：期望 ...，实际 ...`
- 签名错：`插件包签名无效或密钥不受信任`
- 不兼容：`这个插件需要文溯 x.y.z 或更高`

### 4.4 前端实现

新增类型与 API：

```ts
export interface PluginCatalogRelease { ... }
export interface PluginCatalogEntry { ... }
export interface PluginCatalog {
  schemaVersion: number
  generatedAt: string
  verified: boolean
  plugins: PluginCatalogEntry[]
}

export function pluginsCatalog(): Promise<PluginCatalog>
export function pluginsInstallCatalog(id: string): Promise<PluginInstallResult>
```

`src/views/PluginsView.vue` 增加一个顶层视图切换：

```text
[ 已安装 5 ] [ 市场 ]
```

市场态复用现有列表/详情布局，不另起一套视觉系统：

- 左侧：搜索、分类、`精选/全部`、插件卡片。
- 卡片：图标、名称、`v最新版本`、摘要、作者、分类、`已安装 vX` / `可更新` / `需文溯 X`。
- 右侧详情：
  - 描述、版本、作者、许可证、仓库链接；
  - 权限列表（逐项说明用途）；
  - 能力列表；
  - 更新说明纯文本；
  - 安装 / 更新按钮；
  - 来源域名、SHA256 前 12 位（可选展开）、签名 keyId 与「已验证」。
- 已安装插件不在索引里时，仍在「已安装」出现，并显示「索引中没有这个插件」，不能因此隐藏。
- 索引用 `id` 关联本机 `PluginInfo.id`；不要用名称匹配。

前端状态：

```ts
const surface = ref<'installed' | 'market'>('installed')
const catalog = ref<PluginCatalog | null>(null)
const catalogStatus = ref<'idle' | 'loading' | 'ready' | 'error'>('idle')
const catalogError = ref('')
const catalogQuery = ref('')
const catalogCategory = ref('all')
```

加载策略：

- 第一次切到市场时加载；失败显示重试，不阻塞已安装页。
- 安装成功后刷新 `plugins.items` 和索引中的安装态，选中新插件。
- 安装按钮 busy 时禁用同一条目，防重复点击。
- 不自动安装、不自动更新。

### 4.5 索引生成工具

新增 `tools/build-catalog.mjs`：

```powershell
node tools/build-catalog.mjs --repos D:\Develop --out D:\Develop\wensu-plugins\catalog.json
```

第一版输入：

- `gitpane/dist/registry.json`
- `resourcepane/dist/registry.json`
- `weekpane/dist/registry.json`
- 每个仓库根的可选 `catalog.meta.json`（summary / categories / keywords / screenshots / changelog）

输出：

- `catalog.json`；
- 对每个 release 做签名（签名工具见 M4-02）；
- 可选 `catalog.json.sig`。

约束：

- 只读取 `dist/registry.json` 和已签名产物，不在聚合时重新打包；
- 输出按 id 排序，保证 diff 稳定；
- 缺 registry 的仓库跳过并打印原因，不让半成品静默进入索引；
- 不把 `dist/`、截图、私钥提交到宿主仓库。

### 4.6 M4-01 验收

后端单测至少覆盖：

1. 合法索引解析、重复 id 拒绝、schemaVersion 不支持拒绝；
2. HTTP / 非 HTTPS zip 拒绝（debug 测试地址除外）；
3. 坏 SHA256、坏 size、坏 `minAppVersion` 拒绝；
4. 索引签名缺失/错误/未知 keyId 拒绝（可与 M4-02 一起）；
5. 下载后 ZIP 内 id/version 与索引不一致拒绝；
6. 合法包从零安装成功，`state.json` 不被破坏；
7. 已安装旧版 → 市场更新，启用/权限/设置保留，`.previous-<id>` 存在；
8. 下载中断/404/超限时当前版本不变、临时文件清理。

真机验收：

- debug 用本地 `http://127.0.0.1:3950/catalog.json`；
- 干净插件目录里从市场安装 `example.workbench`，不出现文件选择器；
- 插件页显示「已安装」，面板可打开，私有存储可写；
- 断网/404 时市场显示可重试错误，已安装页不受影响；
- 更新时状态保留。

## 5. M4-02 签名（已实现，P420）

实现落在 `src-tauri/src/plugin_signing.rs`、`src-tauri/src/plugins.rs` 和 `tools/plugin-signing/`。下面保留原始契约，作为后续 key 轮换、托管和发布时的验收依据。

### 5.1 算法与签名载荷

使用 Ed25519。签名覆盖固定域分隔的字节串，避免跨用途重放：

```text
release payload =
  "wensu-plugin-v1\0" + id + "\0" + version + "\0" + sha256 + "\0" + minAppVersion
```

- `sha256` 使用小写十六进制。
- `minAppVersion` 为空时写空字符串，但分隔符保留。
- 签名值用标准 Base64。
- 索引签名覆盖 `catalog.json` 原始字节，不做 JSON 重排后再签。

### 5.2 密钥环

新增 `src-tauri/src/plugin_signing.rs`（或 `plugins.rs` 内部模块）：

```rust
struct TrustedKey {
    key_id: &'static str,
    public_key_base64: &'static str,
    revoked: bool,
}
```

- 公钥是 32 字节 Ed25519 原始公钥的 Base64，不是私钥。
- 支持 `keyId` 查找；未知 keyId、已撤销 key、签名长度错误都拒绝。
- 发布私钥只放本机密码库 / CI Secret，绝不提交。
- 生成工具输出公钥 JSON，人工粘贴到宿主源码；私钥文件放宿主仓库外。

### 5.3 工具

新增：

```text
tools/plugin-signing/generate-key.mjs
tools/plugin-signing/sign-release.mjs
tools/plugin-signing/verify-release.mjs
```

用法：

```powershell
node tools/plugin-signing/generate-key.mjs --id wensu-plugins-2026 --out D:\keys
node tools/plugin-signing/sign-release.mjs --zip dist/gitpane.workbench-0.2.1.zip --id gitpane.workbench --version 0.2.1 --key D:\keys\wensu-plugins-2026.key.json
```

`sign-release.mjs` 输出：

```json
{
  "keyId": "wensu-plugins-2026",
  "value": "base64..."
}
```

Node 侧可直接用 `crypto.sign(null, payload, privateKey)`；Ed25519 不需要预哈希。`verify-release.mjs` 用公钥做本地自检，避免把错误签名发进索引。

### 5.4 安装策略

- 市场安装 / 市场更新：必须有有效 release 签名；缺失直接拒绝。
- 手动 ZIP 安装：本轮保留，允许未签名，但插件详情显示「未签名（手动安装）」；不把未签名包冒充市场包。
- 索引本身：release 构建要求 `catalog.json.sig`；debug 可显示「索引未签名」用于联调。
- 签名验证顺序：索引签名 → 条目字段 → 下载 → SHA256 → release 签名 → ZIP 内 manifest id/version → `install_zip`。
- 任何一步失败都不能替换当前插件目录。

### 5.5 M4-02 验收

1. 正确签名安装成功；
2. ZIP 改 1 字节，SHA256 先失败；
3. 用另一把私钥签名，release 签名失败；
4. 改 id/version/minAppVersion 后复用旧签名，失败；
5. 未知 keyId / revoked key 失败；
6. 未签名条目在市场安装时被拒绝，错误明确；
7. 手动 ZIP 未签名仍可安装，但详情标记「未签名」；
8. 私钥不在 `git status`、日志、构建产物中出现。

## 6. M4-08 市场展示（已完成，P421）

### 6.1 信息架构

市场页只展示真实字段，不编造社会证明：

- 名称、图标、摘要、作者、许可证、仓库；
- 最新版本、发布时间、包大小；
- 兼容性（`minAppVersion`）；
- 权限与能力（从索引展示，安装后以清单为准）；
- 更新说明（纯文本）；
- 来源域名、SHA256 短值、签名 keyId / 已验证；
- 已安装版本、可更新/已是最新/需更高文溯。

暂不展示：

- 下载量、评分、评论、收藏数；
- 推荐算法、排行榜；
- 未审核的第三方上传入口。

### 6.2 视觉与交互

- 复用现有 `.plugin-card` / `.plugin-detail` 的密度、边框、滚动容器，不复制一套新样式。
- 市场列表与已安装列表共享搜索框位置和空态样式，减少“两个页面两种规则”。
- 卡片只保留 1 个主状态徽标，避免「已启用 + 可更新 + 已验证 + 分类」同时挤在一行。
- 详情主按钮只允许一个：安装 / 更新 / 已安装 / 需更高版本。
- 安装中显示进度文案（下载、校验、安装），不允许只转圈无说明。
- 错误就地显示在条目或详情，不用全局弹窗。
- 键盘：Esc 关闭详情/清除搜索；Tab 顺序从列表到详情；按钮有可见 focus。

### 6.3 截图与 CSP

当前 CSP 的 `img-src` 不允许任意 HTTPS 图片，不能直接 `<img src="https://...">`。本轮二选一：

- 方案 A（先做）：市场详情不展示远程截图，只显示图标/渐变封面；等图片代理完成再开。
- 方案 B（后做）：宿主新增 `plugins_catalog_image`，Rust 下载 HTTPS 图片，限制 2 MiB 与 png/jpeg/webp，缓存到应用缓存目录，返回 data URL 或 asset URL。

不要为了让图片显示而把 `img-src` 放宽成 `https:`；那会扩大整个 renderer 的攻击面。

### 6.4 M4-08 验收（P421 已通过）

- 市场首屏、搜索、分类、空态、离线态、索引格式错误态；
- 安装、更新、已安装、不兼容四种主状态；
- 详情权限逐项可见，签名状态真实；
- 1440 / 1100 / 960 / 700 / 480 宽度下无横向溢出；
- 浅色/深色主题都检查；
- 已安装页与市场页切换不丢搜索/选中态（或明确重置规则）。

## 7. 明天建议执行顺序

### 第一天上午：契约与后端

1. 写 `PluginCatalog` 结构和 `validate_catalog_entry`，先只做解析与单测。
2. 加 `plugins_catalog` command，debug 本地 HTTP 联调。
3. 用 `example.workbench` 生成一份手写 `catalog.json`，确认前端能拿到数据。
4. 先不接真实四个仓库。

### 第一天下午：安装链路

1. `plugins_install_catalog`：下载 → SHA256 → ZIP manifest 校验 → `install_zip`。
2. 复用现有临时文件、更新租约、state 保留逻辑。
3. 真机从市场安装 `example.workbench`，确认无文件选择器。
4. 补 404 / 超限 / 坏 SHA / id 版本不匹配测试。

### 第二天上午：签名（已完成，保留作回归清单）

1. 加 Ed25519 keyring 与 `verify_release_signature`。
2. 写生成/签名/自检工具。
3. 市场安装强制签名；手动 ZIP 保留未签名标记。
4. 做篡改、错 key、未知 key 的负向测试。

### 第二天下午：市场 UI

1. 加「已安装 / 市场」切换与市场列表。
2. 接详情、安装、更新、错误态。
3. 复拍 1440 / 960 / 480、浅色/深色。
4. 用真实 GitPane / ResourcePane / WeekPane 条目做一轮索引聚合。

如果时间不够，优先保证“市场安装 + 签名 + 状态保留”闭环；下载量、截图、评分继续留空，不用假数据填充。

## 8. 文件地图

后端：

- `src-tauri/src/plugins.rs`：catalog 结构、校验、下载、安装。
- `src-tauri/src/plugin_signing.rs`：keyring 与签名校验。
- `src-tauri/src/lib.rs`：Tauri command 注册。
- `src-tauri/Cargo.toml`：`ed25519-dalek`。

前端：

- `src/types.ts`：catalog 类型。
- `src/lib/api.ts`：`pluginsCatalog` / `pluginsInstallCatalog`。
- `src/stores/plugins.ts`：catalog 状态。
- `src/views/PluginsView.vue`：市场入口、列表、详情、安装交互。
- 现有 `PluginPanelHost.vue` 不改协议；签名不进入 iframe。

工具与索引：

- `tools/build-catalog.mjs`
- `tools/plugin-signing/*.mjs`
- `wensu-plugins/catalog.json`
- 各插件仓库 `catalog.meta.json`（可选）

文档：

- `docs/PLUGIN_M4_PLAN.md`（本文）
- `docs/PLUGIN_ROADMAP.md`
- `docs/PLUGIN_SYSTEM.md`
- `docs/PLUGIN_SDK.md`（只有协议变化时才改）
- `docs/HANDOFF.md`

## 9. 风险与需要现场决定的事

| 风险 | 处理 |
| --- | --- |
| 索引仓库托管 | 第一天先用本地 `catalog.json` 和 debug URL；真实托管可后补，不阻塞安装链路。2026-12-09 已由 P423 建好公开仓库并托管签名索引 |
| 私钥放哪 | 只放本机密码库 / CI Secret；仓库内只提交公钥和 keyId |
| 四插件 registry 仍是旧格式 | M4-01 先兼容现有 `registry.json` 聚合；不要求四个仓库同一天升级 |
| CSP 阻止远程截图 | 先不展示远程截图，或做 Rust 图片代理；不要放宽成 `https:` |
| 未签名 ZIP 兼容 | 手动 ZIP 本轮保留并标记未签名；市场安装严格签名 |
| 旧 `registry` 更新与市场更新重复 | 市场更新走 catalog；旧入口保留为 fallback，等 M4-08 稳定后再下线 |
| 索引缓存导致看到旧版本 | 第一版不做持久缓存；每次进入市场重新拉取，失败保留上次内存结果并提示 |

## 10. 完成定义

M4-01 完成：

- 有版本化 `catalog.json` 与生成脚本；
- 宿主能拉取、校验、展示、安装；
- 从零安装不经过 ZIP 文件选择器；
- 失败不破坏当前安装。

M4-02 完成：

- **已完成（P420）**：索引与 release 都有 Ed25519 签名；签名工具可生成/签署/自检。
- **已完成（P420）**：篡改、错 key、未知 key、撤销 key、id/version/minAppVersion 重放全部拒绝。
- **已完成（P420）**：私钥只在本机密钥目录，仓库和构建产物中没有私钥。
- **已完成（P423）**：`catalog.json`、`catalog.json.sig` 与四个线上 release ZIP 的签名已发布；签名内联在 catalog，release 资产不需要 `.sig.json`。

M4-08 完成：

- 市场页可浏览、搜索、安装、更新；
- 四种主状态和错误态完整；
- 不展示假下载量/评分；
- 1440 / 1100 / 960 / 700 / 480 与浅色/深色通过。

M4-05 完成：

- **已完成（P422）**：iframe `error`、25s 加载超时和 12s 无握手白屏都会自动重载一次；
- **已完成（P422）**：二次失败显示可手动「重新加载」，正常面板不误报；
- **边界**：跨域 iframe 不能读 DOM，无法发现已握手后的静默卡死；没有插件侧心跳或崩溃上报。

M4-04 完成：

- **已完成（P424）**：宿主进程内环形缓冲 200 条，默认查最近 50 条，记录能力/方法/耗时/结果/错误；
- **已完成（P424）**：插件页可刷新和按插件清空；真实 GitPane `git.read` 调用可见；
- **边界**：只覆盖统一能力 RPC，legacy 分支和 Worker 命令尚未接入；审计不落盘，不是安全日志。

M4-03 完成：

- **已完成（P425）**：笔记读取拆成当前笔记 / 任意笔记，跨笔记逐次一次性确认；旧 `notes:read` 兼容；
- **已完成（P425）**：面板 `network:<host>` 白名单落到 CSP，未声明域名和远程脚本被拦截；
- **边界**：`browser:open`、写操作和面板能力仍按安装时授权；CSP 不能阻止整页跳转。

M4-07 完成（仅评估）：

- **已完成（P426）**：证明当前同源 iframe 无法按插件归因，独立 `*.localhost` 站点可拆 renderer；
- **已完成（P426）**：量化独立 renderer 的成本（约每插件 +24MiB 私有 / +58MiB 工作集）并给出 PID 差分路线；
- **未完成**：运行时改造尚未启动，`/metrics` 仍显示共享口径；是否开启独立归因需要产品决定。

M4-01/M4-02/M4-03/M4-04/M4-05/M4-08 已完成，真实索引与四插件发布签名已由 P423 上线；普通用户已经可以不接触 ZIP 从市场安装。M4-07 已完成评估但未实施。剩余限制是索引不缓存、没有评分/下载量/评论/审核/远程截图，发布仍依赖本机私钥手工签署，以及插件面板仍共享 renderer、无法按插件归因。
