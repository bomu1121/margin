<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { CornerDownLeft, Search, X } from 'lucide-vue-next'

import BiliLoginDialog from '../components/production/BiliLoginDialog.vue'
import ProductionSettings from '../components/production/ProductionSettings.vue'
import SettingsAbout from '../components/settings/SettingsAbout.vue'
import SettingsAppearance from '../components/settings/SettingsAppearance.vue'
import SettingsBili from '../components/settings/SettingsBili.vue'
import SettingsData from '../components/settings/SettingsData.vue'
import SettingsMcp from '../components/settings/SettingsMcp.vue'
import SettingsReading from '../components/settings/SettingsReading.vue'
import SettingsShortcuts from '../components/settings/SettingsShortcuts.vue'
import SettingsTabBar from '../components/settings/SettingsTabBar.vue'
import {
  resolveSettingsLocation,
  sectionById,
  tabById,
  SETTINGS_GROUPS,
  SETTINGS_SEARCH_ENTRIES,
  type SettingsSearchEntry,
} from '../lib/settingsSections'
import { library } from '../stores/library'
import { productionUi, refreshSettings } from '../stores/production'

const route = useRoute()
const router = useRouter()
const query = ref('')
const resultIndex = ref(0)
const scrollEl = ref<HTMLElement | null>(null)

const location = computed(() =>
  resolveSettingsLocation(
    String(route.params.section ?? ''),
    typeof route.query.tab === 'string' ? route.query.tab : undefined,
  ),
)
const activeSection = computed(() => sectionById(location.value.section) ?? SETTINGS_GROUPS[0].sections[0])
const activeTab = computed(() => tabById(activeSection.value, location.value.tab))
const tabs = computed(() => activeSection.value.tabs ?? [])
const isSearching = computed(() => query.value.trim().length > 0)

watch(
  () => [activeSection.value.id, activeTab.value?.id],
  () => {
    query.value = ''
    void nextTick(() => {
      if (scrollEl.value) scrollEl.value.scrollTop = 0
    })
  },
)

watch(
  [() => route.params.section, () => route.query.tab],
  () => {
    const next = resolveSettingsLocation(
      String(route.params.section ?? ''),
      typeof route.query.tab === 'string' ? route.query.tab : undefined,
    )
    const sectionMismatch = String(route.params.section ?? '') !== next.section
    const tabMismatch = (next.tab ?? '') !== (typeof route.query.tab === 'string' ? route.query.tab : '')
    if (sectionMismatch || tabMismatch) {
      void router.replace({
        name: 'settings',
        params: { section: next.section },
        query: next.tab ? { tab: next.tab } : {},
      })
    }
  },
  { immediate: true },
)

const searchResults = computed<SettingsSearchEntry[]>(() => {
  const value = query.value.trim().toLowerCase()
  if (!value) return []
  return SETTINGS_SEARCH_ENTRIES.filter((entry) =>
    [entry.sectionLabel, entry.tabLabel ?? '', entry.title, entry.description, ...entry.keywords]
      .join(' ')
      .toLowerCase()
      .includes(value),
  )
})

watch(searchResults, () => {
  resultIndex.value = 0
})

const filteredGroups = computed(() => {
  const value = query.value.trim().toLowerCase()
  if (!value) return SETTINGS_GROUPS
  return SETTINGS_GROUPS
    .map((group) => ({
      ...group,
      sections: group.sections.filter((section) => {
        if ([section.label, section.description, ...section.keywords].join(' ').toLowerCase().includes(value)) return true
        return Boolean(section.tabs?.some((tab) =>
          [tab.label, tab.description, ...tab.keywords].join(' ').toLowerCase().includes(value),
        ))
      }),
    }))
    .filter((group) => group.sections.length)
})

function selectSection(sectionId: string): void {
  query.value = ''
  const next = resolveSettingsLocation(sectionId)
  if (next.section === activeSection.value.id && (next.tab ?? '') === (activeTab.value?.id ?? '')) return
  void router.push({
    name: 'settings',
    params: { section: next.section },
    query: next.tab ? { tab: next.tab } : {},
  })
}

