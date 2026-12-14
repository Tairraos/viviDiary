# 架构总览

> 顶层地图。细节在代码里，约束在 `scripts/check-arch.mjs` 里。

## 1. 分层与依赖方向

```
ui  →  runtime  →  service  →  repo  →  config  →  types
```

依赖**只能向左**。`ui` 想读一篇日记，必须经 `runtime`（Tauri 命令）→ `service`（用例）→ `repo`（IO）。

| 层 | 职责 | 允许 | 禁止 |
|---|---|---|---|
| `types` | 领域模型、DTO、错误枚举 | 纯类型与纯函数 | 任何 import 副作用、任何 IO |
| `config` | 设置项、路径解析、常量 | 读本地配置文件 | 触及日记目录内容 |
| `repo` | 文件、SQLite、附件的实际读写 | `node:fs`、Tauri fs/sql 插件 | 业务判断、UI 状态 |
| `service` | 用例编排：保存、同步、版本、压缩调度 | 调 `repo`、调 Rust 命令 | 直接拼路径、直接开文件 |
| `runtime` | 命令注册、事件、窗口生命周期、错误转译 | 调 `service` | 业务逻辑 |
| `ui` | Svelte 组件、视图、用户交互 | 调 `runtime` 暴露的命令 | 任何磁盘/数据库访问 |

## 2. Rust 侧职责

> 状态：**已实现**（阶段 C）。下表每个文件都真实存在且被 `cargo test` 覆盖。

| 能力 | 文件 | 说明 |
|---|---|---|
| 原子写 / 回收站 / iCloud 脏状态识别 | `src-tauri/src/fs.rs` | 临时文件 → fsync → rename；冲突副本与 `.icloud` 占位桩判定 |
| 条目解析与序列化 | `src-tauri/src/entry.rs` | front-matter 往返、ID 规则、正文媒体校验（V7） |
| 图片管线 | `src-tauri/src/image.rs` | EXIF 旋转 → 长边 ≤1920 → JPEG q90；合规 JPEG 原样复制 |
| 附件落盘 | `src-tauri/src/attachment.rs` | `<序号>-<sha256前8>.<ext>`、内容去重、路径穿越防护、视频 500MB 上限 |
| 索引 | `src-tauri/src/index.rs` | SQLite + FTS5 `trigram`、增量校验、检索、版本行的 id 迁移 |
| 检索用纯文本 | `src-tauri/src/text.rs` | Markdown 标记剥离（`plain_text`），只服务索引，展示永远用原文件 |
| 版本 | `src-tauri/src/versions.rs` | 内容存到 `~/.viviDiary/versions/<sha>.zst`（内容寻址，全库共享）、SQLite 只留 `versions` 清单、GFS 清理、旧 BLOB 一次性迁出 |
| 版本归档 | `src-tauri/src/archive.rs` | 每周 `VACUUM INTO` → zip → `_backup/versions-<年>-W<周>.zip`，保留最近 8 周 + 每月 1 份 |
| 云端周历史 | `src-tauri/src/history.rs` | `_history/<年>/<id>/<年>-W<周>.md`，同周覆盖、每篇最多 3 个 |
| 未下载文件 | `src-tauri/src/pending.rs` | 扫 `.icloud` 占位桩（正文/历史/归档三目录）、`brctl download` 触发 |
| 设置 | `src-tauri/src/settings.rs` | `~/.viviDiary/settings.json`（含旧路径迁移、写盘后 chmod 600）、主题、字号级别/侧栏宽度夹取、LLM 三项 + `llm_ready()` |
| AI 起标题 | `src-tauri/src/llm.rs` | OpenAI 兼容 `/chat/completions`、reqwest + rustls、30s 超时、正文截 4000 字、输出只取第一行并清洗到 ≤32 字；请求器 `client()` / `chat()` 与探活共用 |
| 启动锁 | `src-tauri/src/lock.rs` + `commands_lock.rs` | `LAContext.evaluatePolicy(deviceOwnerAuthentication)`：Touch ID 优先、可回退登录密码；闸门在 `AppState::root()`（锁着就返回 `Locked`），界面锁屏页只负责让人解锁 |
| 配置期探活 | `src-tauri/src/llm_probe.rs` | `url_candidates`（缺版本段才补 `/v1`）、`list_models`（`GET /models`，三种返回形状）、`test_chat`（固定三行小诗，避开测活风控） |
| 导入扫描 | `src-tauri/src/import.rs` | 文件名解析（`YYYY-MM-DD 标题.md` / `YYYY-MM-DD 序号.jpg`）、递归扫描跳过隐藏目录与内部目录、按日期分组 |
| 导入执行 | `src-tauri/src/import_run.rs` | 按日建条目 + 挂附件 + 跳过已存在 + 汇总报告；**只读源目录**，写盘走 `create_entry_at` / `attach_to` 同一条路径 |
| 字体枚举 | `src-tauri/src/fonts.rs` | CoreText `CTFontManagerCopyAvailableFontFamilyNames` + 字形探针筛中文字体，`OnceLock` 缓存 |
| 共享状态 | `src-tauri/src/state.rs` | 根目录、设置、索引连接、asset 协议 scope |
| 错误 | `src-tauri/src/error.rs` | 序列化为 `{kind, message}` 两个字段 |
| 命令层 | `commands_settings.rs` / `commands_entry.rs` / `commands_entry_date.rs` / `commands_media.rs` / `commands_maint.rs` / `commands_history.rs` / `commands_pending.rs` / `commands_ai.rs` / `commands_import.rs` | 按域拆分以守住 300 行/文件；改日期单独一个文件，因为它要把五处状态一起搬；AI 单独一个文件，因为它 async 且依赖网络；导入与空间统计单独一个，因为它会读用户选的任意目录 |
| 组装 | `src-tauri/src/lib.rs` | 建原生菜单（含【日记全量下载】的动态亮/灰）、注册插件、state 与全部命令 |

