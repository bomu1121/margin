<script setup lang="ts">
import { computed, onMounted } from 'vue'
import { useRoute } from 'vue-router'

import MobileTabBar from './components/MobileTabBar.vue'
import { bootstrapMobile, mobileRuntime } from './runtime'

const route = useRoute()
const showTabs = computed(() => !route.meta.immersive)

onMounted(() => {
  void bootstrapMobile()
})
</script>

<template>
  <div class="mobile-shell" :class="{ 'has-tabbar': showTabs }">
    <div v-if="!mobileRuntime.ready" class="mobile-boot" aria-live="polite">
      <span class="mobile-boot-mark">溯</span>
      <span>正在打开笔记库</span>
    </div>
    <RouterView v-else v-slot="{ Component }">
      <Transition name="mobile-page" mode="out-in">
        <component :is="Component" />
      </Transition>
    </RouterView>
    <MobileTabBar v-if="showTabs && mobileRuntime.ready" />
  </div>
</template>
