#!/usr/bin/env node
// 生成 1024×1024 占位图标 PNG（无第三方依赖，便于在干净环境重建）。
// 用法：node scripts/make-icon.mjs [输出路径，默认 ./icon-source.png]
// 之后：pnpm tauri icon ./icon-source.png -o src-tauri/icons
//
// 这是占位视觉，只为让 tauri build 拿到合法的 icons/。替换真图标时，
// 换掉本脚本的绘制部分或直接提供一张 1024 方图，再跑一次 tauri icon。

import { deflateSync, crc32 } from 'node:zlib'
import { writeFileSync } from 'node:fs'

const SIZE = 1024
const OUT = process.argv[2] ?? 'icon-source.png'

const px = Buffer.alloc(SIZE * SIZE * 4)

function setPx(x, y, [r, g, b, a = 255]) {
  if (x < 0 || y < 0 || x >= SIZE || y >= SIZE) return
  const i = (y * SIZE + x) * 4
  px[i] = r
  px[i + 1] = g
  px[i + 2] = b
  px[i + 3] = a
}

function fillRoundRect(x0, y0, w, h, radius, color) {
  for (let y = y0; y < y0 + h; y++) {
    for (let x = x0; x < x0 + w; x++) {
      const dx = Math.min(x - x0, x0 + w - 1 - x)
      const dy = Math.min(y - y0, y0 + h - 1 - y)
      if (dx < radius && dy < radius) {
        const cx = radius - dx
        const cy = radius - dy
        if (cx * cx + cy * cy > radius * radius) continue
      }
      setPx(x, y, color)
    }
  }
}

// 背景 + 书页 + 书脊 + 书签
const PAPER = [247, 245, 240, 255]
const INK = [46, 111, 99, 255]
const LIGHT = [252, 251, 248, 255]
const MARK = [214, 108, 82, 255]

for (let y = 0; y < SIZE; y++) for (let x = 0; x < SIZE; x++) setPx(x, y, PAPER)

fillRoundRect(196, 300, 632, 424, 44, INK) // 封面
fillRoundRect(240, 344, 60, 336, 22, LIGHT) // 书脊
fillRoundRect(196, 300, 632, 18, 9, INK) // 顶部压边
fillRoundRect(600, 300, 92, 250, 24, MARK) // 书签
fillRoundRect(620, 550, 52, 34, 12, MARK) // 书签尾

// ---- PNG 编码 ----
const chunk = (type, data) => {
  const len = Buffer.alloc(4)
  len.writeUInt32BE(data.length)
  const body = Buffer.concat([Buffer.from(type, 'ascii'), data])
  const crc = Buffer.alloc(4)
  crc.writeUInt32BE(crc32(body) >>> 0)
  return Buffer.concat([len, body, crc])
}

const ihdr = Buffer.alloc(13)
ihdr.writeUInt32BE(SIZE, 0)
ihdr.writeUInt32BE(SIZE, 4)
ihdr[8] = 8 // bit depth
ihdr[9] = 6 // RGBA
ihdr[10] = 0
ihdr[11] = 0
ihdr[12] = 0

const raw = Buffer.alloc(SIZE * (SIZE * 4 + 1))
for (let y = 0; y < SIZE; y++) {
  raw[y * (SIZE * 4 + 1)] = 0 // filter: none
  px.copy(raw, y * (SIZE * 4 + 1) + 1, y * SIZE * 4, (y + 1) * SIZE * 4)
}

const png = Buffer.concat([
  Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]),
  chunk('IHDR', ihdr),
  chunk('IDAT', deflateSync(raw, { level: 9 })),
  chunk('IEND', Buffer.alloc(0)),
])

writeFileSync(OUT, png)
console.log(`已生成 ${OUT}（${SIZE}×${SIZE}，${(png.length / 1024).toFixed(1)} KB）`)
