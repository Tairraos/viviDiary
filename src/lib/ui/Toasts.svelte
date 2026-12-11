<script lang="ts">
  import { toasts } from '../runtime/toasts.svelte.ts'
</script>

<div class="stack" role="status" aria-live="polite">
  {#each toasts.items as t (t.id)}
    <button class="toast {t.kind}" onclick={() => toasts.dismiss(t.id)} title="点击关闭">
      {t.text}
    </button>
  {/each}
</div>

<style>
  .stack {
    position: fixed;
    right: 18px;
    bottom: 18px;
    display: flex;
    flex-direction: column;
    gap: 8px;
    z-index: 60;
    pointer-events: none;
  }

  .toast {
    pointer-events: auto;
    max-width: 360px;
    padding: 9px 14px;
    border-radius: 8px;
    border: 1px solid var(--border);
    background: var(--panel);
    box-shadow: var(--shadow);
    font-size: 12.5px;
    line-height: 1.5;
    text-align: left;
    color: var(--fg);
    animation: rise 0.16s ease-out;
  }

  .toast.ok {
    border-color: var(--ok);
    color: var(--ok);
  }

  .toast.warn {
    border-color: var(--accent);
    color: var(--accent);
  }

  .toast.error {
    border-color: var(--danger);
    color: var(--danger);
  }

  @keyframes rise {
    from {
      opacity: 0;
      transform: translateY(6px);
    }
  }
</style>
