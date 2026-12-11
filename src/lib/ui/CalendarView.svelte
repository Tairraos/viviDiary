<script lang="ts">
  import { onMount } from 'svelte'
  import type { EntryMeta } from '../types/models'
  import {
    calendarYearRange,
    countByDate,
    heatLevel,
    monthGrid,
    todayISO,
    WEEKDAYS,
  } from '../types/date'
  import CalendarTip from './CalendarTip.svelte'

  interface Props {
    entries: EntryMeta[]
    activeId: string | null
    onselect: (date: string, count: number) => void
  }

  let { entries, activeId, onselect }: Props = $props()

  const now = new Date()
  const thisYear = now.getFullYear()
  const thisMonth = now.getMonth() + 1

  /** 年份下界固定 2000；上界 = 下个月所在的年份（12 月里才看得到明年） */
  const { min: MIN_YEAR, max: MAX_YEAR } = calendarYearRange(now)
  const years = $derived(Array.from({ length: MAX_YEAR - MIN_YEAR + 1 }, (_, i) => MIN_YEAR + i))

  let year = $state(thisYear)
  let hovered = $state<string | null>(null)
  let grid = $state<HTMLElement | null>(null)
  const sections = $state<(HTMLElement | null)[]>([])

  const counts = $derived(countByDate(entries))
  const months = $derived(Array.from({ length: 12 }, (_, i) => monthGrid(year, i + 1, counts)))
  const activeDate = $derived(
    activeId ? (entries.find((e) => e.id === activeId)?.date ?? null) : null,
  )
  const today = $derived(todayISO())

  /** 往上一层找真正在滚动的容器（日历自己不管滚动，滚动条属于侧栏） */
  function scrollHost(): HTMLElement | null {
    let node = grid?.parentElement ?? null
    while (node) {
      const oy = getComputedStyle(node).overflowY
      if (oy === 'auto' || oy === 'scroll') return node
      node = node.parentElement
    }
    return null
  }

  /** 把某个月滚到容器顶部——让它整月完整落在可视区里 */
  function scrollToMonth(month: number, behavior: ScrollBehavior = 'auto') {
    const host = scrollHost()
    const target = sections[month - 1]
    if (!host || !target) return
    const top =
      host.scrollTop + target.getBoundingClientRect().top - host.getBoundingClientRect().top
    host.scrollTo({ top: Math.max(0, top - 4), behavior })
  }

  // 每次切进日历视图都会重新挂载，所以这里就是「默认定位到本月」
  onMount(() => {
    scrollToMonth(thisMonth)
  })

  function step(delta: number) {
    const next = year + delta
    if (next < MIN_YEAR || next > MAX_YEAR) return
    year = next
    hovered = null
    scrollToMonth(1, 'smooth')
  }

  function pickYear(e: Event) {
    year = Number((e.currentTarget as HTMLSelectElement).value)
    hovered = null
    scrollToMonth(1)
  }

  function backToThisYear() {
    year = thisYear
    hovered = null
    scrollToMonth(thisMonth, 'smooth')
  }
</script>

