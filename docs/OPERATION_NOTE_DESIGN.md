# 操作稿：完整实现设计（P307）

> 结论：**不新增“VPS 模板 / Claude 模板 / 软件模板”**，只在现有 `video-note` 上增加一个 **`note_mode = analysis | operation`** 的形态开关。主题继续用 tags/fields，术语、链接、画面证据做成所有形态共享的能力。操作稿的目标不是“写得像文章”，而是**能按步骤复现、每个关键动作有来源、缺失的地方明确说缺失**。

## 1. 目标与非目标

### 目标

- 同一套 `video-note` 管道，能产出两种形态：
  - **分析稿**：结论、论证、限定、反例；历史/时事/社会/财经/评论默认。
  - **操作稿**：前提、编号步骤、参数/命令/链接、验证、失败处理、风险；软件/工具/教程/配置类。
- 不按主题建模板。`VPS`、`Claude`、`Linux`、`菜谱` 都是 tags，不是新模板。
- 操作稿必须优先保留**可执行信息**：URL、命令、端口、版本、UI 文案、字段名、路径。
- 操作稿必须显式标出**素材没有给出的信息**：没有下载链接、没有版本、画面未读取、作者未验证。
- 所有模式共享：术语表、来源链接、风险段、素材缺口标记。

### 非目标

- 不做自动内容分类（至少第一版不做）。让用户选择“分析 / 操作”，避免模型误判后整篇写错。
- 不做“每个主题一个模板”的模板市场。
- 不自动执行视频里的命令，不自动安装软件。
- 不把作者宣传语当事实，不替作者做合规/安全背书。
- 不承诺 OCR 能覆盖所有屏幕录制；没有画面证据就明确写没有。

## 2. 形态模型：只有两种

```text
note_mode
├── analysis（默认）
│   └── 现有 成文版 / 成稿 Agent / 速览版
└── operation
    └── 操作稿（新内置 prompt）
```

- `note_mode` 是 **作业级选项**，不是模板；切换它不会改变模板、来源、ASR、模型配置。
- `styles` 仍然负责“长度/风格”（成文版、速览版），但操作稿第一版**只出一份**，避免“操作稿的速览版”这种没有意义的组合。
- `prompt` 在 analysis 模式下保持现状；operation 模式下锁定为内置 `操作稿`，用户自定义内容只能作为“补充要求”，不能覆盖结构/安全规则。
- 默认值：旧作业/旧客户端没有 `note_mode` → `analysis`，行为完全不变。

## 3. 当前基线（2026-12-02 实测）

同一篇视频用现有默认流程跑过：

| 项目 | 结果 |
| --- | --- |
| 视频 | `BV1x1sp6MEWg`，491s，UP 主「幕川儿」 |
| 模板/prompt | `video-note` + `成文版` |
| ASR | 9/9 段，原始 3,046 字，约 6.2 字/秒 |
| 校对 | 3,063 字 |
| 成稿 | 2,633 字，9 个正文小节 |
| 耗时/成本 | 157s / ¥0.1648 |
| 结果 | success，无「听不清」标记 |

发现的问题：

1. 原始转写把 `Claude` 识别成 `Cloud` 6 次；校对后降到 2 次，但笔记仍保留 `Cloud C O I（原文如此）`，`Workplace` 很可能应为 `Workspace`。
2. 笔记没有下载链接、仓库地址、二维码、命令、端口；只有 B站原始链接。
3. 默认 `成文版` 把安装步骤写成论证段落，不是“照着做”的步骤清单。
4. 作者“百位粉丝验证/防封/一百多人稳定使用”等宣传性说法只能转述，默认流程不做独立核验。
5. 公网暴露、共用账号、把本机控制权交给 Claude 等风险，只重复了作者提示，没有独立安全结论。

这不是“默认流程坏了”，是**分析稿形态不适配操作类内容**。

### 3.1 实现后复跑（2026-12-02，P0）

P0 落地后用同一视频复跑，最终稿：

| 项目 | 结果 |
| --- | --- |
| 作业 | `run_ad6c2cad5dc64b94a2d00969491aff2e` |
| ASR | 9/9 段，3,041 字 |
| 术语校正 | 4 处变更，1 条待确认（`Cloud → Claude` 有上下文才替换） |
| 操作稿 | 5,316 字，13 个编号步骤，3 个 URL，0 个命令 |
| 校验 | 通过：7 个小节齐全；URL 全部来自转写/简介；没有编造命令 |
| 发布 | `sample-vault/待整理/SafeCode 在 Windows 上配置 VPS Claude Code 环境.md` |
| 耗时/成本 | 187s / ¥0.1842（含 ASR、校对、成稿；比分析稿基线 157s / ¥0.1648 高） |
| frontmatter | `笔记形态: 操作稿`、`形态/操作稿`、原始链接/作者/发布日期与来源一致 |

复跑实际抓到的 4 个问题（都已修 + 单测）：

