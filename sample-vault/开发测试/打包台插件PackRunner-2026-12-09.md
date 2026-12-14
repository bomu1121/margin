# 打包台插件 PackRunner（2026-12-09）

## 结论

已做一个只服务本机的私有插件 `packrunner.workbench` 0.1.0，把两个固定项目的分支切换、常用打包脚本、`dist` 整理和 `dist.zip` 生成收进文溯左侧「打包」页。宿主新增 `pack.read` / `pack.run` 两个窄能力，插件只负责界面和选择，不接触任意路径或 shell。

```text
打包台面板
  │ pack.read：projects / branches
  │ pack.run：switchBranch / build / cancel / openOutput
  ▼
宿主 packrunner_rpc（固定项目 + 固定 npm 脚本）
  ▼
dist 清理/改名 → 项目根目录 dist.zip
```

## 固定项目与预设

**管理端** `data-element-admin-web`（Vue CLI）：

- 固定 Node **16.20.2**，等价于原来的 `node16 npm run ...`；只改构建子进程 PATH，不改 nvm 全局版本。
- `build:test` → `dist/test`
- `build:test-193` → `dist/test`
- `build:prod-193` → `dist/production-193`
- `build:prod` → `dist/production`
- `build:prod-187` → `dist/production-187`

**算力端** `data-element-computing-web`（Vite）：

- 固定 Node **22.12.0**（项目 `.nvmrc`）。
- 同样五个脚本；并行构建 main / embed / workOrder，部分预设还带 portal-auth-sdk。
- 主包输出扁平 `dist/`。

## 构建前清理

- 默认开启，和构建后的“只保留本次环境”是两个独立开关。
- 管理端 `test-193` 直接运行项目已有的 `build:test-193:clean`：`rimraf node_modules/.cache dist/test && npm run build:test-193`。项目用 HardSource 缓存，而该环境当前输出到 `dist/test`，先清缓存和旧产物避免复用脏构建。
- 管理端其他预设由宿主只删除本次目标环境目录，保留 `node_modules/.cache`（项目已按构建命令隔离 HardSource 缓存）。
- 算力端普通预设由宿主删除 `dist`、`dist-embed`、`dist-workOrder`，193 预设额外删除 `dist-portal-auth-sdk`。

## dist 与 ZIP 规则

- 管理端：`production-193` / `production-187` 默认改名为 `production`，因为服务器脚本只认这个名称；默认清空 `dist` 中其他环境目录，只保留本次产物。ZIP 内保留 `dist/<env>/...`。
- 算力端：构建后不再裁剪扁平 `dist/`，直接把 `dist/` 连同外层目录压成 `dist.zip`。
- 新 ZIP 写入项目根目录 `dist.zip`。
- 需要改名的目标目录已存在时，先备份到 `%APPDATA%\com.yebian.notes\packrunner\backups\<project>\`；直接构建到同名目录（如 `build:prod` → `dist/production`）由构建工具覆盖，不再另备份。构建日志写入 `logs\`。

## 安全与交互边界

- 项目路径、预设脚本、Node 版本、清理策略、ZIP 布局都写死在宿主 `src-tauri/src/packrunner.rs`；插件不能传任意目录、任意命令或自定义环境变量。
- 方法白名单：`pack.read` 只有 `projects` / `branches`；`pack.run` 只有 `switchBranch` / `build` / `cancel` / `openOutput`。
- 只列本机分支；切分支前检查 `git status --porcelain`，有未提交改动直接拒绝，不自动 stash，不覆盖工作区。
- 构建实时显示日志和进度，可取消；Windows 取消用 `taskkill /PID /T /F` 杀进程树。
- 打开产物只在资源管理器中选中 `dist.zip`，不自动上传服务器。

## 已验证

- 插件 `npm run verify` 通过：JS **41.23 kB / gzip 15.11 kB**，CSS **17.64 kB / gzip 4.02 kB**，SDK **1.2.0 / `4e20c9984765`**。
- 宿主 `npx vue-tsc -b`、`cargo check --lib --no-default-features` 通过（仅有既有 warning）。
- 宿主 `packrunner` 单元测试 **7/7**：改名并只保留目标环境、保留其他环境、ZIP 保留 `dist/` 外层、目录名拒绝穿越、项目 Node 版本固定、预清理只删目标环境并保留缓存、扁平布局只有 193 预设才清 `dist-portal-auth-sdk`（测试 exe 注入 comctl32 v6 manifest 后直接运行）。
- 真实 dev 浅色 `/pack`：管理端分支 `buy_product/feature/home-metrics-compute`、提交 `d2e4b96`、19 个未提交改动时切分支按钮锁定；5 个预设正常显示；顶部 Node **16.20.2**，`test-193` 卡片命令为 `npm run build:test-193:clean`，清理提示写明含 HardSource 缓存；既有 `dist.zip` 约 **30.2 MB**。算力端分支 `datagroup/deploy_test`，顶部 Node **22.12.0**，`prod-193` 卡片命令为 `npm run build:prod-193`，清理提示为删除 dist/embed/workOrder/193 SDK。截图 `shots/packrunner-final-admin.png` / `shots/packrunner-final-computing.png`。
- 浅/深色插件站点预览截图在 `shots/packrunner-light.png` / `shots/packrunner-dark.png`，使用模拟数据；真实宿主浅色见上面的 `packrunner-final-*.png`。
- 补了两处稳定性修复：git/taskkill 子进程加 `CREATE_NO_WINDOW` 避免闪控制台；构建成功后的状态刷新失败只提示刷新问题，不覆盖成功结果。

## 诚实边界

- **没有由插件真正执行过一次 `npm run build:*`**。现有验收是真实 dev 的只读冒烟，避免覆盖两个项目的 `dist` / `dist.zip`；第一次真实打包需要用户确认后再跑。
- Windows-only，两个项目路径硬编码；换机器或换项目要改 Rust，不做通用打包器，不承诺市场分发。
- 算力端并行子包失败仍以 npm 汇总日志为准，没有逐子包结构化结果。
- 插件仓库 `D:\Develop\packrunner` 目前不是 git 仓库，也没有远端。
- 分支切换只支持本机已有分支；工作区脏时不会帮忙 stash。

## 关键位置

- 宿主后端：`src-tauri/src/packrunner.rs`
- 宿主入口：`src/views/PackPaneView.vue`、`src/router.ts`、`src/App.vue`
- 插件仓库：`D:\Develop\packrunner`
- 已安装：`%APPDATA%\com.yebian.notes\plugins\packrunner.workbench\`
