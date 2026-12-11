# Example Workbench

最小可运行的文溯面板插件示例：跟随宿主主题，用插件私有存储保存一份清单，不读取笔记、Git 或网络。

## 30 分钟跑通

```powershell
cd plugin-sdk/examples/example.workbench
npm install
npm run verify
npm run dev
```

独立页面会自动使用 `wensu-pane-mock.ts` 的 fixtures 和浏览器本地存储，先确认页面本身可交互。

### 装进文溯

```powershell
npm run install:local
```

刷新文溯 → 打开「插件」→ 找到 Example Workbench → 授权 `storage:readwrite` 并启用 → 打开面板。添加几条记录，关闭再打开，确认仍在。

### HMR 开发

在 `plugin/plugin.json` 的 panel 上临时加：

```json
"devPaneUrl": "http://127.0.0.1:3945"
```

重新 `npm run install:local` 一次，之后改 `src/` 直接热更新。发布前删除该字段。

## 演示了什么

- `pane.ready()` / `applyThemeTokens()`：跟随宿主主题和深色模式。
- `pane.onActive()`：面板进入/离开前台。
- `pane.storage.get/set()`：插件私有 JSON 存储，按插件 id 隔离。
- `createDevPaneClient()`：iframe 内用真实宿主，独立页面用 fixtures。
- `npm run verify`：typecheck、SDK 字节校验、生产构建和清单断言。
- `src/lib/quiet-load.tsx`：规范加载态；250ms 内不显示，超过后只显示一条 2px 进度线和一行状态文字。

## 边界

- 只声明 `storage:readwrite`，没有 Git、资源或 AI 权限。
- 清单是纯展示数据，不参与同步，也不写进笔记库。
- 正式发布前应删除 `devPaneUrl`，并补 `repository` / `registry` 后再打 ZIP。
