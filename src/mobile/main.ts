import { Capacitor } from '@capacitor/core'
import { createApp } from 'vue'

import '../styles/fonts.css'
import '../styles/themes.css'
import './styles/mobile.css'
import MobileApp from './MobileApp.vue'
import { mobileRouter } from './router'
import { initAppearance } from '../stores/appearance'
import { warmCoreFonts } from '../lib/fontWarmup'

initAppearance()
warmCoreFonts()

if (Capacitor.isNativePlatform() && 'serviceWorker' in navigator) {
  void navigator.serviceWorker.getRegistrations()
    .then((registrations) => Promise.all(registrations.map((registration) => registration.unregister())))
    .catch(() => undefined)
}

createApp(MobileApp)
  .use(mobileRouter)
  .mount('#mobile')
