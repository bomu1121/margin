#!/usr/bin/env node
// Probe the installed Codex desktop shell for geometry and scrollbar tokens.
//
// This intentionally reads only CSS custom properties and scrollbar rules from
// app.asar. It does not extract components, JavaScript, or business source.
// Zero dependencies: app.asar is a small header + concatenated file payload.
//
// usage:
//   node tools/probe-codex-shell.mjs
//   node tools/probe-codex-shell.mjs --json
//   node tools/probe-codex-shell.mjs --out docs/codex-shell.local.json
//   node tools/probe-codex-shell.mjs --diff docs/codex-shell-baseline.json
//   node tools/probe-codex-shell.mjs --asar "C:\\path\\to\\app.asar"

import { execFileSync } from 'node:child_process'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'

const args = parseArgs(process.argv.slice(2))
if (args.help) {
  console.log(`Probe the installed Codex shell CSS tokens.

  --asar <path>   read a specific app.asar (also CODEX_ASAR)
  --json          print machine-readable JSON
  --out <path>    write JSON to a file
  --diff <path>   compare against a recorded baseline
  --strict        exit 1 when --diff finds changes
  --match <regex> only report variable names matching this regex
  --rules <regex> also dump CSS rules whose selector matches this regex
  --compact       omit CSS path list and most scrollbar rules
  --list          list archive paths (and extension counts)
  --all           list discovered installs and exit
  --help          show this help`)
  process.exit(0)
}

const INTEREST = [
  '--app-shell',
  '--codex-ui',
  '--scrollbar',
  '--alpha-',
  '--titlebar',
  '--navigation-rail',
  '--trailing-sidebar',
  '--left-panel',
  '--main-surface',
  '--sidebar-width',
  '--shell-',
]

const RULE_KEYS = new Set([
  'scrollbar-width',
  'scrollbar-color',
  'scrollbar-gutter',
  'width',
  'height',
  'min-width',
  'min-height',
  'background',
  'background-color',
  'border-radius',
  'opacity',
  'color',
  'transition',
])

const installs = discoverInstalls()
if (!installs.length) {
  console.error('No Codex installation found.')
  console.error('Pass --asar <app.asar>, set CODEX_ASAR, or install the Codex desktop app.')
  process.exit(2)
}

if (args.all) {
  for (const item of installs) console.log(`${item.version}\t${item.asar}`)
  process.exit(0)
}

const chosen = args.asar
  ? { asar: path.resolve(args.asar), version: versionFromPath(args.asar) }
  : installs[0]

const diffBaseline = args.diff ? JSON.parse(fs.readFileSync(args.diff, 'utf8')) : null

if (!fs.existsSync(chosen.asar)) {
  console.error(`app.asar not found: ${chosen.asar}`)
  process.exit(2)
}

let probe
try {
  probe = probeAsar(chosen)
} catch (error) {
  console.error(`Could not read ${chosen.asar}`)
  console.error(error instanceof Error ? error.message : String(error))
  process.exit(2)
}

if (args.diff) {
  const changed = diffVars(
    diffBaseline.resolvedAll ?? diffBaseline.resolved ?? diffBaseline.vars ?? {},
    probe.resolvedAll ?? probe.resolved ?? probe.vars,
  )
  if (!changed.length) {
    console.log(`No variable differences against ${args.diff}`)
  } else {
    console.log(`Differences against ${args.diff}:`)
    for (const line of changed) console.log(`  ${line}`)
  }
  if (args.strict && changed.length) process.exit(1)
  process.exit(0)
}

if (args.out) {
  fs.mkdirSync(path.dirname(path.resolve(args.out)), { recursive: true })
  fs.writeFileSync(path.resolve(args.out), `${JSON.stringify(probe, null, 2)}\n`)
}

if (args.json) {
  console.log(JSON.stringify(probe, null, 2))
} else {
  printSummary(probe)
}

function parseArgs(argv) {
  const out = { strict: false, all: false, json: false, help: false, list: false, compact: false }
  for (let i = 0; i < argv.length; i++) {
    const arg = argv[i]
    if (arg === '--help' || arg === '-h') out.help = true
    else if (arg === '--json') out.json = true
    else if (arg === '--strict') out.strict = true
    else if (arg === '--all') out.all = true
    else if (arg === '--list') out.list = true
    else if (arg === '--compact') out.compact = true
    else if (arg === '--match') out.match = argv[++i]
    else if (arg === '--rules') out.rules = argv[++i]
    else if (arg === '--asar') out.asar = argv[++i]
    else if (arg === '--out') out.out = argv[++i]
    else if (arg === '--diff') out.diff = argv[++i]
    else {
      console.error(`Unknown argument: ${arg}`)
      process.exit(2)
    }
  }
  if (!out.asar && process.env.CODEX_ASAR) out.asar = process.env.CODEX_ASAR
  return out
}

