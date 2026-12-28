# 第二桌面端与手机同步验收交接

更新时间：2026-12-28

适用对象：回家后在第二台 Windows 电脑上继续执行的 Codex 或人工验收者。

当前状态：服务端、第一桌面端和配对 APK 已完成升级；第二桌面端配置已自动化到验收脚本；真机 APK 安装、手机配对以及跨设备验收尚待执行。

## 0. 开始前必须知道

- **不要重新部署服务器，不要再次替换服务端 exe，不要执行 `create-vault`。**
- **不要覆盖 `C:\YebianSync\data`，不要删除或重置已有笔记库。**
- 第二桌面端通过公网 HTTPS 使用 `https://119.91.210.85`，不需要 VPN、SSH 或服务器地址以外的配置。
- 验收包内已有这次验收使用的 `sync-import.json`，`Configure-SecondDesktop.ps1` 会自动把同步配置写入第二桌面端；用户不需要手动复制 Token 或笔记库 ID。**验收包和其中的 `sync-import.json` 含有同步凭据，不要上传、转发或发给第三方**；脚本成功导入后会删除解压目录里的 `sync-import.json`，验收完成后也请删除原始 zip。
- 不要把 Token、完整笔记库 ID、连接码或设备凭证写入 Git、聊天、文档、报告或截图。
- 当前仓库可能包含用户未提交改动。不要提交、推送、回退或清理无关改动，除非用户明确要求。
- 本验收不需要安装项目依赖。第二桌面端优先使用验收包里的安装包和 APK；只有用户明确要求从源码复验时，才处理仓库工具链。

## 1. 已完成的升级事实

| 项目 | 当前事实 |
| --- | --- |
| 服务端地址 | `https://119.91.210.85` |
| 公网健康接口 | `https://119.91.210.85/v1/health` 返回 HTTP 200，包含 `device_pairing:1`、`groupferry_relay:1` |
| 服务端 exe | `C:\YebianSync\yebian-sync-server.exe`，SHA-256 `ACF8BFCCA5E1774BE74083C45A8F5091392CDFA5366DC5D097174511B5010FE5` |
| 服务端旧版备份 | `C:\YebianSync\yebian-sync-server.exe.bak-20261228-093103` |
| 服务端计划任务 | `YebianSync`、`YebianSyncCaddy`、`YebianSyncWatchdog`、`YebianSyncBackup` 已启用；备份任务 `LastTaskResult=0`，下次运行 03:30 |
| 服务器备份 | 最近快照 `C:\YebianSync\backups\20261228-091616`、`20261228-093139` |
| 离机备份 | 第一开发机 `D:\YebianSyncOffsite\20261228-091616`，SQLite 哈希与服务器一致，包含 2309 个 blob |
| 桌面安装包 | `文溯_0.1.0_x64-setup.exe`，SHA-256 `1579AE3B355446F672025373BAC04CF51628139530AE9B1E5629110B25A589ED` |
| 桌面端已验证 | 第一桌面端已覆盖安装并成功同步；状态正常、服务器可达、自动同步开启、1 分钟拉取、无上次错误 |
| 手机 APK | `wensu-reader-0.2.0-pairing-debug.apk`，SHA-256 `556A2A017D75E639556CFC4B19073D24B08D6F363878E529C996679E5BC7B3DA` |
| 自动测试 | 服务端 15 项通过；桌面端 `sync::tests` 28 项通过 |
| 临时 SSH 规则 | 腾讯云防火墙保留 `TCP 22 -> 36.20.114.22/32`，备注 `codex temp deploy 20261228`；仅运维使用，验收不需要它 |

## 2. 验收包内容

验收包位于 `D:\YebianAcceptanceKit\`，也可以复制整个目录或压缩包到第二台电脑：

- `README.md`：本文档副本
- `READY_PROMPT.txt`：可交给回家后 Codex 的提示词
- `sync-import.json`：本次验收的自动导入配置（敏感文件，导入成功后自动删除）
- `artifacts\文溯_0.1.0_x64-setup.exe`：Windows 桌面安装包
- `artifacts\wensu-reader-0.2.0-pairing-debug.apk`：手机配对 APK
- `tools\Check-SyncPrereqs.ps1`：只读环境与服务预检脚本
- `tools\Configure-SecondDesktop.ps1`：第二桌面端自动安装、空笔记库初始化和同步配置导入脚本
- `tools\sqlite3.exe`：便携只读/配置使用的 SQLite 3.55.0 命令行工具
- `docs\SYNC_HANDOFF.md`：总上线清单与已知边界
- `docs\SYNC_DESIGN.md`：同步协议与同步范围
- `docs\MOBILE.md`：手机配对与限制
- `SHA256SUMS.txt`：验收包文件校验值

## 3. 第二桌面端操作顺序

### 3.1 预检

在第二台电脑打开 PowerShell，先运行为只读检查脚本：

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File D:\YebianAcceptanceKit\tools\Check-SyncPrereqs.ps1
```

