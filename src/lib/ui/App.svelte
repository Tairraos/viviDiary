<script lang="ts">
  const stack = ['Tauri 2', 'Svelte 5', 'Rust']
</script>

<main>
  <h1>viviDiary</h1>
  <p class="sub">骨架就绪。侧栏三视图与编辑器将在阶段 B 落地。</p>
  <ul>
    {#each stack as item (item)}
      <li>{item}</li>
    {/each}
  </ul>
  <p class="hint">若能看到本页，说明 Vite → Tauri 的构建链路已通。</p>
</main>

<style>
  main {
    padding: 48px 56px;
    max-width: 640px;
  }

  h1 {
    margin: 0 0 8px;
    font-size: 1.6rem;
    font-weight: 600;
  }

  .sub {
    margin: 0 0 24px;
    color: var(--muted);
  }

  ul {
    margin: 0 0 24px;
    padding-left: 20px;
  }

  li {
    margin: 4px 0;
  }

  .hint {
    margin: 0;
    padding-top: 16px;
    border-top: 1px solid var(--border);
    color: var(--muted);
    font-size: 0.875rem;
  }
</style>
