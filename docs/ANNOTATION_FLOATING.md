# 标注的连续交互：选择工具条 + 浮动批注（P281/P282）

> 结论：标注不再“选中正文就立刻弹出一个大输入框”。现在的顺序是：**保留浏览器选区 → 选区旁出现小工具条 → 点颜色立即高亮，或点“批注”再展开输入框**。整个过程不展开页边、不丢选区、不跳动页面。

## 1. 原流程为什么难受

P278 后页边默认收起，但 P281 之前仍然是：

- 鼠标一松开，`captureSelection()` 立即创建 pending 高亮、删掉浏览器选区、弹出完整 composer。
- composer 直接出现在选区旁边，盖住正在读的句子；用户还没决定要“高亮”还是“批注”，输入框已经抢占焦点。
- 页边展开时，composer 出现在右栏，和选区分离；为了让它可见还会滚动正文。
- 连续操作被切断：划选 → 大框弹出 → 选区消失，读者失去了“我刚选了哪句话”的视觉锚点。

这不是样式问题，是**动作顺序**问题。

## 2. 现在的流程

### 2.1 选中

- 鼠标松开后先保留原生蓝色选区。
- 选区旁出现一个小工具条：`高亮` + 三个颜色点 + `批注` + `×`。
- 工具条默认在选区右侧的空白里；右侧不够时放在选区下方；不覆盖选中的文字。
- 工具条出现带 160ms 的轻微上浮/淡入；移动端同一套。

### 2.2 两条分支

| 动作 | 结果 |
| --- | --- |
| 点颜色点 | 立即保存一条**纯高亮**（body 为空），工具条关闭，正文保留彩色下划线；页边不展开 |
| 点「批注」 | 选区转成 pending 高亮，同一浮层从工具条展开成 composer；输入框获得焦点 |
| 点 `×` / 点外部 / Esc | 取消，不写数据；浏览器选区保持到用户下一次点击 |

composer 仍然是原有的 `AnnotationComposer`：引用、下划线输入框、颜色、取消/保存。区别是它现在由用户主动打开，而不是抢在鼠标松开时弹出。

### 2.3 位置与连续性

- 工具条：优先选区右侧；右侧空间不足时放在下方；首屏/标题附近不会盖住标题。
- composer：优先选区右侧；放不下时在下方，底部不够再翻到上方；宽屏 340px，内部滚动。
- 工具条和 composer 共用同一个 `.anno-floating` 容器，通过 stage 切换和 160ms 缩放/淡入衔接，不再从页面另一侧“跳”出来。
- 滚动时按原生选区（工具条）或 `.anno-pending-mark`/`.anno-hl`（composer/卡片）的 rect 重算位置。
- 点浮层外或 Esc 关闭；点击浮层内部不会清掉选区或触发正文点击。

### 2.4 页边展开时

新建标注仍然在选区旁的浮层完成，不切到右栏；页边只负责之后浏览/编辑已有批注。这样无论页边开合，创建动作的肌肉记忆一致。

点已有批注：

- 页边展开：走页边卡片。
- 页边收起：走锚点旁的浮动卡片（P281）。

### 2.5 用户选择

`railUserCollapsed` 记录“用户是否手动收起”：

- 手动收起后跨笔记保持收起，不再自动展开页边。
- 未手动收起时，带正文批注的笔记仍可自动展开页边；自动展开不写回 localStorage。

## 3. 实现触点

- `captureSelection()`：只记录 pending 文本/segments/选区 rect，设置 `floatingStage = 'toolbar'`；**不删除 selection、不调用 `paintHighlights()`**。
- highlight watcher：`floatingStage === 'toolbar'` 时跳过 `paintHighlights()`，否则重绘会替换文本节点并让原生选区消失。
- `quickHighlight(color)`：设置颜色 → `commitPendingSelection()` → 关闭浮层 → 保存纯高亮。
- `openFloatingComposer()`：`commitPendingSelection()` → `floatingStage = 'composer'` → 聚焦 `.anno-floating .anno-input`。
- `floatingStyle`：toolbar 与 composer 两套定位；toolbar 优先右侧。
- `onFloatingPointerDown` / `onFloatingKeydown`：点外部、Esc 关闭。
- `src/styles/panels.css`：`.anno-floating.is-toolbar`、`.anno-selection-toolbar`、颜色点/批注/关闭按钮、`anno-pop` 动画、760px 以下底部 sheet。

