# 数据同步方案（Yebian Cloud Sync）

> 目标：把页边笔记的全部用户数据放到自己的服务器上，多台设备始终一致，**不需要用户手动解决冲突**。
> 本文是选型结论 + 协议 + 落地计划。实现见 `src-tauri/src/sync/` 与 `sync-server/`。

---

## 0. 结论（先看这里）

**方案：服务器权威的「有序操作日志 + 本地 SQLite 物化」同步层，分记录面和文件面两条数据流。**

- **记录面**：`yebian.sqlite` 里的业务表按「行级 LWW（Last-Writer-Wins）+ 墓碑 + HLC（混合逻辑时钟）」同步。
- **文件面**：vault 里的 Markdown / JSON / 图片（`png/jpg/jpeg/webp/gif/bmp/avif/svg`）按「内容寻址 blob（SHA-256）+ 路径清单 LWW」同步，包含 `Attachments/` 与白板资源目录；文件删除、空目录创建、目录删除、重命名和移动都进入同一个操作日志。正文并发修改保留双方内容，不要求用户操作。
- **服务端**：只做「幂等、去重、按序追加的加密日志 + blob 仓」，不跑业务逻辑。TLS + 每库 token；协议把 payload 当不透明字节，后续加端到端加密不需要改服务端。
- **冲突策略**：全部自动。LWW 决定同一行的最终值；被覆盖的一方写进 `sync_conflicts` 留档，用户不需要点任何按钮。文件冲突保留失败方的 blob，删除与本地修改并发、文件与目录同路径冲突都保留本地内容，永不静默丢数据。

**为什么这是「不是权宜之计」的解法**：

1. 它符合 2026 年行业已经收敛的形态：服务器是权威源，客户端是本地缓存（Zero / PowerSync / ElectricSQL 都是这个方向）；我们只是把它做成适合本项目的 Rust + SQLite 版本。
2. 协议是「操作日志 + 不透明 payload + 内容寻址 blob」，所以后面的 **端到端加密、共享笔记库、Web 端、正文协同编辑** 都能在不改服务端的前提下逐层加上。
3. 服务端只有两张表（ops / blobs）和四个接口，部署、备份、迁移都简单；将来数据量上来可以整体换 Postgres，客户端协议不变。

**不选现成引擎的原因**（详见 §2）：

- `cr-sqlite` 在 2026 年已事实停更（作者加入 Rocicorp 做 Zero），不适合作为长期底座。
- `PowerSync / Zero / ElectricSQL` 都以 Postgres 为中心，并要求同步引擎接管客户端数据库/查询。本项目是 Rust 后端直接 `rusqlite` 写业务表和文件 vault；迁过去等于重写数据层，并引入 Postgres + 一个额外常驻服务。ElectricSQL 还是只读同步，离线写要自己做。
- `Syncthing / 网盘` 只能同步 SQLite 文件本身，WAL + 多端并发写会损坏，也无法做行级合并。
- `Automerge / Loro / Yjs` 是协作文档 CRDT，适合正文字符级合并；但把关系型数据整体改成文档是重写，且元数据会膨胀。本应用正文**不在应用内编辑**，当前收益不足以承担这个迁移；协议已为将来接入它留了口子（见 §8）。

---

## 1. 本项目要同步什么

两个数据库：

| 库 | 路径 | 是否同步 | 原因 |
| --- | --- | --- | --- |
| 用户库 | `%APPDATA%\com.yebian.notes\yebian.sqlite` | **是** | 标注、设置、事实、史料、引用、任务、订阅、提示词等全部用户数据 |
| 索引库 | `%APPDATA%\com.yebian.notes\yebian-index.sqlite` | **否** | 派生数据，每台设备本地重建；同步它只会制造冲突和体积 |

文件面：vault 目录下的非隐藏 Markdown、JSON 与图片（扩展名 `png/jpg/jpeg/webp/gif/bmp/avif/svg`）。`Attachments/` 以及白板资源所在的普通目录同样在同步范围内。`.trash/`、`.yebian/`、`.git/`、`node_modules/`、`target/`、`.obsidian/` 与点号开头的隐藏文件/目录不同步。PDF、音频等其他附件不在当前同步契约内。

VibeFather 学习笔记的配图存放在 vault 的 `VibeFather学习/媒体/`，正文用相对路径引用，因此会和笔记一起作为 blob 同步。只打包在应用资源目录、位于 vault 之外的静态图片不属于文件面，不会被同步。

