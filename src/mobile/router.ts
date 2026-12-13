import { createRouter, createWebHashHistory } from 'vue-router'

import LibraryView from './views/LibraryView.vue'
import ReaderView from './views/ReaderView.vue'
import SearchView from './views/SearchView.vue'
import SettingsView from './views/SettingsView.vue'

export const mobileRouter = createRouter({
  history: createWebHashHistory(),
  routes: [
    { path: '/', name: 'mobile-library', component: LibraryView },
    { path: '/search', name: 'mobile-search', component: SearchView },
    { path: '/settings', name: 'mobile-settings', component: SettingsView },
    {
      path: '/note/:id',
      name: 'mobile-note',
      component: ReaderView,
      meta: { immersive: true },
    },
    { path: '/:pathMatch(.*)*', redirect: '/' },
  ],
})