## 4. 实测

- 选中正文后：`window.getSelection().toString()` 仍为选中文字，`.anno-selection-toolbar` 出现，`.anno-pending-mark` 为 0；工具条 224×40，位于选区右侧（选区 right=707，工具条 x=717）。
- 点蓝色点：工具条关闭，`annotations` 新增一条 `color=blue, body=""`，正文下划线出现，页边仍 `display:none`；测试标注已删除。
- 点「批注」：工具条消失，`.anno-floating .anno-composer` 出现，`activeElement.className = anno-input`，`pending-mark=1`，页边仍收起。
- 点已有批注：浮动卡片 340×173，页边仍 `display:none`（P281）。
- 浮动保存：新增下划线、浮层关闭、页边仍收起；测试批注已删除。
- `npm run build` 通过：main **656.76 kB / gzip 220.78 kB**、CSS **283.43 kB**、whiteboard 66.25 kB。
- 截图：`shots/p282/selection-toolbar-1920.png`、`shots/p282/toolbar-to-composer-1920.png`；P281 的 `shots/p280/floating-composer-1920.png`、`floating-card-1920.png`。

## 5. 诚实清单

- 没有做真实鼠标/触控的逐帧录屏或用户实验；工具条位置、选区保持和点击结果来自 DOM 断言与截图。
- 工具条在选区右侧时仍可能盖住同一行的后续文字；位置算法只保证不盖住选区本身。
- 键盘选择（Shift+方向键）不会触发 mouseup，因此不会自动出现工具条；当前仍以鼠标/触控选择为主。
- 760px 以下底部 sheet 没有在真实手机上验证软键盘和滚动联动。
- 没有新增后端字段；高亮/批注仍走现有 `annotations` 表。
- 没有重打安装包。

## 6. 自动保存（P298）

批注编辑卡不再有「保存」按钮：

- 输入正文或改颜色后 **550ms 防抖保存**；输入期间状态显示「自动保存」，请求中「保存中…」，成功「已保存」，失败「未保存」。
- 点 X、按 Esc、点浮层外、按 Enter 都先 flush 再关闭；输入后立刻关闭不会丢。
- 完全没改动的批注卡关闭时直接取消，不会凭空多一条划线。
- 新批注第一次自动保存后才出现「删除」；删除会同时清掉正文高亮。
- 新建批注、编辑已有批注、页边 composer、浮动 composer 共用同一套状态。
- 切换笔记时 `load()` 会先 flush 当前 composer。
- 纯金色高亮（body 为空）用 `pendingForceSave` 强制保存，避免被「无可保存内容」跳过。

实测：输入 `自动保存测试` 后 900ms 状态「已保存」，后端 1 条；输入后立即关闭仍保存；未改动关闭不新增；编辑、页边 composer、快速高亮均验证；切换笔记 flush 成功；测试批注已全部删除。`npm run build` main **663.54 kB / gzip 223.05 kB**、CSS **288.20 kB**。截图 `shots/p298/composer-autosave-idle.png`、`composer-autosave-saved.png`。

边界：应用在 550ms 内崩溃可能丢最后一小段输入；保存失败只显示「未保存」，不会无限自动重试；没有版本冲突/撤销；未重打安装包。

## 7. Hover 不再加深（P299）

标注段常驻 wash（gold 24% / blue 16% / rose 16%）。hover 不再把正文底色加深到 32%，只有点击后的 active 才到 36%；同一光标位置只命中一条标注，hover 不承担“区分是哪条”的职责。`.is-hover` 仍保留给页边卡片联动（左侧色线），但不改变正文背景。

实测同一 gold mark：base = hover `0.24`，active `0.36`。`npm run build` main **663.54 kB / gzip 223.05 kB**、CSS **288.11 kB**。

