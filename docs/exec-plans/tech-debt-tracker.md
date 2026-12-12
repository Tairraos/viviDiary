# 技术债台账

> 只登记**已知且明确**的问题。指不到具体位置的一律标「待核实」，不许编。
> 每完成一次清偿，把状态改为 `closed` 并写明日期，不要删行。

| ID | 位置 | 类别 | 严重度 | 证据 | 修复建议 | 是否改变业务行为 | 状态 |
|---|---|---|---|---|---|---|---|
| D1 | `docs/CI.md` §3 | 分发 | P2 | Release 产物未签名、未公证 | 自用可接受；若要分发，需 Apple 开发者证书（$99/年）并接入公证 | 否 | open |
| D2 | `docs/requirements.md` §6 | 功能缺失 | — | HEIC 解码未支持 | 用户 2026-12-11 明确「不需要 HEIC」，需求已删 | 是 | closed（2026-12-11 取消需求） |
| D3 | `src-tauri/src/fs.rs`、`commands_entry.rs` | 可靠性 | P2 | 冲突副本与 `.icloud` 占位桩已识别并跳过/标记；「主动触发占位桩下载」**已于 2026-12-11 补齐**（`pending.rs` + `brctl download` + 启动弹窗 + 菜单项） | 已实现；剩余限制只在「何时真正落地」由 iCloud 决定 | 是 | closed（2026-12-11） |
| D4 | `scripts/check-arch.mjs` | 门禁覆盖 | P2 | 只校验静态 import 与行数，不校验运行时边界（如 ui 层通过事件偷偷调 IO） | 阶段 E 补结构测试与 lint 规则 | 否 | open |
| D5 | 全局 | 测试 | P2 | Rust 单测 46 个（含 V1–V4、V7、版本阶梯、云端周历史、占位桩扫描、主题与 `~/.viviDiary` 迁移、CoreText 字体枚举）；前端纯逻辑 19 个 Vitest 用例（`date.test.ts` 15 + `config/constants.test.ts` 4）；下划线的 Markdown 往返只做过离线脚本验证，未进单测；UI 交互仍无自动化 | 阶段 E 补组件测试（Playwright）；下划线往返值得补一条 Vitest（需要 `mdast-util-from-markdown` / `-to-markdown` 显式进 devDependencies） | 否 | open（逻辑层已覆盖，UI 未覆盖） |
| D6 | `src-tauri/icons/` | 视觉 | — | 用户 2026-12-11 提供 `icon1024.png`，已 `tauri icon` 重新生成全套图标；源图随后移到 `assets/appicon.png`（与 `assets/banner.png` 同目录，`.gitignore` 已放行 `assets/**`） | 已完成 | 否 | closed（2026-12-11） |
| D7 | `package.json` | 依赖 | P2 | TypeScript 锁在 5.9，因 `typescript-eslint@8` peer 上限 `<6.1` | 待 `typescript-eslint` 支持 TS 7 后升级 | 否 | open |
| D8 | `SECURITY.md` §4 | 供应链 | P2 | 依赖许可证未自动化扫描（`image` / `zip` / `zstd` 等） | 先加 `cargo-deny` 的 `licenses` 检查，再加 `advisories` | 否 | open |
| D9 | `src-tauri/src/image.rs` | 行为偏差 | P2 | GIF 长边 >1920 时**不缩放**（`image` crate 只能逐帧处理，重编码等于毁掉动画），改为原样保留并在 `warning` 里说明 | 二期用 `gif` crate 逐帧缩放后重编码，或限制 GIF 导入尺寸 | 是（超大 GIF 体积不受控） | open |
| D10 | `src/lib/ui/` | 性能 | P3 | 前端产物单 chunk 约 1.6MB（Milkdown + CodeMirror 占大头）；桌面端本地加载可接受，未分包 | 把 Milkdown 相关改动态 import，切到源码模式时才加载 | 否 | open |
| D11 | `src-tauri/src/versions.rs` | 容量 | — | 保留策略已于 2026-12-11 按用户口径重定：≤1h 只留最新 / ≤1d 每小时 1 / ≤7d 每天 1 / 更早每周 1 且最多 3 个（跨度 ≤4 周），pin 版不清理；云端周文件同口径最多 3 个 | 已实现并有单测（`versions_tests.rs` / `history.rs`） | 是 | closed（2026-12-11） |
| D13 | `src/lib/ui/milkdown-underline.ts` | 格式约定 | P3 | 下划线没有 Markdown 标准语法，用 CommonMark 允许的内联 HTML `<u>…</u>`（GitHub / Obsidian / Typora 都能渲染）。代价：换成不渲染内联 HTML 的解析器时，会看到字面量 `<u>` | 若将来必须只用纯 Markdown 语法，再考虑自建 `++x++` 语法或砍掉下划线；当前选择以「文件仍是纯文本、换编辑器不丢内容」为优先 | 是（正文出现少量 HTML 标签） | closed（2026-12-11，方案已定并实现往返序列化） |
| D14 | `src/lib/ui/milkdown-zh.ts` | 设计决策 | — | 表格与数学公式的可视化入口已按设计去掉（`CrepeFeature.Table` / `Latex` = false），**这不是债**——见下方「设计决策」节 | 无（明确不做，不再列入待修） | 是 | by design（2026-12-12，用户确认为产品设计） |
| D12 | `src-tauri/Cargo.toml` | 未实现 | P3 | 二期能力（LLM、WebDAV）未接入，`reqwest` 未加入依赖 | 二期接入时再加，避免现在拖慢冷编译 | 是（新增能力） | open |