<div class="head">
  <button onclick={() => step(-1)} disabled={year <= MIN_YEAR} title="上一年">‹</button>
  <span class="year-wrap">
    <select class="year" value={year} onchange={pickYear} title="选择年份">
      {#each years as y (y)}
        <option value={y}>{y}</option>
      {/each}
    </select>
    <span class="caret">▾</span>
  </span> <button onclick={() => step(1)} disabled={year >= MAX_YEAR} title="下一年">›</button>
  {#if year !== thisYear}
    <button class="now" onclick={backToThisYear}>回到今年</button>
  {/if}
</div>

<div class="grid" bind:this={grid}>
  {#each months as m (m.month)}
    <section class="month" bind:this={sections[m.month - 1]}>
      <h3>{m.label}</h3>
      <div class="dow">
        {#each WEEKDAYS as w (w)}<span>{w}</span>{/each}
      </div>
      {#each m.weeks as week, wi (wi)}
        <div class="week">
          {#each week as cell, ci (ci)}
            {#if cell}
              <button
                class="cell lv{heatLevel(cell.count)}"
                class:active={cell.date === activeDate}
                class:today={cell.date === today}
                onclick={() => onselect(cell.date, cell.count)}
                onmouseenter={() => (hovered = cell.date)}
                onmouseleave={() => (hovered = null)}
                onfocus={() => (hovered = cell.date)}
                onblur={() => (hovered = null)}
                title={cell.count ? cell.titles.join(' / ') : '新建'}
              >
                {cell.day}
              </button>
            {:else}
              <span class="blank"></span>
            {/if}
          {/each}
        </div>
      {/each}
    </section>
  {/each}
</div>

{#if hovered}
  <CalendarTip date={hovered} titles={counts.get(hovered)?.titles ?? []} />
{/if}

<style>
  .head {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 10px 12px;
    border-bottom: 1px solid var(--border-soft);
    position: sticky;
    top: 0;
    background: var(--panel);
    z-index: 2;
  }

  .head button {
    width: 22px;
    height: 22px;
    border-radius: 5px;
    color: var(--muted);
    line-height: 1;
  }

  .head button:hover:not(:disabled) {
    background: var(--hover);
  }

  .head button:disabled {
    opacity: 0.3;
    cursor: default;
  }

  .year-wrap {
    display: inline-flex;
    align-items: center;
    gap: 2px;
  }

  /* 原生 select 在侧栏里太沉，去掉外观只留文字与自绘箭头 */
  .year {
    appearance: none;
    -webkit-appearance: none;
    padding: 1px 2px;
    border: none;
    border-radius: 5px;
    background: transparent;
    font-weight: 600;
    font-size: 13px;
    color: var(--fg);
    cursor: pointer;
  }

  .year:hover {
    background: var(--hover);
  }

  .caret {
    color: var(--faint);
    font-size: 8px;
    line-height: 1;
    pointer-events: none;
  }

  .now {
    width: auto !important;
    padding: 0 8px;
    font-size: 11.5px;
    color: var(--faint);
    margin-left: auto;
  }

  .grid {
    display: grid;
    grid-template-columns: 1fr;
    gap: 18px;
    padding: 14px 12px 40px;
  }

  .month h3 {
    /* 负边距吃掉 .grid 的左右内边距，让浅灰背景通到侧栏两侧 */
    margin: 0 -12px 6px;
    padding: 4px 12px;
    background: var(--hover);
    font-size: 11.5px;
    font-weight: 500;
    color: var(--muted);
    letter-spacing: 0.06em;
  }

  .dow,
  .week {
    display: grid;
    grid-template-columns: repeat(7, 1fr);
    gap: 3px;
  }

  .dow {
    margin-bottom: 3px;
  }

  .dow span {
    text-align: center;
    font-size: 10px;
    color: var(--faint);
  }

  .cell,
  .blank {
    aspect-ratio: 1;
    border-radius: 4px;
    display: grid;
    place-items: center;
    font-size: 10.5px;
    color: var(--muted);
    position: relative;
  }

  .cell:hover {
    outline: 1px solid var(--accent);
  }

  .lv1 {
    background: var(--heat-1);
    color: var(--heat-fg-1);
  }
  .lv2 {
    background: var(--heat-2);
    color: var(--heat-fg-2);
  }
  .lv3 {
    background: var(--heat-3);
    color: var(--heat-fg-3);
  }
  .lv4 {
    background: var(--heat-4);
    color: var(--heat-fg-4);
  }

  .today::after {
    content: '';
    position: absolute;
    bottom: 2px;
    width: 3px;
    height: 3px;
    border-radius: 50%;
    background: var(--accent);
  }

  .active {
    outline: 1.5px solid var(--accent);
    outline-offset: 1px;
  }
</style>
