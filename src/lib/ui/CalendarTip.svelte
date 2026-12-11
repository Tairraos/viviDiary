<script lang="ts">
  interface Props {
    /** YYYY-MM-DD */
    date: string
    /** 当天的日记标题，空数组表示这天还没写过 */
    titles: string[]
  }

  let { date, titles }: Props = $props()

  const shown = $derived(titles.slice(0, 6))
  const rest = $derived(titles.length - shown.length)
</script>

<div class="tip">
  <strong>{date}</strong>
  {#if titles.length > 0}
    <ul>
      {#each shown as t, i (i)}
        <li>{t}</li>
      {/each}
    </ul>
    {#if rest > 0}
      <span class="more">还有 {rest} 篇</span>
    {/if}
  {:else}
    <span class="more">这天还没有日记，点击新建</span>
  {/if}
</div>

<style>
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

  ul {
    margin: 5px 0 0;
    padding-left: 14px;
    color: var(--muted);
  }

  .more {
    color: var(--faint);
  }
</style>
