// 导入与空间占用的用例层。
//
// 只做「调命令 + 把错误归一化」：怎么解析文件名、怎么挂附件、怎么去重全在 Rust 里，
// 前端不该有第二套导入规则。

import { api } from '../repo/ipc'
import { toAppError, type ImportReport, type SpaceReport } from '../types/models'

export async function spaceReport(): Promise<SpaceReport> {
  try {
    return await api.spaceReport()
  } catch (e) {
    throw toAppError(e)
  }
}

/** 选一个文件夹（取消返回 null） */
export async function pickFolder(): Promise<string | null> {
  try {
    return await api.pickImportFolder()
  } catch (e) {
    throw toAppError(e)
  }
}

/** 真的导入：只读源目录，不移动、不删除。`autoTitle` 由弹层的勾选框给 */
export async function importFolder(path: string, autoTitle: boolean): Promise<ImportReport> {
  try {
    return await api.importFolder(path, autoTitle)
  } catch (e) {
    throw toAppError(e)
  }
}
