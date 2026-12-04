<script setup lang="ts">
withDefaults(defineProps<{ size?: number }>(), { size: 18 })
</script>

<template>
  <svg
    class="brand-mark"
    :width="size"
    :height="size"
    viewBox="0 0 24 24"
    aria-hidden="true"
    focusable="false"
  >
    <defs>
      <mask id="yb-brand-cut" maskUnits="userSpaceOnUse" x="0" y="0" width="24" height="24">
        <rect x="2.6" y="2.6" width="18.8" height="18.8" rx="5.4" fill="#fff" />
        <path
          d="M8.05 5.6h5.7l3.5 3.6v8.45a1.3 1.3 0 0 1-1.3 1.3H8.05a1.3 1.3 0 0 1-1.3-1.3V6.9a1.3 1.3 0 0 1 1.3-1.3Z"
          fill="none"
          stroke="#000"
          stroke-width="1.7"
          stroke-linejoin="round"
        />
        <path
          d="M13.75 5.6v2.75c0 .47.38.85.85.85h2.65"
          fill="none"
          stroke="#000"
          stroke-width="1.5"
          stroke-linejoin="round"
        />
        <circle cx="9.4" cy="12.6" r="1.25" fill="#000" />
      </mask>
    </defs>
    <rect
      x="2.6"
      y="2.6"
      width="18.8"
      height="18.8"
      rx="5.4"
      fill="currentColor"
      mask="url(#yb-brand-cut)"
    />
  </svg>
</template>
