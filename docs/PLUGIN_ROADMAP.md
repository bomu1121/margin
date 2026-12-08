# 插件体系后续开发计划（P397+）

2026-12-08。这是插件体系后续工作的**唯一待办入口**；新需求先归类到这里，不再零散改协议。

> 当前基线：声明式能力 + `pane:` 协议 + ZIP 安装已落地；GitPane、ResourcePane、WeekPane、CommonPages 均为 0.2.0 并已迁到 `workbench`。ZIP 降级保护、回滚、权限变更提示、更新检查、`.sha256` 安装校验、插件页信息架构重构、P406–P408 交互/残留清理、P409 一键更新、P410 体积/卸载清理、P411 长任务进度/取消、P412 SDK 版本化/漂移检查、P413 debug 开发入口、P414 插件脚手架、P415 离线能力 fixtures、P416 SDK 存储/浏览器 helper 和 P417 最小示例插件已落地（P401–P417）。宿主 `plugins::tests` **34/34**、`weekpane::tests` **6/6**，`npm run build`、`npm run sdk:check` 通过；SDK 当前 **1.2.0 / `4e20c9984765`**，三个插件仓库 `sdk:check` 与构建通过，`example.workbench` 已真机验收。

相关：[PLUGIN_SDK.md](PLUGIN_SDK.md) · [PLUGIN_SYSTEM.md](PLUGIN_SYSTEM.md) · [RESOURCE_MONITOR.md](RESOURCE_MONITOR.md) · [PLUGIN_M4_PLAN.md](PLUGIN_M4_PLAN.md)

## 0. 已经稳定、不要再改的部分

| 能力 | 状态 |
| --- | --- |
| `context: "workbench"` + `capabilities` 清单 | 已落地，Rust 校验 |
| `pane:` 消息协议（ready/painted/theme/active/rpc/rpc-result/close） | 已落地 |
| 能力注册表 `src/lib/pluginCapabilities.ts` ↔ Rust `CAPABILITIES` | 已落地，双向同名 |
| `minAppVersion` | 已落地，只比 `x.y.z` |
| ZIP 安装（路径/大小/符号链接/清单校验、覆盖保留 state） | 已落地 |
| ZIP 降级保护、`.previous-<id>` 上一版、插件页回滚 | 已落地（P401） |
| 零依赖 SDK `plugin-sdk/wensu-pane.ts` | 已落地 |
| 资源/命令/面板性能量化 | 已落地，见 `RESOURCE_MONITOR.md` |

协议改动必须同时更新：`docs/PLUGIN_SDK.md`、`plugin-sdk/wensu-pane.ts`、`pluginCapabilities.ts`、Rust `CAPABILITIES`、四个插件。缺一不可。

## 1. 优先级规则

| 级别 | 含义 | 处理方式 |
| --- | --- | --- |
| **P0** | 数据安全、错报成功、丢配置、权限绕过 | 立即修，补测试 |
| **P1** | 插件装不上/更新失败/协议不兼容，用户能看到 | 当批优先，一改一验 |
| **P2** | 开发体验、文案、错误提示、性能 | 成批处理 |
| **P3** | 市场、签名、WASM、sidecar 等架构升级 | 先定方案再排期 |

每条验收必须写清：入口、操作前后可见状态、数据落点、复测命令、失败时用户看到什么。

## 2. 里程碑

### M1 四个插件收口（预计 1–2 个工作日）

目标：四个面板全部走 `pane:`，旧分支进入只读兼容期。

| 编号 | 事项 | 现状 | 验收 |
| --- | --- | --- | --- |
| M1-01 | GitPane 迁到 `workbench` + `git.read/git.write` | **已完成** 0.2.0；`context: workbench`、两项能力，`install:local` / `package` 已补 | 版本 0.2.0；面板打开、仓库列表、状态、diff、暂存、提交各一次成功 |
| M1-02 | WeekPane 迁到 `workbench` + `week.read/week.ai` | **已完成（P398）** 0.2.0；verify/package/install、真实生成与历史回读通过 | 扫描、生成、历史报告读回成功 |
| M1-03 | CommonPages 迁到 `workbench`，能力留空 | **已完成** 0.2.0；`context: workbench`、`capabilities: []`、`pane:` 主题/active/painted | 0.2.0；收藏读写、页内打开、主题跟随 |
| M1-04 | 三个仓库补 `install:local` / `package` / CI | **已完成**；GitPane / WeekPane / ResourcePane / CommonPages 均可产 ZIP | 每个仓库都能产 ZIP，CI 跑 verify |
| M1-05 | 旧分支下线 | 兼容中；四个插件均已 ≥0.2.0，待一轮真机后删除 | 四个插件都 ≥0.2.0 并真机一轮后，删除旧 context/prefix 分支 |