function discoverInstalls() {
  const found = new Map()
  const add = (asar, version, source) => {
    if (!asar || !fs.existsSync(asar)) return
    if (!found.has(asar)) found.set(asar, { asar, version: version || versionFromPath(asar) || 'unknown', source })
  }

  if (process.platform === 'win32') {
    for (const item of appxInstalls()) {
      add(path.join(item.location, 'app', 'resources', 'app.asar'), item.version, 'appx')
      add(path.join(item.location, 'resources', 'app.asar'), item.version, 'appx')
    }
    const local = process.env.LOCALAPPDATA
    if (local) {
      for (const rel of [
        ['Programs', 'Codex', 'resources', 'app.asar'],
        ['Programs', 'codex', 'resources', 'app.asar'],
        ['Codex', 'resources', 'app.asar'],
      ]) add(path.join(local, ...rel), null, 'local')
      const programs = path.join(local, 'Programs')
      for (const name of safeReaddir(programs)) {
        if (!/^codex/i.test(name)) continue
        const base = path.join(programs, name)
        add(path.join(base, 'resources', 'app.asar'), null, 'local')
        for (const child of safeReaddir(base)) {
          if (/^app-/i.test(child)) add(path.join(base, child, 'resources', 'app.asar'), null, 'local')
        }
      }
    }
  } else if (process.platform === 'darwin') {
    add('/Applications/Codex.app/Contents/Resources/app.asar', null, 'app-bundle')
    add(path.join(os.homedir(), 'Applications', 'Codex.app', 'Contents', 'Resources', 'app.asar'), null, 'app-bundle')
  } else {
    add('/opt/Codex/resources/app.asar', null, 'system')
    add('/usr/lib/codex/resources/app.asar', null, 'system')
    add('/usr/share/codex/resources/app.asar', null, 'system')
  }

  return [...found.values()].sort((a, b) => compareVersion(b.version, a.version))
}

function appxInstalls() {
  if (process.platform !== 'win32') return []
  try {
    const script = [
      "$ErrorActionPreference = 'Stop'",
      'Get-AppxPackage -Name OpenAI.Codex | Sort-Object Version -Descending |',
      "ForEach-Object { $_.InstallLocation + '|' + $_.Version }",
    ].join('\n')
    const output = execFileSync('powershell.exe', ['-NoProfile', '-NonInteractive', '-Command', script], {
      encoding: 'utf8',
      stdio: ['ignore', 'pipe', 'ignore'],
      timeout: 20000,
      windowsHide: true,
    })
    return output
      .split(/\r?\n/)
      .map((line) => line.trim())
      .filter(Boolean)
      .map((line) => {
        const [location, version] = line.split('|')
        return { location, version }
      })
      .filter((item) => item.location)
  } catch {
    return []
  }
}

