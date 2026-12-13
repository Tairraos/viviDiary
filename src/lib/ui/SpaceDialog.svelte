<script lang="ts">
  import { onMount } from 'svelte'
  import * as importer from '../service/import.ts'
  import { settings } from '../runtime/settings.svelte.ts'
  import { toasts } from '../runtime/toasts.svelte.ts'
  import { workspace } from '../runtime/workspace.svelte.ts'
  import { formatBytes } from '../types/date.ts'
  import { toAppError, type ImportReport, type SpaceReport } from '../types/models.ts'

  /**
   * 空间管理：看一眼占了多少，再把别处的日记搬进来。
   *
   * 导入是**只读源文件夹**的：不移动、不删除、不重命名任何原始文件，
   * 所以这里不需要「确定要导入吗」的二次确认——最坏情况是多进来几篇，删掉即可。
   */
  let space = $state<SpaceReport | null>(null)
  let report = $state<ImportReport | null>(null)
  let busy = $state(false)
  let error = $state('')

  async function refresh() {
    try {
      space = await importer.spaceReport()
    } catch (e) {
      error = toAppError(e).message
    }
  }

  onMount(() => {
    void refresh()
  })

  async function runImport() {
    if (busy) return
    error = ''
    try {
      const dir = await importer.pickFolder()
      if (!dir) return
      busy = true
      const out = await importer.importFolder(dir)
      report = out
      await workspace.refresh()
      await refresh()
      toasts.ok(
        out.entries + out.attachments > 0
          ? `导入 ${out.entries} 篇日记、${out.attachments} 个附件`
          : '没有可导入的新内容',
      )
    } catch (e) {
      error = toAppError(e).message
    } finally {
      busy = false
    }
  }
</script>

<div
  class="backdrop"
  role="presentation"
  onclick={(e) => {
    if (e.target === e.currentTarget) settings.spaceOpen = false
  }}
>
  <div class="panel" role="dialog" aria-modal="true" tabindex="-1">
    <header>
      <h3>空间管理</h3>
      <button class="close" onclick={() => (settings.spaceOpen = false)}>×</button>
    </header>

    <section class="col">
      <div class="line">
        <span class="k">日记</span>
        <span class="v">{space ? `${space.entries} 篇` : '读取中…'}</span>
      </div>
      <div class="line">
        <span class="k">附件</span>
        <span class="v">{space ? `${space.attachments} 个 · ${formatBytes(space.attachment_bytes)}` : '—'}</span>
      </div>
      <div class="line">
        <span class="k">本地版本</span>
        <span class="v">{space ? `${space.version_count} 份 · ${formatBytes(space.version_bytes)}` : '—'}</span>
      </div>
      <div class="line">
        <span class="k">回收站 / 索引</span>
        <span class="v">
          {space ? `${formatBytes(space.trash_bytes)} / ${formatBytes(space.index_bytes)}` : '—'}
        </span>
      </div>
      <p class="note">
        日记与附件在你选的日记目录里；本地版本在 <code>~/.viviDiary/versions</code>（不进云盘）；索引可随时重建。
      </p>
    </section>

    <section class="col">
      <div class="row">
        <button class="act" disabled={busy} onclick={runImport}>
          {busy ? '导入中…' : '导入日记…'}
        </button>
        <span class="hint">选一个文件夹，递归读取里面的 md / txt / jpg / png / mp4</span>
      </div>
      <ul class="rules">
        <li>文字：<code>YYYY-MM-DD 标题.md</code> 或 <code>.txt</code>，一篇文件即一篇日记</li>
        <li>媒体：<code>YYYY-MM-DD 序号.jpg</code> / <code>.png</code> / <code>.mp4</code>，按序号排进当天第一篇的附件栏</li>
        <li>源文件夹只读：不移动、不删除、不改名；同一天同标题同正文不会重复导入</li>
      </ul>
      {#if report}
        <div class="result">
          <p class="sum">
            新增 <b>{report.entries}</b> 篇 · 附件 <b>{report.attachments}</b> 个
            {#if report.skipped}· 跳过 <b>{report.skipped}</b> 篇已存在{/if}
            {#if report.ignored}· 忽略 <b>{report.ignored}</b> 个不符合命名的文件{/if}
          </p>
          {#if report.notes.length > 0}
            <ul class="notes">
              {#each report.notes as n (n)}
                <li>{n}</li>
              {/each}
            </ul>
          {/if}
        </div>
      {/if}
      {#if error}
        <p class="bad">{error}</p>
      {/if}
    </section>
  </div>
</div>

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    background: rgba(20, 20, 20, 0.4);
    display: grid;
    place-items: center;
    z-index: 48;
  }

  .panel {
    width: min(600px, 90vw);
    max-height: 82vh;
    overflow-y: auto;
    background: var(--panel);
    border: 1px solid var(--border);
    border-radius: 12px;
    box-shadow: var(--shadow);
  }

  header {
    display: flex;
    align-items: center;
    padding: 14px 18px 12px;
    border-bottom: 1px solid var(--border-soft);
    position: sticky;
    top: 0;
    background: var(--panel);
  }

  h3 {
    margin: 0;
    font-size: 13.5px;
    font-weight: 600;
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

  .col {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 14px 18px;
    border-bottom: 1px solid var(--border-soft);
  }

  .col:last-child {
    border-bottom: none;
  }

  .line {
    display: flex;
    align-items: baseline;
    gap: 10px;
    font-size: 12px;
  }

  .k {
    width: 88px;
    flex: none;
    color: var(--faint);
  }

  .v {
    color: var(--fg);
    font-family: var(--font-code);
    font-size: 11.5px;
  }

  .row {
    display: flex;
    align-items: center;
    gap: 10px;
  }

  .act {
    flex: none;
    padding: 5px 12px;
    border: 1px solid var(--border);
    border-radius: 6px;
    font-size: 11.5px;
    color: var(--muted);
    background: var(--bg);
  }

  .act:hover:not(:disabled) {
    border-color: var(--accent);
    color: var(--accent);
  }

  .hint {
    font-size: 11px;
    color: var(--faint);
  }

  .rules {
    margin: 0;
    padding-left: 18px;
    font-size: 11px;
    line-height: 1.75;
    color: var(--faint);
  }

  .result {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 9px 11px;
    border: 1px solid var(--border-soft);
    border-radius: 8px;
    background: var(--bg);
  }

  .sum {
    margin: 0;
    font-size: 11.5px;
    color: var(--fg);
  }

  .sum b {
    font-family: var(--font-code);
    font-weight: 600;
  }

  .notes {
    margin: 0;
    padding-left: 16px;
    font-size: 11px;
    line-height: 1.7;
    color: var(--faint);
  }

  .bad {
    margin: 0;
    font-size: 11px;
    line-height: 1.6;
    color: var(--danger);
  }

  .note {
    margin: 0;
    color: var(--faint);
    font-size: 11px;
    line-height: 1.7;
  }

  code {
    font-family: var(--font-code);
    font-size: 0.94em;
  }
</style>
