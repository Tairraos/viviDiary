<script lang="ts">
  import { onMount } from 'svelte'
  import * as versionsApi from '../service/versions.ts'
  import { pending } from '../runtime/pending.svelte.ts'
  import { toasts } from '../runtime/toasts.svelte.ts'
  import { workspace } from '../runtime/workspace.svelte.ts'
  import { toAppError } from '../types/models.ts'

  let busy = $state('')

  // 打开设置面板时顺手刷一次未下载数量，菜单项的亮/灰也跟着校正
  onMount(() => {
    void pending.refresh()
  })

  async function run(label: string, fn: () => Promise<string>) {
    busy = label
    try {
      toasts.ok(await fn())
    } catch (e) {
      toasts.error(toAppError(e).message)
    } finally {
      busy = ''
    }
  }

  async function downloadAll() {
    await pending.refresh()
    if (pending.count === 0) {
      toasts.ok('云端文件都已在本地')
      return
    }
    await pending.download()
  }
</script>

<section class="col">
  <div class="row">
    <span>维护</span>
    <span class="count">{pending.summary}</span>
  </div>
  <div class="actions">
    <button class="act" disabled={!!busy || pending.busy} onclick={downloadAll}>
      日记全量下载
    </button>
    <button
      class="act"
      disabled={!!busy}
      onclick={() =>
        run('rebuild', async () => {
          const n = await versionsApi.rebuild()
          await workspace.refresh()
          return `索引已重建，共 ${n} 篇`
        })}
    >
      重建索引
    </button>
    <button
      class="act"
      disabled={!!busy}
      onclick={() =>
        run('archive', async () => {
          const p = await versionsApi.archiveNow()
          return p ? '已生成本周归档' : '本周归档已存在'
        })}
    >
      立即归档本周
    </button>
    <button
      class="act"
      disabled={!!busy}
      onclick={() =>
        run('trash', async () => {
          const n = await versionsApi.purgeTrash(30)
          return `已清理 ${n} 个 30 天前的回收站项目`
        })}
    >
      清理回收站
    </button>
  </div>
  <p class="note">
    重建索引不影响日记本体——源数据永远是 <code>entries/</code> 下的 <code>.md</code> 文件。
  </p>
</section>

<style>
  section {
    display: flex;
    flex-direction: column;
    align-items: stretch;
    gap: 10px;
    padding: 14px 18px;
    border-bottom: 1px solid var(--border-soft);
  }

  .row {
    display: flex;
    align-items: baseline;
    gap: 8px;
    font-size: 12px;
    color: var(--muted);
  }

  .count {
    color: var(--faint);
    font-size: 10.5px;
  }

  .actions {
    display: flex;
    gap: 8px;
    flex-wrap: wrap;
  }

  .act {
    padding: 4px 11px;
    border: 1px solid var(--border);
    border-radius: 6px;
    font-size: 11.5px;
    color: var(--muted);
  }

  .act:hover:not(:disabled) {
    border-color: var(--accent);
    color: var(--accent);
  }

  .note {
    margin: 0;
    color: var(--faint);
    font-size: 10.5px;
    line-height: 1.7;
  }

  code {
    font-family: var(--font-code);
    font-size: 0.94em;
  }
</style>
