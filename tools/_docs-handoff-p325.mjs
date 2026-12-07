import fs from 'node:fs'
const path = 'docs/HANDOFF.md'
let s = fs.readFileSync(path, 'utf8')
const nl = s.includes('\r\n') ? '\r\n' : '\n'
const anchor = '## 1. 当前状态' + nl + nl
if (!s.includes(anchor)) throw new Error('anchor missing')
const bullet = '- **P325–P327 窄栏排版、VLOC 词表与标题口吻（2026-12-03）**：用 10 条旧笔记视频复跑（嘉靖、王安石、十米螺旋桨、高市早苗、Office 365 故障、刘秀、孙权/周瑜、蒋方舟、ClaudeVPS），**10/10 success**，合计约 **¥1.27**。发现并修掉三处：①三列表格在 1024/760 窄栏把“尚不适合”挤成两行；`SHARED_STYLE` 现在禁止三列以上表格，长说明改列表，P326 同一条已改成行文。②ASR 把 `VLOC` 写成 `VLOCC`，模型在正文括注“转写如此”；内置词表新增带上下文的 `VLOC` 词条，P326 已校正且不再带括注。③刘秀旧稿标题用“作者认为……”“不必再评：……”的评论口吻；`AI_NOTE_BRIEF` 现在要求标题一句独立成立、不用这类开头、不用冒号堆证据，P326 标题改为直接判断。**验证**：`cargo test --lib production::` **241 passed / 0 failed / 6 ignored**；P326 三项均用真实视频复跑验证。**边界**：王安石“苏轼上表”无书名仍是待查；现代评论不联网补源；未改制作页信息架构与小图谱样式；`更新待审/` 保留副本。' + nl
s = s.replace(anchor, anchor + bullet)
fs.writeFileSync(path, s)
console.log('handoff updated')
