#!/usr/bin/env bash
# Puts the bundles of this computer in target/bundles under the names they are published with.
set -euo pipefail
cd "$(dirname "$0")/.."
platform="$1"
version="$(node -p "require('./app/src-tauri/tauri.conf.json').version")"
out="$PWD/target/bundles"
rm -rf "$out" && mkdir -p "$out"
cd target/dist/bundle
case "$platform" in
  linux-x64)
    cp deb/*.deb "$out/Hyper-PDF_${version}_amd64.deb"
    cp appimage/*.AppImage "$out/Hyper-PDF_${version}_amd64.AppImage" ;;
  mac-*)
    cp dmg/*.dmg "$out/Hyper-PDF_${version}_${platform#mac-}.dmg"
    # Installed apps update from this archive; the disk image is for the first installation.
    COPYFILE_DISABLE=1 tar -czf "$out/Hyper-PDF_${version}_${platform#mac-}.app.tar.gz" \
      -C macos "Hyper PDF.app" ;;
  windows-x64)
    cp nsis/*-setup.exe "$out/Hyper-PDF_${version}_x64-setup.exe" ;;
esac
ls -l "$out"
