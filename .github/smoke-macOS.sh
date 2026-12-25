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
events() { osascript -e "tell application \"System Events\" to $1"; }
dialog() { [[ "$(events 'exists sheet 1 of window 1 of process "Hyper PDF"')" == true ]]; }

# Waits until the command succeeds. The Intel machines can be very slow.
await() {
  for _ in $(seq 60); do "$@" && return; sleep 1; done
  echo "Timed out: $*" >&2; return 1
}
button() { await osascript .github/press-button.applescript "$1"; }

# Types a path into the open file dialog and confirms until the dialog closes.
enter_path() {
  await dialog; sleep 3
  events 'keystroke "g" using {command down, shift down}'; sleep 3
  events "keystroke \"$1\""; sleep 3
  for _ in $(seq 20); do
    dialog || return 0
    events 'key code 36'; sleep 4
  done
  echo "The dialog does not close." >&2; return 1
}

"$app/Contents/MacOS/Hyper PDF" > screens/app.log 2>&1 &
pid=$!
# Also after a failure, because the update test starts the app again.
trap 'kill "$pid" 2>/dev/null || true' EXIT
shot home 8
open -a "$app"
button 'PDF Multi Tool'; shot tool
button 'Click to select'; await dialog; shot dialog
pdf="$PWD/crates/pdf-engine/tests/fixtures/mixed_pages.pdf"
enter_path "$pdf"; shot pages 4

mkdir -p /tmp/saved
button 'Save new PDF'; await dialog; shot save
enter_path /tmp/saved
# The saved copy must show exactly the pages of the original.
for _ in $(seq 30); do [[ -n "$(ls /tmp/saved/*.pdf 2>/dev/null)" ]] && break; sleep 2; done
sleep 3; shot saved 0
target/release/pdf-tools verify -r /tmp/saved/*.pdf "$pdf"
kill -0 "$pid"
