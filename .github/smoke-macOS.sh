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
pdf="$PWD/crates/pdf-engine/tests/fixtures/mixed_pages.pdf"
# The Intel machines are slow, hence the long pauses.
press 'keystroke "/"'; sleep 3
press "keystroke \"${pdf#/}\""; sleep 4
press 'key code 36'; sleep 4; press 'key code 36'; shot pages 8

mkdir -p /tmp/saved
osascript <<'APPLESCRIPT'
tell application "System Events" to tell process "Hyper PDF"
  set found to {}
  set elements to entire contents of window 1
  repeat with element in elements
    try
      if role of element is "AXButton" then
        set label to (name of element as text) & "/" & (description of element as text)
        set end of found to label
        if label contains "Save new PDF" then
          click element
          return "Clicked " & label
        end if
      end if
    end try
  end repeat
  error "There is no save button among " & (count of elements) & " elements: " & (found as text)
end tell
APPLESCRIPT
shot save 4
press 'keystroke "g" using {command down, shift down}'; sleep 3
press 'keystroke "/tmp/saved"'; sleep 3
press 'key code 36'; sleep 3; press 'key code 36'
# The saved copy must show exactly the pages of the original.
for _ in $(seq 30); do [[ -n "$(ls /tmp/saved/*.pdf 2>/dev/null)" ]] && break; sleep 2; done
sleep 3; shot saved 0
target/release/pdf-tools verify -r /tmp/saved/*.pdf "$pdf"
kill -0 "$pid"; kill "$pid"
