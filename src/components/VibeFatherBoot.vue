<template>
  <div
    class="pane-boot vibefather-boot"
    :class="{ 'is-overlay': overlay }"
    role="status"
    aria-busy="true"
    aria-label="正在读取 VibeFather 工作台"
  >
    <header class="pane-boot-head">
      <span class="pane-boot-brand">
        <span class="pane-boot-mark"><GraduationCap :size="14" /></span>
        <span class="pane-boot-name">VibeFather 学习</span>
        <span class="pane-boot-sub">教程 · 项目 · 一键启动</span>
      </span>
    </header>
    <div class="pane-boot-line" aria-hidden="true" />
    <div class="pane-boot-quiet">正在读取 VibeFather 工作台…</div>
  </div>
</template>

<script setup lang="ts">
import { GraduationCap } from 'lucide-vue-next'

withDefaults(defineProps<{ overlay?: boolean }>(), { overlay: false })
</script>
