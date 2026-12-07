import fs from 'node:fs'
const path = 'src-tauri/src/production/engine_mode.rs'
let s = fs.readFileSync(path, 'utf8')
const anchor = '第一行 # 标题写这篇笔记的判断或发现，不要照抄视频标题里的感叹、悬念、“逆天/打脸/保姆级/太…了”等标题党措辞。'
if (!s.includes(anchor)) throw new Error('title anchor missing')
if (!s.includes('不要用“作者认为”')) {
  s = s.replace(anchor, '第一行 # 标题写这篇笔记的判断或发现，标题要一句能独立成立，不要用“作者认为”“不必再评”这类评论口吻开头，也不要用冒号把一串证据堆在标题里；不要照抄视频标题里的感叹、悬念、“逆天/打脸/保姆级/太…了”等标题党措辞。')
}
fs.writeFileSync(path, s)
console.log('engine_mode patched')