function probeAsar(item) {
  const fd = fs.openSync(item.asar, 'r')
  try {
    const header = readHeader(fd)
    const files = [...walk(header.files)]
    if (args.list) {
      const counts = new Map()
      for (const file of files) {
        const ext = path.extname(file.rel).toLowerCase() || '(none)'
        counts.set(ext, (counts.get(ext) ?? 0) + 1)
      }
      for (const file of files.filter((entry) => entry.rel.endsWith('.css'))) console.log(`CSS  ${file.rel}`)
      console.log('Extensions:')
      for (const [ext, count] of [...counts.entries()].sort((a, b) => b[1] - a[1]).slice(0, 20)) {
        console.log(`  ${ext}\t${count}`)
      }
      console.log('Top level:')
      for (const name of Object.keys(header.files)) console.log(`  ${name}`)
      process.exit(0)
    }
    const packageEntry = files.find((file) => file.rel === 'package.json')
    let version = item.version
    if ((!version || version === 'unknown') && packageEntry) {
      try {
        version = JSON.parse(readEntry(fd, header.dataOffset, packageEntry.entry).toString('utf8')).version ?? version
      } catch {
        /* keep the path-derived version */
      }
    }

    const css = files.filter((file) => file.rel.endsWith('.css') && Number(file.entry.size) < 8 * 1024 * 1024)
    const vars = new Map()
    const scrollbarRules = []
    const layoutRules = []
    const layoutPattern = args.rules ? new RegExp(args.rules) : null
    let scanned = 0
    for (const file of css) {
      let text
      try {
        text = readEntry(fd, header.dataOffset, file.entry).toString('utf8')
      } catch {
        continue
      }
      scanned += text.length
      collectVars(text, vars)
      collectScrollbarRules(text, file.rel, scrollbarRules)
      if (layoutPattern) collectRules(text, file.rel, layoutPattern, layoutRules)
    }

    const baselineKeys = diffBaseline ? Object.keys(diffBaseline.resolvedAll ?? diffBaseline.vars ?? {}) : []
    const match = args.match
      ? new RegExp(args.match)
      : baselineKeys.length
        ? new RegExp(`^(${baselineKeys.map(escapeRegExp).join('|')})$`)
        : null
    const wanted = [...vars.keys()].filter((name) =>
      match ? match.test(name) : INTEREST.some((prefix) => name.startsWith(prefix)),
    )
    const outputVars = Object.fromEntries(
      wanted.map((name) => [name, [...vars.get(name).keys()]]).sort(([a], [b]) => a.localeCompare(b)),
    )
    const resolved = Object.fromEntries(
      wanted.map((name) => [name, resolveVar(name, vars)]).filter(([, value]) => value),
    )
    const resolvedAll = Object.fromEntries(
      wanted.map((name) => [name, resolveCandidates(name, vars)]).filter(([, values]) => values.length),
    )
    const keepRule = (rule) => args.compact
      ? /(^|[ .])scrollbar|webkit-scrollbar/.test(rule.selector)
      : true
    const rules = scrollbarRules.filter(keepRule)

    return {
      schemaVersion: 1,
      probedAt: new Date().toISOString(),
      platform: process.platform,
      arch: process.arch,
      version,
      asar: args.compact ? path.basename(item.asar) : item.asar,
      cssFiles: args.compact ? [] : css.map((file) => ({ path: file.rel, bytes: Number(file.entry.size) })),
      cssFileCount: css.length,
      scannedBytes: scanned,
      vars: outputVars,
      resolved,
      resolvedAll,
      scrollbarRules: args.compact ? rules.slice(0, 20) : rules,
      rules: layoutRules.slice(0, 300),
    }
  } finally {
    fs.closeSync(fd)
  }
}

function readHeader(fd) {
  const head = Buffer.alloc(16)
  const read = fs.readSync(fd, head, 0, 16, 0)
  if (read !== 16) throw new Error('app.asar is shorter than its header')
  const headerSize = head.readUInt32LE(4)
  const jsonSize = head.readUInt32LE(12)
  if (!headerSize || headerSize > 256 * 1024 * 1024 || jsonSize <= 0 || jsonSize >= headerSize) {
    throw new Error(`unexpected asar header sizes: header=${headerSize} json=${jsonSize}`)
  }
  const json = Buffer.alloc(jsonSize)
  fs.readSync(fd, json, 0, jsonSize, 16)
  return {
    files: JSON.parse(json.toString('utf8')).files ?? {},
    dataOffset: 8 + headerSize,
  }
}

function* walk(node, prefix = '') {
  const entries = node.files ?? node
  for (const [name, entry] of Object.entries(entries ?? {})) {
    const rel = prefix ? `${prefix}/${name}` : name
    if (entry.files) yield* walk(entry, rel)
    else yield { rel, entry }
  }
}

function readEntry(fd, dataOffset, entry) {
  if (entry.unpacked) throw new Error('entry lives in app.asar.unpacked')
  const size = Number(entry.size)
  const offset = dataOffset + Number(entry.offset)
  if (!Number.isFinite(size) || !Number.isFinite(offset) || size < 0) throw new Error('invalid asar entry')
  const buf = Buffer.alloc(size)
  fs.readSync(fd, buf, 0, size, offset)
  return buf
}

function collectVars(css, vars) {
  const re = /(--[A-Za-z0-9_-]+)\s*:\s*([^;{}]+)/g
  for (const match of css.matchAll(re)) {
    const name = match[1]
    const value = match[2].trim().replace(/\s+/g, ' ').slice(0, 200)
    const values = vars.get(name) ?? new Map()
    values.set(value, (values.get(value) ?? 0) + 1)
    vars.set(name, values)
  }
}

function resolveVar(name, vars, seen = new Set()) {
  const candidates = resolveCandidates(name, vars, seen)
  return candidates[0] ?? null
}

