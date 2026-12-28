<script setup lang="ts">
import type { Component } from 'vue'
import { computed, nextTick, ref, watch } from 'vue'
import {
  Bookmark,
  CornerDownLeft,
  Database,
  FilePlus2,
  FileText,
  FolderOpen,
  FolderPlus,
  ListVideo,
  MoonStar,
  PanelLeftClose,
  PanelRightClose,
  Search,
  Settings,
  StickyNote,
} from 'lucide-vue-next'

import * as api from '../lib/api'
import type { NoteMeta } from '../types'

interface CommandDefinition {
  id: string
  label: string
  detail: string
  hint: string
  keywords: string
  icon: Component
}

interface PaletteRow {
  kind: 'command' | 'note'
  key: string
  label: string
  detail: string
  hint: string
  icon: Component
  index: number
  noteId?: string
}

const props = defineProps<{
  open: boolean
  notes: NoteMeta[]
  lastNoteId?: string
}>()

const emit = defineEmits<{
  close: []
  command: [id: string]
  'open-note': [id: string]
}>()

const COMMANDS: CommandDefinition[] = [
  { id: 'new-note', label: '新建笔记', detail: '在当前文件夹创建一篇 Markdown 笔记', hint: 'Ctrl N', keywords: 'new note create 新建 笔记', icon: FilePlus2 },
  { id: 'new-folder', label: '新建文件夹', detail: '在当前文件夹下创建目录', hint: 'Ctrl Shift N', keywords: 'folder directory create 新建 文件夹 目录', icon: FolderPlus },
  { id: 'switch-vault', label: '切换笔记库', detail: '选择另一个本地 Markdown 目录', hint: '', keywords: 'vault library switch 笔记库 切换 目录', icon: FolderOpen },
  { id: 'reindex', label: '重建索引', detail: '重新扫描文件并重建全文检索索引', hint: '', keywords: 'index reindex fts 索引 重建 扫描', icon: Database },
  { id: 'open-settings', label: '打开设置', detail: '主题、快捷键、数据与高级设置', hint: 'Ctrl ,', keywords: 'settings preferences 设置 偏好 主题', icon: Settings },
  { id: 'open-common', label: '打开常用', detail: '收藏网页和常用入口，在内置浏览器中打开', hint: 'Ctrl 8', keywords: 'common bookmarks favorites browser 常用 收藏 书签 浏览器 网页', icon: Bookmark },
  { id: 'open-watch', label: '打开待看', detail: '收束 B 站视频，支持封面、收藏夹与同步', hint: '', keywords: 'watch bilibili video 待看 b站 视频 收藏夹', icon: ListVideo },
  { id: 'open-whiteboard', label: '打开白板', detail: '在新窗口中打开当前白板', hint: 'Ctrl Alt B', keywords: 'whiteboard board 白板 工作区', icon: StickyNote },
  { id: 'toggle-theme', label: '切换深浅色', detail: '在浅色与深色阅读模式之间切换', hint: '', keywords: 'theme dark light appearance 深浅色 主题 外观', icon: MoonStar },
  { id: 'toggle-sidebar', label: '切换文件侧栏', detail: '展开或收起左侧文件树', hint: 'Ctrl B', keywords: 'sidebar panel left 侧栏 文件树 收起', icon: PanelLeftClose },
  { id: 'toggle-rail', label: '切换右侧页边', detail: '展开或收起笔记的页边栏', hint: 'Ctrl Alt R', keywords: 'rail margin panel right 页边 右栏 收起', icon: PanelRightClose },
]

const query = ref('')
const activeIndex = ref(0)
const input = ref<HTMLInputElement | null>(null)
const remoteNotes = ref<NoteMeta[]>([])
const searching = ref(false)
let searchTimer: number | undefined
let searchToken = 0
let previousFocus: HTMLElement | null = null

const commandQuery = computed(() => {
  const text = query.value.trim()
  return text.startsWith('>') ? text.slice(1).trim() : text
})
const commandOnly = computed(() => query.value.trim().startsWith('>'))

const visibleCommands = computed<PaletteRow[]>(() => {
  const needle = commandQuery.value.toLowerCase().replace(/\s+/g, '')
  const matches = needle
    ? COMMANDS.filter((item) => `${item.label} ${item.detail} ${item.keywords}`.toLowerCase().replace(/\s+/g, '').includes(needle))
    : COMMANDS
  return matches.map((item, index) => ({
    kind: 'command',
    key: `command:${item.id}`,
    label: item.label,
    detail: item.detail,
    hint: item.hint,
    icon: item.icon,
    index,
  }))
})

