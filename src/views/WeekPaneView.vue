<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import { Puzzle } from 'lucide-vue-next'

import PluginPanelHost from '../components/PluginPanelHost.vue'
import WeekPaneBoot from '../components/WeekPaneBoot.vue'
import { loadPlugins, plugins } from '../stores/plugins'

const router = useRouter()
const painted = ref(false)
let paintFallback = 0

const props = withDefaults(defineProps<{ active?: boolean }>(), { active: true })

const plugin = computed(() => plugins.items.find((item) => item.id === 'weekpane.workbench'))
const panel = computed(() =>
  plugin.value?.panels.find(
    (item) => item.capabilities?.includes('week.read') || item.context === 'weekly-workbench',
  ),
)

const blocked = computed(() => {
  if (!plugin.value) {
    return {
      title: 'WeekPane 插件尚未安装',
      detail: '把这套插件安装到文溯的插件目录后，再回到这里。',
    }
  }
  if (plugin.value.error) {
    return { title: 'WeekPane 配置有误', detail: plugin.value.error }
  }
  if (!plugin.value.enabled) {
    return { title: 'WeekPane 已禁用', detail: '在插件页重新启用后，这个入口会恢复。' }
  }
  if (plugin.value.needsPermission) {
    return {
      title: 'WeekPane 缺少权限',
      detail: '需要授予“读取本机 Git 仓库”“使用当前 AI 模型”和“把周报归档写入笔记库”三项权限。',
    }
  }
  if (!panel.value) {
    return {
      title: 'WeekPane 没有工作区面板',
      detail: '插件清单里缺少声明 week.read 能力（或旧 weekly-workbench context）的面板。',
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
  <section class="plugin-workbench-view" aria-label="WeekPane">
    <WeekPaneBoot v-if="!plugins.loaded || (plugins.loading && !plugin)" />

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
      <WeekPaneBoot v-if="!painted" overlay />
    </template>
  </section>
</template>
