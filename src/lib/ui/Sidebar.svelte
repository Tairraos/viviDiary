<script lang="ts">
  import { search } from '../runtime/search.svelte.ts'
  import { settings } from '../runtime/settings.svelte.ts'
  import { workspace } from '../runtime/workspace.svelte.ts'
  import type { SearchHit, ViewMode } from '../types/models'
  import { hitsToMetas } from '../types/date'
  import CalendarView from './CalendarView.svelte'
  import TreeView from './TreeView.svelte'

  const modes: { key: ViewMode; label: string; title: string }[] = [
    { key: 'tree', label: '日期树', title: '按年 / 月 / 日记浏览' },
    { key: 'calendar', label: '日历', title: '按年历浏览，色深 = 当日篇数' },
    { key: 'search', label: '搜索', title: '本地全文检索（支持中文）' },
  ]

  const mode = $derived(settings.value.view_mode)
  const hitMap = $derived(new Map<string, SearchHit>(search.results.map((h) => [h.id, h])))
  const searchMetas = $derived(hitsToMetas(search.results))

  async function pickDate(date: string, count: number) {
    if (count > 0) {
      const first = workspace.entries
        .filter((e) => e.date === date)
        .sort((a, b) => a.id.localeCompare(b.id))[0]
      if (first) await workspace.open(first.id)
      return
    }
    await workspace.createOn(date)
  }

  async function openById(date: string) {
    const target = workspace.entries.find((e) => e.date === date)
    if (target) await workspace.open(target.id)
  }

  async function switchMode(next: ViewMode) {
    await settings.setView(next)
    if (next === 'search') setTimeout(() => document.getElementById('vd-search')?.focus(), 30)
  }
</script>

<aside>
  <header>
    <div class="brand">
      <span class="name">viviDiary</span>
      <button class="icon" onclick={() => (settings.panelOpen = true)} title="设置">⚙</button>
    </div>
    <div class="modes">
      {#each modes as m (m.key)}
        <button class:on={mode === m.key} title={m.title} onclick={() => switchMode(m.key)}>
          {m.label}
        </button>
      {/each}
    </div>
    {#if mode === 'search'}
      <input
        id="vd-search"
        type="search"
        placeholder="搜索标题与正文…"
        value={search.query}
        oninput={(e) => search.setQuery(e.currentTarget.value)}
      />
    {/if}
  </header>

  <div class="body">
    {#if !settings.hasRoot}
      <p class="hint">尚未选择根目录</p>
    {:else if mode === 'calendar'}
      <CalendarView entries={workspace.entries} activeId={workspace.activeId} onselect={pickDate} />
    {:else if mode === 'search'}
      {#if !search.query.trim()}
        <p class="hint">输入关键词，命中的日记会以日期树呈现</p>
      {:else if search.busy}
        <p class="hint">检索中…</p>
      {:else if search.ran && search.results.length === 0}
        <p class="hint">没有命中「{search.query}」</p>
      {:else}
        <TreeView
          entries={searchMetas}
          activeId={workspace.activeId}
          onselect={openById}
          hits={hitMap}
        />
      {/if}
    {:else}
      <TreeView entries={workspace.entries} activeId={workspace.activeId} onselect={openById} />
    {/if}
  </div>

  <footer>
    <button class="new" onclick={() => workspace.createOn(new Date().toISOString().slice(0, 10))}>
      ＋ 今天
    </button>
    <span class="stat">{workspace.entries.length} 篇</span>
  </footer>
</aside>

<style>
  aside {
    width: var(--sidebar-width);
    flex: 0 0 var(--sidebar-width);
    height: 100%;
    display: flex;
    flex-direction: column;
    background: var(--panel);
    border-right: 1px solid var(--border);
  }

  header {
    padding: 10px 10px 8px;
    border-bottom: 1px solid var(--border-soft);
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .brand {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }

  .name {
    font-size: 13px;
    font-weight: 600;
    letter-spacing: 0.02em;
  }

  .icon {
    width: 22px;
    height: 22px;
    border-radius: 5px;
    color: var(--muted);
  }

  .icon:hover {
    background: var(--hover);
  }

  .modes {
    display: flex;
    gap: 2px;
    padding: 2px;
    border-radius: 7px;
    background: var(--bg);
  }

  .modes button {
    flex: 1;
    padding: 4px 0;
    border-radius: 5px;
    font-size: 11.5px;
    color: var(--muted);
  }

  .modes button.on {
    background: var(--panel);
    color: var(--fg);
    box-shadow: 0 1px 2px rgba(0, 0, 0, 0.06);
  }

  input[type='search'] {
    width: 100%;
    padding: 5px 9px;
    border: 1px solid var(--border);
    border-radius: 6px;
    background: var(--bg);
    font-size: 12px;
    outline: none;
  }

  input[type='search']:focus {
    border-color: var(--accent);
  }

  .body {
    flex: 1;
    overflow-y: auto;
  }

  .hint {
    padding: 22px 16px;
    margin: 0;
    color: var(--faint);
    font-size: 11.5px;
    line-height: 1.7;
    text-align: center;
  }

  footer {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 8px 10px;
    border-top: 1px solid var(--border-soft);
  }

  .new {
    padding: 4px 10px;
    border-radius: 6px;
    background: var(--accent);
    color: #fff;
    font-size: 11.5px;
  }

  .stat {
    margin-left: auto;
    color: var(--faint);
    font-size: 10.5px;
  }
</style>
