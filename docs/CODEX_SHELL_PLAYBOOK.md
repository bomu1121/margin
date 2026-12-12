# Codex 外壳对齐 Playbook

> 目的：让任何新会话、任何一台电脑，都能用同一条流水线把「参考 Codex 外壳」变成可验收的 Vue/CSS 改动，而不是重新靠长对话和手感猜。
>
> 核心原则：**只借鉴几何、层级、CSS token 和交互模型；不复制 Codex 的 React 组件或业务源码；颜色与静止态以渲染像素为准，CSS token 只作线索。**

## 1. 适用范围

适用：

- 标题栏、左侧图标轨道、文件侧栏、右侧页边、菜单、命令面板。
- 原生滚动条、无边框窗口按钮、拖动/最大化、响应式收起。
- 现有 Codex 外壳的版本漂移检查与像素校准。

不适用：

- Codex 的对话、Agent、工具调用等业务逻辑。
- 直接搬运 `app.asar` 里的 JS/TS/React 组件或整段 CSS。

## 2. 四步流水线

1. **取证**：跑 `probe-codex-shell.mjs`，拿安装版本、外壳变量、滚动条规则，并与基线 diff。
2. **对照**：把变量映射到我们自己的 `src/styles/shell.css` token 和 `docs/PANEL_INTERACTION.md` 的几何契约。
3. **实现**：只改 Vue/CSS/窗口配置；保留我们的组件结构和业务命名。
4. **验收**：CDP 回归 + 明暗截图 + 必要的像素取样；数字写回文档。

## 3. 取证

### 3.1 先跑基线

```bash
node tools/probe-codex-shell.mjs --diff docs/codex-shell-baseline.json
```

输出会给出：

- 本机 Codex 版本与 `app.asar` 路径。
- `--app-shell-*`、`--scrollbar-*`、`--alpha-*`、`--height-toolbar`、`--spacing-token-sidebar` 等变量的原始定义与解析后的主值。
- 同一变量的全部候选值；主题/紧凑模式可能产生多个值，不要只看第一个。
- 命中 `scrollbar` 的规则，以及可选的布局规则。

### 3.2 常用参数

```bash
# 指定安装包
node tools/probe-codex-shell.mjs --asar "C:\\path\\to\\app.asar"

# 机器可读，或写入文件
node tools/probe-codex-shell.mjs --json
node tools/probe-codex-shell.mjs --compact --out docs/codex-shell.local.json

# 只看某类变量
node tools/probe-codex-shell.mjs --match '^--app-shell-(titlebar|header|sidebar)'

# 抓布局规则（选择器正则）
node tools/probe-codex-shell.mjs --rules 'navigation|activity|sidebar'

# 列出安装/归档结构；排查“0 个 CSS”
node tools/probe-codex-shell.mjs --all
node tools/probe-codex-shell.mjs --list
```

环境变量 `CODEX_ASAR` 也可指定路径。Windows 通过 `Get-AppxPackage` 发现 MSIX 安装；macOS 查 `/Applications/Codex.app`；Linux 查 `/opt/Codex`、`/usr/lib/codex` 等常见位置。

### 3.3 更新基线

只有在**完成视觉验收**后才更新 `docs/codex-shell-baseline.json`。更新命令：

```bash
node tools/probe-codex-shell.mjs --compact \
  --match '^--(app-shell-(titlebar|header|main-toolbar|scroll-header|sidebar|left-panel|animated-left|rail-corner|main-surface|window-radius)|spacing-token-sidebar|scrollbar-color|alpha-(10|12|20|30)|height-toolbar|sidebar-navigation-header-height|radius-xl-base)' \
  --out docs/codex-shell-baseline.json
```

基线只保存 token 名、值、候选值和少量滚动条规则，不保存 Codex 的业务代码。

## 4. 本机基线（Codex 26.1120.6357.0）

| 项目 | Codex 取证值 | 我们的 token / 实现 | 说明 |
| --- | --- | --- | --- |
| 标题栏 | `--app-shell-titlebar-height = 46px` | `--shell-titlebar: 46px` | 直接对齐 |
| 顶部工具条 | `--height-toolbar = 46px`（候选还有 52px） | 同上 | 52px 是另一上下文，别取第一个 |
| 文件侧栏 | `clamp(240px, 275px, min(520px, calc(100vw - 320px)))` | 240–520px，默认 274–275 | 默认取 274/275 都可，验收看实际 |
| 导航轨 | 未暴露为单一宽度变量 | `--shell-rail: 52px` | 由安装版几何/截图实测，需目检 |
| 圆角 | `--radius-xl-base = .75rem` | `--shell-radius: 12.5px` | 12px 与 12.5px 的视觉差异需截图确认 |
| 滚动条 token | `--scrollbar-color: var(--alpha-30)` | `--scrollbar-thumb: 12%` | token 是 30%，静止态实拍约 12% |
| 分隔线 | `--border-width-hairline` | `--shell-border` | 0.5px/1px 以 WebView 实拍为准 |

