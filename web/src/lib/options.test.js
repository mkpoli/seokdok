import { test, expect } from 'bun:test'

globalThis.$state = (v) => v
const { options, DEFAULTS } = await import('./options.svelte.js')

test('the script setting has three values and drives the engine flag', () => {
  expect(DEFAULTS.script).toBe('seokdok')
  expect('sinoOnly' in DEFAULTS).toBe(false)
  expect(options.sinoOnly).toBe(false)
  options.script = 'sino'
  expect(options.sinoOnly).toBe(true)
  expect({ ...options }.sinoOnly).toBe(true)
  options.sinoOnly = false
  expect(options.script).toBe('seokdok')
  options.sinoOnly = true
  expect(options.script).toBe('sino')
})

for (const [name, raw] of [['null', 'null'], ['a number', '3'], ['a string', '"x"'], ['an array', '[1]'], ['broken JSON', '{']]) {
  test(`stored options that are ${name} fall back to the defaults`, async () => {
    globalThis.localStorage = { getItem: () => raw, setItem() {} }
    const mod = await import(`./options.svelte.js?stored=${name}`)
    expect(mod.options.script).toBe('seokdok')
    expect(mod.options.style).toBe('surface')
    expect(mod.options.sinoOnly).toBe(false)
  })
}

test('the site switch leaves 韓㐎 專用 alone when it turns 國漢文混用 off', () => {
  options.script = 'hangul'
  expect(options.sinoOnly).toBe(false)
  options.sinoOnly = false
  expect(options.script).toBe('hangul')
  options.sinoOnly = true
  expect(options.script).toBe('sino')
})

test('the 있다 setting starts at 有 and drops a stored value it does not know', async () => {
  expect(DEFAULTS.itda).toBe('有')
  for (const [stored, want] of [['在', '在'], ['在ㅆ', '在ㅆ'], ['x', '有']]) {
    globalThis.localStorage = { getItem: () => JSON.stringify({ itda: stored }), setItem() {} }
    const mod = await import(`./options.svelte.js?itda=${stored}`)
    expect(mod.options.itda).toBe(want)
  }
})

test('the 하 → ᄒᆞ setting is off by default and remembered', () => {
  expect(DEFAULTS.oldHa).toBe(false)
  expect(options.oldHa).toBe(false)
  options.oldHa = true
  expect({ ...options }.oldHa).toBe(true)
  options.oldHa = false
})

test('the 末音添記 coda setting starts at entry, drops unknown values, and migrates legacy flags', async () => {
  expect(DEFAULTS.coda).toBe('entry')
  for (const [stored, want] of [
    [{ coda: 'always' }, 'always'],
    [{ coda: 'carry' }, 'carry'],
    [{ coda: 'simplified' }, 'simplified'],
    [{ coda: 'bogus' }, 'entry'],
    [{ codaAlways: true, resyllabify: true }, 'simplified'],
    [{ codaAlways: true, resyllabify: false }, 'always'],
    [{ codaAlways: false, resyllabify: true }, 'carry'],
    [{ coda: 'carry', codaAlways: true }, 'carry'],
  ]) {
    const tag = JSON.stringify(stored)
    globalThis.localStorage = { getItem: () => tag, setItem() {} }
    const mod = await import(`./options.svelte.js?coda=${encodeURIComponent(tag)}`)
    expect(mod.options.coda).toBe(want)
  }
})

test('the keyboardLayout setting defaults to dubeolsik and accepts all 3 Sebeolsik layouts', async () => {
  expect(DEFAULTS.keyboardLayout).toBe('dubeolsik')
  for (const [stored, want] of [
    ['dubeolsik', 'dubeolsik'],
    ['sebeolsik-390', 'sebeolsik-390'],
    ['sebeolsik-final', 'sebeolsik-final'],
    ['sebeolsik-yetgeul', 'sebeolsik-yetgeul'],
    ['invalid', 'dubeolsik'],
  ]) {
    globalThis.localStorage = { getItem: () => JSON.stringify({ keyboardLayout: stored }), setItem() {} }
    const mod = await import(`./options.svelte.js?kb=${stored}`)
    expect(mod.options.keyboardLayout).toBe(want)
  }
})
