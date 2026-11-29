# 本地 ASR 配置调研（2026-11-28）

> 目的：在用户本机提供可用的本地转写服务，作为 MiMo 拒答/失败时的兜底。**不采用** `D:\Develop\local-media-asr` 旧项目作为推荐依据；它只是一个 sherpa-onnx 原型，按用户要求视为废案。

## 先纠正之前的记录

2026-11-27 的 [INTEGRATION_RESEARCH.md](INTEGRATION_RESEARCH.md) 已经把离线 ASR 列为 P2，并推荐：

- 首选：`sherpa-onnx` / `whisper.cpp`
- 次选：`faster-whisper`
- 明确要求：先做 CER/RTF 基准、模型不塞安装包、按需下载并校验

当时的调研没有落成安装。现在本机没有一个按新方案跑起来的本地服务；旧 `local-media-asr` 虽有 sidecar/模型，但不作为本方案的依据。

## 本机条件（实测）

- CPU：Intel i9-14900KF，24 核 / 32 线程
- GPU：NVIDIA RTX 4080 SUPER，16 GB
- 内存：31.8 GB（当时空闲 14.1 GB）
- D 盘空闲：320.3 GB
- Python：3.12.10 + pip；另有 uv 管理的 3.11.15
- ffmpeg：可用

这台机器足够跑 Whisper large-v3/turbo 或 FunASR GPU；不需要把模型放服务器。

## 候选对比

GitHub 数据为 2026-11-28 API 读取；星数只代表活跃度，不代表中文准确率。

| 方案 | 版本 / star | 中文 | Windows/4080 | 服务化 | 判断 |
| --- | --- | --- | --- | --- | --- |
| **FunASR**（Paraformer / SenseVoice / Fun-ASR-Nano） | v1.4.29 / 21,154 | 中文专用；Paraformer 有 VAD+标点；SenseVoice 多语种；Nano 用 Qwen3 解码 | Python/ModelScope；CPU 可跑；GPU 需 PyTorch CUDA | **自带 OpenAI 兼容 `funasr-server`** | **默认推荐** |
| **faster-whisper** | v1.2.1 / 27,079 | Whisper large-v3/turbo 中文可用，专名/数字视音频而定 | Python/CTranslate2；GPU 需 CUDA 12 + cuDNN 9；Windows 要额外放 DLL | 无内置 HTTP，需要自己包 FastAPI | 精度备选 |
| **whisper.cpp** | v1.9.6 / 55,594 | Whisper 同源；CPU/GPU 原生 | 原生 C++；Windows GPU 需自己编 CUDA 版 | server 默认 `/inference`，要映射/包一层 `/v1/audio/transcriptions` | 原生/离线备选 |
| **sherpa-onnx** | v2.0.3 / 16,293 | SenseVoice/Paraformer；中文可用 | 原生/ONNX；CPU 很稳 | 需要自己搭 HTTP 或 sidecar | 旧项目路线，不优先 |
| **openai/whisper** | 113,630 | 原版参考实现 | Python + PyTorch，最慢 | 无服务 | 只做基线 |

## 推荐配置

### 默认：FunASR `funasr-server` + Paraformer-zh（CPU 先跑通）

理由：

1. 中文口播优先，Paraformer-zh 自带 VAD + CT 标点，返回可直接进入现有校对步骤。
2. 官方有 OpenAI 兼容 `POST /v1/audio/transcriptions`，页边 P262 已经按这个契约接入，不需要改 Rust。
3. 模型约 220M，ModelScope 下载对国内友好；CPU 就能跑，先不引入 CUDA/cuDNN 变量。
4. 先用 CPU 测 60 秒分段的 RTF；如果延迟不可接受，再切 `--device cuda` 或 Fun-ASR-Nano。

建议启动：

```powershell
py -3.11 -m venv D:\Develop\yebian-asr\.venv
D:\Develop\yebian-asr\.venv\Scripts\python.exe -m pip install -U funasr fastapi uvicorn python-multipart
D:\Develop\yebian-asr\.venv\Scripts\funasr-server.exe --host 127.0.0.1 --port 8790 --model paraformer --device cpu
```

页边设置：

- 本地接口地址：`http://127.0.0.1:8790/v1`
- 本地模型名：`paraformer`
- 本地 Key：留空

启动后先验证：

