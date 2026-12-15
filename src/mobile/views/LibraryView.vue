<script setup lang="ts">
import { computed, ref } from 'vue'
import {
  ArrowRight,
  BookOpen,
  Check,
  ChevronDown,
  CloudOff,
  Download,
  RefreshCw,
  Search,
  Sparkles,
  UserRound,
} from 'lucide-vue-next'

import { mobileBuildLabel } from '../config'
import { diagnosticState } from '../diagnostics'
import { isLibraryPaired, mobileRuntime, startDemo, syncNow } from '../runtime'

const viewMode = ref<'all' | 'annotated' | 'uploader'>('all')
const selectedTag = ref('')

const allTags = computed(() => {
  const counts = new Map<string, number>()
  for (const note of mobileRuntime.notes) {
    for (const tag of note.tags) counts.set(tag, (counts.get(tag) ?? 0) + 1)
  }
  return [...counts.entries()]
    .sort((left, right) => right[1] - left[1] || left[0].localeCompare(right[0], 'zh-CN'))
    .slice(0, 8)
})

const notes = computed(() => mobileRuntime.notes.filter((note) => {
  if (viewMode.value === 'annotated' && !note.hasAnnotations) return false
  if (selectedTag.value && !note.tags.includes(selectedTag.value)) return false
  return true
}))

function publishedDate(note: { published: string }): string {
  return note.published.trim()
}

function comparePublished(left: string, right: string): number {
  if (!left && !right) return 0
  if (!left) return 1
  if (!right) return -1
  return right.localeCompare(left)
}

const uploaderGroups = computed(() => {
  const groups = new Map<string, typeof notes.value>()
  for (const note of notes.value) {
    const name = note.author.trim() || '未知 UP 主'
    const groupedNotes = groups.get(name)
    if (groupedNotes) groupedNotes.push(note)
    else groups.set(name, [note])
  }
  return [...groups.entries()]
    .map(([name, groupedNotes]) => {
      const sorted = groupedNotes
        .slice()
        .sort((left, right) =>
          comparePublished(publishedDate(left), publishedDate(right))
          || left.title.localeCompare(right.title, 'zh-Hans-CN'),
        )
      const latestPublished = sorted.map(publishedDate).find(Boolean) ?? ''
      const latestUpdatedAt = sorted.reduce(
        (latest, note) => Math.max(latest, note.updatedAt),
        0,
      )
      return {
        name,
        notes: sorted,
        count: sorted.length,
        latestPublished,
        latestUpdatedAt,
      }
    })
    .sort((left, right) =>
      comparePublished(left.latestPublished, right.latestPublished)
      || left.name.localeCompare(right.name, 'zh-Hans-CN'),
    )
})

const libraryCountLabel = computed(() => (
  viewMode.value === 'uploader'
    ? `${uploaderGroups.value.length} 位 UP 主`
    : `${notes.value.length} 篇`
))

const continueNote = computed(() => {
  const lastId = localStorage.getItem('wensu.mobile.last-note') || ''
  return mobileRuntime.notes.find((note) => note.id === lastId) ?? mobileRuntime.notes[0]
})

const syncLabel = computed(() => {
  if (mobileRuntime.demo) return '示例库'
  if (!isLibraryPaired()) return '未连接'
  if (mobileRuntime.syncing) return '同步中'
  if (mobileRuntime.pending) return `${mobileRuntime.pending} 条待同步`
  if (!mobileRuntime.online) return '离线可用'
  if (mobileRuntime.snapshot.lastError) return '同步需处理'
  return '已同步'
})
const syncProgress = computed(() => {
  const entry = diagnosticState.entries
    .slice()
    .reverse()
    .find((item) => ['同步', '网络', '正文'].includes(item.scope))
  return entry?.message || '正在连接笔记库'
})

function shortTag(tag: string): string {
  return tag.includes('/') ? tag.split('/').pop() ?? tag : tag
}

function relativeDate(timestamp: number): string {
  const days = Math.floor((Date.now() - timestamp) / 86_400_000)
  if (days <= 0) return '今天'
  if (days === 1) return '昨天'
  if (days < 30) return `${days} 天前`
  return new Intl.DateTimeFormat('zh-CN', { month: 'short', day: 'numeric' }).format(timestamp)
}

function uploaderDateLabel(latestPublished: string, latestUpdatedAt: number): string {
  if (!latestPublished) return relativeDate(latestUpdatedAt)
  const timestamp = Date.parse(latestPublished)
  return Number.isNaN(timestamp) ? latestPublished : relativeDate(timestamp)
}

async function manualSync(): Promise<void> {
  if (mobileRuntime.demo) return
  try {
    await syncNow()
  } catch {
    /* The persistent error row below carries the retryable failure. */
  }
}
</script>

