// 日记用例层：调用 repo、决定「什么时候算保存完成」，不碰磁盘也不碰 DOM。

import { api } from '../repo/ipc'
import type { Entry, EntryList, LoadedEntry, SaveOutcome, SearchHit } from '../types/models'

export async function loadEntries(): Promise<EntryList> {
  return api.listEntries()
}

export async function openEntry(id: string): Promise<LoadedEntry> {
  return api.loadEntry(id)
}

export async function createOn(date: string): Promise<Entry> {
  return api.createEntry(date)
}

/** 改日期会换 id：文件、附件、云端历史、索引与版本记录由后端一起搬 */
export async function changeDate(id: string, date: string): Promise<Entry> {
  return api.changeEntryDate(id, date)
}

export interface SaveRequest {
  id: string
  title: string
  body: string
}

/** 保存不需要先比对内容：Rust 侧的原子写足够便宜，多写一次不会损失什么。 */
export async function saveEntry(req: SaveRequest): Promise<SaveOutcome> {
  return api.saveEntry({ id: req.id, title: req.title, body: req.body })
}

export async function removeEntry(id: string): Promise<void> {
  await api.deleteEntry(id)
}

export async function search(query: string, limit = 200): Promise<SearchHit[]> {
  const q = query.trim()
  if (!q) return []
  return api.searchEntries(q, limit)
}

/** 字数：中文按字算，英文按词里的字符也算，够用且稳定 */
export function charCount(body: string): number {
  return [...body].length
}
