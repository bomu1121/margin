# 同步实际状态（2026-12-15）

> 这不是设计稿，是当前实现与部署事实。不要把 Token、连接码、设备凭证、WireGuard 私钥写进本文件或 Git。

新电脑拉取代码、恢复工具链和部署服务的步骤见 [`DEVELOPMENT_CONTINUITY.md`](DEVELOPMENT_CONTINUITY.md)。

2026-12-27 本地同步引擎升级（目录/图片/删除与传输可靠性）的上线顺序、各设备配置和必须保存的凭据见 [`SYNC_HANDOFF.md`](SYNC_HANDOFF.md)。本轮代码尚未部署，设备接续以该清单为准。

2026-12-28 复核：从当前开发机访问公网 TCP 443 与 `https://119.91.210.85/v1/health` 已恢复（HTTP 200，`device_pairing = 1`），SSH TCP 22 仍然超时。下方“当前外部阻塞（2026-12-15）”保留为历史记录；当前网络状态与公司端操作以 [`SYNC_HANDOFF.md`](SYNC_HANDOFF.md) 为准。

## 当前方案

- 目标拓扑：客户端（桌面端与手机）→ `https://119.91.210.85`（Caddy，公网 80/443，Let's Encrypt IP 证书）→ `http://127.0.0.1:8787`（`yebian-sync-server.exe`）。
- 服务端：腾讯云轻量服务器「Windows Server-AF6t」（`lhins-mp0a9rl7`，广州，`119.91.210.85`），数据目录 `C:\YebianSync\data\`，计划任务 `YebianSync`、`YebianSyncCaddy`、`YebianSyncWatchdog`。
- 同步服务只绑定回环地址 `127.0.0.1:8787`，公网不开放 8787。
- 手机配对：桌面端生成 12 位一次性连接码（默认 5 分钟有效），手机输入一次后获得独立设备 Token，后续联网自动同步。
- 桌面端生成连接码/管理设备使用 vault Token；手机设备 Token 不能生成连接码或管理设备。
- 服务端 `/v1/health` 的 `features.device_pairing` 为 `1`。
- 手机 APK 默认服务器为 `https://119.91.210.85`，不包含 vault Token 或笔记库 ID。
- 手机端不依赖 WireGuard、USB、电脑转发或手填服务器地址。

## 客户端迁移

- 桌面端 `CANDIDATE_SERVERS` 已切换为 `https://119.91.210.85`。
- 旧地址 `http://127.0.0.1:18787`、`http://127.0.0.1:8787`、`http://10.88.0.1:8787` 自动迁移到公网 HTTPS，同时保留原 vault identity 和 Token。
- 手机 0.2.0 配对包使用独立设备 Token；检测到旧长期 vault Token 时会清理旧手机本地库，避免串库。

## 代码与构建状态

- 服务端：一次性连接码、设备 Token、设备列表与撤销接口已实现；`cargo test --manifest-path sync-server/Cargo.toml` 通过（12 passed）。
- 桌面端：连接码与二维码生成、设备列表、撤销、旧地址迁移已实现；`cargo check --manifest-path src-tauri/Cargo.toml` 通过。
- 手机端：连接码配对、自动同步、诊断日志脱敏、断开保留离线正文已实现；`npm run build:mobile`、`npm run build` 通过。
- APK：`npm run android:apk:pairing` 构建成功，产物为 `artifacts/wensu-reader-0.2.0-pairing-debug.apk`（版本 `0.2.0`，`versionCode 9`）。APK 资源检查未发现旧地址 `10.88.0.1`、`127.0.0.1:8787`、`127.0.0.1:18787`，也未发现内嵌的 vault Token/笔记库 ID。
- 桌面端 `src-tauri` 单元测试有既有 Windows 环境错误 `0xc0000139` / `TaskDialogIndirect`，该测试项未通过，不能据此声称桌面端测试通过。

## 已部署并完成的本机验证

