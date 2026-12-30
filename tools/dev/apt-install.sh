#!/usr/bin/env bash
# Installs Ubuntu packages on a CI runner, trying again when the package mirror hangs.
#
# Usage: tools/dev/apt-install.sh PACKAGE...
#
# apt-get's own timeouts don't bound a whole run: on 2026-12-30 one `apt-get update` waited on a
# silent mirror until its job's 45-minute limit. Updating and downloading usually take under half
# a minute together, so each gets TRIES tries of TRY_S seconds. The install itself then reads only
# what was downloaded, and is never cut short: that could leave packages half set up.
set -euo pipefail
TRIES=3
TRY_S=${APT_TRY_S:-120}

try() {
  local n
  for ((n = 1; n <= TRIES; n++)); do
    if sudo timeout --kill-after=10 "$TRY_S" apt-get "$@"; then
      return
    fi
    echo "::warning::apt-get $1: try $n of $TRIES failed or took over $TRY_S s"
  done
  return 1
}

(($#)) || { echo "usage: $0 PACKAGE..." >&2; exit 2; }
try update
try install -y --no-install-recommends --download-only "$@"
sudo apt-get install -y --no-install-recommends "$@"
