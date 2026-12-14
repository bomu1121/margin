---
id: "yn-37ffe707448a516ca38ad4b2"
标题: "Agent-Autoloop 的技术栈：一个零依赖内核 + 万物皆插件的本机 Agent 调度中台"
类型: "学习笔记"
来源: "文本"
创建日期: "2026-11-24"
tags:
  - "领域/技术"
  - "主题/Agent 自动化"
  - "主题/事件驱动架构"
---

# Agent-Autoloop 的技术栈：一个零依赖内核 + 万物皆插件的本机 Agent 调度中台

## 结论先行

选中素材只有一条 B 站链接（BV1urWX6bEnM，《折腾一年，我把Agent自动化系统开源了》，UP 主「数字生命卡兹克」）。视频本身**没有简介文案、也没有字幕**，所以"视频里讲了什么"无法核实；但同一作者、同一项目的开源仓库和配套长文可以读到，技术栈是清楚的：

1. **本质是一个跑在你自己电脑上的任务调度中台**，不是一个 Agent 框架。它不实现推理、不编排 Agent 内部步骤，只做四件事：收事件、按规则派活、把活交给命令行 Agent 进程、把每一步记下来。
2. **技术选型极简**：Node 24+ / TypeScript，内核**零运行时依赖**（不读系统时钟、不用随机数、不对外发请求），用 SQLite 做只追加日志与索引，协议是自研的 HTTP + JSON，没有前端界面。
3. **架构口号是"除了内核，全是插件"**：事件、Agent、通知通道、CI/CD 交付四个方向都拆成可插拔插件，作者称借鉴了 Pi 的极简内核与 Extensions 设计、以及 DeepSeek Harness「一切皆插件」的理念。
4. **和它直接打交道的那一圈技术栈**才是重点：上游是 GitHub/GitLab Webhook、cron、自写轮询脚本；中间是被调度的 Claude Code、Codex、DeepSeek Harness、Pi、OpenClaw、Hermes、Cursor、CodeBuddy，以及走 ACP 协议的 Gemini CLI / OpenCode / Agentica；下游是飞书、钉钉、企微、Slack、Discord 和桌面通知。
5. **内核四个机制都是"抄别的行业"**：挂起零消耗（审批/订单长流程的存档-读档）、事件溯源（银行账本）、指令数据分离（SQL 参数化，防提示注入）、跳数熔断（网络 TTL）。

---

## 一、素材边界（先说清楚什么是查不到的）