**Rust 文件规模**：单文件上限 300 行由 `scripts/check-arch.mjs` R3 守。超限时拆模块（`index_tests.rs` / `versions_tests.rs` 就是这么来的），不改阈值。

## 2.5 前端分层落点

```
src/lib/types/    models.ts（模型与错误归一化）、date.ts（日期与树结构的纯函数）
src/lib/config/   constants.ts（8 个时序常量 + 字体栈 + 默认设置）
src/lib/repo/     ipc.ts（唯一的 invoke 调用点 + asset URL 转换）
src/lib/service/  entries.ts、media.ts、versions.ts、ai.ts（用例，无状态）
src/lib/runtime/  workspace / settings / search / toasts（.svelte.ts runes 单例）
                  entry-ops.ts（新建 / 改日期 / 空白日：哪一天的规则只在这里）
                  attachments.ts、external-watch.ts、dragdrop.ts、title-ai.ts（时序与副作用）
src/lib/ui/       App + Sidebar + 三视图 + 编辑器 + 附件栏 + 三个弹层
```

## 3. 关键数据流

**保存一篇日记**

```
ui(编辑器) → runtime.workspace.flush()
  → service.saveEntry → repo/api.saveEntry → invoke('save_entry')
    → Rust: 正文媒体校验（V7）
    → Rust: entry::render → fs::atomic_write（临时文件 + fsync + rename）
    → Rust: index.upsert（FTS5 增量）
  → 失败时 error.kind → 提示条（没有需要二次确认的分支：误删靠版本库兜底）
```

**改一篇日记的日期**

```
ui(标题行的 DateField) → workspace.setDate()
  → 先 flush（磁盘上才是要搬的内容）→ change_entry_date
    → Rust: 读旧文件 → make_id(date, next_seq) → 写新文件 → 删旧文件
    → Rust: rename 附件目录、`_history` 周目录
    → Rust: index.remove(old) → relabel_versions(old→new) → upsert_entry(new)
  → 前端换成新 id、重设外部改动基准点、重读历史
```

**导入一个文件夹**

```
ui(空间管理弹层) → service/import.pickFolder() → invoke('pick_import_folder')（系统选目录框）
  → importFolder(dir) → invoke('import_folder')
    → Rust: import::scan（递归；解析文件名；跳过 .git 等隐藏目录与 entries/_trash 这类内部目录）
    → Rust: import::group（按日期分组成当天文字 + 媒体）
    → Rust: import_run::apply，逐日：create_entry_at（标题/正文）+ attach_to（媒体，走 compress 管线）
        · 同一天同标题同正文已存在 → 跳过并计数
    → 回 ImportReport（新增/附件/跳过/忽略/备注）
  → workspace.refresh()（侧栏立刻能看到）+ 空间占用重算
```

