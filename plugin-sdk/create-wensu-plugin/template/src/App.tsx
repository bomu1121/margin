import { useEffect, useState } from 'preact/hooks'
import { applyThemeTokens, createPaneClient, type PaneTheme } from './lib/wensu-pane'
import { fixtureCards } from './fixture'

const pane = createPaneClient()

export function App() {
  const [theme, setTheme] = useState<PaneTheme | null>(null)
  const [active, setActive] = useState(true)
  const [count, setCount] = useState(0)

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
    return () => {
      disposed = true
      stopTheme()
      stopActive()
    }
  }, [])

  return (
    <main class="shell">
      <header class="hero">
        <p class="eyebrow">Wensu panel plugin</p>
        <h1>{{PLUGIN_NAME}}</h1>
        <p class="meta">
          {active ? 'active' : 'inactive'} · theme {theme?.theme ?? 'loading'} · {fixtureCards.length} fixture cards
        </p>
      </header>

      <section class="toolbar">
        <button type="button" onClick={() => setCount((value) => value + 1)}>
          本地交互 {count}
        </button>
        <span>这个按钮不经过宿主，用来确认页面本身可交互。</span>
      </section>

      <section class="grid">
        {fixtureCards.map((card) => (
          <article class="card" key={card.title}>
            <h2>{card.title}</h2>
            <p>{card.body}</p>
            <span class="tag">{card.tag}</span>
          </article>
        ))}
      </section>

      <footer>
        下一步：把 <code>panels[].devPaneUrl</code> 指向 <code>http://127.0.0.1:3944</code>，在 debug 宿主里直接开 HMR。
      </footer>
    </main>
  )
}
