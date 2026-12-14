---
id: c8db1116-35a7-412b-a81b-e154f4d2af94
标题: "Agentic RAG 架构对照：当前实现与主流差距"
类型: 研究
来源: 本地
作者: 页边笔记
创建日期: 2026-12-01
tags:
  - 领域/技术
  - 主题/AI Agent
  - 主题/RAG
  - 项目/页边笔记
---

# Agentic RAG 架构对照（2026-12 二次调研）

> **结论：当前这套仍不是完整的 Agentic RAG，准确说是「块级 BM25 + 可选 API dense/rerank + 多查询 RRF + 有界工具循环 + 引用 ID 校验」的 grounded RAG。** 它把「知识库必须被用上」这件事做闭环了；2026-12-01 已接上**可选的 API dense + rerank 通道**（SiliconFlow/Jina 这类 OpenAI-compatible embeddings + Cohere-style rerank），并用真实 SiliconFlow `bge-m3` + `bge-reranker-v2-m3` 在 40+4 条上验过（hit@1 100%、拒答 4/4）。但样本小且偏标题关键词；CRAG/Self-RAG 式反思、语义引用校验和答案级评测仍缺。下面把「主流参考架构、当前实现、差距、补全顺序」拆开；不是给现有实现贴金。

## 1. 主流参考架构

综合 2025 年 Agentic RAG 综述、Self-RAG、CRAG、Anthropic Contextual Retrieval、TREC RAG 2025 的工程共识，成熟方案通常有 6 层：

| 层 | 主流做法 | 解决什么问题 |
| --- | --- | --- |
| 索引 | 语义切块 / 上下文增强 / 稀疏 + dense 双索引 / 增量更新 | 块脱离上下文、同义改写、长文档 |
| 查询理解 | 意图识别、子问题拆解、多查询、HyDE、元数据过滤 | 问题太长/太短/多跳 |
| 检索 | BM25 + dense 并行 → RRF 融合 → 召回 top 30–100 | 精确词与语义召回互补 |
| 重排 | cross-encoder rerank top 20–50 → 5–8 | 召回多但噪声大、Lost in the Middle |
| Agent 控制 | planner、retrieval evaluator、reflection、有界工具循环 | 检索失败时纠正，而不是硬答 |
| 生成与验收 | 逐句引用、abstain、faithfulness/citation 校验、评测门禁 | 幻觉、引用不支持、不可回归 |

### 1.1 检索：混合 + RRF + rerank 是 2025 的默认答案

Anthropic Contextual Retrieval 的公开数据（**论文报告，不是我们的实测**）：top-20 检索失败率 baseline 5.7% → contextual embeddings 3.7%（−35%）→ 再加 contextual BM25 2.9%（−49%）→ 再加 rerank 1.9%（−67%）。它的关键是：给每个 chunk 前置 50–100 token 的文档上下文，再做 embedding + BM25，最后用 cross-encoder 重排。

2025 TREC RAG 的生产共识也是同一条链：**BM25 + dense → RRF(k=60) → cross-encoder rerank → LLM**。RRF 只使用名次，不需要把 BM25 分数和余弦距离强行加权；这是它比“拍权重”更稳的原因。

### 1.2 Agent 控制：CRAG 与 Self-RAG 不是“多轮工具调用”的同义词

- **CRAG**（Corrective RAG）：一个轻量 retrieval evaluator 先判断检索结果够不够；不够时触发纠正动作（论文里包括 web search 和 decompose-then-recompose），而不是直接把坏证据塞给生成模型。
- **Self-RAG**：模型自己生成 reflection tokens，决定要不要检索、段落是否相关、生成是否有支持、输出是否有用；它是训练出来的能力，不是一句“请自检”的 prompt。
- **Agentic RAG 综述**（arXiv 2501.09136）：把 reflection、planning、tool use、multi-agent collaboration 列为核心设计模式；当前我们只有 planning + tool use，reflection 和“检索充分性判断”没有独立层。

因此，**不能把现有的 planner + 5 轮工具循环称为完整的 CRAG/Self-RAG**。它更接近“带工具的固定 RAG”，这是当前设计最需要补的控制层。

### 1.3 验收：引用“存在”不等于引用“支持”

- RAGAS 把 RAG 质量拆成 faithfulness、answer relevancy、context precision、context recall；我们目前只测了检索 hit/MRR，没有答案级指标。
- 引用校验至少有两层：citation correctness（引用的文档是否支持句子）和 citation faithfulness（模型是否真的依赖了该文档，而不是事后找证据）。有研究（Wallat et al., 2025）报告在特定设置下最高 57% 的引用缺乏 faithfulness；这不是说所有系统都这样，但说明“ID 存在”远不够。
- VeriCite、CiteFix 一类工作用 NLI / 语义匹配 / LLM 校验来做引用纠错；RAGAS 的 faithfulness 也是 claim 级支持判断。**我们当前只做了 `[S#]` 是否存在，属于最低一层。**

