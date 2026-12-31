// Keeps the shared panel SDK identical across plugin repositories.
//
//   node tools/sync-plugin-sdk.mjs           copy + write sdk.lock.json
//   node tools/sync-plugin-sdk.mjs --check   fail on drift (CI / release gate)
//
// The sibling checkout root defaults to the parent of this repository
// (D:\Develop), so `D:\Develop\margin` + `D:\Develop\weekpane` work out of the
// box. Set PLUGIN_REPOS_ROOT to point somewhere else.
//
// CommonPages is intentionally not listed: it has a hand-written transport
// with no capability RPC and does not import wensu-pane.ts yet. Add it only
// after it actually consumes the shared SDK.

import crypto from 'node:crypto'
import fs from 'node:fs'
import path from 'node:path'
import process from 'node:process'

const root = path.resolve(import.meta.dirname, '..')
const source = path.join(root, 'plugin-sdk', 'wensu-pane.ts')
const reposRoot = path.resolve(process.env.PLUGIN_REPOS_ROOT || path.join(root, '..'))
const check = process.argv.includes('--check')
const onlyArg = process.argv.find((arg) => arg.startsWith('--only='))
const only = onlyArg ? onlyArg.slice('--only='.length).split(',').map((item) => item.trim()).filter(Boolean) : []
const REPOS = ['gitpane', 'resourcepane', 'weekpane', 'packrunner', 'groupferry-pane']
  .filter((name) => !only.length || only.includes(name))
const LOCAL_TARGETS = [
  { name: 'plugin-example', repo: path.join(root, 'plugin-sdk', 'examples', 'example.workbench') },
].filter((item) => !only.length || only.includes(item.name))
const TARGETS = [
  ...REPOS.map((name) => ({ name, repo: path.join(reposRoot, name) })),
  ...LOCAL_TARGETS,
]

const sourceText = fs.readFileSync(source, 'utf8')
const versionMatch = sourceText.match(/export const SDK_VERSION = '([^']+)'/)
if (!versionMatch) {
  console.error('sync-sdk: wensu-pane.ts is missing `export const SDK_VERSION`')
  process.exit(1)
}
const version = versionMatch[1]
const sha256 = crypto.createHash('sha256').update(sourceText).digest('hex')
const lock = { version, sha256, source: 'margin/plugin-sdk/wensu-pane.ts' }

let failed = 0
for (const { name, repo } of TARGETS) {
  const target = path.join(repo, 'src', 'lib', 'wensu-pane.ts')
  const lockPath = path.join(repo, 'sdk.lock.json')
  if (!fs.existsSync(repo)) {
    console.error(`sync-sdk: repository not found: ${repo}`)
    failed += 1
    continue
  }
  if (check) {
    const problems = []
    if (!fs.existsSync(target)) {
      problems.push('src/lib/wensu-pane.ts is missing')
    } else {
      const actual = crypto.createHash('sha256').update(fs.readFileSync(target, 'utf8')).digest('hex')
      if (actual !== sha256) problems.push(`SDK bytes differ (expected ${sha256.slice(0, 12)}, got ${actual.slice(0, 12)})`)
      const copyVersion = fs.readFileSync(target, 'utf8').match(/export const SDK_VERSION = '([^']+)'/)?.[1]
      if (copyVersion !== version) problems.push(`SDK_VERSION is ${copyVersion ?? 'missing'}, expected ${version}`)
    }
    if (!fs.existsSync(lockPath)) {
      problems.push('sdk.lock.json is missing')
    } else {
      const current = JSON.parse(fs.readFileSync(lockPath, 'utf8'))
      if (current.version !== version || current.sha256 !== sha256) {
        problems.push(`sdk.lock.json is ${current.version}/${String(current.sha256).slice(0, 12)}, expected ${version}/${sha256.slice(0, 12)}`)
      }
    }
    if (problems.length) {
      failed += 1
      console.error(`sync-sdk: ${name} is out of sync:\n  - ${problems.join('\n  - ')}`)
    } else {
      console.log(`sync-sdk: ${name} ok (SDK ${version}, ${sha256.slice(0, 12)})`)
    }
    continue
  }
  fs.mkdirSync(path.dirname(target), { recursive: true })
  fs.copyFileSync(source, target)
  fs.writeFileSync(lockPath, `${JSON.stringify(lock, null, 2)}\n`)
  console.log(`sync-sdk: ${name} <- SDK ${version} (${sha256.slice(0, 12)})`)
}

if (failed) {
  console.error(`sync-sdk: ${failed} repository/repositories out of sync; run \`npm run sdk:sync\` in margin`)
  process.exit(1)
}
