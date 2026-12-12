import { defineConfig } from 'vite'
import { svelte } from '@sveltejs/vite-plugin-svelte'
// 带 import attributes：Vite 未来的 native config loader 只认这种写法
import pkg from './package.json' with { type: 'json' }

/** 版本号只有一个来源：package.json。写进构建常量，界面上的 banner 直接显示它。 */
const version = (pkg as { version: string }).version

// Tauri 约定：固定端口、不清屏、忽略 src-tauri 目录的变更
export default defineConfig({
  plugins: [svelte()],
  clearScreen: false,
  envPrefix: ['VITE_', 'TAURI_'],
  define: {
    __APP_VERSION__: JSON.stringify(version),
  },
  server: {
    port: 1420,
    strictPort: true,
    watch: { ignored: ['**/src-tauri/**'] },
  },
  build: {
    target: 'safari15',
    sourcemap: false,
  },
})
