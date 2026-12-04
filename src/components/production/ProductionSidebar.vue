<script setup lang="ts">
import { computed, onMounted } from 'vue'
import { useRouter } from 'vue-router'
import {
  ListVideo,
  Play,
  Plus,
  Rss,
  Settings2,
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

const router = useRouter()
const ENGINE_VIEWS = ['architecture', 'templates', 'prompts', 'capabilities'] as const
const isEngineView = computed(() => (ENGINE_VIEWS as readonly string[]).includes(productionUi.view))

function setView(view: typeof productionUi.view): void {
  productionUi.view = view
}

function openEngine(): void {
  if (!isEngineView.value) productionUi.view = 'architecture'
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
        <Play :size="15" />
        开始
      </button>
      <button type="button" :class="{ 'is-active': productionUi.view === 'tasks' }" @click="setView('tasks')">
        <ListVideo :size="15" />
        任务
        <span v-if="activeJobs.length" class="prod-nav-count" :title="`${activeJobs.length} 个进行中`">{{ activeJobs.length }}</span>
      </button>
      <button
        type="button"
        class="prod-nav-engine"
        :class="{ 'is-active': isEngineView }"
        aria-label="引擎：框架、模式、配方、能力"
        @click="openEngine"
      >
        <Workflow :size="15" />
        引擎
        <span class="prod-nav-hint">{{ isEngineView ? '核心' : '框架 · 模式 · 配方' }}</span>
      </button>
      <button type="button" :class="{ 'is-active': productionUi.view === 'subscriptions' }" @click="setView('subscriptions')">
        <Rss :size="15" />
        自动化
      </button>
      <button type="button" @click="router.push('/settings/ai')">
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
