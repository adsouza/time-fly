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
 python3 tools/bakers/hybrid/bake.py "$h/$r" $flag
done
python3 tools/bakers/hybrid/combine.py "$h"
cargo run --offline --release -p timefly_core --example hybrid_terrain -- "$h"
if [[ ${1:-} == --install ]]; then
 python3 tools/bakers/hybrid/estuaries.py
 cp "$h/prototype.json" data/hydrology/rivers_hybrid.json
 cp "$h/"{course_floors.bin,ridged_steps.bin} data/hydrology/
fi
