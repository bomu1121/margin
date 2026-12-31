---
id: "yn-6a6a76495751df403240b702"
标题: "Redis 是什么"
类型: "拓展笔记"
来源: "知识拓展"
创建日期: "2026-12-30"
tags:
  - "领域/技术"
  - "主题/Redis"
  - "主题/内存数据结构存储"
父笔记ID: "vibefather-concept-07-06"
父笔记: "Redis 与缓存"
根笔记ID: "vibefather-concept-07-06"
根笔记标题: "Redis 与缓存"
分支问题: "Redis是什么"
分支层级: 1
来源任务: "run_21ba3d9340f446c0af93cc2a8b2d2b92"
---

# Redis 是什么

Redis 是一个开源的**内存数据结构存储**（in-memory data structure store），官方定义是：可用作数据库、缓存、消息代理（message broker）和流式引擎（streaming engine），延迟在亚毫秒级（https://redis.io/tutorials/what-is-redis/ ）。官方文档的表述与此一致：Redis 可以当数据库、缓存、流式引擎、消息代理用（https://redis.io/docs/latest/develop/get-started/ ）。

它属于 key/value 型 NoSQL 数据库：唯一的 key 映射到不同数据类型的 value，包括 Strings、Hashes、Lists、Sets、Sorted Sets、Streams、JSON 和 vector sets；横向扩展靠 Redis Cluster（https://redis.io/tutorials/what-is-redis/ ）。

几处容易搞错的点：

- 它不只是缓存。缓存是最常见的用途，但官方同时把它定位成消息代理和流式引擎，并支持面向 GenAI 的向量检索（https://redis.io/tutorials/what-is-redis/ ）。
- 它默认把数据放在内存里，所以快，也因此不适合当唯一的永久账本。
- 许可不再是单一的传统开源许可：官方页面说明可选 RSALv2（Redis Source Available License 2.0）或 SSPLv1（https://redis.io/about/ ）。

> 以上事实均来自 redis.io 官方页面；社区分支（如 Valkey）与 Redis 新版本许可的具体差异、本机安装的版本，待核实。
