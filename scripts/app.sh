#!/usr/bin/env bash
# Runs the Tauri CLI, for example `scripts/app.sh dev` or `scripts/app.sh build`.
set -euo pipefail
source "$(dirname "$0")/build-env.sh"
cd "$root/app"
exec npm run tauri -- "$@"
