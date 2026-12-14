// 领域模型。字段名与 Rust 侧的 serde 输出保持一致（snake_case），不做二次映射。

export type AttachmentKind = 'image' | 'video'

export interface Attachment {
  file: string
  kind: AttachmentKind
  width?: number
  height?: number
  size?: number
}

export interface Entry {
  id: string
  date: string
  title: string
  created: string
  updated: string
  attachments: Attachment[]
  body: string
}

export interface EntryMeta {
  id: string
  date: string
  title: string
  updated: string
  attachment_count: number
  path: string
  mtime: number
  size: number
}

export interface EntryList {
  entries: EntryMeta[]
  /** iCloud 冲突副本，标记但不导入 */
  conflicts: string[]
  /** 被 iCloud 驱逐成 .icloud 占位桩的数量 */
  skipped: number
}

export interface SearchHit {
  id: string
  date: string
  title: string
  title_hit: boolean
  snippet: string | null
}

export interface VersionMeta {
  id: number
  entry_id: string
  created: string
  bytes: number
  sha: string
  pinned: boolean
}

export interface LoadedEntry {
  entry: Entry
  assets_dir: string
  assets_exist: boolean
}

export interface SaveOutcome {
  entry: Entry
  versions: number
}

export interface AttachResult {
  attachments: Attachment[]
  added: number
  notes: string[]
}

export interface EntryStats {
  versions: number
  chars: number
  attachment_bytes: number
}

export interface Settings {
  root_dir: string | null
  body_font: string
  code_font: string
  /** 字号级别 1–5，第 3 级 = 16px */
  font_level: number
  sidebar_width: number
  last_entry_id: string | null
  view_mode: ViewMode
  /** 启动时发现未下载文件不再弹窗 */
  never_remind_download: boolean
  /** 亮/暗配色，切换后写进 `~/.viviDiary/settings.json` */
  theme: Theme
  /** LLM 起标题：OpenAI 兼容的根地址，如 `https://api.openai.com/v1` */
  llm_base_url: string
  /** 密钥只存本机 `~/.viviDiary/settings.json`（权限 600） */
  llm_api_key: string
  llm_model: string
}

export type Theme = 'light' | 'dark'

/** 拉模型列表的结果：`base_url` 是真正能用的地址（可能补了 `/v1`） */
export interface ModelList {
  base_url: string
  models: string[]
}

/** 连通测试成功后的回执 */
export interface ProbeReport {
  base_url: string
  model: string
  elapsed_ms: number
  /** 模型回的第一行（截短），让用户看到「它真的通了」 */
  sample: string
}

/** 启动锁的状态 */
export interface LockState {
  /** 现在锁着吗 */
  locked: boolean
  /** 这台机器能不能做设备所有者认证；为假时界面不显示锁屏 */
  supported: boolean
}

/** 空间管理里显示的占用 */
export interface SpaceReport {
  entries: number
  attachments: number
  attachment_bytes: number
  version_count: number
  version_bytes: number
  trash_bytes: number
  index_bytes: number
}

/** 导入结果：只报告，不改源文件 */
export interface ImportReport {
  entries: number
  attachments: number
  skipped: number
  ignored: number
  /** 没有标题、靠 LLM 起出来的篇数 */
  titled: number
  /** 没有标题又没勾「自动生成标题」而被跳过的文件数 */
  untitled: number
  notes: string[]
  first_date: string | null
}

/** iCloud 把长期未用的文件换成 `.xxx.icloud` 占位桩，这里是扫出来的结果 */
export interface PendingScan {
  pending: number
  /** 真实路径（去掉前导点与 .icloud 后缀） */
  files: string[]
}

export interface DownloadReport {
  /** 已发出的下载请求数，不代表已经落地 */
  requested: number
  failed: number
}

/** 云端周版本：`_history/<年>/<id>/<年>-W<周>.md` */
export interface CloudVersion {
  week: string
  path: string
  size: number
}

/** 可选字体：0.1.13 起只列系统已安装的中文字体，不再支持导入字体文件 */
export interface FontCatalog {
  system: string[]
}

export type ViewMode = 'tree' | 'calendar' | 'search'

/** 命令失败时的序列化形态；kind 用于分派，message 直接给人看。 */
export interface AppError {
  kind:
    'io' | 'db' | 'yaml' | 'image' | 'media_in_body' | 'not_found' | 'invalid' | 'net' | 'locked'
  message: string
}

export function isAppError(e: unknown): e is AppError {
  return typeof e === 'object' && e !== null && 'kind' in e && 'message' in e
}

export function toAppError(e: unknown): AppError {
  if (isAppError(e)) return e
  if (e instanceof Error) return { kind: 'invalid', message: e.message }
  return { kind: 'invalid', message: String(e) }
}
