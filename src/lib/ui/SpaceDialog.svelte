<script lang="ts">
  import { onMount } from 'svelte'
  import * as importer from '../service/import.ts'
  import { settings } from '../runtime/settings.svelte.ts'
  import { toasts } from '../runtime/toasts.svelte.ts'
  import { workspace } from '../runtime/workspace.svelte.ts'
  import { formatBytes } from '../types/date.ts'
  import { toAppError, type ImportReport, type SpaceReport } from '../types/models.ts'
  import ImportSummary from './ImportSummary.svelte'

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
  /** 勾上才给「只有日期没标题」的文件调 LLM 起标题；没配 LLM 时这个框不可勾 */
  let autoTitle = $state(false)
  const llmReady = $derived(settings.llmReady)

  // 配置可能在弹层开着时被改掉（比如另一个窗口），没配好就当它从没勾过
  $effect(() => {
    if (!llmReady) autoTitle = false
  })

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
      const out = await importer.importFolder(dir, autoTitle)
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
        <span class="v">
          {space ? `${space.attachments} 个 · ${formatBytes(space.attachment_bytes)}` : '—'}
        </span>
      </div>
      <div class="line">
        <span class="k">本地版本</span>
        <span class="v">
          {space ? `${space.version_count} 份 · ${formatBytes(space.version_bytes)}` : '—'}
        </span>
      </div>
      <div class="line">
        <span class="k">回收站 / 索引</span>
        <span class="v">
          {space ? `${formatBytes(space.trash_bytes)} / ${formatBytes(space.index_bytes)}` : '—'}
        </span>
      </div>
      <p class="note">
        日记与附件在你选的日记目录里；本地版本在 <code>
          ~/.viviDiary/versions
        </code>（不进云盘）；索引可随时重建。
      </p>
    </section>

    <section class="col">
      <div class="row">
        <button class="act" disabled={busy} onclick={runImport}>
          {busy ? '导入中…' : '导入日记…'}
        </button>
        <span class="hint">选一个文件夹，递归读取里面的 md / txt / jpg / png / mp4</span>
      </div>

      <!-- 只有日期没标题的文件平时会被跳过；勾上这里就让 LLM 给它们起一个 -->
      <label class="check" class:off={!llmReady}>
        <input type="checkbox" bind:checked={autoTitle} disabled={!llmReady || busy} />
        <span class="name">自动生成标题</span>
        <span class="sub">
          {llmReady
            ? '文件名只有日期、没有标题的，导入时调 LLM 起一个（正文会发给你配置的接口）'
            : '要先在设置里配好 LLM 才能勾'}
        </span>
      </label>
      <ImportSummary {report} />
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

  .check {
    display: flex;
    align-items: center;
    gap: 7px;
    font-size: 11.5px;
    color: var(--muted);
    cursor: pointer;
    user-select: none;
  }

  .check input {
    width: 13px;
    height: 13px;
    margin: 0;
    accent-color: var(--accent);
    flex: none;
  }

  .check .sub {
    font-size: 11px;
    color: var(--faint);
  }

  .check.off {
    cursor: not-allowed;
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
