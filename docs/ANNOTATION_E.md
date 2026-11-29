# 标注 E：页边批注（P273）

> 2026-11-29 · 用户选定 E 后落地。
> 目标：**划线留在正文，批注才进页边**；纯划线不再生成右栏卡片。

## 1. 交互

- 正文：标注从 14%–18% 蓝色块改为**暖色细下划线**（金/石青/陶红），默认 1px，hover 浅底，选中 2px。
- 只有写了正文的标注，句末出现一个小便签角；纯划线没有。
- 右栏「标注」只显示**有 body 的批注**：批注正文为主，引文缩成两行上下文。
- 右栏顶部显示 `N 处划线 · M 条批注`，`查看全部` 打开按章节分组的索引。
- 点击正文划线：
  - 有批注 → 定位并选中页边批注；
  - 没有批注 → 右栏顶部打开「编辑标注」composer；
  - 保存 body 后，该划线进入页边；把 body 清空保存，它退回纯划线，页边条目消失。
- 「全部标注」索引：列出所有划线（含仅划线），标出「仅划线 / 有批注」，按 H2 分节，点击回到正文。

## 2. 数据与接口

- `user.annotations` 字段不变；新增 `update_annotation(id, body, color)`。
- Rust：`Store::update_annotation` 更新 `body/color` 并返回更新后的 `Annotation`。
- Tauri 命令：`update_annotation`。
- 前端：`api.updateAnnotation(id, body, color)`。
- 清空 body 不删除记录，只让它在页边消失；锚点、颜色、创建时间都保留。

## 3. 改动文件

- `src-tauri/src/db.rs`：`update_annotation` + 单测。
- `src-tauri/src/lib.rs`：注册 `update_annotation`。
- `src/lib/api.ts`：`updateAnnotation`。
- `src/views/NoteView.vue`：
  - 有 body 的标注才进 `noteCards`；
  - 右栏 summary / 空态 / 索引；
  - 点击划线进入「选中」或「编辑」；
  - 编辑保存、清空、索引分组。
- `src/components/AnnotationCard.vue`：改为页边批注样式，body 为主、引文为辅；新增「编辑」。
- `src/components/AnnotationComposer.vue`：支持 `label`；颜色名改为赭石/石青/陶红。
- `src/styles/panels.css`：下划线、便签角、页边批注、summary、索引。

## 4. 实测

当前《川普教你当总统：第一课〈骗税〉》：

| 项 | 结果 |
| --- | --- |
| 标注数 | 4 |
| 有批注 | 0（真实数据） |
| 右栏卡片 | **0**（旧实现 4） |
| 右栏顶部 | `4 处划线 · 0 条批注` |
| 正文底色 | `rgba(0,0,0,0)` |
| 下划线 | `underline 1px` |
| 有批注标记 | 0（无批注） |
| 索引 | 4 条全部可查，分「开头 / 各 H2 小节」 |

验收时临时给第 3 条写入测试批注：

- 右栏出现 **1** 张页边批注；
- 正文对应句出现 **1** 个小便签角；
- summary 变 `4 处划线 · 1 条批注`；
- 索引 03 显示「有批注」；
- 清空 body 保存后，页边卡片和便签角都消失，回到 0 条批注。测试批注已清除，当前数据仍为 4 条纯划线。

截图：`shots/p272/app-e-final.png`（0 条批注）、`app-e-note-final.png`（1 条演示批注）、`app-e-index-final.png` / `app-e-index-note.png`（索引）。

## 5. 构建

- `cargo test --lib`：**315 passed / 0 failed / 8 ignored**（新增 `updating_an_annotation_changes_body_and_color`）。
- `npm run build`：main **649.52 kB / gzip 218.85 kB**；CSS **275.20 kB**；whiteboard **66.25 kB**。
- NSIS **19,087,575 B / 18.20 MiB**；主程序 **27,607,040 B**；安装后 SHA256 `0376F4A67E5A30813410F0F7337E6CE1B85BB71EC78CD1FD0A582A1DDEB673FC`。
- 已安装到 `D:\Program Files (x86)\页边笔记`，启动正常。

## 6. 后续修复（P274）

- **删除已有划线**：编辑 composer 顶部增加「删除」→「确认删除？」两步；删除后调用现有 `remove_annotation`，页边卡/索引立即更新。已用临时第 5 条划线验证：5 → 删除 → 4；原 4 条不变。
- **移除定位金线**：定位正文时左侧的 2px 金色竖线来自 `.unit.is-flash::before` + `locate-rule` 的 scaleY 动画；用户反馈会抖动，已整段删除。现在只滚动定位，不加竖线/动画。
- 截图：`shots/p272/app-e-delete.png`。

## 7. 诚实清单

- 编辑入口在**右栏顶部**，不是 demo 里的正文浮动卡；这样不遮正文，但离被编辑句子的视觉距离比 demo 远。
- 页边批注仍用现有绝对定位：按其第一个 segment 的 y 对齐；同一段多条批注会向下堆叠。当前这条笔记只有 1 条批注，没做同段多条的视觉压力测试。
- 索引按 H2 标题分组；lead/无标题内容归到「开头」。标题在 380px 里会截断，只显示节号和标题前缀。
- 颜色仍保留 gold/blue/rose 三个值以兼容旧数据；blue 现在渲染为低饱和石青下划线，不再是 `--blue` 交互蓝。
- 旧标注不会自动补批注；当前 4 条仍只有划线。清空 body 只隐藏页边条目，不删除标注。
- 没有做移动端底部 sheet；窄屏仍沿用现有右栏隐藏逻辑。
