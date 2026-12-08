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
```

面板清单要求：

```json
"context": "workbench",
"capabilities": ["resource.read"]
```

完整清单字段、能力表、消息协议和迁移步骤见文溯仓库 [`docs/PLUGIN_SDK.md`](../docs/PLUGIN_SDK.md)。