脚本只检查网络健康、安装包哈希、安装状态、`yebian.sqlite` 是否存在以及 ADB 是否发现手机；不会打印 Token 或笔记库 ID。

### 3.2 一键自动配置第二桌面端

直接运行自动配置脚本：

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File D:\YebianAcceptanceKit\tools\Configure-SecondDesktop.ps1
```

脚本会按以下顺序处理：

1. 如果尚未安装文溯，静默安装验收包里的桌面安装包。
2. 首次启动应用以初始化 `%APPDATA%\com.yebian.notes\yebian.sqlite`，然后关闭应用。
3. 创建空笔记库目录：若存在 `D:\` 则使用 `D:\Notes\YebianSyncVault`，否则使用 `C:\Users\Public\Documents\YebianSyncVault`。
4. 从验收包的 `sync-import.json` 自动写入服务器地址、笔记库 ID 和 Token，开启自动同步，拉取间隔设为 1 分钟。
5. 校验写入结果并删除解压目录里的 `sync-import.json`。

安全保护：

- 如果第二台电脑已经配置了不同的同步目标，脚本会拒绝覆盖并退出。
- 如果已有旧笔记库包含文件或数据库里有用户数据，脚本会拒绝自动改绑；这时停止并向用户报告，不要强制覆盖。
- 脚本输出只包含长度、游标、路径和状态，不包含 Token 或完整笔记库 ID。
- 脚本成功后，请删除原始 `D:\YebianAcceptanceKit.zip`；不要把验收包发给其他人。

### 3.3 启动并检查同步

1. 打开文溯，进入「设置 → 账号与连接 → 云同步」。
2. 确认界面显示「服务器可达」；点击「立即同步」。
3. 同步完成后记录：
   - 状态为「正常」
   - 上次同步时间为刚刚
   - 上次错误为空
   - 笔记、文件夹和图片已下载
   - 设备 ID 与第一桌面端不同
4. 不需要在设置里重新输入服务器地址、笔记库 ID 或 Token。

## 4. 跨设备验收清单

测试统一使用文件夹 `同步验收-20261228`，验收完成后删除并同步清理。

设备定义：

- **A**：第一桌面端（第一台已升级的 Windows 电脑）
- **B**：第二桌面端（回家后配置的 Windows 电脑）
- **P**：真机手机（华为 Mate 60 Pro 或实际使用手机）

如果 A 当前不在线，无法真实完成 A↔B 的项目，必须标记 `BLOCKED`，不要伪造通过；B↔P 和 B↔服务器的项目继续执行。

| 编号 | 验收项 | 操作与通过标准 |
| --- | --- | --- |
| 1 | 目录与空目录 | 在 A 建 `同步验收-20261228\子目录` 和空目录 `同步验收-空目录`；A、B 都同步后，B 上目录（包括空目录）存在。 |
| 2 | 笔记与图片 | 在 A 的测试目录放 Markdown、`Attachments\验收.png` 和测试白板/普通图片；A、B 同步后，B 的正文、目录和图片字节/显示一致。 |
| 3 | 图片修改与删除 | 在 B 替换图片并同步，A 得到新图；在 A 删除图片并同步，B 图片消失。 |
| 4 | 目录重命名/移动 | 在 A 重命名或移动测试目录；A、B 同步后，B 旧路径消失、新路径和内容存在。 |
| 5 | 删除笔记 | 在 A 删除测试 Markdown；A、B 同步后，B 文件消失。 |
| 6 | 删除非空文件夹 | 在 A 删除整个 `同步验收-20261228`；A、B 同步后，B 上的文件和目录消失。若 B 有并发修改，应按冲突保留策略处理。 |
| 7 | 删除后重建同路径 | A 快速删除并重建同一路径的笔记；A、B 同步后以最新内容收敛，不出现旧稿覆盖新稿或被误删。 |
| 8 | 并发冲突留档 | A、B 都断网修改同一篇测试笔记；先同步 A，再同步 B，再同步 A。确认两端最终收敛，失败方内容出现在 `vault\.yebian\conflicts\<时间戳>\<相对路径>` 或 `sync_conflicts` 中，没有被静默丢弃。 |
| 9 | 超过 64 MiB 文件保护 | 在 `Attachments` 放一个大于 64 MiB 的文件，确认不会上传，也不会导致远端已有同名文件被误判为删除；测试后移除。 |
| 10 | 自动同步与失败重试 | 断网修改一篇笔记，再联网，不点按钮，确认几秒后自动推送；远端变更在 1 分钟拉取间隔内出现。断开时显示上次错误并保留待同步状态，联网后自动恢复。 |
| 11 | 手机正文与标注 | 安装 APK P 并配对，确认测试笔记正文下载；开飞行模式仍能阅读、检索、标注；联网后自动同步，标注回到桌面端。 |
| 12 | 撤销手机 | 桌面端「已连接的手机」点撤销；手机再次同步失败并提示凭证失效；重新生成连接码后可重新配对。 |
| 13 | 最终清理 | 在桌面 A 删除测试文件夹并同步；A、B 确认无残留；手机重新同步后无测试文件夹（手机本身不展示文件夹结构时记录其可见范围）。测试图片的服务器 blob 可能因当前无 GC 留在磁盘，这是已知边界。 |

### 手机安装与配对

- 如果手机已通过 USB 调试授权：

```powershell
adb install -r D:\YebianAcceptanceKit\artifacts\wensu-reader-0.2.0-pairing-debug.apk
```

- 如果 `adb devices` 没有设备，可把 APK 拷贝到手机手动安装。
- 旧手机若已有待同步标注，先联网同步完再覆盖安装；如果签名不一致不能覆盖，不要直接卸载，先报告用户。
- 桌面端：设置 → 账号与连接 → 云同步 → 连接手机 → 生成连接码。
- 手机：打开文溯 → 设置 → 笔记库同步 → 输入 12 位一次性连接码 → 配对并下载。
- 连接码默认 5 分钟有效且只能使用一次；过期重新生成。不要记录进报告。
- 手机端当前只物化 Markdown 正文和标注，不展示文件夹结构，也不下载显示图片；图片和目录必须在 A/B 桌面端验收。

## 5. 故障和边界

- 第二桌面端同步异常时，先确认服务器地址为 `https://119.91.210.85`、Token 状态为「已保存」且输入框留空，再点「立即同步」。
- 检查本地错误：`%APPDATA%\com.yebian.notes\yebian.sqlite` 的 `sync_state.last_error`、`cursor`、`last_sync_at`（只读查询，不输出 Token 或完整笔记库 ID）。
- 如果出现冲突，记录冲突路径和 `sync_conflicts` 行数，不要手工删除冲突存档或覆盖用户笔记。
- 如果服务器健康接口 200 但同步失败，先判断是客户端/网络问题；不要在没有用户确认的情况下改服务器、防火墙或数据库。
- 不要执行 `create-vault`，不要用空库覆盖 `C:\YebianSync\data`。
- 已知边界：单文件上限 64 MiB；路径级 LWW 不是块级 CRDT；手机不显示文件夹和图片；无 blob GC；无端到端加密；vault Token 在桌面本地数据库中明文保存。

