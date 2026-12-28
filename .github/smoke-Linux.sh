#!/usr/bin/env bash
# Installs the package, opens a PDF with the keyboard and takes screenshots.
set -euo pipefail
mkdir -p screens
sudo apt-get install -y ./target/dist/bundle/deb/*.deb
find /usr/lib -name libpdfium.so
target/release/pdf-tools merge -o /tmp/merged.pdf crates/pdf-engine/tests/fixtures/links_{a,b}.pdf
target/release/pdf-tools verify -r /tmp/merged.pdf crates/pdf-engine/tests/fixtures/links_{a,b}.pdf \
  --pdfium "$(find /usr/lib -name libpdfium.so | head -1)"

export DISPLAY=:99 WEBKIT_DISABLE_DMABUF_RENDERER=1
Xvfb :99 -screen 0 1440x960x24 & sleep 1
openbox & sleep 1
window() {
  local start=$SECONDS
  # The search fails when another window closes at that moment, such as the app before.
  until timeout 90 xdotool search --sync --onlyvisible --name 'Hyper PDF' >/dev/null; do
    ((SECONDS - start < 90)) || return 1
    sleep 1
  done
  echo "Window after $((SECONDS - start)) s"
}
shot() { sleep "${2:-2}"; import -window root "screens/$1.png"; }
# Counted from the window. Reading the buttons through AT-SPI made the app hang here.
click() {
  xdotool mousemove --window "$(xdotool search --onlyvisible --name 'Hyper PDF' | head -1)" "$1" "$2" click 1
  sleep 1
}
pdf="$PWD/crates/pdf-engine/tests/fixtures/mixed_pages.pdf"
open_in() {
  xdotool key ctrl+k; xdotool type "$1"; xdotool key Return; shot "$1-tool"
  xdotool key Tab Tab Return; shot "$1-dialog"
  # The first key opens the address field, which would lose keys typed at once.
  xdotool type /; sleep 1; xdotool type --delay 40 "${pdf#/}"; sleep 1; xdotool key Return; shot "$1-pages" 4
}

hyper-pdf > screens/app.log 2>&1 &
app=$!
window
shot home 5
open_in multi
mkdir -p /tmp/saved
click 1175 635; shot save
xdotool type --delay 40 /tmp/saved/out; sleep 1; xdotool key Return
# The saved copy must show exactly the pages of the original.
for _ in $(seq 30); do [[ -n "$(ls /tmp/saved/*.pdf 2>/dev/null)" ]] && break; sleep 2; done
sleep 3; shot saved 0
target/release/pdf-tools verify -r /tmp/saved/*.pdf "$pdf"
kill -0 "$app" && kill "$app"; wait "$app" || true

hyper-pdf > screens/sign.log 2>&1 &
app=$!
window
sleep 5; open_in sign
click 1022 337; click 1081 421; xdotool type --delay 40 'Budi Santoso'; shot sign-styles
xdotool key Return; shot sign-placed
kill -0 "$app" && kill "$app"; wait "$app" || true

chmod +x target/dist/bundle/appimage/*.AppImage
target/dist/bundle/appimage/*.AppImage > screens/appimage.log 2>&1 &
app=$!
window
shot appimage 6
kill -0 "$app"; kill "$app"
