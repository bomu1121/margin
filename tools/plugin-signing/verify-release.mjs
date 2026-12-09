#!/usr/bin/env node
// Local self-check for release signatures before publishing a catalog entry.

import { resolve } from 'node:path'

import {
  assertVersion,
  fileSha256,
  loadKey,
  parseArgs,
  readJson,
  releasePayload,
  verifyPayload,
} from './common.mjs'

function usage() {
  console.log(
    'node tools/plugin-signing/verify-release.mjs --zip <file> --id <plugin-id> --version <x.y.z> --key <key-or-public.json> [--min-app-version <x.y.z>] [--signature <file>]',
  )
}

async function main() {
  const args = parseArgs(process.argv.slice(2), {
    zip: { required: true },
    id: { required: true },
    version: { required: true },
    key: { required: true },
    'min-app-version': { required: false },
    signature: { required: false },
  })
  if (args.help) {
    usage()
    return
  }
  assertVersion(args.version, 'version')
  const minAppVersion = args['min-app-version'] || ''
  if (minAppVersion) assertVersion(minAppVersion, 'min-app-version')

  const zipPath = resolve(args.zip)
  const signaturePath = resolve(args.signature || `${zipPath}.sig.json`)
  const signature = await readJson(signaturePath)
  if (!signature?.keyId || typeof signature.value !== 'string') {
    throw new Error('签名文件必须包含 keyId 和 value')
  }
  const key = await loadKey(resolve(args.key))
  if (signature.keyId !== key.keyId) {
    throw new Error(`签名 keyId ${signature.keyId} 与密钥 ${key.keyId} 不匹配`)
  }
  const sha256 = await fileSha256(zipPath)
  const payload = releasePayload({
    id: args.id,
    version: args.version,
    sha256,
    minAppVersion,
  })
  if (!verifyPayload(payload, signature.value, key)) {
    throw new Error('签名无效：ZIP、id、version、sha256 或 minAppVersion 与签名不一致')
  }
  console.log(`[signing] verified ${args.id} v${args.version} key=${signature.keyId}`)
}

main().catch((error) => {
  console.error(`[signing] ${error.message}`)
  process.exit(1)
})
