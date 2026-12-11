// 格式动作的注册中心：工具栏只喊「加粗」，具体怎么加由当前编辑器自己决定。
//
// 为什么不把 Milkdown 的 view 直接传给工具栏：两种编辑器（所见即所得 / 源码）实现完全不同，
// 工具栏不该知道现在用的是哪个；它只要求「有人接住这些动作」。

export type FormatAction =
  | 'h1'
  | 'h2'
  | 'h3'
  | 'h4'
  | 'h5'
  | 'bold'
  | 'italic'
  | 'underline'
  | 'strike'
  | 'code'
  | 'quote'
  | 'ul'
  | 'ol'
  | 'table'
  | 'row-add'
  | 'col-add'
  | 'cell-del'
  | 'hr'

export interface Formatter {
  /** 对当前选区施加格式；没有选区时通常作用于光标所在的空块 */
  apply: (action: FormatAction) => void
  /** 返回当前生效的格式，用于按钮高亮 */
  probe: () => FormatAction[]
}

let current: Formatter | null = null

/** 编辑器挂载时注册，卸载时用返回函数注销 */
export function registerFormatter(next: Formatter): () => void {
  current = next
  return () => {
    if (current === next) current = null
  }
}

export function applyFormat(action: FormatAction): void {
  current?.apply(action)
}

export function probeFormat(): FormatAction[] {
  return current?.probe() ?? []
}
