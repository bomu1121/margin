#!/usr/bin/env node
// Advance selected release blocks in an existing catalog.json.
//
// Rebuilding an already-published plugin produces different ZIP bytes (the
// archive carries a fresh mtime), so regenerating the whole catalog from
// local dist/ would silently invalidate every older release signature. This
// tool only replaces the entries whose local registry version is strictly
// newer than the published one, and leaves every other block byte-identical.

import { readFile, readdir, stat, writeFile } from 'node:fs/promises'
import { basename, join, resolve } from 'node:path'

function parseArgs(argv) {
  const args = { catalog: '', repos: '', only: [], publishedAt: '', out: '', check: false }
  for (let index = 0; index < argv.length; index += 1) {
    const token = argv[index]
    if (token === '--catalog') args.catalog = argv[++index] || ''
    else if (token === '--repos') args.repos = argv[++index] || ''
    else if (token === '--only') args.only = (argv[++index] || '').split(',').map((item) => item.trim()).filter(Boolean)
    else if (token === '--published-at') args.publishedAt = argv[++index] || ''
    else if (token === '--out') args.out = argv[++index] || ''
    else if (token === '--check') args.check = true
    else if (token === '--help' || token === '-h') {
      console.log('node tools/advance-catalog.mjs --catalog <catalog.json> --repos <dir> [--only id,...] [--published-at ISO] [--out <file>] [--check]')
      process.exit(0)
    } else {
      throw new Error(`未知参数：${token}`)
    }
  }
  if (!args.catalog || !args.repos) throw new Error('必须提供 --catalog 和 --repos')
  if (args.publishedAt && Number.isNaN(Date.parse(args.publishedAt))) {
    throw new Error(`--published-at 不是合法时间：${args.publishedAt}`)
  }
  return args
}

async function optionalJson(path) {
  try {
    return JSON.parse(await readFile(path, 'utf8'))
  } catch (error) {
    if (error.code === 'ENOENT') return null
    throw error
  }
}

function compareVersion(left, right) {
  const parse = (value) => String(value).split('.').map((part) => Number.parseInt(part, 10) || 0)
  const a = parse(left)
  const b = parse(right)
  for (let index = 0; index < 3; index += 1) {
    const x = a[index] || 0
    const y = b[index] || 0
    if (x !== y) return x > y ? 1 : -1
  }
  return 0
}

function registryEntries(value) {
  if (Array.isArray(value)) return value
  if (Array.isArray(value?.plugins)) return value.plugins
  if (value && typeof value === 'object' && typeof value.id === 'string') return [value]
  return []
}

function capabilityList(manifest) {
  return Array.from(
    new Set(
      (manifest?.panels || []).flatMap((panel) =>
        Array.isArray(panel.capabilities) ? panel.capabilities : [],
      ),
    ),
  )
}

function strings(value) {
  return Array.isArray(value) ? value.filter((item) => typeof item === 'string' && item.trim()) : []
}

async function localRepositories(reposRoot) {
  const byId = new Map()
  for (const child of await readdir(reposRoot, { withFileTypes: true })) {
    if (!child.isDirectory()) continue
    const repo = join(reposRoot, child.name)
    const manifest = await optionalJson(join(repo, 'plugin', 'plugin.json'))
    if (!manifest?.id) continue
    const registry = await optionalJson(join(repo, 'dist', 'registry.json'))
    if (!registry) continue
    const meta = await optionalJson(join(repo, 'catalog.meta.json'))
    byId.set(manifest.id, { repo, dir: child.name, manifest, registry, meta })
  }
  return byId
}

async function main() {
  const args = parseArgs(process.argv.slice(2))
  const catalogPath = resolve(args.catalog)
  const catalog = await optionalJson(catalogPath)
  if (!catalog || !Array.isArray(catalog.plugins)) throw new Error('catalog.json 结构不正确')
  const local = await localRepositories(resolve(args.repos))
  const only = new Set(args.only)

  const changes = []
  const plugins = []
  for (const entry of catalog.plugins) {
    if (only.size && !only.has(entry.id)) {
      plugins.push(entry)
      continue
    }
    const source = local.get(entry.id)
    if (!source) {
      if (only.has(entry.id)) throw new Error(`本地没有找到 ${entry.id} 的 plugin/plugin.json`)
      plugins.push(entry)
      continue
    }
    const candidates = registryEntries(source.registry).filter((item) => item.id === entry.id)
    if (!candidates.length) throw new Error(`${source.dir} 的 registry.json 没有 ${entry.id}`)
    const release = candidates.sort((a, b) => compareVersion(b.version, a.version))[0]
    if (compareVersion(release.version, entry.latest?.version || '0.0.0') <= 0) {
      plugins.push(entry)
      continue
    }
    if (!release.zip || !release.sha256) throw new Error(`${entry.id} 的 registry 缺少 zip/sha256`)

    const zipName = basename(new URL(release.zip, 'https://example.invalid/').pathname)
    const zipPath = join(source.repo, 'dist', zipName)
    const zipStat = await stat(zipPath)
    const signature = await optionalJson(`${zipPath}.sig.json`)
    if (!signature?.keyId || !signature?.value) {
      throw new Error(`${entry.id} v${release.version} 缺少 dist/${zipName}.sig.json，拒绝发布未签名版本`)
    }

    if (!release.publishedAt && !args.publishedAt) {
      throw new Error(`${entry.id} v${release.version} 没有发布时间；请在 registry 写入 publishedAt 或传 --published-at`)
    }

    const screenshots = strings(source.meta?.screenshots)
    const changelog = typeof source.meta?.changelog === 'string' ? source.meta.changelog : ''
    const latest = {
      ...entry.latest,
      version: release.version,
      minAppVersion: release.minAppVersion || '',
      zip: release.zip,
      sha256: release.sha256,
      size: zipStat.size,
      publishedAt: release.publishedAt || args.publishedAt,
      permissions: Array.isArray(source.manifest.permissions) ? source.manifest.permissions : [],
      capabilities: capabilityList(source.manifest),
      changelog,
      screenshots: screenshots.length ? screenshots : strings(entry.latest?.screenshots),
      signature: { keyId: signature.keyId, value: signature.value },
    }
    changes.push({
      id: entry.id,
      from: entry.latest?.version || '',
      to: release.version,
      sha256: release.sha256,
    })
    plugins.push({ ...entry, latest })
  }

  const generatedAt = changes.length ? new Date().toISOString() : catalog.generatedAt
  const out = { ...catalog, generatedAt, plugins }

  console.log(`[advance] ${changes.length} 个插件有新版本`)
  for (const change of changes) {
    console.log(`[advance]   ${change.id}: ${change.from} -> ${change.to} (${change.sha256.slice(0, 12)}…)`)
  }

  if (args.check) {
    if (changes.length) process.exitCode = 1
    return
  }
  if (!changes.length) {
    console.log('[advance] 没有变更，索引保持逐字节不变')
    return
  }
  const target = resolve(args.out || args.catalog)
  await writeFile(target, `${JSON.stringify(out, null, 2)}\n`, 'utf8')
  console.log(`[advance] ${plugins.length} 个插件 -> ${target}`)
}

main().catch((error) => {
  console.error(`[advance] ${error.message}`)
  process.exit(1)
})
