# 执行计划：阶段 B + C（数据层与首版界面）

- **状态**：completed（2026-12-12 归档；全部条目已勾完并经过 0.1.2–0.1.13 十几个版本的实际使用）
- **创建日期**：2026-12-11
- **驱动**：智能体（晓得乐），人类验收

## 目标

把需求从「文档」推到「能用的应用」：Rust 数据层全量落地并单测覆盖验收项，前端三视图 + 双模式编辑器 + 附件栏可用，补齐阶段 B/C 的常驻文档。

验收：`pnpm guard:version && pnpm arch && pnpm test && pnpm lint && pnpm check` 全绿，`cargo test` 29 项通过，`pnpm release:local` 产出可运行的 `.app`。

## 拆解

### Rust 数据层（阶段 C）

- [x] `fs.rs`：原子写、回收站、iCloud 冲突副本与占位桩识别、回收站过期清理
- [x] `entry.rs`：front-matter 解析/序列化（未知字段保留）、ID 规则、正文媒体校验
- [x] `image.rs`：EXIF 旋转 → 长边 ≤1920 → JPEG q90；合规 JPEG 走原样复制快路径
- [x] `attachment.rs`：`<序号>-<sha256前8>.<ext>`、内容去重、视频 500MB 上限、路径穿越防护
- [x] `index.rs`：FTS5 + trigram、增量校验（mtime+size）、≥3 字走 FTS / 短词走 LIKE 兜底
- [x] `versions.rs`：zstd 快照、sha256 去重、GFS 清理、每周 `VACUUM INTO` → zip、保留最近 8 周
- [x] `settings.rs`：`settings.json`、越界夹取、~~字体导入~~（0.1.13 按用户要求移除，改为只列系统字体；写入加 chmod 600 供 LLM 密钥用）
- [x] `state.rs`：根目录、索引连接、asset 协议运行时授权
- [x] `error.rs`：`{kind, message, removed?, total?}` 序列化
- [x] 七组命令：settings / entry / entry_date / media / maint / history / pending
- [x] 单测 29 项，覆盖 V1、V2、V3、V4、V6（原子写）、V7

### 前端（阶段 B）

- [x] 分层：`types / config / repo / service / runtime / ui`
- [x] 日历视图（年历 12 个月、热度 4 档、hover 标题；0.1.12 起点空白不再新建，只显示「这天没有日记」）
- [x] 日期树（年 → 月 → 日记，同月同层，可折叠）
- [x] 搜索视图（结果仍为日期树，标题命中圆点 + 正文片段高亮）
- [x] 编辑器：Milkdown Crepe 所见即所得 + 源码模式，共享同一份 Markdown
- [x] 附件栏：粘贴/选择/拖入、缩略图、lightbox 翻页、拖拽排序、移入回收站
- [x] 自动保存 ~~800ms~~（0.1.13 改为「失焦立刻 + 60 秒硬期限」）、切走/关窗强制落盘、会话结束拍版本
- [x] ~~误改拦截二次确认（删除 >30%）~~（0.1.11 按用户要求取消：删除即保存，误删靠版本库回退）
- [x] 外部改动轮询（25s，脏则只提示不合并）
- [x] 字体与字号设置（12–24 → 0.1.10 改为 5 级；~~导入字体注册 `@font-face`~~ 0.1.13 移除）
- [x] 设置面板 + 维护动作（重建索引 / 归档 / 清理回收站）
- [x] 版本面板（列表、恢复、标记永久）
- [x] 快捷键：`Cmd+S` / `Cmd+F` / `Cmd+N` / `Cmd+E` / `Cmd+,` / `Cmd+A`
- [x] 新建日记唯一入口「新写日记」+ 日期未知的草稿（0.1.12）：草稿无 id 即无文件，定下日期才落盘

### 文档（阶段 B/C 常驻）

