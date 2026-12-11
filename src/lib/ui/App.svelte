<script lang="ts">
  import { onDestroy, onMount } from 'svelte'
  import { listenFileDrop } from '../runtime/dragdrop.ts'
  import { listenMenu, type MenuAction } from '../runtime/menu.ts'
  import { pending } from '../runtime/pending.svelte.ts'
  import { settings } from '../runtime/settings.svelte.ts'
  import { revealWindow } from '../runtime/window.ts'
  import { workspace } from '../runtime/workspace.svelte.ts'
  import { todayISO } from '../types/date.ts'
  import Editor from './Editor.svelte'
  import PendingDialog from './PendingDialog.svelte'
  import SettingsPanel from './SettingsPanel.svelte'
  import Sidebar from './Sidebar.svelte'
  import Toasts from './Toasts.svelte'
  import Welcome from './Welcome.svelte'

  let booting = $state(true)
  let stopDrop: (() => void) | null = null
  let stopMenu: (() => void) | null = null

  /**
   * 启动加载最多等这么久就先把界面放出来。
   * 反例：根目录在桌面/文稿下，macOS 首次会弹授权框，后端命令会一直等用户点掉；
   * 这时若死等，界面就永远停在「正在载入…」，用户以为软件坏了。
   */
  const BOOT_TIMEOUT_MS = 4000

  function bootTimeout(ms: number): Promise<'timeout'> {
    return new Promise((resolve) => setTimeout(() => resolve('timeout'), ms))
  }

  onMount(async () => {
    // 窗口以 visible:false 启动，等首屏（主题/数据）就绪再显示，避免白闪。
    // 无论加载成功、抛错还是超时，都必须走到 show()：宁可直接看到报错界面，也不要「没有窗口」。
    const boot = (async () => {
      await settings.load()
      if (settings.hasRoot) await workspace.refresh()
    })()
    // 超时后 boot 仍可能稍后成功（数据照样会通过 store 反应到界面），错误在这里就地消化
    const settled = boot.catch((e) => console.error('[viviDiary] 启动加载失败', e))
    try {
      const winner = await Promise.race([settled, bootTimeout(BOOT_TIMEOUT_MS)])
      if (winner === 'timeout')
        console.warn('[viviDiary] 加载超时，先放行界面（可能仍在等系统授权）')
    } finally {
      booting = false
      await revealWindow()
    }
    stopDrop = await listenFileDrop()
    stopMenu = await listenMenu(act)
    workspace.startWatching()
    window.addEventListener('blur', onWindowBlur)
    // 启动扫一遍未下载文件；有就弹窗（勾过「以后不提醒」则静静亮菜单项）
    void pending.boot()
  })

  onDestroy(() => {
    workspace.stopWatching()
    pending.stop()
    window.removeEventListener('blur', onWindowBlur)
    if (stopDrop) stopDrop()
    if (stopMenu) stopMenu()
  })

  /** 失焦等于会话结束：先落盘再拍版本，避免回来时内容丢了 */
  function onWindowBlur() {
    workspace.flushNow()
    void workspace.snapshotNow()
  }

  async function switchToSearch() {
    await settings.setView('search')
    setTimeout(() => document.getElementById('vd-search')?.focus(), 30)
  }

  /**
   * 菜单和键盘可能对同一次按键各触发一次（菜单快捷键会先在系统层被拦下）。
   * 这里按动作做 300ms 去重，两边都接得住又不会真跑两次。
   */
  let lastAction: MenuAction | null = null
  let lastAt = 0

  function act(action: MenuAction) {
    const now = Date.now()
    if (action === lastAction && now - lastAt < 300) return
    lastAction = action
    lastAt = now

    if (action === 'new_entry') void workspace.createOn(todayISO())
    else if (action === 'save') void workspace.flush()
    else if (action === 'search') void switchToSearch()
    else if (action === 'settings') settings.panelOpen = true
    else if (action === 'download_all') void pending.download()
  }

  const KEYMAP: Record<string, MenuAction> = {
    s: 'save',
    f: 'search',
    n: 'new_entry',
    ',': 'settings',
  }

  function onkeydown(e: KeyboardEvent) {
    if (!(e.metaKey || e.ctrlKey)) return
    const key = e.key.toLowerCase()
    if (key === 'e') {
      e.preventDefault()
      workspace.mode = workspace.mode === 'wysiwyg' ? 'source' : 'wysiwyg'
      return
    }
    const action = KEYMAP[key]
    if (!action) return
    e.preventDefault()
    act(action)
  }
</script>

<svelte:window {onkeydown} />

{#if booting}
  <div class="boot">正在载入…</div>
{:else if !settings.hasRoot}
  <Welcome />
{:else}
  <div class="app">
    <Sidebar />
    <Editor />
  </div>
{/if}

{#if settings.panelOpen}
  <SettingsPanel />
{/if}

{#if workspace.shrink}
  <div class="confirm-backdrop" role="presentation">
    <div class="confirm" role="alertdialog" aria-modal="true">
      <h4>这次保存删掉了大部分内容</h4>
      <p>
        本次保存删除了 {workspace.shrink.removed} 个字符（原文 {workspace.shrink.total} 个）， 比例超过
        30%。这种情况多半是误操作，确认要继续吗？
      </p>
      <div class="actions">
        <button class="ghost" onclick={() => workspace.cancelShrink()}>放弃这次修改</button>
        <button class="danger" onclick={() => workspace.confirmShrink()}>确认删除并保存</button>
      </div>
    </div>
  </div>
{/if}

{#if pending.promptOpen}
  <PendingDialog />
{/if}

<Toasts />

<style>
  .app {
    display: flex;
    height: 100%;
    overflow: hidden;
  }

  .boot {
    height: 100%;
    display: grid;
    place-items: center;
    color: var(--faint);
    font-size: 12px;
  }

  .confirm-backdrop {
    position: fixed;
    inset: 0;
    background: rgba(20, 20, 20, 0.42);
    display: grid;
    place-items: center;
    z-index: 55;
  }

  .confirm {
    width: min(460px, 88vw);
    padding: 22px 24px;
    border-radius: 12px;
    background: var(--panel);
    border: 1px solid var(--border);
    box-shadow: var(--shadow);
  }

  h4 {
    margin: 0 0 10px;
    font-size: 13.5px;
    font-weight: 600;
  }

  p {
    margin: 0 0 18px;
    color: var(--muted);
    font-size: 12px;
    line-height: 1.75;
  }

  .actions {
    display: flex;
    gap: 8px;
    justify-content: flex-end;
  }

  .ghost {
    padding: 5px 12px;
    border: 1px solid var(--border);
    border-radius: 6px;
    font-size: 11.5px;
    color: var(--muted);
  }

  .danger {
    padding: 5px 12px;
    border-radius: 6px;
    background: var(--danger);
    color: var(--on-accent);
    font-size: 11.5px;
  }
</style>
