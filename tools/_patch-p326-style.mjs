import fs from 'node:fs'
const path = 'src-tauri/src/production/prompts.rs'
let s = fs.readFileSync(path, 'utf8')
const anchor = '无法确定具体所指、且会影响事实的专名，才保留原样，用一次最短括注“（转写如此）”，同一处不要反复标注；不要猜测补全具体型号、公司名或人名。'
if (!s.includes(anchor)) throw new Error('style anchor missing')
if (!s.includes('阅读区是窄栏')) {
  s = s.replace(anchor, anchor + '阅读区是窄栏：不要写三列以上的表格；两列表格只放短条目，单元格里超过约 20 字的说明改用列表。')
}
fs.writeFileSync(path, s)
console.log('prompts patched')
