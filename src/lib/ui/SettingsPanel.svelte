<script lang="ts">
  import { MAX_BASE_SIZE, MIN_BASE_SIZE } from '../config/constants.ts'
  import { settings } from '../runtime/settings.svelte.ts'
  import { workspace } from '../runtime/workspace.svelte.ts'
  import MaintenanceSection from './MaintenanceSection.svelte'

  let busy = $state(false)

  async function pickRoot() {
    busy = true
    const ok = await settings.pickRoot()
    busy = false
    if (ok) await workspace.refresh()
  }
</script>

<div
  class="backdrop"
  role="presentation"
  onclick={(e) => {
    if (e.target === e.currentTarget) settings.panelOpen = false
  }}
>
  <div class="panel" role="dialog" aria-modal="true" tabindex="-1">
    <header>
      <h3>设置</h3>
      <button class="close" onclick={() => (settings.panelOpen = false)}>×</button>
    </header>

    <section>
      <span class="lbl">根目录</span>
      <span class="path">{settings.value.root_dir ?? '未选择'}</span>
      <button class="act" onclick={pickRoot} disabled={busy}>
        {busy ? '选择中…' : '更换'}
      </button>
    </section>

    <section class="col">
      <div class="row">
        <span>配色</span>
        <div class="seg">
          <button
            class:on={settings.value.theme === 'light'}
            onclick={() => settings.setTheme('light')}
          >
            亮色
          </button>
          <button
            class:on={settings.value.theme === 'dark'}
            onclick={() => settings.setTheme('dark')}
          >
            暗色
          </button>
        </div>
      </div>

      <div class="row">
        <span>正文字体</span>
        <select
          value={settings.value.body_font}
          onchange={(e) => settings.patch({ body_font: e.currentTarget.value })}
        >
          {#each settings.allFonts as font (font)}
            <option value={font}>{font}</option>
          {/each}
        </select>
      </div>

      <div class="row">
        <span>等宽字体</span>
        <select
          value={settings.value.code_font}
          onchange={(e) => settings.patch({ code_font: e.currentTarget.value })}
        >
          {#each ['SF Mono', 'Menlo', 'Monaco', 'Courier New', ...settings.allFonts] as font (font)}
            <option value={font}>{font}</option>
          {/each}
        </select>
      </div>

      <div class="row">
        <span>基准字号</span>
        <input
          type="range"
          min={MIN_BASE_SIZE}
          max={MAX_BASE_SIZE}
          step="1"
          value={settings.value.base_size}
          oninput={(e) => settings.patch({ base_size: Number(e.currentTarget.value) })}
        />
        <span class="num">{settings.value.base_size}px</span>
      </div>

      <p class="note">正文按该字号显示，行高固定 1.65 倍；侧栏与附件栏不跟随。</p>

      <button class="act self" onclick={() => settings.importFont()} disabled={busy}>
        导入字体文件（.ttf / .otf / .woff2）
      </button>
    </section>

    <MaintenanceSection />

    <footer>
      设置存在 <code>~/.viviDiary/settings.json</code>，不进云盘；索引与版本库在 Application
      Support。
    </footer>
  </div>
</div>

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    background: rgba(20, 20, 20, 0.4);
    display: grid;
    place-items: center;
    z-index: 48;
  }

  .panel {
    width: min(600px, 90vw);
    max-height: 82vh;
    overflow-y: auto;
    background: var(--panel);
    border: 1px solid var(--border);
    border-radius: 12px;
    box-shadow: var(--shadow);
  }

  header {
    display: flex;
    align-items: center;
    padding: 14px 18px 12px;
    border-bottom: 1px solid var(--border-soft);
    position: sticky;
    top: 0;
    background: var(--panel);
  }

  h3 {
    margin: 0;
    font-size: 13.5px;
    font-weight: 600;
  }

  .close {
    margin-left: auto;
    width: 22px;
    height: 22px;
    border-radius: 5px;
    color: var(--muted);
    font-size: 15px;
    line-height: 1;
  }

  .close:hover {
    background: var(--hover);
  }

  section {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 14px 18px;
    border-bottom: 1px solid var(--border-soft);
  }

  section.col {
    flex-direction: column;
    align-items: stretch;
    gap: 10px;
  }

  .lbl,
  .row {
    display: flex;
    align-items: center;
    gap: 10px;
    font-size: 12px;
    color: var(--muted);
  }

  /* 亮/暗切换：两格分段控件，选中态靠明度差而不是靠颜色 */
  .seg {
    display: flex;
    gap: 2px;
    padding: 2px;
    border-radius: 7px;
    background: var(--bg);
  }

  .seg button {
    padding: 3px 10px;
    border-radius: 5px;
    font-size: 11.5px;
    color: var(--muted);
  }

  .seg button.on {
    background: var(--panel);
    color: var(--fg);
    box-shadow: 0 1px 2px rgba(0, 0, 0, 0.1);
  }

  .row > span:first-child {
    width: 72px;
    flex: 0 0 72px;
  }

  .path {
    flex: 1;
    color: var(--fg);
    font-family: var(--font-code);
    font-size: 10.5px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  select {
    flex: 1;
    padding: 4px 6px;
    border: 1px solid var(--border);
    border-radius: 5px;
    background: var(--bg);
    color: var(--fg);
    font-size: 11.5px;
  }

  input[type='range'] {
    flex: 1;
    accent-color: var(--accent);
  }

  .num {
    width: 42px;
    text-align: right;
    font-family: var(--font-code);
    font-size: 10.5px;
    color: var(--faint);
  }

  .note {
    margin: 0;
    color: var(--faint);
    font-size: 11px;
    line-height: 1.7;
  }

  .act {
    padding: 4px 11px;
    border: 1px solid var(--border);
    border-radius: 6px;
    font-size: 11.5px;
    color: var(--muted);
  }

  .act:hover:not(:disabled) {
    border-color: var(--accent);
    color: var(--accent);
  }

  .self {
    align-self: flex-start;
  }

  footer {
    padding: 11px 18px;
    color: var(--faint);
    font-size: 10.5px;
  }

  code {
    font-family: var(--font-code);
    font-size: 0.94em;
  }
</style>
