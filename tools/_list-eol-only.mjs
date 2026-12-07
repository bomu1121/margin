import { execSync } from 'node:child_process'
const out = execSync('git status --porcelain=v2', { encoding: 'utf8' })
const same = []
for (const line of out.split(/\r?\n/)) {
  const m = line.match(/^1 \.M N\.\.\. \d+ \d+ \d+ ([0-9a-f]+) ([0-9a-f]+) (.+)$/)
  if (m && m[1] === m[2]) same.push(m[3])
}
console.log(JSON.stringify(same, null, 1))
