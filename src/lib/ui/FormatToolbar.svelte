<script lang="ts">
  import { applyFormat, probeFormat, type FormatAction } from '../runtime/format.ts'
  import { settings } from '../runtime/settings.svelte.ts'
  import { workspace } from '../runtime/workspace.svelte.ts'
  import Icon from './Icon.svelte'

  interface Item {
    action: FormatAction
    icon: string
    title: string
  }

  const GROUPS: Item[][] = [
    [
      { action: 'paragraph', icon: 'pilcrow', title: '正文' },
      { action: 'h1', icon: 'heading-1', title: '一级标题' },
      { action: 'h2', icon: 'heading-2', title: '二级标题' },
      { action: 'h3', icon: 'heading-3', title: '三级标题' },
      { action: 'h4', icon: 'heading-4', title: '四级标题' },
      { action: 'h5', icon: 'heading-5', title: '五级标题' },
    ],
    [
      { action: 'bold', icon: 'bold', title: '加粗 (Cmd+B)' },
      { action: 'italic', icon: 'italic', title: '斜体 (Cmd+I)' },
      { action: 'underline', icon: 'underline', title: '下划线' },
      { action: 'strike', icon: 'strikethrough', title: '删除线' },
    ],
    [
      { action: 'quote', icon: 'quote', title: '引用' },
      { action: 'ul', icon: 'list', title: '无序列表' },
      { action: 'ol', icon: 'list-ordered', title: '有序列表' },
      { action: 'hr', icon: 'minus', title: '分隔线' },
    ],
  ]

  let active = $state<FormatAction[]>([])

  /** 配好 LLM 才有魔术棒；没配时这里什么都不出现 */
  const ai = $derived(settings.llmReady)

  /**
   * 选区变了就重算高亮。
   *
   * 用 `selectionchange` 而不是监听编辑器事件：两种编辑器都能触发它，
   * 而我们只关心「按钮该不该亮」这一件事，没必要把编辑器状态往外搬。
   */
  $effect(() => {
    const sync = () => (active = probeFormat())
    document.addEventListener('selectionchange', sync)
    sync()
    return () => document.removeEventListener('selectionchange', sync)
  })

  /** 按下就 preventDefault：否则点按钮会先让编辑器失焦，选区没了，格式也就落空了 */
  function onmousedown(e: MouseEvent) {
    e.preventDefault()
  }
</script>

<div class="bar" role="toolbar" aria-label="格式">
  <!-- 窗口很窄时按钮横向滚动，不挤压图标 -->
  <div class="tools">
    {#each GROUPS as group, gi (gi)}
      {#if gi > 0}<span class="sep"></span>{/if}
      {#each group as item (item.action)}
        <button
          class="btn"
          class:on={active.includes(item.action)}
          title={item.title}
          aria-label={item.title}
          aria-pressed={active.includes(item.action)}
          {onmousedown}
          onclick={() => applyFormat(item.action)}
        >
          <Icon name={item.icon} size={15} />
        </button>
      {/each}
    {/each}

    <span class="sep"></span>
    <button
      class="btn"
      title="字体缩小"
      aria-label="字体缩小"
      disabled={!settings.canShrink}
      {onmousedown}
      onclick={() => settings.shrinkFont()}
    >
      <Icon name="font-smaller" size={15} />
    </button>
    <button
      class="btn"
      title="字体放大"
      aria-label="字体放大"
      disabled={!settings.canEnlarge}
      {onmousedown}
      onclick={() => settings.enlargeFont()}
    >
      <Icon name="font-larger" size={15} />
    </button>
  </div>

  <!-- 魔术棒固定在最右边，不跟着工具栏横向滚动：配了 LLM 就该一眼看到 -->
  {#if ai}
    <button
      class="ai"
      title="用 AI 给这篇起个标题（发出当前正文）"
      aria-label="AI 起标题"
      disabled={workspace.aiBusy}
      {onmousedown}
      onclick={() => workspace.suggestTitle()}
    >
      <Icon name="wand-sparkles" size={15} />
    </button>
  {/if}
</div>

<style>
  .bar {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 3px 0 5px;
    border-bottom: 1px solid var(--border-soft);
  }

  .tools {
    display: flex;
    align-items: center;
    gap: 1px;
    flex: 1 1 auto;
    min-width: 0;
    overflow-x: auto;
    scrollbar-width: none;
  }

  .tools::-webkit-scrollbar {
    display: none;
  }

  .btn {
    display: grid;
    place-items: center;
    flex: none;
    width: 26px;
    height: 24px;
    border-radius: 5px;
    color: var(--muted);
  }

  .btn:hover {
    background: var(--hover);
    color: var(--fg);
  }

  .btn.on {
    background: var(--active);
    color: var(--fg);
  }

  .sep {
    width: 1px;
    height: 14px;
    margin: 0 5px;
    background: var(--border);
  }

  .ai {
    display: grid;
    place-items: center;
    flex: none;
    width: 26px;
    height: 24px;
    margin-left: 4px;
    border-radius: 5px;
    color: var(--muted);
  }

  .ai:hover:not(:disabled) {
    background: var(--hover);
    color: var(--fg);
  }
</style>
