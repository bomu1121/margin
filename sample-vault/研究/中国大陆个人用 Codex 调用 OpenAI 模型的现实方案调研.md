---
id: 364bdf2b-a7da-493d-8199-bb1b790e4756
标题: 中国大陆个人用 Codex 调用 OpenAI 模型的现实方案调研
类型: 调研笔记
领域: 人工智能
创建日期: 2026-12-22
tags:
  - "领域/人工智能"
  - "主题/Codex"
  - "主题/OpenAI 订阅与 API"
  - "主题/跨境支付"
  - "主题/风险备忘"
---

# 中国大陆个人用 Codex 调用 OpenAI 模型的现实方案调研

这份笔记回答一个很具体的问题：一个生活在中国大陆的个人，想在自己的 Codex 里用上 OpenAI 模型，现在市场上实际有哪些做法。它不止复述官方计费条款，而是把支付通道、账号归属、Codex 接入方式和替代路线放在一起比较。信息截点为 2026-12-21 晚至 2026-12-22 凌晨（北京时间）。

核心判断是：没有一条路线能同时做到便宜、稳定、合规、零隐私风险。OpenAI 官方支持地区不包含中国大陆、香港和澳门；所有“能用”的方案，本质上都在支付通道、账号归属或模型来源上做了变通。关键不是找一条“完美方案”，而是先分清自己能接受哪一种风险。

## 速览

| 路线 | 实际做法 | 大致成本 | 主要代价 |
| --- | --- | --- | --- |
| 自持账号 + Google Play 内购 | 安卓设备或模拟器，在 Google Play 订阅 Plus | 日区 Plus 约 2860 日元/月起，可能另收税 | 需要安卓环境、Google 账号地区与稳定网络；可能触发 Google 风控 |
| 自持账号 + 美区 Apple 礼品卡 | 美区 Apple ID，在 iOS ChatGPT App 内订阅 | 受汇率、税费和礼品卡渠道影响 | 礼品卡有黑卡、拒付、封号风险；不能直接买 API credits |
| 自持账号 + 虚拟卡/U 卡 | 在虚拟卡平台充值美元后绑定订阅 | 标价外还有汇率、手续费 | 平台跑路、余额退不回、KYC 隐私、卡段被拒；WildCard 已不能视为稳定方案 |
| 代充、成品号、拼车 | 商家代付、直接买已开通账号、多人共用一个账号 | 常见低价，但波动大、无统一标准 | 账号控制权、找回、拒付封号、隐私泄露；不适合作为主账号 |
| 官方 API 预付 | 在 OpenAI Platform 充值 API credits，接入 Codex | 最低 5 美元，按 token 用量计费 | 仍需受支持地区与支付方式；credits 不能反购订阅 |
| 第三方 API 中转 | 用人民币买中转站额度或 key，接入 Codex | 标价常低于官方，另有倍率与套路 | 模型可能被替换或降智、数据经第三方、停服或余额作废；条款与封号风险 |
| 自建网关 | sub2api、magpie 等把订阅或 API key 统一成 OpenAI 兼容端点 | 软件开源，成本主要在设备和维护精力 | 有技术门槛；账号共享、转售上游服务仍可能违反条款 |
| 国产 Coding Plan | 智谱、Kimi、MiniMax、火山方舟等，接入 Codex 或本地网关 | 人民币付费，几十元起 | 不是 OpenAI 模型，能力、工具调用体验与原生功能不同 |

如果只记一条：**预算和使用需求正常、想用 OpenAI 模型且希望账号归自己，优先了解 Google Play 内购 Plus；没有安卓环境再考虑美区 Apple 礼品卡 + iOS 内购。先按月买 Plus，不要一开始就上 Pro 或年付。**

## 一、先分清四个概念

### 1. 订阅和 API 是两套计费

用 ChatGPT 账号登录 Codex，消耗的是 ChatGPT 订阅额度；用 API key 接入，消耗的是 API credits。两者不通用。

调研时官方订阅价：Go 每月 8 美元、Plus 每月 20 美元、Pro 每月 100 / 200 / 500 美元三档，Business 按席位计费。Pro 各档按月费等额赠送 API credits，Business Standard 每个付费席位每月赠送 20 美元、Premium 为 100 美元，工作区每月上限 500 美元、年付上限 6000 美元。赠送额度有门槛：订阅有效满 7 天、ChatGPT 与 API 账号同邮箱、本人在两端同时为 Owner；首次按剩余周期折算，未用完的额度到期失效。

