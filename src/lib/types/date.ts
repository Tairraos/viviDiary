// 日期与分组计算。纯函数，无副作用，可单测。

import type { EntryMeta, SearchHit } from './models'

export interface DayCell {
  date: string
  day: number
  count: number
  titles: string[]
}

export interface MonthGrid {
  month: number
  label: string
  /** 6 行 × 7 列，空格用 null 占位 */
  weeks: (DayCell | null)[][]
}

export interface MonthNode {
  key: string
  label: string
  entries: EntryMeta[]
}

export interface YearNode {
  key: string
  label: string
  months: MonthNode[]
}

export const WEEKDAYS = ['一', '二', '三', '四', '五', '六', '日']

const pad2 = (n: number) => String(n).padStart(2, '0')

export function isoDate(y: number, m: number, d: number): string {
  return `${y}-${pad2(m)}-${pad2(d)}`
}

export function todayISO(): string {
  const now = new Date()
  return isoDate(now.getFullYear(), now.getMonth() + 1, now.getDate())
}

export function daysInMonth(y: number, m: number): number {
  return new Date(y, m, 0).getDate()
}

/** 周一为一周第一天时，该月 1 号之前要空出的格数 */
export function leadingBlanks(y: number, m: number): number {
  const dow = new Date(y, m - 1, 1).getDay() // 0=周日
  return (dow + 6) % 7
}

export function monthGrid(y: number, m: number, counts: Map<string, DayCell>): MonthGrid {
  const total = daysInMonth(y, m)
  const blanks = leadingBlanks(y, m)
  const cells: (DayCell | null)[] = []
  for (let i = 0; i < blanks; i++) cells.push(null)
  for (let d = 1; d <= total; d++) {
    const date = isoDate(y, m, d)
    const found = counts.get(date)
    cells.push({ date, day: d, count: found?.count ?? 0, titles: found?.titles ?? [] })
  }
  while (cells.length % 7 !== 0) cells.push(null)
  const weeks: (DayCell | null)[][] = []
  for (let i = 0; i < cells.length; i += 7) weeks.push(cells.slice(i, i + 7))
  return { month: m, label: `${m} 月`, weeks }
}

/** `2026-12-13` → `周六`（周一为一周第一天） */
export function weekdayName(date: string): string {
  const [y, m, d] = date.split('-').map(Number)
  if (!y || !m || !d) return ''
  const dow = new Date(y, m - 1, d).getDay() // 0 = 周日
  return `周${WEEKDAYS[(dow + 6) % 7]}`
}

/** `2026-12-13` → `2026年12月13日 周六`：标题行右侧用中文，别把 ISO 串直接甩给用户 */
export function humanDate(date: string): string {
  const [y, m, d] = date.split('-')
  if (!y || !m || !d) return date
  return `${y}年${Number(m)}月${Number(d)}日 ${weekdayName(date)}`
}

/** 颜色深浅档位：0 无日记，1–4 随当日篇数递增 */
export function heatLevel(count: number): number {
  if (count <= 0) return 0
  if (count === 1) return 1
  if (count === 2) return 2
  if (count <= 4) return 3
  return 4
}

/** 日历年份下界：日记不可能早于 2000 年 */
export const CALENDAR_MIN_YEAR = 2000

/**
 * 日历可选年份区间：2000 年 → 下个月所在的年份。
 * 也就是说只有到了 12 月，明年才会出现在选择器里（11 月看不到明年）。
 */
export function calendarYearRange(now: Date = new Date()): { min: number; max: number } {
  const next = new Date(now.getFullYear(), now.getMonth() + 1, 1)
  return { min: CALENDAR_MIN_YEAR, max: Math.max(CALENDAR_MIN_YEAR, next.getFullYear()) }
}

export function monthLabel(mm: string): string {
  return `${Number(mm)} 月`
}

export function entryLabel(meta: { date: string; title: string }): string {
  const mmdd = meta.date.slice(5)
  const title = meta.title.trim()
  return title ? `${mmdd} ${title}` : `${mmdd} 无标题`
}

/** 年 → 月 → 日记（同月内日记处于同一层级） */
export function buildTree(entries: EntryMeta[]): YearNode[] {
  const years = new Map<string, Map<string, EntryMeta[]>>()
  for (const e of entries) {
    const y = e.date.slice(0, 4)
    const m = e.date.slice(5, 7)
    if (!years.has(y)) years.set(y, new Map())
    const months = years.get(y)!
    if (!months.has(m)) months.set(m, [])
    months.get(m)!.push(e)
  }
  return [...years.entries()]
    .sort((a, b) => b[0].localeCompare(a[0]))
    .map(([year, months]) => ({
      key: year,
      label: `${year} 年`,
      months: [...months.entries()]
        .sort((a, b) => b[0].localeCompare(a[0]))
        .map(([mm, list]) => ({
          key: `${year}-${mm}`,
          label: monthLabel(mm),
          entries: list.sort((a, b) => b.id.localeCompare(a.id)),
        })),
    }))
}

/** 搜索命中还原成同样的日期树，只保留命中项与所属节点 */
export function hitsToMetas(hits: SearchHit[]): EntryMeta[] {
  return hits.map((h) => ({
    id: h.id,
    date: h.date,
    title: h.title,
    updated: '',
    attachment_count: 0,
    path: '',
    mtime: 0,
    size: 0,
  }))
}

export function countByDate(entries: EntryMeta[]): Map<string, DayCell> {
  const map = new Map<string, DayCell>()
  for (const e of entries) {
    const found = map.get(e.date)
    if (found) {
      found.count += 1
      found.titles.push(e.title.trim() || '无标题')
    } else {
      map.set(e.date, {
        date: e.date,
        day: Number(e.date.slice(8, 10)),
        count: 1,
        titles: [e.title.trim() || '无标题'],
      })
    }
  }
  return map
}

/** 把 `\u0001命中\u0002` 切成三段，前端只做文本渲染，不拼 HTML */
export function splitSnippet(
  snippet: string | null,
): { before: string; hit: string; after: string } | null {
  if (!snippet) return null
  const open = snippet.indexOf('\u0001')
  const close = snippet.indexOf('\u0002', open + 1)
  if (open < 0 || close < 0) return { before: snippet, hit: '', after: '' }
  return {
    before: snippet.slice(0, open),
    hit: snippet.slice(open + 1, close),
    after: snippet.slice(close + 1),
  }
}

export function formatTime(iso: string): string {
  if (!iso) return ''
  const d = new Date(iso)
  if (Number.isNaN(d.getTime())) return iso
  return `${pad2(d.getHours())}:${pad2(d.getMinutes())}`
}

export function formatDateTime(iso: string): string {
  if (!iso) return ''
  const d = new Date(iso)
  if (Number.isNaN(d.getTime())) return iso
  return `${d.getFullYear()}-${pad2(d.getMonth() + 1)}-${pad2(d.getDate())} ${pad2(d.getHours())}:${pad2(d.getMinutes())}`
}

export function formatBytes(n: number): string {
  if (n < 1024) return `${n} B`
  if (n < 1024 * 1024) return `${(n / 1024).toFixed(0)} KB`
  if (n < 1024 * 1024 * 1024) return `${(n / 1048576).toFixed(1)} MB`
  return `${(n / 1073741824).toFixed(2)} GB`
}
