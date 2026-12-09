<script setup lang="ts">
withDefaults(defineProps<{ overlay?: boolean }>(), { overlay: false })
</script>

<template>
  <div class="resourcepane-boot" :class="{ 'is-overlay': overlay }" aria-hidden="true">
    <header class="resourcepane-boot-head">
      <div class="resourcepane-boot-heading">
        <span class="resourcepane-boot-bar is-kicker" />
        <span class="resourcepane-boot-bar is-title" />
        <span class="resourcepane-boot-bar is-lede" />
        <span class="resourcepane-boot-bar is-lede is-short" />
      </div>
      <div class="resourcepane-boot-actions">
        <span class="resourcepane-boot-bar is-action" />
        <span class="resourcepane-boot-bar is-action" />
        <span class="resourcepane-boot-bar is-action is-danger" />
      </div>
    </header>

    <section class="resourcepane-boot-cards">
      <article v-for="index in 6" :key="index" class="resourcepane-boot-card">
        <span class="resourcepane-boot-bar is-label" />
        <span class="resourcepane-boot-bar is-value" />
        <span class="resourcepane-boot-bar is-meta" />
      </article>
    </section>

    <section class="resourcepane-boot-panels">
      <article v-for="index in 3" :key="index" class="resourcepane-boot-panel">
        <span class="resourcepane-boot-bar is-panel-head" />
        <span class="resourcepane-boot-chart" />
      </article>
    </section>

    <section class="resourcepane-boot-table">
      <span class="resourcepane-boot-bar is-panel-head" />
      <span v-for="index in 8" :key="index" class="resourcepane-boot-row">
        <span class="resourcepane-boot-bar is-cell" />
        <span class="resourcepane-boot-bar is-cell is-wide" />
        <span class="resourcepane-boot-bar is-cell" />
        <span class="resourcepane-boot-bar is-cell is-short" />
      </span>
    </section>
  </div>
</template>

<style scoped>
.resourcepane-boot {
  display: flex;
  width: 100%;
  height: 100%;
  min-height: 0;
  flex-direction: column;
  gap: 14px;
  padding: 22px 26px;
  overflow: hidden;
  background: var(--shell-surface);
  color: var(--shell-ink);
}
.resourcepane-boot.is-overlay { position: absolute; inset: 0; z-index: 2; pointer-events: none; }
.resourcepane-boot-head { display: flex; align-items: flex-start; justify-content: space-between; gap: 20px; }
.resourcepane-boot-heading { display: flex; min-width: 0; flex: 1; flex-direction: column; gap: 8px; }
.resourcepane-boot-actions { display: flex; gap: 8px; padding-top: 6px; }
.resourcepane-boot-cards { display: grid; grid-template-columns: repeat(6, minmax(0, 1fr)); gap: 10px; }
.resourcepane-boot-card,
.resourcepane-boot-panel,
.resourcepane-boot-table {
  border: 1px solid var(--shell-border, #e5e5e5);
  border-radius: 8px;
  background: color-mix(in srgb, var(--shell-surface, #fff) 88%, var(--shell-hover, #eee));
}
.resourcepane-boot-card { display: flex; min-height: 84px; flex-direction: column; gap: 10px; padding: 13px; }
.resourcepane-boot-panels { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 10px; }
.resourcepane-boot-panel { display: flex; height: 112px; flex-direction: column; gap: 12px; padding: 13px; }
.resourcepane-boot-table { display: flex; flex: 1; min-height: 0; flex-direction: column; gap: 9px; padding: 13px; }
.resourcepane-boot-row { display: grid; grid-template-columns: 70px minmax(0, 1fr) 90px 90px; gap: 12px; }
.resourcepane-boot-bar { display: block; border-radius: 3px; background: var(--shell-hover, #ececec); }
.resourcepane-boot-bar.is-kicker { width: 120px; height: 6px; }
.resourcepane-boot-bar.is-title { width: 240px; height: 24px; border-radius: 5px; }
.resourcepane-boot-bar.is-lede { width: 64%; height: 7px; }
.resourcepane-boot-bar.is-lede.is-short { width: 48%; }
.resourcepane-boot-bar.is-action { width: 78px; height: 28px; border-radius: 5px; }
.resourcepane-boot-bar.is-action.is-danger { width: 92px; }
.resourcepane-boot-bar.is-label { width: 58px; height: 6px; }
.resourcepane-boot-bar.is-value { width: 86px; height: 20px; border-radius: 4px; }
.resourcepane-boot-bar.is-meta { width: 72%; height: 6px; }
.resourcepane-boot-bar.is-panel-head { width: 140px; height: 8px; }
.resourcepane-boot-bar.is-cell { height: 7px; }
.resourcepane-boot-bar.is-cell.is-wide { width: 88%; }
.resourcepane-boot-bar.is-cell.is-short { width: 54%; }
.resourcepane-boot-chart {
  flex: 1;
  border-radius: 5px;
  background: linear-gradient(180deg, var(--shell-hover, #ececec), transparent);
  opacity: 0.75;
}
@media (max-width: 980px) {
  .resourcepane-boot-cards { grid-template-columns: repeat(3, minmax(0, 1fr)); }
  .resourcepane-boot-panels { grid-template-columns: 1fr; }
}
</style>
