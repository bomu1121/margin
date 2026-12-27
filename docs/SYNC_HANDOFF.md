# 同步升级上线与设备接续全流程

更新时间：2026-12-28 00:30（UTC+08:00）

这是一份按顺序执行的上线清单，不是设计稿。目标顺序是：

1. 先升级服务器，确认新接口和旧数据都正常；
2. 再构建并升级桌面端；
3. 最后重新构建手机 APK、重新配对并做验收；
4. 以后换电脑、换手机或恢复服务器时，照本文对应章节做。

> 重要状态：2026-12-27 的本地同步升级代码已经写完并通过本地测试，但**还没有部署到服务器、没有打包进已安装的桌面端、也没有重新打 APK**。在完成本文第 3 节之前，线上旧服务/旧客户端仍不具备下文所述的完整删除、文件夹和图片同步保证。

## 0. 当前事实与结论

### 0.1 2026-12-28 本机复核结果

| 项目 | 当前事实 |
| --- | --- |
| 服务器 | 腾讯云轻量服务器 `lhins-mp0a9rl7`（Windows Server-AF6t，广州），公网 IP `119.91.210.85` |
| 公网 HTTPS | TCP 443 可达；`https://119.91.210.85/v1/health` 返回 HTTP 200，内容含 `"device_pairing":1`、`"groupferry_relay":1` |
| SSH | 从当前开发机访问 TCP 22 **超时**；到公司后先重测，可能因公司出口 IP 或云防火墙规则而不同 |
| 服务端拓扑 | 客户端 → Caddy 公网 80/443（Let's Encrypt IP 证书）→ `127.0.0.1:8787`（`yebian-sync-server.exe`） |
| 服务器数据 | `C:\YebianSync\data\sync.sqlite` 与 `C:\YebianSync\data\blobs\`；**已有真实笔记库，禁止重新 `create-vault`** |
| 当前桌面端配置 | 本机 `%APPDATA%\com.yebian.notes\yebian.sqlite` 的 `sync_state(id=1)` 已有 `https://119.91.210.85`、36 位笔记库 ID、64 位 Token、36 位设备 ID |
| SSH 私钥 | `%USERPROFILE%\.ssh\yebian_sync_deploy`（及 `.pub`），ED25519 指纹 `SHA256:Iwbb0PV1VZp4OfhwaarAAdCQw3Jo5iHToC89QhyCaMU yebian-sync-deploy`；当前**无私钥口令** |
| 服务端计划任务 | `YebianSync`、`YebianSyncCaddy`、`YebianSyncWatchdog`；备份任务应为 `YebianSyncBackup`，若缺失就按 3.4 注册 |
| 本地备份 | `C:\YebianSync\backups\`；`windows-backup.ps1` 实际只保留最近 **2** 份，旧 README 的“14 份”已纠正；必须另存离机备份 |
| 现有构建产物 | 都是旧的，不能用：`sync-server/target/release/yebian-sync-server.exe` 为 2026-11-10，旧 APK 为 2026-12-15，旧安装包为 2026-12-12/19；必须按本文重新构建 |
| 本机验证 | `npm run build` 通过；服务端 `cargo test` 15 项通过；桌面端 `cargo test --lib sync::tests` 28 项通过；`src-tauri` 完整测试仍有既有 Windows `TaskDialogIndirect` / `0xc0000139` 环境限制 |

### 0.2 这次升级解决什么

以下行为是**工作区里的新代码**已经实现并由测试覆盖的，部署上线后才会在真实设备生效：

- **删除笔记文件会同步**：`.md` 删除写入 `delete` op，其他设备未在本地修改该文件时会删除；如果本地有未同步修改，会保留本地内容并记录冲突，不静默丢失。
- **删除文件夹会同步**：空目录、文件夹重命名、移动、删除都会同步。删除非空本地文件夹时，会在同一批里删除其中的文件与目录；同路径从文件变成目录（或反过来）也会收敛。
- **图片会同步**：`png/jpg/jpeg/webp/gif/bmp/avif/svg` 作为 SHA-256 blob 同步，范围包括 `Attachments/` 和白板资源目录，以及普通文件夹里的图片；支持新增、替换、删除。
- **推送可靠性**：服务端整批校验并在一个 SQLite 事务里写入；客户端只有收到 2xx 且 `accepted` 包含本批全部 `op_id` 才提交本地 shadow，否则保留并重试。服务端同 `op_id` 重试幂等，同 `op_id` 不同内容整批拒绝。
- **Blob 完整性**：服务端和客户端都会校验 SHA-256；上传用临时文件、`sync_all`、原子改名，读取到损坏 blob 会报错或修复。
- **冲突不静默丢数据**：冲突记录进 `sync_conflicts`；文件冲突的失败方还会留存在 `vault/.yebian/conflicts/<时间戳>/<相对路径>`。
- **配置切换安全**：更换服务器地址或笔记库 ID 会重置游标/shadow/本地 blob 记录；仅更换 Token 或 URL 末尾斜杠不会误清空。

### 0.3 仍然存在的边界（必须知道）

- 单文件上限 **64 MiB**，没有分块上传；超限、不可读、符号链接不会上传，也不会被误判为远端删除。
- 不同步：PDF、音频、隐藏文件/目录（`.` 开头）、`.trash/`、`.yebian/`、`.git/`、`node_modules/`、`target/`、`.obsidian/`。
- 文件正文是**路径级 LWW**，不是块级 CRDT；两端同时改同一篇笔记时只自动保留一方，另一方在冲突存档和 `sync_conflicts` 中，当前没有冲突查看/合并界面。
- 远端删除目录但本机该目录非空且可能有未同步改动时，安全策略会保留本地内容并在下一轮重新发布，可能需要多轮同步才完全收敛；这是防误删设计。
- 同一 `normalized` 的事实若两端并发创建，可能各留一条本地事实，按 `normalized` 自动合并尚未实现。
- 手机端只消费/物化 Markdown 正文和标注；**手机不展示文件夹结构，也不下载显示图片**。图片/文件夹同步需要在第二个桌面端或测试中验证，不能拿手机不显示图片判断配对失败。
- 服务端是单机 SQLite + 本地 blob 目录，没有多副本、限流、blob 垃圾回收（删除文件后旧 blob 不会自动清理占用的磁盘）。
- 没有端到端加密；传输是 TLS，服务器磁盘上的数据库、正文和图片是明文。vault Token 服务端存哈希，但桌面端 `yebian.sqlite` 中存明文，需保护 Windows 账户和整机。
- 桌面端是多台电脑共用同一个长期 vault Token；手机通过一次性连接码获得独立设备 Token。任何拿到 vault Token 的人都能读写整个笔记库。

## 1. 出发前必须准备：凭据与代码

### 1.1 先把“密码管理器”理解成什么

密码管理器就是一个用主密码解锁的加密保险箱，例如 Bitwarden 或 KeePassXC。它保存网站密码、长 Token、私钥文件和安全备注。**主密码本身不要保存在同一台电脑的明文文件里**；需要把主密码和恢复码放在只有你能拿到的离线位置。以后换电脑时，先在新电脑登录/打开密码管理器，才拿得到下面的凭据。

在密码管理器里建一个安全条目，例如 `文溯云同步-生产`，保存以下 5 类信息：

1. **桌面端长期同步凭据**：服务器地址、笔记库 ID、Token（三个都要保存；这次不要把 Token 写进 Git、聊天、截图或文档）。
2. **SSH 私钥文件**：`%USERPROFILE%\.ssh\yebian_sync_deploy`，同时保存对应的 `.pub`；备注“当前无私钥口令”和指纹 `SHA256:Iwbb0PV1VZp4OfhwaarAAdCQw3Jo5iHToC89QhyCaMU`。把私钥作为密码管理器的文件附件保存，不要只复制到普通网盘。
3. **服务器登录信息**：`Administrator@119.91.210.85`，端口 `22`。
4. **腾讯云控制台账号**：能登录并管理实例 `lhins-mp0a9rl7` 的账号、二次验证方式。没有它就无法在 SSH 不通时放行 22 或打开网页远程终端。
5. **密码管理器自身的主密码/恢复码**：离线保存；丢了它，保险箱里的所有凭据都拿不回来。

如果还要从 GitHub 拉取或推送，请确认公司电脑有 GitHub 登录或可用的 GitHub SSH key；这次同步升级本身不要求新增 GitHub 密钥。

### 1.2 在当前电脑取出桌面端三个同步值

推荐用 DB Browser for SQLite 打开 `%APPDATA%\com.yebian.notes\yebian.sqlite`，在 `sync_state` 表查看 `id = 1` 这一行，把 `server_url`、`vault_id`、`token` 存入密码管理器。不要把整个数据库文件上传到网盘或聊天。

这台开发机没有安装 `sqlite3` 命令，需要用已安装的 Node.js 只读查询（只把结果抄进密码管理器，不要复制到聊天/Git）：

```powershell
node --no-warnings -e "const {DatabaseSync}=require('node:sqlite');const db=new DatabaseSync(process.env.APPDATA+'\\com.yebian.notes\\yebian.sqlite',{readOnly:true});console.log(db.prepare('SELECT server_url, vault_id, token FROM sync_state WHERE id=1').get());db.close()"
```

输出应包含 `server_url: 'https://119.91.210.85'`、36 位 `vault_id` 和 64 位 `token`；只把这三个值存进密码管理器，不要把输出发到聊天或提交到 Git。

`yebian.sqlite` 是包含全部用户数据的本地数据库，不是“配置文件”；不要把它拷到另一台电脑来当常规配置，它只适合整机备份/灾难恢复。

### 1.3 把当前工作区完整带到公司电脑

当前 `feat/native-production-facts-ui` 分支有很多**未提交改动**，包括同步升级、部署脚本和相关白板改动。不要只带某一个文件，也不要把白板/生产相关的现有改动丢掉。

**方式 A（若你明确允许提交推送，推荐）**：由你确认后提交并推送 `feat/native-production-facts-ui`，公司电脑再：

```powershell
git clone https://github.com/bomu1121/margin.git
cd margin
git fetch origin
git switch --track origin/feat/native-production-facts-ui
git pull --ff-only
```

**方式 B（不提交/不推送）**：把整个工作区打成压缩包，保留 `.git` 和未跟踪文件，排除依赖与构建缓存。当前电脑执行：

```powershell
$src = 'D:\Develop\margin'
$stage = 'D:\margin-handoff'
$zip = 'D:\margin-handoff.zip'
if (Test-Path -LiteralPath $stage) { Remove-Item -LiteralPath $stage -Recurse -Force }
robocopy $src $stage /E /XD "$src\node_modules" "$src\src-tauri\target" "$src\sync-server\target" "$src\dist" "$src\artifacts" "$src\android\.gradle" "$src\android\app\build" /NFL /NDL /NJH /NJS /NP
if ($LASTEXITCODE -ge 8) { throw "robocopy failed: $LASTEXITCODE" }
Compress-Archive -Path "$stage\*" -DestinationPath $zip -Force
```

用 U 盘或你信任的加密方式带到公司；不要放到公开链接。如果你改用 Git 覆盖工作区，确认 `.gitignore` 里的内容没有需要保留的本地配置。到公司后解压到例如 `D:\Develop\margin`。

## 2. 公司电脑环境恢复

先检查版本；已有完整开发环境可跳过安装，仍需执行环境变量和 `npm ci`。

```powershell
node -v
npm -v
rustc -V
cargo -V
git --version
java -version
adb version
```

要求：

- Windows 10/11 x64
- Node.js 22+（本机实测 `v22.23.2`），npm 10+（`10.9.8`）
- Rust/Cargo 1.96+（实测 `1.96.1`），MSVC 工具链
- Visual Studio Build Tools（MSVC + Windows SDK）、WebView2 Runtime、NASM（桌面 release 构建）
- JDK 21（实测 Microsoft OpenJDK `21.0.13.1`）
- Android SDK Platform 36、Build Tools 36、Platform Tools

公司电脑安装位置不同就改路径；当前机器的环境变量写法：

```powershell
$env:JAVA_HOME = "C:\Program Files\Microsoft\jdk-21.0.13.103-hotspot"
$env:ANDROID_SDK_ROOT = "$env:LOCALAPPDATA\Android\Sdk"
$env:ANDROID_HOME = $env:ANDROID_SDK_ROOT
```

如果不想让 Cargo 产物落在仓库目录，可以设置：

```powershell
$env:CARGO_TARGET_DIR = "D:\DevCache\cargo-target"
```

注意：设置了 `CARGO_TARGET_DIR` 后，服务端 exe 和桌面安装包要在 `$env:CARGO_TARGET_DIR\release\...` 下找，不要拿仓库里旧的 `target` 产物。仓库根目录执行：

```powershell
npm ci
```

## 3. 明天到公司按顺序执行

以下命令默认在仓库根目录 `D:\Develop\margin` 的 PowerShell 中执行。涉及服务器的命令如果 SSH 不通，就登录腾讯云控制台使用实例的网页远程终端（OrcaTerm/VNC），在远程终端里执行同样的 PowerShell 命令。

### 3.1 确认服务器和 SSH 可达

先测网络：

```powershell
Test-NetConnection 119.91.210.85 -Port 443 -InformationLevel Quiet
Test-NetConnection 119.91.210.85 -Port 22 -InformationLevel Quiet
curl.exe -sS --max-time 8 https://119.91.210.85/v1/health
```

预期：443 为 `True`，health 返回 HTTP 200 且含 `device_pairing:1`。

如果 22 为 `False`：

1. 在腾讯云控制台打开轻量服务器 `lhins-mp0a9rl7` → 防火墙；
2. 查公司当前出口 IP（`curl.exe -s https://api.ipify.org`），新增入站规则：协议 `TCP`、端口 `22`、来源 `公司出口IP/32`；不要长期对 `0.0.0.0/0` 开放 22，也不要开放 8787；
3. 如仍不通，用网页远程终端检查 Windows 内：
   ```powershell
   Get-Service sshd
   Get-NetTCPConnection -State Listen -LocalPort 22
   ```
   确保 OpenSSH 服务正在运行且在监听 22；必要时只对运维来源放行 Windows 防火墙 22，不要关闭整机防火墙。
