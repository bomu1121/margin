import { useEffect, useState } from 'preact/hooks'
import { applyThemeTokens, createPaneClient, type PaneTheme } from './lib/wensu-pane'
import { fixtureCards } from './fixture'

const pane = createPaneClient()

type FilterId = 'all' | 'fixture' | 'theme' | 'manifest'

const filterOptions: Array<{ id: FilterId; label: string }> = [
  { id: 'all', label: '全部提示' },
  { id: 'fixture', label: '离线夹具' },
  { id: 'theme', label: '主题' },
  { id: 'manifest', label: '清单' },
]

const tagLabels: Record<string, string> = {
  fixture: '离线夹具',
  theme: '主题',
  manifest: '清单',
}

function matchesFilter(tag: string, filter: FilterId): boolean {
  return filter === 'all' || tag === filter
}

export function App() {
  const [theme, setTheme] = useState<PaneTheme | null>(null)
  const [active, setActive] = useState(true)
  const [count, setCount] = useState(0)
  const [filter, setFilter] = useState<FilterId>('all')
  const [query, setQuery] = useState('')

  useEffect(() => {
    let disposed = false
    // Render the complete workspace immediately; markHydrated only feeds host metrics.
    pane.markPainted()
    const apply = (next: PaneTheme) => {
      applyThemeTokens(next)
      if (!disposed) setTheme(next)
    }
    pane
      .ready()
      .then((next) => {
        apply(next)
        pane.markHydrated()
      })
      .catch(() => pane.markHydrated())
    const stopTheme = pane.onTheme(apply)
    const stopActive = pane.onActive(setActive)
    return () => {
      disposed = true
      stopTheme()
      stopActive()
    }
  }, [])

  const normalizedQuery = query.trim().toLowerCase()
  const queryMatches = (title: string, body: string, tag: string) => {
    if (!normalizedQuery) return true
    return `${title} ${body} ${tag} ${tagLabels[tag] ?? ''}`.toLowerCase().includes(normalizedQuery)
  }
  const visibleCards = fixtureCards.filter(
    (card) => matchesFilter(card.tag, filter) && queryMatches(card.title, card.body, card.tag),
  )
  const countFor = (id: FilterId) =>
    fixtureCards.filter((card) => matchesFilter(card.tag, id) && queryMatches(card.title, card.body, card.tag)).length
  const currentFilter = filterOptions.find((option) => option.id === filter) ?? filterOptions[0]
  const hasFilter = filter !== 'all' || normalizedQuery.length > 0

  const resetView = () => {
    setFilter('all')
    setQuery('')
  }

  return (
    <main class="wf-workbench wf-pane">
      <header class="wf-commandbar">
        <h1 class="wf-commandbar-title">{{PLUGIN_NAME}}</h1>
        <div class="wf-commandbar-context">
          {active ? '面板活动' : '面板已隐藏'} ·{' '}
          {theme?.mode === 'dark' ? '深色主题' : theme?.mode === 'light' ? '浅色主题' : '主题同步中'}
        </div>
        <div class="wf-commandbar-actions">
          <button type="button" class="wf-btn wf-btn-sm" onClick={() => setCount((value) => value + 1)}>
            本地交互 {count}
          </button>
        </div>
      </header>

      <aside class="wf-sidebar" aria-label="工作区导航">
        <div class="wf-sidebar-head">
          <span>提示目录</span>
          <span class="sidebar-total">{fixtureCards.length}</span>
        </div>
        <label class="wf-search wf-sidebar-search">
          <span class="wf-sr-only">筛选提示</span>
          <input
            value={query}
            placeholder="筛选提示"
            onInput={(event) => setQuery((event.currentTarget as HTMLInputElement).value)}
          />
          {query && (
            <button type="button" class="wf-search-clear" aria-label="清空搜索" onClick={() => setQuery('')}>
              ×
            </button>
          )}
        </label>
        <div class="wf-sidebar-label">视图</div>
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
                <span class="wf-sidebar-count">{countFor(option.id)}</span>
              </button>
            )
          })}
        </nav>
        <div class="wf-sidebar-footer">
          <span>本地 fixture</span>
          <span>{active ? 'active' : 'inactive'}</span>
        </div>
      </aside>

      <section class="wf-main">
        <div class="wf-page">
          <div class="wf-page-head">
            <div>
              <h2>{currentFilter.label}</h2>
              <p>{visibleCards.length} 条起始提示 · 可替换为当前工作区的真实内容</p>
            </div>
            <button type="button" class="wf-btn wf-btn-ghost wf-btn-sm" disabled={!hasFilter} onClick={resetView}>
              清除筛选
            </button>
          </div>

          <section class="wf-workspace-section" aria-labelledby="fixture-heading">
            <h2 id="fixture-heading">{normalizedQuery ? `“${query.trim()}” 的结果` : '工作区提示'}</h2>
            {visibleCards.length > 0 ? (
              <div class="fixture-grid">
                {visibleCards.map((card) => (
                  <article class="fixture-card wf-card" key={card.title}>
                    <span class="fixture-tag">{tagLabels[card.tag] ?? card.tag}</span>
                    <h3>{card.title}</h3>
                    <p>{card.body}</p>
                  </article>
                ))}
              </div>
            ) : (
              <div class="workspace-empty wf-card">
                <strong>没有匹配项</strong>
                <p>当前筛选下没有提示。</p>
                <button type="button" class="wf-btn wf-btn-sm" onClick={resetView}>
                  查看全部
                </button>
              </div>
            )}
          </section>

          <footer class="workspace-footnote">
            把 <code>panels[].devPaneUrl</code> 指向 <code>http://127.0.0.1:3944</code> 可在调试宿主里直接使用 HMR。
          </footer>
        </div>
      </section>
    </main>
  )
}
