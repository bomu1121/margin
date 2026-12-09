# 插件独立进程归因评估（M4-07，2026-12-09，P426）

> 结论：**共享 renderer 无法按插件归因，这不是实现偷懒，而是浏览器进程模型决定的**。改造成本最低的可行路径是给每个插件独立站点名（`<id>.localhost:<port>`），让 WebView2 按 site 拆 renderer，再在面板打开时做 PID 差分；它能把 CPU/内存归到插件，但每个插件会多约 **24 MiB 私有内存 / 58 MiB 工作集**。本轮只完成评估和可复现探针，没有改运行时架构。

## 1. 现在测的是什么

`/metrics` 的插件影响数据来自三层：

- `src-tauri/src/metrics.rs`：`sysinfo` 采样整个应用进程树，按命令行把 WebView2 子进程分成 browser / renderer / gpu / utility。
- `src/lib/resourceDelta.ts`：命令运行时取“CPU 时间增量最大的 renderer”，作为 `rendererCpuMs`。
- `src/lib/panelMetrics.ts`：面板会话记录开始、首帧、结束，以及同一份 renderer 增量。

问题在于：所有插件站点都由 `plugin_site` 的同一个 loopback 端口提供（`http://127.0.0.1:<port>/<plugin-id>/site/...`）。它们同源、同 site，WebView2 把多个 iframe 放进**同一个 renderer 进程**。`resourceDelta` 拿到的是“当前最忙的那个 renderer”，属于哪个插件、甚至是不是插件，都无法区分；面板并行时更会把 A 的 CPU 记到 B 的会话上。

## 2. 实测方法

新增可复现探针 [`tools/probe-plugin-attribution.mjs`](../tools/probe-plugin-attribution.mjs)：

```powershell
$env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS='--remote-debugging-port=9222'
npm run dev:app
# 打开 GitPane / WeekPane / ResourcePane 后
node tools/probe-plugin-attribution.mjs gitpane.workbench 1500
```

探针通过 CDP：

1. 用 `SystemInfo.getProcessInfo` 统计 renderer 进程；
2. 给每个 iframe target 开 `Performance.enable`；
3. 只在指定插件里跑一段 1.5s 忙循环；
4. 对比每个 target 的 `TaskDuration` / `ScriptDuration` / `JSHeapUsedSize`。

另外用临时 iframe 验证了两个变量：不同源（跨站 vs 子域）是否拆进程，以及拆开后每个 renderer 的内存成本。

## 3. 实测结果

### 3.1 当前同源方案：完全无法归因

三个插件面板（GitPane / WeekPane / ResourcePane）同源，忙循环只跑在 GitPane：

| target | TaskDuration 增量 | ScriptDuration | JSHeapUsedSize |
| --- | --- | --- | --- |
| GitPane | **1502.0 ms** | 0 ms | 4.64 MiB |
| WeekPane | **1501.9 ms** | 0 ms | 4.64 MiB |
| ResourcePane | **1501.8 ms** | 0 ms | 4.64 MiB |

三个 target 的数字几乎逐位相同，堆大小也相同；`SystemInfo` 里只有 2 个 renderer（应用 UI + 插件 iframe 群）。这说明 `Performance.getMetrics` 返回的是**进程级**指标，按 target 读并不能拆开同进程内的多个 iframe。

### 3.2 不同 site：WebView2 会拆 renderer

- 注入 `https://example.com/` iframe：renderer 数 **+1**，确认跨站隔离生效。
- 注入 `<随机>.localhost:<sitePort>` iframe：两个插件站点加载成功（正文是 GitPane），忙循环只在一个 target 里跑：

| target | TaskDuration 增量 | JSHeapUsedSize |
| --- | --- | --- |
| `a<stamp>.localhost`（忙） | **1201 ms** | 1.62 MiB |
| `b<stamp>.localhost`（闲） | **0 ms** | 1.26 MiB |

忙的 target 单独增加，闲的为 0，说明 `*.localhost` 子域被当成不同 site，各自进入独立 renderer；这时按 target 的 CPU/堆就能代表该插件。

### 3.3 拆进程的内存成本

再注入 3 个不同子域的 GitPane 面板，等待稳定后读取新增 renderer 的进程内存：

