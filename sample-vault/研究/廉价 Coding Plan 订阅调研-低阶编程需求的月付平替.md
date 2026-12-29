---
id: b7256a68-9cc5-4580-883f-624b02e8868f
标题: 廉价 Coding Plan 订阅调研：低阶编程需求的月付平替
类型: 调研笔记
关联笔记: vibefather-concept-02-03
创建日期: 2026-12-29
领域: 商业
tags:
  - 领域/商业
  - 主题/Coding Plan
  - 主题/AI 订阅
  - 主题/编码代理
---

# 廉价 Coding Plan 订阅调研：低阶编程需求的月付平替

> 关联笔记：[[Token 与缓存]] ｜ 调研日期：2026-12-29

> 核实日期：2026-12-29。范围：面向低阶、日常编码需求的个人月付 Coding Plan，对标 Cursor Auto 式的“省心、低门槛、大额度”体验，不追求旗舰模型性能。以下价格与额度来自各厂商公开官网/文档页面（未登录、未购买、未实测吞吐）；除特别标注外均为美元，人民币按约 7.2 汇率粗算。相关笔记：[[订阅制第三方 DeepSeek 模型服务调研]]。

## 一句话结论

截至 2026-12-29，市面上已经没有真正“无限用”的 Cursor Auto 等价物：$5–$10/月档位的 Coding Plan 全部带有 5 小时、每周或每月窗口，或按模型单独限额。最省心的组合是“免费档兜底 + $4.9–$10/月套餐承担低阶编码主力 + DeepSeek 官方 API 只留给难题和高风险任务”，并且先月付、不年付。

## 方案对比总表

| 方案 | 月费 | 额度与限制 | 最适合 | 主要注意 |
|---|---|---|---|---|
| **OpenCode Go** | $10；Go Plus $40；Go Teams $20/成员 | 34 个模型共享额度池，含 DeepSeek V4.1 Flash 1214、DeepSeek V4 Pro、GLM-5.3/5.4、Kimi K3.x、Qwen、MiniMax 等；5 小时最多用月额度 20%，每周最多 50%（周一 00:00 UTC 重置），每月重置 | 综合最稳的日常主力 | 额度用尽可切免费模型或按量续；国际平台，先月付试用 |
| **CommandCode GOAT** | $10/月 + 手续费 | 最高 $100 额度（10 倍），50+ 模型，官方估约 25.6 万次请求/月；5 小时 $20、每周 $50、每月 $100；按模型分限额，DeepSeek V4.1 Flash 1214 可用满 $100，Kimi K3.1 Pro $60，Claude Sonnet 仅 $10 | 想要最高额度杠杆，且需要 API 在多种工具里用 | 较新的独立平台；先月付；$1 Go 档有广告且 API 仅走 MOAT |
| **OpenDesign Go** | 首月 $8（八折），之后 $10/月；年付折合 $7/月 | 宣称最高 $220/月，但按模型单独限额：DeepSeek V4.1 Flash Eco $220、Flash 1214 $140、Kimi K3.2 Flash Eco $140、GLM-5.3 Flash $60、MiniMax M4 $60、Claude Haiku $15；7 天窗口，Go 档 10 个共享并发 | 低阶任务量大、看重理论额度 | 不要只看宣传的“$220”；必看模型额度表；平台较新 |
| **OpenKodo Lite** | $4.9/月（年付折合 $4.08/月）；Pro $19.9/月 | Lite 含 $40/月用量，覆盖 DeepSeek/GLM/Hunyuan/Kimi 开源模型；5 小时最多 10%、7 天最多 25%，至少 21 天才能用完；Pro 含 $200/月用量，并增加 MiniMax M4、Claude Haiku 等 | 预算最紧，且需要支付宝/微信付款 | 第三方聚合服务，信任度与稳定性弱于官方；先月付；注意与 OpenCode Go 混名 |
| **GitHub Copilot Pro** | $10/月 | 代码补全与下一处编辑建议不限量；代理模式、CLI、云端任务、代码评审等每月共享 $15 AI credits | 低阶工作主要是在 IDE 里补全代码 | “无限”只指补全和下一处编辑，不含 Agent 用量；官方产品 |
| **Google Antigravity 免费档** | $0 | 每周刷新的基础 Agent 额度，可用 Gemini Helium/Hydrogen，含应用/CLI/IDE 扩展 | 零成本缓冲 | Google AI Pro $19.99/月可提升 5 小时刷新额度并解锁 Claude 模型 |

