# 资源监控与插件影响量化

2026-12-08 · P389 + P389b · dev/debug 实测

## 1. 结论

- 不引入外部监控服务或图表库。Rust 核心直接依赖 `sysinfo`，常驻一个 `System` 实例，按进程树采样 CPU、内存、磁盘 IO；Windows 私有内存用 `GetProcessMemoryInfo` 的 `PrivateUsage` 补齐。
- 资源页已拆成独立插件仓库 `D:\\Develop\\resourcepane`（远端 `https://github.com/bomu1121/resourcepane`，插件 id `resourcepane.workbench`），文溯本体只保留窄 RPC 和宿主采样，不再渲染资源页。
- `/metrics` 现在是插件工作区壳：检查安装/启用/权限/面板，找到 `resource-workbench` 后加载独立站点。整机/进程树概览、进程明细、120 点历史和插件命令/面板表都在插件站点的 iframe 里。
- 插件命令按“一次运行”记录：墙钟、源码读取、Worker 冷启动、Worker 内执行、宿主 RPC、进程树 CPU、最活跃渲染进程 CPU、读写字节、私有内存变化、结果大小和错误。净启动/净执行扣除空 Worker 基线。
- 插件面板按“一次可见会话”记录：打开时长、加载时长、树上/渲染 CPU 增量、IO、内存变化；每分钟速率按 ≥2s 会话取 p50，短会话和开发期热重载仍保留在明细与会话数里，但不放大速率。某个面板只有短会话时速率显示“—”，不做外推。
- 提供 `tools/measure-resources.mjs`，可在真实 dev WebView2 上直接输出人类可读表或 JSON，不需要手工点页面。
- 页面信息层级见 P467：默认只回答“哪个插件重”，插件影响用主从列表；应用占用和原始样本拆成独立视图。P487 把视觉从「灰底 + 等权白卡」重做为 KPI 看板，完整进程明细改为直接展开，不再默认折叠；功能、RPC 和测量口径未变。

## 2.1 看板样式选型（2026-12-11，P487）

P467 之后页面已经分层，但视觉仍是「灰底 + 等权白卡 + 大块留白」，宿主加载骨架和成品也是两套结构。这次只改表现层。调研了 5 个真实项目并逐张截图比对：

