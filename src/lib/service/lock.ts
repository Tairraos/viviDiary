// 启动锁的用例层：只做「调命令 + 把错误归一化」。
//
// 真正的系统面板在 Rust（LocalAuthentication），这里不判断「指纹对不对」，
// 只把「认证没通过」转成一句能显示的话。

import { api } from '../repo/ipc'
import { toAppError, type LockState } from '../types/models'

export async function lockState(): Promise<LockState> {
  try {
    return await api.lockState()
  } catch (e) {
    throw toAppError(e)
  }
}

export async function unlock(): Promise<void> {
  try {
    await api.unlock()
  } catch (e) {
    throw toAppError(e)
  }
}

export async function lockNow(): Promise<void> {
  try {
    await api.lockNow()
  } catch (e) {
    throw toAppError(e)
  }
}
