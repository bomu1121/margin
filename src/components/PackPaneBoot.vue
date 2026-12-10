<script setup lang="ts">
import { GitBranch, Package, RefreshCw } from 'lucide-vue-next'

withDefaults(defineProps<{ overlay?: boolean }>(), { overlay: false })
</script>

<template>
  <div
    class="pack-boot"
    :class="{ 'is-overlay': overlay }"
    role="status"
    aria-busy="true"
    aria-label="正在读取打包台"
  >
    <header class="pack-boot-head" aria-hidden="true">
      <div class="pack-boot-brand">
        <span class="pack-boot-mark"><Package :size="14" /></span>
        <span class="pack-boot-brand-copy">
          <b>打包台</b>
          <small>固定项目 · dist.zip</small>
        </span>
      </div>
      <div class="pack-boot-head-actions">
        <span class="pack-boot-chip"><i /><span class="pack-boot-bar is-chip" /></span>
        <span class="pack-boot-bar is-theme" />
        <span class="pack-boot-btn"><RefreshCw :size="13" /><span class="pack-boot-bar is-btn" /></span>
      </div>
    </header>

    <div class="pack-boot-body" aria-hidden="true">
      <aside class="pack-boot-rail">
        <span class="pack-boot-bar is-kicker" />
        <span v-for="row in 2" :key="row" class="pack-boot-project">
          <i />
          <span class="pack-boot-project-copy">
            <b />
            <small />
            <em />
          </span>
        </span>
        <span class="pack-boot-note" />
        <span class="pack-boot-icon" />
        <span class="pack-boot-bar is-history-head" />
        <span v-for="row in 3" :key="row" class="pack-boot-history"><i /><b /></span>
      </aside>

      <section class="pack-boot-main">
        <header class="pack-boot-hero">
          <span class="pack-boot-hero-copy">
            <span class="pack-boot-bar is-kicker" />
            <span class="pack-boot-bar is-title" />
            <span class="pack-boot-bar is-path" />
          </span>
          <span class="pack-boot-stats">
            <span v-for="stat in 4" :key="stat" class="pack-boot-stat"><i /><b /></span>
          </span>
        </header>

        <div class="pack-boot-columns">
          <article class="pack-boot-card is-branch">
            <header class="pack-boot-card-head">
              <span><i class="pack-boot-bar is-kicker" /><b class="pack-boot-bar is-card-title" /></span>
              <GitBranch :size="16" />
            </header>
            <div class="pack-boot-branch"><i /><b /><em /></div>
            <div class="pack-boot-field"><span /><i /></div>
            <span class="pack-boot-bar is-hint" />
          </article>

          <article class="pack-boot-card is-presets">
            <header class="pack-boot-card-head">
              <span><i class="pack-boot-bar is-kicker" /><b class="pack-boot-bar is-card-title" /></span>
              <span class="pack-boot-count" />
            </header>
            <div class="pack-boot-preset-grid">
              <span v-for="preset in 4" :key="preset" class="pack-boot-preset" :class="{ 'is-active': preset === 2 }">
                <b /><i /><small />
              </span>
            </div>
          </article>
        </div>

        <article class="pack-boot-card is-options">
          <div class="pack-boot-option-row">
            <span v-for="option in 4" :key="option" class="pack-boot-check"><i /><b /></span>
          </div>
          <span class="pack-boot-bar is-option-foot" />
        </article>

        <article class="pack-boot-card is-action">
          <div class="pack-boot-action-row">
            <span class="pack-boot-action-copy">
              <i class="pack-boot-bar is-kicker" />
              <b class="pack-boot-bar is-action-title" />
              <small class="pack-boot-bar is-hint" />
            </span>
            <span class="pack-boot-action-buttons"><i /><i /></span>
          </div>
          <span class="pack-boot-progress" />
          <div class="pack-boot-progress-meta"><span /><span /></div>
        </article>

        <article class="pack-boot-card is-console">
          <header class="pack-boot-card-head">
            <span><i class="pack-boot-bar is-kicker" /><b class="pack-boot-bar is-card-title" /></span>
            <span class="pack-boot-count" />
          </header>
          <span class="pack-boot-console"><i /><i /><i /></span>
        </article>
      </section>
    </div>
  </div>
