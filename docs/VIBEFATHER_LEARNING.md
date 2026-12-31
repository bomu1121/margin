# VibeFather 学习模块

VibeFather 学习模块分成两条线：

- **笔记链路**：教程入口、8 个分类下的 72 篇概念笔记、学习地图和整理约定保存在笔记库的 `VibeFather学习/` 目录，正文只来自用户手动复制、粘贴、截图或手动保存的本地 HTML 提供的材料。
- **狭隘插件模块**：内置插件 `vibefather.workbench` 负责教程入口（分类、概念卡片、补全进度）、手动导入的本机 HTML 草稿（归类、预览、删除）、项目条目、本地源码目录关联、启动方式检测、一键启动/停止和运行日志。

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
- 实战项目笔记：`sample-vault/VibeFather学习/实战项目/`（按组件/模板项目单独成篇，不计入 72 篇概念进度）。
- 学习地图：`sample-vault/VibeFather学习/00-VibeFather学习地图.md`。
- 整理约定：`sample-vault/VibeFather学习/01-取材与整理约定.md`。
- 排序隔离：主笔记侧栏仍可展开 `VibeFather学习/` 目录切换概念笔记；该目录内固定按 `教程序号/XX-YY` 标签（无编号的入口/说明按路径）排序，不随主库「名称 / 时间」排序、文件路径或修改时间变化。教程入口与概念卡片也用同一顺序；默认打开的笔记优先主笔记库，避免 VibeFather 笔记因日期排序抢占首篇。笔记仍保存在同一笔记库中，以保留笔记链接、搜索、标注和版本能力。
- 插件源文件：`src-tauri/plugins/examples/vibefather.workbench/`。
- 宿主启动器：`src-tauri/src/vibefather.rs`，项目数据为 `%APPDATA%\com.yebian.notes\vibefather\projects.json`，导入草稿数据为同目录下的 `imports.json`。

## 教程链路

1. 用户手动复制网站内容、手动截图，或把手动保存的本地 HTML 文件放到本机并告知路径，说明主题、页面标题或要重点回答的问题。
2. 整理者只依据这份本地材料工作，先标明来源边界。
3. 按「一句话结论 → 原文要点 → 概念与术语 → 结构图/对照表 → 实践清单 → 边界与待核对」组织成教程笔记。
4. 每个概念放入 `VibeFather学习/教程/<分类>/`，使用标签 `来源/VibeFather`、`模块/VibeFather学习`、`类型/教程概念`、`教程分类/<分类>`、`状态/待补全|已补全`；同时回填教程入口。
5. 插件「教程入口」页签读取概念笔记的标题、分类、路径和状态，按 8 个分类展示概念卡片与补全进度，点击后回跳 `#/note/<id>`；不复制正文、不抓取网页。

## 笔记阅读模板

`VibeFather学习/` 目录下或带 `模块/VibeFather学习` 标签的笔记会自动使用专属阅读模板（`src/styles/vibefather.css` 中的 `.vf-study-layout` / `.vf-study-note`）：标题与正文采用源文章页的 Bricolage Grotesque 标题、Inter 正文（Sora 回退）和 JetBrains Mono 等宽字体，浅灰底、白色面板、青绿强调色与圆角卡片；H2/H3、对比表、提示框、提示词代码卡、FAQ 卡、Pro 指令包卡、关联概念卡片和文末标签区分别排版，并支持应用深色模式。其他模块或普通笔记不会命中这些样式。文末「顺便把这些关联概念也搞明白」直接复用教程入口的概念卡片样式（标题、字数、进入箭头；待补全时显示状态），两者都来自 `src/lib/vibefather.ts` 的同一套概念元信息。

模板笔记的配图放在笔记库的 `VibeFather学习/媒体/`，正文用相对路径引用，不请求外网；这些图片在 vault 文件面内，会随笔记一起云同步。旧版 `public/vibefather-media/` 仅作历史回退，不再作为新配图的存放位置；`tools/migrate-vibefather-media.mjs --write` 可把旧引用迁移进笔记库。文章里的长标题和顶部元信息可通过 HTML 注释 `vf-title`、`vf-kicker` 提供，阅读模板会分别渲染为标题和标题上方的信息行。

`tools/vibefather-html-to-markdown.py` 默认把本地 HTML 引用的图片复制到 `--vault` 下的 `媒体/` 目录，并写入相对该笔记的 Markdown 图片路径，所以新整理的概念笔记不需要再依赖应用安装包里的图片资源。

