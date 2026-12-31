import assert from 'node:assert/strict'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { pathToFileURL } from 'node:url'
import { build } from 'esbuild'

const root = path.resolve(import.meta.dirname, '..', '..')
const entry = path.join(root, 'plugin-sdk', 'wensu-pane-mock.ts')
const outfile = path.join(os.tmpdir(), `wensu-pane-mock-${process.pid}.mjs`)

await build({ entryPoints: [entry], bundle: true, format: 'esm', platform: 'neutral', outfile, logLevel: 'silent' })
const mod = await import(`${pathToFileURL(outfile).href}?v=${Date.now()}`)
const pane = mod.createMockPaneClient({ latencyMs: 0 })

assert.equal(typeof pane.markPainted, 'function')
assert.equal(typeof pane.markHydrated, 'function')
assert.equal(pane.markPainted(), undefined)
assert.equal(pane.markHydrated(), undefined)

assert.equal((await pane.ready()).theme, 'neutral')
assert.equal((await pane.call('git.read', 'listRepos')).length, 3)
assert.equal((await pane.call('git.read', 'status', { id: 'plugin-demo' })).id, 'plugin-demo')
assert.equal((await pane.call('git.read', 'log'))[0].shortHash, 'c41d9a7')
assert.equal((await pane.call('git.read', 'branches')).length, 5)
assert.ok((await pane.call('git.read', 'diff', { path: 'src/App.tsx' })).patch.includes('diff --git'))
assert.equal((await pane.call('git.read', 'commitFiles')).length, 3)
assert.equal((await pane.call('git.write', 'fetch')).ok, true)

assert.equal((await pane.call('week.read', 'inspect')).name, 'margin')
assert.equal((await pane.call('week.read', 'scan', { author: 'Second' })).commits.length, 1)
assert.equal((await pane.call('week.read', 'listReports')).length, 1)
assert.equal((await pane.call('week.read', 'loadReport', { id: 'wr-fixture' })).scan.commits.length, 3)
assert.equal((await pane.call('week.read', 'deleteReport', { id: 'wr-fixture' })), true)

const stages = []
const generated = await pane.call('week.ai', 'generate', {}, { onProgress: (stage) => stages.push(stage.percent) })
assert.equal(generated.report.title, 'margin 工作周报')
assert.equal(stages.at(-1), 100)

const controller = new AbortController()
const pending = pane.call('week.ai', 'generate', {}, { signal: controller.signal })
setTimeout(() => controller.abort(), 10)
await assert.rejects(pending, /已取消/)

assert.equal((await pane.call('resource.read', 'snapshot')).processes.length, 6)
assert.equal((await pane.call('resource.read', 'metricsSummary')).length, 2)
assert.equal((await pane.call('resource.read', 'metricsRecent', { limit: 1 })).length, 1)
assert.equal((await pane.call('resource.read', 'panelSummary')).length, 1)
assert.equal((await pane.call('resource.read', 'panelRecent', { limit: 1 })).length, 1)
assert.equal((await pane.call('resource.read', 'plugins')).length, 3)
assert.equal((await pane.call('resource.write', 'baseline')).bootMs, 6)
assert.equal((await pane.call('resource.write', 'benchmark', { rounds: 2 })).done, 4)

let themeEvents = 0
const stopTheme = pane.onTheme(() => { themeEvents += 1 })
pane.setTheme({ theme: 'paper', mode: 'dark', tokens: { '--blue': '#123456' } })
assert.equal(themeEvents, 2)
stopTheme()

let active = true
const stopActive = pane.onActive((next) => { active = next })
pane.setActive(false)
assert.equal(active, false)
stopActive()

assert.equal(await pane.storage.get('missing'), null)
await pane.storage.set('note', 'hello')
assert.equal(await pane.storage.get('note'), 'hello')
await pane.browser.open('https://example.com')

await assert.rejects(pane.call('git.read', 'nope'), /mock 不支持/)

fs.rmSync(outfile, { force: true })
console.log('mock smoke ok: git/week/resource fixtures and cancellation')