1. 模型用 `### 1.` 写步骤，校验器只认行首 `1.`，报「0 个步骤」——改为先剥掉 Markdown 标题前缀。
2. `10.`/`11.` 被漏算（只检查一位数字），13 步报成 9 步——改为取完整数字前缀。
3. B 站自动补 `?p=1` 被当成“素材里没有的 URL”——改为忽略分享/追踪参数和默认 `p=1`，`p=2` 仍拒绝；发布前把来源 URL 变体统一回 frontmatter 的精确值。
4. 步骤子项只缩进 1 个空格，`marked` 渲染成独立无序列表——只对 `## 步骤` 内的 `- ` 行做归一化；随后发现两位数编号 `10.` 需要 4 个空格，改成按编号宽度对齐。

阅读页的自定义解析器原来把所有列表拍平成 `·` 一行；改为有序列表保留 `1.`/`2.`，嵌套列表渲染成子列表（`src/lib/markdown.ts` + `readability.css`）。修正后 13 步全部显示编号，每步 3 个子项。

最终稿的 10–13 步子项在发布后按 4 空格手工修正过一次；下一次任务由 `normalize_step_indent` 自动处理，不需要再手改。

一次失败尝试（`run_43bef...`）在 URL 校验处失败：正文 5,572 字，`?p=1` 被误判，成本 ¥0.1253。没有把这次产物入库。

代码审查又补了一处：来源元数据（原始链接/作者/发布日期）原来只在简介或用户补充非空时进入 prompt；现在操作稿始终注入，即使视频没有简介也不会误写“链接未给出”。

## 4. 数据模型

### 4.1 JobOptions

在 `src-tauri/src/production/mod.rs` 的 `JobOptions` 增加：

```rust
#[serde(default)]
pub note_mode: String,          // "" | "analysis" | "operation"；空 = analysis
#[serde(default)]
pub extra_terms: Vec<String>,   // 本视频补充术语，如 "Claude|Cloud"
#[serde(default)]
pub source_notes: String,       // 用户补充的链接/命令/界面文案，直接作为素材
#[serde(default)]
pub screen_reader: String,      // "" | "off" | "vision"；第一版默认 off
```

约束：

- `note_mode` 只接受空、`analysis`、`operation`；其他值在 `validate_request` 拒绝。
- `extra_terms` 每项最多 120 字符，最多 50 项；不允许空项。
- `source_notes` 最多 20,000 字符；进入 prompt 前明确标为“用户补充，不是视频原话”。
- 旧 job 的 `JobOptions` 反序列化默认空 → analysis；`JobConfig` 的 config hash 要包含 `note_mode`，切换形态后不能错误续跑旧检查点。

### 4.2 Job / JobConfig / 前端类型

- `Job` 增加 `note_mode: String`（或从 `job_config.options` 读取，不重复存）。
- `JobDetail` 增加 `note_mode`，任务详情显示「分析稿 / 操作稿」。
- `src/types.ts` 的 `ProductionStartRequest.options` / `JobOptions` 增加对应 camelCase 字段。
- `ProductionWizard.vue` 的表单增加 `noteMode`，默认 `analysis`；选择操作稿时锁定 prompt，显示“补充要求/补充术语/补充链接”折叠区。

### 4.3 Frontmatter

操作稿笔记 frontmatter 增加：

```yaml
笔记形态: "操作稿"
画面证据: "未读取"   # 未读取 | OCR | 视觉模型
术语校正: "3 处"     # 可选
待确认: "Cloud C O I / Workplace"  # 可选；不要塞进正文
```

`笔记形态` 只做展示和搜索，不改变阅读器行为；HTML/分析稿没有这个字段也正常。

## 5. Pipeline

当前：`source → transcribe → refine → prompt → publish`。

操作稿目标：

```text
source
  → transcribe
  → terms（术语抽取/校正；所有模式可跑，操作稿强制）
  → refine（按形态选择不同校对 prompt）
  → screen（可选：画面 OCR/视觉；第一版默认 off）
  → prompt（分析稿 or 操作稿）
  → validate（操作稿强制）
  → publish
```

### 5.1 source

- Bili 预览/来源增加 `description`（B站 view API 的 `desc`），并在 `SourceSpec` 里保存；目前 `BiliVideoPreview` 没有 description，这是操作稿拿不到下载/仓库链接的直接原因之一。
- 从 description 里提取 URL（`https?://...`），作为“作者给出的链接”，与 ASR 里的口头链接分开。
- 视频本身仍只下音频；画面证据在 `screen` 阶段按需下载最低分辨率视频/截帧。

### 5.2 transcribe

- 保持现有 MiMo ASR，不改分段策略。
- ASR 覆盖率校验保持：空段/字数异常直接失败，不能把半截转写写成操作稿。
- 记录原始 transcript artifact，作为后续所有校正的事实底稿。

### 5.3 terms（新增）

输入：原始 transcript、标题、description、`extra_terms`、全局术语表。

流程：

1. **候选抽取**：抽取拉丁字母词、缩写、产品名、UI 字段名、URL、命令片段；中文专名由标题/description 提供。
2. **匹配术语表**：
   - 无歧义 alias（如 `Codex`、`Ubuntu`）→ 直接替换。
   - 有歧义 alias（如 `Cloud` → `Claude`）→ 看上下文窗口（`Code`、`订阅`、`账户`、`Pro`、`API`）再决定；不确定就保留并加入 `待确认`。
