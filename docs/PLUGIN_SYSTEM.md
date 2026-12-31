# 插件系统设计与调研
- **边界**：只覆盖 `install_zip`；内置示例插件 `install_examples` 仍是直接覆盖，没有上一版。回滚不回滚插件私有存储格式。Windows 上旧面板占用文件时替换仍可能失败，但失败不会破坏当前版本和上一版。P401 时还没有签名、SHA256、更新检查和市场；P403 已补只读更新检查，安装前 SHA256 校验仍属于 M2-04。
> 2026-11-25 · 目标：给页边笔记加一层可安装、可禁用、权限可见的插件框架；先做只读命令，后续再扩面板、写入、agent 工具。
>
> 结论先说：**manifest 声明 + 独立 Worker 运行插件 JS + 宿主窄 RPC + 默认拒绝的权限**。不把 Tauri `invoke` 或 Node 交给插件，也不把插件代码塞进主渲染进程。
- **边界**：只覆盖 `install_zip`；内置示例插件 `install_examples` 仍是直接覆盖，没有上一版。回滚不回滚插件私有存储格式。Windows 上旧面板占用文件时替换仍可能失败，但失败不会破坏当前版本和上一版。P401 时还没有签名、SHA256、更新检查和市场；P403 已补只读更新检查，P404 已补 ZIP 同目录 `.sha256` 校验。
## 1. 调研：主流产品怎么接插件

### 1.1 横向对比

| 产品 | manifest | 扩展点 | 运行时 / 隔离 | 权限 | 生命周期 | 分发 / 版本 |
| --- | --- | --- | --- | --- | --- | --- |
| VS Code | `package.json`：`main`/`browser`、`activationEvents`、`contributes`、`engines.vscode` | commands / menus / configuration / views / languages / webview | Extension Host 独立进程（Node / Web Worker）；崩溃不拖垮 workbench | 无 per-extension 细粒度权限；Workspace Trust 只能限制一部分 | 懒激活 `activate()` / `deactivate()` | Marketplace `.vsix`；`engines` 控兼容 |
| Obsidian | `manifest.json`：`id`/`name`/`version`/`minAppVersion`/`main` | `addCommand`、ribbon、settings tab、`registerView`、事件 | 与宿主同一 JS 环境，**无沙箱**；官方明确无法限制插件权限 | 无 per-plugin 权限；只有全局 Restricted Mode | `onload` / `onunload`，`register*` 自动清理 | 社区目录 + GitHub release（`main.js`/`manifest.json`/`styles.css`） |
| Logseq | `package.json` + `logseq` 字段：`main`、`mode`（iframe/shadow） | command palette、slash command、UI item、`provideUI` | iframe 或 shadow DOM + 双工 RPC；API 面很宽 | 无权限清单 | `logseq.ready` / `beforeunload` | Marketplace / 开发者模式 |
| Joplin | `manifest.json`：`manifest_version`/`name`/`version`/`app_min_version` | commands、settings、dialogs/panels、白名单 content scripts | 独立 BrowserWindow 进程 + IPC；是稳定性隔离，不是安全沙箱 | 无权限模型；API 可读写数据 | `plugins.register({onStart})`；无 unload | `.jpl` + 官方仓库；`app_min_version` |
| Figma | `manifest.json`：`main`/`ui`/`editorType`/`capabilities`/`permissions`/`networkAccess`/`parameters` | plugin command、menu、relaunch buttons、参数化 Quick Actions | 主线程是精简 JS sandbox（无 DOM/fetch）；UI 是独立 iframe，只通过 `postMessage` 通信 | 能力位 + `permissions` + 域名级 `networkAccess`；`["none"]` 全禁 | 每次启动新建 sandbox，`figma.closePlugin()` 结束 | Community 审核；`api` 锁主版本 |
| Chrome MV3 | `manifest.json`：`background.service_worker`/`content_scripts`/`permissions`/`host_permissions`/`optional_permissions` | action、options、side panel、commands、content scripts、SW | Service Worker 非常驻；content script 在 ISOLATED world | 安装时按项授权；`host_permissions` 独立；可选权限要在用户手势里申请 | 事件唤醒；空闲约 30s 终止；状态需外置 | Web Store 审核；MV3 禁止远程可执行代码 |
| Raycast | `package.json` 超集：`commands`/`preferences`/`tools`/`ai` | view / no-view / menu-bar 命令、AI tools | Node + V8 isolate + 白名单 API；**无 OS 沙箱** | 无 per-extension 权限；靠系统 TCC | 命令加载，退出卸载；有内存上限 | PR 合并到官方仓库；`owner` + `access:"private"` |
| Adobe UXP | `manifest v5`：`entrypoints`/`requiredPermissions` | panel / command | UXP sandbox（无 Node），独立 JS 上下文 | **默认拒绝**：network.domains、clipboard、localFileSystem、launchProcess、webview | entrypoint `create/destroy`；300ms 超时 | Marketplace / 自托管 `.ccx` |
| MCP | JSON-RPC 2.0；`initialize` + `capabilities` | tools / resources / prompts | stdio 子进程或远程 HTTP；宿主负责沙箱 | OAuth / 本地配置 + 宿主 consent；工具注解只是提示 | `initialize → initialized → operation`；传输层关闭 | Registry；协议版本是日期串 |
| Claude Skills | `SKILL.md` + YAML frontmatter | 指令 + 可选脚本/资源 | API 在代码容器、Claude Code 在本机；Skill 本身不是沙箱 | `allowed-tools`（实验）+ 逐次询问 | 按需加载（元数据 → 正文 → 资源） | 文件/仓库/市场；无强制签名 |

### 1.2 提炼出的六条规律

1. **manifest 管“声明什么”，运行时 API 管“能做什么”。** VS Code/Obsidian/Figma/Chrome 都是这个分工；不要把权限散落在代码里。
2. **隔离强度决定安全上限。** VS Code 独立 Extension Host、Joplin 独立进程、Logseq iframe、Figma 双上下文；Obsidian/Raycast/Sketch 是全信任模型，不适合我们这种能读整个笔记库的应用。
3. **权限只有 Tauri/UXP/Chrome 做成一等公民。** 其余靠“只装可信插件”或全有全无开关；我们不能接受把 `app.vault` 直接交给第三方。
4. **UI 和逻辑分上下文。** Figma 的“逻辑 sandbox 无 DOM + UI iframe 只 postMessage”最适合笔记应用：命令需要读笔记，但不该碰主界面。
5. **生命周期要短、状态要外置、失败要可杀。** Chrome SW 随时回收、Figma 每次新建 sandbox、VS Code 可重启 host；插件不能假设自己常驻。
6. **分发从本地开始，签名/审核后置。** Obsidian/Joplin 都是先本地目录，再做目录/商店；我们的 v1 也应该先做“本地插件目录 + 显式安装”，不急着做市场。

### 1.3 明确不学的部分

- **不学 Obsidian 的同环境全权限**：插件能直接拿 `app.vault`、Node、网络；我们的笔记库、标注、任务和同步 token 都在同一进程里。
- **不学 Raycast 的 Node 全信任**：前端工程师写插件很方便，但 `fs`/`net` 无边界；桌面笔记应用不能接受。
- **不学 VS Code 的“扩展 host 与编辑器同权”**：VS Code 的 Workspace Trust 只是降低风险，不是 per-extension 权限。
- **不把 Tauri plugin 当第三方插件机制**：Tauri 2 的 plugin 是编译期 Rust crate + capability，随 app 构建，适合内置能力，不适合运行时安装第三方代码。

## 2. 本项目的约束与取舍

### 2.1 现状

- Tauri 2 + Vue 3 + TypeScript + Rust + SQLite；Windows 安装包约 8.8 MiB；**没有 Node sidecar**。
- 应用是“读笔记 + 标注 + 制作”，**不是 Markdown 编辑器**；v1 不应让插件改写笔记。
- CSP 是 `default-src 'self'; script-src 'self'; connect-src ipc: ...`；没有 `unsafe-eval`。
- 笔记正文可能包含 HTML 视觉块（sandbox iframe），内容本身不完全可信。
- 同步是 op log + 文件 blob；插件配置属于**设备本地**，不应该进笔记库同步。

### 2.2 为什么选 Web Worker

| 方案 | 优点 | 问题 | 结论 |
| --- | --- | --- | --- |
| 主渲染进程直接 `import()` 插件 | 最简单，Vue/DOM 都能用 | 插件能拿 `window.__TAURI_INTERNALS__`，可绕过所有权限；CSP 还要放开 `blob:`/`unsafe-eval` | 不用 |
| 独立 Tauri WebviewWindow | 有独立窗口 | Tauri 会给它注入 IPC；CSP 全局；窗口管理/焦点成本高 | 不用 |
| sandbox iframe + postMessage | UI 富交互；Figma 同款 | CSP 下加载插件代码要处理 blob/自定义协议；iframe 生命周期和尺寸更复杂 | v2 做面板时用 |
| **Web Worker + Blob** | **无 DOM、无 Tauri、无 Node；只能 postMessage；超时可直接 terminate** | 插件不能用 DOM；大计算会占一个线程 | **v1 选它** |
| QuickJS/Boa 嵌入 Rust | 真正的语言级沙箱 | 新增大依赖、构建链和二进制体积；v1 收益不匹配 | 后续评估 |
| 外部进程 / MCP | 语言无关、天然隔离 | 需要 Node/Python 运行时或子进程管理；v1 太重 | 后续做 agent 工具时接 |

Worker 的边界：
- 拿不到 `window`、`document`、`localStorage`、`__TAURI_INTERNALS__`。
- `fetch` 受父页 CSP `connect-src` 限制（当前只允许 IPC/localhost），所以默认**不能联网**。
- 只能通过宿主注入的 `margin` API 读当前笔记、读设置、返回 Markdown。

### 2.3 v1 的扩展点

| 扩展点 | v1 | 说明 |
| --- | --- | --- |
| `commands` | ✅ | `primary` 命令直接显示在笔记标题下方的主操作区，其余命令收在「更多」菜单；返回 Markdown 或面板 |
| `settings` | ✅ | boolean / text / select / number；select 支持 `optionLabels`；宿主渲染设置表单 |
| `permissions` | ✅ | `notes:read / git:read / git:write / ai:use / browser:open / storage:readwrite / favicon:read / resources:read / resources:write`；默认拒绝，启用时授权 |
| `panels` | ✅ | v2：跨域 sandbox iframe + URL 模板 + 字段；当前“江山时序”使用 |
| `notes:write` | ❌ | 应用不是编辑器；写入需要 patch/备份/同步设计，另开 |
| `net.fetch` | ❌ | 默认离线；后续走 Rust 侧域名 allowlist |
| agent tools / MCP | ⏳ | 设计上把 MCP server 当“外部插件运行时”，晚于命令框架 |
| 市场 / 签名 | ❌ | 先本地目录 + 显式安装；签名/审核后置 |

## 3. Manifest

插件目录：`<app_data>/plugins/<id>/`，至少包含 `plugin.json` 和 `main` 指向的 JS。

```json
{
  "id": "example.word-count",
  "name": "字数统计",
  "version": "1.0.0",
  "apiVersion": 1,
  "description": "统计当前笔记的中文字符、英文词数、标题数和预计阅读时间。",
  "author": "页边示例",
  "homepage": "https://example.com/plugin",
  "repository": "https://github.com/example/plugin",
  "features": ["统计中文字符和英文词", "估算阅读时间"],
  "icon": "assets/icon.svg",
  "screenshots": ["assets/shot.jpg"],
  "main": "main.js",
  "permissions": ["notes:read"],
  "settings": [
    { "key": "includeCode", "label": "包含代码/HTML 块", "type": "boolean", "default": true }
  ],
  "commands": [
    {
      "id": "count",
      "title": "统计当前笔记字数",
      "description": "返回字数、标题数和预计阅读时间。",
      "context": "note"
    }
  ]
}
```

约束：
- `id`：`^[a-z0-9][a-z0-9._-]{1,63}$`；目录名必须等于 id。
- `version`：semver；`apiVersion` 接受 `1`（命令插件）和 `2`（命令 + 面板）。
- `main`：只允许单层文件名（不允许 `../`、绝对路径）。
- `permissions`：白名单；`notes:read / git:read / git:write / ai:use / browser:open / storage:readwrite / favicon:read / resources:read / resources:write`，以及各业务面板自己的窄权限（如 `groupferry:*`、`pack:read` / `pack:run` / `deploy:read` / `deploy:run`）。
- `homepage` / `repository`：可选，只接受 `https://`，≤500 字符；插件页渲染成外链按钮。
- `license`：可选，≤40 字符，例如 `GPL-3.0`；只展示文本，不自动推断。
- `features`：可选，最多 8 条，每条 1–120 字符，用于插件详情「能做什么」。
- `icon` / `screenshots`：可选，必须是插件 `site/` 下的相对路径（禁止 `..`、反斜杠、绝对路径）；screenshots 最多 3 个。宿主通过 loopback 站点服务器读取，离线可用；没有 `site/` 的插件回退到内置图标。
- `commands`：最多 20 个；id 唯一；`context` 目前只支持 `note`。
- `settings`：最多 20 个；key 唯一；type 为 `boolean|text|select|number`；`select` 可用 `optionLabels` 显示中文。
- `panels`：最多 5 个；`url` 必须是 `https://` 模板；`{key}` 占位符由宿主填充；尺寸 480–1800 × 320–1200；字段最多 6 个，类型 `text|number`。
- manifest ≤ 64 KiB，入口 JS ≤ 512 KiB。

面板示例（`jiangshan.atlas`）：

```json
{
  "id": "jiangshan.atlas",
  "name": "江山时序",
  "version": "1.0.1",
  "apiVersion": 2,
  "main": "main.js",
  "permissions": ["notes:read"],
  "settings": [
    {
      "key": "lang",
      "label": "地图界面语言",
      "type": "select",
      "options": ["zh", "zh-tw", "en"],
      "optionLabels": { "zh": "简体中文", "zh-tw": "繁體中文", "en": "English" },
      "default": "zh"
    },
    { "key": "lock", "label": "锁定年份（隐藏时间轴）", "type": "boolean", "default": false }
  ],
  "panels": [
    {
      "id": "atlas",
      "title": "江山时序",
      "url": "https://deanchen.me/jiangshan-map/?embed=1&year={year}&place={place}&lang={lang}&lock={lock}",
      "width": 1180,
      "height": 800,
      "fields": [
        { "key": "year", "label": "年份", "type": "number" },
        { "key": "place", "label": "地点", "type": "text" }
      ]
    }
  ],
  "commands": [{ "id": "open", "title": "打开地图", "context": "note", "primary": true, "icon": "map", "when": "history" }]
}
```

命令可以返回 `{ panel: { id, params } }`；宿主按 `panel.id` 找声明、填 URL、打开面板。v1 的 `{markdown}` / `{message}` 仍然有效。

## 4. 运行时 API

插件入口是单文件 JS，在 Worker 里执行。它把命令挂到 `margin.commands`：

```js
margin.commands.count = async (ctx) => {
  const note = await margin.notes.read(ctx.noteId)
  const text = note.body
  return { markdown: `## 字数统计\n\n- 字符：${text.length}` }
}
```

宿主注入的 `margin`：

| API | 说明 | 权限 |
| --- | --- | --- |
| `margin.notes.read(noteId)` | 返回 `{ id, title, body }`；只能读当前笔记库 | `notes:read` |
| `margin.browser.open(url)` | 请求宿主把现有单视图页边浏览器导航到 `http/https` 地址；不创建新 WebView | `browser:open` |
| `margin.settings` | 当前插件设置对象；运行前注入 | — |
| `margin.commands` | 插件注册命令的对象；key 必须匹配 manifest | — |

面板 iframe 可以向宿主发送：

```js
parent.postMessage({ type: 'host:browser-open', id: 'req-1', url: 'https://example.com/' }, '*')
```

宿主会校验 `event.source`、iframe origin、插件启用状态和 `browser:open` 授权，再打开页边浏览器；成功时关闭非嵌入式面板。若带 `id`，回执为 `{ type: 'host:browser-result', id, ok, error }`。桥只接受 http/https，拒绝带用户名/密码的 URL，最多 2048 字符。

面板也可以按页面 URL 请求站点图标：

```js
parent.postMessage({ type: 'host:favicon-get', id: 'ico-1', url: 'https://example.com/' }, '*')
```

需要 `favicon:read`。宿主只接受 http/https 页面 URL（最多 2048 字符，拒绝用户名/密码），先读页面声明的 `link[rel~="icon"]` / `apple-touch-icon`，再回退到同源 `/favicon.ico`、`/favicon.png`；只返回受支持的小尺寸图片 `data:` URL，不返回正文。回执为 `{ type: 'host:favicon-result', id, ok, value, error }`。成功缓存 24 小时、失败缓存 10 分钟，最多 256 个源；HTML 与图标各限制 512 KiB，单次整体超时 7 秒。

命令返回：
- `{ markdown: string }`：宿主在结果弹窗里按 Markdown 渲染（支持 ```html 视觉块）。
- `{ message: string }`：纯文本。
- 抛错：宿主显示错误，不崩溃。

Worker 生命周期：
- 每次运行命令创建一个新 Worker；`run` 消息带上 `commandId`、`context`、`settings`。
- 10 秒超时；超时/worker error 立即 `terminate()`。
- 插件入口在加载时只允许注册命令，不应做长耗时工作；长任务放到命令函数里。

## 5. 宿主与权限

- 启用插件时，UI 列出 manifest 请求的权限；用户勾选/确认后才写入 `state.json`。
- `notes:read` / `browser.open` / `resources:*` 的 RPC 在**前端宿主**检查：插件已启用 + 已授权 + 当前命令/面板存在；Rust 侧只提供 `get_note`、现有 `note-browser`、资源快照和插件指标等已有命令。
- 插件拿不到 Tauri IPC。Worker 启动时覆盖 `fetch` / `XMLHttpRequest` / `WebSocket` / `EventSource` / `importScripts` / 子 Worker；实测 `fetch("https://example.com")` 返回「插件 v1 不允许联网」。CSP 的 `connect-src` 仍是第二层防线。
- 禁用/卸载会终止该插件当前 Worker；状态文件原子写入。
- ZIP 覆盖安装后比较新旧 manifest 的权限声明：新增权限未授权时保留 `enabled=true` 但标记 `needsPermission`，插件页暂停运行并提供「授权并启用」；移除权限只更新可用范围，不误停仍满足新清单的插件。
- 插件配置存 `<app_data>/plugins/state.json`，**不进同步**；换机器需要重新启用/配置。

