# 滚动条颜色对齐当前 Codex（P341）

2026-12-03

## 结论

参考不是旧版。当前安装的 Codex 是 `26.1120.6357.0`，打包 CSS 里确实写着 `--scrollbar-color: var(--alpha-30)`、`--alpha-30: light-dark(#0d0d0d4d, #ffffff4d)`，也就是 30%。但用户截图里实际看到的聊天区静止 thumb 是 `rgb(228,228,229)`：白底上约 10.6% 黑，正好对应 Codex `.scrollbar-on-hover` 的 12% 悬停档，而不是 30% 的全局 token。

所以差异不在版本新旧，而在 Codex 的滚动条分了两层：大多数容器用 30% 全局 token，聊天/侧栏等长列表用 `.scrollbar-on-hover`，静息透明、悬停 12%。我们之前直接取 22%，在浅色下就显得重。

## 实现

- `src/styles/shell.css`：浅色 `--scrollbar-thumb: rgb(13 13 13 / .12)`、深色 `rgb(255 255 255 / .12)`；WebKit 回退的 hover 从 `.36` 收到 `.26`。
- 保持 `scrollbar-width: thin`、轨道透明；WebKit 回退仍为 10px 宽、3px 透明边、999px 圆角。
- 文件树、正文、右栏、事实/史料/标签/弹窗继续共用同一个 token，没有单独覆盖。
- `tools/verify-scrollbars.mjs` 增加 `0.10–0.14` 的 alpha 断言，防止以后又改回 22%。
- 复核 hover：Chromium 声明 `scrollbar-color` 后会忽略 `::-webkit-scrollbar-thumb:hover`，WebView2 的 hover 由原生 overlay 接管，实测从 `226` 加深到 `90`；Codex 用同一引擎，行为一致。

## 验证

- 1660×1080 截图文件树 thumb：旧 `rgb(202,202,202)` → 新 `rgb(226,226,226)`；Codex 截图 `rgb(228,228,229)`，相差 2 个灰阶。
- 深色：背景 `rgb(24,24,24)`、thumb `rgb(52,52,52)`，反推 alpha 约 `0.121`。
- `node tools/verify-scrollbars.mjs` 通过；`verify-shell` **40/40**；`node --experimental-sqlite tools/verify-sidebar.mjs` **20/20**；`npm run build` 通过（main **792.48 kB / gzip 263.91 kB**、CSS **413.56 kB / gzip 63.43 kB**）。
- 截图：`shots/p341-scrollbar-light.png`、`shots/p341-scrollbar-dark.png`。

## 边界

- 只取样了 100% 缩放下的浅色聊天区和侧栏，没有对 Codex 的 hover/fade 做逐帧采样。
- Codex 的 `.scrollbar-on-hover` 静止是透明、悬停 12%；我们保留常显 12%，hover 交给 Chromium 原生加深，这是与 WebView2 能力对齐后的折中，不是逐像素复刻。
- 系统强制经典滚动条时会回退系统外观；未重打安装包。
