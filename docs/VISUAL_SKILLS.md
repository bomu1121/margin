# 视觉 Skill 接入（隔离运行时）

> 旧链路 `visual.rs` 继续保留，作为不选择 Skill 时的默认「文溯自动导演」。  
> 新链路 `visual_skills.rs` 用于逐个接入、逐个试跑、逐个取舍外部 / 自研视觉 Skill，不把 Skill 塞进原来的 8 种 `VisualSpec`。

## 1. 目标

- **可选择**：设置页设默认 Skill；新建向导和首页快速制作可按次覆盖。
- **隔离**：每次运行有独立工作区、独立超时、独立错误；失败只跳过本次视觉阶段并保留正文。
- **不静默回退**：显式选择 Skill 后，如果它不可用、输出无效或真实渲染验收失败，任务明确记录「Skill 运行失败」或几何失败原因，不会悄悄换回旧导演掩盖风险。
- **不强制套旧图型**：Skill 直接返回自包含 HTML/CSS/SVG，或返回 PNG / JPEG / WebP / SVG 资产；旧 8 种结构图型只属于默认导演。

## 2. 内置 Skill

以下内置定义在 `src-tauri/visual-skills/<id>/`（编译时嵌入，不需要安装依赖）：

| id | 方法来源 | 当前运行方式 | 擅长 |
| --- | --- | --- | --- |
| `diagram-design` | cathrynlavery/diagram-design | prompt | 先语义模式再图型，机制、层级、边界、回路、技术拆解 |
| `excalidraw-diagram` | coleam00/excalidraw-diagram-skill | prompt | 图要论证而不是陈列；扇出、汇聚、循环、证据片段、手绘论证 |
| `baoyu-infographic` | JimLiu/baoyu-skills | prompt | 布局 × 风格二维选择，整块高密度信息图 |
| `canvas-design` | anthropics/skills | prompt | 封面 / 开篇主视觉，90% 视觉 + 10% 文字 |
| `antv-chart` | antvis/chart-visualization-skills | prompt | 按数据意图选图（slope / dumbbell / waterfall / scatter 等） |
| `html-diagram` | plannotator/effective-html | prompt | 最小视觉模型，克制的 HTML/CSS/SVG 解释图 |

内置的 `prompt` 版本是可直接用文溯现有文本模型试跑的方法适配，不是把上游全部脚本原样搬进来。需要原样运行带脚本的上游 Agent Skill 时，用下面的目录导入 / `agent` 运行时。

## 3. 三种运行时

Skill 目录放在应用数据目录的 `visual-skills/` 下，或点设置页「打开 Skill 目录」后放入子目录。后放入的同 id Skill 会覆盖内置定义，便于特化与对照。

### 3.1 `prompt`

一次模型调用。Skill 的指令文件（`instructions.md` 或 `SKILL.md`）与宿主输出契约一起作为 system，正文和写作要求作为 user。适合把一套方法论封装成单轮视觉导演。

### 3.2 `agent`

面向标准 Agent Skill（目录含 `SKILL.md`，也可以有 `skill.json` 指定 `runtime: "agent"`）：

1. 将 Skill 目录复制到本次运行的隔离工作区 `skill/`；
2. 写入 `note.md`、`brief.md`、`task.md`；
3. 用文溯已有的 Agent 工具循环，在独立上下文中运行 5 个工具：`read_file`、`write_file`、`edit_file`、`list_dir`、`bash`；
4. 模型沿用 Skill 自己的指令、参考资料和脚本，最终写 `result.json`，然后结束；
5. 完成后照常进入 HTML 清理、1120/575/350 明暗几何验收与截图审美评审。

因此 `diagram-design`、`excalidraw-diagram`、上游 `baoyu-*` 等带 `references/`、`scripts/` 的真实 Skill 可以整目录导入运行，而不是强行改写成 prompt。

### 3.3 `command`

不调用文本模型，适用于确定性编译器或已有 CLI。`skill.json` 示例：

