<script lang="ts">
  import { settings } from '../runtime/settings.svelte.ts'
  import { workspace } from '../runtime/workspace.svelte.ts'
  import LlmSection from './LlmSection.svelte'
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
      <span class="lbl">日记目录</span>
      <span class="path">{settings.value.root_dir ?? '未选择'}</span>
      <button class="act" onclick={pickRoot} disabled={busy}>
        {busy ? '选择中…' : '更换'}
      </button>
    </section>

    <section class="col">
      <!-- 正文字体与等宽字体并排：它们是同一件事（「日记排版」）的两个侧面 -->
      <div class="row fonts">
        <span>字体</span>
        <label class="pair">
          <span>正文</span>
          <select
            value={settings.value.body_font}
            onchange={(e) => settings.patch({ body_font: e.currentTarget.value })}
          >
            {#each settings.allFonts as font (font)}
              <option value={font}>{font}</option>
            {/each}
          </select>
        </label>
        <label class="pair">
          <span>等宽</span>
          <select
            value={settings.value.code_font}
            onchange={(e) => settings.patch({ code_font: e.currentTarget.value })}
          >
            {#each ['SF Mono', 'Menlo', 'Monaco', 'Courier New', ...settings.allFonts] as font (font)}
              <option value={font}>{font}</option>
            {/each}
          </select>
        </label>
      </div>

      <div class="row">
        <span>字号</span>
        <span class="num">第 {settings.fontLevel} 级 · {settings.fontPx}px</span>
      </div>

      <p class="note">
        字号分 5 级（第 3 级是默认的 16px），用编辑器上方格式栏的 A- / A+ 调整；标题按「正文 +2 / +4
        / +6 / +8 / +10」跟着走。侧栏与附件栏不跟随。 字体只列本机已安装的中文字体。
      </p>
    </section>

    <LlmSection />

    <MaintenanceSection />

    <footer>
      设置与历史版本在 <code>~/.viviDiary/</code>，不进云盘；全文索引在 Application
      Support（可随时重建）。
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

  .fonts {
    align-items: center;
  }

  .pair {
    display: flex;
    align-items: center;
    gap: 6px;
    flex: 1;
    min-width: 0;
    font-size: 11.5px;
    color: var(--faint);
  }

  .pair > span {
    flex: none;
  }

  .pair select {
    min-width: 0;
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

  .num {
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