目录本身也同步：非隐藏目录作为独立的 `dir` 实体会上传/拉取，因此空目录创建、目录删除、重命名（删除旧路径 + 新建新路径）和移动都能跨设备生效。超过 64 MiB 的文件、读取失败的文件、符号链接不会被当成“已删除”推给其他设备；符号链接之下的路径也不会触发远端删除。

### 1.1 用户库里的表怎么分类

| 类别 | 表 | 同步 | 说明 |
| --- | --- | --- | --- |
| 标注/设置 | `annotations`, `settings` | 是 | 设置里的密钥、本机路径要过滤（§6） |
| 问笔记对话 | `chat_threads`, `chat_messages` | 是 | 线程按 id LWW；消息按 id 追加；删除是墓碑；API Key / 向量缓存不同步 |
| 事实 | `facts`, `note_fact_mentions`, `fact_sources`, `fact_evidence`, `fact_checks`, `fact_relations`, `fact_merges`, `fact_splits`, `fact_conflict_resolutions`, `fact_reviews`, `fact_meta` | 是 | 合成事实/合并/拆分是用户资产 |
| 史料 | `history_events`, `sources`, `source_passages`, `citations`, `history_meta`, `history_search_candidates` | 是 | 候选也是用户劳动成果 |
| 制作 | `production_jobs`, `production_prompts`, `production_prompt_versions`, `production_model_prices`, `production_subscriptions`, `production_seen_videos`, `production_usage_events` | 是 | 任务历史/提示词/订阅/月度账本跟着走 |
| 待看 | `watch_folders`, `watch_videos` | 是 | B 站收藏夹与待看视频按主键 LWW；删改跟随同步 |
| WeekPane | `weekpane_reports` | 是 | 日报/周报记录、手改正文、分组/标签/置顶按 id 整行 LWW；删除走墓碑；最近项目和当前项目选择是设备本地路径，留在 `weekpane/recent.json` 不同步 |
| 设备本地 | `production_steps`, `production_logs`, `production_checkpoints`, `history_page_cache` | **否** | 运行日志、断点、页面缓存是设备本地的；断点续跑不应跨设备抢 |
| 索引 | `notes`, `notes_fts`, `index_meta` | 否 | 派生 |

> `production_subscriptions` / `production_seen_videos` / `production_jobs` 里的 `vault_path` 是设备本地路径。同步时把它归一化成 `__VAULT__` 占位符，应用时换回本机路径，否则两台机器会互相插入重复行。

---

## 2. 选型对比（2026 年现状）

| 方案 | 形态 | 离线多端写 | 能处理文件 vault | 改造成本 | 长期风险 | 结论 |
| --- | --- | --- | --- | --- | --- | --- |
| Syncthing / Nextcloud / 网盘 | 文件级 | 会冲突 | 是 | 低 | SQLite WAL 并发写损坏，无行级合并 | 否 |
| 直接同步 SQLite 文件 | 文件级 | 损坏风险 | 否 | 低 | 不可用 | 否 |
| cr-sqlite | SQLite 扩展 CRDT | 是 | 否 | 中 | **已事实停更**（作者加入 Rocicorp；仅 Fly.io 私有 fork 在用） | 否 |
| PowerSync | Postgres → 客户端 SQLite | 是（写回自建 API） | 否 | 高 | 需 Postgres + 常驻服务 + 客户端 SDK 接管 DB | 否（本机 Rust 数据层不匹配） |
| Zero (Rocicorp) | Postgres → 客户端缓存 | 乐观写 + 服务端 mutator | 否 | 高 | Postgres-only；客户端模型偏 Web/JS | 否 |
| ElectricSQL | Postgres → 客户端只读 | **只读**，写要自建 API | 否 | 中高 | 不解决离线写队列/冲突 | 否 |
| Automerge / Loro / Yjs | 文档 CRDT | 是 | 需要另做 | 很高（数据模型重写） | 元数据膨胀；SQL 查询丢失 | 否（作为正文 CRDT 的将来选项） |
| **自研：服务器权威 op log + 本地 SQLite 物化** | 记录面 LWW + 文件面 CAS | 是 | 是 | 中（约 1500 行核心） | 自己要维护同步协议 | **是** |