API 新账号默认使用预付计费：最低充值 5 美元，默认充值 10 美元，自动充值默认开启。API credits 仅支持美元购买，有效期一年（日本自 2026-11-13 后为 180 天），不可退款、不可转让；取消计划会关闭自动充值，剩余 credits 可用但不退。

调研时 API 标准价（短上下文，美元/百万 tokens，输入/输出）：

| 模型 | 输入 / 输出 | 缓存输入 |
| --- | --- | --- |
| gpt-6.3-astra | 8 / 40 | 0.40 |
| gpt-6.2-sol | 2 / 10 | 0.10 |
| gpt-6.1-terra | 1 / 5 | 未单列 |
| gpt-6-luna | 0.10 / 0.50 | 未单列 |

Batch 与 Flex 通常为五折，Fast 为两倍；GPT-6.2 Astra/Sol 的 Ultrafast 促销为三倍，至 2027-02-28 后恢复六倍。价格和促销会变，付款前以官方定价页为准。

### 2. Google Pay 不等于 Google Play 内购

直接用 Google Pay 付款，会把卡 BIN 透传给 OpenAI，国内卡容易被拒绝；通过 Google Play 内购，则是用户付给 Google，Google 再和开发者结算。2026-12-21 的 V2EX 热帖里，多名用户反复强调要区分这两者。Google Pay 不是一条可用支付路线，真正被讨论的是 Google Play 应用内购买。

### 3. 三种余额不要混

- API credits：在 OpenAI Platform 使用，用于 API 调用，可接入 Codex。
- ChatGPT 用量 credits：面向 ChatGPT 网页端的使用额度，购买后 12 个月过期（日本 180 天），不可退款；Business 只有 Owner 能买。
- ChatGPT 钱包余额：OpenAI 账户内的余额形态，和 API credits 不是一回事。

美国 ChatGPT 官方礼品卡面额 15 至 250 美元，可用于 ChatGPT 网页端订阅、续费和用量 credits，但不能用于 iOS/Google Play，也不能直接购买 API credits。它和“美区 App Store 礼品卡”又是两种东西，别买错。

### 4. 支付之外还有网络门槛

充值成功不等于 Codex 能稳定登录和调用。官方登录路线还需要能够稳定访问 OpenAI/ChatGPT 的网络环境，这是和支付并列的前置门槛；买完订阅才发现连不上，是最常见的冤枉钱之一。

## 二、路线 A：自持官方账号，变通解决支付

### A1. Google Play 内购：目前社区信号最强

操作思路是：准备安卓设备或带 Google Play 的模拟器，使用对应地区的 Google 账号，在 Google Play 里绑定支持的银行卡，再通过 ChatGPT 安卓应用订阅 Plus。

V2EX 2026-12-21 的帖子提供了同日的一手社区样本：

- 多名用户称，安卓设备上的 Google Play 可以绑定招商银行 Visa 等国内 Visa 卡，也有人称银联卡可以。
- 日区 Plus 报价约 2860 日元/月，可能另收税；有用户提到即使账单地址在美国免税州，仍看到约 2 美元的税费，原因可能与网络 IP 和地区判定有关。
- 有用户用 Android Studio 自带模拟器实测开通了 Plus，但升级 Pro 时被 Google 风控，只能过几天再试。

这条路线值得优先了解，但社区样本不是成功率保证。Google 账号地区、付款资料、网络环境、设备指纹和购买档位都可能影响风控；Plus 成功不等于 Pro 也能一次过。它的优点是账号和支付都在自己手里，且不用把密码交给第三方。

### A2. 美区 Apple ID + 礼品卡：老路线，仍可用但不省心

操作思路是：注册美区 Apple ID，购买美区 App Store 礼品卡，在 iOS 的 ChatGPT App 内订阅 Plus 或 Pro。V2EX 帖子中仍有人把它当作没有安卓设备时的替代方案，说明它还没有退场。

主要问题有三个：礼品卡渠道鱼龙混杂，黑卡或拒付可能导致订阅被撤销甚至 Apple ID 被封；实际成本受汇率、税费和礼品卡折扣/溢价影响；App Store 礼品卡不能直接购买 API credits。能用，但每一张卡从哪里来、是否合规，比省几块钱更重要。

### A3. 虚拟卡/U 卡：WildCard 已不能视为稳定方案

