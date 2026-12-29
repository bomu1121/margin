---
id: e4048241-57fb-476f-b07a-542183a349be
标题: 订阅制第三方 DeepSeek 模型服务调研
类型: 调研笔记
关联笔记: vibefather-concept-02-03
创建日期: 2026-12-28
领域: 商业
tags:
  - 领域/商业
  - 主题/DeepSeek
  - 主题/AI 订阅
  - 主题/编码代理
---

# 订阅制第三方 DeepSeek 模型服务调研

> 关联笔记：[[Token 与缓存]] ｜ 调研日期：2026-12-28

> 核实日期：2026-12-28（首版 + 当晚二轮复核官网；并下载转写 19 条 B 站视频音频补充实测与风评，转写稿本地留存、未上传）。价格默认美元；人民币方案单独标注。这里只比较“月付/订阅制”第三方服务，纯按量的官方 API 作为基准。

## 一句话结论

**DeepSeek 官方没有 API 包月套餐。** 给 Claude Code、Codex、OpenCode 等编码代理使用时，海外优先看 **Vercel Token Pass、OpenCode Go、Command Code GOAT**；要本地工具加 ZDR，看 **Fireworks Nexus**；想兼顾 Flash 和 V4 Pro，看 **Ollama Cloud Pro**；国内则看 **火山方舟 Coding Plan、腾讯云 Token Plan、阿里云百炼 Token Plan**。社区实测补充：Vercel 的 DeepSeek 实际额度只有宣传上限的一半；OpenCode Go 与 Command Code 便宜，但 DeepSeek 的速度和长上下文表现被集中吐槽；阿里百炼 12 月缓存降价后高缓存性价比提升；腾讯通用线更接近 API 原价预付费。

官方当前模型是 `deepseek-flash`（V4.1-Flash-1214）和 `deepseek-v4-pro`（V4-Pro-0813）。按百万 Token，Flash 官方闲时输入 $0.15、输出 $0.60，Pro 闲时输入 $0.66、输出 $1.98；峰时翻倍，缓存命中更低。Claude Code 可用 DeepSeek 原生 Anthropic 兼容端点直连，不必经第三方中转。

官方另有两点时效信息：Search & Fetch API 每 1,000 次成功请求 $0.75；自 2026-11-18 12:00（北京时间）起，由模型调用触发的服务端搜索/网页抓取工具不再单独收费，返回内容计入上下文按 Token 计费。官方文档也列出了 Claude Code、Codex、OpenCode 等 Agent 集成方式。

## 时效性复核（2026-12-28 二轮）

本轮在 2026-12-28 晚间逐家重抓官网公开页面（未登录、未购买、未实测吞吐）。以下是相对初版的变化、需要纠正的口径，以及沿用但未重核的旧结论：

- **Command Code 变化最大。** 初版“GOAT $10、MOAT $5 年付”已过期：现为 Go $1 + processing fee（约 $10 Flash 额度，页面带广告）、GOAT $10 + processing fee、Pro $20、Max 10× $100、Max 20× $200；MOAT 现为 **$10/月或 $60/年**，是最高 70% off 的按量批发（Flash 60% off），不是包量。GOAT 的 5 小时 $20 / 周 $50 / 月 $100 是**滚动窗口**，从首次使用起算。
- **Vercel 的“最高 $100/$200”是总宣传上限。** 按官方模型表，DeepSeek V4.1 Flash（1017/1214）在 Pass 是 **$50 闲时等价、Plus $100**（若按峰时价折算则显示为 $100/$200）；不要直接用 $100/$200 估 DeepSeek 可用量。
- **Synthetic 额度口径换了。** 新增 Bigger $300 档；当前模型页标称 DeepSeek V4.1 Flash-1214 每月约 **2.70B tokens**（API 等值 $251），初版 811M 是基于 90% 缓存命中假设的旧推算，不再作为当前官方口径；另新增 Fast mode 与 Infinite mode beta。
- **RouterPlus 已改版。** 今日首页为 Free 按量 + Unlimited $25/月 + Ultra $100/月，不再是初版描述的“$5 档暂停、改候补名单”。
- **NanoGPT 仍是 $12/月、每周 6000 万输入 Token**，但 20 个模型按 2 倍速率扣输入额度，包括 DeepSeek Latest 与 DeepSeek V4 Pro 各版本（含 0813）；DeepSeek V4 Pro 实际相当于每周 3000 万输入 Token。
- **OpenCode Go 增加 Go Teams $20/成员/月**，Go/Plus 支持 3/6/12 个月预付（约省 5%/7.5%/10%）；DeepSeek 模型表还单列了 Flash 1214 Fast（Go $20 / Plus $80）。
- **国内三家的共同点没变：只许在受支持 AI 工具里交互使用，禁通用 API/脚本/批量。** 变化在档位与活动：阿里云百炼新用户半价只到 2027-01-01 00:00（UTC+8）；腾讯云拆成通用 Token Plan 与 Hy Token Plan 两条线，DeepSeek 只在通用线；火山方舟 Coding Plan 首两月 ¥9.9/¥49.9 已结束，Agent Plan 的 Small/Medium 首两月活动仍在（见下）。
- **Fireworks 的“不适用于云端/远程 Agent”本轮在官网首页未见**，已从结论改为待核实；`CMD_ZDR=1`、阿里旧 Coding Plan 不支持 DeepSeek、CodeBuddy ¥99 起这三条沿用初版标注，本轮未从官网页面直接重核。

**截止日期与短期易变项（截至 2026-12-28 晚）：**

- **2026-12-31**：OpenCode Go 的 DeepSeek ZDR 协议当前有效期截止日，之后是否续签、条款是否变化需看公告；Command Code 默认将请求内容最多保留 30 天后删除，需要 ZDR 要显式开启。
- **2027-01-01 00:00（UTC+8）**：阿里云百炼 Token Plan 新用户限时价（Lite $3、Essential $5）结束。
- **2027-01-31 23:59:59**：火山方舟 DeepSeek V4.1 Flash 1214 与 V4.1 Flash 的 3 折抵扣结束，之后长期 5 折；V4 Pro 早鸟价早在 2026-07-14 结束。
- **2026-12-30**：腾讯云 Hy3 下线（Hy 系列本身不含 DeepSeek，但说明模型库会轮换；通用线的原厂直供 DeepSeek 也没有 TokenHub SLA）。
- **2027-01-04 15:59（视频转写口径，时区以官网为准）**：Vercel 限时假日 Bundle，符合条件团队首月 $10 得 Pro + Token Pass（含 $20 Pro 平台额度、模型用量和首年免费域名），第二个月起 $25；本条未在本轮官网复核中直接确认。
- **2027-03-31**：火山方舟 Agent Plan Small/Medium 首两月 ¥9.9/¥49.9 的活动期（第三个月恢复原价，视频口径）。
- **2026-12-31**：国家超算互联网 Token Plan 特惠价（27/106/278/821 元）与免费领取活动截止；之后恢复原价，社区测算可能比按量还贵。百度千帆夜间 2 折活动也标到 12/31（但两期视频口径冲突，见下）。
- 月度额度、featured 模型与倍率都是厂商可调口径，Vercel、腾讯云等已明示会变；促销结束前不要用年付锁死。

**2026-12-28 晚视频转写补充的变化与风险（社区实测/转述，非官方公告）：**

