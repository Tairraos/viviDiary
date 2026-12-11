<script lang="ts">
  import { Crepe } from '@milkdown/crepe'
  import '@milkdown/crepe/theme/common/style.css'
  import '@milkdown/crepe/theme/frame.css'
  import { untrack } from 'svelte'
  import { registerFormatter } from '../runtime/format.ts'
  import './milkdown-theme.css'
  import { createMilkdownFormatter } from './milkdown-format.ts'
  import { underlineMark, underlineRemark } from './milkdown-underline.ts'
  import { CREPE_FEATURE_CONFIGS, CREPE_FEATURES } from './milkdown-zh.ts'

  interface Props {
    /** 重建键：换日记、切换模式、恢复版本时变化 */
    key: string
    value: string
    onchange: (markdown: string) => void
  }

  let { key, value, onchange }: Props = $props()

  let host: HTMLDivElement
  let crepe: Crepe | null = null
  let failed = $state('')
  /** 程序化写入时不回传，避免把外部更新误判成用户编辑 */
  let silent = false
  let unregister: (() => void) | null = null

  $effect(() => {
    const mountKey = key
    const initial = untrack(() => value)
    void mountKey

    let disposed = false
    void (async () => {
      try {
        const instance = new Crepe({
          root: host,
          defaultValue: initial,
          // 开关与中文文案集中在 milkdown-zh.ts：图片/表格/数学公式都关掉
          features: CREPE_FEATURES,
          featureConfigs: CREPE_FEATURE_CONFIGS,
        })
        instance.on((listener) => {
          listener.markdownUpdated((_ctx, markdown, prev) => {
            if (silent || markdown === prev) return
            onchange(markdown)
          })
        })
        // 下划线要自己带 schema 与序列化规则，必须在 create 之前挂上。
        // $remark 返回的是 [options 上下文, 插件] 这个组合体，两个都得注入——
        // 只传 .plugin 会让插件里 ctx.get(options.key) 找不到 "remarkUnderline" 上下文。
        instance.editor.use([underlineMark, ...underlineRemark])
        await instance.create()
        if (disposed) {
          await instance.destroy()
          return
        }
        crepe = instance
        unregister = registerFormatter(createMilkdownFormatter(instance))
      } catch (e) {
        failed = e instanceof Error ? e.message : String(e)
      }
    })()

    return () => {
      disposed = true
      unregister?.()
      unregister = null
      if (crepe) {
        void crepe.destroy()
        crepe = null
      }
      // 这个 div 的子节点完全归 Crepe 所有，Svelte 不参与管理；
      // 重建时清空可避免 destroy 不彻底导致两份编辑器叠在一起。
      // eslint-disable-next-line svelte/no-dom-manipulating
      host?.replaceChildren()
    }
  })

  /** 供父组件在外部内容变化时同步（例如恢复版本） */
  export function setMarkdown(md: string) {
    if (!crepe) return
    silent = true
    crepe.setMarkdown(md)
    silent = false
  }
</script>

<div class="wrap">
  {#if failed}
    <p class="err">编辑器加载失败：{failed}</p>
  {/if}
  <div bind:this={host} class="host"></div>
</div>

<style>
  .wrap {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
  }

  .host {
    flex: 1;
  }

  .err {
    margin: 12px 0;
    padding: 8px 12px;
    border: 1px solid var(--danger);
    border-radius: 6px;
    color: var(--danger);
    font-size: 12px;
  }
</style>