## 分项核实

### OpenCode Go

- **价格**：Go $10/月；Go Plus $40/月；Go Teams $20/成员/月。支持 3/6/12 个月预付，折扣最高约 10%；首次试用仍建议月付。
- **额度机制**：34 个模型共用一个额度池，切换模型共享同一份额度。5 小时窗口最多消耗月额度的 20%，每周最多 50%（每周一 00:00 UTC 重置），月额度用完后重置。单模型月限额表示“只用该模型时”的上限。
- **模型池**：包含 DeepSeek V4.1 Flash 1214、DeepSeek V4 Pro、GLM-5.3/5.4、Kimi K3.x、Qwen、MiniMax 等；具体模型、倍率与上限以官网实时表为准。
- **工具适配**：官方验证可配合 OpenCode、Claude Code、Codex、ZCode、Hermes、Pi、Kilo CLI、MiMo Code 等使用。
- **额度用尽后**：可继续使用免费模型，或选择开启余额按量付费；不想超支就不要默认开启按量回退。
- **隐私/区域**：默认屏蔽用于训练的端点；部分模型提供中国/全球区域选项，按需在设置里检查。
- **适合**：想要官方支持稳定、模型全、可直接接入现有编码代理的用户，是 $10 档的综合首选。
- **来源**：<https://opencode.ai/console/go>、<https://opencode.ai/docs/console/go>。

### CommandCode GOAT

- **价格**：GOAT $10/月，另加 processing fee（手续费）。低价档 Go 为 $1/月，给约 $10 额度（约 2.6 万次请求），但页面带广告且 API 只能走 MOAT。
- **额度机制**：最高 $100 credits（10 倍），50+ 模型，官方估算约 256K 次请求/月。5 小时 $20、每周 $50、每月 $100（12-28 复核口径为从首次使用起算的滚动窗口）；额外购买的额度可结转。
- **按模型限额**：DeepSeek V4.1 Flash 1214 为 $100、GLM-5.3 Flash 为 $100、Kimi K3.1 Pro 为 $60、Claude Sonnet 为 $10。旗舰闭源模型只能占很小一部分，主力应放在便宜开源模型上。
- **工具适配**：GOAT 及以上包含 Command Code 的 CLI/桌面端，并提供 “use anywhere” 的 API 接入；Go 档 API 仅通过 MOAT。
- **支付与风险**：支持银行卡支付；属于较新的独立平台，额度比例很有吸引力，但建议先按月试用，并核对结账页的手续费总额。
- **社区提示（来自昨日 B 站/评论调研，非今日官网复核）**：有用户反馈 DeepSeek 标准档偏慢、冷启动首 Token 等待长、输出上限有限；先小额实测自己的任务类型。
- **来源**：<https://commandcode.ai/pricing>、<https://commandcode.ai/docs/plans/goat>。

### OpenDesign Go

