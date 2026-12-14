<script lang="ts">
  import { onMount } from 'svelte'
  import { lock } from '../runtime/lock.svelte.ts'
  import Icon from './Icon.svelte'

  /**
   * 锁屏页。
   *
   * 它替代整个界面（不是盖一层遮罩）：锁着的时候侧栏与编辑器都不挂载，
   * DOM 里没有日记内容。挂载后立刻主动弹一次系统面板——用户双击 App 之后
   * 期待的就是「直接刷指纹」，多按一次按钮是多余的一步。
   */
  let { onunlocked }: { onunlocked: () => void } = $props()

  async function attempt() {
    if (await lock.unlock()) onunlocked()
  }

  onMount(() => {
    void attempt()
  })
</script>

<div class="gate" role="dialog" aria-modal="true" aria-label="viviDiary 已锁定">
  <div class="inner">
    <div class="badge"><Icon name="lock" size={20} /></div>
    <h1>viviDiary 已锁定</h1>
    <p class="hint">
      {lock.busy ? '正在等待 Touch ID…' : '解锁之后才会读取你的日记'}
    </p>

    <button class="act" disabled={lock.busy} onclick={attempt}>
      {lock.busy ? '等待确认…' : '解锁'}
    </button>

    {#if lock.error}
      <p class="bad">{lock.error}</p>
    {/if}

    <p class="note">指纹不过时，可以点系统面板上的「输入密码」，用这台 Mac 的登录密码解锁。</p>
  </div>
</div>

<style>
  .gate {
    height: 100%;
    display: grid;
    place-items: center;
    background: var(--bg);
  }

  .inner {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 10px;
    padding: 0 32px 24px;
    text-align: center;
  }

  .badge {
    display: grid;
    place-items: center;
    width: 44px;
    height: 44px;
    margin-bottom: 2px;
    border: 1px solid var(--border);
    border-radius: 12px;
    color: var(--muted);
  }

  h1 {
    margin: 0;
    font-size: 15px;
    font-weight: 600;
  }

  .hint {
    margin: 0;
    font-size: 11.5px;
    color: var(--faint);
  }

  .act {
    margin-top: 4px;
    padding: 6px 18px;
    border-radius: 6px;
    background: var(--action-bg);
    color: var(--action-fg);
    font-size: 12px;
  }

  .act:hover:not(:disabled) {
    background: var(--action-bg-hover);
  }

  .act:disabled {
    opacity: 0.6;
  }

  .bad {
    margin: 0;
    font-size: 11.5px;
    color: var(--danger);
  }

  .note {
    margin: 6px 0 0;
    max-width: 300px;
    font-size: 10.5px;
    line-height: 1.7;
    color: var(--faint);
  }
</style>
