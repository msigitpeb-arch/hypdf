#!/usr/bin/env bash
# Builds the Windows installer of the version in tauri.conf.json, signs it and publishes it on
# GitHub. Installed apps then update themselves. `--dry-run` stops before publishing.
set -euo pipefail
source "$(dirname "$0")/build-env.sh"
cd "$root"
repo=msigitpeb-arch/hypdf
key="${HYPER_PDF_KEY:-$HOME/.tauri/hyper-pdf.key}"
version="$(node -p "require('./app/src-tauri/tauri.conf.json').version")"
out="$root/target/release-$version"

notes="$root/docs/releases/$version.md"
[[ -f "$notes" ]] || { echo "Describe the version first: $notes" >&2; exit 1; }
[[ -f "$key" ]] || { echo "The signing key is missing: $key" >&2; exit 1; }
if [[ "${1:-}" != "--dry-run" ]]; then
  git fetch --quiet origin
  [[ "$(git rev-parse HEAD)" == "$(git rev-parse origin/main)" ]] && git diff --quiet HEAD ||
    { echo "Release from a pushed main without local changes." >&2; exit 1; }
  if gh release view "v$version" --repo "$repo" >/dev/null 2>&1; then
    echo "v$version is already published. Raise the version in tauri.conf.json first." >&2
    exit 1
  fi
fi

TAURI_SIGNING_PRIVATE_KEY="$(cat "$key")" TAURI_SIGNING_PRIVATE_KEY_PASSWORD="" \
  bash scripts/app.sh build --bundles nsis \
  --config '{"bundle":{"createUpdaterArtifacts":true}}' -- --profile dist

installer="Hyper-PDF_${version}_x64-setup.exe"
mkdir -p "$out"
built="target/dist/bundle/nsis/Hyper PDF_${version}_x64-setup.exe"
cp "$built" "$out/$installer"
node - "$version" "$built.sig" "https://github.com/$repo/releases/download/v$version/$installer" \
  > "$out/latest.json" <<'JS'
const [version, signature, url] = process.argv.slice(2);
const platforms = {
  'windows-x86_64': { signature: require('fs').readFileSync(signature, 'utf8'), url },
};
console.log(JSON.stringify({ version, pub_date: new Date().toISOString(), platforms }, null, 2));
JS
(cd "$out" && sha256sum "$installer" > SHA256SUMS)
echo "Ready in $out"
[[ "${1:-}" == "--dry-run" ]] && exit 0

gh release create "v$version" --repo "$repo" --target "$(git rev-parse HEAD)" \
  --title "Hyper PDF $version" --notes-file "$notes" --generate-notes \
  "$out/$installer" "$out/latest.json" "$out/SHA256SUMS"