## 8. 点击手感收敛（P300）

P299 的 active 加深到 36% 在陶红标注上会变成一整块明显的粉色底，点击时像重新选中了整句；同时有几种点击会被误判或打断草稿。这一轮只调整交互和呈现，不改后端字段。

- **点击高亮**：带正文的批注在有页边时激活/取消页边卡片，页边收起时打开/关闭浮动卡片；重复点同一条不再是“没反应”。再次点正在编辑的高亮不会重建编辑器，输入框草稿和焦点都保留。
- **点击更稳**：拖选或双击高亮里的文字只进入选区工具条，不再被 `click` 当成打开批注；按住高亮拖选也不会被 `mousedown.preventDefault()` 拦住。
- **切换选区先保存**：拖选新文字前如果已有未保存 composer，会先 flush 旧草稿，再把新选区恢复到重绘后的文本节点上；旧的 `pendingSavedId` 不会串到新选区。
- **Esc 分层**：先关浮层/保存 composer，再关标注索引，最后取消 active 高亮；页边保持打开。键盘监听改为捕获阶段并补齐卸载清理，避免全局 Esc 把整个页边一起收起。
- **浮动位置**：卡片高度改为实测而不是固定 360px，贴底时不再漂离原句；选择工具条只有页边栏外确实有空白时才放到右侧，否则放在选区上方/下方，不再盖住同一行后面的正文。
- **active 视觉**：底色降到 27%，外加 1.5px 内嵌强调下划线；仍能看出当前选中哪条，但不会像警告/二次选区。

实测（本地运行中的 VibeFather 学习笔记，现有 1 条陶红批注）：

- 点击高亮：`active=true`，页边卡片激活；再点：`active=false`、卡片保留；页边收起时再次点击会关闭浮动卡片；Esc 清除 active 但 `railCollapsed=false`。
- 高亮内拖选：出现 `anno-selection-toolbar`，`sel="目前已经有很"`，没有把选区当成批注点击；工具条位于选区上方（`toolbar.bottom=1112 < mark.y=1119`）。
- 编辑中点击同一高亮：`.anno-input` 仍在、焦点仍在输入框、`inputValue` 未变；Esc 关闭编辑器后页边仍保持打开。
- 编辑中拖选新文字：旧编辑器先关闭，新选区工具条出现，取消后正文仍有 1 条高亮、无残留浮层。
- 构建：`npm run build` 通过（`vue-tsc -b` + `vite build`）；`node --experimental-strip-types --test tools/test-annotation-anchor.mjs` 5/5 通过。

边界：没有新增/删除真实批注，也没有在真实手机或触屏上逐帧验证；键盘 Shift 选择仍不触发工具条（原有边界）；浮动卡片超出视口时仍按视口边缘夹取，不自动关闭。

## 9. 移除正文与页边的 hover 联动（P301）

光标扫过正文高亮时，右侧对应卡片会跟着改变边框/底色/阴影/按钮透明度，阅读时非常干扰。现在正文和页边卡片不再互相触发 hover 状态：

- 删除 `hoverAnnotationId`、`setHoveredAnnotation()`、`onDocMouseOver()` 以及 `@mouseover` / `@mouseleave` 绑定。
- `AnnotationCard` 移除 `preview` prop、`preview/unpreview` 事件和 `is-hover` class；`.anno-hl` 不再写 `.is-hover`。
- CSS 删除 `.anno-margin-note.is-hover` 相关规则；卡片自身的直接 `:hover`、`focus-within`、`is-active` 保持原样。
- 正文高亮只在点击激活/编辑时变化，光标经过高亮本身不会让右侧卡片产生任何变化。

实测（本地运行中的 VibeFather 学习笔记，右侧卡片处于非 active 状态）：光标移到空白处、移到高亮文字上、再移开，三次读取的卡片 `className`、`borderColor`、`backgroundColor`、`boxShadow`、`actions opacity` 完全一致（`unchanged: true`）。`npm run build` 通过。
