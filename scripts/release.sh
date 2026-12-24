#!/usr/bin/env bash
# Publishes the version in tauri.conf.json on GitHub, for Windows, macOS and Linux. Installed
# apps then update themselves. `--dry-run` stops before publishing. The Windows installer is
# built here, the others come from GitHub Actions. All are signed here, so that the key never
# leaves this computer.
# `--without-apple-silicon RUN` publishes the other bundles of that run, for when GitHub has no
# machine to test on.
set -euo pipefail
source "$(dirname "$0")/build-env.sh"
cd "$root"
repo=msigitpeb-arch/hypdf
key="${HYPER_PDF_KEY:-$HOME/.tauri/hyper-pdf.key}"
version="$(node -p "require('./app/src-tauri/tauri.conf.json').version")"
commit="$(git rev-parse HEAD)"
out="$root/target/release-$version"

dry_run= run= skipped=
while (($#)); do
  case "$1" in
    --dry-run) dry_run=1 ;;
    --without-apple-silicon) run="${2:?the number of the run}" skipped=arm64; shift ;;
    *) echo "Unknown option: $1" >&2; exit 1 ;;
  esac
  shift
done

fail() { echo "$1" >&2; exit 1; }
notes="docs/releases/$version.md"
[[ -f "$notes" ]] || fail "Describe the version first: $notes"
[[ -f "$key" ]] || fail "The signing key is missing: $key"
git diff --quiet HEAD || fail "Commit your changes first."
if [[ -z "$dry_run" ]]; then
  git fetch --quiet origin
  [[ "$commit" == "$(git rev-parse origin/main)" ]] || fail "Release from a pushed main."
  if gh release view "v$version" --repo "$repo" >/dev/null 2>&1; then
    fail "v$version is already published. Raise the version in tauri.conf.json first."
  fi
fi
if [[ -n "$skipped" ]]; then
  tested="$(gh run view "$run" --repo "$repo" --json headSha --jq .headSha)"
  # Only files that do not end up in the app may differ from what was tested.
  git diff --quiet "$tested" "$commit" -- . ':!docs' ':!README.md' \
    ':!scripts/release.sh' ':!scripts/latest-json.mjs' || fail "The app changed since run $run."
  passed="$(gh run view "$run" --repo "$repo" --json jobs --jq \
    '[.jobs[] | select(.name != "mac-arm64") | .conclusion == "success"] | length > 0 and all')"
  [[ "$passed" == true ]] || fail "Run $run has not passed on the other systems."
else
  run="$(gh run list --repo "$repo" --workflow bundles.yml --commit "$commit" --status success \
    --limit 1 --json databaseId --jq '.[0].databaseId // empty')"
  [[ -n "$run" ]] || fail "GitHub Actions has no finished bundles for $commit yet."
fi

rm -rf "$out" && mkdir -p "$out/download"
gh run download "$run" --repo "$repo" --pattern 'bundles-*' --dir "$out/download"
[[ -z "$skipped" ]] || rm -rf "$out/download/bundles-mac-arm64"
mv "$out"/download/*/* "$out/" && rm -r "$out/download"
bash scripts/app.sh build --bundles nsis -- --profile dist
cp "target/dist/bundle/nsis/Hyper PDF_${version}_x64-setup.exe" \
  "$out/Hyper-PDF_${version}_x64-setup.exe"

export TAURI_SIGNING_PRIVATE_KEY_PASSWORD=""
for file in "$out"/*.{exe,AppImage,deb,app.tar.gz}; do
  TAURI_SIGNING_PRIVATE_KEY="$(cat "$key")" bash scripts/app.sh signer sign \
    "$(cygpath -m "$file" 2>/dev/null || echo "$file")" >/dev/null
done
node scripts/latest-json.mjs "$version" "$out" \
  "https://github.com/$repo/releases/download/v$version" $skipped > "$out/latest.json"
rm "$out"/*.sig
(cd "$out" && sha256sum -- * > "$root/target/SHA256SUMS" && mv "$root/target/SHA256SUMS" .)
echo "Ready in $out"
[[ -z "$dry_run" ]] || exit 0

gh release create "v$version" --repo "$repo" --target "$commit" --title "Hyper PDF $version" \
  --notes-file "$notes" --generate-notes "$out"/*
