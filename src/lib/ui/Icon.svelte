<script lang="ts">
  import { ICON_PATHS } from './icon-paths.ts'

  interface Props {
    /** icon-paths.ts 里的键名（Lucide 图标名） */
    name: string
    size?: number
    /** 有 label 时作为无障碍名称，否则视为装饰性图标 */
    label?: string
  }

  let { name, size = 16, label = '' }: Props = $props()

  const markup = $derived(ICON_PATHS[name] ?? '')
</script>

<!-- 内容来自 icon-paths.ts 的构建期常量，不含任何外部输入 -->
<svg
  viewBox="0 0 24 24"
  width={size}
  height={size}
  role={label ? 'img' : undefined}
  aria-hidden={label ? undefined : 'true'}
  aria-label={label || undefined}
  class="icon"
>
  {#if label}<title>{label}</title>{/if}
  <!-- eslint-disable-next-line svelte/no-at-html-tags -->
  {@html markup}
</svg>

<style>
  .icon {
    display: block;
    flex: none;
    overflow: visible;
  }
</style>