具体文件：

- GitPane：已完成（0.2.0）。`transport.ts` 改用 `wensu-pane.ts`，manifest 为 `workbench` + `git.read/git.write`；`install:local` / `package` 已补。
- WeekPane：已完成（P398）。`transport.ts` 改用 `wensu-pane.ts`；`verify/package` 已断言 `workbench` + 两项能力 + 无旧 `weekpane:` 残留。
- CommonPages：已完成 `workbench` 迁移，补齐 `tools/install-local.mjs`、`tools/package.mjs`、`.github/workflows/ci.yml`、`release.yml`；产物 `commonpages.workbench-0.2.0.zip`。

验收补充：宿主加一个 debug 计数器，记录旧分支命中次数；四插件迁移后真机跑一轮，计数器为 0 才允许删分支。

### M2 安装 / 更新 / 回滚闭环（预计 2–3 天）

| 编号 | 事项 | 说明 | 验收 |
| --- | --- | --- | --- |
| M2-01 | 更新检查 | **已完成（P403）**：四个插件声明稳定 `registry.json`，打包脚本生成 id/version/zip/sha256/minAppVersion；插件页「检查更新」并发读取，单插件 404/断网/格式错误只显示行内状态 | 有新版显示版本差；无网络/404 只提示，不报错弹窗。当前 GitHub Release 尚未上传 registry，需发布新版本后才能从稳定地址读到 |
| M2-02 | 降级保护与回滚 | **已完成（P401）**：`install_zip(path, allow_downgrade)` 保留上一版到 `.previous-<id>`，降级未确认直接拒绝；插件页行内「确认降级安装」和「回滚 / 切回」 | v1→v2→回滚 v1→切回 v2；`state.json` 的启用/权限/设置都保留；失败包不改变当前版本 |
| M2-03 | 权限变更提示 | **已完成（P402）**：安装结果返回 `addedPermissions` / `removedPermissions`；插件页列出「本次新增 / 本次移除」，新增未授权时暂停并提供「授权并启用」 | v1→v2 新增 `ai:use` 显示缺少权限并可授权恢复；v3 移除权限仍保持启用 |
| M2-04 | SHA256 校验 | **已完成（P404）**：`install_zip` 发现 ZIP 同目录有 `<name>.zip.sha256` 时，流式计算并强制比对；文件最多 4 KiB，取第一个 64 位十六进制值，不匹配在改动当前版本前拒绝 | 匹配 sidecar 安装成功；篡改 ZIP 后安装失败并保留当前版本；`plugins::tests` 28/28 |
| M2-05 | 卸载清理选项 | **已完成（P410）**：`uninstall(id, remove_storage)` 默认保留私有存储；插件详情在存在存储时提供「同时删除私有存储（大小）」复选框，确认按钮同步变为「确认卸载并清空数据」 | 默认卸载后 `.storage/<id>.json` 仍在；勾选后目录、上一版和存储文件都删除；真实 dev 两条路径均已验证 |
| M2-06 | 安装体积/存储展示 | **已完成（P410）**：Rust `scan()` 递归统计插件目录（跳过符号链接）和 `.storage/<id>.json`，通过 `sizeBytes` / `storageBytes` 暴露；详情「维护与详细信息」显示安装体积和私有存储 | 真实 4.5 KiB 目录显示 4 KB、526 B 存储显示 526 B；无存储显示「无」 |
| M2-07 | 一键更新（不手选 ZIP） | **已完成（P409）**：`install_registry_update` 读取 registry，流式下载 ZIP 并同步计算 SHA256，校验通过后复用 `install_zip`；只接受 HTTPS，180s 超时，ZIP 最多 64 MiB，包内 id/version 必须与 registry 一致，同插件并发更新互斥。手动 ZIP 保留为离线安装 | 用户只点「更新到 vX」即可完成下载/校验/安装；断网、404、坏 SHA 或版本不匹配都不改变当前版本 |

M2-02 原来是 P1（静默降级会把用户环境降坏）；P401 已修，并补了失败保护、上一版目录和双向切换。

M2-03 已修：权限差集在 Rust 安装阶段计算，前端不再用一句“权限已保留”盖过 manifest 变化；只移除权限不误停插件，新增权限必须重新授权。

M2-07 不改变底层包格式（仍是 ZIP），但已消除“先保存 ZIP、再回插件页选文件”的手工流程：声明了 `registry` 的插件可以在插件页直接更新。**首次安装仍需要 ZIP 或内置安装**；完全的市场化安装要等 M4-01/02/08。开发阶段已可用 M3-04 的 debug `devPaneUrl` 免 ZIP；首次安装和普通用户仍需 ZIP 或内置安装。

