// 附件操作：从「怎么来的」到「写进 front-matter」的完整流程。
// 抽成独立模块是为了让 workspace 保持可读——它已经承载了保存与版本两套时序。

import * as media from '../service/media'
import { toAppError, type Attachment } from '../types/models'
import { toasts } from './toasts.svelte'

export interface AttachTarget {
  activeId: string | null
  updateAttachments(next: Attachment[]): void
}

export async function attachPaths(ws: AttachTarget, paths: string[]): Promise<void> {
  if (!ws.activeId) return
  try {
    const res = await media.addPaths(ws.activeId, paths)
    ws.updateAttachments(res.attachments)
    res.notes.forEach((n) => toasts.push(n, 'info'))
    if (res.added > 0) toasts.ok(`已加入 ${res.added} 个附件`)
  } catch (e) {
    toasts.error(toAppError(e).message)
  }
}

export async function attachPick(ws: AttachTarget): Promise<void> {
  if (!ws.activeId) return
  try {
    const res = await media.pickAndAdd(ws.activeId)
    if (!res) return
    ws.updateAttachments(res.attachments)
    res.notes.forEach((n) => toasts.push(n, 'info'))
    if (res.added > 0) toasts.ok(`已加入 ${res.added} 个附件`)
  } catch (e) {
    toasts.error(toAppError(e).message)
  }
}

/** 粘贴/拖入的 Blob：逐个走压缩管线，一个失败不影响其余 */
export async function attachBlobs(ws: AttachTarget, blobs: Blob[]): Promise<void> {
  if (!ws.activeId || blobs.length === 0) return
  for (const blob of blobs) {
    try {
      const res = await media.addClipboardImage(ws.activeId, blob)
      ws.updateAttachments(res.attachments)
      res.notes.forEach((n) => toasts.push(n, 'info'))
    } catch (e) {
      toasts.error(toAppError(e).message)
    }
  }
}

export async function removeAttachment(ws: AttachTarget, file: string): Promise<void> {
  if (!ws.activeId) return
  try {
    const res = await media.removeAttachment(ws.activeId, file)
    ws.updateAttachments(res.attachments)
    toasts.ok('附件已移入回收站')
  } catch (e) {
    toasts.error(toAppError(e).message)
  }
}

export async function reorder(ws: AttachTarget, order: string[]): Promise<void> {
  if (!ws.activeId) return
  try {
    const res = await media.reorder(ws.activeId, order)
    ws.updateAttachments(res.attachments)
  } catch (e) {
    toasts.error(toAppError(e).message)
  }
}

/** 拖拽进来的本地文件：Tauri 的拖放事件带绝对路径，比 File 更省事 */
export function droppedPaths(e: DragEvent): string[] {
  const anyEvent = e as DragEvent & { detail?: { paths?: string[] } }
  return anyEvent.detail?.paths ?? []
}