3. **模型校正（可选）**：把“候选 + 术语表 + 上下文”交给小模型，要求只输出 JSON 变更列表：
   ```json
   {"changes":[{"from":"Cloud C O I","to":"Claude Code UI","confidence":0.86,"reason":"标题+上下文"}]}
   ```
   - 只接受术语表/高置信度变更；低置信度不写正文，只进 `待确认`。
   - 变更前后都写 `terms.json` artifact，便于回查；不覆盖原始 transcript。
4. **二次检查**：refine 之后再次扫描术语表；如果 refine 把词改坏，恢复 canonical 或标 `[?]`。

操作稿第一版可以只做 **确定性 alias + 明确上下文**，不调用模型；但 `Cloud → Claude` 这种必须有上下文规则，不能全局替换。

### 5.4 refine

- analysis：保持现有校对 prompt。
- operation：使用**操作稿校对 prompt**，规则比分析稿更严格：
  - 保留命令、URL、端口、版本号、字段名、按钮文案的原始字符；
  - 不把“点某个按钮”改写成抽象动作；
  - 不把作者的不确定语气升级；
  - 不补视频没说的版本/参数；
  - 不删“演示/测试版/我没试过”这类限定。
- 输出仍是一份 transcript，不直接生成笔记。

### 5.5 screen（可选，第一版默认关闭）

- 目标：从屏幕录制里拿到 ASR 拿不到的内容：按钮文案、命令、端口、URL、二维码、版本号。
- 截帧：ffmpeg 场景切换检测（`select='gt(scene,0.3)'`）+ 固定间隔兜底；最多 30 帧；去重（感知哈希/尺寸）。
- 识别：
  - `screen_reader=off`：不截帧，笔记写「画面未读取」，不假装步骤完整。
  - `vision`：调用支持图片的 OpenAI-compatible 模型，提示词只允许“读出画面里可见的文字/URL/命令”，禁止根据常识补 UI。
  - 本地 OCR 不在第一版强制；如果后续接 Windows OCR/Tesseract，放在同一个 `ScreenReader` 接口后面。
- 输出：`screen-01.json`（时间戳、可见文本、提取的 URL/命令、置信度）；正文只使用高置信度文本。
- 隐私：画面可能有账号、二维码、密码；默认不把截图写进笔记，只写必要的 URL/UI 文案；截图缓存不参与同步。

### 5.6 prompt

- analysis：现有 `styles_for` / `成文版` / `成稿 Agent`。
- operation：内置 `OPERATION_NOTE_SYSTEM`；`prompt` 选项不参与选择，`source_notes`/`extra_terms` 作为补充材料附加。
- 输出只允许 Markdown；不加 YAML（frontmatter 由 publish 生成）。

### 5.7 validate（操作稿强制）

硬失败（不发布，job error）：

- 没有 transcript / transcript 只有空段；
- 没有任何编号步骤；
- 出现素材/description/OCR 里不存在的 URL 或命令（无法证明来源）；
- 正文出现“听不清/未听清”；
- 必填段缺失：前提、步骤、风险、未验证/缺失、来源。

软失败（发布但标黄）：

- 没有下载/仓库链接 → 正文必须有「素材未给出链接」；
- screen_reader=off → frontmatter `画面证据: 未读取`，正文有「画面未读取」；
- 术语仍有不确定 → `待确认` 列表；
- 作者宣传性说法未核验 → 必须在「未验证」段，不得写成客观事实。

validate 失败时最多一次修复 prompt；仍失败则 job error 或发布带 `校验未通过` 标记，由产品决定；第一版建议**硬失败**，避免把错误的操作步骤发进笔记库。

## 6. 操作稿 Prompt（完整契约）

以下是内置 prompt 的正文草案。它不要求模型“写更多”，只要求**把可执行信息和缺失信息写清楚**。

