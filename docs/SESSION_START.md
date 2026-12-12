# 新会话启动流程

活动上下文由命令生成，永久解释留在本文件。新会话先运行：

```powershell
npm run agent:baseline
```

输出包含真实分支、HEAD、最近提交、工作区改动、最近实验和活动已知限制。`docs/HANDOFF.md` 与本文只供按需查阅，不再进入默认活动上下文。规则有问题时命令会直接失败。不要在会话开始时手工读取 `docs/archive/`、`docs/experiment-log.txt` 全文或 README 的历史验收记录。

## 1. 基线复述

拿到输出后只复述四件事：

1. 当前分支、HEAD、工作区里哪些改动未提交；
2. 与本次任务直接相关的最近实验和活动已知限制；
3. 哪些上限、失败或未安装状态是刻意保留的；
4. 本轮只改哪一个变量，以及改完用什么命令复测。

当前工作区可能已有别人的未提交改动。基线用于识别它们，不授权提交、覆盖或顺手修复。

## 2. 选择最小任务上下文

先用文件搜索定位相关页面、代码、测试和设计说明，再只读命中文件。`docs/` 不是一次性语料库，不要整目录加载。

| 任务 | 首选证据 |
| --- | --- |
| 制作、订阅、模型、ASR、续跑 | `docs/PRODUCTION.md`、相关专项设计、最近对应 P 编号 |
| 笔记阅读、侧栏、搜索、标注 | `docs/NOTE_READING_AUDIT.md`、`docs/SIDEBAR.md`、`docs/SEARCH_DESIGN.md` |
| 外壳与 Codex 像素对齐 | `docs/CODEX_SHELL_PLAYBOOK.md` 和 shell probe 当前输出 |
| 事实、来源、候选、拆分 | 对应 `docs/FACT_*` / `docs/HISTORY_*` 设计和评测数据 |
| 索引、同步、插件、白板 | 对应专项文档与当前代码/测试 |
| 旧决策和历史验收 | `docs/experiment-log.txt` 按关键词或 P 编号定点检索 |

`docs/HANDOFF.md` 只保存当前快照，历史交接在 `docs/archive/HANDOFF-2026-12-12.md`。`README.md` 第 8 节只写当前仍有效的限制，旧条目在 `docs/archive/README-known-limits-2026-12-12.md`。两者都不由基线命令自动注入，需要相关上下文时再打开。

## 3. 开发入口

- 日常人工查看：先关闭已安装版，再运行 `npm run dev:app`。
- AI / 自动化调试：运行 `npm run dev:quiet`。已有实例先通过 CDP 9222 接管；接管失败才报错。
- 需要把静默实例显示出来：运行 `npm run dev:show`。
- 只有用户明确要求安装包验收或发布时才构建安装包。

## 4. 验证与提交

1. 先跑与改动最接近的基线测试，改完用同一命令复测。
2. 前端改动至少运行 `npm run build`。Rust 改动运行对应 `cargo test --lib <filter>`；收尾再评估全量 `cargo test --lib`。
3. 规则、状态文档或工具改动运行 `npm run verify:agent`。
4. 提交前运行 `git diff --check`、`git diff --stat` 和 `git status --short`。
5. 新 clone 运行 `npm run agent:setup-hooks`；提交主题通过 `.githooks/commit-msg` 或 `npm run check:commit-msg -- --message "<message>"` 校验。
6. 按 Rust 后端、前端页面、图谱、工具、文档拆分提交。用户没有明确要求时不 push。

不要把 `dist/`、`src-tauri/target/`、`node_modules/`、`sample-vault/` 运行产物或临时截图提交进去。

## 5. 文档维护

- `AGENTS.md` 只放长期规则，每条都要登记在 `.agents/policy.json`。
- `docs/HANDOFF.md` 只放当前状态和下一步。完成的验收细节追加到 `docs/experiment-log.txt`，从交接卡删除。
- `README.md` 第 8 节只放当前限制。修复或下线后删除条目，不在这里维护完整变更史。
- 新增规则前先问它能否变成测试、类型、lint、命令或 hook。能用机器判定的约束不写成第二条口头规则。
- 无法机械判断的规则保留简洁理由、适用边界和验证方法。未经消融验证的效果描述不写成事实。
