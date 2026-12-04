<script setup lang="ts">
import { computed, ref } from 'vue'
import { Search } from 'lucide-vue-next'

interface Shortcut { keys: string[]; action: string }
interface ShortcutGroup { label: string; items: Shortcut[] }

const groups: ShortcutGroup[] = [
  {
    label: '全局导航',
    items: [
      { keys: ['Ctrl', 'K'], action: '打开命令面板' },
      { keys: ['Ctrl', ','], action: '打开设置' },
      { keys: ['Ctrl', '1'], action: '笔记' },
      { keys: ['Ctrl', '2'], action: '图谱' },
      { keys: ['Ctrl', '3'], action: '标签' },
      { keys: ['Ctrl', '4'], action: '史料' },
      { keys: ['Ctrl', '5'], action: '制作台' },
      { keys: ['Ctrl', '6'], action: '插件' },
    ],
  },
  {
    label: '笔记与面板',
    items: [
      { keys: ['Ctrl', 'N'], action: '新建笔记' },
      { keys: ['Ctrl', 'Shift', 'N'], action: '新建文件夹' },
      { keys: ['Ctrl', 'B'], action: '收起 / 展开左侧栏' },
      { keys: ['Ctrl', 'Alt', 'R'], action: '收起 / 展开页边右栏' },
      { keys: ['Ctrl', 'Alt', 'B'], action: '打开白板' },
      { keys: ['Esc'], action: '关闭面板、菜单或命令面板' },
    ],
  },
  {
    label: '侧栏文件操作',
    items: [
      { keys: ['↑', '↓'], action: '移动焦点' },
      { keys: ['Home', 'End'], action: '跳到首项 / 末项' },
      { keys: ['→', '←'], action: '展开 / 折叠文件夹' },
      { keys: ['Enter'], action: '打开笔记或折叠文件夹' },
      { keys: ['Space'], action: '多选当前项' },
      { keys: ['Ctrl', 'A'], action: '全选当前可见项' },
      { keys: ['Shift', '点击'], action: '连续选择' },
      { keys: ['Ctrl', 'C'], action: '复制' },
      { keys: ['Ctrl', 'X'], action: '剪切' },
      { keys: ['Ctrl', 'V'], action: '粘贴到当前文件夹' },
      { keys: ['Ctrl', 'D'], action: '创建副本' },
      { keys: ['F2'], action: '重命名' },
      { keys: ['Delete'], action: '删除（可撤销）' },
    ],
  },
]

const query = ref('')
const filtered = computed(() => {
  const value = query.value.trim().toLowerCase()
  if (!value) return groups
  return groups
    .map((group) => ({
      ...group,
      items: group.items.filter((item) =>
        `${item.action} ${item.keys.join(' ')}`.toLowerCase().includes(value),
      ),
    }))
    .filter((group) => group.items.length)
})
</script>

<template>
  <div class="settings-panel-body">
    <header class="settings-section-head">
      <div>
        <h1>快捷键</h1>
        <p>当前版本的真实键位。侧栏快捷键在文件树获得焦点后生效。</p>
      </div>
    </header>

    <label class="settings-inline-search">
      <Search :size="14" aria-hidden="true" />
      <input v-model="query" type="search" placeholder="搜索动作或按键…" aria-label="搜索快捷键" />
    </label>

    <section v-for="group in filtered" :key="group.label" class="settings-group">
      <div class="settings-group-head"><h2>{{ group.label }}</h2></div>
      <div class="settings-key-list">
        <div v-for="item in group.items" :key="`${group.label}-${item.action}`" class="settings-key-row">
          <span>{{ item.action }}</span>
          <span class="settings-keys">
            <template v-for="(key, index) in item.keys" :key="key">
              <kbd>{{ key }}</kbd><i v-if="index < item.keys.length - 1">+</i>
            </template>
          </span>
        </div>
      </div>
    </section>

    <p v-if="!filtered.length" class="settings-empty">没有匹配的快捷键。</p>
  </div>
</template>
