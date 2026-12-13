// 「哪一天」的规则单测。
//
// 0.1.14 起没有「日期未知的草稿」了：新写日记永远是当天，今天写过就是第二篇。
// 这里钉死四条：新建始终落当天、改日期走五处搬家、搬家前先落盘、空白日绝不新建。

import { beforeEach, describe, expect, it, vi } from 'vitest'
import * as entriesApi from '../service/entries'
import type { Entry, EntryMeta } from '../types/models'
import { todayISO } from '../types/date'
import * as ops from './entry-ops'
import { history } from './history.svelte'
import type { Workspace } from './workspace.svelte'

vi.mock('../service/entries', () => ({
  loadEntries: vi.fn(async () => ({ entries: [], conflicts: [], skipped: 0 })),
  createOn: vi.fn(),
  openEntry: vi.fn(),
  changeDate: vi.fn(),
}))

vi.mock('./history.svelte', () => ({
  history: { refresh: vi.fn(async () => {}), close: vi.fn() },
}))

vi.mock('./toasts.svelte', () => ({
  toasts: { ok: vi.fn(), warn: vi.fn(), error: vi.fn(), push: vi.fn() },
}))

function meta(date: string, id = `${date}-01`): EntryMeta {
  return {
    id,
    date,
    title: '',
    updated: `${date}T08:00:00+08:00`,
    attachment_count: 0,
    path: `/root/entries/${date.slice(0, 4)}/${id}.md`,
    mtime: 1,
    size: 1,
  }
}

function entry(date: string, id = `${date}-01`): Entry {
  return {
    id,
    date,
    title: '',
    created: `${date}T08:00:00+08:00`,
    updated: `${date}T08:00:00+08:00`,
    attachments: [],
    body: '',
  }
}

/** 假工作区：只有 entry-ops 会碰到的那些字段 */
function makeWs(init: {
  entries?: EntryMeta[]
  activeId?: string | null
  date?: string
  title?: string
  body?: string
}) {
  const endSession = vi.fn(async () => {})
  const watchFrom = vi.fn(async () => {})
  const flush = vi.fn(async () => {})
  const ws = {
    entries: init.entries ?? [],
    activeId: init.activeId ?? null,
    active: init.date ? entry(init.date, init.activeId ?? undefined) : null,
    assetsDir: '',
    title: init.title ?? '',
    body: init.body ?? '',
    dirty: false,
    saving: false,
    loading: false,
    lastSaved: '',
    missingDate: null as string | null,
    endSession,
    watchFrom,
    flush,
  } as unknown as Workspace
  return { ws, endSession, watchFrom, flush }
}

const createSpy = vi.mocked(entriesApi.createOn)
const openSpy = vi.mocked(entriesApi.openEntry)
const changeSpy = vi.mocked(entriesApi.changeDate)

beforeEach(() => {
  vi.clearAllMocks()
  createSpy.mockImplementation(async (date: string) => entry(date))
  openSpy.mockImplementation(async (id: string) => ({
    entry: entry(id.slice(0, 10), id),
    assets_dir: `/root/entries/${id}.assets`,
    assets_exist: false,
  }))
  changeSpy.mockImplementation(async (_id: string, date: string) => entry(date))
})

describe('新写日记', () => {
  it('今天还没有日记 → 建今天这篇', async () => {
    const { ws } = makeWs({ entries: [meta('2025-01-01')] })
    await ops.newEntry(ws)
    expect(createSpy).toHaveBeenCalledWith(todayISO())
    expect(ws.activeId).toBe(`${todayISO()}-01`)
    expect(ws.assetsDir).toContain('.assets')
  })

  it('今天已经有日记 → 仍建当天第二篇，而不是开一张日期未知的草稿', async () => {
    const { ws } = makeWs({ entries: [meta(todayISO())] })
    await ops.newEntry(ws)
    expect(createSpy).toHaveBeenCalledWith(todayISO())
    // 后端按当天已有篇数顺延序号；这里只关心「日期还是今天」
    expect(createSpy.mock.calls[0][0]).toBe(todayISO())
  })

  it('切到新日记之前先结束上一段会话（该落盘的落下、该拍版本的拍完）', async () => {
    const { ws, endSession } = makeWs({ activeId: '2025-01-01-01', date: '2025-01-01' })
    await ops.newEntry(ws)
    expect(endSession).toHaveBeenCalled()
  })
})

describe('改日期', () => {
  it('已有日记改日期 → 交给后端搬家，并换成新的 id', async () => {
    const { ws, watchFrom } = makeWs({ activeId: '2025-01-01-01', date: '2025-01-01' })
    await ops.setDate(ws, '2024-02-02')
    expect(changeSpy).toHaveBeenCalledWith('2025-01-01-01', '2024-02-02')
    expect(ws.activeId).toBe('2024-02-02-01')
    expect(watchFrom).toHaveBeenCalledWith('2024-02-02-01')
  })

  it('改成同一天什么也不做', async () => {
    const { ws } = makeWs({ activeId: '2025-01-01-01', date: '2025-01-01' })
    await ops.setDate(ws, '2025-01-01')
    expect(changeSpy).not.toHaveBeenCalled()
  })

  it('日期格式不对直接忽略，不打扰后端', async () => {
    const { ws } = makeWs({ activeId: '2025-01-01-01', date: '2025-01-01' })
    await ops.setDate(ws, '')
    expect(changeSpy).not.toHaveBeenCalled()
  })

  it('搬家前先把没保存的字落盘，否则搬过去的是旧内容', async () => {
    const { ws, flush } = makeWs({ activeId: '2025-01-01-01', date: '2025-01-01' })
    ws.dirty = true
    await ops.setDate(ws, '2024-02-02')
    expect(flush).toHaveBeenCalled()
    expect(flush.mock.invocationCallOrder[0]).toBeLessThan(changeSpy.mock.invocationCallOrder[0])
  })
})

describe('点没有日记的日历格子', () => {
  it('只记住那一天，绝不顺手新建', async () => {
    const { ws } = makeWs({ activeId: '2025-01-01-01', date: '2025-01-01' })
    await ops.showMissing(ws, '2024-03-05')
    expect(createSpy).not.toHaveBeenCalled()
    expect(ws.missingDate).toBe('2024-03-05')
    expect(ws.activeId).toBeNull()
    expect(history.close).toHaveBeenCalled()
  })
})
