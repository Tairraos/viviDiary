// 日期与分组纯函数的单测（D5：前端此前完全没有测试覆盖）。
//
// 只测可判定的行为，不测样式；日历滚动这类依赖布局的一律放到手测清单里。

import { describe, expect, it } from 'vitest'
import type { EntryMeta, SearchHit } from './models'
import {
  buildTree,
  calendarYearRange,
  countByDate,
  daysInMonth,
  entryLabel,
  formatBytes,
  heatLevel,
  isoDate,
  leadingBlanks,
  monthGrid,
  splitSnippet,
  hitsToMetas,
} from './date'

function meta(id: string, title = ''): EntryMeta {
  return {
    id,
    date: `${id.slice(0, 4)}-${id.slice(5, 7)}-${id.slice(8, 10)}`,
    title,
    updated: '',
    attachment_count: 0,
    path: '',
    mtime: 0,
    size: 0,
  }
}

describe('isoDate / daysInMonth / leadingBlanks', () => {
  it('补零', () => {
    expect(isoDate(2026, 1, 5)).toBe('2026-01-05')
  })

  it('闰年 2 月 29 天，平年 28 天', () => {
    expect(daysInMonth(2024, 2)).toBe(29)
    expect(daysInMonth(2026, 2)).toBe(28)
    expect(daysInMonth(2026, 12)).toBe(31)
  })

  it('周一为一周起点：2026-01-01 是周四，前面空 3 格', () => {
    expect(new Date(2026, 0, 1).getDay()).toBe(4)
    expect(leadingBlanks(2026, 1)).toBe(3)
  })
})

describe('monthGrid', () => {
  it('网格按 7 列对齐，且天数不丢', () => {
    const grid = monthGrid(2026, 1, new Map())
    for (const week of grid.weeks) expect(week).toHaveLength(7)
    const days = grid.weeks.flat().filter((c) => c !== null)
    expect(days).toHaveLength(31)
    expect(days[0]!.date).toBe('2026-01-01')
    expect(days[30]!.date).toBe('2026-01-31')
    expect(grid.label).toBe('1 月')
  })

  it('把当日篇数与标题填进格子', () => {
    const counts = countByDate([meta('2026-01-02-01', '暖气'), meta('2026-01-02-02', '散步')])
    const grid = monthGrid(2026, 1, counts)
    const cell = grid.weeks.flat().find((c) => c?.date === '2026-01-02')!
    expect(cell.count).toBe(2)
    expect(cell.titles).toEqual(['暖气', '散步'])
  })
})

describe('heatLevel', () => {
  it('档位边界', () => {
    expect([0, 1, 2, 3, 4, 5, 99].map(heatLevel)).toEqual([0, 1, 2, 3, 3, 4, 4])
  })
})

describe('calendarYearRange', () => {
  it('11 月看不到明年，12 月才能选到明年', () => {
    expect(calendarYearRange(new Date(2026, 10, 15))).toEqual({ min: 2000, max: 2026 })
    expect(calendarYearRange(new Date(2026, 11, 15))).toEqual({ min: 2000, max: 2027 })
  })

  it('下界永远是 2000 年', () => {
    expect(calendarYearRange(new Date(1999, 5, 1)).min).toBe(2000)
    expect(calendarYearRange(new Date(2026, 0, 1)).min).toBe(2000)
  })
})

describe('buildTree', () => {
  it('年 / 月 / 日记都按倒序，同月日记同层级', () => {
    const tree = buildTree([
      meta('2025-12-31-01'),
      meta('2026-01-01-01'),
      meta('2026-01-01-02'),
      meta('2026-03-02-01'),
    ])
    expect(tree.map((y) => y.key)).toEqual(['2026', '2025'])
    expect(tree[0].months.map((m) => m.key)).toEqual(['2026-03', '2026-01'])
    expect(tree[0].months[1].entries.map((e) => e.id)).toEqual(['2026-01-01-02', '2026-01-01-01'])
  })
})

describe('countByDate / entryLabel', () => {
  it('无标题用占位文案，累计篇数', () => {
    const map = countByDate([meta('2026-01-02-01', '  '), meta('2026-01-02-02', '暖气')])
    expect(map.get('2026-01-02')).toMatchObject({ count: 2, day: 2 })
    expect(map.get('2026-01-02')!.titles).toEqual(['无标题', '暖气'])
  })

  it('标题为空时只显示月日', () => {
    expect(entryLabel({ date: '2026-01-02', title: '' })).toBe('01-02 无标题')
    expect(entryLabel({ date: '2026-01-02', title: '暖气' })).toBe('01-02 暖气')
  })
})

describe('splitSnippet', () => {
  it('切成三段，保留原文不做 HTML 转义', () => {
    expect(splitSnippet('前\u0001中\u0002后')).toEqual({ before: '前', hit: '中', after: '后' })
  })

  it('没有标记时整体当 before', () => {
    expect(splitSnippet('纯文本')).toEqual({ before: '纯文本', hit: '', after: '' })
    expect(splitSnippet(null)).toBeNull()
  })
})

describe('hitsToMetas / formatBytes', () => {
  it('搜索命中还原成日期树可用的元信息', () => {
    const hits: SearchHit[] = [
      { id: '2026-01-02-01', date: '2026-01-02', title: '暖气', title_hit: true, snippet: null },
    ]
    expect(hitsToMetas(hits)[0]).toMatchObject({ id: '2026-01-02-01', date: '2026-01-02' })
  })

  it('字节换算三档', () => {
    expect(formatBytes(512)).toBe('512 B')
    expect(formatBytes(2048)).toBe('2 KB')
    expect(formatBytes(5 * 1048576)).toBe('5.0 MB')
  })
})
