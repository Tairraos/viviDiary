// 设置与外观：字体、字号、根目录。改完立刻生效，不需要重启。

import { api } from '../repo/ipc'
import {
  DEFAULT_SETTINGS,
  fontStack,
  codeStack,
  clampFontLevel,
  sizeOfLevel,
  MAX_FONT_LEVEL,
  MIN_FONT_LEVEL,
  LINE_HEIGHT,
} from '../config/constants'
import type { FontCatalog, Settings, Theme, ViewMode } from '../types/models'
import { toAppError } from '../types/models'
import { toasts } from './toasts.svelte'

class SettingsStore {
  value = $state<Settings>({ ...DEFAULT_SETTINGS })
  fonts = $state<FontCatalog>({ system: [] })
  loaded = $state(false)
  panelOpen = $state(false)
  /** 空间管理（导入日记 + 看占用）：和设置一样是全局弹层，只存一个布尔 */
  spaceOpen = $state(false)

  get hasRoot(): boolean {
    return !!this.value.root_dir
  }

  async load() {
    try {
      this.value = await api.getSettings()
      this.fonts = await api.listFonts()
      this.loaded = true
      this.apply()
    } catch (e) {
      toasts.error(toAppError(e).message)
      this.loaded = true
    }
  }

  async patch(next: Partial<Settings>) {
    const merged: Settings = { ...this.value, ...next }
    this.value = merged
    this.apply()
    try {
      this.value = await api.saveSettings(merged)
    } catch (e) {
      toasts.error(toAppError(e).message)
    }
  }

  async setView(mode: ViewMode) {
    if (this.value.view_mode === mode) return
    await this.patch({ view_mode: mode })
  }

  get isDark(): boolean {
    return this.value.theme === 'dark'
  }

  /** 亮/暗切换：先立刻换色（不等磁盘），再异步落盘记住选择 */
  async toggleTheme() {
    const next: Theme = this.isDark ? 'light' : 'dark'
    this.value = { ...this.value, theme: next }
    this.applyTheme()
    await this.patch({ theme: next })
  }

  async setTheme(theme: Theme) {
    if (this.value.theme === theme) return
    this.value = { ...this.value, theme }
    this.applyTheme()
    await this.patch({ theme })
  }

  async pickRoot(): Promise<boolean> {
    try {
      const next = await api.pickRootFolder()
      if (!next) return false
      this.value = next
      toasts.ok('根目录已设置')
      return true
    } catch (e) {
      toasts.error(toAppError(e).message)
      return false
    }
  }

  /**
   * 外观变量。
   *
   * 分工：`--content-*` 只给日记正文用（字体、字号），界面其余部分一律用 app.css
   * 里的系统字体栈——用户在设置里换的是「我的日记长什么样」，不是「这个 App 长什么样」。
   * 字号仍然只影响正文，侧栏与附件栏不跟随。
   */
  apply() {
    this.applyTheme()
    const root = document.documentElement
    const px = sizeOfLevel(this.value.font_level)
    root.style.setProperty('--content-font', fontStack(this.value.body_font))
    root.style.setProperty('--content-code', codeStack(this.value.code_font))
    root.style.setProperty('--font-size-base', `${px}px`)
    root.style.setProperty('--line-height', String(LINE_HEIGHT))
    root.style.setProperty('--sidebar-width', `${this.value.sidebar_width}px`)
  }

  /** 字号级别（1–5），第 3 级为默认 */
  get fontLevel(): number {
    return clampFontLevel(this.value.font_level)
  }

  /** 当前级别对应的正文 px，设置面板里显示用 */
  get fontPx(): number {
    return sizeOfLevel(this.fontLevel)
  }

  get canEnlarge(): boolean {
    return this.fontLevel < MAX_FONT_LEVEL
  }

  get canShrink(): boolean {
    return this.fontLevel > MIN_FONT_LEVEL
  }

  async setFontLevel(level: number) {
    const next = clampFontLevel(level)
    if (next === this.fontLevel) return
    await this.patch({ font_level: next })
  }

  async enlargeFont() {
    await this.setFontLevel(this.fontLevel + 1)
  }

  async shrinkFont() {
    await this.setFontLevel(this.fontLevel - 1)
  }

  /** 主题只做一件事：给 <html> 挂 data-theme，配色全在 app.css 里 */
  applyTheme() {
    document.documentElement.dataset.theme = this.value.theme
  }

  /** 下拉框选项：系统里装的中文字体。
   *  当前正文排在第一位——用户换成本机没装的字体（或换了机器）时，
   *  选项里必须还能看到当前值，否则 select 会静默跳到第一个选项。 */
  get allFonts(): string[] {
    const list = [...new Set(this.fonts.system)]
    const current = this.value.body_font
    if (current && !list.includes(current)) return [current, ...list]
    return list
  }

  /** LLM 三项都填了才算配好；格式栏据此决定要不要出魔术棒 */
  get llmReady(): boolean {
    const v = this.value
    return !!(v.llm_base_url.trim() && v.llm_api_key.trim() && v.llm_model.trim())
  }
}

export const settings = new SettingsStore()