function resolveCandidates(name, vars, seen = new Set()) {
  if (seen.has(name)) return []
  const values = vars.get(name)
  if (!values?.size) return []
  const nextSeen = new Set(seen)
  nextSeen.add(name)
  const results = new Map()
  let order = 0
  for (const [candidate, weight] of values) {
    const resolved = resolveValue(candidate, vars, nextSeen)
    if (resolved) results.set(resolved, { weight: (results.get(resolved)?.weight ?? 0) + weight, order: order++ })
  }
  return [...results.entries()]
    .sort((a, b) => b[1].weight - a[1].weight || b[1].order - a[1].order)
    .map(([value]) => value)
}

function resolveValue(candidate, vars, seen) {
  let value = candidate
  for (let i = 0; i < 24; i++) {
    let changed = false
    value = value.replace(/var\(\s*(--[A-Za-z0-9_-]+)\s*(?:,\s*([^()]*(?:\([^()]*\)[^()]*)*))?\)/g, (_, ref, fallback) => {
      changed = true
      return resolveVar(ref, vars, seen) ?? fallback ?? ''
    })
    if (!changed) break
  }
  value = evaluateCalc(value)
  return value.includes('var(') ? null : value.replace(/\s+/g, ' ').trim()
}

function evaluateCalc(value) {
  let out = value.trim()
  for (let i = 0; i < 12; i++) {
    const start = out.lastIndexOf('calc(')
    if (start < 0) break
    const end = matchingParen(out, start + 4)
    if (end < 0) break
    const inner = out.slice(start + 5, end)
    const result = evaluateExpression(inner)
    if (result == null) break
    out = `${out.slice(0, start)}${result}${out.slice(end + 1)}`
  }
  return out
}

function matchingParen(text, openIndex) {
  let depth = 0
  for (let i = openIndex; i < text.length; i++) {
    if (text[i] === '(') depth++
    else if (text[i] === ')') {
      depth--
      if (depth === 0) return i
    }
  }
  return -1
}

function evaluateExpression(expression) {
  // Viewport/font-relative units depend on runtime layout; keep the calc raw.
  if (/\d(?:vw|vh|vmin|vmax|dvh|svh|lvh|ch|ex)\b/.test(expression)) return null
  const tokens = expression.replace(/\s+/g, '').match(/\d*\.?\d+(?:px|rem|em|%)?|[-+*/()]/g)
  if (!tokens) return null
  let index = 0

  const parseFactor = () => {
    const token = tokens[index++]
    if (token === undefined) return null
    if (token === '-') {
      const value = parseFactor()
      return value == null ? null : { n: -value.n, unit: value.unit }
    }
    if (token === '(') {
      const value = parseSum()
      if (tokens[index] === ')') index++
      return value
    }
    const match = token.match(/^(\d*\.?\d+)(px|rem|em|%)?$/)
    if (!match) return null
    let n = Number(match[1])
    let unit = match[2] ?? ''
    if (unit === 'rem') {
      n *= 16
      unit = 'px'
    } else if (unit === 'em') {
      n *= 16
      unit = 'px'
    }
    return { n, unit }
  }

  const parseProduct = () => {
    let left = parseFactor()
    while (tokens[index] === '*' || tokens[index] === '/') {
      const op = tokens[index++]
      const right = parseFactor()
      if (!left || !right) return null
      if (op === '*') {
        if (left.unit && right.unit) return null
        left = { n: left.n * right.n, unit: left.unit || right.unit }
      } else {
        if (!right.n) return null
        left = { n: left.n / right.n, unit: left.unit }
      }
    }
    return left
  }

  const parseSum = () => {
    let left = parseProduct()
    while (tokens[index] === '+' || tokens[index] === '-') {
      const op = tokens[index++]
      const right = parseProduct()
      if (!left || !right) return null
      if (left.unit && right.unit && left.unit !== right.unit) return null
      left = {
        n: op === '+' ? left.n + right.n : left.n - right.n,
        unit: left.unit || right.unit,
      }
    }
    return left
  }

  const value = parseSum()
  if (!value || index !== tokens.length) return null
  const rounded = Number.isInteger(value.n) ? String(value.n) : String(Math.round(value.n * 1000) / 1000)
  return `${rounded}${value.unit}`
}

