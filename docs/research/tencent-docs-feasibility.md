# viviDiary 可行性研究：Tauri + 腾讯文档作为日记存储

> 研究日期 2026-12-10。结论：8 条需求全部可实现，但有 1 个硬前提（开放平台开发者应用 + HTTPS 回调中转）和 3 个技术坑（富文本往返有损、图片无宽高参数、配额上限）。

## 一、腾讯文档开放平台真实能力（官方文档核对）

鉴权：OAuth2 授权码模式，三个请求头 `Access-Token` / `Client-Id` / `Open-Id`。

- `GET /oauth/v2/authorize`：参数 `client_id`、`redirect_uri`（**仅支持 HTTPS，且域名必须在应用白名单**）、`new_login=1`、`response_type=code`、`scope=all`、`state`。
- `GET /oauth/v2/token`：`client_id` + `client_secret` + `redirect_uri` + `grant_type=authorization_code` + `code`（10 分钟有效、一次性）。
  返回 `access_token`（示例 `expires_in = 259200`，即 3 天）、`refresh_token`（1 年）、`user_id`（即 Open-Id）、`scope`。
  **官方明确要求 token 交换必须由第三方服务端发起**，不能放在客户端。

| 能力 | 接口 | 关键限制 |
|---|---|---|
| 新建文档到指定文件夹 | `POST /openapi/drive/v2/files`（`title`、`type=doc`、`folderID`） | 标题 **≤36 字符**；限频 300 次/分；scope `scope.drive.creatable` |
| 列文件夹内容 | `GET /openapi/drive/v2/folders/{folderID}` | 分页；一次拿到整目录元信息，适合做差异检测 |
| 文件元信息 | `GET /openapi/drive/v2/files/{fileID}/metadata` | 含 `modifiedTime` |
| 读正文（结构化） | `GET /openapi/doc/v3/{fileId}` | 返回 `document` 节点树 + `version`；150 次/分 |
| 写 / 改正文 | `POST /openapi/doc/v3/{fileId}:batchUpdate` | 单批 **≤30 个 request**；`version` 与最新版相差 ≤100；任一操作失败整批回滚 |
| 批量更新支持的操作 | `insertText` / `replaceText` / `deleteContent` / `insertImage` / `insertParagraph` / `insertTable` / `updateTextProperty` / `insertComment` | `deleteContent` 存在 → 可做全量重写 |
| 上传图片 | `POST /openapi/resources/v2/images` → `imageId` | `insertImage` 只有 `imageId` + `location`，**没有宽高参数** |
| 导出文档 | `POST /openapi/drive/v2/files/{fileID}/async-export` | **每用户每天仅 9 次**，且只能导 `doc` / `pdf` → 不能当同步通道 |
| 远程搜索 | `GET /openapi/drive/v2/search` | 关键词搜索，可做兜底 |
| 用量查询 | `GET /openapi/drive/v2/util/resource-use` | 免费额度 **20000 次/应用**（2025-07-01 起），超出需买资源包 |

正文节点结构（`GET doc v3`）：`Document → MainStory → Section → Paragraph → Run → Text`，区间模型 `begin`/`end`。
图片为 `Drawing` 节点，`drawingProperty.inlineKeyword.picture.uri` 给出**图片链接**，`shape.transform.extent.cx/cy` 为像素宽高。
段落/文本样式支持 `bold`、`color`、`backgroundColor`、字号、字体、缩进、对齐、编号、表格、代码块（`textBoxProperty.isCodeBlock`）。

## 二、需求逐条判定

