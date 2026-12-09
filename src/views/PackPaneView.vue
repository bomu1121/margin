<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import { Package, Puzzle } from 'lucide-vue-next'

import PluginPanelHost from '../components/PluginPanelHost.vue'
import { loadPlugins, plugins, setPluginEnabled } from '../stores/plugins'

const router = useRouter()

const props = withDefaults(defineProps<{ active?: boolean }>(), { active: true })

const plugin = computed(() => plugins.items.find((item) => item.id === 'packrunner.workbench'))
const panel = computed(() => plugin.value?.panels.find((item) => item.id === 'workbench'))
const painted = ref(false)
const granting = ref(false)
const grantError = ref('')
let paintFallback = 0

const permissionNames: Record<string, string> = {
  'pack:read': '读取固定项目状态',
  'pack:run': '运行打包脚本',
  'deploy:read': '读取部署目标与历史',
  'deploy:run': '向服务器发布 dist.zip',
}

const missingPermissions = computed(() => {
  const item = plugin.value
  if (!item) return []
  return item.permissions.filter((permission) => !item.grantedPermissions.includes(permission))
})

const blocked = computed(() => {
  if (!plugin.value) {
    return {
      title: '打包台插件尚未安装',
      detail: '安装 packrunner.workbench 后，这个入口会加载固定项目的打包面板。',
    }
  }
  if (plugin.value.error) {
    return { title: '打包台配置有误', detail: plugin.value.error }
  }
  if (!plugin.value.enabled) {
    return { title: '打包台已禁用', detail: '在插件页重新启用后，这个入口会恢复。' }
  }
  if (plugin.value.needsPermission) {
    const labels = missingPermissions.value.map((permission) => permissionNames[permission] || permission)
    return {
      title: '打包台缺少权限',
      detail: labels.length
        ? `需要授予：${labels.join('、')}。授权后无需重新安装插件。`
        : '插件声明的权限尚未全部授权；打开插件管理重新授权。',
    }
  }
  if (!panel.value) {
    return {
      title: '打包台没有工作区面板',
      detail: '插件清单里缺少 id 为 workbench 的面板。',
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

function close(): void {
  void router.push('/note')
}
</script>

<template>
  <section class="plugin-workbench-view" aria-label="打包台">
    <div v-if="!plugins.loaded || (plugins.loading && !plugin)" class="pack-boot" aria-hidden="true">
      <span class="pack-boot-rail" />
      <span class="pack-boot-main" />
    </div>

    <div v-else-if="blocked" class="plugin-workbench-state">
      <Puzzle :size="22" />
      <b>{{ blocked.title }}</b>
      <span>{{ blocked.detail }}</span>
      <span v-if="grantError" class="pack-grant-error">{{ grantError }}</span>
      <div class="pack-state-actions">
        <button v-if="plugin?.needsPermission && !plugin?.error" type="button" :disabled="granting" @click="grant">
          {{ granting ? '授权中…' : '授权并打开' }}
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
      <div v-if="!painted" class="pack-boot is-overlay" aria-hidden="true">
        <Package :size="18" />
        <span class="pack-boot-rail" />
        <span class="pack-boot-main" />
      </div>
    </template>
  </section>
</template>
