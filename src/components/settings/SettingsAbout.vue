<script setup lang="ts">
import { computed } from 'vue'
import { currentModeLabel, appearance } from '../../stores/appearance'
import { THEMES } from '../../lib/theme'
import { library } from '../../stores/library'

const themeLabel = computed(() => (THEMES.find((theme) => theme.id === appearance.theme) ?? THEMES[0]).label)
</script>

<template>
  <div class="settings-panel-body">
    <header class="settings-section-head">
      <div>
        <h1>关于</h1>
        <p>页边笔记 · 本地优先的 Markdown 阅读与制作工具。</p>
      </div>
    </header>

    <section class="settings-group">
      <div class="settings-about-hero">
        <span class="settings-about-mark">页</span>
        <div>
          <b>页边笔记</b>
          <span>0.1.0 · Tauri 2 · Vue 3</span>
        </div>
      </div>
      <div class="settings-kv-list">
        <div><span>当前主题</span><b>{{ themeLabel }} · {{ currentModeLabel() }}</b></div>
        <div><span>笔记库</span><b :title="library.vault || ''">{{ library.vault || '尚未选择' }}</b></div>
        <div><span>笔记 / 标注</span><b>{{ library.stats?.notes ?? '—' }} / {{ library.stats?.annotations ?? '—' }}</b></div>
      </div>
    </section>

    <section class="settings-group">
      <div class="settings-group-head"><h2>边界</h2></div>
      <ul class="settings-note-list">
        <li>笔记是普通 Markdown，不被应用锁定；索引和标注是本地附属数据。</li>
        <li>制作任务的模型调用、转写和检索都使用你自己配置的服务商与 Key。</li>
        <li>主题与阅读偏好只保存在本机，不参与云同步。</li>
      </ul>
    </section>
  </div>
</template>
