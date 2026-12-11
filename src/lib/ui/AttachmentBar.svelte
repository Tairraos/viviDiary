<script lang="ts">
  import { assetUrl } from '../repo/ipc.ts'
  import type { Attachment } from '../types/models'
  import { formatBytes } from '../types/date'
  import Icon from './Icon.svelte'

  interface Props {
    attachments: Attachment[]
    assetsDir: string
    onopen: (index: number) => void
    onremove: (file: string) => void
    onreorder: (order: string[]) => void
    onpick: () => void
  }

  let { attachments, assetsDir, onopen, onremove, onreorder, onpick }: Props = $props()

  let dragFrom = $state<number | null>(null)
  let dragOver = $state<number | null>(null)

  function onDrop(target: number) {
    const from = dragFrom
    dragFrom = null
    dragOver = null
    if (from === null || from === target) return
    const names = attachments.map((a) => a.file)
    const [moved] = names.splice(from, 1)
    names.splice(target, 0, moved)
    onreorder(names)
  }
</script>

<section class="bar">
  <header>
    <span class="title">附件</span>
    <span class="count">{attachments.length}</span>
    <button class="add" onclick={onpick} title="从本地选择图片或视频">
      <Icon name="plus" size={13} />
      添加
    </button>
  </header>

  {#if attachments.length === 0}
    <p class="tip">可直接粘贴截图，或把图片 / 视频拖进窗口。图片会自动压到长边 ≤1920 的 JPEG。</p>
  {:else}
    <div class="grid">
      {#each attachments as a, i (a.file)}
        <figure
          class="cell"
          class:dragover={dragOver === i}
          draggable="true"
          ondragstart={() => (dragFrom = i)}
          ondragover={(e) => {
            e.preventDefault()
            dragOver = i
          }}
          ondragleave={() => (dragOver = null)}
          ondrop={(e) => {
            e.preventDefault()
            onDrop(i)
          }}
          ondragend={() => {
            dragFrom = null
            dragOver = null
          }}
        >
          <button class="thumb" onclick={() => onopen(i)} title={a.file}>
            {#if a.kind === 'image'}
              <img src={assetUrl(assetsDir, a.file)} alt={a.file} loading="lazy" />
            {:else}
              <!-- svelte-ignore a11y_media_has_caption -->
              <!-- 用户自带的录像，没有字幕轨可加 -->
              <video src={assetUrl(assetsDir, a.file)} preload="metadata"></video>
              <span class="play">▶</span>
            {/if}
          </button>
          <button class="del" onclick={() => onremove(a.file)} title="移入回收站">×</button>
          <figcaption>
            {#if a.width && a.height}<span>{a.width}×{a.height}</span>{/if}
            {#if a.size}<span>{formatBytes(a.size)}</span>{/if}
          </figcaption>
        </figure>
      {/each}
    </div>
  {/if}
</section>

<style>
  .bar {
    border-top: 1px solid var(--border-soft);
    padding: 10px 0 14px;
    background: var(--panel);
  }

  header {
    display: flex;
    align-items: center;
    gap: 6px;
    margin-bottom: 8px;
  }

  .title {
    font-size: 11.5px;
    font-weight: 600;
    color: var(--muted);
    letter-spacing: 0.04em;
  }

  .count {
    font-size: 10.5px;
    color: var(--faint);
  }

  .add {
    display: inline-flex;
    align-items: center;
    gap: 3px;
    margin-left: auto;
    padding: 3px 9px;
    border: 1px solid var(--border);
    border-radius: 5px;
    font-size: 11px;
    color: var(--muted);
  }

  .add:hover {
    border-color: var(--accent);
    color: var(--accent);
  }

  .tip {
    margin: 0;
    color: var(--faint);
    font-size: 11px;
    line-height: 1.7;
  }

  .grid {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }

  .cell {
    position: relative;
    margin: 0;
    width: 108px;
  }

  .cell.dragover .thumb {
    outline: 2px dashed var(--accent);
    outline-offset: 1px;
  }

  .thumb {
    display: block;
    width: 108px;
    height: 80px;
    padding: 0;
    border-radius: 6px;
    overflow: hidden;
    background: var(--bg);
    border: 1px solid var(--border);
    position: relative;
  }

  .thumb img,
  .thumb video {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
  }

  .play {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    color: var(--on-accent);
    font-size: 15px;
    text-shadow: 0 1px 4px rgba(0, 0, 0, 0.6);
  }

  .del {
    position: absolute;
    top: -5px;
    right: -5px;
    width: 17px;
    height: 17px;
    border-radius: 50%;
    background: var(--panel);
    border: 1px solid var(--border);
    color: var(--muted);
    font-size: 11px;
    line-height: 1;
    opacity: 0;
    transition: opacity 0.12s ease;
  }

  .cell:hover .del {
    opacity: 1;
  }

  .del:hover {
    color: var(--danger);
    border-color: var(--danger);
  }

  figcaption {
    display: flex;
    gap: 6px;
    margin-top: 3px;
    color: var(--faint);
    font-size: 9.5px;
    overflow: hidden;
    white-space: nowrap;
  }
</style>
