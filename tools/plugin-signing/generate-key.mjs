#!/usr/bin/env node
// Creates an Ed25519 release key outside the repository. The private key file
// must never be copied into the host repo or a plugin distribution.

import { generateKeyPairSync } from 'node:crypto'
import { existsSync } from 'node:fs'
import { mkdir, writeFile } from 'node:fs/promises'
import { join, resolve } from 'node:path'

import { parseArgs } from './common.mjs'

function usage() {
  console.log('node tools/plugin-signing/generate-key.mjs --id <key-id> --out <directory> [--force]')
}

async function main() {
  const args = parseArgs(process.argv.slice(2), {
    id: { required: true },
    out: { required: true },
    force: { flag: true },
  })
  if (args.help) {
    usage()
    return
  }
  if (!/^[a-z0-9][a-z0-9._-]{2,63}$/i.test(args.id)) {
    throw new Error('keyId 必须是 3–64 位字母、数字、点、下划线或短横线')
  }
  const outDir = resolve(args.out)
  const keyPath = join(outDir, `${args.id}.key.json`)
  const publicPath = join(outDir, `${args.id}.pub.json`)
  if (!args.force && (existsSync(keyPath) || existsSync(publicPath))) {
    throw new Error('密钥文件已存在；如确认覆盖请传 --force')
  }

  const { publicKey, privateKey } = generateKeyPairSync('ed25519')
  const publicJwk = publicKey.export({ format: 'jwk' })
  const privateJwk = privateKey.export({ format: 'jwk' })
  const publicKeyBase64 = Buffer.from(publicJwk.x, 'base64url').toString('base64')
  const privateDocument = {
    keyId: args.id,
    algorithm: 'ed25519',
    privateKeyJwk: privateJwk,
    publicKeyBase64,
  }
  const publicDocument = { keyId: args.id, algorithm: 'ed25519', publicKeyBase64 }

  await mkdir(outDir, { recursive: true })
  await writeFile(keyPath, `${JSON.stringify(privateDocument, null, 2)}\n`, {
    encoding: 'utf8',
    mode: 0o600,
  })
  await writeFile(publicPath, `${JSON.stringify(publicDocument, null, 2)}\n`, 'utf8')
  console.log(JSON.stringify(publicDocument, null, 2))
  console.log(`[signing] private: ${keyPath}`)
  console.log(`[signing] public:  ${publicPath}`)
}

main().catch((error) => {
  console.error(`[signing] ${error.message}`)
  process.exit(1)
})
