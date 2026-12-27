# 部署与运维

当前方案是 **Windows Server + Caddy 公网 IP HTTPS + 一次性连接码**。

- 同步服务只监听 `127.0.0.1:8787`，不对公网暴露。
- Caddy 监听公网 `80/443`，用 Let's Encrypt 的 IP 证书提供 `https://119.91.210.85`，并反向代理到 `127.0.0.1:8787`。
- Caddy 全局选项 `default_sni 119.91.210.85` 让直接用 IP 连接、握手不带 SNI 的客户端也能拿到证书；本机经 `127.0.0.1` 验证同一张证书时也依赖它。
- 桌面端生成一次性连接码（12 位，默认 5 分钟有效），手机输入一次后获得独立设备凭证；之后联网自动同步，不需要 VPN、USB 或电脑常开。
- 手机安装包不包含桌面端的长期 vault Token 或笔记库 ID。

## 防火墙要求

腾讯云轻量服务器「Windows Server-AF6t」（广州，`119.91.210.85`）需要放行：

| 端口 | 来源 | 用途 |
| --- | --- | --- |
| `80/tcp` | `0.0.0.0/0` | Let's Encrypt HTTP-01 验证，以及 HTTP 自动跳转 HTTPS |
| `443/tcp` | `0.0.0.0/0` | 手机与桌面端的公网 HTTPS 同步 |
| `22/tcp` | 仅运维来源 IP | 部署和排障；不要长期对全部 IPv4 开放 |

`8787/tcp` 不要对公网开放。旧的 `51820/udp`（WireGuard）规则可以删除。

> 大陆服务器直接使用 IP 证书可以避开域名 ICP 备案要求，但前提是云防火墙确实放行 80/443，且 Caddy 能完成 ACME 验证。若公网入口不可达，Caddy 无法签发证书，客户端会看到连接失败或证书错误。

## 部署到 Windows Server

Caddy 需要 **v2.11.9 或更新版本**，因为 IP 地址证书和 Let's Encrypt `shortlived` profile 依赖该版本。服务器上的固定路径：

```text
C:\YebianSync\
  yebian-sync-server.exe
  caddy.exe
  Caddyfile
  windows-install.ps1
  windows-caddy.ps1
  windows-watchdog.ps1
  windows-backup.ps1
  data\sync.sqlite
  data\blobs\
  caddy-data\
  caddy.log
  watchdog.log
```

### 1. 在开发机编译静态 CRT 版本

```powershell
$env:RUSTFLAGS = "-C target-feature=+crt-static"
cargo build --release --manifest-path sync-server/Cargo.toml
```

产物：`sync-server/target/release/yebian-sync-server.exe`。

### 2. 上传二进制与部署文件

```powershell
scp sync-server/target/release/yebian-sync-server.exe `
  Administrator@119.91.210.85:C:/YebianSync/yebian-sync-server.exe

scp sync-server/deploy/Caddyfile.windows-ip `
  Administrator@119.91.210.85:C:/YebianSync/Caddyfile
scp sync-server/deploy/windows-install.ps1 `
  sync-server/deploy/windows-caddy.ps1 `
  sync-server/deploy/windows-watchdog.ps1 `
  sync-server/deploy/windows-backup.ps1 `
  Administrator@119.91.210.85:C:/YebianSync/
```

若服务器上还没有 `C:\YebianSync\caddy.exe`，先安装官方 Caddy v2.11.9+ 并把可执行文件放到该路径。

### 3. 首次建库（已有数据库时跳过）

```powershell
ssh Administrator@119.91.210.85 `
  'C:\YebianSync\yebian-sync-server.exe create-vault default --db C:\YebianSync\data\sync.sqlite --blobs C:\YebianSync\data\blobs'
```

命令会打印一次 `vault_id` 和长期 `token`。它们只保存在桌面端的同步设置里，不要写进文档或提交到 Git。

### 4. 安装并启动

```powershell
ssh Administrator@119.91.210.85 `
  'powershell -NoProfile -ExecutionPolicy Bypass -File C:\YebianSync\windows-install.ps1'
```

脚本会：

1. 停止并重注册开机任务 `YebianSync`，参数固定为：
   ```text
   --db C:\YebianSync\data\sync.sqlite
   --blobs C:\YebianSync\data\blobs
   --bind 127.0.0.1:8787
   --public-url https://119.91.210.85
   ```
2. 校验 `C:\YebianSync\Caddyfile`，注册并启动开机任务 `YebianSyncCaddy`。
3. 检查本机 `http://127.0.0.1:8787/v1/health`、`https://119.91.210.85/v1/health` 和 Caddy 任务状态。
4. 注册每分钟运行一次的 `YebianSyncWatchdog`；同步服务异常时重启 `YebianSync`，Caddy 任务异常时拉起 `YebianSyncCaddy`。

### 5. 验证