- **价格**：Go 首月 $8（八折），之后 $10/月；年付 $84/年（折合 $7/月）。更高档：Go Plus 首月 $16（之后 $20）、Pro 首月 $80（之后 $100）、Max $200。
- **额度口径**：宣传 “Coding Plan 最高 $220/月”是总上限，实际按模型分限额：DeepSeek V4.1 Flash Eco $220/月、DeepSeek V4.1 Flash 1214 $140/月、Kimi K3.2 Flash Eco $140/月、GLM-5.3 Flash $60/月、MiniMax M4 $60/月、Claude Haiku $15/月。
- **限制**：额度每 7 天重置；Go 档 10 个共享并发任务，工作区成员数不限。
- **工具适配**：API 可用于 Codex、Claude Code、DSH、OpenCode、Hermes。产品本体是开源创意/设计套件加编码额度，属于较新的平台。
- **社区提示（来自昨日 B 站/评论调研，非今日官网复核）**：评论反馈不稳定、超时、限流、用量不够透明、自动化易触发 429，且退款流程体验一般；只适合作为月付试验或备用线路。
- **适合**：想用较低月费拿最大名义额度、且接受一定不稳定性的用户；下单前逐一核对模型额度表与结账页。
- **来源**：<https://open-design.ai/pricing/>。

### OpenKodo Lite / Pro

- **价格与额度**：Lite $4.9/月（年付折合 $4.08/月），含 $40/月用量；Pro $19.9/月（年付折合 $16.58/月），含 $200/月用量。
- **模型**：Lite 覆盖 DeepSeek、GLM、Hunyuan、Kimi 等开源模型。官方示例：DeepSeek V4.1 Flash $40 约 1.9 万次请求/月、GLM-5.3 Flash 约 8,900 次、GLM-5.3 $35、Kimi K3.2 Flash $20、DeepSeek V4 Pro $5。Pro 增加 MiniMax M4、Claude Haiku、GPT/Claude 旗舰及 DeepSeek V4.1 Flash Eco 等。
- **限制**：每 5 小时最多用月额度 10%，每 7 天最多 25%，因此至少需要 21 天才能把月额度用完；未用完的用量不结转。
- **工具适配**：一个 API Key 可接 Claude Code、Codex、Cursor、OpenCode、DSH、Cline、Aider；官方承诺不用于训练，按厂商目录价计费。
- **支付**：支持 VISA、Apple Pay、Google Pay、支付宝、微信、UPI、Pix、USDT 等，是目前列表里对中国用户付款最友好的一家。
- **风险提示**：本质是第三方订阅制 API 聚合/中转，信任度与长期稳定性弱于厂商官方平台；建议只月付。名称极易与 OpenCode Go 混淆。另据昨日社区调研，OpenKodo 曾在 2026-12-24 因上游容量紧张把个人套餐并发从 5/15/30 降至 3/6/12，首 Token 中位延迟一度升至约 10 秒；该动态未在今日官网复核。
- **来源**：<https://openkodo.ai/pricing>。

### GitHub Copilot

- **Free**：$0，每月 2,000 次代码补全，有限的聊天/Agent 额度，可用 Haiku、GPT mini 等轻量模型，无需绑卡。
- **Pro**：$10/人/月，代码补全与下一处编辑建议不限量；每月 $15 AI credits，用于 Agent 模式、CLI、云端任务、代码评审等；可预览部分第三方 Agent。
- **Pro+ / Max**：Pro+ $39/月（$70 credits）；Max $100/月（$200 credits）。
- **适合**：如果你大部分低阶需求其实是在 VS Code/JetBrains 里做补全和下一处编辑，Copilot Pro 是唯一在“补全”上真正不限量的主流官方方案；但不要把 Agent 模式和补全混为一谈，前者仍按 credits 计费。
- **来源**：<https://github.com/features/copilot/plans>。

### Google Antigravity

- **Free**：$0，每周刷新的基础 Agent 额度，可用 Gemini Helium/Hydrogen，支持应用、CLI 与 IDE 扩展。
- **Google AI Pro**：$19.99/月，提供更高的 5 小时刷新额度与每周限制，并可用 Claude Sonnet/Opus 思考模型等。
- **适合**：作为零成本缓冲层，先消耗免费额度，再决定是否付费；免费档本身就能覆盖一部分低阶练习和试错。
- **来源**：<https://antigravity.google/pricing/>。

## 国内 Coding Plan（仅作类别提示）