M2 已闭环（P401–P410），M4-06 长任务协议（P411）、M3-01/M3-02（P412）、M3-04 宿主 dev 入口（P413）、M3-03 脚手架（P414）、M3-05 离线能力 fixtures（P415）、M3-06 最小示例仓库（P417）和 SDK 1.2.0 存储/浏览器 helper（P416）已完成。**M3 已闭环**；下一批进入 **M4-01 统一索引 → M4-02 签名 → M4-08 市场**，先解决普通用户“不下载 ZIP 也能安装/更新”的链路，再做展示与审核。

### M3 第三方可开发（预计 3–5 天）

目标：外部开发者不看宿主源码，半天内跑出一个面板。

| 编号 | 事项 | 说明 | 验收 |
| --- | --- | --- | --- |
| M3-01 | SDK 版本化 | **已完成（P412）**：`wensu-pane.ts` 顶部导出 `SDK_VERSION = "1.1.0"`，文件注释说明宿主 `apiVersion: 2` 接受 SDK 1.x；插件仓库锁文件记录 version + sha256 | 版本或字节不一致时 `sdk:check` 直接失败；独立 `tsc` 通过 |
| M3-02 | `sdk:sync` + CI 漂移检查 | **已完成（P412）**：宿主 `tools/sync-plugin-sdk.mjs` 提供 `sdk:sync` / `sdk:check`，同步 gitpane、resourcepane、weekpane 并写 `sdk.lock.json`；三个仓库新增 `tools/check-sdk.mjs` 并接入 `npm run verify` | 手改 SDK 字节后宿主和插件仓库都报 `SDK bytes drifted`；恢复后全部 ok。CommonPages 仍为手写 transport，明确不在清单内 |
| M3-03 | 脚手架 | **已完成（P414）**：`plugin-sdk/create-wensu-plugin` + `npm run create:plugin` 生成 Vite + Preact 插件，含清单、fixture、SDK 锁、verify/package/install-local | 空目录生成后 `npm install` + `npm run verify` 通过；真实宿主 3944 HMR 3 秒生效 |
| M3-04 | 宿主 dev 入口 | **已完成（P413）**：`panels[].devPaneUrl` 仅 debug 生效，只接受 loopback + 显式端口；release 清空；插件详情显示开发入口 | 真实 WeekPane 指向 Vite 后 3 秒内 HMR 生效，恢复清单后回到内置站点 |
| M3-05 | 能力 mock | **已完成（P415）**：`wensu-pane-mock.ts` + git/week/resource 三组 fixtures；`createDevPaneClient()` 自动切换真实宿主/mock；脚手架会复制 mock 与 fixtures | `mock-smoke` 覆盖全部能力、进度与取消；模板切到 mock 后构建产物包含 fixtures |
| M3-06 | 示例仓库 | **已完成（P417）**：`plugin-sdk/examples/example.workbench`，只声明 `storage:readwrite`，演示主题/active/私有存储；`verify` / `package` / `install-local` 齐全 | `npm run verify` 通过（JS 36.40 kB / gzip 14.19 kB）；真实 dev WebView2 在 `devPaneUrl` 与打包站点两条路径都完成添加、落盘、关闭重开恢复 |

M3-04 已按 `cfg!(debug_assertions)` 收口：字段在 release 读取时清空，不改变 release 的“只允许 https / 本地插件站点”约束。

### M4 治理与架构（预计 1–2 周，按需）

| 编号 | 事项 | 说明 |
| --- | --- | --- |
| M4-01 | 统一索引 | 一个 `registry.json` 汇总四个插件；或每仓库一份 + 聚合脚本 |
| M4-02 | 签名 | Ed25519/minisign，公钥内置宿主；签名覆盖 ZIP，失败拒绝安装 |
| M4-03 | 权限细化 | `notes:read:current` / `notes:read:all`、`network:<domain>`、一次性授权 |
| M4-04 | 能力调用审计 | 宿主环形缓冲记录 `plugin/capability/method/耗时/结果`，插件页可查最近 N 条 |
| M4-05 | 面板崩溃恢复 | iframe `error` / 白屏检测，自动重载一次并提供「重新加载」 |
| M4-06 | 长任务协议 | **已完成（P411）**：`pane:rpc-progress` + `pane:cancel`；宿主默认 120s 看门狗、`week.ai` 300s；`weekpane_cancel` 用 `CancellationToken` 真正终止 Git 扫描（drop 子进程）和模型 HTTP 请求。WeekPane 显示阶段进度和取消按钮 | 真实生成显示 `scan 5% → ai 40% → validate 85%`；1.5s 取消返回「已取消」；完整生成成功并写入历史 |
| M4-07 | 单插件进程归因 | 评估 Extism/WASM 或 sidecar，换掉共享 renderer 口径 |
| M4-08 | 市场 | 下载量、评分、审核；在 M4-01/02 之前不做 |