- **先分清名字相近的 OpenCode Go 与 OpenKodo。** `BV1hRSxzNESz` 的视频简介列明四家是 OpenCode、Command Code、OpenKodo、OpenDesign，ASR 多次把 OpenKodo 转成 OpenCode。12/23 一天两次 503、12/24 因 DeepSeek V4.1 Flash 1214 上游容量不够把个人套餐并发从 5/15/30 降到 3/6/12、状态页首 Token 中位数从 1.5 秒升到约 10 秒、灰度自部署并称约一半 1214 用户已切换且成本自扛不加价，这些都属于 **OpenKodo 的 Lite/Go/Pro**，不是 OpenCode Go；其文档和 FAQ 一度未同步新并发数。**OpenCode Go 自身**在 12/24 下午状态页（视频口径）DeepSeek Go 档约 2.34 秒首 Token、161 TPS，Fast 档约 1.03 秒、664 TPS；社区反馈首周约 140–150 TPS、后续约 100 TPS（另有 11 月 180–200 TPS 的旧体感），便宜、额度大、缓存命中高，但别指望跟官方 API 一样快。
- **Command Code 会话 ID 新规与速度吐槽。** 自 2026-12-24 07:59（北京时间，即 12/23 23:59 UTC）起，GOAT、Pro、Max 走 Provider API 不带会话 ID 直接返回 400 `SESSION_ID_REQUIRED`（不扣费）；优先认 `Command Code Session ID` 头，否则识别 Claude Code、Codex、OpenCode 等客户端自带会话头。Go 档本来就没有 API；MOAT 不强制但官方建议带，且 MOAT 新增了 $10/月按月付选项和 5 个仅 MOAT 可用的图片模型。社区持续抱怨 GOAT 的 DeepSeek 标准档只有 35–70 TPS、冷启动首 Token 等 31–127 秒（有人贴过 577 秒），热缓存命中九成以上时中位总延迟约 10 秒。
- **阿里百炼缓存计价是 12 月的关键变量。** 10–11 月社区实测称阿里百炼的 DeepSeek 缓存单价高于官方（Flash 约 5 倍、V4 Pro 0813 约 3 倍），高缓存反而不划算；12/8 复测视频称缓存降价已落地，白天跟官方同价、夜间按闲时计价（视频口径：22:00–次日 08:00 扣分 5 折），并把阿里 Lite 列为国内第一。该结论是个人测算，是否完全对齐官方以控制台扣分为准。
- **腾讯通用线更像 API 原价预付费。** 视频测算 1 元 = 20 积分；GLM 5.3、Kimi K3 基本贴近官方目录价，DeepSeek V4.1 Flash 按高峰价折算（约为官方闲时 API 的 2 倍）。此前闲时 3 折已于 2026-12-15 12:00 到期、恢复原价（12/8 视频提前预告，12/20 视频按原价复盘）。卖点是模型多、无 5 小时/周限额（官方文档只写月积分和动态速率限制）和企业稳定性，不是便宜。
- **火山方舟两套订阅的计费细节。** Coding Plan 的“次”是按模型系数折算的扣次单位，不是请求数；社区实测缓存命中的 Token 也全额计次，高缓存长对话不省额度，低缓存短问答白天反而便宜。Agent Plan 按 AFP 扣，缓存同样按普通输入扣，开了“超额后付费”会在额度用完后自动转按量，不想多花钱要确认关闭。Agent Plan Small/Medium 首两月 ¥9.9/¥49.9 的活动持续到 2027-03-31。
- **百度千帆夜间 2 折两期视频口径冲突。** 12/8 视频称 12/4 起 Flash 已被移出闲时 2 折；12/20 全景视频仍称 DeepSeek V4.1 Flash、V4 Pro 0813、GLM 5.3 在 12/31 前每天 22:00–次日 08:00 打 2 折。两说无法同时成立，下单前必须看千帆控制台当天规则。

## 海外重点

| 服务 | 月费 | DeepSeek 额度与型号 | 关键限制 |
|---|---|---|---|
| **Vercel Token Pass** | $5/团队；Plus $20/团队 | 仅 Flash 家族（1017/1214）。DeepSeek V4.1 Flash：Pass $50、Plus $100（闲时价口径；按峰时价折算才等于宣传的“最高 $100/$200”）；全天按官方闲时价，无峰时加价 | Pass 有 5 小时窗口，每次最多共享月额度的 20%（视频称固定窗口、从首个请求起算），全用 DeepSeek 时约 $10；Plus 无 5 小时窗口。ZDR、不训练；额度不结转。Hobby/Pro 可买，Enterprise 不可买。普通 API key 触顶回落到 AI Gateway credits；Token Pass 专用 key（Restrict to Token Pass Only）5 小时到顶返 429、月额度用尽返 403，非精选模型或 Fast 直接 403。支付只支持信用卡/借记卡，不支持支付宝、微信、PayPal；官方卡组织含银联，但部分预付卡/虚拟卡被拒 |
| **OpenCode Go** | $10；Go Plus $40；Go Teams $20/成员/月 | Flash 1214：Go $100 / Plus $200；V4 Pro：Go $15 / Plus $60；Flash 1214 Fast：Go $20 / Plus $80 | 5 小时 20%、每周 50%（周一 00:00 UTC 重置）、月 100%，所有模型共享，单模型月限额是“只用该模型”时的上限。Go/Plus 3/6/12 个月预付约省 5%/7.5%/10%。只接受编码代理流量，需带 session 标识（Claude Code、Codex 等原生 session 可识别）；支持支付宝/微信（视频口径）。**注意别与名字相近的 OpenKodo（$4.99/$9.9/$19.9，Lite/Go/Pro）混名：12/24 把并发由 5/15/30 降至 3/6/12、首 Token 升到约 10 秒、灰度自部署的是 OpenKodo，不是 OpenCode Go；OpenCode Go 自身 12 月下旬被集中吐槽的是 DeepSeek 标准档速度波动。** DeepSeek ZDR 当前有效到 2026-12-31；用 DeepSeek 需在 Settings > Privacy > Regions 选 Global（默认 Europe & US） |
| **Command Code GOAT** | GOAT $10 + processing fee；Go $1 + processing fee；Pro $20；Max 10× $100；Max 20× $200 | GOAT 月额度：Flash 1214 $100（官方估约 256K 次请求/月）、V4 Pro $20（约 9,880 次/月）、Flash Fast $45；另有 5 小时 $20 / 周 $50 / 月 $100 滚动窗口。Go 最高 $10 额度，视频称典型请求量由约 9K 上调到约 26K 次/月，API 仅走 MOAT、不含云主机。MOAT 按量：$10/月或 $60/年，Flash 60% off、最高 70% off，无用量窗口 | 模型分别限额；GOAT 及以上含 OpenAI/Anthropic 兼容 API（`api.commandcode.ai/inference/v1`），Go 档 API 只能走 MOAT。B 站 12/24 转述官方新规：北京时间 2026-12-24 07:59 起 GOAT/Pro/Max 走 Provider API 无会话 ID 会返 400 `SESSION_ID_REQUIRED`（不扣费），优先认 `Command Code Session ID` 头，其次识别客户端原生会话头。隐私默认保留请求内容最多 30 天；启用 ZDR 后上游不存储或请求失败、不静默降级。初版记录的 `CMD_ZDR=1` 本轮未在官网页面直接复核 |
| **Fireworks Nexus** | Pro $8；Max $24；Ultra $80 | 当前列 Flash 1214，未列 V4 Pro；含开放模型用量 $40 / $120 / $400（5 倍价值） | 兼容 Claude Code、Codex CLI、OpenCode、Pi、DeepSeek harness、Cursor、VS Code、GitHub Copilot、ChatGPT Desktop（macOS）等。全套餐 ZDR；开放模型不记录不训练（除非主动 opt in），闭源模型走自带 key。初版“不适用于云端/远程 Agent”本轮未在官网首页找到，待核实 |
| **Ollama Cloud Pro** | $20/月（年付 $200，折合 $16.67/月）；Max $100 | Pro 含 $60 额度/月，Max 含 $300；Flash 与 V4 Pro 都有，模型单价与官方峰/闲时同价 | 额度不结转；Pro 3 并发，Max 10 并发；原 session/周限制已取消。Ollama 峰时为工作日 12:00-18:00 UTC（周末全闲时），和 DeepSeek 官方北京时间 09:00-12:00、14:00-18:00 不同。隐私承诺不记录不训练、ZDR；托管主要在美国，可转 EU |
| **Synthetic** | Go $9；Standard $30；Big $90；Bigger $300 | 仅 Flash 1214；当前模型页标称 **2.70B tokens/月**（API 等值 $251）；订阅计费价 $0.06 输入 / $0.003 缓存 / $0.30 输出（约为按量价 1/10） | 周额度，每约 202 分钟恢复 2%；无 5 小时/月限，可一次用完周额度（无 burst 上限）。Standard/Big/Bigger 每 30 天含 1 次免费 reset（不累积），Go 无。Fast mode beta 占 2 倍限额、最多快 2 倍；Infinite mode beta 仅 Flash，后台 agents 很慢但不占 rate limit，两者含于 Big/Bigger。只有 Flash；隐私承诺好，但额度单价仍高于 Vercel/OpenCode |

