import { describe, expect, test } from 'bun:test'
import { builds, downloadUrl, releaseTag, releaseUrl } from './builds.js'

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
