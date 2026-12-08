<template>
  <div
    class="pane-boot"
    :class="{ 'is-overlay': overlay }"
    role="status"
    aria-busy="true"
    :aria-label="`正在加载 ${title}`"
  >
    <div class="pane-boot-head" aria-hidden="true">
      <span class="pane-boot-mark" />
      <span class="pane-boot-name">{{ title }}</span>
      <span class="pane-boot-hint">{{ hint }}</span>
    </div>
    <div class="pane-boot-body" aria-hidden="true">
      <div v-for="row in 4" :key="row" class="pane-boot-card" :class="`is-${row}`">
        <span class="pane-boot-bar is-title" />
        <span class="pane-boot-bar is-meta" />
        <span class="pane-boot-bar is-line" />
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
withDefaults(
  defineProps<{
    overlay?: boolean
    title?: string
    hint?: string
  }>(),
  { overlay: false, title: '插件工作台', hint: '正在加载插件页面' },
)
</script>

<style scoped>
.pane-boot {
  display: flex;
  width: 100%;
  height: 100%;
  min-height: 0;
  flex-direction: column;
  background: var(--shell-surface);
}
.pane-boot.is-overlay {
  position: absolute;
  inset: 0;
  z-index: 2;
  pointer-events: none;
}
.pane-boot-head {
  display: flex;
  height: 46px;
  flex: none;
  align-items: center;
  gap: 10px;
  padding: 0 16px;
  border-bottom: 1px solid var(--shell-border);
}
.pane-boot-mark {
  width: 18px;
  height: 18px;
  border-radius: 5px;
  background: var(--shell-hover);
}
.pane-boot-name {
  font-size: 13px;
  font-weight: 600;
  color: var(--shell-ink);
}
.pane-boot-hint {
  font-size: 11.5px;
  color: var(--shell-ink-3);
}
.pane-boot-body {
  display: grid;
  flex: 1;
  min-height: 0;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 12px;
  padding: 16px;
  align-content: start;
}
.pane-boot-card {
  display: flex;
  height: 96px;
  flex-direction: column;
  gap: 9px;
  padding: 14px;
  border: 1px solid var(--shell-border-light, var(--shell-border));
  border-radius: 10px;
  background: var(--shell-canvas, var(--shell-surface));
}
.pane-boot-bar {
  height: 8px;
  border-radius: 4px;
  background: linear-gradient(
    90deg,
    var(--shell-hover) 0%,
    var(--shell-pressed, var(--shell-hover)) 50%,
    var(--shell-hover) 100%
  );
  background-size: 200% 100%;
  animation: pane-boot-shimmer 1.6s ease-in-out infinite;
}
.pane-boot-bar.is-title {
  width: 42%;
  height: 12px;
}
.pane-boot-bar.is-meta {
  width: 68%;
}
.pane-boot-bar.is-line {
  width: 86%;
  margin-top: auto;
}
.pane-boot-card.is-1 .pane-boot-bar.is-title { width: 38%; }
.pane-boot-card.is-3 .pane-boot-bar.is-meta { width: 54%; }
@keyframes pane-boot-shimmer {
  0% { background-position: 120% 0; }
  100% { background-position: -20% 0; }
}
@media (max-width: 720px) {
  .pane-boot-body {
    grid-template-columns: minmax(0, 1fr);
  }
}
</style>
