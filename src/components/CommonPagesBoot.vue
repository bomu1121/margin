<template>
  <div
    class="gitpane-boot"
    :class="{ 'is-overlay': overlay }"
    role="status"
    aria-busy="true"
    aria-label="正在读取常用页"
  >
    <div class="gitpane-boot-head" aria-hidden="true">
      <span class="gitpane-boot-brand">
        <span class="gitpane-boot-mark"><Bookmark :size="15" /></span>
        <span class="gitpane-boot-name">常用页</span>
      </span>
      <span class="gitpane-boot-context">收藏夹 + 页边浏览</span>
      <span class="gitpane-boot-actions">
        <span class="gitpane-boot-iconbtn"><Plus :size="14" /></span>
        <span class="gitpane-boot-iconbtn"><Search :size="14" /></span>
      </span>
    </div>
    <div class="gitpane-boot-body" aria-hidden="true">
      <aside class="gitpane-boot-rail">
        <div class="gitpane-boot-rail-head">
          <span class="gitpane-boot-bar is-count" />
          <span class="gitpane-boot-pill is-add" />
        </div>
        <span v-for="row in 5" :key="row" class="gitpane-boot-repo">
          <span class="gitpane-boot-avatar" />
          <span class="gitpane-boot-stack">
            <span class="gitpane-boot-bar is-name" />
            <span class="gitpane-boot-bar is-branch" />
          </span>
        </span>
      </aside>
      <div class="gitpane-boot-main">
        <div class="gitpane-boot-repohead">
          <span class="gitpane-boot-heading">
            <span class="gitpane-boot-bar is-repo-title" />
            <span class="gitpane-boot-bar is-repo-path" />
          </span>
          <span class="gitpane-boot-head-actions">
            <span class="gitpane-boot-pill is-action" />
          </span>
        </div>
        <div class="gitpane-boot-tabs">
          <span class="gitpane-boot-bar is-tab" />
          <span class="gitpane-boot-bar is-tab is-second" />
        </div>
        <div class="gitpane-boot-rows">
          <div v-for="group in 2" :key="group" class="gitpane-boot-group">
            <span class="gitpane-boot-bar is-group" />
            <span v-for="row in 4" :key="row" class="gitpane-boot-row">
              <span class="gitpane-boot-file" />
              <span class="gitpane-boot-bar is-file" />
              <span class="gitpane-boot-letter" />
            </span>
          </div>
        </div>
      </div>
    </div>
    <div class="gitpane-boot-status" aria-hidden="true">
      <span class="gitpane-boot-bar is-status" />
      <span class="gitpane-boot-bar is-status is-mid" />
      <span class="gitpane-boot-bar is-status is-short" />
      <span class="gitpane-boot-live">
        <span class="gitpane-boot-dot" />本机收藏 · 不参与同步
      </span>
    </div>
  </div>
</template>

<script setup lang="ts">
import { Bookmark, Plus, Search } from 'lucide-vue-next'

withDefaults(defineProps<{ overlay?: boolean }>(), { overlay: false })
</script>
