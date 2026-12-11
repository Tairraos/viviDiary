<script lang="ts">
  import { assetUrl } from '../repo/ipc.ts'
  import type { Attachment } from '../types/models'

  interface Props {
    attachments: Attachment[]
    assetsDir: string
    index: number
    onclose: () => void
  }

  let { attachments, assetsDir, index = $bindable(), onclose }: Props = $props()

  const current = $derived(attachments[index])

  function step(delta: number) {
    const next = index + delta
    if (next < 0 || next >= attachments.length) return
    index = next
  }

  function onkeydown(e: KeyboardEvent) {
    if (e.key === 'Escape') onclose()
    else if (e.key === 'ArrowLeft') step(-1)
    else if (e.key === 'ArrowRight') step(1)
    else return
    e.preventDefault()
  }
</script>

<svelte:window {onkeydown} />

<div
  class="backdrop"
  role="presentation"
  onclick={(e) => {
    if (e.target === e.currentTarget) onclose()
  }}
>
  <div class="stage" role="dialog" aria-modal="true" tabindex="-1">
    <button class="close" onclick={onclose} title="关闭 (Esc)">×</button>
    {#if attachments.length > 1}
      <button class="nav prev" onclick={() => step(-1)} disabled={index === 0} title="上一张">
        ‹
      </button>
      <button
        class="nav next"
        onclick={() => step(1)}
        disabled={index === attachments.length - 1}
        title="下一张"
      >
        ›
      </button>
    {/if}

    {#if current}
      <figure>
        {#if current.kind === 'image'}
          <img src={assetUrl(assetsDir, current.file)} alt={current.file} />
        {:else}
          <!-- svelte-ignore a11y_media_has_caption -->
          <!-- 用户自己的录像，不存在字幕轨 -->
          <video src={assetUrl(assetsDir, current.file)} controls autoplay></video>
        {/if}
        <figcaption>
          <span>{index + 1} / {attachments.length}</span>
          <span>{current.file}</span>
          {#if current.width && current.height}
            <span>{current.width}×{current.height}</span>
          {/if}
        </figcaption>
      </figure>
    {/if}
  </div>
</div>

<style>
  .stage {
    display: contents;
  }

  .backdrop {
    position: fixed;
    inset: 0;
    z-index: 50;
    background: rgba(12, 12, 12, 0.82);
    backdrop-filter: blur(6px);
    display: grid;
    place-items: center;
    padding: 48px 64px;
  }

  figure {
    margin: 0;
    max-width: 100%;
    max-height: 100%;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 10px;
  }

  img,
  video {
    max-width: 100%;
    max-height: calc(100vh - 150px);
    object-fit: contain;
    border-radius: 6px;
    box-shadow: 0 18px 60px rgba(0, 0, 0, 0.55);
  }

  figcaption {
    display: flex;
    gap: 14px;
    color: rgba(255, 255, 255, 0.62);
    font-size: 11.5px;
  }

  .close {
    position: absolute;
    top: 14px;
    right: 16px;
    width: 30px;
    height: 30px;
    border-radius: 50%;
    color: #fff;
    font-size: 19px;
    line-height: 1;
    background: rgba(255, 255, 255, 0.1);
  }

  .close:hover {
    background: rgba(255, 255, 255, 0.2);
  }

  .nav {
    position: absolute;
    top: 50%;
    transform: translateY(-50%);
    width: 42px;
    height: 42px;
    border-radius: 50%;
    color: #fff;
    font-size: 24px;
    line-height: 1;
    background: rgba(255, 255, 255, 0.08);
  }

  .nav:hover:not(:disabled) {
    background: rgba(255, 255, 255, 0.18);
  }

  .prev {
    left: 14px;
  }

  .next {
    right: 14px;
  }
</style>
