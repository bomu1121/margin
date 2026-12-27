# 公司电脑接续开发指南

更新时间：2026-12-15

本文用于在一台新的 Windows 开发机上接续当前工作。当前手机同步改造位于分支 `feat/native-production-facts-ui`，远端是 `https://github.com/bomu1121/margin.git`。部署现状与剩余阻塞以 [`SYNC_STATE.md`](SYNC_STATE.md) 为准。

同步升级上线与换机配置请先看 [`SYNC_HANDOFF.md`](SYNC_HANDOFF.md)：其中列出了服务端先行的升级顺序、桌面端/手机端配置方法，以及不能写进仓库的凭据该保存在哪里。

## 1. 拉取代码

首次拉取：

```powershell
git clone https://github.com/bomu1121/margin.git
cd margin
git fetch origin
git switch --track origin/feat/native-production-facts-ui
npm ci
```

已有仓库时：

```powershell
git fetch origin
git switch feat/native-production-facts-ui
git pull --ff-only
npm ci
```

该分支尚未并入 `main`。如果分支已经合并或删除，改从 `main` 拉取，并先确认 `docs/SYNC_STATE.md` 的最新内容。

## 2. 工具链

当前开发机实测版本如下。

| 工具 | 版本或要求 |
| --- | --- |
| Windows | Windows 10/11 x64 |
| Node.js | 22+，实测 `v22.23.2` |
| npm | 10+，实测 `10.9.8` |
| Rust | 1.96+，实测 `1.96.1`，使用 MSVC 工具链 |
| Visual Studio Build Tools | 安装 MSVC 与 Windows SDK |
| WebView2 Runtime | 桌面端开发和运行需要 |
| JDK | Microsoft OpenJDK 21，实测 `21.0.13.1` |
| Android SDK | Platform 36、Build Tools 36、Platform Tools |
| NASM | Windows release 构建需要 |

桌面端还使用仓库锁定的 Tauri CLI 与 npm 依赖，执行 `npm ci` 即可恢复。Android 调试包使用 JDK 21 和 Android SDK 36，工具链安装在各开发机本地。

## 3. 环境变量

在公司电脑把路径改为本机实际安装位置。这些环境变量只保存在开发机个人环境中。

```powershell
$env:JAVA_HOME = "C:\Program Files\Microsoft\jdk-21.0.13.103-hotspot"
$env:ANDROID_SDK_ROOT = "$env:LOCALAPPDATA\Android\Sdk"
$env:ANDROID_HOME = $env:ANDROID_SDK_ROOT
```

如果不想让 Cargo 产物落进仓库目录，可以指定仓库外的缓存路径。

```powershell
$env:CARGO_TARGET_DIR = "D:\DevCache\cargo-target"
```

`npm run android:apk:pairing` 会主动删除环境中的 `VITE_MOBILE_TOKEN` 和 `VITE_MOBILE_VAULT_ID`，避免将桌面端长期凭证编进 APK。不要为了省事重新设置这两个变量。同步服务地址由构建脚本固定为 `https://119.91.210.85`，调试移动网页时才按需设置 `MOBILE_SYNC_PROXY`。

## 4. 开发与构建命令

### 桌面端

```powershell
npm run dev:app
npm run dev:quiet
npm run build
cargo check --manifest-path src-tauri/Cargo.toml
npm run tauri -- build --debug
```

`dev:app` 是前台开发窗口。`dev:quiet` 启动隐藏窗口并保留 CDP 9222，适合自动化调试。正式安装包使用 `npm run tauri -- build`。

### 手机端

```powershell
npm run dev:mobile
npm run build:mobile
npm run android:apk:pairing
```

移动网页开发地址是 `http://127.0.0.1:1422/mobile.html`。配对版 APK 输出到 `artifacts/wensu-reader-0.2.0-pairing-debug.apk`。`artifacts/` 已忽略，换电脑后重新构建，不要从旧聊天记录或网盘搬运可能含凭证的历史 APK。

### 同步服务端

```powershell
cargo test --manifest-path sync-server/Cargo.toml
$env:RUSTFLAGS = "-C target-feature=+crt-static"
cargo build --release --manifest-path sync-server/Cargo.toml
Remove-Item Env:RUSTFLAGS
```

