#!/usr/bin/env bash
# Signs the bundles in a folder and publishes them on GitHub as the version in tauri.conf.json.
# Installed apps then offer that version. GitHub Actions runs this for every new version on main.
# Usage: TAURI_SIGNING_PRIVATE_KEY=... release.sh FOLDER [--dry-run] [--without-apple-silicon]
set -euo pipefail
cd "$(dirname "$0")/.."
repo=msigitpeb-arch/hypdf
version="$(node -p "require('./app/src-tauri/tauri.conf.json').version")"
notes="docs/releases/$version.md"
out="$(cd "$1" && pwd)"
shift

dry_run= skipped=
for option; do
  case "$option" in
    --dry-run) dry_run=1 ;;
    --without-apple-silicon) skipped=arm64 ;;
    *) echo "Unknown option: $option" >&2; exit 1 ;;
  esac
done

fail() { echo "$1" >&2; exit 1; }
[[ -f "$notes" ]] || fail "Describe the version first: $notes"
[[ -n "${TAURI_SIGNING_PRIVATE_KEY:-}" ]] || fail "The secret TAURI_SIGNING_PRIVATE_KEY is missing."
for ending in x64-setup.exe arm64.dmg arm64.app.tar.gz x64.dmg x64.app.tar.gz amd64.deb amd64.AppImage; do
  [[ -n "$skipped" && "$ending" == "$skipped"* ]] && continue
  [[ -f "$out/Hyper-PDF_${version}_$ending" ]] || fail "Hyper-PDF_${version}_$ending is missing."
done

# A line break after the key, as some shells add one, would make it unreadable.
TAURI_SIGNING_PRIVATE_KEY="$(tr -d '\r\n' <<< "$TAURI_SIGNING_PRIVATE_KEY")"
export TAURI_SIGNING_PRIVATE_KEY TAURI_SIGNING_PRIVATE_KEY_PASSWORD=""
for file in "$out"/*.{exe,AppImage,deb,app.tar.gz}; do
  (cd app && npx tauri signer sign "$(cygpath -m "$file" 2>/dev/null || echo "$file")" >/dev/null)
done
node scripts/latest-json.mjs "$version" "$out" \
  "https://github.com/$repo/releases/download/v$version" $skipped > "$out/latest.json"
rm "$out"/*.sig
(cd "$out" && sums="$(sha256sum -- *)" && echo "$sums" > SHA256SUMS)
ls -l "$out"
[[ -z "$dry_run" ]] || exit 0

gh release create "v$version" --repo "$repo" --target "$(git rev-parse HEAD)" \
  --title "Hyper PDF $version" --notes-file "$notes" --generate-notes "$out"/*
