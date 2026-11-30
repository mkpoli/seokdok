#!/usr/bin/env bash
# Package the Windows and Linux input methods of both products (x64 here, Arm64
# from CI), add their Android APKs and the macOS zip and iOS IPA, and stage them
# with SHA256SUMS.txt in target/releases/v<version>/ for GitHub Releases;
# web/src/lib/downloads.json records names and sizes for the sites.
#
# Usage: web/scripts/release.sh [--draft|--publish]
#   --draft    Create or update a draft GitHub Release v<version> with all staged files.
#   --publish  Create or update a published GitHub Release v<version> with all staged files.
#
# Needs cargo-xwin (or SEOKDOK_WIN_X64 / EUMDOK_WIN_X64), the fcitx5 headers
# (FCITX5_INCLUDE or pkg-config, or SEOKDOK_LINUX_X64 / EUMDOK_LINUX_X64) and gh.
# The APK is the signed release build from the Android workflow (artifact
# seokdok-release-apk of the latest successful push run on main); set SEOKDOK_APK
# to a local signed app-seokdok-release.apk to use that instead. The macOS zip is
# the ad-hoc signed app from the macOS workflow, or SEOKDOK_MACOS_ZIP, and the
# IPA the unsigned build from the iOS workflow, or SEOKDOK_IPA. The Windows
# installer takes the settings app the same way: see crates/seokdok-tsf/package.sh.
# 音讀 takes artifacts eumdok-release-apk and eumdok-settings-app, or EUMDOK_APK
# and EUMDOK_SETTINGS_APP, and Eumdok-unsigned-app and Eumdok-unsigned-ipa, or
# EUMDOK_MACOS_ZIP and EUMDOK_IPA. The Arm64 installers (windows-arm64.yml) and
# the aarch64 tarballs (fcitx5-aarch64.yml) are the artifacts of the latest
# successful push run of those workflows on main.
set -euo pipefail

[ $# -le 1 ] || { echo "usage: $0 [--draft|--publish]" >&2; exit 2; }
mode=""
case "${1:-}" in
  "") ;;
  --draft) mode="draft" ;;
  --publish) mode="publish" ;;
  *) echo "usage: $0 [--draft|--publish]" >&2; exit 2 ;;
esac

web="$(cd "$(dirname "$0")/.." && pwd)"
root="$(cd "$web/.." && pwd)"
cd "$root"
version=$(cargo metadata --no-deps --format-version 1 --manifest-path "$root/Cargo.toml" | jq -r '.packages[] | select(.name=="seokdok-ffi") | .version')
tag="v${version}"

win="seokdok-${version}-x86_64-windows-setup.exe"
linux="seokdok-${version}-x86_64-linux-fcitx5.tar.gz"
android="seokdok-${version}-android.apk"
ewin="eumdok-${version}-x86_64-windows-setup.exe"
elinux="eumdok-${version}-x86_64-linux-fcitx5.tar.gz"
eandroid="eumdok-${version}-android.apk"
macos="seokdok-${version}-macos.zip"
ios="seokdok-${version}-ios-unsigned.ipa"
emacos="eumdok-${version}-macos.zip"
eios="eumdok-${version}-ios-unsigned.ipa"

win_src="${SEOKDOK_WIN_X64:-}"
if [ -z "$win_src" ]; then
  "$root/crates/seokdok-tsf/package.sh"
  win_src="$root/target/stage/$win"
fi
[ -f "$win_src" ] || { echo "no Windows x64 installer at $win_src" >&2; exit 1; }

ewin_src="${EUMDOK_WIN_X64:-}"
if [ -z "$ewin_src" ]; then
  SEOKDOK_SETTINGS_APP="${EUMDOK_SETTINGS_APP:-}" "$root/crates/seokdok-tsf/package.sh" eumdok
  ewin_src="$root/target/stage/$ewin"
fi
[ -f "$ewin_src" ] || { echo "no 音讀 Windows x64 installer at $ewin_src" >&2; exit 1; }

linux_src="${SEOKDOK_LINUX_X64:-}"
if [ -z "$linux_src" ]; then
  "$root/crates/seokdok-fcitx5/package.sh"
  linux_src="$root/target/stage/$linux"
fi
[ -f "$linux_src" ] || { echo "no Linux x64 tarball at $linux_src" >&2; exit 1; }

elinux_src="${EUMDOK_LINUX_X64:-}"
if [ -z "$elinux_src" ]; then
  "$root/crates/seokdok-fcitx5/package.sh" eumdok
  elinux_src="$root/target/stage/$elinux"