```text
你是视频笔记的“操作稿”编辑。素材是一段软件/工具/配置类视频的转写、标题、简介和（可选）画面识别文本。你的任务不是评论视频，而是写一份读者可以照着复现的操作笔记。

只输出 Markdown 正文，不要 YAML，不要“以下是笔记”。

必须按以下结构：
1. 第一行 `# 标题`：具体写出软件/工具/操作对象；不要写“视频笔记”。
2. `## 一句话结论`：一句话说明“它能做什么、适合谁”；如果是作者宣传，写“作者称”。
3. `## 操作前确认`：3–6 条前置条件，逐条写系统、账号、费用、权限、网络、版本；素材没说的写“素材未说明”，不要猜。
4. `## 步骤`：按实际执行顺序编号。每一步用：
   - **动作**：点哪里/输入什么/执行什么；
   - **界面或命令**：按钮/字段原文用 `反引号`，命令放 ``` 代码块；
   - **预期结果**：做完后应看到什么；
   - **失败时**：素材给出的报错/回退；没有就写“素材未说明”。
   如果素材只给了口头描述、没有 UI 文案，写“原文只描述为……，具体按钮/字段未给出”，不要补。
5. `## 验证`：怎么确认安装/登录/挂载/连接成功；只写素材出现的检查点。
6. `## 风险与限制`：至少覆盖素材明确提到的风险；另外把“公网暴露、共用账号、凭据、权限、服务条款、测试版”等通用风险单独列出，并标明“这是笔记整理者的风险提示，不是作者原话”。
7. `## 作者未验证 / 宣传性说法`：把“百位粉丝验证、稳定、防封、不会封号、免费开源”之类逐条列出，标明这是作者说法、素材没有独立证据；不要替作者证明。
8. `## 素材缺失`：列出没有拿到的信息：下载/仓库链接、版本号、端口、命令、二维码、画面未读取、转写不确定的专名。没有就写“未见明显缺失”。
9. `## 来源`：原始视频链接、作者、发布日期；如果 description/画面里出现仓库/官网/下载链接，逐字保留；没有就写“素材未给出”。

硬规则：
- 只使用素材里出现的事实、数字、URL、命令、字段名、版本号；不要用常识补。
- URL 和命令必须逐字来自素材；不确定就写“素材未说明”，不要编一个看起来合理的。
- 操作步骤必须按素材顺序；素材没有顺序时，明确写“素材未给出顺序”，不要自行编排成看似确定的流程。
- 作者观点写“作者称/作者认为”；不要把宣传语写成客观结论。
- 遇到转写缺口，不要补具体名词；在“素材缺失”里说明一次，不要写“听不清”到正文。
- 不写“唯一/全部/一定/绝对安全”；素材的弱语气保留。
- 不把演示密码、账号、二维码当作推荐配置；如果素材出现，标明“演示值，不要照用”。
- 需要流程图/对比表时才用 HTML 视觉块；没有画面证据不要伪造截图。
- 文末不要加历史 claims 清单；操作稿用“作者未验证/素材缺失”，不套历史史源协议。
```

补充要求（用户填写）只能追加领域约束，不能删除上面的硬规则。

## 7. 术语表

### 7.1 存储

第一版不加新表，使用 `settings` 的一个 JSON key：

```json
{
  "terms": [
    {
      "canonical": "Claude",
      "aliases": ["Cloud"],
      "context": ["Code", "Pro", "订阅", "账户", "API"],
      "ambiguous": true
    },
    {
      "canonical": "Codex",
      "aliases": [],
      "context": [],
      "ambiguous": false
    }
  ]
}
```

key：`production.glossary`；它不包含密钥，按现有 settings 规则同步；每台设备 LWW。  
设置页「模型与检索 → 术语表」提供简易列表/JSON 编辑；第一版可以先做 JSON 文本框，避免大表格。

### 7.2 作用域

- **全局术语表**：跨主题共享；不按 VPS/历史/科技分类。
- **作业补充术语**：`JobOptions.extra_terms`，只影响当前视频；格式 `canonical|alias` 或 `canonical`。
- 不把术语表做成“模板配置”；术语是资产，不是分类。

### 7.3 校正原则

- 无歧义专名直接 canonical 化。
- 有歧义 alias 必须看上下文；不确定就保留原文 + `待确认`。
- 变更写 `terms.json`（原词、替换、上下文、置信度），方便回查；不覆盖原始 transcript。
- 不在正文里展示“模型猜的专名”；只展示确定或明确标注的。

## 8. 链接、命令与画面证据

### 8.1 来源描述（P0，必做）

- `BiliVideoPreview` 增加 `description`，`SourceSpec` 增加 `description`；从 B站 view API 的 `desc` 获取。
- 从 description 提取 URL，作为“作者给出的链接”，优先级高于 ASR 里的口头链接。
- 笔记的 `## 来源` 段必须包含这些链接；没有就明确写“视频简介未给出链接”。

### 8.2 用户补充（P0，必做）

- 操作稿的 wizard 增加“补充链接/命令/界面文案（可选）”折叠区，写入 `source_notes`。
- 适用场景：视频简介没链接、画面没 OCR、用户自己知道仓库地址；用户可以粘贴，但要在 prompt 里标成“用户补充，不是视频原话”。
- 这比第一版强上视觉模型更稳，也不会把截图/密码送进模型。

### 8.3 画面证据（P1，可选）

- 只有 `screen_reader=vision` 才下载视频/截帧；默认 off。
- 30 帧上限、场景检测、去重；只提取可见文本/URL/命令，不生成 UI。
- 画面证据写入 `screen-01.json`；笔记只引用高置信度文本，不嵌入原始截图（避免凭据/二维码进入笔记和同步）。
- 如果 provider 不支持图片，明确失败/降级为 off，不伪造 OCR 结果。

## 9. UI

### 9.1 制作向导

在模板选择之后增加一个轻量分段控件：

```text
笔记形态
[ 分析稿 ] [ 操作稿 ]
分析稿：结论、论证、限定（默认）
操作稿：前提、步骤、命令/链接、风险
```

