<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import { Puzzle } from 'lucide-vue-next'

import GroupFerryBoot from '../components/GroupFerryBoot.vue'
import PluginPanelHost from '../components/PluginPanelHost.vue'
import { loadPlugins, plugins } from '../stores/plugins'

const router = useRouter()

const painted = ref(false)
let paintFallback = 0

const props = withDefaults(defineProps<{ active?: boolean }>(), { active: true })

const plugin = computed(() => plugins.items.find((item) => item.id === 'groupferry.pane'))
const panel = computed(() =>
  plugin.value?.panels.find(
    (item) => item.context === 'workbench' && item.capabilities?.includes('groupferry.read'),
  ),
)

const blocked = computed(() => {
  if (!plugins.loaded && plugins.error) {
    return { title: '无法读取插件清单', detail: plugins.error }
  }
  if (!plugins.loaded) return null
  if (!plugin.value) {
    return {
      title: '群渡插件尚未安装',
      detail: '从插件市场的「群渡 GroupFerry」条目安装并启用后，这个入口会自动接上。',
    }
  }
  if (plugin.value.error) {
    return { title: '群渡配置有误', detail: plugin.value.error }
  }
  if (!plugin.value.enabled) {
    return { title: '群渡已禁用', detail: '在插件页重新启用后，这个入口会恢复。' }
  }
  if (plugin.value.needsPermission) {
    return {
      title: '群渡缺少权限',
      detail:
        '需要授予“读取群渡数据”“写入群渡数据”“运行执行端”三项权限；草稿与选群还要存储读写。',
    }
  }
  if (!panel.value) {
    return {
      title: '群渡没有工作区面板',
      detail: '插件清单里缺少声明 groupferry.read 能力的 workbench 面板。',
    }
  }
  return null
})

const loading = computed(() => !plugins.loaded && !plugins.error)
const hostReady = computed(() => Boolean(plugin.value && panel.value && !blocked.value))

onMounted(() => {
  void loadPlugins()
})

// If the panel never reports its first frame, reveal the iframe anyway so the
// quiet boot cannot cover a broken panel forever.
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
  <section class="plugin-workbench-view" aria-label="群渡">
    <div v-if="loading" class="plugin-workbench-state">
      <Puzzle :size="22" />
      <b>正在加载群渡</b>
      <span>读取插件清单与工作区面板。</span>
    </div>

    <div v-else-if="blocked" class="plugin-workbench-state">
      <Puzzle :size="22" />
      <b>{{ blocked.title }}</b>
      <span>{{ blocked.detail }}</span>
      <button type="button" @click="manage">打开插件管理</button>
    </div>

    <PluginPanelHost
      v-else-if="hostReady && plugin && panel"
      embedded
      :plugin="plugin"
      :panel="panel"
      :params="{}"
      :active="props.active"
      @close="close"
      @painted="markPainted"
    />
    <GroupFerryBoot v-if="!painted" overlay />
  </section>
</template>
