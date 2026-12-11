#!/usr/bin/env node
// 结构门禁：把架构约束变成可机械校验的检查。
// 用法：node scripts/check-arch.mjs
// 退出码 0 = 全部通过；1 = 有违规。违规必须修，不许加豁免绕过。

import { readFileSync, readdirSync, statSync, existsSync } from 'node:fs'
import { join, relative } from 'node:path'

const ROOT = process.cwd()
const failures = []
const skipped = []

// 分层：索引越大越靠上层。上层可以依赖下层，反之禁止。
const LAYERS = ['types', 'config', 'repo', 'service', 'runtime', 'ui']
const SRC_ROOT = join(ROOT, 'src', 'lib')

const FORBIDDEN_IN_UI = [
  'node:fs',
  'node:fs/promises',
  '@tauri-apps/plugin-fs',
  '@tauri-apps/plugin-sql',
  'better-sqlite3',
]

const REQUIRED_DOCS = [
  'AGENTS.md',
  'ARCHITECTURE.md',
  'DESIGN.md',
  'FRONTEND.md',
  'RELIABILITY.md',
  'SECURITY.md',
  'docs/CI.md',
  'docs/requirements.md',
  'docs/design-docs/core-beliefs.md',
  'docs/product-specs/index.md',
  'docs/exec-plans/tech-debt-tracker.md',
]

const MAX_LINES = 300

function walk(dir, acc = []) {
  if (!existsSync(dir)) return acc
  for (const name of readdirSync(dir)) {
    const full = join(dir, name)
    const st = statSync(full)
    if (st.isDirectory()) walk(full, acc)
    else acc.push(full)
  }
  return acc
}

function layerOf(file) {
  const rel = relative(SRC_ROOT, file).split(/[\\/]/)
  return LAYERS.includes(rel[0]) ? rel[0] : null
}

// R1：分层依赖只能单向（ui → runtime → service → repo → config → types）
function ruleLayering(files) {
  for (const file of files) {
    const from = layerOf(file)
    if (!from) continue
    const src = readFileSync(file, 'utf8')
    const re = /from\s+['"]([^'"]+)['"]|import\s*\(\s*['"]([^'"]+)['"]\s*\)/g
    let m
    while ((m = re.exec(src))) {
      const spec = m[1] || m[2]
      if (!spec || !spec.startsWith('.')) continue
      const target = spec.replace(/^\.\.?\//, '').split('/')[0]
      if (!LAYERS.includes(target)) continue
      if (LAYERS.indexOf(target) > LAYERS.indexOf(from)) {
        const line = src.slice(0, m.index).split('\n').length
        failures.push(
          `R1 越层依赖 ${relative(ROOT, file)}:${line} —— ${from} 不得依赖上层 ${target}（${spec}）`,
        )
      }
    }
  }
}

// R2：ui 层不得直接触碰文件系统与数据库
function ruleUiPurity(files) {
  for (const file of files) {
    if (layerOf(file) !== 'ui') continue
    const src = readFileSync(file, 'utf8')
    for (const bad of FORBIDDEN_IN_UI) {
      if (src.includes(`'${bad}'`) || src.includes(`"${bad}"`)) {
        const line = src.slice(0, src.indexOf(bad)).split('\n').length
        failures.push(`R2 ui 层直连底层 ${relative(ROOT, file)}:${line} —— 禁止 import ${bad}`)
      }
    }
  }
}

// R3：单文件行数上限
function ruleFileSize(files) {
  for (const file of files) {
    const lines = readFileSync(file, 'utf8').split('\n').length
    if (lines > MAX_LINES) {
      failures.push(`R3 文件超限 ${relative(ROOT, file)} —— ${lines} 行 > ${MAX_LINES}`)
    }
  }
}

// R4：常驻文档必须在位（地图塌了，智能体就瞎了）
function ruleRequiredDocs() {
  for (const doc of REQUIRED_DOCS) {
    if (!existsSync(join(ROOT, doc))) failures.push(`R4 缺失常驻文档 ${doc}`)
  }
}

const codeFiles = [
  ...walk(join(ROOT, 'src')).filter((f) => /\.(ts|js|svelte)$/.test(f)),
  ...walk(join(ROOT, 'src-tauri', 'src')).filter((f) => /\.rs$/.test(f)),
]

if (!existsSync(SRC_ROOT)) {
  skipped.push('src/lib 尚未建立，R1/R2 本轮无样本可查')
}

ruleLayering(codeFiles)
ruleUiPurity(codeFiles)
ruleFileSize(codeFiles)
ruleRequiredDocs()

if (skipped.length > 0) {
  console.log('未覆盖项：')
  for (const s of skipped) console.log(`  - ${s}`)
}

if (failures.length > 0) {
  console.error(`FAIL check-arch：${failures.length} 项违规`)
  for (const f of failures) console.error(`  - ${f}`)
  process.exit(1)
}

console.log(`PASS check-arch：R1–R4 通过（${codeFiles.length} 个文件受检）`)
