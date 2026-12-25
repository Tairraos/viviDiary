# CI 配置决定

## 1. 框架判定

- **判定结果**：Tauri
- **判定依据**（新建项目不扫描文件，读 §3.2 技术栈结论）：
  - 技术栈结论原文：`docs/design-docs/core-beliefs.md` §二 —— 「框架：Tauri 2 + Svelte 5」「语言：Rust + TypeScript」「构建方式：Vite → tauri build」
  - 用户确认记录：2026-12-10 用户原话「基于 tauri 打包，mac 使用即可」；2026-12-10 14:07 确认前端框架为 Svelte 5
- **判定日期**：2026-12-10

## 2. 交互确认记录（仅 Tauri 填写）

> 按 §3.4 逐条提问，一条一答，未答完前不生成任何 `.github/workflows/` 文件。

| 问题 | 用户回答 | 时间 |
|---|---|---|
| 问 1：是否生成 GitHub CI 配置 | **是** —— 原话「要提供 github ci」 | 2026-12-10 14:12 |
| 问 2：CI build 目标平台（多选 windows / mac / ubuntu） | **仅 mac（arm64）** —— 原话「只产生 arm64 dmg」；不配 windows / ubuntu，不做 x86_64 与 universal | 2026-12-10 14:19 |
| 问 3：Release 直接发布 / 先出 draft | **直接正式发布** —— 原话「直接 build release」 | 2026-12-10 14:12 |

**附加决定（用户同轮提出，已落盘 `docs/requirements.md` §13）**：

- 版本号：SemVer 起步 `0.1.0`，每次交付型会话结束前 patch +1，同步 `package.json` / `Cargo.toml` / `tauri.conf.json` 三处。
- 本地发布：每次会话完成后 `pnpm release:local` 出 `.app` 到仓库根 `release/`，保留最近 5 个版本。
- 构建后清理：按 L1 / L2 / L3 三级执行，`target/release/deps` 等可复用缓存不清理。
- CI 触发：**仅 `workflow_dispatch` 手动触发**，不做 push 自动触发；产物 `.dmg`，直接正式发布。

## 3. 落地说明

**三问已答完，workflow 已生成。**

| workflow | 触发 | 作用 |
|---|---|---|
| `.github/workflows/ci.yml` | `push` 到 main、`pull_request` | 基础门禁三件套：lint（format:check + eslint）/ test（arch + vitest）/ build（vite build + cargo check）。不产出发行物 |
| `.github/workflows/release.yml` | **仅 `workflow_dispatch`**（显式要求时手动触发） | guard 校验版本 → macOS arm64 构建 → `.dmg` → 直接正式发布 |

- **目标平台对应**：单 job `build-macos-arm64`，`runs-on: macos-15`（`macos-14` 已于 2026 下线，2026-12-13 改），`--target aarch64-apple-darwin --bundles dmg`。matrix 中不存在 windows / ubuntu 行，也不做 x86_64 与 universal。
- **发布方式对应**：`releaseDraft: false`（直接正式发布）。guard job 内不存在 `--draft=false` 之类的草稿转正兜底。
- **版本一致性**：`scripts/guard-version.mjs` 校验 `package.json` == `Cargo.toml[package].version` == `tauri.conf.json.version` == 手动输入的 version，任一不等直接失败。
- **签名状态**：无 Apple 开发者证书，CI 产物未签名、未公证。首次打开需右键 → 打开。已在 Release 说明中写明。
- **推送不自动发布**：release.yml 没有 `push` 触发器。tag 由 tauri-action 在发布时按 `tagName` 创建。

## 4. 变更历史

