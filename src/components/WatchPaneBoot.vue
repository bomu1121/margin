<template>
  <div
    class="pane-boot watchpane-boot"
    :class="{ 'is-overlay': overlay }"
    role="status"
    aria-busy="true"
    aria-label="正在读取待看"
  >
    <aside class="watch-boot-side">
      <header class="watch-boot-side-head">
        <span class="pane-boot-name">收藏夹</span>
      </header>
      <div class="pane-boot-quiet is-rail">正在读取…</div>
    </aside>
    <div class="watch-boot-main">
      <header class="pane-boot-head">
        <span class="pane-boot-brand">
          <span class="pane-boot-mark"><ListVideo :size="14" /></span>
          <span class="pane-boot-name">待看</span>
          <span class="pane-boot-sub">B 站视频收束</span>
        </span>
      </header>
      <div class="pane-boot-line" aria-hidden="true" />
      <div class="pane-boot-quiet">正在读取待看…</div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ListVideo } from 'lucide-vue-next'

withDefaults(defineProps<{ overlay?: boolean }>(), { overlay: false })
</script>
