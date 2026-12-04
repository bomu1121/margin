<script setup lang="ts">
import { computed } from 'vue'
import { Check, Monitor, Moon, RotateCcw, Sun } from 'lucide-vue-next'

import { THEMES, type ThemeDefinition, type ThemeMode } from '../../lib/theme'
import { appearance, currentModeLabel, resetAppearance, resolvedMode, setTheme, setThemeMode } from '../../stores/appearance'

const modeOptions: { id: ThemeMode; label: string; icon: typeof Monitor }[] = [
  { id: 'system', label: '跟随系统', icon: Monitor },
  { id: 'light', label: '浅色', icon: Sun },
  { id: 'dark', label: '深色', icon: Moon },
]

const currentTheme = computed(() => THEMES.find((theme) => theme.id === appearance.theme) ?? THEMES[0])
const currentMode = computed(() => currentModeLabel())
const isDefault = computed(() => appearance.theme === 'neutral' && appearance.mode === 'system')

function swatchStyle(theme: ThemeDefinition): Record<string, string> {
  const preview = theme.preview[resolvedMode.value]
  return {
    '--swatch-bg': preview.bg,
    '--swatch-surface': preview.surface,
    '--swatch-rail': preview.rail,
    '--swatch-ink': preview.ink,
    '--swatch-accent': preview.accent,
    '--swatch-line': preview.line,
  }
}
</script>

<template>
  <div class="settings-panel-body">
    <header class="settings-section-head">
      <div>
        <h1>外观</h1>
        <p>明暗模式与主题。主题只保存在本机，不写入笔记库，也不会覆盖其他设备。</p>
      </div>
      <button type="button" class="settings-ghost-btn" :disabled="isDefault" @click="resetAppearance">
        <RotateCcw :size="13" />恢复默认
      </button>
    </header>

    <section class="settings-group">
      <div class="settings-group-head">
        <h2>明暗模式</h2>
        <p>跟随系统会随操作系统的浅色 / 深色实时切换。</p>
      </div>
      <div class="settings-row">
        <div class="settings-row-copy">
          <b>界面模式</b>
          <span>当前：{{ currentTheme.label }} · {{ currentMode }}</span>
        </div>
        <div class="settings-segment" role="group" aria-label="明暗模式">
          <button
            v-for="option in modeOptions"
            :key="option.id"
            type="button"
            :class="{ 'is-active': appearance.mode === option.id }"
            :aria-pressed="appearance.mode === option.id"
            @click="setThemeMode(option.id)"
          >
            <component :is="option.icon" :size="13" aria-hidden="true" />
            {{ option.label }}
          </button>
        </div>
      </div>
    </section>

    <section class="settings-group">
      <div class="settings-group-head">
        <h2>主题</h2>
        <p>点击立即应用。预览会跟随当前明暗模式。</p>
      </div>
      <div class="settings-theme-list" role="radiogroup" aria-label="主题">
        <button
          v-for="theme in THEMES"
          :key="theme.id"
          type="button"
          role="radio"
          class="settings-theme-row"
          :aria-checked="appearance.theme === theme.id"
          @click="setTheme(theme.id)"
        >
          <span class="settings-theme-swatch" :style="swatchStyle(theme)" aria-hidden="true">
            <i class="settings-theme-swatch-rail"></i>
            <i class="settings-theme-swatch-line"></i>
            <i class="settings-theme-swatch-line is-short"></i>
            <i class="settings-theme-swatch-dot"></i>
          </span>
          <span class="settings-theme-copy">
            <b>{{ theme.label }}</b>
            <span>{{ theme.tagline }}</span>
          </span>
          <Check v-if="appearance.theme === theme.id" :size="15" class="settings-theme-check" aria-hidden="true" />
        </button>
      </div>
    </section>
  </div>
</template>
