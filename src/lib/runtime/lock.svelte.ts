// 启动锁的状态。
//
// 锁着的时候整个界面只有一个锁屏页，侧栏 / 编辑器根本不挂载——不是拿遮罩盖住，
// 是压根不渲染，DOM 里没有日记内容。后端另有一道闸门（`AppState::root()`），
// 所以就算有人从 devtools 里硬调命令也读不到盘。

import * as lockApi from '../service/lock.ts'
import { toAppError } from '../types/models.ts'

class LockStore {
  /** 现在是锁着的 */
  locked = $state(false)
  /** 这台机器能不能做设备所有者认证（没指纹也没登录密码时为假，那就干脆不锁） */
  supported = $state(true)
  /** 系统面板正在等用户按手指 */
  busy = $state(false)
  /** 上一轮失败的原因（「已取消」「指纹不匹配」…） */
  error = $state('')

  /** 启动时问一次。界面在 `locked` 为真时渲染锁屏页 */
  async boot() {
    try {
      const s = await lockApi.lockState()
      this.supported = s.supported
      this.locked = s.locked && s.supported
    } catch (e) {
      // 查不到状态就当没锁：这时候把人挡在外面毫无意义，日记还在磁盘上
      console.error('[viviDiary] 读取锁定状态失败', e)
      this.locked = false
    }
  }

  async unlock(): Promise<boolean> {
    if (this.busy || !this.locked) return !this.locked
    this.busy = true
    this.error = ''
    try {
      await lockApi.unlock()
      this.locked = false
      return true
    } catch (e) {
      this.error = toAppError(e).message
      return false
    } finally {
      this.busy = false
    }
  }

  /** 手动上锁。调用方负责先把正在写的内容落盘 */
  async lockNow() {
    try {
      await lockApi.lockNow()
      this.locked = true
      this.error = ''
    } catch (e) {
      this.error = toAppError(e).message
    }
  }
}

export const lock = new LockStore()
