# 本地 ASR 兜底（P262 / P263）

> 页边安装包不打包 ASR 模型；本机已单独安装 FunASR 本地服务（P263），页边只在主 ASR 失败/拒答时调用它。其他机器需要各自安装。

> **2026-12-16 重建**：原 `D:\Develop\yebian-asr`（FunASR + torch + 2GB ModelScope 缓存）已不在本机，8790 无监听，导致主 ASR 拒答后兜底失败。现重建为轻量版：`D:\Develop\yebian-asr\serve_local.py`（标准库 HTTP + `sherpa_onnx`），直接加载本地已有的 `D:\Develop\local-media-asr\src-tauri\models\paraformer-large\model.int8.onnx`（232 MB）与 `tokens.txt`，ffmpeg 解码，监听 `127.0.0.1:8790`，接口仍为 `/v1/audio/transcriptions`、`/health`、`/v1/models`。当前无标点模型（输出无标点）。旧 `D:\Develop\yebian-asr` 的 FunASR 步骤已不适用；以新目录 `README.md` 为准。2026-12-16 实测：模型加载约 1 秒，被 MiMo 拒答的缓存分段 `run_7c9279a1…/part-000.mp3` 0.91 秒转出 351 字；自启 `YebianASR.vbs` 已重新安装。

## 接入契约

服务只需实现一个接口：

```http
POST /v1/audio/transcriptions
Content-Type: multipart/form-data
```

字段：

- `file`：音频文件（页边会发 60 秒、16k、48kbps MP3 分段）
- `model`：页边设置里的本地模型名，可忽略
- `response_format=json`

返回：

```json
{ "text": "转写后的文本" }
```

可选：

- `GET /health` 返回 200
- 需要鉴权时接受 `Authorization: Bearer <本地 Key>`

## 页边设置

设置 → 语音识别 → **本地兜底（可选）**：

- 本地接口地址：本机已填 `http://127.0.0.1:8790/v1`
- 本地模型名：本机已填 `paraformer`
- 本地 Key：可空（本机留空）

留空接口地址 = 关闭兜底。主 ASR 的配置不变。

## 行为

- 主 ASR（当前是 MiMo）成功时，不会调用本地服务。
- 主 ASR 返回错误/内容拒答时，页边把**同一个音频分段**发给本地地址。
- 本地成功：任务继续，日志里有一条 `primary ASR failed, local fallback used`。
- 本地也失败：任务失败，错误里同时保留主 ASR 和本地兜底的失败原因，不会伪造正文。
- 只发送音频分段，不上传整篇笔记或 vault。

## 本机已安装（P263）

- 目录：`D:\Develop\yebian-asr`
- 运行时：Python 3.11.15 venv + FunASR 1.4.29 + torch 2.15.0 CPU
- 模型：`paraformer`（Paraformer-zh + FSMN-VAD + CT punc），ModelScope 缓存
- 监听：`127.0.0.1:8790`，不开放公网
- 自启：`%APPDATA%\Microsoft\Windows\Start Menu\Programs\Startup\YebianASR.vbs`，隐藏启动 `run.cmd`
- 启动器：`run.cmd` 调用 `serve_local.py`，直接用本地模型快照启动；不再走 `funasr-server --model paraformer`
- 健康检查：`curl http://127.0.0.1:8790/health`

### 2026-12-06：开机后兜底不可用（P368）

