<script lang="ts">
  import { applyFormat, probeFormat, type FormatAction } from '../runtime/format.ts'
  import { settings } from '../runtime/settings.svelte.ts'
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
  <!-- 格式按钮挤在一起时可以横向滚动，字体下拉框固定在最右边，永远点得到 -->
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

  <select
    class="font"
    aria-label="正文字体"
    value={settings.value.body_font}
    onchange={(e) => settings.setBodyFont(e.currentTarget.value)}
  >
    {#each settings.allFonts as font (font)}
      <option value={font}>{font}</option>
    {/each}
  </select>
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

  /* 字体下拉框固定在右侧：左边全是「怎么排」，右边是「用多大、用哪个字体」 */
  .font {
    flex: none;
    /* 窗口最窄 + 侧栏最宽时编辑区只剩 ~380px，下拉框跟着收一点，别把按钮挤没了 */
    max-width: clamp(110px, 24vw, 148px);
    height: 22px;
    padding: 0 4px;
    border: 1px solid var(--border-soft);
    border-radius: 5px;
    background: transparent;
    color: var(--muted);
    font-size: 11px;
    font-family: var(--font-body);
    cursor: pointer;
    text-overflow: ellipsis;
  }

  .font:hover {
    border-color: var(--border);
    color: var(--fg);
  }
</style>