```json
{
  "id": "my-renderer",
  "name": "My Renderer",
  "runtime": "command",
  "command": ["node", "skill/render.mjs", "{input}"],
  "maxVisuals": 2,
  "timeoutSecs": 90
}
```

宿主把 `input.json` 写到工作区根目录，包含 `note`、`brief`、`maxVisuals`、`skillDir`、`workspace`、`output`、`contract`。命令以工作区为 cwd 执行；支持占位符 `{workspace}`、`{skill}`、`{input}`、`{output}`。

## 4. 输出契约

三种运行时最终都读取 `result.json`（prompt 运行时直接要求模型输出同形状 JSON）：

```json
{
  "visuals": [
    {
      "anchor": "## 二级标题原文",
      "title": "可选内部标题",
      "note": "可选读法",
      "html": "<style>...</style><div class=\"...\">...</div>"
    },
    {
      "anchor": "__end__",
      "title": "资产图",
      "asset": "output.png",
      "alt": "图片替代文本"
    }
  ]
}
```

- `anchor`：逐字复制的 `##` 标题或完整段落，插在该节末尾；也支持 `__top__`（首个 H1 之后）和 `__end__`（正文末尾、claims 注释之前）。
- `html`：自包含 HTML 片段，可以带自己的 `<style>`、inline SVG、调色板与构图，不要求使用 `.ybv-*` 结构类。
- `asset`：工作区内的 PNG / JPEG / WebP / GIF / SVG 相对路径；宿主读取后以内嵌 data URL 放进笔记，不依赖外部路径。
- 没有值得画的图时输出 `{"visuals":[]}`。
- 输出只保留通过锚点检查的图；锚点缺失的条目跳过并写入警告，不塞到文末。

### 4.1 安全清理与作用域

Skill 输出是模型 / 外部脚本产生的自由 HTML，因此进入笔记前会：

- 去掉 `<script>`、`<iframe>`、`<object>`、`<embed>`、表单控件、外部资源标签；
- 去掉 `on*` 事件属性与 `javascript:`；外部 `src`/`href` 不保留；
- 把完整文档（`<html>/<body>`）归一化为片段；
- 把 `html` / `body` / `:root` 选择器改写到 `.ybv-skill-root`；
- 去掉样式里的 `@import`、`url(...)`、`expression(...)`；
- 给块加 4px 安全边，然后在各自独立文档中跑 1120/575/350 × 明暗几何 QA，避免不同 Skill 的 CSS 互相污染验收。

## 5. 隔离与失败语义

- 工作区：`<app_data>/production/skill-runs/<job>/<skill>-<short>/`。同一任务重跑时先清理旧工作区。
- 每次只运行选中的一个 Skill；`JobOptions.visualSkill` 优先于设置里的默认 `production.visual.skill`。
- 模型调用、Agent 工具循环、命令执行各有时间与回合预算；取消信号会传下去。
- 失败只影响本次 `visual` 步骤：正文继续入库，任务把视觉状态标为 `skipped` 并写明 Skill 失败原因。
- 审美评审沿用现有六维评分并写入 `judge.json`；当前 Skill 版本只记录评审结论，不做自动重写（默认导演仍保留有界重排闭环）。这是为了先隔离观察每个 Skill 的真实成图质量。
- **边界**：工作区隔离是运行与验收隔离，不是 OS 安全沙箱。`agent` / `command` 运行在用户权限下，`bash` 可以访问工作区外文件。只导入可信的 Skill；不要把不信任的 Skill 直接交给生产链路。需要真正安全边界时应在后续引入独立进程 / 容器 / 低权限账户。
- 最终成图里的脚本被禁用，因此需要交互 JS 的 Skill 输出目前只保留静态视觉部分；需要交互的 Skill 应先通过自己的截图 / 导出流程生成静态资产，再作为 `asset` 返回。

## 5.1 只重跑配图

