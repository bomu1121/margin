#!/usr/bin/env node
// Aggregates each plugin repository's dist/registry.json into the market
// catalog. It never rebuilds or re-signs a package: a repository with a
// missing or malformed registry is skipped with a printed reason.

import { mkdir, readFile, readdir, stat, writeFile } from 'node:fs/promises'
import { basename, dirname, join, resolve } from 'node:path'

function parseArgs(argv) {
  const args = { repos: '', out: '', baseUrl: '', allowUnsigned: false }
  for (let index = 0; index < argv.length; index += 1) {
    const value = argv[index]
    if (value === '--repos') args.repos = argv[++index] || ''
    else if (value === '--out') args.out = argv[++index] || ''
    else if (value === '--base-url') args.baseUrl = argv[++index] || ''
    else if (value === '--allow-unsigned') args.allowUnsigned = true
    else if (value === '--help' || value === '-h') {
      console.log('node tools/build-catalog.mjs --repos <dir> --out <catalog.json> [--base-url https://...] [--allow-unsigned]')
      process.exit(0)
    } else {
      throw new Error(`未知参数：${value}`)
    }
  }
  if (!args.repos || !args.out) {
    throw new Error('必须提供 --repos 和 --out')
  }
  return args
}

async function readJson(path) {
  return JSON.parse(await readFile(path, 'utf8'))
}

