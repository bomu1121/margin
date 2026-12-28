<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import { Puzzle } from 'lucide-vue-next'

import PluginPanelHost from '../components/PluginPanelHost.vue'
import VibeFatherBoot from '../components/VibeFatherBoot.vue'
import { installExamplePlugins, loadPlugins, plugins, setPluginEnabled } from '../stores/plugins'

const router = useRouter()

const props = withDefaults(defineProps<{ active?: boolean }>(), { active: true })

const plugin = computed(() => plugins.items.find((item) => item.id === 'vibefather.workbench'))
const panel = computed(() => plugin.value?.panels.find((item) => item.id === 'workbench'))
const painted = ref(false)
const overlayVisible = ref(false)
const granting = ref(false)
const grantError = ref('')
const installing = ref(false)
let paintFallback = 0
let overlayTimer = 0

const permissionNames: Record<string, string> = {
  'vibefather:read': '读取教程笔记索引与本地项目状态',
  'vibefather:manage': '添加、编辑、删除本机项目条目',
  'vibefather:run': '启动、停止本地项目并打开本地预览',
}

const missingPermissions = computed(() => {
  const item = plugin.value
  if (!item) return []
  return item.permissions.filter((permission) => !item.grantedPermissions.includes(permission))
})

const blocked = computed(() => {
  if (!plugin.value) {
    return {
      title: 'VibeFather 插件尚未安装',
      detail: '在插件页安装内置的 vibefather.workbench 后，这个入口会加载教程与项目工作台。',
    }
  }
  if (plugin.value.error) {
    return { title: 'VibeFather 插件配置有误', detail: plugin.value.error }
  }
  if (!plugin.value.enabled) {
    return { title: 'VibeFather 插件已禁用', detail: '在插件页重新启用后，这个入口会恢复。' }
  }
  if (plugin.value.needsPermission) {
    const labels = missingPermissions.value.map((permission) => permissionNames[permission] || permission)
    return {
      title: 'VibeFather 插件缺少权限',
      detail: labels.length
        ? `需要授予：${labels.join('、')}。授权后无需重新安装插件。`
        : '插件声明的权限尚未全部授权；打开插件管理重新授权。',
    }
  }
  if (!panel.value) {
    return {
      title: 'VibeFather 插件没有工作区面板',
      detail: '插件清单里缺少 id 为 workbench 的面板。',
    }
  }
  return null
})

const hostReady = computed(() => Boolean(plugin.value && panel.value && !blocked.value))

watch(
  [hostReady, painted],
  ([ready, done]) => {
    window.clearTimeout(paintFallback)
    window.clearTimeout(overlayTimer)
    if (!ready || done) {
      overlayVisible.value = false
      return
    }
    paintFallback = window.setTimeout(() => {
      painted.value = true
      overlayVisible.value = false
    }, 12_000)
    // Warm iframe loads finish in ~100ms. Showing the boot header for only
    // a couple of frames reads as a flash; reveal it only when the wait is
    // long enough to look like a real loading state.
    overlayTimer = window.setTimeout(() => {
      if (!painted.value) overlayVisible.value = true
    }, 180)
  },
  { immediate: true },
)

onMounted(() => {
  void (async () => {
    try {
      // Sync bundled plugin files so updates to the workbench site reach existing installs.
      await installExamplePlugins()
    } catch {
      await loadPlugins()
    }
  })()
})

onBeforeUnmount(() => {
  window.clearTimeout(paintFallback)
  window.clearTimeout(overlayTimer)
})

function markPainted(): void {
  window.clearTimeout(paintFallback)
  window.clearTimeout(overlayTimer)
  painted.value = true
  overlayVisible.value = false
}

function manage(): void {
  void router.push('/plugins')
}

async function grant(): Promise<void> {
  if (!plugin.value || granting.value) return
  granting.value = true
  grantError.value = ''
  try {
    await setPluginEnabled(plugin.value, true)
    await loadPlugins(true)
  } catch (cause) {
    grantError.value = cause instanceof Error ? cause.message : String(cause)
  } finally {
    granting.value = false
  }
}

async function installBuiltin(): Promise<void> {
  if (installing.value) return
  installing.value = true
  grantError.value = ''
  try {
    await installExamplePlugins()
    await loadPlugins(true)
    const item = plugins.items.find((entry) => entry.id === 'vibefather.workbench')
    if (!item || item.error) throw new Error(item?.error || '内置插件安装后没有出现在插件列表里')
    await setPluginEnabled(item, true)
    await loadPlugins(true)
  } catch (cause) {
    grantError.value = cause instanceof Error ? cause.message : String(cause)
  } finally {
    installing.value = false
  }
}

function close(): void {
  void router.push('/note')
}
</script>

<template>
  <section class="plugin-workbench-view" aria-label="VibeFather 工作台">
    <VibeFatherBoot v-if="!plugins.loaded || (plugins.loading && !plugin)" />

    <div v-else-if="blocked" class="plugin-workbench-state">
      <Puzzle :size="22" />
      <b>{{ blocked.title }}</b>
      <span>{{ blocked.detail }}</span>
      <span v-if="grantError" class="vf-grant-error">{{ grantError }}</span>
      <div class="vf-state-actions">
        <button v-if="!plugin && !plugins.error" type="button" :disabled="installing" @click="installBuiltin">
          {{ installing ? '安装中…' : '安装并启用' }}
        </button>
        <button v-else-if="plugin?.needsPermission && !plugin?.error" type="button" :disabled="granting" @click="grant">
          {{ granting ? '授权中…' : '授权并打开' }}
        </button>
        <button v-else-if="plugin && !plugin.enabled && !plugin.error" type="button" :disabled="granting" @click="grant">
          {{ granting ? '启用中…' : '启用插件' }}
        </button>
        <button type="button" @click="manage">打开插件管理</button>
      </div>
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
      <VibeFatherBoot v-if="overlayVisible" overlay />
    </template>
  </section>
</template>
