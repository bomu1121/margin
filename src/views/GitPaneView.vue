<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import { Puzzle } from 'lucide-vue-next'

import GitPaneBoot from '../components/GitPaneBoot.vue'
import PluginPanelHost from '../components/PluginPanelHost.vue'
import { loadPlugins, plugins } from '../stores/plugins'

const router = useRouter()
const painted = ref(false)
let paintFallback = 0

const props = withDefaults(defineProps<{ active?: boolean }>(), { active: true })

const plugin = computed(() => plugins.items.find((item) => item.id === 'gitpane.workbench'))
const panel = computed(() =>
  plugin.value?.panels.find(
    (item) => item.capabilities?.includes('git.read') || item.context === 'git-workbench',
  ),
)

const blocked = computed(() => {
  if (!plugin.value) {
    return {
      title: 'GitPane 插件尚未安装',
      detail: '把这套插件安装到文溯的插件目录后，再回到这里。',
    }
  }
  if (plugin.value.error) {
    return { title: 'GitPane 配置有误', detail: plugin.value.error }
  }
  if (!plugin.value.enabled) {
    return { title: 'GitPane 已禁用', detail: '在插件页重新启用后，这个入口会恢复。' }
  }
  if (plugin.value.needsPermission) {
    return {
      title: 'GitPane 缺少权限',
      detail: '需要授予“读取本机 Git 仓库”和“暂存、提交与同步代码”两项权限。',
    }
  }
  if (!panel.value) {
    return {
      title: 'GitPane 没有工作区面板',
      detail: '插件清单里缺少声明 git.read 能力（或旧 git-workbench context）的面板。',
    }
  }
  return null
})

const hostReady = computed(() => Boolean(plugin.value && panel.value && !blocked.value))

watch(
  hostReady,
  (ready) => {
    window.clearTimeout(paintFallback)
    if (!ready || painted.value) return
    paintFallback = window.setTimeout(() => {
      painted.value = true
    }, 12_000)
  },
  { immediate: true },
)

onMounted(() => {
  void loadPlugins()
})

onBeforeUnmount(() => {
  window.clearTimeout(paintFallback)
})

function markPainted(): void {
  window.clearTimeout(paintFallback)
  painted.value = true
}

function manage(): void {
  void router.push('/plugins')
}

function close(): void {
  void router.push('/note')
}
</script>

<template>
  <section class="plugin-workbench-view" aria-label="GitPane">
    <GitPaneBoot v-if="!plugins.loaded || (plugins.loading && !plugin)" />

    <div v-else-if="blocked" class="plugin-workbench-state">
      <Puzzle :size="22" />
      <b>{{ blocked.title }}</b>
      <span>{{ blocked.detail }}</span>
      <button type="button" @click="manage">打开插件管理</button>
    </div>

    <template v-else-if="plugin && panel">
      <PluginPanelHost
        embedded
        :plugin="plugin"
        :panel="panel"
        :params="{}"
        :active="props.active"
        @close="close"
        @painted="markPainted"
      />
      <GitPaneBoot v-if="!painted" overlay />
    </template>
  </section>
</template>