## 2. 当前实现对照

| 层 | 当前实现 | 状态 | 差距 |
| --- | --- | --- | --- |
| 切块 | Markdown 块级切块，跳过 frontmatter/代码/HTML 注释 | 有 | 没有上下文增强、父子块、重叠策略 |
| 索引 | 每次提问在内存重建 BM25 统计 | 部分 | 没有持久 chunk 索引；10k 篇需增量 |
| 查询 | planner 生成 2–4 条短句 + tags/people/events/intent | 部分 | 没有 HyDE、子问题图、查询难度路由 |
| 稀疏检索 | BM25(k1=1.2,b=0.75) + 标题/标签/人物/事件加成 + IDF 门槛 | 有 | 没有 SPLADE/学习稀疏 |
| dense 检索 | 可选 API：OpenAI-compatible `/v1/embeddings` + 本地 SQLite 向量缓存 | **真实 SiliconFlow 已验** | 只在 40+4 条上跑过；dense-only 门禁 0.48 需按模型重标 |
| 融合 | BM25 top 50 + dense top 50 → RRF(k=60) + 当前笔记加成 | 有 | 只在 API 配置完整时启用 |
| 重排 | 可选 API：Cohere-style `/v1/rerank`，30 候选 → 8 | **真实 SiliconFlow 已验** | API 失败回退 BM25；只验了 40+4 条 |
| Agent 控制 | planner + 4 工具 + ≤5 轮 + 120k token 预算 | 部分 | 没有 retrieval evaluator、纠正检索、reflection |
| 生成约束 | 只允许引用证据、无证据拒答、区分笔记/推断 | 有 | 没有 claim 级支持校验 |
| 引用校验 | `[S#]` 存在性检查；未知 → `[?]`；只返回 used | 部分 | 不验证句子是否被原文支持 |
| 评测 | 40 条检索用例 + 4 条无覆盖；hit@1/5 95%、MRR 0.95、拒答 4/4 | 部分 | 没有 faithfulness / citation precision/recall / answer relevancy |
| 运营 | chat-step、usage、停止、按笔记归属、本地 SQLite | 有 | 没有检索/重排/验证的成本-延迟分解 |

**准确命名**：当前是 **grounded RAG with a bounded tool loop**，不是完整 Agentic RAG。这个命名差异不是文字游戏：它决定了用户是否能预期“同义改写、多跳、检索失败纠正、引用真实性”这些能力。

## 3. 82 篇规模下的取舍

Anthropic 的文章自己也提醒：知识库小于约 200k tokens 时，直接把全文放进长上下文 + prompt caching 可能比 RAG 更好。82 篇笔记大致在这个量级附近，所以有两个可选基线：

1. **长上下文基线**：全库塞进 128k/1M context 模型，回答质量可能很高，但每次成本/延迟高、不可扩展到万篇、引用定位仍要另做。
2. **混合 RAG**：BM25 + 本地 dense + rerank + CRAG；前期工程多，但能扩展、可离线、可控成本。

我不建议现在上 multi-agent 或 GraphRAG：82 篇笔记的实体图/多 agent 协调收益不足以抵消复杂度和延迟；主流不等于堆最多组件。

## 4. 建议的补全顺序

### P0：不加新模型，先把“控制”和“验收”补上

1. **CRAG 式证据充分性判断**：初始证据后让 LLM evaluator 输出 sufficient/partial/insufficient + 缺失点 + 1–2 条纠正查询；不足时做一次有界补充检索，仍不足则降级而不是硬答。
2. **引用支持性校验**：对 used citations 做 claim→quote 的 LLM/NLI 校验；不支持的引用标 warning，`grounded=false`，不把它伪装成“已验证”。
3. **答案级评测**：在现有 40 条检索集之外，加 faithfulness、citation support、abstention、answer relevancy 的小型人工/LLM 双评集；没有这个，检索 95% 不能证明回答可信。

这三项不需要新依赖，能直接把当前“有工具循环”提升到“有纠正和验收的 Agentic RAG”。

### P1：混合检索（API 已接，真实 SiliconFlow 已验）

1. **API embedding**：OpenAI-compatible `/v1/embeddings`；默认 SiliconFlow `BAAI/bge-m3`（1024 维、8192 context）。DeepSeek 没有 embeddings，必须单独配 Key。
2. **向量缓存**：`chat_chunk_embeddings(model, hash, note_id, dim, vector)`，按 chunk 文本哈希增量更新；82 篇先做暴力余弦，不引入向量库。当前语料 1267 个 chunk；真实首问 batch 64 嵌入 **15.7s**，之后复用缓存；缓存后单次检索 **1.06–1.26s**。
3. **hybrid RRF**：BM25 top 50 + dense top 50 → RRF → top 30；再按每篇最多 3 段截断。
4. **API rerank**：Cohere-style `/v1/rerank`；默认 SiliconFlow `BAAI/bge-reranker-v2-m3`，30 候选 → 8。API 失败自动回退 fused 顺序。
5. **dense-only 门禁**：BM25 为空时，dense top-1 cosine < **0.48** 丢弃；在 40 正例 + 4 负例上校准（正例 min 0.4871，负例 max 0.4667）。换 embedding 模型必须重标；BM25 有命中时不套。
6. **真实结果**：40 条 hit@1 100% / hit@5 100% / MRR 1.00；4/4 无覆盖拒答；完整问答 6.4s / 3 段引用 / grounded。**但样本小且偏标题关键词，不是通用 IR 结论。**