补充：

- **OpenKodo（不是 OpenCode Go）**：视频称有五档中的 Lite $4.99 / Go $9.9 / Pro $19.9，本质是订阅制 API 中转，可接 Claude Code、Codex、Cursor；12/24 因 DeepSeek 1214 上游容量紧张，把个人 Lite/Go/Pro 并发由 5/15/30 暂降到 3/6/12，状态页首 Token 一度约 10 秒，并灰度自部署、称约一半 1214 用户已切换。以上为社区视频转述，未在本轮官网核实；ASR 与二手转写极易把它写成 OpenCode。
- **NanoGPT PRO（$12/月）**：官网当前为每周 6000 万输入 Token，缓存输入按全额计入，包含模型输出免费，另有 100 张图片/天。**20 个模型按双倍速率扣输入额度**，包括 DeepSeek Latest、DeepSeek V4 Pro（含 0813、Thinking 等版本），这些模型相当于每周 3000 万输入 Token；具体是否命中以官网模型搜索为准。适合聊天、轻度编码，不适合超重 Agent。（二轮重核）
- **Chutes 已不再卖订阅**，官网 Pricing 现在只提供预充余额按量计费（prepaid credits），未见月付套餐；旧评测里的 $3/$10/$20 套餐已经过期。（二轮重核）
- **RouterPlus**：今日首页是免费 Pay as you go、**Unlimited $25/月**（无限量模型 + 高级模型折扣）、**Ultra $100/月**（再加更高容量模型），订阅档有 fair-use 限制；初版“$5 换 $125”、$5/$10 档暂停候补的说法已与现状不符。它面向 Codex Desktop/CLI、Claude/Claude Code 等本地客户端，模式是代管上游账号、订阅和会话并做代理路由，可用模型要在客户端里看实时目录；隐私、账号条款和封禁风险高，不建议当主账号。（二轮重核）

## 国内重点

国内套餐基本都是多模型积分/次数订阅，且**只允许在受支持的 AI 工具中交互使用，禁止当通用 API、脚本或应用后端**。

| 服务 | 月费 | DeepSeek 覆盖 | 关键限制 |
|---|---:|---|---|
| **火山方舟 Coding Plan** | Lite ¥40；Pro ¥200（原价；首两月 ¥9.9/¥49.9 活动已于 2026-11-08 结束） | `deepseek-v4.1-flash`（已更新 1214）、`deepseek-v4.1-flash-1214`、Flash Economy、V4 Pro；`deepseek-v4-flash` 即将下线 | 官方 FAQ 口径：Lite 约 1,200 次/5 小时、9,000 次/周、18,000 次/月，Pro 为 5 倍（以 Doubao Seed 2.0 Lite、Claude Code 未开 Agent Team 估算，按模型抵扣系数消耗）。**社区实测：“次”是按模型系数折算的抵扣单位，不是请求数；缓存命中 Token 也全额计次，不享缓存折扣。** Flash 3 折抵扣到 2027-01-31，之后长期 5 折；V4 Pro 早鸟优惠已于 2026-07-14 结束。仅限受支持工具交互使用，禁止通用 API、自定义 app、自动化脚本，违规可封号。另有新的 Agent Plan，与 Coding Plan 是不同产品 |
| **阿里云百炼 Token Plan** | Lite $6（新用户限时 $3）；Essential $10（新用户 $5）；Standard $18；Pro $43。新客价截至 2027-01-01 00:00（UTC+8） | Flash 1214 / 1017 / flash、V4 Pro / 0813、V4 Flash 0731 | Credits 20,000 / 45,000 / 80,000 / 200,000，并发 1-2 / 2-3 / 3-4 / 6-8；2026-11-09 20:00 起额度上调、Pro 降价。官网写仅新加坡地域、全球部署、输入输出跨境；但 B 站 12/20 全景视频称个人版只支持华北 2（北京），存在口径冲突，以下单页/控制台为准；2026-09-22 起取消周限额。可加购用量包 $15 = 20,000 Credits/月，最多同时 5 个，月有效不退款；月额度不结转、不自动转按量；个人版暂不支持退订和降配。空闲时段五折（UTC+8 周一至周五 09:00-12:00、14:00-18:00 为峰时，其余及周末、调休与法定节假日为空闲）。社区 10–11 月实测缓存单价曾为官方 5 倍（1017）/3 倍（0813），12/8 复测称缓存降价已落地。**必须买 Token Plan；初版称旧 Coding Plan 不支持 DeepSeek，本轮未重核直接字样** |
| **腾讯云 Token Plan（通用线）** | 通用线：Lite ¥39；Standard ¥99；Pro ¥299；Max ¥599。另有 Hy Token Plan（¥28/¥78/¥238/¥468）只含混元、不含 DeepSeek | 通用线含 Flash 1214 / 1017、V4 Pro 0813 正式版，以及原厂直供的 Flash 1017、V4 Pro | 通用线 Credits 780 / 1,980 / 5,980 / 11,980（1 元 = 20 积分，即 1 积分 = ¥0.05）；不退款、不降配、可升配、额度不结转；到期无法续费则 API Key 失效。每主账号最多 1 个通用 + 1 个 Hy，两者共用 1 个 API Key。**社区逐项对账：无活动时套餐积分价基本等于 API 原价预付；DeepSeek V4.1 Flash 按高峰价折算，比官方闲时贵一倍。此前闲时 3 折已于 2026-12-15 12:00 到期（12/8 预告、12/20 复盘）。** 官方文档未写 5 小时/周窗口，只写月积分和动态速率限制。模型库动态更新：DeepSeek 原厂直供无 TokenHub SLA，Hy3 于 2026-12-30 下线，Kimi K2.7 Code 于 2027-01-07 下线。支持 OpenAI/Anthropic/Responses 协议但仅限 AI 工具；禁止通用 API、自动化脚本、非交互批量，违规暂停或封禁 |

