import assert from 'node:assert/strict'
import crypto from 'node:crypto'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { spawnSync } from 'node:child_process'

const here = path.dirname(new URL(import.meta.url).pathname.replace(/^\/([A-Za-z]:)/, '$1'))
const temp = fs.mkdtempSync(path.join(os.tmpdir(), 'wensu-scaffold-'))
const target = path.join(temp, 'My Plugin')
const result = spawnSync(process.execPath, [path.join(here, 'bin.mjs'), target, '--id=test.scaffold', '--name=Scaffold Test', '--author=Tester'], { encoding: 'utf8' })
assert.equal(result.status, 0, result.stderr || result.stdout)
const manifest = JSON.parse(fs.readFileSync(path.join(target, 'plugin', 'plugin.json'), 'utf8'))
const pkg = JSON.parse(fs.readFileSync(path.join(target, 'package.json'), 'utf8'))
const lock = JSON.parse(fs.readFileSync(path.join(target, 'sdk.lock.json'), 'utf8'))
const sdk = fs.readFileSync(path.join(target, 'src', 'lib', 'wensu-pane.ts'), 'utf8')
assert.equal(manifest.id, 'test.scaffold')
assert.equal(manifest.name, 'Scaffold Test')
assert.equal(manifest.author, 'Tester')
assert.equal(pkg.name, 'my-plugin')
assert.equal(manifest.version, pkg.version)
assert.equal(lock.version, sdk.match(/export const SDK_VERSION = '([^']+)'/)?.[1])
assert.equal(lock.sha256, crypto.createHash('sha256').update(sdk).digest('hex'))
assert.ok(fs.existsSync(path.join(target, 'src', 'App.tsx')))
assert.ok(fs.existsSync(path.join(target, 'tools', 'verify.mjs')))
assert.ok(fs.existsSync(path.join(target, 'src', 'lib', 'wensu-pane-mock.ts')))
assert.ok(fs.existsSync(path.join(target, 'src', 'lib', 'fixtures', 'gitpane.ts')))
assert.ok(fs.existsSync(path.join(target, 'src', 'lib', 'fixtures', 'weekpane.ts')))
assert.ok(fs.existsSync(path.join(target, 'src', 'lib', 'fixtures', 'resourcepane.ts')))
fs.rmSync(temp, { recursive: true, force: true })
console.log('scaffold test ok')