实现位置：`src-tauri/src/rag_api.rs`、`src-tauri/src/research_chat.rs`、设置页「模型与检索 → RAG 检索」。

### P2：上下文增强与规模化

- contextual chunk header（Anthropic 式 50–100 token 上下文）；
- parent-document retrieval（小块召回、大块进上下文）；
- 持久 chunk/embedding 索引与增量更新；
- 评测门禁进 CI，记录 p50/p95 延迟、token 成本、拒答率。

## 5. 诚实清单

- 本文的 Anthropic 5.7%→1.9% 是**论文报告**，不是本机实测；我们的 40 条 95% 是**本机实测**，但偏标题关键词，不能拿来证明语义检索。
- **dense/rerank 已用真实 SiliconFlow Key 验过，但样本很小**：`bge-m3` + `bge-reranker-v2-m3` 在 40 正例 + 4 负例上 hit@1 100%、拒答 4/4；首问 1267 chunk / batch 64 / **15.7s**，缓存后检索 1.06–1.26s，完整问答 6.4s / 3 段引用。**这只证明这个偏标题关键词的回归集被解决，不是通用 IR。** 没有 Jina/其他 provider 对比，没有限流/价格压力测试，也没有 1000+ 查询的大集。
- **dense 门禁 0.48 是模型相关的**：在 bge-m3 的 44 条上，正例 min 0.4871、负例 max 0.4667，分离只有 0.0204；换 Jina/Qwen 或更大语料必须重新标定，不能把这个数字当通用阈值。
- **API 用量未入账**：embedding/rerank 的 token 没进 ChatUsage/制作台费用账本；需要按 provider 控制台对账。
- CRAG 的原始 evaluator 是轻量模型；用 LLM-as-judge 是工程近似，不是论文的完全相同实现。
- Self-RAG 需要训练 reflection token；我们最多做 prompt/LLM 校验的近似，不能声称实现了 Self-RAG。
- 引用支持性校验即使做了，也只能证明“这段原文支持这句话”，不能证明模型真的依赖了它（citation faithfulness）；后者需要因果/反事实实验。
- 当前 82 篇规模下，长上下文基线可能比 RAG 更简单；没有做同题对比，不能断言 RAG 一定更好。
- API 检索配置在设置页，默认启用但无 Key 时不会发请求；Key 存本机 SQLite（与现有模型 Key 同一存储方式），不参与同步。**启用 API 后，笔记 chunk 文本和查询会发送给所填 embedding/rerank 服务商**；不启用或失败时完全本地 BM25。
- embedding/rerank 的 token 用量目前**没有计入**聊天窗口的 usage/token 标签，也没有并入制作台的费用账本；要按 provider 控制台对账。

## 6. 来源

- Singh et al., *Agentic Retrieval-Augmented Generation: A Survey on Agentic RAG*, arXiv:2501.09136. <https://arxiv.org/abs/2501.09136>
- Asai et al., *Self-RAG: Learning to Retrieve, Generate, and Critique through Self-Reflection*, arXiv:2310.11511. <https://arxiv.org/abs/2310.11511>
- Yan et al., *Corrective Retrieval Augmented Generation*, arXiv:2401.15884. <https://arxiv.org/abs/2401.15884>
- Anthropic, *Introducing Contextual Retrieval*, 2024. <https://www.anthropic.com/news/contextual-retrieval>
- Cormack et al., *Reciprocal Rank Fusion outperforms Condorcet and individual Rank Learning Methods*, SIGIR 2009. <https://cormack.uwaterloo.ca/cormack/cormacksigir09-rrf.pdf>
- Ragas, *Available metrics*. <https://docs.ragas.io/en/stable/concepts/metrics/available_metrics/>
- Wallat et al., *Correctness is not Faithfulness in RAG Attributions*, arXiv:2412.18004 / ICTIR 2025. <https://arxiv.org/abs/2412.18004>
- Qian et al., *VeriCite: Towards Reliable Citations in Retrieval-Augmented Generation via Rigorous Verification*, arXiv:2510.11394. <https://arxiv.org/abs/2510.11394>
- TREC 2025 RAG track overview / participant papers. <https://trec.nist.gov/pubs/trec34/papers/>
- SiliconFlow API docs（OpenAI-compatible embeddings + Cohere-style rerank）. <https://docs.siliconflow.cn/>
- Jina AI API docs（multilingual embeddings + rerank）. <https://docs.jina.ai/>
