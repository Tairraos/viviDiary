<script lang="ts">
  import { history } from '../runtime/history.svelte.ts'
  import { workspace } from '../runtime/workspace.svelte.ts'
  import { formatBytes, formatDateTime } from '../types/date.ts'

  const id = $derived(workspace.activeId ?? '')

  const previewText = $derived(history.preview ? history.preview.text.slice(0, 4000) : '')

  async function restoreLocal(versionId: number) {
    const entry = await history.restoreLocal(versionId)
    if (entry) await workspace.applyRestored(entry)
  }

  async function restoreCloud(week: string) {
    if (!id) return
    const entry = await history.restoreCloud(id, week)
    if (entry) await workspace.applyRestored(entry)
  }
</script>

<div
  class="backdrop"
  role="presentation"
  onclick={(e) => {
    if (e.target === e.currentTarget) history.close()
  }}
>
  <div class="panel" role="dialog" aria-modal="true" tabindex="-1">
    <header>
      <h3>历史</h3>
      <span class="hint">恢复前会自动备份当前内容，恢复本身可撤回</span>
      <button class="close" onclick={() => history.close()}>×</button>
    </header>

    <div class="scroll">
      <section>
        <h4>云端周版本 <span class="tag">跟着 iCloud 同步</span></h4>
        {#if history.cloud.length === 0}
          <p class="empty">还没有云端历史。同一周内只留最后一次内容，最多保留 3 周。</p>
        {:else}
          <ul>
            {#each history.cloud as v (v.week)}
              <li class:on={history.preview?.week === v.week}>
                <div class="when">{v.week}</div>
                <div class="size">{formatBytes(v.size)}</div>
                <button class="ghost" onclick={() => history.previewCloud(id, v.week)}>
                  {history.preview?.week === v.week ? '收起' : '预览'}
                </button>
                <button class="restore" onclick={() => restoreCloud(v.week)}>回退</button>
              </li>
            {/each}
          </ul>
        {/if}
      </section>

      <section>
        <h4>本地快照 <span class="tag">只在这台机器</span></h4>
        {#if history.local.length === 0}
          <p class="empty">
            还没有本地快照。编辑中每 2 分钟、切换日记或关窗时会自动生成，一小时内只留最新。
          </p>
        {:else}
          <ul>
            {#each history.local as v (v.id)}
              <li>
                <div class="when">
                  {formatDateTime(v.created)}
                  {#if v.pinned}<span class="pin-tag">永久</span>{/if}
                </div>
                <div class="size">{formatBytes(v.bytes)}</div>
                <button class="ghost" onclick={() => history.pin(id, v.id, v.pinned)}>
                  {v.pinned ? '取消永久' : '标记永久'}
                </button>
                <button class="restore" onclick={() => restoreLocal(v.id)}>回退</button>
              </li>
            {/each}
          </ul>
        {/if}
      </section>

      {#if history.preview}
        <section class="preview">
          <h4>{history.preview.week} 的内容</h4>
          <pre>{previewText}</pre>
        </section>
      {/if}
    </div>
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
    width: min(620px, 90vw);
    max-height: 76vh;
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

  h4 {
    margin: 0;
    padding: 12px 18px 6px;
    font-size: 11.5px;
    font-weight: 600;
    color: var(--muted);
  }

  .tag {
    margin-left: 6px;
    color: var(--faint);
    font-weight: 400;
    font-size: 10px;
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

  .scroll {
    overflow-y: auto;
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 8px 18px;
    border-bottom: 1px solid var(--border-soft);
    font-size: 12px;
  }

  li.on {
    background: var(--hover);
  }

  .when {
    display: flex;
    align-items: center;
    gap: 6px;
    font-variant-numeric: tabular-nums;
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
    color: var(--on-accent);
    font-size: 11px;
  }

  .empty {
    margin: 0;
    padding: 4px 18px 12px;
    color: var(--faint);
    font-size: 11.5px;
    line-height: 1.8;
  }

  .preview pre {
    margin: 0 18px 14px;
    padding: 10px 12px;
    max-height: 220px;
    overflow: auto;
    border: 1px solid var(--border-soft);
    border-radius: 8px;
    background: var(--bg);
    color: var(--muted);
    font-family: var(--font-code);
    font-size: 11px;
    line-height: 1.6;
    white-space: pre-wrap;
    word-break: break-word;
  }
</style>