另外，**Trae CN** 和 **CodeBuddy** 属于 IDE 捆绑积分，DeepSeek 只能在自家工具里用，不能给 Claude Code/Codex 当后端，只适合本来就用这些 IDE 的人。Trae CN 官网现价（二轮重核）：Free ¥0（500 积分/月）；Lite ¥49（首月优惠 ¥39，2,000 积分/月）；Pro ¥99（首月 ¥69，4,000 积分/月）；另有 Pro+ ¥239（首月 ¥219，12,000 积分/月）、Ultra ¥699（首月 ¥629，40,000 积分/月）；页面列 DeepSeek-V4.1 模型闲时 5 折。CodeBuddy 定价页为动态渲染，本轮未取得可读价格，“标准 ¥99 起”沿用初版、待重核。

## 怎么选

1. **先看官方 API 月账单。** Flash 每月官方标价用量低于约 $50，继续用官方 API 最省事；$50 至 $100 可先用 Vercel Token Pass；超过 $100 再叠加 OpenCode Go 或 Command Code GOAT。注意 Vercel 的 $5/$20 对应 DeepSeek V4.1 Flash 是 $50/$100 闲时等价，不是宣传页上的最高 $100/$200。
2. **Flash 主力、重隐私、少折腾：** Vercel Token Pass；频繁在 5 小时内突发调用就升 Plus $20 去掉 5 小时限制。社区实测提到缓存命中与留存有波动，重缓存场景要自己核对账单。
3. **想要一个套餐覆盖 Flash 和 V4 Pro：** OpenCode Go（V4 Pro $15）或 Command Code GOAT（V4 Pro $20）。但 12 月下旬社区集中反馈两家的标准档 DeepSeek 首 Token 慢、速度波动；长任务、对延迟敏感或经常超 100K 上下文时，先小月付自测，必要时选官方 API、Ollama Cloud Pro 或 Fast 档。V4 Pro 用量大时不要用低档套餐硬跑 Pro。OpenCode Go 的 DeepSeek ZDR 协议 2026-12-31 到期，敏感项目先看续签结果，或选 Ollama/Fireworks 与官方 API。
4. **国内只做编码：** 火山方舟 Coding Plan Lite 最适合先试；想同时用更多国产模型看腾讯云 Token Plan 通用线（Hy 线不含 DeepSeek）；接受美元、跨境和不可退订再看阿里云 Token Plan。三家的优惠多在 2027 年 1 月前后到期，别按活动价做长期预算。

## 避坑

- 订阅额度普遍有 **5 小时、周、月**三层限制；“$100 额度”可能是 5 小时 $20、周 $50、月 $100（Command Code GOAT 还是滚动窗口），也可能只是某个模型的单独限额，或像 Vercel 那样总宣传上限与 DeepSeek 实际额度不一致。
- **缓存打不打折、按几倍计价，往往比名义额度更决定真实成本。** 高缓存编码场景里，阿里百炼旧缓存价（5 倍/3 倍）会明显侵蚀“3 折”优势；火山 Coding Plan/Agent Plan、华为 Token 制缓存命中仍按全额计；腾讯按高峰价折算 DeepSeek 也等于比官方闲时贵一倍；反过来，LongCat 资源包把缓存命中免费写进规则，差距就很大。Vercel 与 OpenCode Go 的实测还显示，缓存命中率会因路由、会话头和端点变化而波动，必须按自己的真实负载看账单。
- 低价“无限量”中转站存在模型替换、偷偷记录提示词、封号、跑路和不能开票风险；先用不敏感项目、月付、小额验证。RouterPlus 这类代管上游账号、订阅和会话并做代理路由的服务，还要额外看隐私与账号条款风险。
- 默认条款不等于 ZDR：Command Code 默认最多保留请求内容 30 天，开启 ZDR 后才不存储或请求失败；OpenCode Go 的 DeepSeek ZDR 协议只写到 2026-12-31；国内 Token Plan 存在跨境或原厂直供条款。初版记录 Command Code 需设 `CMD_ZDR=1`，本轮未在官网页面直接复核，使用前请在官方文档或控制台确认开关名称。
- 模型与额度会变：Vercel 可在下一账期调整 featured models 和倍率；腾讯云明确模型库动态调整；火山和阿里都有期限性折扣。B 站攻略和实测也常把首月价、旧档位、免费体验包混在一起。建议月付，不要为折扣年付大额。

## B 站视频转写补充（2026-12-28 晚，社区参考，非官方）

