# 安全边界

> 一个不联网、不注册、单机单人用的日记应用。安全重点是「别把本地数据弄坏」和「别让附件路径跑出目录」。

## 1. 数据边界

| 位置 | 内容 | 是否离开本机 |
|---|---|---|
| 用户选的根目录（通常 iCloud） | `.md` 正文、附件、`_trash/`、`_backup/` | 是（由系统云盘同步） |
| `~/Library/Application Support/viviDiary/` | `index.db`、`fonts/` | 否 |
| `~/.viviDiary/` | `settings.json`（根目录、主题、字体字号等，明文） | 否 |
| 网络 | 无 | — |

- **应用自身不发任何网络请求**。没有遥测、没有崩溃上报、没有版本检查。
- `index.db` 的正文摘录确实进了索引库，但索引库不在云盘目录内，不会因为同步泄露到别处。
- 关闭窗口不需要断网也能正常工作——这正是选 iCloud 而放弃云文档 API 的原因。

## 2. 路径穿越

所有来自前端或 front-matter 的路径部件都必须被约束在根目录内：

- 附件名来自 `front-matter.attachments[].file`，属于**用户可编辑内容**。`attachment::path_of` 与 `remove_file` 显式拒绝含 `/` 或 `..` 的名字。
- 条目 ID 必须是 `YYYY-MM-DD-NN` 格式（`entry::parse_id`），路径由 ID 推导，不接受任意字符串拼路径。
- 根目录只在设置里选择一次，之后从 `~/.viviDiary/settings.json` 读取，不接受前端传入任意绝对路径。
- 导入字体只接受 `.ttf / .otf / .woff2` 三种扩展名，文件名取原名不拼接路径。

## 3. Webview 与协议

- CSP 收紧（`tauri.conf.json`）：`script-src 'self'`，`img-src`/`media-src` 只额外允许 `asset:`、`http://asset.localhost`、`data:`、`blob:`。
- 附件通过 `asset:` 协议显示，scope 在**运行时**授予用户选的根目录与 App Support（`allow_scope`）。构建期不写死任何目录。
- 前端没有任何 `dangerouslySetInnerHTML` 类操作。搜索片段用 `\u0001/\u0002` 标记切分成三段纯文本渲染，**不拼 HTML**，因此不存在片段注入。
- 唯一的内联样式注入是导入字体的 `@font-face`，内容来自本地文件名，不来自网络。

## 4. 依赖攻击面

| 依赖 | 用途 | 备注 |
|---|---|---|
| `image` / `kamadak-exif` | 图片解码 | 只开 jpeg/png/webp/gif 四个 feature，减少解析器面积 |
| `rusqlite`（bundled） | 索引与版本 | 不开放 SQL 拼接接口给前端，所有 SQL 在 Rust 内固定 |
| `zip` / `zstd` | 归档与压缩 | 只读自己刚 `VACUUM INTO` 出来的库 |
| `sha2` | 内容寻址 | 仅做哈希，不做校验用途 |

许可证检查未自动化（见技术债 D8）。

## 5. 二期：LLM

- API Key 存 **macOS Keychain**，不写 `~/.viviDiary/settings.json`（后者是明文 JSON）。
- 发出去的只有用户在界面上显式触发的那一篇内容，不做后台批量。
- 未配置 Key 时所有 AI 入口隐藏，不出现「功能存在但点不动」的状态。
- 供应商可配置（OpenAI 兼容协议），不绑定单一厂商。

## 6. 明确不做

- 不加密本地文件。用户选的是 iCloud，加密会让 Finder 与其它 Markdown 编辑器都读不了，与「纯文件」的核心取舍冲突。
- 不做应用级密码/锁屏。需要的话用系统锁屏。
- 不做多用户与权限。单人自用。
