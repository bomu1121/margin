# Wensu panel SDK

`wensu-pane.ts` 是文溯面板插件的零依赖客户端。把它复制进插件仓库（例如 `src/lib/wensu-pane.ts`），不需要发布 npm 包。

```ts
import { applyThemeTokens, createPaneClient } from './wensu-pane'

const pane = createPaneClient()
applyThemeTokens(await pane.ready())
pane.markPainted()
// Once the first real data has rendered (metrics only):
pane.markHydrated()

const snapshot = await pane.call('resource.read', 'snapshot', { force: true })

// Long task: progress + real cancellation.
const controller = new AbortController()
const report = await pane.call('week.ai', 'generate', params, {
  timeoutMs: 120_000,
  signal: controller.signal,
  onProgress: ({ stage, percent, message }) => console.log(stage, percent, message),
})
// controller.abort() -> pane:cancel -> host stops the backend run

// Private storage and host browser (storage:readwrite / browser:open).
await pane.storage.set('reading.items.v1', JSON.stringify(items))
const raw = await pane.storage.get('reading.items.v1')
await pane.browser.open('https://example.com')
```

面板清单要求：

```json
"context": "workbench",
"capabilities": ["resource.read"]
```

完整清单字段、能力表、消息协议和迁移步骤见文溯仓库 [`docs/PLUGIN_SDK.md`](../docs/PLUGIN_SDK.md)。

## Visual base

Import `workbench-base.css` before the plugin's own stylesheet. It is the same byte-for-byte file the main window uses; it defines the shell tokens, the workspace skeleton and real controls, not just a colour list.

```ts
import './styles/workbench-base.css'
import './styles.css'
```

Every panel has three layers. The host window shell owns app identity, the `46px` titlebar, the `52px` global activity rail, the host sidebar when a route needs one, window controls and host chrome such as tabs, an address bar or a modal frame. The plugin skeleton owns only the current workspace: its commandbar, workspace navigation and content surface. The content inside `.wf-main` owns lists, forms, details and empty states. Never duplicate host chrome inside a plugin.

```tsx
<main class="wf-workbench wf-pane">
  <header class="wf-commandbar">
    <h1 class="wf-commandbar-title">工作区标题</h1>
    <div class="wf-commandbar-context">当前上下文 · 状态</div>
    <div class="wf-commandbar-actions">
      <button type="button" class="wf-btn wf-btn-sm">操作</button>
    </div>
  </header>
  <aside class="wf-sidebar" aria-label="工作区导航">
    <div class="wf-sidebar-head">目录</div>
    <div class="wf-sidebar-label">视图</div>
    <nav class="wf-sidebar-nav">
      <button type="button" class="wf-sidebar-row is-active" aria-current="page">全部</button>
    </nav>
    <div class="wf-sidebar-footer">状态</div>
  </aside>
  <section class="wf-main">
    <div class="wf-content-toolbar">
      <span class="wf-content-toolbar-meta">当前页面的筛选与状态</span>
      <div class="wf-content-toolbar-actions">
        <button type="button" class="wf-icon-btn" aria-label="刷新" title="刷新">…</button>
      </div>
    </div>
    <div class="wf-page">
      <div class="wf-page-head">
        <div>
          <h2>页面标题</h2>
          <p>页面说明</p>
        </div>
      </div>
      <section class="wf-workspace-section">…</section>
    </div>
  </section>
</main>
```

- `.wf-commandbar` is the `38px` workspace command bar: current workspace title, context and local actions. It is deliberately lower and lighter than the host's `46px` titlebar. `.wf-topbar*` remains a compatibility alias for existing panels; new code uses `.wf-commandbar*`.
- `.wf-content-toolbar` is the optional `36px` secondary toolbar for controls that belong to the current page. Place it inside `.wf-main`, use the canvas tone, and never make it sticky or put workspace identity in it. It must not look like another commandbar or window titlebar.
- `.wf-sidebar` holds only destinations, filters or lists inside the current workspace: fixed `232px`, independently scrolling, `32px` rows and `24px` group labels. It uses the quieter `--wf-workspace-rail` tone so it reads below the host's global rail and host sidebar. It is not app navigation.
- `.wf-main` is the only primary scroll container (`overflow: auto` + `scrollbar-gutter: stable`). Do not nest a second vertical scroll area or set `100vh` page heights.

Icon policy is part of the skeleton:

- The commandbar carries the current workspace title, context and local actions. Never put a plugin logo, product name or destination tab strip in it.
- Pure icon buttons in the commandbar use `.wf-icon-btn` with an accessible label and tooltip. Text destination tabs or segmented controls use text only; never mix an icon into one item of an otherwise text-only group.
- Every row at the same navigation level uses the same leading-icon choice. If one destination row has an icon, all sibling destination rows do. Counts and status dots are metadata, not leading icons.

Use the skeleton that matches the workspace instead of forcing every panel into two columns:

