<template>
  <div
    class="weekpane-boot"
    :class="{ 'is-overlay': overlay }"
    role="status"
    aria-busy="true"
    aria-label="正在读取 WeekPane"
  >
    <header class="weekpane-boot-top" aria-hidden="true">
      <span class="weekpane-boot-brand">
        <span class="weekpane-boot-mark"><CalendarRange :size="14" /></span>
        <span class="weekpane-boot-name">WeekPane</span>
        <span class="weekpane-boot-sub">周报工作台</span>
      </span>
      <span class="weekpane-boot-context">
        <span class="weekpane-boot-bar is-repo" />
        <span class="weekpane-boot-dot" />
        <span class="weekpane-boot-bar is-range" />
      </span>
      <span class="weekpane-boot-actions">
        <span class="weekpane-boot-pill is-action" />
        <span class="weekpane-boot-pill is-primary" />
      </span>
    </header>

    <div class="weekpane-boot-body" aria-hidden="true">
      <aside class="weekpane-boot-setup">
        <div class="weekpane-boot-section">
          <span class="weekpane-boot-bar is-label" />
          <div class="weekpane-boot-repo-card">
            <span class="weekpane-boot-repo-icon"><Folder :size="13" /></span>
            <span class="weekpane-boot-stack">
              <span class="weekpane-boot-bar is-name" />
              <span class="weekpane-boot-bar is-path" />
            </span>
          </div>
          <div class="weekpane-boot-chips">
            <span v-for="row in 3" :key="row" class="weekpane-boot-chip" />
          </div>
        </div>
        <div class="weekpane-boot-section">
          <span class="weekpane-boot-bar is-label" />
          <div class="weekpane-boot-segmented">
            <span v-for="row in 4" :key="row" class="weekpane-boot-segment" :class="{ 'is-active': row === 1 }" />
          </div>
          <span class="weekpane-boot-bar is-field" />
          <span class="weekpane-boot-bar is-field" />
        </div>
        <div class="weekpane-boot-section">
          <span class="weekpane-boot-bar is-label" />
          <span class="weekpane-boot-bar is-copy" />
          <span class="weekpane-boot-bar is-copy is-short" />
          <span class="weekpane-boot-bar is-field is-tall" />
        </div>
      </aside>

      <main class="weekpane-boot-report">
        <div class="weekpane-boot-toolbar">
          <span class="weekpane-boot-status-dot" />
          <span class="weekpane-boot-bar is-status" />
          <span class="weekpane-boot-pill is-tool" />
          <span class="weekpane-boot-pill is-tool is-wide" />
        </div>
        <div class="weekpane-boot-scroll">
          <article class="weekpane-boot-paper">
            <div class="weekpane-boot-paper-head">
              <span class="weekpane-boot-stamp">
                <span class="weekpane-boot-bar is-stamp-label" />
                <span class="weekpane-boot-bar is-stamp-number" />
              </span>
              <span class="weekpane-boot-heading">
                <span class="weekpane-boot-bar is-kicker" />
                <span class="weekpane-boot-bar is-title" />
                <span class="weekpane-boot-bar is-meta" />
              </span>
            </div>
            <div class="weekpane-boot-stats">
              <span v-for="row in 4" :key="row" class="weekpane-boot-stat">
                <span class="weekpane-boot-bar is-stat-number" />
                <span class="weekpane-boot-bar is-stat-label" />
              </span>
              <span class="weekpane-boot-heat">
                <span v-for="row in 7" :key="row" class="weekpane-boot-heat-bar" :style="{ height: `${8 + (row % 4) * 5}px` }" />
              </span>
            </div>
            <div class="weekpane-boot-body-lines">
              <span class="weekpane-boot-bar is-lede" />
              <span class="weekpane-boot-bar is-lede is-mid" />
              <span class="weekpane-boot-bar is-section-title" />
              <span v-for="row in 4" :key="row" class="weekpane-boot-line">
                <span class="weekpane-boot-bullet" />
                <span class="weekpane-boot-bar" :class="row === 2 ? 'is-line-mid' : 'is-line'" />
                <span v-if="row < 3" class="weekpane-boot-echip" />
              </span>
              <span class="weekpane-boot-bar is-section-title is-second" />
              <span v-for="row in 3" :key="row" class="weekpane-boot-line">
                <span class="weekpane-boot-bullet" />
                <span class="weekpane-boot-bar" :class="row === 3 ? 'is-line-short' : 'is-line'" />
              </span>
            </div>
          </article>
        </div>
      </main>

      <aside class="weekpane-boot-evidence">
        <div class="weekpane-boot-evidence-head">
          <span class="weekpane-boot-stack">
            <span class="weekpane-boot-bar is-label" />
            <span class="weekpane-boot-bar is-evidence-count" />
          </span>
          <PanelRight :size="14" />
        </div>
        <div class="weekpane-boot-evidence-tools">
          <span class="weekpane-boot-search" />
          <span class="weekpane-boot-bar is-tabs" />
        </div>
        <div class="weekpane-boot-commits">
          <span v-for="row in 7" :key="row" class="weekpane-boot-commit">
            <span class="weekpane-boot-commit-check" />
            <span class="weekpane-boot-stack">
              <span class="weekpane-boot-bar is-commit" />
              <span class="weekpane-boot-bar is-commit-meta" />
            </span>
            <span class="weekpane-boot-bar is-evidence-id" />
          </span>
        </div>
      </aside>
    </div>
  </div>
</template>

<script setup lang="ts">
import { CalendarRange, Folder, PanelRight } from 'lucide-vue-next'

withDefaults(defineProps<{ overlay?: boolean }>(), { overlay: false })
</script>
