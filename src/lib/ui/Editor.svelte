<script lang="ts">
  import { charCount } from '../service/entries.ts'
  import { imageFilesFrom } from '../service/media.ts'
  import { history } from '../runtime/history.svelte.ts'
  import { toasts } from '../runtime/toasts.svelte.ts'
  import { workspace } from '../runtime/workspace.svelte.ts'
  import { formatDateTime } from '../types/date.ts'
  import AttachmentBar from './AttachmentBar.svelte'
  import Lightbox from './Lightbox.svelte'
  import MilkdownEditor from './MilkdownEditor.svelte'
  import SourceEditor from './SourceEditor.svelte'
  import VersionPanel from './VersionPanel.svelte'

  let lightbox = $state<number | null>(null)

  const entry = $derived(workspace.active)
  const assets = $derived(entry?.attachments ?? [])
  const chars = $derived(charCount(workspace.body))
  const mode = $derived(workspace.mode)
  const editorKey = $derived(`${workspace.activeId}:${mode}`)

  const saveState = $derived(
    workspace.saving
      ? '保存中…'
      : workspace.dirty
        ? '未保存'
        : workspace.lastSaved
          ? `已保存 ${formatDateTime(workspace.lastSaved).slice(11)}`
          : '',
  )

  /** 粘贴图片转附件，绝不进正文（需求 §5 / 验收 V7） */
  function onpaste(e: ClipboardEvent) {
    const images = imageFilesFrom(e.clipboardData)
    if (images.length === 0) return
    e.preventDefault()
    e.stopPropagation()
    void workspace.attachBlobs(images)
    toasts.ok('图片已转成附件')
  }

  function toggleMode() {
    workspace.mode = mode === 'wysiwyg' ? 'source' : 'wysiwyg'
  }

  function onBodyChange(md: string) {
    workspace.setBody(md)
  }
</script>

{#if !entry}
  <div class="placeholder">
    <p>从左侧选一篇日记，或点「＋ 今天」新建。</p>
    <p class="sub">所有内容都会以纯 Markdown 文件写进你选的目录。</p>
  </div>
{:else}
  <div class="pane" role="presentation" {onpaste}>
    <header>
      <input
        class="title"
        type="text"
        placeholder="给今天起个标题…"
        value={workspace.title}
        oninput={(e) => workspace.setTitle(e.currentTarget.value)}
        spellcheck="false"
      />
      <div class="tools">
        <button onclick={toggleMode} title="切换 所见即所得 / 源码 (Cmd+E)">
          {mode === 'wysiwyg' ? '源码' : '所见即所得'}
        </button>
        <!-- 有历史才出现：没历史时显示一个点不动的图标只会让人以为坏了 -->
        {#if history.hasAny}
          <button
            class="icon"
            onclick={() => workspace.activeId && history.openPanel(workspace.activeId)}
            title="历史版本（{history.local.length} 个本地快照 / {history.cloud
              .length} 个云端周版本）"
            aria-label="历史版本"
          >
            <svg viewBox="0 0 16 16" width="14" height="14" aria-hidden="true">
              <path
                d="M8 2.4a5.6 5.6 0 1 1-5.2 3.6"
                fill="none"
                stroke="currentColor"
                stroke-width="1.4"
                stroke-linecap="round"
              />
              <path
                d="M2.3 2.5v3.5h3.5"
                fill="none"
                stroke="currentColor"
                stroke-width="1.4"
                stroke-linecap="round"
                stroke-linejoin="round"
              />
              <path
                d="M8 5v3.4l2.3 1.3"
                fill="none"
                stroke="currentColor"
                stroke-width="1.4"
                stroke-linecap="round"
              />
            </svg>
          </button>
        {/if}
        <button onclick={() => workspace.deleteCurrent()} title="移入回收站">删除</button>
      </div>
    </header>

    <div class="body" class:wysiwyg={mode === 'wysiwyg'}>
      {#if mode === 'wysiwyg'}
        <MilkdownEditor key={editorKey} value={workspace.body} onchange={onBodyChange} />
      {:else}
        <SourceEditor value={workspace.body} onchange={onBodyChange} />
      {/if}
    </div>

    <AttachmentBar
      attachments={assets}
      assetsDir={workspace.assetsDir}
      onopen={(i) => (lightbox = i)}
      onremove={(file) => workspace.removeAttachment(file)}
      onreorder={(order) => workspace.reorderAttachments(order)}
      onpick={() => workspace.attachPick()}
    />

    <footer>
      <span>{chars} 字</span>
      <span class:dirty={workspace.dirty}>{saveState}</span>
      <span>{assets.length} 个附件</span>
      <span class="id">{entry.id}</span>
    </footer>
  </div>

  {#if lightbox !== null}
    <Lightbox
      attachments={assets}
      assetsDir={workspace.assetsDir}
      bind:index={lightbox}
      onclose={() => (lightbox = null)}
    />
  {/if}

  {#if history.open}
    <VersionPanel />
  {/if}
{/if}

<style>
  .pane {
    flex: 1;
    min-width: 0;
    height: 100%;
    display: flex;
    flex-direction: column;
    padding: 0 28px;
    background: var(--panel);
  }

  header {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 14px 0 10px;
    border-bottom: 1px solid var(--border-soft);
  }

  .title {
    flex: 1;
    min-width: 0;
    border: none;
    outline: none;
    background: transparent;
    font-size: 1.24rem;
    font-weight: 600;
    letter-spacing: 0.01em;
  }

  .title::placeholder {
    color: var(--faint);
    font-weight: 400;
  }

  .tools {
    display: flex;
    gap: 4px;
  }

  .tools button {
    padding: 3px 9px;
    border-radius: 5px;
    border: 1px solid transparent;
    color: var(--muted);
    font-size: 11.5px;
  }

  .tools button:hover {
    border-color: var(--border);
    color: var(--fg);
  }

  .tools .icon {
    display: inline-grid;
    place-items: center;
    width: 24px;
    height: 22px;
    padding: 0;
    color: var(--muted);
  }

  .tools .icon:hover {
    color: var(--accent);
  }

  .body {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
    overflow-y: auto;
  }

  .body.wysiwyg {
    overflow-y: hidden;
  }

  footer {
    display: flex;
    gap: 14px;
    padding: 7px 0 9px;
    border-top: 1px solid var(--border-soft);
    color: var(--faint);
    font-size: 10.5px;
  }

  footer .dirty {
    color: var(--accent);
  }

  .id {
    margin-left: auto;
    font-family: var(--font-code);
  }

  .placeholder {
    flex: 1;
    display: grid;
    place-content: center;
    justify-items: center;
    gap: 6px;
    color: var(--muted);
    background: var(--panel);
  }

  .placeholder .sub {
    margin: 0;
    color: var(--faint);
    font-size: 12px;
  }
</style>
