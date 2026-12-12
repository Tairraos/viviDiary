<script lang="ts">
  import { settings } from '../runtime/settings.svelte.ts'
</script>

<section class="col">
  <div class="head">
    <span>AI 标题</span>
    <span class="state" class:on={settings.llmReady}>
      {settings.llmReady ? '已配置 · 格式栏右侧出现魔术棒' : '三项都填好才会出现魔术棒'}
    </span>
  </div>

  <label class="field">
    <span>接口地址</span>
    <input
      type="text"
      placeholder="https://api.openai.com/v1"
      value={settings.value.llm_base_url}
      onchange={(e) => settings.patch({ llm_base_url: e.currentTarget.value })}
      spellcheck="false"
    />
  </label>

  <label class="field">
    <span>密钥</span>
    <input
      type="password"
      placeholder="sk-…"
      value={settings.value.llm_api_key}
      onchange={(e) => settings.patch({ llm_api_key: e.currentTarget.value })}
      spellcheck="false"
    />
  </label>

  <label class="field">
    <span>模型</span>
    <input
      type="text"
      placeholder="gpt-4o-mini / deepseek-chat"
      value={settings.value.llm_model}
      onchange={(e) => settings.patch({ llm_model: e.currentTarget.value })}
      spellcheck="false"
    />
  </label>

  <p class="note">
    兼容 OpenAI 的 <code>/chat/completions</code>。只发正文（最多 4000 字），不发标题、附件与路径；
    密钥存在本机 <code>~/.viviDiary/settings.json</code>（权限 600），不进云盘。
  </p>
</section>

<style>
  .col {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 14px 18px;
    border-bottom: 1px solid var(--border-soft);
  }

  .head {
    display: flex;
    align-items: baseline;
    gap: 10px;
    font-size: 12px;
    color: var(--muted);
  }

  .state {
    margin-left: auto;
    font-size: 10.5px;
    color: var(--faint);
  }

  .state.on {
    color: var(--ok);
  }

  .field {
    display: flex;
    align-items: center;
    gap: 10px;
    font-size: 12px;
    color: var(--muted);
  }

  .field > span {
    width: 72px;
    flex: 0 0 72px;
  }

  input {
    flex: 1;
    min-width: 0;
    padding: 4px 6px;
    border: 1px solid var(--border);
    border-radius: 5px;
    background: var(--bg);
    color: var(--fg);
    font-family: var(--font-code);
    font-size: 11.5px;
  }

  input:focus {
    outline: none;
    border-color: var(--accent);
  }

  .note {
    margin: 0;
    color: var(--faint);
    font-size: 11px;
    line-height: 1.7;
  }

  code {
    font-family: var(--font-code);
    font-size: 0.94em;
  }
</style>
