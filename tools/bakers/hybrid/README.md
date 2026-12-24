# Hybrid modern rivers

Run `bash tools/bakers/hybrid/run.sh` from the checkout root with the
baked tiles, cached Cargo dependencies, Brotli CLI, Python with numpy, scipy, pyshp 3 and shapely 2.2 and the HydroRIVERS v1
af, sa, eu, as, si and au shapefile ZIPs in ~/Data. Add `--install` to replace
the three routing assets and update the estuary overlay. The script prints its scratch
directory. Snapshots through 250 years BP use the hybrid courses. Older snapshots use
rivers_today.json followed by the hybrid's small HydroRIVERS courses, each cut where it runs
within 12 km of a curated or past course and at the lake map's shores (`small_course_rule` in
`crates/timefly_core/src/hydrology/today_rivers.rs`), shipped as small_courses.bin, with
historical_course_floors.bin and historical_ridged_steps.bin baked against that table:
`cargo run --release -p timefly_core --example hybrid_terrain -- DIR --historical` writes all
three; copy them over `data/hydrology/`. Regenerate them whenever the curated baseline, the
hybrid table, the past courses, the lake map, the canal lakes or the listed reservoirs change
(tests check their stamps). The modern bake
only replaces the hybrid set. The estuary overlay and Farakka diversion remain present-only.

The regional bakes select reaches at ≥20 m³/s. The merge retains courses
outside the three regions and a named set of major courses and hand additions.
It removes HydroRIVERS edges with both endpoints within 12 km of the protected
lines, keeping joining edges. This heuristic and the named exceptions were tuned using regional route checks. See combine.py for the list. `hybrid_terrain DIR`
then stops each HydroRIVERS course at the lake map's shores (`hybrid_cut_at_lakes`, rewriting
DIR/prototype.json before it bakes): HydroRIVERS runs a lake's feeders on through the lake, and
the burn's trench drained lakes the eras from 1776 size by their basins (2026-12-21: 399 courses
cut, Weishan Lake among their lakes). The compiled table contains 15,819 lines. The floor and
ridge tables must be generated against the same bytes.

[HydroRIVERS v1](https://www.hydrosheds.org/products/hydrorivers), HydroSHEDS,
Lehner & Grill (2013), supplies both the new courses and the comparison reference.

The offline estuaries.json.br maps terminal IDs to longitude/latitude lines.
Distribute with estuaries-attribution.txt. Run `python3 tools/bakers/hybrid/estuaries.py` from the checkout root to
regenerate the game's separate ODbL asset `data/hydrology/estuaries.json`
from the same approved IDs, adding discharge for visual width. The regional
water shader blends sediment into standing sea at 0 years BP, and the same lines carry a
tidal current downstream across each channel, so its banks flow rather than lap. Width is a
visual approximation, with a one-texel minimum per field. The lines never
alter the drainage graph, terrain, water levels or physical flow. The review accepted 18 African, 24 South American and 74
Eurasian channels using mapped water and channel continuity. See the
[review files](estuaries/) for decisions and geometry.

The fine relief boxes (`data/terrain/fine_relief.bin`) join the 60″ ground the floors and
ridged steps read. After a box changes, `cargo run --release -p timefly_core --example
hybrid_terrain -- DIR --relief-patch` moves the four shipped tables by what the boxes change
and writes them into DIR to copy over `data/hydrology/`. After a dam's gorge is added or moved in
`data/hydrology/gorges.json`, `--canyon-patch` does the same for what the canyons change: the
mapped courses run through them.
