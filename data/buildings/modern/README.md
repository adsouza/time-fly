# Present-day metro buildings

The [approaches](../../../docs/testing/metros/approaches.json) and [London flight](../../../docs/testing/metros/atlas/historical/london-approach.json) define 109 routes across 104 metros. Each route uses the union of three squares, extending 2.5 km in each direction from the eye, target and core. Each of the [116 additional districts](districts.json) covers a 10 km × 10 km square with a 5,000 m half-width. Coordinates are latitude then longitude. Suburbs beyond these windows continue to use the existing settlement layers.

The [audit](audit.json) records the source version, exclusions, pack numbers, parent building count and height sources for each window. A building whose centroid belongs to two windows counts once, under the earlier window. The 109 original approaches take precedence. Within the districts, Shibuya owns the overlap with Shinjuku. The game uses the spatial index to find nearby roofs across all windows. Of 12,849,557 buildings, 8,273,804 are in the additional districts.

## Geometry and heights

The bake selects the largest polygon of each parent footprint with an area of at least 36 m². It joins [building parts](https://docs.overturemaps.org/schema/reference/buildings/building_part/) to that parent by Overture ID. Parts must intersect the parent and have a plausible top above their base. Each polygon down to 0.1 m² can supply a separate volume, including a narrow mast. A reported parent height takes precedence if the parts provide only floor counts or describe a lower annex.

The default approximation uses an area-preserving rectangle aligned to the polygon's minimum rotated envelope. The centre uses the polygon centroid or an interior point for concave shapes and courtyards. This approximation loses irregular edges and can introduce gaps or overlaps. A part's height is its top above grade. Its base comes from its minimum height or floor. Floors use 3.6 m per storey, calibrated for estimated sections when a measured section in the same building has as many or more storeys. If ground-level parts cover less than 85% of the parent, a low podium fills the footprint. If every part is raised, the podium reaches the lowest mapped base.

The bake produces 277,082 part volumes plus inferred podiums. Buildings without usable parts use the parent height, floor count, local raster estimate or default in that order. The bake rejects heights outside (0, 900] m. The [data credits](../../README.md#present-day-metro-buildings) describe the inputs and licence.

| Height source | Volumes |
| --- | ---: |
| Reported parent height | 2,307,907 |
| Parent floor count | 858,373 |
| 2018 GHS-BUILT-H cell mean | 9,698,647 |
| 12 m fallback | 8,579 |
| Reported part height | 157,452 |
| Part floor count | 119,630 |
| Inferred podium | 17,051 |
| **Total** | **13,167,639** |

The game streams these volumes only at Present. Taller parts can replace lower mapped skyline roofs. Dated OHM buildings and named landmarks retain priority. The CN Tower and SkyDome have dedicated models, so the bake omits both Overture IDs. Placement checks for terrain, water and other reservations can reduce the visible count.

## Large footprints beside streets

The [fitter](../../../packaging/metro_wings.py) checks single building rectangles of at least 2,500 m² against [modern streets](../../roads/modern/). It uses the same flat-ended strips and widths as the game. Paths, bridges and tunnels leave the ground open. Surveyed parts, podiums and dedicated models keep their existing geometry. Two reviewed Victoria Basin sites retain their 31 hand-checked wings.

The bake tries a new fit when the rectangle covers at least 0.5 m² of street outside the actual footprint. It leaves the original record alone if the street itself takes up more than 5% of the source area. It fits up to 12 rectangular wings inside the remaining polygon, preserving holes. Each wing inherits the original height and source. The packed sections must cover at least 60% of the original area, remain inside its outline and clear the streets after rounding. Narrow projections may be omitted.

Across 225 windows, the audit records 85,601 eligible rectangles and 33,660 street conflicts. The bake replaces 25,308 conflicting rectangles with 117,076 wings. The other 8,352 keep their original placement checks. These are geometry counts. Water, named models and overlapping surveys still affect what appears on screen.

## Reproduce

Run from the repository root with a writable cache outside the checkout. Start with the [pinned modern packs](../../modern/) for the streets and piers. If you have already rebuilt streets locally, keep those packs and skip the modern fetch. Fetching again would overwrite them. The survey bundle test also checks the OpenHistoricalMap polygon shards.

```sh
python3 packaging/fetch_modern.py crates/timefly/assets
python3 packaging/fetch_historical.py crates/timefly/assets --with-inputs
uv run --script packaging/bake_metro_buildings.py /tmp/timefly-metro-cache --jobs 3
python3 packaging/check_survey_bundles.py crates/timefly/assets --remote-osm
python3 packaging/fetch_modern.py crates/timefly/assets --write-pins
(cd tools/bake && uv run --locked pytest -q ../../packaging/test_metro_buildings.py ../../packaging/test_survey_bundles.py)
```

Follow the [modern publication steps](../../modern/README.md#updating-the-data) to ship the new packs.

The cache stores compressed source windows keyed by route, bounds and data releases. A full rebuild downloads only intersecting Parquet row groups and raster windows. Use `--discard-inputs` to release each window’s inputs after processing on a small disk. The tests decode every shipped frame and check every approach, district centre and outer kilometre on both district axes.

## Bundle format

The [index](index.json) lists one envelope per numbered [pack](../../modern/). All values use little-endian byte order. A TMB2 pack starts with the four ASCII magic bytes, a u32 frame count (1–32) and one u32 byte length per frame. Each frame has four signed i32 coordinates (west, south, east, north in 10⁻⁷ degrees), then two f64 years (inclusive start, exclusive end). Bounds include each rectangle's reach.

After that 32-byte header, a Zstandard stream holds up to 512 spatially sorted records. Each logical record has i32 longitude and latitude (10⁻⁷ degrees), u16 half-length and half-width (decimetres), u16 bearing clockwise from true north along the long axis (tenths of a degree modulo 180°), u16 top and u16 base (decimetres). The high bit of the base marks a part or inferred podium. Coordinates are absolute in the first row and differences thereafter. The stream groups all first bytes together, then all second bytes and so on through byte 18. Each frame decodes independently.
