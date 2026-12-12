<script lang="ts">
  import banner from '../../assets/banner@2x.png'
  import { APP_VERSION_LABEL } from '../config/version.ts'
</script>

<!--
  窗口顶部 40px 整条都是拖动区（macOS 用 Overlay 标题栏，红绿灯浮在左侧留白上）。
  deep：点空白、点 logo 都能拖。这里不放文字也不放图标——要点的东西都在左下角。
-->
<div class="topbar" data-tauri-drag-region="deep"></div>

<div class="brand" data-tauri-drag-region="deep">
  <img
    class="banner"
    src={banner}
    alt="viviDiary"
    width="160"
    draggable="false"
    data-tauri-drag-region
  />
  <span class="ver" title="当前版本">{APP_VERSION_LABEL}</span>
</div>

<style>
  .topbar {
    height: 40px;
  }

  .brand {
    display: flex;
    align-items: flex-start;
    gap: 8px;
    /* 左边多留 10px：banner 往右站一点，别贴着侧栏边缘 */
    padding: 0 12px 12px 22px;
  }

  .banner {
    display: block;
    flex: 0 1 auto;
    width: 160px;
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