| # | 需求 | 判定 | 依据 / 风险 |
|---|---|---|---|
| 1 | Tauri 打包 macOS | ✅ 低风险 | Tauri 2.x + macOS 12+；自用 ad-hoc 签名即可，分发才需 Apple 开发者账号 |
| 2 | 日记存腾讯文档，指定文件夹为根 | ✅ 可做 | `folderID` 创建 + 文件夹列表；**前提是拿到开发者应用与 scope** |
| 3 | 本地部分日记与远程自动同步 | ⚠️ 可做，需限定语义 | 富文本往返（doc tree ⇄ Markdown）有损；用 `version` + `modifiedTime` 判冲突，两边都改则提示而非自动覆盖 |
| 4 | 本地搜索 | ✅ | SQLite FTS5；中文需 `trigram` 分词或接 jieba，默认 `unicode61` 对中文几乎不可用 |
| 5 | 新日记先本地后同步 | ✅ 天然契合 | 本地 Markdown 为唯一真源 + outbox 队列，离线可用 |
| 6 | 远程历史只读、不同步到本地 | ✅ | 用 `GET doc v3` 渲染只读视图；**不能用导出**（9 次/天） |
| 7 | 图文混排 | ⚠️ 有坑 | 写入需 `upload_image` → `insertImage`；社区反馈插入后 `cx=cy=0` 图片不显示，必须 PoC 验证 |
| 8 | 可配置 LLM（提炼标题等） | ✅ | 走 OpenAI 兼容接口，Key 存 Keychain；注意标题 36 字符上限 |

## 三、三个硬约束（决定架构，不能绕过）

1. **必须有服务端组件**：`redirect_uri` 必须 HTTPS 且域名白名单，桌面 app 的 `http://127.0.0.1` 回调不可行；且 Client Secret 不能下发到客户端。
   → 最小方案：Cloudflare Worker / Vercel 上一个约 100 行的中转：`/callback` 收 code → 换 token → 存一次性 transfer code → App 轮询取回。免费额度足够。
   → 原型期替代：用户手动粘贴 `access_token`（3 天过期，仅用于验证链路）。
2. **开发者资质**：开放平台需选择主体注册并审核（接入流程页写明可选个人主体），但 2025 年官方客服有过"不开放个人开发者 API"的答复，存在不确定性。
   → 第一步就花半小时去注册并创建应用，确认能申请到 `scope.doc`、`scope.drive.creatable`、`scope.drive.exportable`。
3. **配额 20000 次/应用（不是每用户）**：单用户日记场景按每天 10 次调用估算可撑一两年；多用户产品必须买资源包。

## 四、推荐架构

- 本地真源：每篇日记一个 `.md` + `assets/`（图片原图），文件夹结构 `viviDiary/2026/12/2026-12-10.md`。
- 索引：SQLite（`entries` 表存 `remote_file_id`、`base_version`、本地/远程 mtime、同步状态）+ FTS5 全文索引。
- 同步引擎（Rust）：启动时拉一次文件夹列表做差异检测（一次调用拿到全目录元信息，避免逐篇查 metadata 烧配额）；编辑停顿 2s → 本地落盘 → outbox → `batchUpdate` 增量写远程。
- 远程渲染：`GET doc v3` 的节点树自行渲染成只读页面，图片用 `picture.uri` 直接显示。
- 冲突策略：`base_version` 与远程 `version` 不一致且本地有改动 → 标记冲突，保留本地副本并让用户选"以本地为准 / 以远程为准"。
- 编辑写远程的两种粒度：
  - 增量（推荐）：按段落 `replaceText` / `insertText`，省配额、保留远程批注；
  - 全量（兜底）：`deleteContent` 全文 + 重新插入，注意单批 30 个 request 上限，长文需分多批。

## 五、PoC 顺序（先验证再动工）

- P0：注册开发者应用，申请 scope；用中转服务跑通 OAuth，拿到 token 并刷新。
- P1：`create` 到指定 folderID + `batchUpdate insertText`，网页端确认排版。
- P2：上传图片 + `insertImage`，确认宽高是否为 0（最大不确定项）。
- P3：`GET doc v3` 读回 → 转 Markdown，评估损耗（标题、列表、加粗、表格、图片位置）。
- P4：Tauri 壳 + 本地 `.md` + FTS5 搜索。
- P5：同步引擎 + 冲突处理 + 只读远程视图。
- P6：LLM 配置与"提炼标题/摘要"。

## 六、备选方案（若 P0/P2 卡住）

