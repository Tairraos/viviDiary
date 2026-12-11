// 下划线：Markdown 本身没有下划线语法，这里用 CommonMark 允许的内联 HTML —— `<u>…</u>`。
//
// 为什么是这个方案：
//   · 文件仍然是纯文本，GitHub / Obsidian / Typora 都能把它渲染成真下划线；
//   · 不用造私有语法（`++x++` 之类），日记文件换到别的编辑器也不会变成乱码；
//   · 代价是需要自己接一段 remark 逻辑，把 `<u>` 在「Markdown ⇄ 编辑器」两个方向上搬运。
//
// 搬运路径：
//   读：mdast 里 `<u>` 是被当成「不支持的 html 节点」的，preset 会先把它降级成纯文本，
//       我们再从文本里切出 `<u>…</u>`，换成自定义的 `u` 节点 —— mark 的 parseMarkdown 认识的正是它。
//   写：mark 的 toMarkdown 生成 `u` 节点，由下面注册的 toMarkdown 扩展吐回 `<u>…</u>`。
//   两边都有兜底：任何一步没接上，最坏情况是在编辑器里看到字面量 `<u>`，内容不会丢。

import { $mark, $remark } from '@milkdown/kit/utils'

/** mdast 里给下划线用的节点名 */
const U = 'u'

interface MdastNode {
  type: string
  value?: string
  children?: MdastNode[]
}

/** 打开标签 `<u>`（允许带属性）与闭合标签 */
const OPEN_U = () => /^<u(\s[^>]*)?>$/i
const CLOSE_U = () => /^<\/u>$/i
/** 纯文本里出现的 `<u>…</u>`：另一种写法（不同解析器行为不同，两条路都留着） */
const U_PATTERN = () => /<u>(.+?)<\/u>/g

/** 把一段纯文本按 `<u>…</u>` 切成 [文本, 下划线节点, 文本, …] */
function splitText(node: MdastNode): MdastNode[] {
  const value = node.value ?? ''
  const out: MdastNode[] = []
  let cursor = 0
  for (const hit of value.matchAll(U_PATTERN())) {
    const at = hit.index ?? 0
    if (at > cursor) out.push({ type: 'text', value: value.slice(cursor, at) })
    out.push({ type: U, children: [{ type: 'text', value: hit[1] }] })
    cursor = at + hit[0].length
  }
  if (!out.length) return [node]
  if (cursor < value.length) out.push({ type: 'text', value: value.slice(cursor) })
  return out
}

/**
 * 把成对的 `<u>` / `</u>`（mdast 里是两个内联 `html` 节点）夹住的内容包成一个 `u` 节点。
 *
 * 为什么要这一步：Milkdown 的 commonmark preset 认识 `html` 节点，内联 HTML 不会被降级成文本，
 * 而是渲染成一个不可编辑的 HTML 芯片——只靠文本切分永远命中不到，界面上也就看不到下划线。
 * 找不到配对（跨段落、写坏了）时原样保留，宁可显示成字面量也不猜。
 */
function pairUnderline(node: MdastNode): void {
  if (!node.children) return
  const kids = node.children
  const next: MdastNode[] = []
  let i = 0
  while (i < kids.length) {
    const child = kids[i]
    const value = (child.value ?? '').trim()
    if (child.type === 'html' && OPEN_U().test(value)) {
      let depth = 1
      let j = i + 1
      while (j < kids.length) {
        const inner = kids[j]
        const innerValue = (inner.value ?? '').trim()
        if (inner.type === 'html' && OPEN_U().test(innerValue)) depth += 1
        else if (inner.type === 'html' && CLOSE_U().test(innerValue)) {
          depth -= 1
          if (depth === 0) break
        }
        j += 1
      }
      if (j < kids.length) {
        const wrapped: MdastNode = { type: U, children: kids.slice(i + 1, j) }
        pairUnderline(wrapped)
        next.push(wrapped)
        i = j + 1
        continue
      }
    }
    if (child.type === 'text' && child.value?.includes('<u>')) {
      for (const piece of splitText(child)) {
        if (piece.type !== U) pairUnderline(piece)
        next.push(piece)
      }
      i += 1
      continue
    }
    pairUnderline(child)
    next.push(child)
    i += 1
  }
  node.children = next
}

interface ToMarkdownState {
  containerPhrasing: (node: MdastNode, info: unknown) => string
}

/**
 * `u` 节点怎么写回 Markdown。
 * 只能这么写：mdast-util-to-markdown 遇到没注册 handler 的节点类型会直接抛错，
 * 那会让「保存」整个失败 —— 所以这段不是优化，是必需项。
 */
function writeUnderline(
  node: MdastNode,
  _parent: unknown,
  state: ToMarkdownState,
  info: unknown,
): string {
  return `<u>${state.containerPhrasing(node, info)}</u>`
}

interface ProcessorData {
  toMarkdownExtensions?: unknown[]
}

/** 下划线 mark：编辑器里显示为真正的下划线，保存成 `<u>…</u>` */
export const underlineMark = $mark('underline', () => ({
  parseDOM: [
    { tag: 'u' },
    { tag: 'ins' },
    {
      style: 'text-decoration',
      getAttrs: (value: string) => (value.includes('underline') ? null : false),
    },
  ],
  toDOM: () => [U, 0] as [string, number],
  parseMarkdown: {
    match: (node) => node.type === U,
    runner: (state, node, markType) => {
      // 下划线不能套下划线，已经在里面就只走内容
      if (state.hasMark(markType)) {
        state.next(node.children)
        return
      }
      state.openMark(markType)
      state.next(node.children)
      state.closeMark(markType)
    },
  },
  toMarkdown: {
    match: (mark) => mark.type.name === 'underline',
    runner: (state, mark) => {
      state.withMark(mark, U)
    },
  },
}))

/** 配套的 remark 插件：读的时候造 `u` 节点，写的时候提供 `u` 的序列化规则 */
export const underlineRemark = $remark(
  'remarkUnderline',
  () =>
    function underlineRemark(this: unknown) {
      const data = (this as { data?: () => ProcessorData }).data?.()
      if (data) {
        const extensions = data.toMarkdownExtensions ?? []
        extensions.push({ handlers: { [U]: writeUnderline } })
        data.toMarkdownExtensions = extensions
      }

      return (tree: MdastNode) => {
        pairUnderline(tree)
      }
    },
)
