<template>
  <div
    class="pane-boot commonpages-boot is-overlay is-rail-only"
    role="status"
    aria-busy="true"
    aria-label="正在读取常用页"
  >
    <header class="pane-boot-head">
      <span class="pane-boot-name">固定页</span>
      <span class="pane-boot-head-end" aria-hidden="true">
        <span class="pane-boot-icon"><Plus :size="14" /></span>
      </span>
    </header>
    <div class="pane-boot-line" aria-hidden="true" />
    <div class="pane-boot-quiet is-rail">正在读取…</div>
  </div>
</template>

<script setup lang="ts">
import { Plus } from 'lucide-vue-next'

</script>
