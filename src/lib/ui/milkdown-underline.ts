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

/** 只在行内文本里找 `<u>…</u>`；跨段落的闭合不处理，那种情况保留原样更安全 */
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

function transform(node: MdastNode): void {
  if (!node.children) return
  const next: MdastNode[] = []
  for (const child of node.children) {
    if (child.type === 'text' && child.value?.includes('<u>')) {
      next.push(...splitText(child))
      continue
    }
    transform(child)
    next.push(child)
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
        transform(tree)
      }
    },
)
