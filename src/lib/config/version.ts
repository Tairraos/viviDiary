// 版本号：构建期由 vite 的 define 注入（来源 package.json）。
//
// 为什么不在运行时读 package.json：前端拿不到文件系统；也不该再维护第三份版本号，
// scripts/guard-version.mjs 已经保证 package.json / Cargo.toml / tauri.conf.json 三处一致。

export const APP_VERSION: string = typeof __APP_VERSION__ === 'string' ? __APP_VERSION__ : 'dev'

/** 界面展示用：`v0.1.11` */
export const APP_VERSION_LABEL = `v${APP_VERSION}`
