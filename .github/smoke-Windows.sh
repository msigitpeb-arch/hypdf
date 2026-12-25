#!/usr/bin/env bash
# Installs the app from its installer, opens a tool and goes back.
set -euo pipefail
mkdir -p screens
MSYS_NO_PATHCONV=1 target/bundles/*-setup.exe /S
"$(cygpath "$LOCALAPPDATA")/Hyper PDF/Hyper PDF.exe" > screens/app.log 2>&1 &
powershell -File .github/press-button.ps1 'Merge PDF'
sleep 2; powershell -File .github/screenshot.ps1 screens/tool.png
powershell -File .github/press-button.ps1 'Back to tools'
sleep 2; powershell -File .github/screenshot.ps1 screens/home.png
taskkill //IM 'Hyper PDF.exe' //F
