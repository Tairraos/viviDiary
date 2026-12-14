<script lang="ts">
  import { onDestroy, onMount } from 'svelte'
  import { listenFileDrop } from '../runtime/dragdrop.ts'
  import { lock } from '../runtime/lock.svelte.ts'
  import { selectAllContent } from '../runtime/format.ts'
  import { listenMenu, type MenuAction } from '../runtime/menu.ts'
  import { pending } from '../runtime/pending.svelte.ts'
  import { settings } from '../runtime/settings.svelte.ts'
  import { revealWindow } from '../runtime/window.ts'
  import { workspace } from '../runtime/workspace.svelte.ts'
  import Editor from './Editor.svelte'
  import LockScreen from './LockScreen.svelte'
  import PendingDialog from './PendingDialog.svelte'
  import SettingsPanel from './SettingsPanel.svelte'
  import SpaceDialog from './SpaceDialog.svelte'
  import Sidebar from './Sidebar.svelte'
  import Toasts from './Toasts.svelte'
  import Welcome from './Welcome.svelte'

  let booting = $state(true)
  /** 会话级初始化（文件监听、未下载扫描）只做一次：解锁前后都要经过它 */
  let started = false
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
      // 锁着就别读盘：refresh 会打到后端闸门上，白跑一趟还会在控制台留一条错
      await lock.boot()
      if (!lock.locked && settings.hasRoot) await workspace.refresh()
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
    window.addEventListener('blur', onWindowBlur)
    // 锁屏时先不做会话级初始化：没有解锁就没有目录可监听、没有文件可扫描
    if (!lock.locked) await startSession()
  })

  /** 解锁之后才算上班：拉列表、建监听、扫未下载。重复调用只生效一次 */
  async function startSession() {
    if (started) return
    started = true
    if (settings.hasRoot) await workspace.refresh()
    workspace.startWatching()
    // 扫一遍未下载文件；有就弹窗（勾过「以后不提醒」则静静亮菜单项）
    void pending.boot()
  }

  /** 锁屏页解锁成功后的接续动作 */
  async function afterUnlocked() {
    await startSession()
  }

  /** 手动上锁（菜单「锁定」/ Cmd+L）：先落盘拍版本，再翻闸门 */
  async function lockSession() {
    if (lock.locked) return
    await workspace.endSession()
    await lock.lockNow()
  }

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

    if (action === 'lock') void lockSession()
    else if (action === 'new_entry') void workspace.newEntry()
    else if (action === 'save') workspace.saveNow()
    else if (action === 'search') void switchToSearch()
    else if (action === 'settings') settings.panelOpen = true
    else if (action === 'download_all') void pending.download()
    else if (action === 'select_all') selectAllNow()
  }

  /**
   * 全选。
   *
   * macOS 会先把 Cmd+A 交给菜单，菜单项如果什么都不做就等于吞掉了这个键；
   * 所以这里自己实现，按焦点落在哪儿分三种情况：
   * 输入框 → 原生 select()；所见即所得编辑器 → ProseMirror 的 selectAll 命令；
   * 其余（版本列表、只读段落等）→ 老式的 execCommand 兜底。
   */
  function selectAllNow() {
    const el = document.activeElement
    if (el instanceof HTMLInputElement || el instanceof HTMLTextAreaElement) {
      el.select()
      return
    }
    if (selectAllContent()) return
    document.execCommand('selectAll')
  }

  const KEYMAP: Record<string, MenuAction> = {
    s: 'save',
    f: 'search',
    n: 'new_entry',
    ',': 'settings',
    a: 'select_all',
    l: 'lock',
  }

  function onkeydown(e: KeyboardEvent) {
    if (!(e.metaKey || e.ctrlKey)) return
    // 锁着的时候除了「解锁」什么都不该响应
    if (lock.locked) return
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
{:else if lock.locked}
  <LockScreen onunlocked={afterUnlocked} />
{:else if !settings.hasRoot}
  <Welcome />
{:else}
  <div class="app">
    <Sidebar />
    <Editor />
  </div>
{/if}

<!-- 锁屏时这些浮层一律不挂载：内容不该以任何形式出现在锁屏背后 -->
{#if !booting && !lock.locked && settings.panelOpen}
  <SettingsPanel />
{/if}

{#if !booting && !lock.locked && settings.spaceOpen}
  <SpaceDialog />
{/if}

{#if !booting && !lock.locked && pending.promptOpen}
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
</style>
