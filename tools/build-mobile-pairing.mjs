import { copyFileSync, existsSync, mkdirSync } from 'node:fs'
import { join, resolve } from 'node:path'
import { spawnSync } from 'node:child_process'

const root = resolve(import.meta.dirname, '..')
const buildVersion = '0.2.0'
const publicServer = 'https://119.91.210.85'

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

const env = {
  ...process.env,
  JAVA_HOME: javaHome,
  ANDROID_SDK_ROOT: androidSdk,
  ANDROID_HOME: androidSdk,
  VITE_MOBILE_NATIVE: '1',
  VITE_MOBILE_BUILD_VERSION: buildVersion,
  VITE_MOBILE_SYNC_SERVER_URL: publicServer,
}

// Pairing credentials are minted by the server on the phone. Never embed the
// desktop vault token or vault id in a distributable APK.
delete env.VITE_MOBILE_TOKEN
delete env.VITE_MOBILE_VAULT_ID

const build = spawnSync('npm run android:apk', {
  cwd: root,
  env,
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
  `wensu-reader-${buildVersion}-pairing-debug.apk`,
)

mkdirSync(artifacts, { recursive: true })
copyFileSync(source, destination)

console.log(`云端配对调试包已生成：${destination}`)
console.log('此包不包含桌面端长期 Token 或笔记库 ID。')
