<script setup lang="ts">
import { computed, nextTick, onMounted, ref } from 'vue'
import { ArrowUpRight, Search, X } from 'lucide-vue-next'

import { searchNotes } from '../search'
import { mobileRuntime } from '../runtime'

const query = ref('')
const input = ref<HTMLInputElement | null>(null)

const popularTags = computed(() => {
  const counts = new Map<string, number>()
  for (const note of mobileRuntime.notes) {
    for (const tag of note.tags) counts.set(tag, (counts.get(tag) ?? 0) + 1)
  }
  return [...counts.entries()]
    .sort((left, right) => right[1] - left[1] || left[0].localeCompare(right[0], 'zh-CN'))
    .slice(0, 12)
})

const results = computed(() => searchNotes(mobileRuntime.notes, query.value))

function shortTag(tag: string): string {
  return tag.includes('/') ? tag.split('/').pop() ?? tag : tag
}

function useTag(tag: string): void {
  query.value = shortTag(tag)
}

onMounted(() => {
  void nextTick(() => input.value?.focus())
})
</script>

<template>
  <main class="mobile-page search-page">
    <header class="search-head">
      <span class="mobile-kicker">LOCAL SEARCH</span>
      <h1>检索</h1>
      <p>只搜索已经保存在手机上的正文、标题与标签。</p>
    </header>

    <label class="mobile-search-field">
      <Search :size="19" />
      <input
        ref="input"
        v-model="query"
        type="search"
        inputmode="search"
        enterkeyhint="search"
        placeholder="输入关键词"
        aria-label="检索笔记"
      />
      <button v-if="query" type="button" aria-label="清空" @click="query = ''">
        <X :size="16" />
      </button>
    </label>

    <template v-if="!query.trim()">
      <section class="search-intro">
        <div class="search-stat">
          <b>{{ mobileRuntime.notes.length }}</b>
          <span>篇可离线检索</span>
        </div>
        <div class="search-stat">
          <b>{{ mobileRuntime.notes.reduce((sum, note) => sum + note.chars, 0).toLocaleString('zh-CN') }}</b>
          <span>字已缓存</span>
        </div>
      </section>

      <section v-if="popularTags.length" class="search-tags">
        <h2>常用标签</h2>
        <div>
          <button v-for="[tag, count] in popularTags" :key="tag" type="button" @click="useTag(tag)">
            <span>{{ shortTag(tag) }}</span>
            <small>{{ count }}</small>
          </button>
        </div>
      </section>
    </template>

    <section v-else class="search-results" aria-live="polite">
      <div class="search-results-head">
        <span>{{ results.length }} 个结果</span>
        <span v-if="results.length">按相关度排序</span>
      </div>
      <RouterLink
        v-for="result in results"
        :key="result.note.id"
        :to="`/note/${result.note.id}`"
        class="search-result-row"
      >
        <div>
          <h2>{{ result.note.title }}</h2>
          <p>{{ result.excerpt }}</p>
          <div class="search-result-meta">
            <span v-if="result.matchedTitle">标题命中</span>
            <span v-for="tag in result.note.tags.slice(0, 2)" :key="tag">{{ shortTag(tag) }}</span>
          </div>
        </div>
        <ArrowUpRight :size="16" />
      </RouterLink>
      <div v-if="!results.length" class="search-no-results">
        <Search :size="25" :stroke-width="1.4" />
        <b>没有找到</b>
        <p>试试更短的关键词或标签。检索范围只包含手机已经下载的笔记。</p>
      </div>
    </section>
  </main>
</template>
