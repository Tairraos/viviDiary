// 「这篇日记属于哪一天」的全部规则。
//
// 日期是 id 的一部分（`2026-12-12-01`），所以改日期必然换 id，五处要一起搬。
// 0.1.14 起新写日记**永远是当天**（今天已有就是当天的第二篇），不再有「日期未知的草稿」：
// 少一层「没有 id 的临时态」，保存路径只剩一条。规则仍然只在这里实现，
// 免得各处各写一遍「先搬文件还是先改索引」。
//
// 这里只用工作区的公开状态：私有计时器仍旧留在 Workspace 里。

import * as entriesApi from '../service/entries'
import { todayISO } from '../types/date'
import { toAppError, type LoadedEntry } from '../types/models'
import { history } from './history.svelte'
import { toasts } from './toasts.svelte'
import type { Workspace } from './workspace.svelte'

type WS = Workspace

function fail(e: unknown) {
  toasts.error(toAppError(e).message)
}

/** 列表 + 冲突副本 + 占位桩：凡是动过磁盘的入口，结束后都刷一次 */
export async function refresh(ws: WS) {
  ws.loading = true
  try {
    const res = await entriesApi.loadEntries()
    ws.entries = res.entries
    ws.conflicts = res.conflicts
    ws.skipped = res.skipped
    if (res.conflicts.length > 0) {
      toasts.warn(`发现 ${res.conflicts.length} 个 iCloud 冲突副本，已标记未导入`)
    }
  } catch (e) {
    fail(e)
  } finally {
    ws.loading = false
  }
}

/** 置空：换日记、打开空白日都走这里，别让某处只清一半 */
function clear(ws: WS) {
  ws.activeId = null
  ws.active = null
  ws.assetsDir = ''
  ws.title = ''
  ws.body = ''
  ws.dirty = false
  ws.lastSaved = ''
}

/**
 * 接一篇已经读进内存的日记。
 *
 * 必须**同步**把 id 和正文一起写进去：编辑器的重建键是 `activeId`，如果先设 id、
 * 隔一个 await 再填正文，编辑器会拿着空正文重建一次，之后正文再变它不会重来。
 */
function adopt(ws: WS, loaded: LoadedEntry) {
  ws.activeId = loaded.entry.id
  ws.active = loaded.entry
  ws.assetsDir = loaded.assets_dir
  ws.title = loaded.entry.title
  ws.body = loaded.entry.body
  ws.lastSaved = loaded.entry.updated
  ws.dirty = false
  ws.missingDate = null
}

/** 建一篇空白日记并连目录信息一起读回来，不碰工作区状态 */
async function makeEntry(date: string): Promise<LoadedEntry> {
  const created = await entriesApi.createOn(date)
  // 再读一次是为了拿到 assets_dir：附件栏要按它拼路径
  return entriesApi.openEntry(created.id)
}

/** 接上新日记之后的收尾：列表、外部改动基准点、历史 */
async function afterAdopt(ws: WS) {
  await refresh(ws)
  if (!ws.activeId) return
  await ws.watchFrom(ws.activeId)
  await history.refresh(ws.activeId)
}

/** 新写日记：永远是当天。今天已经写过就是当天的第二篇（`-02`），序号由后端顺延 */
export async function newEntry(ws: WS) {
  await createOn(ws, todayISO())
}

/** 在某一天新建一篇空白日记并切过去 */
export async function createOn(ws: WS, date: string) {
  await ws.endSession()
  try {
    adopt(ws, await makeEntry(date))
  } catch (e) {
    fail(e)
    return
  }
  await afterAdopt(ws)
}

/** 改日期：交给后端整体搬家（文件、附件、历史、索引、版本一起走） */
export async function setDate(ws: WS, date: string) {
  if (!/^\d{4}-\d{2}-\d{2}$/.test(date)) return
  if (!ws.activeId || ws.active?.date === date) return
  const id = ws.activeId
  // 先落盘：搬过去的是磁盘上的内容，内存里的改动不写进去就白改了
  if (ws.dirty) await ws.flush()
  try {
    const moved = await entriesApi.changeDate(id, date)
    adopt(ws, await entriesApi.openEntry(moved.id))
  } catch (e) {
    fail(e)
    return
  }
  await afterAdopt(ws)
  toasts.ok(`已改到 ${date}`)
}

/** 点了没有日记的格子：不新建，只把空白页换成「这天没有日记」 */
export async function showMissing(ws: WS, date: string) {
  if (!ws.editing && ws.missingDate === date) return
  await ws.endSession()
  clear(ws)
  ws.missingDate = date
  history.close()
}
