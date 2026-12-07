import fs from 'node:fs'
const dir = 'src-tauri/target/debug/sample-vault/更新待审'
const f = fs.readdirSync(dir).find((x) => x.startsWith('螺旋桨仿生'))
const t = fs.readFileSync(`${dir}/${f}`, 'utf8')
for (const key of ['适合哪些', '进坞', '集装箱']) {
  const i = t.indexOf(key)
  if (i >= 0) { console.log('---', key, '---'); console.log(t.slice(Math.max(0, i - 300), i + 700)); break }
}
