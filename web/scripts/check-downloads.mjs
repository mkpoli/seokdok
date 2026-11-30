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
//   return 302 redirects to releases/latest/download/*, and that the redirect
//   target itself resolves to 200 with the expected binary size.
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
  if (typeof manifest?.version !== 'string' || !manifest.version.trim()) {
    throw new Error('downloads.json is missing a valid version string')
  }
  const entries = []
  const addEntry = (key, val) => {
    if (!val || typeof val !== 'object' || typeof val.file !== 'string' || !val.file.trim() || !Number.isInteger(val.size) || val.size <= 0) {
      throw new Error(`malformed downloads.json entry: ${key}`)
    }
    entries.push({ key, file: val.file, size: val.size })
  }
  for (const [key, val] of Object.entries(manifest)) {
    if (key === 'version') continue
    if (key === 'eumdok') {
      if (!val || typeof val !== 'object') throw new Error('downloads.json.eumdok must be an object')
      for (const [ek, ev] of Object.entries(val)) addEntry(`eumdok.${ek}`, ev)
    } else {
      addEntry(key, val)
    }
  }
  return entries
}

async function fetchWithRetry(url, init, attempts = 3) {
  let lastErr
  for (let i = 0; i < attempts; i++) {
    try {
      const res = await fetch(url, { ...init, signal: AbortSignal.timeout(15000) })
      if ((res.status === 429 || res.status >= 500) && i + 1 < attempts) {
        await Bun.sleep(1000 * (i + 1))
        continue
      }
      return res
    } catch (err) {
      lastErr = err
      if (i + 1 < attempts) await Bun.sleep(1000 * (i + 1))
    }
  }
  throw lastErr
}

function parseContentLength(res) {
  const raw = res.headers.get('content-length')
  return raw && /^\d+$/.test(raw) ? Number(raw) : null
}

async function verifyBinaryHead(key, file, size, url) {
  const res = await fetchWithRetry(url, { method: 'HEAD', redirect: 'follow' })
  const type = res.headers.get('content-type') ?? ''
  const len = parseContentLength(res)
  if (!res.ok) return `${key} (${file}): HTTP ${res.status} at ${url}`
  if (type.toLowerCase().includes('text/html')) return `${key} (${file}): served as ${type} instead of binary at ${url}`
  if (len === null || len !== size) return `${key} (${file}): Content-Length ${len ?? 'missing'} != downloads.json size ${size}`
  return null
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
  let idx = 0
  const workers = Array.from({ length: Math.min(4, entries.length) }, async () => {
    while (idx < entries.length) {
      const { key, file, size } = entries[idx++]
      const url = downloadUrl(downloads.version, file)
      try {
        const err = await verifyBinaryHead(key, file, size, url)
        if (err) failures.push(err)
      } catch (err) {
        failures.push(`${key} (${file}): ${err.message} (${url})`)
      }
    }
  })
  await Promise.all(workers)

  if (failures.length) {
    console.error('Download verification failed (publish the GitHub Release before deploying):')
    for (const f of failures) console.error(`  - ${f}`)
    process.exit(1)
  }
  console.log(`OK: all ${entries.length} v${downloads.version} release assets verified on GitHub Releases`)
}

async function checkLiveRedirects() {
  listEntries(downloads)
  const targets = [
    { key: 'windows', site: 'seokdok.mkpo.li', ...downloads.windows },
    { key: 'eumdok.windows', site: 'eumdok.mkpo.li', ...downloads.eumdok.windows },
  ]
  const failures = []
  await Promise.all(
    targets.map(async ({ key, site, file, size }) => {
      const url = `https://${site}/downloads/${file}`
      const expected = `https://github.com/mkpoli/seokdok/releases/latest/download/${file}`
      try {
        let res
        for (let i = 0; i < 3; i++) {
          res = await fetchWithRetry(url, { method: 'HEAD', redirect: 'manual' })
          if (res.status === 302 && res.headers.get('location') === expected) break
          if (i < 2) await Bun.sleep(1500 * (i + 1))
        }
        const location = res.headers.get('location') ?? ''
        const type = res.headers.get('content-type') ?? ''
        if (res.status !== 302 || location !== expected) {
          failures.push(`${url}: expected 302 -> ${expected}, got HTTP ${res.status} (${type}, location=${location || 'none'})`)
          return
        }
        const targetErr = await verifyBinaryHead(`${key} (latest)`, file, size, expected)
        if (targetErr) failures.push(targetErr)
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
  console.log('OK: live /downloads/* redirects and latest targets verified on seokdok.mkpo.li and eumdok.mkpo.li')
}

if (liveOnly) {
  await checkLiveRedirects()
} else {
  await checkReleaseAssets()
}
