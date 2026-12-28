# Outdoor escalators

[lines.bin](lines.bin) is a separate database derived from © OpenStreetMap contributors,
available under [ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/).
See [OpenStreetMap copyright and attribution](https://www.openstreetmap.org/copyright).

It holds 717 escalators, 30 with an opening year. A dated one appears from that year. One
without a year appears only at the present stop, though many are decades old.

## What is kept

OpenStreetMap maps 14,953 stairways worldwide that carry people and aren't tagged as indoors or
underground. Most are in malls and stations all the same, since few mappers say so. The bake keeps
an escalator that

- is open to the public, at street level and at least 7 m long;
- climbs a hillside: the [Copernicus GLO-30](https://spacedata.copernicus.eu/collections/copernicus-digital-elevation-model)
  ground rises at least 6% along it, the way it is tagged to climb;
- stands outside: no building of [Overture Maps](https://overturemaps.org) 2026-12-16.0 holds its
  middle or both its ends;
- isn't a station's own: none within 60 m of a station's middle, or unnamed and within 12 m of a
  platform.

So it misses some real ones on gentle ground, in glass galleries mapped as buildings (Toledo), and
wherever nobody has mapped them. A few of those kept may be under a roof nobody has mapped.
Medellín's Comuna 13 escalators are kept by hand, because a house's outline overlaps them. A ski
conveyor (1083467635) is dropped by hand.

## Conventions

- Points run from the foot to the top. Bends under 0.8 m are straightened.
- Direction comes from `conveying` and `incline`. A reversible or untagged one runs up. Where
  several stand side by side and none says, those on the left (looking up) come down.
- Neighbours mapped closer than 1.9 m are spread to that, the model's width with a gap.
- `covered` gives a glass roof. Comuna 13's is orange.
- Opening years come from `start_date`. One before 1950 is the street's own, and is ignored. By hand:
  - Hong Kong's [Central–Mid-Levels escalators](https://en.wikipedia.org/wiki/Central%E2%80%93Mid-Levels_escalator), 1993.
  - Medellín's Comuna 13 escalators, [December 2011](https://abcnews.go.com/blogs/technology/2011/12/infamous-colombian-city-gets-giant-outdoor-escalator).

The game draws an escalator only where it also has the town's
[surveyed streets](../buildings/modern/README.md), 432 of them, since one among made-up
streets would lead nowhere. The others appear once their town is surveyed. The game's own ground
must climb at least 5% there too. The coarse ground leaves most hill towns nearly level, so the 13
with the most escalators on surveyed streets have a
[fine relief box](../../tools/bakers/bake_fine_relief.py). Runs longer than 32 m are split into
flights with landings, which is usual but not surveyed. Step speed is 0.5 m/s everywhere.

The street packs draw the same ways as footpaths, often as footbridges. A path is left out where
the escalator stands, and footbridges come down to the ground at its ends. In Hong Kong the real
ones run on decks over the street. The plates stand at a pavement's height everywhere, since many
run along a street's sidewalk, with a short ramp down where there is none.

## Rebuilding

The input is an Overpass export of 2026-12-28T01:18:21Z (SHA-256
`af2ad03d975bb166d0b79a51380e3698887f9154f8127b6c77e1004cfe129524`, gzipped):

```
[out:json][timeout:170];way["highway"="steps"]["conveying"]["conveying"!="no"]["indoor"!~"^(yes|room|corridor|area|level)$"]["tunnel"!~"."]["location"!~"^(indoor|underground)$"];out tags geom;
```

Run `uv run --script tools/bakers/bake_escalators.py EXPORT.json.gz` from the repository root. It
reads the elevation tiles and the Overture release from their public buckets, in about three
minutes. Overture keeps a release for about two months. The committed bake is 18,128 bytes with
SHA-256 `8cae8d8fd7eadd4c3a7f3412eef58ff7e648618f5729e734c860f74a269171d6`.

Each little-endian record starts with the OSM way ID (u32), opening year (u16, 0 for unknown),
flags (u8: bit 0 runs down, the rest the roof: 0 none, 1 glass, 2 orange) and point count (u8).
Each point has latitude and longitude in ten-millionths of a degree (two i32s).

## Seeing them

With the normal region assets installed, two frames a moment apart show the steps move:

```sh
cargo run -p timefly --example region_tour -- /tmp/escalators 1280x720 41.420570,2.155262,0 carmel shaded 3 0.3 --heading=200 --eye-agl=2.4 --render-scale=1
```
