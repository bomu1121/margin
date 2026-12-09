<template>
  <div
    class="commonpages-boot"
    :class="{ 'is-overlay': overlay, 'is-rail-only': railOnly }"
    role="status"
    aria-busy="true"
    aria-label="正在读取常用页"
  >
    <header v-if="!railOnly" class="commonpages-boot-chrome" aria-hidden="true">
      <div class="commonpages-boot-tabs">
        <span class="commonpages-boot-ptab"><i /></span>
        <span class="commonpages-boot-tab"><i /><b /></span>
        <span class="commonpages-boot-newtab"><Plus :size="12" /></span>
      </div>
      <div class="commonpages-boot-toolbar">
        <span class="commonpages-boot-nav"><i /><i /><i /></span>
        <span class="commonpages-boot-address"><i /><b /></span>
        <span class="commonpages-boot-tool" />
      </div>
    </header>

    <div class="commonpages-boot-body" aria-hidden="true">
      <aside class="commonpages-boot-rail">
        <header class="commonpages-boot-rail-head">
          <span class="commonpages-boot-mark"><Bookmark :size="14" /></span>
          <span class="commonpages-boot-stack">
            <span class="commonpages-boot-bar is-name" />
            <span class="commonpages-boot-bar is-sub" />
          </span>
          <span class="commonpages-boot-add"><Plus :size="13" /></span>
        </header>
        <div class="commonpages-boot-search"><Search :size="12" /><span /></div>
        <div class="commonpages-boot-tools">
          <span class="commonpages-boot-select" />
          <span class="commonpages-boot-sort"><i /><i /></span>
        </div>
        <div class="commonpages-boot-grouphead">
          <span class="commonpages-boot-dot" />
          <span class="commonpages-boot-bar is-group" />
        </div>
        <div class="commonpages-boot-rows">
          <span v-for="row in 8" :key="row" class="commonpages-boot-row">
            <i />
            <span class="commonpages-boot-copy">
              <b />
              <small />
            </span>
          </span>
        </div>
      </aside>

      <span v-if="!railOnly" class="commonpages-boot-split" />
      <div v-if="!railOnly" class="commonpages-boot-window">
        <div class="commonpages-boot-page">
          <span class="commonpages-boot-page-mark"><Globe2 :size="21" /></span>
          <span class="commonpages-boot-bar is-page-title" />
          <span class="commonpages-boot-bar is-page-copy" />
          <span class="commonpages-boot-page-hints"><i /><i /></span>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { Bookmark, Globe2, Plus, Search } from 'lucide-vue-next'

withDefaults(defineProps<{ overlay?: boolean; railOnly?: boolean }>(), {
  overlay: false,
  railOnly: false,
})
</script>
