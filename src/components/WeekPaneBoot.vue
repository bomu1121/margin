<template>
  <div
    class="pane-boot weekpane-boot"
    :class="{ 'is-overlay': overlay }"
    role="status"
    aria-busy="true"
    aria-label="正在读取 WeekPane"
  >
    <header class="pane-boot-head">
      <span class="pane-boot-brand">
        <span class="pane-boot-mark"><CalendarRange :size="14" /></span>
        <span class="pane-boot-name">WeekPane</span>
        <span class="pane-boot-sub">周报工作台</span>
      </span>
      <span class="pane-boot-head-end" aria-hidden="true">
        <span class="pane-boot-icon"><PanelRight :size="14" /></span>
      </span>
    </header>
    <div class="pane-boot-line" aria-hidden="true" />
    <div class="pane-boot-quiet">正在读取周报…</div>
  </div>
</template>

<script setup lang="ts">
import { CalendarRange, PanelRight } from 'lucide-vue-next'


withDefaults(defineProps<{ overlay?: boolean }>(), { overlay: false })
</script>
