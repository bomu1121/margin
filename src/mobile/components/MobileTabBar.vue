<script setup lang="ts">
import { Library, Search, Settings } from 'lucide-vue-next'
</script>

<template>
  <nav class="mobile-tabbar" aria-label="主导航">
    <RouterLink to="/" aria-label="笔记">
      <Library :size="21" :stroke-width="1.7" />
      <span>笔记</span>
    </RouterLink>
    <RouterLink to="/search" aria-label="检索">
      <Search :size="21" :stroke-width="1.7" />
      <span>检索</span>
    </RouterLink>
    <RouterLink to="/settings" aria-label="设置">
      <Settings :size="21" :stroke-width="1.7" />
      <span>设置</span>
    </RouterLink>
  </nav>
</template>
