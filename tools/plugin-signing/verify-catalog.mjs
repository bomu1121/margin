#!/usr/bin/env node
// Verifies the exact catalog.json bytes with a public key.

import { readFile } from 'node:fs/promises'
import { resolve } from 'node:path'

import { loadKey, parseArgs, readJson, verifyPayload } from './common.mjs'

function usage() {
  console.log(
    'node tools/plugin-signing/verify-catalog.mjs --file <catalog.json> --key <key-or-public.json> [--signature <catalog.json.sig>]',
  )
}

async function main() {
  const args = parseArgs(process.argv.slice(2), {
    file: { required: true },
    key: { required: true },
    signature: { required: false },
  })
  if (args.help) {
    usage()
    return
  }
  const catalogPath = resolve(args.file)
  const signaturePath = resolve(args.signature || `${catalogPath}.sig`)
  const signature = await readJson(signaturePath)
  if (!signature?.keyId || typeof signature.value !== 'string') {
    throw new Error('签名文件必须包含 keyId 和 value')
  }
  const key = await loadKey(resolve(args.key))
  if (signature.keyId !== key.keyId) {
    throw new Error(`签名 keyId ${signature.keyId} 与密钥 ${key.keyId} 不匹配`)
  }
  const bytes = await readFile(catalogPath)
  if (!verifyPayload(bytes, signature.value, key)) {
    throw new Error('索引签名无效：catalog.json 原始字节已被修改')
  }
  console.log(`[signing] verified catalog ${catalogPath} key=${signature.keyId}`)
}

main().catch((error) => {
  console.error(`[signing] ${error.message}`)
  process.exit(1)
})
