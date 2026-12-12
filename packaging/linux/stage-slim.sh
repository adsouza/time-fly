#!/usr/bin/env bash
# Derive the slim variant from a complete, validated stage.sh tree. Keep the
# manifest and rail index so a partially cached install also works offline.
set -euo pipefail
if [[ $# != 2 ]]; then
  echo "usage: stage-slim.sh FULL_STAGE NEW_SLIM_STAGE" >&2
  exit 1
fi
full=$1 slim=$2
assets=lib/time-fly/assets
here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
python3 "$here/../native_downloads.py" "$full/$assets"
mkdir "$slim"
tar -C "$full" --exclude="./$assets/data/tiles/*.tfgrid" --exclude="./$assets/railways/*.rail" -cf - . |
  tar -C "$slim" -xf -
test -f "$slim/$assets/data/tiles/manifest.json"
test -f "$slim/$assets/railways/index.bin"
test -z "$(find "$slim/$assets/data/tiles" "$slim/$assets/railways" \( -name '*.tfgrid' -o -name '*.rail' \) -print -quit)"
cat >>"$slim/share/doc/time-fly/README" <<'README'

SLIM INSTALL
  The game downloads regional terrain and railways as you explore from
  https://tf.adsouza.net/assets/ and caches them in
  $XDG_CACHE_HOME/time-fly/tiles (normally ~/.cache/time-fly/tiles).
  Set TIMEFLY_OFFLINE=1 to use only installed and cached data. Unavailable
  areas use coarse terrain and omit missing railways.
README
