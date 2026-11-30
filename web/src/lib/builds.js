const RELEASES = 'https://github.com/mkpoli/seokdok/releases'

export const releaseTag = (version) => `v${version}`
export const releaseUrl = (version) => `${RELEASES}/tag/${releaseTag(version)}`
export const downloadUrl = (version, file) => `${RELEASES}/download/${releaseTag(version)}/${file}`

// The downloads of one platform: x64 and Arm64 as two entries when both exist,
// otherwise the single build, without an architecture label.
export const builds = (x64, arm64) => (arm64 ? [{ arch: 'x64', ...x64 }, { arch: 'Arm64', ...arm64 }] : [x64])
