import { existsSync } from 'node:fs'
import { connect, createServer } from 'node:net'
import { homedir } from 'node:os'
import { join, resolve } from 'node:path'
import { spawnSync } from 'node:child_process'
import { DatabaseSync } from 'node:sqlite'

process.on('uncaughtException', (error) => {
  console.error(error instanceof Error ? error.message : String(error))
  process.exit(1)
})

const root = resolve(import.meta.dirname, '..')
const adb = resolve(
  process.env.LOCALAPPDATA || '',
  'Android',
  'Sdk',
  'platform-tools',
  process.platform === 'win32' ? 'adb.exe' : 'adb',
)
const apk = resolve(root, 'artifacts', 'wensu-reader-0.1.0-usb-debug.apk')
const args = new Set(process.argv.slice(2))
const proxyOnly = args.has('--proxy-only')

function desktopSyncUrl() {
  const appData = process.env.APPDATA || join(homedir(), 'AppData', 'Roaming')
  const dbPath = join(appData, 'com.yebian.notes', 'yebian.sqlite')
  if (!existsSync(dbPath)) return ''
  const db = new DatabaseSync(dbPath, { readOnly: true })
  try {
    return String(
      db.prepare('SELECT server_url FROM sync_state WHERE id = 1').get()?.server_url || '',
    )
  } finally {
    db.close()
  }
}

if (!existsSync(adb)) {
  throw new Error(`找不到 adb：${adb}`)
}

if (args.has('--build')) {
  const build = spawnSync(
    process.execPath,
    ['--no-warnings', resolve(root, 'tools/build-mobile-usb.mjs')],
    { cwd: root, stdio: 'inherit' },
  )
  if (build.status !== 0) process.exit(build.status ?? 1)
}

function run(arguments_, options = {}) {
  const result = spawnSync(adb, arguments_, {
    cwd: root,
    encoding: 'utf8',
    ...options,
  })
  if (result.status !== 0) {
    const detail = String(result.stderr || result.stdout || '').trim()
    throw new Error(detail || `adb ${arguments_.join(' ')} 执行失败`)
  }
  return String(result.stdout || '').trim()
}

let serial = ''
if (!proxyOnly) {
  const devices = run(['devices'])
    .split(/\r?\n/)
    .slice(1)
    .map((line) => line.trim().split(/\s+/))
    .filter((parts) => parts.length >= 2)

  const ready = devices.filter((parts) => parts[1] === 'device')
  const unauthorized = devices.filter((parts) => parts[1] === 'unauthorized')

  if (!ready.length) {
    if (unauthorized.length) {
      throw new Error('手机还没有授权 USB 调试，请在手机弹窗中允许这台电脑')
    }
    throw new Error('没有检测到已授权的 Android 手机，请连接 USB 并开启调试模式')
  }
  serial = ready[0][0]
}

if (!proxyOnly && !existsSync(apk) && !args.has('--no-install')) {
  throw new Error('找不到 USB 调试包，请先运行 npm run android:apk:usb')
}

let proxy
let proxyPort = 0

if (!args.has('--no-proxy')) {
  const configuredUrl = process.env.MOBILE_SYNC_TARGET || desktopSyncUrl()
  if (!configuredUrl) {
    throw new Error('找不到桌面端同步服务器地址，请先在文溯中完成同步设置')
  }
  const target = new URL(configuredUrl)
  const targetPort = Number(target.port || (target.protocol === 'https:' ? 443 : 80))
  proxyPort = Number(process.env.MOBILE_USB_PORT || 8787)
  proxy = createServer((client) => {
    const upstream = connect({
      host: target.hostname,
      port: targetPort,
    })
    client.on('error', () => upstream.destroy())
    upstream.on('error', () => client.destroy())
    client.pipe(upstream)
    upstream.pipe(client)
  })
  await new Promise((resolvePromise, reject) => {
    proxy.once('error', reject)
    proxy.listen(proxyPort, '127.0.0.1', resolvePromise)
  })
  console.log(`同步服务桥接：127.0.0.1:${proxyPort} -> ${target.hostname}:${targetPort}`)
}

const cleanup = () => {
  if (serial) {
    try {
      run(['-s', serial, 'reverse', '--remove', `tcp:${proxyPort || 8787}`])
    } catch {
      // The phone may already be unplugged.
    }
  }
  proxy?.close()
}

process.once('SIGINT', () => {
  cleanup()
  process.exit(0)
})
process.once('SIGTERM', () => {
  cleanup()
  process.exit(0)
})

if (proxyOnly) {
  console.log('同步服务桥接已启动。按 Ctrl+C 停止。')
} else {
  run(['-s', serial, 'reverse', `tcp:${proxyPort || 8787}`, `tcp:${proxyPort || 8787}`])

  if (!args.has('--no-install')) {
    console.log('安装 USB 调试包...')
    run(['-s', serial, 'install', '-r', apk])
  }

  run(['-s', serial, 'shell', 'am', 'force-stop', 'com.yebian.reader'])
  run([
    '-s',
    serial,
    'shell',
    'monkey',
    '-p',
    'com.yebian.reader',
    '-c',
    'android.intent.category.LAUNCHER',
    '1',
  ])

  console.log('文溯阅读已启动。保持这个终端运行；按 Ctrl+C 停止 USB 同步连接。')
}
