<template>
  <div
    class="pane-boot packpane-boot"
    :class="{ 'is-overlay': overlay }"
    role="status"
    aria-busy="true"
    aria-label="正在读取打包台"
  >
    <header class="pane-boot-head">
      <span class="pane-boot-brand">
        <span class="pane-boot-mark"><Package :size="14" /></span>
        <span class="pane-boot-name">打包台</span>
        <span class="pane-boot-sub">构建与 SSH 发布</span>
      </span>
    </header>
    <div class="pane-boot-line" aria-hidden="true" />
    <div class="pane-boot-quiet">正在读取打包台…</div>
  </div>
</template>

<script setup lang="ts">
import { Package } from 'lucide-vue-next'


withDefaults(defineProps<{ overlay?: boolean }>(), { overlay: false })
</script>
