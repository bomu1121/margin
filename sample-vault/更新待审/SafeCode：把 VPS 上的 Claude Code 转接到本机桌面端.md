---
id: "yn-d29ec99a7a6c4cd3ce2269dc"
标题: "SafeCode：把 VPS 上的 Claude Code 转接到本机桌面端"
类型: "技术笔记"
来源: "B站"
作者: "幕川儿"
原始链接: "https://www.bilibili.com/video/BV1MmyrztEFS"
发布日期: "2026-11-25"
创建日期: "2026-12-02"
tags:
  - "领域/技术"
  - "主题/SafeCode"
  - "主题/Claude Code"
---

# SafeCode：把 VPS 上的 Claude Code 转接到本机桌面端

这条演示讲的是一件事：本机不方便直接用 Claude 桌面端的人，可以在一台远程机器（演示里是 VPS）上登录 Claude Code，再用一个叫 SafeCode 的网关把这条链路转接到本机，本机通过一个 API Key 接入，就能正常打开桌面端和 CLI 对话。软件作者称开源免费，提供 Windows 和 macOS 版本，仓库在 https://github.com/Muchuaner/safe-code ，安装包在 https://pan.quark.cn/s/545d7b6cc0f7 。

需要先说明名称：项目与仓库写作 SafeCode，素材口述的转写里也出现过 "SuperCode" 的写法，两者指同一个软件；下方接入步骤中的界面文字按素材转写保留，"Cloud" 均为 Claude 的口述转写。

## 它实际连接的是一条三段链路

关键认知是：本机桌面端并不直接持有账号登录态，账号登录发生在远程机器上，本机拿到的只是一把经网关签发、可以轮换的 Key。演示里两台 VPS 分别位于韩国和洛杉矶，界面同时显示两处位置并标出"当前"。

```html
<div style='display:grid;gap:8px;font-size:15px;color:var(--ink)'>
 <div style='padding:12px 14px;border:1px solid var(--line);border-radius:8px;background:var(--surface)'>
 <b>远程机器（VPS）</b>
 <p style='margin:4px 0 0;font-size:15px;color:var(--ink-3)'>用 Pro / Max / Ultra 订阅账户登录 Claude Code CLI，账号登录态留在这里。</p>
 </div>
 <div style='text-align:center;color:var(--ink-3);font-size:15px'>↓</div>
 <div style='padding:12px 14px;border:1px solid var(--line);border-radius:8px;background:var(--surface)'>
 <b>SafeCode 网关</b>
 <p style='margin:4px 0 0;font-size:15px;color:var(--ink-3)'>签发 API Key、做前置审查与排队，桌面端的请求从这里过。</p>
 </div>
 <div style='text-align:center;color:var(--ink-3);font-size:15px'>↓</div>
 <div style='padding:12px 14px;border:1px solid var(--line);border-radius:8px;background:var(--surface)'>
 <b>本机桌面端 / CLI</b>
 <p style='margin:4px 0 0;font-size:15px;color:var(--ink-3)'>左下角显示已切到 SafeCode 网关，多个 Key 之间可切换。</p>
 </div>
</div>
```

它并不是免费的账号替代方案。作者明确说过，使用这个桌面端"要求我们必须是订阅账户，Pro 账户、Max 账户或者 Ultra 账户"。整套方案解决的是登录位置的问题，不是订阅成本的问题。

## 接入前要准备好的东西

- 一台能登录 Claude Code CLI 的机器，演示里是 VPS；素材未说明 VPS 的配置、地域选择或带宽要求。
- 一个带 Pro / Max / Ultra 订阅的 Claude 账户，并且已经在上面那台机器的 CLI 里登录成功。演示中的粉丝用的是一个有 Pro 订阅的账户。
- 本机装好 SafeCode 客户端，Windows 与 macOS 均可用。
- 一把由网关自己生成的 API Key；作者强调"不用配置、只要填一个 API Key"，Key 由下面的流程产生，不是从别处抄来的。

## 接入步骤

1. 在远程机器上用订阅账户登录 Claude Code CLI，确认能在 CLI 里正常对话。这也是作者上一期视频推荐的做法。
2. 打开 SafeCode，点击右上角的"API 接入"。
3. 进入 Claude Desktop 接入，点"网关设置"，再点"启用网关"。"管理网关"在启用之前是不可点击的，必须等部署跑完。
4. 部署结束后点击"管理网关"，在里面新建一个密钥并复制。
5. 回到主界面点"API Key 接入"，把 Key 粘贴进来，等它验证。
6. 验证通过会弹出"本机远程控制"的确认框，点"同意并开始连接到桌面端"。
7. 打开 Claude 桌面端，软件会自动把它调起来；左下方显示已换成 SafeCode 的网关，此时发消息就走这条链路了。

## 网关里的两个保护开关

作者在"管理网关"里做了两个功能，都指向同一个目的——降低账号被风控的概率。

**前置审查**：请求在发往 Claude 之前先过一遍，会被拦的内容直接拦下来，不发出。作者的说法是"防止封号的问题"。素材未说明审查依据什么规则、误拦了怎么放行。

**API 排队**：当你创建了多个 API 时，一个 API 的任务还没完成，另一个不能插队。作者给出的理由是防止多并发带来的账号风险。素材未说明并发上限、排队超时或任务失败后的重试行为。

## 接入之后能看到什么

主界面可以在多个 Key 之间切换，并给出三类读数：API Key 的余额、订阅账户的额度、上下文用量。接入状态显示"Claude 已连接"，同时记录本次接入时长——画面 OCR 读到过 5 分 6 秒和 6 分 4 秒两个值，画面 OCR，待确认。演示中用一句"现在北京时间几点了"验证链路，作者说两三秒就接取任务并返回。模型名在 OCR 里只到 `claude-s…` 就被截断，具体版本待确认。

## 限制

- 硬门槛是订阅：必须有 Pro / Max / Ultra 账户，桌面端才可用；免费账户不在讨论范围内。
- 账号风险客观存在，且作者自己也在用前置审查和并发排队来规避——这恰恰说明这条路径不是零风险的。素材未给出任何官方态度、风控命中率或长期稳定性数据。
- 链路依赖隧道。OCR 里出现过"正在等待新隧道""打开远程桌面"，说明连接状态会变化；断线重连、VPS 掉线时本机怎么处理，素材未说明。
- 体验类说法（两三秒接取完成、粉丝群第二个群已一千多人"稳定地用上"、本期"全程无广"）均为作者称，没有可核验的数据。
- 演示中的 Key、设备标识 `mac-bc8cefaa6deab3…` 与接入时长都是演示值，不要照用；仓库地址与网盘链接取自素材给出的视频简介。
