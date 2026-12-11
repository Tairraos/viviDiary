// 版本用例层：会话结束时拍快照，恢复前先备份当前内容。

import { api } from '../repo/ipc'
import type { Entry, EntryStats, VersionMeta } from '../types/models'

/** 内容没变时 Rust 侧返回 null，不产生垃圾版本 */
export async function snapshot(id: string): Promise<VersionMeta | null> {
  return api.snapshotEntry(id)
}

export async function list(id: string): Promise<VersionMeta[]> {
  return api.listVersions(id)
}

export async function read(versionId: number): Promise<string> {
  return api.readVersion(versionId)
}

export async function restore(versionId: number): Promise<Entry> {
  return api.restoreVersion(versionId)
}

export async function pin(versionId: number, pinned: boolean): Promise<void> {
  await api.pinVersion(versionId, pinned)
}

export async function stats(id: string): Promise<EntryStats> {
  return api.entryStats(id)
}

export async function archiveNow(): Promise<string | null> {
  return api.archiveNow()
}

export async function rebuild(): Promise<number> {
  return api.rebuildIndex()
}

export async function purgeTrash(days = 30): Promise<number> {
  return api.purgeTrash(days)
}

/** 只读 mtime，用于识别外部（iCloud）改动 */
export async function mtime(id: string): Promise<number> {
  return api.entryMtime(id)
}
