# HTML 笔记（P304）

> 结论：给笔记加 `格式/HTML` 标签后，整篇按 HTML 页面渲染，可以带自己的 `<style>` / `<script>` 和交互；代价是放弃 Markdown 标注、目录、右页边和聊天检索。它跑在 `sandbox="allow-scripts"` 的 opaque-origin iframe 里，脚本能画图/点选，但拿不到 Tauri IPC、宿主 DOM 或网络。

## 1. 怎么用

在笔记 frontmatter 里加：

```yaml
tags:
  - 格式/HTML
```

正文写 HTML（可以是一个 fragment，也可以是完整 `<!doctype html>` 文档）：

```html
<style>
  .demo { color: var(--blue); }
</style>
<div class="demo">...</div>
<script>
  // 只在 iframe 内运行
</script>
```

应用检测到标签后：

- 跳过 `parseNote` 的 Markdown 阅读壳，不再渲染标题下的速览、章节、脚注、标注锚点。
- 右侧页边整体隐藏（聊天、标注、出处、关联、目录、信息都不在）。
- 笔记正文变成一个铺满工作区的 iframe；iframe 内部自己滚动。
- 主题变量从宿主注入，切换明/暗或主题时通过 `postMessage` 更新 CSS 变量，不重载页面。
- 片段（fragment）会套上应用生成的 HTML 外壳；完整 HTML 文档按原样使用，只注入主题变量和主题 bridge。

当前示例：`sample-vault/开发测试/问笔记的 Agentic RAG 架构.md`，正文是 P301–P303 的交互架构图。

## 2. 安全边界

- iframe：`sandbox="allow-scripts"`，**没有** `allow-same-origin`。脚本在 opaque origin 里跑，拿不到父页面 DOM、localStorage、cookie 或 Tauri IPC。
- CSP：`default-src 'none'`；只允许 inline style/script、`data:` 图片/字体；`connect-src 'none'`、`form-action 'none'`、`base-uri 'none'`。没有网络请求、表单提交、外链字体/图片/脚本。
- 没有 `allow-popups` / `allow-top-navigation` / `allow-modals`。
- 但脚本仍可占 CPU、画满屏、做钓鱼式页面；**只渲染可信的本地/同步笔记**，不要把陌生人的 HTML 直接放进 vault。

## 3. 功能取舍

| 功能 | HTML 笔记 |
| --- | --- |
| Markdown 渲染 | 不走；正文按 HTML |
| 标注 / 划线 | 不支持（没有 block 锚点） |
| 目录 / 速览 / 脚注 | 不生成 |
| 右侧页边 / 问笔记 | 隐藏 |
| 聊天检索 | 后端 `build_corpus` 跳过 `格式/HTML` 笔记 |
| 侧栏标题搜索 | 仍然可以按标题/正文文本命中（索引仍收录） |
| 同步 | 仍是 `.md` 文件，正常同步；大 HTML 会按普通文本同步 |
| 导出 / 打印 | 未专门处理；当前只有应用内渲染 |
| 编辑器 | 应用内没有 HTML 编辑器；由外部写入或 agent 生成 |

## 4. 实现位置

- 识别：`src/lib/htmlNote.ts` 的 `isHtmlNote()`（标签 `格式/HTML`、`html-note`、`html笔记`）。
- 文档生成：`buildHtmlNoteDoc()`：注入主题变量、基础样式、CSP、主题 bridge；完整文档走 `injectFullDocument()`。
- 渲染：`src/views/NoteView.vue` 的 `htmlNote` / `htmlNoteDoc` / `htmlFrame`；模板里的 `.html-note-view` 分支。
- 布局：`src/styles/html-note.css`：隐藏右页边和 reopen 按钮，iframe 铺满 `.doc-scroll`。
- 检索排除：`src-tauri/src/research_chat.rs` 的 `build_corpus()` 跳过 `格式/HTML`。

## 5. 已知限制 / 诚实清单

- 没有在安装包里验收；当前只跑了 dev app。
- iframe 高度是铺满工作区，内部滚动；没有按内容自动高度，也没有把内部滚动位置同步到笔记进度。
- 没有跨 iframe 的引用跳转、搜索高亮、标注或目录；这些是刻意放弃的。
- 没有网络：外部图片、字体、CDN 脚本、API 都会被 CSP 拦掉；需要联网的图表要自己内联资源。
- 完整 HTML 文档如果自带 CSP，可能和注入的 CSP 叠加，导致它自己的外链/内联脚本被拦；目前没有逐篇诊断。
- 主题 bridge 依赖内联脚本；如果完整文档自带 `script-src` 禁止 inline，主题切换不会更新，但首屏仍有主题变量。
- 侧栏搜索仍会把 HTML 正文里的可见文本当作笔记文本；聊天已排除，但全局搜索没有单独屏蔽。
- 没有创建入口/编辑器；需要手动加 `格式/HTML` 标签并写正文。
- 安全模型只做到 iframe 隔离；不是完整的内容审核或恶意 HTML 扫描。

## 6. 验证

- `npm run build`：通过（含 `vue-tsc`）；main **680.02 kB / gzip 228.70 kB**，CSS **299.32 kB**。
- `cargo test --lib`：**324 passed / 0 failed / 8 ignored**。
- dev app 打开 `问笔记的 Agentic RAG 架构.md`：`html-note-mode=true`，右侧 rail `display:none`，iframe `sandbox="allow-scripts"`，宽 1660 / 高 1148；iframe 内脚本可点选节点并更新详情（实测从「检索」切到「界面」）；`document.documentElement.scrollWidth=1645`，无横向溢出。
- 主题切换通过 `postMessage` 更新 iframe 的 CSS 变量；首屏 theme 变量由 `buildHtmlNoteDoc()` 注入。
