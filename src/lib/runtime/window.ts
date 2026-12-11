// 窗口外观控制：窗口以 visible:false 启动，首屏就绪后再显示，避免白闪。
// 非 Tauri 环境（vite 单独跑前端调样式）下调用会失败，静默忽略即可。

import { getCurrentWindow } from '@tauri-apps/api/window'

/** 显示主窗口并把它提到前台 */
export async function revealWindow(): Promise<void> {
  try {
    const win = getCurrentWindow()
    await win.show()
    await win.setFocus()
  } catch {
    // 浏览器里没有窗口对象，忽略
  }
}
