// 附件用例层：把「从哪来」的差异（路径 / 剪贴板 Blob / 选择器）收敛成同一组结果。

import { api } from '../repo/ipc'
import type { AttachResult } from '../types/models'

export async function addPaths(id: string, paths: string[]): Promise<AttachResult> {
  return api.attachPaths(id, paths)
}

export async function pickAndAdd(id: string): Promise<AttachResult | null> {
  return api.pickAndAttach(id)
}

export async function removeAttachment(id: string, file: string): Promise<AttachResult> {
  return api.deleteAttachment(id, file)
}

export async function reorder(id: string, order: string[]): Promise<AttachResult> {
  return api.reorderAttachments(id, order)
}

/** Blob → base64。分块拼接，避免 `String.fromCharCode(...bigArray)` 爆栈。 */
export async function blobToBase64(blob: Blob): Promise<string> {
  const buf = new Uint8Array(await blob.arrayBuffer())
  let binary = ''
  const chunk = 0x8000
  for (let i = 0; i < buf.length; i += chunk) {
    binary += String.fromCharCode(...buf.subarray(i, i + chunk))
  }
  return btoa(binary)
}

/** 剪贴板里的图片直接转附件，绝不进正文（需求 §5） */
export async function addClipboardImage(id: string, blob: Blob): Promise<AttachResult> {
  const data = await blobToBase64(blob)
  return api.attachClipboard(id, data)
}

/** 从粘贴事件里挑出所有图片文件 */
export function imageFilesFrom(data: DataTransfer | null): File[] {
  if (!data) return []
  const out: File[] = []
  for (const item of Array.from(data.items ?? [])) {
    if (item.kind === 'file' && item.type.startsWith('image/')) {
      const f = item.getAsFile()
      if (f) out.push(f)
    }
  }
  if (out.length === 0) {
    for (const f of Array.from(data.files ?? [])) {
      if (f.type.startsWith('image/')) out.push(f)
    }
  }
  return out
}

/** 拖拽进入窗口的文件（Finder 拖来的图片/视频） */
export function filesFromDrop(data: DataTransfer | null): File[] {
  if (!data) return []
  return Array.from(data.files ?? [])
}
