#!/usr/bin/env node
// Signs one release ZIP. The signature covers metadata plus the archive
// SHA256, so changing id/version/minAppVersion invalidates an old signature.

import { writeFile } from 'node:fs/promises'
import { resolve } from 'node:path'

import {
  assertVersion,
  fileSha256,
  loadKey,
  parseArgs,
  releasePayload,
  signPayload,
} from './common.mjs'

function usage() {
  console.log(
    'node tools/plugin-signing/sign-release.mjs --zip <file> --id <plugin-id> --version <x.y.z> --key <key.json> [--min-app-version <x.y.z>] [--out <file>]',
  )
}

async function main() {
  const args = parseArgs(process.argv.slice(2), {
    zip: { required: true },
    id: { required: true },
    version: { required: true },
    key: { required: true },
    'min-app-version': { required: false },
    out: { required: false },
  })
  if (args.help) {
    usage()
    return
  }
  assertVersion(args.version, 'version')
  const minAppVersion = args['min-app-version'] || ''
  if (minAppVersion) assertVersion(minAppVersion, 'min-app-version')

  const zipPath = resolve(args.zip)
  const sha256 = await fileSha256(zipPath)
  const key = await loadKey(resolve(args.key))
  const payload = releasePayload({
    id: args.id,
    version: args.version,
    sha256,
    minAppVersion,
  })
  const signature = { keyId: key.keyId, value: signPayload(payload, key) }
  const out = resolve(args.out || `${zipPath}.sig.json`)
  await writeFile(out, `${JSON.stringify(signature, null, 2)}\n`, 'utf8')
  console.log(JSON.stringify(signature, null, 2))
  console.error(`[signing] ${args.id} v${args.version} -> ${out}`)
}

main().catch((error) => {
  console.error(`[signing] ${error.message}`)
  process.exit(1)
})