服务器本机：

```powershell
curl.exe -s http://127.0.0.1:8787/v1/health
curl.exe -sS --connect-to 119.91.210.85:443:127.0.0.1:443 https://119.91.210.85/v1/health
```

外部客户端（开发机或手机网络）：

```powershell
curl.exe -sS https://119.91.210.85/v1/health
```

`/v1/health` 应返回 `{"ok":true,...}`，其中 `features.device_pairing` 为 `1`。

完整调用验收：

1. 桌面端「设置 → 云同步 → 连接手机」生成 12 位连接码。
2. 手机端输入连接码调用 `POST /v1/pair`，取得设备 Token。
3. 设备 Token 可调用快照/操作日志接口，但不能生成新连接码或管理设备。
4. 桌面端设备列表能看到该手机。
5. 桌面端撤销手机后，该设备 Token 再次请求返回 `401`。
6. 手机关闭 VPN、电脑休眠后，手机仍能独立通过公网自动同步。

## 手机安装包

本机执行：

```powershell
npm run android:apk:pairing
```

或直接执行：

```powershell
node --no-warnings tools/build-mobile-pairing.mjs
```

产物：

```text
artifacts/wensu-reader-0.2.0-pairing-debug.apk
```

安装后：

1. 电脑打开「设置 → 云同步 → 连接手机」，生成连接码。
2. 手机打开文溯「设置 → 设备与同步」，输入 12 位连接码（或粘贴完整配对文本）。
3. 配对成功后首次自动下载笔记库，随后联网自动同步；离线时仍可阅读、检索和标注。

Caddy 的 HTTPS 入口依赖 Let's Encrypt IP 证书，不需要手机安装任何根证书。安装包关闭了明文 HTTP 访问。

## 备份

服务器每日备份（临时停用 watchdog 并停止同步服务约 1 秒，复制 SQLite + WAL + blobs）：

```powershell
ssh Administrator@119.91.210.85 `
  'schtasks /Create /F /SC DAILY /ST 03:30 /TN YebianSyncBackup /TR "powershell -NoProfile -ExecutionPolicy Bypass -File C:\YebianSync\windows-backup.ps1" /RU SYSTEM /RL HIGHEST'
```

`windows-backup.ps1` 只在本机保留最近 **2** 份快照，更早的快照会被自动清理。请每周至少把最新快照复制到另一台机器或另一个存储位置；仅依赖服务器本机快照无法防止整机或磁盘故障。

## 群渡远程执行端中继

同一个二进制仍提供群渡请求中继，不需要另开端口。客户端访问 `https://119.91.210.85` 后，`/v1/groupferry/*` 由同一进程处理。中继只转发 `/api/runner/*`，不保存二维码、正文或宿主执行端令牌。

配对凭证保存在 `C:\YebianSync\data\groupferry-relay.json`，重启后自动恢复。

## 升级

1. 重新编译并上传 `yebian-sync-server.exe`。
2. 上传更新后的 `windows-install.ps1`、`windows-caddy.ps1`、`windows-watchdog.ps1`。
3. 重新运行 `windows-install.ps1`。数据目录 `C:\YebianSync\data\` 不会被覆盖。

## 排查

```powershell
Get-ScheduledTask -TaskName YebianSync,YebianSyncCaddy,YebianSyncWatchdog | Select-Object TaskName,State
Get-ScheduledTaskInfo -TaskName YebianSync
Get-ScheduledTaskInfo -TaskName YebianSyncCaddy
Get-Content C:\YebianSync\watchdog.log -Tail 50
Get-Content C:\YebianSync\caddy.log -Tail 80
```

常见判断：

- `http://127.0.0.1:8787/v1/health` 通、`https://119.91.210.85/v1/health` 不通：先看 `caddy.log` 的 ACME 错误和腾讯云安全组 80/443。
- 本机 `curl --connect-to` 报 `SEC_E_ILLEGAL_MESSAGE`：确认 `Caddyfile` 全局块里有 `default_sni 119.91.210.85`，并重启 `YebianSyncCaddy`。
- SSH 22 超时：检查轻量服务器防火墙中 22 规则的来源 IP 是否包含当前出口 IP。
- 手机配对失败：确认 `https://119.91.210.85/v1/health` 在移动网络可达，且 `/v1/health` 返回 `features.device_pairing = 1`。
- 不要把 vault Token、设备 Token、连接码或私钥写入日志、文档或 Git。

## 已弃用的旧方案

以下方式不再作为当前手机同步路径，相关脚本仅作历史参考：

- USB `adb reverse` 直连与 APK 内嵌长期 Token。
- WireGuard 私有网段 `10.88.0.0/24` 和 `http://10.88.0.1:8787`。
- SSH 本地转发 `127.0.0.1:18787`。
- Tailscale / Cloudflare Tunnel 作为移动同步前置条件。
