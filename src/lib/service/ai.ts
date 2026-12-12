// AI 用例层：目前只有「拿正文换标题」。
//
// 正文由调用方给（工作区里的最新内容，可能还没落盘），后端只负责发请求与清洗结果。

import { api } from '../repo/ipc'

/** 返回一个清洗过、≤32 字的标题；失败会抛（上层转提示条） */
export async function suggestTitle(body: string): Promise<string> {
  return api.suggestTitle(body)
}
