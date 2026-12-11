# Wensu panel SDK

`wensu-pane.ts` 是文溯面板插件的零依赖客户端。把它复制进插件仓库（例如 `src/lib/wensu-pane.ts`），不需要发布 npm 包。

```ts
import { applyThemeTokens, createPaneClient } from './wensu-pane'

const pane = createPaneClient()
applyThemeTokens(await pane.ready())
pane.markPainted()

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

Import `workbench-base.css` before the plugin's own stylesheet. It is the same byte-for-byte file the main window uses; it defines the shell tokens and real controls, not just a colour list.

```ts
import './styles/workbench-base.css'
import './styles.css'
```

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