fi
[ -f "$elinux_src" ] || { echo "no 音讀 Linux x64 tarball at $elinux_src" >&2; exit 1; }

tmp_root="$(mktemp -d)"
trap 'rm -rf "$tmp_root"' EXIT

apk="${SEOKDOK_APK:-}"
if [ -z "$apk" ]; then
  run=$(gh run list --workflow android.yml --branch main --status success --json databaseId,event -q '[.[] | select(.event == "push")][0].databaseId')
  gh run download "$run" --name seokdok-release-apk --dir "$tmp_root/apk" ||
    { echo "run $run has no seokdok-release-apk; the signing secrets are not set" >&2; exit 1; }
  apk="$tmp_root/apk/app-seokdok-release.apk"
fi
[ -f "$apk" ] || { echo "no APK at $apk" >&2; exit 1; }

eapk="${EUMDOK_APK:-}"
if [ -z "$eapk" ]; then
  run=$(gh run list --workflow android.yml --branch main --status success --json databaseId,event -q '[.[] | select(.event == "push")][0].databaseId')
  gh run download "$run" --name eumdok-release-apk --dir "$tmp_root/eapk" ||
    { echo "run $run has no eumdok-release-apk; the signing secrets are not set" >&2; exit 1; }
  eapk="$(ls "$tmp_root/eapk"/*.apk)"
fi
[ -f "$eapk" ] || { echo "no 音讀 APK at $eapk" >&2; exit 1; }

mac="${SEOKDOK_MACOS_ZIP:-}"
if [ -z "$mac" ]; then
  run=$(gh run list --workflow macos.yml --branch main --status success --json databaseId,event -q '[.[] | select(.event == "push")][0].databaseId')
  gh run download "$run" --name Seokdok-unsigned-app --dir "$tmp_root/mac"
  mac="$tmp_root/mac/Seokdok-unsigned.zip"
fi
[ -f "$mac" ] || { echo "no macOS zip at $mac" >&2; exit 1; }

ipa="${SEOKDOK_IPA:-}"
if [ -z "$ipa" ]; then
  run=$(gh run list --workflow ios.yml --branch main --status success --json databaseId,event -q '[.[] | select(.event == "push")][0].databaseId')
  gh run download "$run" --name Seokdok-unsigned-ipa --dir "$tmp_root/ipa"
  ipa="$tmp_root/ipa/Seokdok-unsigned.ipa"
fi
[ -f "$ipa" ] || { echo "no iOS IPA at $ipa" >&2; exit 1; }

emac="${EUMDOK_MACOS_ZIP:-}"
if [ -z "$emac" ]; then
  run=$(gh run list --workflow macos.yml --branch main --status success --json databaseId,event -q '[.[] | select(.event == "push")][0].databaseId')
  gh run download "$run" --name Eumdok-unsigned-app --dir "$tmp_root/emac"
  emac="$tmp_root/emac/Eumdok-unsigned.zip"
fi
[ -f "$emac" ] || { echo "no 音讀 macOS zip at $emac" >&2; exit 1; }

eipa="${EUMDOK_IPA:-}"
if [ -z "$eipa" ]; then
  run=$(gh run list --workflow ios.yml --branch main --status success --json databaseId,event -q '[.[] | select(.event == "push")][0].databaseId')
  gh run download "$run" --name Eumdok-unsigned-ipa --dir "$tmp_root/eipa"
  eipa="$tmp_root/eipa/Eumdok-unsigned.ipa"
fi
[ -f "$eipa" ] || { echo "no 音讀 iOS IPA at $eipa" >&2; exit 1; }

# Artifact $2 of the latest successful push run of workflow $1 on main, into directory $3.
# Refuses a run older than the last change to what it builds.
fetch_arm() {
  local run sha
  read -r run sha < <(gh run list --workflow "$1" --branch main --status success --json databaseId,event,headSha -q '[.[] | select(.event == "push")][0] | "\(.databaseId) \(.headSha)"')
  [ -n "$run" ] || { echo "no successful run of $1 on main" >&2; exit 1; }
  git -C "$root" diff --quiet "$sha" HEAD -- crates dict products windows Cargo.toml Cargo.lock \
    || { echo "$1 run $run built $sha, and its sources have changed since" >&2; exit 1; }
  gh run download "$run" --name "$2" --dir "$3"
}
arm="$tmp_root/arm"
mkdir -p "$arm"
winarm="seokdok-${version}-arm64-windows-setup.exe"
linuxarm="seokdok-${version}-aarch64-linux-fcitx5.tar.gz"
ewinarm="eumdok-${version}-arm64-windows-setup.exe"
elinuxarm="eumdok-${version}-aarch64-linux-fcitx5.tar.gz"
fetch_arm windows-arm64.yml seokdok-windows-arm64-installer "$arm"
fetch_arm windows-arm64.yml eumdok-windows-arm64-installer "$arm"
fetch_arm fcitx5-aarch64.yml seokdok-fcitx5-aarch64 "$arm"
fetch_arm fcitx5-aarch64.yml eumdok-fcitx5-aarch64 "$arm"
for f in "$winarm" "$linuxarm" "$ewinarm" "$elinuxarm"; do
  [ -f "$arm/$f" ] || { echo "no $f in the Arm64 artifacts" >&2; exit 1; }