4. 无论 22 是否打通，都可以用腾讯云网页远程终端完成服务器替换；SSH 只是更方便传文件。

把私钥放到公司的 `%USERPROFILE%\.ssh\yebian_sync_deploy` 后验证（如果 OpenSSH 报权限过宽，才执行后面的 `icacls`）：

```powershell
$key = "$env:USERPROFILE\.ssh\yebian_sync_deploy"
ssh -i $key -o IdentitiesOnly=yes Administrator@119.91.210.85 "hostname"
```

权限修复（仅在 SSH 拒绝私钥时）：

```powershell
icacls $key /inheritance:r
icacls $key /grant:r "$($env:USERNAME):R"
```

### 3.2 升级前先做“服务器数据 + 离机”备份

不要先覆盖服务器 exe。先上传这次加固过的备份脚本（它会在备份期间暂停 watchdog，避免服务被重新拉起导致 SQLite/WAL 拷贝不一致）：

```powershell
scp -i $key -o IdentitiesOnly=yes sync-server/deploy/windows-backup.ps1 Administrator@119.91.210.85:C:/YebianSync/windows-backup.ps1
```

通过 SSH 或腾讯云网页终端在服务器的 **管理员 PowerShell** 执行：

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File C:\YebianSync\windows-backup.ps1
```

它会临时暂停 `YebianSyncWatchdog`、停止 `YebianSync`、复制 `sync.sqlite*` 和 `blobs\`，再重启服务并恢复 watchdog。记下输出的 `backup: C:\YebianSync\backups\<时间戳>`，然后立刻把这份备份复制到公司电脑或移动硬盘：

```powershell
New-Item -ItemType Directory -Force D:\YebianSyncOffsite | Out-Null
scp -i $key -o IdentitiesOnly=yes -r Administrator@119.91.210.85:C:/YebianSync/backups/<时间戳> D:\YebianSyncOffsite\
```

确认本地 `D:\YebianSyncOffsite\<时间戳>\sync.sqlite` 和 `blobs\` 已存在。服务器本机只保留最近 2 份快照，离机备份不能省。

### 3.3 构建并自检服务端（先不在服务器上运行新 exe）

```powershell
$env:RUSTFLAGS = "-C target-feature=+crt-static"
cargo test --manifest-path sync-server/Cargo.toml
cargo build --release --manifest-path sync-server/Cargo.toml
Remove-Item Env:RUSTFLAGS
$serverBin = if ($env:CARGO_TARGET_DIR) {
  Join-Path $env:CARGO_TARGET_DIR 'release\yebian-sync-server.exe'
} else {
  Join-Path (Get-Location) 'sync-server\target\release\yebian-sync-server.exe'
}
Test-Path -LiteralPath $serverBin
Get-FileHash -LiteralPath $serverBin -Algorithm SHA256 | Format-List
```

必须看到 15 项服务端测试全部通过、`$serverBin` 存在、SHA-256 已记录。`$serverBin` 是后面上传的文件，不要误传旧日期文件。

### 3.4 停服务、替换服务端、安装并验收

本节沿用 3.1 定义的 `$key` 和 3.3 定义的 `$serverBin`；如果中途重开了 PowerShell，先重新执行这两段赋值并确认 `Test-Path -LiteralPath $serverBin` 为 `True`。

**第一步：先停 watchdog 再停服务**，防止替换过程中被自动拉起。

先 SSH 到服务器并进入 PowerShell：

```powershell
ssh -i $key -o IdentitiesOnly=yes Administrator@119.91.210.85
powershell
```

在服务器 PowerShell 里执行：

```powershell
Disable-ScheduledTask -TaskName YebianSyncWatchdog -ErrorAction SilentlyContinue
Stop-ScheduledTask -TaskName YebianSyncWatchdog -ErrorAction SilentlyContinue
Stop-ScheduledTask -TaskName YebianSync -ErrorAction SilentlyContinue
Start-Sleep -Seconds 2
Get-Process yebian-sync-server -ErrorAction SilentlyContinue
```

如果 `Get-Process` 仍显示 `yebian-sync-server`，执行 `Stop-Process -Name yebian-sync-server -Force` 后再确认没有输出。`exit` 退出远程会话。

**第二步：上传新 exe 的临时文件与部署脚本。** 不覆盖 `C:\YebianSync\data\`、`caddy.exe`；本次也不需要覆盖 `Caddyfile`，除非你明确要改 HTTPS 配置。

```powershell
$sshHost = 'Administrator@119.91.210.85'
scp -i $key -o IdentitiesOnly=yes "$serverBin" "${sshHost}:C:/YebianSync/yebian-sync-server.exe.new"
scp -i $key -o IdentitiesOnly=yes sync-server/deploy/windows-install.ps1 sync-server/deploy/windows-caddy.ps1 sync-server/deploy/windows-watchdog.ps1 sync-server/deploy/windows-backup.ps1 "${sshHost}:C:/YebianSync/"
```

**第三步：备份旧 exe 并原子替换。** 重新 SSH 进入服务器 PowerShell：

```powershell
$stamp = Get-Date -Format 'yyyyMMdd-HHmmss'
Copy-Item -LiteralPath C:\YebianSync\yebian-sync-server.exe -Destination "C:\YebianSync\yebian-sync-server.exe.bak-$stamp"
Move-Item -LiteralPath C:\YebianSync\yebian-sync-server.exe.new -Destination C:\YebianSync\yebian-sync-server.exe -Force
Get-FileHash -Algorithm SHA256 C:\YebianSync\yebian-sync-server.exe | Format-List
```

远端 SHA-256 必须与公司电脑上 `$serverBin` 的 SHA-256 完全一致。

**第四步：运行安装脚本并恢复 watchdog。**

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File C:\YebianSync\windows-install.ps1
```

