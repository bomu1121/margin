<template>
  <div
    class="pane-boot gitpane-boot"
    :class="{ 'is-overlay': overlay }"
    role="status"
    aria-busy="true"
    aria-label="正在读取 GitPane"
  >
    <header class="pane-boot-head">
      <span class="pane-boot-brand">
        <span class="pane-boot-mark"><GitBranch :size="14" /></span>
        <span class="pane-boot-name">GitPane</span>
        <span class="pane-boot-sub">多仓库 Git 工作台</span>
      </span>
      <span class="pane-boot-head-end" aria-hidden="true">
        <span class="pane-boot-icon"><Plus :size="14" /></span>
        <span class="pane-boot-icon"><RotateCw :size="14" /></span>
      </span>
    </header>
    <div class="pane-boot-line" aria-hidden="true" />
    <div class="pane-boot-quiet">正在读取仓库…</div>
  </div>
</template>

<script setup lang="ts">
import { GitBranch, Plus, RotateCw } from 'lucide-vue-next'


withDefaults(defineProps<{ overlay?: boolean }>(), { overlay: false })
</script>
