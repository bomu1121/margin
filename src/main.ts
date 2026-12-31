import { createApp } from 'vue'
import '../plugin-sdk/workbench-base.css'
import './styles/fonts.css'
import './styles/app.css'
import './styles/sidebar.css'
import './styles/empty.css'
import './styles/force.css'
import './styles/readability.css'
import './styles/facts.css'
import './styles/history.css'
import './styles/studio.css'
import './styles/production.css'
import './styles/panels.css'
import './styles/chat.css'
import './styles/book.css'
import './styles/themes.css'
import './styles/html-note.css'
import './styles/settings.css'
import './styles/plugins.css'
import './styles/shell.css'
import './styles/browser.css'
import './styles/common.css'
import './styles/commonpages.css'
import './styles/tags.css'
import './styles/sources.css'
import './styles/vibefather.css'
import './styles/markdown.css'
import './styles/annotations.css'
import App from './App.vue'
import { router } from './router'
import { initAppearance } from './stores/appearance'
import { installNativeWindowBackground } from './lib/nativeWindow'
import { warmCoreFonts } from './lib/fontWarmup'

initAppearance()
installNativeWindowBackground()
warmCoreFonts()

// The main window disables Tauri's native drag-drop handler so HTML5 file
// drops reach plugin iframes. Keep unhandled file drops from navigating the
// whole webview to a local file path.
const carriesFiles = (event: DragEvent) =>
  Array.from(event.dataTransfer?.types || []).includes('Files')
window.addEventListener('dragover', (event) => {
  if (carriesFiles(event)) event.preventDefault()
})
window.addEventListener('drop', (event) => {
  if (carriesFiles(event)) event.preventDefault()
})

createApp(App).use(router).mount('#app')
