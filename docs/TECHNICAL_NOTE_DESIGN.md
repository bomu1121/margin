# 技术笔记与本地画面证据（P308）

> 结论：技术向内容不再套“操作卡”模板，也不只是换一个提示词。它是独立模板 `tech-note`，和视频笔记、AI 成稿并列：有自己的步骤链、画面工具调用和 `类型: 技术笔记`，不把“技术笔记”藏在视频笔记的提示词下拉里。

## 1. 为什么不再强制操作卡

操作卡适合“照着点”的软件安装，不适合大部分技术视频：

- 技术讲解需要解释“是什么、为什么、边界在哪”，不是每步都有 `做/看到/注意`；
- 强制五段结构会把分析、选型、原理类内容压成表单；
- 用户实测反馈：固定模板产出的中文像审计报告，不如直接把校对稿交给模型写一篇技术文章。

因此新增独立模板 `tech-note`：

```text
来源 → 转写 → 画面识别 → 术语校正 → 校对 → Agent 成稿 → 入库
```

- 模板固定提示词 `TECHNICAL_NOTE`，向导不显示提示词下拉；成稿复用 `note_engine` 的 Rust Agent 循环（6 文件工具、多回合、note.md）；
- `screen` 是模板内置步骤，不需要用户另勾“读取画面 OCR”；
- 后端 `start()` 强制 `note_mode=analysis`、`prompt=技术笔记`、`screen_reader=vision`，前端不能把它降级成普通视频笔记；
- 发布 frontmatter 写 `类型: 技术笔记`；
- `operation` 模板保留，只服务纯步骤类教程；`video-note` 不再提供技术笔记提示词。

工具链隔离的意义：技术笔记必须经过画面工具链（场景检测 + OCR），普通视频笔记不会因为选了某个 prompt 就偷偷开始下载视频。

## 2. 技术笔记提示词契约

文件：`src-tauri/src/production/prompts.rs` 的 `TECHNICAL_NOTE`。

- 第一行 `# 标题`，下面 1–2 句说明对象、问题、适合谁；
- 结构由内容决定：操作类用编号步骤，解释类按概念/实现/边界，工具类按能力/限制；
- 每节自然段落，**不要求**“判断/依据”标签，也不强制 `做/看到/注意`；
- 最后用一小段「限制」收口（≤5 条），不另开“原文未说明/作者说法”审计节；
- 长度：3 分钟内 1,200–1,800 字；3–8 分钟 1,800–3,000 字；8 分钟以上最多 3,500 字；
- 只使用素材里的 URL、命令、字段、版本；不编造；
- 画面 OCR 只作辅助证据，模糊/冲突写“画面 OCR，待确认”。

校验：`operation::validate_technical()` 只检查转写标记、URL/命令来源和 8,000 字上限，不要求固定小节。

## 3. 画面证据：只在需要时做

转写出现以下线索才触发：

`这里 / 这边 / 这个界面 / 这个按钮 / 这个选项 / 如图所示 / 画面 / 点一下 / 点击 / 勾选 / 输入框 / 字段 / 菜单 / 二维码 / 图标 / 设置里 / 下载页 / 链接 / 端口 / 命令 / 版本号`

没有线索时，`screen` 步骤直接标记“未发现画面需求”，不下载视频、不 OCR。

### 3.1 本地链路

```text
B 站视频（带登录 cookies）
  → 下载 1080p 画面
  → PySceneDetect 0.7.3 检测场景，每个场景取 1 张代表帧
  → RapidOCR（onnxruntime，本地中文 UI OCR）
  → screen-01.json（时间戳 + 文本）
  → 按 UI 关键词截取短证据，最多 8,000 字
  → 技术笔记提示词
```

- `tools/video-evidence.py`：可单独运行的证据提取器；输入视频、输出 JSON。
- `tools/requirements-video.txt`：`scenedetect`、`rapidocr_onnxruntime`、`opencv-python-headless`。
- App 内嵌同一脚本；优先调用 `py -3.12`，不可用时回退原来的 `ffmpeg + Windows OCR`。
- 失败（视频 403、Python/依赖缺失、OCR 无字）不会阻塞成稿，`screen` 标记“失败，已跳过”。

### 3.2 为什么不用视觉 API

- 用户明确要求先不接需要 API Key 的方案；
- 本地 PySceneDetect + RapidOCR 已能读出按钮、字段、GitHub 项目描述和权限提示；
- 语义理解仍有限，但足够补“转写里没说、画面里写了”的 UI 文案；
- 以后可接 Gemini 原生视频 / Qwen2.5-VL，只作为语义层，不替换本地证据。

## 4. 收藏夹实测

选择标准：技术向、有界面/工具操作、时长 1–6 分钟，优先收藏夹而不是随手历史。

| 视频 | 时长 | 结果 | 耗时 | 成本 |
| --- | --- | --- | --- | --- |
| [Grok Bot 开源替代](https://www.bilibili.com/video/BV1W9sK6oErW/) | 77s | 2,478 字，多 Agent/模型/权限/接入分析 | 57s | ¥0.0396 |
| [Claude/Codex/Pi 同一个 IDE](https://www.bilibili.com/video/BV1khei64EFN/) | 250s | 3,354 字，按工作台/Worktree/GitHub/Linear 组织 | 127s | ¥0.1149 |
| [reverse-skill 逆向路由包](https://www.bilibili.com/video/BV1b2Hk6tEnt/) | 156s | 3,307 字，按选路/覆盖/工具索引/证据链组织 | 100s | ¥0.0661 |
| [一个人做游戏：10 个开源工具](https://www.bilibili.com/video/BV11D4j64Eh3/) | 347s | 3,632 字，按引擎/美术/声音/NPC 组织 | 305s | ¥0.1148 |

前三篇使用第一版技术提示词（仍带“判断：”），第四篇使用独立 `TECHNICAL_NOTE`，已经是自然文章结构。样本稿在 `sample-vault/开发测试/操作稿评估/`。

## 5. 复现

```bash
# 安装本地视频证据依赖
py -3.12 -m pip install -r tools/requirements-video.txt

# 单独提取一条视频
py -3.12 tools/video-evidence.py path/to/video.mp4 out/evidence.json

# 下载 B 站视频（需要 cookies）
py -3.12 -m yt_dlp --cookies .zcode/bili-cookies.txt \
  -f "bv*[height<=1080]+ba/b[height<=1080]" --merge-output-format mp4 \
  -o "out/%(id)s.%(ext)s" "https://www.bilibili.com/video/BVxxxx/"
```

App 内：制作台 → 视频笔记 → 第 2 步选「分析稿」→ 第 3 步提示词选「技术笔记」，勾选「读取画面 OCR」。

## 6. 诚实清单

- 本地 OCR 只读文字，不理解“这个界面在做什么”；语义判断仍靠笔记模型。
- RapidOCR 会误读，尤其小字、深色主题、二维码；冲突必须写“待确认”。
- 每场景一帧会漏掉短暂弹窗；PySceneDetect 的默认阈值也可能漏切。
- 347s 游戏工具链稿 3,632 字，略高于 3–8 分钟目标上限；提示词的长度约束不是硬校验。
- 收藏夹 4 个样本都是“项目介绍/工具选型”，不是安装教程；样例不能外推到所有技术视频。
- 没接 Gemini/Twelve Labs/Qwen-VL；没有人工逐条执行验证，也没有独立 visual-judge。
- Python 依赖不是安装包自带；目标机器没有 Python/RapidOCR 时会回退 Windows OCR，质量会下降。
- Release 已重打：NSIS 19,286,152 B / 18.39 MiB，主程序 28,344,832 B（未安装验收）。