脚本会重注册并启动 `YebianSync`、校验 `Caddyfile`、注册/启动 Caddy、重新注册并启动 `YebianSyncWatchdog`。脚本退出码应为 0；如果失败，不要继续，先看 `C:\YebianSync\watchdog.log`、`caddy.log`，必要时按 3.4 的“回滚”恢复旧 exe。

**第五步：注册并试跑每日备份任务。** 仍在服务器 PowerShell：

```powershell
schtasks.exe /Create /F /SC DAILY /ST 03:30 /TN YebianSyncBackup /TR "powershell -NoProfile -ExecutionPolicy Bypass -File C:\YebianSync\windows-backup.ps1" /RU SYSTEM /RL HIGHEST
Start-ScheduledTask -TaskName YebianSyncBackup
Start-Sleep -Seconds 20
Get-ScheduledTaskInfo -TaskName YebianSyncBackup
Get-ChildItem C:\YebianSync\backups -Directory | Sort-Object Name -Descending | Select-Object -First 3 Name,LastWriteTime
```

确认任务最近结果为 0（或正常完成后无错误）、`backups` 下新增快照、服务恢复健康、watchdog 没有被留在 Disabled 状态。

**第六步：服务器与外部验收。**

在服务器 PowerShell：

```powershell
curl.exe -s http://127.0.0.1:8787/v1/health
Get-ScheduledTask -TaskName YebianSync,YebianSyncCaddy,YebianSyncWatchdog,YebianSyncBackup | Select-Object TaskName,State
& C:\YebianSync\windows-watchdog.ps1
```

