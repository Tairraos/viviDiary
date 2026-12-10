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

> **状态说明**：下表 `src-tauri/src/*.rs` 是**规划中的文件**，Day 0 只建骨架，实际实现随阶段 C 落地。未见到的文件不代表可以跳过——新建时必须落在下表指定的位置，不允许在实际实现时另开新层。

前端不做重活，以下在 Rust：

| 能力 | 位置 | 说明 |
|---|---|---|
| 图片压缩 | `src-tauri/src/image.rs` | EXIF 旋转 → 长边 ≤1920 → JPEG q90 |
| 附件落盘 | `src-tauri/src/attachment.rs` | 命名 `<序号>-<sha256前8>.ext`、去重、写 `.assets/` |
| 原子写 | `src-tauri/src/fs.rs` | 临时文件 → fsync → rename |
| 索引与版本 | `src-tauri/src/index.rs` | SQLite + FTS5（trigram）、`versions` / `version_blobs` |
| 命令层 | `src-tauri/src/commands.rs` | 对外暴露的 `invoke` 入口 |

## 3. 关键数据流

**保存一篇日记**

```
ui(编辑器) → runtime.save(entry) → service.saveEntry
  → service 校验（含误改拦截：删除量 >30% 需二次确认）
  → repo.writeAtomic(entry.md)        # 临时文件 + rename
  → service.maybeSnapshot(entry)      # 会话结束才生成版本
  → repo.upsertIndex(entry)           # FTS5 增量更新
```

**粘贴一张图片**

```
ui(onPaste) → runtime.attachImage(bytes) → service.addAttachment
  → image.compress(≤1920, q90)  → repo.putAttachment(.assets/)
  → service 更新 front-matter.attachments（追加到末尾）
```

**读取远程（iCloud 拉下的新版本）**

```
启动/定时 → repo.listEntries() 比对 mtime+size
  → 未变：跳过
  → 变了且本地无未保存改动：重载
  → 变了且本地有改动：标记冲突，不自动合并
```

## 4. 边界规则（为什么这样切）

1. **磁盘只在 `repo`**：iCloud 的驱逐、冲突副本、半写文件这些脏事必须集中在一处处理，散开就会各写一套。
2. **原子写只在 Rust**：前端无法保证 fsync 与 rename 的顺序，写坏一次就是日记丢失。
3. **版本与索引不进同步目录**：SQLite 跨 iCloud 同步必坏（WAL 伴生文件被分别上传）。所以索引与版本都在 `Application Support`，同步目录只有 `.md` 与附件。
4. **正文与附件严格分离**：正文是 Markdown 纯文本，媒体只以「附件」身份存在，由 front-matter 的 `attachments` 数组承载顺序。这样 `V7` 验收项（正文无媒体）可以机械校验。

## 5. 校验方式

| 约束 | 由谁守 |
|---|---|
| 分层方向、ui 纯净、文件行数 | `scripts/check-arch.mjs`（R1–R3） |
| 常驻文档存在性 | `scripts/check-arch.mjs`（R4） |
| 三处版本号一致 | `scripts/guard-version.mjs` |
| 正文无媒体节点 | 序列化层单元测试（阶段 C 接入） |
| 原子写 | `src-tauri/src/fs.rs` 的测试（阶段 C 接入） |
