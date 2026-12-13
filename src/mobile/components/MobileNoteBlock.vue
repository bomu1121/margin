<script setup lang="ts">
import type { Block } from '../../lib/markdown'

defineProps<{
  block: Block
}>()
</script>

<template>
  <div class="mobile-unit" :data-block="block.id">
    <div class="mobile-prose" :class="{ 'is-quote': block.kind === 'quote' }" v-html="block.html" />
  </div>
</template>
