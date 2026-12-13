<script lang="ts">
  import { search } from '../runtime/search.svelte.ts'
  import { settings } from '../runtime/settings.svelte.ts'
  import { workspace } from '../runtime/workspace.svelte.ts'
  import type { SearchHit, ViewMode } from '../types/models'
  import { hitsToMetas } from '../types/date'
  import CalendarView from './CalendarView.svelte'
  import Icon from './Icon.svelte'
  import SidebarHead from './SidebarHead.svelte'
  import TreeView from './TreeView.svelte'

  const modes: { key: ViewMode; label: string; icon: string; title: string }[] = [
    { key: 'tree', label: '日期树', icon: 'folder-tree', title: '按年 / 月 / 日记浏览' },
    { key: 'calendar', label: '日历', icon: 'calendar-days', title: '按年历浏览，色深 = 当日篇数' },
    { key: 'search', label: '搜索', icon: 'search', title: '本地全文检索（支持中文）' },
  ]

  const mode = $derived(settings.value.view_mode)
  const hitMap = $derived(new Map<string, SearchHit>(search.results.map((h) => [h.id, h])))
  const searchMetas = $derived(hitsToMetas(search.results))

  /** 日历上要打圈的那天：正在看的日记，或者刚点开的空白日 */
  const markedDate = $derived(
    workspace.missingDate ??
      workspace.entries.find((e) => e.id === workspace.activeId)?.date ??
      null,
  )

  /**
   * 点日历格子。
   *
   * 有日记的那天打开第一篇；没有的那天只是「看空」，绝不顺手新建——
   * 新建的唯一入口是左下角那个按钮，免得翻日历时悄悄多出一堆空日记。
   */
  async function pickDate(date: string, count: number) {
    if (count === 0) {
      await workspace.showMissing(date)
      return
    }
    const first = workspace.entries
      .filter((e) => e.date === date)
      .sort((a, b) => a.id.localeCompare(b.id))[0]
    if (first) await workspace.open(first.id)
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
  <SidebarHead />

  <div class="modes">
    {#each modes as m (m.key)}
      <button class:on={mode === m.key} title={m.title} onclick={() => switchMode(m.key)}>
        <Icon name={m.icon} size={15} />
        <span>{m.label}</span>
      </button>
    {/each}
  </div>

  {#if mode === 'search'}
    <div class="search">
      <input
        id="vd-search"
        type="search"
        placeholder="搜索标题与正文…"
        value={search.query}
        oninput={(e) => search.setQuery(e.currentTarget.value)}
      />
    </div>
  {/if}

  <div class="body">
    {#if !settings.hasRoot}
      <p class="hint">尚未选择根目录</p>
    {:else if mode === 'calendar'}
      <CalendarView entries={workspace.entries} activeDate={markedDate} onselect={pickDate} />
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
    <button class="new" title="新写一篇日记 (Cmd+N)" onclick={() => workspace.newEntry()}>
      <Icon name="plus" size={14} />
      <span>新写日记</span>
    </button>
    <!-- 主题与设置放在左下角：右上角那块要留给拖动窗口 -->
    <button
      class="icon"
      title={settings.isDark ? '切换到浅色' : '切换到深色'}
      aria-label="切换配色"
      onclick={() => settings.toggleTheme()}
    >
      <Icon name={settings.isDark ? 'sun' : 'moon'} size={15} />
    </button>
    <!-- 磁盘 = 空间管理：导入别处的日记、看占用。hover 提示只写「导入」，点开再展开 -->
    <button
      class="icon"
      title="导入"
      aria-label="空间管理与导入"
      onclick={() => (settings.spaceOpen = true)}
    >
      <Icon name="hard-drive" size={15} />
    </button>
    <button class="icon" title="设置" aria-label="设置" onclick={() => (settings.panelOpen = true)}>
      <Icon name="settings" size={15} />
    </button>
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

  .icon {
    display: grid;
    place-items: center;
    flex: none;
    width: 26px;
    height: 26px;
    border-radius: 6px;
    color: var(--muted);
  }

  .icon:hover {
    background: var(--hover);
    color: var(--fg);
  }

  .modes {
    display: flex;
    gap: 2px;
    padding: 0 8px 8px;
  }

  .modes button {
    flex: 1;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 5px;
    height: 30px;
    border-radius: 6px;
    font-size: 11.5px;
    color: var(--muted);
  }

  .modes button:hover {
    background: var(--hover);
  }

  .modes button.on {
    background: var(--active);
    color: var(--fg);
  }

  .search {
    padding: 0 8px 8px;
  }

  input[type='search'] {
    width: 100%;
    padding: 6px 10px;
    border: 1px solid var(--border);
    border-radius: 7px;
    background: var(--bg);
    font-size: 12px;
    outline: none;
  }

  input[type='search']:focus {
    border-color: var(--fg);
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
    gap: 6px;
    padding: 8px 10px;
    border-top: 1px solid var(--border-soft);
  }

  /*
    主按钮走「同色系浅填充」而不是纯 accent：浅色主题里一块近黑底在这样轻的界面里太重，
    深色主题里反过来会太亮。两个主题各自给一组 --action-*，按钮只管用。
  */
  .new {
    flex: 1;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 4px;
    padding: 5px 10px;
    border-radius: 6px;
    background: var(--action-bg);
    color: var(--action-fg);
    font-size: 11.5px;
    font-weight: 500;
    letter-spacing: 0.01em;
  }

  .new:hover {
    background: var(--action-bg-hover);
  }

  .new:active {
    transform: translateY(0.5px);
  }
</style>
