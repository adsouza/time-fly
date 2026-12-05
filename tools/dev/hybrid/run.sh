#!/bin/bash
# Run from the repository root. Only --install changes the game assets.
set -euo pipefail
h=$(mktemp -d)
echo "Scratch directory $h"
curl -fsSL https://naturalearth.s3.amazonaws.com/10m_cultural/ne_10m_admin_0_map_units.zip -o "$h/units.zip"
flag_for() {
 case "$1" in
 af) flag=--africa ;;
 sa) flag= ;;
 eur) flag=--eurasia ;;
 esac
}
for r in af sa eur; do
 flag_for "$r"
 mkdir "$h/$r"
 ln -s "$h/units.zip" "$h/$r/units.zip"
 python3 tools/dev/south-america/bake.py "$h/$r" $flag
done
python3 tools/dev/hybrid/combine.py "$h"
export TIMEFLY_PROBE_EURASIA=1
bash tools/dev/sumatra/build.sh "$h"
bash tools/dev/sumatra/bench.sh "$h"
TIMEFLY_PROBE_AF=1 bash tools/dev/eurasia/trace.sh "$h"
python3 tools/dev/south-america/routes.py "$h" | tee "$h/sa.routes"
for r in af sa eur;do
 flag_for "$r"
 mkdir -p "$h/results-$r"
 for f in "$h/$r/"{island.wkb,reference.wkb,checks.json,check_ids.json} "$h/"{baseline,prototype}.0.tsv "$h/"*.{stats,time} "$h/baseline_tables" "$h/data";do ln -sfn "$f" "$h/results-$r/";done
 python3 -X faulthandler -u tools/dev/south-america/compare.py "$h/results-$r" $flag --hybrid >"$h/results-$r/log" 2>&1
done
if [[ ${1:-} == --install ]]; then
 python3 tools/dev/hybrid/estuaries.py
 cp "$h/prototype.json" data/hydrology/rivers_hybrid.json
 cp "$h/data/hydrology/"{course_floors.bin,ridged_steps.bin} data/hydrology/
fi
