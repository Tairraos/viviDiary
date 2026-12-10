#!/usr/bin/env node
// 版本号一致性校验：三处必须完全相同。
// 用法：node scripts/guard-version.mjs [期望版本]
//   - 带参数：三处都必须等于该版本（CI 发布时用）
//   - 不带参数：三处必须彼此一致（本地提交前用）
// CI 中会向 $GITHUB_OUTPUT 写入 version=<值>。

import { readFileSync, appendFileSync, existsSync } from 'node:fs'

const ROOT = new URL('../', import.meta.url)
const read = (p) => readFileSync(new URL(p, ROOT), 'utf8')

function packageVersion() {
  return JSON.parse(read('package.json')).version
}

function cargoVersion() {
  // 只取 [package] 段里的 version，避免命中依赖的 version
  const toml = read('src-tauri/Cargo.toml')
  const start = toml.indexOf('[package]')
  if (start < 0) throw new Error('Cargo.toml 缺少 [package] 段')
  const rest = toml.slice(start)
  const nextSection = rest.indexOf('\n[', 1)
  const section = nextSection > 0 ? rest.slice(0, nextSection) : rest
  const m = section.match(/^\s*version\s*=\s*"([^"]+)"/m)
  if (!m) throw new Error('Cargo.toml [package] 段缺少 version')
  return m[1]
}

function tauriVersion() {
  return JSON.parse(read('src-tauri/tauri.conf.json')).version
}

const expected = process.argv[2]

const REQUIRED = ['package.json', 'src-tauri/Cargo.toml', 'src-tauri/tauri.conf.json']
const missing = REQUIRED.filter((p) => !existsSync(new URL(p, ROOT)))
if (missing.length > 0) {
  console.error('FAIL guard-version：缺少版本号来源文件，无法校验一致性')
  for (const p of missing) console.error(`  - ${p}`)
  process.exit(1)
}

let found
try {
  found = { package: packageVersion(), cargo: cargoVersion(), tauri: tauriVersion() }
} catch (err) {
  console.error(`FAIL guard-version：解析版本号失败 —— ${err.message}`)
  process.exit(1)
}
const values = Object.values(found)
const unique = [...new Set(values)]

const problems = []
if (unique.length > 1) {
  problems.push(`三处版本号不一致：${JSON.stringify(found, null, 2)}`)
}
if (expected && values.some((v) => v !== expected)) {
  problems.push(`期望版本 ${expected}，实际为 ${JSON.stringify(found)}`)
}

if (problems.length > 0) {
  console.error('FAIL guard-version')
  for (const p of problems) console.error(`  - ${p}`)
  process.exit(1)
}

const version = unique[0]
console.log(`PASS guard-version：三处版本号一致 = ${version}`)
if (process.env.GITHUB_OUTPUT) {
  appendFileSync(process.env.GITHUB_OUTPUT, `version=${version}\n`)
}