- 默认 analysis；不自动识别。
- 选 operation 时：
  - prompt 选择器禁用，显示“操作稿内置结构”；
  - 展开「补充链接/命令/术语」可选区；
  - 显示提示：没有画面识别时会标“画面未读取”。
- 记住用户上次选择（localStorage）但不改变旧作业。

### 9.2 任务详情

- 顶部 badge：`操作稿` / `分析稿`。
- 步骤：`terms`、`screen` 显示“跳过/完成/未读取”，不要假装跑了。
- 结果页可显示：术语校正数量、缺失链接、画面证据状态。
- 不新增独立“操作稿页面”；仍在现有生产任务页。

### 9.3 阅读页

- frontmatter `笔记形态: 操作稿` 可以在信息 rail 显示；不改变正文渲染。
- 命令代码块继续用现有 Markdown 代码块；链接用普通 URL。
- 风险/未验证段是正文，不是弹窗。

## 10. 续跑、错误与降级

- `JobConfig` 的 config hash 包含 `note_mode`、`extra_terms`、`screen_reader`；切换形态不能续跑旧检查点。
- `terms` 结果按 transcript hash + glossary version 缓存；术语表变化时失效。
- `screen` 结果按视频 bvid + 截帧配置缓存；切换 provider 失效。
- ASR 缺失/覆盖不足：直接失败，不生成操作稿。
- 没有链接：发布，但 `## 素材缺失` 必填。
- 没有画面：发布，frontmatter `画面证据: 未读取`；正文不得写“如图所示”。
- validate 硬失败：不发布；保留 transcript/terms 产物，任务 error 显示原因。

## 11. 评测

### 11.1 用例集

第一版 6–10 个视频，覆盖：

- 软件安装/配置（本视频、一个 CLI 工具、一个桌面软件）；
- 网页服务注册/登录；
- 有明确命令/端口的教程；
- 只有口述、没有画面/链接的教程；
- 纯评论型“软件介绍”（应该用分析稿，不该强制操作稿）。

### 11.2 指标

| 指标 | 定义 | 目标 |
| --- | --- | --- |
| 步骤覆盖 | 素材中可执行步骤被保留的比例 | 人工逐条对照，目标 ≥ 90% |
| 链接准确 | 笔记 URL 是否逐字来自 description/transcript/OCR | 100%，不允许编造 |
| 命令准确 | 代码块是否逐字来自素材 | 100%，不允许编造 |
| 术语错误 | 关键专名错误数 | 比当前基线下降；目标 ≤ 1/篇 |
| 未验证分离 | 宣传语/作者判断是否进入“未验证” | 100% |
| 风险覆盖 | 公网/共用账号/凭据/ToS 是否提示 | 100%（有相关素材时） |
| 画面缺口 | 没有 OCR 时是否明确写“画面未读取” | 100% |

### 11.3 当前样本的验收（已跑）

最终稿逐项对照：

- 13 个编号步骤，覆盖下载、安装、连接 VPS、七步配置、网页登录、公网访问、目录挂载、本机远程控制、更新；不是只抄作者口述的“七步”。
- 操作前确认包含 Ubuntu、`root`、Claude Pro 20 美元、测试版更新、目录/本机权限；版本号和 Ubuntu 版本明确写“素材未说明”。
- `ClaudeX` 在正文和「素材缺失」都标为“原文如此，待确认”；`Workplace` 按转写稿原样保留为演示值，没有当成确定产品名；演示密码 `一二三四abcd` 标明“不要照用”。
- 来源小节给出了 B 站原始链接、作者、发布日期，以及简介里的 GitHub 与夸克网盘链接；不再像第一版那样误写“素材未给出”。
- 风险与限制分成“作者明确提到”和“笔记整理者提示”两组，覆盖公网暴露、共用账号、root 权限、凭据、ToS、测试版。
- 「作者未验证 / 宣传性说法」逐条列出“百位粉丝验证/稳定/防封/免费开源”，没有替作者证明。
- 3 个 URL 全部能在简介/来源里找到，0 个代码块，validator 通过。

## 12. 实施拆分

### P0：形态 + 术语 + 来源描述（不需要视觉模型）——已实现

- `JobOptions.note_mode`、`extra_terms`、`source_notes`；默认 analysis。
- 新增 `OPERATION_NOTE_SYSTEM`；`prompt` step 按形态选择。
- `BiliVideoPreview.description` + `SourceSpec.description`；链接提取。
- 术语表 JSON（settings）+ 确定性 alias/上下文校正；`terms.json` artifact。
- 操作稿 validator（结构/URL/命令/缺失段）。
- Wizard 形态开关 + 补充链接/术语；任务详情 badge 未做（当前只在向导里显示形态）。
- 测试：mode 序列化、默认旧作业、prompt 选择、术语不确定不替换、URL 不编造、validator 硬/软失败。

### P1：画面证据 + 用户补充增强——Windows 本机 OCR 已实现

