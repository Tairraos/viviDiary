<script lang="ts">
  import type { ImportReport } from '../types/models.ts'

  /**
   * 导入的「约定」与「结果」。
   *
   * 从空间管理弹层里拆出来（0.1.15：弹层 345 行撞上 300 的无条件上限）：
   * 一个说的是「文件名该怎么写」，一个说的是「这批文件怎么了」，本来也是独立的两块。
   */
  let { report }: { report: ImportReport | null } = $props()
</script>

<ul class="rules">
  <li>文字：<code>YYYY-MM-DD 标题.md</code> 或 <code>.txt</code>，一篇文件即一篇日记</li>
  <li>
    媒体：<code>YYYY-MM-DD 序号.jpg</code> / <code>.png</code> /
    <code>.mp4</code>，按序号排进当天第一篇的附件栏
  </li>
  <li>源文件夹只读：不移动、不删除、不改名；同一天同标题同正文不会重复导入</li>
</ul>

{#if report}
  <div class="result">
    <p class="sum">
      新增 <b>{report.entries}</b> 篇 · 附件 <b>{report.attachments}</b> 个
      {#if report.titled}· LLM 起标题 <b>{report.titled}</b> 篇{/if}
      {#if report.skipped}· 跳过 <b>{report.skipped}</b> 篇已存在{/if}
      {#if report.untitled}· 无标题跳过 <b>{report.untitled}</b> 个{/if}
      {#if report.ignored}· 忽略 <b>{report.ignored}</b> 个不符合命名的文件{/if}
    </p>
    {#if report.notes.length > 0}
      <ul class="notes">
        {#each report.notes as n (n)}
          <li>{n}</li>
        {/each}
      </ul>
    {/if}
  </div>
{/if}

<style>
  .rules {
    margin: 0;
    padding-left: 18px;
    font-size: 11px;
    line-height: 1.75;
    color: var(--faint);
  }

  .result {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 9px 11px;
    border: 1px solid var(--border-soft);
    border-radius: 8px;
    background: var(--bg);
  }

  .sum {
    margin: 0;
    font-size: 11.5px;
    color: var(--fg);
  }

  .sum b {
    font-family: var(--font-code);
    font-weight: 600;
  }

  .notes {
    margin: 0;
    padding-left: 16px;
    font-size: 11px;
    line-height: 1.7;
    color: var(--faint);
  }

  code {
    font-family: var(--font-code);
    font-size: 0.94em;
  }
</style>
