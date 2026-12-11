// 把工具栏动作翻译成 ProseMirror/Milkdown 命令。
//
// 单独成文件的原因：这些是纯粹的编辑器胶水，塞进组件会让组件同时管生命周期、
// 样式、命令三件事；而且命令逻辑可以脱开 Svelte 单独读。

import type { Crepe } from '@milkdown/crepe'
import { commandsCtx, editorViewCtx } from '@milkdown/kit/core'
import {
  addColAfterCommand,
  addRowAfterCommand,
  deleteSelectedCellsCommand,
  insertTableCommand,
} from '@milkdown/kit/preset/gfm'
import { lift, setBlockType, toggleMark, wrapIn } from '@milkdown/kit/prose/commands'
import { NodeSelection } from '@milkdown/kit/prose/state'
import type { EditorState } from '@milkdown/kit/prose/state'
import type { MarkType, NodeType, Schema } from '@milkdown/kit/prose/model'
import type { FormatAction, Formatter } from '../runtime/format'

/** mark 名在不同 preset 下略有差异，按名字取不到就退一步找子串 */
function findMark(schema: Schema, names: string[]): MarkType | undefined {
  for (const name of names) {
    const hit = schema.marks[name]
    if (hit) return hit
  }
  const all = Object.values(schema.marks)
  return all.find((m) => names.some((n) => m.name.includes(n)))
}

function inNode(state: EditorState, type: NodeType): boolean {
  const { $from } = state.selection
  for (let depth = $from.depth; depth > 0; depth -= 1) {
    if ($from.node(depth).type === type) return true
  }
  return false
}

function headingAt(state: EditorState): number {
  const { $from } = state.selection
  const parent = $from.parent
  return parent.type.name === 'heading' ? (parent.attrs.level as number) : 0
}

function toggleWrap(type: NodeType | undefined) {
  if (!type) return null
  return (state: EditorState) => (inNode(state, type) ? lift : wrapIn(type))
}

function headingCommand(schema: Schema, level: number) {
  const heading = schema.nodes.heading
  const paragraph = schema.nodes.paragraph
  if (!heading || !paragraph) return null
  return (state: EditorState) =>
    headingAt(state) === level ? setBlockType(paragraph) : setBlockType(heading, { level })
}

export function createMilkdownFormatter(crepe: Crepe): Formatter {
  return {
    apply(action) {
      crepe.editor.action((ctx) => {
        const view = ctx.get(editorViewCtx)
        const { state } = view
        const { schema } = state
        const focus = () => view.focus()

        if (action === 'table') {
          ctx.get(commandsCtx).call(insertTableCommand.key, { row: 3, col: 3 })
          focus()
          return
        }

        // 表格行列编辑：命令只在光标位于表格内时有效，工具栏也只在那种时候显示按钮
        if (action === 'row-add' || action === 'col-add' || action === 'cell-del') {
          const commands = ctx.get(commandsCtx)
          if (action === 'row-add') commands.call(addRowAfterCommand.key)
          if (action === 'col-add') commands.call(addColAfterCommand.key)
          if (action === 'cell-del') commands.call(deleteSelectedCellsCommand.key)
          focus()
          return
        }

        if (action === 'hr') {
          const { hr } = schema.nodes
          if (!hr) return
          view.dispatch(state.tr.replaceSelectionWith(hr.create()))
          focus()
          return
        }

        const markOr: Partial<Record<FormatAction, MarkType | undefined>> = {
          bold: findMark(schema, ['strong']),
          italic: findMark(schema, ['emphasis']),
          // 自带的 mark，schema 里由 milkdown-underline.ts 注册
          underline: findMark(schema, ['underline']),
          strike: findMark(schema, ['strike_through', 'strikethrough', 'strike']),
          code: findMark(schema, ['inlineCode', 'code_inline']),
        }
        const mark = markOr[action]
        if (mark) {
          toggleMark(mark)(state, view.dispatch, view)
          focus()
          return
        }

        const wrapTarget = {
          quote: schema.nodes.blockquote,
          ul: schema.nodes.bullet_list,
          ol: schema.nodes.ordered_list,
        }[action as 'quote' | 'ul' | 'ol']
        const wrapCmd = toggleWrap(wrapTarget)
        if (wrapCmd) {
          wrapCmd(state)(state, view.dispatch, view)
          focus()
          return
        }

        const headingPick = /^h([1-5])$/.exec(action)
        if (headingPick) {
          const cmd = headingCommand(schema, Number(headingPick[1]))
          if (cmd) cmd(state)(state, view.dispatch, view)
          focus()
        }
      })
    },

    probe() {
      try {
        return crepe.editor.action((ctx) => {
          const { state } = ctx.get(editorViewCtx)
          const { schema } = state
          const out: FormatAction[] = []
          const level = headingAt(state)
          if (level >= 1 && level <= 5) out.push(`h${level}` as FormatAction)

          const marks = state.storedMarks ?? state.selection.$from.marks()
          const has = (type?: MarkType) => !!type && marks.some((m) => m.type === type)
          if (has(findMark(schema, ['strong']))) out.push('bold')
          if (has(findMark(schema, ['emphasis']))) out.push('italic')
          if (has(findMark(schema, ['underline']))) out.push('underline')
          if (has(findMark(schema, ['strike_through', 'strikethrough']))) out.push('strike')
          if (has(findMark(schema, ['inlineCode', 'code_inline']))) out.push('code')

          if (inNode(state, schema.nodes.blockquote)) out.push('quote')
          if (inNode(state, schema.nodes.bullet_list)) out.push('ul')
          if (inNode(state, schema.nodes.ordered_list)) out.push('ol')
          // 在表格里就顺手把行列按钮放出来（工具栏靠这个标记决定显示与否）
          if (inNode(state, schema.nodes.table)) out.push('table')
          if (state.selection instanceof NodeSelection) out.push('hr')
          return out
        })
      } catch {
        return []
      }
    },
  }
}
