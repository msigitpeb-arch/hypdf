#!/usr/bin/env bash
# Puts the PDFium library for this computer in .tools, where the app and the bundles expect it.
set -euo pipefail
cd "$(dirname "$0")/.."

case "$(uname -s)-$(uname -m)" in
  Linux-x86_64)
    name=linux-x64 library=lib/libpdfium.so
    sum=1470e21b8b4a3b4ad7f85684e2da11d94f3b69a86d81dee11b9b6709d927ac1d ;;
  Darwin-arm64)
    name=mac-arm64 library=lib/libpdfium.dylib
    sum=52e94ca5aa8847934330daf3f8150c190682c5ca93831468794f8b90d4392e40 ;;
  Darwin-x86_64)
    name=mac-x64 library=lib/libpdfium.dylib
    sum=6dedf83990e0e3d6b7c93c9e7589c5a126b0ae14b7464d76120cff7a26afb18b ;;
  MINGW*-x86_64)
    name=win-x64 library=bin/pdfium.dll
    sum=73cc0de638ac2095e7445bf56a38200a5b7c7ca0e9f4ba144598f2457377ac08 ;;
  *) echo "No PDFium build is set up for $(uname -sm)." >&2; exit 1 ;;
esac

folder="$(mktemp -d)"
trap 'rm -rf "$folder"' EXIT
curl --fail --silent --show-error --location --retry 3 --output "$folder/pdfium.tgz" \
  "https://github.com/bblanchon/pdfium-binaries/releases/download/chromium%2F7881/pdfium-$name.tgz"
if command -v sha256sum >/dev/null; then check=(sha256sum); else check=(shasum -a 256); fi
echo "$sum  $folder/pdfium.tgz" | "${check[@]}" --check --quiet -
tar -xzf "$folder/pdfium.tgz" -C "$folder" "$library"
mkdir -p .tools
cp "$folder/$library" .tools/
echo ".tools/$(basename "$library")"
