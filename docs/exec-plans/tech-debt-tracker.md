# 技术债台账

> 只登记**已知且明确**的问题。指不到具体位置的一律标「待核实」，不许编。
> 每完成一次清偿，把状态改为 `closed` 并写明日期，不要删行。

| ID | 位置 | 类别 | 严重度 | 证据 | 修复建议 | 是否改变业务行为 | 状态 |
|---|---|---|---|---|---|---|---|
| D1 | `docs/CI.md` §3 | 分发 | P2 | Release 产物未签名、未公证 | 自用可接受；若要分发，需 Apple 开发者证书（$99/年）并接入公证 | 否 | open |
| D2 | `docs/requirements.md` §6 | 功能缺失 | P1 | HEIC 解码未支持（`image` crate 不支持） | 二期接 macOS ImageIO 解码，或要求用户先转 JPEG | 是（新增输入格式） | open |
| D3 | `src-tauri/src/fs.rs`、`commands_entry.rs` | 可靠性 | P2 | 冲突副本与 `.icloud` 占位桩**已识别并跳过/标记**（2026-12-11）；仍缺「主动触发占位桩下载」 | 需要读占位桩时调 `NSFileCoordinator` 或 `brctl download`；当前策略是跳过并计数 | 是（避免读到空内容） | open（检测已完成，下载未做） |
| D4 | `scripts/check-arch.mjs` | 门禁覆盖 | P2 | 只校验静态 import 与行数，不校验运行时边界（如 ui 层通过事件偷偷调 IO） | 阶段 E 补结构测试与 lint 规则 | 否 | open |
| D5 | 全局 | 测试 | P2 | 已有 29 个 Rust 单测覆盖 V1/V2/V3/V4/V6/V7（2026-12-11）；前端与 UI 自动化仍无 | 阶段 E 补组件测试（Vitest + Playwright） | 否 | open（后端已覆盖） |
| D6 | `src-tauri/icons/` | 视觉 | P2 | 图标是脚本生成的占位图（书页 + 书签），非最终视觉 | 出视觉稿后替换源图并重跑 `tauri icon` | 否 | open |
| D7 | `package.json` | 依赖 | P2 | TypeScript 锁在 5.9，因 `typescript-eslint@8` peer 上限 `<6.1` | 待 `typescript-eslint` 支持 TS 7 后升级 | 否 | open |
| D8 | `SECURITY.md` §4 | 供应链 | P2 | 依赖许可证未自动化扫描（`image` / `zip` / `zstd` 等） | 先加 `cargo-deny` 的 `licenses` 检查，再加 `advisories` | 否 | open |
| D9 | `src-tauri/src/image.rs` | 行为偏差 | P2 | GIF 长边 >1920 时**不缩放**（`image` crate 只能逐帧处理，重编码等于毁掉动画），改为原样保留并在 `warning` 里说明 | 二期用 `gif` crate 逐帧缩放后重编码，或限制 GIF 导入尺寸 | 是（超大 GIF 体积不受控） | open |
| D10 | `src/lib/ui/` | 性能 | P3 | 前端产物单 chunk 约 1.6MB（Milkdown + CodeMirror 占大头）；桌面端本地加载可接受，未分包 | 把 Milkdown 相关改动态 import，切到源码模式时才加载 | 否 | open |
| D11 | `src-tauri/src/versions.rs` | 容量 | P3 | 单篇版本只有 GFS 时间维度控制，没有硬上限 | 加「单篇最多 N 个非 pin 版本」硬上限 | 是（可能删掉近期旧版） | open |
| D12 | `src-tauri/Cargo.toml` | 未实现 | P3 | 二期能力（LLM、WebDAV）未接入，`reqwest` 未加入依赖 | 二期接入时再加，避免现在拖慢冷编译 | 是（新增能力） | open |

## 已清偿

| 事项 | 日期 |
|---|---|
| `index.db` 与版本库确认只落 Application Support，不进用户目录 | 2026-12-10 |
| front-matter 往返字节稳定性由单测锁住（V2） | 2026-12-11 |
| 正文媒体校验从「约定」变成「保存时拒绝」（V7） | 2026-12-11 |
| `core-beliefs.md` §四.1 的分层表述与实际目录不一致，已更正 | 2026-12-11 |
| 附件路径穿越防护补上（`remove_file` / `path_of` 拒绝 `/` 与 `..`） | 2026-12-11 |

## 未覆盖项

- 未做 UI 自动化测试（阶段 E 之前不覆盖）
- 未做性能基准（1 万篇语料下的真实检索耗时；单测是 1000 篇）
- 未在真机 iCloud 目录下做过长时间同步观察

## 待人工决策

- D1 是否要签名分发（涉及每年 $99 与公证流程），需用户决定。
- D2 HEIC 是否必须支持，需用户确认优先级。
- D11 是否需要单篇版本硬上限。