done

out="$root/target/releases/$tag"
rm -rf "$out" "$web/public/downloads"
mkdir -p "$out"
cp "$win_src" "$out/$win"
cp "$ewin_src" "$out/$ewin"
cp "$linux_src" "$out/$linux"
cp "$elinux_src" "$out/$elinux"
cp "$apk" "$out/$android"
cp "$eapk" "$out/$eandroid"
cp "$mac" "$out/$macos"
cp "$ipa" "$out/$ios"
cp "$emac" "$out/$emacos"
cp "$eipa" "$out/$eios"
cp "$arm/$winarm" "$arm/$linuxarm" "$arm/$ewinarm" "$arm/$elinuxarm" "$out/"

(cd "$out" && LC_ALL=C sha256sum *) >"$tmp_root/SHA256SUMS.txt"
mv "$tmp_root/SHA256SUMS.txt" "$out/SHA256SUMS.txt"

size() { stat -c %s "$out/$1"; }
jq -n --arg v "$version" \
  --arg w "$win" --arg l "$linux" --arg a "$android" --arg m "$macos" --arg i "$ios" \
  --arg wa "$winarm" --arg la "$linuxarm" \
  --arg ew "$ewin" --arg el "$elinux" --arg ea "$eandroid" --arg em "$emacos" --arg ei "$eios" \
  --arg ewa "$ewinarm" --arg ela "$elinuxarm" \
  --argjson ws "$(size "$win")" --argjson ls "$(size "$linux")" --argjson as "$(size "$android")" \
  --argjson ms "$(size "$macos")" --argjson is "$(size "$ios")" \
  --argjson was "$(size "$winarm")" --argjson las "$(size "$linuxarm")" \
  --argjson ews "$(size "$ewin")" --argjson els "$(size "$elinux")" --argjson eas "$(size "$eandroid")" \
  --argjson ems "$(size "$emacos")" --argjson eis "$(size "$eios")" \
  --argjson ewas "$(size "$ewinarm")" --argjson elas "$(size "$elinuxarm")" \
  '{
    version: $v,
    windows: {file: $w, size: $ws},
    windowsArm64: {file: $wa, size: $was},
    linux: {file: $l, size: $ls},
    linuxArm64: {file: $la, size: $las},
    android: {file: $a, size: $as},
    macos: {file: $m, size: $ms},
    ios: {file: $i, size: $is},
    eumdok: {
      windows: {file: $ew, size: $ews},
      windowsArm64: {file: $ewa, size: $ewas},
      linux: {file: $el, size: $els},
      linuxArm64: {file: $ela, size: $elas},
      android: {file: $ea, size: $eas},
      macos: {file: $em, size: $ems},
      ios: {file: $ei, size: $eis}
    }
  }' >"$web/src/lib/downloads.json"

cat "$web/src/lib/downloads.json"
echo "Staged $(ls -1 "$out" | wc -l) files in $out"

if [ -n "$mode" ]; then
  if gh release view "$tag" >/dev/null 2>&1; then
    is_draft=$(gh release view "$tag" --json isDraft -q .isDraft)
    if [ "$mode" = draft ] && [ "$is_draft" = "false" ]; then
      echo "release $tag is already published; pass --publish to update it" >&2
      exit 1
    fi
    gh release upload "$tag" "$out"/* --clobber
    if [ "$mode" = publish ] && [ "$is_draft" = "true" ]; then
      gh release edit "$tag" --draft=false
    fi
  else
    flags=(--title "Seokdok 釋讀 $tag" --target main --generate-notes)
    [ "$mode" = draft ] && flags+=(--draft)
    gh release create "$tag" "$out"/* "${flags[@]}"
  fi
fi
