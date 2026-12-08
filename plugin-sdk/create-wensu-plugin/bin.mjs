#!/usr/bin/env node
import crypto from 'node:crypto'
import fs from 'node:fs'
import path from 'node:path'
import process from 'node:process'
import { spawnSync } from 'node:child_process'
import { fileURLToPath } from 'node:url'

const here = path.dirname(fileURLToPath(import.meta.url))
const templateDir = path.join(here, 'template')
const sdkPath = [path.join(here, '..', 'wensu-pane.ts'), path.join(here, 'sdk', 'wensu-pane.ts')].find(fs.existsSync)
const mockPath = [path.join(here, '..', 'wensu-pane-mock.ts'), path.join(here, 'sdk', 'wensu-pane-mock.ts')].find(fs.existsSync)
const fixturesPath = [path.join(here, '..', 'fixtures'), path.join(here, 'sdk', 'fixtures')].find(fs.existsSync)

function usage() {
  console.log(`Usage: create-wensu-plugin <target-dir> [options]

Options:
  --id=<id>              Plugin id (default: <folder>.workbench)
  --name=<name>          Display name (default: folder name)
  --author=<author>      Author shown in the plugin page
  --description=<text>   Short description
  --force                Replace a non-empty target directory
  --install              Run npm install after generating
  --help                 Show this message`)
}

function fail(message) {
  console.error(`create-wensu-plugin: ${message}`)
  process.exit(1)
}

function takeValue(args, index, key) {
  const arg = args[index]
  if (arg.startsWith(`--${key}=`)) return { value: arg.slice(key.length + 3), next: index }
  if (arg === `--${key}`) {
    const value = args[index + 1]
    if (!value || value.startsWith('--')) fail(`--${key} requires a value`)
    return { value, next: index + 1 }
  }
  return null
}

const args = process.argv.slice(2)
if (args.includes('--help') || args.includes('-h') || args.length === 0) {
  usage()
  process.exit(args.length === 0 ? 1 : 0)
}

let targetArg = ''
const options = { force: false, install: false }
for (let i = 0; i < args.length; i += 1) {
  const arg = args[i]
  if (!arg.startsWith('--')) {
    if (targetArg) fail('only one target directory is allowed')
    targetArg = arg
    continue
  }
  if (arg === '--force') { options.force = true; continue }
  if (arg === '--install') { options.install = true; continue }
  if (arg === '--help' || arg === '-h') { usage(); process.exit(0) }
  let matched = false
  for (const key of ['id', 'name', 'author', 'description']) {
    const found = takeValue(args, i, key)
    if (found) { options[key] = found.value; i = found.next; matched = true; break }
  }
  if (!matched) fail(`unknown option: ${arg}`)
}
if (!targetArg) fail('target directory is required; run with --help for usage')

const target = path.resolve(targetArg)
if (target === path.parse(target).root || target === process.cwd()) fail('refusing to generate into the current/root directory')
const folder = path.basename(target)
const packageName = folder.toLowerCase().replace(/[^a-z0-9._-]+/g, '-').replace(/^[^a-z0-9]+|[^a-z0-9]+$/g, '') || 'wensu-plugin'
const displayName = (options.name || folder).trim()
const pluginId = (options.id || `${packageName}.workbench`).trim()
const description = (options.description || `A Wensu panel plugin called ${displayName}.`).trim()
const author = (options.author || '').trim()

if (!/^[a-z0-9][a-z0-9._-]{1,63}$/.test(pluginId)) fail('id must be 2-64 chars, start with a lowercase letter or digit, and only use a-z 0-9 . _ -')
if (!displayName || displayName.length > 60) fail('name must be 1-60 characters')
for (const [key, value] of Object.entries({ name: displayName, description, author })) {
  if (/[\r\n<>"]/.test(value)) fail(`${key} must be a single line without <, > or double quotes`)
}
if (!sdkPath) fail('wensu-pane.ts was not found; keep this generator inside the margin repo or bundle sdk/wensu-pane.ts')
if (!mockPath || !fixturesPath) fail('wensu-pane-mock.ts or fixtures/ was not found')

if (fs.existsSync(target)) {
  const entries = fs.readdirSync(target)
  if (entries.length > 0 && !options.force) fail(`${target} is not empty; pass --force to replace it`)
  if (entries.length > 0) fs.rmSync(target, { recursive: true, force: true })
}
fs.mkdirSync(target, { recursive: true })

const tokens = {
  '{{PLUGIN_ID}}': pluginId,
  '{{PACKAGE_NAME}}': packageName,
  '{{PLUGIN_NAME}}': displayName,
  '{{DESCRIPTION}}': description,
  '{{AUTHOR}}': author,
}

function copyTemplate(from, to) {
  for (const entry of fs.readdirSync(from, { withFileTypes: true })) {
    const source = path.join(from, entry.name)
    const dest = path.join(to, entry.name)
    if (entry.isDirectory()) {
      fs.mkdirSync(dest, { recursive: true })
      copyTemplate(source, dest)
      continue
    }
    let text = fs.readFileSync(source, 'utf8')
    for (const [token, value] of Object.entries(tokens)) text = text.split(token).join(value)
    fs.writeFileSync(dest, text, 'utf8')
  }
}
copyTemplate(templateDir, target)

const sdkText = fs.readFileSync(sdkPath, 'utf8')
const sdkVersion = sdkText.match(/export const SDK_VERSION = '([^']+)'/)?.[1]
if (!sdkVersion) fail('wensu-pane.ts has no SDK_VERSION')
fs.mkdirSync(path.join(target, 'src', 'lib'), { recursive: true })
fs.writeFileSync(path.join(target, 'src', 'lib', 'wensu-pane.ts'), sdkText, 'utf8')
fs.copyFileSync(mockPath, path.join(target, 'src', 'lib', 'wensu-pane-mock.ts'))
fs.cpSync(fixturesPath, path.join(target, 'src', 'lib', 'fixtures'), { recursive: true })
const sha256 = crypto.createHash('sha256').update(sdkText).digest('hex')
fs.writeFileSync(path.join(target, 'sdk.lock.json'), JSON.stringify({
  version: sdkVersion,
  sha256,
  source: 'margin/plugin-sdk/wensu-pane.ts',
}, null, 2) + '\n', 'utf8')

console.log(`Created ${displayName} (${pluginId}) at ${target}`)
console.log(`SDK ${sdkVersion} · ${sha256.slice(0, 12)}`)
if (options.install) {
  const command = process.platform === 'win32' ? 'npm.cmd' : 'npm'
  const result = spawnSync(command, ['install'], { cwd: target, stdio: 'inherit', shell: process.platform === 'win32' })
  if (result.status !== 0) fail('npm install failed')
}
console.log('')
console.log('Next:')
console.log(`  cd "${target}"`)
if (!options.install) console.log('  npm install')
console.log('  npm run verify')
console.log('  npm run dev')
console.log('')
console.log('Debug host: add "devPaneUrl": "http://127.0.0.1:3944" to panels[0] in plugin/plugin.json,')
console.log('install once with npm run install:local, then open the panel. Release builds ignore it.')
