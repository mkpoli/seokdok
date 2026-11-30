#!/usr/bin/env bun
// Pre- and post-deploy checks for release downloads.
//
// Default (pre-deploy):
//   1. Refuses a stale web/public/downloads/ directory that would be copied into
//      dist/, shadow _redirects, or hit Cloudflare's 25 MiB asset limit.
//   2. Verifies every file in src/lib/downloads.json is live on GitHub Releases,
//      is not served as text/html, and matches the recorded byte size.
//
// --live (post-deploy):
//   Verifies legacy /downloads/* URLs on seokdok.mkpo.li and eumdok.mkpo.li
//   return 302 redirects to GitHub Releases rather than the SPA index.html.
import { existsSync, readFileSync } from 'node:fs'
import { dirname, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import { downloadUrl } from '../src/lib/builds.js'

const webDir = resolve(dirname(fileURLToPath(import.meta.url)), '..')
const downloads = JSON.parse(readFileSync(resolve(webDir, 'src/lib/downloads.json'), 'utf8'))
const liveOnly = process.argv.includes('--live')

if (process.argv.length > 3 || (process.argv.length === 3 && !liveOnly)) {
  console.error('usage: bun scripts/check-downloads.mjs [--live]')
  process.exit(2)
}

function listEntries(manifest) {
  const entries = []
  for (const [key, val] of Object.entries(manifest)) {
    if (key === 'version') continue
    if (key === 'eumdok') {
      for (const [ek, ev] of Object.entries(val)) entries.push({ key: `eumdok.${ek}`, ...ev })
    } else if (val && typeof val === 'object' && 'file' in val) {
      entries.push({ key, ...val })
    }
  }
  return entries
}

async function checkReleaseAssets() {
  const staleDir = resolve(webDir, 'public/downloads')
  if (existsSync(staleDir)) {
    console.error(`ERROR: stale ${staleDir} exists. Remove it before deploying; binaries live on GitHub Releases.`)
    process.exit(1)
  }

  const entries = listEntries(downloads)
  if (!entries.length) {
    console.error('ERROR: downloads.json has no download entries')
    process.exit(1)
  }

  const failures = []
  await Promise.all(
    entries.map(async ({ key, file, size }) => {
      const url = downloadUrl(downloads.version, file)
      try {
        const res = await fetch(url, { method: 'HEAD', redirect: 'follow', signal: AbortSignal.timeout(15000) })
        const type = res.headers.get('content-type') ?? ''
        const len = Number(res.headers.get('content-length'))
        if (!res.ok) {
          failures.push(`${key} (${file}): HTTP ${res.status} at ${url}`)
        } else if (type.toLowerCase().includes('text/html')) {
          failures.push(`${key} (${file}): served as ${type} instead of binary at ${url}`)
        } else if (len !== size) {
          failures.push(`${key} (${file}): Content-Length ${len} != downloads.json size ${size}`)
        }
      } catch (err) {
        failures.push(`${key} (${file}): ${err.message} (${url})`)
      }
    }),
  )

  if (failures.length) {
    console.error('Download verification failed (publish the GitHub Release before deploying):')
    for (const f of failures) console.error(`  - ${f}`)
    process.exit(1)
  }
  console.log(`OK: all ${entries.length} v${downloads.version} release assets verified on GitHub Releases`)
}

async function checkLiveRedirects() {
  const targets = [
    { site: 'seokdok.mkpo.li', file: downloads.windows.file },
    { site: 'eumdok.mkpo.li', file: downloads.eumdok.windows.file },
  ]
  const failures = []
  await Promise.all(
    targets.map(async ({ site, file }) => {
      const url = `https://${site}/downloads/${file}`
      const expected = `https://github.com/mkpoli/seokdok/releases/latest/download/${file}`
      try {
        const res = await fetch(url, { method: 'HEAD', redirect: 'manual', signal: AbortSignal.timeout(15000) })
        const location = res.headers.get('location') ?? ''
        const type = res.headers.get('content-type') ?? ''
        if (res.status !== 302 || location !== expected) {
          failures.push(`${url}: expected 302 -> ${expected}, got HTTP ${res.status} (${type}, location=${location || 'none'})`)
        }
      } catch (err) {
        failures.push(`${url}: ${err.message}`)
      }
    }),
  )

  if (failures.length) {
    console.error('Live /downloads/* redirect verification failed:')
    for (const f of failures) console.error(`  - ${f}`)
    process.exit(1)
  }
  console.log('OK: live /downloads/* redirects verified on seokdok.mkpo.li and eumdok.mkpo.li')
}

if (liveOnly) {
  await checkLiveRedirects()
} else {
  await checkReleaseAssets()
}