function registryEntries(value) {
  if (Array.isArray(value)) return value
  if (Array.isArray(value?.plugins)) return value.plugins
  if (value && typeof value === 'object' && typeof value.id === 'string') return [value]
  throw new Error('registry.json 必须是数组、{plugins:[]} 或单对象')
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

function firstPanel(manifest) {
  return Array.isArray(manifest?.panels) ? manifest.panels[0] || null : null
}

function capabilityList(manifest) {
  return Array.from(
    new Set(
      (manifest?.panels || []).flatMap((panel) => (Array.isArray(panel.capabilities) ? panel.capabilities : [])),
    ),
  )
}

async function readMetadata(repo, manifest) {
  const metaPath = join(repo, 'catalog.meta.json')
  let meta = {}
  try {
    meta = await readJson(metaPath)
  } catch (error) {
    if (error.code !== 'ENOENT') throw error
    console.warn(`[catalog] ${repo}: 没有 catalog.meta.json，使用清单字段`)
  }
  const panel = firstPanel(manifest)
  return {
    name: meta.name || manifest.name || panel?.title || manifest.id,
    summary: meta.summary || manifest.description || panel?.title || '',
    description: meta.description || manifest.description || '',
    author: meta.author || manifest.author || '',
    license: meta.license || manifest.license || '',
    repository: meta.repository || manifest.repository || '',
    categories: Array.isArray(meta.categories) ? meta.categories : [],
    keywords: Array.isArray(meta.keywords) ? meta.keywords : [],
    screenshots: Array.isArray(meta.screenshots) ? meta.screenshots : [],
    changelog: meta.changelog || '',
  }
}

async function readReleaseSignature(repo, entry, zipName, allowUnsigned) {
  let signature = entry.signature
  if (!signature && zipName) {
    const signaturePath = join(repo, 'dist', `${zipName}.sig.json`)
    try {
      signature = await readJson(signaturePath)
    } catch (error) {
      if (error.code !== 'ENOENT') throw error
    }
  }
  if (!signature) {
    if (allowUnsigned) return null
    throw new Error(`缺少签名 dist/${zipName}.sig.json；本地联调可加 --allow-unsigned`)
  }
  if (
    typeof signature.keyId !== 'string' ||
    !signature.keyId ||
    typeof signature.value !== 'string' ||
    !signature.value
  ) {
    throw new Error('release 签名必须包含非空 keyId 和 value')
  }
  return { keyId: signature.keyId, value: signature.value }
}

function absoluteZip(zip, baseUrl) {
  if (/^https:\/\//i.test(zip)) return zip
  if (!baseUrl) {
    throw new Error(`zip 不是 HTTPS 绝对地址，且没有提供 --base-url：${zip}`)
  }
  return new URL(zip.replace(/^\.?\//, ''), baseUrl.endsWith('/') ? baseUrl : `${baseUrl}/`).toString()
}

async function repositoryEntries(repo, baseUrl, allowUnsigned) {
  const registryPath = join(repo, 'dist', 'registry.json')
  let registry
  try {
    registry = await readJson(registryPath)
  } catch (error) {
    throw new Error(`缺少或无法读取 ${registryPath}：${error.message}`)
  }
  const manifestPath = join(repo, 'plugin', 'plugin.json')
  let manifest
  try {
    manifest = await readJson(manifestPath)
  } catch (error) {
    throw new Error(`缺少或无法读取 ${manifestPath}：${error.message}`)
  }
  const metadata = await readMetadata(repo, manifest)
  const zipFiles = new Set()
  try {
    for (const file of await readdir(join(repo, 'dist'))) zipFiles.add(file)
  } catch {
    // The registry is enough for the catalog; size stays 0 when dist is absent.
  }
  return Promise.all(registryEntries(registry).map(async (entry) => {
    if (!entry.id || !entry.version || !entry.zip || !entry.sha256) {
      throw new Error('registry 条目缺少 id/version/zip/sha256')
    }
    const zipName = basename(new URL(entry.zip, 'https://example.invalid/').pathname)
    let size = Number.isFinite(entry.size) ? entry.size : 0
    if (!size) {
      if (zipFiles.has(zipName)) {
        size = (await stat(join(repo, 'dist', zipName))).size
      }
    }
    const signature = await readReleaseSignature(repo, entry, zipName, allowUnsigned)
    return {
      id: entry.id,
      name: metadata.name,
      summary: metadata.summary,
      description: metadata.description,
      author: metadata.author,
      license: metadata.license,
      repository: metadata.repository,
      categories: metadata.categories,
      keywords: metadata.keywords,
      latest: {
        version: entry.version,
        minAppVersion: entry.minAppVersion || '',
        zip: absoluteZip(entry.zip, baseUrl),
        sha256: entry.sha256,
        size: Number.isFinite(size) ? size : 0,
        publishedAt: entry.publishedAt || '',
        permissions: Array.isArray(manifest.permissions) ? manifest.permissions : [],
        capabilities: capabilityList(manifest),
        changelog: metadata.changelog,
        screenshots: metadata.screenshots,
        signature,
      },
    }
  }))
}

async function main() {
  const args = parseArgs(process.argv.slice(2))
  const reposRoot = resolve(args.repos)
  const out = resolve(args.out)
  const children = await readdir(reposRoot, { withFileTypes: true })
  const seen = new Map()
  for (const child of children.sort((a, b) => a.name.localeCompare(b.name))) {
    if (!child.isDirectory()) continue
    const repo = join(reposRoot, child.name)
    let hasRegistry = true
    try {
      await stat(join(repo, 'dist', 'registry.json'))
    } catch {
      hasRegistry = false
    }
    if (!hasRegistry) continue
    try {
      const entries = await repositoryEntries(repo, args.baseUrl, args.allowUnsigned)
      for (const entry of entries) {
        const current = seen.get(entry.id)
        if (!current || compareVersion(entry.latest.version, current.latest.version) > 0) {
          seen.set(entry.id, entry)
        }
      }
    } catch (error) {
      throw new Error(`${child.name}: ${error.message}`)
    }
  }
  const plugins = Array.from(seen.values()).sort((a, b) => a.id.localeCompare(b.id))
  if (!plugins.length) throw new Error('没有可写入索引的插件')
  const catalog = {
    schemaVersion: 1,
    generatedAt: new Date().toISOString(),
    plugins,
  }
  await mkdir(dirname(out), { recursive: true })
  await writeFile(out, `${JSON.stringify(catalog, null, 2)}\n`, 'utf8')
  console.log(`[catalog] ${plugins.length} plugins -> ${out}`)
  for (const plugin of plugins) {
    console.log(`[catalog]   ${plugin.id} v${plugin.latest.version}`)
  }
}

main().catch((error) => {
  console.error(`[catalog] ${error.message}`)
  process.exit(1)
})
