import { describe, expect, test } from 'bun:test'
import { readdirSync, readFileSync } from 'node:fs'
import { dirname, join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import { builds, downloadUrl, releaseTag, releaseUrl } from './builds.js'
import downloads from './downloads.json'

const webDir = resolve(dirname(fileURLToPath(import.meta.url)), '../..')

function findSvelteFiles(dir) {
  const out = []
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    const full = join(dir, entry.name)
    if (entry.isDirectory()) out.push(...findSvelteFiles(full))
    else if (entry.name.endsWith('.svelte')) out.push(full)
  }
  return out
}

describe('builds', () => {
  test('returns x64 and Arm64 entries when both exist', () => {
    const list = builds({ file: 'a-x64.exe', size: 1 }, { file: 'a-arm64.exe', size: 2 })
    expect(list).toEqual([
      { arch: 'x64', file: 'a-x64.exe', size: 1 },
      { arch: 'Arm64', file: 'a-arm64.exe', size: 2 },
    ])
  })

  test('returns single entry without arch when arm64 is absent', () => {
    expect(builds({ file: 'a.apk', size: 3 })).toEqual([{ file: 'a.apk', size: 3 }])
  })
})

describe('GitHub release URLs', () => {
  test('builds tag, release page, and asset URLs', () => {
    expect(releaseTag('0.1.0')).toBe('v0.1.0')
    expect(releaseUrl('0.1.0')).toBe('https://github.com/mkpoli/seokdok/releases/tag/v0.1.0')
    expect(downloadUrl('0.1.0', 'seokdok-0.1.0-x86_64-windows-setup.exe')).toBe(
      'https://github.com/mkpoli/seokdok/releases/download/v0.1.0/seokdok-0.1.0-x86_64-windows-setup.exe',
    )
  })
})

describe('download hosting invariants', () => {
  test('every downloads.json entry matches the manifest version and covers required platforms', () => {
    const required = ['windows', 'linux', 'android', 'macos', 'ios']
    const groups = [
      ['seokdok', downloads],
      ['eumdok', downloads.eumdok],
    ]
    for (const [prefix, group] of groups) {
      for (const platform of required) {
        expect(group[platform]).toBeDefined()
      }
      const entries = Object.entries(group).filter(([k]) => k !== 'version' && k !== 'eumdok')
      for (const [, entry] of entries) {
        expect(entry.file).toStartWith(`${prefix}-${downloads.version}-`)
        expect(Number.isInteger(entry.size)).toBe(true)
        expect(entry.size).toBeGreaterThan(0)
      }
    }
  })

  test('legacy /downloads/* redirect is present for both sites', () => {
    const rule = '/downloads/* https://github.com/mkpoli/seokdok/releases/latest/download/:splat 302'
    expect(readFileSync(resolve(webDir, 'public/_redirects'), 'utf8')).toContain(rule)
    expect(readFileSync(resolve(webDir, 'scripts/eumdok-site.sh'), 'utf8')).toContain(rule)
  })

  test('Svelte components do not link to local /downloads/ paths', () => {
    const files = findSvelteFiles(resolve(webDir, 'src'))
    expect(files.length).toBeGreaterThan(0)
    for (const file of files) {
      expect(readFileSync(file, 'utf8')).not.toMatch(/href=["']\/?downloads\//)
    }
  })
})
