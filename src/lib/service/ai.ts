// AI 用例层：起标题、配置期的列模型与连通测试。
//
// 正文/配置由调用方给（可能是输入框里还没落盘的内容），后端只负责发请求与清洗结果。

import { api } from '../repo/ipc'
import type { ModelList, ProbeReport } from '../types/models'

/** 返回一个清洗过、≤32 字的标题；失败会抛（上层转提示条） */
export async function suggestTitle(body: string): Promise<string> {
  return api.suggestTitle(body)
}

/** 列模型；`base_url` 可能是补过 `/v1` 的那个，调用方要写回输入框 */
export async function fetchModels(baseUrl: string, apiKey: string): Promise<ModelList> {
  return api.fetchModels(baseUrl, apiKey)
}

/** 真发一次对话确认三样都对；同样带回修好的地址 */
export async function testLlm(
  baseUrl: string,
  apiKey: string,
  model: string,
): Promise<ProbeReport> {
  return api.testLlm(baseUrl, apiKey, model)
}
