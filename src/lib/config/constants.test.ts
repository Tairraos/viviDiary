// 字号分级的单测：级别 → px 的换算一旦错位，全站字号都会跟着歪，
// 而且肉眼很难发现「第 4 级到底是 18 还是 17」，所以钉死在测试里。

import { describe, expect, it } from 'vitest'
import {
  DEFAULT_FONT_LEVEL,
  FONT_SIZES,
  MAX_FONT_LEVEL,
  MIN_FONT_LEVEL,
  clampFontLevel,
  sizeOfLevel,
} from './constants.ts'

describe('字号级别', () => {
  it('默认第 3 级就是设计稿的 16px', () => {
    expect(DEFAULT_FONT_LEVEL).toBe(3)
    expect(sizeOfLevel(DEFAULT_FONT_LEVEL)).toBe(16)
  })

  it('五级之间单调递增', () => {
    expect(FONT_SIZES).toHaveLength(5)
    for (let i = 1; i < FONT_SIZES.length; i += 1) {
      expect(FONT_SIZES[i]).toBeGreaterThan(FONT_SIZES[i - 1])
    }
  })

  it('越界级别夹回 1–5', () => {
    expect(clampFontLevel(0)).toBe(MIN_FONT_LEVEL)
    expect(clampFontLevel(-3)).toBe(MIN_FONT_LEVEL)
    expect(clampFontLevel(9)).toBe(MAX_FONT_LEVEL)
    expect(sizeOfLevel(99)).toBe(sizeOfLevel(MAX_FONT_LEVEL))
  })

  it('小数四舍五入、NaN 回落到默认级', () => {
    expect(clampFontLevel(2.6)).toBe(3)
    expect(clampFontLevel(Number.NaN)).toBe(DEFAULT_FONT_LEVEL)
    expect(clampFontLevel(Number.POSITIVE_INFINITY)).toBe(DEFAULT_FONT_LEVEL)
  })
})
