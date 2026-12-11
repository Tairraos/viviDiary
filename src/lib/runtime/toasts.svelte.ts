// 轻量提示队列。日记应用不需要模态框打扰，非阻塞提示足够。

export type ToastKind = 'info' | 'ok' | 'warn' | 'error'

export interface Toast {
  id: number
  kind: ToastKind
  text: string
}

class ToastStore {
  items = $state<Toast[]>([])
  #seq = 0

  push(text: string, kind: ToastKind = 'info', ms = 3200) {
    const id = ++this.#seq
    this.items = [...this.items, { id, kind, text }]
    if (ms > 0) setTimeout(() => this.dismiss(id), ms)
    return id
  }

  ok(text: string) {
    return this.push(text, 'ok')
  }

  warn(text: string) {
    return this.push(text, 'warn', 5000)
  }

  error(text: string) {
    return this.push(text, 'error', 6000)
  }

  dismiss(id: number) {
    this.items = this.items.filter((t) => t.id !== id)
  }
}

export const toasts = new ToastStore()
