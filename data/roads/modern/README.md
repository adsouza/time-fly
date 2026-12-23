# Present-day metro streets

The [modern survey guide](../../modern/) covers offline installation and publication. Rebuild [building fits](../../buildings/modern/) against the final local street packs before publishing.

The 36,171 published level-14 OpenFreeMap tiles cover the 104 surveyed cities (109 flight approaches and their listed city centres), the additional street-audit cameras, [116 skyline districts](../../buildings/modern/districts.json), [682 model surveys](../../buildings/modern/README.md#model-coverage), [130 travel surveys](../../buildings/modern/travel.json), [six natural site surveys](../../buildings/modern/natural.json) [11 neighbourhood surveys](../../buildings/modern/neighbourhoods.json) and [31 city gap surveys](../../buildings/modern/city-gaps.json). The bake includes every tile touching a square extending 2.5 km from a core, flight target or eye, or 5 km from an additional survey centre (7 km on Cozumel). Overlapping windows share tiles. The districts add 4,241 tiles to the original 1,947. Model surveys add 24,807 more. Travel surveys add 3,828, the six natural site surveys add 200, the 11 neighbourhood surveys add 284 and the 31 city gap surveys add 864. Coverage ends at the outer tile edges.

The snapshot supplies road and pedestrian line geometry at Present. The game draws dated historical evidence at earlier stops. At the modern tile boundary a historical centreline can continue outside the surveyed area.

The tile coordinates and SHA-256 hashes pin the source extracts from November 22, 2026. The bake clips buffered vector geometry to its owning tile, keeps separated paths separate and records classes in the audit. Width, materials and bridge clearance remain estimates where unmeasured. Rendered centrelines inherit the source's finite tile resolution and generalization.

Map data © OpenStreetMap contributors, ODbL. Tiles are provided by OpenFreeMap using the OpenMapTiles schema. The derived road database is available under ODbL. [OpenStreetMap attribution](https://www.openstreetmap.org/copyright) · [OpenFreeMap](https://openfreemap.org/) · [OpenMapTiles](https://openmaptiles.org/) · [Pinned tile checksums](tiles.json) · [Class counts](audit.json)

```sh
uv run tools/bakers/bake_metro_roads.py /tmp/timefly-metro-road-tiles
```

## Modern road frames

The 6,857 TRD1 packs contain 218,830 independently compressed frames. The 24,570,604 clipped lines split into 27,292,375 short records for streaming. A frame without freeway profiles has a Zstandard payload beginning with `MR1`, a one-byte record count (1–128), then two tables in little-endian byte planes. The first table holds each road's u64 source ID, f64 width in metres and five bytes for surface, crossing, conjectural status, path flag and vertex count (2–32). The second holds pairs of i32 longitude and latitude deltas in ten-millionths of a degree. The first point in a frame is absolute. Deltas continue across records and reset at frame boundaries. All records cover 2026 up to the start of 2027. Dated historical packs retain their JSON payloads.

### Parking aisles

The packs leave out the lanes between the rows of a parking lot (`service=parking_aisle`): on 2026-12-22 Tony ruled that the game should "dispense with those", so as not to give too much weight to private car infrastructure. Alleys, driveways and other service roads stay. `bake_metro_roads.py` skips the aisles. [The aisle script](../../../tools/bakers/strip_parking_aisles.py) took them out of the packs baked before, without a new bake: about 1.18 million of 28 million short records, 16 MB in all. The [audit](audit.json) records that number, and its line counts by class are the bake's, aisles included. Lots in city centres are drawn as [plazas](../../buildings/modern/README.md).

### Ordinary bridges

The renderer estimates a 6.4 m lift for mapped road bridges without a freeway profile and 4.2 m for paths. These are heights above the local ground or water surface, before the road surface offset and deck thickness. The same estimates apply to dated roads. Approaches lose 8 cm of lift per metre along connected roads. A tile includes nearby vertices outside its boundary so an approach can continue across tiles and survey records. Fords stay at surface level and tunnels stay hidden.

Both bridge types use the drawn road triangles for flight and chase camera collisions. The deck, edge barriers, pillar caps and shafts are solid. The space between pillars stays open. Pillar locations are estimates that avoid mapped lower roads and building footprints. Actual clearances depend on terrain and the available map data.

### Freeway profiles

The same pinned transportation layer supplies motorway, trunk, expressway, ramp, one-way and relative layer tags. The bake joins adjacent rows by coincident vertices across the entire survey before calculating approach grades. A crossing between two segments does not by itself connect them. Tunnels stay hidden. Bridges without a positive layer use level one. Each layer represents an estimated 6.4 m of clearance above the local surface. The bake propagates the highest connected deck down each approach at 8% per metre of horizontal travel until it reaches grade or another approach. Actual slopes also follow the underlying terrain. In tiles 13720–13721/6698, source layers 8 and 11 map to levels 6 and 7 above the five lower decks to fit the three-bit format.

Rows with freeway profiles keep the exact original MR1 geometry and attributes. Their frame starts with `MR2`, a little-endian u16 profile-directory length, the directory bytes and the MR1 payload after its three-byte magic. Entries have the following fields.

* A zero-based row index in the low seven bits. Bit 7 indicates a nonzero height profile.
* Flags with the source level in bits 0–2, motorway or expressway in bit 3, ramp in bit 4, two-way in bit 5 and end cuts in bit 6.
* When bit 6 is set, two signed bytes give the offset of the left edge along the tangent at either end, in 64ths of a half-width. This keeps split bends joined.
* When the row index has bit 7 set, each vertex has a byte of relative lift in 0.2 m units. Otherwise the entire row is at grade.

The current 574,388 profiles add about 2,208,627 bytes across the compressed packs. See `freeway_rows_by_layer` in the audit for the distribution. Deck widths, lanes, markings, barriers and pier positions are illustrative. One-way slip roads have one lane, one-way motorways have three, two-way motorways have four and other profiled roads have two. Generated housing has an extra setback of 34 m from ramp edges, 15 m from motorway edges and 3 m from trunk edges. Mapped buildings keep their own placement checks.

The [district audit](../../../docs/testing/metros/streets/districts.csv) measures surface street length from the shipped packs. Fetch the [pinned modern packs](../../modern/) before reproducing it from the repository root.

```sh
uv run docs/testing/metros/streets/audit.py --districts docs/testing/metros/streets/districts.csv
```

## Street layouts beyond coverage

`fringe.json` summarises surface streets from the same packs. Each row gives the zoom 14 tile coordinates, dominant bearing clockwise from north modulo 90°, percentage of length within 10° of either axis, and percentage on the weaker axis. Only survey boundary tiles with at least 5 km of eligible streets contribute. Footpaths, bridges and tunnels carry no weight.

In 2026, generated suburban houses face mapped streets. Beyond mapped coverage, the nearest qualifying edge tile within 15 km suggests a grid when at least 60% of street length follows the axes and at least 15% follows the weaker axis. Elsewhere the game uses winding roads and short branches. Those roads and lots are visual estimates. They are excluded from the source street index.

Regenerate after changing the present-day street packs with `uv run tools/bakers/bake_suburban_streets.py`.

## Road and rail clearance

After updating the surveys, run `uv run --script tools/bakers/bake_crossings.py crates/timefly/assets` from the repository root with the pinned modern roads, historical roads and unpacked railway tiles installed. Run `uv run --script tools/bakers/test_crossings.py` for the synthetic network tests.

The Present bake finds exposed centreline crossings at angles of at least 15°. It leaves level crossings and shared street alignments alone. A raised road or path goes over a solid railway approach or cable railway. Where an open rail deck crosses a raised road, a road already at least 2 m above the track keeps priority. Otherwise the railway passes over the road. These are estimates where the surveys lack vertical ordering. The road solve runs first, so an open viaduct can pass over a road that is itself crossing a lower railway.

The initial targets are 7.5 m above the lower track or 7 m above the lower road, with a margin for crossing width and angle. Approaches propagate along shared nodes at 8% for roads and 5% for rail. If an extended rail approach would collide with another deck, it continues over that deck on an open span. These constraints describe rises above local grade. Water crossings, terrain fitting and landmark geometry can affect the rendered separation.

The game embeds `road-clearance.bin` and `rail-clearance.bin` for use before clipping. Both contain sorted 20-byte little-endian records. Each has four signed 32-bit integers for the original start and end longitude and latitude in ten-millionths of a degree, followed by two unsigned 16-bit integers for the fraction along the edge (0 to 65535) and minimum rise in centimetres. This keeps traffic tile digests unchanged and makes road and rail streaming independent.

## Street detail

`modern-streets/{N}.sds` holds the close-range street detail the game draws at the Present stop within about 500 m of the camera: sidewalks with kerbs, cycle lanes and tracks, traffic signals, marked crossings and bus stops. There is one street detail pack per street pack `{N}.rds`, with a single frame bounded by the union of that pack's frames, so the game streams it near the camera with the streets it belongs to. The data comes from OpenStreetMap through the Overpass API (or a Geofabrik extract in the same line format), one query per zoom 11 block of the tiles in `tiles.json`, and is © OpenStreetMap contributors (ODbL 1.0). The three [later model surveys](../../buildings/modern/model-additions.json) (Timbuktu, Kilwa Kisiwani, Mayapán; street packs 7047–7049) were added when no public Overpass server answered, so their street detail packs are empty until a later fetch fills them. Their 85 street tiles were fetched from the same OpenFreeMap path in December 2026, when it served a newer planet than the pinned tiles, and are pinned by their own digests. The same holds for the ten [rock art surveys](../../buildings/modern/rock-art.json) (street packs 7050–7056, 402 street tiles, empty street detail packs), the [six after them](../../buildings/modern/rock-art-2.json) (7057–7059, 167 tiles), the [nine after those](../../buildings/modern/rock-art-3.json) (7060–7063, 335 tiles) and [Cosquer's](../../buildings/modern/rock-art-4.json) (7064, 30 tiles). The [University of Waterloo's window](../../buildings/modern/waterloo.json) (7065–7076, 36 tiles) has the newer street tiles too. Its street detail is filled. [Pisa's window](../../buildings/modern/pisa.json) (7077–7081, 49 tiles) has the newer street tiles as well. No Overpass server answered for most of it, so its signals, crossings and bus stops come from the infrastructure of Overture's `2026-11-18.0` base theme, which keeps their OpenStreetMap tags and node ids. Only the streets south-west of 43.708° N, 10.371° E have their own sidewalk, cycleway and one-way tags. The window round the [mine at Zipaquirá](../../buildings/modern/mines.json) (7082–7083, 25 tiles), the one round the [ossuary at Sedlec](../../buildings/modern/sedlec.json) (7084–7086, 49 tiles), the [four round more mines](../../buildings/modern/mines-2.json) (7087–7090, 177 tiles), the [three round the yogini temples](../../buildings/modern/yogini.json) (7091–7095, 85 tiles), the [ten round Greek and Cypriot sanctuaries](../../buildings/modern/heritage-01.json) (7096–7105, 360 tiles), the [twelve round ancient sites in Turkey](../../buildings/modern/heritage-02.json) (7106–7118, 444 tiles), the [twelve round ancient sites in Iran](../../buildings/modern/heritage-03.json) (7119–7135, 426 tiles), the [twelve round sites in Syria, Iraq and Lebanon](../../buildings/modern/heritage-04.json) (7136–7159, 402 tiles), the [eleven round sites in the Holy Land](../../buildings/modern/heritage-05.json) (7160–7179, 371 tiles), the [eleven round sites in Jordan, Sinai, Battir, Haifa and Tel Aviv](../../buildings/modern/heritage-06.json) (7180–7192, 328 tiles), the [ten round sites in North Africa and Sudan](../../buildings/modern/heritage-07.json) (7193–7202, 355 tiles), the [one round the Blue Lagoon and Grindavík](../../buildings/modern/heritage-07b.json) (7203, 110 tiles), the [eight round Roman, Etruscan and older sites in Italy](../../buildings/modern/heritage-08.json) (7204–7217, 326 tiles), the [twelve round Roman, Thracian and older sites from Spain to the Crimea](../../buildings/modern/heritage-09.json) (7218–7242, 468 tiles), the [nine round Maya and colonial sites from Mexico to Costa Rica](../../buildings/modern/heritage-10.json) (7243–7252, 256 tiles), the [ten round sites in Mexico](../../buildings/modern/heritage-11.json) (7253–7263, 234 tiles), the [ten round sites in the Andes](../../buildings/modern/heritage-12.json) (7264–7270, 265 tiles), the [ten round sites on the Indus and in Gujarat](../../buildings/modern/heritage-13.json) (7271–7285, 275 tiles), the [ten round Buddhist and later sites in India, Nepal and Bangladesh](../../buildings/modern/heritage-14.json) (7286–7296, 298 tiles), the [nine round Hindu temples of India and Goa's churches](../../buildings/modern/heritage-15.json) (7297–7307, 307 tiles), the [eight round Rajput and Mughal places, hill railways and wild parks of India](../../buildings/modern/heritage-16.json) (7308–7318, 243 tiles) and the [eight places in Sri Lanka and Burma](../../buildings/modern/heritage-17.json) (7319–7326, 185 tiles) follow on the same terms, with signals, crossings and bus stops from Overture and no sidewalk, cycleway or one-way tags.

