// 工作区状态：条目列表 + 当前日记 + 自动保存 + 版本触发。
//
// 这里是唯一决定「什么时候写盘、什么时候拍快照」的地方；组件只调用方法，不自己计时。

import { AUTOSAVE_MS, SESSION_IDLE_MS, SNAPSHOT_INTERVAL_MS } from '../config/constants'
import * as entriesApi from '../service/entries'
import * as versionsApi from '../service/versions'
import { toAppError, type Attachment, type Entry, type EntryMeta } from '../types/models'
import * as attach from './attachments'
import { createExternalWatcher } from './external-watch'
import { history } from './history.svelte'
import { toasts } from './toasts.svelte'

export type EditorMode = 'wysiwyg' | 'source'

class Workspace {
  entries = $state<EntryMeta[]>([])
  conflicts = $state<string[]>([])
  skipped = $state(0)
  loading = $state(false)

  activeId = $state<string | null>(null)
  active = $state<Entry | null>(null)
  assetsDir = $state('')
  title = $state('')
  body = $state('')

  mode = $state<EditorMode>('wysiwyg')
  dirty = $state(false)
  saving = $state(false)
  lastSaved = $state('')
  shrink = $state<{ removed: number; total: number } | null>(null)

  #saveTimer: number | null = null
  #idleTimer: number | null = null
  #snapshotTimer: number | null = null
  #watch = createExternalWatcher({
    get activeId() {
      return workspace.activeId
    },
    get dirty() {
      return workspace.dirty
    },
    applyReload(loaded) {
      workspace.active = loaded.entry
      workspace.title = loaded.entry.title
      workspace.body = loaded.entry.body
      workspace.lastSaved = loaded.entry.updated
    },
  })

  get editing(): boolean {
    return this.active !== null
  }

  async refresh() {
    this.loading = true
    try {
      const res = await entriesApi.loadEntries()
      this.entries = res.entries
      this.conflicts = res.conflicts
      this.skipped = res.skipped
      if (res.conflicts.length > 0) {
        toasts.warn(`发现 ${res.conflicts.length} 个 iCloud 冲突副本，已标记未导入`)
      }
    } catch (e) {
      toasts.error(toAppError(e).message)
    } finally {
      this.loading = false
    }
  }

  async open(id: string) {
    if (this.activeId === id) return
    await this.endSession()
    try {
      const loaded = await entriesApi.openEntry(id)
      this.activeId = id
      this.active = loaded.entry
      this.assetsDir = loaded.assets_dir
      this.title = loaded.entry.title
      this.body = loaded.entry.body
      this.dirty = false
      this.lastSaved = loaded.entry.updated
      await this.#watch.reset(id)
      await history.refresh(id)
    } catch (e) {
      toasts.error(toAppError(e).message)
    }
  }

  async createOn(date: string) {
    await this.endSession()
    try {
      const created = await entriesApi.createOn(date)
      await this.refresh()
      this.activeId = created.id
      this.active = created
      this.title = ''
      this.body = ''
      this.dirty = false
      this.lastSaved = created.updated
      await history.refresh(created.id)
    } catch (e) {
      toasts.error(toAppError(e).message)
    }
  }

  setTitle(next: string) {
    if (next === this.title) return
    this.title = next
    this.#touch()
  }

  setBody(next: string) {
    if (next === this.body) return
    this.body = next
    this.#touch()
  }

  #touch() {
    this.dirty = true
    this.#armAutosave()
    this.#armIdle()
    this.#armSnapshot()
  }

  #armAutosave() {
    if (this.#saveTimer !== null) window.clearTimeout(this.#saveTimer)
    this.#saveTimer = window.setTimeout(() => {
      this.#saveTimer = null
      void this.flush()
    }, AUTOSAVE_MS)
  }

  #armIdle() {
    if (this.#idleTimer !== null) window.clearTimeout(this.#idleTimer)
    this.#idleTimer = window.setTimeout(() => {
      this.#idleTimer = null
      void this.endSession()
    }, SESSION_IDLE_MS)
  }

  /**
   * 编辑期间每 2 分钟自动备份一份。
   * 必须是「重复触发」的定时器而不是每次输入重置的超时——否则连续打字时永远不会备份。
   */
  #armSnapshot() {
    if (this.#snapshotTimer !== null) return
    this.#snapshotTimer = window.setInterval(() => void this.#tickSnapshot(), SNAPSHOT_INTERVAL_MS)
  }

  async #tickSnapshot() {
    if (!this.activeId || !this.editing) return
    if (this.dirty) await this.flush()
    await this.snapshotNow()
  }

  #stopSnapshot() {
    if (this.#snapshotTimer === null) return
    window.clearInterval(this.#snapshotTimer)
    this.#snapshotTimer = null
  }

  async flush(allowShrink = false) {
    if (!this.activeId || !this.dirty || this.saving) return
    this.saving = true
    try {
      const out = await entriesApi.saveEntry({
        id: this.activeId,
        title: this.title,
        body: this.body,
        allowShrink,
      })
      this.active = out.entry
      this.lastSaved = out.entry.updated
      this.dirty = false
      this.shrink = null
      this.entries = this.entries.map((m) =>
        m.id === out.entry.id ? { ...m, title: out.entry.title, updated: out.entry.updated } : m,
      )
    } catch (e) {
      const err = toAppError(e)
      if (err.kind === 'shrink_blocked') {
        this.shrink = { removed: err.removed ?? 0, total: err.total ?? 0 }
      } else {
        toasts.error(err.message)
        this.dirty = false
      }
    } finally {
      this.saving = false
    }
  }

  confirmShrink() {
    this.shrink = null
    void this.flush(true)
  }

  async cancelShrink() {
    this.shrink = null
    const id = this.activeId
    if (!id) return
    this.activeId = null
    this.dirty = false
    await this.open(id)
  }

  /** 会话结束：先落盘，再拍版本。切走 / 空闲 / 关窗都走这里 */
  async endSession() {
    if (this.#saveTimer !== null) {
      window.clearTimeout(this.#saveTimer)
      this.#saveTimer = null
    }
    this.#stopSnapshot()
    if (!this.activeId) return
    if (this.dirty) await this.flush()
    await this.snapshotNow()
  }

  async snapshotNow() {
    if (!this.activeId || this.dirty) return
    try {
      const made = await versionsApi.snapshot(this.activeId)
      if (made) await history.refresh(this.activeId)
    } catch (e) {
      toasts.error(toAppError(e).message)
    }
  }

  /** 从历史恢复后统一落状态：只在这一处改，避免面板和工作区各写一半 */
  async applyRestored(entry: Entry) {
    this.active = entry
    this.title = entry.title
    this.body = entry.body
    this.dirty = false
    this.lastSaved = entry.updated
    await this.refresh()
    await history.refresh(entry.id)
    toasts.ok('已恢复到所选历史状态')
  }

  async deleteCurrent() {
    if (!this.activeId) return
    try {
      await entriesApi.removeEntry(this.activeId)
      this.activeId = null
      this.active = null
      this.title = ''
      this.body = ''
      history.close()
      await this.refresh()
      toasts.ok('已移入回收站，30 天内可恢复')
    } catch (e) {
      toasts.error(toAppError(e).message)
    }
  }

  updateAttachments(next: Attachment[]) {
    if (!this.active) return
    this.active = { ...this.active, attachments: next }
  }

  attachPaths(paths: string[]) {
    return attach.attachPaths(this, paths)
  }

  attachPick() {
    return attach.attachPick(this)
  }

  attachBlobs(blobs: Blob[]) {
    return attach.attachBlobs(this, blobs)
  }

  removeAttachment(file: string) {
    return attach.removeAttachment(this, file)
  }

  reorderAttachments(order: string[]) {
    return attach.reorder(this, order)
  }

  startWatching() {
    this.#watch.start()
  }

  stopWatching() {
    this.#watch.stop()
  }

  /** 关窗 / 失焦时的最后一道保险 */
  flushNow() {
    if (!this.dirty || !this.activeId) return
    void this.flush()
  }
}

export const workspace = new Workspace()