const recentNotes = computed(() => {
  const byId = new Map(props.notes.map((note) => [note.id, note]))
  const pinned = props.lastNoteId ? byId.get(props.lastNoteId) : undefined
  const sorted = [...props.notes].sort((a, b) => b.mtime - a.mtime)
  return pinned ? [pinned, ...sorted.filter((note) => note.id !== pinned.id)] : sorted
})

const localNoteMatches = computed(() => {
  const needle = query.value.trim().toLowerCase()
  if (!needle) return recentNotes.value.slice(0, 8)
  return recentNotes.value.filter((note) =>
    `${note.title} ${note.relPath} ${note.up} ${note.tags.join(' ')}`.toLowerCase().includes(needle),
  )
})

const visibleNotes = computed<PaletteRow[]>(() => {
  if (commandOnly.value) return []
  const seen = new Set<string>()
  const source = query.value.trim() ? [...localNoteMatches.value, ...remoteNotes.value] : localNoteMatches.value
  const offset = visibleCommands.value.length
  return source
    .filter((note) => {
      if (seen.has(note.id)) return false
      seen.add(note.id)
      return true
    })
    .slice(0, 10)
    .map((note, index) => ({
      kind: 'note',
      key: `note:${note.id}`,
      label: note.title,
      detail: note.relPath.replace(/\.md$/i, ''),
      hint: note.annotationCount ? `${note.annotationCount} 标注` : '',
      icon: FileText,
      index: offset + index,
      noteId: note.id,
    }))
})

const flatRows = computed(() => [...visibleCommands.value, ...visibleNotes.value])
const activeKey = computed(() => flatRows.value[activeIndex.value]?.key ?? '')

function close(): void {
  emit('close')
}

function setActive(index: number): void {
  const rows = flatRows.value
  if (!rows.length) {
    activeIndex.value = 0
    return
  }
  activeIndex.value = Math.max(0, Math.min(index, rows.length - 1))
  void nextTick(() => {
    document.getElementById(`cp-${activeKey.value.replace(/[^a-zA-Z0-9_-]/g, '-')}`)?.scrollIntoView({ block: 'nearest' })
  })
}

function run(row: PaletteRow | undefined): void {
  if (!row) return
  close()
  if (row.kind === 'note' && row.noteId) emit('open-note', row.noteId)
  else if (row.kind === 'command') emit('command', row.key.slice('command:'.length))
}

function onKeydown(event: KeyboardEvent): void {
  event.stopPropagation()
  const key = event.key
  if (key === 'Escape') {
    event.preventDefault()
    close()
    return
  }
  if ((event.metaKey || event.ctrlKey) && key.toLowerCase() === 'k') {
    event.preventDefault()
    close()
    return
  }
  if (key === 'ArrowDown' || (key === 'Tab' && !event.shiftKey)) {
    event.preventDefault()
    setActive((activeIndex.value + 1) % Math.max(flatRows.value.length, 1))
    return
  }
  if (key === 'ArrowUp' || (key === 'Tab' && event.shiftKey)) {
    event.preventDefault()
    setActive((activeIndex.value - 1 + Math.max(flatRows.value.length, 1)) % Math.max(flatRows.value.length, 1))
    return
  }
  if (key === 'Home') {
    event.preventDefault()
    setActive(0)
    return
  }
  if (key === 'End') {
    event.preventDefault()
    setActive(flatRows.value.length - 1)
    return
  }
  if (key === 'Enter') {
    event.preventDefault()
    run(flatRows.value[activeIndex.value])
  }
}

async function searchRemote(text: string): Promise<void> {
  const token = ++searchToken
  const needle = text.trim()
  if (!needle || needle.startsWith('>')) {
    remoteNotes.value = []
    searching.value = false
    return
  }
  searching.value = true
  try {
    const result = await api.searchNotes(needle)
    if (token === searchToken) remoteNotes.value = result
  } catch {
    if (token === searchToken) remoteNotes.value = []
  } finally {
    if (token === searchToken) searching.value = false
  }
}

watch(query, (value) => {
  activeIndex.value = 0
  window.clearTimeout(searchTimer)
  searchTimer = window.setTimeout(() => void searchRemote(value), 120)
})

watch(flatRows, () => {
  if (activeIndex.value >= flatRows.value.length) activeIndex.value = Math.max(0, flatRows.value.length - 1)
})

