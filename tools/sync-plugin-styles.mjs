// Keeps the shared workbench control layer identical across plugin repositories,
// the scaffold template and the example panel.
//
//   node tools/sync-plugin-styles.mjs           copy CSS + checker + lock
//   node tools/sync-plugin-styles.mjs --check   fail on drift (CI / release)
//
// Source of truth: plugin-sdk/workbench-base.css. The main application imports
// the same file, so host chrome and iframe controls cannot silently diverge.

import crypto from 'node:crypto'
import fs from 'node:fs'
import path from 'node:path'
import process from 'node:process'

const root = path.resolve(import.meta.dirname, '..')
const source = path.join(root, 'plugin-sdk', 'workbench-base.css')
const checkerSource = path.join(root, 'plugin-sdk', 'check-workbench-style.mjs')
const reposRoot = path.resolve(process.env.PLUGIN_REPOS_ROOT || path.join(root, '..'))
const check = process.argv.includes('--check')
const onlyArg = process.argv.find((arg) => arg.startsWith('--only='))
const only = onlyArg ? onlyArg.slice('--only='.length).split(',').map((item) => item.trim()).filter(Boolean) : []
const REPOS = ['weekpane', 'resourcepane', 'commonpages', 'gitpane', 'groupferry-pane', 'packrunner', 'biliwatch']
  .filter((name) => !only.length || only.includes(name))
const LOCAL_TARGETS = [
  { name: 'plugin-template', repo: path.join(root, 'plugin-sdk', 'create-wensu-plugin', 'template') },
  { name: 'plugin-example', repo: path.join(root, 'plugin-sdk', 'examples', 'example.workbench') },
].filter((item) => !only.length || only.includes(item.name))
const TARGETS = [
  ...REPOS.map((name) => ({ name, repo: path.join(reposRoot, name) })),
  ...LOCAL_TARGETS,
]

// Normalize line endings so a CRLF checkout and an LF checkout hash the same.
const sourceText = fs.readFileSync(source, 'utf8').replace(/\r\n/g, '\n')
const checkerText = fs.readFileSync(checkerSource, 'utf8')
const sha256 = crypto.createHash('sha256').update(sourceText).digest('hex')
const lock = { source: 'margin/plugin-sdk/workbench-base.css', sha256 }

let failed = 0
for (const { name, repo } of TARGETS) {
  const target = path.join(repo, 'src', 'styles', 'workbench-base.css')
  const lockPath = path.join(repo, 'workbench-style.lock.json')
  const checkerPath = path.join(repo, 'tools', 'check-workbench-style.mjs')

  if (!fs.existsSync(repo)) {
    console.error(`sync-styles: repository not found: ${repo}`)
    failed += 1
    continue
  }

  if (check) {
    const problems = []
    if (!fs.existsSync(target)) {
      problems.push('src/styles/workbench-base.css is missing')
    } else {
      const targetText = fs.readFileSync(target, 'utf8').replace(/\r\n/g, '\n')
      const actual = crypto.createHash('sha256').update(targetText).digest('hex')
      if (actual !== sha256) problems.push(`style bytes differ (expected ${sha256.slice(0, 12)}, got ${actual.slice(0, 12)})`)
    }
    if (!fs.existsSync(lockPath)) {
      problems.push('workbench-style.lock.json is missing')
    } else {
      const current = JSON.parse(fs.readFileSync(lockPath, 'utf8'))
      if (current.sha256 !== sha256) {
        problems.push(`workbench-style.lock.json is ${String(current.sha256).slice(0, 12)}, expected ${sha256.slice(0, 12)}`)
      }
    }
    const installedChecker = fs.existsSync(checkerPath)
      ? fs.readFileSync(checkerPath, 'utf8').replace(/\r\n/g, '\n')
      : null
    if (installedChecker !== checkerText) {
      problems.push('tools/check-workbench-style.mjs is missing or stale')
    }
    const pkgPath = path.join(repo, 'package.json')
    if (fs.existsSync(pkgPath)) {
      const scripts = JSON.parse(fs.readFileSync(pkgPath, 'utf8')).scripts || {}
      if (!scripts['styles:check']) problems.push('package.json has no styles:check script')
    }
    if (problems.length) {
      failed += 1
      console.error(`sync-styles: ${name} is out of sync:\n  - ${problems.join('\n  - ')}`)
    } else {
      console.log(`sync-styles: ${name} ok (${sha256.slice(0, 12)})`)
    }
    continue
  }

  fs.mkdirSync(path.dirname(target), { recursive: true })
  fs.mkdirSync(path.dirname(checkerPath), { recursive: true })
  fs.copyFileSync(source, target)
  fs.copyFileSync(checkerSource, checkerPath)
  fs.writeFileSync(lockPath, `${JSON.stringify(lock, null, 2)}\n`)
  console.log(`sync-styles: ${name} <- ${sha256.slice(0, 12)}`)
}

if (failed) {
  console.error(`sync-styles: ${failed} target(s) out of sync; run \`npm run styles:sync\` in the main app`)
  process.exit(1)
}
