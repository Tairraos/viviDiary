// 外部改动心跳：iCloud 可能在别处把这篇日记换成新版本。
// 规则（需求 §9）：本地无未保存改动 → 自动重载；两边都改了 → 只提示，绝不自动合并。

import * as entriesApi from '../service/entries.ts'
import * as versionsApi from '../service/versions.ts'
import { toAppError, type LoadedEntry } from '../types/models.ts'
import { toasts } from './toasts.svelte.ts'

export interface ExternalHost {
  activeId: string | null
  dirty: boolean
  applyReload(loaded: LoadedEntry): void
}

export interface ExternalWatcher {
  reset(id: string): Promise<void>
  start(intervalMs?: number): void
  stop(): void
}

export const WATCH_INTERVAL_MS = 25_000

export function createExternalWatcher(host: ExternalHost): ExternalWatcher {
  let timer: number | null = null
  let knownMtime = 0
  let notified = false

  async function tick() {
    const id = host.activeId
    if (!id) return
    const mtime = await versionsApi.mtime(id).catch(() => null)
    if (mtime === null || mtime === knownMtime) {
      notified = false
      return
    }
    if (host.dirty) {
      if (!notified) {
        notified = true
        toasts.warn('这篇日记在别处被改过，本地也有未保存改动——请手动确认后再保存')
      }
      return
    }
    knownMtime = mtime
    try {
      const loaded = await entriesApi.openEntry(id)
      host.applyReload(loaded)
      toasts.push('检测到外部更新，已重新载入', 'info', 2400)
    } catch (e) {
      toasts.error(toAppError(e).message)
    }
  }

  return {
    async reset(id: string) {
      knownMtime = await versionsApi.mtime(id).catch(() => 0)
      notified = false
    },
    start(intervalMs = WATCH_INTERVAL_MS) {
      if (timer !== null) return
      timer = window.setInterval(() => void tick(), intervalMs)
    },
    stop() {
      if (timer !== null) window.clearInterval(timer)
      timer = null
    },
  }
}
