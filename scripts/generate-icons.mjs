import { writeFileSync } from 'fs'
import { createCanvas } from 'canvas'

const sizes = {
  '32x32.png': 32,
  '128x128.png': 128,
  '128x128@2x.png': 256,
}

const bgColor = '#6366f1'
const textColor = '#ffffff'

for (const [name, size] of Object.entries(sizes)) {
  const canvas = createCanvas(size, size)
  const ctx = canvas.getContext('2d')

  const r = size * 0.25
  ctx.beginPath()
  ctx.moveTo(r, 0)
  ctx.lineTo(size - r, 0)
  ctx.quadraticCurveTo(size, 0, size, r)
  ctx.lineTo(size, size - r)
  ctx.quadraticCurveTo(size, size, size - r, size)
  ctx.lineTo(r, size)
  ctx.quadraticCurveTo(0, size, 0, size - r)
  ctx.lineTo(0, r)
  ctx.quadraticCurveTo(0, 0, r, 0)
  ctx.closePath()
  ctx.fillStyle = bgColor
  ctx.fill()

  ctx.fillStyle = textColor
  const fontSize = size * 0.55
  ctx.font = `bold ${fontSize}px system-ui, -apple-system, sans-serif`
  ctx.textAlign = 'center'
  ctx.textBaseline = 'middle'
  ctx.fillText('H', size / 2, size / 2 + size * 0.03)

  writeFileSync(`src-tauri/icons/${name}`, canvas.toBuffer('image/png'))
}

console.log('Icons generated')
