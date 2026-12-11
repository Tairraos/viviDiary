<script lang="ts">
  import * as versionsApi from '../service/versions.ts'
  import { toasts } from '../runtime/toasts.svelte.ts'
  import { workspace } from '../runtime/workspace.svelte.ts'
  import { formatBytes, formatDateTime } from '../types/date.ts'
  import { toAppError } from '../types/models.ts'

  async function togglePin(id: number, pinned: boolean) {
    try {
      await versionsApi.pin(id, !pinned)
      workspace.versions = await versionsApi.list(workspace.activeId ?? '')
    } catch (e) {
      toasts.error(toAppError(e).message)
    }
  }
</script>

<div
  class="backdrop"
  role="presentation"
  onclick={(e) => {
    if (e.target === e.currentTarget) workspace.versionsOpen = false
  }}
>
  <div class="panel" role="dialog" aria-modal="true" tabindex="-1">
    <header>
      <h3>历史版本</h3>
      <span class="hint">完整快照，同一内容只存一份</span>
      <button class="close" onclick={() => (workspace.versionsOpen = false)}>×</button>
    </header>

    {#if workspace.versions.length === 0}
      <p class="empty">还没有版本。编辑停顿 5 分钟、切换日记或关窗时会自动生成。</p>
    {:else}
      <ul>
        {#each workspace.versions as v (v.id)}
          <li>
            <div class="when">
              {formatDateTime(v.created)}
              {#if v.pinned}<span class="pin-tag">永久</span>{/if}
            </div>
            <div class="size">{formatBytes(v.bytes)}</div>
            <button class="ghost" onclick={() => togglePin(v.id, v.pinned)}>
              {v.pinned ? '取消永久' : '标记永久'}
            </button>
            <button class="restore" onclick={() => workspace.restore(v.id)}>恢复</button>
          </li>
        {/each}
      </ul>
    {/if}

    <footer>恢复前会自动为当前内容拍一张快照，所以恢复本身也可以撤回。</footer>
  </div>
</div>

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    background: rgba(20, 20, 20, 0.4);
    display: grid;
    place-items: center;
    z-index: 45;
  }

  .panel {
    width: min(560px, 88vw);
    max-height: 74vh;
    display: flex;
    flex-direction: column;
    background: var(--panel);
    border: 1px solid var(--border);
    border-radius: 12px;
    box-shadow: var(--shadow);
    overflow: hidden;
  }

  header {
    display: flex;
    align-items: baseline;
    gap: 10px;
    padding: 14px 18px 12px;
    border-bottom: 1px solid var(--border-soft);
  }

  h3 {
    margin: 0;
    font-size: 13.5px;
    font-weight: 600;
  }

  .hint {
    color: var(--faint);
    font-size: 11px;
  }

  .close {
    margin-left: auto;
    width: 22px;
    height: 22px;
    border-radius: 5px;
    color: var(--muted);
    font-size: 15px;
    line-height: 1;
  }

  .close:hover {
    background: var(--hover);
  }

  ul {
    margin: 0;
    padding: 4px 0;
    overflow-y: auto;
    list-style: none;
  }

  li {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 9px 18px;
    border-bottom: 1px solid var(--border-soft);
    font-size: 12px;
  }

  li:last-child {
    border-bottom: none;
  }

  .when {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .pin-tag {
    padding: 0 5px;
    border-radius: 3px;
    background: var(--accent-soft);
    color: var(--accent);
    font-size: 9.5px;
  }

  .size {
    color: var(--faint);
    font-size: 10.5px;
  }

  .ghost {
    margin-left: auto;
    padding: 2px 8px;
    border-radius: 5px;
    color: var(--muted);
    font-size: 11px;
  }

  .ghost:hover {
    background: var(--hover);
  }

  .restore {
    padding: 3px 10px;
    border-radius: 5px;
    background: var(--accent);
    color: #fff;
    font-size: 11px;
  }

  .empty {
    margin: 0;
    padding: 26px 18px;
    color: var(--faint);
    font-size: 11.5px;
    line-height: 1.8;
  }

  footer {
    padding: 10px 18px;
    border-top: 1px solid var(--border-soft);
    color: var(--faint);
    font-size: 10.5px;
  }
</style>