关键判断：本项目的同步量很小（标注/事实是几百到几万行，正文是文本），**性能不是瓶颈，数据层兼容性和长期可控性才是**。自研 op log 能让现有业务表、现有 Rust 写路径、现有文件 vault 都原样保留。

---

## 3. 架构

```
┌────────────── 设备 A ──────────────┐        ┌──────── 你的服务器 ────────┐
│ yebian.sqlite (权威本地副本)        │        │ sync-server (Rust/axum)    │
│  ├─ 业务表                         │  HTTPS │  ├─ vaults(token_hash)     │
│  ├─ sync_state (cursor/device)     │ ─────► │  ├─ ops(vault,seq,op_id,   │
│  ├─ sync_shadow (行 hash + HLC)    │  推送  │  │      hlc,payload)        │
│  └─ sync_conflicts (冲突留档)      │ ◄───── │  └─ blobs/<vault>/<sha256> │
│ vault/*.md (文件面)                │  拉取  │                            │
└────────────────────────────────────┘        │ 只有追加日志 + blob 仓     │
                                              │ 不解析业务 payload          │
┌────────────── 设备 B ──────────────┐        └────────────────────────────┘
│ 同一套本地结构，独立 device_id     │
└────────────────────────────────────┘
```

- **服务器是权威排序，客户端是本地物化**：服务器给每条 op 一个单调 `seq`；客户端按 `seq` 拉取，按 HLC 做 LWW。
- **推送幂等且整批确认**：op 有全局唯一 `op_id`；同 `op_id` 同内容重试幂等，同 `op_id` 不同内容整批拒绝；整批先校验再在单个事务里落库，不会留下半批。客户端只有在响应的 `accepted` 包含本次全部 `op_id` 后才提交本地 shadow。
- **两阶段同步**：先 diff 本地 → 上传缺失 blob → 推送 op；再拉远端 op → 应用。两个方向都用同一套 op 格式。
- **删除是一等操作**：文件与目录的删除都写 `delete` op；同一批里删除排在新建之前，文件删除先于目录删除，目录从深到浅；目录创建/恢复从浅到深。路径在文件和目录之间切换时先删旧类型再建新类型。
- **blob 完整性**：上传时服务端校验 SHA-256，先写唯一临时文件并 `sync_all`，再原子 rename；下载时客户端与服务端都校验 SHA-256。blob 缺失或损坏不会被当成成功。
- **离线**：所有本地写先落 SQLite，同步是后台附加动作；断网只影响「什么时候同步」，不影响使用。

---

## 4. 协议

### 4.1 时钟与顺序

每条 op 带一个 **HLC**，编码成可字典序比较的字符串：

```
{物理毫秒:013}-{逻辑计数:005}-{device_id}
例：0001794068583104-00000-b3f2...
```

- 同一行多版本时，HLC 大者胜；物理时间相同用计数，再相同用 device_id 决出确定赢家。
- HLC 在客户端生成；服务器不信任也不改写它，只按到达顺序分配 `seq`。
- 这样即使两台设备时钟有偏差，也有一个确定的、所有人一致的胜负，不需要人工裁决。

### 4.2 op 格式

```json
{
  "op_id": "uuid",
  "entity": "table:annotations",     // 或 "file" / "dir"
  "pk": "note_id\u001fblock_id",      // 表的主键拼接；file/dir 用相对路径
  "kind": "upsert" | "delete",
  "hlc": "0001794068583104-00000-设备",
  "payload": { ... },                // 记录 upsert 是整行；file 是 {path,hash,size}；dir 是 {path}
  "codec": "json"                    // 预留 "xchacha20poly1305"，服务端不解析
}
```

- **payload 对服务端不透明**。现在 `codec=json`，将来开启 E2E 只改客户端编码；服务端仍按字节存储和转发。
- 行级整行覆盖（而不是字段级 diff），因为本项目的冲突面主要是「同一行谁最后改」，整行 LWW 足够且实现简单。
- `file` 的 upsert 指向一个已上传的 SHA-256 blob；`file`/`dir` 的 delete 也携带 `{path}`，用于让对端定位与安全检查，但删除的判定只看 entity + pk。
- `dir` 的 `pk` 与 `payload.path` 都是规范化后的相对路径（`/` 分隔）；目录 upsert 的 `row_hash` 是该 payload 的 canonical JSON 哈希。

### 4.3 接口

所有接口要求 `Authorization: Bearer <vault-token>`；`{vault}` 必须与 token 绑定的库一致。