function collectScrollbarRules(css, file, rules) {
  const re = /([^{}]+)\{([^{}]*)\}/g
  for (const match of css.matchAll(re)) {
    const selector = match[1].replace(/\s+/g, ' ').trim().slice(0, 240)
    const body = match[2]
    if (!/scrollbar/.test(selector) && !/scrollbar-(?:width|color|gutter)/.test(body)) continue
    const decls = {}
    for (const part of body.split(';')) {
      const index = part.indexOf(':')
      if (index < 0) continue
      const key = part.slice(0, index).trim()
      if (!RULE_KEYS.has(key)) continue
      decls[key] = part.slice(index + 1).trim().replace(/\s+/g, ' ').slice(0, 200)
    }
    if (Object.keys(decls).length) rules.push({ file, selector, decls })
  }
}

function collectRules(css, file, pattern, rules) {
  if (rules.length >= 300) return
  const re = /([^{}]+)\{([^{}]*)\}/g
  for (const match of css.matchAll(re)) {
    const selector = match[1].replace(/\s+/g, ' ').trim().slice(0, 300)
    if (!selector || !pattern.test(selector)) continue
    const decls = {}
    for (const part of match[2].split(';')) {
      const index = part.indexOf(':')
      if (index < 0) continue
      const key = part.slice(0, index).trim()
      if (!key || key.startsWith('--')) continue
      decls[key] = part.slice(index + 1).trim().replace(/\s+/g, ' ').slice(0, 200)
      if (Object.keys(decls).length >= 24) break
    }
    if (Object.keys(decls).length) rules.push({ file, selector, decls })
    if (rules.length >= 300) return
  }
}

function versionFromPath(value) {
  const match = String(value).match(/OpenAI\.Codex_([^_\\/]+)/)
  return match ? match[1] : null
}

function compareVersion(a = '', b = '') {
  const pa = String(a).split('.').map(Number)
  const pb = String(b).split('.').map(Number)
  for (let i = 0; i < Math.max(pa.length, pb.length); i++) {
    const diff = (pa[i] || 0) - (pb[i] || 0)
    if (diff) return diff
  }
  return 0
}

function safeReaddir(dir) {
  try {
    return fs.readdirSync(dir, { withFileTypes: true }).filter((entry) => entry.isDirectory()).map((entry) => entry.name)
  } catch {
    return []
  }
}

function diffVars(baseline, current) {
  const lines = []
  for (const name of Object.keys(baseline).sort()) {
    const before = JSON.stringify(baseline[name] ?? null)
    const after = JSON.stringify(current[name] ?? null)
    if (before !== after) lines.push(`${name}: ${before} -> ${after}`)
  }
  return lines
}

function escapeRegExp(value) {
  return value.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
}

function printSummary(result) {
  const kb = Math.round(result.scannedBytes / 1024)
  console.log(`Codex shell probe  ${result.version}`)
  console.log(`asar: ${result.asar}`)
  console.log(`css: ${result.cssFileCount ?? result.cssFiles.length} files, ${kb} KB scanned`)
  console.log('')
  const names = Object.keys(result.vars)
  if (!names.length) {
    console.log('No shell/scrollbar variables matched. The build may have renamed them.')
  } else {
    console.log('Variables:')
    for (const name of names) {
      const raw = result.vars[name].join(' | ')
      const resolved = result.resolved?.[name]
      const candidates = result.resolvedAll?.[name] ?? []
      const extra = candidates.length > 1 ? `  candidates: ${candidates.join(', ')}` : ''
      console.log(`  ${name} = ${resolved && resolved !== raw ? `${resolved}   (${raw})${extra}` : raw}`)
    }
  }
  if (result.scrollbarRules.length) {
    console.log('')
    console.log(`Scrollbar rules: ${result.scrollbarRules.length}`)
    for (const rule of result.scrollbarRules.slice(0, 12)) {
      const decls = Object.entries(rule.decls).map(([key, value]) => `${key}: ${value}`).join('; ')
      console.log(`  ${rule.selector} { ${decls} }`)
    }
    if (result.scrollbarRules.length > 12) console.log(`  ... ${result.scrollbarRules.length - 12} more`)
  }
  if (result.rules?.length) {
    console.log('')
    console.log(`Matched rules: ${result.rules.length}`)
    for (const rule of result.rules.slice(0, 20)) {
      const decls = Object.entries(rule.decls).map(([key, value]) => `${key}: ${value}`).join('; ')
      console.log(`  ${rule.selector} { ${decls} }`)
    }
    if (result.rules.length > 20) console.log(`  ... ${result.rules.length - 20} more`)
  }
}
