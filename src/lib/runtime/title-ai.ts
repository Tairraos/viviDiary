// 「让 AI 起个标题」这一件事。
//
// 放在独立模块里而不是塞进 Workspace：它需要网络、会失败、有忙闲状态，
// 而 Workspace 只想知道「标题该改成什么」。

import * as ai from '../service/ai'
import { toAppError } from '../types/models'
import { toasts } from './toasts.svelte'
import type { Workspace } from './workspace.svelte'

/** 用当前正文换一个标题；只改内存，落盘仍走统一的自动保存 */
export async function suggestTitle(ws: Workspace) {
  if (ws.aiBusy) return
  if (!ws.body.trim()) {
    toasts.warn('正文还是空的，没什么可概括')
    return
  }
  ws.aiBusy = true
  try {
    const title = await ai.suggestTitle(ws.body)
    if (title && title !== ws.title) {
      ws.title = title
      ws.markDirty()
    }
    toasts.ok('标题已更新')
  } catch (e) {
    toasts.error(toAppError(e).message)
  } finally {
    ws.aiBusy = false
  }
}