| 项 | 情况 |
|---|---|
| 视频标题 / UP 主 | 《折腾一年，我把Agent自动化系统开源了》/ 数字生命卡兹克（[接口](https://api.bilibili.com/x/web-interface/view?bvid=BV1urWX6bEnM)） |
| 时长 / 画质 | 353 秒，3840×2160 |
| 简介 | `desc` 为空字符串 |
| 字幕 | `subtitle.list` 为空，无法取得逐字稿 |
| 标签 | 数字生命卡兹克、vibecoding、开源、ai、agent、AI工具（[标签接口](https://api.bilibili.com/x/tag/archive/tags?bvid=BV1urWX6bEnM)） |
| 发布时刻 | 接口 `pubdate` = 1794477600，按 Unix 时间换算约为 2026-11-12 18:00（东八区） |

所以下面所有技术细节来自项目仓库与作者长文，**不是对视频内容的转述**。

---

## 二、技术栈全景

```html
<div style='display:grid;gap:6px;font-size:13px;line-height:1.55'>
  <div style='padding:10px 12px;border:1px solid var(--line);border-radius:10px;background:var(--surface)'>
    <div style='font-size:11px;letter-spacing:.1em;color:var(--ink-3)'>第 1 层 · 外部现实</div>
    <div style='margin-top:6px;display:flex;flex-wrap:wrap;gap:6px'>
      <span style='padding:2px 8px;border:1px solid var(--line);border-radius:999px;background:var(--paper)'>cron 定时</span>
      <span style='padding:2px 8px;border:1px solid var(--line);border-radius:999px;background:var(--paper)'>GitHub / GitLab Webhook</span>
      <span style='padding:2px 8px;border:1px solid var(--line);border-radius:999px;background:var(--paper)'>业务系统报错</span>
      <span style='padding:2px 8px;border:1px solid var(--line);border-radius:999px;background:var(--paper)'>轮询小脚本</span>
    </div>
  </div>
  <div style='text-align:center;color:var(--ink-3);font-size:12px'>↓ 统一成一条事件</div>
  <div style='padding:10px 12px;border:1px solid var(--line);border-radius:10px'>
    <div style='font-size:11px;letter-spacing:.1em;color:var(--ink-3)'>第 2 层 · 插件（四个方向）</div>
    <div style='margin-top:6px;display:grid;grid-template-columns:repeat(auto-fit,minmax(120px,1fr));gap:6px'>
      <div style='padding:6px 8px;border:1px solid var(--line);border-radius:6px;background:var(--paper)'><b>事件</b><br><span style='color:var(--ink-3);font-size:12px'>github / gitlab / http / cron</span></div>
      <div style='padding:6px 8px;border:1px solid var(--line);border-radius:6px;background:var(--paper)'><b>Agent</b><br><span style='color:var(--ink-3);font-size:12px'>claude / codex / acp / dsh / command</span></div>
      <div style='padding:6px 8px;border:1px solid var(--line);border-radius:6px;background:var(--paper)'><b>通道</b><br><span style='color:var(--ink-3);font-size:12px'>桌面 / 飞书 / webhook 模板</span></div>
      <div style='padding:6px 8px;border:1px solid var(--line);border-radius:6px;background:var(--paper)'><b>交付</b><br><span style='color:var(--ink-3);font-size:12px'>delivery：审代码→等 CI→合并→核对线上</span></div>
    </div>
  </div>
  <div style='text-align:center;color:var(--ink-3);font-size:12px'>↓ 都只发 HTTP 请求</div>
  <div style='padding:10px 12px;border:1px solid var(--line);border-radius:10px;background:var(--surface)'>
    <div style='font-size:11px;letter-spacing:.1em;color:var(--ink-3)'>第 3 层 · 协议</div>
    <div style='margin-top:6px;display:flex;flex-wrap:wrap;gap:6px'>
      <span style='padding:2px 8px;border:1px solid var(--line);border-radius:999px;background:var(--paper)'>HTTP + JSON</span>
      <span style='padding:2px 8px;border:1px solid var(--line);border-radius:999px;background:var(--paper)'>Bearer 密钥分角色</span>
      <span style='padding:2px 8px;border:1px solid var(--line);border-radius:999px;background:var(--paper)'>长轮询 /v1/work?wait=50</span>
      <span style='padding:2px 8px;border:1px solid var(--line);border-radius:999px;background:var(--paper)'>/v1/stream 增量</span>
    </div>
  </div>
  <div style='text-align:center;color:var(--ink-3);font-size:12px'>↓</div>
  <div style='padding:10px 12px;border:1px solid var(--ink-3);border-radius:10px'>
    <div style='font-size:11px;letter-spacing:.1em;color:var(--ink-3)'>第 4 层 · 内核 kernel</div>
    <p style='margin:6px 0 0;color:var(--ink)'>零依赖 · 确定性 · 不主动外连。只做四件事：<b>收事件、按规则分活、派给 Agent、记下每一步</b>。不读时钟、不用随机数、不写产品名（谁往内核塞外连或具体产品名，测试直接不放过）。</p>
  </div>
</div>
```

### 技术清单（按层，全部来自仓库文档）

- **运行时**：Node 24 或更新 + Git（macOS/Linux 另需 curl），支持 Windows / macOS / Linux；一条命令装到本机，**不用买云服务器、不用开放公网端口**（[README](https://github.com/KKKKhazix/agent-autoloop)）。仓库语言构成以 TypeScript 为主（1505609 字节），另有 Shell、PowerShell、JavaScript、Batch（[语言接口](https://api.github.com/repos/KKKKhazix/agent-autoloop/languages)）。许可证 MIT。
- **存储**：`host/` 负责"文件与 SQLite 连接"；日志与索引在同一个事务里写盘，写完才应答（[README 仓库目录](https://github.com/KKKKhazix/agent-autoloop)）。
- **代码分层**：`kernel/`（决策、事实日志、状态投影、到期任务、规则匹配）、`host/`（Node HTTP、SQLite、时钟、配置、插件加载）、`protocol/`（JSON Schema、输入校验、HTTP 客户端）、`worker/`（领活、跑 Agent、心跳、回执）、`cli/`+`bin/`（含 MCP 入口）、`plugins/`、`sim/`、`tests/`、`.github/workflows/`（三平台 CI）。
- **广播/调度原语**：事件对象（来源、编号、类型、对象、摘要、详情、回链）、规则 `rules.json`（`when` 支持 `cron` 或 `source`+`types`）、事项与"一轮"的划分、`parallel`/`maxActive` 三级并发上限、`resume` 会话续接、幂等（同一来源同一 id 只记一次、同一 token 重放结果一致、内容不同返回 409）（[协议文档](https://raw.githubusercontent.com/KKKKhazix/agent-autoloop/main/docs/protocol.md)）。
- **对 Agent 的唯一约定**：最后一条消息里用一段 `agent-autoloop` 代码块交回执（`ask`/`notice`/`resolve`/`later`/`events`）；**不装 SDK、不改 Agent 源码**，沙箱或云端 Agent 也能接（[README](https://github.com/KKKKhazix/agent-autoloop)）。
- **Agent 生态**：内置 `claude`、`codex`、`acp`、`dsh`（DeepSeek Harness）、`zcode`、`command` 插件；一行配置可接 pi、OpenClaw、Hermes、Cursor、CodeBuddy（WorkBuddy）；走 ACP 的可接 Gemini CLI、OpenCode、Agentica、Antigravity。README 明确标注这些命令"整理自各家官方文档，我们还没有逐个跑过"。
- **通道生态**：桌面通知（默认开启）、飞书（按钮回调 + 卡片更新，作者自用）、钉钉/企微/Slack/Discord 走 Webhook 模板（只在本地模拟服务上验过），外加"卡片网页"给只会发文字的机器人／邮件用（7 天有效）。
- **MCP**：命令行与 MCP 都能查看和回答卡片（[README](https://github.com/KKKKhazix/agent-autoloop)）。

---

## 三、内核四机制：借自哪四种成熟做法

```html
<div style='display:grid;gap:6px;font-size:13px;line-height:1.5'>
  <div style='display:grid;grid-template-columns:1fr;gap:6px'>
    <div style='padding:9px 11px;border:1px solid var(--line);border-left:3px solid var(--ink-3);border-radius:8px'>
      <b>挂起零消耗</b><span style='color:var(--ink-3);font-size:12px'>　借自审批、订单这类长流程系统的"存档—读档"</span>
      <p style='margin:4px 0 0;color:var(--ink-3);font-size:12.5px'>等你拍板时进程直接退出，等待状态存数据库；三天不回就不花 Token，一点卡片接回原会话。</p>
    </div>
    <div style='padding:9px 11px;border:1px solid var(--line);border-left:3px solid var(--ink-3);border-radius:8px'>
      <b>事件溯源</b><span style='color:var(--ink-3);font-size:12px'>　借自银行账本式的只追加日志</span>
      <p style='margin:4px 0 0;color:var(--ink-3);font-size:12.5px'>状态全部从只追加日志算出，写完才应答；断电或被强杀，已确认的事不丢；格式变了从日志重建，不写迁移脚本。</p>
    </div>
    <div style='padding:9px 11px;border:1px solid var(--line);border-left:3px solid var(--ink-3);border-radius:8px'>
      <b>指令数据分离</b><span style='color:var(--ink-3);font-size:12px'>　借自 SQL 参数化</span>
      <p style='margin:4px 0 0;color:var(--ink-3);font-size:12.5px'>外部文字（Issue 正文等）只作为资料落文件、不进提示词；派给谁、哪个目录、什么权限只看本机规则。作者自己承认"挡不住所有提示注入"。</p>
    </div>
    <div style='padding:9px 11px;border:1px solid var(--line);border-left:3px solid var(--ink-3);border-radius:8px'>
      <b>跳数熔断</b><span style='color:var(--ink-3);font-size:12px'>　借自网络包的 TTL</span>
      <p style='margin:4px 0 0;color:var(--ink-3);font-size:12.5px'>Agent 交回的事件会被再派出去，层数累加、人工提问和定时复查也不清零、Agent 自己改不了；超过 8 层只记录不派活，并发卡片告警。</p>
    </div>
  </div>
</div>
```

这四条与作者长文的自述一致：他明确写了借鉴审批/订单长流程、银行账本、SQL 参数化类比、以及"计算机网络里那个很经典的设计"（数据包"还能走几步"的计数）（[作者开源长文·网易转载](https://m.163.com/dy/article_v5/LASJDHJ2055627NS.html)；[README「内核的四个机制」](https://github.com/KKKKhazix/agent-autoloop)）。

---

## 四、可核的工程数字（作者机器上的实测，不是通用指标）

测试环境：Apple M5 Pro、24 GB 内存、Node 24.21.0，写入逐条提交、事务落盘后才应答（[README「实测性能」](https://github.com/KKKKhazix/agent-autoloop)）：

| 指标 | 实测值 |
|---|---|
| 冷启动 | 88.78 ms |
| 空闲内存 | 59.94 MB RSS |
| 1000 个同时等待的长轮询 | 170.49 MB RSS |
| 持久化写入 | 2394 条/秒 |
| 派活 p99 | 1.82 ms |
| 110 万条事实时的启动 | 99.8 ms |
| 运行时依赖 | 0 |

同一个 README 也写了代价：历史变大后状态汇总变慢、日志和索引继续占盘；格式变化后首次启动要全量重建，110 万条用时 **43.1 秒**。

作者文章里另有口径略有差别的自述："内核大概 1600 行代码，没有第三方依赖……启动不到 0.1 秒，平时占 60 MB 左右内存，1000 个程序连着也就 170 MB 出头，派一个活基本在 1.5 毫秒以内"（[网易转载](https://m.163.com/dy/article_v5/LASJDHJ2055627NS.html)）。两处数字量级一致，但"1600 行"在 README 中没有对应表述。

**验证方式也属于技术栈的一部分**：`sim/random.ts 24301 200000`（20 万步断网、丢包、崩溃、重复提交，一个种子可复现）、`sim/crash.ts 1000 12648430`（强杀 1000 次不丢已确认记录）、`npm run benchmark`，以及 Windows / Linux / macOS 三平台 CI 与安装冒烟脚本。

---

## 五、推断（以下是我的判断，不是素材原文）

1. **它更像"进程边界上的调度器"，而不是 Agent 框架或工作流平台。** 依据是协议的六条原则里两条："Agent 就是一个进程"（给提示词、打印最后一条消息）、"一轮不等人"。这意味着它对 Agent 内部行为的控制力很弱，能力上限取决于被调用的 CLI 本身。
2. **这套设计的强项是"人不在场"**：等待不占进程与 Token、事件幂等、可断点续跑、可回放审计（`agent-autoloop why <轮次>`）。对个人单机自动化（作者自己每天在跑的早报、GEO 巡检、羊毛巡检、网站探活、每周清理）确实对症。
3. **主要脆弱点在被调度一侧**：Agent CLI 的输出格式、会话续接、配额行为都不是稳定契约。仓库里 `limitedUntil`（Claude Code 订阅额度到上限就按它报的恢复时间停止派活）、"回执写错就只让它重写最后一条消息，最多两次"这类逻辑，本质上都是在给上游的不确定性打补丁。
4. **"零依赖"是有意的可审计性选择**，不是性能迷信：内核不读时钟、不用随机数、不外连，是为了"同样输入永远同样输出"，这样才敢把调度逻辑做成可模拟、可穷举测试的确定性状态机。
5. 从仓库 topics（`event-driven`、`mcp`、`claude-code`、`codex`、`self-hosted`、`nodejs`）看，作者有意把它归类为"本机自托管的事件驱动 Agent 自动化"，而非 SaaS 编排。

---

## 六、待查 / 不确定

- **视频本人讲了什么**：无简介、无字幕文件，无法核实；本笔记不对视频内容做任何断言。
- **"1600 行内核"是否与仓库实际统计一致**：未做代码度量，未知。
- **Pi 与 DeepSeek Harness 的内核到底长什么样**：作者说借鉴了"Pi 极简内核与 Extensions 的设计"和 DeepSeek Harness「一切皆插件」，但素材没有这两者的设计文档，具体借鉴了哪一层未知。
- **ACP 的全称与协议形态**：仓库只写缩写与 `gemini --acp`、`opencode acp` 等用法；ACP 通指 Agent Client Protocol（编辑器与编码 Agent 之间的双向协议，基于 JSON-RPC 2.0），这一点来自协议官网而非本项目文档，属旁证（[agentclientprotocol.com](https://agentclientprotocol.com/llms-full.txt)）。
- **"ACP 适配器是不是官方 Codex ACP 适配器"**：README 括号里这么写，未独立核实。
- **分发与版本节奏**：`install.sh`/`install.ps1` 装的是最新 Release，是否另有 npm 包、release 频率如何，素材未涉及，未知。
- **Star / Fork 数据是抓取时快照**：仓库接口返回 6458 stars、1207 forks、创建于 2026-11-03，随时间是会变的（[接口](https://api.github.com/repos/KKKKhazix/agent-autoloop)）。
- **文中的业务收益**（"同事提了八十多条意见，Claude 自主改了将近 70 条，我拍板了十几条，1 小时内改完上线"）是作者自述的个人经验，没有第三方核验。
- **AIHOT 的"百万月活"**：只在二手聚合站看到，未见一手数据（[aitntnews 聚合](https://aitntnews.com/searchList/AIHOT/1.html)），存疑。

---

## 七、来源

- B 站视频（素材原件）：https://www.bilibili.com/video/BV1urWX6bEnM/
- 视频元数据接口：https://api.bilibili.com/x/web-interface/view?bvid=BV1urWX6bEnM ；标签：https://api.bilibili.com/x/tag/archive/tags?bvid=BV1urWX6bEnM
- 项目仓库与 README：https://github.com/KKKKhazix/agent-autoloop （原始 README：https://raw.githubusercontent.com/KKKKhazix/agent-autoloop/main/README.md ）
- 通信协议文档：https://raw.githubusercontent.com/KKKKhazix/agent-autoloop/main/docs/protocol.md
- 仓库元数据／语言构成：https://api.github.com/repos/KKKKhazix/agent-autoloop 、https://api.github.com/repos/KKKKhazix/agent-autoloop/languages
- 作者开源长文（网易转载；转载页记录的原发链接为 https://mp.weixin.qq.com/s/T9_acg247gxzUNL4j5zrCw ）：https://m.163.com/dy/article_v5/LASJDHJ2055627NS.html
- ACP 协议官方站点（旁证）：https://agentclientprotocol.com/llms-full.txt

<!-- yebian-claims
[]
-->
