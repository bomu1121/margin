---
标签:
  - 开发测试
---

# Codex 外壳对齐工具化（P344）

## 结论

以后新会话、换电脑，不需要再靠长对话还原「怎么参考 Codex 外壳」。仓库里已经有三件可复用的东西：

1. `tools/probe-codex-shell.mjs`：零依赖解析本机 Codex 的 `app.asar`，只导出外壳几何和滚动条 CSS token，不提取组件或业务源码。
2. `docs/codex-shell-baseline.json`：本机 Codex `26.1120.6357.0` 的基线，包含标题栏、侧栏、圆角、滚动条等关键值。
3. `docs/CODEX_SHELL_PLAYBOOK.md`：固定「取证 → 对照 → 实现 → 验收 → 记录」流程，并写明「像素优先于 token」。

## 怎么用

```bash
node tools/probe-codex-shell.mjs --diff docs/codex-shell-baseline.json
```

换机后如果报找不到 Codex，用 `--asar` 或 `CODEX_ASAR` 指定；家里没有安装包时，退回「用户截图 + 基线 + 像素取样」，不要假装跑过 probe。

## 本机基线

- 标题栏 / 顶部工具条：46px
- 文件侧栏：`clamp(240px, 275px, min(520px, calc(100vw - 320px)))`
- 圆角：`.75rem`
- 导航轨：52px（没有单一宽度变量，靠安装版几何/截图目检）
- 滚动条 token：30%；静止态实拍约 12%

## 诚实边界

- 导航轨 52px 不是直接读到的变量，仍是实测值。
- 滚动条 token 和实际静止像素不一致，颜色必须以截图取样为准。
- macOS/Linux 的安装路径和 `app.asar` 结构没有实机验证。
- 只借鉴几何、层级、token 和交互模型，不复制 Codex 的 React 组件或业务代码。