`windows-watchdog.ps1` 退出码应为 0。`YebianSyncWatchdog` 的 State 不应是 `Disabled`。在公司电脑再执行：

```powershell
curl.exe -sS https://119.91.210.85/v1/health
```

必须返回 HTTP 200，且包含 `"device_pairing":1`。如 22 是临时为公司 IP 开放的，确认完成后保留“仅公司 IP 可访问”的规则即可，不要删除 80/443。

**回滚（新 exe 启动失败或健康检查异常时）**：

```powershell
Disable-ScheduledTask -TaskName YebianSyncWatchdog -ErrorAction SilentlyContinue
Stop-ScheduledTask -TaskName YebianSyncWatchdog -ErrorAction SilentlyContinue
Stop-ScheduledTask -TaskName YebianSync -ErrorAction SilentlyContinue
Start-Sleep -Seconds 2
Get-Process yebian-sync-server -ErrorAction SilentlyContinue
Copy-Item -LiteralPath C:\YebianSync\yebian-sync-server.exe.bak-<旧时间戳> -Destination C:\YebianSync\yebian-sync-server.exe -Force
powershell -NoProfile -ExecutionPolicy Bypass -File C:\YebianSync\windows-install.ps1
```

如果只是新 exe 有问题，只需恢复旧 exe；只有确认数据损坏时才恢复 `sync.sqlite*` 和 `blobs\`：先停止服务并保存当前 `data` 目录的副本，再把 3.2 的离机备份复制回 `C:\YebianSync\data\`，然后启动服务并重新检查健康。不要用空库或 `create-vault` 覆盖已有笔记库。

### 3.5 构建并安装桌面端

先关闭正在运行的文溯。执行：

```powershell
$env:RUSTFLAGS = $null
npm run build
cargo test --manifest-path src-tauri/Cargo.toml --lib sync::tests
npm run tauri -- build
```

预期：前端构建通过；同步相关 28 项测试通过；安装包重新生成。若完整 `cargo test` 被既有 `TaskDialogIndirect` / `0xc0000139` 阻塞，不要把它误报成同步测试通过；单独报告该环境问题即可。

找到刚生成的安装包（优先看时间戳）：

- 设置了 `CARGO_TARGET_DIR`：`$env:CARGO_TARGET_DIR\release\bundle\nsis\文溯_0.1.0_x64-setup.exe`
- 未设置：`src-tauri\target\release\bundle\nsis\文溯_0.1.0_x64-setup.exe`

运行新安装包安装/覆盖旧版。**不要卸载旧版，不要删除 `%APPDATA%\com.yebian.notes`**；里面是本地笔记索引、标注、设置和同步状态。

#### 已经配置过同步的电脑（例如当前这台）

1. 打开文溯 → 设置 → 账号与连接 → 云同步；
2. 展开“高级：同步服务器与当前设备凭据”；
3. 确认服务器地址 `https://119.91.210.85`，笔记库 ID 保持不变；Token 右侧显示“已保存”时，**Token 输入框留空**（留空表示不修改）；
4. 保持“保持自动同步”开启，远端拉取间隔设 `1` 分钟；
5. 点“保存配置”，确认“服务器可达”，再点“手动同步一次”；
6. 确认没有“上次错误”，上次同步时间更新，游标前进。

