// 工作区状态：条目列表 + 当前日记 + 自动保存 + 版本触发。
//
// 这里是唯一决定「什么时候写盘、什么时候拍快照」的地方；组件只调用方法，不自己计时。

import { AUTOSAVE_MS, SESSION_IDLE_MS } from '../config/constants'
import * as entriesApi from '../service/entries'
import * as versionsApi from '../service/versions'
import { toAppError, type Attachment, type Entry, type EntryMeta } from '../types/models'
import * as attach from './attachments'
import { createExternalWatcher } from './external-watch'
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
  versionCount = $state(0)
  shrink = $state<{ removed: number; total: number } | null>(null)
  versionsOpen = $state(false)
  versions = $state<Awaited<ReturnType<typeof versionsApi.list>>>([])

  #saveTimer: number | null = null
  #idleTimer: number | null = null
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
      await this.#refreshStats(id)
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
      this.versionCount = 0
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
    if (!this.activeId) return
    if (this.dirty) await this.flush()
    await this.snapshotNow()
  }

  async snapshotNow() {
    if (!this.activeId || this.dirty) return
    try {
      const made = await versionsApi.snapshot(this.activeId)
      if (made) this.versionCount += 1
    } catch (e) {
      toasts.error(toAppError(e).message)
    }
  }

  async #refreshStats(id: string) {
    try {
      const s = await versionsApi.stats(id)
      this.versionCount = s.versions
    } catch {
      this.versionCount = 0
    }
  }

  async loadVersions() {
    if (!this.activeId) return
    try {
      this.versions = await versionsApi.list(this.activeId)
      this.versionsOpen = true
    } catch (e) {
      toasts.error(toAppError(e).message)
    }
  }

  async restore(versionId: number) {
    try {
      const restored = await versionsApi.restore(versionId)
      this.active = restored
      this.title = restored.title
      this.body = restored.body
      this.dirty = false
      this.versionsOpen = false
      await this.refresh()
      await this.#refreshStats(restored.id)
      toasts.ok('已恢复到所选版本')
    } catch (e) {
      toasts.error(toAppError(e).message)
    }
  }

  async deleteCurrent() {
    if (!this.activeId) return
    try {
      await entriesApi.removeEntry(this.activeId)
      this.activeId = null
      this.active = null
      this.title = ''
      this.body = ''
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