| 项目 | 形态 | 采用 / 放弃 |
| --- | --- | --- |
| [Beszel](https://github.com/henrygd/beszel) | 无外框卡片、大数字 + 状态点 + 极细曲线，首屏一台机器一张卡 | **采用**：KPI 带、极轻边框、细曲线 |
| [Homarr](https://github.com/homarr-labs/homarr) | 深浅圆角 tile 网格、间隙小、图标弱化 | **采用**：紧凑 tile + hairline 分隔 |
| [dashdot](https://github.com/MauriceNino/dashdot) | 玻璃拟态、渐变面积图 | 放弃：桌面工具里过花，和宿主壳冲突 |
| [Uptime Kuma](https://github.com/louislam/uptime-kuma) | 状态点 + 心跳条的表格式监控 | 部分采用：排名行状态 chip 与细 bar |
| [Grafana](https://github.com/grafana/grafana) | 深色近黑画布、工业风面板 | 放弃：过重；暗色只借了近黑画布 |

落地方案：

- 6 张 KPI 卡：数字 23px、meta 11px，底部 40px 放面积图或量表；`应用运行` 不再复用系统内存量表，改成最近 18 次采样的 tick 尺。
- 左栏 `插件影响` 排名 + `CPU / 私有内存 / 进程树` 三张 64px 高曲线；右栏详情跨两行，消除左右栏高度差。
- 颜色、字号（11–13px）、圆角（7/8/10px）全部取自 `--shell-*`；不引入图表库，面积图是 100×36 的 SVG polyline。
- 常数序列（如进程数稳定在 8）画中线且不填充，避免整块色域被误读成负载。
- 宿主 `ResourcePaneBoot.vue` 同步为同一套 6 KPI + split 骨架，加载态与成品不再换形。

验证：插件仓库 `npm run verify` 通过（typecheck、sdk、styles、build、无头 Edge 断言），产出 light/dark/narrow/app/records 五张截图；主仓 `npm run build`、`npm run styles:check` 通过。

### 首屏加载（2026-12-11，P489）

用 `tools/measure-first-paint.mjs` 附着 dev WebView2（CDP 9222）实测。插件通过 `window.__rpTrace()` 上报模块、主题、首帧和各 RPC 用时；宿主 DOM 另行轮询，避免把宿主交接时间算进插件。

| 路径 | 优化前 | 优化后 |
| --- | --- | --- |
| 路由切入（暖启动）到 `pane:painted` | ~334–394 ms | ~190–250 ms |
| 插件内部（iframe 文档起算） | ~245–280 ms | ~120–180 ms |
| 首屏 RPC | 6 个（含 200 条命令 + 100 条面板记录） | 4 个（快照 + 两个汇总 + 插件列表） |

改动：

- 原始样本移出首屏：`metricsRecent` / `panelRecent` 在首帧后由 `requestIdleCallback` 拉取，或切到「记录」时立刻拉取；记录页计数在未加载时显示 `—` 而不是 0。
- 首次 `snapshot` 用 `force: false` 走宿主 700ms 短缓存，之后的 2s 轮询和手动刷新再强制采样。
- `pane:painted` 从「等两个 rAF」改为「一个 rAF」；宿主骨架改为 160ms 淡出，提前一帧不会露馅。
- `formatTime` 复用同一个 `Intl.DateTimeFormat`，避免首帧 7+ 次构造格式化器。
- App 订阅 `active` 时用 ref 记上一次状态，SDK 重放 `active=true` 不再触发一次多余的全量快照。

边界：数字来自本机 dev（48 核 / 已预热宿主），冷启动（整页重载并直接进入 `/metrics`）约 0.49s，其中约 0.36s 是宿主应用启动与插件清单加载，不属于插件可控范围；未在低配机、release 构建或首次安装（磁盘冷缓存）上复测。

## 2. GitHub 调研（2026-12-08）

| 项目 | 形态 | Stars | Forks | 许可 | 最后 push | 结论 |
| --- | --- | ---: | ---: | --- | --- | --- |
| [GuillaumeGomez/sysinfo](https://github.com/GuillaumeGomez/sysinfo) | Rust 系统信息库 | 2,771 | 464 | MIT | 2026-12-06 | **采用**。直接嵌进 Tauri Rust 核心，进程/CPU/内存/磁盘/进程树都能拿。 |
| [sebhildebrandt/systeminformation](https://github.com/sebhildebrandt/systeminformation) | Node.js 系统信息库 | 3,149 | 350 | MIT | 2026-12-07 | 不采用。需要 Node sidecar，sidecar 本身也会进入测量口径，且多一层 IPC。 |
| [HuakunShen/tauri-plugin-system-info](https://github.com/HuakunShen/tauri-plugin-system-info) | Tauri 插件 | 146 | 6 | MIT | 2025-04-03 | 不采用。只是 `sysinfo` 的插件封装，已有一年多未更新，增加 IPC 但没有增加能力。 |
| [TX230/winproc-tui](https://github.com/TX230/winproc-tui) | Windows 进程监控 TUI | 123 | 11 | MIT | 2026-11-27 | 不采用。是独立终端应用，不是可嵌入库。 |

`sysinfo` 的 crates.io 数据同日核对：最新 `0.40.5`，累计下载 **268,019,263**，近期下载 **70,476,943**。星数只作流行度信号，不作为质量结论。

另外看过 `metrics-rs` / `opentelemetry-rust` 这类指标门面：它们解决指标注册、导出和聚合，不自带进程树/私有内存采样；引入后仍要 `sysinfo` 做底层，反而多一层依赖。

没有引入 Prometheus / Grafana / OpenTelemetry：它们适合服务端多实例聚合，桌面单机应用要额外端口、采集器、依赖和权限；这次需要的是本机进程树 + 每次插件运行的因果窗口，进程内采样更轻，也更容易和插件运行前后对齐。

## 3. 架构与数据流

```text
文溯 /metrics（ResourceWorkbenchView）
  └─ PluginPanelHost（context = resource-workbench）
       └─ iframe: %APPDATA%\\com.yebian.notes\\plugins\\resourcepane.workbench\\site
            ├─ 读：snapshot / metricsSummary / metricsRecent
            ├─ 读：panelSummary / panelRecent / plugins
            └─ 写：baseline / benchmark / clear
                 │ resourcepane:rpc  postMessage
                 ▼
             宿主窄 RPC（PluginPanelHost）
               ├─ resource_snapshot ───────────────┐
               ├─ plugin_metrics_* ────────────────┤
               ├─ plugin_panel_metrics_* ──────────┤
               └─ measureWorkerBaseline / runPlugin │
                                                   ▼
                                      Rust ResourceMonitor + 用户库
                                      ├─ 常驻 sysinfo::System（700ms 缓存）
                                      ├─ 进程树：应用 PID + 后代 + WebView2 兜底
                                      ├─ 角色：app / webview-browser / renderer / gpu / utility
                                      ├─ 120 点历史（CPU、私有内存、工作集、进程数）
                                      └─ user.plugin_metrics / plugin_panel_metrics（90 天）
```

- `src-tauri/src/metrics.rs`：`ResourceMonitor`、进程树、角色分类、Windows `PrivateUsage`、快照历史。
- `src-tauri/src/db.rs`：命令级/面板级样本表、汇总、百分位、清空和 90 天保留。
- `src-tauri/src/lib.rs`：`resource_snapshot`、`plugin_metrics_*`、`plugin_panel_metrics_*` 命令，全部走 `spawn_blocking`。
- `src/lib/pluginRuntime.ts` / `pluginWorker.js`：Worker 内计时、RPC 次数/耗时、堆使用（浏览器支持时），运行前后取强制资源快照。
- `src/lib/resourceDelta.ts`：取 WebView2 renderer 中 CPU 时间增量最大的进程。
- `src/lib/panelMetrics.ts`：面板会话开始/加载完成/结束埋点。
- `src/views/ResourceWorkbenchView.vue`：`/metrics` 工作区壳，处理未安装/禁用/缺权限/缺面板。
- `src/components/ResourcePaneBoot.vue`：宿主侧骨架屏，避免 iframe 首帧空白。
- `D:\\Develop\\resourcepane`：独立 Preact + TypeScript + Vite 仓库；`src/App.tsx` 是资源页全量实现，`plugin/plugin.json` 是清单。
- `tools/measure-resources.mjs`：真实 dev WebView2 的采样/基准/JSON 工具；会附着 ResourcePane iframe 点击真实页面按钮。

### 插件契约

| 项 | 值 |
| --- | --- |
| 插件 id | `resourcepane.workbench` |
| 面板 context | `resource-workbench` |
| 入口 | `plugin/plugin.json` + `main.js` + `site/index.html` |
| 安装目录 | `%APPDATA%\\com.yebian.notes\\plugins\\resourcepane.workbench\\` |
| 发布包 | GitHub Release `v*` 标签产出 `resourcepane.workbench-<version>.zip` + `.sha256` |
| 权限 | `resources:read`、`resources:write` |
| 宿主 RPC | `snapshot`、`metricsSummary`、`metricsRecent`、`panelSummary`、`panelRecent`、`plugins`、`baseline`、`benchmark`、`clear` |

iframe 通过 `resourcepane:rpc` 发 `{ id, method, params }`，宿主校验权限后回 `resourcepane:rpc-result`。插件没有 Tauri IPC、Node、文件系统或网络权限；基准与清空只能经宿主现有命令执行。

### 进程角色

| 角色 | 判定 | 说明 |
| --- | --- | --- |
| `app` | 当前 Tauri 进程 | Rust 核心、索引、后台任务。 |
| `webview-browser` | `msedgewebview2.exe` 无 `--type=` | WebView2 浏览器主进程。 |
| `webview-renderer` | `--type=renderer` | 界面与 Worker 共用；插件渲染 CPU 落在这里。 |
| `webview-gpu` | `--type=gpu-process` | 合成、GPU 缓存。 |
| `webview-utility` | `--type=utility` | 网络、音频、崩溃上报等。 |
| `webview` | 其他 `--type=` | 兜底。 |
| `helper` | 应用树中的非 WebView2 进程 | 外部工具或辅助进程。 |

## 4. 指标口径

### 命令运行

| 字段 | 含义 | 边界 |
| --- | --- | --- |
| `wallMs` | 从运行入口到 Worker 终止的墙钟 | 包含前后资源快照，适合看用户等待。 |
| `sourceMs` | 读取插件入口源码 | 宿主磁盘/插件存储开销。 |
| `workerBootMs` | 从 `new Worker` 到 `ready` | 新 Worker 冷启动；空 Worker 基线约 6ms。 |
| `runMs` | Worker 内从收到 `run` 到返回 `result` | 包含 Worker 发起的宿主 RPC 等待。 |
| `hostMs` | 宿主处理 RPC + 归一化结果 | 不含 Worker 内部逻辑。 |
| `cpuMs` | 运行前后整棵应用进程树的累计 CPU 时间差 | 含 GPU、网络、后台任务，只作方向参考。 |
| `rendererCpuMs` | CPU 时间增量最大的 WebView2 renderer | Worker 与界面共享进程，不是插件独占。 |
| `readBytes` / `writeBytes` | 进程树累计读写差 | 包含 WebView2 缓存、日志、SQLite。 |
| `memoryDeltaBytes` | 应用树私有内存差 | 受 GC、WebView2 缓存影响；不是插件堆。 |
| `resultBytes` | 归一化结果 JSON 的 UTF-8 字节数 | 不含 Worker 内部中间数据。 |

页面上的“净启动 / 净执行”分别等于 `workerBootMs - 空 Worker 启动 p50`、`runMs - 空 Worker 执行 p50`。空 Worker 基线在同机、同 dev 进程内采样 5 次取中位数；本次基线为启动 **6ms**、执行 **0ms**。

### 面板会话

- 会话从 `PluginPanelHost` 挂载且 `active !== false` 开始，隐藏或卸载时结束。
- “树 CPU/分钟” = 会话内进程树 CPU 增量 ÷ 打开时长 × 60；“渲染 CPU/分钟”同理，取最活跃 renderer。
- 汇总里的每分钟值对 ≥2s 会话取 p50；短会话仍计入会话数、累计时长和最近记录，但不参与速率，避免 dev HMR 截断会话把速率抬高。
- 面板会话不包含 `PluginPanelHost` 挂载前的插件清单加载和 `GitPaneBoot` / `WeekPaneBoot` 等待；首次进入可能另有数百毫秒到数秒的宿主准备时间。

## 5. dev/debug 实测

环境：Windows 11 Home 26200，Intel Core Ultra 9 275HX（24 逻辑核），63.43 GiB 内存，WebView2 `158.0.4370.61`，`npm run dev:app` 的 debug 构建。以下数字来自 2026-12-08 同一 dev 进程；不是 release 稳态。

### 空闲态（笔记页静置 5 秒）

- 应用运行 **3m56s**；进程树 **19.6% 单核当量** = 整机 **0.82%**（24 核）；系统 CPU **8.4%**。
- 私有内存 **690.6 MiB**；工作集 **987.1 MiB**；系统内存 **51.1%**（34.83 / 68.11 GB）。
- 磁盘仍有 **8.05 MiB/s 读 + 2.21 MiB/s 写**；dev 的 Vite/HMR、索引或其他应用可能贡献，不能当作静默基线。
- 8 个进程：

| 角色 | PID | CPU | CPU 时间 | 私有内存 | 工作集 |
| --- | ---: | ---: | ---: | ---: | ---: |
| renderer | 64368 | 7.95% | 12.27s | 299.0 MiB | 340.0 MiB |
| gpu | 43956 | 0.65% | 3.55s | 237.5 MiB | 277.5 MiB |
| browser | 53680 | 4.22% | 9.06s | 81.6 MiB | 183.6 MiB |
| app | 33460 | 5.68% | 17.44s | 34.5 MiB | 80.4 MiB |
| utility | 64012 | 1.14% | 1.58s | 14.9 MiB | 45.9 MiB |
| utility | 40160 | 0% | 31ms | 12.4 MiB | 25.7 MiB |
| utility | 23076 | 0% | 46ms | 7.6 MiB | 21.4 MiB |
| webview | 9880 | 0% | 31ms | 3.1 MiB | 12.6 MiB |

### 命令级：`jiangshan.atlas.open`

清空样本后运行 3 次，笔记 `yn-1293973bf3d8bdfba3246448`：

| 指标 | p50 | p95 |
| --- | ---: | ---: |
| 墙钟 | 36ms | 43ms |
| Worker 冷启动 | 8ms | — |
| Worker 执行 | 25ms | 30ms |
| 宿主 RPC / 归一化 | 25ms | — |
| 进程树 CPU | 79ms | 95ms |
| renderer CPU | 16ms | 32ms |
| 私有内存变化 | +2.9 MiB | — |
| 结果大小 | 86B | — |

三次总计：树 CPU **253ms**、读 **1.56 MiB**、写 **484 KiB**。净启动 **2ms**、净执行 **25ms**（空 Worker 基线 6ms / 0ms）；按净执行 <30ms 判为“低”影响。

单次近例：墙钟 33–43ms、启动 7–8ms、执行 20–30ms、宿主 20–29ms、树 CPU 79–95ms、renderer CPU 0–32ms、私有内存 +2.2 至 +4.8 MiB。

### 面板级

| 面板 | 稳定会话 | 加载 | 树 CPU | 树 CPU/分钟 | renderer CPU | renderer/分钟 | 读 / 写 | 私有内存 / renderer |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| GitPane | 7.01s | 71ms | 563ms | 4.82s/min | 125ms | 1.07s/min | 3.24 / 1.29 MiB | +43.3 / -1.69 MiB |
| WeekPane | 9.01s | 117ms | 1.06s | 7.07s/min | 125ms | 0.83s/min | 7.93 / 4.12 MiB | +92.1 / -28.54 MiB |

说明：

- 这是 dev 首次打开/重开后的单次稳定会话，不是 release 稳态；WeekPane 的 IO 和内存明显更高，但 renderer CPU 与 GitPane 接近，说明大头在宿主/数据准备而不是界面绘制。
- 同一轮还出现过 GitPane **1.24s**、WeekPane **2.48s** 的截断会话，原因是开发期 HMR 重载。GitPane 1.24s 不进入速率；WeekPane 2.48s 超过 2s，会进入速率 p50，所以 UI 汇总的 WeekPane renderer 是 **1.14s/min**，而稳定 9.01s 会话本身是 **0.83s/min**。两条截断会话仍保留在“最近面板会话”里。
- 面板内存变化包含 GC 和 WebView2 缓存回收，renderer 甚至可能为负；只看方向，不当成插件独占内存。

### 插件化复测（P389b）

独立仓库构建：`site/index.html` 0.54 kB、CSS 8.74 kB / gzip 2.13 kB、JS 35.20 kB / gzip 12.97 kB；`npm run verify` 通过（6 张卡、2 条命令行、2 条面板行、无横向溢出、基准与两步清空）。安装脚本复制 7 个文件到插件目录。

同一台机器、当前 dev/debug 实例复测：

| 样本 | 数值 |
| --- | --- |
| `jiangshan.atlas.open` 6 次 | 冷启动 p50 7ms；执行 p50/p95 19/28ms；树 CPU p50/p95 63/95ms；renderer CPU p50/p95 16/47ms；私有内存 p50 +3.4MiB；结果 86B |
| ResourcePane 自身会话 | 11.36s；加载 21ms；树 CPU 1.39s（7.34s/min）；renderer 187ms（988ms/min）；私有内存 -27.4MiB |

ResourcePane 会把自己也记进面板会话表；这是监控页自身的成本，不应与其他插件的业务面板直接等同。两步清空已在真实 iframe 中验证：第一次变“确认清空”，第二次清空后命令/面板行归零，再跑基准恢复为 1 个已启用命令 × 3 次。

## 6. 工具

```powershell
$env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS='--remote-debugging-port=9222'
npm run dev:app

node tools/measure-resources.mjs
node tools/measure-resources.mjs --recent
node tools/measure-resources.mjs --bench --recent
node tools/measure-resources.mjs --clear --bench --recent
node tools/measure-resources.mjs --json
```

- `--bench` 会附着 `resourcepane.workbench` iframe，点击插件页的“运行基准”，对每个已启用命令跑 3 次，并自动采空 Worker 基线。
- `--clear` 会清空命令级和面板级样本，只有显式传入才执行。
- `--json` 输出完整快照、命令汇总、面板汇总和最近记录，便于外部脚本消费。

PowerShell 下 `npm run ... -- --recent` 可能把参数吃掉；参数化调用直接用 `node tools/measure-resources.mjs ...`。

## 7. 诚实边界

1. **插件 CPU 不是独占值**：Web Worker 和界面共享 WebView2 renderer；“renderer CPU”是整个 renderer 进程的增量，包含同进程界面绘制。树 CPU 更粗，含 GPU、网络、后台服务。
2. **命令执行时间包含 RPC 等待**：`runMs` 从 Worker 收到 `run` 到返回 `result`，插件调用 `notes.read` 时，等待宿主的时间也计入；净执行只扣空 Worker 自身开销，不扣具体 RPC。
3. **内存只作方向参考**：私有内存变化受 GC、WebView2 缓存、其他插件面板影响；`workerHeapBytes` 依赖 `performance.memory`，当前 Electron/Chromium 安全上下文下经常为 `null`。
4. **面板会话不含宿主准备**：会话从 `PluginPanelHost` 挂载开始，插件清单加载和 Boot 骨架等待不计入；首次进入的真实等待可能高于表中数字。
5. **短会话不进入速率 p50**：<2s 的会话仍计入会话数和累计时长，但不参与每分钟速率；如果某个面板只有短会话，速率显示“—”且影响标为“样本不足”。这是为了避免开发期 HMR/快速开关污染，不是隐藏失败。
6. **所有数字来自 debug/dev**：Vite HMR、索引、其他应用会抬高系统 CPU/磁盘；release/LTO 构建、干净机器和长时间稳态需要重测。
7. **Windows 专属补丁**：`PrivateUsage` / `WorkingSetSize` 只在 Windows 生效；其他平台回退到 `sysinfo` 的 `memory()`。
8. **只有插件样本持久化**：系统资源快照和历史在内存里，重启即清空；命令/面板样本写入用户库并保留 90 天，不随 vault 同步。
9. **没有自动归因到单个插件进程**：当前所有插件面板同源，WebView2 把它们放进共享 renderer，`Performance.getMetrics` 与“最忙 renderer”都无法区分插件；P426 实测独立 `*.localhost` 站点可拆 renderer，但每插件约多 24MiB 私有 / 58MiB 工作集，生产还需 PID 差分。评估与方案见 [`PLUGIN_ATTRIBUTION_EVAL.md`](PLUGIN_ATTRIBUTION_EVAL.md)，本轮未改运行时。
10. **监控本身也有成本**：每次强制快照会 `refresh_processes(All)`，页面按 2s 轮询、快照有 700ms 缓存；进程很多的机器上会增加少量 CPU/IO，本轮没有做“关闭监控”的对照基线。
11. **汇总按插件聚合**：影响表把同一插件的所有命令样本合并后取 p50/p95；每个样本仍保留 `commandId`，可在“最近命令运行”或 `--recent` 里看单条命令。若一个插件同时有轻重差异很大的命令，应按命令拆开复测，而不是只看插件汇总。
12. **资源页是外置插件**：`/metrics` 不再内置回退 UI；插件目录缺失、被禁用、缺权限或清单缺 `resource-workbench` 时，只能显示状态卡。插件安装和授权不随文溯安装包分发。
13. **监控页测得到自己**：ResourcePane 的 iframe 也会进入面板会话样本，且插件页面轮询本身会增加 renderer/tree CPU。看其他插件影响时应把 ResourcePane 自身当作监控成本，而不是业务插件开销。
14. **面板统计自 P389b 起只覆盖当前插件工作台模型**：GitPane/WeekPane/地图/ResourcePane 都按 `PluginPanelHost` 会话记录；如果以后有页面绕过 Host 直接挂 iframe，不会自动进入面板表。