#### 全新的电脑（第一次接同一个笔记库）

1. 打开文溯，选择笔记库时**新建一个空文件夹**，例如 `D:\Notes\YebianSyncVault`；不要拿一个已经有无关笔记的旧目录直接连云端，也不要复制 `yebian.sqlite` 来配置；
2. 设置 → 账号与连接 → 云同步 → 展开“高级：同步服务器与当前设备凭据”；
3. 从密码管理器填入三个值：服务器地址 `https://119.91.210.85`、笔记库 ID、Token；
4. 开启自动同步，拉取间隔 `1` 分钟，点“保存配置”；
5. 确认“服务器可达”，点“手动同步一次”，等首次拉取完成；应看到原有笔记、文件夹结构以及 `Attachments/`、白板中的图片；
6. 如果公司电脑本来就有一批旧笔记想并入云端，先完整备份该目录，再人工决定如何处理，不要直接把它配置成同一个同步目录。

### 3.6 重新构建并安装手机 APK

手机端也必须重打；不要使用 2026-12-15 的旧 APK。执行：

```powershell
npm run android:apk:pairing
```

产物是 `artifacts\wensu-reader-0.2.0-pairing-debug.apk`。构建脚本会固定服务器 `https://119.91.210.85`，并主动删除 `VITE_MOBILE_TOKEN`、`VITE_MOBILE_VAULT_ID`，不会把桌面长期 Token 或笔记库 ID 编进 APK。若尚未装 JDK/Android SDK，先按第 2 节设置环境变量。

