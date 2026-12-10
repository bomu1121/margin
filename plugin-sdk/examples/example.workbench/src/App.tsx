import { useEffect, useState } from 'preact/hooks'
import { applyThemeTokens, type PaneTheme } from './lib/wensu-pane'
import { createDevPaneClient } from './lib/wensu-pane-mock'
import { defaultItems, type ReadingItem } from './fixture'

const pane = createDevPaneClient()
const STORAGE_KEY = 'reading.items.v1'

export function App() {
  const [theme, setTheme] = useState<PaneTheme | null>(null)
  const [active, setActive] = useState(true)
  const [items, setItems] = useState<ReadingItem[]>([])
  const [draft, setDraft] = useState('')
  const [status, setStatus] = useState('正在读取插件私有存储…')

  useEffect(() => {
    let disposed = false
    const apply = (next: PaneTheme) => {
      applyThemeTokens(next)
      if (!disposed) setTheme(next)
    }
    pane
      .ready()
      .then((next) => {
        apply(next)
        pane.markPainted()
      })
      .catch(() => pane.markPainted())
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
              return
            }
          } catch {
            // Fall back to the example data.
          }
        }
        setItems(defaultItems)
        setStatus('首次打开，已载入示例数据')
      })
      .catch((error: unknown) => {
        if (disposed) return
        setItems(defaultItems)
        setStatus(`读取失败：${String(error)}`)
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
    if (!title) return
    void save([{ id: crypto.randomUUID(), title, done: false }, ...items])
    setDraft('')
  }

  function toggleItem(id: string): void {
    void save(items.map((item) => (item.id === id ? { ...item, done: !item.done } : item)))
  }

  function removeItem(id: string): void {
    void save(items.filter((item) => item.id !== id))
  }

  const open = items.filter((item) => !item.done).length

  return (
    <main class="shell wf-pane">
      <header class="hero">
        <p class="eyebrow">Wensu example panel</p>
        <h1>Example Workbench</h1>
        <p class="meta">
          {active ? 'active' : 'inactive'} · theme {theme?.theme ?? 'loading'} · {open} 项未完成 · 只读写自己的存储
        </p>
      </header>

      <section class="status" aria-live="polite">
        <span>{status}</span>
        <button type="button" class="wf-btn" onClick={() => void save(defaultItems)}>
          恢复示例数据
        </button>
      </section>

      <form class="add" onSubmit={addItem}>
        <label for="new-item">添加一条只保存在插件私有存储里的条目</label>
        <div>
          <input
            class="wf-input"
            id="new-item"
            value={draft}
            maxLength={80}
            placeholder="例如：跑一遍 npm run verify"
            onInput={(event) => setDraft((event.currentTarget as HTMLInputElement).value)}
          />
          <button type="submit" class="wf-btn wf-btn-primary">添加</button>
        </div>
      </form>

      <ul class="list">
        {items.map((item) => (
          <li class={item.done ? 'is-done' : ''} key={item.id}>
            <label class="wf-check">
              <input type="checkbox" checked={item.done} onChange={() => toggleItem(item.id)} />
              <span>{item.title}</span>
            </label>
            <button type="button" class="remove wf-btn wf-btn-sm wf-btn-ghost" onClick={() => removeItem(item.id)} aria-label={`删除 ${item.title}`}>
              删除
            </button>
          </li>
        ))}
        {items.length === 0 && <li class="empty">清单为空。添加一条，然后重开面板确认它被持久化。</li>}
      </ul>

      <footer>
        这个示例声明了 <code>storage:readwrite</code>，只调用 <code>pane.storage</code> 和主题协议；不读取笔记、Git 或网络。
        独立页面会自动切到 SDK fixtures 与浏览器本地存储。
      </footer>
    </main>
  )
}
