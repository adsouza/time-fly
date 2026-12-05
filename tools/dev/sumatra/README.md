# Sumatra HydroRIVERS experiment

This is a scratch build of the native continental pass. The game keeps its original assets.
Run from the repository root on macOS with Cargo dependencies cached, the unpacked local game
assets and tiles, Natural Earth land, and ~/Data/HydroRIVERS_v10_au_shp.zip from
[HydroSHEDS](https://www.hydrosheds.org/products/hydrorivers) (Lehner & Grill, 2013).
Use Python with numpy, pyshp 3, shapely 2.2, pyproj and Pillow, plus the brotli CLI.

```sh
d=$(mktemp -d)
python3 tools/dev/sumatra/bake.py "$d"
bash tools/dev/sumatra/build.sh "$d"
bash tools/dev/sumatra/bench.sh "$d"
python3 tools/dev/sumatra/compare.py "$d"
echo "$d/sumatra-prototype.png"
```

The terrain bake loads the full tile set offline. Use a new directory per build.
The prototype table is experimental and inherits the original JSON header. Its last 260
courses come from HydroRIVERS and have no names. Do not publish the scratch assets.

## Method

Replace Asahan and Indragi with 6,059 HydroRIVERS reaches intersecting mainland Sumatra
at mean discharge ≥20 m³/s. Follow NEXT_DOWN and continue the highest-flow incoming
branch at confluences. Simplify individual reaches by 0.009° before joining, retain
junctions and round coordinates to 0.001°. Rank 8 uses the game's minor-course routing.
Retain the original climate model and simulated discharge threshold in both runs.
Rebuild both course floors and ridge exclusions. Stale terrain tables caused a
floodplain indexing panic in the initial trial. Rebuilding the baseline tables reproduced
both shipped files byte for byte.

Compare both simulated graphs, including mapped courses, against unsimplified HydroRIVERS
in a local azimuthal equidistant projection. Sample segment midpoints at ≤250 m intervals
and weight by length. This measures fit to the routing input. It cannot establish independent
ground truth. For 40 reaches with NEXT_DOWN equal to zero and a main stem at least 0.45°
long, start 0.45° (about 50 km) upstream. Find the nearest simulated link within 10 km,
then require its downstream trace to reach ocean within 20 km of the reference mouth.
Missing channels count as failures. No loops occurred. One baseline link ended in a lake
near Lake Toba. No prototype links ended in a lake. Review lake connectivity before adoption.

## Results on Apple M4

| Metric | Current | Prototype |
|---|---:|---:|
| Simulated length | 10,948 km | 12,096 km |
| Simulation within 5 km of reference | 66.48% | 79.94% |
| Reference within 5 km of simulation | 57.52% | 74.34% |
| Simulation within 10 km of reference | 86.64% | 95.35% |
| Reference within 10 km of simulation | 81.34% | 93.67% |
| Mouth checks | 14/40 | 31/40 |
| Distinct ocean terminal nodes | 118 | 103 |
| Full pass median | 2.067 s | 2.209 s |
| Approximate course stage median | 64.94 ms | 68.38 ms |
| Median peak RSS | 280.26 MiB | 279.75 MiB |
| Combined raw tables | 2,142,799 B | 2,264,418 B |
| Combined Brotli quality 6 | 736,791 B | 766,848 B |

See [measurements.csv](measurements.csv). Pair 0 is warm-up. Twelve pairs alternate order
with fresh processes and byte-identical regional output across repeats per variant.
Time covers the global 900-per-face-side single-threaded HydroPrep pass after loading
inputs. Course timing assigns a whole 16,384-unit step to its starting stage. Peak RSS
and instructions cover the entire probe process. Median paired time increased 5.4%
but times ranged from 1.89–4.09 s and 2.04–4.14 s respectively. Median paired instructions
rose only 0.11%. Timing is noisy. No browser, parallel shell, fine regional geometry or
full game download was measured. Compression sums the separately compressed global river
JSON, course floors and ridge exclusions. No worldwide cost projection is implied.