- 服务端发布二进制已部署，远端与本地 `yebian-sync-server.exe` 的 SHA-256 一致。
- `YebianSync` 与 `YebianSyncCaddy` 为 `Running`，`YebianSyncWatchdog` 已按每分钟计划注册，手动执行退出码为 `0`。
- Caddy v2.11.9 已签发 `119.91.210.85` 的 Let's Encrypt short-lived IP 证书（当前证书到期时间 `2026-12-21 08:27:23 UTC`），并通过 ACME HTTP-01 验证。
- `Caddyfile.windows-ip` 已加入 `default_sni 119.91.210.85`，解决 IP 直连或本机回环验证不带 SNI 时握手失败的问题。
- `windows-caddy.ps1` 与 `windows-watchdog.ps1` 已改用 `.NET TcpClient + SslStream` 做本机 HTTPS 健康检查，会校验证书链与 IP SAN；远端执行 `windows-caddy.ps1 -SkipPublicCheck` 输出 `caddy_local_https_healthy=True`，`windows-watchdog.ps1` 退出码 `0`。
- 经仅用于运维验收的本机转发访问服务器 Caddy：TLS 校验通过，`GET /v1/health` 返回 `200`、`device_pairing=1`；未授权快照与创建连接码请求由上游返回 `401`，说明反向代理路由正常。
- 隔离临时数据库上的完整接口测试通过：
  - 创建一次性连接码和独立设备 Token；
  - 连接码重复使用返回 `400`；
  - 设备 Token 不能列出设备或生成连接码，均返回 `401`；
  - 设备上传内容、拉取正文快照和 blob、推送标注、桌面端拉取标注均成功；
  - 桌面端撤销设备后，设备 Token 访问快照立即返回 `401`，设备列表归零。

## 当前外部阻塞（2026-12-15）

- 从开发机直接访问 HTTP `119.91.210.85:80` 返回 `308` 并跳转到 HTTPS，说明公网 80 可达。
- 从开发机直接访问 HTTPS `119.91.210.85:443` 在 TCP 连接阶段超时；`Test-NetConnection 119.91.210.85 -Port 443` 为 `False`，`-Port 80` 为 `True`。
- 服务器 Windows 防火墙已关闭，Caddy 已监听 `0.0.0.0:443` / `[::]:443`，本机 TLS 与代理均正常。因此阻断点位于腾讯云轻量服务器防火墙，当前只确认了实例 `lhins-mp0a9rl7` 未放行公网 TCP 443。
- 开发机和服务器均没有腾讯云 API 凭据，无法通过 CLI 修改该规则。
- 需要在腾讯云控制台为实例 `lhins-mp0a9rl7` 增加入站规则：协议 `TCP`、端口 `443`、来源 `0.0.0.0/0`。`TCP 8787` 保持不放行。

## 尚未验证

- 放行 443 后，从外部网络真实访问 `https://119.91.210.85/v1/health` 是否返回 `200` 且证书校验通过。
- 经公网 Caddy 而非本机运维转发完成真实设备配对、同步和撤销。
- 华为 Mate 60 Pro 上的 APK 安装、输入一次性连接码、首次下载、离线阅读、离线检索、标注和恢复网络后的自动同步。

## 已弃用的传输方式

以下方式不再作为当前手机同步路径，也不应再作为默认排查方向：

- USB `adb reverse` 与 APK 内嵌长期 Token。
- WireGuard 私有网段 `10.88.0.0/24` 和 `http://10.88.0.1:8787`。
- SSH 本地转发 `http://127.0.0.1:18787`。
- Tailscale / Cloudflare Tunnel 作为同步前置条件。

历史脚本仍保留在 `sync-server/deploy/` 中供追溯，但移动端与桌面端的新流程统一走公网 HTTPS 与一次性配对码。

## 下一步（仅剩公网放行与真机验收）

1. 在腾讯云控制台为 `lhins-mp0a9rl7` 放行入站 `TCP 443`，来源 `0.0.0.0/0`。
2. 从外部网络验证 `https://119.91.210.85/v1/health` 返回 `200`、证书校验通过、`device_pairing = 1`。
3. 在 Mate 60 Pro 安装 `wensu-reader-0.2.0-pairing-debug.apk`。
4. 桌面端生成一次性连接码，手机输入一次，验证首次下载、离线阅读与检索、标注回传、撤销设备。
