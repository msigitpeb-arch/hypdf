#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "$0")/build-env.sh"
cd "$root"
exec cargo "$@"
