<script lang="ts">
  import { onMount, tick } from 'svelte'
  import { registerFormatter, type FormatAction, type Formatter } from '../runtime/format.ts'

  interface Props {
    value: string
    onchange: (markdown: string) => void
  }

  let { value, onchange }: Props = $props()
  let el: HTMLTextAreaElement

  /** Tab 在源码里应当插入缩进，而不是把焦点跳走 */
  function onkeydown(e: KeyboardEvent) {
    if (e.key !== 'Tab') return
    e.preventDefault()
    const start = el.selectionStart
    const end = el.selectionEnd
    const next = `${value.slice(0, start)}  ${value.slice(end)}`
    onchange(next)
    queueMicrotask(() => {
      el.selectionStart = el.selectionEnd = start + 2
    })
  }

  // ── 工具栏在源码模式下的实现：直接给 Markdown 包标记，不经过编辑器 AST ──

  const WRAP: Partial<Record<FormatAction, [string, string]>> = {
    bold: ['**', '**'],
    italic: ['*', '*'],
    underline: ['<u>', '</u>'],
    strike: ['~~', '~~'],
    code: ['`', '`'],
  }

  /** 去掉行首已有的 Markdown 前缀，避免「加标题」叠成 `## ## 标题` */
  function stripPrefix(line: string): string {
    return line.replace(/^(#{1,6}\s|>\s|[-*+]\s|\d+\.\s)/, '')
  }

  function wrapInline(open: string, close: string, placeholder: string): void {
    const start = el.selectionStart
    const end = el.selectionEnd
    const inner = value.slice(start, end) || placeholder
    onchange(`${value.slice(0, start)}${open}${inner}${close}${value.slice(end)}`)
    void tick().then(() => {
      el.focus()
      el.selectionStart = start + open.length
      el.selectionEnd = start + open.length + inner.length
    })
  }

  function eachSelectedLine(make: (index: number) => string): void {
    const start = el.selectionStart
    const end = el.selectionEnd
    const from = value.lastIndexOf('\n', start - 1) + 1
    let to = value.indexOf('\n', end)
    if (to < 0) to = value.length
    const block = value
      .slice(from, to)
      .split('\n')
      .map((line, i) => make(i) + stripPrefix(line))
      .join('\n')
    onchange(value.slice(0, from) + block + value.slice(to))
    void tick().then(() => {
      el.focus()
      el.selectionStart = from
      el.selectionEnd = from + block.length
    })
  }

  function insertBlock(text: string): void {
    const start = el.selectionStart
    const end = el.selectionEnd
    const pad = value.slice(0, start).endsWith('\n') || start === 0 ? '' : '\n'
    const body = `${pad}${text}\n`
    onchange(value.slice(0, start) + body + value.slice(end))
    void tick().then(() => {
      el.focus()
      el.selectionStart = el.selectionEnd = start + body.length
    })
  }

  const formatter: Formatter = {
    apply(action) {
      const wrap = WRAP[action]
      if (wrap) {
        wrapInline(wrap[0], wrap[1], action === 'code' ? '代码' : '强调')
        return
      }
      if (action === 'table') {
        insertBlock('| 列 1 | 列 2 | 列 3 |\n| --- | --- | --- |\n|  |  |  |')
        return
      }
      if (action === 'hr') {
        insertBlock('---')
        return
      }
      if (action === 'quote') return eachSelectedLine(() => '> ')
      if (action === 'ul') return eachSelectedLine(() => '- ')
      if (action === 'ol') return eachSelectedLine((i) => `${i + 1}. `)
      const heading = /^h([1-5])$/.exec(action)
      if (heading) eachSelectedLine(() => `${'#'.repeat(Number(heading[1]))} `)
    },

    /** 光标所在行的前缀就是当前块格式 */
    probe() {
      if (!el) return []
      const from = value.lastIndexOf('\n', el.selectionStart - 1) + 1
      const line = value.slice(
        from,
        value.indexOf('\n', from) < 0 ? value.length : value.indexOf('\n', from),
      )
      const out: FormatAction[] = []
      const heading = /^(#{1,5})\s/.exec(line)
      if (heading) out.push(`h${heading[1].length}` as FormatAction)
      if (/^>\s/.test(line)) out.push('quote')
      if (/^[-*+]\s/.test(line)) out.push('ul')
      if (/^\d+\.\s/.test(line)) out.push('ol')
      return out
    },
  }

  onMount(() => registerFormatter(formatter))
</script>

<textarea
  bind:this={el}
  class="source"
  spellcheck="false"
  {value}
  oninput={(e) => onchange(e.currentTarget.value)}
  {onkeydown}
  placeholder="在这里写 Markdown…"></textarea>

<style>
  .source {
    flex: 1;
    min-height: 0;
    width: 100%;
    padding: 8px 0 72px;
    border: none;
    outline: none;
    resize: none;
    background: transparent;
    color: var(--fg);
    font-family: var(--font-code);
    font-size: calc(var(--font-size-base) * 0.92);
    line-height: var(--line-height);
    tab-size: 2;
  }

  .source::placeholder {
    color: var(--faint);
  }
</style>
