<template>
  <div
    class="pane-boot groupferry-boot"
    :class="{ 'is-overlay': overlay }"
    role="status"
    aria-busy="true"
    aria-label="正在读取群渡"
  >
    <header class="pane-boot-head">
      <span class="pane-boot-brand">
        <span class="pane-boot-mark"><Send :size="14" /></span>
        <span class="pane-boot-name">群渡 GroupFerry</span>
        <span class="pane-boot-sub">转发与记录</span>
      </span>
    </header>
    <div class="pane-boot-line" aria-hidden="true" />
    <div class="pane-boot-quiet">正在读取群渡数据…</div>
  </div>
</template>

<script setup lang="ts">
import { Send } from 'lucide-vue-next'

withDefaults(defineProps<{ overlay?: boolean }>(), { overlay: false })
</script>
