#!/bin/bash
# From the checkout root. Keep downloads and generated assets in a fresh scratch directory.
set -euo pipefail
d=$(mktemp -d)
echo "Scratch directory $d"
p="$PWD/tools/dev/south-america/estuaries"
export TMPDIR="$d/tmp"
mkdir "$TMPDIR" "$d/screen"
curl -fsSL https://naturalearth.s3.amazonaws.com/10m_cultural/ne_10m_admin_0_map_units.zip -o "$d/units.zip"
python3 tools/dev/south-america/bake.py "$d" --eurasia
export TIMEFLY_PROBE_EURASIA=1
bash tools/dev/sumatra/build.sh "$d"
bash tools/dev/sumatra/bench.sh "$d"
bash tools/dev/eurasia/trace.sh "$d"
python3 tools/dev/south-america/compare.py "$d" --eurasia | tee "$d/summary"
cd "$d/screen"
touch eurasia
curl -fsSL https://tiles.openfreemap.org/planet -o planet
for z in 9 8; do python3 "$p/scan.py" "$z"; done
for step in up match water grade atlas publish; do python3 "$p/$step.py"; done