```powershell
curl.exe http://127.0.0.1:8790/health
curl.exe http://127.0.0.1:8790/v1/models
```

### 精度备选：faster-whisper large-v3-turbo

适合你更信 Whisper、且愿意装 CUDA 12 + cuDNN 9 的情况。`large-v3-turbo` 模型约 809M，4080 上余量充足；但没有自带 HTTP 服务，需要包一层 FastAPI，Windows 上 CUDA/cuDNN DLL 是主要摩擦。

### 不建议作为默认

- `whisper.cpp`：原生、成熟，但 Windows GPU 构建和 OpenAI 路径映射都要额外工作。
- `sherpa-onnx`：运行时成熟，但你已有项目是废案，重新搭服务不比 FunASR 省事。
- 原版 Whisper：慢，且没有服务化。

## 本机实测（2026-11-28）

已按推荐方案落地：

- 安装目录：`D:\Develop\yebian-asr`
- Python：3.11.15 venv
- FunASR：1.4.29，CPU 版 torch 2.15.0
- 模型：`paraformer`（Paraformer-zh + FSMN-VAD + CT punc）；模型缓存走 ModelScope
- 服务：`http://127.0.0.1:8790/v1`，只监听 loopback
- 自启：当前用户启动目录的 `YebianASR.vbs`，隐藏启动

实测结果：

| 样本 | 音频 | 延迟 | 结果 |
| --- | ---: | ---: | --- |
| `part-008.mp3` | 60.0s | **3.159s** | 376 字；人名、数字、压舱石等关键点正确 |
| `chunk-a.mp3` | 15.0s | **0.701s** | 88 字；MiMo 稳定拒绝的段被本地转出 |
| 完整视频 | 1,418s | **89.566s** | 8,582 字；RTF **0.0632** |

按实测延迟计算：60 秒段 RTF **0.0527**，15 秒段 RTF **0.0467**，完整视频 RTF **0.0632**（精确除法，不是厂商宣传）。CPU 已经够快，暂不需要 CUDA。

质量边界：15 秒段仍有个别专名/同音错误（例如游戏名、货运），会进入现有校对步骤；它不是逐字无误的 ground truth。完整视频开头是 B 站广告口播（易建联），不是视频正文。

### 页边端到端验收（同一视频 3 次）

| 运行 | 状态 | 耗时 | 成本 | 转写 | 拒答行 | 本地 fallback | 笔记正文 |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | success | 283.877s | ¥0.3692 | 8,598 字 / 24 段 | 0 | 2 次 | 5,554 字 |
| 2 | success | 268.657s | ¥0.3441 | 8,604 字 / 24 段 | 0 | 1 次 | 5,205 字 |
| 3 | success | 253.671s | ¥0.3440 | 8,605 字 / 24 段 | 0 | 1 次 | 4,493 字 |

三次任务全部 success；首次 MiMo 第 1、9 段拒答由本地补，后两次只有第 1 段需要本地。笔记正文均无“听不清”。原始数据见 `docs/validation-local-asr-runs.json`。

正式入库运行：`run_1198e22b83b248a6b4f7ea027574dc0d`，**240.454s / ¥0.3498**，转写 **8,600 字 / 24 段 / 0 拒答行**，笔记 **3,794 字（索引口径）**、1 条出处、无广告、无“听不清”；路径 `历史/【老吏视角】读原始材料，看真实历史 (2).md`。3 篇验收测试稿已移到 `%TEMP%\yebian-validation-notes-20261128-192513`。

**尚未测**：

- FunASR CUDA 路径
- faster-whisper large-v3-turbo 对照
- 与 MiMo 的人工 CER 对照（只做了可读性和缺失段覆盖检查）
- 长时间/并发/崩溃恢复；3 次重复不等于持续稳定性

FunASR 官方 README 声称其单二进制 SenseVoice 路线在中文上约比 whisper.cpp 低 3× CER；这是**项目自述，不是本机实测**，只能作为选型线索。

## 安全与边界

- `funasr-server` 默认没有认证/上传限制；只绑 `127.0.0.1`，不要开公网。
- 模型权重许可证与 FunASR 软件 MIT 是两件事，分发前要单独确认。
- 页边不打包 Python/模型；本地服务在 `D:\Develop\yebian-asr`，由当前用户启动目录自启。
- 本地兜底目前仍按 MiMo 官方单价估算 ASR 成本，账本不标本地 ¥0。
