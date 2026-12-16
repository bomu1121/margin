# Agent 引擎重构：旧版示意与新版架构（2026-12-16）

> 这份文档只记录这次引擎重构前后的结构与差异；界面上的「引擎 / 架构」页同步提供可切换的“新版引擎图 / 旧版对照（已废弃）”。

## 1. 旧版引擎示意图（已废弃，仅作对照）

```text
┌──────────────────────────────────────────────────────────────────────────────┐
│  ZCode general-purpose 子代理提示（编码代理身份）                           │
│  “搜索代码库 / NEVER create files / NEVER proactively create *.md”           │
└──────────────────────────────────┬───────────────────────────────────────────┘
                                   │ 强行拼接
┌──────────────────────────────────▼───────────────────────────────────────────┐
│  固定 NOTE_OUTPUT_CONTRACT：所有模式都写 note.md                             │
│  ai-note / tech-note / whiteboard-research / expand-note 共用同一套循环      │
└──────────────────────────────────┬───────────────────────────────────────────┘
                                   │
┌──────────────────────────────────▼───────────────────────────────────────────┐
│  手写 while 循环（note_engine 1275 行；trace/cite/chat 各自再写一套）        │
│  · 每轮直接 clients::chat_tools：无网络重试                                  │
│  · messages 无限追加：无上下文压缩，compacted 恒为 0                         │
│  · 预算只在累计 prompt_tokens 超限后判死                                     │
│  · 工具固定全量：read/write/edit/list_dir/bash/fetch_url(+search/MCP)        │
│  · bash 同步阻塞且无超时；fetch_url 自写一份，无内网拦截/正文提取            │
│  · run_json phases 写死，todos 空，失败丢弃已写好的 note.md                  │
└──────────────────────────────────┬───────────────────────────────────────────┘
                                   │
┌──────────────────────────────────▼───────────────────────────────────────────┐
│  校验只有 validate_note：检查 ``` 奇偶；标题/篇幅/结构/答题形态全不校验      │
│  repair_prompt 仍硬编码“HTML 代码块未闭合”                                   │
└──────────────────────────────────────────────────────────────────────────────┘

实际症状：
· 问“找一下对应的项目地址” → 被完整笔记模板拉成 3000 字综述 + “可以怎么用”
· 拓展分支连续检索 20+ 轮 → 200 万 token 预算耗尽，整单失败
· 选区来自渲染后的正文（粗体标记被去掉）→ 回原始 Markdown 匹配失败
```

## 2. 新版引擎架构图

```text
入口任务（AI 成稿 / 技术笔记 / 白板研究 / 知识拓展）
        │
        ▼
┌───────────────────────┐
│  01 任务契约           │  显式声明，不从提示词猜
│  full_note             │  完整笔记：标题 ≤ 80 字
│  whiteboard_research   │  研究笔记：事实/推断/待查
│  expand_fact           │  事实问答：≤ 1200 字、标题 ≤ 24 字、禁止完整笔记小节
│  expand_explain        │  讲清选段：≤ 3500 字、按需给“可以怎么用”
│  expand_deep           │  深挖分支：≤ 6000 字、事实/判断/待核实分开
└──────────┬─────────────┘
           │ 决定：系统提示、工具白名单、预算、校验器
           ▼
┌──────────────────────────────────────────────────────────────────────────────┐
│  02 共享 Agent 运行时（agent_runtime.rs）                                     │
│                                                                              │
│   轮次/壁钟检查 ─→ 上下文压缩 ─→ Provider 调用（带重试）                      │
│        ▲                              │                                      │
│        │                              ▼                                      │
│   真实事件记录 ←── 工具执行（白名单 + 单工具/总次数上限） ←── tool_calls    │
│        │                              │                                      │
│        └────────────── 无工具调用 ────┘                                      │
│                              │                                               │
│                              ▼                                               │
│                    任务验收 / 定向修复（≤ 2 轮）                              │
│                              │                                               │
│                              ▼                                               │
│              note.md + 血缘 front matter + agent-run.json                    │
└──────────────────────────────────────────────────────────────────────────────┘
           │
           ├── 上下文管理：max_context_chars、旧工具结果截断、整组淘汰；
           │               压缩次数写入 run_json.compacted
           ├── 工具策略：按契约白名单二次拦截；max_tool_calls /
           │             max_tool_calls_per_name；bash 20s 超时；
           │             fetch_url 复用受控 web_fetch（拒内网/提正文）
           ├── 预算与取消：轮次、prompt tokens、壁钟、工具次数四重上限
           └── Provider 层：OpenAI 兼容工具调用；429/5xx/超时退避重试；
                            保留已完成回合；取消中止响应体读取