watch(() => props.open, async (open) => {
  if (open) {
    previousFocus = document.activeElement instanceof HTMLElement ? document.activeElement : null
    query.value = ''
    remoteNotes.value = []
    activeIndex.value = 0
    await nextTick()
    input.value?.focus()
  } else {
    window.clearTimeout(searchTimer)
    searchToken += 1
    searching.value = false
    await nextTick()
    if (previousFocus && document.contains(previousFocus)) previousFocus.focus({ preventScroll: true })
    previousFocus = null
  }
})
</script>

<template>
  <Teleport to="body">
    <Transition name="cp">
      <div v-if="open" class="cp-layer" @pointerdown.self="close">
        <section
          class="cp-panel"
          role="dialog"
          aria-modal="true"
          aria-label="命令面板"
          @keydown="onKeydown"
        >
          <div class="cp-search">
            <Search :size="17" :stroke-width="1.8" aria-hidden="true" />
            <input
              ref="input"
              v-model="query"
              type="text"
              spellcheck="false"
              autocomplete="off"
              placeholder="搜索笔记，或输入命令…"
              aria-label="搜索笔记或命令"
              aria-controls="cp-list"
              :aria-activedescendant="activeKey ? `cp-${activeKey.replace(/[^a-zA-Z0-9_-]/g, '-')}` : undefined"
            />
            <span v-if="searching" class="cp-searching" aria-label="正在搜索"></span>
            <kbd>Esc</kbd>
          </div>

          <div id="cp-list" class="cp-list" role="listbox" aria-label="结果">
            <div v-if="visibleCommands.length" class="cp-section">
              <div class="cp-section-title">{{ commandOnly ? '命令' : query.trim() ? '匹配命令' : '命令' }}</div>
              <button
                v-for="row in visibleCommands"
                :id="`cp-${row.key.replace(/[^a-zA-Z0-9_-]/g, '-')}`"
                :key="row.key"
                type="button"
                class="cp-row"
                :class="{ 'is-active': row.index === activeIndex }"
                role="option"
                :aria-selected="row.index === activeIndex"
                @pointermove="activeIndex = row.index"
                @click="run(row)"
              >
                <span class="cp-icon"><component :is="row.icon" :size="15" :stroke-width="1.7" /></span>
                <span class="cp-copy"><b>{{ row.label }}</b><small>{{ row.detail }}</small></span>
                <kbd v-if="row.hint" class="cp-hint-key">{{ row.hint }}</kbd>
                <CornerDownLeft v-if="row.index === activeIndex" :size="13" class="cp-enter" aria-hidden="true" />
              </button>
            </div>

            <div v-if="visibleNotes.length" class="cp-section">
              <div class="cp-section-title">{{ query.trim() ? '笔记' : '最近笔记' }}</div>
              <button
                v-for="row in visibleNotes"
                :id="`cp-${row.key.replace(/[^a-zA-Z0-9_-]/g, '-')}`"
                :key="row.key"
                type="button"
                class="cp-row"
                :class="{ 'is-active': row.index === activeIndex }"
                role="option"
                :aria-selected="row.index === activeIndex"
                @pointermove="activeIndex = row.index"
                @click="run(row)"
              >
                <span class="cp-icon"><component :is="row.icon" :size="15" :stroke-width="1.7" /></span>
                <span class="cp-copy"><b>{{ row.label }}</b><small>{{ row.detail }}</small></span>
                <kbd v-if="row.hint" class="cp-hint-key">{{ row.hint }}</kbd>
                <CornerDownLeft v-if="row.index === activeIndex" :size="13" class="cp-enter" aria-hidden="true" />
              </button>
            </div>

            <p v-if="!flatRows.length" class="cp-empty">
              {{ searching ? '正在搜索…' : query.trim().startsWith('>') ? '没有匹配的命令' : '没有找到笔记或命令' }}
            </p>
          </div>

          <footer class="cp-foot">
            <span><kbd>↑</kbd><kbd>↓</kbd> 选择</span>
            <span><kbd>↵</kbd> 打开</span>
            <span><kbd>&gt;</kbd> 只搜命令</span>
            <span class="cp-foot-right"><kbd>Ctrl K</kbd> 随时呼出</span>
          </footer>
        </section>
      </div>
    </Transition>
  </Teleport>
</template>

<style scoped>
.cp-layer {
  position: fixed;
  inset: 0;
  z-index: 500;
  display: flex;
  align-items: flex-start;
  justify-content: center;
  padding: 12vh 16px 24px;
  background: rgb(13 13 13 / 0.18);
  backdrop-filter: blur(5px);
}

