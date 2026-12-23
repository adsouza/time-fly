# Streetcars and trams

[lines.bin](lines.bin) is a separate database under [ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/).
It combines © [OpenStreetMap contributors](https://www.openstreetmap.org/copyright)
with dated records from © [OpenHistoricalMap contributors](https://www.openhistoricalmap.org/copyright)
(CC0, public domain or ODbL). The original vehicle meshes are generated in Rust.

## Sources and rebuild

The present-day layer has 82,923 ways (508,030 simplified segments).
[extracts.txt](extracts.txt) records each export's stem, south/west/north/east
bounds, Overpass database time and raw way count. For each box save the JSON
response from [Overpass](https://maps.mail.ru/osm/tools/overpass/api/interpreter)
as `osm/STEM.json`, substituting the four numbers for `BOX`.

```
[out:json][timeout:100];way[railway=tram](BOX);out geom qt;
```

The historical layer has 22,313 ways (232,361 segments). Save this
[OHM Overpass](https://overpass-api.openhistoricalmap.org/api/interpreter)
response as `ohm.json`.

```
[out:json][date:"2026-12-06T03:13:05Z"][timeout:240][maxsize:536870912];
way[railway=tram][start_date];out tags geom qt;
```

From the repository root run
`uv run --script tools/bakers/bake_streetcars.py osm ohm.json`.
The modern queries read live data, so new exports can differ. The game embeds
the checked-in file and decompresses nearby cells on demand.

## Interpretation

Only surface tram tracks are eligible. Yard, siding, spur, crossover, tunnel,
inactive, explicitly non-electric and non-passenger ways are filtered out.
Overlapping OSM exports are deduplicated by way ID. Coverage depends on the
extracts and mapping, including whether a system is tagged as light rail.
Modern geometry is used only in the present. Historical lines use the railway
bake's half-open year intervals and license and test-feature checks. Electric
service is an approximation from 1885 for identified electric lines or 1900
when propulsion isn't specified. Historical networks are incomplete.

Vehicles are representative designs. Toronto uses red and white articulated
cars from 2014, Lisbon yellow single cars, San Francisco mint and cream PCCs,
and New Orleans green cars with red cars on ways named Canal or Riverfront.
Elsewhere the fleet progresses from wooden cars to streamlined cars in 1940
and articulated cars in 1990. Dispatch is local to the fly. The map describes
track geometry and preferred travel direction, without service schedules.

## Encoding

All integers are little-endian. A u32 cell count precedes sorted triples of
u32 cell key, offset from the end of the directory, and compressed byte count.
The key is the railway tile number times 2500 plus the 0.1-degree midpoint
cell slot. Each Zstandard frame expands to N records of four i16 endpoint
offsets (longitude then latitude, units of 1/200000 degree from the cell's
southwest corner) and two u16 years (both zero for modern), then N class bytes.
Coordinates are simplified to 0.45 m tolerance between shared vertices and
split along long spans. Classes 6 through 11 are generic, Toronto, Lisbon,
San Francisco, New Orleans green and New Orleans red. Bit 7 indicates travel
only in the stored direction. Backward ways are reversed at bake time.
