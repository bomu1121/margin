# 当前交接卡（2026-12-12）

> 这是当前状态快照，不是历史日志。分支、HEAD 和工作区以 `npm run agent:baseline` 的实时输出为准。完整旧交接见 [`archive/HANDOFF-2026-12-12.md`](archive/HANDOFF-2026-12-12.md)，只在追溯旧决策时定点检索。

## 当前工作区

P513 正在把智能体上下文从“继续追加长文档”改为“短活动层 + 可执行规则 + 历史归档”：

- 根规则、会话入口和本交接卡已压缩，历史交接与 README 旧限制已归档。
- 新增 `.agents/policy.json`、基线命令、规则审计、提交消息与 pre-push hook、盲测执行器、性能棘轮和 Node 测试。
- `AGENTS.md` 的每条长期规则都必须命中策略清单；活动文档超过预算或新增未登记 `AGENTS` / `SKILL` / Cursor 规则会失败。
- 核心已通过 `npm run verify:agent`：**13/13** Node 测试、**9/9** 根规则、活动预算全通过，盲测协议为 **2 任务 × 3 条件 × 3 次 = 18 次**。`npm run build`、`perf:check`、dev/install 两条 `perf:runtime:check` 均通过；插件测试 **22/22** 通过；Rust 测试 exe 在注入既有 Common Controls manifest 后 **552 passed / 0 failed / 13 ignored**。
- 真实消融已启动但没有有效结果：第 1 个隔离 checkout 漏了被 Git 忽略的 Tauri 测试资源标记，执行器已修复资源复制；独立 judge 随后被模型代理 **HTTP 402 Insufficient Balance** 阻断。当前为 **0/18 有效盲评分**，状态见 [`agent-context-experiment-status.json`](agent-context-experiment-status.json)，不能用自评分或未完成的 `--no-judge` 运行代替。
- NSIS 安装包已构建并覆盖安装：`文溯_0.1.0_x64-setup.exe` **21,419,324 B / 20.43 MiB**，SHA256 `BC9B4F3A…DA4AE`。在 150% DPI 下真实最小窗轨为 **1560×1020 物理 / 1040×680 逻辑**，WebView 视口 **1026×672**；制作台首页、任务、自动化、编辑弹窗和真实检查通知均已从安装版访问。

P509–P512 制作台三屏、自动化页和检查通知已通过 dev/CDP 的 1440 与 1040 验收，自动化空订阅、依赖阻断、编辑弹窗和右下角通知也已用隔离 UI 状态复核；这些状态注入没有写入后端数据。安装版仍需最终打包验收。

## 仍需在真机复核

- P509–P512 的新安装包已通过制作台三屏和关键状态检查。窗口最小宽度仍是 1040 逻辑像素；屏幕高度不足时 Tauri 会按可用工作区压缩高度。
- P510 的独立视觉评审服务连续返回 `429`，没有独立审美结论；P511/P512 的依赖阻断、空订阅和编辑弹窗没有重新逐项截图。
- `probe-codex-shell.mjs` 在当前 Codex 版本曾返回 `css: 0 files`。涉及外壳数值时先跑当前探针，没有输出就不写数值。
- Windows release 构建需要 NASM；全局 `AWS_LC_SYS_NO_ASM=1` 只适用于 debug，已在本次构建修复中移除。
- 群渡远端登录、群头像和真实发送仍有既定的真机链路限制。远端 runner 更新后必须重启计划任务，重新配对后必须同步更新固定房间参数。

## 当前下一步

1. 模型代理恢复额度后，用同一计划运行 18 次盲评：`npm run agent:ablation:run -- --out .agent-eval/blind-20261212-v2`。judge 只允许读脱敏证据，不得访问条件 worktree。
2. 推送分支并确认 GitHub Actions 的 `Agent policy` 工作流通过。

## 不能误改的边界

- `sample-vault/`、`shots/` 和 `.agent-eval/` 下的运行产物默认不提交。
- 手动设置的上限、刻意保留的兼容路径、已知环境失败和未完成真机项先按 `README.md` 第 8 节判断。
- 规则审计只证明仓库结构和命令契约，不证明某段提示词能提升模型效果。效果结论必须来自预先登记、隔离运行、盲评和执行轨迹复核；当前 402 阻断不能写成“规则无效”。