.cp-panel {
  width: min(640px, calc(100vw - 32px));
  max-height: min(620px, 72vh);
  display: flex;
  flex-direction: column;
  overflow: hidden;
  border: 1px solid var(--shell-border-strong);
  border-radius: 14px;
  background: var(--shell-surface);
  color: var(--shell-ink);
  box-shadow: 0 28px 90px rgb(0 0 0 / 0.24), 0 3px 12px rgb(0 0 0 / 0.1);
}

.cp-search {
  display: flex;
  align-items: center;
  gap: 10px;
  flex: none;
  height: 50px;
  padding: 0 14px;
  border-bottom: 1px solid var(--shell-border);
  color: var(--shell-ink-3);
}

.cp-search input {
  flex: 1;
  min-width: 0;
  height: 100%;
  padding: 0;
  border: 0;
  outline: 0;
  background: transparent;
  color: var(--shell-ink);
  font: 400 14px/1 var(--sans);
}

.cp-search input::placeholder { color: var(--shell-ink-3); }
.cp-search > kbd,
.cp-foot kbd {
  padding: 2px 5px;
  border: 1px solid var(--shell-border);
  border-radius: 4px;
  background: var(--shell-hover);
  color: var(--shell-ink-3);
  font: 500 9px/1.4 var(--mono);
}

.cp-searching {
  width: 13px;
  height: 13px;
  flex: none;
  border: 1.5px solid var(--shell-border-strong);
  border-top-color: var(--shell-ink-2);
  border-radius: 50%;
  animation: cp-spin 0.7s linear infinite;
}

@keyframes cp-spin { to { transform: rotate(360deg); } }

.cp-list {
  min-height: 0;
  overflow: auto;
  padding: 6px;
  overscroll-behavior: contain;
}

.cp-section + .cp-section { margin-top: 7px; }

.cp-section-title {
  padding: 7px 8px 5px;
  color: var(--shell-ink-3);
  font: 500 9.5px/1 var(--sans);
  letter-spacing: 0.06em;
  text-transform: uppercase;
}

.cp-row {
  display: flex;
  align-items: center;
  gap: 10px;
  width: 100%;
  min-height: 44px;
  padding: 6px 9px;
  border: 0;
  border-radius: 8px;
  background: transparent;
  color: var(--shell-ink-2);
  font: inherit;
  text-align: left;
  cursor: pointer;
}

.cp-row:hover,
.cp-row.is-active {
  background: var(--shell-selected);
  color: var(--shell-ink);
}

.cp-icon {
  display: grid;
  place-items: center;
  flex: none;
  width: 28px;
  height: 28px;
  border-radius: 7px;
  background: var(--shell-hover);
  color: var(--shell-ink-2);
}

.cp-copy {
  display: flex;
  flex: 1;
  flex-direction: column;
  gap: 2px;
  min-width: 0;
}

.cp-copy b,
.cp-copy small {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.cp-copy b { font: 500 12.5px/1.35 var(--sans); }
.cp-copy small { color: var(--shell-ink-3); font: 400 10.5px/1.35 var(--sans); }

.cp-hint-key {
  flex: none;
  color: var(--shell-ink-3);
  font: 400 9px/1 var(--mono);
}

.cp-enter {
  flex: none;
  color: var(--shell-ink-3);
}

.cp-empty {
  padding: 34px 18px;
  color: var(--shell-ink-3);
  font: 400 12px/1.6 var(--sans);
  text-align: center;
}

.cp-foot {
  display: flex;
  align-items: center;
  gap: 14px;
  flex: none;
  height: 36px;
  padding: 0 13px;
  border-top: 1px solid var(--shell-border);
  color: var(--shell-ink-3);
  font: 400 10px/1 var(--sans);
}

.cp-foot span { display: inline-flex; align-items: center; gap: 4px; }
.cp-foot-right { margin-left: auto; }

.cp-enter-active,
.cp-leave-active { transition: opacity 0.14s ease; }
.cp-enter-active .cp-panel,
.cp-leave-active .cp-panel { transition: transform 0.18s cubic-bezier(0.22, 1, 0.36, 1), opacity 0.14s ease; }
.cp-enter-from,
.cp-leave-to { opacity: 0; }
.cp-enter-from .cp-panel,
.cp-leave-to .cp-panel { opacity: 0; transform: translateY(-8px) scale(0.985); }

@media (max-width: 640px) {
  .cp-layer { padding-top: 8vh; }
  .cp-foot span:nth-child(3) { display: none; }
}

@media (prefers-reduced-motion: reduce) {
  .cp-enter-active,
  .cp-leave-active,
  .cp-enter-active .cp-panel,
  .cp-leave-active .cp-panel,
  .cp-searching { transition: none !important; animation: none !important; }
}
</style>