过去常见的做法是开一张美元虚拟卡，充值后绑定 ChatGPT 或 Google Play。但这一路线的头部名字 WildCard 野卡已经出现明显风险信号：2025 年 7 月有媒体报道其停止业务、官网打不开；当前 bewildcard.com 页面称服务由 Skyfall Tech Limited 独立运营，WildCard 仅提供访问指引、不承担责任。无论具体法律关系如何，它都不应再被当成稳定推荐。

社区里还出现过 PokePay、VisacardPay、THPAY 等替代名字，但本次调研没有找到足够证据证明它们能长期稳定通过 OpenAI 或 Google 的风控。虚拟卡/U 卡的典型风险包括：平台跑路、余额无法退回、KYC 隐私泄露、卡段被商户拒绝、3DS 验证失败、汇率和手续费不透明。若尝试，只放单次订阅所需的小额资金，不要把它当钱包或唯一支付方式。

### A4. 代充、成品号、拼车：便宜，但风险集中在账号控制权

这三种经常被混在一起说，其实不同：

- 代充：商家替你向官方付款，账号还是你的。风险在于可能要提供账号、密码、验证码或登录会话；也可能出现盗号、恶意退款导致封号、售后消失。
- 成品号：直接买一个已开通 Plus/Pro 的账号。账号的原始邮箱、验证方式和找回链条都不在你手里，随时可能被原主或商家找回。
- 拼车：多人共用一个 Plus/Pro 账号。除了找回和封号风险，聊天记录、上传内容和使用行为都可能被同车人看到，隐私风险最高。

GitHub 上存在大量声称支持支付宝/微信、可对本人账号代充 Pro/Codex 并提供 30 天保障的中文仓库；也有作者主动标注“含利益相关”的攻略。这些内容只能说明市场真实存在，不能作为可靠背书。作为主账号，最稳妥的底线是：不交出密码和短信验证码，不购买成品号，不把常用工作账号放进拼车。

### 账号条款边界

OpenAI 服务条款写明：`You may not share your account credentials or make your account available to anyone else`。也就是说，共享账号凭据或让账号供他人使用本身就踩在条款红线上；拼车、账号转卖和不少代充模式都可能触发。条款还禁止规避限流、限制或绕过保护措施。是否被封是风控概率问题，不是“别人没封所以我也安全”。

## 三、路线 B：API 预付、第三方中转与自建网关

### B1. 官方 API 预付：透明，但不自动解决支付

在 OpenAI Platform 预充值 API credits，把 API key 接进 Codex，是按量计费路线。最低 5 美元，新账号默认开启自动充值，记得检查是否要关掉。它适合用量可预测、需要程序化调用、或者本来就要用 API 的开发者。

但官方 API 仍然需要受支持地区和可用支付方式，中国大陆的个人并不能直接拿人民币充值。API credits 不能反购 ChatGPT 订阅，API key 也不同于“用 ChatGPT 账号登录 Codex”。如果拿到境外支付方式，这条路线的计费最清楚。

### B2. 第三方 API 中转：国内生态最活跃，也最需要克制

中转站的基本模式是：中转商用自己的上游账号或额度，对外提供人民币购买 key 或额度、OpenAI 兼容接口。用户买到的是“能调用模型的服务”，不是 OpenAI 官方账户。

常见诱惑是价格低、支付方便、无需处理网络和地区；常见问题是模型替换或回答质量下降、响应不稳定、数据被中转方看到、突然停服或余额无法使用、跑路。若中转商靠共享或转售上游账号运作，也可能触发上游条款和封号，最终由用户承担。

社区里有一些聚合 1400 多个卡网、39500 多个商品、170 多个中转站可用率的行情项目，但营销和导流属性很强，只能当行情参考，不能当信用评级。使用中转的底线：只做非敏感项目，不要把公司密钥、私有代码、客户数据交给不明中转商；小额试水，不存大额预付款。

### B3. 自建网关与辅助工具：适合技术用户

Codex 新版本的自定义 provider 默认走 Responses API，而不少中转只兼容 Chat Completions，这正是网关类项目流行的原因。以下是社区里讨论度较高的开源项目，星数为调研时数据，属于项目自述与社区热度，不是安全审计结论：

