<script lang="ts">
  import { untrack } from 'svelte'
  import { countByDate, daysInMonth, monthGrid, todayISO } from '../types/date.ts'
  import { workspace } from '../runtime/workspace.svelte.ts'

  interface Props {
    /** 当前日期（`YYYY-MM-DD`） */
    date: string
    onpick: (date: string) => void
    onclose: () => void
  }

  let { date, onpick, onclose }: Props = $props()

  const today = todayISO()
  const counts = $derived(countByDate(workspace.entries))

  // 游标只在挂载时取一次：弹层每次打开都是新组件，之后的翻月纯本地状态。
  // 用 untrack 读 prop，免得 Svelte 以为这里该跟着 date 变（它不该：翻月不该改这篇日记）。
  const start = untrack(() => date || today)
  let year = $state(Number(start.slice(0, 4)))
  let month = $state(Number(start.slice(5, 7)))

  const grid = $derived(monthGrid(year, month, counts))
  const title = $derived(`${year}年${month}月`)

  function shiftMonth(delta: number) {
    const next = month + delta
    if (next < 1) {
      year -= 1
      month = 12
    } else if (next > 12) {
      year += 1
      month = 1
    } else {
      month = next
    }
    if (year < 2000) year = 2000
  }

  function shiftYear(delta: number) {
    year = Math.max(2000, Math.min(2100, year + delta))
  }

  function onKey(e: KeyboardEvent) {
    if (e.key === 'Escape') {
      e.stopPropagation()
      onclose()
    }
  }
</script>

<!-- 中文日历：和左侧日历视图同一套规则（周一开头、有日记的日期带小圆点） -->
<div class="pop" role="dialog" aria-label="选择日期" tabindex="-1" onkeydown={onKey}>
  <div class="head">
    <button class="nav" title="上一年" aria-label="上一年" onclick={() => shiftYear(-1)}>«</button>
    <button class="nav" title="上个月" aria-label="上个月" onclick={() => shiftMonth(-1)}>‹</button>
    <span class="label">{title}</span>
    <button class="nav" title="下个月" aria-label="下个月" onclick={() => shiftMonth(1)}>›</button>
    <button class="nav" title="下一年" aria-label="下一年" onclick={() => shiftYear(1)}>»</button>
  </div>

  <div class="week">
    {#each ['一', '二', '三', '四', '五', '六', '日'] as w (w)}
      <span>{w}</span>
    {/each}
  </div>

  <div class="grid">
    {#each grid.weeks as week, wi (wi)}
      {#each week as cell, ci (ci)}
        {#if cell}
          <button
            class="day"
            class:sel={cell.date === date}
            class:today={cell.date === today}
            onclick={() => onpick(cell.date)}
            title={cell.count > 0 ? `已有 ${cell.count} 篇` : '这天没有日记'}
          >
            <span>{cell.day}</span>
            {#if cell.count > 0}<i class="dot"></i>{/if}
          </button>
        {:else}
          <span class="day blank"></span>
        {/if}
      {/each}
    {/each}
  </div>

  <div class="foot">
    <span class="hint">共 {daysInMonth(year, month)} 天</span>
    <button class="today-btn" onclick={() => onpick(today)}>今天</button>
  </div>
</div>

<style>
  .pop {
    position: absolute;
    top: calc(100% + 6px);
    right: 0;
    z-index: 14;
    width: 236px;
    padding: 10px;
    background: var(--panel);
    border: 1px solid var(--border);
    border-radius: 10px;
    box-shadow: var(--shadow);
    outline: none;
  }

  .head {
    display: flex;
    align-items: center;
    gap: 2px;
    margin-bottom: 6px;
  }

  .label {
    flex: 1;
    text-align: center;
    font-size: 12px;
    color: var(--fg);
    font-variant-numeric: tabular-nums;
  }

  .nav {
    width: 22px;
    height: 22px;
    border-radius: 5px;
    color: var(--faint);
    font-size: 13px;
    line-height: 1;
  }

  .nav:hover {
    background: var(--hover);
    color: var(--fg);
  }

  .week {
    display: grid;
    grid-template-columns: repeat(7, 1fr);
    margin-bottom: 2px;
  }

  .week span {
    text-align: center;
    font-size: 10.5px;
    color: var(--faint);
    padding: 2px 0;
  }

  .grid {
    display: grid;
    grid-template-columns: repeat(7, 1fr);
    gap: 2px;
  }

  .day {
    position: relative;
    aspect-ratio: 1;
    display: grid;
    place-items: center;
    border-radius: 6px;
    font-size: 11.5px;
    color: var(--fg);
    font-variant-numeric: tabular-nums;
  }

  .day:hover:not(.blank) {
    background: var(--hover);
  }

  .day.blank {
    visibility: hidden;
  }

  /* 今天：一圈描边；当前这篇：实底。两者可以是同一天 */
  .day.today {
    box-shadow: inset 0 0 0 1px var(--border);
  }

  .day.sel {
    background: var(--accent);
    color: var(--bg);
  }

  .dot {
    position: absolute;
    bottom: 3px;
    width: 3px;
    height: 3px;
    border-radius: 50%;
    background: var(--accent);
  }

  .day.sel .dot {
    background: var(--bg);
  }

  .foot {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-top: 8px;
    padding-top: 8px;
    border-top: 1px solid var(--border-soft);
  }

  .hint {
    font-size: 10.5px;
    color: var(--faint);
  }

  .today-btn {
    margin-left: auto;
    padding: 3px 10px;
    border: 1px solid var(--border);
    border-radius: 6px;
    font-size: 11px;
    color: var(--muted);
  }

  .today-btn:hover {
    border-color: var(--accent);
    color: var(--accent);
  }
</style>