| 方法 | 路径 | 作用 |
| --- | --- | --- |
| `POST` | `/v1/vaults/{vault}/ops` | 推送一批 op；整批校验后事务写入；同 `op_id` 同内容幂等、不同内容整批拒绝；返回 `{accepted:[op_id]}` |
| `GET` | `/v1/vaults/{vault}/ops?cursor=&limit=` | 按 `seq` 升序拉取；返回 `{ops:[...], cursor, has_more}` |
| `GET` | `/v1/vaults/{vault}/snapshot` | 返回当前最新的 `{files, annotations, dirs, cursor}`，供首次/手机快照使用 |
| `PUT` | `/v1/vaults/{vault}/blobs/{sha256}` | 上传 blob；服务端校验 SHA-256；已存在且校验通过时幂等，缺失或损坏时临时文件 + `sync_all` + 原子 rename |
| `GET` | `/v1/vaults/{vault}/blobs/{sha256}` | 下载 blob；服务端读取后再次校验 SHA-256，损坏返回错误 |
| `GET` | `/v1/health` | 健康检查（不需要 token） |

`cursor` 是服务器 `seq`，不是 HLC。客户端只记「我拉到哪」，不参与冲突判定。

推送响应必须是 2xx 且包含字符串数组 `accepted`；客户端会检查本次发送的每一个 `op_id` 都在其中。缺字段、非数组、非字符串或漏掉任一 `op_id` 都视为推送失败，本地 shadow 不提交、下一轮重试，避免“服务端没收到但客户端以为已同步”的静默丢变更。

### 4.4 鉴权与部署

- 每个笔记库一个随机 token（32 字节），服务端只存 SHA-256。
- TLS 由反向代理终止（Caddy / Nginx），服务端默认只监听 `127.0.0.1:8787`。
- 创建库：`create-vault` 是第一个参数，打印一次 `vault_id` + `token`，客户端填一次。
- 备份：SQLite 在线备份或 Litestream；blobs 目录 rsync。

```bash
cd sync-server
cargo build --release

# 1. 建库（只打印一次 token，自己保存好）
./target/release/yebian-sync-server create-vault demo \
  --db ./data/sync.sqlite --blobs ./data/blobs

# 2. 启动（建议前面挂 Caddy 做 HTTPS）
./target/release/yebian-sync-server \
  --db ./data/sync.sqlite --blobs ./data/blobs --bind 127.0.0.1:8787
```

客户端在「制作 → 设置 → 云同步」填服务器地址、笔记库 ID、Token，保存后点「立即同步」。

---

## 5. 冲突规则（全部自动，无需用户操作）

| 数据 | 规则 | 用户需要做什么 |
| --- | --- | --- |
| `settings` | 每个 key 独立 LWW | 无 |
| `annotations` | 按 `id` LWW；删除是墓碑 | 无 |
| `chat_threads` / `chat_messages` | 线程按 `id` 整行 LWW；消息按 `id` 追加；删除是墓碑；不同设备对同一笔记新建的线程会并存 | 无 |
| `facts` 等事实表 | 按 `id` 整行 LWW；合并/拆分是带 `undone_at` 的操作行，重复应用幂等 | 无 |
| 同 `normalized` 事实并发创建 | 由服务端 `seq` + HLC 决出保留行；另一行进 `sync_conflicts`，不静默丢 | 无 |
| 史料/引用/候选 | 按 `id` LWW；删除墓碑 | 无 |
| 制作任务/订阅 | 按主键 LWW；`vault_path` 归一化 | 无 |
| 笔记文件 | 路径清单 LWW；同路径并发改内容时保留本机版本，远端版本写进 `sync_conflicts` 并保留 blob | 无 |
| 文件删除 vs 本地修改 | 本机文件相对 shadow 有改动时保留本机内容并记录冲突，远端删除不生效；本机未改动才删除 | 无 |
| 目录 | 目录 upsert/delete 参与 HLC LWW；空目录可被远端删除，重命名/移动表现为旧路径 delete + 新路径 upsert | 无 |
| 远端删目录但本地非空 | 不递归删除本地内容：保留目录与文件，记录冲突并把目录 shadow 落为 deleted；下一次同步重新发布该目录（可能多一轮才完全收敛） | 无 |
| 同路径文件/目录类型冲突 | 本地是文件、远端要建目录（或反过来）时保留本地实体、记录冲突，并把冲突类型的 shadow 落为 deleted，避免两端反复互相删除 | 无 |
| 隐藏笔记 | 本地 `隐藏: true` 优先：远端同路径版本若没有隐藏标记，不覆盖本地文件；写入 `sync_conflicts`，下一次 push 用新 HLC 重新发布隐藏版。远端仍是隐藏版的更新正常应用 | 无 |
| 正文并发编辑 | 当前版本：路径级 LWW + 冲突留档（失败方 blob 保留在服务器，冲突内容可恢复），不做块级自动合并 | 无 |

