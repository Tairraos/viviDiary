// Tauri 命令的唯一调用点。上层不许直接 invoke，改名或加参数只改这里。

import { convertFileSrc, invoke } from '@tauri-apps/api/core'
import type {
  AttachResult,
  CloudVersion,
  DownloadReport,
  Entry,
  EntryList,
  EntryStats,
  FontCatalog,
  ImportReport,
  LoadedEntry,
  LockState,
  ModelList,
  PendingScan,
  ProbeReport,
  SpaceReport,
  SaveOutcome,
  SearchHit,
  Settings,
  VersionMeta,
} from '../types/models'

export const api = {
  // 设置
  getSettings: () => invoke<Settings>('get_settings'),
  saveSettings: (next: Settings) => invoke<Settings>('save_settings', { next }),
  pickRootFolder: () => invoke<Settings | null>('pick_root_folder'),
  listFonts: () => invoke<FontCatalog>('list_fonts'),

  // 日记
  listEntries: () => invoke<EntryList>('list_entries'),
  loadEntry: (id: string) => invoke<LoadedEntry>('load_entry', { id }),
  createEntry: (date: string) => invoke<Entry>('create_entry', { date }),
  /** 改日记日期：后端会把文件、附件、云端历史、索引与版本一起搬走 */
  changeEntryDate: (id: string, date: string) => invoke<Entry>('change_entry_date', { id, date }),
  saveEntry: (input: { id: string; title: string; body: string }) =>
    invoke<SaveOutcome>('save_entry', { input }),
  deleteEntry: (id: string) => invoke<void>('delete_entry', { id }),
  searchEntries: (query: string, limit?: number) =>
    invoke<SearchHit[]>('search_entries', { query, limit }),

  // 启动锁
  /** 锁着没有、这台机器支不支持 */
  lockState: () => invoke<LockState>('lock_state'),
  /** 弹系统面板做一次认证（Touch ID，失败可回退 Mac 登录密码） */
  unlock: () => invoke<void>('unlock'),
  /** 手动上锁（菜单「锁定」/ Cmd+L） */
  lockNow: () => invoke<void>('lock_now'),

  /** 用一篇正文换一个标题（需要先在设置里配好 LLM） */
  suggestTitle: (body: string) => invoke<string>('suggest_title', { body }),
  /** 配置期：拉模型列表（`GET {base}/models`），成功后带回可用的地址 */
  fetchModels: (baseUrl: string, apiKey: string) =>
    invoke<ModelList>('fetch_models', { baseUrl, apiKey }),
  /** 配置期：真发一次三行小诗，验证地址 + 密钥 + 模型 */
  testLlm: (baseUrl: string, apiKey: string, model: string) =>
    invoke<ProbeReport>('test_llm', { baseUrl, apiKey, model }),

  // 空间管理：导入与占用
  spaceReport: () => invoke<SpaceReport>('space_report'),
  pickImportFolder: () => invoke<string | null>('pick_import_folder'),
  /** `autoTitle`：勾选后，只有日期没标题的文件会调 LLM 起标题（后端没配 LLM 就照旧跳过） */
  importFolder: (path: string, autoTitle: boolean) =>
    invoke<ImportReport>('import_folder', { path, autoTitle }),

  // 附件
  attachPaths: (id: string, paths: string[]) => invoke<AttachResult>('attach_paths', { id, paths }),
  attachClipboard: (id: string, dataBase64: string) =>
    invoke<AttachResult>('attach_clipboard', { id, dataBase64 }),
  pickAndAttach: (id: string) => invoke<AttachResult | null>('pick_and_attach', { id }),
  deleteAttachment: (id: string, file: string) =>
    invoke<AttachResult>('delete_attachment', { id, file }),
  reorderAttachments: (id: string, order: string[]) =>
    invoke<AttachResult>('reorder_attachments', { id, order }),

  // 版本与维护
  snapshotEntry: (id: string) => invoke<VersionMeta | null>('snapshot_entry', { id }),
  listVersions: (id: string) => invoke<VersionMeta[]>('list_versions', { id }),
  readVersion: (versionId: number) => invoke<string>('read_version', { versionId }),
  restoreVersion: (versionId: number) => invoke<Entry>('restore_version', { versionId }),
  pinVersion: (versionId: number, pinned: boolean) =>
    invoke<void>('pin_version', { versionId, pinned }),
  entryStats: (id: string) => invoke<EntryStats>('entry_stats', { id }),
  archiveNow: () => invoke<string | null>('archive_now'),
  rebuildIndex: () => invoke<number>('rebuild_index'),
  purgeTrash: (days?: number) => invoke<number>('purge_trash', { days }),
  revealAssets: (id: string) => invoke<void>('reveal_assets', { id }),
  entryMtime: (id: string) => invoke<number>('entry_mtime', { id }),

  // 云端周历史（跟着 iCloud 走的那份）
  listCloudVersions: (id: string) => invoke<CloudVersion[]>('list_cloud_versions', { id }),
  readCloudVersion: (id: string, week: string) =>
    invoke<string>('read_cloud_version', { id, week }),
  restoreCloudVersion: (id: string, week: string) =>
    invoke<Entry>('restore_cloud_version', { id, week }),

  // 未下载文件（iCloud 占位桩）
  scanPending: () => invoke<PendingScan>('scan_pending'),
  downloadAllPending: () => invoke<DownloadReport>('download_all_pending'),
  setDownloadMenuEnabled: (enabled: boolean) =>
    invoke<void>('set_download_menu_enabled', { enabled }),
  setNeverRemindDownload: (value: boolean) =>
    invoke<Settings>('set_never_remind_download', { value }),
}

/** 附件绝对路径 → 可在 <img>/<video> 里用的 asset: URL */
export function assetUrl(dir: string, file: string): string {
  return convertFileSrc(`${dir}/${file}`)
}

export function fileUrl(path: string): string {
  return convertFileSrc(path)
}