| renderer | 私有内存 | 工作集 |
| --- | --- | --- |
| 新增 1 | 26.4 MiB | 60.9 MiB |
| 新增 2 | 23.7 MiB | 58.2 MiB |
| 新增 3 | 23.8 MiB | 58.3 MiB |

即每个常驻插件面板大约 **+24 MiB 私有内存 / +58 MiB 工作集**（GitPane 这种 1.7 MB 站点、空闲状态）。四个插件全部独立后，粗算多占 **70–100 MiB 私有内存 / 170–230 MiB 工作集**；这是当前共享 renderer 方案省下来的成本。

### 3.4 生产环境不能依赖 CDP

- renderer 的命令行里只有 `--user-data-dir` / `--webview-exe-name` 等通用参数，**没有站点 origin 或插件 id**，不能从 `sysinfo` 的 cmdline 直接映射插件。
- 生产 WebView2 默认不开远程调试；为了归因常开 `--remote-debugging-port` 等于把可控制 WebView 的入口暴露给本机任意进程，不能接受。

所以生产路径只能做“面板打开时对比 renderer PID 集合，新增 PID 归给本次会话”的差分；如果一次新增多个 renderer，就标记为“无法唯一归因”，回退到共享口径。

## 4. 方案对比

| 方案 | 能否按插件归因 | 成本 | 结论 |
| --- | --- | --- | --- |
| 保持现在（同源共享 renderer） | 不能 | 0 | 继续保留为默认和回退口径 |
| 每插件独立站点 + PID 差分 | 能，CPU/内存都可到插件；并行打开时可能歧义 | 中：站点 URL、origin 校验、面板会话 schema、ResourcePane、回退逻辑；每个插件 +24 MiB / +58 MiB | **推荐分阶段实施** |
| 每插件独立 WebView2 窗口 | 能，且进程天然隔离 | 高：窗口层级/焦点/缩放/DPI/关闭/截屏全要重做 | 不建议为归因付出这个代价 |
| Extism / WASM 跑插件 | 只能跑命令，不能渲染面板 DOM | 高，且解决不了面板归因 | 不采用 |
| 每插件 sidecar 进程 | 能，但要把渲染、IPC、生命周期全部搬出 WebView | 很高 | 不采用 |

## 5. 推荐路线

**第一步（评估后不立刻做）**：把“插件站点 origin”作为协议的一部分定下来：`http://<plugin-id>.localhost:<sitePort>/site/...`。需要同步改 `plugin_site.url_for`、`PluginPanelHost` 的 `workbenchOrigin()`/日志、CSP 里对 `'self'` 的假设、以及开发入口 `devPaneUrl` 的说明。上线前要验证 Windows 上 `*.localhost` 解析、代理绕过和 WebView2 缓存行为。

**第二步**：面板会话开始/首帧时对比 renderer PID 集合，把唯一新增的 PID 写进 `plugin_panel_metrics`（需要 DB 迁移）；后续按 PID 取 `cpu_time_ms` / 私有内存增量。多个新 PID 或没有新 PID 时写空，并在 `/metrics` 明确显示“共享 renderer / 无法唯一归因”，不猜。

**第三步**：给插件页加一个开关或提示，让用户知道“独立归因会多占内存”；默认是否开启需要产品决定。插件数量多、内存紧张时，回退到共享口径更划算。

**不建议**为了归因直接上 sidecar 或 WASM：面板是 HTML 应用，WASM 解决不了 DOM；sidecar 等于重做渲染层，收益只是监控精度。

## 6. 诚实边界

- 本评估只测了 Windows 11 + WebView2 158.0.4370.61 + dev 构建；`*.localhost` 的 site 隔离行为可能随 WebView2 版本变化。
- 忙循环是合成负载，不是真实插件工作负载；`TaskDuration` 包含渲染主线程任务，不等于 CPU 总量。
- 内存数字是空闲面板的进程快照，包含共享的 V8/Blink 基础开销，不能线性外推到大插件或长时间运行。
- PID 差分在“同时打开多个插件”时天然有歧义；没有跨进程的稳定 target→PID 映射，这是当前 WebView2 的限制。
- 本轮没有改任何运行时行为，`/metrics` 仍然显示共享口径；不要把这份评估读成“已经能按插件归因”。
