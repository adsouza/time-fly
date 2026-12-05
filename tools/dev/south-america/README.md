# South America HydroRIVERS experiment

Native Apple M4, checkout fd92385 with the local temperature-dependent meltwater changes
in both builds. The experimental data is confined to a scratch copy of timefly_core.
The global table replaces 196 original courses intersecting Natural Earth South America
with 5,119 unnamed rank-8 courses (186,597 vertices). The rest of the world keeps its
original courses. The inherited JSON header describes only the original bake.
Do not ship the scratch data.

## Reproduction

Use macOS, the full baked terrain, climate and globe assets, cached Cargo dependencies,
Brotli CLI, Python with numpy, scipy, pyshp 3, shapely 2.2, pyproj and Pillow.
Put the [official South America ZIP](https://data.hydrosheds.org/file/HydroRIVERS/HydroRIVERS_v10_sa_shp.zip)
in ~/Data. Its SHA-256 is 38bfdcdfcc0698b1b37c1700434bcd65e792244d704153f055969f356d5cc7d5.
Run from the repository root with a fresh scratch directory.

```sh
d=$(mktemp -d)
curl -fLsS https://naturalearth.s3.amazonaws.com/10m_cultural/ne_10m_admin_0_map_units.zip -o "$d/units.zip"
python3 tools/dev/south-america/bake.py "$d"
bash tools/dev/sumatra/build.sh "$d"
TIMEFLY_PROBE_SA=1 bash tools/dev/sumatra/bench.sh "$d"
python3 tools/dev/south-america/compare.py "$d"
python3 tools/dev/south-america/routes.py "$d"
echo "$d/south-america-prototype.png"
```

The Natural Earth map units ZIP had SHA-256 45bebe2aaf8bf42b9daf4428594925bcb11eabd32fe9dc6e0acf681438053eb5.
The original regional archive contains 1,620,963 reaches. 169,660 meet the mean discharge
threshold of 20 m³/s and 168,854 of these intersect South American map units.
Keep the highest-discharge incoming branch through each junction, simplify each reach
at 0.009° preserving its endpoints, round to 0.001° and regenerate the ridge and floor
tables. Both builds use the game's own discharge, lake and routing model.

Following downstream links restores 458 further reaches for 169,312 total.

## Method

Use land intersection to seed each network and retain downstream connections
across open water. For HydroRIVERS follow NEXT_DOWN within the ≥20 m³/s subset.
Compare unsimplified reference and simulated lines by length, sampling midpoints
at most 245 m apart on a WGS84 globe. Target sampling adds up to about 123 m
of distance uncertainty. Agreement is measured against the routing input.

For each ocean-draining terminal with a 50 km upstream main stem, find the nearest
simulated channel within 10 km of that upstream point. Follow it to an ocean
endpoint within 20 km of the target. Missing channels and lake stops fail.
For the five [named deltas](../../../crates/timefly/tests/fixtures/hydro_reference/delta_mouths.json)
match by HydroRIVERS terminal ID and use the closest documented outlet for that
river. Two approximate references are identified in the fixture. Each build
writes both scores to its outlets.json audit. Passing one branch does not
measure the completeness of the delta. Long landmark routes use separate
starts, waypoints and the existing 150 km limit (160 km for the Amazon).

[Measurements](measurements.csv) exclude warm-up pair 0 from medians. Twelve
alternating fresh-process pairs gave identical regional exports within each
build. Single-threaded global HydroPrep excludes loading. Course time assigns
each 16,384-unit step to its initial stage. Peak RSS covers the whole process.
Size sums individually compressed rivers, ridge exclusions and course floors.
The experiment does not measure a packaged WASM build or parallel gameplay.

## Results

| Metric | Current | Prototype |
|---|---:|---:|
| Simulated length (452,207 km reference) | 295,764 km | 329,555 km |
| Simulation within 2 km | 41.54% | 51.31% |
| Simulation within 5 km | 75.75% | 89.32% |
| Simulation within 10 km | 91.24% | 97.12% |
| Reference covered within 5 km | 59.26% | 76.08% |
| Reference covered within 10 km | 77.56% | 88.70% |
| Coastal outlets | 80/191 | 132/191 |
| Global pass | 1.889 s | 1.948 s |
| Course stage | 59.58 ms | 118.66 ms |
| Peak RSS | 280.36 MiB | 284.30 MiB |
| Peak physical footprint | 276.38 MiB | 277.28 MiB |
| Raw global tables | 2,142,799 B | 5,338,651 B |
| Brotli quality 6 | 736,791 B | 1,529,860 B |

Median paired time rose 3.32%. 124 vs 151 probes found channels. The prototype
gained 56 matches and lost 4. Raw HydroRIVERS endpoints give 79 vs 134 passes.
On the original 144 probes the raw counts remain 63 vs 95, or 64 vs 95 with
corrected targets. The extra 47 contribute 16 vs 37 corrected passes.

The three long routes reached the ocean without lake crossings. The Amazon
improved from 264.35 to 185.64 km (250.9 km in the clipped prototype), still
outside 160 km. The Orinoco moved from 2.09 to 64.29 km and the Paraná from
8.84 to 15.08 km. Both pass their waypoint and mouth requirements.

## Amazon estuary overlay

After the South America bake, install rasterio alongside the comparison dependencies
and run the following from the checkout root. The four ESA WorldCover tiles cover
the equator and the 51°W meridian. Use the same scratch directory as above.

```sh
for t in S03W054 S03W051 N00W054 N00W051; do
  curl -fsSL "https://esa-worldcover.s3.eu-central-1.amazonaws.com/v200/2021/map/ESA_WorldCover_10m_2021_v200_${t}_Map.tif" -o "$d/$t.tif"
done
python3 tools/dev/south-america/amazon.py "$d" "$d"
```

The script writes amazon-supplemented.geojson and amazon-estuary.png. It splits
the baked main stem at its intersection with the northern distributary and
connects the original terminal point to a southern channel vertex with a 1.91 km
straight segment. This is cartographic geometry only. The original discharge,
ocean cells and landmark trace remain unchanged. The mouth benchmarks are
independent of the construction. All added lines were sampled at most 0.0002°
apart against class 80 of [ESA WorldCover 2021 v200](https://esa-worldcover.org/en/data-access)
(CC BY 4.0). Offshore background beyond tile coverage is drawn as ocean.

[Channel data](amazon-osm.geojson) © [OpenStreetMap contributors](https://www.openstreetmap.org/copyright),
[ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/). Each feature retains its
OSM way ID. The lower ways came from the June 1, 2026 Overpass snapshot, selecting
waterway=river with wikidata=Q3783. Six upstream northern ways came from the
OSM way/full API. Keep the source and license information with the overlay.
The prototype combines this with the HydroRIVERS v1 baked Amazon. Review both
data licenses before distributing a combined database.
