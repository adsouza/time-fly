#!/bin/bash
# From the repository root, with the same Python environment as South America.
set -euo pipefail
d=$(mktemp -d)
echo "Scratch directory: $d"
curl -fsSL https://naturalearth.s3.amazonaws.com/10m_cultural/ne_10m_admin_0_map_units.zip -o "$d/units.zip"
python3 tools/dev/south-america/bake.py "$d" --africa
export TIMEFLY_PROBE_AF=1
bash tools/dev/sumatra/build.sh "$d"
bash tools/dev/sumatra/bench.sh "$d"
for v in baseline prototype; do
  TIMEFLY_TRACE_ROUTES=1 "$d/$v" crates/timefly/assets/data/globe/frames/f0000.*.tfgrid \
    crates/timefly/assets/data/climate/bio_0ka.*.tfgrid "$d/$v.trace.tsv" 2>"$d/$v.routes"
  cmp "$d/$v.trace.tsv" "$d/$v.0.tsv"
  cat "$d/$v.routes"
done
python3 tools/dev/south-america/compare.py "$d" --africa | tee "$d/summary"
