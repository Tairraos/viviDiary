<script lang="ts">
  import { onDestroy, onMount } from 'svelte'
  import { listenFileDrop } from '../runtime/dragdrop.ts'
  import { settings } from '../runtime/settings.svelte.ts'
  import { workspace } from '../runtime/workspace.svelte.ts'
  import { todayISO } from '../types/date.ts'
  import Editor from './Editor.svelte'
  import SettingsPanel from './SettingsPanel.svelte'
  import Sidebar from './Sidebar.svelte'
  import Toasts from './Toasts.svelte'
  import Welcome from './Welcome.svelte'

  let booting = $state(true)
  let stopDrop: (() => void) | null = null

  onMount(async () => {
    await settings.load()
    if (settings.hasRoot) await workspace.refresh()
    booting = false
    stopDrop = await listenFileDrop()
    workspace.startWatching()
    window.addEventListener('blur', onWindowBlur)
  })

  onDestroy(() => {
    workspace.stopWatching()
    window.removeEventListener('blur', onWindowBlur)
    if (stopDrop) stopDrop()
  })

  /** 失焦等于会话结束：先落盘再拍版本，避免回来时内容丢了 */
  function onWindowBlur() {
    workspace.flushNow()
    void workspace.snapshotNow()
  }

  async function switchToSearch() {
    await settings.setView('search')
    setTimeout(() => document.getElementById('vd-search')?.focus(), 30)
  }

  function onkeydown(e: KeyboardEvent) {
    if (!(e.metaKey || e.ctrlKey)) return
    const key = e.key.toLowerCase()
    if (key === 's') {
      e.preventDefault()
      void workspace.flush()
    } else if (key === 'f') {
      e.preventDefault()
      void switchToSearch()
    } else if (key === 'e') {
      e.preventDefault()
      workspace.mode = workspace.mode === 'wysiwyg' ? 'source' : 'wysiwyg'
    } else if (key === 'n') {
      e.preventDefault()
      void workspace.createOn(todayISO())
    } else if (e.key === ',') {
      e.preventDefault()
      settings.panelOpen = true
    }
  }
</script>

<svelte:window {onkeydown} />

{#if booting}
  <div class="boot">正在载入…</div>
{:else if !settings.hasRoot}
  <Welcome />
{:else}
  <div class="app">
    <Sidebar />
    <Editor />
  </div>
{/if}

{#if settings.panelOpen}
  <SettingsPanel />
{/if}

{#if workspace.shrink}
  <div class="confirm-backdrop" role="presentation">
    <div class="confirm" role="alertdialog" aria-modal="true">
      <h4>这次保存删掉了大部分内容</h4>
      <p>
        本次保存删除了 {workspace.shrink.removed} 个字符（原文 {workspace.shrink.total} 个）， 比例超过
        30%。这种情况多半是误操作，确认要继续吗？
      </p>
      <div class="actions">
        <button class="ghost" onclick={() => workspace.cancelShrink()}>放弃这次修改</button>
        <button class="danger" onclick={() => workspace.confirmShrink()}>确认删除并保存</button>
      </div>
    </div>
  </div>
{/if}

<Toasts />

<style>
  .app {
    display: flex;
    height: 100%;
    overflow: hidden;
  }

  .boot {
    height: 100%;
    display: grid;
    place-items: center;
    color: var(--faint);
    font-size: 12px;
  }

  .confirm-backdrop {
    position: fixed;
    inset: 0;
    background: rgba(20, 20, 20, 0.42);
    display: grid;
    place-items: center;
    z-index: 55;
  }

  .confirm {
    width: min(460px, 88vw);
    padding: 22px 24px;
    border-radius: 12px;
    background: var(--panel);
    border: 1px solid var(--border);
    box-shadow: var(--shadow);
  }

  h4 {
    margin: 0 0 10px;
    font-size: 13.5px;
    font-weight: 600;
  }

  p {
    margin: 0 0 18px;
    color: var(--muted);
    font-size: 12px;
    line-height: 1.75;
  }

  .actions {
    display: flex;
    gap: 8px;
    justify-content: flex-end;
  }

  .ghost {
    padding: 5px 12px;
    border: 1px solid var(--border);
    border-radius: 6px;
    font-size: 11.5px;
    color: var(--muted);
  }

  .danger {
    padding: 5px 12px;
    border-radius: 6px;
    background: var(--danger);
    color: #fff;
    font-size: 11.5px;
  }
</style>