| Structure | Markup root | Owns |
| --- | --- | --- |
| Standard workspace | `.wf-workbench` | Commandbar + `232px` workspace sidebar + main; add `.has-dock` for a full-width footer `.wf-dock` |
| Single-column dashboard | `.wf-workbench.is-single` | Commandbar + main; no empty sidebar |
| Canvas workspace | `.wf-workbench.is-canvas` | Commandbar + `.wf-canvas-stage` + `.wf-dock`; add `.wf-inspector` for the `248px` right inspector. The inspector may be direct child or selected by `.has-inspector`. |
| Host-owned embedded navigation | `.wf-embed-rail` | A fixed-page list rendered inside host chrome. No commandbar, brand, window frame or second border because the host already supplies tabs, address bar and page switching. |

A host-owned plugin modal keeps its title, domain, sandbox marker, reload and close actions in the host header. Its iframe renders only the interactive content.

Below `680px`, the host titlebar and `52px` global rail remain. A two-column workspace becomes commandbar, a sidebar strip capped at `min(34vh, 220px)`, then main. A single-column workspace stays commandbar + main. A workspace with `.has-dock` appends the dock after main (or after the sidebar strip and main). A canvas becomes commandbar, stage, dock, then an inspector capped at `min(32vh, 210px)` with its own scroll.

- Keep `src/styles.css` to business layout (cards, forms, lists, empty states). Tokens, skeleton geometry and control rules come from the shared base.

```html
<button class="wf-btn wf-btn-primary">打包</button>
<input class="wf-input" placeholder="筛选" />
<nav class="wf-tabs">
  <button class="wf-tab is-active">概览</button>
  <button class="wf-tab">明细</button>
</nav>
```

- `30px` buttons, `32px` fields, `34px` underline tabs, `7px` radii.
- `.wf-tabs` / `.wf-tab` use an ink underline for the active tab; generic selected states are neutral gray, never a blue pill.
- `.wf-check` uses `accent-color: var(--shell-ink)`.
- Keep `--blue` / `--gold` / `--green` / `--red` for business meaning; do not add a second warm/beige theme.
- Pre-paint the neutral background in `index.html` and honor `?mode=dark|light` to avoid a white flash.

In the main app, `npm run styles:sync` copies the file, checker and lock into all plugin repos, the scaffold and the example. Every plugin's `npm run verify` runs `styles:check`; hand-editing the copy fails with a hash drift.

## Loading states

All panels use one loading primitive, never a stack of skeleton rows.

```tsx
import { QuietLoad } from './lib/quiet-load'

{loading && <QuietLoad label="正在读取…" />}
{railLoading && <QuietLoad label="正在读取列表…" compact />}
```

- Copy `quiet-load.tsx` (Preact) or `quiet-load.react.tsx` (React) into `src/lib/quiet-load.tsx`.
- The markup and styles live in `workbench-base.css` as `.wf-quiet` / `.wf-quiet-line`; do not re-declare them per panel.
- For an **in-place refresh**, loads under **250ms** render nothing; slower loads render one **2px indeterminate line** plus one low-contrast status line. For a **cold first paint**, show the quiet shell immediately (a delayed shell exposes the iframe's blank surface, which reads as a flash).
- Paint the real shell (header, navigation, local quiet state) immediately and call `pane.markPainted()` from its first commit; the host removes its Boot overlay on that signal. Call `pane.markHydrated()` after the first real data renders, for metrics only. Both are idempotent and deferred two frames by the SDK.
- Do **not** replay row skeletons on refresh, tab switch, repo switch, or minimize/restore. Keep the previous content, selection and scroll position until the new data is ready.
- A real first load of unrelated content may still use an empty shell (brand/title + `.wf-quiet`). An inline status in a table cell or button label is fine; it does not need the block primitive.
- Keep `scrollbar-gutter: stable` on the scroll container so the arrival of a scrollbar does not shift content horizontally.

## Offline capability fixtures

`wensu-pane-mock.ts` and `fixtures/` let a panel render and exercise every capability without a host or network:

```ts
import { createDevPaneClient } from './wensu-pane-mock'

const pane = createDevPaneClient()
const repos = await pane.call('git.read', 'listRepos')
const report = await pane.call('week.ai', 'generate', {}, {
  onProgress: ({ stage, percent }) => console.log(stage, percent),
})
```

- `createDevPaneClient()` returns the real host client when embedded and the mock when standalone.
- Fixtures cover `git.read` / `git.write`, `week.read` / `week.ai`, and `resource.read` / `resource.write`.
- `week.ai.generate` emits the same stage progress and honors `AbortSignal`.
- `pane.storage.get/set` use the host private store when embedded and `localStorage` in a standalone page; keys are 1-128 bytes and values are strings.
- `pane.browser.open` asks the host to open its side browser when embedded and falls back to `window.open` standalone.
- The mock is dev-only and is not part of `sdk.lock.json`; production plugins should keep calling the real host.