M4-01/02/08 的具体 catalog schema、Rust command、Ed25519 载荷、市场交互、文件清单和两日执行顺序见 [`PLUGIN_M4_PLAN.md`](PLUGIN_M4_PLAN.md)。该文档是开工工单，不代表已实现。

M4-06 已提前到 M2 之后完成（P411）：长任务现在有真实进度和取消，不再只靠把超时从 20s 拉到 120s。M3-01/M3-02/P416 已把 SDK 收口到 1.2.0 并接入漂移检查，M3 全部完成。下一步按 **M4-01 统一索引 → M4-02 签名 → M4-08 市场** 推进；在此之前普通用户仍需要 ZIP 或内置安装。

## 3. 技术债与风险

| 编号 | 风险 | 处理 |
| --- | --- | --- |
| R-01 | 宿主仓库有暂存的 GitPane 改动（`lib.rs` / `api.ts` 为 `MM`） | 提交前按层拆；资源监控和插件协议不要混进 GitPane commit |
| R-02 | 能力白名单前端校验，Rust 只暴露固定命令 | 新增能力必须同时改两处；CI 加一致性测试 |
| R-03 | 面板 RPC 没有宿主侧超时 | M2 加默认 30s 上限，避免 pending 无限增长 |
| R-04 | `install_zip` 覆盖时如果进程正读文件，Windows 可能占用失败 | P401 已保证失败不改变当前版本、上一版也保留；仍可能提示替换失败，尚未做“关闭面板后重试”的专门文案 |
| R-05 | 旧前缀长期保留导致双协议维护 | M1-05 设明确删除条件，不做无限兼容 |
| R-06 | 四个插件各自复制 SDK 会漂移 | M3-02 用哈希校验，不引入 npm 私服 |

## 4. 回家继续开发

家里工作区按 `SESSION_START.md` 是 `%USERPROFILE%\margin`，不是 `D:\Develop\yebian`。

```powershell
# 1) 主仓库
cd $env:USERPROFILE
git clone <yebian-remote> margin
cd margin
npm ci

# 2) 四个插件仓库（与主仓库平级，不要塞进 margin）
cd $env:USERPROFILE
git clone https://github.com/bomu1121/resourcepane.git
# gitpane / weekpane / commonpages 用各自远端

# 3) 首次 Rust 构建（较慢）
cd margin\src-tauri
cargo build

# 4) 起 dev（先关掉已安装版，避免 single-instance 顶掉）
cd ..
$env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS='--remote-debugging-port=9222'
npm run dev:app
```

插件侧：

```powershell
cd $env:USERPROFILE\resourcepane
npm ci
npm run verify
npm run install:local   # 写入 %APPDATA%\com.yebian.notes\plugins\resourcepane.workbench\
```

注意：

- `npm run dev:app` 前必须关掉已安装的文溯，否则单实例插件会把 dev 实例顶掉。
- Vite HMR 会抬高系统 CPU/磁盘，性能数字不能和 release 稳态混用。
- CDP 9222 只用于测量和真机验收，不写进产品逻辑。
- 家里的路径含 `%USERPROFILE%`，不要照抄 `D:\Develop\...`。

## 5. 提交与发布节奏

宿主按层拆：

1. `feat(plugins): declarative panel capabilities` — `plugins.rs`、`pluginCapabilities.ts`、`PluginPanelHost.vue`、`PluginPaneBoot.vue`、`types.ts`、`ResourceWorkbenchView.vue`
2. `feat(plugins): install plugin from ZIP` — `install_zip`、`api.ts`、`PluginsView.vue`
3. `docs(plugins): add panel SDK and capability spec` — `PLUGIN_SDK.md`、`plugin-sdk/`、`PLUGIN_SYSTEM.md`、README、HANDOFF、SESSION_START、experiment-log、measured.json

插件仓库独立发布：`package.json` 与 `plugin.json` 同版本，打 `v<version>` 触发 Release。

## 6. 完成定义（DoD）

一个里程碑算完成，必须同时满足：

- 清单/协议/SDK/文档四处一致，没有“代码能用但文档没写”。
- 新增或修改的能力有 Rust 单测；前端有 `npm run build` 通过。
- 至少一个真实插件在 dev WebView2 里跑通，截图或数字落到 `docs/measured.json`。
- 失败路径有可见错误，不出现“操作成功但数据没变”。
- 边界写进 `docs/PLUGIN_SDK.md` 第 8 节，不藏在提交信息里。

## 7. 明确不做

- 不在插件里跑 Node、不把 Tauri `invoke` 交给插件。
- 不做远程可执行代码加载；插件包必须本地安装。
- 不做带支付的插件市场。
- 不为单个插件改宿主协议私货；需要新能力就进能力表。