<template>
  <main class="mobile-page library-page">
    <header class="library-head">
      <div>
        <span class="mobile-kicker">WENSU READER</span>
        <h1>文溯</h1>
        <p class="library-build">{{ mobileBuildLabel }}</p>
      </div>
      <button
        type="button"
        class="mobile-status-chip"
        :class="{ 'is-warning': mobileRuntime.snapshot.lastError }"
        aria-label="同步笔记库"
        @click="manualSync"
      >
        <RefreshCw v-if="mobileRuntime.syncing" :size="13" class="is-spinning" />
        <CloudOff v-else-if="!mobileRuntime.online" :size="13" />
        <Check v-else :size="13" />
        {{ syncLabel }}
      </button>
    </header>

    <section
      v-if="isLibraryPaired() && mobileRuntime.syncing"
      class="mobile-alert is-progress"
    >
      <RefreshCw :size="16" class="is-spinning" />
      <span>
        <b>正在同步</b>
        {{ syncProgress }}
      </span>
    </section>

    <section
      v-else-if="isLibraryPaired() && mobileRuntime.snapshot.lastError"
      class="mobile-alert"
    >
      <CloudOff :size="16" />
      <span>{{ mobileRuntime.snapshot.lastError }}</span>
      <button type="button" @click="manualSync">重试</button>
    </section>

    <section v-if="!mobileRuntime.notes.length" class="library-empty">
      <div class="library-empty-mark"><BookOpen :size="30" :stroke-width="1.4" /></div>
      <span class="mobile-kicker">OFFLINE-FIRST READING</span>
      <h2>把正在读的笔记带到地铁里</h2>
      <p>
        在电脑端生成一次性连接码，手机输入一次即可自动下载并同步。正文、标注和检索索引都保存在本机。
      </p>
      <RouterLink class="mobile-primary-action" to="/settings">
        连接笔记库
        <ArrowRight :size="16" />
      </RouterLink>
      <button type="button" class="mobile-secondary-action" @click="startDemo">
        <Sparkles :size="15" />
        先看示例阅读
      </button>
    </section>

    <template v-else>
      <RouterLink v-if="continueNote" :to="`/note/${continueNote.id}`" class="continue-card">
        <div class="continue-meta">
          <span><BookOpen :size="13" />继续阅读</span>
          <time>{{ relativeDate(continueNote.updatedAt) }}</time>
        </div>
        <h2>{{ continueNote.title }}</h2>
        <p>{{ continueNote.text.slice(0, 92) }}{{ continueNote.text.length > 92 ? '…' : '' }}</p>
        <div class="continue-foot">
          <span><Download :size="12" />已下载</span>
          <span>{{ continueNote.chars.toLocaleString('zh-CN') }} 字</span>
          <span v-if="continueNote.hasAnnotations">有标注</span>
        </div>
      </RouterLink>

      <RouterLink to="/search" class="library-search">
        <Search :size="18" />
        <span>检索已下载的笔记</span>
        <kbd>全文</kbd>
      </RouterLink>

      <div class="library-filters">
        <div class="library-segments" role="group" aria-label="笔记浏览方式">
          <button type="button" :aria-pressed="viewMode === 'all'" @click="viewMode = 'all'">全部</button>
          <button type="button" :aria-pressed="viewMode === 'annotated'" @click="viewMode = 'annotated'">有标注</button>
          <button type="button" :aria-pressed="viewMode === 'uploader'" @click="viewMode = 'uploader'">UP 主</button>
        </div>
        <span>{{ libraryCountLabel }}</span>
      </div>

      <div v-if="allTags.length" class="tag-scroller" aria-label="标签筛选">
        <button
          type="button"
          :aria-pressed="!selectedTag"
          @click="selectedTag = ''"
        >全部标签</button>
        <button
          v-for="[tag, count] in allTags"
          :key="tag"
          type="button"
          :aria-pressed="selectedTag === tag"
          @click="selectedTag = selectedTag === tag ? '' : tag"
        >
          {{ shortTag(tag) }}<small>{{ count }}</small>
        </button>
      </div>

      <section
        v-if="viewMode === 'uploader'"
        class="uploader-index"
        aria-label="按 UP 主浏览"
      >
        <details
          v-for="group in uploaderGroups"
          :key="group.name"
          class="uploader-group"
        >
          <summary>
            <span class="uploader-avatar" aria-hidden="true">
              <UserRound :size="16" :stroke-width="1.7" />
            </span>
            <span class="uploader-summary">
              <strong>{{ group.name }}</strong>
              <small>
                {{ group.count }} 篇 ·
                {{ uploaderDateLabel(group.latestPublished, group.latestUpdatedAt) }}
              </small>
            </span>
            <ChevronDown :size="15" :stroke-width="1.8" class="uploader-caret" />
          </summary>
          <div class="uploader-notes">
            <RouterLink
              v-for="note in group.notes"
              :key="note.id"
              :to="`/note/${note.id}`"
              class="note-index-row uploader-note-row"
            >
              <div class="note-index-main">
                <div class="note-index-meta">
                  <time>{{ relativeDate(note.updatedAt) }}</time>
                  <span v-if="note.hasAnnotations" class="annotation-dot">标注</span>
                </div>
                <h2>{{ note.title }}</h2>
                <p>{{ note.text.slice(0, 72) }}{{ note.text.length > 72 ? '…' : '' }}</p>
                <div v-if="note.tags.length" class="note-index-tags">
                  <span v-for="tag in note.tags.slice(0, 3)" :key="tag">{{ shortTag(tag) }}</span>
                </div>
              </div>
              <ArrowRight :size="16" />
            </RouterLink>
          </div>
        </details>
        <p v-if="!uploaderGroups.length" class="mobile-empty-copy">这个筛选下还没有 UP 主。</p>
      </section>

      <section v-else class="note-index" aria-label="笔记列表">
        <RouterLink
          v-for="note in notes"
          :key="note.id"
          :to="`/note/${note.id}`"
          class="note-index-row"
        >
          <div class="note-index-main">
            <div class="note-index-meta">
              <time>{{ relativeDate(note.updatedAt) }}</time>
              <span v-if="note.hasAnnotations" class="annotation-dot">标注</span>
            </div>
            <h2>{{ note.title }}</h2>
            <p>{{ note.text.slice(0, 72) }}{{ note.text.length > 72 ? '…' : '' }}</p>
            <div v-if="note.tags.length" class="note-index-tags">
              <span v-for="tag in note.tags.slice(0, 3)" :key="tag">{{ shortTag(tag) }}</span>
            </div>
          </div>
          <ArrowRight :size="16" />
        </RouterLink>
        <p v-if="!notes.length" class="mobile-empty-copy">这个筛选下还没有笔记。</p>
      </section>
    </template>
  </main>
</template>
