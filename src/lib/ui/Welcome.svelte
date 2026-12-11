<script lang="ts">
  import { settings } from '../runtime/settings.svelte.ts'
  import { workspace } from '../runtime/workspace.svelte.ts'

  let busy = $state(false)

  async function choose() {
    busy = true
    const ok = await settings.pickRoot()
    busy = false
    if (ok && settings.hasRoot) await workspace.refresh()
  }
</script>

<main>
  <!-- 没选目录时也没有标题栏，这 40px 就是唯一能拖动窗口的地方 -->
  <div class="drag" data-tauri-drag-region></div>
  <div class="card">
    <h1>viviDiary</h1>
    <p class="lead">
      日记以纯 Markdown 文件存在你选定的目录里。选一个 <strong>iCloud 云盘</strong>下的文件夹，
      同步就交给系统；应用只读写本地文件，不联网、不上传任何数据。
    </p>
    <button class="pick" onclick={choose} disabled={busy}>
      {busy ? '正在等待选择…' : '选择日记根目录'}
    </button>
    <ul class="notes">
      <li>
        目录内会创建 <code>entries/</code>、<code>_trash/</code>、<code>_backup/</code>、<code>
          _history/
        </code> 四个子目录
      </li>
      <li>设置存在 <code>~/.viviDiary/</code>；索引与版本库在 Application Support，都不进云盘</li>
      <li>随时可以在设置里更换根目录</li>
    </ul>
  </div>
</main>

<style>
  .drag {
    position: fixed;
    inset: 0 0 auto;
    height: 40px;
  }

  main {
    height: 100%;
    display: grid;
    place-items: center;
    padding: 40px;
  }

  .card {
    max-width: 560px;
    padding: 36px 38px;
    border: 1px solid var(--border);
    border-radius: 14px;
    background: var(--panel);
  }

  h1 {
    margin: 0 0 12px;
    font-size: 1.45rem;
    font-weight: 600;
    letter-spacing: 0.01em;
  }

  .lead {
    margin: 0 0 24px;
    color: var(--muted);
    line-height: 1.75;
  }

  .pick {
    padding: 9px 18px;
    border-radius: 8px;
    background: var(--accent);
    color: var(--on-accent);
    font-size: 13px;
    font-weight: 500;
  }

  .pick:disabled {
    opacity: 0.6;
  }

  .notes {
    margin: 26px 0 0;
    padding-left: 18px;
    color: var(--faint);
    font-size: 12.5px;
    line-height: 1.9;
  }

  code {
    font-family: var(--font-code);
    font-size: 0.92em;
  }
</style>