</template>

<style scoped>
.pack-boot {
  display: flex;
  width: 100%;
  height: 100%;
  min-height: 0;
  flex-direction: column;
  overflow: hidden;
  background: var(--shell-canvas);
  color: var(--shell-ink);
}
.pack-boot.is-overlay {
  position: absolute;
  inset: 0;
  z-index: 2;
  pointer-events: none;
}
.pack-boot-head {
  display: flex;
  height: 52px;
  flex: none;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
  padding: 0 16px;
  border-bottom: 1px solid var(--shell-border);
  background: var(--shell-canvas);
}
.pack-boot-brand,
.pack-boot-head-actions {
  display: flex;
  align-items: center;
}
.pack-boot-brand { gap: 9px; }
.pack-boot-head-actions { gap: 8px; }
.pack-boot-mark {
  display: grid;
  width: 26px;
  height: 26px;
  place-items: center;
  border-radius: 6px;
  background: var(--shell-ink);
  color: var(--shell-canvas);
}
.pack-boot-brand-copy { display: flex; flex-direction: column; gap: 2px; }
.pack-boot-brand-copy b { font-family: var(--sans); font-size: 13px; font-weight: 600; line-height: 1.1; }
.pack-boot-brand-copy small { color: var(--shell-ink-3); font-size: 10.5px; line-height: 1.2; }
.pack-boot-chip,
.pack-boot-btn {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  border: 1px solid var(--shell-border);
  border-radius: 6px;
  color: var(--shell-ink-3);
}
.pack-boot-chip { height: 24px; padding: 0 9px; }
.pack-boot-chip i { width: 6px; height: 6px; border-radius: 50%; background: var(--shell-ink-3); }
.pack-boot-btn { height: 30px; padding: 0 10px; background: var(--shell-surface); }
.pack-boot-bar,
.pack-boot-project-copy b,
.pack-boot-project-copy small,
.pack-boot-project-copy em,
.pack-boot-preset b,
.pack-boot-preset i,
.pack-boot-preset small,
.pack-boot-check b,
.pack-boot-history i,
.pack-boot-history b {
  display: block;
  border-radius: 3px;
  background: var(--shell-hover);
}
.pack-boot-bar.is-chip { width: 48px; height: 6px; }
.pack-boot-bar.is-theme { width: 64px; height: 7px; }
.pack-boot-bar.is-btn { width: 22px; height: 7px; }
.pack-boot-body {
  display: grid;
  flex: 1;
  min-height: 0;
  grid-template-columns: 272px minmax(0, 1fr);
}
.pack-boot-rail {
  display: flex;
  min-height: 0;
  flex-direction: column;
  gap: 10px;
  padding: 18px 14px 18px 18px;
  border-right: 1px solid var(--shell-border);
  background: color-mix(in srgb, var(--shell-sidebar-bg) 74%, var(--shell-canvas));
}
.pack-boot-bar.is-kicker { width: 56px; height: 6px; }
.pack-boot-project {
  display: flex;
  min-height: 58px;
  gap: 9px;
  padding: 10px;
  border: 1px solid transparent;
  border-radius: 8px;
}
.pack-boot-project:first-of-type { border-color: var(--shell-border); background: var(--shell-surface); }
.pack-boot-project > i { width: 7px; height: 7px; margin-top: 5px; flex: none; border-radius: 50%; background: var(--shell-border-strong); }
.pack-boot-project-copy { display: flex; min-width: 0; flex: 1; flex-direction: column; gap: 5px; }
.pack-boot-project-copy b { width: 72%; height: 9px; }
.pack-boot-project-copy small { width: 92%; height: 7px; }
.pack-boot-project-copy em { width: 54%; height: 6px; }
.pack-boot-note { width: 94%; height: 7px; margin: 2px 2px 8px; }
.pack-boot-icon { width: 18px; height: 18px; margin-top: auto; border-radius: 5px; background: var(--shell-hover); }
.pack-boot-bar.is-history-head { width: 82px; height: 6px; margin-top: 2px; }
.pack-boot-history { display: flex; align-items: center; gap: 7px; height: 25px; padding: 0 8px; }
.pack-boot-history i { width: 9px; height: 9px; flex: none; }
.pack-boot-history b { width: 78%; height: 6px; }
.pack-boot-main {
  min-width: 0;
  min-height: 0;
  overflow: hidden;
  padding: 20px 24px 28px;
}
.pack-boot-hero { display: flex; align-items: flex-end; justify-content: space-between; gap: 22px; margin-bottom: 16px; }
.pack-boot-hero-copy { display: flex; min-width: 0; flex: 1; flex-direction: column; gap: 7px; }
.pack-boot-bar.is-title { width: min(360px, 44%); height: 24px; border-radius: 5px; }
.pack-boot-bar.is-path { width: min(520px, 68%); height: 8px; }
.pack-boot-stats { display: flex; flex: none; gap: 18px; }
.pack-boot-stat { display: flex; min-width: 74px; flex-direction: column; gap: 5px; }
.pack-boot-stat i { width: 44px; height: 6px; }
.pack-boot-stat b { width: 66px; height: 9px; }
.pack-boot-columns { display: grid; grid-template-columns: minmax(260px, 0.78fr) minmax(0, 1.22fr); gap: 12px; }
.pack-boot-card { min-width: 0; border: 1px solid var(--shell-border); border-radius: 10px; background: var(--shell-surface); }
.pack-boot-card-head { display: flex; align-items: flex-start; justify-content: space-between; gap: 12px; padding: 13px 14px 0; color: var(--shell-ink-3); }
.pack-boot-card-head > span:first-child { display: flex; flex-direction: column; gap: 6px; }
.pack-boot-bar.is-card-title { width: 68px; height: 10px; }
.pack-boot-branch { display: flex; align-items: center; gap: 7px; padding: 12px 14px 9px; }
.pack-boot-branch i { width: 7px; height: 7px; flex: none; border-radius: 50%; background: var(--shell-border-strong); }
.pack-boot-branch b { width: 58%; height: 8px; }
.pack-boot-branch em { width: 62px; height: 16px; margin-left: 3px; border-radius: 5px; }
.pack-boot-field { display: flex; gap: 7px; padding: 0 14px; }
.pack-boot-field span { height: 30px; flex: 1; border: 1px solid var(--shell-border); border-radius: 5px; background: var(--shell-canvas); }
.pack-boot-field i { width: 54px; height: 30px; border: 1px solid var(--shell-border); border-radius: 5px; background: var(--shell-hover); }
.pack-boot-bar.is-hint { width: 70%; height: 7px; margin: 9px 14px 13px; }
.pack-boot-preset-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 7px; padding: 10px 14px 13px; }
.pack-boot-preset { display: flex; min-height: 58px; flex-direction: column; gap: 5px; padding: 8px 9px; border: 1px solid var(--shell-border-light); border-radius: 7px; background: color-mix(in srgb, var(--shell-hover) 42%, var(--shell-surface)); }
.pack-boot-preset.is-active { border-color: color-mix(in srgb, var(--blue) 42%, var(--shell-border)); background: color-mix(in srgb, var(--blue) 5%, var(--shell-surface)); }
.pack-boot-preset b { width: 74%; height: 8px; }
.pack-boot-preset i { width: 92%; height: 6px; }
.pack-boot-preset small { width: 64%; height: 6px; }
.pack-boot-count { width: 22px; height: 22px; border: 1px solid var(--shell-border); border-radius: 6px; }
.pack-boot-card.is-options { margin-top: 12px; padding: 14px; }
.pack-boot-option-row { display: flex; align-items: center; gap: 18px; }
.pack-boot-check { display: flex; align-items: center; gap: 7px; }
.pack-boot-check i { width: 14px; height: 14px; border: 1px solid var(--shell-border-strong); border-radius: 3px; }
.pack-boot-check b { width: 92px; height: 8px; }
.pack-boot-bar.is-option-foot { width: 78%; height: 7px; margin-top: 13px; }
.pack-boot-card.is-action { margin-top: 12px; padding: 14px; }
.pack-boot-action-row { display: flex; align-items: center; justify-content: space-between; gap: 16px; }
.pack-boot-action-copy { display: flex; flex-direction: column; gap: 5px; }
.pack-boot-bar.is-action-title { width: 250px; height: 10px; }
.pack-boot-action-buttons { display: flex; gap: 7px; }
.pack-boot-action-buttons i { width: 86px; height: 30px; border-radius: 6px; background: var(--shell-hover); }
.pack-boot-action-buttons i:first-child { background: var(--shell-ink); opacity: 0.82; }
.pack-boot-progress { display: block; height: 5px; margin-top: 14px; border-radius: 3px; background: var(--shell-hover); }
.pack-boot-progress-meta { display: flex; justify-content: space-between; margin-top: 7px; }
.pack-boot-progress-meta span { width: 44px; height: 6px; border-radius: 3px; background: var(--shell-hover); }
.pack-boot-card.is-console { margin-top: 12px; overflow: hidden; }
.pack-boot-console { display: flex; height: 190px; flex-direction: column; gap: 9px; margin: 12px 14px 14px; padding: 14px; border-radius: 8px; background: #191918; }
.pack-boot-console i { width: 46%; height: 7px; border-radius: 3px; background: rgb(255 255 255 / 0.11); }
.pack-boot-console i:nth-child(2) { width: 62%; }
.pack-boot-console i:nth-child(3) { width: 34%; }
.pack-boot-bar,
.pack-boot-project,
.pack-boot-preset,
.pack-boot-console i {
  animation: pack-boot-pulse 1.5s ease-in-out infinite alternate;
}
@keyframes pack-boot-pulse {
  from { opacity: 0.62; }
  to { opacity: 1; }
}
@media (max-width: 1180px) {
  .pack-boot-body { grid-template-columns: 240px minmax(0, 1fr); }
  .pack-boot-main { padding: 18px 18px 24px; }
  .pack-boot-stats { gap: 12px; }
  .pack-boot-preset-grid { grid-template-columns: 1fr; }
}
@media (max-width: 900px) {
  .pack-boot-body { display: flex; flex-direction: column; }
  .pack-boot-rail { flex-direction: row; flex-wrap: wrap; align-items: center; gap: 8px; padding: 12px 16px; border-right: 0; border-bottom: 1px solid var(--shell-border); }
  .pack-boot-rail > .pack-boot-bar,
  .pack-boot-note,
  .pack-boot-icon,
  .pack-boot-history { display: none; }
  .pack-boot-project { min-width: 180px; flex: 1; }
  .pack-boot-main { padding: 16px; }
  .pack-boot-hero { align-items: flex-start; flex-direction: column; gap: 12px; }
  .pack-boot-stats { width: 100%; justify-content: space-between; }
  .pack-boot-columns { grid-template-columns: 1fr; }
}
@media (max-width: 640px) {
  .pack-boot-head { min-height: 56px; padding: 0 14px; }
  .pack-boot-chip,
  .pack-boot-bar.is-theme { display: none; }
  .pack-boot-main { padding: 14px 12px 20px; }
  .pack-boot-option-row { align-items: flex-start; flex-direction: column; gap: 9px; }
  .pack-boot-action-row { align-items: stretch; flex-direction: column; gap: 12px; }
  .pack-boot-action-buttons i { flex: 1; }
}
@media (prefers-reduced-motion: reduce) {
  .pack-boot-bar,
  .pack-boot-project,
  .pack-boot-preset,
  .pack-boot-console i { animation: none; }
}
</style>
