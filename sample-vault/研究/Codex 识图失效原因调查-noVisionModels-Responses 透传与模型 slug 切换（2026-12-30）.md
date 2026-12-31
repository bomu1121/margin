---
id: 5ce40bfa-a239-40ef-a143-eac644739be8
标题: Codex 识图失效原因调查：noVisionModels、Responses 透传与模型 slug 切换（2026-12-30）
类型: 调研笔记
关联笔记: vibefather-concept-02-09
创建日期: 2026-12-30
领域: 技术
tags:
  - 领域/技术
  - 主题/Codex
  - 主题/DeepSeek
  - 主题/识图
  - 主题/opencodex
---

# Codex 识图失效原因调查：noVisionModels、Responses 透传与模型 slug 切换（2026-12-30）

> 关联笔记：[[多模态 AI]] ｜ 调研日期：2026-12-30

## 结论

**2026-12-22 下午起 Codex 无法直接识图，不是 DeepSeek 模型不支持图片，也不是 opencodex 包版本变了。直接原因是两件事在 12-22 碰头：Codex 侧的模型 slug 从 `deepseek/deepseek-v4-flash` 切到了 `deepseek/deepseek-flash`；同时 `~/.opencodex/config.json` 的 `providers.deepseek.noVisionModels` 里自定义了 `deepseek-flash`。**

- 旧 slug `deepseek/deepseek-v4-flash` 在 opencodex 注册表里有 `modelWireDefaults`，Codex 的 Responses 入站直接走 `openai-responses` 透传。透传适配器从 `parsed._rawBody`（原始请求体）重建上游请求，而 `stripImagesInPlace()` 只改 `parsed.context.messages`，剥离对透传无效，原图直接到达 DeepSeek。DeepSeek 上游本身支持图片输入，所以 12-03 至 12-22 上午一直“能识图”。
- 新 slug `deepseek/deepseek-flash` 没有注册表 wire 默认值，走 provider 默认的 `openai-chat`：Responses 入站要翻译成 Chat Completions，翻译来源正是已被剥离的 `parsed.context.messages`。又因为 `~/.codex/auth.json` 自 2026-08-07 起是 API key 模式，没有 ChatGPT 登录，vision sidecar 无法描述图片，于是图片被替换成：

```text
[image omitted: this model is text-only and the vision sidecar is unavailable (no ChatGPT login)]
```

模型只看到这行占位文字，只能改用本机 OCR 或像素采样。

## 问题是怎么暴露的

2026-12-30 用户贴图问“这图是什么”，助手因看不到图而给出错误回答；随后核查配置、备份、本机日志与会话数据库，得到本报告。

## 关键时间线（本机时间，UTC+8）

| 时间 | 事件 | 证据 |
| --- | --- | --- |
| 2026-08-03 15:11 | opencodex 2.10.0 安装；源码文件时间至今保持 8/3 15:11，未更新 | `D:\Develop\nvm\v20.19.5\node_modules\@bitkyc08\opencodex` 文件 mtime；`service.log` 启动日志 |
| 2026-08-07 11:40 | 旧模型目录 `~/.codex/opencodex-catalog.json` 里 DeepSeek 只有 `deepseek/deepseek-v4-flash` 与 `deepseek/deepseek-v4-pro` | 该文件 |
| 2026-08-07 12:16 | `~/.codex/auth.json` 为 API key 模式；usage 日志显示 openai provider 转发请求自 8/03 起全部 401，vision sidecar 始终不可用 | `auth.json`、`~/.opencodex/usage.jsonl` |
| 2026-12-03 09:44、12-14 16:16、12-17 09:41 | 带图轮全部请求 `deepseek/deepseek-v4-flash`（上游 resolvedModel 均为 `deepseek-flash`）；推理直接写出截图细节（“授权提示”弹窗、两张设计图对比等），无 OCR 工具调用 | `thread_history_1.sqlite`、`usage.jsonl` |
| 2026-12-14 08:50–08:53 | `deepseek/deepseek-flash` 首次出现请求，共 21 次，全是纯文本，没有带图，问题未暴露 | `usage.jsonl`、线程 01a27205 |
| 2026-12-19 04:15:17 | opencodex 服务崩溃循环（child exited with code -1073741205），04:16:49 恢复 | `~/.opencodex/service.log` 第 1129–1394 行 |
| 2026-12-19 04:16:49 | 启动时模型发现成功，日志写明把 `deepseek-v4-flash` 从权威 live 目录删除，只补进 2 个 live 模型（`deepseek-flash`、`deepseek-v4-pro`） | `service.log` 第 1405–1406 行 |
| 2026-12-22 09:21:17 | Codex 全局状态里 `composer-recent-model-configurations-v1` 从 12-04 备份中的 `deepseek/deepseek-v4-flash` 变为 `deepseek/deepseek-flash` | `~/.codex/.codex-global-state.json` 及其 `.bak` |
| 2026-12-22 09:22:40 | 第一条 `deepseek/deepseek-flash` 请求 | `usage.jsonl` |
| 2026-12-22 09:27、10:54、11:24 | 旧 slug 线程仍可直接读图：推理写出“云同步 / 跨设备笔记库”、红色“异常”角标、“blob upload failed: HTTP 502 Bad Gateway”等 | 线程 01a29b53、01a29ba3 |
| 2026-12-22 14:30:35 | 新 slug 第一条带图轮（线程 01a29c5d）。模型随即执行 `Get-Item png; Get-Command tesseract; python --version` 找 OCR 工具，未描述截图 | `thread_history_1.sqlite` |
| 2026-12-22 15:25:32 | 新 slug 线程 01a29ca3 实际运行 OCR 与红色像素采样（`shot4_ocr.png`） | 同上 |
| 2026-12-22 15:52:02 | 同一时刻旧 slug 线程 01a28730 的推理直接引用截图两个红框的文字“单位：亿 Tokens”“合计 15.00 亿 Tokens”，用户消息里没有这些字样 | 同上、`usage.jsonl` |
| 2026-12-22 17:12:09 | 新 slug 线程 01a29cd7 明确说：“当前会话无法直接把图片送入视觉模型，我先用本机 OCR 提取三张图里的文字并核对结构” | 同上 |
| 2026-12-24 16:03 | 会话推理中首次直接出现 `image omitted` / `vision sidecar unavailable` | 线程 01a2a713 |
| 2026-12-29 16:31:38 起 | 现存最早的 `config.json` 备份已含 `noVisionModels: ["deepseek-v4-pro","deepseek-flash","deepseek-v4-flash"]` | `~/.opencodex/config.json.bak-*` |
| 2026-12-30 17:13–17:24 | 本次修复：从配置的 `noVisionModels` 移除 `deepseek-flash`，补 `modelInputModalities`，重启代理 | `config.json`、`service.log`、`work/verify-vision.log` |

