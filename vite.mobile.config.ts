import vue from '@vitejs/plugin-vue'
import { copyFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'
import { resolve } from 'node:path'
import { defineConfig, type Plugin } from 'vite'
import { VitePWA } from 'vite-plugin-pwa'

const rootDir = fileURLToPath(new URL('.', import.meta.url))
const nativeBuild = process.env.VITE_MOBILE_NATIVE === '1'

function capacitorEntry(): Plugin {
  return {
    name: 'wensu-capacitor-entry',
    closeBundle() {
      const output = resolve(rootDir, 'dist-mobile')
      copyFileSync(resolve(output, 'mobile.html'), resolve(output, 'index.html'))
    },
  }
}

export default defineConfig({
  base: process.env.MOBILE_BASE || '/',
  plugins: [
    vue(),
    capacitorEntry(),
    ...(nativeBuild ? [] : [VitePWA({
      registerType: 'autoUpdate',
      injectRegister: 'auto',
      includeAssets: ['mobile/icon-192.png', 'mobile/icon-512.png'],
      manifest: {
        name: '文溯阅读',
        short_name: '文溯',
        description: '离线阅读、检索与批注文溯笔记库。',
        lang: 'zh-CN',
        start_url: './mobile.html',
        scope: './',
        display: 'standalone',
        background_color: '#f4f1e8',
        theme_color: '#f4f1e8',
        icons: [
          {
            src: 'mobile/icon-192.png',
            sizes: '192x192',
            type: 'image/png',
          },
          {
            src: 'mobile/icon-512.png',
            sizes: '512x512',
            type: 'image/png',
          },
          {
            src: 'mobile/icon-512.png',
            sizes: '512x512',
            type: 'image/png',
            purpose: 'maskable',
          },
        ],
      },
      workbox: {
        navigateFallback: 'mobile.html',
        globPatterns: ['**/*.{js,css,html,woff2,png,svg}'],
        cleanupOutdatedCaches: true,
        runtimeCaching: [
          {
            urlPattern: ({ request }) => request.destination === 'font',
            handler: 'CacheFirst',
            options: {
              cacheName: 'wensu-mobile-fonts',
              expiration: {
                maxEntries: 16,
                maxAgeSeconds: 60 * 60 * 24 * 365,
              },
            },
          },
        ],
      },
    })]),
  ],
  build: {
    outDir: 'dist-mobile',
    emptyOutDir: true,
    rollupOptions: {
      input: {
        mobile: resolve(rootDir, 'mobile.html'),
      },
    },
  },
  server: {
    port: 1422,
    strictPort: true,
    host: process.env.MOBILE_DEV_HOST || '0.0.0.0',
    proxy: {
      '/sync-api': {
        target: process.env.MOBILE_SYNC_PROXY || 'http://127.0.0.1:8787',
        changeOrigin: true,
        rewrite: (path) => path.replace(/^\/sync-api/, ''),
      },
    },
    watch: {
      ignored: [
        '**/src-tauri/**',
        '**/sample-vault/**',
        '**/shots/**',
        '**/docs/**',
        '**/dist/**',
        '**/dist-mobile/**',
        '**/.yebian/**',
      ],
    },
  },
})
