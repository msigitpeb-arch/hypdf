#!/usr/bin/env bash
# Puts the jobs of a run back in the queue for as long as GitHub has no machine for them.
# Jobs that ran and failed are left alone: those need a fix.
# Usage: GH_REPO=owner/name retry.sh RUN
set -euo pipefail
run="$1"

without_machine() {
  local id
  for id in $(gh api "repos/$GH_REPO/actions/runs/$run/jobs" \
    --jq '.jobs[] | select(.conclusion == "cancelled").id'); do
    gh api "repos/$GH_REPO/check-runs/$id/annotations" --jq '.[].message' |
      grep 'not acquired by Runner' && return
  done
  return 1
}

for _ in $(seq 15); do
  [[ -z "${DRY_RUN:-}" ]] || { without_machine && echo "Would queue again." || echo "Nothing to do."; exit; }
  without_machine || { echo "No job is waiting for a machine."; exit; }
  gh run rerun "$run" --failed
  sleep 60
  until [[ "$(gh run view "$run" --json status --jq .status)" == completed ]]; do sleep 60; done
done
echo "GitHub still has no machine." >&2
exit 1
