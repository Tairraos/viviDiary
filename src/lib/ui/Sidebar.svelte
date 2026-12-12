<script lang="ts">
  import banner from '../../assets/banner@2x.png'
  import { APP_VERSION_LABEL } from '../config/version.ts'
  import { search } from '../runtime/search.svelte.ts'
  import { settings } from '../runtime/settings.svelte.ts'
  import { workspace } from '../runtime/workspace.svelte.ts'
  import type { SearchHit, ViewMode } from '../types/models'
  import { hitsToMetas } from '../types/date'
  import CalendarView from './CalendarView.svelte'
  import Icon from './Icon.svelte'
  import TreeView from './TreeView.svelte'

  const modes: { key: ViewMode; label: string; icon: string; title: string }[] = [
    { key: 'tree', label: '日期树', icon: 'folder-tree', title: '按年 / 月 / 日记浏览' },
    { key: 'calendar', label: '日历', icon: 'calendar-days', title: '按年历浏览，色深 = 当日篇数' },
    { key: 'search', label: '搜索', icon: 'search', title: '本地全文检索（支持中文）' },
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
  <!--
    窗口顶部 40px 是拖动区（macOS 用 Overlay 标题栏，红绿灯浮在左侧留白上）。
    deep：整条 40px 里点空白、点 logo 都能拖；里面的按钮本身是可点元素，
    drag.js 会先命中它们并放弃拖动，所以两个图标按钮照常可点。
  -->
  <div class="topbar" data-tauri-drag-region="deep">
    <button
      class="icon"
      title={settings.isDark ? '切换到浅色' : '切换到深色'}
      aria-label="切换配色"
      onclick={() => settings.toggleTheme()}
    >
      <Icon name={settings.isDark ? 'sun' : 'moon'} size={16} />
    </button>
    <button class="icon" title="设置" aria-label="设置" onclick={() => (settings.panelOpen = true)}>
      <Icon name="settings" size={16} />
    </button>
  </div>

  <div class="brand" data-tauri-drag-region="deep">
    <img
      class="banner"
      src={banner}
      alt="viviDiary"
      width="200"
      draggable="false"
      data-tauri-drag-region
    />
    <span class="ver" title="当前版本">{APP_VERSION_LABEL}</span>
  </div>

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
      <Icon name="plus" size={14} />
      <span>今天</span>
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

  .topbar {
    height: 40px;
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: 2px;
    /* 左侧让给 macOS 红绿灯 */
    padding: 0 8px 0 78px;
  }

  .icon {
    display: grid;
    place-items: center;
    width: 28px;
    height: 28px;
    border-radius: 6px;
    color: var(--muted);
  }

  .icon:hover {
    background: var(--hover);
    color: var(--fg);
  }

  .brand {
    display: flex;
    align-items: flex-start;
    gap: 8px;
    padding: 0 12px 12px;
  }

  .banner {
    display: block;
    flex: 0 1 auto;
    width: 200px;
    max-width: 100%;
    height: auto;
    user-select: none;
    -webkit-user-drag: none;
  }

  /* 版本号贴在 banner 行的右上角：小、灰、不可选中，拖动窗口时不会被选中 */
  .ver {
    flex: none;
    margin-top: 2px;
    font-family: var(--font-code);
    font-size: 9.5px;
    color: var(--faint);
    letter-spacing: 0.02em;
    user-select: none;
    cursor: default;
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
    gap: 8px;
    padding: 8px 10px;
    border-top: 1px solid var(--border-soft);
  }

  .new {
    display: flex;
    align-items: center;
    gap: 4px;
    padding: 4px 10px;
    border-radius: 6px;
    background: var(--accent);
    color: var(--on-accent);
    font-size: 11.5px;
  }

  .stat {
    margin-left: auto;
    color: var(--faint);
    font-size: 10.5px;
  }
</style>
