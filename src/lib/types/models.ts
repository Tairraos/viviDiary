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
  base_size: number
  sidebar_width: number
  last_entry_id: string | null
  view_mode: ViewMode
}

export interface FontCatalog {
  system: string[]
  imported: string[]
}

export type ViewMode = 'tree' | 'calendar' | 'search'

/** 命令失败时的序列化形态；kind 用于分派，message 直接给人看。 */
export interface AppError {
  kind:
    'io' | 'db' | 'yaml' | 'image' | 'media_in_body' | 'not_found' | 'invalid' | 'shrink_blocked'
  message: string
  /** 仅 shrink_blocked 时有值 */
  removed?: number | null
  total?: number | null
}

export function isAppError(e: unknown): e is AppError {
  return typeof e === 'object' && e !== null && 'kind' in e && 'message' in e
}

export function toAppError(e: unknown): AppError {
  if (isAppError(e)) return e
  if (e instanceof Error) return { kind: 'invalid', message: e.message }
  return { kind: 'invalid', message: String(e) }
}
