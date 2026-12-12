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
      { action: 'code', icon: 'code', title: '行内代码' },
    ],
    [
      { action: 'quote', icon: 'quote', title: '引用' },
      { action: 'ul', icon: 'list', title: '无序列表' },
      { action: 'ol', icon: 'list-ordered', title: '有序列表' },
      { action: 'hr', icon: 'minus', title: '分隔线' },
    ],
  ]

  let active = $state<FormatAction[]>([])

  /**
   * 格式栏最右边的日期。
   *
   * 草稿没有日期，这里就空着——空着本身就是提醒：日期没定就不落盘。
   * 改这个输入框等于给这篇日记换日期（后端连文件、附件、历史一起搬）。
   */
  const date = $derived(workspace.active?.date ?? '')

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

  <!-- 日期不参与横向滚动：它是这篇日记的身份，任何时候都该看得见 -->
  <div class="when" class:unknown={!date}>
    <input
      class="date"
      type="date"
      value={date}
      min="2000-01-01"
      max="2100-12-31"
      title={date
        ? '这篇日记的日期——改了会把文件挪到那一天'
        : '日期未知：这篇日记还不会保存，先定个日期'}
      aria-label="日记日期"
      onchange={(e) => workspace.setDate(e.currentTarget.value)}
    />
  </div>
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

  .when {
    flex: none;
    display: flex;
    align-items: center;
    padding-left: 8px;
  }

  /* 原生日期框自带的边框/底色太抢眼，退成「一行小字 + 悬停才出现底色」 */
  .date {
    height: 22px;
    padding: 0 3px;
    border: 1px solid transparent;
    border-radius: 5px;
    background: transparent;
    font-size: 11.5px;
    font-variant-numeric: tabular-nums;
    color: var(--muted);
    outline: none;
    cursor: pointer;
  }

  .date:hover {
    background: var(--hover);
    color: var(--fg);
  }

  .date:focus {
    border-color: var(--border);
    background: var(--bg);
    color: var(--fg);
  }

  .unknown .date {
    color: var(--danger);
  }
</style>
