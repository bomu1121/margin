# VibeFather 学习模块

VibeFather 学习模块分成两条线：

- **笔记链路**：教程入口、8 个分类下的 72 篇概念笔记、学习地图和整理约定保存在笔记库的 `VibeFather学习/` 目录，正文只来自用户手动复制、粘贴或截图提供的材料。
- **狭隘插件模块**：内置插件 `vibefather.workbench` 负责教程入口（分类、概念卡片、补全进度）、项目条目、本地源码目录关联、启动方式检测、一键启动/停止和运行日志。

## 不可越过的边界

- 不打开、不访问、不抓取、不自动请求 `vibefather.ai` 及其中的任何链接。
- 不通过内置浏览器、命令行、搜索接口、模型记忆或任何网络工具补全网站资料。
- 插件不下载项目源码，也不接收任意 shell 命令或任意工作目录。
- 只管理用户在本机选择并保存的项目目录；项目条目和运行配置保存在应用数据目录，不随笔记库同步。

## 入口与目录

- 应用入口：左侧导航「VibeFather 学习」/ `#/vibefather`。
- 插件 ID：`vibefather.workbench`。
- 笔记库目录：`sample-vault/VibeFather学习/`（其他笔记库可以使用同名目录或 `模块/VibeFather学习` 标签）。
- 教程入口：`sample-vault/VibeFather学习/02-Vibe-Coding教程入口.md`。
- 概念笔记：`sample-vault/VibeFather学习/教程/<分类>/`（72 篇，每篇一个概念）。
- 学习地图：`sample-vault/VibeFather学习/00-VibeFather学习地图.md`。
- 整理约定：`sample-vault/VibeFather学习/01-取材与整理约定.md`。
- 插件源文件：`src-tauri/plugins/examples/vibefather.workbench/`。
- 宿主启动器：`src-tauri/src/vibefather.rs`，数据目录为 `%APPDATA%\com.yebian.notes\vibefather\projects.json`。

## 教程链路

1. 用户手动复制网站内容或手动截图并发送到对话中，说明主题、页面标题或要重点回答的问题。
2. 整理者只依据这份材料工作，先标明「用户手动复制」的来源边界。
3. 按「一句话结论 → 原文要点 → 概念与术语 → 结构图/对照表 → 实践清单 → 边界与待核对」组织成教程笔记。
4. 每个概念放入 `VibeFather学习/教程/<分类>/`，使用标签 `来源/VibeFather`、`模块/VibeFather学习`、`类型/教程概念`、`教程分类/<分类>`、`状态/待补全|已补全`；同时回填教程入口。
5. 插件「教程入口」页签读取概念笔记的标题、分类、路径和状态，按 8 个分类展示概念卡片与补全进度，点击后回跳 `#/note/<id>`；不复制正文、不抓取网页。

## 项目启动

1. 用户自己把项目源码准备到本机目录，在插件里点击「添加项目」并选择该目录。
2. 宿主只读取目录并检测可启动入口：
   - `package.json` 的脚本（`npm / pnpm / yarn / bun run <script>`）；
   - 根目录或 `dist/` 下的 `index.html` 静态入口；
   - 常见 Node 入口（`server.js / app.js / index.js / main.js`）；
   - 常见 Python 入口（`main.py / app.py / run.py / server.py`）。
3. 项目通过下拉框关联一篇教程笔记；来源页面只作标识保存和复制，不自动打开。
4. 保存时宿主重新检测目录，只接受实际检测出的启动方式；启动时重新校验，目录变化则要求重新选择。
5. `package-script` 首次启动且缺少 `node_modules` 时，宿主先运行对应包管理器的 `install`，再启动脚本；日志实时回显，支持停止并杀掉进程树。
6. 宿主从日志识别 `localhost / 127.0.0.1` 地址，供「打开本地预览」调用系统浏览器；静态项目直接打开本地入口文件。

## 窄能力与权限

| 能力 | 权限 | 方法 |
| --- | --- | --- |
| `vibefather.read` | `vibefather:read` | `tutorials` `snapshot` `inspectFolder` `logs` |
| `vibefather.manage` | `vibefather:manage` | `pickFolder` `saveProject` `deleteProject` |
| `vibefather.run` | `vibefather:run` | `start` `stop` `openPreview` `openFolder` |

插件清单只声明这三项权限；面板不联网、不读任意文件、不执行任意命令。笔记打开通过宿主的 `host:open-note` 桥接，只允许跳到当前笔记库中存在的笔记 ID。