- [x] `DESIGN.md`、`FRONTEND.md`、`docs/product-specs/index.md`
- [x] `RELIABILITY.md`、`SECURITY.md`
- [x] `README.md`（面向使用者的完整功能说明）
- [x] `docs/design-docs/index.md` 状态更新；`AGENTS.md` 地图更新
- [x] `core-beliefs.md` §四.1 分层表述更正（与实际目录一致）
- [x] `requirements.md` 校正两处与实现不一致的表述（GIF、技术栈五项）
- [x] 门禁 R4 扩大常驻文档清单到 11 个

## 决策日志

| 日期 | 决策 | 理由 |
|---|---|---|
| 2026-12-11 | 版本快照用完整快照 + zstd，不用增量 diff | 增量链一环坏了整条历史报废；体积靠 sha256 去重解决 |
| 2026-12-11 | 索引库固定 Application Support | SQLite 跨 iCloud 分段上传必坏（WAL 伴生文件会分别上传） |
| 2026-12-11 | 搜索短词走 LIKE 兜底 | FTS5 trigram 需要 ≥3 字符，中文两字词（"暖气""散步"）否则完全搜不到 |
| 2026-12-11 | 前端单测检索用 AND 组合词 | 整串短语匹配在 trigram 下等价于要求词序与空格完全一致，用户预期是"都包含" |
| 2026-12-11 | 编辑器按 `activeId:mode` 整体重建 | 增量同步两个编辑器的光标/选区是纯亏本生意 |
| 2026-12-11 | 关掉 Crepe 的 ImageBlock | 验收 V7 要求正文无媒体节点；粘贴图片在外层拦截成附件 |
| 2026-12-11 | 附件用 `asset:` 协议 + 运行时 scope | 根目录由用户选，构建期不可能写死；运行时 `allow_directory` 才正确 |
| 2026-12-11 | `script-src 'self'` 不放开 unsafe-inline | Milkdown 不需要内联脚本；唯一内联样式注入是本地字体 `@font-face` |
| 2026-12-11 | 测试拆到 `index_tests.rs` / `versions_tests.rs` | 单文件 300 行是硬约束，拆测试不改阈值——改阈值等于给门禁开口子 |
| 2026-12-11 | `no-undef` 对 TS/Svelte 关闭 | DOM 类型（`KeyboardEvent` 等）不是 ESLint 全局；类型由 tsc/svelte-check 保证 |
| 2026-12-11 | 外部改动每 25s 轮询 mtime | iCloud 没有"上传完成"回调；FSEvents 只看得见本地改动 |
| 2026-12-11 | 不加 `reqwest` | 二期 LLM/WebDAV 才需要，现在加只是拖慢冷编译 |

## 进度日志

| 日期 | 进展 | 阻塞 |
|---|---|---|
| 2026-12-11 09:40 | Rust 依赖补齐（zstd / zip / base64）；`image` 与 `rusqlite` 就位 | `reqwest` 未加入（不需要，见 D12） |
| 2026-12-11 10:20 | 数据层 9 个模块 + 4 组命令落地；首轮编译修 6 处错误 | 无 |
| 2026-12-11 10:35 | `cargo test` 28/29 通过；V3 失败源于"短语 vs AND"语义，改多词 AND + 短词 LIKE 兜底后全绿 | 无 |
| 2026-12-11 10:50 | 测试拆分出 `index_tests.rs` / `versions_tests.rs`，R3 达标 | 无 |
| 2026-12-11 11:30 | 前端六层 + 14 个组件落地；Milkdown 7.25 装上并跑通 | 无 |
| 2026-12-11 11:55 | `svelte-check` 0 error 0 warning；`vite build` 通过（1.6MB 单 chunk） | 无 |
| 2026-12-11 12:10 | lint 修 3 类问题（svelte 解析器缺 TS 子解析器、DOM 全局、无用的 svelte-ignore） | 无 |
| 2026-12-11 12:20 | 阶段 B/C 文档齐备；R4 扩到 11 个文档；README 完成 | 无 |

## 关联

- 需求：`docs/requirements.md`　交互：`docs/product-specs/index.md`
- 架构：`ARCHITECTURE.md`　视觉：`DESIGN.md`　前端：`FRONTEND.md`
- 可靠性与安全：`RELIABILITY.md`、`SECURITY.md`
- 技术债：`docs/exec-plans/tech-debt-tracker.md`
