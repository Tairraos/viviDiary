# AGENTS.md

> 本文件是**内容目录**，不是百科全书。需要细节时按指引跳转。

## 这是什么项目

viviDiary：单人自用的 macOS Markdown 日记应用。日记是**纯文件**，存放在用户选定的 iCloud 云盘目录；本地 SQLite 负责全文索引与历史版本。技术栈 Tauri 2 + Svelte 5 + Rust。

## 如何开始

- 架构总览：`ARCHITECTURE.md`
- 操作原则与技术栈结论：`docs/design-docs/core-beliefs.md`
- 需求（唯一事实来源）：`docs/requirements.md`
- CI 与发布决定：`docs/CI.md`
- 当前执行计划：`docs/exec-plans/active/`
- 已知技术债：`docs/exec-plans/tech-debt-tracker.md`
- 施工规则（竣工前有效）：`docs/HARNESS-RULES.md`

## 硬性约束（不可违反，违反会被 `scripts/check-arch.mjs` 拦下）

- 分层单向：`types → config → repo → service → runtime → ui`，只能由上层依赖下层
- `ui` 层禁止 import `node:fs` / `@tauri-apps/plugin-fs` / `@tauri-apps/plugin-sql`
- 单文件 ≤300 行
- 日记写入必须原子：写临时文件 → fsync → rename
- 日记正文禁止图片/视频；媒体只能进 `attachments`
- `index.db` 与版本库不得出现在日记根目录（iCloud 目录）内

## 常用命令

```bash
pnpm dev            # 开发（tauri dev）
pnpm build          # 前端构建
pnpm check          # svelte-check 类型检查
pnpm lint           # eslint
pnpm test           # 结构门禁 + 单元测试
pnpm arch           # 只跑结构门禁
pnpm guard:version  # 三处版本号一致性
pnpm release:local  # 升版本 + 构建 .app → release/
pnpm clean:all      # 全量清理（会触发重新编译）
```

## 目录地图

| 路径 | 内容 |
|---|---|
| `src/lib/types/` | 纯类型与领域模型，无副作用 |
| `src/lib/config/` | 设置、常量、路径解析 |
| `src/lib/repo/` | 文件与数据库访问（唯一允许碰磁盘的层） |
| `src/lib/service/` | 业务用例：保存、同步、版本、附件处理 |
| `src/lib/runtime/` | Tauri 命令、事件、生命周期 |
| `src/lib/ui/` | Svelte 组件与视图 |
| `src-tauri/src/` | Rust 侧：图像压缩、SQLite、文件 IO、命令注册 |
| `scripts/` | 门禁与发布脚本 |
| `docs/` | 记录系统（需求、设计、计划、CI 决定） |

## 工作方式

- 改动前先读相关 `docs/`，改动后同步更新文档
- 提交前必须通过：`pnpm guard:version && pnpm arch && pnpm test`
- 任何交互确认（技术栈、CI、取舍裁决）当场写进仓库文档，只留在对话里等于没做
- **每轮会话结束都必须提交**；满足构建条件后，每轮 = 提交 + patch 升版本 + `pnpm release:local`
- 计划写在 `docs/exec-plans/active/`，完成后 `git mv` 到 `completed/`
- `prompr-history.txt`：只追加、不读取、不入库

## 下一步去哪看

- 要写代码 → `ARCHITECTURE.md`（分层与边界）
- 要动界面 → `docs/product-specs/`（阶段 B 建立）
- 要动发布 → `docs/CI.md`
- 要查历史决策 → `docs/design-docs/core-beliefs.md` 第三节
