// 窗口外观控制：窗口以 visible:false 启动，首屏就绪后再显示，避免白闪。
//
// 这里**不能把错误静默吞掉**：Tauri 的 window 插件默认权限集合里没有 `allow-show`，
// 没在 capabilities 里显式声明时 show() 会被 ACL 拒绝——一声不响地失败，表现就是
// 「进程起来了但一个窗口都没有」。所以：
//   · 失败时打到 console，在 webview 控制台一眼能看到；
//   · Rust 侧 setup 里另有 3 秒兜底，保证最坏情况窗口也会自己亮出来。

import { getCurrentWindow } from '@tauri-apps/api/window'

/** 显示主窗口并把它提到前台 */
export async function revealWindow(): Promise<void> {
  try {
    const win = getCurrentWindow()
    await win.show()
    // 置顶失败不该影响「窗口已经可见」这个事实
    await win.setFocus().catch(() => undefined)
  } catch (e) {
    console.error('[viviDiary] 显示主窗口失败（检查 capabilities 里的 core:window:allow-show）', e)
  }
}
