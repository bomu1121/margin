<script setup lang="ts">
import type { ResolvedMode } from '../lib/theme'

withDefaults(defineProps<{ size?: number; mode?: ResolvedMode }>(), {
  size: 24,
  mode: 'light',
})

const BLADES = [
  'M40.46 72.66 L72.61 192.66 A18 18 0 0 0 107.39 183.34 L75.23 63.34 A18 18 0 0 0 40.46 72.66 Z',
  'M106.26 195.72 L144.26 115.72 A18 18 0 0 0 111.74 100.28 L73.74 180.28 A18 18 0 0 0 106.26 195.72 Z',
  'M111.74 115.72 L149.74 195.72 A18 18 0 0 0 182.26 180.28 L144.26 100.28 A18 18 0 0 0 111.74 115.72 Z',
  'M183.39 192.66 L215.54 72.66 A18 18 0 0 0 180.77 63.34 L148.61 183.34 A18 18 0 0 0 183.39 192.66 Z',
]
</script>

<template>
  <svg
    class="brand-mark"
    :class="mode === 'dark' ? 'is-badge' : 'is-simple'"
    :width="size"
    :height="size"
    :viewBox="mode === 'dark' ? '0 0 24 24' : '30 45 196 170'"
    aria-hidden="true"
    focusable="false"
  >
    <template v-if="mode === 'dark'">
      <defs>
        <mask id="yb-brand-cut" maskUnits="userSpaceOnUse" x="0" y="0" width="24" height="24">
          <rect x="2.5" y="2.5" width="19" height="19" rx="5" fill="#fff" />
          <g transform="translate(2.5 2.5) scale(0.07421875)" fill="#000">
            <path v-for="path in BLADES" :key="path" :d="path" />
          </g>
        </mask>
      </defs>
      <rect
        x="2.5"
        y="2.5"
        width="19"
        height="19"
        rx="5"
        fill="currentColor"
        mask="url(#yb-brand-cut)"
      />
    </template>
    <g v-else fill="currentColor">
      <path v-for="path in BLADES" :key="path" :d="path" />
    </g>
  </svg>
</template>
