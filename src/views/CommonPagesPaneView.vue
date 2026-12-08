<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import { Puzzle } from 'lucide-vue-next'

import BrowserPanel from '../components/BrowserPanel.vue'
import CommonPagesBoot from '../components/CommonPagesBoot.vue'
import PluginPanelHost from '../components/PluginPanelHost.vue'
import { normalizePluginBrowserUrl, PLUGIN_BROWSER_OPEN_EVENT } from '../lib/browserOpen'
import { loadPlugins, plugins } from '../stores/plugins'

const router = useRouter()

const props = withDefaults(defineProps<{ active?: boolean }>(), { active: true })

const plugin = computed(() => plugins.items.find((item) => item.id === 'commonpages.workbench'))
const panel = computed(() => plugin.value?.panels.find((item) => item.id === 'workbench'))
const browserUrl = ref('')

const blocked = computed(() => {
  if (!plugin.value) {
    return {
      title: '常用页插件尚未安装',
      detail: '把 commonpages 独立仓库的插件文件安装到插件目录后，再回到这里。',
    }
  }
  if (plugin.value.error) {
    return { title: '常用页配置有误', detail: plugin.value.error }
  }
  if (!plugin.value.enabled) {
    return { title: '常用页已禁用', detail: '在插件页重新启用后，这个入口会恢复。' }
  }
  if (plugin.value.needsPermission) {
    return {
      title: '常用页缺少权限',
      detail: '需要授予“在页边浏览器打开链接”和“保存插件私有数据”两项权限。',
    }
  }
  if (!panel.value) {
    return {
      title: '常用页没有工作区面板',
      detail: '插件清单里缺少 id 为 workbench 的面板。',
    }
  }
  return null
})

onMounted(() => {
  void loadPlugins()
  window.addEventListener(PLUGIN_BROWSER_OPEN_EVENT, onPluginBrowserOpen)
})

onBeforeUnmount(() => {
  window.removeEventListener(PLUGIN_BROWSER_OPEN_EVENT, onPluginBrowserOpen)
})

function onPluginBrowserOpen(event: Event): void {
  const detail = (event as CustomEvent<{ url?: string }>).detail
  try {
    const url = normalizePluginBrowserUrl(detail?.url)
    event.preventDefault()
    browserUrl.value = url
  } catch {
    // Invalid URLs stay unhandled so the plugin receives an error.
  }
}

function manage(): void {
  void router.push('/plugins')
}

function close(): void {
  void router.push('/note')
}
</script>

<template>
  <section class="plugin-workbench-view" aria-label="常用页">
    <CommonPagesBoot v-if="!plugins.loaded || (plugins.loading && !plugin)" />

    <div v-else-if="blocked" class="plugin-workbench-state">
      <Puzzle :size="22" />
      <b>{{ blocked.title }}</b>
      <span>{{ blocked.detail }}</span>
      <button type="button" @click="manage">打开插件管理</button>
    </div>

    <PluginPanelHost
      v-else-if="plugin && panel"
      embedded
      :plugin="plugin"
      :panel="panel"
      :params="{}"
      :active="props.active"
      @close="close"
    />

    <div v-if="browserUrl" class="commonpages-browser-layer">
      <BrowserPanel
        :url="browserUrl"
        :active="true"
        :clip-to-rail="false"
        @navigated="browserUrl = $event"
        @close="browserUrl = ''"
      />
    </div>
  </section>
</template>
