// 未下载文件用例层：只负责转调，判断逻辑在 Rust 侧。

import { api } from '../repo/ipc'
import type { DownloadReport, PendingScan, Settings } from '../types/models'

export async function scan(): Promise<PendingScan> {
  return api.scanPending()
}

/** 只发出下载请求，iCloud 自己排队；是否落地靠下一次 scan 判断 */
export async function downloadAll(): Promise<DownloadReport> {
  return api.downloadAllPending()
}

/** 让菜单项【日记全量下载】在有未下载文件时才亮 */
export async function syncMenu(enabled: boolean): Promise<void> {
  await api.setDownloadMenuEnabled(enabled)
}

export async function setNeverRemind(value: boolean): Promise<Settings> {
  return api.setNeverRemindDownload(value)
}
