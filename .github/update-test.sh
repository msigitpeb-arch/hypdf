#!/usr/bin/env bash
# Builds an old version of the app and updates it from its update card to the bundles in target/bundles.
# Usage: update-test.sh linux-x64|mac-arm64|mac-x64|windows-x64
set -euo pipefail
platform="$1"
new="$PWD/target/bundles"
work="$PWD/target/update-test"
rm -rf "$work" && mkdir -p "$work" screens
version="$(node -p "require('./app/src-tauri/tauri.conf.json').version")"

# A key only for this test, so that the real one never has to be here.
export TAURI_SIGNING_PRIVATE_KEY_PASSWORD=""
bash scripts/app.sh signer generate --ci --password "" -w "$work/test.key" >/dev/null
cat > "$work/old.json" <<JSON
{ "version": "0.0.1",
  "plugins": { "updater": { "pubkey": "$(cat "$work/test.key.pub")",
    "endpoints": ["http://127.0.0.1:8765/latest.json"],
    "dangerousInsecureTransportProtocol": true } } }
JSON
case "$platform" in
  linux-*) bundles=deb,appimage ;;
  mac-*) bundles=app ;;
  windows-*) bundles=nsis ;;
esac
rm -rf target/dist/bundle
bash scripts/app.sh build --bundles "$bundles" --config "$work/old.json" -- --profile dist

# Offers one file of the new version to the installed old version.
offer() {
  TAURI_SIGNING_PRIVATE_KEY="$(cat "$work/test.key")" \
    bash scripts/app.sh signer sign "$new/$2" >/dev/null
  cat > "$new/latest.json" <<JSON
{ "version": "$version", "notes": "**Hyper PDF $version** · Test\n\n- **First.** Point", "platforms": { "$1": {
  "signature": "$(cat "$new/$2.sig")", "url": "http://127.0.0.1:8765/$2" } } }
JSON
  rm "$new/$2.sig"
}

# Waits until the command succeeds.
await() {
  for _ in $(seq 60); do "$@" && return; sleep 2; done
  echo "Timed out: $*" >&2; cat "$work/server.log" >&2; return 1
}

python3 -m http.server 8765 --bind 127.0.0.1 --directory "$new" > "$work/server.log" 2>&1 &
server=$!
trap 'kill "$server"; rm -f "$new/latest.json"' EXIT

# Takes a picture once the updated app shows its window.
reopened() {
  local start=$SECONDS
  sleep 2
  # The search fails when another window closes at that moment, such as the app before.
  until timeout 90 xdotool search --sync --onlyvisible --name 'Hyper PDF' >/dev/null; do
    ((SECONDS - start < 90)) || return 1
    sleep 1
  done
  echo "$1: window back after $((SECONDS - start)) s"
  sleep 4; import -window root "screens/$1.png"
  pgrep -x hyper-pdf; pkill -x hyper-pdf; sleep 2
}

# Presses "Update now" and then "Restart app", both in the lower right corner of the window.
press_update_linux() {
  local window
  window="$(timeout 90 xdotool search --sync --onlyvisible --name 'Hyper PDF' | head -1)"
  sleep 10; import -window root "screens/$1-card.png"
  eval "$(xdotool getwindowgeometry --shell "$window")"
  # Counted from the window, because the title bar shifts its place on the screen.
  xdotool mousemove --window "$window" "$((WIDTH - 150))" "$((HEIGHT - 64))" click 1
  sleep 5; import -window root "screens/$1-ready.png"
  xdotool click 1
  sleep 1; import -window root "screens/$1-pressed.png"
}

test_linux() {
  export DISPLAY=:98 WEBKIT_DISABLE_DMABUF_RENDERER=1
  Xvfb :98 -screen 0 1280x900x24 & sleep 1
  openbox & sleep 1

  export XDG_DATA_HOME="$work/appimage-data"
  offer linux-x86_64 "Hyper-PDF_${version}_amd64.AppImage"
  cp target/dist/bundle/appimage/*.AppImage "$work/Hyper.AppImage"
  "$work/Hyper.AppImage" > screens/update-appimage.log 2>&1 &
  press_update_linux update-appimage
  await cmp -s "$work/Hyper.AppImage" "$new/Hyper-PDF_${version}_amd64.AppImage"
  reopened update-appimage

  # Passwordless sudo stands in for the password that pkexec asks for on a desktop.
  export XDG_DATA_HOME="$work/deb-data"
  offer linux-x86_64-deb "Hyper-PDF_${version}_amd64.deb"
  sudo dpkg -i target/dist/bundle/deb/*.deb
  package="$(dpkg-deb -f target/dist/bundle/deb/*.deb Package)"
  hyper-pdf > screens/update-deb.log 2>&1 &
  press_update_linux update-deb
  has_version() { [[ "$(dpkg-query -W -f '${Version} ${Status}' "$package")" == "$version install ok installed" ]]; }
  await has_version
  reopened update-deb
}

test_macos() {
  local app="/Applications/Hyper PDF.app" arch=aarch64
  [[ "$platform" == mac-x64 ]] && arch=x86_64
  offer "darwin-$arch" "Hyper-PDF_${version}_${platform#mac-}.app.tar.gz"
  rm -rf "$app" && cp -R "target/dist/bundle/macos/Hyper PDF.app" /Applications/
  open -a "$app"
  sleep 10; screencapture -x screens/update-card.png
  await osascript .github/press-button.applescript "Update now"
  await osascript .github/press-button.applescript "Restart app"
  has_version() { [[ "$(defaults read "$app/Contents/Info" CFBundleShortVersionString)" == "$version" ]]; }
  await has_version
  sleep 10; screencapture -x screens/update.png
  codesign --verify --deep --strict "$app"
  pgrep -x "Hyper PDF"; pkill -x "Hyper PDF"
}

test_windows() {
  local app
  app="$(cygpath "$LOCALAPPDATA")/Hyper PDF/Hyper PDF.exe"
  offer windows-x86_64 "Hyper-PDF_${version}_x64-setup.exe"
  MSYS_NO_PATHCONV=1 target/dist/bundle/nsis/*-setup.exe /S
  "$app" > screens/update.log 2>&1 &
  sleep 10; powershell -File .github/screenshot.ps1 screens/update-card.png
  powershell -File .github/press-button.ps1 'Update now'
  local pressed
  pressed="$(date +%Y-%m-%dT%H:%M:%S)"
  powershell -File .github/press-button.ps1 'Restart app'
  powershell -File .github/watch-restart.ps1 -Since "$pressed"
  has_version() { powershell -Command "exit [int]((Get-Item '$(cygpath -w "$app")').VersionInfo.ProductVersion -ne '$version')"; }
  await has_version
  # The installer opens the new version by itself.
  powershell -File .github/press-button.ps1 'Merge PDF'
  sleep 2; powershell -File .github/screenshot.ps1 screens/update.png
  taskkill //IM 'Hyper PDF.exe' //F
}

case "$platform" in
  linux-*) test_linux ;;
  mac-*) test_macos ;;
  windows-*) test_windows ;;
esac
echo "Updated from 0.0.1 to $version"
