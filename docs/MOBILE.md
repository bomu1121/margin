# 手机阅读端

手机端是一个精简的阅读入口，只开放阅读、检索和标注。桌面窗口、制作台、插件、AI 会话、白板与文件管理不受影响。

## 技术基线

| 能力 | 方案 | 原因 |
| --- | --- | --- |
| 前端 | Vue 3 + Vite 8 | 复用现有组件、正文解析和字体 |
| 应用壳 | Capacitor Android | 生成可独立安装的 APK，保留 PWA 构建 |
| 离线缓存 | `vite-plugin-pwa` / Workbox + Capacitor WebView | 预缓存静态资源 |
| 本地数据 | IndexedDB + Dexie | 保存已下载正文、标注、同步游标和待上传操作 |
| 全文检索 | MiniSearch | 在内存中索引已下载正文，支持标题、标签和正文权重 |
| Front matter | `yaml` | 与用户笔记的 YAML 元数据语法一致 |
| 配对 | 一次性连接码 + 独立设备 Token | 手机不需要填写服务器、笔记库 ID 或长期 Token |
| 同步 | `/v1` op log 与 SHA-256 blob 接口 | 复用服务端同步协议和冲突规则 |

## 云端配对流程

1. 电脑打开文溯「设置 → 云同步 → 连接手机」，点击「生成连接码」。
2. 桌面端向 `https://119.91.210.85` 申请一个 12 位一次性连接码，默认 5 分钟有效，并显示二维码/配对文本。
3. 手机打开文溯「设置 → 设备与同步」，输入 12 位连接码，或粘贴完整 `wensu-pair` 文本。
4. 手机调用 `POST /v1/pair`，服务端校验并消费连接码，返回该手机独立的设备 Token。
5. 手机保存设备凭证，首次同步下载 Markdown 正文和标注，之后联网自动增量同步。
6. 手机不需要 WireGuard、USB 线、电脑开机或手动填写服务器地址。

桌面端「已连接手机」列表可查看并撤销设备。撤销后该手机的设备 Token 立即失效（请求返回 `401`），已下载的离线内容仍保留在手机上，直到用户手动清空缓存。

旧版本留下的 `http://10.88.0.1:8787`、`http://127.0.0.1:8787`、`http://127.0.0.1:18787` 地址会自动迁移到 `https://119.91.210.85`，同时保留原 vault identity 与 Token。

## 配对安全模型

- 服务端数据库只保存连接码的 SHA-256 和设备 Token 的 SHA-256。
- 连接码默认 5 分钟有效、只可使用一次；服务端限制有效期在 1–15 分钟。
- 设备 Token 只能访问所属笔记库的同步接口，不能生成连接码，也不能列出或撤销其他设备。
- 生成连接码、列出设备、撤销设备只接受桌面端的 vault Token。
- APK 不包含 vault Token、笔记库 ID、连接码或设备凭证。
- 手机端诊断日志隐藏连接码、Token、Authorization 头和配对响应体。
- 安装包关闭了 `allowMixedContent` 与 `usesCleartextTraffic`，只允许 HTTPS 同步。

服务端接口：

```text
POST   /v1/vaults/{vault}/pairing-codes
POST   /v1/pair
GET    /v1/vaults/{vault}/devices
DELETE /v1/vaults/{vault}/devices/{device}
```

## 安装包

构建云端配对版 APK：

```powershell
$env:JAVA_HOME = "C:\Program Files\Microsoft\jdk-21.0.13.103-hotspot"
$env:ANDROID_SDK_ROOT = "$env:LOCALAPPDATA\Android\Sdk"
$env:ANDROID_HOME = $env:ANDROID_SDK_ROOT
npm run android:apk:pairing
```

`tools/build-mobile-pairing.mjs` 会：

- 设置版本号 `0.2.0`、`versionCode 9`；
- 写入公网服务器 `https://119.91.210.85`；
- 明确移除环境中的 `VITE_MOBILE_TOKEN` 与 `VITE_MOBILE_VAULT_ID`，避免把桌面凭证编进 APK；
- 构建 APK 并复制到：

```text
artifacts/wensu-reader-0.2.0-pairing-debug.apk
```

当前包使用 Android debug 签名，包名 `com.yebian.reader`，minSdk 24，targetSdk 36。它适合自用验收，不是应用商店发布包。

旧版 `android:apk:usb`、`android:apk:wireless` 及其预置凭证方式已弃用，不要再用旧 APK 排查当前同步问题。

## 同步范围

手机端只消费：

- `entity: "file"` 且扩展名为 `.md` 的 upsert/delete。
- `entity: "table:annotations"` 的 upsert/delete。

初次同步读取操作历史，但只下载每个路径最终版本对应的 blob。后续同步按游标增量拉取。标注先在 IndexedDB 落盘，离线时进入 outbox；恢复网络后按现有 HLC 和行级 LWW 协议推送。

## 诊断日志

手机端「设置 → 同步诊断」记录启动环境、同步请求、HTTP 状态、耗时、下载数量、入库数量和错误栈。日志不记录连接码、Token、Authorization 头或配对响应正文，可直接复制用于排查。

## 开发调试

开发模式：

```powershell
npm run dev:mobile
```

打开 `http://127.0.0.1:1422/mobile.html`。开发服务器默认把 `/sync-api` 代理到 `http://127.0.0.1:8787`。

需要真机调试 WebView 时，可通过 USB 运行 `adb reverse`，但这只是开发辅助手段，不是正式同步路径：

```powershell
adb devices -l
adb reverse tcp:1422 tcp:1422
```

## 当前边界

- 只同步 Markdown 正文和标注；HTML 笔记可以阅读，但不参与标注。
- 检索范围是已经下载到手机的笔记，不承担未缓存全库检索。
- 首次连接会下载当时笔记库的全部 Markdown 正文；大规模笔记库后续应增加“按文件夹/标签下载”或服务端过滤。
- 当前没有手机端标注删除回收站，用户确认删除后即写入删除操作。
- 正式分发前应改为 release 签名，并考虑应用内二维码扫描入口与自动更新。
