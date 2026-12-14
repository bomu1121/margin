import type { CapacitorConfig } from '@capacitor/cli'

const config: CapacitorConfig = {
  appId: 'com.yebian.reader',
  appName: '文溯阅读',
  webDir: 'dist-mobile',
  server: {
    hostname: 'wensu.local',
    androidScheme: 'https',
  },
  android: {
    allowMixedContent: false,
  },
  plugins: {
    CapacitorHttp: {
      enabled: true,
    },
  },
}

export default config
