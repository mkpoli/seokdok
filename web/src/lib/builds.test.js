import { describe, expect, test } from 'bun:test'
import { readFileSync } from 'node:fs'
import { dirname, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import { builds, downloadUrl, releaseTag, releaseUrl } from './builds.js'
import downloads from './downloads.json'

const webDir = resolve(dirname(fileURLToPath(import.meta.url)), '../..')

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
  test('every downloads.json entry matches the manifest version and has a positive integer size', () => {
    const groups = [
      ['seokdok', Object.entries(downloads).filter(([k]) => k !== 'version' && k !== 'eumdok')],
      ['eumdok', Object.entries(downloads.eumdok)],
    ]
    for (const [prefix, entries] of groups) {
      expect(entries.length).toBeGreaterThan(0)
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

  test('download buttons do not link to local /downloads/ paths', () => {
    for (const rel of ['src/ui/Install.svelte', 'src/ui/Eumdok.svelte', 'src/EumdokPage.svelte']) {
      expect(readFileSync(resolve(webDir, rel), 'utf8')).not.toContain('/downloads/')
    }
  })
})
