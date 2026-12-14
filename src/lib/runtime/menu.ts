// 原生菜单事件：Rust 侧只把菜单 id 丢过来，做什么由前端决定，两端不重复实现动作。

import { listen, type UnlistenFn } from '@tauri-apps/api/event'

export type MenuAction =
  'new_entry' | 'save' | 'search' | 'settings' | 'download_all' | 'select_all' | 'lock'

const KNOWN: MenuAction[] = [
  'new_entry',
  'save',
  'search',
  'settings',
  'download_all',
  'select_all',
  'lock',
]

/** 未知 id 一律忽略：macOS 上预定义项（关于/隐藏/退出）由系统直接处理 */
export function listenMenu(handler: (action: MenuAction) => void): Promise<UnlistenFn> {
  return listen<string>('vd:menu', (event) => {
    const id = event.payload as MenuAction
    if (KNOWN.includes(id)) handler(id)
  })
}