Each frame payload starts with `MS1`. It lists the `sidewalk`, `cycleway` and `oneway` tags of the pack's own streets, keyed by OSM way id, then the pack's furniture: signals (`highway=traffic_signals`, without emergency, ramp-meter and level-crossing signals), marked crossings (`crossing:markings`, `crossing=zebra/marked/traffic_signals`) and bus stops (`highway=bus_stop`, or a bus `public_transport=platform`), with whether each stop has a shelter or bench. A furniture point goes to the pack whose smallest frame holds it. Each street pack row whose id ends in 2 is the way id × 10 + 2, with the way's node order. Rows ending in 0 name no way, so they get the untagged rule. Where a street has no sidewalk tag, the game gives urban streets at least 5.5 m wide a sidewalk sized by the street width. Each furniture row carries its country's street style from Natural Earth admin-0: the side traffic keeps to, signal mounting (mast arms in the United States, Canada, Mexico and Puerto Rico, horizontal heads in Japan, posts elsewhere) and red cycle lanes in the Netherlands and Belgium. Car parks, parking lanes and parked cars are not drawn.

Byte layouts are in the bake script's docstring. Rebake from the repository root:

```sh
uv run --script tools/bakers/bake_street_detail.py fetch CACHE_DIR
uv run --script tools/bakers/bake_street_detail.py bake crates/timefly/assets ne_10m_admin_0_countries.zip CACHE_DIR [CACHE_DIR ...]
```

The fetch resumes from its cache and takes the blocks holding the surveyed city centres first. Overpass admits busy-server queries only with a short timeout, so a full fetch of all 2,203 blocks takes about a day at two at a time.
