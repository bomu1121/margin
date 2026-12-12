# 当前交接卡（2026-12-12）

> 这是当前状态快照，不是历史日志。分支、HEAD 和工作区以 `npm run agent:baseline` 的实时输出为准。完整旧交接见 [`archive/HANDOFF-2026-12-12.md`](archive/HANDOFF-2026-12-12.md)，只在追溯旧决策时定点检索。

## 当前工作区

P513 已把智能体上下文从“继续追加长文档”改为“最小契约 + 可执行规则 + 历史归档”：

- 真实盲测后，根 `AGENTS.md` 收缩为 **301 B / 4 条规则**；本交接卡和 `docs/SESSION_START.md` 不再登记为活动上下文。
- 新增 `.agents/policy.json`、基线命令、规则审计、提交消息与 pre-push hook、盲测执行器、性能棘轮和 Node 测试。
- `AGENTS.md` 的每条长期规则都必须命中策略清单；活动文档超过预算或新增未登记 `AGENTS` / `SKILL` / Cursor 规则会失败。
- 核心已通过 `npm run verify:agent`：**15/15** Node 测试、**4/4** 根规则、活动预算全通过，盲测协议为 **2 任务 × 3 条件 × 3 次 = 18 次**。`npm run build`、`perf:check`、dev/install 两条 `perf:runtime:check` 均通过；插件测试 **22/22** 通过；Rust 测试 exe 在注入既有 Common Controls manifest 后 **552 passed / 0 failed / 13 ignored**。
- 真实消融完成 **18/18** 次运行，客观检查 **36/36** 通过。`wikilink-rename` 中位数为 full **10** / domain **10** / minimal **9**；`quick-link-extraction` 为 **10 / 10 / 10**。完整包相对较强短组均提升 **0**，没有达到预登记 2 分门槛，因此已执行 `remove-full`。状态与全部 18 个分数见 [`agent-context-experiment-status.json`](agent-context-experiment-status.json)。
- NSIS 安装包已构建并覆盖安装：`文溯_0.1.0_x64-setup.exe` **21,419,324 B / 20.43 MiB**，SHA256 `BC9B4F3A…DA4AE`。在 150% DPI 下真实最小窗轨为 **1560×1020 物理 / 1040×680 逻辑**，WebView 视口 **1026×672**；制作台首页、任务、自动化、编辑弹窗和真实检查通知均已从安装版访问。

P509–P512 制作台三屏、自动化页和检查通知已通过 dev/CDP 的 1440 与 1040 验收，自动化空订阅、依赖阻断、编辑弹窗和右下角通知也已用隔离 UI 状态复核；这些状态注入没有写入后端数据。新安装版已完成最终打包与关键窗口验收。

## 仍需在真机复核

- P509–P512 的新安装包已通过制作台三屏和关键状态检查。窗口最小宽度仍是 1040 逻辑像素；屏幕高度不足时 Tauri 会按可用工作区压缩高度。
- P510 的独立视觉评审服务连续返回 `429`，没有独立审美结论；P511/P512 的依赖阻断、空订阅和编辑弹窗没有重新逐项截图。
- `probe-codex-shell.mjs` 在当前 Codex 版本曾返回 `css: 0 files`。涉及外壳数值时先跑当前探针，没有输出就不写数值。
- Windows release 构建需要 NASM；全局 `AWS_LC_SYS_NO_ASM=1` 只适用于 debug，已在本次构建修复中移除。
- 群渡远端登录、群头像和真实发送仍有既定的真机链路限制。远端 runner 更新后必须重启计划任务，重新配对后必须同步更新固定房间参数。

## 本轮交付

- 执行器、复跑保护、最小活动契约与回归测试提交为 `846545c`。
- 实测结果、报告与交接文档提交为 `be55f19`，预提交后的 `Agent policy` GitHub Actions 运行已成功。
- 后续规则改动运行 `npm run verify:agent`；构建或运行路径改动再运行 `npm run verify:perf`，涉及启动/渲染时追加 `npm run perf:runtime:check`。

## 不能误改的边界

- `sample-vault/`、`shots/` 和 `.agent-eval/` 下的运行产物默认不提交。
- 手动设置的上限、刻意保留的兼容路径、已知环境失败和未完成真机项先按 `README.md` 第 8 节判断。
- 规则审计只证明仓库结构和命令契约，不证明某段提示词能提升模型效果。本次删除依据是预登记的 18 次盲评与 2 分门槛；两类任务仍不等于所有代码任务。
