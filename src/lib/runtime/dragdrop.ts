// 把 Tauri 的原生拖放事件接成「拖进窗口就是加附件」。
// webview 关掉了 HTML5 文件拖放（dragDropEnabled 默认 true），所以必须走原生事件。

import { getCurrentWebview } from '@tauri-apps/api/webview'
import * as attach from './attachments.ts'
import { toasts } from './toasts.svelte.ts'
import { workspace } from './workspace.svelte.ts'

export async function listenFileDrop(): Promise<() => void> {
  try {
    const unlisten = await getCurrentWebview().onDragDropEvent((event) => {
      if (event.payload.type !== 'drop') return
      const paths = event.payload.paths ?? []
      if (paths.length === 0) return
      if (!workspace.activeId) {
        toasts.warn('先打开一篇日记，附件才能有归处')
        return
      }
      void attach.attachPaths(workspace, paths)
    })
    return unlisten
  } catch {
    // 浏览器里跑（pnpm dev:web）时没有 webview API，静默跳过
    return () => {}
  }
}