## 6. 验收报告

完成验收后，在第二台电脑生成报告，例如 `D:\YebianAcceptanceReport.md`，内容至少包括：

- 验收时间、Windows 版本、第二桌面端安装包 SHA-256
- 服务器 health 结果
- 第二桌面端同步状态：状态、服务器可达性、上次同步时间、是否无错误、本地笔记库路径
- 验收项 1–13 的 `PASS / FAIL / BLOCKED` 表格
- 每个 PASS 的简要证据（路径、操作、时间、界面状态或只读 SQLite 统计）
- 每个 FAIL/BLOCKED 的阻塞原因和下一步
- 手机型号、APK SHA-256、配对/离线/回传/撤销结果（若手机不可用则明确写 BLOCKED）
- 测试文件夹是否清理完成
- 不包含 Token、完整笔记库 ID、连接码、Authorization 头或截图中的敏感信息

## 7. 给回家后 Codex 的提示词

可直接复制 `D:\YebianAcceptanceKit\READY_PROMPT.txt`：

```text
你在这台 Windows 电脑上接手“文溯云同步第二桌面端与手机验收”。先阅读 D:\YebianAcceptanceKit\README.md（如果验收包在别的路径，用实际路径），依次运行 D:\YebianAcceptanceKit\tools\Check-SyncPrereqs.ps1 和 D:\YebianAcceptanceKit\tools\Configure-SecondDesktop.ps1。

服务端已经完成升级，不要重新部署服务器、不要替换服务端 exe、不要执行 create-vault、不要修改服务器数据或防火墙，也不要提交/推送/回退 Git 代码。验收包里的 sync-import.json 会自动导入同步配置，不需要我手动复制 Token；不要打印或写入 Token、完整笔记库 ID、连接码或 Authorization 头。如果自动配置脚本因为已有数据或不同同步目标而拒绝，立刻停下来告诉我，不要覆盖已有笔记库。

配置完成后打开文溯并手动同步一次，确认“状态正常、服务器可达、无上次错误”。然后执行 README 的 1-13 项验收：用“同步验收-20261228”测试目录，结合当前在线的第一桌面端和手机逐项记录 PASS/FAIL/BLOCKED；第一桌面端不在线时标 BLOCKED，手机未连接 adb 时提示我手动安装但不要伪造通过。最后清理测试文件夹，并把结果写入 D:\YebianAcceptanceReport.md，附上每项证据和未完成项，同时在成功后删除 D:\YebianAcceptanceKit.zip。
```