安装到 Android 手机（也可直接拷贝 APK 到手机安装）：

```powershell
adb install -r artifacts\wensu-reader-0.2.0-pairing-debug.apk
```

旧手机若已有待同步标注，先在联网状态同步完再覆盖安装；若签名不一致导致不能覆盖，不要直接卸载，先确认没有未同步标注。

配对流程：

1. 电脑端文溯：设置 → 账号与连接 → 云同步 → “连接手机” → “生成连接码”；
2. 手机打开文溯 → 设置 → 笔记库同步 → 输入 12 位一次性连接码（或展开高级粘贴完整配对信息）→ “配对并下载”；
3. 连接码默认 5 分钟有效且只能使用一次；过期就点“换一个”重新生成；
4. 手机上看到“配对成功，正文已下载到本机”，之后联网自动同步；
5. 在电脑端“已连接的手机”能看到该设备；需要踢掉丢失手机时点“撤销”，该设备 Token 随即失效，需要重新生成连接码才能再配对。

手机端当前只展示/物化 Markdown 正文和标注，不展示文件夹结构，也不下载显示图片；图片与目录同步要在桌面端或自动化测试里验收。

### 3.7 上线后的完整验收清单

用临时文件夹 `同步验收-20261228` 做，验收完删除并同步清理。至少需要两个桌面端（或一个桌面端加服务端验证）才能真实验证图片和目录跨设备；手机只验证正文、离线、标注、撤销。