笔记信息页的「只重跑配图」用于测试视觉 Skill，不重新转写、不调用正文模型、不改写笔记文字：

1. 读取当前笔记文件，按 `.ybv` / `.ybw` / `.yb-visual` 签名只去掉旧的配图块；
2. 保留 front matter 与全部正文，把清理后的正文交给当前选中的视觉 Skill（或默认导演）；
3. 几何 QA / 审美评审通过后，按原 front matter 写回 `note.md`；
4. 重跑前的完整文件备份为 `visual-*` 版本；新配图同时记为一条普通生成版本，因此版本历史、恢复和冲突检测保持一致；
5. 视觉阶段失败时不写笔记、不写新版本，原文件和原配图保持不变。

入口在笔记信息页：先选「视觉」下拉框，再点「只重跑配图」。该命令不依赖原视频链接，对普通文稿笔记同样可用。

## 6. 测试

Rust 单测覆盖发现、清单校验、自由 HTML 清理、锚点 / 顶部 / 底部插入、路径穿越拒绝，以及 `command` Skill 在隔离工作区真实执行并产出非旧图型 HTML：

```powershell
# debug 环境没有 NASM 时（只对单进程生效）
$env:AWS_LC_SYS_NO_ASM='1'
.\tools\run-rust-lib-tests.ps1 -Filter 'production::visual_skills::tests'
.\tools\run-rust-lib-tests.ps1 -Filter 'production::visual_rerun::tests'

$env:AWS_LC_SYS_NO_ASM='1'
cargo check --lib --no-default-features

npm run build
```

## 7. 如何继续接入一个上游 Skill

1. 把上游 Skill 整目录复制到 `<app_data>/visual-skills/<id>/`，或在设置页点「导入 Skill 目录」。
2. 若目录有 `SKILL.md`，会自动识别为 `agent` 运行时并出现在选择框；若是脚本型工具，补一个 `skill.json` 使用 `command` 运行时；若是纯方法论，补 `instructions.md` + `runtime: "prompt"`。
3. 在新建向导里单独选择它跑一篇同题笔记，比较 `plan.json`、`render.html`、`qa.json`、`judge.json` 与隔离工作区中的原始产物。
4. 符合预期就保留并针对它调整指令 / 清单；不符合就直接删除该目录，不影响其他 Skill 和默认导演。

可直接整目录导入的上游来源：

| 来源 | 建议导入的 Skill | 说明 |
| --- | --- | --- |
| `cathrynlavery/diagram-design` | `diagram-design` | 走 `agent`；自带图型参考、几何检查与 PNG 导出脚本 |
| `coleam00/excalidraw-diagram-skill` | `excalidraw-diagram` | 走 `agent`；自带 Excalidraw JSON 与渲染脚本，需要本机 Python/Playwright |
| `jimliu/baoyu-skills` | `baoyu-infographic`、`baoyu-diagram`、`baoyu-cover-image`、`baoyu-image-gen` | 带脚本与参考资料；栅格生图需要可用图片后端或 Key |
| `antvis/chart-visualization-skills` | `chart-visualization`、`antv-infographic`、`antv-g6-graph` | 走 `agent`；G2/G6 渲染依赖 Node 包或上下文服务 |
| `markdown-viewer/skills` | `documd-visuals` | 走 `agent`；自带大量目标路由与示例 |
| `anthropics/skills` | `canvas-design`、`frontend-design` | 走 `agent` / prompt；偏设计方法与生成流程 |
| `plannotator/effective-html` | `html-diagram`、`design-artifact` | 走 `agent`；偏 HTML/SVG 信息表达 |
| OpenAI `imagegen`（本机 `.codex/skills/.system/imagegen`） | `imagegen` | 走 `agent`；需要 `image_gen` 工具或 `OPENAI_API_KEY`，当前文溯尚无独立图片生成端点时会明确失败 |

这些上游目录未整体 vendor 进仓库；按需导入后即可独立试跑、观察失败、取舍或继续特化。
