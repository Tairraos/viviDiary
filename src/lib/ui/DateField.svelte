<script lang="ts">
  import { workspace } from '../runtime/workspace.svelte.ts'

  /**
   * 这篇日记的日期。
   *
   * 草稿没有日期，框里就空着——空着本身就是提醒：日期没定就不落盘。
   * 改这个输入框等于给这篇日记换日期（后端连文件、附件、历史一起搬）。
   */
  const date = $derived(workspace.active?.date ?? '')
</script>

<input
  class="date"
  class:unknown={!date}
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

<style>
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

  /* 日期未知 = 这篇还不会保存，比普通状态更要紧 */
  .unknown {
    color: var(--danger);
  }
</style>
