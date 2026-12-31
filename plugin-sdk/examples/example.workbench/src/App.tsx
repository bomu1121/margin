import { useEffect, useState } from 'preact/hooks'
import { applyThemeTokens, type PaneTheme } from './lib/wensu-pane'
import { createDevPaneClient } from './lib/wensu-pane-mock'
import { QuietLoad } from './lib/quiet-load'
import { defaultItems, type ReadingItem } from './fixture'

const pane = createDevPaneClient()
const STORAGE_KEY = 'reading.items.v1'

type FilterId = 'all' | 'open' | 'done'

const filterOptions: Array<{ id: FilterId; label: string }> = [
  { id: 'all', label: '全部' },
  { id: 'open', label: '未完成' },
  { id: 'done', label: '已完成' },
]

export function App() {
  const [theme, setTheme] = useState<PaneTheme | null>(null)
  const [active, setActive] = useState(true)
  const [items, setItems] = useState<ReadingItem[]>([])
  const [draft, setDraft] = useState('')
  const [status, setStatus] = useState('正在读取插件私有存储…')
  const [filter, setFilter] = useState<FilterId>('all')
  const [loaded, setLoaded] = useState(false)

  useEffect(() => {
    let disposed = false
    // The complete workbench shell is ready on the first frame; storage fills only the list.
    pane.markPainted()
    const apply = (next: PaneTheme) => {
      applyThemeTokens(next)
      if (!disposed) setTheme(next)
    }
    pane
      .ready()
      .then((next) => {
        apply(next)
      })
      .catch(() => undefined)
    const stopTheme = pane.onTheme(apply)
    const stopActive = pane.onActive(setActive)

    pane.storage
      .get(STORAGE_KEY)
      .then((raw) => {
        if (disposed) return
        if (raw) {
          try {
            const parsed = JSON.parse(raw) as unknown
            if (Array.isArray(parsed)) {
              setItems(parsed as ReadingItem[])
              setStatus('已从插件私有存储恢复')
              setLoaded(true)
              pane.markHydrated()
              return
            }
          } catch {
            // Fall back to the example data.
          }
        }
        setItems(defaultItems)
        setStatus('首次打开，已载入示例数据')
        setLoaded(true)
        pane.markHydrated()
      })
      .catch((error: unknown) => {
        if (disposed) return
        setItems(defaultItems)
        setStatus(`读取失败：${String(error)}`)
        setLoaded(true)
        pane.markHydrated()
      })

    return () => {
      disposed = true
      stopTheme()
      stopActive()
    }
  }, [])

  async function save(next: ReadingItem[]): Promise<void> {
    setItems(next)
    try {
      await pane.storage.set(STORAGE_KEY, JSON.stringify(next))
      setStatus('已保存到插件私有存储')
    } catch (error) {
      setStatus(`保存失败：${String(error)}`)
    }
  }

  function addItem(event: Event): void {
    event.preventDefault()
    const title = draft.trim()
    if (!title || !loaded) return
    void save([{ id: crypto.randomUUID(), title, done: false }, ...items])
    setDraft('')
    setFilter('all')
  }

  function toggleItem(id: string): void {
    void save(items.map((item) => (item.id === id ? { ...item, done: !item.done } : item)))
  }

  function removeItem(id: string): void {
    void save(items.filter((item) => item.id !== id))
  }

  const openCount = items.filter((item) => !item.done).length
  const doneCount = items.length - openCount
  const counts: Record<FilterId, number> = {
    all: items.length,
    open: openCount,
    done: doneCount,
  }
  const visibleItems = items.filter((item) => {
    if (filter === 'open') return !item.done
    if (filter === 'done') return item.done
    return true
  })
  const currentFilter = filterOptions.find((option) => option.id === filter) ?? filterOptions[0]
  const emptyMessage =
    items.length === 0
      ? '清单为空。添加一条，然后重开面板确认它被持久化。'
      : filter === 'open'
        ? '没有未完成条目。'
        : filter === 'done'
          ? '还没有已完成条目。'
          : '当前筛选下没有条目。'

  return (
    <main class="wf-workbench wf-pane">
      <header class="wf-commandbar">
        <h1 class="wf-commandbar-title">Example Workbench</h1>
        <div class="wf-commandbar-context" aria-live="polite">
          {status} · {theme?.mode === 'dark' ? '深色' : theme?.mode === 'light' ? '浅色' : '主题同步中'}
        </div>
        <div class="wf-commandbar-actions">
          <button type="button" class="wf-btn wf-btn-sm" disabled={!loaded} onClick={() => void save(defaultItems)}>
            恢复示例数据
          </button>
        </div>
      </header>

      <aside class="wf-sidebar" aria-label="清单筛选">
        <div class="wf-sidebar-head">
          <span>阅读清单</span>
          <span class="sidebar-total">{items.length}</span>
        </div>
        <div class="wf-sidebar-label">状态</div>
        <nav class="wf-sidebar-nav">
          {filterOptions.map((option) => {
            const selected = filter === option.id
            return (
              <button
                type="button"
                class={`wf-sidebar-row${selected ? ' is-active' : ''}`}
                aria-current={selected ? 'page' : undefined}
                key={option.id}
                onClick={() => setFilter(option.id)}
              >
                <span>{option.label}</span>
                <span class="wf-sidebar-count">{counts[option.id]}</span>
              </button>
            )
          })}
        </nav>
        <div class="wf-sidebar-footer">
          <span>仅插件私有存储</span>
          <span>{active ? '面板活动' : '面板隐藏'}</span>
        </div>
      </aside>

      <section class="wf-main">
        <div class="wf-page">
          <div class="wf-page-head">
            <div>
              <h2>{currentFilter.label}</h2>
              <p>{loaded ? `${visibleItems.length} 条记录 · 只读写当前插件的私有存储` : '正在准备本地清单'}</p>
            </div>
          </div>

          <section class="wf-workspace-section" aria-label="新增条目">
            <form class="task-form wf-card" onSubmit={addItem}>
              <div class="wf-field task-field">
                <span id="new-item-label">添加一条记录</span>
                <div class="task-form-row">
                  <input
                    class="wf-input"
                    id="new-item"
                    aria-labelledby="new-item-label"
                    value={draft}
                    maxLength={80}
                    disabled={!loaded}
                    placeholder="例如：跑一遍 npm run verify"
                    onInput={(event) => setDraft((event.currentTarget as HTMLInputElement).value)}
                  />
                  <button type="submit" class="wf-btn wf-btn-primary" disabled={!loaded || !draft.trim()}>
                    添加
                  </button>
                </div>
              </div>
            </form>
          </section>

          <section class="wf-workspace-section" aria-labelledby="task-list-heading">
            <h2 id="task-list-heading">条目</h2>
            {!loaded ? (
              <QuietLoad label="正在读取清单…" compact />
            ) : visibleItems.length > 0 ? (
              <ul class="task-list">
                {visibleItems.map((item) => (
                  <li class={`task-row wf-card${item.done ? ' is-done' : ''}`} key={item.id}>
                    <label class="wf-check">
                      <input type="checkbox" checked={item.done} onChange={() => toggleItem(item.id)} />
                      <span class="task-title">{item.title}</span>
                    </label>
                    <button
                      type="button"
                      class="task-remove wf-btn wf-btn-sm wf-btn-ghost"
                      onClick={() => removeItem(item.id)}
                      aria-label={`删除 ${item.title}`}
                    >
                      删除
                    </button>
                  </li>
                ))}
              </ul>
            ) : (
              <div class="task-empty wf-card">{emptyMessage}</div>
            )}
          </section>
        </div>
      </section>
    </main>
  )
}
