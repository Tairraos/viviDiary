# 技术债台账

> 只登记**已知且明确**的问题。指不到具体位置的一律标「待核实」，不许编。
> 每完成一次清偿，把状态改为 `closed` 并写明日期，不要删行。

| ID | 位置 | 类别 | 严重度 | 证据 | 修复建议 | 是否改变业务行为 | 状态 |
|---|---|---|---|---|---|---|---|
| D1 | `docs/CI.md` §3 | 分发 | P2 | Release 产物未签名、未公证 | 自用可接受；若要分发，需 Apple 开发者证书（$99/年）并接入公证 | 否 | open |
| D2 | `docs/requirements.md` §6 | 功能缺失 | P1 | HEIC 解码未支持（`image` crate 不支持） | 二期接 macOS ImageIO 解码，或要求用户先转 JPEG | 是（新增输入格式） | open |
| D3 | `ARCHITECTURE.md` §3「读取远程」 | 可靠性 | P0 | iCloud 驱逐（`.icloud` 占位）与 `conflicted copy` 均未实现检测 | 在 `repo.listEntries` 中识别占位与冲突副本，读取前触发下载 | 是（避免读到空内容） | open |
| D4 | `scripts/check-arch.mjs` | 门禁覆盖 | P2 | 只校验静态 import 与行数，不校验运行时边界（如 ui 层通过事件偷偷调 IO） | 阶段 E 补结构测试与 lint 规则 | 否 | open |
| D5 | 全局 | 测试 | P1 | 当前无任何运行时测试，仅有结构门禁 | 阶段 C 起按验收项 V1–V7 补单测 | 否 | open |
| D6 | `src-tauri/icons/` | 视觉 | P2 | 图标是脚本生成的占位图（书页 + 书签），非最终视觉 | 出视觉稿后替换源图并重跑 `tauri icon` | 否 | open |
| D7 | `package.json` | 依赖 | P2 | TypeScript 锁在 5.9，因 `typescript-eslint@8` peer 上限 `<6.1` | 待 `typescript-eslint` 支持 TS 7 后升级 | 否 | open |

## 未覆盖项

- 未做 UI 自动化测试（阶段 E 之前不覆盖）
- 未做性能基准（1 万篇语料下的检索耗时，待 V3 实现后测）

## 待人工决策

- D1 是否要签名分发（涉及每年 $99 与公证流程），需用户决定。
- D2 HEIC 是否必须支持，需用户确认优先级。
