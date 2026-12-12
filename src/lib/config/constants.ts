// 前端常量。与 docs/requirements.md 的数值一一对应，改这里必须同步改需求文档。

import type { Settings } from '../types/models'

/** 编辑停顿多久落盘（需求 §9）。失焦会先走一次强制落盘，这里是兜底节奏 */
export const AUTOSAVE_MS = 60 * 1000
/** 标题防抖（需求 §4） */
export const TITLE_DEBOUNCE_MS = 500
/** 空闲多久判定会话结束、生成版本快照（需求 §9） */
export const SESSION_IDLE_MS = 5 * 60 * 1000
/** 编辑中每小时打一份本地快照（需求 §9 D11）；同一小时内只留最新，由后端 prune 保证 */
export const SNAPSHOT_INTERVAL_MS = 60 * 60 * 1000
/** 搜索输入防抖 */
export const SEARCH_DEBOUNCE_MS = 180

/** 字号共 5 级，第 3 级是默认值（16px，与设计稿一致）。缩放只动 --font-size-base，
    标题、代码、引用都按 em 跟着走，所以「所有字体一起变大」是免费的。 */
export const FONT_SIZES = [13, 14, 16, 18, 20]
export const MIN_FONT_LEVEL = 1
export const MAX_FONT_LEVEL = 5
export const DEFAULT_FONT_LEVEL = 3
export const LINE_HEIGHT = 1.65

/** 越界的级别一律夹回 1–5，防止手改 settings.json 把界面撑坏 */
export function clampFontLevel(level: number): number {
  if (!Number.isFinite(level)) return DEFAULT_FONT_LEVEL
  return Math.min(MAX_FONT_LEVEL, Math.max(MIN_FONT_LEVEL, Math.round(level)))
}

/** 级别换算成正文 px；1→13、2→14、3→16、4→18、5→20 */
export function sizeOfLevel(level: number): number {
  return FONT_SIZES[clampFontLevel(level) - 1]
}

export const DEFAULT_SETTINGS: Settings = {
  root_dir: null,
  body_font: 'PingFang SC',
  code_font: 'SF Mono',
  font_level: DEFAULT_FONT_LEVEL,
  sidebar_width: 300,
  last_entry_id: null,
  view_mode: 'tree',
  never_remind_download: false,
  theme: 'light',
  llm_base_url: '',
  llm_api_key: '',
  llm_model: '',
}

/** 备用字体栈，避免用户选的字体缺字时掉到系统默认衬线 */
export function fontStack(family: string): string {
  return `'${family}', 'PingFang SC', 'Hiragino Sans GB', -apple-system, BlinkMacSystemFont, sans-serif`
}

export function codeStack(family: string): string {
  return `'${family}', 'SF Mono', Menlo, Monaco, 'Courier New', monospace`
}

export const APP_NAME = 'viviDiary'