## 6. 目录与生命周期

```
<app_data>/plugins/
├── state.json
├── .previous-<id>/          # ZIP 覆盖安装保留的上一版
├── jiangshan.atlas/
│   ├── plugin.json
│   ├── main.js
│   └── site/
└── ...
```

- 扫描：应用启动/打开插件页/点“重新扫描”时读取。
- 安装内置插件：Rust 把内置插件写到 plugins 目录，已存在不覆盖；目前只剩江山时序。
- 安装自己的插件：把目录放进 plugins，点“重新扫描”。
- ZIP 安装/更新：安装器校验清单、路径和大小，保留 `state.json`，上一版放 `.previous-<id>`；低版本默认拒绝，权限变化在插件页显式提示。
- 一键更新：插件 manifest 声明 `registry` 后，插件页「检查更新」只读版本；点「更新到 vX」时 Rust 重新读取 registry，只接受 HTTPS ZIP，流式下载并同步计算 SHA256，校验通过才复用 `install_zip`。包内 `id/version` 必须与 registry 一致；失败不改变当前版本和上一版。
- 卸载：删除当前目录、`.previous-<id>` 和 state 条目；只允许 app data 下的插件目录。私有存储 `.storage/<id>.json` 默认保留，用户显式勾选后才删除。
- 长任务：`week.ai.generate` 通过 `weekpane-progress` 事件向宿主推送阶段；宿主转发成 `pane:rpc-progress`。用户取消、宿主看门狗超时或面板关闭都会发 `pane:cancel`，后端用 `CancellationToken` 终止 Git 子进程和模型 HTTP 请求。
- 失败：manifest 错误显示在插件页；运行错误显示在结果弹窗；不自动禁用（v1），但可以手动禁用。

## 7. 内置示例（已于 P254 移除）

`example.word-count`、`example.heading-audit`、`example.link-audit` 三个测试插件已从代码和内置安装列表移除，只保留 `jiangshan.atlas`。下面 10.2 里关于字数统计/标题体检/链接清单的实测是历史记录，不再能在新安装里复现。

## 8. 安全边界与诚实清单

**已做**
- 插件逻辑在 Worker，无 DOM/Tauri/Node。
- 权限默认拒绝；启用时显式授权。
- `browser:open` 只接受 http/https，复用现有单视图页边浏览器；插件不能自行创建 WebView、改 bounds 或读页面内容。
- 超时 10s + terminate；Worker 崩溃只影响本次运行。
- 入口/清单大小限制；路径只允许单层文件名。
- 插件状态本地保存，不进同步。
- `storage:readwrite` 给面板/命令插件一份按插件隔离的本机 JSON 存储（单值 256KiB、总量 1MiB），仍要求插件有效、启用且显式授权；不是通用数据库，不参与同步。
- `favicon:read` 只做“按页面 URL 读图标”：http/https、无凭据、限长，返回图片 `data:` URL；不返回正文、Cookie 或响应头，也不是通用网络代理。它允许访问内网/本机地址，因为内网站点的图标本来就在内网；这是显式权限，安装时需要用户授权。
- registry 一键更新只接受 HTTPS，限制单包 64 MiB、180s 超时，拒绝非 HTTPS 重定向；下载边写盘边算 SHA256，并在换入前核对 ZIP 内 `plugin.json` 的 id/version，避免“registry 说是 A、包其实是 B”。

**没做 / 后续**
- 没有签名/审核/市场；本地插件等同“用户信任的代码”。
- 插件不能写笔记、不能直接联网、不能注册 agent 工具；`browser:open` 只是宿主代开链接，属于网络出口能力，URL 参数可能携带笔记内容。`favicon:read` 是受限的出站 GET：目标站点仍能看到请求来源和 UA，且可被用来探测内网端点是否存在、响应快慢和图片格式；不要把它当成匿名代理。
- Worker 仍是同源脚本，能消耗 CPU/内存；超时只管时间，不管内存。
- 没有 per-note scope；`notes:read` 可读整个笔记库。
- 没有持久化运行日志/审计表；v1 只在 UI 显示本次结果/错误。
- 面板 UI 已有 sandbox iframe，但只有 manifest 白名单 context、字段传递、`host:browser-open`、`host:storage-get/set` 和 `host:favicon-get` 窄桥；不是通用页面路由，也不提供任意 Tauri IPC。

## 9. 参考