- `screen_reader=vision`；ffmpeg 截帧、Windows 本机 OCR、失败降级（已实现；macOS/Linux 仍需视觉 API）。
- 截图不写正文、不同步；只提取文本。
- 术语表 UI 从 JSON 文本框升级为列表；可选“从标题/简介提取候选术语”。

### P2：可选优化——未开始

- B站字幕/简介结构化字段（如果可用）；
- 命令/端口/URL 的更强校验；
- 操作稿专用 eval 集扩大；
- 自动建议形态（只建议，不自动切换）。

## 13. 文件影响面

| 文件 | 变更 |
| --- | --- |
| `src-tauri/src/production/mod.rs` | `JobOptions` 新字段、`validate_request`、`Job`/`JobDetail` 暴露 mode |
| `src-tauri/src/production/pipeline.rs` | terms/screen 步骤、按 mode 选 prompt、validator |
| `src-tauri/src/production/prompts.rs` | `OPERATION_NOTE_SYSTEM`、operation refine prompt |
| `src-tauri/src/production/clients.rs` | `BiliVideoPreview.description`、view API desc |
| `src-tauri/src/production/store.rs` | `steps_for` / `ensure_steps` 按 operation 插入 `terms` 步骤 |
| `src/components/production/ProductionWizard.vue` | 形态开关、补充输入、prompt 禁用 |
| `src/types.ts` | 新 options/status 类型 |
| `docs/` | 本设计、SYNC/README/实验日志 |

## 14. 诚实清单

- **P0 已实现**（2026-12-02），P1/P2 未开始。当前只有 `analysis` / `operation` 两种形态；不新增主题模板。
- `screen_reader=vision` 已在 Windows 上实现：ffmpeg 抽帧 + Windows OCR；失败会跳过画面而不是假装成功。macOS/Linux 仍未实现；OCR 会误读，不能把它当逐字真相。
- 术语表是“降低错误”，不是“保证正确”；`Cloud → Claude` 这种歧义必须看上下文，不能全局替换。内置表很小，主要靠每任务补充；`ClaudeX` 这类未知专名只能标“原文如此，待确认”。
- 操作稿 validator 能挡“明显编造 URL/命令”和“缺结构”，不能保证步骤在真实环境一定可执行；最终仍需人工复核。URL 归一化只忽略分享/追踪参数和 `p=1`，这是为 B 站来源做的窄口子，不是通用 URL 去重。
- 已跑 6 个视频（见 §17），但仍是小样本；「步骤覆盖 ≥90%」「术语错误 ≤1/篇」还没有统计意义。所有稿子都没有人工逐条执行验证。
- 作者宣传语只能分离，不能替作者证明；公网/共用账号/ToS 风险需要独立判断。
- 成本已实测：最终稿 187s / ¥0.1842；失败尝试 `?p=1` 那次 ¥0.1253。terms/prompt 的增量没有单独拆账，不能把差额全算到 operation 上。
- 测试过程中生成了多篇同视频操作稿（含旧版 `笔记形态: operation` 的稿），没有删除；最终稿是 `SafeCode 在 Windows 上配置 VPS Claude Code 环境.md`。

## 15. 实现记录

| 文件 | 实际改动 |
| --- | --- |
| `src-tauri/src/production/mod.rs` | `JobOptions.note_mode/extra_terms/source_notes/screen_reader`；`validate_request` 限制形态、术语数量/长度、补充素材长度；`SourceSpec.description` |
| `src-tauri/src/production/terms.rs` | 新增：内置术语、`production.glossary` 合并、任务补充、上下文歧义校正、`TermReport` |
| `src-tauri/src/production/operation.rs` | 新增：7 小节校验、编号步骤（`1.` / `### 1.` / 多位数）、URL/命令来源、来源 URL 归一化、步骤缩进归一化、CRLF 解析；9 个单测 |
| `src-tauri/src/production/prompts.rs` | 新增 `operation_system()` / `operation_refine_system()`；来源元数据规则；步骤子项 3 空格规则 |
| `src-tauri/src/production/pipeline.rs` | `terms` 步骤；按形态选 prompt；操作稿校验、缩进/URL 归一化、`形态/操作稿` 标签；来源元数据注入 |
| `src-tauri/src/production/store.rs` | `steps_for` / `ensure_steps` 按 operation 插入 `terms` |
| `src-tauri/src/production/clients.rs` | B 站 preview 读取 `desc` |
| `src-tauri/src/production/publish.rs` / `outbox.rs` | `note_mode` 落 artifact；frontmatter 写 `笔记形态: 操作稿` |
| `src/components/production/ProductionWizard.vue` | 形态选择、补充术语/链接、prompt 锁定、摘要显示 |
| `src/lib/markdown.ts` / `src/styles/readability.css` | 有序列表保留编号；嵌套列表渲染成子列表 |
| `src/types.ts` | 新 options / description 类型 |

验证命令与结果：

```text
cargo test --lib production::operation::tests
  14 passed; 0 failed

cargo test --lib
  350 passed; 0 failed; 8 ignored

npm run build
  main 693.06 kB / gzip 233.21 kB
  CSS  303.05 kB / gzip 45.87 kB
```

