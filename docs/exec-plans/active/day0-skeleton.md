# 执行计划：Day 0 骨架与门禁

- **状态**：active
- **创建日期**：2026-12-10
- **驱动**：智能体（晓得乐），人类验收

## 目标

按 HARNESS-RULES §1.2 交付 Day 0 十项，使仓库具备：可构建的应用骨架、可机械校验的门禁、可复现的发布链路、可被智能体独立导航的文档体系。
验收标准：`pnpm guard:version && pnpm arch && pnpm test` 全绿；`pnpm release:local` 能产出 `.app`；`pnpm tauri build` 成功。

## 拆解

- [x] 0. 需求澄清 + 技术栈五项落盘（`docs/requirements.md`、`docs/design-docs/core-beliefs.md`）
- [x] 1. `.gitignore`（白名单策略）+ 提交规范（`docs/COMMITS.md`）
- [ ] 2. 包管理器与依赖锁定策略（`packageManager: pnpm@10` 已写；`pnpm-lock.yaml` 待首次安装生成）
- [ ] 3. 应用框架与目录骨架（Svelte 5 + Vite + `src/lib/{types..ui}` + `src-tauri/src`，待建）
- [x] 4. `AGENTS.md`（约 60 行，纯地图）
- [x] 5. `ARCHITECTURE.md`（分层、职责、数据流、边界）
- [x] 6. `docs/` 目录结构（requirements / CI / COMMITS / HARNESS-RULES / design-docs / exec-plans）
- [x] 7. 第一批门禁规则 R1–R4（`scripts/check-arch.mjs`）+ 版本一致性（`scripts/guard-version.mjs`）
- [ ] 8. CI 三件套跑通（`ci.yml` 已写，需在骨架就绪后首次触发验证）
- [x] 9. 框架确认 + CI 三问落盘（`docs/CI.md`）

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

## 进度日志

| 日期 | 进展 | 阻塞 |
|---|---|---|
| 2026-12-10 | Day 0 交付 7/10；门禁脚本与两个 workflow 就位；需求/架构/CI 文档落盘 | 骨架（第 3 项）、依赖安装与 lockfile（第 2 项）、CI 实跑（第 8 项）待下轮 |

## 关联

- 需求：`docs/requirements.md`
- 架构：`ARCHITECTURE.md`
- CI：`docs/CI.md`
- 技术债：`docs/exec-plans/tech-debt-tracker.md`
