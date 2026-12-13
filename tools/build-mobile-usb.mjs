import { copyFileSync, existsSync, mkdirSync } from 'node:fs'
import { homedir } from 'node:os'
import { join, resolve } from 'node:path'
import { spawnSync } from 'node:child_process'
import { DatabaseSync } from 'node:sqlite'

const root = resolve(import.meta.dirname, '..')
const wireless = process.argv.includes('--wireless')
const appData = process.env.APPDATA || join(homedir(), 'AppData', 'Roaming')
const desktopDb = join(appData, 'com.yebian.notes', 'yebian.sqlite')

if (!existsSync(desktopDb)) {
  throw new Error(`找不到桌面端数据库：${desktopDb}`)
}

const db = new DatabaseSync(desktopDb, { readOnly: true })
let syncState
try {
  syncState = db.prepare(
    'SELECT server_url, vault_id, token FROM sync_state WHERE id = 1',
  ).get()
} finally {
  db.close()
}

if (!syncState?.server_url || !syncState?.vault_id || !syncState?.token) {
  throw new Error('桌面端还没有配置同步服务器，请先在文溯的同步设置中连接笔记库')
}

const javaHome = process.env.JAVA_HOME
  || 'C:\\Program Files\\Microsoft\\jdk-21.0.13.103-hotspot'
const androidSdk = process.env.ANDROID_SDK_ROOT
  || process.env.ANDROID_HOME
  || join(process.env.LOCALAPPDATA || '', 'Android', 'Sdk')

if (!existsSync(javaHome)) {
  throw new Error(`找不到 Java 21：${javaHome}`)
}
if (!existsSync(androidSdk)) {
  throw new Error(`找不到 Android SDK：${androidSdk}`)
}

const build = spawnSync('npm run android:apk', {
  cwd: root,
  env: {
    ...process.env,
    JAVA_HOME: javaHome,
    ANDROID_SDK_ROOT: androidSdk,
    ANDROID_HOME: androidSdk,
    VITE_MOBILE_NATIVE: '1',
    VITE_MOBILE_BUILD_VERSION: '0.1.7',
    VITE_MOBILE_SYNC_SERVER_URL: wireless
      ? 'http://10.88.0.1:8787'
      : 'http://127.0.0.1:8787',
    VITE_MOBILE_VAULT_ID: String(syncState.vault_id),
    VITE_MOBILE_TOKEN: String(syncState.token),
  },
  shell: true,
  stdio: 'inherit',
})

if (build.status !== 0) {
  process.exit(build.status ?? 1)
}

const source = resolve(root, 'android/app/build/outputs/apk/debug/app-debug.apk')
const artifacts = resolve(root, 'artifacts')
const destination = join(
  artifacts,
  wireless
    ? 'wensu-reader-0.1.7-wireless-debug.apk'
    : 'wensu-reader-0.1.7-usb-debug.apk',
)
mkdirSync(artifacts, { recursive: true })
copyFileSync(source, destination)

console.log(`${wireless ? '无线直连' : 'USB 调试'}包已生成：${destination}`)
console.log('同步凭据已随调试包注入；这是本机自用包，请勿公开分发。')
