import { createApp } from 'vue'

import './styles/fonts.css'
import './styles/app.css'
import './styles/themes.css'
import './styles/whiteboard.css'
import './styles/plugins.css'
import './styles/commonpages.css'
import WhiteboardApp from './WhiteboardApp.vue'
import { initAppearance } from './stores/appearance'
import { installNativeWindowBackground } from './lib/nativeWindow'

initAppearance()
installNativeWindowBackground()
createApp(WhiteboardApp).mount('#whiteboard')