- **现象**：主 ASR 拒答后本地兜底报 `error sending request for url (http://127.0.0.1:8790/v1/audio/transcriptions)`，8790 无监听。
- **根因**：旧启动器是 `funasr-server --model paraformer`。它每次启动都会向 ModelScope 重新列目录；开机时代理 `127.0.0.1:7897` 还没起来，列目录失败，进程以 `model 'paraformer-zh' is not registered` 退出。模型其实早已缓存在 `~/.cache/modelscope/models/`，不是没配置。
- **修复**：新增 `D:\Develop\yebian-asr\serve_local.py`，用 `AutoModel` 直接指向三个本地快照（ASR / VAD / punc），保留 VAD 分段和标点，暴露同样的 `/v1/audio/transcriptions`、`/health`、`/v1/models`。`run.cmd` 改为启动这个脚本。
- **验证**：把 `HTTP(S)_PROXY` 指向无效端口 `127.0.0.1:1` 模拟断网，服务仍在 **~4 秒**内加载完模型（旧启动器此时会退出）；`GET /health` 返回 `{"status":"ok","device":"cpu","models_loaded":["paraformer"]}`；用模型自带 `asr_example.wav` 请求，**0.49s** 返回 `欢迎大家来到么哒社区进行体验。`（含标点）。随后通过 `YebianASR.vbs` 自启路径重启，8790 正常监听并再次转写成功。
- **边界**：本地模型路径写死在 `serve_local.py`，换机器或改缓存位置需要同步修改；模型升级后快照目录名可能变化。

实测：60 秒段 **3.159s / 376 字**；MiMo 稳定拒绝的 15 秒段 **0.701s / 88 字**；完整 1,418 秒视频 **89.566s / 8,582 字**（RTF 0.0632）。CPU 够用，暂未装 CUDA。

### 页边端到端验收（同一视频 3 次）

| 运行 | 状态 | 耗时 | 成本 | 转写 | 拒答行 | 本地 fallback | 笔记正文 |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | success | 283.877s | ¥0.3692 | 8,598 字 / 24 段 | 0 | 2 次 | 5,554 字 |
| 2 | success | 268.657s | ¥0.3441 | 8,604 字 / 24 段 | 0 | 1 次 | 5,205 字 |
| 3 | success | 253.671s | ¥0.3440 | 8,605 字 / 24 段 | 0 | 1 次 | 4,493 字 |

三次全部成功；首次 MiMo 第 1、9 段拒答由本地补，后两次只有第 1 段需要本地；笔记正文均无“听不清”。原始数据见 `docs/validation-local-asr-runs.json`。成本合计 **¥1.0573**（按任务账本估算）。

正式入库运行（`run_1198e22b83b248a6b4f7ea027574dc0d`）：**240.454s / ¥0.3498**，转写 **8,600 字 / 24 段 / 0 拒答行**，笔记 **3,794 字（索引口径）**、**1 条出处**、无广告、无“听不清”。笔记路径：

`历史/【老吏视角】读原始材料，看真实历史 (2).md`

3 篇验收测试稿已移出笔记库，临时备份在 `%TEMP%\yebian-validation-notes-20261128-192513`。这仍然不是长时间稳定性/CER 验收；正式稿和原稿并存，方便对照。

停止/启动：

```powershell
# 停止 8790 上的服务
$pid = (Get-NetTCPConnection -LocalPort 8790 -State Listen).OwningProcess
Stop-Process -Id $pid

# 重新启动（隐藏窗口）
wscript.exe "D:\Develop\yebian-asr\run-hidden.vbs"
```

## 成本

本地服务没有按量 API 费用，但页边当前仍按 MiMo 官方单价估算 ASR 成本，账本不会自动标成“本地 ¥0”。这是已知边界；需要精确成本时先看任务日志确认是否走了本地兜底。

## 其他机器

1. 推荐 FunASR `funasr-server --host 127.0.0.1 --port 8790 --model paraformer --device cpu`，自带 OpenAI 兼容接口；模型由 ModelScope 下载。
2. 如果改用 `faster-whisper`，需要自己包一层 `/v1/audio/transcriptions`；Windows GPU 要另装 CUDA 12 + cuDNN 9。
3. 先在 60 秒单段上测延迟和中文质量，再接页边；不要一上来跑整条 20 分钟视频。

页边仓库不包含模型文件、Python 环境或本地服务启动脚本；这些在本机目录中单独维护。
