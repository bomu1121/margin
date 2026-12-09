#!/usr/bin/env node
// Signs the exact catalog.json bytes. Reformatting the JSON invalidates it.

import { readFile, writeFile } from 'node:fs/promises'
import { resolve } from 'node:path'

import { loadKey, parseArgs, signPayload } from './common.mjs'

function usage() {
  console.log(
    'node tools/plugin-signing/sign-catalog.mjs --file <catalog.json> --key <key.json> [--out <catalog.json.sig>]',
  )
}

async function main() {
  const args = parseArgs(process.argv.slice(2), {
    file: { required: true },
    key: { required: true },
    out: { required: false },
  })
  if (args.help) {
    usage()
    return
  }
  const catalogPath = resolve(args.file)
  const key = await loadKey(resolve(args.key))
  const bytes = await readFile(catalogPath)
  const signature = { keyId: key.keyId, value: signPayload(bytes, key) }
  const out = resolve(args.out || `${catalogPath}.sig`)
  await writeFile(out, `${JSON.stringify(signature, null, 2)}\n`, 'utf8')
  console.log(JSON.stringify(signature, null, 2))
  console.error(`[signing] catalog -> ${out}`)
}

main().catch((error) => {
  console.error(`[signing] ${error.message}`)
  process.exit(1)
})
