<script lang="ts">
  import * as attach from '../runtime/attachments.ts'
  import { charCount } from '../service/entries.ts'
  import { imageFilesFrom } from '../service/media.ts'
  import { history } from '../runtime/history.svelte.ts'
  import { toasts } from '../runtime/toasts.svelte.ts'
  import { workspace } from '../runtime/workspace.svelte.ts'
  import { formatDateTime } from '../types/date.ts'
  import AttachmentBar from './AttachmentBar.svelte'
  import DateField from './DateField.svelte'
  import FormatToolbar from './FormatToolbar.svelte'
  import Icon from './Icon.svelte'
  import Lightbox from './Lightbox.svelte'
  import MilkdownEditor from './MilkdownEditor.svelte'
  import SourceEditor from './SourceEditor.svelte'
  import VersionPanel from './VersionPanel.svelte'

  let lightbox = $state<number | null>(null)

  const entry = $derived(workspace.active)
  const assets = $derived(entry?.attachments ?? [])
  const chars = $derived(charCount(workspace.body))
  const mode = $derived(workspace.mode)
  /** 草稿还没有 id，用序号换 key：连开两张草稿时编辑器才会真的重来 */
  const editorKey = $derived(`${workspace.activeId ?? `draft-${workspace.draftSeq}`}:${mode}`)

  const saveState = $derived(
    workspace.draft
      ? '日期未知 · 不会保存'
      : workspace.saving
        ? '保存中…'
        : workspace.dirty
          ? '未保存'
          : workspace.lastSaved
            ? `已保存 ${formatDateTime(workspace.lastSaved).slice(11)}`
            : '',
  )

  /** 粘贴图片转附件，绝不进正文（需求 §5 / 验收 V7）；草稿没有目录可放，先提醒设日期 */
  function onpaste(e: ClipboardEvent) {
    const images = imageFilesFrom(e.clipboardData)
    if (images.length === 0) return
    e.preventDefault()
    e.stopPropagation()
    if (workspace.draft) {
      toasts.warn('先在标题行右侧定下日期，才能加附件')
      return
    }
    void attach.attachBlobs(workspace, images)
    toasts.ok('图片已转成附件')
  }

  function toggleMode() {
    workspace.mode = mode === 'wysiwyg' ? 'source' : 'wysiwyg'
  }

  function onBodyChange(md: string) {
    workspace.setBody(md)
  }

  /**
   * 编辑区失去焦点就先落一次盘（需求 §9：失焦或 60 秒保存）。
   * 点工具栏按钮、点附件栏都会经过这里——脏着才写，代价就是一次原子写。
   */
  function onBodyBlur() {
    workspace.flushNow()
  }
</script>

{#if !workspace.editing}
  <div class="placeholder">
    {#if workspace.missingDate}
      <p>{workspace.missingDate} 没有日记</p>
      <p class="sub">点左下角「新写日记」写一篇，再把标题行右侧的日期改成这一天。</p>
    {:else}
      <p>点左下角「新写日记」开始写。</p>
      <p class="sub">所有内容都会以纯 Markdown 文件写进你选的目录。</p>
    {/if}
  </div>
{:else}
  <div class="pane" role="presentation" {onpaste}>
    <!--
      deep：整条 40px 都能拖动窗口（点空白、点两侧留白都算）。
      Tauri 的 drag.js 会先看命中的元素——input / button 这类可点元素没带这个属性就直接
      拦住拖动，所以标题输入框照样能点进去编辑、选词，不会变成拖窗口。
    -->
    <header class="titlebar" data-tauri-drag-region="deep">
      <input
        class="title"
        type="text"
        placeholder={workspace.draft ? '给这篇起个标题…' : '给今天起个标题…'}
        value={workspace.title}
        oninput={(e) => workspace.setTitle(e.currentTarget.value)}
        spellcheck="false"
      />
      <div class="tools">
        <DateField />
        <!-- 有历史才出现：没历史时显示一个点不动的图标只会让人以为坏了 -->
        {#if history.hasAny && workspace.activeId}
          <button
            class="tbtn"
            onclick={() => workspace.activeId && history.openPanel(workspace.activeId)}
            title="历史版本（{history.local.length} 个本地快照 / {history.cloud
              .length} 个云端周版本）"
            aria-label="历史版本"
          >
            <Icon name="rotate-ccw" size={15} />
          </button>
        {/if}
        <button
          class="tbtn"
          onclick={toggleMode}
          title="切换 所见即所得 / 源码 (Cmd+E)"
          aria-label="切换编辑模式"
        >
          <Icon name={mode === 'wysiwyg' ? 'file-code-2' : 'pen-line'} size={15} />
        </button>
        <!-- 草稿还没落盘，没有可删的东西 -->
        {#if workspace.activeId}
          <button
            class="tbtn"
            onclick={() => workspace.deleteCurrent()}
            title="移入回收站"
            aria-label="删除日记"
          >
            <Icon name="trash-2" size={15} />
          </button>
        {/if}
      </div>
    </header>

    <FormatToolbar />

    <div class="body" class:wysiwyg={mode === 'wysiwyg'} onfocusout={onBodyBlur}>
      {#if mode === 'wysiwyg'}
        <MilkdownEditor key={editorKey} value={workspace.body} onchange={onBodyChange} />
      {:else}
        <SourceEditor value={workspace.body} onchange={onBodyChange} />
      {/if}
    </div>

    <!-- 草稿还没有 id，也就没有附件目录，先把附件栏收起来 -->
    {#if !workspace.draft}
      <AttachmentBar
        attachments={assets}
        assetsDir={workspace.assetsDir}
        onopen={(i) => (lightbox = i)}
        onremove={(file) => attach.removeAttachment(workspace, file)}
        onreorder={(order) => attach.reorder(workspace, order)}
        onpick={() => attach.attachPick(workspace)}
      />
    {/if}

    <footer>
      <span>{chars} 字</span>
      <span class:dirty={workspace.dirty && !workspace.draft} class:warn={workspace.draft}>
        {saveState}
      </span>
      {#if !workspace.draft}
        <span>{assets.length} 个附件</span>
      {/if}
      <span class="id">{workspace.activeId ?? '未设日期'}</span>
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

  /* 顶部这一行同时是窗口拖动区：标题输入框不带动效属性，点它就能直接编辑/选词 */
  .titlebar {
    display: flex;
    align-items: center;
    gap: 10px;
    height: 40px;
  }

  /* 标题栏字号固定为「3 级字号下的 H5」= 18px：它是界面的一部分，
     不跟着正文字号缩放，否则放大正文时标题会先撞到窗口边 */
  .title {
    flex: 1;
    min-width: 0;
    border: none;
    outline: none;
    background: transparent;
    font-size: 18px;
    font-weight: 600;
    letter-spacing: 0.01em;
  }

  .title::placeholder {
    color: var(--faint);
    font-weight: 400;
  }

  .tools {
    display: flex;
    gap: 2px;
  }

  .tbtn {
    display: grid;
    place-items: center;
    width: 28px;
    height: 26px;
    border-radius: 6px;
    color: var(--muted);
  }

  .tbtn:hover {
    background: var(--hover);
    color: var(--fg);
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

  /* 日期未知是「这篇还不会保存」，比普通的未保存更要紧 */
  footer .warn {
    color: var(--danger);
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
