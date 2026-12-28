import { createRouter, createWebHashHistory } from 'vue-router'

import FactDetailView from './views/FactDetailView.vue'
import FactCurationView from './views/FactCurationView.vue'
import CommonPagesPaneView from './views/CommonPagesPaneView.vue'
import SourceDetailView from './views/SourceDetailView.vue'
import SourceQueueView from './views/SourceQueueView.vue'
import SourcesView from './views/SourcesView.vue'
import FactsView from './views/FactsView.vue'
import GraphView from './views/GraphView.vue'
import GitPaneView from './views/GitPaneView.vue'
import GroupFerryPaneView from './views/GroupFerryPaneView.vue'
import NoteView from './views/NoteView.vue'
import PluginsView from './views/PluginsView.vue'
import PackPaneView from './views/PackPaneView.vue'
import ProductionView from './views/ProductionView.vue'
import ResourceWorkbenchView from './views/ResourceWorkbenchView.vue'
import SettingsView from './views/SettingsView.vue'
import TagsView from './views/TagsView.vue'
import VibeFatherView from './views/VibeFatherView.vue'
import WatchPaneView from './views/WatchPaneView.vue'
import WeekPaneView from './views/WeekPaneView.vue'
import { pluginCanOpenWorkbench, pluginWorkbenchForRouteName } from './lib/pluginWorkbench'
import { loadPlugins, plugins } from './stores/plugins'

export const router = createRouter({
  history: createWebHashHistory(),
  routes: [
    { path: '/', redirect: '/note' },
    { path: '/note/:id?', name: 'note', component: NoteView },
    { path: '/common', alias: '/commonpages', name: 'common', component: CommonPagesPaneView },
    { path: '/tags', name: 'tags', component: TagsView },
    { path: '/graph', name: 'graph', component: GraphView },
    { path: '/facts', name: 'facts', component: FactsView },
    { path: '/facts/curate', name: 'fact-curation', component: FactCurationView },
    { path: '/facts/:id', name: 'fact', component: FactDetailView },
    { path: '/sources', name: 'sources', component: SourcesView },
    { path: '/sources/pending', name: 'source-queue', component: SourceQueueView },
    { path: '/sources/:id', name: 'source', component: SourceDetailView },
    { path: '/studio', name: 'studio', component: ProductionView },
    { path: '/gitpane', name: 'gitpane', component: GitPaneView },
    { path: '/weekpane', name: 'weekpane', component: WeekPaneView },
    { path: '/groupferry', name: 'groupferry', component: GroupFerryPaneView },
    { path: '/plugins', name: 'plugins', component: PluginsView },
    { path: '/metrics', name: 'metrics', component: ResourceWorkbenchView },
    { path: '/pack', name: 'pack', component: PackPaneView },
    { path: '/watch', name: 'watch', component: WatchPaneView },
    { path: '/vibefather', name: 'vibefather', component: VibeFatherView },
    { path: '/settings/:section?', name: 'settings', component: SettingsView },
    { path: '/:pathMatch(.*)*', redirect: '/' },
  ],
})

router.beforeEach(async (to) => {
  const workspace = pluginWorkbenchForRouteName(String(to.name ?? ''))
  if (!workspace) return true
  await loadPlugins()
  const plugin = plugins.items.find((item) => item.id === workspace.pluginId) ?? null
  if (pluginCanOpenWorkbench(plugin)) return true
  return { name: 'plugins' }
})
