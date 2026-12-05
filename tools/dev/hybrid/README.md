# Hybrid modern rivers

Run `bash tools/dev/hybrid/run.sh` from the checkout root with the
[regional dependencies](../south-america/README.md) and the HydroRIVERS v1
af, sa, eu, as, si and au shapefile ZIPs in ~/Data. Add `--install` to replace
the three routing assets after comparison. The script prints its scratch
directory. Snapshots through 250 years BP use the hybrid courses. Older snapshots use rivers_today.json with historical_course_floors.bin
and historical_ridged_steps.bin. These are the curated tables from 592740f.
Regenerate them together if the curated baseline changes. The modern bake
only replaces the hybrid set. The estuary overlay and Farakka diversion remain present-only.

The regional bakes select reaches at ≥20 m³/s. The merge retains courses
outside the three regions and a named set of major courses and hand additions.
It removes HydroRIVERS edges with both endpoints within 12 km of the protected
lines, keeping joining edges. This heuristic and the named exceptions were tuned
using the route checks. See combine.py for the list. The compiled table contains
15,597 lines. The floor and ridge tables must be generated against the same bytes.

[HydroRIVERS v1](https://www.hydrosheds.org/products/hydrorivers), HydroSHEDS,
Lehner & Grill (2013), supplies both the new courses and the comparison reference.
Agreement measures the share of simulated length within 5 km of that reference.
Coverage reverses the direction. Outlet checks follow simulated routes and
allow 20 km to a qualifying mouth. These measure fidelity to the source.
The landmark checks are a separate diagnostic.

| Region | Agreement | Coverage | Outlets |
|---|---:|---:|---:|
| Africa | 76.0 → 85.4% | 52.5 → 63.1% | 108 → 155 of 221 |
| South America | 75.8 → 89.1% | 59.3 → 75.8% | 80 → 132 of 191 |
| Eurasia | 67.3 → 80.8% | 59.4 → 75.1% | 393 → 602 of 883 |

Twelve alternating native pairs after warmup gave median global passes of
1.813 → 2.015 s, course stages of 56 → 221 ms and peak process RSS of
280.4 → 294.7 MiB. A concurrent compile affected the last pair. Brotli quality
6 across the three tables grew from 736,791 to 3,122,946 bytes. This excludes
the game executable and separate cartographic data.

The offline estuaries.json.br maps terminal IDs to longitude/latitude lines.
Distribute with estuaries-attribution.txt. Run `python3 tools/dev/hybrid/estuaries.py` from the checkout root to
regenerate the game's separate ODbL asset `data/hydrology/estuaries.json`
from the same approved IDs, adding discharge for visual width. The regional
water shader blends sediment into standing sea at 0 years BP. Width is a
visual approximation, with a one-texel minimum per field. The lines never
alter the drainage graph, terrain, water levels or physical flow. The review accepted 18 African, 24 South American and 74
Eurasian channels using mapped water and channel continuity. See the
[review files](../south-america/estuaries/) for decisions and geometry.
