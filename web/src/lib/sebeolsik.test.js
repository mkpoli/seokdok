import { test, expect } from 'bun:test'
import { readFileSync } from 'node:fs'

globalThis.$state = (v) => v
const wasm = await import('../../pkg/seokdok.js')
await wasm.default(readFileSync(new URL('../../pkg/seokdok_bg.wasm', import.meta.url)))
const { Ime } = await import('./ime.svelte.js')

const stubSegment = async (text) => [{ reading: text, candidates: [{ text: text === '하늘' ? '天' : text, note: '' }, { text, note: '' }] }]

test('WASM Composer + Ime support Sebeolsik 3-90, 3-91 Final, and 3-93 Yetgeul', async () => {
  const c = new wasm.Composer()
  const ime = new Ime(c, stubSegment)

  // 3-90: type 하늘 (m f h g w) and convert to 天
  c.setLayout('sebeolsik-390')
  for (const key of 'mfhgw') ime.key({ key })
  expect(ime.pre).toBe('하늘')
  await ime.convert(true)
  ime.key({ key: 'Enter' })
  expect(ime.doc).toBe('天')

  // 3-90: remapped digit M -> '1' and punctuation jamo ';' + 'f' -> '바'
  ime.key({ key: 'M' })
  expect(ime.doc).toBe('天1')
  for (const key of ';f') ime.key({ key })
  expect(ime.pre).toBe('바')
  ime.key({ key: 'Enter' })
  expect(ime.doc).toBe('天1바')

  // 3-91 Final: '~' -> '※'
  c.setLayout('sebeolsik-final')
  ime.key({ key: '~' })
  expect(ime.doc).toBe('天1바※')

  // 3-93 Yetgeul: Old Hangul 'mGs' -> ᄒᆞᆫ and backspace -> ᄒᆞ
  c.setLayout('sebeolsik-yetgeul')
  for (const key of 'mGs') ime.key({ key })
  expect(ime.pre).toBe('\u1112\u119E\u11AB')
  ime.key({ key: 'Backspace' })
  expect(ime.pre).toBe('\u1112\u119E')

  // keyToJamoFor spot-checks
  expect(wasm.keyToJamoFor('sebeolsik-390', 'k')).toBe('ㄱ')
  expect(wasm.keyToJamoFor('sebeolsik-390', 'M')).toBe('1')
  expect(wasm.keyToJamoFor('sebeolsik-final', '~')).toBe('※')
  expect(wasm.keyToJamoFor('sebeolsik-yetgeul', 'G')).toBe('ㆍ')

  // Remapped literal in retype (3-90: M -> '1')
  c.setLayout('sebeolsik-390')
  ime.cancel()
  c.clear()
  ime.retype('', [{ c: 'M', finished: false }])
  expect(ime.pre).toBe('1')

  // Holding digit-jamo '4' (ㅛ) after conversion with popup closed repeats cleanly
  ime.cancel()
  c.clear()
  for (const key of 'mfhgw') ime.key({ key })
  await ime.convert(true)
  expect(ime.open).toBe(false)
  ime.key({ key: '4', repeat: false })
  ime.key({ key: '4', repeat: true })
  expect(ime.pre).toBe('ㅛㅛ')
})