1. **目录与空目录**：在桌面 A 建 `同步验收-20261228/子目录` 和空目录 `同步验收-空目录`；A 同步后 B 同步，B 上目录（包括空目录）存在。
2. **笔记与图片**：在 A 的测试目录放一篇 Markdown、`Attachments/验收.png`（以及可选的白板资源图片）；A 同步 → B 同步，B 的正文、图片字节/显示均一致。
3. **图片修改与删除**：在 B 替换图片 → 两端同步，A 得到新图；在 A 删除图片 → 两端同步，B 图片消失。
4. **目录重命名/移动**：在 A 重命名或移动测试目录 → 两端同步，B 旧路径消失、新路径和内容存在。
5. **删除笔记**：在 A 删除测试 Markdown → 两端同步，B 文件消失。
6. **删除非空文件夹**：在 A 删除整个 `同步验收-20261228` → 两端同步，B 上的文件和目录消失（前提是 B 没有并发修改；若有修改应按冲突保留策略处理）。
7. **同路径删除后重建**：A 快速删除并重建同一路径的笔记 → 两端同步后，以最新内容收敛，不出现一条被误删或被旧版本覆盖。
8. **并发冲突留档**：两端离线时同时改同一篇测试笔记；先同步 A，再同步 B，再同步 A。确认两端最终收敛，失败方内容出现在 `vault/.yebian/conflicts/<时间戳>/<相对路径>` 或 `sync_conflicts` 中，没有被静默丢弃。
9. **超限文件保护**：在 `Attachments` 放一个大于 64 MiB 的文件，确认不会被上传，也不会让远端已有同名文件被当成删除；测试后移除。
10. **自动同步与失败重试**：断网修改一篇笔记，再联网，不点按钮，确认几秒后自动推送；远端变更在自动拉取间隔内出现。失败时应显示上次错误并保留待同步状态，恢复网络后自动重试。
11. **手机正文与标注**：配对手机，确认测试笔记正文下载；开飞行模式仍能阅读、检索、标注；联网自动同步，标注回到桌面端。
12. **撤销手机**：桌面端“已连接的手机”点撤销；手机再次同步失败并提示凭证失效；重新生成连接码后可重新配对。
13. **最终清理**：在桌面 A 删除测试文件夹并同步，两台桌面确认无残留；测试图片的服务器 blob 可能因当前无 GC 留在磁盘，这是已知边界。

### 3.8 明天结束时的最低完成标准

- 服务端远端 exe SHA-256 与公司新编译 exe 一致，`https://119.91.210.85/v1/health` 返回 200 且 `device_pairing:1`；
- `YebianSync`、`YebianSyncCaddy`、`YebianSyncWatchdog` 正常，`YebianSyncBackup` 已注册并试跑过；3.2 的离机备份仍在公司电脑/移动硬盘；
- 桌面端和 APK 都是用当前工作区重新构建的；旧产物没有被误用；
- 桌面端显示“服务器可达”，手动同步无错误；验收清单 1–12 已实测通过，未通过的项明确记录；
- 密码管理器里已保存桌面同步三值、SSH 私钥及指纹、服务器登录、腾讯云账号；所有 Token/私钥均未出现在 Git、文档、聊天截图或 APK 中。

## 4. 以后换电脑、换手机怎么做

### 4.1 换一台新 Windows 电脑当日常笔记设备

