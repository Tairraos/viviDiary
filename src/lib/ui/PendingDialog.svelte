<script lang="ts">
  import { pending } from '../runtime/pending.svelte.ts'

  /** 只展示前几条：几百个文件时列表本身就成了噪音 */
  const shown = $derived(pending.files.slice(0, 6))
  const rest = $derived(pending.count - shown.length)

  function fileName(path: string): string {
    return path.split('/').pop() ?? path
  }
</script>

<div class="backdrop" role="presentation">
  <div class="dialog" role="alertdialog" aria-modal="true" tabindex="-1">
    <h3>有 {pending.count} 个文件还在 iCloud 上</h3>
    <p>
      这些日记（以及它们的历史备份）在本机只有占位文件，正文还没下载下来。
      现在全部下载一次吗？下载由 iCloud 在后台完成，不下载的文件暂时打不开正文。
    </p>

    <ul>
      {#each shown as path (path)}
        <li>{fileName(path)}</li>
      {/each}
      {#if rest > 0}
        <li class="more">…等共 {pending.count} 个</li>
      {/if}
    </ul>

    <label class="check">
      <input type="checkbox" bind:checked={pending.neverRemind} />
      以后不提醒（仍可在「文件 → 日记全量下载」里手动触发）
    </label>

    <div class="actions">
      <button class="ghost" disabled={pending.busy} onclick={() => pending.dismiss()}>
        稍后再说
      </button>
      <button class="primary" disabled={pending.busy} onclick={() => pending.download()}>
        {pending.busy ? '正在发起…' : '全部下载'}
      </button>
    </div>
  </div>
</div>

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    background: rgba(20, 20, 20, 0.42);
    display: grid;
    place-items: center;
    z-index: 60;
  }

  .dialog {
    width: min(480px, 88vw);
    padding: 22px 24px 18px;
    border-radius: 12px;
    background: var(--panel);
    border: 1px solid var(--border);
    box-shadow: var(--shadow);
  }

  h3 {
    margin: 0 0 10px;
    font-size: 13.5px;
    font-weight: 600;
  }

  p {
    margin: 0 0 12px;
    color: var(--muted);
    font-size: 12px;
    line-height: 1.75;
  }

  ul {
    margin: 0 0 14px;
    padding: 8px 10px;
    max-height: 132px;
    overflow-y: auto;
    list-style: none;
    border: 1px solid var(--border-soft);
    border-radius: 8px;
    background: var(--bg);
    font-family: var(--font-code);
    font-size: 10.5px;
    line-height: 1.8;
    color: var(--faint);
  }

  .more {
    color: var(--muted);
  }

  .check {
    display: flex;
    align-items: center;
    gap: 7px;
    margin-bottom: 16px;
    color: var(--muted);
    font-size: 11.5px;
  }

  .check input {
    width: 13px;
    height: 13px;
    accent-color: var(--accent);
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

  .primary {
    padding: 5px 14px;
    border-radius: 6px;
    background: var(--accent);
    color: var(--on-accent);
    font-size: 11.5px;
  }

  button:disabled {
    opacity: 0.55;
  }
</style>
