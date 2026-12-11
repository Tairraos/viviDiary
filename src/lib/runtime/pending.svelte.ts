// 未下载文件：iCloud 会静默把长期没打开的文件抽成占位桩，本地只剩 `.xxx.md.icloud`。
// 这里只做三件事——扫出来、问用户、催 iCloud 下载；菜单项亮/灰也归这里管。
//
// 下载是异步的（brctl 只是发请求），所以下载后要「隔几秒再扫」，不能假装一次就完成。

import * as pendingApi from '../service/pending'
import type { PendingScan } from '../types/models'
import { toAppError } from '../types/models'
import { settings } from './settings.svelte'
import { toasts } from './toasts.svelte'

/** 下载后的复查间隔与最大轮数：iCloud 批量下载几十秒到几分钟都正常 */
const POLL_MS = 4000
const POLL_ROUNDS = 20

class PendingStore {
  count = $state(0)
  files = $state<string[]>([])
  busy = $state(false)
  promptOpen = $state(false)
  /** 弹窗里的【以后不提醒】勾选状态 */
  neverRemind = $state(false)

  #poll: number | null = null

  get hasAny(): boolean {
    return this.count > 0
  }

  /** 启动时：扫一遍，有未下载的日记就弹窗问（除非勾过不再提醒） */
  async boot(): Promise<void> {
    if (!settings.hasRoot) return
    await this.refresh()
    if (this.count > 0 && !settings.value.never_remind_download) this.promptOpen = true
  }

  async refresh(): Promise<void> {
    if (!settings.hasRoot) return
    try {
      this.#apply(await pendingApi.scan())
    } catch (e) {
      toasts.error(toAppError(e).message)
    }
  }

  #apply(scan: PendingScan): void {
    this.count = scan.pending
    this.files = scan.files
    void pendingApi.syncMenu(scan.pending > 0)
  }

  /** 全量下载：正文、云端历史、索引归档三类占位桩一起催 */
  async download(): Promise<void> {
    if (this.busy) return
    this.busy = true
    try {
      const report = await pendingApi.downloadAll()
      await this.#rememberChoice()
      this.promptOpen = false
      if (report.requested === 0 && report.failed === 0) {
        toasts.ok('没有需要下载的文件')
      } else {
        const tail = report.failed > 0 ? `，${report.failed} 个没能发起` : ''
        toasts.ok(`已发起 ${report.requested} 个下载${tail}，正在等 iCloud…`)
        this.#watchDownloads()
      }
    } catch (e) {
      toasts.error(toAppError(e).message)
    } finally {
      this.busy = false
    }
  }

  /** 用户点了「稍后再说」：只记住勾选状态，不下载 */
  async dismiss(): Promise<void> {
    await this.#rememberChoice()
    this.promptOpen = false
  }

  async #rememberChoice(): Promise<void> {
    if (!this.neverRemind || settings.value.never_remind_download) return
    await settings.patch({ never_remind_download: true })
  }

  /** 先密后疏地复查，直到扫不出来或轮数用完 */
  #watchDownloads(): void {
    this.#stopPoll()
    let rounds = 0
    this.#poll = window.setInterval(() => {
      rounds += 1
      void this.refresh().then(() => {
        if (this.count === 0) {
          this.#stopPoll()
          toasts.ok('全部日记已下载到本地')
        } else if (rounds >= POLL_ROUNDS) {
          this.#stopPoll()
          toasts.warn(`还有 ${this.count} 个文件没落地，稍后可在菜单里再试`)
        }
      })
    }, POLL_MS)
  }

  #stopPoll(): void {
    if (this.#poll !== null) {
      window.clearInterval(this.#poll)
      this.#poll = null
    }
  }

  stop(): void {
    this.#stopPoll()
  }

  /** 设置面板里手动触发时的提示文案 */
  get summary(): string {
    return this.count === 0 ? '云端文件都已在本地' : `${this.count} 个文件尚未下载`
  }
}

export const pending = new PendingStore()