- sub2api（约 4.8 万星）：自建 AI 中转网关，支持把 Claude、OpenAI、Gemini、Grok 等订阅统一接入和拼车共享，可用于 Codex 和 Claude Code。README 明确警告可能违反上游服务条款，封号风险由使用者自行承担，作者也未授权商业运营。
- magpie（约 5.1 万星）：本地聚合网关，把 ChatGPT、Claude、Copilot、Gemini、Grok 订阅以及 GLM、Kimi、火山、百炼等 API key 池化，让 Codex 调用不同模型；README 有 `magpie codex ...` 的示例，也包含赞助商与联盟链接、匿名使用统计和 WebDAV/S3/GitHub 同步功能。适合有能力的用户，不适合完全新手。
- CliRelay（约 1000 星）：面向 coding CLI 的自建 AI gateway，兼容 OpenAI、Claude、Gemini、Codex 端点，支持多租户、日志和额度。
- ThinkWatch-Lite（约 900 星）：本地网关切换 Codex 等客户端上游，保护 API key，并尝试拦截恶意工具调用。
- Codex-App-Manager / codex-app-mirror（约 800 / 4600 星）：提供官方 Codex 桌面应用的安装、增量更新和镜像下载，免费开源并提供 SHA256 校验；README 提醒 Windows 安装器当前没有 Authenticode 签名，下载后应自行核对。

这些工具解决的是“接入和下载”，不解决“上游是否允许”和“模型是否可信”。尤其是订阅拼车类项目，技术可用性和条款风险是两回事。

## 四、路线 C：国产 Coding Plan 与其他模型替代

如果目标可以放宽成“继续用 Codex 这个本地 coding agent，但不一定非用 OpenAI 模型”，国产 Coding Plan 是目前支付和网络最省心的路线。人民币付款，不需要境外信用卡，模型服务在国内可直接访问，价格也低得多。

2026-12-20 更新的 wmpeng/codingplan 项目及其站点 codingplan.fyi 对比了约 43 个平台、150 个在售订阅套餐，其中常见的国内选项包括：

- 智谱 GLM Coding Plan：118 元起
- Kimi Code：99 元起
- MiniMax M Plan：49 元起
- 字节火山方舟 Coding Plan：40 元起
- Agent Plan：9.9 元起
- 阿里百炼、百度千帆、腾讯云、DeepSeek 按量 API
- OpenCode Go：10 美元起；Command Code 等

注意，这类比价仓库很多链接是联盟推广，价格和额度也可能随时调整，下单前应到各家官方平台核对。它们可以配合 magpie 或 Codex 自定义 provider 使用，但模型能力、工具调用稳定性和 Codex 原生体验会有差异。这条路线严格来说不是“用 OpenAI 模型”，而是“用 Codex 的壳或其他 coding CLI + 国产模型”。

## 五、Codex 的三种接入方式与功能差异

| 接入方式 | 扣费来源 | 适合场景 | 要注意 |
| --- | --- | --- | --- |
| Sign in with ChatGPT | Go / Plus / Pro / Business 订阅额度 | 个人日常写代码、想保留官方账号体系 | 仍需解决支付与网络；订阅额度与 API credits 不通用 |
| API key | API credits，按量计费 | 用量可预测、程序化调用、本来就有 API 预算 | 新账号默认自动充值；credits 不可退款、会过期 |
| 自定义 model_provider | 由第三方中转或自建网关结算 | 用国产模型、聚合多家模型、绕过兼容性问题 | Codex 会变成调用第三方模型的本地 coding agent，云任务、连接器、账号绑定等原生能力通常无法完整保留 |

Codex 官方配置确实支持自定义 provider。仓库中的 `codex-rs/core/config.schema.json` 包含 `model_provider`、`model_providers`、`base_url`、`wire_api` 等字段，其中 `wire_api` 描述为“Which wire protocol this provider expects”，默认值为 `responses`。magpie 等项目的文档则演示了通过 `~/.codex/config.toml` 将 Codex 指向本地网关。具体字段以官方 config-reference 为准。

## 六、风险清单

### 官方边界

- OpenAI 支持国家/地区名单不包含中国大陆、香港、澳门。
- 官方 Help Center 说明：在不支持地区访问服务，可能导致账号被封锁或停用；来自不支持地区的支付方式也会被拒绝。
- 条款禁止共享账号凭据或让账号供他人使用，也禁止规避限流、限制和保护措施。
- 账号共享、拼车、API key 转售和部分中转服务，可能违反上游条款；不要相信“绝对不封”“官方同源”“无限量”之类承诺。

### 资金风险

- 虚拟卡/U 卡平台可能跑路，余额可能无法退回；只放单次所需小额。
- 第三方中转可能停服、余额作废或突然涨价；不存大额预付款。
- 礼品卡可能来自盗刷或拒付，导致订阅被撤销；保留正规购买凭证。
- API credits 和 ChatGPT 用量 credits 都不可退款、会过期；新 API 账号自动充值默认开启。

