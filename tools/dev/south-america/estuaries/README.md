# Continental estuary screen

These scripts produce an offline, display-only prototype. Use a new empty scratch
directory for every scan. The atlas fetches extra map tiles after matching.
The source zips belong in ~/Data, and the Amazon reference from ../amazon.py
must be in ~/Downloads/amazon-supplemented.geojson. The run uses macOS fonts,
Python 3.12, PyShp 3, Shapely 2, numpy, pyproj, rasterio, mapbox-vector-tile,
Pillow, curl and Brotli. It downloads several GB of ESA raster tiles transiently.
Run from the checkout root.

```sh
set -e
p=$PWD/tools/dev/south-america/estuaries
cd "$(mktemp -d)"
curl -fsSL https://tiles.openfreemap.org/planet -o planet
python3 "$p/scan.py" 8
python3 "$p/scan.py" 9
for step in up match water grade atlas publish; do python3 "$p/$step.py"; done
```

Results go to ~/Downloads/Estuary714. The December 2026 run used OpenFreeMap
20261122_124456_pt. A different planet build may produce different matches.
The scans include every ocean terminal in the two archives at mean flow ≥20 m³/s,
without an additional continent mask or a minimum upstream length.

The matcher clips tile buffers and merges contiguous same-name river lines.
It looks within 5 km, compares direction and overlap with the incoming reach,
and ranks alternative directions and names. Only the leading proposal per
terminal advances. A short connector is included in measured length. The two
previously curated Amazon branches replace that outlet's automated proposal.
An unresolved result does not establish that the original mouth was correct.
Small, unnamed, disconnected or differently named channels can be missed.

WorldCover class 80 is sampled at vertices and at intervals up to 0.0004°
(about 45 m). Coverage is the fraction of samples. The longest nonwater run
is approximate. The score weights water (45), direction (25), overlap (15)
and join distance (15), with penalties for tile boundaries, competing names,
backtracking and dry crossings. It ranks evidence within a tier, not probability.
High requires ≥85, ≥99% water, ≥10 km added, ≤1 km join, ≥1 km upstream
comparison, direction cosine ≥0.9, ≤200 m consecutive nonwater and no flags.
The Paraná mismatch is explicitly flagged. High does not certify a seaward
outlet or distinguish a tributary junction from an estuary. Review before use.

Storage is measured on a reach-ID keyed JSON object containing arrays of
longitude/latitude lines rounded to seven decimal places, compressed together
at Brotli quality 6. No scores, basemap, source rasters or runtime overhead
are included. The executable export checks decompression against the input.

Sources: HydroRIVERS v1 © HydroSHEDS (Lehner and Grill 2013), OpenFreeMap
© OpenMapTiles © [OpenStreetMap contributors](https://www.openstreetmap.org/copyright)
(ODbL 1.0), and [ESA WorldCover 2021 v200](https://esa-worldcover.org/en/data-access)
(CC BY 4.0). Preserve attribution and review database distribution terms.

## Reviewed bake

The independent follow-up is recorded in decisions.csv and reviewed.geojson.
Only the latter's 42 included outlets enter the offline regional display bake.
25 of 35 high scores survived visual review and 16 of 40 flagged proposals
were promoted. The two Amazon branches and short connector count as one
additional outlet. The shape table stores longitude first. The regional
bake checks the approved ID list against its actual ocean terminals. It writes
estuaries.json.br plus attribution alongside the routing inputs. The model
and the shipped game do not load these lines. The original atlas and its
automatic export remain available for comparison and are not the reviewed bake.