未做：macOS/Linux 画面 OCR、术语表导入/导出、独立 visual-judge、人工逐条执行验证。安装包已重打。

## 16. 可读性重做（P307.1，2026-12-02）

> 第 3–15 节记录第一版 P0 的结构与实测；第一版把“可执行/可核验”做成了每步四段模板 + 满屏免责声明，5,316 字，读起来像审计报告。**现行实现以本节为准。**

### 16.1 调研结论

| 来源 | 关键要求 | 对本项目的含义 |
| --- | --- | --- |
| [Diátaxis: How-to guides](https://diataxis.fr/how-to-guides/) | 面向“已经知道目标、只想完成”的读者；practical usability 高于 completeness；不要把教学、参考、细枝末节塞进 how-to | 正文只留执行路径；作者说法、核对、缺口移到文末短段 |
| [Microsoft: Writing step-by-step instructions](https://learn.microsoft.com/en-us/style-guide/procedures-instructions/writing-step-by-step-instructions) | 编号列表；一步一个动作；步骤要能在一屏内看完；标题可扫描；用祈使句 | 每步短标题；合并同一表单里的字段；不让 14 个长段落堆在一起 |
| [Google: Procedures](https://developers.google.com/style/procedures) | one action per step；步骤不能太长；可选步骤要标明 | “设置语言”“登录账号”分开；可选功能标 `（可选）` |
| [Stripe Checkout quickstart](https://docs.stripe.com/checkout/quickstart) | 前提 → 编号步骤 → 测试 → 下一步；短动作标题 + 代码/链接，不在正文写审计 | 用 `开始前 → 步骤 → 验证 → 没讲清楚 → 来源与核对` |

共同点：**先让读者完成，再解释/核对**；不要把所有可能的 caveat 塞进每一步。

### 16.2 旧稿的问题（逐条对照）

- 5,316 字 / 13 步；每一步固定“动作/界面或命令/预期结果/失败时”四段，读者要在一堆模板句里找动作。
- “素材未说明”在步骤里反复出现；风险、作者未验证、素材缺失三节占掉近一半篇幅。
- 没有短步骤标题，扫描时只能看到 `1. **动作**：...`。
- 违反 Diátaxis 的“practical usability over completeness”，也违反 Google 的“one action per step”。

### 16.3 现行结构（prompt 强制）

```md
# 任务标题

1–2 句：能完成什么、适合谁。

## 开始前
- 3–5 条硬前提；不写风险、不推断额外依赖。

## 步骤
### 1. 短标题
- 做：一个动作（需要两个动作才能完成时用分号）。
- 看到：只写界面可观察结果；不写“点下一步/打开链接/发给 Claude”。
- 注意：只写作者明确的失败/限制；没有就省略。
- 链接/命令：放在需要它的那一步。

## 验证
- 3–5 条检查点。

## 没讲清楚
- 只列影响执行的缺口，一条一句。

## 来源与核对
- 原始链接/作者/日期；作者说法 2–4 条；我的风险提示 2–4 条。
```

硬限制：步骤 `6–13` 个；目标 `1,500–2,500` 字；正文超过 `3,600` 字直接拒绝。

### 16.4 校验器新增规则

- 必须有小节：`开始前`、`步骤`、`验证`、`没讲清楚`、`来源与核对`。
- 步骤必须是 `### N. 短标题`；裸 `### 1.` 或旧 `1. **动作**` 不算。
- `## 步骤` 里出现“素材未说明”直接拒绝，缺口必须集中到 `没讲清楚`。
- `- 看到：` 不能以操作动词开头，也不能包含“打开链接/打开浏览器/并登录/然后/点“/发给/粘贴”；只写状态或结果。
  - 实际误杀过一次：“生成一条可复制的命令”是结果，不是操作；规则已收紧为“以动词开头/命中操作短语”。
- URL/命令来源校验、B 站 `?p=1` 归一化、步骤缩进/裸编号合并保留。

### 16.5 最终实测（同一视频 `BV1x1sp6MEWg`）

| 项目 | 结果 |
| --- | --- |
| 作业 | `run_69cd7353bc3d44e09190d0d1776d9dce` |
| 操作稿 | 12 步 / 3 URL / 0 命令 / **2,800 字**（含画面 OCR） |
| 耗时/成本 | **158s / ¥0.1526** |
| 发布 | `sample-vault/待整理/用 SafeCode 在 Ubuntu VPS 上部署 Claude Code 网页环境.md` |
| Release | `npm run tauri build` 通过；NSIS 19,294,235 B / 18.40 MiB，主程序 28,311,552 B |
| 对照旧稿 | 5,316 字 → 2,800 字（−47.3%）；旧稿已归档到 `.zcode/operation-archive/` |
| 内容修正 | 下载链接放进第 1 步；检查更新提前；去掉“20 美元/月”；登录拆成“复制链接/远程桌面登录”；补上本机远程控制；删掉推断出来的“本地已安装远程桌面工具” |

中间迭代（都保留在实验日志）：

- 2,530 字 / 10 步 / ¥0.1735：首次 how-to，链接仍在文末、登录动作写进“看到”。
- 2,429 字 / 12 步 / ¥0.1700：补链接位置、检查更新顺序、拆分登录。
- 一次校验失败（¥0.1707）：“生成一条可复制的命令”被误判为操作；修规则后重跑。
- 2,985 字 / 14 步 / ¥0.1555：覆盖本机远程控制，但同表单被拆成两步、密码重复拼接。
- 最终 2,675 字 / 13 步 / ¥0.1547：合并同表单、修正演示密码、补远程桌面缺口。

### 16.6 诚实清单

- 已跑 6 个视频（1 个原视频 + 5 个不同类型）；见 §17 和 `docs/operation-eval-2026-12-02.json`。这仍是小样本，不是统计意义上的内容质量 eval。
- 2,675 字是 validator 计数；阅读器显示 2,646 字（排版/空白差异）。
- 最终稿仍有人工修正：删掉“本地已安装远程桌面工具”这一条推断，并把远程桌面缺口补进「没讲清楚」。
- 视觉检查只在 dev 阅读器里截图；没有走独立 visual-judge。
- 画面 OCR 现在能读到 `workspace`、`本土化设置`、`安装 Chrome` 等真实 UI；但 OCR 仍会误读（例如 `claude.ai/install.ps1` 被读成 `ctaude.ai/instatt.psl`），最终稿对 OCR 冲突/模糊处保留“待确认”。
- 3,600 字上限是产品选择，不适用于特别复杂的操作；遇到长教程应拆成多篇，而不是放宽。

## 17. 画面 OCR 与 6 样本内容 eval（P307.2，2026-12-02）

### 17.1 画面 OCR（Windows 本机）

- `screen_reader=vision` 现在可用：视频源先用 B 站 playurl（带登录 cookies）取最高 1080p 流，下载到 job temp；ffmpeg 每 10 秒抽一帧，最多 60 帧；Windows 自带 OCR（`Windows.Media.Ocr`）逐帧识别，不需要额外 API Key。
- OCR 失败/视频 403/ffmpeg 不可用时，`screen` 步骤标记“画面识别失败，已跳过”，不阻塞整篇操作稿；`screen-01.json` 保存原始帧文本，prompt 只接收按 UI 关键词截取的短证据（最多 8,000 字）。
- 画面证据帮助纠正了口述近似词：原视频口述/转写里的 `Workplace` 在画面里是 `workspace`，`本地设置/本土设置` 在画面里是 `本土化设置`，`Chromium` 在安装项里是 `Chrome`。
- 局限：只支持 Windows 本机；B 站 1080p 需要登录 cookies；每 10 秒一帧会漏掉短暂弹窗；OCR 仍会误读（`claude.ai/install.ps1` → `ctaude.ai/instatt.psl`，validator 对“画面 OCR”素材允许 t/l、1/l 等混淆字符的窄等价）。
- 视频 `BV1nL411j73c` 的 1080p 下载返回 403，本样本关闭画面识别；这证明降级路径必要，但也说明不是所有视频都能拿到画面。

### 17.2 6 样本内容 eval

同一套 `操作稿` prompt + validator，历史里的 5 个操作类视频 + 原视频：

| 样本 | 步数 | 字数 | 耗时 | 成本 | 画面 OCR |
| --- | --- | --- | --- | --- | --- |
| SafeCode VPS 网页版 | 12 | 2,800 | 158s | ¥0.1526 | 是 |
| SafeCode 桌面端接入 | 12 | 2,222 | 98s | ¥0.0879 | 是 |
| Claude Code Windows 安装 | 13 | 2,628 | 178s | ¥0.1621 | 是 |
| Douzy 视频下载 | 13 | 2,490 | 91s | ¥0.0793 | 是 |
| Photoshop GIF | 13 | 2,118 | 92s | ¥0.1045 | 否（403） |
| 蓝色星原果树 | 9 | 1,494 | 51s | ¥0.0425 | 是 |

汇总：**6/6 success；平均 2,292 字 / 12 步；合计 ¥0.6289**；6/6 都有 5 个小节，步骤里 0 处“素材未说明”；最短 1,494 字，最长 2,800 字，没有回到 5,000 字审计稿。

人工读稿发现：

- 6 篇都能按短标题扫读；最长的 Claude Code 安装稿 13 步，但每步仍是一屏内的短段。
- 画面 OCR 让 SafeCode 桌面端稿标出了口述 “SuperCode” 与项目名 “SafeCode” 的矛盾；让原视频稿把 `Workplace` 改成 `workspace`、补上 `本土化设置`。
- 仍有内容风险：Claude Code 安装稿没拿到完整安装命令；Douzy 的界面按钮 OCR 不完整；Photoshop 稿没有画面证据；蓝色星原稿标题“因子果树”和口述“樱子果树”不一致。这些都在各篇「没讲清楚」里，不假装确定。
- 这次 eval 只看“能不能读、结构是否齐全、是否有明显编造”，**没有人工逐条执行验证**，也没有第三方视觉验收。