产物是 `yebian-sync-server.exe`。使用默认配置时位于 `sync-server/target/release/`。设置了 `CARGO_TARGET_DIR` 后，到该目录的 `release/` 下取产物。

## 5. 服务端部署与运维

当前公网入口是 `https://119.91.210.85`，由 Windows Server 上的 Caddy 监听 80/443，再反向代理到 `127.0.0.1:8787`。同步服务数据在 `C:\YebianSync\data\`，部署时保留原有数据目录。

部署文件位于 `sync-server/deploy/`。

| 仓库文件 | 服务器目标 | 用途 |
| --- | --- | --- |
| `Caddyfile.windows-ip` | `C:\YebianSync\Caddyfile` | 公网 IP HTTPS 与反向代理 |
| `windows-install.ps1` | `C:\YebianSync\windows-install.ps1` | 注册并启动 `YebianSync`，调用 Caddy 与 watchdog |
| `windows-caddy.ps1` | `C:\YebianSync\windows-caddy.ps1` | 安装 Caddy 计划任务并验证本机 TLS |
| `windows-watchdog.ps1` | `C:\YebianSync\windows-watchdog.ps1` | 每分钟健康检查与异常拉起 |
| `windows-backup.ps1` | `C:\YebianSync\windows-backup.ps1` | 每日备份 SQLite 与 blobs |

服务器已安装 Caddy 2.11.9 或更新版本。更新时上传新的 `yebian-sync-server.exe`、Caddyfile 和 PowerShell 脚本，然后在服务器执行 `windows-install.ps1`。脚本需要管理员权限。完整的端口、备份与验证步骤见 [`../sync-server/deploy/README.md`](../sync-server/deploy/README.md)。

部署和排障使用的 SSH 私钥由用户通过密码管理器单独提供，保存在公司电脑个人目录。仓库、聊天记录、APK 和构建脚本都不得包含私钥、vault Token、设备 Token 或一次性连接码。腾讯云安全组只允许运维来源访问 22，`8787/tcp` 保持不对公网开放。

## 6. 插件仓库边界

主仓库包含 `plugin-sdk/`。插件市场和五个独立插件仓库位于同级目录，便于仓库中的 `../wensu-plugins` 等脚本继续工作。

| 目录 | 远端 |
| --- | --- |
| `../wensu-plugins` | `https://github.com/bomu1121/wensu-plugins.git` |
| `../commonpages` | `https://github.com/bomu1121/commonpages.git` |
| `../gitpane` | `https://github.com/bomu1121/gitpane.git` |
| `../groupferry` | `https://github.com/bomu1121/groupferry.git` |
| `../resourcepane` | `https://github.com/bomu1121/resourcepane.git` |
| `../weekpane` | `https://github.com/bomu1121/weekpane.git` |

截至 2026-12-15，这六个仓库都没有未提交改动，本次手机同步提交不需要它们。发布插件时使用的签名私钥存放在仓库之外，通过独立安全渠道交接。

## 7. 接续时的检查顺序

```powershell
git status --short --branch
npm run build:mobile
npm run build
cargo check --manifest-path src-tauri/Cargo.toml
cargo test --manifest-path sync-server/Cargo.toml
```

2026-12-28 本机复核：`npm run build` 通过；服务端 15 项测试通过；桌面端 `cargo test --lib sync::tests` 28 项通过。`src-tauri` 的完整单元测试仍受既有 Windows `TaskDialogIndirect` 环境错误 `0xc0000139` 影响，不能视为通过。

2026-12-28 复核：`https://119.91.210.85/v1/health` 已返回 HTTP 200 且 `features.device_pairing = 1`，公网 HTTPS 可达；SSH TCP 22 从当前开发机仍然超时。公司端如何放行 22、部署升级和真机验收见 [`SYNC_HANDOFF.md`](SYNC_HANDOFF.md)。先运行：

```powershell
Invoke-WebRequest -UseBasicParsing https://119.91.210.85/v1/health
```

确认返回 `200` 且 `features.device_pairing` 为 `1`，再进行桌面端生成一次性连接码、手机配对、首次同步、离线阅读与检索、标注回传和撤销设备的完整验收。
