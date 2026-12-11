<template>
  <div
    class="pane-boot resourcepane-boot"
    :class="{ 'is-overlay': overlay }"
    role="status"
    aria-busy="true"
    aria-label="正在读取 ResourcePane"
  >
    <header class="pane-boot-head">
      <span class="pane-boot-brand">
        <span class="pane-boot-mark"><Gauge :size="14" /></span>
        <span class="pane-boot-name">ResourcePane</span>
        <span class="pane-boot-sub">算力资源工作台</span>
      </span>
    </header>
    <div class="pane-boot-line" aria-hidden="true" />
    <div class="pane-boot-quiet">正在读取资源数据…</div>
  </div>
</template>

<script setup lang="ts">
import { Gauge } from 'lucide-vue-next'


withDefaults(defineProps<{ overlay?: boolean }>(), { overlay: false })
</script>