- VS Code: [extension manifest](https://code.visualstudio.com/api/references/extension-manifest)、[activation events](https://code.visualstudio.com/api/references/activation-events)、[extension host](https://code.visualstudio.com/api/advanced-topics/extension-host)、[webview](https://code.visualstudio.com/api/extension-guides/webview)、[runtime security](https://code.visualstudio.com/docs/editor/extension-runtime-security)
- Obsidian: [Manifest](https://docs.obsidian.md/Reference/Manifest)、[lifecycle](https://docs.obsidian.md/Plugins/Guides/Manage+plugin+lifecycle)、[plugin security](https://obsidian.md/help/Extending+Obsidian/Plugin+security)
- Logseq: [SDK](https://plugins-doc.logseq.com/)、[ILSPluginUser](https://logseq.github.io/plugins/interfaces/ILSPluginUser.html)
- Joplin: [manifest](https://joplinapp.org/help/api/references/plugin_manifest/)、[plugin spec](https://joplinapp.org/help/dev/spec/plugins/)
- Figma: [manifest](https://developers.figma.com/docs/plugins/manifest/)、[how plugins run](https://developers.figma.com/docs/plugins/how-plugins-run/)、[network access](https://developers.figma.com/docs/plugins/manifest/#networkaccess)
- Chrome: [manifest](https://developer.chrome.com/docs/extensions/reference/manifest)、[service worker lifecycle](https://developer.chrome.com/docs/extensions/develop/concepts/service-workers/lifecycle)、[permissions](https://developer.chrome.com/docs/extensions/develop/concepts/declare-permissions)
- Raycast: [manifest](https://developers.raycast.com/information/manifest)、[security](https://developers.raycast.com/information/security)
- Adobe UXP: [manifest v5](https://developer.adobe.com/photoshop/uxp/2022/guides/uxp_guide/uxp-misc/manifest-v5/)
- MCP: [spec 2025-06-18](https://modelcontextprotocol.io/specification/2025-06-18)、[tools](https://modelcontextprotocol.io/specification/2025-06-18/server/tools)、[security best practices](https://modelcontextprotocol.io/specification/2025-06-18/basic/security_best_practices)
- Claude Skills: [overview](https://platform.claude.com/docs/en/agents-and-tools/agent-skills/overview)、[spec](https://agentskills.io/specification)
- Tauri 2: [plugins](https://v2.tauri.app/develop/plugins/)、[capabilities](https://v2.tauri.app/security/capabilities/)

## 10. 实现与实测（2026-11-25）

### 10.1 落地范围

- Rust `src-tauri/src/plugins.rs`：manifest 校验、扫描、`state.json`、启用/权限、设置校验、示例安装、卸载、打开目录；4 个单测。
- Tauri 命令：`plugins_list` / `plugins_set_enabled` / `plugins_save_settings` / `plugins_source` / `plugins_open_dir` / `plugins_install_examples` / `plugins_uninstall`。
- 前端：
  - `src/lib/pluginWorker.js?raw`：Worker 运行时 + `margin` RPC 桥。
  - `src/lib/pluginRuntime.ts`：每次命令新建 Worker、12s 超时、`notes.read` 宿主代理、结果归一化、Proxy 克隆。
  - `src/stores/plugins.ts`：列表/启用/设置/运行。
  - `src/views/PluginsView.vue` + `/plugins` 路由 + 顶栏「插件」。
  - `PluginCommandButton.vue`：笔记标题下方的主操作按钮和「更多」命令菜单；菜单 Teleport 到 body 并用 fixed 定位，避免被 `.doc-scroll` 裁剪；结果 Markdown 弹窗。
  - `src/styles/plugins.css`。
- CSP：`script-src 'self'; worker-src 'self' blob:;`。
- 内置插件：`src-tauri/plugins/examples/jiangshan-atlas`，用 `include_str!` 安装到 app data；三个测试示例已于 P254 移除。

### 10.2 实测

- `cargo test --lib` **292 passed / 0 failed / 8 ignored**（P244 后实跑；P237 时 290；P226 时 275）。
- `npm run build` 通过（P244 main 675.64 kB / gzip 226.42 kB；whiteboard 66.26 kB）。
- 安装示例：3 个插件写入 `%APPDATA%/com.yebian.notes/plugins/`，默认未启用；启用 3 个后 `plugins_list` 返回 `enabled=true`。
- 在《乌克兰无人艇在班加西击沉水星号》上运行「统计当前笔记字数」：
  - 字符（不含空白）**4,443**，中文字符 **2,396**，英文/数字词 **245**，标题 **5**（H2 5），链接 0，预计阅读 **7 分钟**。
- 「标题体检」：标题 5 个、问题 0 个。
- 「链接清单」：该笔记链接 0 个（预期，正文没有 URL）。
- 设置：关闭 `includeCode` 保存后 `plugins_list` 返回 `{"includeCode":false}`；恢复为 true。
- 权限：临时插件 `test.denied` 没声明 `notes:read`，启用后运行返回 `插件没有获得 notes:read 权限`（11ms），验证宿主侧默认拒绝。
- 失败隔离：临时插件 `test.loop` 死循环，**12.012s** 后超时并 terminate，主界面不受影响。
- 截图：`72-plugins-empty.png`、`73-plugins-enabled.png`、`74-plugin-menu.png`、`75-plugin-result.png`、`76-plugins-dark.png`。

### 10.3 这次没做 / 不要误读

- **不能写笔记**：`notes:write` 没实现；应用不是编辑器，写入要补 patch/版本/同步设计。
- **不能联网**：Worker 继承 `connect-src`，插件没有 host fetch；`net.fetch` 只是设计里的后续权限。
- **面板 v2 已有一个真实插件**：江山时序；面板是跨域 iframe，不是本地 DOM/canvas；命令仍是 Markdown/面板二选一。面板没有双向 postMessage，不能把地图里点选的地点写回笔记；P228 只把面板已经解析出的 `year/place` 存入 front matter。
- **没有 MCP/agent tools**：MCP 作为外部插件运行时的设计在 §1.3 / §2.3，v1 未接。
- **没有签名/市场/审核**：本地插件等同用户信任的代码；启用提示写明“读取整个笔记库”。
- **没有审计表/持久日志**：只在本次结果弹窗和插件页显示错误。
- **Worker 不是内存沙箱**：只按时间 terminate，不能阻止插件吃内存；`notes:read` 也没有 per-note scope。
- **插件状态不同步**：`state.json` 在 app data，换机器要重新启用/配置。
- **未重打安装包**：CSP/Worker 只在 dev 原生窗口验收；安装版要重打后再确认。


## 11. 面板插件 v2 与“江山时序”（2026-11-25，P225）

### 11.1 运行时

- 命令在 Worker 里读笔记，返回 `{ panel: { id, params } }`；宿主用 `PluginPanelHost.vue` 打开面板。
- 面板 URL 只能来自 manifest 的 `https://` 模板；宿主只允许 `https:` frame，并显示域名 +「跨域沙箱」。
- iframe `sandbox="allow-scripts allow-same-origin allow-popups allow-forms"`；地图是独立 origin，不能读页边笔记 DOM，也不能拿 `__TAURI_INTERNALS__`。
- 面板只在命令触发时创建，关闭即销毁；不常驻、不预加载。
- 命令可以声明 `primary:true` + `icon` + `when`（`always`/`history`）；主命令直接出现在笔记标题右侧的操作区，次要命令才进「更多」菜单。
- 面板字段由 manifest 声明，宿主渲染年份/地点等输入；改字段点「定位」才重建 URL，不在每个按键重载。**P237 起江山时序不再走这套字段条**，改用 `AtlasPanel.vue` 的地点清单（见 11.5）；通用字段条仍供其他面板插件使用。
- 25 秒加载超时；超时/错误显示重试和「在浏览器打开」。
- 面板参数只来自笔记的 `year/place/person/event/lang/lock`；**不把笔记正文、标题、标注、token 传给第三方**。

### 11.2 江山时序触发

- 插件：`jiangshan.atlas` v1.0.10（P238 本地补丁：隐藏 embed 激活盾），`apiVersion: 2`，`permissions: ["notes:read"]`。
- 只对历史笔记开放：`领域/历史`，或 `periods` 里存在非日期项；`2025-08` 这类发布日期不算历史（P230 修），技术/财经笔记返回“不是历史内容”。
- 年份：正文前 4,000 字的“公元 23 年/前 202 年”优先；其次 25 条事件地名表（昆阳之战 23/昆阳、壬寅宫变 1542/北京、青苗法 1069/开封等），再其次 `periods`/标题/人物/事件匹配朝代表；匹配不到留空，不再兜底 1100；没有年份时宿主不加载 iframe。单字朝代只允许从 `periods/tags` 匹配，避免“写明/美元”生成 1500/1300。
- 地点：标题/事件先匹配事件地名表和常见古城关隘词表（昆阳、长安、洛阳、赤壁、蓝关等），再扫正文前 4,000 字；没有就留空。
- ~~面板有 4 个字段：年份、地点（都可逗号多站）、人物（可多人）、事件（上游事件键）~~ **P237 已移除这条字段条**：入口改为地图上方一条「本篇地图」chip 横条，点一个 chip 只加载一个地点；多站逗号路线不再出现在 UI。
- 面板「AI 定位」：宿主 `map_context(note_id)` 用当前模型抽 `{year,place,person,event,confidence,reason}`，按内容 SHA-256 缓存到 app data；失败/无 Key 回退规则。地图收 `year/place/person/event/lang/lock`；AI 缓存只补规则缺的年份/地点，不覆盖规则，也不自动注入人物/事件。手改字段存本机并标「上次定位」。
- 命令 `primary:true` + `icon` + `when:history`：历史笔记标题右侧直出「打开地图」，非历史不显示；次要命令才进「更多」。
- 设计、上游调研、离线/双向路线见 [JIANGSHAN_INTEGRATION.md](JIANGSHAN_INTEGRATION.md)。

### 11.3 内置插件升级

- `install_examples` 现在会在**内置 manifest 版本更高**时覆盖 `plugin.json`/`main.js`，保留 `enabled/permissions/settings` 状态；同版本不覆盖用户文件。这保证地图插件迭代能更新到已安装机器。

### 11.4 面板 UI 改版：地点清单 + 单点（2026-11-26，P237）

- 用户反馈字段条（年份/地点/人物/事件/定位/AI 定位/存入笔记/hint）「繁琐且多余」，多站路线也「杂乱不堪」。P237 把 atlas 从通用 `PluginPanelHost` 拆出，改用 `AtlasPanel.vue`：`.plugin-panel-fields` 不再渲染。
- 顶部「本篇地图 · N 处」横条：`extractMapPoints()` 从标题 + `events/periods` + 正文抽地点/事件，事件 chip 给出精确年份（如 隗嚣 32年·陇右、昆阳之战 23年·昆阳），地名 chip 复用规则年份并标「约」；最多 12 个，chip 内只显示 `label` + `年份 · 地点`，超出横向滚动。
- 地图一次只加载一个点：URL 只带该点的 `year/place/event`，`person` 固定为空；点 chip 即切换，不再拼逗号多站路线。
- 选中优先级：**显式 initial（正文 token / 搜索行）> 保存的上下文 > 第一个 chip**。这样从正文点「隗嚣」不会被默认的昆阳覆盖。
- 开关「正文地名可点」在横条右端：`mapLinks` store 持久化到 localStorage（按笔记），`NoteView` 用 TreeWalker 把正文文本节点里的地点/事件包成 `.note-map-token`，点击直接开对应单点；关闭立即 unwrap。实测开启后 12 个 token，点隗嚣开 32/陇右，关闭归零。
- 布局（用户追问“会不会太占地图区域”后改）：原 218px 竖栏在 1136 面板里占 19%，改为 **48px 横向 chip 条**后地图宽度 **918→1134px（+23.5%）**、面积 **+15.0%**；1024 宽下 **806→1024px（+27.1%）**、面积 **+18.4%**；高度只少 48px（−6.9%）。520/1024/1180 三档实测横条 46–48px，无横向溢出；≤900px 隐藏「本篇地图」文字，只留 chip + 开关。
- 可点性：token 下划线原用 `--blue-line`，对纸色对比 **1.44:1**，100% 缩放下几乎看不出可点；改为 `--blue` 65%（**3.17:1**，暗色 1.67→**3.59**），仍用虚线。数值按 sRGB 相对亮度 + WCAG 对比公式计算。
- 安装包：P237 后重打 NSIS **18,429,517 B / 17.58 MiB**，主程序 24,980,480 B；未在安装版上重新验收面板。
- 截图：`p238b-map-rail-1180.png`、`p238b-map-rail-1024.png`、`p238b-map-rail-520.png`（竖栏旧版：`p238-map-list-inline.png`）。

### 11.5 地图打开即可操作（2026-11-26，P238）

- 「点击以操作地图」不是宿主加的，是上游 embed 模式自带的 `#embed-shield`：透明层拦截 `pointerdown/move/up`、`mousedown`、`touch*`、`wheel`、`dblclick`，点一次才加 `is-hidden`；`root` 的 `mouseleave` 又会把它复原。
- 面板本身是弹层主内容，没有正文滚动需要保护，所以本地站点新增 `site/local.css`（紧跟 `style.css` 之后）设 `#embed-shield{display:none!important}`。没有改上游 `app.js`；grep `_embedActive` 全文件只有 2 处，均在该 shield 内部，隐藏后没有其它逻辑依赖。
- 插件版本升到 **1.0.10**：`install_examples` 只在版本更高或站点缺失时重拷，靠版本号让已安装机器拿到补丁；它是手动命令，要进插件页点「安装内置插件」，应用启动不会自动更新。
- 实测：app data 的 `index.html` 已含 `local.css`，HTTP **200 / 570 B**；iframe 内 `#embed-shield` computed `display:none`；**未点地图**在 `#svg-stage-wrap` 上滚轮一次，`#atlas-svg` viewBox `384.6 287.9 384.6 250.0` → `553.0 332.4 247.7 161.0`（放大），证明手势直达地图。
- 安装包：P238 后 NSIS **18,428,120 B / 17.57 MiB**，主程序 24,980,480 B；未在安装版上重新验收。
- **边界**：补丁属于 vendored 站点，重新下载上游站点后要补回 `local.css` 和 `index.html` 的 `<link>`；盾隐藏后滚轮/触摸不再传给宿主（面板里符合预期）；副作用是没了“避免文章滚动被地图抢走”的保护，但只影响本地面板副本。

### 11.6 弹层层级（2026-11-26，P239）

- 原因：插件面板、图谱、制作台三个弹层都是 **z-index 120**，而侧栏右键菜单 200、toast 210、确认框 300、笔记插件菜单 220 都比它高，所以菜单/toast 会穿到弹窗上面。用户反馈“这个之前在其他弹窗里也出现过”。
- 约定：导航 40 / 浮层 60 / 菜单 200–230 / 模态 400 / 模态内确认 420 / toast 500。改动：`.plugin-panel-overlay`、`.graph-overlay`、`.prod-overlay`、`.welcome` → **400**；`.plugin-result-overlay` → **410**；`.confirm-backdrop`、`.prod-conflict-overlay` → **420**；`.toast`、`.prod-toast`、`.plugin-action-toast` → **500**。菜单 `200–230` 不动。
- 实测（dev + CDP）：overlay computed `z-index: 400`；页面上注入 `z-index:220`、`300` 两个测试块后，面板中心 `document.elementFromPoint` 返回 `IFRAME.plugin-panel-iframe`（不是测试块）；再注入 `500` 的块才命中测试块，说明顺序符合约定。
- **边界**：只调层级，没有改菜单打开/关闭逻辑；没有逐弹窗做视觉回归（图谱/制作台只验证了 CSS 值）。

### 11.7 地图内元素默认精简（2026-11-26，P240）

- 默认（P241 起，用户指定）：`朝代时间轴 ✗ / 地点资料卡 ✗ / 图层图例 ✓ / 年份徽标 ✓`。时间轴和资料卡默认隐藏；图例、徽标默认显示；右上「在江山时序里打开」（`#embed-open`）和面板头部的外部打开重复，永久隐藏。
- 顶栏「显示」菜单提供四个复选框（时间轴/资料卡/图例/徽标），状态存 localStorage `yebian.atlas.layers.v1`；打开开关后即时生效，不重载 iframe。默认值在 `AtlasPanel.vue::readLayers()` 里，站点 `<html>` 预挂 `yb-hide-card yb-hide-timeline`。
- 通信：`index.html` 的 `<html>` 预挂隐藏类；`local.css` 只负责 `html.yb-hide-* #target { display:none !important }`；`local.js` 监听 `message`，只接受 `{type:'yebian:atlas-ui', state}`，按布尔值增删 `yb-hide-*` 类。宿主 `AtlasPanel.vue` 在 iframe `load` 和开关变化时 `postMessage` 到 iframe origin。
- 为什么用类而不是内联样式：打开开关只需移除类，元素回到上游原本的 `display`（`#genealogy-card` 是 flex、`#scrubber-dock` 是 grid），不用在补丁里复刻布局。
- 实测（P241 后）：默认 `class="yb-hide-card yb-hide-timeline is-embed"`，资料卡/时间轴 computed `none`，图例/徽标 `flex`；勾选资料卡后 `display:flex`；时间轴打开后回 `grid`。截图 `p241-atlas-default-1180.png`；菜单/旧默认见 `p240-atlas-layers-menu.png`、`p240-atlas-clean-1180.png`。
- **边界**：依赖上游元素 id，重 vendor 时需核对；远端回退站点没有 `local.js`，复选框禁用并提示“不支持”；时间轴默认关后只能用 chip 切换年份；资料卡仍需在地图上点地点才会出现；设置按设备存，不同步；已有 localStorage 选择的设备不会被强制切到新默认。P241 后 NSIS **18,431,021 B / 17.58 MiB**，主程序 24,980,480 B；`npm run build` main 668.80 kB / gzip 224.19 kB、whiteboard 66.26 kB。

### 11.8 地图面板头部去重（2026-11-26，P242）

- AtlasPanel 头部删掉三样重复/技术信息：标题上方的 kicker「江山时序」（与 `<h2>` 重复）、`.plugin-panel-domain`（「本地地图」或 host）、`.plugin-panel-isolation`（「跨域沙箱」）。
- 头部压缩：`.map-panel .plugin-panel-head` `min-height: 44px`（原 54）、padding `6px 8px 6px 14px`、标题 15px（原 16）；保留标题和刷新/外部打开/关闭三个操作。
- 1180 下头部 + chip 条共 **92px**，比之前少 10px，全部给地图；截图 `p242-atlas-compact-1180.png`。P242 后 NSIS **18,428,757 B / 17.58 MiB**，主程序 24,980,480 B；`npm run build` main 668.80 kB / gzip 224.19 kB、whiteboard 66.26 kB。
- **边界**：通用 `PluginPanelHost` 的面板仍显示域名和「跨域沙箱」；地图面板不再显示本地/远端回退状态；标题仍占一行，没有和 chip 条合并（窄到 520 时会挤）。

### 11.9 仅年份匹配（2026-11-26，P243）

- 现象：某笔记清单出现「初始地点 250年」，但正文没有任何地点。`addInitialPoint()` 之前用 `place || '初始地点'` 兜底，把“只有年份”伪装成了地点。
- 数据：该文 `events` 为空、正文不命中 25 条事件表和地名表，唯一信号是 `periods:["三国"]`；worker 的 `PERIODS` 把「三国」映射到代表年 **250**，所以 year 有、place 空。
- 改法：无 place/event 时只生成 `全图` chip（`id=initial-year`，place 为空），清单头显示「仅年份」；若正文已经解析出地点，就不再插全图。worker 的 `inferYear` 改为返回 `{year, source}`，`open` 参数增加 `yearSource`（`explicit`/`event`/`period`），宿主对 `period` 年份标「约」。
- 实测：该文 `本篇地图 / 仅年份`、chip `全图 / 约250年`、iframe `year=250&place=`；《刘秀》仍 `3 处` + 三个地点 chip。插件 **1.0.13**；截图 `p243-atlas-year-only.png`。P243 后 NSIS **18,429,724 B / 17.58 MiB**，主程序 24,980,480 B。
- **边界**：250 是「三国」代表年，不是文章确切纪年；没有地名/事件命中时不会硬造地点，具体位置仍需 AI 定位或手补；只有年份且正文无地点时才出现「全图」入口。

### 11.10 边界

- P236 起地图优先从本地插件站点加载：49 MB 裁剪站点进安装包资源，安装到 app data 后由 127.0.0.1 loopback 服务提供；远端站保留为回退。地图字体仍走 Google Fonts，断网时回退；离线首屏/GeoJSON/Canvas 基准未做。
- 没有双向桥：地图里的点选/人物轨迹不能回写笔记。
- AI 地点抽取已做（P226），P228 又把结果写回笔记 front matter：`地图年份/地点/人物/事件/来源/置信度/依据/内容哈希`；面板优先读笔记，`map_context_save` 保存，跨设备随笔记同步。年份是硬门槛，没有年份不加载地图。P229 把每次现场 `map_context` 调用写入同步表 `production_usage_events`，并进制作台「本月用量」；笔记/缓存命中 0 token 不写；P234 显示最近 8 条单次调用；P235 用内容哈希标 stale。结果仍可能错；账本没有分页/删除/人工复核，P229 之前的调用未回填；AI 成稿不会自动生成地图字段，批量回填用 `tools/map-backfill.mjs` 显式执行。P230 支持多站路线和 person/event 参数，规则召回 12 篇历史笔记里 6 篇年份+地点都有、2 篇只有年份、4 篇都没有；事件表只有 25 条，仍需 AI/手填补。P231 把面板入口扩到出处卡片和白板 agent 卡：`MapPanelLauncher` 读笔记上下文后挂同一个 `PluginPanelHost`；人物轨迹默认关闭（保存 person 不再默认切人物卡）；白板非历史卡隐藏。还修了 `loadPlugins` 并发：20 个入口同时 mount 时共享 `loadPromise`，否则只有第一个组件拿到插件。P232 把入口扩到侧栏搜索结果：历史笔记行右侧显示地图图标，点击走同一 launcher；`MapPanelLauncher` 多根组件补了 `inheritAttrs:false` + `v-bind="$attrs"`，让搜索定位/白板按钮 class 生效。P233 让白板 sticky/link/todo 卡片按文本识别年份/事件后打开只读地图（无 noteId 时没有 AI/存入）；P234 给本月账本加最近 8 条单次调用列表；P235 在 front matter 写 `地图内容哈希`，正文改动后返回 `stale` 并在面板提示重跑。P236 把 49 MB 地图站点作为插件资源随安装包分发，安装后由 loopback HTTP 服务提供，离线可用；NSIS 17.57 MiB。P237 把 atlas 面板从“字段条 + 多站路线”改成“左侧本篇地点清单 + 右侧单点”，并加正文地名可点开关；清单是规则抽取（事件表 25 条 + 地名表），不是 AI 多点识别，年份可能缺失或为约值；新面板暂时没有手动加地点、单点 AI 定位、存入笔记，旧的多站 front matter 仍可读但 UI 不展示。
- 面板插件没有签名/市场；启用本地插件仍等同信任其代码。地图数据/许可归属见 JIANGSHAN 文档（GPL-3.0；CHGIS/Hartwell 边界数据另有限制）。

## 12. 插件页重做（2026-11-26，P244）

- 问题：旧页面是单列大卡片，把介绍、权限、命令、面板、设置、安装路径全部摊开；4 个插件就占满整页，地图插件只有一句技术描述，没有功能、截图和来源链接。
- 调研：VS Code Marketplace / Open VSX 用列表 + 详情页承载 README、仓库和版本；Obsidian 社区插件用列表 + 详情弹层，头部放图标/作者/许可证；ZCode Marketplace 规范把 hero、信息区和高级信息分开。共同点是**列表紧凑、详情丰富、渐进披露、外链真实**。
- 新结构：左侧 300px 已安装列表（搜索、全部/已启用/有面板/示例过滤、状态点、示例标签），右侧详情（hero、官网/仓库、许可证、截图、功能、命令/面板用法、设置、权限、折叠技术信息）。默认选中 `jiangshan.atlas`；窄窗 <900px 左栏变横向列表并自动把选中项滚进可视区。
- manifest 展示字段：`homepage`、`repository`（https，≤500）、`license`（≤40）、`features`（≤8 条，每条 ≤120）、`icon`、`screenshots`（≤3，site 下安全相对路径）。`PluginInfo` 全部透传给前端；旧 manifest 不受影响。
- 状态修复：`enabled && needsPermission` 显示琥珀「缺少权限」而不是绿色「已启用」；统计只算 `enabled && !error && !needsPermission`；设置增加 dirty 提示并在保存后用返回值重置；卸载改行内二次确认。
- 许可纠正：地图站点 `LICENSE` 与 GitHub 均为 **GPL-3.0**，旧文档和 `author` 里的 MIT 是错的；插件 1.0.14 改作者 `DeanChensj`、`license: GPL-3.0`，并在 JIANGSHAN 文档保留 CHGIS/Hartwell 数据限制。
- 实测：默认详情 6 条功能、官网/仓库两个按钮、`GPL-3.0`、截图 `naturalWidth=1000`；搜索「地图」1 行，示例过滤 3 个；禁用字数统计后统计 `3 个已启用 · 3 个命令`，恢复后回 4；设置改动出现「未保存」、保存后消失。`cargo test --lib` **292 passed / 8 ignored**；截图 `p244-plugins-final.png`、`p244-plugins-1024.png`、`p244-plugins-900.png`、`p244-plugins-520f.png`。
- **边界**：没有远程市场、评分、下载量、更新检查和签名；图标/截图只支持插件 `site/` 下的相对路径；详情不渲染 README/Changelog；地图面板仍需在历史笔记里打开；已安装机器需手动点「安装内置插件」才会重拷 1.0.14 站点。P244 后 NSIS **18,551,103 B / 17.69 MiB**，主程序 25,004,544 B；main 675.64 kB / gzip 226.42 kB、whiteboard 66.26 kB。

## 13. 常用页固定页插件、私有存储与站点图标（2026-12-09，P441）

- **定位**：常用页（浏览器固定页式收藏夹 + 分组搜索 + 页边浏览器入口）不再属于文溯内建路由页面，而在独立仓库 `D:\Develop\commonpages` 维护；文溯只保留通用插件宿主、`/common` 工作区壳和 `browser:open` / `storage:readwrite` / `favicon:read` 三条窄桥。
- **manifest**：id `commonpages.workbench`，版本 **0.3.0**，权限 `browser:open` + `storage:readwrite` + `favicon:read`；面板 context `workbench`、`capabilities: []`、`minAppVersion: 0.1.0`，站点 `site/index.html`；`plugin/main.js` 不注册命令、定时器或后台监听，因此未打开 `/common` 时不常驻 Worker/iframe。
- **固定页界面（P441）**：去掉左侧分组栏，改成顶部搜索 + 分组胶囊 + 图标瓦片；瓦片高 108px、图标容器 56px、图标 32px、标题两行，编辑/删除只在悬停或键盘聚焦时出现，添加页是虚线瓦片 + 弹窗。宿主 `CommonPagesBoot.vue` 的首屏骨架也按同一 58px 头部 + 胶囊筛选 + 瓦片布局绘制，避免先闪旧侧栏/横卡再跳版。
- **存储 API**：Rust `PluginManager` 新增 `storage_get/set`，Tauri 命令 `plugin_storage_get/set`，前端 `pluginStorageGet/Set`；面板 iframe 发 `{type:'host:storage-get'|'host:storage-set', id, key, value}`，宿主校验 `event.source`、iframe origin、manifest、启用状态和权限后回 `{type:'host:storage-result', id, ok, value, error}`。Worker 命令侧同名 API 是 `margin.storage.get/set`。
- **限额与落盘**：key 1–128B，单值 ≤256KiB，单插件总量 ≤1MiB，文件 ≤2MiB；JSON 为 `BTreeMap<String,String>`，临时文件 + rename 原子写；路径是 `<app_data>/plugins/.storage/<plugin-id>.json`。`scan()` 跳过 `assets` 和所有 `.` 开头目录，`.storage` 不会被当插件。
- **分块**：插件用 `bookmarks.v1` 存索引 `{version:2,chunks,count}`，`bookmarks.v2.NNN` 每块目标 ≤180KiB；保留旧单数组迁移。5000 条实测 5 块、**968,054B**，在 1MiB 总量内；1000 条 1 块、**192,322B**。
- **站点图标（P441 / P477）**：宿主新增 `src-tauri/src/favicon.rs`、`plugin_favicon(id, url)` 和 `host:favicon-get → host:favicon-result` 消息。只接受 http/https 页面 URL（≤2048 字符、无凭据），先读页面声明的 `link[rel~="icon"]` / `shortcut icon`，再回退同源 `/favicon.ico`、`/favicon.png`；`apple-touch-icon` 只作为兜底，避免把带实色底的桌面图标当成标签页图标（P477）。只返回小尺寸图片 `data:` URL，不返回正文、Cookie 或响应头。HTML/图标各限 512KiB、SVG 128KiB、单请求 6s、整体 7s；成功缓存 24h、失败 10min、最多 256 个源。
- **旧性能数字**：下面的虚拟滚动数据来自 P396 的 96px 横向卡片布局，不是当前 108px 固定页瓦片布局。新布局沿用同一分块存储与虚拟滚动，但 P441 没有重跑 1000/5000 条基准，不能把旧数字当作新布局实测。面板 1531×995、列表可视高 935px 时，5000 条由全量渲染 **834–875ms / 80,113 DOM / 22–46MB heap** 降到 **275–280ms / 28–45 行 / 575–864 DOM / 8.4–10.0MB heap**，搜索 1 条 **5.1ms**；1000 条 **184–187ms / 28–33 行 / 575–660 DOM / 4.2–4.6MB heap / 搜索 3.0ms**。
- **验证（P441）**：插件 `npm run verify` 通过（JS **32.78kB / gzip 12.87kB**，CSS **22.80kB / gzip 4.72kB**），`npm run install:local` 已更新本机插件目录；`npm run package` 产出 **20.1KiB** ZIP 和 registry，最后一次本地包的 SHA256 为 `2a4589cf51ab08eed0fbeeccf26a24191fa118d1097787e8353c298f6a7ba61d`。宿主 `cargo check --lib --no-default-features` 与 `npm run build` 通过（main **934.60kB / gzip 303.12kB**），`favicon::tests` **4/4**、`plugins::tests` **44/44**。真实 dev WebView2（2560×1392，DPR 1）：内网 `http://10.10.10.49.187:8081/` 图标读成 **188×188 PNG data URL**，GitHub 读成 **32×32 ICO data URL**；新增、编辑、二次确认删除、搜索、分组筛选、最近打开排序和页边浏览器打开均走通，原收藏保留，测试收藏已删除。浅色/深色截图 `shots/commonpages-host-light-final.png`、`shots/commonpages-host-dark-final.png`，窄宽 900/760/520/390 无横向溢出。
- **边界**：`storage:readwrite` 是插件私有 key-value，不是 SQL/同步，也不抓正文；favicon 只在宿主内存缓存，插件不落盘，读取失败、登录后才有图标、脚本生成图标或超过大小限制时回退首字母。`favicon:read` 允许宿主访问目标站点和内网/本机地址（读取内网图标所需），目标站点能看到请求来源和 UA，也可被用来探测内网端点；它不是通用代理。单视图浏览器无多标签/下载/登录态隔离/崩溃恢复；新布局性能未重测；未在 release 安装包复测，未推送 tag/Release。

## 14. 声明式面板能力与 ZIP 安装（2026-12-08，P397）

- **问题**：四个面板插件（GitPane / WeekPane / ResourcePane / CommonPages）各占一个 `context`，宿主 `PluginPanelHost.vue` 里是四组前缀、四组方法白名单、三个 `if` 分支。新做面板必须改宿主，插件侧只能靠记忆抄协议。
- **新协议**：面板用 `context: "workbench"` + `capabilities: [...]`，消息前缀统一 `pane:`；`pane:rpc` 必须带 `capability` 字段。宿主新增 `src/lib/pluginCapabilities.ts` 注册表，能力名 → 权限集合 + 方法白名单 + 传输函数。新增只用现有能力的面板，不改 `PluginPanelHost`。
- **能力表**：`git.read` / `git.write` / `week.read` / `week.ai` / `week.archive` / `resource.read` / `resource.write`；`week.ai` 需要 `git:read` + `ai:use`，`week.archive` 需要 `git:read` + `notes:write:week`。Rust `CAPABILITIES` 与 TS 注册表同名，清单里未知能力或缺少对应权限会直接报错（错误显示在插件页，不再静默失败）。
- **面板形态**：`capabilities` 可以为空，纯展示面板仍可用 `pane:theme/active/painted` 和通用 `host:storage-*` / `host:browser-open`；`context` 不是 `workbench` 时不允许声明能力。
- **minAppVersion**：清单新增 `minAppVersion`（`x.y.z`，空为不限制），Rust 用 `CARGO_PKG_VERSION` 与 `tauri.conf.json` 的 `0.1.0` 对齐；高于当前宿主时插件页显示“需要文溯 x 或更高版本”。
- **ZIP 安装**：Rust `PluginManager::install_zip` + Tauri `plugins_install_zip`；插件页新增「从 ZIP 安装」。支持根目录 `plugin.json` 或单一顶层目录；拒绝 `..`、绝对路径、反斜杠、盘符、符号链接、超过 2000 条目 / 16MiB 单文件 / 64MiB 总解压量；解压到 `.install-<uuid>` 后再换入，失败回滚备份，`state.json` 的启用状态、权限和设置保留。
- **SDK**：`plugin-sdk/wensu-pane.ts` 零依赖，提供 `ready / call / markPainted / markHydrated / onTheme / onActive / close`；`docs/PLUGIN_SDK.md` 给出清单、能力表、消息契约、四个插件的迁移步骤。GitPane 0.2.0、ResourcePane 0.2.0、WeekPane 0.2.0、CommonPages 0.2.0 均已迁移，可作为参考实现。
- **兼容**：旧 `git-workbench` / `weekly-workbench` / `resource-workbench` / `commonpages-workbench` 与旧前缀保留；`resourcepane:` 0.1.x 等旧安装仍能用，宿主按方法名映射到对应能力。四个仓库现在都是 0.2.0 的 `workbench` + `pane:` 实现；旧分支只做兼容，待一轮真机后删除。
- **验证**：`cargo test --lib --no-default-features plugins::tests` **16/16**（新增能力权限、未知能力、minAppVersion、ZIP 安装/覆盖/根目录/遍历/多顶层目录）；`npm run build` 通过（main **876.11kB / gzip 290.31kB**，CSS **488.33kB / gzip 75.02kB**）；ResourcePane `npm run verify` 通过（JS **34.98kB / gzip 12.91kB**，transport **2.44kB**）；真实 dev WebView2：`/metrics` 加载 `workbench` 面板，`pane:rpc` 返回真实进程树（9 进程、私有 570.6MiB、工作集 893.5MiB、整机 2.0%）；对 0.2.0 ZIP 调 `plugins_install_zip` 返回 `replaced=true`，启用状态和两项权限保留。
- **边界**：能力仍是宿主白名单，插件不能自定义；校验在前端，Rust 只暴露固定命令；ZIP 安装是本地信任模型，没有签名、市场、自动更新和下载量；`minAppVersion` 只比较 `x.y.z` 数字段；面板仍是 iframe + postMessage，不是 sidecar。

## 15. ZIP 降级保护与回滚（2026-12-08，P401）

- **问题**：P397 的 `install_zip` 只要清单合法就覆盖，低于当前版本也会静默安装；旧目录在换入新版本后直接删除，用户回退测试或装错包时没有上一版可用。
- **签名**：`PluginManager::install_zip(path, allow_downgrade)` 与 Tauri `plugins_install_zip { path, allowDowngrade }`。新版本号低于当前版本且未明确允许时返回 `检测到降级：2.0.0 → 1.0.0；当前版本已保留。确认允许降级后再安装。`，不触碰当前目录。
- **上一版目录**：升级时把旧当前目录落到 `plugins/.previous-<id>/`；已有上一版先移到 `.trash-<uuid>`，新版本换入成功后再清理。失败时恢复旧当前目录和旧上一版。`scan()` 跳过所有 `.` 开头目录，不会把上一版当第二个插件。
- **回滚**：`plugins_rollback { id }` 把当前目录与 `.previous-<id>` 交换；被换下的当前版本成为新的上一版，所以可以连续「回滚 → 切回」。`PluginInfo.previousVersion` 暴露上一版号，插件页按版本关系显示「回滚到 vX」或「切回 vX」。
- **状态**：启用、权限和设置都在插件目录外的 `state.json`，目录交换不读写它；实测 v1→v2→v1→v2 后 `enabled=true`、`notes:read`、`mode=x` 都保留。
- **前端**：降级错误在插件页变成行内确认条，按钮「确认降级安装 / 取消」，不以浏览器原生 `confirm` 作为唯一交互；详情页有上一版信息与回滚按钮。`PluginPanelHost` 监听 `plugin.version/path`，覆盖安装或回滚后自动重载仍保活的 iframe，避免 GitPane 继续跑旧 JS。
- **卸载**：同时删除当前目录和 `.previous-<id>`；插件私有存储 `.storage/<id>.json` 默认保留（P410 已补显式清理选项）。
- **验证**：`cargo test --lib --no-default-features plugins::tests` **22/22**；`npm run build` 通过（main **878.21kB / gzip 290.97kB**，CSS **488.33kB / gzip 75.02kB**）；真实 dev WebView2 用临时 `codex.rollback-test` 跑完 v1 安装→启用/设置→v2 覆盖→回滚 v1→切回 v2→未确认降级被拒→确认降级成功→卸载清理，`state.json` 全程保留，测试插件和隐藏目录均已删除。
- **边界**：只覆盖 `install_zip`；内置示例插件 `install_examples` 仍是直接覆盖，没有上一版。回滚不回滚插件私有存储格式。Windows 上旧面板占用文件时替换仍可能失败，但失败不会破坏当前版本和上一版。P401 时还没有签名、SHA256、更新检查和市场；P403 已补只读更新检查，P404 已补 ZIP 同目录 `.sha256` 校验。

## 16. 插件更新检查（2026-12-09，P403）

- **清单与发布**：`PluginManifest` 新增可选 `registry`，只接受 HTTPS；四个插件仓库在 `plugin.json` 声明 `https://github.com/bomu1121/<repo>/releases/latest/download/registry.json`。`tools/package.mjs` 用实际 ZIP 计算 SHA256，生成 `dist/registry.json`，Release 与 CI artifact 都包含 ZIP、`.sha256` 和 registry。
- **宿主**：新增 `PluginManager::check_updates` + Tauri `plugins_check_updates`。并发检查每个已安装且有 registry 的插件；8 秒超时、响应最多 64 KiB；支持 `{ "plugins": [...] }`、顶层数组和单对象三种形态；校验 id 匹配、`x.y.z`、HTTPS ZIP、64 位 SHA256 和可选 `minAppVersion`。单个插件网络/404/JSON/字段错误只写入该条 `error`，不整体失败。
- **插件页**：顶栏「检查更新」；列表逐项显示「可更新 vA → vB」「已是最新」「vB 需要文溯 x.y.z」「更新源不可用」；详情卡显示更新源、兼容性和错误。P403 时「打开下载包」只打开外部 ZIP，不自动下载或安装；P409 已改为「更新到 vX」的一键更新。
- **验证**：`plugins::tests` **26/26**；`npm run build` 通过（main **883.26kB / gzip 292.31kB**，CSS **488.33kB / gzip 75.02kB**）。真实 dev WebView2 的 404/断网路径显示逐插件「更新源不可用」，无全局错误弹窗；临时 HTTPS registry 返回 0.2.1 时显示「可更新 v0.2.0 → v0.2.1」。截图 `shots/p403/plugin-update-source-error.png`、`shots/p403/plugin-update-available.png`。
- **边界**：P403 只检查，不自动下载、校验安装包或安装；P409 已补一键更新。P409 前 registry 里的 SHA256 只做格式校验，手动安装只比对用户放在 ZIP 同目录的 `.sha256`（P404）。当前四个 GitHub Release 还是旧资产，没有 `registry.json`，所以稳定地址暂时返回 404；需要发布包含该文件的新版本，或给已有 Release 手动补传。

## 17. ZIP SHA256 校验（2026-12-09，P404）

- **实现**：`install_zip` 在解析 ZIP 前检查同目录 `<name>.zip.sha256`。存在时最多读 4 KiB，取第一个 64 位十六进制值，流式计算 ZIP 的 SHA256 并比对，大小写不敏感。校验失败返回「ZIP SHA256 校验失败：期望 …，实际 …。请重新下载；当前插件未改动。」，在覆盖安装和降级确认之前终止。
- **测试**：新增匹配 sidecar 成功安装、篡改 ZIP 拒绝且保留当前版本两个用例；`plugins::tests` **28/28**。 真实 dev WebView2 用临时 `codex.checksum-test`：错误 sidecar 被拒绝且插件列表仍为 8 个；修正 sidecar 后安装成功，再卸载清理。
- **边界**：只校验用户放在 ZIP 旁的 sidecar，不会从 registry 自动下载验证文件，也没有签名；无 sidecar 的旧包仍按原流程安装。

## 18. 插件页信息架构（2026-12-09，P405）

P405 参考 VS Code Marketplace、Obsidian Community、Raycast、Chrome Web Store 和 Figma Community 的共同做法：**列表只负责识别、状态和主入口；详情负责理解、使用和维护**。不是把所有 manifest 字段铺在同一屏。

### 18.1 列表

- 每行保留图标、名称、版本、状态、类型（命令 / 工作区 / 面板）、更新提示；无图标时用名称首字和基于插件 id 的稳定色调，不再按 id 猜图标。
- 默认选中上次选择（`localStorage: wensu.plugins.selected`），否则第一个可见插件；不偏向任何内置插件。
- 筛选为“全部 / 已启用 / 需处理 / 可更新 / 有面板 / 旧示例”，只显示数量大于 0 的项；搜索覆盖名称、作者、描述、功能、权限说明以及命令/面板标题。
- `example.*` 旧示例从“全部”隔离，由顶部提示条和独立筛选承载；未混入正式插件计数，也不会被默认选中。清理需要二次确认。
- 选中项变化、筛选变化、刷新和窗口缩放后，只滚动 `.plugin-rail-list`，把选中行带回可视区，不带动整页。

### 18.2 详情

- 首屏：图标、名称、版本、作者、状态、主操作。GitPane / WeekPane / ResourcePane / 常用页显示“打开 GitPane / WeekPane / 资源监控 / 常用页”并进入正式工作区路由；其他可打开面板显示“打开面板”；没有可打开入口时显示“启用 / 授权并启用 / 停用”。
- 内容顺序：描述 → 能做什么 → 多图截图画廊 → 使用方式（命令/工作区/面板）→ 设置 → 权限 → 折叠的“维护与详细信息”。
- 设置只提供 manifest 已声明的字段；脏状态标“未保存”，可保存或还原。权限用用户语言解释，并区分已授权、启用时授权、缺少授权。
- 更新卡只显示可操作或有异常的状态：可更新、需要更高宿主、更新源不可用；“已是最新”压成一行。可更新时提供「更新到 vX」，直接下载、校验 SHA256 并安装；手动 ZIP 安装仍保留在顶栏。
- 技术信息默认折叠：插件 ID、API 版本、最低宿主、入口文件、更新源、上一版、安装路径、回滚、打开目录、卸载。
- 坏 `plugin.json` 进入独立错误态，只显示错误、目录、重新扫描、打开目录和卸载；不再渲染功能、设置、权限或技术字段，避免把 fallback 值误当作真实配置。

### 18.3 响应式与验收

- >1180px：320px 列表 + 详情；≤1180px：290px；≤960px：单列，列表双列；≤700px：列表和详情均单列。960px 的标题左对齐由 `shell.css` 末尾覆盖，抵消后加载样式把列布局重新居中。
- 真实 dev WebView2 验收：浅/暗色 1764/1100/600/480；旧示例筛选与二次确认/取消；搜索空态；设置保存/还原并刷新回读；缺少权限态；兼容、不兼容、已最新、源不可用四种更新态；临时坏清单错误态；GitPane / ResourcePane / WeekPane / 常用页进入正式工作区并返回；临时未知 workbench 浮层标题栏与关闭。测试插件和临时目录已清理。
- `npm run build` 通过：main **896.39kB / gzip 295.76kB**，CSS **489.38kB / gzip 75.19kB**。

### 18.4 边界

- 没有远程市场、评分、下载量、审核或 README 长文渲染；真实四个 registry 仍因 Release 尚未上传新资产而返回 404，需发布含 `registry.json` 的新版本后才有一键更新。
- 多图截图画廊已支持左右切换和缩略图，但本机只有江山时序提供一张截图；其余插件暂不展示伪造预览。
- 只验 dev WebView2，未重打安装包；未做手机软键盘和触屏拖拽验收。

### 18.5 P406 实现纠偏

- 滚动：插件页以前没有自己的滚动容器，外层 `.shell-main-frame` 是 `overflow: hidden`，超过一屏的权限/维护内容滚轮到不了；已改为 `.plugins-page` 自身 `height:100%; overflow-y:auto`，横向留白用 padding 计算，sticky 左栏在顶部 16px。真实滚轮在 1764/1200/900/700/480 五档均能到页底；列表溢出时先滚列表，到底后链到页面。
- 五个正式 workbench 从插件页进入 `/gitpane`、`/weekpane`、`/groupferry`、`/metrics`、`/common`，不再把全屏工作区塞进浮层；左侧轨道入口只在对应插件已安装且启用时出现。浮层只留给没有专用路由的第三方 workbench，并对所有非 embedded 面板显示标题栏和关闭按钮。
- 命令/面板文案按真实入口改写：主操作在笔记标题下方，其余命令在「更多」菜单；`when: history` 只控制是否出现，不再暗示存在一个不存在的「插件」菜单。
- 选中项跟随可见集合：筛选或启用状态变化后，如果当前插件离开列表，自动切到下一个可见插件；筛选数量归零时回到「全部」；安装 ZIP 后清空搜索/筛选并选中新插件。
- 顶栏「更多」菜单支持点击外部与 Esc 关闭；插件目录读取失败显示独立错误态，避免把加载失败误报成“还没有插件”。

## 19. 一键更新（2026-12-09，P409）

- **入口**：插件页更新卡；声明了 `registry` 且 registry 返回更高兼容版本时显示「更新到 vX」。顶栏「从 ZIP 安装」继续作为离线/首次安装入口。
- **后端**：新增 `PluginManager::install_registry_update` + Tauri `plugins_install_registry_update`。它重新读取 registry（不信任前端缓存的检查结果），校验 id、版本、`minAppVersion`、SHA256 格式和 HTTPS 地址，然后流式下载到 `.update-<uuid>.zip`。下载过程同步计算 SHA256，并用 `Content-Length` 与实际字节双重限制 64 MiB。
- **换入前校验**：读取 ZIP 内 `plugin.json`，要求 id 与已安装插件一致、version 与 registry 声明一致；随后调用现有 `install_zip`，因此降级保护、权限差集、`state.json` 保留和 `.previous-<id>` 回滚全部复用。
- **失败语义**：断网、HTTP 404、超时、超过大小、SHA 不匹配、ZIP 不是有效包、id/version 不匹配或磁盘写入失败，都在替换目录前终止；临时文件删除，当前版本不变，上一版也不被覆盖。同一插件的并发更新由进程内租约拒绝。
- **前端**：下载期间按钮显示「正在下载并校验…」并禁用；成功后刷新列表、清空搜索/筛选、选中该插件，并提示「启用状态、权限和设置已保留，可回滚」；失败走现有行内错误提示。
- **验证**：`plugins::tests` **32/32**（新增正常更新、坏 SHA、404、版本不匹配、非 HTTPS、无更高版本、不兼容和状态保留/回滚）；`npm run build` 通过。真实 dev WebView2 用 Cloudflare 快速隧道挂本地 HTTPS registry：1.0.0 → 1.0.1 只点一次更新完成，`state.json` 的启用/权限/设置保留；坏 SHA 显示明确错误且版本保持 1.0.0；回滚/切回均成功。截图 `shots/p409-update-available.png`、`p409-update-sha-fail.png`、`p409-update-notice.png`。
- **边界**：首次安装仍要 ZIP/内置安装；没有签名、市场、评分和自动发布；registry 的 HTTPS 证书依赖宿主 rustls 根证书；测试用的 `http://127.0.0.1` 放行只在 `cfg(test)` 编译，release 不放行。只验 dev WebView2，未重打安装包。

## 20. 安装体积与卸载清理（2026-12-09，P410）

- **体积展示**：`PluginInfo` 新增 `sizeBytes` / `storageBytes`；`scan()` 递归统计插件安装目录（跳过符号链接，避免跟随到目录外）和 `.storage/<id>.json`。插件详情「维护与详细信息」显示「安装体积」「私有存储」，没有存储时显示「无」。
- **卸载语义**：`PluginManager::uninstall(id, remove_storage)` 默认只删除插件目录、`.previous-<id>` 和 `state.json` 条目，保留私有存储；`remove_storage=true` 时才删除 `.storage/<id>.json`。Tauri 命令同步增加 `removeStorage` 参数，前端默认传 `false`。
- **交互**：详情卸载区在存在私有存储时显示「同时删除私有存储（526 B）」复选框；勾选后确认按钮变为「确认卸载并清空数据」，未勾选保持「确认卸载」。成功提示分别说明「私有存储已删除 / 私有存储保留」。
- **失败语义**：如果插件目录和 state 已处理完，但存储文件删除失败，错误文案明确写「插件已卸载，但私有存储清理失败」，并给出可手动删除的路径，避免把部分成功误报为整个卸载失败。
- **验证**：`plugins::tests` **33/33**（新增默认保留、勾选清理两条路径）；`npm run build` 通过。真实 dev WebView2 用 `test.uninstall-clear` / `test.uninstall-keep` 两个临时插件各写入 526 B 存储：勾选后目录和 `.storage` 文件都消失；不勾选时目录消失、`.storage` 文件保留；详情体积显示 4 KB / 526 B。截图 `shots/p410-uninstall-volumes.png`、`p410-uninstall-confirm.png`。测试插件已清理，正式 5 个插件与常用页的正常存储未动。
- **边界**：体积是 `scan()` 时的磁盘字节数，不包含 Windows 簇对齐/压缩差异，也不统计 `.previous-<id>` 备份；卸载不会自动清理同步或其他设备上的数据。真实安装包未重打。

## 21. 长任务进度与取消（2026-12-09，P411）

- **协议**：iframe 新增 `pane:cancel { id }`；宿主新增 `pane:rpc-progress { id, stage, percent, message }`。`id` 仍由插件生成，宿主拼上插件/面板前缀作为后端 run id（最多 160 字符）。
- **宿主看门狗**：默认 120s，`week.ai` 300s；超时或面板卸载时调用 `cancelPaneRpc`，先给插件回 `rpc-result`，再调用能力声明的 `cancel(runId)`。迟到的结果因为 run 已从 map 删除，不会再覆盖已显示的取消状态。
- **后端**：`WeekPaneService` 维护 `run_id → CancellationToken`；`weekpane_rpc` 的 `requestId` 进入 `generate`。扫描阶段用 `tokio::select!` 取消，drop future 会触发 `kill_on_drop` 结束 git 子进程；模型阶段复用 `clients::chat` 的 token 分支，取消会中止响应体读取。
- **进度阶段**：`scan 5/30`、`prompt 35`、`ai 40`、`validate 85`、`save 94`、`done 100`。真实生成实测能看到 `5% → 40% → 85%`；完整生成仍会产出报告并写入最近生成。
- **WeekPane**：生成条显示当前阶段、百分比进度条和「取消」；取消后提示「已取消生成」，按钮恢复。SDK 的 `call()` 新增 `{ signal, onProgress }` 选项，超时也会主动发 `pane:cancel`。
- **验证**：`weekpane::tests` **6/6**（新增 run 注册/取消/清理）；`plugins::tests` **33/33**；宿主 `npm run build` 与 WeekPane `npm run verify` 通过。真实 dev WebView2：直接命令取消在 1511ms 返回「已取消」；面板内 1.5s 取消成功；完整生成 145s 左右返回 `margin 周报：制作引擎与桌面外壳集中收敛` 并写入历史。截图 `shots/p411-weekpane-progress.png`。
- **边界**：进度是阶段级，不是模型 token 流；`generate` 之外的能力没有后端取消实现，`pane:cancel` 只结束这次等待。旧 SDK 不带 `requestId` 时宿主生成 `legacy-<uuid>`，仍能生成但无法取消。Git 扫描在 `run_git` 的 60s 上限内可被 drop 终止，但命令本身没有流式进度。只有 WeekPane 插件更新了 SDK 副本，其余三个仓库仍是旧 SDK；下一步 M3-01/M3-02 处理版本化与漂移检查。

## 22. SDK 版本化与漂移检查（2026-12-09，P412）

- **版本边界**：`plugin-sdk/wensu-pane.ts` 新增 `export const SDK_VERSION = "1.1.0"`。SDK 版本跟文件本身走，不跟宿主 app 版本；宿主 `apiVersion: 2` 接受 SDK 1.x。`pane:rpc-progress` / `pane:cancel` 是 1.1.0 新增，1.0.x 插件不带这两个消息仍能运行，只是没有进度和取消。
- **单一源文件**：宿主仓库是唯一源。`tools/sync-plugin-sdk.mjs` 默认同步同级目录的 `gitpane`、`resourcepane`、`weekpane`；`--only=` 可只同步一个，`--check` 只校验不改文件。同步时写入插件仓库根目录 `sdk.lock.json`（version + sha256 + source）。
- **插件侧校验**：三个仓库新增 `tools/check-sdk.mjs`，比较 `src/lib/wensu-pane.ts` 的字节哈希和 `SDK_VERSION` 是否匹配 `sdk.lock.json`；`npm run verify` 已包含 `sdk:check`，CI 在构建前就会失败。
- **实测**：`npm run sdk:sync` 后三个仓库均为 SDK 1.1.0 / `7e593b4388ea`；`npm run sdk:check` 全部 ok。给 gitpane 副本追加一行后，宿主报 `SDK bytes differ (expected 7e593b4388ea, got f40ac5709f22)`，仓库内 `check-sdk` 报 `SDK bytes drifted`；恢复后重新全部 ok。SDK 文件单独跑 `tsc --noEmit` 通过，三个插件 `typecheck`/`build` 通过。
- **边界**：CommonPages 是手写 `transport.ts`，没有导入共享 SDK，明确不在同步清单里；等它实际使用 SDK 后再加入，不能用空锁文件冒充接入。锁文件只证明副本一致，不证明插件真的调用了新 API；运行时能力仍由宿主白名单和 `apiVersion` 校验。

## 23. debug 开发入口（2026-12-09，P413）

- **字段**：`panels[]` 新增可选 `devPaneUrl`。debug 构建下面板直接加载该地址，跳过 `local` 内置站点和 URL 模板；release 构建在 `scan()` 时统一清空，仍只加载打包站点。
- **校验**：只接受 `http://127.0.0.1:<port>` / `http://localhost:<port>`，必须显式带端口，最长 300 字符；拒绝 https、其他主机、用户名密码和路径之外的变形。非法值在清单校验阶段直接报错。
- **前端**：`PluginPanelHost` 优先使用 `devPaneUrl`，把它纳入 workbench 缓存 key；插件详情「维护与详细信息」仅在存在该字段时显示「开发入口」。修改清单后需刷新插件页或重开面板。
- **验证**：`plugins::tests` **34/34**；`npm run build` 通过。真实 dev WebView2 给临时安装的 WeekPane 清单加 `http://127.0.0.1:5173` 后，iframe 直接指向 Vite；修改 `weekpane/src/App.tsx` 文案 3 秒内热更新；恢复清单后 iframe 回到内置 `site/index.html`。
- **边界**：只解决“开发期免 ZIP”，不改变首次安装/普通用户的 ZIP 或内置安装路径；不是远程站点能力，正式包不应携带该字段。

## 24. 插件脚手架（2026-12-09，P414）

- **生成器**：新增 `plugin-sdk/create-wensu-plugin`，根脚本 `npm run create:plugin`。它复制 Vite + Preact 模板，生成有效清单、`plugin/main.js`、主题 + fixture 页面、SDK 副本与 `sdk.lock.json`，以及 `verify` / `package` / `install-local` 工具。默认 id 为 `<folder>.workbench`，可用 `--id`、`--name`、`--author`、`--description` 覆盖。
- **宿主修正**：真实预览中发现 `PluginPanelHost` 的 `active?: boolean` 在未显式传入时被 Vue 转成 `false`，导致新面板首屏显示「inactive」。改为 `withDefaults(..., { active: true })`，显式传 `false` 时仍会停止指标会话。
- **验证**：生成器 `npm test` 通过；在 `D:\Develop\_wensu-scaffold-test` 生成 `test.scaffold`，`npm install` 88 个包后 `npm run verify` 通过（site index 0.46 kB，CSS 1.83 kB / gzip 0.76 kB，JS 18.37 kB / gzip 7.84 kB）。真实 dev WebView2 启用插件后 iframe 指向 `http://127.0.0.1:3944/`，显示 `active · theme neutral`；修改 `src/App.tsx` 文案 3 秒内 HMR 生效，恢复后回到原文案。宿主 `npm run build` 通过（main 896.42 kB / gzip 295.70 kB，CSS 489.38 kB / gzip 75.19 kB）。
- **边界**：生成器仍是仓库内本地工具，未发布 npm；模板固定 3944 端口；P414 时没有能力 mock 和 Release 工作流（P415 已把 mock 与 fixtures 加进生成器）；生成后仍需 `npm install` 和一次 `install:local`。测试插件、测试目录和 Vite 进程已清理。

## 25. 离线能力 fixtures（2026-12-09，P415）

- **SDK**：新增 `plugin-sdk/wensu-pane-mock.ts` 与三组 `fixtures/`（gitpane / weekpane / resourcepane）。`createMockPaneClient()` 实现与真实 `PaneClient` 相同的 `ready / call / onTheme / onActive / markPainted / markHydrated / close`；`createDevPaneClient()` 在 iframe 内用真实宿主，在独立页面用 mock。
- **覆盖**：git 的仓库、状态、提交、分支、diff、提交文件与写操作；week 的最近仓库、扫描、报告列表/详情/草稿/删除、笔记文件夹列表与归档保存；`week.ai.generate` 的阶段进度与 `AbortSignal` 取消；resource 的快照、指标汇总/最近记录、面板指标、插件列表与 clear/baseline/benchmark。
- **脚手架**：生成器会把 mock 与 fixtures 复制到 `src/lib/`；模板 README 给出 `createDevPaneClient()` 的切换方式。
- **验证**：`npx tsc --noEmit ... plugin-sdk/wensu-pane-mock.ts` 通过；`node plugin-sdk/test/mock-smoke.mjs` 覆盖三组 fixture、进度、取消和未知方法拒绝；重新生成 `test.mock` 后 `npm run verify` 通过。把模板临时切到 mock 后 Vite 构建从 18.37 kB 增至 33.40 kB（gzip 13.06 kB），产物包含 `fixture-broken`，确认 fixtures 真正进入包。
- **边界**：fixtures 是稳定假数据，不代表真实仓库规模、模型质量或协议兼容性；mock 不进入 `sdk.lock.json`，正式插件仍应走真实宿主。

## 26. SDK 存储与浏览器 helper（2026-12-09，P416）

- **SDK**：`wensu-pane.ts` 升到 **1.2.0**（哈希 `4e20c9984765`）。新增 `pane.storage.get(key)` / `pane.storage.set(key, value)` 与 `pane.browser.open(url)`；前两者走 `host:storage-get` / `host:storage-set`，后者走 `host:browser-open`，宿主分别回复 `host:storage-result` / `host:browser-result`。
- **权限与落点**：存储需要 `storage:readwrite`，按插件 id 写入 `.storage/<id>.json`；key 为 1–128 字节，value 必须是字符串。浏览器需要 `browser:open`，由宿主页边浏览器打开；非嵌入面板打开后会关闭当前面板。
- **mock**：`wensu-pane-mock.ts` 同步提供 storage/browser；独立页面用 `localStorage` 和 `window.open`，iframe 内仍走真实宿主。
- **验证**：`npm run sdk:check` 三仓库均为 1.2.0 / `4e20c9984765`；`mock-smoke` 覆盖 `missing → set → get` 与 `browser.open`；gitpane（需 `YEBIAN_ROOT=D:\Develop\margin`）、resourcepane、weekpane 的 `npm run verify` 均通过。
- **边界**：没有跨插件共享存储、配额提示或二进制值；存储失败只返回错误，不会自动回滚界面状态；SDK 仍是 1.x，宿主 `apiVersion: 2` 兼容。

## 27. 最小示例插件 example.workbench（2026-12-09，P417）

- **位置**：`plugin-sdk/examples/example.workbench`，清单 id `example.workbench`，v0.1.0，`context: "workbench"`，只声明 `storage:readwrite`。
- **内容**：Preact + Vite，演示 `pane.ready()` / `applyThemeTokens()` / `onActive()` / `storage.get/set()`；`createDevPaneClient()` 在 iframe 内用真实宿主、独立页面用 fixtures。默认 3 条示例，key 为 `reading.items.v1`。
- **跑通**：`npm install` → `npm run verify` → `npm run install:local` → 插件页授权并启用 → 打开面板。`README.md` 给出 30 分钟路径和临时 `devPaneUrl`（3945）用法。
- **验证**：真实 dev WebView2 在开发入口与打包站点两条路径都跑通添加、落盘、关闭重开恢复；生产产物 JS 36.40 kB / gzip 14.19 kB，CSS 2.57 kB / gzip 0.92 kB。验收后卸载插件、删除私有存储并停止 Vite，插件列表回到 5 个。
- **边界**：只演示私有存储，不包含命令、Git、AI 或网络；正式发布前必须删除 `devPaneUrl`，补 `repository` / `registry` 后才能作为可分发包。

## 28. 面板首屏去假骨架（2026-12-09，P418）

- **问题**：`PluginPanelHost` 对所有 `context: "workbench"` 面板统一覆盖 `PluginPaneBoot` 通用假卡片，并等插件 `pane:painted` 后再延迟 120ms 才显示 iframe，2.5s 超时兜底。热打开实测骨架约 **404ms**；插件本身并不慢，是宿主主动隐藏了真实 iframe。
- **修正**：删除 `PluginPaneBoot.vue`、workbench boot 导入/浮层与 paint/reveal/generation timer。iframe 直接显示，插件自己的首屏负责第一帧；后续协议拆分后 `pane:painted` 只负责撤除宿主 Boot，`pane:hydrated` 才标记指标会话加载完成。宿主与 iframe 保留中性背景，深色模式不白闪。
- **保留项**：`GitPaneBoot` / `CommonPagesBoot` / `ResourcePaneBoot` / `WeekPaneBoot` 仍用于对应路由页在插件列表元数据未就绪时的首屏，不属于本次移除的面板浮层。
- **验证**：`npm run build` 通过（main 909.52kB / gzip 298.42kB，CSS 492.33kB / gzip 75.68kB）。真实 dev WebView2 1764×1100：四个面板 `.pane-boot` 均为 0，iframe 进入 DOM 约 1–7ms；CommonPages 约 80ms 显示真实布局；深色模式 0ms 中性深底、80ms 真实布局，无白闪。
- **边界**：仍有 iframe 启动和插件自身首屏的极短过渡，但不是通用假内容；插件首屏若拉数据，应由插件自己显示加载态，而不是宿主用假卡片盖住。

## 29. 统一索引与市场安装（2026-12-09，P419）

- **索引**：新增 catalog v1：`schemaVersion` / `generatedAt` / `plugins[]`，每个条目含展示元数据和 `latest`（version、minAppVersion、zip、sha256、size、permissions、capabilities、changelog、screenshots、signature）。`id` 重复整份索引拒绝，`schemaVersion` 只接受 1。
- **拉取**：Rust `plugins_catalog` 拉取默认 HTTPS 索引，8s 超时、512 KiB 上限、UTF-8 与字段校验；`GET` 重定向只允许 HTTPS。debug 构建可用 `WENSU_CATALOG_URL=http://127.0.0.1:3950/catalog.json` 覆盖，release 忽略该环境变量。
- **安装**：Rust `plugins_install_catalog` 先按 id 取条目，检查 `minAppVersion` 和“是否已有更高版本”，再流式下载 ZIP、校验 SHA256 与实际 size、读取 ZIP 内 `plugin.json` 的 id/version，最后复用 `install_zip`。任何一步失败都不替换当前版本，临时 `.catalog-*.zip` 会清理。
- **前端**：插件页新增「已安装 / 市场」切换。市场列表复用现有 `.plugin-rail` / `.plugin-row`，详情展示版本、作者、许可证、来源域名、包大小、SHA256 短值、权限、能力、更新说明和安装状态；主按钮只有安装 / 更新 / 已安装 / 需更高文溯。
- **工具**：新增 `tools/build-catalog.mjs`，扫描 `--repos` 下含 `dist/registry.json` 的仓库，读取 `plugin/plugin.json` 与可选 `catalog.meta.json`，按 id 排序输出 `catalog.json`；缺 registry 的仓库跳过并打印原因，不重新打包或签名。
- **验证**：`cargo test --lib --no-default-features plugins::tests` **39/39**；`npm run build` 通过。四个插件仓库 `npm run package` 产出真实 registry/ZIP 后，聚合脚本得到 4 条索引（commonpages 0.2.0 / gitpane 0.2.0 / resourcepane 0.2.0 / weekpane 0.2.1）。真实 dev WebView2 用本地 `catalog.json` 从零安装临时插件，插件数 5 → 6；把索引改为 0.2.0 后市场显示「可更新」，更新后 0.1.0 → 0.2.0 并保留启用状态；`.previous-test.market-smoke` 生成；卸载后目录、上一版和 state 条目清理，插件数回到 5。
- **边界（P419 当时）**：M4-02 尚未开始，索引和 release 签名都没有强制校验，市场详情显示「未签名（开发期）」；该缺口已由 P420 补上。`catalog.json` 本身不缓存，每次进入市场重新拉取。远程截图仍不展示，市场没有评分、下载量或自动更新。正式索引仓库与四个插件的线上签名发布已由 P423 补齐。

## 30. Ed25519 签名与安装来源（2026-12-09，P420）

- **载荷**：release 签名覆盖固定域分隔字节串 `"wensu-plugin-v1\0" + id + "\0" + version + "\0" + sha256 + "\0" + minAppVersion`；`sha256` 为小写十六进制，`minAppVersion` 为空也保留末尾分隔符。索引签名覆盖 `catalog.json` 原始字节，不能用格式化后的 JSON 重签。
- **密钥环**：`src-tauri/src/plugin_signing.rs` 内置公钥 `wensu-plugins-2026`，支持 `keyId` 和撤销；未知 key、撤销 key、非 Base64、非 64 字节和 Ed25519 验证失败都拒绝。私钥只在仓库外本机密钥目录或 CI Secret，不提交。
- **索引**：`catalog.json` 旁放 `catalog.json.sig`（`{ keyId, value }`）。release 构建缺索引签名直接拒绝；debug 构建允许缺失，但 `verified=false`，UI 显示「未签名（开发期）」。宿主只把验签结果写入 `verified` / `signatureVerified` / `signatureError`，不接受索引自称已验证。
- **市场安装**：顺序为索引签名 → 条目字段 → 下载 → SHA256/实际大小 → release 签名 → ZIP 内 id/version → `install_zip`。release 签名缺失或与 id/version/sha256/minAppVersion 不匹配时，市场安装直接拒绝并保留当前版本。
- **安装来源**：`PluginInfo` 与 `state.json` 记录 `installSource` / `signatureKeyId` / `signatureVerified`。市场安装写 `catalog` + 已验证 key；手动 ZIP 写 `manual-zip` + 未签名；旧 registry 更新写 `registry` + 未验签；内置安装写 `builtin`；回滚写 `rollback` + 未验证。旧状态为空，UI 显示「未记录」，不冒充已验证。
- **前端**：市场详情显示索引签名和发布签名；已安装详情「维护与详细信息」显示安装来源与安装签名，手动 ZIP 明确标为「未签名（手动安装）」。
- **验证**：`cargo test --lib --no-default-features plugins::tests` **42/42**、`plugin_signing::tests` **6/6**；`npm run build` 通过（main **921.58kB / gzip 301.08kB**，CSS **492.33kB / gzip 75.68kB**）。本地签名索引 + 临时插件完成安装 0.1.0、更新 0.2.0、卸载回 5 个插件；CLI 改 1 字节、改版本号、换错公钥均失败。
- **边界**：市场收口已由 P421 验收，真实托管已由 P423 补齐；release 资产不发布 `.sig.json`，市场只依赖 catalog 内联签名；旧 registry 一键更新仍只验 SHA256；手动 ZIP 仍允许未签名安装，只做标记；索引不缓存；无评分、下载量、评论、远程截图。

## 31. 市场收口验收（2026-12-09，P421）

- **状态**：真实 dev WebView2 + 本地签名 catalog 验证市场首屏、搜索、空索引、服务离线、HTTP 404、`schemaVersion 2` 坏索引、`minAppVersion` 不兼容，以及安装/更新/已安装主状态；错误在页面内显示，可直接重试，不弹全局框。
- **响应式/主题**：1440/1100/960/700/480 × 浅色/深色共 10 组，`documentElement.scrollWidth` 与 `body.scrollWidth` 都等于 `innerWidth`，无横向溢出；桌面双栏、≤960 上下堆叠、≤700 单列操作区均正常。
- **状态保持**：市场搜索词在「已安装 / 市场」切换后保留；清空后列表恢复。分类筛选只有单个测试条目，未覆盖多分类排序。
- **截图**：`shots/m4-market-{light,dark}-<width>.png`、`shots/m4-market-state-{offline,not-found,bad-index,empty,incompatible}.png`，仅本地验收，不提交。
- **边界**：评分、下载量、评论、审核、远程截图未做；真实索引与四插件线上签名已由 P423 发布；索引不缓存。

## 32. 面板崩溃恢复（2026-12-09，P422）

- **加载恢复**：`PluginPanelHost` 在 iframe `error` 或 25s 加载超时时调用同一恢复函数，自动重载一次；第二次失败显示「页面加载失败/超时」和「重新加载」按钮。
- **白屏检测**：iframe `load` 后启动 12s 看门狗；期间收到 `pane:ready`、`pane:painted` 或任一 `pane:rpc` 都算存活。没有握手就自动重载一次；第二次仍没有握手只显示非阻塞提示，不覆盖可能仍在渲染的旧插件页面。
- **手工入口**：恢复提示里的「重新加载」和错误态的「重新加载」都走 `reload()`；用户手动重载会重置自动恢复次数。
- **验证**：`npm run build` 通过（main **921.58kB / gzip 301.08kB**，CSS **492.33kB / gzip 75.68kB**）。真实 dev WebView2：GitPane / 常用页 / WeekPane 14s 内均无恢复提示；临时把 GitPane 入口换成不发握手的空白页后，第一次显示「正在自动重新加载…」，第二次显示「没有报告首帧」和按钮，还原后点击恢复；iframe 数始终为 1。
- **边界**：iframe 是跨域的，宿主不能读子页面 DOM；“白屏”只能按加载后是否收到握手判断，不能发现已握手后的静默卡死。没有插件侧心跳、未捕获异常上报或独立进程崩溃恢复；加载错误/超时路径已接入恢复函数，但没有单独构造坏站点验收。

## 33. 真实索引托管与四插件发布签名（2026-12-09，P423）

- **公开索引**：`https://github.com/bomu1121/wensu-plugins` 的 `main` 包含 `catalog.json`、`catalog.json.sig` 和 README；索引签名 keyId 为 `wensu-plugins-2026`。
- **默认地址**：宿主读取 `https://cdn.jsdelivr.net/gh/bomu1121/wensu-plugins@main/catalog.json`。GitHub raw 是规范源，jsDelivr 只做镜像；镜像被篡改时索引签名验证会失败。jsDelivr 分支缓存默认约 12 小时，更新后需 purge catalog 和 sig。
- **发布签名**：四个插件按线上 release ZIP 的真实字节生成签名，catalog 内联 `signature`。GitPane / ResourcePane 保留已有 `v0.2.0` release；commonpages `v0.2.0` 与 weekpane `v0.2.1` 补齐 tag/release。release 资产不需要 `.sig.json`。
- **网络**：宿主 `reqwest` 启用 `system-proxy`，索引下载和插件包下载可以使用 Windows 系统代理。
- **验证**：jsDelivr catalog 与本地字节一致，`catalog.json.sig` 可取回并验签；四个线上 ZIP 发布签名 4/4 通过；`plugins::tests` **42/42**、`plugin_signing::tests` **6/6**。真实 dev WebView2 默认地址显示 4 个插件，索引签名「已验证」，四个插件发布签名均为 `wensu-plugins-2026（已验证）`；刷新市场无 4xx/5xx 和 JS 异常。
- **边界**：发布仍依赖本机私钥手工签署，未接 CI 自动签名；没有在现有已安装用户上执行覆盖安装/卸载，避免破坏本机插件状态；评分、下载量、评论、审核、远程截图和索引缓存仍未实现。

## 34. 能力调用审计（2026-12-09，P424）

- **存储**：`PluginManager` 内新增 `Mutex<VecDeque<PluginAuditEvent>>`，容量固定 200 条；写入超过容量时丢最旧一条，读取默认取最近 50 条并按最新在前返回。审计只在进程内存，不写 `state.json`、不落盘，宿主重启即清空。
- **字段**：`timestamp`、`pluginId`、`capability`、`method`、`durationMs`、`ok`、`error`。插件 id 走现有 `validate_id`，能力/方法名限制 1–64 字符，耗时上限 3,600,000 ms，错误文本截断到 500 字符。
- **命令**：`plugin_audit_record`、`plugin_audit_recent`（可按插件 id 过滤，`limit` 默认 50、上限 200）、`plugin_audit_clear`（按插件或全部清空）。
- **前端**：`PluginPanelHost` 在 `runPaneCapability` 的成功、失败、插件未启用、权限不足、未知方法、重复调用 id、取消/超时，以及消息入口的未声明能力分支都写一条审计；`recordPaneAudit` 的写入本身用 `catch` 吞掉错误，审计失败不影响插件调用。旧 GitPane / WeekPane legacy 直连分支、Worker 命令和 storage/browser helper 不经过这里，暂不审计。
- **插件页**：已安装插件详情的「维护与详细信息」新增「能力调用审计」，显示成功/失败、能力、方法、耗时、时间和错误，支持刷新与按当前插件清空；切换插件会重新查询，列表最多 50 条。
- **验证**：`cargo test --lib --no-default-features plugins::tests` **43/43**（新增环形缓冲上限、最新在前、按插件过滤和清空用例）；`npx vue-tsc -b`、`npm run build` 通过（main **923.93kB / gzip 301.83kB**，CSS **492.33kB / gzip 75.68kB**）。真实 dev WebView2 打开 GitPane 触发 `git.read` 的 `status`/`summary`，插件页出现真实审计记录；清空后立即为空，再次打开 GitPane 后重新记录；1440/960/700/480 无横向溢出，短时监听只有 `favicon.ico` 404。
- **边界**：这是调试辅助，不是安全审计或防篡改日志；没有持久化、导出、筛选、保留策略、插件侧自报事件或独立进程归因。覆盖范围只到统一能力注册表的 `workbench` RPC，legacy 分支和 Worker 命令尚未接入。

## 35. 权限细化：笔记分档、联网白名单与一次性授权（2026-12-09，P425）

- **笔记权限分档**：`notes:read:current` 只允许命令插件读取当前打开的笔记；`notes:read:all` 允许任意笔记，但每次读取当前笔记以外的内容都会由宿主弹出“仅允许这一次”确认。旧 `notes:read` 保留为 `notes:read:all` 的兼容别名，插件页明确标成旧权限。另有窄写入权限 `notes:write:week`，只服务 `week.archive` 的归档保存，不开放通用编辑。
- **一次性授权**：确认框由 `src/stores/pluginConsent.ts` + `src/components/PluginConsent.vue` 提供，挂在应用根节点；只对当次 `margin.notes.read` 生效，不写入 `state.json`，拒绝后宿主不返回正文。多个并发请求按队列逐个询问。
- **联网白名单**：清单新增 `network:<host>`（域名、`*.example.com` 或 `*`），Rust 校验拒绝 IP、`localhost`、`.local` / `.internal`、scheme、端口和路径；`permissions` 最多 16 项。`plugin_site` 按插件 `plugin.json` 给站点响应加 CSP：无联网权限时 `connect-src 'self'`，有权限时只放行对应 `https/wss` 连接、图片和媒体；`script-src 'self'` 不让远程脚本进入面板，并禁止嵌套 frame、`object`、表单提交和 `<base>` 改写。
- **内置插件**：`jiangshan.atlas` 升到 **1.0.15**，权限从 `notes:read` 收窄为 `notes:read:current`；已安装旧版不会被静默改权限，手动“安装内置插件”升级后会按权限变更流程要求重新授权。
- **验证**：`cargo test --lib --no-default-features plugin` **53/53**（含域名校验、CSP 允许/默认拒绝、内置插件升级）；`npx vue-tsc -b`、`npm run build` 通过（main **926.18kB / gzip 302.77kB**，CSS **492.33kB / gzip 75.68kB**）。真实 dev WebView2：`notes:read:all` 读当前笔记不弹框，读其他笔记弹“允许读取另一篇笔记？”，拒绝返回错误、允许返回正文；`notes:read:current` 读其他笔记直接报“插件只有读取当前笔记的权限”，不弹框。四个正式面板在 CSP 下正常渲染；GitPane 面板 `fetch('https://example.com')` 被拦截，`test.network` 声明 `network:example.com` 后同域名放行、`api.github.com` 被 CSP 拦截并产生明确违规日志。临时测试插件和脚本已删除。
- **边界**：一次性授权只覆盖命令插件跨笔记读取；面板能力、命令写操作和 `browser:open` 仍按安装时授权执行。CSP 不限制整页跳转（浏览器没有可用的 `navigate-to`），恶意面板仍可能把数据拼进 URL 导航；命令 Worker 本来就完全禁网，`network:` 只作用于面板站点。没有按域名的运行时“允许一次”提示，未声明的域名直接拒绝。

后续排期（M4-07、CI 自动签名等）见 [`PLUGIN_ROADMAP.md`](PLUGIN_ROADMAP.md)。

## 36. 打包台：能力窄边界（2026-12-09，P434）

`packrunner.workbench` 只服务本机两个固定项目。和其他业务插件不同，它刻意不提供“选择任意目录”“执行任意命令”或“自定义环境变量”的入口：

- 项目路径和 npm 脚本写死在宿主 `src-tauri/src/packrunner.rs`；插件只能按 `projectId` / `presetId` 选择，未知值直接报错。
- Node 版本也写死在项目配置里：管理端 16.20.2、算力端 22.12.0。宿主只把 `D:\Develop\nvm\v<version>` 临时放到构建子进程的 `PATH` 前面，不执行 `nvm use`，所以面板跑完不会改变用户当前全局 Node。
- `pack.read` 只允许 `projects` / `branches`；`pack.run` 只允许 `switchBranch` / `build` / `cancel` / `openOutput`。`build` 的脚本名还会再次经过字符白名单校验，不会把插件参数拼成任意 shell。
- 切分支前由宿主检查 `git status --porcelain`，有未提交改动就拒绝；不做自动 stash，也不覆盖工作区。
- 构建前清理默认开启：管理端 `test-193` 运行项目已有的 `build:test-193:clean`，其他预设只删除本次目标环境、保留 `.cache`；算力端普通预设删除 `dist`、`dist-embed`、`dist-workOrder`，193 预设额外删除 `dist-portal-auth-sdk`。
- 构建后的“只保留本次环境”、`production-193` → `production` 改名、旧目录备份和 ZIP 外层布局全部由宿主实现；插件拿到的是构建日志、进度和结果，不是文件系统权限。
- 产物写入固定项目根目录 `dist.zip`，备份与日志写入 `%APPDATA%\com.yebian.notes\packrunner\`。这是私人工具，不承诺跨机器路径、跨项目复用或市场分发。

SSH 发布（0.2.0，P439）继续沿用同一套窄边界：

- `deploy.read` 只允许 `targets` / `history`；`deploy.run` 只允许 `saveTarget` / `duplicateTarget` / `deleteTarget` / `probe` / `deploy` / `cancel`；`rollback` 已停用并返回明确错误。
- 发布产物同样固定为两个项目根目录的 `dist.zip`，面板只传 `projectId` / `targetId`；不接受任意本地路径、任意 ZIP 或任意 shell。
- 远端目录必须是绝对路径，发布后脚本只能是目录内的相对 `.sh`；主机指纹必须先 `probe` 并由用户保存，部署时指纹不匹配直接拒绝。
- 本地解析固定 ZIP，经 SFTP 逐文件写入已经存在的目标目录并回读校验 SHA256；先写静态资源，最后写 `index.html` / SDK `version.json`。不在服务器创建备份、临时目录或额外站点目录，因此不支持回滚。
- 算力端常规 `test` / `prod` 构建只发布主包；只有 193 预设构建要求 `dist-portal-auth-sdk.zip` 与主包来自同一次构建并一起发布。
- ZIP 可以有多个环境目录；自动模式发现多个最浅 `index.html` 时会拒绝并列出候选，用户在「ZIP 内目录」填 `dist/production` 之类的前缀后只发布该子树。
- 密码和私钥口令只在一次 RPC 中进入宿主，用 Windows DPAPI 加密保存，面板不回读明文。部署由宿主串行执行。
- **未对真实部署目标执行 live 发布**；当前只验证了本地模拟远端的部署测试、编译和对 `github.com:22` 的真实 SSH 握手冒烟。


## 37. 插件工作台入口按安装状态显示（2026-12-09，P456）

- **问题**：左侧轨道的 GitPane / WeekPane / 群渡按钮是硬编码的，没有读取插件安装状态。群渡未安装时仍显示入口，点击进入空的 `/groupferry`；插件页另有一份相同的 id→路由映射，容易继续漂移。
- **实现**：新增 `src/lib/pluginWorkbench.ts` 作为唯一映射，覆盖 GitPane、WeekPane、群渡、资源、常用、打包六个工作台；左侧轨道只渲染对应插件存在、启用且无清单错误的工作台入口；路由守卫对这些路径先 `loadPlugins()`，插件不可用时重定向到 `/plugins`。
- **验证**：`npm run test:plugins` 通过（市场 12 例 + 工作台映射 10 例）；`npm run build` 通过（main **948.19kB / gzip 307.30kB**）；真实 dev：群渡未安装时轨道无「群渡」，直接访问 `/groupferry` 回到 `/plugins`；未安装的 `/pack` 同样拦截；GitPane / WeekPane / `/metrics` / `/common` 正常进入。
- **本机安装**：`groupferry@0.3.0` 已通过 `npm run install:local` 安装并启用，真实工作区 iframe 加载成功，轨道入口恢复。插件目录现有 6 个插件，全部启用。
- **边界**：只验证 dev WebView2，未重打安装包；未做触屏或窄屏轨道验收。

## 38. 发布通道落地与增量索引（2026-12-09，P457）

- **问题**：本地 `dist/` 里的旧插件是重新打包的副本，ZIP 字节与线上 Release 不一致；用 `build-catalog.mjs` 整表重建会把 gitpane / weekpane / resourcepane 的 `sha256` 改成本地副本，已发布签名随即失效。
- **工具**：新增 `tools/advance-catalog.mjs`（`npm run catalog:advance`），只替换「本地 registry 版本严格高于线上」的插件块；其余条目逐字节保留，并要求 `dist/<zip>.sig.json` 存在、`publishedAt` 有真实来源，缺一项就拒绝写入。
- **发布**：commonpages 0.4.0（`222f5acd…`）与 groupferry 0.3.0（`52671a1f…`）已建 Release，资产为 ZIP + `.sha256` + `registry.json`；两个 release 用 `wensu-plugins-2027` 签，`catalog.json` 只改这两块后重签，`generatedAt=2026-12-09T15:21:09.461Z`。
- **换行保护**：`wensu-plugins` 新增 `.gitattributes`，把 `catalog.json` / `catalog.json.sig` 标为 `-text`，避免 `core.autocrlf` 在检出时改写字节导致索引验签失败。
- **验证**：release 签名 2/2、索引签名 1/1 通过；raw 与 jsDelivr 的 `catalog.json` / `.sig` 与本地字节一致；`catalog:check` 显示 5 个插件版本一致（weekpane 只是本地 `dist/registry.json` 旧产物为 0.2.0）。真实 dev：市场显示「可更新 v0.4.0」、更新时间 2026-12-09、发布签名 `wensu-plugins-2027（已验证）`；点击更新后 0.2.0 → 0.4.0 安装成功，`favicon:read` 触发一次授权，固定页数据保留。
- **边界**：`advance-catalog` 假设本地 `dist/registry.json` 与 Release 资产一致，需要发布后复核下载哈希（本轮已复核）；CI 自动签名仍未接。

## 39. 旧 Release 回填更新源（2026-12-09，P458）

- **问题**：GitPane / ResourcePane 的 `v0.2.0` Release 原先没有 `registry.json`，稳定地址 `releases/latest/download/registry.json` 返回 404，插件页因此把两个已是最新的插件显示为「更新源不可用」。
- **修复**：通过 GitHub API 给这两个已发布 Release 补传 `registry.json`，内容使用线上 catalog 中对应的版本、ZIP 地址和 SHA256；不新建版本，也不改签名索引。
- **验证**：`curl`、PowerShell 与宿主同款 `reqwest 0.12`（系统代理、`no_proxy`、显式 `127.0.0.1:7897` 三种路径）均返回 200 且正文正确；真实 dev 调用 `plugins_check_updates` 返回 5 条、无 `error`；插件页点击「检查更新」显示「检查完成：5 个插件已是最新。」，GitPane 与 ResourcePane 详情均为「更新源 github.com · 已是最新 v0.2.0」。
- **边界**：GitHub Release 资产刚上传时可能有传播延迟；本次只补资产并验 dev WebView2，未重打安装包，也未改宿主代码。

## 40. 插件 iframe 滚动条对齐宿主（2026-12-10，P460）

- **问题**：插件工作台各自维护滚动条样式，和宿主 `docs/PANEL_INTERACTION.md` §3 的 12% 墨色、透明轨道、10px 常显细条不一致。WeekPane 没有全局规则；CommonPages 用 13% 且缺透明轨道；GroupFerry 的 `base.css` 用 24%/40% 和 8px 圆角覆盖了 `shell.css`；ResourcePane 源码正确，但本机插件目录还是旧构建。
- **修复**：WeekPane 补 `scrollbar-width: thin`、12% thumb、透明 track、10px WebKit 回退、3px 透明边、999px 圆角和 26% hover；CommonPages 统一为 12%/26% 并补 `background-clip: content-box`；GroupFerry 删除重复的 `base.css` 覆盖，保留 `shell.css`；ResourcePane 重新执行 `npm run install:local`。GitPane 源码原本已符合规范。
- **审计工具**：新增 `tools/audit-plugin-scrollbars.mjs`，通过 CDP 遍历所有 `*.pane` / `*.workbench` iframe，输出根滚动条、实际可滚动容器、`scrollbar-width`、`scrollbar-color` 与 `offsetWidth - clientWidth` gutter；支持 `--json`。
- **验证**：浅色五个插件根样式均为 `thin` + `rgba(13,13,13,.12)`；深色均为 `thin` + `rgba(255,255,255,.12)`；WeekPane `.evidence-list` 与 ResourcePane `.rp-page` gutter 均为 10px。WeekPane / CommonPages / GroupFerry / ResourcePane `npm run verify` 通过；GitPane 需 `YEBIAN_ROOT=D:\Develop\margin` 后通过（其截图脚本默认仍指向 `D:\Develop\yebian`）。
- **本机安装**：WeekPane、CommonPages、GroupFerry、ResourcePane 已执行 `npm run install:local`，真实 dev iframe 审计生效。
- **边界**：没有 bump 插件版本，也没有重打 Release / 刷新市场索引；市场用户要等下一版发布才会拿到修复。审计只覆盖当前可见滚动容器，隐藏容器依赖同一套全局 CSS 规则；横向 tab 条仍按规范显式隐藏。

## 41. GitPane diff 双层滚动槽修复（2026-12-11，P495）

- **问题**：GitPane 的 diff 面板右侧滚动条和面板右缘之间多出约 13px：外层 `.gp-detail-body.is-diff-body` 在 `overflow:hidden` 下仍保留 `scrollbar-gutter: stable`，永久空出 10px；内层 `.gp-diff-code` 也保留自己的 10px 槽位；thumb 再有 3px 透明边。
- **修复**：在 `D:\Develop\gitpane\src\styles.css` 给 `.gp-detail-body.is-diff-body` 补 `scrollbar-gutter: auto`，只让真正滚动的 `.gp-diff-code` 预留槽位。
- **验证**：CDP 实测 iframe `innerWidth=1607`，修复前 outer `946/936`、inner `946/936`、右缘 `1597`；修复后 outer `946/946`、inner `946/936`、右缘 `1607`。截图 `shots/gitpane-scrollbar-fix.png` 中 thumb 可见像素距右缘 3px。`npm run verify` 通过（typecheck、SDK 1.2.0、styles-check、build、全量主题/稳定性截图），已 `install:local`。
- **边界**：只验浅色 dev WebView2 1660×1232；未验暗色、窄屏和 125% 缩放；未 bump 插件版本、未重打 Release、未提交。

## 42. GitPane 历史详情紧凑列表（2026-12-11，P496）

- **问题**：打开提交详情后，左侧历史列表的提交标题被分支徽章挤到 0px，行内只剩 refs 和省略号。
- **根因**：`.gp-commit-main` 中标题可无限收缩，refs 是 `flex: none`；380px 列表里提交图占 114px，refs 总宽超过剩余空间，标题按 flex 规则被压到 0。
- **修复**：`HistoryView` 新增 `compact` 属性，详情打开时启用 `is-compact`：隐藏列头、作者列和 refs 徽章，只保留提交图 + 标题 + 相对时间；标题补 `min-width: 6ch`；搜索框改为占满剩余宽度。
- **验证**：CDP 实测列表 380px，标题 `0 → 180px`，行 `58px 96px 76px → 180px 54px`；宽屏未开详情时标题 314px、refs 紧跟标题，布局不变。`npm run verify` 通过（typecheck、SDK 1.2.0、styles-check、build、全量主题/稳定性截图），已 `install:local`；截图 `shots/gitpane-history-compact-v2.png`、`shots/gitpane-history-wide.png`。
- **边界**：只验浅色 dev WebView2 1660×1232、380px 默认列表宽；300px 最小宽度下标题仍有 100px、无横向溢出，760px 宽度、暗色和 125% 缩放未验；未 bump 插件版本、未重打 Release、未提交。

## 43. GitPane 最小化恢复抖动修复（2026-12-11，P497）

- **问题**：从最小化还原 GitPane 时，面板内容会短暂切换分栏宽度再弹回，表现为整块内容抖动。
- **根因**：Windows 还原动画会短暂把 WebView 视口压到 1071px 甚至 `35×14`；`matchMedia` 在 1071px 帧里把 `wideSplit` 改成 `false`，React 随即把主列从 380 扩到 640、详情从 946 缩到 693，等视口回到 1607px 再切回 `is-split`。
- **修复**：`src/App.tsx` 给分栏媒体查询加 200ms 防抖，并忽略小于 `320×240` 的瞬时视口；中间帧只影响几何，不再提交分栏状态。
- **验证**：Win32 `ShowWindow(..., 6/9)` 最小化/恢复一次，GitPane 几何变化从 9 次降到 3 次：1607px `is-split` 主列 380 / 详情 946 → 瞬时 1071px 仍 `is-split` 主列 380 / 详情 616 → 1607px 主列 380 / 详情 946；无类名 churn，历史列表保持 `is-compact`、`scrollTop=0`。`npm run verify` 通过（typecheck、SDK 1.2.0、styles-check、build、全量主题/稳定性截图），已 `install:local`。
- **边界**：只验 Windows dev WebView2；暗色和 125% 缩放未验；200ms 防抖会让拖拽缩放的分栏切换略延迟；未 bump 插件版本、未重打 Release、未提交。

## 44. GitPane 加载态与恢复布局收口（2026-12-11，P499）

- **问题**：插件每次刷新、切回或从最小化恢复时，都会重播多行骨架；用户明确反馈讨厌“好几行灰条”。另外 P497 只稳住了分栏状态，恢复动画的 1071px 中间帧仍会让详情宽度从 946 缩到 616 再弹回。
- **根因**：宿主五个 Boot 组件和 GitPane 内部的 `StartupSkeleton`、`RepoStatusSkeleton`、`HistoryView`、`DiffPane` 都把“有旧内容/只是刷新”当成“首次整页加载”；Windows 恢复动画经过瞬时小视口，CSS 媒体查询和 `matchMedia` 在这些帧里重新排版。
- **实现**：新增 `src/lib/paneBoot.ts` 的 `useBootReveal(250)`，五个 Boot 组件统一改为品牌头 + 2px 不确定进度线 + 一行低对比状态文字，加载在 250ms 内完成时完全不显现；删除旧行骨架 CSS。GitPane 新增 `QuietLoad`，同样延迟 250ms，替换启动、仓库状态、历史和 diff 四处骨架；`.gp-quiet-boot` 保留 `scrollbar-gutter: stable`。恢复期在 `src/App.tsx` 记录最后稳定主列/详情宽度，命中瞬时小视口时加 `is-viewport-frozen` 并锁定 `--gp-freeze-main` / `--gp-freeze-detail`，稳定后解除。
- **验证**：CDP 采样一次 1607 → 1071 → 1607 恢复：1071px 帧存在 `is-viewport-frozen`，`.gp-content` 始终 `is-split`，主列 380、详情 946，历史列表 5 行、`scrollTop=0`；回到 1607px 解除冻结。60ms 的 fixture 在 250ms 延迟下从未显示 `QuietLoad.is-visible`。`gitpane npm run verify` 通过（typecheck、SDK 1.2.0、styles-check、build、全量主题/稳定性截图），宿主 `npm run build` 通过，已 `install:local`。
- **边界**：只验 Windows dev WebView2 浅色；250ms 延迟会让 250ms 内的慢加载在首四分之一秒保持空白，这是预期；暗色、125% 缩放和其他插件未逐项验收；未 bump 插件版本、未重打 Release、未提交。

## 45. 插件加载态统一为安静加载条（2026-12-11，P500）

- **问题**：多行骨架和居中转圈在刷新、切 tab、切仓库、最小化恢复时反复重播，读起来像每次都在重新打开页面；各插件还各自维护一套近似但不同的加载样式。
- **规范**：SDK 新增 `plugin-sdk/quiet-load.tsx`（Preact）和 `quiet-load.react.tsx`（React），统一输出 `.wf-quiet` 标记；`workbench-base.css` 提供唯一实现：250ms 内不画，超过后只画一条 2px 不确定进度线 + 一行低对比状态文字。
- **落地**：GitPane、CommonPages、WeekPane、GroupFerry、PackRunner 已接入；ResourcePane 没有内部多行骨架，保留宿主 Boot 的安静空壳。GroupFerry 的圆形 `Spinner`、重复 `.spinner-wrap` 和未引用的 `.side-search-skeleton` 已删除。
- **验证**：六个插件仓 `typecheck` 通过；GitPane / WeekPane / CommonPages / GroupFerry / PackRunner / ResourcePane `npm run verify` 全通过；宿主 `npm run build` 通过；GitPane iframe 重载采样 89–298ms 只有透明 `.wf-quiet`，330ms 内容到达，期间无 skeleton/spinner。
- **边界**：250ms 是固定起点；后来 P503 起 `pane.markPainted()` 改为真实外壳首帧信号，不再等待首份数据，`pane.markHydrated()` 单独记录数据就绪；表格单元格等局部单行文字状态不受此规范约束。

## 47. 插件首帧协议拆分与首屏统一（2026-12-30，P503）

- **问题**：打包台进入时不显示加载，而周报台和其他插件都要等一整页加载。根因不是宿主差异：七个页面的宿主结构相同，都是 `PluginPanelHost` iframe + Boot 浮层；差异在各插件发 `pane:painted` 的时机。PackRunner 早在宿主启动时就把 `pane:painted` 当“启动流程结束”发出，WeekPane 等首次扫描提交完成，GitPane 等仓库和状态，ResourcePane 等首份 snapshot，GroupFerry 等 dashboard，Biliwatch 等首次 `refreshFromHost`，CommonPages 在 `main.tsx` 先等收藏、favicon 缓存和预热全部完成才首次 `render()`，VibeFather 则等主题 + `loadData()` 并延迟 180ms 才显示 Boot。
- **方案**：协议语义拆开：`pane:painted` = 插件真实外壳（标题栏/导航/局部 QuietLoad 或本地状态）首帧已提交，宿主据此撤除 Boot 浮层；`pane:hydrated` = 首份真实数据已渲染，只用于面板性能指标和诊断，不控制显示。`wensu-pane.ts` 升级 SDK **1.3.0**，`markPainted()` / `markHydrated()` 都幂等并由 SDK 延后两帧；宿主 `PluginPanelHost` 收到 `painted` 只 `emit('painted')`，收到 `hydrated` 才调用 `markPanelMetricLoaded`；旧插件未发 `hydrated` 时 `finishPanelMetric` 回退到总时长。
- **插件落地**：GitPane / ResourcePane / WeekPane / PackRunner / GroupFerry 统一在挂载首帧调用 `markPainted()`，原数据就绪条件改为 `markHydrated()`；WeekPane 启动即进入 busy 本地扫描状态；Biliwatch 在静态外壳和进度线可见后立即 `markPainted()`，首次数据刷新完成 `markHydrated()`；CommonPages 先渲染真实 rail 外壳（内部 `QuietLoad`）再异步读取收藏、favicon 缓存与预热，数据提交后发 `hydrated`；VibeFather 本地站点首帧先画页头、页签和局部加载态并 `markPainted()`，`loadData()` 完成再 `hydrated`，`VibeFatherView` 删除 180ms 延迟显示 Boot，改为和其他插件一样挂载即不透明覆盖直到 painted。全部插件禁用等首份数据才报告 painted 的旧模式。
- **首屏几何**：宿主 Boot 去掉首屏扫线动画（静态 2px 线），按插件真实头高/底色对齐：WeekPane 56px surface、GroupFerry 40px sidebar、PackRunner 46px sidebar、VibeFather 52px surface、ResourcePane 对齐 1280px 内容页头、Biliwatch 改成 228px 侧栏 + 主区头部；CommonPages 保持 42px rail-only Boot。不预挂载全部插件，避免启动成本、内存和后台副作用；同会话返回仍由宿主 `v-show` 常驻保活，不重新触发 Boot。
- **文档/脚手架**：同步更新 `docs/PLUGIN_SDK.md`、`plugin-sdk/README.md`、`docs/UI_STABILITY.md`、模板和示例 README、`create-wensu-plugin` 模板与 `example.workbench`；`tools/sync-plugin-sdk.mjs` 覆盖 packrunner、groupferry-pane 和本地示例，所有插件副本与 `sdk.lock.json` 统一到 SDK 1.3.0。
- **验收**：冷启动无白屏、无整页加载遮挡、撤壳无布局位移，宿主门禁要求 CLS ≤ 0.01；同会话返回即时；应用运行时执行 `npm run verify:ui-stability`，各插件运行自己的 `npm run verify`（具体结果见当次交付记录）。

## 46. WeekPane 日报与统一报告库（2026-12-23，WeekPane 0.4.0）

- **范围**：WeekPane 从“只看最近 20 份周报”扩展为「周报 / 日报 / 报告库」三工作区；不改宿主能力名，仍使用 `week.read` / `week.ai` / `week.archive`。
- **日报与必含并集**：`generate` 新增可选 `kind`（`weekly|daily`，缺省兼容旧周报）、`reportDate`、`dailyIds`。日报可不选 Git 项目，只要「必须包含」有内容即可生成；手动补充按非空行拆成 `M1...`，周报所选日报取当前 Markdown 要点成为 `D1...`。提示词同时带 Git 证据与必含引用，解析允许 `evidenceIds` 或 `sourceRefs`；宿主对正文（sections/risks，周报另含 nextSteps）和短版（briefGroups）分别做覆盖校验，模型漏掉的必含项自动补入并保留来源标签。日报不再生成「明日计划」：日报提示词 schema/指令去掉 `nextSteps` 与计划类栏目，解析与本地兜底后由宿主清除日报的 `nextSteps`、`briefGroups`/`sections` 里的计划标题；前端日报成稿、Markdown/HTML 导出与报告库预览同样省略计划；旧日报记录在 `load_report`、`save_report_draft` 及并入周报时剥离 `## 明日计划` 和 `nextSteps`；周报的 `## 下周计划` 保持不变。
- **报告库存储**：宿主把每份记录写到 `%APPDATA%\com.yebian.notes\weekpane\library\<id>.json`，不再截断 20 份；启动时自动迁移旧 `reports.json`，原文件保留为 `reports.legacy.json`。记录新增 `kind/reportDate/dailyIds/folder/tags/pinned/briefBody`，`saveReportDraft` 可同时保存 Markdown 与短版，新增 `updateReportMeta` 整理标题、分组、标签与置顶；旧记录字段全部默认兼容。
- **面板**：周报/日报工作区重做为四节点画布工作流——左侧 204px 可折叠流程栏（收起后为 60px 图标轨；≤960 固定图标轨；≤760 变顶部横向步骤条）配合点阵画布上的 `01 输入范围 → 02 内容补充 → 03 生成 → 04 产物`，SVG 贝塞尔连线按 `ResizeObserver` 测量的节点实时矩形接到端口（`sources/context → generate`，`generate → output` 34% 高度），SVG 独立裁剪层不再污染画布滚动高度；点击流程步骤把对应节点滚进视口；生成时三条连线流动、生成与产物节点高亮并显示节点内进度/取消，顶栏只保留「证据」「重新扫描」，唯一生成按钮位于节点 03。删除 `SetupPane.tsx` / `ReportPane.tsx`，合并为 `WorkflowPane.tsx`；保留日报日期选择、无项目纯文字日报、突出显示的「必须包含」输入、周报周期内日报勾选（默认全选）、统一报告库（全部/周报/日报、分组、关键词、排序、置顶、标题/标签编辑、Markdown 预览与自动保存、回到工作台继续生成）；`saveArchive` 增加 `kind`，日报写入笔记库使用 `日报` 标签，HTML 仍保留 `格式/HTML`。
- **协议同步**：`pluginCapabilities.ts`（`WEEK_READ_METHODS`）与 `PluginPanelHost.vue`（`WEEKPANE_READ_METHODS`）加入 `updateReportMeta`；WeekPane 仓库同步 `plugin.json`、`types.ts`、`transport.ts`、`HOST_INTEGRATION.md`、`ARCHITECTURE.md`、`README.md`、`ACCEPTANCE.md` 和 `CHANGELOG.md`。
- **验证**：WeekPane `npm run verify` 通过（`0.4.0`，JS 93.63 kB / gzip 32.59 kB，fixture mock 17.60 kB / gzip 5.61 kB，CSS 66.75 kB / gzip 11.30 kB）；宿主 `npm run build` 通过；`weekpane::tests` **15/15**（新增日报提示词/解析剥离计划、旧日报字段与 Markdown 清理；原日报 fallback、手动/日报并集与正文/短版双覆盖、日报 Markdown 要点提取、单文件库读写与旧 `reports.json` 迁移继续通过）；`plugins::tests` **45/45**。`?fixture` 浏览器 DOM/截图实测：1602 宽下四节点与三条连线端口误差 ≤1px，画布 `scrollHeight == clientHeight` 无多余纵向空白；周报注入两行补充后短版/归档出现「会议与方案 · 补充」并并入 1 份日报；生成态 3 条 active 连线 + 生成/产物 2 个运行节点 + 取消按钮；归档保存、Markdown 编辑切换、日报成稿与补充并集、报告库与深色模式通过；侧栏 204→60 折叠及 1300/1100/960/820/760/600/480 宽度下页面无横向溢出、节点不重叠、按钮文字不裁切，修复了桌面折叠后缩到 760 宽时网格错位；自定义周期下修复原生日期输入内在宽度撑破 01 节点的问题（开始/结束日期改为节点内两行，输入右边界距节点右边界 13px，节点高 507px 且画布无纵向溢出）；字号只使用 `12/13/14/16/20/24/32px`，无小于 12px 文本、无非零字距。已执行 `npm run install:local` 写入 `%APPDATA%\com.yebian.notes\plugins\weekpane.workbench`（`0.4.0`，12 files copied，新宿主二进制于 17:39 重建并加载 `index-Dc3i-L0h.js`）；真实 dev 文溯 `/weekpane`（1660×1232）加载画布界面，真实 2 个仓库、30 条提交、8 条报告库记录可读，报告库页签切换正常，侧栏 204→60→204 折叠/展开后连线重新对准端口且画布无纵向溢出；真实宿主旧日报「2026-12-23 工作日报」在报告库预览、Markdown 编辑页和工作台成稿中均无「明日计划」，预览标题为「今日完成 / 会议、需求与方案 / 证据索引」，周报记录仍保留「下周计划」；真实宿主切到「自定义」周期后日期输入 `right=427`、节点 `right=440`、画布 `clientHeight==scrollHeight==1130`，随后恢复「上周」，测试后恢复「周报」页签；旧 `reports.json` 迁移出的 `library/*.json` 保留可读。同时修复 `plugin.json` 的 `features` 超过宿主上限 8 条导致重载后清单被拒的问题，并在 `tools/verify.mjs` 补上同规则校验。本机原 `cargo test` 因缺少 NASM 需加 `AWS_LC_SYS_NO_ASM=1` 运行，已按此通过。
- **边界**：未用真实模型 Key/真实仓库重跑 AI 成稿（fixture 不调用模型），未生成 ZIP/Release 或刷新市场索引；报告库仅本机不同步；每份周报单次最多并入 31 份日报，日报摘要进入提示词上限 16,000 字符。

## 47. WeekPane 项目选择持久化与流程画布减负（2026-12-30，WeekPane 0.4.0）

- **问题**：WeekPane iframe 由宿主回环静态服务提供，端口每次启动都会变化，`localStorage` 无法跨启动保留；`weekpane/recent.json` 原先只记录“最近项目”，所以多选 3 个项目后重启只剩最近 1 个，顶栏和侧栏也出现长仓库名/步骤摘要截断、连线回钩交叉、04 节点文案重复与空状态大片留白。
- **宿主选择持久化**：`src-tauri/src/weekpane.rs` 的 `Registry` 新增可选字段 `selection: Option<Vec<String>>`（`skip_serializing_if = None`），仍写回 `%APPDATA%\com.yebian.notes\weekpane\recent.json`，`repos` 与其他字段及 `touch_recent` 行为不变。新增 `week.read` RPC：`listSelected` 返回已保存的项目路径（旧文件没有 `selection` 时保持升级前行为，只回退到 `recent[0]`；显式空选择返回 `[]`，不再用最近项目回填）；`saveSelection({ paths })` 裁剪空项、按 `/` 与 `\` 归一化后大小写不敏感去重、校验控制字符与 4,096 字符上限、最多 8 项，然后写盘并返回实际保存的列表。
- **协议同步**：`src/lib/pluginCapabilities.ts`（`WEEK_READ_METHODS`）与 `src/components/PluginPanelHost.vue`（`WEEKPANE_READ_METHODS`）加入 `listSelected`、`saveSelection`。WeekPane 仓库同步 `src/lib/transport.ts`、`src/lib/mock.ts`、`src/App.tsx`、`docs/HOST_INTEGRATION.md`、`README.md`、`CHANGELOG.md`。前端启动时优先用 `rpc.listSelected()`；宿主不认识新方法时捕获错误并回退到原有 `localStorage` 同会话逻辑。添加/多选/移除项目、从报告库恢复记录时调用 `rpc.saveSelection()`；启动本身只写 `localStorage` 镜像，避免把旧版单项目回退或暂时不可用的项目固化进 `recent.json`。另外修复了启动时“上次使用的项目已无法打开”提示被随后的 `scanFor` 立即清空的问题。
- **观感调整**：`WorkflowPane.tsx` / `styles.css` 减轻流程画布拥挤：舞台内边距 `26/22/56`、列宽 `232/240/220 + minmax(356px, 1fr)`、列距 34px、最小宽度 1194px（1400px 及以上不再产生画布内横向滚动）；点阵背景降到 8% 并放宽到 24px；侧栏改用 `--wp-sidebar` 底色，统计块紧跟步骤；卡片标题栏改为 52px 高、带浅底色与顶部圆角，节点标题 14px，正文内边距 16px；仓库行、分段控件、语气控件、折叠筛选、生成按钮、日报列表、输出工具条、空状态间距整体加大；单项目步骤摘要改为「1 个项目 · 日期区间」不再截断仓库名；04 空状态段落限宽 30em 排成两行并垂直居中；生成→产物的入口端口改为按生成节点实测中心动态计算（`outPortTop`，限制在产物节点高度内），任一节点增高时最后一根线保持水平。
- **验证**：WeekPane `npm run verify` 通过（`0.4.0`，`index-BJ38tJbU.js` 95.84 kB / gzip 33.42 kB，`mock-lS9PjsYl.js` 17.76 kB，`index-5lawBCWc.css` 67.71 kB / gzip 11.52 kB），并已执行 `npm run install:local`（12 files copied，安装产物与最终构建同名）；宿主 `npx vue-tsc -b` 通过；`cargo test --locked --lib --no-default-features weekpane::tests` **16/16** 通过（新增 `persists_selected_projects_across_reopen`：旧文件回退单项目、3 项目去重保存、重开进程后还原、超过 8 项被拒、清空后不再回填最近项目）；`plugins::tests` **47/47** 通过。前端 E2E（本地同源 harness 模拟宿主 RPC）：已存 3 项目启动后全部还原且不额外写盘、移除 1 项后 `saveSelection` 写入 2 项且重载 iframe 仍为 2 项、显式空选择保持空状态、旧宿主回退到最近 1 项、暂时无法打开的项目本次跳过但保留在已存选择中并显示提示。fixture 与真实 dev 文溯（1607×1186，真实 3 仓库 23 条提交）实测：无横向溢出、节点不重叠、无连线交叉，生成节点出口与产物入口中心相差 ≤1px，产物归档增高到 1207px 时入口 `top` 仍为 269px；真实数据下 `data-element-admin-web`、`data-element-computing-web` 两行完整显示不截断，长路径单行省略，分段控件/语气/页签/步骤摘要无裁切，空状态段落 2 行 390px；在运行中的 dev 宿主里重新打开 WeekPane 即从 `listSelected` 还原全部 3 个项目，加载的是新构建资源。
- **边界**：没有重启整机或重建 release 安装包；真实宿主跨进程重启的还原由 Rust 重开测试与前端重载验证覆盖，运行中的 dev 进程未手动杀启；未用真实模型 Key 重跑 AI 成稿；安装与验证只覆盖本机 `%APPDATA%` 插件目录，不涉及提交、推送或发布。

## 48. WeekPane 报告库并入同步（2026-12-30，WeekPane 0.4.0）

- **问题**：待看和群渡的 SQLite 表已经在同步体系里，但 WeekPane 的日报/周报记录仍写在本机 `%APPDATA%\com.yebian.notes\weekpane\library\<id>.json`，换设备或重装后报告库、手改正文、分组/标签/置顶都带不走。
- **存储**：宿主把报告库迁进 `yebian.sqlite` 的 `weekpane_reports` 表（`id` 主键，`created_at/updated_at/title/kind/report_date/folder/pinned` 摘要列 + `record_json` 整份 `ReportRecord`），由 `weekpane.rs` 的 `WeekPaneService::open(root, db_path)` 建表并读写；`record_json` 继续兼容 `kind/reportDate/dailyIds/folder/tags/pinned/briefBody` 等既有字段。`WeekPaneService` 改为持有 SQLite 连接，`listReports/loadReport/deleteReport/saveReportDraft/updateReportMeta` 的对外协议与前端无需改动。`weekpane_meta` 是本地迁移标记表，不参与同步。
- **同步注册**：`src-tauri/src/sync/registry.rs` 的 `SYNCED_TABLES` 加入 `weekpane_reports`（`pk: ["id"]`、`Plain`）。写入/手改草稿/改分组标签/删除都会由触发器 bump `sync_dirty.seq`，后台同步按整行 LWW 推送或拉取；首次同步沿用 `updated_at` 判胜负，删除走墓碑。报告里保留生成时的 `scan` 快照与仓库路径作为历史出处。
- **迁移**：首次打开时把旧 `weekpane/library/*.json` 与 `reports.json` 迁入表，`INSERT OR IGNORE` 不覆盖已有同步行；迁移成功后清理 `library/` 为 `library.migrated/`（或把 `reports.json` 改名 `reports.legacy.json`）作为备份，并用 `weekpane_meta.reports_migrated_v1` 保证只迁一次，删除过的报告不会被旧文件复活。
- **范围边界**：当前选中的项目（`selection`）和最近项目列表仍保存在 `weekpane/recent.json`，属于设备本地目录路径，不跨设备同步；本轮不改选择持久化协议。
- **验证**：`weekpane::tests` **17/17** 通过（新增 SQLite 报告持久化、旧 `reports.json` 迁移、逐文件库迁移一次且删除后不复活）；`sync::registry::tests` **7/7** 通过（新增 `weekpane_reports_are_synced`）；`sync::tests::weekpane_reports_converge_edit_and_delete` 通过双设备离线收敛、编辑与删除同步。开发宿主自动重启后已真实迁移本机 11 份报告（`library/` 清空、`library.migrated/` 11 份），三个同步触发器存在，`sync_shadow` 已记录 11 行且 `sync_conflicts` 0、`last_error` 为空。
- **边界**：整份报告以一行 JSON 同步，超大的生成快照会随单条 op 上传（服务端 JSON 上限 64 MB）；同一份报告两端并发编辑按整行 LWW 覆盖，输出版本进 `sync_conflicts`；未在两台真实设备间做跨设备人工验收，也未覆盖手机端展示（手机端仍只用于笔记与标注）；未提交、未重建安装包。

## 49. WeekPane 多作者筛选与持久化（2026-12-30，WeekPane 0.4.0）

- **问题**：周报扫描原先只接受一个作者条件，默认取主项目的 `git config user.name`（本机为 `念前`），同一人的另一个提交身份 `陈亮衡` 不会被统计；iframe 回环端口每次启动变化，`localStorage` 也无法跨启动保留作者筛选。
- **匹配语义**：`scan` / `generate` 继续接收单个 `author` 字符串，宿主按 `、` `,` `，` `;` `；` `|` 拆成多个字面量名字或邮箱，去重后为每个条件传一个 `--author=<term>` 并统一加 `--fixed-strings`；多个 `--author` 在 `git log` 中按 OR 匹配合并，空筛选仍表示全部作者。作者名或邮箱里的正则元字符按字面量处理，不会改变查询含义。
- **持久化与协议**：`Registry` 新增可选 `authorFilter`（写入 `%APPDATA%\com.yebian.notes\weekpane\recent.json`，不写入 `repos` / `selection`），新增 `week.read` RPC：`getAuthorFilter` 返回已保存筛选或 `null`（旧文件未保存过时仍回退主项目 `git config user.name`），`saveAuthorFilter({ author })` 校验长度/控制字符并规范化为 `、` 连接后写回；显式空字符串保存为“全部作者”。`src/lib/pluginCapabilities.ts`、`PluginPanelHost.vue`、`docs/PLUGIN_SDK.md` 与 WeekPane 仓库的 `transport.ts`、`mock.ts`、`App.tsx`、`WorkflowPane.tsx`、`README.md`、`docs/HOST_INTEGRATION.md`、`CHANGELOG.md`、`AGENTS.md` 同步更新。前端启动读取保存值，编辑或点「使用当前作者」后 300ms 防抖写回；保存过的多作者筛选不会被添加/移除项目或打开历史记录覆盖。
- **本机落地**：已执行 WeekPane `npm run verify` 与 `npm run install:local`，并验证本机已保存 `authorFilter: "念前、陈亮衡"`。真实 dev 宿主 `/weekpane` 选择 3 个仓库后：上周（12-21–12-27）陈亮衡无提交，显示 23 条 / 1 作者符合实际；切到本周（12-28–12-30）显示 35 条提交 / 2 作者，与 `git log` 分别统计的念前 19 条、陈亮衡 16 条一致，且其他作者（`marklpd` 7 条）未混入。重载插件 iframe 后作者框恢复 `念前、陈亮衡`，切回本周仍为 35 条 / 2 作者。
- **验证**：`weekpane::tests` 20/20（新增持久化重开、分隔解析、多作者 OR 与邮箱字面量匹配测试）与 `plugins::tests` 47/47 通过（Rust 测试使用 `AWS_LC_SYS_NO_ASM=1` 规避本机缺少 NASM）；WeekPane `npm run verify`、`npm run build` 与宿主 `npm run build` 通过。
- **边界**：不自动把不同 Git 作者名归并成同一身份；本机作者偏好保存在设备本地 `recent.json`，不参与文溯同步。切换「排除 merge」后，以 merge commit 形式出现的提交会按既有规则被排除。

## 50. WeekPane 排期池与下周计划（2026-12-30，WeekPane 0.4.0）

- **问题**：周报原先只从 Git 提交归纳完成事项，「下周计划」没有独立、长期累积的来源；官方排期文档可能以 Excel、图片、PDF 或文本发放，且每周才更新一次，需要放进一个可以自由添加、持续累积的池子里，并按作者筛选自动识别“我的部分”。
- **存储**：`yebian.sqlite` 新增两张表：`weekpane_schedule_docs`（`id` 主键，`created_at/updated_at/title/source_kind/file_name/content_hash/week_scope/status/raw_text/stored_file`，`status` 为 `active` 或 `archived`）和 `weekpane_schedule_items`（`id` 主键，`doc_id`、`sort_order`、`task/project/module/owner/week_start/week_end/week_label/status/mine/mine_override/source_ref/raw_text/note`）。`weekpane_schedule_items` 还保存 `mine_override`（`1` 强制算我的、`-1` 强制不算、`0` 自动判定），旧库启动时自动补列。两张表都注册进 `src-tauri/src/sync/registry.rs` 的 `SYNCED_TABLES`，随既有行级 LWW 同步体系跨设备同步。
- **导入解析**：`previewScheduleImport` 先在内存中解析并返回预览，不直接入库；确认后由 `saveScheduleSource` 一次性保存文档与条目，`contentHash` 命中已有文档时预览带 `duplicateOf` 提示。支持 `.xlsx/.xlsm`（自写 OOXML 解析，含 shared strings、inline string、日期、合并单元格）、`.csv/.tsv`、`.txt/.md/.markdown`、`.pdf`（`pdf_extract` 文本抽取）和图片（`png/jpg/jpeg/webp/bmp/gif`，走 `production::local_ocr_frame()` 的 Windows 本地 OCR）；旧 `.xls` 返回明确错误，提示另存为 `.xlsx`。单文件上限 20 MB，单文档最多 400 条，原文最多 400,000 字符，表格最多 2,000 行 × 60 列。`pickScheduleFiles` 是新增的原生多选文件对话框命令 `weekpane_pick_schedule_files`，返回路径数组。
- **我的部分**：复用多作者筛选的 `authorFilter`（本机保存为 `念前、陈亮衡`），按作者名/邮箱字面量或原文中的“我负责/我参与/我主导/我跟进/我来负责/我这边负责/我配合/我推动/我承接”自动判定 `mine`；用户在导入预览或任务行内编辑里可以逐条选择「算作我的 / 不算我的 / 自动」，即 `mineOverride`。保存作者筛选后宿主会重新计算已有条目的 `mine`，手动覆盖优先于自动判定。
- **RPC**：`src/lib/pluginCapabilities.ts` 与 `PluginPanelHost.vue` 的 `week.read` 白名单加入 `pickScheduleFiles`、`previewScheduleImport`、`saveScheduleSource`、`listScheduleSources`、`getScheduleSource`、`updateScheduleSource`、`deleteScheduleSource`、`createScheduleItem`、`updateScheduleItem`、`deleteScheduleItem`、`listNextWeekPlanCandidates`；`src/lib/api.ts` 新增 `weekpanePickScheduleFiles()`，`src-tauri/src/lib.rs` 注册 `weekpane_pick_schedule_files`。除文件选择外均走既有 `weekpane_rpc`，未新增权限或能力。
- **报告生成**：`GenerateParams` 新增 `scheduleItemIds: string[]`；`listNextWeekPlanCandidates` 按周报当前范围计算目标下周（`next_week_range(since, until)`），只返回启用文档下未排除且属于“我的部分”的条目：周期与目标下周相交的进入 `matched`，没有周次的进入 `pending`。周报提示词将完成事项的 Git 证据与【下周排期】明确分区，模型 `planRefs` 校验后生成 `nextSteps`，缺失或失败时用所选排期条目确定性回退；`ensure_required_coverage()` 不再把 `next_steps` 纳入完成事项覆盖，`attach_in_body()` 不再匹配 `next_steps`。`GenerateResult.report` 保留 `nextSteps`，`ReportItem.planRefs` 标记来源，`ReportRecord.planItems` 保存生成当时的排期快照；日报仍不生成任何计划。
- **输出与恢复**：公司短版末尾、完整归档 Markdown、HTML 笔记与纯文本复制都包含「下周计划」，但不输出 `planRefs` 的内部编号；WorkflowPane 节点 02 列出 `matched` 候选（首次进入默认全选）与折叠的 `pending`（默认不选），可勾选/清空或跳转排期池；打开历史周报时按保存的 `planItems` 恢复当时的计划选择。只有排期计划、没有 Git 提交时也允许生成周报。
- **验证**：`weekpane::tests` **24/24** 通过（新增排期导入解析、归属判定、手动覆盖持久化、候选按目标下周筛选、历史计划快照与报告输出测试，使用 `AWS_LC_SYS_NO_ASM=1`）；`plugins::tests` **47/47**、`sync::tests` **30/30**、`sync::registry::tests` **8/8**（新增 `weekpane_schedule_tables_are_synced`）通过；宿主 `npm run build` 与 WeekPane `npm run verify` 通过。`?fixture` 内置浏览器 DOM/几何实测覆盖：排期池粘贴文本导入预览、编辑后入库、行内编辑、新增/删除任务、改名、归档/恢复、删除文档（含删空池）与「算作我的」强制规则；周报 02 节点默认勾选 matched、待定折叠、生成后短版/归档/HTML 笔记含「下周计划」且无 `P` 引用残留、清空选择后打开历史周报能恢复计划快照；日报不显示计划区块；1600/1180/760/600/480/390 宽度下顶栏与排期池无重叠或页面横向溢出。
- **边界**：真实 AI 模型端到端生成（含 `planRefs` 提示词）未在真实模型上验证，仅完成 Rust 单测与 fixture mock；图片导入依赖 Windows 本地 OCR，识别结果可能错漏，需在导入预览中修正；旧 `.xls` 需另存为 `.xlsx`；跨设备同步仅验证了注册表与既有同步测试，未做双设备人工验收；`verify:ui-stability` 因运行中的应用未加载新构建而未执行；未执行 `npm run install:local`、未重启宿主应用、未提交或推送。