接入同一共享运行时：note_engine（成稿/技术/白板/拓展）、trace_agent、cite_agent
问笔记（research_chat）：保留专用检索合成管线（BM25 + 可选 dense/rerank +
合成回退），共用 Provider 重试/超时；其检索与引用验收不在本轮改动内。

评测与回归：
  1) 契约单测：标题/篇幅/禁止小节/工具白名单/源码粘贴；
  2) 模拟 LLM 循环测试：429 重试、工具白名单拦截、自动修复、
     上下文压缩、真实 phases/compacted；
  3) 真实问题实跑：本轮用真实模型实跑“找一下对应的项目地址”——
     expand_fact 契约、6 回合、47,179/1,358 tokens、标题《同事 Skill 的 GitHub 地址》；
     解释选段 / 机制深挖的自动化真实模型基线尚未接入。
```

## 3. 逐项优化对照

| 维度 | 旧版 | 新版 |
| --- | --- | --- |
| 引擎身份 | ZCode 编码子代理，提示与“写笔记”冲突 | 文溯中文笔记编辑；任务差异走契约 |
| 产出形态 | 所有任务都写完整 `note.md` | 5 类输出契约 + `validate_contract` |
| 工具面 | 固定全量 | 按契约生成白名单，运行时再次拦截，按工具限次 |
| 上下文 | 无限追加，无压缩 | 字符预算 + 旧工具结果截断 + 整组淘汰，记录 `compacted` |
| 预算 | 累计 token 事后判死 | 轮次 / tokens / 壁钟 / 工具调用四重上限 |
| Provider | `chat_tools` 一次失败即终止 | 429/5xx/超时退避重试，保留已完成回合 |
| 工具安全 | bash 同步阻塞无超时；fetch 自写无内网拦截 | bash async 20s 超时；fetch 复用 `web_fetch` 受控抓取 |
| 日志 | `phases` 写死、`compacted: 0`、`todos: []` | 真实 turns / phases / compaction / wall time / usage |
| 修复 | 只修代码块，提示硬编码 HTML | 按契约定向修复，最多 2 轮，不重写整篇 |
| 循环数量 | note / trace / cite / chat 四套手写 | note、trace、cite 共用 `agent_runtime`；chat 保留专用检索合成 |
| 测试 | bash 编码、年份、提示前缀等边角 | 增加模拟 LLM HTTP 服务测试重试、工具拦截、契约打回修复、上下文压缩 |

## 4. 代码位置

- `src-tauri/src/production/agent_runtime.rs`：共享运行时、预算、上下文压缩、真实事件日志
- `src-tauri/src/production/note_engine.rs`：笔记编辑器身份、5 类契约、工具/校验/修复适配
- `src-tauri/src/production/clients.rs`：`chat_tools` 重试与 120s 超时
- `src-tauri/src/production/engine_mode.rs`：模式预算、契约与能力声明
- `src-tauri/src/production/expand.rs`：契约分类（事实问答 / 讲清选段 / 深挖）
- `src-tauri/src/production/trace_agent.rs` / `cite_agent.rs`：迁到共享运行时
- `src-tauri/src/production/web_fetch.rs`：受控抓取复用
- `src/components/production/ProductionArchitecture.vue`：新版引擎图 + 旧版对照图
