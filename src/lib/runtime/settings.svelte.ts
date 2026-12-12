// 设置与外观：字体、字号、根目录。改完立刻生效，不需要重启。

import { api, fileUrl } from '../repo/ipc'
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
  fonts = $state<FontCatalog>({ system: [], imported: [] })
  loaded = $state(false)
  panelOpen = $state(false)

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

  async importFont(): Promise<boolean> {
    try {
      const path = await api.importFontFile()
      if (!path) return false
      this.fonts = await api.listFonts()
      this.apply()
      toasts.ok('字体已导入')
      return true
    } catch (e) {
      toasts.error(toAppError(e).message)
      return false
    }
  }

  /** 正文字体、字号、等宽字体落到 CSS 变量上；侧栏与附件栏不跟随 */
  apply() {
    this.applyTheme()
    const root = document.documentElement
    const px = sizeOfLevel(this.value.font_level)
    root.style.setProperty('--font-body', fontStack(this.value.body_font))
    root.style.setProperty('--font-code', codeStack(this.value.code_font))
    root.style.setProperty('--font-size-base', `${px}px`)
    root.style.setProperty('--line-height', String(LINE_HEIGHT))
    // Crepe 把标题、代码、引用都按这个基准算 em，改它等于整体缩放
    root.style.setProperty('--crepe-base-font-size', `${px}px`)
    root.style.setProperty('--crepe-font-default', fontStack(this.value.body_font))
    root.style.setProperty('--crepe-font-title', fontStack(this.value.body_font))
    root.style.setProperty('--crepe-font-code', codeStack(this.value.code_font))
    root.style.setProperty('--sidebar-width', `${this.value.sidebar_width}px`)
    this.injectFontFaces()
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

  async setBodyFont(font: string) {
    if (!font || font === this.value.body_font) return
    await this.patch({ body_font: font })
  }

  /** 主题只做一件事：给 <html> 挂 data-theme，配色全在 app.css 里 */
  applyTheme() {
    document.documentElement.dataset.theme = this.value.theme
  }

  /** 导入的字体按文件名注册成 @font-face，选择框里就能按名字选到 */
  #injected = ''

  injectFontFaces() {
    const rules = this.fonts.imported
      .map((path) => {
        const name =
          path
            .split('/')
            .pop()
            ?.replace(/\.(ttf|otf|woff2)$/i, '') ?? 'Imported'
        return `@font-face{font-family:'${name}';src:url('${fileUrl(path)}')}`
      })
      .join('\n')
    if (rules === this.#injected) return
    this.#injected = rules
    let el = document.getElementById('vd-fonts') as HTMLStyleElement | null
    if (!el) {
      el = document.createElement('style')
      el.id = 'vd-fonts'
      document.head.appendChild(el)
    }
    el.textContent = rules
  }

  /** 下拉框选项：系统里的中文字体 + 导入的字体。
   *  当前正文排在第一位——用户把字体换成本机没装的（或换了机器），
   *  选项里必须还能看到当前值，否则 select 会静默跳到第一个选项。 */
  get allFonts(): string[] {
    const imported = this.fonts.imported.map(
      (p) =>
        p
          .split('/')
          .pop()
          ?.replace(/\.(ttf|otf|woff2)$/i, '') ?? '',
    )
    const list = [...new Set([...this.fonts.system, ...imported.filter(Boolean)])]
    const current = this.value.body_font
    if (current && !list.includes(current)) return [current, ...list]
    return list
  }
}

export const settings = new SettingsStore()
