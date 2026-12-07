import fs from 'node:fs'
const nl = '\r\n'
let log = fs.readFileSync('docs/experiment-log.txt', 'utf8')
const oldLog = '- **发现 2（专业缩写）**：ASR 把 `VLOC` 写成 `VLOCC`，模型在正文括注“转写如此”。在内置词表新增歧义词条 `VLOC`（alias `VLOCC`，上下文 散货/矿砂/巨无霸/油轮），P326 的 material 已校正，正文不再带括注。单测 `normalizes_shipping_acronym_with_context`。'
if (log.includes(oldLog) && !log.includes('术语变更记录的 context')) {
  log = log.replace(oldLog, oldLog + ' 顺带修了 `TermChange.context` 永远取文本开头的问题：现在记录命中位置的前后窗口，任务详情不再显示无关的“今天又学到新东西了啊”。')
}
fs.writeFileSync('docs/experiment-log.txt', log)
let h = fs.readFileSync('docs/HANDOFF.md', 'utf8')
const oldH = '内置词表新增带上下文的 `VLOC` 词条，P326 已校正且不再带括注。'
if (h.includes(oldH) && !h.includes('术语变更记录')) {
  h = h.replace(oldH, oldH + '同时修正术语变更记录的 `context` 永远取文首的问题，现在记录命中位置的前后窗口。')
}
fs.writeFileSync('docs/HANDOFF.md', h)
console.log('docs updated')
