#!/usr/bin/env node
// 本地发布：升版本 → 构建 .app → 复制到 release/ → 清理不可复用产物
// 用法：
//   node scripts/release.mjs            升 patch 版本（默认）
//   node scripts/release.mjs --minor    升 minor 版本（里程碑用）
//   node scripts/release.mjs --no-bump  只构建不升版本
// 决策依据：docs/requirements.md §13

import { execSync, spawnSync } from 'node:child_process'
import {
  readFileSync,
  writeFileSync,
  existsSync,
  mkdirSync,
  cpSync,
  rmSync,
  readdirSync,
  statSync,
} from 'node:fs'
import { join } from 'node:path'

const ROOT = process.cwd()
const PKG = join(ROOT, 'package.json')
const CARGO = join(ROOT, 'src-tauri', 'Cargo.toml')
const TAURI = join(ROOT, 'src-tauri', 'tauri.conf.json')
const RELEASE_DIR = join(ROOT, 'release')
const KEEP_VERSIONS = 5

const args = new Set(process.argv.slice(2))
const bumpKind = args.has('--minor') ? 'minor' : args.has('--major') ? 'major' : 'patch'
const shouldBump = !args.has('--no-bump')

function readJson(p) {
  return JSON.parse(readFileSync(p, 'utf8'))
}

function writeJson(p, obj) {
  writeFileSync(p, `${JSON.stringify(obj, null, 2)}\n`)
}

function bumpVersion(v, kind) {
  const [major, minor, patch] = v.split('.').map(Number)
  if (kind === 'major') return `${major + 1}.0.0`
  if (kind === 'minor') return `${major}.${minor + 1}.0`
  return `${major}.${minor}.${patch + 1}`
}

function setCargoVersion(version) {
  const toml = readFileSync(CARGO, 'utf8')
  const start = toml.indexOf('[package]')
  if (start < 0) throw new Error('Cargo.toml 缺少 [package] 段')
  const nextSection = toml.indexOf('\n[', start + 1)
  const end = nextSection > 0 ? nextSection : toml.length
  const section = toml.slice(start, end)
  const updated = section.replace(/^(\s*version\s*=\s*")[^"]+(")/m, `$1${version}$2`)
  writeFileSync(CARGO, toml.slice(0, start) + updated + toml.slice(end))
}

// ---------- 1. 版本号 ----------
let version = readJson(PKG).version
if (shouldBump) {
  version = bumpVersion(version, bumpKind)
  const pkg = readJson(PKG)
  pkg.version = version
  writeJson(PKG, pkg)
  const tauri = readJson(TAURI)
  tauri.version = version
  writeJson(TAURI, tauri)
  setCargoVersion(version)
  console.log(`版本号 → ${version}（package.json / Cargo.toml / tauri.conf.json 三处已同步）`)
} else {
  console.log(`版本号保持 ${version}（--no-bump）`)
}

// ---------- 2. 构建 ----------
console.log('构建中：pnpm tauri build --bundles app …')
const build = spawnSync('pnpm', ['tauri', 'build', '--bundles', 'app'], { stdio: 'inherit' })
if (build.status !== 0) {
  console.error('FAIL 构建失败，未产生发布产物')
  process.exit(1)
}

// ---------- 3. 收集 .app ----------
const candidates = [
  join(ROOT, 'src-tauri', 'target', 'release', 'bundle', 'macos'),
  join(ROOT, 'src-tauri', 'target', 'aarch64-apple-darwin', 'release', 'bundle', 'macos'),
]
let appSrc = null
for (const dir of candidates) {
  if (!existsSync(dir)) continue
  const app = readdirSync(dir).find((n) => n.endsWith('.app'))
  if (app) {
    appSrc = join(dir, app)
    break
  }
}
if (!appSrc) {
  console.error('FAIL 未找到构建产物 .app，检查 tauri.conf.json 的 bundle 配置')
  process.exit(1)
}

mkdirSync(RELEASE_DIR, { recursive: true })
const appName = `viviDiary_${version}_arm64.app`
const appDest = join(RELEASE_DIR, appName)
rmSync(appDest, { recursive: true, force: true })
cpSync(appSrc, appDest, { recursive: true })
console.log(`产物 → release/${appName}`)

// ad-hoc 签名：避免拷到别处后提示"已损坏"。无证书时的最合理选择。
try {
  execSync(`codesign --force --deep --sign - "${appDest}"`, { stdio: 'ignore' })
  console.log('已做 ad-hoc 签名（codesign -s -）')
} catch {
  console.log('跳过 ad-hoc 签名（codesign 不可用或失败），不影响本机运行')
}

// ---------- 4. 清理 release/ 旧版本 ----------
const versions = readdirSync(RELEASE_DIR)
  .filter((n) => n.endsWith('.app'))
  .map((n) => ({ name: n, mtime: statSync(join(RELEASE_DIR, n)).mtimeMs }))
  .sort((a, b) => b.mtime - a.mtime)
for (const old of versions.slice(KEEP_VERSIONS)) {
  rmSync(join(RELEASE_DIR, old.name), { recursive: true, force: true })
  console.log(`清理旧版本 release/${old.name}`)
}

// ---------- 5. L1 清理：不可复用的中间产物 ----------
rmSync(join(ROOT, 'dist'), { recursive: true, force: true })
for (const dir of candidates) {
  if (!existsSync(dir)) continue
  for (const name of readdirSync(dir)) {
    if (name.endsWith('.dmg')) {
      rmSync(join(dir, name), { force: true })
      console.log(`清理半成品 ${name}`)
    }
  }
}
console.log('L1 清理完成（dist/、残留 dmg）')

// ---------- 6. L2 清理：超过 500MB 的缓存 ----------
console.log(
  '提示：L2 缓存清理请按需执行 pnpm clean:l2（target/release 的 deps 与 fingerprint 不清理）',
)
console.log(`DONE viviDiary ${version} → release/${appName}`)
