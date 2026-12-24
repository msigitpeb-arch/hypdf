#!/usr/bin/env bash
# Installs the app from the disk image, opens a PDF with the keyboard and takes screenshots.
set -euo pipefail
mkdir -p screens
hdiutil attach -nobrowse -mountpoint /tmp/hyper target/dist/bundle/dmg/*.dmg
cp -R "/tmp/hyper/Hyper PDF.app" /Applications/
hdiutil detach /tmp/hyper
app="/Applications/Hyper PDF.app"
codesign --verify --deep --strict --verbose=2 "$app"
target/release/pdf-tools merge -o /tmp/merged.pdf crates/pdf-engine/tests/fixtures/links_{a,b}.pdf
target/release/pdf-tools verify -r /tmp/merged.pdf crates/pdf-engine/tests/fixtures/links_{a,b}.pdf \
  --pdfium "$app/Contents/Resources/libpdfium.dylib"

shot() { sleep "${2:-2}"; screencapture -x "screens/$1.png"; }
press() { osascript -e "tell application \"System Events\" to $1"; }
"$app/Contents/MacOS/Hyper PDF" > screens/app.log 2>&1 &
pid=$!
shot home 8
open -a "$app"
press 'keystroke "k" using command down' || { echo "No permission to press keys here."; kill "$pid"; exit 0; }
press 'keystroke "multi"'; press 'key code 36'; shot tool
press 'key code 48'; press 'key code 48'; press 'key code 36'; shot dialog 3
press 'keystroke "/"'; sleep 1
press "keystroke \"${PWD#/}/crates/pdf-engine/tests/fixtures/mixed_pages.pdf\""; sleep 1
press 'key code 36'; sleep 1; press 'key code 36'; shot pages 4
kill -0 "$pid"; kill "$pid"