这张表是「本机基线」，不是永久真理。Codex 升级后先跑 diff，再决定是否跟。

## 5. 像素优先：P341 的教训

滚动条是最典型的例子：

- Codex 打包 CSS 写的是 `--scrollbar-color: var(--alpha-30)`，即 30% 黑/白。
- 用户截图（2561×1389）里聊天区静止 thumb 的像素是 `rgb(228,228,229)`，在白色背景上约 **10.6%** 黑。
- 对应的是 `.scrollbar-on-hover` 的 **12%** 档，而不是全局 30% token。
- 我们把 22% 降到 12%，渲染后 thumb 像素约 `226`，与 Codex 的 `228` 对齐。

规则：

1. **静止态颜色以截图取样为准**；token 可能描述 hover、选中或另一主题。
2. 取样时记录背景、thumb 列、明暗两态和缩放比例。
3. 如果 CSS token 与实际像素冲突，先怀疑「token 的使用层级不同」，不要立刻改 token。
4. WebView2 声明 `scrollbar-color` 后会忽略 `::-webkit-scrollbar-thumb:hover`；hover 加深交给 Chromium 原生 overlay，不要为它硬造一套自绘条。

## 6. 实现边界

- 只改我们自己的组件：`src/App.vue`、`src/components/LibrarySidebar.vue`、`src/styles/shell.css`、`src/styles/panels.css` 等。
- 不把 Codex 的 CSS 整段粘进来；只抽取 token 名、数值和交互结论，用我们自己的选择器重写。
- 不复制或分发 Codex 的图标、字体、图片、React 组件和业务代码。
- 如果参考 MIT 项目（如 `codex-ui-kit`），保留其许可证要求；只借鉴布局/动效，不复制业务实现。
- 窗口行为（无边框、拖动、最大化）走 Tauri API；不要用 CSS 假装窗口按钮。

## 7. 验收

前置：`npm run dev:app` 正在运行，WebView2 带 `--remote-debugging-port=9222`。先关掉已安装版，避免 single-instance 顶掉 dev 实例。

```bash
node tools/verify-shell.mjs
node tools/verify-scrollbars.mjs
node --experimental-sqlite --no-warnings tools/verify-sidebar.mjs
npm run build
```

按改动类型追加：

- 动过 Rust / 窗口配置：`cargo check --manifest-path src-tauri/Cargo.toml`，必要时 `npm run tauri build` 并做原生窗口验收。
- 动过标题栏拖动：实测最大化后拖动还原、继续跟手，记录合成位移与实际窗口位移。
- 动过颜色/滚动条：导出 1660×1080 明暗截图，取 thumb 像素并记录 alpha。
- 动过窄屏：至少 1440、1040、760 三档；1040 的 CDP Emulation 要注明不是系统缩放。

## 8. 记录

- `docs/experiment-log.txt`：新增 P 编号，写取证、改动、实测数字、边界。
- `docs/HANDOFF.md`：当前状态、未提交/已提交、下一会话要跑的命令。
- `README.md`：更新「没做完的 / 已知限制」，不要把刻意取舍写成 bug。
- 按项目约定，在笔记库 `开发测试/` 留一份可读的结论笔记（笔记库内容不提交）。

## 9. 新会话开场模板

```text
按 docs/SESSION_START.md 开始，先运行 npm run agent:baseline，并只看输出中的最近实验和活动限制。需要当前交接时再打开 docs/HANDOFF.md。
这次只做：<一句话任务，例如“把右侧栏对齐 Codex 的收起/展开”>。
先读 docs/CODEX_SHELL_PLAYBOOK.md，跑
node tools/probe-codex-shell.mjs --diff docs/codex-shell-baseline.json，
复述版本、关键差异、相关限制和复测命令，再动代码。
```

如果家里电脑没有 Codex 安装包，先说明；可以退回「用户截图 + 基线文件 + 像素取样」，不要假装跑过 probe。

## 10. 故障排查

| 现象 | 处理 |
| --- | --- |
| `No Codex installation found` | 用 `--asar` 或 `CODEX_ASAR` 指定；确认 Codex 已安装 |
| `css: 0 files` | 先 `--list` 看归档结构；新版本可能改了目录 |
| 变量值是 `8px` 而不是 46px | 看 `candidates`，主题/紧凑分支会产生多个值；不要只取第一个 |
| diff 噪声很大 | 先看 `resolved`，再看 `resolvedAll`；`probedAt`、`cssFileCount` 不作为设计差异 |
| 颜色对不上 | 取像素，不取 token；记录明暗、缩放、hover 状态 |
| 新版本大改 | 不要盲目追；记录版本差异，先保证我们自己的几何/交互契约稳定 |

