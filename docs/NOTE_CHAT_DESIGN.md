# 问笔记：本地笔记库的 grounded chat（P301–P305）

> 结论：这不是“右边放一个 LLM”。问题先被拆成检索查询，答案必须建立在**块级笔记证据**上；模型可以继续调用检索/读笔记/读标注工具，但最终回答会逐条核对引用。笔记库没有覆盖时，系统直接拒答，不让模型用常识补。当前 40 条检索用例：**BM25 版 hit@1 95% / hit@5 95% / MRR 0.95**；真实 SiliconFlow API（bge-m3 + bge-reranker-v2-m3）版 **hit@1 100% / hit@5 100% / MRR 1.00**；两版 4 条无覆盖问题都是 **4/4 拒答**。100% 只说明这 40 条偏标题关键词的回归集被解决了，不是通用 IR 结论。

## 1. 调研结论

2025–2026 的主流 RAG 已经从“一次向量检索 + 生成”转向两层结构：

1. **固定检索漏斗**：查询改写/拆解 → 混合检索（BM25 + dense）→ RRF 融合 → rerank → 预算内上下文 → 带引用生成。
2. **有界 agent loop**：模型只在检索不足时继续调用工具（Self-RAG / CRAG 思路），并设置最大轮数，避免无限反思。
3. **引用纪律**：每个事实句要求 `[S#]`，答案生成后程序化检查 citation ID；没有证据时明确 abstain，而不是“看起来像真的”。
4. **聊天 UX**：三区布局（会话/证据/工作区）、inline citation + 可展开来源、检索阶段进度、停止生成、范围控制、历史会话、渐进披露工具轨迹。来源要区分“检索到”和“真正用了”。

参考：

- Anthropic, *Introducing Contextual Retrieval*（chunk 上下文前缀、contextual BM25）：<https://www.anthropic.com/news/contextual-retrieval>
- Self-RAG：<https://arxiv.org/abs/2310.11511>
- Corrective RAG：<https://arxiv.org/abs/2401.15884>
- Reciprocal Rank Fusion：<https://plg.uwaterloo.ca/~gvcormac/cormacksigir09-rrf.pdf>
- SQLite FTS5：<https://www.sqlite.org/fts5.html>
- sqlite-vec（后续 dense 通道候选）：<https://github.com/asg017/sqlite-vec>

本项目的取舍：当前只有 81 篇笔记，先把**块级检索 + 元数据/实体加成 + 多查询 RRF + 有界 agent** 做扎实；没有为了“听起来先进”硬塞一个质量不可控的 embedding。检索接口和 context pack 已经为后续 dense 通道留位置。

## 2. 一次提问的实际链路

```text
问题
  → LLM planner（2–4 个检索短句 + tags/people/events + intent；失败则回退原问题）
  → 读取笔记正文，按标题/段落切块（跳过 frontmatter、代码块、HTML 注释）
  → 每个 query 做 BM25 块检索；标题/标签/人物/事件加成
  → 多 query Reciprocal Rank Fusion（k=60）+ 当前笔记加成
  → 每篇最多 3 段（“本篇”模式最多 8 段），取 top 8 证据
  → 无证据：直接返回“笔记库没有覆盖”，不调用回答模型
  → 有证据：模型带 search_notes / read_note / related_notes / list_annotations 工具循环（最多 5 轮）
  → 校验 [S#]：有效引用保留，未知编号替换成 [?]
  → 只把“真正被引用”的来源返回给界面
```

### 2.1 检索

- 当前实现是**内存块级 BM25**：每次提问读取笔记正文并切块；81 篇规模下开销可忽略。
- 中文按 bigram 切词，英文按单词；过滤“什么/哪些/怎么/笔记/文章”等停用 bigram。
- 相关度门槛：命中 query 的 **IDF 覆盖率 ≥ 0.32**（全库）或 **0.12**（本篇），避免“论的/的段”这类常见 bigram 把无关笔记拉进来。
- 多查询用 RRF 融合；同一篇笔记最多 3 段，防止一篇笔记淹没其他来源。
- **可选 API dense + rerank（P305）**：配置 OpenAI-compatible `/v1/embeddings` + Cohere-style `/v1/rerank` 后，BM25 top 50 + dense top 50 → RRF → top 30 → rerank → 8；chunk 向量缓存在 `chat_chunk_embeddings`。没有 Key、限流或失败时回退 BM25；启用后 chunk 文本/查询会发给所填服务商。
- **dense-only 门禁**：BM25 为空时，dense top-1 cosine < **0.48** 直接丢弃；阈值在 40 正例 + 4 负例上校准（正例 min 0.4871，负例 max 0.4667）。BM25 有命中时不套这个门禁，避免误杀。换 embedding 模型需要重新标定。
- 真实 SiliconFlow `BAAI/bge-m3` + `BAAI/bge-reranker-v2-m3` 已验：40 条 hit@1 100%、MRR 1.00、拒答 4/4；首问 1267 chunk 嵌入 15.7s，缓存后单次检索 1.06–1.26s，完整问答 6.4s / 3 段引用 / grounded。仍不是通用 IR 结论；没有 CRAG/Self-RAG、语义引用校验和答案级评测，见第 6 节。