- **智能表格当同步后端**：一条日记一条记录（标题、日期、Markdown、图片 ID、`updated_at`），记录级增删改查无富文本往返损耗，多端增量同步更稳；远程观感是表格，可再双写一份在线文档做阅读层。
- **导出接口 + WebDAV 类存储**：若只是要"云端能看"，坚果云/自建 WebDAV + 静态渲染成本低一个数量级，但脱离"腾讯文档"这个需求。

## 七、无服务器 + 无腾讯文档的方案空间（2026-12-10 追加）

约束推导：不想要服务器 ⇒ 不能用需要 `client_secret` 服务端换取 token 的服务（腾讯文档、Google Drive 网页应用模式），只能走三类通道：

1. **系统/客户端同步的普通文件夹**（零认证）：iCloud Drive、Dropbox 桌面客户端、OneDrive 客户端指定的本地目录。App 只读写本地路径，同步由 OS/厂商客户端负责。
2. **公开客户端 OAuth + PKCE + localhost 回调**（无需 secret、无需服务器）：Dropbox（App key + `http://127.0.0.1:PORT` 重定向，PKCE 不需 App secret）、OneDrive（Microsoft Graph 公共客户端 + `http://localhost`，不填 secret，需 `offline_access`）。
3. **密钥型协议**（无需 OAuth）：WebDAV（坚果云 / NAS / Nextcloud / Alist）、S3 兼容（R2 / B2 / OSS）、Git 私有仓库（PAT）。

| 候选 | 认证 | 需服务器 | 选择性本地同步 | 远程阅读 | 关键限制 |
|---|---|---|---|---|---|
| 坚果云 WebDAV | 应用密码 | 否 | ✅ PROPFIND 列表 + 按需 GET | 网页版/手机 App 预览 md、看图 | 免费版 600 请求/30 分钟、单次列目录 750 项、单文件 500MB、流量额度小 |
| 自建 WebDAV（NAS/Nextcloud） | 账号密码 | 否（有设备即可） | ✅ | 自带 Web UI | 需一台常开设备 |
| iCloud Drive 文件夹 | 无 | 否 | ❌ 整目录同步（仅"优化存储"可驱逐） | iCloud.com / iPhone 文件 App | Sonoma+ 需"完全磁盘访问"或用户授权目录；冲突产生副本文件；`~/Library/Mobile Documents/com~apple~CloudDocs` **不能硬编码**（Apple 明确要求走 API/用户选择） |
| Dropbox（PKCE） | App key 公开 | 否 | ✅ | 网页预览 | 国内网络不稳；免费 2GB |
| OneDrive（Graph PKCE） | Client ID 公开 | 否 | ✅ | 网页预览 | 同上；需 `offline_access` 才拿 refresh token |
| Git 私有仓库（GitHub/Gitee） | PAT | 否 | ✅ sparse-checkout | 网页渲染 Markdown 最佳 | 图片二进制使仓库膨胀；自动 commit 冲突处理麻烦 |
| S3 兼容（R2/B2/OSS） | AccessKey | 否 | ✅ | ❌ 无浏览界面 | 只适合当备份层，不适合阅读 |
| Google Drive | OAuth | 是（受限 scope 需验证） | ✅ | 网页预览 | 不推荐：验证流程与国内可达性都差 |

结论：**WebDAV 抽象层**是最优解——同一套代码可接坚果云、NAS、Nextcloud、Alist；iCloud/Dropbox 文件夹模式作为"零配置"降级路径。设计上抽一个 `StorageAdapter`（`list` / `get` / `put` / `delete` / `history`），先把 WebDAV 与 LocalFolder 两个实现做完即可覆盖绝大多数场景。

无服务器必须接受的两处降级：
- **远程阅读体验**：不再有"腾讯文档网页版富文本编辑器"，只剩云端文件列表里的 Markdown 纯文本预览/图片查看。要排版好的阅读，得额外生成自包含 HTML 推到静态托管（GitHub Pages / R2 + 域名，属于托管服务而非自建服务器）。
- **选择性同步**：iCloud 这类"整目录同步"做不到只留部分；真正"本地只存子集"要靠 WebDAV / S3 / Git 自己维护清单。
