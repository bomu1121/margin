import type { SyncSettings } from './types'

export const DEFAULT_PUBLIC_SYNC_SERVER = 'https://119.91.210.85'

const embeddedServerUrl = String(import.meta.env.VITE_MOBILE_SYNC_SERVER_URL || '').trim()
export const embeddedBuildVersion = String(import.meta.env.VITE_MOBILE_BUILD_VERSION || '').trim()
export const defaultSyncServerUrl = (embeddedServerUrl || DEFAULT_PUBLIC_SYNC_SERVER)
  .trim()
  .replace(/\/+$/, '')

export const defaultSyncSettings: SyncSettings = {
  serverUrl: defaultSyncServerUrl,
  vaultId: '',
  deviceId: '',
  deviceToken: '',
  deviceName: '',
  pairedAt: 0,
}

export const mobileBuildLabel = embeddedBuildVersion
  ? `云端配对 · ${embeddedBuildVersion}`
  : '云端配对'
