import fs from 'node:fs'
import path from 'node:path'
const vault = path.resolve('D:/Develop/margin/src-tauri/target/debug/sample-vault')
const dir = path.join(vault, '开发测试')
for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
  if (entry.isDirectory() && entry.name.startsWith('_抖动回归-')) {
    const p = path.join(dir, entry.name)
    if (!p.startsWith(vault + path.sep)) throw new Error('outside vault')
    fs.rmSync(p, { recursive: true, force: true })
    console.log('removed', p)
  }
}
