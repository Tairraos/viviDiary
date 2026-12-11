# 执行计划：Day 0 骨架与门禁

- **状态**：completed（2026-12-10）
- **创建日期**：2026-12-10
- **驱动**：智能体（晓得乐），人类验收

## 目标

按 HARNESS-RULES §1.2 交付 Day 0 十项，使仓库具备：可构建的应用骨架、可机械校验的门禁、可复现的发布链路、可被智能体独立导航的文档体系。
验收标准：`pnpm guard:version && pnpm arch && pnpm test` 全绿；`pnpm release:local` 能产出 `.app`；`pnpm tauri build` 成功。

## 拆解

- [x] 0. 需求澄清 + 技术栈五项落盘（`docs/requirements.md`、`docs/design-docs/core-beliefs.md`）
- [x] 1. `.gitignore`（白名单策略）+ 提交规范（`docs/COMMITS.md`）
- [x] 2. 包管理器与依赖锁定策略（`packageManager: pnpm@10.15.0`；`pnpm-lock.yaml` 已生成并入库）
- [x] 3. 应用框架与目录骨架（Svelte 5 + Vite 8 + `src/lib/{types..ui}` + `src-tauri/src` + `capabilities/` + `icons/`）
- [x] 4. `AGENTS.md`（约 70 行，纯地图）
- [x] 5. `ARCHITECTURE.md`（分层、职责、数据流、边界）
- [x] 6. `docs/` 目录结构（requirements / CI / COMMITS / HARNESS-RULES / design-docs / exec-plans）
- [x] 7. 第一批门禁规则 R1–R4（`scripts/check-arch.mjs`）+ 版本一致性（`scripts/guard-version.mjs`）
- [x] 8. CI 三件套跑通（本地 lint / test / build 全绿；GitHub 侧待首次推送验证）
- [x] 9. 框架确认 + CI 三问落盘（`docs/CI.md`）

**构建条件已达成**：`pnpm tauri build --bundles app` 产出 `viviDiary.app`（4.19 MiB，arm64，`com.xiaole.vividiary`）。此后每轮会话按 §13.5 走「提交 + 升版本 + build」。

## 决策日志

| 日期 | 决策 | 理由 |
|---|---|---|
| 2026-12-10 | 前端框架 Svelte 5 | 用户 14:07 明确选择；编译期框架、运行时近零，符合"不想被框架绑架"的诉求 |
| 2026-12-10 | 编辑器用 Milkdown | 用户选择；Markdown 原生，双模式往返保真度最高 |
| 2026-12-10 | `.gitignore` 改为白名单 | 用户要求"只有代码、配置、文档可以进 repo"；黑名单必然漏，白名单默认拒绝 |
| 2026-12-10 | 图标例外入库 | 图标是 `tauri build` 的必需输入，不入库则 CI 必然失败；归为"构建输入资产" |
| 2026-12-10 | `package.json` 暂不写依赖版本 | 避免手写猜测版本号；由 `pnpm add` 在骨架阶段写入并生成 lockfile |
| 2026-12-10 | 本地发布 ad-hoc 签名 | 无 Apple 证书；ad-hoc 签名可避免拷贝后提示"已损坏" |
| 2026-12-10 | 清理只清不可复用产物 | 用户确认 §13.3；`target/release/deps`、`build`、`.fingerprint` 保留，否则每次构建从 40 秒变 3 分钟 |
| 2026-12-10 | TypeScript 锁 5.9 而非 7 | `typescript-eslint@8.75` 的 peer 上限是 `<6.1`，装 TS 7 会 unmet peer；工具链一致性优先于追新 |
| 2026-12-10 | 图标只保留 macOS 需要的 6 个文件 | `tauri icon` 默认连 Android/iOS/Windows Store 资源一起生成，本项目只用 macOS，删掉以免仓库塞进无用二进制 |
| 2026-12-10 | eslint 为 `scripts/**` 单独开 Node 全局 | 门禁脚本必然用 `process`/`console`，否则 `no-undef` 误报 27 条 |
| 2026-12-10 | release profile 开 `lto` + `opt-level="s"` + `strip` | 日记应用体积敏感、性能不敏感；代价是构建更慢 |

## 进度日志

| 日期 | 进展 | 阻塞 |
|---|---|---|
| 2026-12-10 14:26 | Day 0 交付 7/10；门禁脚本与两个 workflow 就位 | 骨架、依赖、CI 实跑 |
| 2026-12-10 15:58 | 文档自查修 5 处（包名拼写、vitest 无测试即失败、§12 未决过期、§13.1 与 §13.5 冲突、ARCHITECTURE 未标规划态） | 无 |
| 2026-12-10 16:10 | 依赖安装完成（TS 锁 5.9）；骨架落地；`pnpm arch` / `guard:version` / `check` / `lint` / `build` 全绿 | 待 `cargo check` 与首次 `tauri build` |
| 2026-12-10 16:12 | `cargo check` 通过（冷编译 9m01s）；首次 `pnpm tauri build --bundles app` 成功，产出 4.19 MiB 的 `viviDiary.app` | 无 |
| 2026-12-10 16:13 | 首次 `release.mjs` 跑通：0.1.0 → 0.1.1，产物 `release/viviDiary_0.1.1_arm64.app`，ad-hoc 签名完成，L1 清理生效 | 无 |

## 关联

- 需求：`docs/requirements.md`
- 架构：`ARCHITECTURE.md`
- CI：`docs/CI.md`
- 技术债：`docs/exec-plans/tech-debt-tracker.md`
