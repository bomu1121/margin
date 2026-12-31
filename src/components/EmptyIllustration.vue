<script setup lang="ts">
withDefaults(
  defineProps<{
    variant?: 'folder' | 'search' | 'unread' | 'up' | 'recent' | 'tag' | 'library'
  }>(),
  { variant: 'library' },
)
</script>

<template>
  <svg
    class="empty-illus"
    :class="`empty-illus--${variant}`"
    viewBox="0 0 120 88"
    fill="none"
    aria-hidden="true"
    focusable="false"
  >
    <ellipse class="ei-ground" cx="62" cy="80" rx="40" ry="3.2" />

    <template v-if="variant === 'folder'">
      <path
        class="ei-back"
        d="M20 30a7 7 0 0 1 7-7h20a5 5 0 0 1 3.8 1.8L56 31h35a7 7 0 0 1 7 7v29a7 7 0 0 1-7 7H27a7 7 0 0 1-7-7Z"
      />
      <g transform="rotate(-4 58 42)">
        <path class="ei-sheet" d="M34 20h48v44H34a4 4 0 0 1-4-4V24a4 4 0 0 1 4-4Z" />
        <path class="ei-line" d="M44 31h28M44 38h18" />
      </g>
      <path
        class="ei-sheet"
        d="M16 46a7 7 0 0 1 7-7h74a7 7 0 0 1 7 7v23a7 7 0 0 1-7 7H23a7 7 0 0 1-7-7Z"
      />
      <path class="ei-line" d="M30 57h28M30 65h16" />
      <circle class="ei-badge-halo" cx="91" cy="62" r="16.5" />
      <circle class="ei-badge" cx="91" cy="62" r="11.5" />
      <path class="ei-accent" d="M91 56.5v11M85.5 62h11" />
    </template>

    <template v-else>
      <rect
        class="ei-back"
        x="27"
        y="14"
        width="58"
        height="62"
        rx="8"
        transform="rotate(-5 56 45)"
      />
      <path
        class="ei-sheet"
        d="M42 12h30l16 16v42a7 7 0 0 1-7 7H42a7 7 0 0 1-7-7V19a7 7 0 0 1 7-7Z"
      />
      <path class="ei-fold" d="M72 12v11a5 5 0 0 0 5 5h11" />
      <path class="ei-gold" d="M47 12h9v18l-4.5-3.4L47 30Z" />
      <path class="ei-line" d="M47 47h24M47 55h18M47 63h11" />

      <circle class="ei-badge-halo" cx="90" cy="63" r="16.5" />
      <circle class="ei-badge" cx="90" cy="63" r="11.5" />
      <template v-if="variant === 'search'">
        <circle class="ei-accent" cx="87" cy="60" r="4.2" />
        <path class="ei-accent" d="m90.2 63.2 4.4 4.4" />
      </template>
      <template v-else-if="variant === 'unread'">
        <path class="ei-accent" d="m84.5 63 3.6 3.6 7.4-7.6" />
      </template>
      <template v-else-if="variant === 'up'">
        <circle class="ei-accent" cx="90" cy="59.3" r="3.1" />
        <path class="ei-accent" d="M84 69.2a6.1 6.1 0 0 1 12 0" />
      </template>
      <template v-else-if="variant === 'recent'">
        <circle class="ei-accent" cx="90" cy="63" r="5.8" />
        <path class="ei-accent" d="M90 59.6V63l2.4 1.5" />
      </template>
      <template v-else-if="variant === 'library'">
        <path class="ei-accent" d="M85 63.5h10M90 58.5v10" />
      </template>
      <template v-else>
        <path class="ei-accent" d="M84.2 58.2H89l6.2 6.2-4.9 4.9-6.2-6.2Z" />
        <circle class="ei-accent-dot" cx="87" cy="61" r="0.9" />
      </template>
    </template>
  </svg>
</template>
