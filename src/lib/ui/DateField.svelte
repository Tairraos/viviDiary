<script lang="ts">
  import { workspace } from '../runtime/workspace.svelte.ts'
  import { humanDate } from '../types/date.ts'
  import DatePicker from './DatePicker.svelte'
  import Icon from './Icon.svelte'

  /**
   * 这篇日记的日期。
   *
   * 用自家中文日历而不是原生 `input[type=date]`：原生那个的日期格式跟着系统语言走，
   * 留白和圆角也没法跟侧栏对齐，缩在标题行里像一颗钉子。这里的按钮尺寸、圆角、
   * hover 底色都和侧栏条目一致，点开是中文月历，有日记的日期还带小圆点。
   */
  const date = $derived(workspace.active?.date ?? '')
  let open = $state(false)
  let wrap = $state<HTMLDivElement | null>(null)

  // 点外面就收起：日历不该挡着正文还留着
  $effect(() => {
    if (!open) return
    const onDown = (e: MouseEvent) => {
      if (wrap && !wrap.contains(e.target as Node)) open = false
    }
    window.addEventListener('mousedown', onDown)
    return () => window.removeEventListener('mousedown', onDown)
  })

  function pick(next: string) {
    open = false
    if (next !== date) void workspace.setDate(next)
  }
</script>

<div class="wrap" bind:this={wrap}>
  <button
    class="date"
    class:unknown={!date}
    title={date
      ? '这篇日记的日期——改了会把文件、附件、历史一起挪到那一天'
      : '还没有日期：先定个日期'}
    aria-label="日记日期"
    aria-haspopup="dialog"
    aria-expanded={open}
    onclick={() => (open = !open)}
  >
    <span>{date ? humanDate(date) : '选择日期'}</span>
    <Icon name="chevron-down" size={12} />
  </button>

  {#if open}
    <DatePicker {date} onpick={pick} onclose={() => (open = false)} />
  {/if}
</div>

<style>
  .wrap {
    position: relative;
    flex: none;
    display: flex;
    align-items: center;
  }

  /* 和侧栏条目同一套观感：圆角 6、hover 才出底色、字色是次要文字 */
  .date {
    display: flex;
    align-items: center;
    gap: 4px;
    height: 24px;
    padding: 0 7px;
    border-radius: 6px;
    color: var(--muted);
    font-size: 11.5px;
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }

  .date:hover,
  .date[aria-expanded='true'] {
    background: var(--hover);
    color: var(--fg);
  }

  .date.unknown {
    color: var(--danger);
  }

  .date.unknown:hover {
    color: var(--danger);
  }
</style>
