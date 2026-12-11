// 历史状态：本地快照（SQLite，跟着机器走）+ 云端周版本（_history，跟着 iCloud 走）。
//
// 两份历史来源不同、可恢复的东西也不同，所以放在一起展示但不合并：
// - 本地快照：分钟级，适合「刚才手抖删错了」
// - 云端周版本：周级，适合「上上周那版写得更好」
//
// 恢复动作本身不改这里的状态，只把 Entry 返回给工作区，由工作区统一落状态（避免两处各写一半）。

import * as versionsApi from '../service/versions'
import { toAppError, type CloudVersion, type Entry, type VersionMeta } from '../types/models'
import { toasts } from './toasts.svelte'

class History {
  local = $state<VersionMeta[]>([])
  cloud = $state<CloudVersion[]>([])
  open = $state(false)
  working = $state(false)
  /** 云端版本预览：周标签 → 正文 */
  preview = $state<{ week: string; text: string } | null>(null)

  get count(): number {
    return this.local.length + this.cloud.length
  }

  /** 有历史才在右上角露出历史图标 */
  get hasAny(): boolean {
    return this.count > 0
  }

  /** 换日记 / 保存后刷新计数，不弹面板 */
  async refresh(id: string): Promise<void> {
    if (!id) {
      this.local = []
      this.cloud = []
      return
    }
    try {
      const [local, cloud] = await Promise.all([
        versionsApi.list(id),
        versionsApi.listCloud(id).catch(() => [] as CloudVersion[]),
      ])
      this.local = local
      this.cloud = cloud
    } catch {
      this.local = []
      this.cloud = []
    }
  }

  async openPanel(id: string): Promise<void> {
    this.preview = null
    await this.refresh(id)
    this.open = true
  }

  close(): void {
    this.open = false
    this.preview = null
  }

  async previewCloud(id: string, week: string): Promise<void> {
    if (this.preview?.week === week) {
      this.preview = null
      return
    }
    try {
      this.preview = { week, text: await versionsApi.readCloud(id, week) }
    } catch (e) {
      toasts.error(toAppError(e).message)
    }
  }

  async restoreLocal(versionId: number): Promise<Entry | null> {
    return this.#restore(() => versionsApi.restore(versionId))
  }

  async restoreCloud(id: string, week: string): Promise<Entry | null> {
    return this.#restore(() => versionsApi.restoreCloud(id, week))
  }

  async #restore(run: () => Promise<Entry>): Promise<Entry | null> {
    if (this.working) return null
    this.working = true
    try {
      const entry = await run()
      this.open = false
      this.preview = null
      return entry
    } catch (e) {
      toasts.error(toAppError(e).message)
      return null
    } finally {
      this.working = false
    }
  }

  async pin(id: string, versionId: number, pinned: boolean): Promise<void> {
    try {
      await versionsApi.pin(versionId, !pinned)
      await this.refresh(id)
    } catch (e) {
      toasts.error(toAppError(e).message)
    }
  }
}

export const history = new History()
