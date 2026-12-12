# Present-day metro buildings

The [approaches](../../../docs/testing/metros/approaches.json) and [London flight](../../../docs/testing/metros/atlas/historical/london-approach.json) define 109 routes across 104 metros. Each route uses the union of three squares, extending 2.5 km in each direction from the eye, target and core. The survey covers these central areas. Suburbs beyond them continue to use the existing settlement layers.

The [audit](audit.json) records the source version, exclusions, pack numbers and height sources for each route. A building whose centroid belongs to two windows counts once, under the earlier route. Each record models the largest polygon with a rectangle aligned to its minimum rotated envelope and scaled to preserve area. The centre uses the polygon centroid or an interior point for concave shapes and courtyards. The 36 m² minimum matches the existing skyline surveys. This approximation loses individual wings, courtyards and irregular edges.

The game streams the records only at Present. Existing mapped skyline roofs, dated OHM buildings and named landmarks retain priority. The CN Tower and SkyDome have dedicated models, so the bake omits both Overture IDs. Terrain, water, street and other placement checks can further reduce the number of visible buildings.

| Source in order of use | Records |
| --- | ---: |
| Reported height | 727,541 |
| Reported floor count × 3.6 m | 305,492 |
| 2018 GHS-BUILT-H cell mean | 3,541,516 |
| 12 m fallback | 1,204 |
| **Total** | **4,575,753** |

The bake rejects height estimates outside (0, 900] m. The [data credits](../../README.md#present-day-metro-buildings) describe the inputs and licence.

## Reproduce

Run from the repository root with a writable cache outside the checkout.

```sh
uv run --script packaging/bake_metro_buildings.py /tmp/timefly-metro-cache --jobs 3
python3 packaging/check_survey_bundles.py crates/timefly/assets
(cd tools/bake && uv run --locked pytest -q ../../packaging/test_{metro_buildings,survey_bundles}.py)
```

The cache stores compressed source windows keyed by route, bounds and data releases. A full rebuild downloads only intersecting Parquet row groups and raster windows. The tests decode every shipped frame and check coverage of the three probes on each route.

## Bundle format

The [index](index.json) lists one envelope per numbered [pack](../../../crates/timefly/assets/modern-buildings/). All values use little-endian byte order. A TMB1 pack starts with the four ASCII magic bytes, a u32 frame count (1–32) and one u32 byte length per frame. Each frame has four signed i32 coordinates (west, south, east, north in 10⁻⁷ degrees), then two f64 years (inclusive start, exclusive end). Bounds include each rectangle's reach.

After that 32-byte header, a Zstandard stream holds up to 512 spatially sorted records. Each logical record has i32 longitude and latitude (10⁻⁷ degrees), u16 half-length and half-width (decimetres), u16 bearing clockwise from true north along the long axis (tenths of a degree modulo 180°), and u16 height (decimetres). Coordinates are absolute in the first row and differences thereafter. The stream groups all first bytes together, then all second bytes and so on through byte 16. Each frame decodes independently.
