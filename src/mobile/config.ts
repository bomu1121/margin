import type { SyncSettings } from './types'

const embeddedServerUrl = String(import.meta.env.VITE_MOBILE_SYNC_SERVER_URL || '').trim()
const embeddedVaultId = String(import.meta.env.VITE_MOBILE_VAULT_ID || '').trim()
const embeddedToken = String(import.meta.env.VITE_MOBILE_TOKEN || '').trim()
export const embeddedBuildVersion = String(import.meta.env.VITE_MOBILE_BUILD_VERSION || '').trim()

export const hasEmbeddedSyncConnection = Boolean(
  embeddedServerUrl && embeddedVaultId && embeddedToken,
)

export const embeddedSyncConfigId = hasEmbeddedSyncConnection
  ? `${embeddedServerUrl}|${embeddedVaultId}|${embeddedToken.length}|${embeddedToken.slice(-8)}`
  : ''

export const defaultSyncSettings: SyncSettings = {
  serverUrl: embeddedServerUrl || '/sync-api',
  vaultId: embeddedVaultId,
  token: embeddedToken,
}

export const embeddedConnectionLabel = embeddedServerUrl.startsWith('http://10.88.')
  ? `WireGuard 无线同步${embeddedBuildVersion ? ` · ${embeddedBuildVersion}` : ''}`
  : 'USB 调试连接已预置'

export const embeddedConnectionHint = embeddedServerUrl.startsWith('http://10.88.')
  ? '请先启用 WireGuard 的“yebian”隧道。通常不需要修改下面的字段。'
  : '这个安装包会通过 USB 使用电脑上的同步连接。通常不需要修改下面的字段。'