本轮不止看标题和简介：对 19 条 B 站视频下载音频做了本地语音转写（faster-whisper large-v3），再按标题、UP 主、发布时间、播放量和上下文逐条核对；转写稿与音频只留在本机 `D:\Temp\bili-asr-work\`，没有上传。ASR 同音错很多（Vercel 常写成 Verso，硅基流动写成归基流动，OpenKodo 常被写成 OpenCode 等），下文已按上下文校正；金额、时段和模型名在口播里最容易听错，涉及下单的数字只当线索。以下内容全部是 UP 主实测、转述或评论聚合，不是厂商公告；活动价、模型和倍率随时会变，以官网、控制台和结账页为准。

另有一批视频只看了标题/简介、没有转写，只作选题线索，不纳入结论：免费渠道体验（`BV1KySLzAEJp`、`BV14b2pzyEdG`）、腾讯云 TokenHub 免费体验包（`BV1oJU8zDEYv`，是免费体验不是 Token Plan 订阅）、火山方舟 Kimi 复测（`BV1KgCAzLExK`），以及标题级线索（`BV1FTSuzPE5N`、`BV1LdUvzaE4W`、`BV1BT2FzhEBU`、`BV1ibe86eEZz`、`BV1WuCkzJEci`）。

### 海外与通用规则

- **Vercel Token Pass 规则细节（`BV1cSUjz9Enn`，12/20，云泊飘，约 5 万播放）**：12/19 改版后 Pass $5/团队、Plus $20/团队最高 $200 等值且无 5 小时窗口；Pro 团队不含 Pass，$5 是单独加购，Hobby/Pro 可买。5 小时窗口为共享月额度的 20%（视频称固定窗口、从首个请求起算），所以全用 DeepSeek 的 $5 档每 5 小时最多 $10，理论上最快约 20 小时花完。额度按模型价目表等值折算：GLM 5.3 约 $100，DS V4.1 Flash 1017/1214 约 $50，Kimi K3/K3.1 Pro、GLM 5.3 Flash、Ergo 1.0 约 $25；Plus 翻倍。**DeepSeek 1214 算例**：输入 $0.15/M、缓存 $0.003/M、输出 $0.60/M；$50 约等于 3.33 亿输入、8333 万输出或约 167 亿缓存 Token；2000 输入 + 500 输出的一次请求约 $0.0006，月约 8.3 万次，5 小时约 1.67 万次；同样请求跑 GLM 约 $0.005，月约 2 万次、5 小时约 4000 次。兼容 OpenAI/Anthropic，可接 Claude Code、Codex、OpenCode、Cursor、Command Code、Pi 等。精选模型默认 ZDR（上游称 Wafer），普通 key 回退后不一定。**坑**：Agent 默认 Fast、起标题、压缩上下文、子 Agent 若用非精选模型会走 AI Gateway 按量扣余额；Claude Code 要改默认模型和子 Agent 模型槽位；普通 API key 触顶会回落到 AI Gateway credits；用 `Restrict to Token Pass Only` 专用 key 后 5 小时到顶返 429、月尽返 403、不回落，非精选模型或 Fast 档直接 403。**支付**：只支持信用卡/借记卡，不支持支付宝、微信、PayPal；卡组织含 Amex、银联、Discover、Diners、JCB、Mastercard、Visa，注意银联是卡组织、不等于云闪付；礼品卡、预付卡、部分虚拟卡被拒；3DS 连试 10 次锁 24 小时；账单地址可能加税。视频还提到 Linux.do 12/19 有人用招行万事达 + 中国区地址成功。
- **Vercel 实测：速度不错，缓存不稳（`BV1jnSwz3EuX` 12/22；`BV1r7S7ztE2o` 12/26，均为 koswo）**：12/22 视频称注册只需邮箱验证；付款页列 Mastercard/Visa/银联，用中行万事网联借记卡扣人民币；建 key 时开 `Restrict to Token Pass Only`，并在 AI Gateway 关掉自动充值。初测 DS 1214 约 253 tok/s（同期 OpenCode Go 约 170–180，Token Pass 平均 250–270）；一天跑约 1 亿多 Token，缓存命中 99.2%；但次日连续对话缓存命中突然掉到 0%、整体掉到 94%，视频称 OpenCode Go 从官方切第三方部署时也出现过缓存归零且更严重。UP 主体感缓存留存比官方 72 小时短，但没有官方证据，建议先观望或月付。12/26 一周复盘：缓存期限约 12 小时；缓存归零主要因为请求被路由到不同接入端点；改 hosts/用插件锁定端点后平均命中回到 98.7%，单对话最好 99.5%；TPS 与 OpenCode Go 的约 180 基本持平；仍提醒规则可能变。**这组实测是“缓存命中靠路由、不能只看宣传额度”的直接证据，但属个人体验，官方未承诺缓存命中率。**
- **假日 Bundle（同 `BV1cSUjz9Enn`，视频口径）**：活动到 2027-01-04 15:59（时区以官网为准），首月 $10 得 Pro + Token Pass，含 $20 Pro 平台额度、最高 $100 模型用量和首年免费域名，次月起 $25/月。属转述，未在本轮官网直接复核。
- **OpenCode Go 档位与速度（`BV1ZomdztEey` 12/17；`BV1hRSxzNESz` 12/24；`BV1Mk4t6aE2Y` 11/6；`BV1SU17zaEuC` 11/26）**：Go $10、Go Plus $40（4 倍价）、Go Teams $20/人/月；DS Flash Go $100 / Plus $200（额度只翻 2 倍），DS V4 Pro Go $15 / Plus $60（翻 4 倍），GLM 5.3 $200 / $400。所有模型共享月额度，5 小时 20%、周 50%、月 100%。Go/Plus 年付最多省约 10%（Go 约 $9/月、Plus 约 $36/月），年付不加月额度，仍按月重置。Teams 每人 DS Flash 额度约 $105（比个人 Go 多 $5，视频口径待核），价值在团队管理与独立额度，单人用不划算。模型池还含 GPT/Claude/Gemini 等，不强绑 OpenCode 客户端。12/24 状态页（视频截图口径）Go 档普通 DS 约 2.34 秒首 Token、161 TPS，Fast 档约 1.03 秒、664 TPS；社区称首周 140–150 TPS、后来约 100 TPS，另有 11 月 180–200 TPS 的旧体感；首 Token 常在 3 秒外。11/26 教程视频称 OpenCode Go、Command Code GOAT、OpenDesign 三家都支持支付宝，前两家还支持微信，OpenCode Go 可开票；开通后记得关自动续费。12/24 视频还称 OpenCode 两天新增 383 个 issue、桌面端 2.6.x 崩溃循环、免费额度不重置、5 小时窗口被用户误解。`BV1Mk4t6aE2Y`（中英混说、转写质量差，只引结构性结论）：非骗局但体验不一致，后端配置多、长上下文差异大；DeepSeek 官方本身已是 4-bit 量化，再量化空间小；推理 Token 占比 OpenCode Go 约 51.2% 对直连约 39%，同答案约多 25% Token、多 63% 思考；结论是长任务/无人值守/常超 100K 上下文用官方直连，短任务 hobby 仍最便宜。
- **Command Code 12 月动态与速度（`BV1vKUhzJE5f` 12/18；`BV1hRSxzNESz` 12/24；`BV1JNx16oEjv` 10/31 旧对比）**：12/18 视频称典型请求量 GOAT 约 75K→256K 次/月、Go 约 9K→26K 次/月；GOAT $10 + 处理费最高 $100 额度（DS V4.1 Flash、GLM 5.3 Flash、Ling 3.1 Flash 各 $100，另一个模型 $70）；Go $1 + 处理费最高 $10 额度、24 模型、API 只能走 MOAT、不含云主机、页面注明可能含广告；云主机除 Go 外 $0.10/小时；Pro $20 最高 $110；Max 10× $100 给 $150、Max 20× $200 给 $300；MOAT $10/月或 $60/年。12/24 起 GOAT/Pro/Max 的 Provider API 强制会话 ID（见上），Go 档无 API（ASR 某处写成“Goat 没有 API”，与同视频官网表及 `BV1vKUhzJE5f` 冲突，应为 Go 档），MOAT 不强制但建议带；MOAT 新增月付和 5 个仅 MOAT 可用的图片模型。**速度**：GitHub issue 1270（12/23）称 GOAT 的 DS V4.1 Flash 低于 60 TPS、多数约 35（月初还在 100+），issue 1253 同类；issue 1247 冷请求首 Token 31–127 秒、有人贴 577 秒，热缓存 90%+ 时中位总延迟约 10 秒（417 样本）；issue 1246 流式请求 90/300 秒无首字节，而同账号 GLM 5.3 Flash、DS Fast 正常；国内用户 12/24 开约 5 个子代理后部分请求连续 300 秒无响应；Fast/Ultra Fast 高峰仍有人说 500，但更快也更贵。10/31 旧对比：OpenCode 自建 DeepSeek 推理部署，Dax 回应“运行方式一样，之后请 DeepSeek 认证”但未贴结果；Command Code 创始人称普通/Fast 都是完整权重、区别在硬件成本，未说量化精度，Fast 未保证直连官方 API；Go 官网低谷价 Fast 缓存 $0.016 对普通 $0.003（约 5.3 倍）；当时 Fast 月额 $60 对普通 $100（旧口径），两家都有 5 小时/周限。**旧价过期，只说明 Fast 与普通档定价逻辑不同。**
- **OpenKodo（不是 OpenCode Go，`BV1hRSxzNESz` 12/24；`BV1tV1kzYEoc` 12/2）**：Lite $4.99 / Go $9.9 / Pro $19.9，本质是订阅制 API 中转，可接 Claude Code、Codex、Cursor。12/24 因 DeepSeek V4.1 Flash 1214 上游容量不足，个人套餐并发从 5/15/30 降到 3/6/12、状态页首 Token 中位数从 1.5 秒升到约 10 秒、灰度自部署并称约一半 1214 用户已切换、成本自扛不加价；文档 FAQ 一度未同步新并发。视频简介列的四家是 OpenCode、Command Code、OpenKodo、OpenDesign，**ASR 和二手转写极容易把这些动态误记到 OpenCode Go 头上**；12/2 视频里的“OpenCode 新订阅”也疑似指它。
- **OpenDesign（同 `BV1hRSxzNESz`）**：12/28 21:00（北京）活动结束，K3.2 Flash 0.6 倍、额度 80→100；Pro/Max/Ultra 无限名单含 DS V4.1 Flash 1214/Eco，月付/年付窗口天数不同（7–365 天）；官网多页数字打架（Pro/Max 7 天 107/178 对 90/150，年付 60/100 对 70/140），下单看结账页。没有公开状态页，宣传的 99.99%/2.2 秒不是实时监控；GitHub 最新正式版停在 12/9 的 0.27.4；12/19 GoMax 调 DS 1214 遇 503 且等待 306–366 秒而其他模型 200，12/23 Kimi K3.2 网关超时，12/3 自动续费 $100 退款有争议，官方响应较快。海外服务器国内直连一般，多模态是强项。同视频主观速度排序 OpenDesign > Command Code GOAT > OpenCode Go。
- **12 月下旬模型库变动（同 `BV1hRSxzNESz`）**：Kimi K3.2 Flash 12/22 上线（OpenCode Go $15 / Plus $60，OpenDesign 0.6 倍）；SubQ Savant 1.4/1.5 进 OpenCode Go $30，Savant 1.4 移出免费；Step5 购额度回到 $15；Command Code 上线腾讯 Hy 4.1 Flash（Go $6/GOAT $15/Pro $25）；OpenCode 共 34 模型，GLM 5.4 $15；Command Code 模型页列 122 个但不同页面写 20+/40+，口径未对齐。**模型池和倍率变更极快，具体以官网实时表为准。**

### 国内计费、测算与活动

- **火山方舟 Coding Plan / Agent Plan（`BV19jpB6sEKG` 10/13 旧机制；`BV1tV1kzYEoc` 12/2；`BV1EsUpzNEtu` 12/20；`BV158Ccz9Ep5` 12/8）**：Coding Lite ¥40 / Pro ¥200，Pro 5 倍；旧首两月 ¥9.9/¥49.9 活动已于 11/8 结束。10/13 旧视频演示“次”不是请求数：DS 短对话 33 次请求扣 119 个单位、GLM 5.3 长对话 28 次请求扣 831 个单位，反推扣次约为总 Token ÷ 模型常数，缓存命中 Token 也全额计次。12/20 全景视频引第三方 Woki 11 月反推：Lite 5 小时 2000 / 周 7000 / 月 2 万单位，Pro 1 万 / 3.5 万 / 10 万；DS V4 Flash 1 单位约 2 万 Token（Lite 月约 4 亿），DS Pro 约 4000 Token/单位（月约 8000 万）；5 小时从首次请求起算、周额度周一 0 点重置、月额度按订阅日重置；周额度只够 3.5 个 5 小时窗口、月额度只够 10 个；缓存不打折。**这套“单位”口径与官网 FAQ 的 1200/9000/18000 次是两套不同单位，不能混算。** 12/2 视频称 11/25 起 DS V4.1 Flash 扣费系数再降一档（活动期 Small 月约 2.7 亿 Token、活动后约 0.8 亿，此为 Agent Plan 口径）；Kimi K3.1 Pro 5 折到 1 月底、GLM 5.4 限时 8 折到 12/7。退款按剩余天数比例，社区反馈较爽快。Agent Plan：Small ¥40 / Medium ¥200 / Large ¥500 / Max ¥1000，AFP 2 万 / 10 万 / 25 万 / 50 万（¥1 = 500 AFP）；5 小时 2000 / 1 万 / 2.5 万 / 5 万，周 7000 / 3.5 万 / 8.75 万 / 17.5 万；Small/Medium 首两月 ¥9.9/¥49.9 到 2027-03-31；支持多模态但 Small/Medium 不支持视频；AFP 按输入/缓存/输出 Token 乘系数除 1 万，不区分缓存；超额后可选择按量后付，开了会自动转后付费，不想多花要关闭；Medium 跑 Auto 中型项目 5 小时约 5000 AFP，切 GLM 掉得快。**与 `BV158Ccz9Ep5` 的测算：火山 Coding Lite ¥40 丰时约 2.86 亿 Token≈¥14/亿，Agent Small ¥40 约 2.67 亿≈¥15/亿，无分时折扣、缓存全额计；低缓存短问答白天反而火山最便宜。**
- **阿里云百炼 Token Plan（`BV1yLW36NEts` 11/10 旧；`BV158Ccz9Ep5` 12/8；`BV1EsUpzNEtu` 12/20；`BV1A2SszQEWZ` 12/24）**：官方 100 Credits 对应 1 元人民币刊例价（不是模型官方价），7 模型实测误差约 0.5%。11/9 起额度上调；12/20 视频列人民币价 Lite 39（新客 19.5）/ Essential 79（39.5）/ Standard 139 / Pro 312，对应 2 万 / 4.5 万 / 8 万 / 20 万 Credits、并发 1-2 / 2-3 / 3-4 / 6-8、新客价到 2027-01-01；与官网美元标价（$6/$3、$10/$5、$18、$43）口径不同，以上单页为准。每月重置不结转、用完不自动转按量；用量包 ¥100 = 2 万 Credits、最多 5 个、1 个月有效不退款；个人版不退款不降配。模型多（Qwen、DS、GLM、Kimi、生图/视频），每晚 22:00–次日 08:00 Qwen 3.8 Max/Flash 4 折，其余按官方闲时规则 5 折。**缓存是分水岭**：11/10 旧视频称 DS V4.1 Flash 1017 缓存价为官方 5 倍、V4 Pro 0813 为 3 倍，Qwen/GLM 与官方一致，当时不推荐用阿里跑 DS；12/8 视频称缓存降价落地，按 95% 缓存 / 4% 输入 / 1% 输出、汇率 6.67 测算，Lite 丰时约 10.1 亿 Token≈¥3.86/亿（国内白天第一），夜间 22–8 再 5 折约 20.2 亿≈¥1.93/亿，并把阿里 Lite 列为国内第一。**两期结论相反，说明这一项变化很快；是否完全对齐以控制台扣分为准。** 社区历史吐槽积分黑盒、敏感内容审核/429，11 月加量后部分改观。12/24 小播放视频认为阿里适合多模型测试/原型/低代码，火山 Agent Plan 更适合视频自动化/多 Agent。
- **腾讯云 Token Plan 与 WorkBuddy（`BV1Lrpu61E7d` 10/10 旧；`BV1tV1kzYEoc` 12/2；`BV158Ccz9Ep5` 12/8；`BV1EsUpzNEtu` 12/20）**：通用线 Lite 39 / Standard 99 / Pro 299 / Max 599 元，对应 780 / 1980 / 5980 / 11980 积分；Hy 线 28 / 78 / 238 / 468 元对应 560 / 1560 / 4760 / 9360 积分；¥1 = 20 积分（¥0.05/积分）。两线共用 1 个 API Key、积分独立；官方只写月积分 + 动态速率限制，未写 5 小时/周窗口；用完停到下月不转按量。GLM 5.3 折算约 8/28/2 元（输入/输出/缓存）等于官方目录价，属原价预付；DS V4.1 Flash 按高峰价折算约 2/8/0.04 元，是官方闲时 1/4/0.02 元的 2 倍；DS 原厂直供无 TokenHub SLA；Kimi K2.7 Code 2027-01-07 下线、Hy3 2026-12-30 下线。旧按次 Coding Plan 页面还在但社区称停售/售罄，被 Token Plan 替代。**优惠**：10 月时无活动价等于 API 原价，10/30 前 GLM 5.3 5.5 折、Flash 7 折、Kimi K3 7.5 折（DS 不参加）；12/8 时靠闲时 3 折 6.57 亿 Token≈¥5.94/亿，3 折于 12/15 12:00 到期后约 10.5 亿≈¥19.8/亿（12/20 复盘按原价）。12/2 视频称 WorkBuddy 1000 积分能跑的 DS Flash 闲时由 3.5 亿降到 2.97 亿、高峰由 1.75 亿降到 1.49 亿（约 -15%），混元 4 不再限免。**旧价仅说明机制，现价看官网。**
- **百度千帆（`BV158Ccz9Ep5` 12/8；`BV1EsUpzNEtu` 12/20；`BV1SgkyzaEuS` 12/3）**：5 档 mini 9.9（1400 积分）/ Lite 39（11500）/ Standard 100（22000）/ Pro 200（45000）/ Max 600（165000）；双 12 新购 5 折到 12/21 23:59；老客续费 Lite 39 / Standard 69.9 / Pro 139.9 / Max 459.9；积分制限时取消 5 小时/7 天限额；宣传闲时 22–8 点 2 折到 12/31。**口径冲突**：12/8 视频称 12/4 起 DS V4.1 Flash 已移出闲时 2 折，只余 V4 Pro、GLM 5.3，全天同价约 5.81 亿 Token≈¥6.71/亿；12/20 视频仍列 Flash 1017/1214、V4 Pro 0813、GLM 5.3 都享夜间 2 折。官网页面本身也有数字打架（Lite 6600 对 11500、Standard 22000 对 23760、4 档对 5 档、价格 39/40）。Token 制跑 DS 很贵（第三方测算 Lite 每亿约 ¥47）；建议只买 Lite 首购或夜间跑，别拿 Token 制跑 DS。社区评价：闲时 2 折、额度加量、速度稳是正面（26 赞称“速度和官方持平偶尔更快”），负面是动不动 429、长对话超额断连需手动继续、审查最严、升档不能降、客服说不清优惠。
- **华为云 MOS Token Plan（`BV1EsUpzNEtu` 12/20）**：Lite 59（5000 万 Token）/ Standard 149（1.3 亿）/ Pro 399（3.8 亿）/ Max 799（8.8 亿），仅 GLM 5.3、DS V4.1 Flash 1017；统一 Token 抵扣，不区分输入/输出/缓存（约 1.18/1.15/1.05/0.91 元/百万）。仅贵阳一、每日限量、每月限购一次、不退款不降配。跑 GLM 有吸引力（约 4–5 折），跑 DS 约 ¥1/百万 比官方综合成本约 ¥0.2 贵约 5 倍。华为云码道/CodeArts 另有积分套餐（0/98/198/498 元），别混。
- **移动云、蚂蚁数科、美团 LongCat、讯飞、小米、阶跃（均出自 `BV1EsUpzNEtu` 12/20，数字只作线索）**：移动云 Coding Plan Token 版 39.9 元给 3500 万 Token、专业版 199.9 元给 1.8 亿（GLM 5.3/DS V4.1 Flash 0731；GLM 系数 1.5、DS 1；不限流按月重置）；另有算力豆 Token Plan 12/17 上线 7 档（DS V4 Flash 1 豆 = 11000 Token），性价比差，优势在企业合规。蚂蚁数科 DTMOSIS Token Plan for Agent 五档 0/29/189/689/1289 元对应 1000/3750/27500/10 万/20 万 Credits，DS V4 Flash 闲时 0.6 倍、约 75–88 折，折扣有限；必须用 Token Plan API Key，用错会按量扣成负余额；平台多次改计费口径，适合 Agent/多模态原型，重代码不划算。美团 LongCat Token 资源包为一次性 30 天：9.9 元 5000 万（每天 10/16/21/23 点限量抢、限购一次）、29.9 元 5000 万、399 元 10 亿；支持 LongCat 2.5/2.6（Flash Preview 0.5 倍）、缓存命中免费；新客实名送 1000 万、未使用可退；按 95% 缓存估算 5000 万约处理 110 亿总 Token、约 6–7 倍 API 价值，适合单一 LongCat 高缓存，不适合跨模型/稳定月付。讯飞 Astron 高效版 199/月、速通版 999/月（首月 699），DS V4 Pro 系数 5，社区下半年评价差（503/慢/疑似量化/弱），仅线索。小米 MiMo Token Plan Lite 39 / Standard 99 / Pro 329 / Max 659，1 亿 Credits≈1 元目录价，无 5 小时/周限，夜间 0–8 点 0.8 倍，社区吐槽贵、Credit 用得快、看不到缓存明细。阶跃 Step Plan 1M Credits = 1 元目录价（Plus 99 档账面约 ¥1600 额度，杠杆高但模型/口碑有争议）；12/2 视频称 mini 停止新购、Max 699→399 且额度减半。
- **国家超算互联网 Token Plan（`BV1QgSxzNEbT` 12/24，模真真，约 3.3 万播放）**：活动到 12/31。免费/新人：客户端新人送 1 亿 GLM 5.3 Flash（30 天）；每日登录领 3000 万 SC9 Max（大概率底层是 DS V4.1 Flash 1214，与按量 DS 共享 97–99.3% 缓存、审核测试零拦截、2 分钟跑出 >1000 万 Token 无 429、首 Token 中位约 2.4 秒、峰值生成中位 127.5 tok/s，偶发 34 秒卡顿；官方未公布底层且可能调整）；新客 0.1 元 1 亿 DS V4.1 Flash 1214（6 选 1、每天 10 点抢、30 天有效，别去旧双 11 页面买 5000 万，两处共享首单名额）；网页新客 1000 万 GLM 5.3；另有邀请礼。**免费额度用完默认自动扣现金余额，领完要立刻打开“仅使用免费额度”开关**；新人礼顶部“610 元可用余额”是算力专项赠送、不是现金，不能买模型套餐。正式 Token Plan 四档特惠 27/106/278/821 元（标准版单价最低）；官网按 1 元按量价 = 1714 分，多数模型 6 万分≈¥35 按量，但 DS V4.1 Flash 1214 套餐内五折算→6 万分≈¥70；27 元档约 21 亿 Token、约按量 3.85 折；不看峰谷，白天比蚂蚁闲时便宜一半，但明显贵于阿里 Lite 闲时约 ¥1.93/亿。12/31 后恢复原价（¥50 只买 ¥35 按量额，比按量还贵）。实测 DS 1214 中位约 140 tok/s、缓存两天稳定 97%+；MiniMax M4 约 65 tok/s；GLM 5.3 Flash 最慢约 40 tok/s、思考链很长、缓存不稳；套餐夜间 21–9 点免费 Auto 到 12/31 默认 GLM 5.3 Flash。**结论：年底前免费/0.1 元福利可领（记得限免开关），正式套餐性价比打不过阿里百炼，恢复原价更别买。它与阿里百炼不是同一平台。**
- **纯按量 API 横评（非订阅，`BV1SgkyzaEuS` 12/3；`BV158Ccz9Ep5` 12/8 对比）**：假设 9500 万缓存 + 400 万未命中输入 + 100 万输出、汇率 6.68。七牛云、阿里百炼、火山标准版与 DS 官方对齐（高峰约 ¥19.8/亿、闲时约 ¥9.9/亿）；官方 API 基准丰时 ¥19.80/亿、闲时 ¥9.90/亿。火山经济版峰闲都官方 8 折、闲时约 ¥7.92/亿，但社区称速度慢、消耗多。某聚合平台全天按官方高峰价 4 折 + 约 4.6% 手续费，每亿约 ¥8.3、另每笔充值 $0.31（ASR 名称待核，勿与 OpenCode Go 混）。硅基流动 V4 Pro 无闲时、缓存约为官方高峰 3.3 倍，高缓存场景约 ¥167/亿（官方闲时约 3.7 倍）。OpenRouter 不加价但充值费 Standard 5.5%（最低 0.5%）/ Business 8%。Azure/Bedrock/Vertex 非全球区域约 +10%。GLM 5.4 约 ¥250/亿、Kimi K3.1 Pro ¥243.5/亿、Qwen4 Max ¥117.5/亿。**官方 API 闲时基准本身已比多数套餐贵，套餐是否划算关键看缓存计费和可用时段。**

### 社区风评（评论聚合，`BV1u42FzmE7o` 12/28，咸鱼干2223）

- **方法**：抓取 2026-12 约 540 个 AI 套餐视频、44,801 条评论（主报告 450 视频/36,364 评论 + 分平台关键词 75 视频/8,437 评论；清洗后主报告归入 1,935 条）；噪声明显：腾讯 645 条多为腾讯系其他产品，Ollama 关键词 10 条全是本地部署教程，腾讯云关键词 10 条全是云服务器故归 0。小样本不排名，AI 汇总评论本身也可能有误，**评论条数不是好评率**。
- **OpenCode Go（449 条/33 视频）**：10 美元≈¥70 换 $100 额度；投诉集中在首 Token 慢、高峰波动、DS 降质争议、工具调用出错；购买/售后提醒一个用户只能一个 Go、多邮箱可能连坐封号、只许编程 Harness；适合预算敏感、用量大且能接受速度波动的人，长任务先最低档试一周。
- **OpenDesign（294 条/18 视频）**：额度猛、首月优惠、“9.8 元/亿”宣传；投诉不稳定/超时/限流/用量不透明/退款难/自动化易 429/工具调用超 50 个不可用；需备用线路。
- **Command Code（127 条/17 视频）**：DS 巨慢（18 赞评论“巨慢无比”）、思维链不进上下文、一次思考 5–10 分钟、输出上限约 3 万多、有手续费、限流 34；正面是价格/额度/模型多；先小额试。
- **阿里百炼（482 条）**：正面最省、首月优惠、满血模型、稳定速度；负面二次审核严、脚本和敏感话题罢工、429、断联、400 无回退插件难受、设置麻烦；适合大额度且内容过审、能接受高价/限流，敏感内容或自动化先测。
- **百度千帆（137 条）**：正面闲时 2 折、额度加量、DS 速度快且稳定（26 赞“速度和官方持平偶尔更快”）；负面动不动 429、长对话超额断连需手动继续、审查最严、升档不能降、客服说不清优惠；适合会错峰、能接受手动继续。
- **腾讯（645 条，多为噪声）**：直接说腾讯云 Token Plan 的少；积分/Token 换算不直观、偏贵；正面是多模型、稳定、薅羊毛。**Ollama（21 条/4 视频）**：直连快、不降质、稳、无周限/5 小时限、5 折时段与北京相反；样本小且价格不一定占优，仅线索。**CherryPlus（4 条）**：极少，仅“新用户价有吸引力”，不排名。**SCNet 超算互联网（18 条/4 视频）**：稳定（7 赞“非常稳”）、插件每日 3000 万、模型性能约 1017 水平；标准版额度少、需客户端领、找不到 0.1 元入口；样本少不排名。

### 旧视频 / 旧价不能当现价

- `BV1yLW36NEts`（11/10）阿里仍是旧人民币口径：Lite ¥39、20,000 Credits；现官网 Lite 为 $6（新客限时 $3）、20,000 Credits。`BV158Ccz9Ep5`（12/8）自己也只标“数据截至 12/7、仅保持一周”。`BV1Lrpu61E7d`（10/10）腾讯积分 = API 原价的结论是机制说明，当时 10/30 前的限时折扣早已结束。`BV1JNx16oEjv`（10/31）的 Fast/普通额度、`BV1ZomdztEey`（12/17）等档位、`BV1SU17zaEuC`（11/26）订阅教程里的价格，都不能当 12/28 的现价。
- 星小脉旧简介写 Moat $5/月（未转写），官网现为 $10/月或 $60/年。
- `BV1oJU8zDEYv` 的腾讯云 TokenHub 是免费体验包，不是 Token Plan 订阅；`BV1KySLzAEJp`、`BV14b2pzyEdG` 的免费渠道也不是订阅，均不进月付横表。
- 跨期相对稳定的信息是“机制”而非“价格”：5 小时/周/月三层窗口、缓存是否全额计费、原价预付费、活动到期恢复原价、自动续费与退款条款。**凡是想下单的档位，都应在当天官网/控制台重新核对。**

**从 B 站转写能得到的净结论：**

- 规则层最有价值：Vercel 的 DeepSeek 额度只有宣传上限一半、5 小时窗口是共享月额度 20%、支付与 AI Gateway 回退及专用 key 行为；这些直接决定“名义额度”能换成多少真实 Token。
- 风险层最有价值：缓存命中受路由和端点影响（Vercel 一周实测与 OpenCode Go 社区反馈）；OpenCode Go 与 Command Code 的 DS 标准档速度、冷启动、长上下文问题集中；OpenKodo 极易被混名；国内 12 月活动密集到期，多家官网与视频数字互相打架。
- 性价比层的新线索：12 月阿里百炼缓存降价后的高缓存测算、国家超算年底免费额度与 0.1 元新人福利、LongCat 缓存免费资源包；都是个人测算或短期活动，不可当长期承诺。
- 行动项统一为：**月付 + 小额自测（状态页、`opencode allowance`、缓存命中与账单对账）+ 盯截止日 + 以官网/控制台/结账页为准**；免费额度到手先关“自动转按量/扣现金余额”，别为折扣年付锁死。

## 官方来源

- DeepSeek 模型与价格：<https://api-docs.deepseek.com/quick_start/pricing/>
- Vercel Token Pass：<https://vercel.com/docs/ai-gateway/token-pass>
- OpenCode Go：<https://opencode.ai/docs/console/go/>、<https://opencode.ai/console/go>
- Command Code：<https://commandcode.ai/pricing>、<https://commandcode.ai/docs/resources/pricing-limits>、<https://commandcode.ai/docs/plans/goat>、<https://commandcode.ai/privacy>
- Fireworks Nexus：<https://nexus.fireworks.ai/>、<https://docs.fireworks.ai/nexus>、<https://docs.fireworks.ai/nexus/data-security>、<https://docs.fireworks.ai/nexus/harnesses>、<https://docs.fireworks.ai/nexus/open-models>
- Synthetic：<https://synthetic.new/pricing>、<https://synthetic.new/rate-limits>、<https://synthetic.new/pricing/models>
- Ollama Cloud：<https://ollama.com/pricing>
- NanoGPT 订阅：<https://nano-gpt.com/subscription>
- Chutes 定价：<https://chutes.ai/pricing>
- RouterPlus：<https://router.plus/>
- 火山方舟 Coding Plan：<https://docs.volcengine.com/docs/ark/coding-plan-personal-plan-overview?lang=zh>
- 阿里云 Token Plan：<https://www.alibabacloud.com/help/zh/model-studio/token-plan-personal-overview>
- 腾讯云 Token Plan：<https://cloud.tencent.com/document/product/1823/130060>
- Trae CN 定价：<https://www.trae.cn/pricing>

以上官网链接均于 2026-12-28 晚二轮复核时访问。页面内容、活动和价格可能随时调整，下单前以结算页为准。