### 2.2 Agent

工具：

| 工具 | 用途 |
| --- | --- |
| `search_notes` | 用新的短查询再检索，返回新的 `[S#]` |
| `read_note` | 读取一篇笔记的最多 6 个段落，补足上下文 |
| `related_notes` | 按共同标签/人物/事件找相关笔记 |
| `list_annotations` | 读取用户自己写过的标注，作为“用户理解”的证据 |

回答模型只允许引用证据包和工具返回的编号。它可以看到最近 6 条历史消息，但系统提示明确要求：笔记没覆盖就直说，区分“笔记原意”和“推断”，跨笔记要注明篇名/小节。

### 2.3 引用校验

- 每个 `[S#]` 都必须在证据表里存在；不存在的改成 `[?]` 并给出 warning。
- 只返回被回答真正引用的 citation；不把“检索到但没用”的来源混进依据列表。
- 没有任何 citation 的回答会被标记 `grounded=false`；检索为空时根本不进入生成阶段。

## 3. 聊天界面

- 聊天是**右侧页边的一个 tab**（问 / 标注 / 出处 / 关联 / 目录 / 信息），和页边共用宽度、拖拽 resizer、收起/展开逻辑；不是另一套 fixed drawer。
- 默认宽度以聊天为准：>1500 窗口 **440px**，1180–1500 **420px**，≤1180 **380px**；可拖到 560。所有 tab 使用同一块 surface 面板。
- 顶部：全库 / 本篇范围、当前对话标题、历史、新对话；关闭由页边收起按钮统一负责。
- 消息：用户气泡；助手全宽 Markdown；inline `[S#]` 可点；来源折叠列表；工具轨迹折叠；warning。
- 输入：Enter 发送、Shift+Enter 换行；发送中显示实时工具阶段，可停止；结果用 ~1.5s 的逐字 reveal（**不是网络 token stream**）。
- 引用点击：**不关闭聊天**；跳到对应笔记并滚动到包含 quote 的 block，闪 2s 金色描边；右侧仍停在「问笔记」，当前对话保留。
- 对话归属：`chat_threads.note_id` 是创建对话的笔记；打开笔记默认恢复该笔记最近一段对话，没有就空态。历史面板可切「本篇 / 全部」，并显示归属笔记标题。
- 历史：本地 SQLite 的 `chat_threads` / `chat_messages`；两张表已加入 sync registry，线程按 id LWW、消息按 id 追加，删除走墓碑；向量缓存和 API Key 仍只在本机。

## 4. 实测

### 4.1 检索

`tools/eval-chat-retrieval.mjs`（不调用模型，仅 `chat_search`），40 条正例 + 4 条无覆盖：

| 模式 | hit@1 | hit@5 | MRR | 无覆盖拒答 |
| --- | --- | --- | --- | --- |
| BM25（无 API） | 95%（38/40） | 95% | 0.95 | 4/4 |
| SiliconFlow bge-m3 + rerank | **100%（40/40）** | **100%** | **1.00** | **4/4** |

BM25 的两条 raw miss：

- “被同僚认为胆小的人后来带三千人冲阵” → `chat_search` 0 命中；真实 chat 的 planner 生成“胆小 三千人 冲阵 昆阳”后命中。
- “明世宗差点被宫女勒死” → raw 0 命中；planner 生成“壬寅宫变 宫女 绳结 死扣 方皇后”后命中。

API 模式把这 40 条全部排到第 1；但**这 40 条大多贴近标题/关键词，不是通用 IR benchmark**。100% 只说明这个回归集被解决，不能外推为通用语义检索。dense-only 门禁 0.48 也只在这 44 条上校准；换模型必须重标。

真实 API 首问（1267 chunk，batch 64）15.7s；缓存后单次检索 1.06–1.26s；无覆盖问题 0.57s 返回空。`docs/chat-eval.json` 已记录 retrieval 配置（不含 Key）。

### 4.2 真实回答

| 问题 | 耗时 | 引用 | 结果 |
| --- | --- | --- | --- |
| 刘秀在昆阳之战里做了什么？（API dense+rerank） | 6.4s | 3 段 | grounded；trace 显示 1267 段向量 + rerank |
| 首次构建 1267 chunk 向量索引 | 15.7s | — | batch 64；之后缓存 |
| 笔记库里有没有讨论弦论？（API 模式） | 0.57s | 0 | 空结果，dense 门禁拦截 |
| 笔记库里关于刘秀军事才能的结论是什么？ | 12.8s | 17 段 | grounded，含限定/反证据 |
| 这篇笔记（朱镕基/阜新）的主要结论是什么？ | 7.5s | 10 段 | grounded |
| 笔记库里有没有讨论薛定谔猫/弦论？ | 1.85s | 0 | grounded=false，明确拒答 |
| 被同僚认为胆小的人后来带三千人冲阵？ | 4.7s | 2 段 | grounded，planner 修正检索 |
| 明世宗差点被宫女勒死？ | 6.3s | 9 段 | grounded，planner 修正检索 |
| 停止生成 | 1.2s | — | 状态“已取消”，sending=false |

