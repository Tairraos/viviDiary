// 搜索状态：输入防抖后走本地 FTS5，结果仍以日期树呈现（需求 §4）。不联网。

import { SEARCH_DEBOUNCE_MS } from '../config/constants'
import * as entriesApi from '../service/entries'
import { toAppError, type SearchHit } from '../types/models'
import { toasts } from './toasts.svelte'

class SearchStore {
  query = $state('')
  results = $state<SearchHit[]>([])
  busy = $state(false)
  /** 是否已经真正执行过一次查询（用于区分「空输入」与「查无结果」） */
  ran = $state(false)

  #timer: number | null = null

  setQuery(next: string) {
    this.query = next
    if (this.#timer !== null) window.clearTimeout(this.#timer)
    if (!next.trim()) {
      this.results = []
      this.ran = false
      this.busy = false
      return
    }
    this.#timer = window.setTimeout(() => {
      this.#timer = null
      void this.run()
    }, SEARCH_DEBOUNCE_MS)
  }

  async run() {
    const q = this.query.trim()
    if (!q) return
    this.busy = true
    try {
      this.results = await entriesApi.search(q)
      this.ran = true
    } catch (e) {
      toasts.error(toAppError(e).message)
      this.results = []
    } finally {
      this.busy = false
    }
  }

  clear() {
    if (this.#timer !== null) window.clearTimeout(this.#timer)
    this.#timer = null
    this.query = ''
    this.results = []
    this.ran = false
    this.busy = false
  }
}

export const search = new SearchStore()