隐藏规则同时覆盖正常同步和首次同步。它保护的是“已经隐藏的一端”：如果另一台机器把整篇旧文件重传上来，隐藏端会保留隐藏版并在下一轮 push 中重新胜出；要真正取消隐藏，需要先在本机去掉 frontmatter 标记（当前没有 UI 入口）。

**「不用手动解决」的定义**：任何冲突都有确定的自动结果；被覆盖的数据进 `sync_conflicts` 可查，界面不弹「请选择保留哪份」。这比网盘的 conflict copy 更省事，也比纯 LWW 更安全。

### 5.1 首次同步（新设备第一次连接）

`cursor = 0` 且 `sync_shadow` 为空时，本次同步先**拉后推**，避免本地旧版本先写进服务器：

| 情况 | 结果 | 留档 |
| --- | --- | --- |
| 服务器有、本地没有 | 拉到本地 | 无 |
| 本地有、服务器没有 | 合并后由 push 上传 | 无 |
| 两边同 `id` / 同路径、内容不同 | 按下面的规则判胜负，只保留赢家 | 输家写 `sync_conflicts` |
| 服务器删了、本地还有 | 保留本地，push 重新上架 | 写 `sync_conflicts` |

同 key 的胜负规则：

- **记录行**：两边都有数值 `updated_at` 时，大的赢；相等或没有该列时，服务器赢。
- **文件**：本地文件 mtime 与远端 op 的 HLC 物理时间比，新的赢；相等时服务器赢。
- **目录**：本地已有目录对远端目录删除时保留本地目录并重新发布；两端都有目录时取并集（空目录也会被创建），不做递归删除。
- 输家无论在本机还是服务器，都写进 `sync_conflicts`；**文件冲突额外把输家内容复制到 `vault/.yebian/conflicts/<毫秒时间戳>/<相对路径>`**，不需要用户点任何按钮。

首次同步完成后，后续走正常的 HLC LWW（上表）。`sync_shadow` 有记录或 `cursor > 0` 时不会再次进入首次同步分支。

---

## 6. 安全与隐私

- **默认不同步的秘密**：`settings` 里含 `api_key` / `cookies` / `account` / `token` / `secret` 的键、以及 `vault_path` / `index_root`，一律不上传。原则是「用户内容同步，设备凭据不同步」。
- **设备本地设置**：`production.ffmpeg_path`、`production.auto.autostart`、`production.auto.daily_cap_v2` 也是本机事实，不上传。2026-11-14 的故障正是 `production.ffmpeg_path` 被另一台机器的路径覆盖，导致本机 11 个自动任务同时找不到 ffmpeg；现在设置页的 ffmpeg 路径只影响本机，并由运行时自动发现/修正（见 `docs/SUBSCRIPTION_RELIABILITY.md`）。
- **传输**：TLS；token 只存哈希。
- **服务端不解析 payload**：为 E2E 留路。E2E 开启后，token 只用于路由，内容用库密钥（XChaCha20-Poly1305）加密；新设备用一次性恢复码配对。
- **体积上限**：单 blob 默认 64 MiB；单批 op 默认 2 MiB；超限拒绝并提示，不静默截断。
- **路径安全**：应用远端文件前校验 `rel_path` 不含 `..`、不以 `/` 或盘符开头，且落在 vault 内。

---

## 7. 客户端集成

新增三张本地表（在 `yebian.sqlite`，不参与同步）：

```sql
sync_state(id CHECK(id=1), vault_id, device_id, cursor, server_url, token)
sync_shadow(entity, pk, row_hash, hlc, deleted, PRIMARY KEY(entity, pk))
sync_conflicts(id, entity, pk, local_json, remote_json, remote_blob, created_at)
```

同步循环：