## 已清偿

| 事项 | 日期 |
|---|---|
| `index.db` 与版本库确认只落 Application Support，不进用户目录 | 2026-12-10 |
| front-matter 往返字节稳定性由单测锁住（V2） | 2026-12-11 |
| 正文媒体校验从「约定」变成「保存时拒绝」（V7） | 2026-12-11 |
| `core-beliefs.md` §四.1 的分层表述与实际目录不一致，已更正 | 2026-12-11 |
| 附件路径穿越防护补上（`remove_file` / `path_of` 拒绝 `/` 与 `..`） | 2026-12-11 |
| D2 HEIC 需求取消（用户明确不需要） | 2026-12-11 |
| D3 占位桩主动下载（`pending.rs` + 启动弹窗 + 菜单项） | 2026-12-11 |
| D6 换成用户提供的应用图标，`tauri icon` 重生成 | 2026-12-11 |
| D11 版本保留策略重定为小时/天/周三级阶梯 + 云端 3 个周版本 | 2026-12-11 |
| 前端纯逻辑首次有单测（Vitest 15 例，`date.test.ts`） | 2026-12-11 |
| 设置文件迁到 `~/.viviDiary/settings.json`（含旧路径一次性迁移），并加 `theme` 字段 | 2026-12-11 |
| 配色改为 Codex 中性灰 + 浅/深两套显式主题，不再跟随系统 | 2026-12-11 |
| 应用内图标换成 Lucide（Iconify 取回后内联成一张表） | 2026-12-11 |
| 去掉自绘标题栏，换成 200px banner + 40px 可拖拽区（标题输入框不参与拖拽） | 2026-12-11 |
| 标题下方格式工具栏（标题 1–5 / 粗斜体 / 下划线 / 删除线 / 代码 / 引用 / 列表 / 表格 / 分隔线），表格内追加行列按钮 | 2026-12-11 |
| 格式栏补「正文」按钮、改成 3 组布局；表格与数学公式的可视化入口按设计移除 | 2026-12-12 |
| 字号改为 5 级（A- / A+ 在格式栏），正文字体下拉框靠右 | 2026-12-12 |
| 系统字体清单从硬编码 10 种换成 CoreText 实枚举 + 字形探针（`fonts.rs`） | 2026-12-12 |
| D14 改判为设计决策（表格只能写 MD 源码，不属技术债） | 2026-12-12 |

## 设计决策（明确不做，不是技术债）

| 事项 | 决定 | 理由 | 日期 |
|---|---|---|---|
| 表格不提供可视化入口 | 格式栏与 `/` 菜单都不出现表格按钮，`CrepeFeature.Table` 保持 `false`；需要表格时直接编辑 Markdown 源码写 `\| 列 1 \| 列 2 \|` | 这是用户确认的产品设计（不是欠账）：日记里表格是低频需求，而可视化表格会带来增行、增列、删单元格一整套按钮，把格式栏撑成两行；源码写表格依旧是纯文本，任何编辑器都能打开。GFM 表格 schema 一直保留，已有表格照常渲染、往返不丢内容 | 2026-12-12（原登记为 D14） |

## 未覆盖项

- 未做 UI 自动化测试（阶段 E 之前不覆盖）
- 未做性能基准（1 万篇语料下的真实检索耗时；单测是 1000 篇）
- 未在真机 iCloud 目录下做过长时间同步观察

## 待人工决策

- D1 是否要签名分发（涉及每年 $99 与公证流程），需用户决定。
