<script lang="ts">
  import type { EntryMeta } from '../types/models'
  import { countByDate, heatLevel, monthGrid, WEEKDAYS } from '../types/date'

  interface Props {
    entries: EntryMeta[]
    activeId: string | null
    onselect: (date: string, count: number) => void
  }

  let { entries, activeId, onselect }: Props = $props()

  const thisYear = new Date().getFullYear()
  let year = $state(thisYear)
  let hovered = $state<string | null>(null)

  const counts = $derived(countByDate(entries))
  const months = $derived(Array.from({ length: 12 }, (_, i) => monthGrid(year, i + 1, counts)))
  const activeDate = $derived(
    activeId ? (entries.find((e) => e.id === activeId)?.date ?? null) : null,
  )
  const today = $derived(new Date().toISOString().slice(0, 10))

  function step(delta: number) {
    year += delta
    hovered = null
  }
</script>

<div class="head">
  <button onclick={() => step(-1)} title="上一年">‹</button>
  <span class="year">{year}</span>
  <button onclick={() => step(1)} title="下一年">›</button>
  {#if year !== thisYear}
    <button class="now" onclick={() => (year = thisYear)}>回到今年</button>
  {/if}
</div>

<div class="grid">
  {#each months as m (m.month)}
    <section class="month">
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
  {@const found = counts.get(hovered)}
  <div class="tip">
    <strong>{hovered}</strong>
    {#if found}
      <ul>
        {#each found.titles.slice(0, 6) as t, i (i)}
          <li>{t}</li>
        {/each}
      </ul>
      {#if found.titles.length > 6}
        <span class="more">还有 {found.titles.length - 6} 篇</span>
      {/if}
    {:else}
      <span class="more">这天还没有日记，点击新建</span>
    {/if}
  </div>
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

  .head button:hover {
    background: var(--hover);
  }

  .year {
    font-weight: 600;
    font-size: 13px;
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
    margin: 0 0 6px;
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
    color: var(--fg);
  }
  .lv2 {
    background: var(--heat-2);
    color: #fff;
  }
  .lv3 {
    background: var(--heat-3);
    color: #fff;
  }
  .lv4 {
    background: var(--heat-4);
    color: #fff;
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

  .tip {
    position: fixed;
    left: var(--sidebar-width);
    bottom: 16px;
    margin-left: 14px;
    max-width: 260px;
    padding: 9px 12px;
    border-radius: 8px;
    border: 1px solid var(--border);
    background: var(--panel);
    box-shadow: var(--shadow);
    font-size: 11.5px;
    z-index: 40;
    pointer-events: none;
  }

  .tip ul {
    margin: 5px 0 0;
    padding-left: 14px;
    color: var(--muted);
  }

  .more {
    color: var(--faint);
  }
</style>
