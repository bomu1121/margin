<script setup lang="ts">
import { computed, ref } from 'vue'
import { KeyRound, LogOut } from 'lucide-vue-next'

import * as api from '../../lib/api'
import { production, refreshSettings } from '../../stores/production'

const emit = defineEmits<{ login: []; subscriptions: [] }>()

const busy = ref(false)
const error = ref('')
const connected = computed(() => Boolean(production.account))
const avatar = computed(() => {
  const face = production.account?.face
  if (!face) return ''
  if (face.startsWith('//')) return `https:${face}`
  if (face.startsWith('http://')) return `https://${face.slice(7)}`
  return face
})

async function logout(): Promise<void> {
  if (busy.value) return
  busy.value = true
  error.value = ''
  try {
    await api.productionBiliLogout()
    await refreshSettings()
  } catch (cause) {
    error.value = api.errorText(cause)
  } finally {
    busy.value = false
  }
}
</script>

<template>
  <div class="settings-panel-body">
    <section class="settings-group">
      <div class="settings-group-head">
        <h2>账号</h2>
        <p>公开视频链接不需要登录；收藏夹、稍后再看和 UP 订阅需要账号。</p>
      </div>
      <div class="settings-account-row">
        <img v-if="avatar" class="settings-account-avatar is-image" :src="avatar" alt="" referrerpolicy="no-referrer" loading="lazy" />
        <span v-else class="settings-account-avatar">{{ production.account?.name?.slice(0, 1) || '?' }}</span>
        <span class="settings-account-copy">
          <b>{{ production.account?.name || '未登录' }}</b>
          <span>{{ connected ? `UID ${production.account?.mid}` : '登录后才能读取收藏夹和订阅列表' }}</span>
        </span>
        <span class="settings-status-pill" :class="{ 'is-ok': connected }">{{ connected ? '已连接' : '未登录' }}</span>
        <div class="settings-action-row">
          <button type="button" class="settings-ghost-btn" @click="emit('login')">
            <KeyRound :size="13" />{{ connected ? '重新登录' : '扫码登录' }}
          </button>
          <button v-if="connected" type="button" class="settings-ghost-btn" :disabled="busy" @click="logout">
            <LogOut :size="13" />退出登录
          </button>
        </div>
      </div>
      <p v-if="error" class="settings-inline-error" role="alert">{{ error }}</p>
    </section>

    <section class="settings-group">
      <div class="settings-group-head settings-group-head-inline">
        <div>
          <h2>登录后可做什么</h2>
          <p>登录态只保存在本机，不写入笔记库，也不参与云同步。</p>
        </div>
        <button type="button" class="settings-ghost-btn" @click="emit('subscriptions')">管理 UP 订阅</button>
      </div>
      <div class="settings-scope-list">
        <div><b>收藏夹 / 稍后再看</b><span>制作时直接读取链接，不需要手动复制视频地址。</span></div>
        <div><b>UP 订阅</b><span>在「自动化」里定时检查更新；登录过期或风控时会自动退避并暂停请求。</span></div>
        <div><b>本机保存</b><span>Cookie 与账号信息只留在当前设备，不随云同步迁移。</span></div>
      </div>
    </section>
  </div>
</template>
