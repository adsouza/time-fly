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
python3 "$here/../fetch_historical.py" --check "$full/$assets"
python3 "$here/../fetch_modern.py" --check "$full/$assets"
mkdir "$slim"
# Keep survey metadata, the globe's borders, dated OSM roads, piers, districts and industry.
tar -C "$full" --exclude="./$assets/tables" --exclude="./$assets/data/tiles/*.tfgrid" \
  --exclude="./$assets/railways/*.rail" --exclude="./$assets/modern-buildings/*.ohb" \
  --exclude="./$assets/modern-roads/*.rds" --exclude="./$assets/modern-streets/*.sds" \
  --exclude="./$assets/modern-golf/*.glf" --exclude="./$assets/modern-power/*.pwl" \
  --exclude="./$assets/historical-roads/*.rds" --exclude="./$assets/ohm-political/*.opm" \
  --exclude="./$assets/ohm-buildings/*.ohb" --exclude="./$assets/osm-buildings/*.ohb" -cf - . |
  tar -C "$slim" -xf -
python3 "$here/../trim_credits.py" "$slim/$assets"
test -f "$slim/$assets/data/tiles/manifest.json"
test -f "$slim/$assets/railways/index.bin"
test ! -e "$slim/$assets/tables"
for layer in modern-buildings ohm-buildings osm-buildings; do
  test -f "$slim/$assets/$layer/audit.json"
  test -z "$(find "$slim/$assets/$layer" -name '*.ohb' -print -quit)"
done
test -f "$slim/$assets/modern-roads/audit.json"
test -f "$slim/$assets/modern-roads/tiles.json"
test -z "$(find "$slim/$assets/modern-roads" -name '*.rds' -print -quit)"
test -z "$(find "$slim/$assets/modern-streets" -name '*.sds' -print -quit)"
test -z "$(find "$slim/$assets/modern-golf" -name '*.glf' -print -quit)"
test -z "$(find "$slim/$assets/modern-power" -name '*.pwl' -print -quit)"
test -f "$slim/$assets/osm-roads/0.rds"
test -f "$slim/$assets/historical-roads/audit.json"
test -f "$slim/$assets/historical-roads/sources.jsonl.gz"
test -z "$(find "$slim/$assets/historical-roads" -name '*.rds' -print -quit)"
test -f "$slim/$assets/ohm-political/globe.opg"
test -f "$slim/$assets/ohm-political/credits.jsonl.gz"
test -z "$(find "$slim/$assets/ohm-political" -name '*.opm' -print -quit)"
test -f "$slim/$assets/modern-piers/0.ohb"
test -f "$slim/$assets/today-districts/0.tdp"
test -f "$slim/$assets/ohm-industry/0.ohb"
test -z "$(find "$slim/$assets/data/tiles" "$slim/$assets/railways" \( -name '*.tfgrid' -o -name '*.rail' \) -print -quit)"
cat >>"$slim/share/doc/time-fly/README" <<'README'

SLIM INSTALL
  First launch needs an internet connection for the required world tables
  (about 156 MB). They come from https://tf.adsouza.net/assets/tables/ or
  the matching revision on raw.githubusercontent.com. Regional terrain
  and railways download as you explore. Buildings and present-day streets
  download from pinned GitHub revisions. So do OpenHistoricalMap roads and
  regional borders (about 152 MB), all in the background as you play, the
  closest first. These requests can reveal the places you visit. Files are
  checked and cached under $XDG_CACHE_HOME/time-fly/ (normally
  ~/.cache/time-fly/).
  Set TIMEFLY_OFFLINE=1 to use only installed and cached data. You need
  all the world tables to start. Missing tiles use coarse terrain or omit
  railways, surveyed buildings, present-day streets, historical roads or
  local borders and place names.
  Use the full package for benchmarks and headless tools.
  The source records of roads and borders here hold only their credits.
  The full ones are at https://github.com/adsouza/time-fly-data
README