UI 几何（P302）：1660 窗口 rail **440px**、正文 **780px**、chat **439px**；1000 窗口 rail **380px**、正文 **420px**；点击 citation 后仍停在「问笔记」tab、rail 保持展开、目标 block 出现 `cite-flash`。

### 4.3 构建

- `cargo test --lib`：**324 passed / 0 failed / 8 ignored**（含 rag_api HTTP contract、向量/cosine 测试）。
- `npm run build`：main **685.13 kB / gzip 230.23 kB**、CSS **301.24 kB**（含合并后的应用音量功能）。
- 检索原始数据：`docs/chat-eval.json`（含 retrieval 配置，不含 Key）。

## 5. 诚实清单

- **不是网络 token streaming**：工具阶段通过 Tauri event 实时显示；最终答案拿到后前端逐字 reveal。真正 SSE/token 流式尚未实现。
- **dense/rerank 是可选 API，真实 SiliconFlow 已验但样本很小**：默认/无 Key/失败时仍是 BM25 + 元数据 + 多查询 RRF。真实 bge-m3 + bge-reranker-v2-m3 只在 40+4 条上跑过；没有通用 IR 集，没有真实 Jina/其他 provider 对比，也没有限流/价格压力测试。dense-only 门禁 0.48 是这 44 条上校准的，换模型必须重标。中文同义改写仍依赖 planner；planner 失败会回退原问题，召回下降。
- **没有持久化 chunk 文本索引**：每次提问重新读 81 篇笔记切块；10k 篇需要 chunk FTS 和增量更新。向量缓存只复用 embedding，不省切块。
- 检索评测 40 条且偏标题关键词；没有通用 IR 集、没有人工标注的“充分性”标签。
- 引用校验只验证 ID 存在，不验证“这句话是否真的被这段证据支持”；可能仍有过度概括。系统提示要求“唯一/全部”这类断言谨慎，但没有程序化 verifier。
- 引用跳转按 quote 前 80/40/20/12 字匹配 block；跨段引用或原文被改动时可能只能跳到近似位置。
- 聊天线程/消息通过 `chat_threads` / `chat_messages` 同步到其他设备；API Key、`chat_chunk_embeddings` 向量缓存仍只在本机。没有重命名、导出、分享、删除撤销。
- 需要联网和已配置的 OpenAI 兼容模型；没有本地模型/离线 fallback。每次真实问答会消耗模型 token（实测单次约 5k–16k prompt tokens）。
- 聊天与页边共用宽度/开合，≤760 时页边整体隐藏，聊天也随之不可见；旧版 300/320 自定义 rail 宽度不会迁移到 v3；没有用户实验、没有移动端真实软键盘验收；没有重打安装包。

## 6. 2026-12 二次对照：离主流完整 Agentic RAG 还差什么

准确命名：当前是 **grounded RAG with a bounded tool loop**，不是完整 Agentic RAG。已实现的是块级 BM25 + 元数据加成 + 可选 API dense/rerank + 多查询 RRF + 有界工具 + 引用 ID 校验 + 无证据拒答；**没有** CRAG 式 retrieval evaluator、Self-RAG 式反思、claim 级引用支持校验和答案级 faithfulness 评测。dense/rerank 的 API 通道（SiliconFlow bge-m3 + reranker v2 m3）已用真实 Key 在 40+4 条上验收（hit@1 100%、拒答 4/4），但样本小且偏标题关键词；真实 Jina/其他 provider 未验。

补全顺序：

1. **P0（无新依赖）**：CRAG 式证据充分性判断 + 有界纠正检索；claim→quote 引用支持校验；答案级评测（faithfulness / citation support / abstention / answer relevancy）。
2. **P1（混合检索，API 版已接并真实验过）**：OpenAI-compatible `/v1/embeddings` + SQLite 向量缓存 + BM25/dense RRF + Cohere-style `/v1/rerank`；SiliconFlow `BAAI/bge-m3` + `BAAI/bge-reranker-v2-m3` 在 40+4 条上 hit@1 100%、拒答 4/4；无 Key/失败回退 BM25。
3. **P2**：contextual chunk header、parent-document retrieval、持久 chunk/embedding 索引的增量维护、评测门禁。

Anthropic 的 5.7%→1.9% top-20 失败率是**论文报告**，不是本机实测；BM25 的 40 条 hit@1 95% 只证明知识库被用上；API 的 100% 只证明这个标题关键词回归集被解决，都不是通用 IR 结论。完整对照与来源见 [`AGENTIC_RAG_RESEARCH.md`](AGENTIC_RAG_RESEARCH.md)。
