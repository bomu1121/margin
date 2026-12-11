# AGENTS.md

项目级约定，与其他说明冲突时以本文件为准：

- 新会话先按 [docs/SESSION_START.md](docs/SESSION_START.md) 做基线复述，并读 [docs/HANDOFF.md](docs/HANDOFF.md) 的当前状态，再动代码。
- 涉及 Codex 外壳 / 侧栏视觉对齐时，先读 [docs/CODEX_SHELL_PLAYBOOK.md](docs/CODEX_SHELL_PLAYBOOK.md)，并跑 `node tools/probe-codex-shell.mjs --diff docs/codex-shell-baseline.json`；不要凭记忆写 Codex 数值。
- 提交信息遵循 [CONTRIBUTING.md](CONTRIBUTING.md)。
- 提交按层分组：Rust 后端、前端页面、图谱、工具、文档分开；不把无关改动塞进同一个 commit。
- 日常开发迭代用 `npm run dev:app`（Tauri dev + Vite HMR），不要每次改完都 `tauri build` 再安装；只有用户明确要安装包验收或发布时才构建安装。运行 dev 前先关掉已安装版，避免 single-instance 插件把 dev 实例顶掉。
- AI / 自动化调试一律用 `npm run dev:quiet`：窗口隐藏、可 CDP 截图，不抢前台焦点；静默状态会写 `dev-parked` 标记，Rust 热重启和换会话后继续生效。发现已有实例时先经 CDP 把旧实例收进静默并沿用它的 Vite / Rust 监听，不另起窗口；接管失败才报错。需要亲眼看界面时运行 `npm run dev:show`（或点托盘「打开文溯」）。`npm run dev:app` 只用于人主动查看，它会清掉该标记并保留 CDP 9222，方便下一个会话接管。
- 改代码前先看 README 的「没做完的 / 已知限制」，不要把手动设的上限当成 bug 直接改掉。
- 会话内交付的设计图 / 架构图 / 方案，除了会话内可视化，还要在笔记库的 `开发测试/` 留一份：交互图用带 `格式/HTML` 标签的整页 HTML 笔记，文档用 Markdown（结论 + 诚实边界）；笔记库内容不提交。
