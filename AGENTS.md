# AGENTS.md

项目级约定。根指令只保留长期有效的操作边界，详细历史不进入活动上下文。

- 开始任务先运行 `npm run agent:baseline`，用输出中的真实分支、工作区、当前交接和「没做完的 / 已知限制」复述基线；基线失败先修规则或工具，再动代码。
- 修改规则、技能、会话入口或已知限制时，开始前先运行 `npm run agent:audit`，修改后再运行一次；所有根规则必须登记在 `.agents/policy.json`，新增未登记指令或超预算文档会让检查失败。
- `docs/archive/` 只作历史证据，不进入新会话的默认阅读集合；需要旧验收细节时按编号或关键词定点检索，避免把历史日志重新灌回活动上下文。
- 涉及 Codex 外壳 / 侧栏视觉对齐时，先读 [docs/CODEX_SHELL_PLAYBOOK.md](docs/CODEX_SHELL_PLAYBOOK.md)，并运行 `npm run probe:codex-shell -- --diff docs/codex-shell-baseline.json`；Codex 数值只取当前探针结果，不凭记忆填写。
- 提交信息由本地 hook 和 `npm run check:commit-msg -- --message "<message>"` 检查；新 clone 先运行 `npm run agent:setup-hooks`，提交按 Rust 后端、前端页面、图谱、工具、文档分层，不把无关改动放进同一个 commit。
- AI / 自动化调试使用 `npm run dev:quiet`，需要人工查看时使用 `npm run dev:app`；已有实例先按 [docs/SESSION_START.md](docs/SESSION_START.md) 走静默接管，只有接管失败才新起窗口。
- 改代码前以 `npm run agent:baseline` 输出的「没做完的 / 已知限制」为准，不把手动上限、未安装的未提交改动或已知环境问题当成 bug 直接改掉。
- 性能敏感改动收尾运行 `npm run verify:perf`；改动启动或渲染路径时，再用 `npm run perf:runtime:check` 对比运行基线。只有确认增长有明确收益并记录原因后，才运行 `perf:capture` 或 `perf:runtime:capture` 更新棘轮。
- 会话内的设计图、架构图或方案，除会话中展示外还要在笔记库 `开发测试/` 留一份；交互图用带 `格式/HTML` 标签的整页 HTML 笔记，文档用 Markdown，写明结论和诚实边界，笔记库内容不提交。