## 根因链条

1. **模型名没有变，变的是 Codex 侧 slug。** 修复前 usage 里旧请求的 `requestedModel` 是 `deepseek/deepseek-v4-flash`、`model` 是 `deepseek-v4-flash`、`resolvedModel` 是 `deepseek-flash`；12-22 之后新请求的 `requestedModel` 是 `deepseek/deepseek-flash`、`model` 是 `deepseek-flash`、`resolvedModel` 仍是 `deepseek-flash`。上游实际都是同一个 `deepseek-flash`。
2. **12-19 重启重建了模型目录。** 12-19 04:15 崩溃前，服务自 12-15 11:10 起一直运行；12-19 重启时 DeepSeek 模型发现把 `deepseek-v4-flash` 从 live 目录删掉、只留下 live 列表里的 `deepseek-flash` 与 `deepseek-v4-pro`。12-22 09:21 模型选择器切到 `deepseek/deepseek-flash`，新线程开始使用新 slug；旧线程继续沿用旧 slug，所以当天上午出现两种 slug 并存。
3. **旧 slug 走透传，剥离空转。** `src/providers/registry.ts` 中 DeepSeek 注册项的 `modelWireDefaults` 只给 `deepseek-v4-flash` 配了 `{ wire: "openai-responses", inbound: ["responses"] }`。`src/server/adapter-resolve.ts` 的 `resolveWireProtocolOverride()` 会把 Responses 入站的旧 slug 切到 `openai-responses` 透传适配器。`src/adapters/openai-responses.ts` 的适配器从 `parsed._rawBody` 重建请求，而 `src/vision/index.ts` 的 `stripImagesInPlace()` 只遍历并替换 `parsed.context.messages` 里的 `type: "image"`，`_rawBody` 原样保留。所以虽然 `noVisionModels` 里也有 `deepseek-v4-flash`，剥离对实际发出的请求体不生效，图片直达上游。
4. **新 slug 走翻译路径，剥离真正生效。** `deepseek-flash` 没有 `modelWireDefaults`，沿用 provider 的 `openai-chat` adapter；Responses 入站必须翻译为 Chat Completions，读取的是已经被改写的 `parsed.context.messages`，于是只剩占位文字。
5. **把新 slug 判成 text-only 的，是用户配置里的自定义条目。** 有效 `noVisionModels` 由 `src/router.ts` 的 `routedProviderConfig()` 将注册表默认值与 `providers.deepseek.noVisionModels` 取并集。注册表 DeepSeek 默认值是 `["deepseek-chat","deepseek-reasoner","deepseek-v4-pro","deepseek-v4-flash"]`，**不含 `deepseek-flash`**；包含 `deepseek-flash` 的是 `~/.opencodex/config.json`，三个 12-29 备份均如此，opencodex 安装包里也没有任何包含 `deepseek-flash` 的预设，说明是自定义写入。
6. **sidecar 不存在兜底。** `planVisionSidecar()` 要求有可用的 OpenAI forward（ChatGPT 登录）凭据；本机 `auth.json` 是 API key 模式，openai provider 自 8/03 起全部 401，所以 `planVisionSidecar` 返回空，直接落入 `else if (modelInList(...)) stripImagesInPlace(...)` 分支（`src/server/responses/core.ts` 第 1455–1495 行）。

