<script lang="ts">
  import type { EntryMeta, SearchHit } from '../types/models'
  import { buildTree, entryLabel, splitSnippet } from '../types/date'

  interface Props {
    entries: EntryMeta[]
    activeId: string | null
    onselect: (date: string, count: number) => void
    hits?: Map<string, SearchHit>
    emptyText?: string
  }

  let { entries, activeId, onselect, hits, emptyText = '还没有日记' }: Props = $props()

  const tree = $derived(buildTree(entries))
  let collapsed = $state<Record<string, boolean>>({})

  function toggle(key: string) {
    collapsed = { ...collapsed, [key]: !collapsed[key] }
  }

  function pick(meta: EntryMeta) {
    onselect(meta.date, 1)
  }
</script>

{#if tree.length === 0}
  <p class="empty">{emptyText}</p>
{:else}
  <div class="tree">
    {#each tree as y (y.key)}
      <div class="year">
        <button class="row year-row" onclick={() => toggle(y.key)}>
          <span class="caret" class:closed={collapsed[y.key]}>▾</span>
          <span class="year-label">{y.label}</span>
          <span class="count">{y.months.reduce((n, m) => n + m.entries.length, 0)}</span>
        </button>
        {#if !collapsed[y.key]}
          {#each y.months as m (m.key)}
            <div class="month">
              <button class="row month-row" onclick={() => toggle(m.key)}>
                <span class="caret" class:closed={collapsed[m.key]}>▾</span>
                <span class="month-label">{m.label}</span>
                <span class="count">{m.entries.length}</span>
              </button>
              {#if !collapsed[m.key]}
                {#each m.entries as e (e.id)}
                  {@const hit = hits?.get(e.id)}
                  {@const snippet = splitSnippet(hit?.snippet ?? null)}
                  <button
                    class="row entry-row"
                    class:active={e.id === activeId}
                    onclick={() => pick(e)}
                    title={entryLabel(e)}
                  >
                    <span class="label">
                      {#if hit?.title_hit}
                        {entryLabel(e)}
                        <span class="dot" title="标题命中"></span>
                      {:else}
                        {entryLabel(e)}
                      {/if}
                    </span>
                  </button>
                  {#if snippet && snippet.hit}
                    <p class="snippet">
                      {snippet.before}<mark>{snippet.hit}</mark>{snippet.after}
                    </p>
                  {:else if snippet && snippet.before}
                    <p class="snippet">{snippet.before}</p>
                  {/if}
                {/each}
              {/if}
            </div>
          {/each}
        {/if}
      </div>
    {/each}
  </div>
{/if}

<style>
  .tree {
    padding: 6px 6px 40px;
  }

  .row {
    display: flex;
    align-items: center;
    gap: 6px;
    width: 100%;
    text-align: left;
    padding: 4px 6px;
    border-radius: 5px;
    color: var(--muted);
    font-size: 12px;
  }

  .row:hover {
    background: var(--hover);
  }

  .year-row {
    color: var(--fg);
    font-weight: 600;
    margin-top: 6px;
  }

  .month-row {
    padding-left: 16px;
    color: var(--muted);
  }

  .entry-row {
    padding-left: 30px;
    color: var(--fg);
    font-size: 12.5px;
  }

  .entry-row.active {
    background: var(--active);
    color: var(--accent);
  }

  .caret {
    width: 10px;
    font-size: 9px;
    transition: transform 0.12s ease;
  }

  .caret.closed {
    transform: rotate(-90deg);
  }

  .label {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .count {
    margin-left: auto;
    color: var(--faint);
    font-size: 10.5px;
  }

  .dot {
    display: inline-block;
    width: 4px;
    height: 4px;
    margin-left: 5px;
    border-radius: 50%;
    background: var(--accent);
    vertical-align: middle;
  }

  .snippet {
    margin: 0 0 4px 30px;
    padding-right: 8px;
    font-size: 11px;
    line-height: 1.6;
    color: var(--faint);
    overflow: hidden;
    display: -webkit-box;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
  }

  mark {
    background: var(--accent-soft);
    color: var(--accent);
    border-radius: 2px;
    padding: 0 1px;
  }

  .empty {
    padding: 24px 16px;
    color: var(--faint);
    font-size: 12px;
    text-align: center;
  }
</style>
