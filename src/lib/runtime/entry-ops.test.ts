// 「哪一天」的规则单测：这一版的行为全都绕着一件事——没有日期就不该有文件。
// 用假工作区 + 假 IPC，把四条规则钉死，免得以后顺手加一句 save 又把草稿落盘了。

import { beforeEach, describe, expect, it, vi } from 'vitest'
import * as entriesApi from '../service/entries'
import type { Entry, EntryMeta } from '../types/models'
import { todayISO } from '../types/date'
import * as ops from './entry-ops'
import { history } from './history.svelte'
import { toasts } from './toasts.svelte'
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
  draft?: boolean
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
    draft: init.draft ?? false,
    draftSeq: 0,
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
  it('今天还没有日记 → 直接建今天这篇', async () => {
    const { ws } = makeWs({ entries: [meta('2025-01-01')] })
    await ops.newEntry(ws)
    expect(createSpy).toHaveBeenCalledWith(todayISO())
    expect(ws.draft).toBe(false)
    expect(ws.activeId).toBe(`${todayISO()}-01`)
    expect(ws.assetsDir).toContain('.assets')
  })

  it('今天已经有日记 → 开一张日期未知的草稿，一个文件都不建', async () => {
    const { ws } = makeWs({ entries: [meta(todayISO())] })
    await ops.newEntry(ws)
    expect(createSpy).not.toHaveBeenCalled()
    expect(ws.draft).toBe(true)
    expect(ws.activeId).toBeNull()
    expect(ws.body).toBe('')
  })

  it('草稿没有 id，自动保存永远落不到它身上', async () => {
    const { ws, flush } = makeWs({ entries: [meta(todayISO())] })
    await ops.newEntry(ws)
    ws.title = '写了点东西'
    ws.body = '正文'
    expect(ws.activeId).toBeNull()
    expect(flush).not.toHaveBeenCalled()
  })

  it('再点一次新写日记：上一张草稿的字会被丢掉，但要出提示', async () => {
    const { ws } = makeWs({ entries: [meta(todayISO())] })
    await ops.newEntry(ws)
    ws.body = '要丢了'
    await ops.newEntry(ws)
    expect(toasts.warn).toHaveBeenCalled()
    expect(ws.body).toBe('')
    expect(ws.draft).toBe(true)
  })
})

describe('改日期', () => {
  it('草稿定下日期 → 建那一天的日记，再把内存里的字写进去', async () => {
    const { ws, flush } = makeWs({
      entries: [meta(todayISO())],
      title: '补记',
      body: '三月四号的事',
    })
    ws.draft = true
    await ops.setDate(ws, '2025-03-04')
    expect(createSpy).toHaveBeenCalledWith('2025-03-04')
    expect(ws.activeId).toBe('2025-03-04-01')
    expect(ws.draft).toBe(false)
    expect(ws.title).toBe('补记')
    expect(ws.body).toBe('三月四号的事')
    expect(flush).toHaveBeenCalled()
  })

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
