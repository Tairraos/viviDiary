// 工作区状态：条目列表 + 当前日记 + 自动保存 + 版本触发。
//
// 这里是唯一决定「什么时候写盘、什么时候拍快照」的地方；组件只调用方法，不自己计时。

import { AUTOSAVE_MS, SESSION_IDLE_MS, SNAPSHOT_INTERVAL_MS } from '../config/constants'
import * as entriesApi from '../service/entries'
import * as versionsApi from '../service/versions'
import { toAppError, type Attachment, type Entry, type EntryMeta } from '../types/models'
import * as attach from './attachments'
import * as ops from './entry-ops'
import { createExternalWatcher } from './external-watch'
import { history } from './history.svelte'
import { toasts } from './toasts.svelte'

export type EditorMode = 'wysiwyg' | 'source'

/** 导出类型供 entry-ops 之类的协作模块使用（实例仍然只有下面那一个） */
export class Workspace {
  entries = $state<EntryMeta[]>([])
  conflicts = $state<string[]>([])
  skipped = $state(0)
  loading = $state(false)

  activeId = $state<string | null>(null)
  active = $state<Entry | null>(null)
  assetsDir = $state('')
  title = $state('')
  body = $state('')
  /** 未设日期的草稿：只有内存，没有 id 就没有文件，所以一个字都不会落盘 */
  draft = $state(false)
  /** 草稿序号：连开两张草稿时用它换编辑器的 key，否则新编辑器里还留着上一张的字 */
  draftSeq = $state(0)
  /** 点了没有日记的日历格子时记住那一天，空白页据此提示「这天没有日记」 */
  missingDate = $state<string | null>(null)

  mode = $state<EditorMode>('wysiwyg')
  dirty = $state(false)
  saving = $state(false)
  lastSaved = $state('')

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
    return this.active !== null || this.draft
  }

  async refresh() {
    await ops.refresh(this)
  }

  async open(id: string) {
    if (this.activeId === id) return
    await this.endSession()
    ops.dropDraft(this)
    try {
      const loaded = await entriesApi.openEntry(id)
      this.activeId = id
      this.active = loaded.entry
      this.assetsDir = loaded.assets_dir
      this.title = loaded.entry.title
      this.body = loaded.entry.body
      this.dirty = false
      this.draft = false
      this.missingDate = null
      this.lastSaved = loaded.entry.updated
      await this.#watch.reset(id)
      await history.refresh(id)
    } catch (e) {
      toasts.error(toAppError(e).message)
    }
  }

  /** 新写日记：今天没写过就直接写今天；今天已有日记就开一张日期未知的草稿 */
  async newEntry() {
    await ops.newEntry(this)
  }

  async createOn(date: string) {
    await ops.createOn(this, date)
  }

  /** 改这篇日记的日期（草稿则顺带把日期定下来、落盘） */
  async setDate(date: string) {
    await ops.setDate(this, date)
  }

  /** 点了没有日记的格子：只记住那一天，不新建 */
  async showMissing(date: string) {
    await ops.showMissing(this, date)
  }

  /** 换 id 之后重新校准外部改动检测的基准点 */
  async watchFrom(id: string) {
    await this.#watch.reset(id)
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
    // 草稿没有 id 就没有文件：不排自动保存，只把「未保存」亮出来
    if (!this.activeId) return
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

  async flush() {
    if (!this.activeId || !this.dirty || this.saving) return
    this.saving = true
    try {
      const out = await entriesApi.saveEntry({
        id: this.activeId,
        title: this.title,
        body: this.body,
      })
      this.active = out.entry
      this.lastSaved = out.entry.updated
      this.dirty = false
      this.entries = this.entries.map((m) =>
        m.id === out.entry.id ? { ...m, title: out.entry.title, updated: out.entry.updated } : m,
      )
      // 自己刚写过盘，把检测基准点挪到新的 mtime，否则 25 秒后会被当成「外部改动」
      await this.#watch.reset(out.entry.id)
    } catch (e) {
      toasts.error(toAppError(e).message)
      this.dirty = false
    } finally {
      this.saving = false
    }
  }

  /** Cmd+S：草稿没有日期，存不了，得给个说法，不能装作存过了 */
  saveNow() {
    if (this.draft) return void toasts.warn('日期未知，先在格式栏右侧定下日期才能保存')
    void this.flush()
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
      this.draft = false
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