0. `first sync`：`cursor = 0` 且 `sync_shadow` 为空时，先拉取服务器全部 op 并按 §5.1 合并，再把 cursor 推到远端末尾；之后才进入下面的 diff → push → pull。这样本地从未见过服务器的旧副本不会先覆盖远端。
1. `collect`：读取所有同步表的当前行，规范化 `vault_path`，按 `(entity, pk)` 算 canonical JSON 的 SHA-256。
2. `diff`：和 `sync_shadow` 比。新增/变化 → 生成 upsert op；影子有而本地无 → 生成 delete op。vault 扫描同时收集文件、目录、超限文件与 blocked（符号链接等）路径；超限或 blocked 路径不会被误判为删除。输出顺序固定为：删除（文件先于目录、目录深到浅）→ 文件 upsert（按路径）→ 目录 upsert（浅到深）。
3. `push`：先上传缺失 blob（客户端校验 SHA-256），再推送 op；服务器整批确认后客户端才提交本地 shadow 和 blob 上传记录。响应缺少 `accepted` 或漏掉任一 `op_id` 时视为失败并重试。
4. `pull`：从 `cursor` 拉远端 op。
5. `apply`：跳过自己的 op；`shadow.hlc >= op.hlc` 跳过；否则写入/删除，并更新影子。若本机这一行在影子之外还有未同步修改，保留本机、把远端写进 `sync_conflicts`（本地优先，不丢）。文件与目录同路径冲突时保留本地实体，记录冲突并把该类型 shadow 落为 deleted，防止 ping-pong。
6. `commit cursor`。只有整批应用成功才推进 cursor。

配置与状态：`configure()` 切换到不同的 server URL 或 vault_id 时会清空 `sync_shadow`、`sync_blobs`、cursor、HLC 和错误状态并重新标脏；只改 token、或 URL 仅多了尾斜杠不重置。`set_vault()` 会启动文件 watcher 并立即标脏。

触发时机：保存配置后立即生效；任意同步表写入会 bump `sync_dirty.seq`，watcher 对同步相关的文件/目录事件也会 bump；后台线程每 2 秒检查一次，有本地改动就推送；远端按设置间隔（默认 1 分钟）拉取。同步失败保留脏标记，30 秒 backoff 后重试同一次变更；只有成功才推进 `last_dirty`。「手动同步一次」只是可选的兜底，不是正常流程的一部分。同步在后台线程跑，不阻塞 UI。

手机端（`src/mobile/sync.ts`）使用同一服务端，但本地库目前只消费 Markdown 正文和 annotations：图片与 `dir` op 不会在手机端展示或物化；手机上传的 outbox 同样要求响应 `accepted` 覆盖整批，否则保留 outbox 重试。

---

## 8. 分期与将来

| 阶段 | 内容 | 状态 |
| --- | --- | --- |
| P0 | 记录面（标注/设置/事实/史料/任务）+ 文件面；服务端；收敛测试 | 已实现（本次） |
| P1 | 设置页配置、自动同步、状态/错误展示 | 已实现（冲突查看 UI 未做） |
| P2 | 端到端加密（op 与 blob 都加密；恢复码配对） | 协议已预留 |
| P3 | 正文块级 CRDT / Loro 接入（应用内编辑上线时） | 数据模型已按 `block_id` 预留 |
| P4 | 共享笔记库、只读分享、Web 端 | 服务端按库隔离，天然支持多库 |

**为什么现在不做 E2E / 正文 CRDT**：不是省事，而是它们依赖 UI 配对流程/编辑器，当前没有入口；协议层已经把二者变成「客户端加一层编解码」，不需要推翻服务端。

---

## 9. 验证

- 单元：HLC 单调/偏序、canonical JSON 哈希稳定、路径安全、设置过滤。
- 收敛：两个独立 `yebian.sqlite` + 两个 vault + 内存传输，模拟离线并发（新增/修改/删除/同一行同时改/文件新建/移动/删除），覆盖：
  - 图片在 `Attachments/` 与白板资源目录中的新建、修改、删除；
  - 目录新建、重命名、移动、空目录与递归删除；
  - 同路径删除后立即重建的收敛；
  - 超限文件不被误判为删除；
  - 切换 server/vault 重置同步状态、仅换 token/尾斜杠不重置；
  - 首次同步两端目录并集；
  - 文件/目录同路径类型冲突保留双方且不 ping-pong；
  - 远端删除非空目录时保留本地内容并多轮收敛。
