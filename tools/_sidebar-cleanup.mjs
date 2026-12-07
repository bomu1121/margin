import fs from 'node:fs'
import path from 'node:path'
import { connectCdp } from './lib/cdp.mjs'
const cdp = await connectCdp(9222)
await cdp.evaluate(`document.querySelector('.confirm .cancel')?.click()`)
await new Promise(r => setTimeout(r, 300))
const left = await cdp.evaluate(`document.querySelectorAll('.confirm').length`)
console.log('confirms-left', left)
cdp.close()
const vault = path.resolve('D:/Develop/margin/src-tauri/target/debug/sample-vault')
const targets = [
  path.join(vault, '开发测试', '_删除探针'),
  path.join(vault, '开发测试', '_抖动回归-20261206151926'),
]
const trash = path.join(vault, '.trash')
for (const name of ['20261206-131528-dff933', '20261206-131554-61478a', '20261206-131612-8c32c3']) {
  targets.push(path.join(trash, name))
}
for (const p of targets) {
  const resolved = path.resolve(p)
  if (!resolved.startsWith(vault + path.sep)) throw new Error('outside vault: ' + resolved)
  if (fs.existsSync(resolved)) {
    fs.rmSync(resolved, { recursive: true, force: true })
    console.log('removed', resolved)
  } else {
    console.log('absent', resolved)
  }
}
for (const entry of fs.readdirSync(path.join(vault, '开发测试'), { withFileTypes: true })) {
  if (entry.isDirectory() && entry.name.startsWith('_抖动回归-')) {
    const p = path.join(vault, '开发测试', entry.name)
    fs.rmSync(p, { recursive: true, force: true })
    console.log('removed stale fixture', p)
  }
}