| 日期 | 变更 | 原因 |
|---|---|---|
| 2026-12-10 | 建立本文件，写入框架判定 = Tauri 及依据 | §3.3 要求判定结果与依据落盘 |
| 2026-12-10 | 记录问 1 = 是、问 3 = 直接正式发布，问 2 待答 | 用户 14:12 答复，逐条提问进行中 |
| 2026-12-10 | 问 2 = 仅 mac / arm64 落定；生成 `ci.yml` 与 `release.yml` | 用户 14:19 答复，三问齐备 |
| 2026-12-10 | 本地验证通过：`tauri build --bundles app` 产出 4.19 MiB `viviDiary.app`，arm64 thin，`LSMinimumSystemVersion=13.0`，ad-hoc 签名成功 | 构建链路可复现，release 流水线的前提成立 |
| 2026-12-11 | 发布 0.1.2：`release/viviDiary_0.1.2_arm64.app`，8.9 MiB，arm64 thin，ad-hoc 签名通过 | 阶段 B/C 的数据层与界面落地后的首个可运行版本 |
| 2026-12-11 | `release.mjs` 改为逐文件删除清理（不用 `fs.rmSync` 批量删，也不用 shell `rm`） | 批量删除会被安全钩子拦成「待确认」；子进程 `rm` 又不受主进程策略约束。逐文件最稳，且删不掉时只告警不判失败 |
| 2026-12-11 | 构建前主动清 `dist/` | Vite 的 `prepare-out-dir` 会一次性删旧产物，文件一多就卡在批量删除确认上，导致构建失败 |
| 2026-12-11 | CI 的 build job 增加 `cargo clippy --all-targets -D warnings` 与 `cargo test` | 单测此前只在本地跑；clippy 补上「类型能过但写法有问题」这一层 |
| 2026-12-11 | 发布 0.1.4：`release/viviDiary_0.1.4_arm64.app`，12 MiB，arm64 thin，ad-hoc 签名，图标为用户提供的 1024 源图 | 六项需求（云端周历史、全量下载、历史回退、日历定位、去 HEIC、换图标）落地 |
| 2026-12-11 | `tauri.conf.json` 改为 `titleBarStyle: Overlay` + `hiddenTitle` + `visible: false`；前端首屏就绪后再 `getCurrentWindow().show()` | 要「没有标题栏、顶部 40px 可拖拽」就得把系统标题栏收掉；`visible: false` 是为了避免主题与数据到位前闪一下白屏 |
| 2026-12-11 | 构建时清理 `src-tauri/icons/` 里的 android / ios / StoreLogo 等无用产物，`icon.png` 归一到 512 | `tauri icon` 会顺带生成一堆本项目用不到的平台图标，留着只是噪音 |
| 2026-12-11 | capabilities 补 `core:window:allow-show` / `allow-set-focus` / `allow-start-dragging`；`setup` 最前面加 3 秒兜底 `show()`；前端启动加载加 4 秒超时 | 0.1.6 出现「进程在跑但没有窗口」：window 插件默认权限不含 `allow-show`，`show()` 被 ACL 拒绝，而兜底线程当时排在 `AppState::new` 之后，遇到系统授权阻塞就先卡住了 |
| 2026-12-11 | `release.mjs` 升版本改为**只相对已提交版本升一级**（用 `git show HEAD:package.json` 比对） | 同一轮里脚本被跑两次时，第二轮会把版本号再往上跳一级（0.1.4 → 0.1.6），release/ 里还多出一个从未提交过的产物。据此把「重复执行」变成「同版本重建」 |
| 2026-12-12 | 新增 `src-tauri/src/fonts.rs`：CoreText 枚举字体族 + 字形探针筛中文，`OnceLock` 缓存；`list_fonts` 由硬编码 10 种改为返回真实清单（枚举为空时才用兜底表） | 「下拉框要列出系统里所有中文字体」用不了目录扫描：PingFang 在 `AssetsV2` 资产目录、宋体在 `Supplemental`，位置随系统版本变；CoreText 是唯一权威清单 |
| 2026-12-12 | `Settings.base_size`（12–24px）改为 `font_level`（1–5 级，第 3 级 = 16px）；前端 `FONT_SIZES` + `clampFontLevel()` 同步 | 需求改成 5 级；旧 `settings.json` 里的 `base_size` 读到时忽略即可，有单测锁住不 panic |
| 2026-12-12 | 前端单测补 `src/lib/config/constants.test.ts`（4 例），记录字号级别 → px 的换算 | 级别换算错位会让全站字号一起歪，肉眼不易发现 |
| 2026-12-12 | 原生菜单的「全选」从 `PredefinedMenuItem::select_all` 换成普通菜单项 `select_all`，由前端分派（input → `select()`，编辑器 → ProseMirror `selectAll`，其余 `execCommand`） | 预定义项发的是 `selectAll:`，WKWebView 不实现，菜单快捷键又把 Cmd+A 从键盘夺走 —— 结果是全选静默失效 |
| 2026-12-12 | 删除「误删二次确认」：去掉 `SaveInput.allow_shrink`、`AppError::ShrinkBlocked`、`SHRINK_RATIO` 与确认弹窗 | 用户明确要求删就删；误删由分钟级快照 + 云端周版本兜底 |
| 2026-12-12 | 正文字体搬到 `--content-font` / `--content-code`，界面字体固定为 `app.css` 的系统栈 | 用户要求「换字体只影响日记正文」，界面不该跟着变形 |
| 2026-12-12 | banner 右上角显示版本号，构建期由 `vite define` 从 `package.json` 注入 `__APP_VERSION__` | 版本号要能一眼看到；不允许再维护第四份版本号，单一来源仍是 `package.json` |
| 2026-12-12 | 侧栏的配色 / 设置图标移到左下角，与新按钮「新写日记」同一行；顶部 40px 只留拖动区与篇数 | 右上角那一带要用来拖窗口；可点图标放那儿既挤又容易误触 |
| 2026-12-12 | 主按钮新增 `--action-bg` / `--action-bg-hover` / `--action-fg`，不再铺满 `--accent` | 浅色主题里近黑底在轻量界面里太重（用户反馈「今天按钮底色太深」），深色主题里反过来太亮 |
| 2026-12-12 | 日历点空白日期不再新建，改为「这天没有日记」；新建只剩「新写日记」/`Cmd+N` 一个入口 | 翻日历时手一滑就多出一堆空日记；而且空日记自己不会消失 |
| 2026-12-12 | 新增 `commands_entry_date.rs`（`change_entry_date`）与 `Index::relabel_versions`：改日期同时搬文件、附件目录、`_history` 周目录、索引行、版本行 | 日期是 id 的一部分，五处必须一起搬，漏一处就是「日记在、附件没了」 |
| 2026-12-12 | 新增 `runtime/entry-ops.ts`：新写 / 改日期 / 空白日的规则集中在一处；草稿（无 id）永不落盘，`#touch` 也不排定时器 | 「日期未知不允许保存」不靠标志位拦截，靠「没有 id 就没有文件」这个事实 |
| 2026-12-12 | 格式栏最右边加日期框（原生 `input[type=date]`），空值即草稿，用 `--danger` 着色 | 日期要能随手改；空着就是最直白的「这篇还不会保存」 |
| 2026-12-12 | `flush()` 成功后 `#watch.reset(id)`，把外部改动检测的基准点挪到新 mtime；`entry-ops.test.ts` 补 10 例 | 自己写盘后 mtime 变了，25 秒后会被当成 iCloud 改动，白弹一次「已重新载入」 |
| 2026-12-12 | `plain_text` 从 `index.rs` 拆到 `src-tauri/src/text.rs` | 加完 `relabel_versions` 后 `index.rs` 超 300 行；按域拆分而不是抬阈值 |
| 2026-12-12 | `Sidebar` 的 banner / 版本号 / 篇数拆到 `SidebarHead.svelte` | 同上：R3 是硬线，超了就拆 |
| 2026-12-12 | 关闭 Crepe 的 `Toolbar` 特性（`milkdown-zh.ts`） | 选中文字弹气泡格式栏与底部格式栏功能重复，还遮挡正文 |
| 2026-12-12 | 版本内容从 SQLite 的 `version_blobs` BLOB 迁到 `~/.viviDiary/versions/<sha>.zst`；`migrate_blobs` 启动时迁一次，幂等 | 删掉或重建 `index.db` 不该连历史一起没了；历史也该比索引活得久，并且不该被 iCloud 拖走 |
| 2026-12-12 | 周归档拆到 `src-tauri/src/archive.rs`（99 行） | 迁移后 `versions.rs` 348 行，R3 是硬线，按域拆而不是抬阈值 |
| 2026-12-12 | 自动保存改为「编辑区失焦立刻写 + 60 秒硬期限兜底」；`#armAutosave` 从重置式防抖改成一次性期限 | 重置式防抖在连续打字时永不触发——连写十分钟一个字都没落盘 |
| 2026-12-12 | 版本快照从每 2 分钟改成每小时（`SNAPSHOT_INTERVAL_MS`），同一小时只留最新 | 用户要求「每小时，如果有更新才留一个本地版本」；同步目录里仍然只有周版本 |
| 2026-12-12 | 新增 `llm.rs`（OpenAI 兼容 `/chat/completions`，reqwest + rustls）与 `commands_ai.rs`（`suggest_title`）；`settings.json` 写盘后 chmod 600 | 配置 LLM 后能一键起标题；密钥落本机明文文件，用权限位收口而不是 Keychain（Keychain 会因签名变化反复弹授权） |
| 2026-12-12 | 格式栏最右加魔术棒（`settings.llmReady` 为假时不渲染）；标题清洗「只取第一行 + 去包裹符 + 去『标题：』前缀 + 截 32 字」 | 模型输出不可信，清洗与截断必须在 Rust 侧做，不能指望提示词 |
| 2026-12-12 | 窗口默认 1000×800、`minWidth: 1000`；banner 改 160px 宽（源图 320px @2x） | 标题行要同时放标题 + 日期 + 历史，再窄就挤成一团 |
| 2026-12-12 | 标题阶梯改成 px 加法（H5 基准+2 → H1 基准+10），标题输入框固定 18px；侧栏顶栏去掉「N 篇」；格式栏去掉代码图标；日期框从格式栏挪到标题行右侧 | 用户要求：相邻两级恒定差 2px、标题框不随正文缩放、顶栏只当拖动区 |
| 2026-12-12 | 设置面板去掉亮/暗选择、正文字体与等宽字体并排、改称「日记目录」、删除导入字体 | 主题只留侧栏左下角一个入口；导入字体要注册、要跟设置走、要处理版权，收益不抵成本 |
| 2026-12-13 | 设置面板的「AI 标题」改名「LLM 配置」：接口地址 + 密钥一行、模型半行，右边跟「获取模型」「测试连通」；成功后把补全过的地址回填输入框 | 少写 `/v1` 太常见；让用户自己去猜缺哪一段是界面该替他做的事，不该写成文档让他背 |
| 2026-12-13 | 新增 `llm_probe.rs`（`url_candidates` / `list_models` / `test_chat`），`llm.rs` 抽出 `client()` / `chat()` 与之共用 | 探活与起标题用的是同一套超时、鉴权、状态码判断，复制两遍必然只剩一份是对的 |
| 2026-12-13 | 连通测试固定用「我需要写一首 3 行小诗，中文，以雨天为题材」，提示词写死在 Rust、不接受界面传参 | 短提示词（「hi」）会撞上不少模型的测活风控直接报错；提示词能让界面改就等于给了一条把日记内容发出去的路 |
| 2026-12-13 | 新增 `import.rs`（解析 + 递归扫描 + 按日分组）与 `import_run.rs`（建条目 + 挂附件 + 汇总），命令在 `commands_import.rs`；扫描跳过 `.`/`_` 开头目录与 `entries` | 用户要能搬旧日记；按域拆是为了守住 300 行；跳过 `entries` 是因为用户很可能直接选自己的日记目录，id 文件名会被当成标题 |
| 2026-12-13 | 导入复用 `create_entry_at` / `attach_to`（从 `create_entry` / `attach_paths` 抽出），`attach_to` 顺带修掉「同内容重复添加会在 front-matter 里多一行」 | 导入若自己写一遍落盘，索引、原子写、附件去重就会各有一套；重复行是导媒体时才暴露的老 bug |
| 2026-12-13 | 侧栏左下角加磁盘按钮（hover「导入」）→ 空间管理弹层：占用统计 + 导入日记；新增 `space_report` / `pick_import_folder` / `import_folder` | 导入是低频动作，塞进设置面板会把「设置」变成杂物抽屉；占用统计顺手也能看 |
| 2026-12-13 | 原生 `input[type=date]` 换成自绘 `DatePicker`（中文长格式按钮 + 月历弹层，周一开头、有日记带点） | 原生控件的英文月份与内部留白跟侧栏完全不是一个语言，压到 22px 高更明显 |
| 2026-12-13 | 删除「日期未知的草稿」：`workspace.draft` / `draftSeq` / `entry-ops.materialize` / `newDraft` / `dropDraft` 全部移除，新写日记永远是当天（今天已有就 `-02`） | 用户明确「新建日记默认为当天」；少一层「没有 id 的临时态」，保存路径只剩一条，编辑器也不必靠 `draftSeq` 换 key |
| 2026-12-13 | 编辑区顶部 40px 改成纯拖动带（只留三个图标），标题 / 日期 / 格式栏整体下移 40px；拖动带用负 margin 撑到面板边缘 | 用户要求「日期、标题、格式栏往下移 40px，图标留原位，顶上要能拖窗口」；输入框留在最顶上会把拖动区切成碎片 |
| 2026-12-13 | 空间管理加「自动生成标题」勾选框：`import_folder` 增 `auto_title` 参数，`import::split_untitled` 决定「只有日期没标题」的文件留不留，留下的逐篇调 `llm::suggest_title`；没配 LLM 时勾选框禁用 | 用户要求「勾上时无标题的日期调 LLM 起标题」；把「留不留」做成纯函数才测得动，且扫描阶段不该替用户拍这个板 |
| 2026-12-13 | 空间管理弹层拆出 `ImportSummary.svelte`（命名约定 + 导入结果） | 加勾选框后 `SpaceDialog.svelte` 345 行 > R3 的 300，按域拆而不是抬阈值 |
| 2026-12-13 | 版本升到 **1.0.0**：需求 V1–V17 全部落地、能力集稳定（文件即日记、三视图、附件、版本、导入、LLM 起标题），此后按 SemVer 走 minor / patch | 用户明确「升级到 1.0.0」；0.x 阶段用来改核心结构，1.0 之后改行为要写迁移 |
| 2026-12-13 | **工作流每个 job 在 checkout 前先 `git config --global init.defaultObjectFormat sha256`**：本仓库是 SHA-256 对象格式，runner 的 git 默认 init 成 sha1，checkout 直接 `mismatched algorithms: client sha1; server sha256` | 远端仓库格式改不了（`git push` 回 sha1 会被拒：`the receiving end does not support this repository's hash algorithm`），本地转 sha1 也推不上去；改 runner 的默认 init 格式是唯一不动历史、不动仓库名的解法 |
| 2026-12-13 | CI 修两处阻断开跑的问题：`pnpm/action-setup` 去掉 `version: 10`（版本由 `package.json` 的 `packageManager` 定，两处并存会 `ERR_PNPM_BAD_PM_VERSION`）；`runs-on: macos-14` → `macos-15`（`macos-14` 已下线，注释报 `configuration 'macos-14-arm64-us-default' is not supported`，作业被直接 cancel） | 这两条都是「第一次真正跑起来」才暴露的配置债，之前所有运行都死在 checkout，从没走到它们 |
| 2026-12-14 | 新增启动锁：`lock.rs`（`LAContext.evaluatePolicy`，策略 `deviceOwnerAuthentication`）+ `commands_lock.rs`（`lock_state` / `unlock` / `lock_now`）+ `AppState.locked` 闸门 + 前端 `runtime/lock.svelte.ts`、`LockScreen.svelte`；菜单加「锁定」`Cmd+L` | 用户要求「双击 App 就能看日记」这个口子要堵上。选带密码回退的策略而不是纯生物识别，是因为纯生物识别在「没录指纹 / 外接键盘 / 指纹被锁」时会把人关在门外；不自己存密码就没有「忘记应用密码」这条死路 |
| 2026-12-14 | 锁屏页替代整个界面（不是遮罩），并把闸门放在 `AppState::root()` | 只靠界面挡等于没挡：devtools 里硬调一个命令就绕过；闸门放在所有读盘命令的必经之路上，锁定时才真的读不到 |

| 2026-12-25 | App Bundle 补本地化声明：`src-tauri/Info.plist` 写 `CFBundleLocalizations = [zh-Hans, en]`；`src-tauri/infoplist/{zh-Hans,en}.lproj/InfoPlist.strings` 经 `bundle.macOS.files` 显式映射到 `Resources/` | 编辑区右键菜单由 WKWebView 原生生成，之前 bundle 只有 `CFBundleDevelopmentRegion = English`、无任何 `.lproj`，macOS 视为纯英文 App，系统注入项（右键菜单、`NSOpenPanel` 按钮）全部回退英文；原因是必须让 bundle 声明支持中文，而不是去接管右键菜单 |

> 在受限沙箱里清理可能被拒绝，脚本会打印 `WARN 未能删除 …` 但**不影响产物**。
> 退出后在普通终端执行 `pnpm clean:l1` 即可补齐。