提示词/指令用围栏代码块 ```` ```vf-prompt 标题 | 徽标 | 复制按钮文字 ```` 包裹，模板会渲染成带卡片头部、徽标、复制图标和可用复制按钮的指令卡；紧跟在卡片后的说明段落会自动收进卡片底部作为 footer（也可写在第四个 `|` 参数里）。模板命令用 ```` ```vf-command 说明 | 复制按钮文字 ````，渲染为终端命令条。`复制提示词`、`复制完整指令`、`复制命令` 都走应用内剪贴板，不发起网络请求。

## 手动导入 HTML 草稿

1. 用户自己在浏览器中打开来源页面，手动 `Ctrl+S` 保存为 `.html` / `.htm`，或在页面上选中正文后手动 `Ctrl+C` 复制。
2. 在「VibeFather 学习」插件面板切到「手动导入」页签：选择本地 HTML 文件（支持一次多个），或把剪贴板内容粘贴到粘贴区。
3. 插件只在本地解析：优先取 `main / article` 正文，移除脚本、样式、导航、表单、图片和所有外部资源；需要保留的图片说明只以 alt 文字占位，不发起任何请求。同时移除源文章里的「看懂了？拿这些现成模板直接开做」「来源与整理说明」「关联」等推荐或说明区块，保留「顺便把这些关联概念也搞明白」并交给笔记模板渲染为概念卡片。
4. 根据页面标题 / 一级标题 / 文件名尝试匹配 72 个教程概念；未匹配的条目停在待保存队列，由用户在选择框手动归类。
5. 点击「存入本机草稿」后，草稿按分类与概念归位，保存在本机 `imports.json`；可打开预览或删除。此阶段**不写入笔记库**，也不改变任何概念笔记。
6. 后续改写为 Markdown 并写入 `VibeFather学习/教程/<分类>/` 属于独立步骤；当前版本只保留本机 HTML 草稿，不自动改写或覆盖概念笔记。

内置插件 `vibefather.workbench` 已升到 `0.3.5`。进入 VibeFather 学习页时会自动同步内置插件文件；权限和已有笔记保持不变。教程入口页在项目存在时还会显示「实战项目」区域，可直接打开关联笔记、一键启动/停止、打开本地预览或跳转到项目详情。项目页与手动导入页也已统一到教程入口的浅灰画布、白色圆角面板与浅色日志面板风格。项目条目新增「项目介绍」字段（`intro`，最多 4000 字，支持用 `- ` 分行列要点），保存于本机 `projects.json`；项目页会直接展示这段介绍，关联的完整笔记与提示词降为介绍区底部的补充入口，旧版没有 `intro` 的项目数据保持兼容。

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

## 已接入实战项目

- **动画表单输入组件库**：笔记 `sample-vault/VibeFather学习/实战项目/01 动画表单输入组件库.md` 是 `格式/HTML` 的 HTML 笔记，以用户手动保存的组件页面 HTML 为底稿做减法（去掉站点导航/页脚、换肤推广、相关组件、Pro 引流和失效外链），保留原站视觉样式、提示词/设计规范与正文；为适应应用内笔记宽度，原网页右侧标题/信息栏上移为顶部标题与紧凑元信息条，正文按约 990px 阅读宽度单列居中。来源另含手动下载的 `animated-form-inputs-kit.zip`。源码解压在本机 `D:\Documents\VibeFather学习资料\项目源码\animated-form-inputs-kit`，已登记为本地项目并关联该笔记，启动方式 `npm run dev`，支持一键启动与本地预览。源码包许可证限定为本机定制/交付，不得作为模板或提示词包再分发。

## 窄能力与权限

| 能力 | 权限 | 方法 |
| --- | --- | --- |
| `vibefather.read` | `vibefather:read` | `tutorials` `snapshot` `imports` `importDetail` `inspectFolder` `logs` |
| `vibefather.manage` | `vibefather:manage` | `pickFolder` `saveProject` `deleteProject` `saveImport` `deleteImport` |
| `vibefather.run` | `vibefather:run` | `start` `stop` `openPreview` `openFolder` |

插件清单只声明这三项权限；面板不声明 `network:` 权限，不联网、不读任意文件、不执行任意命令。笔记打开通过宿主的 `host:open-note` 桥接，只允许跳到当前笔记库中存在的笔记 ID。
