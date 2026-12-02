<script setup lang="ts">
import { onMounted } from 'vue'
import {
  LayoutDashboard,
  ListVideo,
  Plus,
  Rss,
  Settings2,
  Shapes,
  Sparkles,
  Workflow,
} from 'lucide-vue-next'

import { jobStatusLabel } from '../../lib/production'
import {
  activeJobs,
  loadProduction,
  production,
  productionUi,
} from '../../stores/production'
import type { ProductionJob } from '../../types'

function setView(view: typeof productionUi.view): void {
  productionUi.view = view
}

function openWizard(source = ''): void {
  productionUi.wizardSource = source
  productionUi.wizardTemplate = ''
  productionUi.wizardOpen = true
}

function openTask(job: ProductionJob): void {
  productionUi.taskId = job.id
}

function engineLabel(): string {
  if (!production.settings) return '读取中'
  if (!production.settings.hasAiKey) return 'AI 未配置'
  return '引擎就绪'
}

onMounted(() => {
  if (!production.loaded) void loadProduction()
})
</script>

<template>
  <div class="prod-side">
    <div class="prod-side-head">
      <span class="prod-side-title">制作</span>
      <span class="prod-engine-pill">
        <i class="prod-dot" :class="production.settings?.hasAiKey ? 'is-green' : 'is-gold'" />
        {{ engineLabel() }}
      </span>
    </div>

    <button type="button" class="prod-new" @click="openWizard()">
      <Plus :size="14" />
      新建制作
    </button>

    <nav class="prod-nav" aria-label="制作导航">
      <button type="button" :class="{ 'is-active': productionUi.view === 'home' }" @click="setView('home')">
        <LayoutDashboard :size="15" />
        工作台
      </button>
      <button type="button" :class="{ 'is-active': productionUi.view === 'tasks' }" @click="setView('tasks')">
        <ListVideo :size="15" />
        任务
        <span v-if="activeJobs.length" class="prod-nav-count" :title="`${activeJobs.length} 个进行中`">{{ activeJobs.length }}</span>
      </button>
      <button type="button" :class="{ 'is-active': productionUi.view === 'architecture' }" @click="setView('architecture')">
        <Workflow :size="15" />
        引擎
      </button>
      <button type="button" :class="{ 'is-active': productionUi.view === 'subscriptions' }" @click="setView('subscriptions')">
        <Rss :size="15" />
        订阅
      </button>
      <button type="button" :class="{ 'is-active': productionUi.view === 'templates' }" @click="setView('templates')">
        <Shapes :size="15" />
        模板
      </button>
      <button type="button" :class="{ 'is-active': productionUi.view === 'prompts' }" @click="setView('prompts')">
        <Sparkles :size="15" />
        提示词
      </button>
      <button type="button" :class="{ 'is-active': productionUi.view === 'settings' }" @click="setView('settings')">
        <Settings2 :size="15" />
        设置
      </button>
    </nav>

    <div v-if="activeJobs.length" class="prod-side-section">
      <div class="prod-side-label"><span>进行中</span><span>{{ activeJobs.length }}</span></div>
      <button
        v-for="job in activeJobs"
        :key="job.id"
        type="button"
        class="prod-mini-task"
        @click="openTask(job)"
      >
        <span class="prod-mini-title">{{ job.title }}</span>
        <span class="prod-mini-meta">
          <i class="prod-dot is-blue" />
          {{ jobStatusLabel(job) }} · {{ job.progress }}%
        </span>
      </button>
    </div>
  </div>
</template>
