<script lang="ts">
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