**落盘与版本（失焦 / 60 秒 / 切日记 / 每小时）**

```
ui(编辑区 onfocusout) → workspace.flushNow()        ← 失焦立刻落盘
workspace.#armAutosave（60 秒硬期限）→ flush()
  → entry::render → fs::atomic_write → index.upsert

workspace.#armSnapshot（每小时，有更新才留）
  → 若脏：先 flush（快照读的是磁盘，脏着拍等于存了旧内容）
  → history::write_weekly（同周覆盖，iCloud 端只留周版本）
  → versions::snapshot(sha256 去重 → zstd → ~/.viviDiary/versions/<sha>.zst)
  → versions::prune（GFS：≤1h 留 1、≤1d 每小时 1、≤7d 每天 1、更早每周 1 且 ≤3）
```

**启动 / 解锁**

```
启动 → Rust: AppState::new 决定初始 locked（有日记目录 且 机器支持设备所有者认证）
     → 前端 lock.boot() 拿到 {locked, supported}
  locked: 只渲染 LockScreen，立刻调 unlock
    → Rust: spawn_blocking(lock::authenticate) → LAContext 弹系统面板（Touch ID / 登录密码）
    → 通过：locked = false → 前端拉列表、建监听、扫未下载
  unlocked: 直接拉列表出主界面
Cmd+L / 菜单「锁定」 → workspace.endSession()（落盘 + 拍版本）→ lock_now → locked = true
```

**粘贴一张图片**

```
ui(onpaste 拦截) → runtime.attachments.attachBlobs
  → service.media.addClipboardImage（Blob → base64）
  → invoke('attach_clipboard')
    → image::process（EXIF 旋转 → 长边 ≤1920 → JPEG q90）
    → attachment::ingest_image（sha256 去重 → 原子写 .assets/）
    → 追加 front-matter.attachments → 原子写 .md → index.upsert
```

**外部改动（iCloud 拉下新版本）**

```
每 25s → versionsApi.mtime(id)
  → 不变：跳过
  → 变了且本地无未保存改动：重新载入并提示
  → 变了且本地有改动：只提示一次，不合并
```

## 4. 边界规则（为什么这样切）

1. **磁盘只在 `repo`**：iCloud 的驱逐、冲突副本、半写文件这些脏事必须集中在一处处理，散开就会各写一套。
2. **原子写只在 Rust**：前端无法保证 fsync 与 rename 的顺序，写坏一次就是日记丢失。
3. **版本与索引不进同步目录**：SQLite 跨 iCloud 同步必坏（WAL 伴生文件被分别上传）。所以索引在 `Application Support`、版本内容在 `~/.viviDiary/versions`，同步目录只有 `.md` 与附件。版本内容也**不塞进 SQLite 的 BLOB**——那样删库就是删历史，而历史本该比索引活得久。
4. **正文与附件严格分离**：正文是 Markdown 纯文本，媒体只以「附件」身份存在，由 front-matter 的 `attachments` 数组承载顺序。这样 `V7` 验收项（正文无媒体）可以机械校验。

## 5. 校验方式

| 约束 | 由谁守 |
|---|---|
| 分层方向、ui 纯净、文件行数 | `scripts/check-arch.mjs`（R1–R3） |
| 常驻文档存在性 | `scripts/check-arch.mjs`（R4） |
| 三处版本号一致 | `scripts/guard-version.mjs` |
| 正文无媒体节点 | `entry::find_media_in_body` 单测 + 保存时拒绝（V7） |
| 原子写 | `fs::atomic_write` 单测（残留 `.tmp` 不污染终态） |
| 版本可恢复 | `versions` 单测（V4：3 次编辑 3 个可恢复版本） |
| 版本内容在磁盘上 | `versions` 单测（V12：`<sha>.zst` 文件、同内容共一份、旧 BLOB 迁出幂等） |
| 标题清洗 | `llm` 单测（V13：多行/引号/「标题：」前缀/超长截断） |
| 中文检索 | `index` 单测（V3：1000 篇 <100ms，含 2 字查询兜底） |
| 图像压缩 | `image` 单测（V1：4000×3000 → 1920 长边、体积下降） |