## 验证实验（2026-12-30，修复后同一代理 PID 39252）

| 请求 | 内存中的 `noVisionModels` | 结果 |
| --- | --- | --- |
| `POST /v1/chat/completions`，`deepseek/deepseek-flash`，图写“42” | `["deepseek-v4-pro","deepseek-v4-flash"]` | HTTP 200，回答 `42` |
| `POST /v1/responses`，`deepseek/deepseek-v4-flash`，图写“42” | 同上（仍包含 `deepseek-v4-flash`） | HTTP 200，推理写出 `The image shows the number "42"`，证明透传绕过剥离 |
| `POST /v1/responses`，`deepseek/deepseek-v4-pro`，同图 | 同上 | HTTP 200，推理含 `[image omitted: this model is text-only and the vision sidecar is unavailable (no ChatGPT login)]` |
| `POST /v1/chat/completions`，`deepseek/deepseek-v4-flash`，同图 | 同上 | HTTP 200，回答 `Unable to determine—image not available.` |

## 设置写入时间与证据边界

- **能证明的：** 直接设置项是 `~/.opencodex/config.json` 的 `providers.deepseek.noVisionModels` 包含 `"deepseek-flash"`；它最晚在 2026-12-22 14:30 新 slug 第一条带图轮之前已生效（否则新 slug 走 chat adapter 会直接把图发给上游，不应出现 OCR 行为）。现存最早备份（12-29 16:31:38）已含该项。
- **不能证明的：** 该字段具体是哪一天写进 `config.json` 的。12-29 之前没有配置备份；`~/.opencodex/config-mutation.sqlite` 的 `sqlite_master` 为空；`~/.codex/logs_2.sqlite` 最早只到 12-29；opencodex 安装包与 cc-switch 数据目录（最后修改 8/15）均无相关记录。`deepseek-flash` 这个模型名在 12-14 早上已进入配置/目录，因此写入时间可能早至 12-14 前后；但无论何时写入，它只在 12-22 09:21–09:22 模型选择器切到 `deepseek/deepseek-flash` 后才开始造成影响。
- **版本排除：** 12-22 两个 slug 的线程（01a29b53 用旧 slug、01a29c5d 用新 slug）的 `cli_version` 同为 `0.179.0-alpha.5.1`，所以不是 CLI 版本差异；opencodex 文件时间自 8/03 未变，也不是其版本差异。

## 已做的修复

- 备份原配置到 `~/.opencodex/config.json.bak-vision-20261230-171305`。
- `providers.deepseek.noVisionModels` 改为 `["deepseek-v4-pro","deepseek-v4-flash"]`（移除 `deepseek-flash`）。
- 新增 `providers.deepseek.modelInputModalities = {"deepseek-flash":["text","image"]}`，保证模型目录继续向外声明图片输入。
- 重启 opencodex 代理（12-30 17:23:52 起，PID 39252，`/healthz` 正常）；`~/.codex/cc-switch-model-catalog.json` 中 `deepseek/deepseek-flash` 的 `input_modalities` 为 `["text","image"]`；经代理发图返回 42。

## 遗留与建议

- `deepseek-v4-flash` 与 `deepseek-v4-pro` 仍在注册表默认的 `noVisionModels` 中。前者只有走 Responses 透传时才“碰巧”能看图，走 Chat Completions 会被剥离；后者目前带图会被剥离（本次实测确认）。如果要让它们直接识图，需要单独处理注册表默认值或 wire 配置并重新验证，不能只改 `config.json`。
- opencodex 对 Responses 透传路径的图片剥离（改 `parsed.context.messages` 但上游从 `_rawBody` 重建）是一个上游 bug，值得向 opencodex 反馈；否则任何被标为 `noVisionModels` 且命中 `modelWireDefaults` 的模型都会绕过保护。
- 若未来恢复 ChatGPT 登录作为 vision sidecar，命中 `noVisionModels` 的模型会改走“先描述图片再替换”的路径，而不是直接剥离。

## 口径与数据来源

- 时间均为本机时间（UTC+8）。会话记录截面：`~/.codex/thread_history_1.sqlite`（`thread_items` 表）、`~/.codex/state_5.sqlite`（`threads` 表）；请求记录：`~/.opencodex/usage.jsonl`（`provider=deepseek`）；服务日志：`~/.opencodex/service.log`；配置与备份：`~/.opencodex/config.json`、`config.json.bak-*`；模型目录：`~/.codex/cc-switch-model-catalog.json`、`~/.codex/opencodex-catalog.json`；全局状态：`~/.codex/.codex-global-state.json` 及 `.bak`；源码：`D:\Develop\nvm\v20.19.5\node_modules\@bitkyc08\opencodex\src\`（2.10.0）。
- 本报告只基于本机文件、数据库与 2026-12-30 的经代理测试请求，未修改模型、未重新安装任何工具。
