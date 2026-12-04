<script setup lang="ts">
import { computed } from 'vue'
import { useRouter } from 'vue-router'
import { ArrowUpRight, AudioLines, Boxes, Cpu, Database, Eye, Globe2, ShieldCheck, Wrench } from 'lucide-vue-next'

import { formatTokens, templateById } from '../../lib/production'
import { ENGINE_POLICY, ENGINE_TOOLS } from '../../lib/productionEngine'
import { production } from '../../stores/production'

const router = useRouter()
const settings = computed(() => production.settings)

const totals = computed(() => {
  let tokens = 0
  let cost = 0
  for (const job of production.jobs) {
    tokens += job.usage.promptTokens + job.usage.completionTokens
    cost += job.usage.estimatedCost || 0
  }
  return { tokens, cost }
})

const defaultMode = computed(() => {
  const id = settings.value?.defaultTemplate
  if (!id) return '未设置'
  const template = templateById(production.templates, id)
  return template?.name ?? id
})

const slots = computed(() => [
  {
    key: 'ai',
    icon: Cpu,
    label: '成稿模型',
    value: settings.value?.aiModel || '未配置',
    meta: settings.value?.hasAiKey ? `${settings.value.aiProvider || '自定义'} · Key 已保存` : '缺少 API Key',
    ok: Boolean(settings.value?.hasAiKey),
    role: '写整篇笔记、整理素材、规划检索',
  },
  {
    key: 'visual',
    icon: Eye,
    label: '视觉评审',
    value: settings.value?.visualEnabled ? (settings.value?.visualModel || '自动选择') : '未启用',
    meta: settings.value?.visualEnabled
      ? (settings.value?.hasVisualKey ? '独立 Key · 六维审美评审' : '端点 / Key 可复用检索配置')
      : '只做几何验收',
    ok: Boolean(settings.value?.visualEnabled),
    role: '真实截图六维审美评审；失败只剔除单图',
  },
  {
    key: 'asr',
    icon: AudioLines,
    label: '语音转写',
    value: settings.value?.asrModel || '未配置',
    meta: settings.value?.hasAsrKey ? '主 ASR 已配置' : '缺少 ASR Key',
    ok: Boolean(settings.value?.hasAsrKey),
    role: '视频 / 音频转成可读转写稿',
  },
  {
    key: 'search',
    icon: Globe2,
    label: '联网检索',
    value: settings.value?.searchProvider || '未配置',
    meta: `最多 ${settings.value?.searchMaxResults || 0} 条结果`,
    ok: Boolean(settings.value?.hasSearchKey),
    role: '补齐出处、核对事实',
  },
  {
    key: 'rag',
    icon: Database,
    label: 'RAG 检索',
    value: settings.value?.ragEnabled ? (settings.value.ragEmbeddingModel || '已启用') : '未启用',
    meta: settings.value?.ragEnabled ? (settings.value.ragRerankModel || '仅向量检索') : '只用 BM25 / 关键词',
    ok: Boolean(settings.value?.ragEnabled),
    role: '长笔记与问笔记的检索层',
  },
])

function edit(group: string): void {
  void router.push(`/settings/${group}`)
}
</script>

<template>
  <section class="engine-capabilities">
    <header class="engine-cap-head">
      <div>
        <div class="prod-eyebrow">引擎 / 能力</div>
        <h1>引擎的能力槽位</h1>
        <p>同一个 Rust 引擎，按任务插入转写、检索和 RAG；配图由独立视觉阶段做 QA 和审美评审。这里只读；改配置进入设置里对应的分组。</p>
      </div>
      <div class="engine-cap-stats">
        <div><b>{{ formatTokens(totals.tokens) }}</b><small>累计 tokens</small></div>
        <div><b>{{ totals.cost ? `¥ ${totals.cost.toFixed(2)}` : '—' }}</b><small>估算成本</small></div>
      </div>
    </header>

    <div class="engine-cap-grid">
      <article v-for="slot in slots" :key="slot.key" class="engine-cap-card">
        <div class="engine-cap-top">
          <span class="engine-cap-icon"><component :is="slot.icon" :size="15" /></span>
          <span class="engine-cap-label">{{ slot.label }}</span>
          <i class="prod-dot" :class="slot.ok ? 'is-green' : 'is-gold'" />
        </div>
        <b class="engine-cap-value">{{ slot.value }}</b>
        <span class="engine-cap-meta">{{ slot.meta }}</span>
        <span class="engine-cap-role">{{ slot.role }}</span>
        <button type="button" class="prod-link" @click="edit(slot.key)">在设置中编辑 <ArrowUpRight :size="11" /></button>
      </article>
    </div>

    <div class="engine-cap-columns">
      <article class="engine-cap-block">
        <header><Boxes :size="14" /><b>护栏</b><span>固定策略，不随模式变化</span></header>
        <dl class="engine-cap-policy">
          <div v-for="item in ENGINE_POLICY" :key="item.label">
            <dt>{{ item.label }}</dt>
            <dd>{{ item.value }}</dd>
          </div>
        </dl>
      </article>

      <article class="engine-cap-block">
        <header><Wrench :size="14" /><b>默认工具</b><span>{{ ENGINE_TOOLS.length }} 个本地工具 + 可选 MCP</span></header>
        <div class="engine-cap-tools">
          <span v-for="tool in ENGINE_TOOLS" :key="tool.name">
            <code>{{ tool.name }}</code>
            {{ tool.label }}
          </span>
        </div>
        <div class="engine-cap-defaults">
          <div><span>默认模式</span><b>{{ defaultMode }}</b></div>
          <div><span>每月预算</span><b>{{ settings?.monthlyBudgetCny ? `¥ ${settings.monthlyBudgetCny}` : '不提醒' }}</b></div>
          <div><span>失败重试</span><b>{{ settings?.retries ?? 0 }} 次</b></div>
        </div>
      </article>
    </div>

    <footer class="engine-cap-foot">
      <ShieldCheck :size="14" />
      <span>任务可以在任意回合取消；取消会停止模型调用并保留已有日志。</span>
      <button type="button" class="prod-link" @click="edit('make')">打开引擎默认设置 →</button>
    </footer>
  </section>
</template>