1. 先在新电脑装好密码管理器并解锁，确认能拿到 `文溯云同步-生产` 条目和 SSH 私钥附件（仅当新电脑还要负责开发/部署时才需要 SSH 私钥）。
2. 安装当前最新版文溯安装包（从可信仓库重新构建，或从密码管理器管理的发布位置获取）。
3. 打开文溯，新建一个**空文件夹**作为本地笔记库；不要把旧电脑的 `yebian.sqlite` 当配置文件拷过来，也不要直接选一个已有旧笔记的目录。
4. 设置 → 账号与连接 → 云同步 → 高级 → 填入密码管理器里的 `https://119.91.210.85`、笔记库 ID、Token；开启自动同步和 1 分钟拉取，保存，点“手动同步一次”。
5. 等首次拉取完成，核对笔记、图片、文件夹；确认无错误。只属于本机的 AI API Key、B 站登录、ffmpeg 路径等不会自动迁移，需要在新电脑单独登录/配置。
6. 如果要换的是开发/部署电脑，再按第 2 节恢复 Node/Rust/JDK/Android 工具链，执行 `npm ci`，然后跑构建和同步测试。

### 4.2 换一部新手机

1. 安装用 `npm run android:apk:pairing` 重新构建的当前 APK（不要用旧聊天记录里的 APK）；
2. 电脑端文溯打开“设置 → 账号与连接 → 云同步 → 连接手机”，生成 12 位一次性连接码；
3. 新手机打开文溯 → 设置 → 笔记库同步 → 输入连接码 → 配对并下载；
4. 确认正文、离线阅读/检索、标注回传，再在电脑端确认新设备出现；丢了旧手机就在电脑端撤销旧设备。

### 4.3 服务器整机重装/灾难恢复

1. 准备一台 Windows Server，按 `sync-server/deploy/README.md` 安装 Caddy v2.11.9+ 和目录结构 `C:\YebianSync\`；
2. 从离机备份恢复 `data\sync.sqlite` 和 `data\blobs\`（不要执行 `create-vault`；已有库的 vault_id/token 在备份数据库里）；
3. 上传新编译的 `yebian-sync-server.exe` 与 4 个 PowerShell 脚本；
4. 如果公网 IP 不变，Caddy 配置可复用；如果换了 IP/域名，必须同步修改 `Caddyfile`、重新签发证书，并更新所有桌面端的服务器地址、重新构建手机 APK；
5. 运行 `windows-install.ps1`，注册 `YebianSyncBackup`，验证健康接口和一次真实同步；再尽快把最新备份复制到服务器之外。

## 5. 常见故障速查

- **22 超时**：腾讯云防火墙 22 规则的来源 IP 是否包含公司出口 IP；Windows `sshd` 服务和 22 监听是否正常；直接用腾讯云网页远程终端继续部署。
- **443 不通**：检查腾讯云 80/443、Windows 防火墙 80/443、`C:\YebianSync\caddy.log`、Caddy 任务状态；8787 不对公网开放。
- **服务端启动失败**：看 `windows-install.ps1` 输出、`YebianSync` 计划任务 LastTaskResult、`watchdog.log`，不要覆盖 `data`。
- **桌面显示服务器不可达**：先在浏览器/`curl` 验证 `https://119.91.210.85/v1/health`；再看设置里服务器地址是否带错、Token 是否“已保存”。
- **首次同步把不该有的旧笔记传上去**：第一步永远先在新设备上用空目录；如果有旧目录，立刻停止同步、备份两边，不要继续反复点同步。
- **手机收不到图片/看不到文件夹**：当前手机端本来只同步正文和标注，这是能力边界，不是配对坏了。
- **备份担心丢失**：服务器只保留 2 份本地快照，且服务器故障会一起丢；必须定期复制到公司电脑/移动硬盘/其他存储。
- **任何凭据泄露**：立即改 Token/撤销手机并重新配对；vault Token 轮换需要重置服务端凭据并更新所有桌面端（当前没有一键轮换界面）；先备份，再按服务端实现处理，不要公开粘贴 Token。

## 6. 当前未完成项（明天必须闭环）

- [ ] 服务器新 exe 尚未构建为最终上线版本并部署；上线后以 SHA-256 一致和健康检查为准。
- [ ] 当前 SSH 22 从开发机超时；到公司重测，必要时在腾讯云控制台放行或改用网页远程终端。
- [ ] 桌面端新安装包与手机新 APK 尚未构建/安装。
- [ ] 真实的两桌面端与 Mate 60 Pro 手机验收尚未执行；本地测试通过不等于真机验收通过。
- [ ] 备份加固脚本虽已修改，但仍需上传服务器后实际执行一次并确认 watchdog 恢复。
