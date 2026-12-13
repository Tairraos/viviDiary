<script lang="ts">
  import * as ai from '../service/ai.ts'
  import { settings } from '../runtime/settings.svelte.ts'
  import { toAppError } from '../types/models.ts'

  /**
   * 配置期的两个按钮。
   *
   * 为什么不直接信任用户填的地址：少写 `/v1` 太常见了（DeepSeek 就是 `https://api.deepseek.com`），
   * 而后端会依次试「原样」「补 `/v1`」，成功就把**那个**地址回传，这里写回输入框——
   * 用户不用自己去猜是哪一段缺了。
   */
  type Busy = '' | 'models' | 'test'
  let busy = $state<Busy>('')
  let models = $state<string[]>([])
  let hint = $state<{ ok: boolean; text: string } | null>(null)

  const ready = $derived(settings.llmReady)

  function fail(e: unknown) {
    hint = { ok: false, text: toAppError(e).message }
  }

  /** 地址被后端修好了就写回输入框，并说明改了什么 */
  function adoptBaseUrl(next: string): boolean {
    if (next === settings.value.llm_base_url) return false
    void settings.patch({ llm_base_url: next })
    return true
  }

  async function getModels() {
    if (busy) return
    const { llm_base_url, llm_api_key } = settings.value
    if (!llm_base_url.trim() || !llm_api_key.trim()) {
      hint = { ok: false, text: '先填接口地址和密钥，再去取模型' }
      return
    }
    busy = 'models'
    hint = null
    try {
      const list = await ai.fetchModels(llm_base_url, llm_api_key)
      models = list.models
      const fixed = adoptBaseUrl(list.base_url)
      const picked = settings.value.llm_model
      const autoPick = !picked.trim() && list.models.length > 0
      if (autoPick) void settings.patch({ llm_model: list.models[0] })
      hint = {
        ok: true,
        text: `拿到 ${list.models.length} 个模型${fixed ? `；地址补全为 ${list.base_url}` : ''}${
          autoPick ? `；已先选 ${list.models[0]}` : ''
        }`,
      }
    } catch (e) {
      fail(e)
    } finally {
      busy = ''
    }
  }

  async function testConn() {
    if (busy) return
    const { llm_base_url, llm_api_key, llm_model } = settings.value
    if (!llm_base_url.trim() || !llm_api_key.trim() || !llm_model.trim()) {
      hint = { ok: false, text: '三项都填好才能测连通' }
      return
    }
    busy = 'test'
    hint = null
    try {
      const out = await ai.testLlm(llm_base_url, llm_api_key, llm_model)
      const fixed = adoptBaseUrl(out.base_url)
      hint = {
        ok: true,
        text: `连通正常 · ${out.elapsed_ms}ms${fixed ? ` · 地址补全为 ${out.base_url}` : ''}${
          out.sample ? ` · 模型回：${out.sample}` : ''
        }`,
      }
    } catch (e) {
      fail(e)
    } finally {
      busy = ''
    }
  }
</script>

<section class="col">
  <div class="head">
    <span>LLM 配置</span>
    <span class="state" class:on={ready}>
      {ready ? '已配置 · 格式栏右侧出现魔术棒' : '三项都填好才会出现魔术棒'}
    </span>
  </div>

  <div class="row two">
    <label class="field">
      <span>接口地址</span>
      <input
        type="text"
        placeholder="https://api.deepseek.com"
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
  </div>

  <div class="row model-row">
    <label class="field model">
      <span>模型</span>
      <input
        type="text"
        list="llm-models"
        placeholder="deepseek-chat / gpt-4o-mini"
        value={settings.value.llm_model}
        onchange={(e) => settings.patch({ llm_model: e.currentTarget.value })}
        spellcheck="false"
      />
      <datalist id="llm-models">
        {#each models as m (m)}
          <option value={m}></option>
        {/each}
      </datalist>
    </label>
    <button class="act" disabled={busy !== ''} onclick={getModels}>
      {busy === 'models' ? '获取中…' : '获取模型'}
    </button>
    <button class="act" disabled={busy !== ''} onclick={testConn}>
      {busy === 'test' ? '测试中…' : '测试连通'}
    </button>
  </div>

  {#if hint}
    <p class="hint" class:bad={!hint.ok}>{hint.text}</p>
  {/if}

  <p class="note">
    兼容 OpenAI 的 <code>/chat/completions</code>；地址少写 <code>/v1</code> 会自动补上并写回。
    测连通会真发一次请求：「写一首 3
    行中文小诗，以雨天为题材」——太短的提示词会被不少服务的风控挡成假失败。 只发正文（最多 4000
    字），密钥存在本机 <code>~/.viviDiary/settings.json</code>（权限 600），不进云盘。
  </p>
</section>

<style>
  .col {
    display: flex;
    flex-direction: column;
    gap: 9px;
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

  .row {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  /* 接口地址与密钥各占一半：它们总是一起改 */
  .two > .field {
    flex: 1 1 0;
    min-width: 0;
  }

  .field {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 12px;
    color: var(--muted);
  }

  .field > span {
    flex: none;
    width: 56px;
  }

  /* 模型输入框本身占半行（标签 56px 也算在里面），右边留给两个按钮 */
  .model {
    flex: 0 0 calc(58% - 4px);
    min-width: 0;
  }

  input {
    flex: 1;
    min-width: 0;
    padding: 5px 7px;
    border: 1px solid var(--border);
    border-radius: 6px;
    background: var(--bg);
    color: var(--fg);
    font-family: var(--font-code);
    font-size: 11.5px;
  }

  input:focus {
    outline: none;
    border-color: var(--accent);
  }

  .act {
    flex: none;
    padding: 5px 11px;
    border: 1px solid var(--border);
    border-radius: 6px;
    font-size: 11.5px;
    color: var(--muted);
    background: var(--bg);
  }

  .act:hover:not(:disabled) {
    border-color: var(--accent);
    color: var(--accent);
  }

  .act:disabled {
    color: var(--faint);
  }

  .hint {
    margin: 0;
    font-size: 11px;
    line-height: 1.6;
    color: var(--ok);
  }

  .hint.bad {
    color: var(--danger);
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
