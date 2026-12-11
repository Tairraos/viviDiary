// 前端常量。与 docs/requirements.md 的数值一一对应，改这里必须同步改需求文档。

import type { Settings } from '../types/models'

/** 编辑停顿多久落盘（需求 §9） */
export const AUTOSAVE_MS = 800
/** 标题防抖（需求 §4） */
export const TITLE_DEBOUNCE_MS = 500
/** 空闲多久判定会话结束、生成版本快照（需求 §9） */
export const SESSION_IDLE_MS = 5 * 60 * 1000
/** 编辑中每 2 分钟自动打一份本地快照（需求 §9 D11） */
export const SNAPSHOT_INTERVAL_MS = 2 * 60 * 1000
/** 搜索输入防抖 */
export const SEARCH_DEBOUNCE_MS = 180
/** 误改拦截阈值：删除超过原文这个比例需二次确认（需求 §9） */
export const SHRINK_RATIO = 0.3

export const MIN_BASE_SIZE = 12
export const MAX_BASE_SIZE = 24
export const LINE_HEIGHT = 1.65

export const DEFAULT_SETTINGS: Settings = {
  root_dir: null,
  body_font: 'PingFang SC',
  code_font: 'SF Mono',
  base_size: 16,
  sidebar_width: 300,
  last_entry_id: null,
  view_mode: 'tree',
  never_remind_download: false,
  theme: 'light',
}

/** 备用字体栈，避免用户选的字体缺字时掉到系统默认衬线 */
export function fontStack(family: string): string {
  return `'${family}', 'PingFang SC', 'Hiragino Sans GB', -apple-system, BlinkMacSystemFont, sans-serif`
}

export function codeStack(family: string): string {
  return `'${family}', 'SF Mono', Menlo, Monaco, 'Courier New', monospace`
}

export const APP_NAME = 'viviDiary'
