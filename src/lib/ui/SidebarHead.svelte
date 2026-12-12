<script lang="ts">
  import banner from '../../assets/banner@2x.png'
  import { APP_VERSION_LABEL } from '../config/version.ts'
  import { workspace } from '../runtime/workspace.svelte.ts'
</script>

<!--
  窗口顶部 40px 是拖动区（macOS 用 Overlay 标题栏，红绿灯浮在左侧留白上）。
  deep：整条 40px 里点空白、点 logo 都能拖。所以这里只放一个不可点的篇数，
  真正要点的图标都挪到了左下角。
-->
<div class="topbar" data-tauri-drag-region="deep">
  <span class="stat" title="日记总篇数">{workspace.entries.length} 篇</span>
</div>

<div class="brand" data-tauri-drag-region="deep">
  <img
    class="banner"
    src={banner}
    alt="viviDiary"
    width="200"
    draggable="false"
    data-tauri-drag-region
  />
  <span class="ver" title="当前版本">{APP_VERSION_LABEL}</span>
</div>

<style>
  .topbar {
    height: 40px;
    display: flex;
    align-items: center;
    justify-content: flex-end;
    /* 左侧让给 macOS 红绿灯 */
    padding: 0 12px 0 78px;
  }

  .stat {
    color: var(--faint);
    font-size: 10.5px;
    user-select: none;
    cursor: default;
  }

  .brand {
    display: flex;
    align-items: flex-start;
    gap: 8px;
    padding: 0 12px 12px;
  }

  .banner {
    display: block;
    flex: 0 1 auto;
    width: 200px;
    max-width: 100%;
    height: auto;
    user-select: none;
    -webkit-user-drag: none;
  }

  /* 版本号贴在 banner 行的右上角：小、灰、不可选中，拖动窗口时不会被选中 */
  .ver {
    flex: none;
    margin-top: 2px;
    font-family: var(--font-code);
    font-size: 9.5px;
    color: var(--faint);
    letter-spacing: 0.02em;
    user-select: none;
    cursor: default;
  }
</style>
