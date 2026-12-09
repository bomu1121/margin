import { createHash, createPrivateKey, createPublicKey, sign, verify } from 'node:crypto'
import { readFile } from 'node:fs/promises'

export const RELEASE_DOMAIN = 'wensu-plugin-v1\0'

export function parseArgs(argv, specs) {
  const args = {}
  for (let index = 0; index < argv.length; index += 1) {
    const token = argv[index]
    if (token === '--help' || token === '-h') {
      args.help = true
      continue
    }
    if (!token.startsWith('--')) throw new Error(`未知参数：${token}`)
    const name = token.slice(2)
    if (!(name in specs)) throw new Error(`未知参数：${token}`)
    if (specs[name].flag) {
      args[name] = true
      continue
    }
    const value = argv[++index]
    if (value === undefined || value.startsWith('--')) throw new Error(`${token} 缺少值`)
    args[name] = value
  }
  if (!args.help) {
    for (const [name, spec] of Object.entries(specs)) {
      if (spec.required && !args[name]) throw new Error(`必须提供 --${name}`)
    }
  }
  return args
}

export function releasePayload({ id, version, sha256, minAppVersion = '' }) {
  return Buffer.concat([
    Buffer.from(RELEASE_DOMAIN, 'utf8'),
    Buffer.from(id, 'utf8'),
    Buffer.from([0]),
    Buffer.from(version, 'utf8'),
    Buffer.from([0]),
    Buffer.from(String(sha256).toLowerCase(), 'utf8'),
    Buffer.from([0]),
    Buffer.from(minAppVersion, 'utf8'),
  ])
}

export async function fileSha256(path) {
  return createHash('sha256').update(await readFile(path)).digest('hex')
}

export async function readJson(path) {
  return JSON.parse(await readFile(path, 'utf8'))
}

export async function loadKey(path) {
  const key = await readJson(path)
  if (key?.algorithm && key.algorithm !== 'ed25519') {
    throw new Error('密钥文件 algorithm 必须是 ed25519')
  }
  if (typeof key.keyId !== 'string' || !key.keyId) throw new Error('密钥文件缺少 keyId')
  if (typeof key.publicKeyBase64 !== 'string' || !key.publicKeyBase64) {
    throw new Error('密钥文件缺少 publicKeyBase64')
  }
  return key
}

export function privateKeyObject(key) {
  if (!key.privateKeyJwk) throw new Error('这个文件只有公钥，不能签名')
  const privateKey = createPrivateKey({ key: key.privateKeyJwk, format: 'jwk' })
  const derived = createPublicKey(privateKey).export({ format: 'jwk' }).x
  const declared = Buffer.from(key.publicKeyBase64, 'base64').toString('base64url')
  if (derived !== declared) throw new Error('密钥文件的公钥与私钥不匹配')
  return privateKey
}

export function publicKeyObject(key) {
  const x = key.privateKeyJwk?.x || Buffer.from(key.publicKeyBase64, 'base64').toString('base64url')
  return createPublicKey({ key: { kty: 'OKP', crv: 'Ed25519', x }, format: 'jwk' })
}

export function signPayload(payload, key) {
  return sign(null, payload, privateKeyObject(key)).toString('base64')
}

export function verifyPayload(payload, signatureBase64, key) {
  return verify(null, payload, publicKeyObject(key), Buffer.from(signatureBase64, 'base64'))
}

export function assertVersion(value, label) {
  if (!/^\d+\.\d+\.\d+$/.test(value)) throw new Error(`${label} 必须是 x.y.z：${value}`)
}
