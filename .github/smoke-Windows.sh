#!/usr/bin/env bash
# Installs the app from its installer, opens it and looks at the page it shows.
set -euo pipefail
mkdir -p screens
MSYS_NO_PATHCONV=1 target/bundles/*-setup.exe /S
app="$(cygpath "$LOCALAPPDATA")/Hyper PDF/Hyper PDF.exe"
for _ in $(seq 30); do [[ -f "$app" ]] && break; sleep 2; done
export WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=9222
"$app" > screens/app.log 2>&1 &
for _ in $(seq 30); do
  curl --silent http://127.0.0.1:9222/json > screens/pages.json && grep -q '"title": "Hyper PDF"' screens/pages.json && break
  sleep 2
done
grep '"title": "Hyper PDF"' screens/pages.json
taskkill //IM "Hyper PDF.exe" //F