function selectTab(tabId: string): void {
  if (tabId === activeTab.value?.id) return
  void router.push({ name: 'settings', params: { section: activeSection.value.id }, query: { tab: tabId } })
}

function selectResult(entry: SettingsSearchEntry): void {
  query.value = ''
  void router.push({
    name: 'settings',
    params: { section: entry.sectionId },
    query: entry.tabId ? { tab: entry.tabId } : {},
  })
}

function onMobileSelect(event: Event): void {
  selectSection((event.target as HTMLSelectElement).value)
}

function onSearchKeydown(event: KeyboardEvent): void {
  if (event.key === 'ArrowDown') {
    event.preventDefault()
    resultIndex.value = Math.min(resultIndex.value + 1, Math.max(0, searchResults.value.length - 1))
    void nextTick(() => document.querySelector<HTMLElement>('.settings-result.is-active')?.scrollIntoView({ block: 'nearest' }))
  } else if (event.key === 'ArrowUp') {
    event.preventDefault()
    resultIndex.value = Math.max(0, resultIndex.value - 1)
    void nextTick(() => document.querySelector<HTMLElement>('.settings-result.is-active')?.scrollIntoView({ block: 'nearest' }))
  } else if (event.key === 'Enter') {
    event.preventDefault()
    const entry = searchResults.value[resultIndex.value]
    if (entry) selectResult(entry)
  } else if (event.key === 'Escape') {
    query.value = ''
  }
}

function closeSettings(): void {
  void router.push('/note')
}

function openSubscriptions(): void {
  productionUi.view = 'subscriptions'
  void router.push('/studio')
}

async function onLoginSuccess(): Promise<void> {
  await refreshSettings()
}

const productionSection = computed(() => {
  if (activeSection.value.kind === 'production') return activeSection.value.productionSection ?? null
  if (activeSection.value.kind !== 'tabs') return null
  if (activeSection.value.id === 'connections' && ['bili', 'mcp'].includes(activeTab.value?.id ?? '')) return null
  return activeTab.value?.id ?? null
})
const productionVisited = ref(false)
const lastProductionSection = ref('ai')
watch(
  productionSection,
  (value) => {
    if (!value) return
    productionVisited.value = true
    lastProductionSection.value = value
  },
  { immediate: true },
)

const showMcp = computed(() => activeSection.value.id === 'connections' && activeTab.value?.id === 'mcp')
const showProductionHeader = computed(() => activeSection.value.kind === 'production' || activeSection.value.kind === 'tabs')
</script>