国内常见的智谱 GLM、Kimi Code、MiniMax M Plan、火山方舟 Coding Plan、腾讯云 Token Plan 等，本轮未逐家重新核对官网价格与活动，因此不在此列具体数字。可参考昨日报告 [[订阅制第三方 DeepSeek 模型服务调研]] 中已核对的火山方舟、阿里云百炼、腾讯云等条目，以及 B 站视频《2026国内大模型Coding Plan与Token Plan全景调研》（BV1EsUpzNEtu，2026-12-20，覆盖约 15 个套餐）。

普遍规律：国内套餐多限定在受支持的 AI 工具中交互使用，禁止通用 API、脚本或应用后端；5 小时/周/月窗口与“次/积分/Credits”换算差异很大，缓存是否计费也需逐家核对。社区反复提醒“别年付，渠道和额度规则变化很快”。

## 推荐组合与行动清单

1. **综合首选：OpenCode Go $10/月（约 72 元）**。官方支持稳定、模型池大，可直接接入 Codex/Claude Code/OpenCode；低阶任务优先用 DeepSeek Flash、GLM Flash、Kimi Flash 等便宜模型，保留额度给难题。
2. **极限压成本且需支付宝/微信：OpenKodo Lite $4.9/月（约 35 元）**。$40 月额度跑开源模型足够日常低阶任务；按第三方聚合服务对待，先月付，观察首 Token 延迟与稳定性。
3. **追求最大额度杠杆：CommandCode GOAT $10 + 手续费，或 OpenDesign Go 首月 $8/之后 $10**。两者账面额度都远高于 $10 档平均水平，但一个新平台、一个稳定性口碑待观察，且都按模型单独限额外加时间窗口；建议月付跑一周真实任务再决定。
4. **IDE 补全为主：GitHub Copilot Pro $10/月**。补全和下一处编辑不限量，适合把低阶补全和 Agent 任务切开；同时用 Copilot Free（$0，2,000 次补全/月）和 Antigravity 免费档做零成本缓冲。
5. **DeepSeek 官方 API 保留给难题、高风险重构和必须直连的场景**。在官方后台设置余额告警与月度硬性消费上限；在代理/路由器里把低阶任务固定路由到便宜套餐或轻量模型，避免默认走 DeepSeek 主模型。
6. **先月付、不年付**。价格、额度倍率和模型池变化很快；任何促销折扣都应先用一个完整账期实测实际消耗与速度，再考虑长周期。

## 成本视角

按当前每天 100+ 元、月约 3,000+ 元的 DeepSeek 消耗计算，即使 $20–$40/月的套餐也只有现支出的很小一部分；$10 档约 72 元/月，$4.9 档约 35 元/月。关键不是找“绝对无限”，而是把 80% 的低阶补全、样板代码、小修小改、日志分析迁到固定月费额度内，DeepSeek 余额只服务真正需要强模型的部分。

## 核实口径与未核对边界

- 以上官网页面均于 2026-12-29 通过公开页面访问，未登录账户、未实际购买、未做吞吐或并发实测；模型名称与额度以官网即时展示为准。
- 除特别说明外，价格为美元个人月付价，未计税费、汇率波动、支付手续费（CommandCode 另收 processing fee）及区域差价。
- “无限”仅 GitHub Copilot Pro 的代码补全与下一处编辑建议属于不限量；Agent、CLI、云端任务仍消耗 $15/月 credits。
- 社区风控提示（CommandCode、OpenDesign、OpenKodo 的速度/限流/退款反馈与 OpenKodo 降并发动态）来自昨日 B 站视频及评论聚合，非今日官网页面核实，仅作为试用前风险参考。
- 国内 Coding Plan 本轮未逐家重核官网；涉及国内套餐的具体价格与活动，以厂商官网、控制台和结账页为准。
- OpenCode Go、CommandCode、OpenDesign、OpenKodo 等均为第三方平台，隐私条款、是否用于训练、数据留存与区域设置可能调整，敏感代码使用前应在各平台隐私/设置页复核。