- 传输：`push_ops` 对 2xx 缺失 `accepted`、非数组、非字符串、漏 `op_id` 全部报错；网关失败重试。
- 服务端：整批校验与事务、push 去重/同 `op_id` 冲突整批拒绝、seq 游标、snapshot 返回 `dirs`、blob SHA-256 校验与幂等、无 token 拒绝。
- 端到端：真实 axum 服务 + 两个客户端通过 HTTP 完整 push/pull，包含目录与图片的创建、下载、删除。

结果写进 `docs/experiment-log.txt`，数字以实测为准。

---

## 10. 诚实清单（当前实现）

- 记录面是**行级 LWW**，不是字段级合并；同一行两端同时改不同字段，后写者覆盖整行。本项目的事实/标注行大多是整行语义，影响可接受；但这是需要知道的边界。
- 同 `normalized` 的事实并发创建：后到的一方进 `sync_conflicts`，本地保留本机版本；两台设备可能各留一条本地事实，尚未按 `normalized` 自动并成一条（P2）。这是「完全同步」目前唯一的已知缺口。
- 首次同步的胜负依赖 `updated_at`；没有该列的表（如 `annotations`、`settings`）在两边内容不同时一律**服务器赢**，本地版本只进 `sync_conflicts`（不丢，但不会自动采用）。
- 文件冲突按本地 mtime 与远端 op 的 HLC 物理时间比较；mtime 在复制/解压后可能不可靠，此时会退回服务器优先。冲突副本在 `.yebian/conflicts/<时间戳>/` 下，不会自动清理。
- 隐藏是**文件级本地保护**，不是独立的同步字段：远端“取消隐藏”会被当成陈旧版本挡回；当前没有显式取消隐藏的 UI。若另一台机器通过 git checkout/reset 把被 git 跟踪的笔记恢复成旧内容，它仍会以新 HLC push；应用侧只能保护已隐藏的一端，根治要把个人 vault 移出 git 或不再跟踪这些笔记。
- 首次同步只在 `cursor = 0` 且 `sync_shadow` 为空时触发；如果本机曾经同步过、之后被手动清空影子，不会重新合并。
- 文件面正文目前是**路径级 LWW + 冲突留档**；块级并集合并是后续项，本文档先定义规则。
- 同步范围目前是 Markdown、JSON、图片与目录；PDF、音频等其他附件不参与同步。
- vault 外的应用打包资源（例如旧的 `public/vibefather-media/`）不属于文件同步范围；VibeFather 笔记配图必须位于 vault 内才能跨设备同步。
- 超过 64 MiB 的图片/文件不会上传，也不会因此被当成删除推给其他设备；当前上限固定，没有分片上传。
- 远端删除非空目录时本地内容优先保留，目录会在后续同步重新发布；这类场景是**多轮最终一致**，不保证一轮同步内完成。
- 同步是**最终一致**，不是实时；本地改动由 watcher 触发后约 2 秒内开始推送（失败按 30 秒 backoff 重试），远端拉取按设置间隔（默认 1 分钟）。
- 手机端目前只同步 Markdown 正文与标注，不物化/展示图片和目录，也不支持在手机端创建或删除目录。
- 服务端协议有新增行为（整批 `accepted` 校验、snapshot 含 `dirs`、blob 原子写入与校验），需要重新部署 `sync-server` 才能对线上生效；未重新部署前，桌面客户端遇到不含 `accepted` 的旧响应会报错并保留重试。
- 服务端是单机 SQLite；没有分片、没有多副本、没有限流。适合个人/小团队，不适合公开多租户。
- 没有 E2E、没有设备配对 UI；`sync_conflicts` 有数据但没有查看界面（P2）。
- 断开同步/删除服务器数据不会删除本地数据；但服务器上的 blob 不做垃圾回收（P2 需要）。
- `production_logs` / `checkpoints` / `steps` / `history_page_cache` 不同步，避免跨设备抢运行状态。
- `weekpane_reports` 以整份报告 JSON 为一行同步（本机现有记录约 20–110 KB/份）；并发编辑同一份报告按 HLC 整行 LWW，首次同步按 `updated_at` 判胜负，冲突版本进 `sync_conflicts`。项目选择与最近项目是设备本地路径，不跨设备同步。
- 同步是**全库快照 diff**，每次同步会扫一遍同步表和 vault 文件；当前 24 篇/59 事实规模无感，十万级需要加 mtime/行版本缓存。
