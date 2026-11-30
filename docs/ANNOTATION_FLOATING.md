# 收起页边时的标注流程（P281）

> 结论：页边收起后，标注不再靠“把页边重新弹开”来完成。选中正文出现的是一张贴着选区的浮动批注卡；已有批注点开也是浮层。页边保持收起，正文保持全宽。

## 1. 问题

P278 后页边默认收起，但标注流程仍然依赖页边：

- 选中正文 → `captureSelection()` 调 `revealRailForAnnotation()`，页边自动展开，正文从全宽缩回去。
- 点已有批注 → `openAnnotation()` 也走页边，收起状态被破坏。
- 收起时只有正文下划线，看不到批注正文，也没有办法在当前上下文里编辑/删除。

结果是：用户明明选择了“收起”，一标注又被弹开，等于收起只在阅读时有效。

## 2. 方案

### 2.1 两种呈现，按页边状态切换

| 页边状态 | 新建 | 查看已有批注 |
| --- | --- | --- |
| 展开 | 页边 composer（原流程） | 页边卡片（原流程） |
| 收起 | 选区旁的浮动 composer | 锚点旁的浮动卡片 |

浮动层不改变 `railCollapsed`，也不写 localStorage；正文保持全宽。

### 2.2 浮动位置

优先放在选区右侧，保证选中文字不被遮住：

- 右侧空间 ≥ 卡片宽 + 14px：`left = selection.right + 14`，顶部与选区对齐。
- 否则放在选区下方，水平对齐选区左侧；底部放不下时翻到选区上方。
- 宽屏 340px；`max-height: min(70vh, 520px)`，内部滚动。
- 760px 以下改为底部 sheet：左右 12px、底部 12px、宽度自适应，避免在窄屏把卡片挤到屏幕外。

### 2.3 交互

- 选中正文 → 浮动 composer 自动聚焦输入框；Enter 保存，Esc 取消。
- 点已有带正文批注 → 浮动卡片，显示批注正文、原文引用、时间、编辑/删除。
- 点只有划线的批注 → 直接进入浮动编辑。
- 保存/删除后浮层关闭，页边仍保持收起；下划线和 `has-note` 角标留在正文。
- 点击浮层外或按 Esc 关闭；滚动正文时浮层跟随对应 mark，不固定在屏幕原位置。
- 收起状态的「页边」胶囊显示批注数，点击才显式展开页边；不因为标注动作自动展开。

### 2.4 用户选择与自动展开

新增 `railUserCollapsed`：

- 用户手动收起 → `railUserCollapsed = true`，后续笔记加载不再自动展开页边，只走浮动标注。
- 用户手动展开/点「页边」→ `railUserCollapsed = false`；带正文批注的笔记仍可自动展开页边。
- 自动展开不写回 localStorage；没有批注的笔记保持全宽。

这样“收起”是一个跨笔记生效的选择，而不是一次性的临时状态。

## 3. 实现触点

- `src/views/NoteView.vue`
  - `floatingAnno` / `floatingAnnoId` / `floatingAnchor`
  - `openAnnotation()`：收起时走浮层，展开时走页边
  - `beginEditAnnotation(annotation, floating)`
  - `captureSelection()`：收起时不 reveal rail，记录选区 rect
  - `saveFloatingAnnotation()` / `closeFloating()`
  - `scheduleFloatingAnchor()`：滚动时按 `.anno-pending-mark` / `.anno-hl[data-anno]` 重算位置
  - `railUserCollapsed`
- `src/styles/panels.css`
  - `.anno-floating`、`.anno-floating-head`、移动端底部 sheet
- `src/components/AnnotationComposer.vue`
  - 沿用现组件；floating 模式多一个 `is-<color>` 根类
- `src/components/AnnotationCard.vue`
  - 沿用现组件；floating 卡片通过 `@edit="beginEditAnnotation(anno, true)"` 进入浮层编辑

## 4. 实测

- 收起状态选中正文：`.note-layout.rail-collapsed` 不变，`.rail { display:none }`，`.anno-floating` 出现；composer 340×156，输入框获得焦点。
- 收起状态点已有批注：浮动卡片 340×173，包含 `页边批注`、正文、引用、编辑/删除；页边仍 `display:none`。
- 浮动编辑：composer 替换卡片，卡片数量从 1→0，页边仍收起。
- 浮动保存：输入“折叠态保存验收”→ 保存后浮层关闭，正文新增第 2 条下划线，页边仍收起；测试批注已删除。
- `npm run build` 通过：main **655.26 kB / gzip 220.39 kB**、CSS **282.10 kB**、whiteboard 66.25 kB。
- 截图：`shots/p280/floating-composer-1920.png`、`shots/p280/floating-card-1920.png`。

## 5. 诚实清单

- 没有做真实鼠标/触控的逐项验收，也没有找独立视觉 judge；截图和 DOM 断言是人工检查。
- 浮动卡片会盖住选区旁边的部分正文，这是浮层的固有代价；位置算法只保证不盖住选区本身，不保证不盖相邻段落。
- 760px 以下用底部 sheet，但没有在真实手机上验证软键盘和滚动联动。
- 没有做“点击浮层外关闭”的动画；关闭是瞬时的。
- 浮动卡片和页边卡片共用 `AnnotationCard`，如果以后字段增多需要重新检查窄浮层的可读性。
- 没有新增后端字段或迁移；批注数据仍走现有 `annotations` 表。
- 没有重打安装包。
