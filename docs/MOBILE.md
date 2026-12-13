# 手机阅读端

手机端是一个独立 PWA 入口，只开放阅读、检索和标注。桌面窗口、制作台、插件、AI 会话、白板与文件管理不受影响。

## 技术基线

| 能力 | 方案 | 原因 |
| --- | --- | --- |
| 前端 | Vue 3 + Vite 8 | 复用现有组件、正文解析和字体 |
| 应用壳与离线缓存 | `vite-plugin-pwa` / Workbox | Workbox 维护预缓存、版本更新和 Service Worker 生命周期 |
| 本地数据 | IndexedDB + Dexie | 保存已下载正文、标注、同步游标和待上传操作 |
| 全文检索 | MiniSearch | 在内存中索引已下载正文，支持标题、标签和正文权重 |
| Front matter | `yaml` | 与用户笔记的 YAML 元数据语法一致 |
| 同步 | 现有 `/v1` op log 与 SHA-256 blob 接口 | 不增加新的同步服务或第二套冲突规则 |

## 目录

```text
mobile.html                    # 手机 PWA 入口
vite.mobile.config.ts          # 独立构建、Service Worker、开发代理
public/mobile/                 # PWA 图标
src/mobile/
  main.ts
  MobileApp.vue
  router.ts
  runtime.ts                   # 页面状态与标注写路径
  db.ts                        # Dexie schema
  sync.ts                      # op log / blob 同步
  search.ts                    # MiniSearch 中文 bigram 索引
  noteParser.ts                # front matter 与笔记身份
  demo.ts                      # 无服务器时可验收的示例库
  views/
  components/
  styles/mobile.css
```

## 开发

```powershell
npm run dev:mobile
```

打开：

```text
http://127.0.0.1:1422/mobile.html
```

开发服务器把 `/sync-api` 代理到 `http://127.0.0.1:8787`。如果同步服务器使用其他地址：

```powershell
$env:MOBILE_SYNC_PROXY = "http://10.88.0.1:8787"
npm run dev:mobile
```

`/sync-api` 是为了避开浏览器的跨源限制。正式部署时，把手机站点与同步服务的 `/v1` 放在同一个 HTTPS 源下，或者由 Caddy/Nginx 把 `/sync-api/*` 转发到同步服务。

生产构建：

```powershell
npm run build:mobile
```

输出在 `dist-mobile/`。部署到子路径时：

```powershell
$env:MOBILE_BASE = "/m/"
npm run build:mobile
```

## Android 安装包

`android:apk` 会构建手机 Web 包、同步到 Capacitor，并生成可安装的 debug APK：

```powershell
$env:JAVA_HOME = "C:\Program Files\Microsoft\jdk-21.0.13.103-hotspot"
$env:ANDROID_SDK_ROOT = "$env:LOCALAPPDATA\Android\Sdk"
$env:ANDROID_HOME = $env:ANDROID_SDK_ROOT
npm run android:apk
```

产物位于：

```text
android/app/build/outputs/apk/debug/app-debug.apk
```

仓库交付副本：

```text
artifacts/wensu-reader-0.1.0-debug.apk
```

当前包使用 Android debug 签名，包名 `com.yebian.reader`，minSdk 24，targetSdk 36。它适合直接安装验收，不是应用商店或正式分发所需的 release 签名包。

如果手机已经通过 USB 授权调试：

```powershell
adb install -r artifacts/wensu-reader-0.1.0-debug.apk
```

也可以把 APK 复制到手机，允许文件管理器“安装未知应用”后点击安装。连接局域网内的同步服务时，手机设置里的服务器地址要填写完整地址，例如：

```text
http://192.168.3.148:8787
```

Android 包允许调试阶段访问明文 HTTP，正式发布时应改用 HTTPS。

### USB 直连调试包

自用调试不需要在手机上填写服务器、笔记库 ID 或 Token。先在桌面端完成同步设置，再运行：

```powershell
npm run android:apk:usb
```

这个命令会读取桌面端当前的同步设置，生成仅适合本机自用的 USB 调试包：

```text
artifacts/wensu-reader-0.1.0-usb-debug.apk
```

手机通过 USB 连接并授权调试后运行：

```powershell
npm run mobile:usb
```

也可以直接双击仓库根目录的：

```text
启动手机同步.cmd
```

脚本会完成以下步骤：

1. 在本机 `127.0.0.1:8787` 建立到桌面端同步服务器的桥接。
2. 执行 `adb reverse tcp:8787 tcp:8787`，让手机里的 USB 调试包直接访问电脑。
3. 安装并启动 USB 调试包。
4. 保持同步连接，直到按 `Ctrl+C`。

后续需要重新构建、安装并启动时：

```powershell
npm run mobile:usb -- --build
```

USB 调试包会把本机同步凭据编入 APK，方便零配置调试。不要公开分发这个产物；正式发布包应重新构建，并通过安全配对流程获取凭据。

### WireGuard 无线直连

手机不想连接数据线时，可以给设备单独生成一份 WireGuard 配置。当前 Mate 60 Pro 使用：

- WireGuard 地址：`10.88.0.4`
- 同步服务器：`http://10.88.0.1:8787`
- 二维码：`artifacts/mate60pro-wireguard.png`
- 私有配置：`.sync/mate60pro.conf`

手机安装 WireGuard 后导入二维码，启用隧道，再安装：

```text
artifacts/wensu-reader-0.1.4-wireless-debug.apk
```

应用已经预置服务器地址、笔记库 ID 和 Token。使用时打开 WireGuard 的“文溯手机同步”隧道即可联网同步，关闭后仍可离线阅读。重新生成 APK：

```powershell
npm run android:apk:wireless
```

二维码和配置文件包含该手机独有的私钥，不要上传或公开分发。新增手机时应生成新的密钥和 `10.88.0.x` 地址，不要复用同一个配置。

## 与桌面同步

手机端只消费：

- `entity: "file"` 且扩展名为 `.md` 的 upsert/delete。
- `entity: "table:annotations"` 的 upsert/delete。

初次同步会读取操作历史，但只下载每个路径最终版本对应的 blob。后续同步按游标增量拉取。标注先在 IndexedDB 落盘，离线时进入 outbox；恢复网络后按现有 HLC 和行级 LWW 协议推送。

## 手机调试

Android 手机通过 USB 连接后：

```powershell
adb devices -l
adb reverse tcp:1422 tcp:1422
```

然后在手机浏览器打开：

```text
http://127.0.0.1:1422/mobile.html
```

Chrome/Edge for Android 可以在电脑的 `chrome://inspect/#devices` 中查看 DOM、Console、Network、IndexedDB 和 Service Worker。华为浏览器适合验证系统内核对选词、软键盘和安全区的实际表现。

## 当前边界

- 只同步 Markdown 正文和标注；HTML 笔记可以阅读，但不参与标注。
- 检索范围是已经下载到手机的笔记，不承担未缓存全库检索。
- 首次连接会下载当时笔记库的全部 Markdown 正文；大规模笔记库后续应增加“按文件夹/标签下载”或服务端过滤。
- 目前没有删除手机端标注的回收站，用户确认删除后即写入删除操作。
- PWA 的安装提示和 Service Worker 更新依赖 HTTPS；USB 调试中的 localhost 属于浏览器允许的开发例外。