### 隐私风险

- 拼车账号的对话、上传文件、历史记录可能被同车人看到。
- 代充需要交出账号控制权的，可能被盗号、改密或拿去从事违规操作。
- 第三方中转能看到请求内容；公司密钥、私有代码、客户数据不应交给不明中转商。
- 来源不明的开源网关、镜像安装包应检查代码与校验和；Windows 安装器无 Authenticode 签名时尤其要谨慎。

### 封号风险

- 在不支持地区访问本身可能触发账号封锁或停用。
- 共享账号、拼车、代充中的异常支付、拒付、多人异地登录，都可能引发风控。
- Google Play 内购有 Google 账号风控；模拟器开 Plus 成功不代表升级 Pro 一定成功。

## 七、按人群给建议

- **想用 OpenAI 模型、要自己的账号、预算正常**：有安卓设备先试 Google Play 内购 Plus；没有安卓环境再考虑美区 Apple 礼品卡 + iOS 内购。先月付 Plus，不碰成品号和拼车。
- **主要写代码、想用 Codex，但不执着于 OpenAI 模型**：国产 Coding Plan + 本地网关最省心，支付和网络最稳，但要接受模型和原生功能差异。
- **需要 API**：拿得到境外支付方式就选官方 API 预付，账户和计费最清楚；用中转只做小额、非敏感项目。
- **想折腾、有一定技术能力**：可以用 magpie、sub2api 等自建网关，但要明白“能跑”不等于“合规”，也不等于“数据安全”。
- **建议避开**：把账号密码或短信验证码交给代充、购买成品号、多人共用主账号、在虚拟卡里存大额余额、相信“内部渠道永久有效”。

## 八、参考来源与证据可信度

### 官方页面

- OpenAI 支持国家/地区：https://help.openai.com/en/articles/7947663-chatgpt-and-openai-api-supported-countries-and-territories
- API 定价：https://developers.openai.com/api/docs/pricing
- ChatGPT 与 API credits：https://developers.openai.com/api/docs/guides/chatgpt-api-credits
- 预付 API 计费：https://help.openai.com/en/articles/8264644-setting-up-and-managing-prepaid-api-billing
- Plus/Pro/Business 费率卡：https://help.openai.com/en/articles/12642688-chatgpt-rate-card-for-plus-pro-and-business
- ChatGPT Pro 档位：https://help.openai.com/en/articles/9793128-about-chatgpt-pro-tiers
- ChatGPT 定价页：https://openai.com/chatgpt/pricing/
- OpenAI 服务条款：https://openai.com/policies/terms-of-use/
- Codex 配置参考：https://developers.openai.com/codex/config-reference
- Codex 配置 schema：https://raw.githubusercontent.com/openai/codex/main/codex-rs/core/config.schema.json

### 社区样本与项目

- V2EX 2026-12-21 帖子《招商 visa 怎么通过 google pay 订阅 chatgpt plus？》：https://www.v2ex.com/t/1266280
- sub2api：https://github.com/Wei-Shaw/sub2api
- magpie：https://github.com/yetone/magpie
- CliRelay：https://github.com/Kittors/CliRelay
- ThinkWatch-Lite：https://github.com/ThinkWatchProject/ThinkWatch-Lite
- Codex-App-Manager：https://github.com/Wangnov/Codex-App-Manager
- codex-app-mirror：https://github.com/Wangnov/codex-app-mirror
- Coding Plan 对比：https://codingplan.fyi/ 与 https://github.com/wmpeng/codingplan
- 行情聚合项目 lowb：https://github.com/xuliang2024/lowb
- WildCard 当前页面：https://bewildcard.com/

### 可信度说明

官方页面和条款可信度最高，但只描述官方边界，不告诉你大陆用户实际怎么付款。V2EX 帖子是 2026-12-21 当天的多人社区反馈，能说明“有人这样做成了”，不是受控测试或成功率统计。GitHub 项目的 README 和星数只代表项目自述与社区热度，不代表安全审计或官方授权。大量中文“代充/虚拟卡/中转”仓库和博客带有明显营销、SEO 或联盟推广属性，只能用来观察市场存在哪些玩法，不能当作推荐。价格、名额、支持地区和风控规则都会变化，实际付款前请重新核对官方页面与最新社区样本。