<template>
  <div class="settings-page">
    <aside class="settings-nav-pane" aria-label="设置分类">
      <header class="settings-nav-head">
        <div>
          <div class="settings-nav-eyebrow">页边笔记</div>
          <div class="settings-nav-title">设置</div>
        </div>
        <button type="button" class="settings-icon-btn" aria-label="关闭设置" title="关闭设置" @click="closeSettings">
          <X :size="15" />
        </button>
      </header>

      <label class="settings-search">
        <Search :size="14" aria-hidden="true" />
        <input
          v-model="query"
          type="search"
          placeholder="搜索设置"
          aria-label="搜索设置"
          @keydown="onSearchKeydown"
        />
        <button v-if="query" type="button" class="settings-search-clear" aria-label="清除搜索" @click.prevent="query = ''">
          <X :size="12" />
        </button>
      </label>

      <select class="settings-mobile-select" :value="activeSection.id" aria-label="设置分类" @change="onMobileSelect">
        <option v-for="section in SETTINGS_GROUPS.flatMap((group) => group.sections)" :key="section.id" :value="section.id">{{ section.label }}</option>
      </select>

      <nav class="settings-nav" aria-label="设置分类">
        <template v-for="group in filteredGroups" :key="group.id">
          <div class="settings-nav-group">{{ group.label }}</div>
          <button
            v-for="section in group.sections"
            :key="section.id"
            type="button"
            class="settings-nav-item"
            :class="{ 'is-active': activeSection.id === section.id && !isSearching }"
            :aria-current="activeSection.id === section.id && !isSearching ? 'page' : undefined"
            @click="selectSection(section.id)"
          >
            <span>{{ section.label }}</span>
          </button>
        </template>
        <p v-if="!filteredGroups.length" class="settings-nav-empty">没有匹配的设置。</p>
      </nav>

      <footer class="settings-nav-foot">
        <span class="settings-vault-dot" :class="{ 'is-ready': library.vault }" aria-hidden="true"></span>
        <span>{{ library.vault ? '本地笔记库' : '未选择笔记库' }}</span>
        <span class="settings-version">0.1.0</span>
      </footer>
    </aside>

    <main class="settings-main">
      <div ref="scrollEl" class="settings-scroll">
        <div class="settings-inner" :data-section="activeSection.id">
          <template v-if="isSearching">
            <header class="settings-section-head">
              <div>
                <h1>搜索</h1>
                <p>“{{ query.trim() }}” · {{ searchResults.length }} 个结果。方向键选择，回车打开。</p>
              </div>
            </header>
            <div v-if="searchResults.length" class="settings-results" role="listbox" aria-label="设置搜索结果">
              <button
                v-for="(entry, index) in searchResults"
                :key="entry.key"
                type="button"
                class="settings-result"
                :class="{ 'is-active': index === resultIndex }"
                role="option"
                :aria-selected="index === resultIndex"
                @click="selectResult(entry)"
                @mouseenter="resultIndex = index"
              >
                <span class="settings-result-path">{{ entry.sectionLabel }}<template v-if="entry.tabLabel"> / {{ entry.tabLabel }}</template></span>
                <span class="settings-result-title">{{ entry.title }}</span>
                <span class="settings-result-desc">{{ entry.description }}</span>
                <CornerDownLeft v-if="index === resultIndex" :size="14" class="settings-result-enter" aria-hidden="true" />
              </button>
            </div>
            <p v-else class="settings-empty">没有找到匹配的设置。试试「模型」「同步」「快捷键」。</p>
          </template>

          <div v-show="!isSearching" class="settings-normal">
            <SettingsAppearance v-if="activeSection.id === 'appearance'" />
            <SettingsReading v-else-if="activeSection.id === 'reading'" />
            <SettingsShortcuts v-else-if="activeSection.id === 'shortcuts'" />
            <SettingsData v-else-if="activeSection.id === 'storage'" />
            <SettingsAbout v-else-if="activeSection.id === 'about'" />

            <template v-if="showProductionHeader">
              <header class="settings-section-head">
                <div>
                  <h1>{{ activeSection.label }}</h1>
                  <p>{{ activeTab?.description || activeSection.description }}</p>
                </div>
              </header>
              <SettingsTabBar
                v-if="tabs.length > 1"
                :tabs="tabs"
                :model-value="activeTab?.id || tabs[0].id"
                :label="`${activeSection.label}子分类`"
                @update:model-value="selectTab"
              />
            </template>

            <SettingsMcp v-if="showMcp" bare />

            <SettingsBili
              v-if="activeSection.id === 'connections' && activeTab?.id === 'bili'"
              @login="productionUi.loginOpen = true"
              @subscriptions="openSubscriptions"
            />

            <div
              v-if="productionVisited"
              class="settings-production-host"
              :class="{ 'is-hidden': !productionSection }"
            >
              <ProductionSettings
                embedded
                :section="lastProductionSection"
                @login="productionUi.loginOpen = true"
              />
            </div>

            <section
              v-if="activeSection.id === 'connections' && activeTab?.id === 'sync'"
              class="settings-group settings-sync-scope"
            >
              <div class="settings-group-head">
                <h2>同步范围</h2>
                <p>同步按笔记库 ID 走同一份操作日志；冲突会留档到笔记库的 <code>.yebian/conflicts</code>。</p>
              </div>
              <div class="settings-scope-list">
                <div><b>会同步</b><span>Markdown 原文件与文件夹、标注、事实与史料、制作任务与订阅、配方、用量账本、白板。</span></div>
                <div><b>不同步</b><span>API Key、Cookie、同步 Token、ffmpeg 路径、索引与缓存、临时音频和续跑检查点。</span></div>
              </div>
            </section>

          </div>
        </div>
      </div>
    </main>

    <BiliLoginDialog :open="productionUi.loginOpen" @close="productionUi.loginOpen = false" @success="onLoginSuccess" />
  </div>
</template>
