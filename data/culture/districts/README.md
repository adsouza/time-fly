# Today's districts

The [OpenHistoricalMap survey](../political/) names no local division in about half the world's cities, so the caption line there opened with the country while Monterey's opened with its county. These packs supply the missing part for the present-day stop: Suzhou reads "Suzhou · Jiangsu · China".

The borders come from the [Overture Maps](https://overturemaps.org/) release 2026-12-16.0 (`divisions/division_area`). They are today's, so no earlier stop shows them.

## What a line gains

[`districts.rs`](../../../crates/timefly_core/src/culture/districts.rs) adds to an English line below 2,500 km:

- the smallest district over the place, where the survey names no division below the state or province;
- the state or province, where the line names only the country.

A line stays as it is where the survey calls the land disputed or the line names an occupation, except in Australia, Canada and New Zealand, whose own lines read that way throughout. The line must end with the district's own country, so no line places one state's district in another. A name that the place readout already shows is not repeated, as for the survey's own names.

## Files

| File | Contents |
| --- | --- |
| `index.json` | The 10° cells with a pack, as `y * 36 + x`. The Nth entry is `today-districts/N.tdp`. |
| `countries.json` | Each country code with the country's label in the game's own line. A country not listed gets no districts: the United States because the survey has its counties, Israel and Palestine because the game [names that land itself](../political/README.md#palestine-captions). |
| `audit.json` | The release and the number of divisions. |

A pack is a Zstandard frame in the layout of the survey's caption tiles: a JSON header `[[name, region?, country], …]` and `[[bounds, division], …]`, then each polygon's rings in 1e-7 degrees. Borders are simplified by about 500 m.

## Gaps

- Overture has no districts for Brazil, and no Latin spelling for most of Russia's and Tunisia's. The line there opens with the state or region.
- Overlapping claims and areas no government runs (South Tibet, Aksai Chin, the Halaib and Ilemi triangles, UNDOF) are left out by name in the bake.

## Rebuilding

```sh
uv run --script tools/bakers/bake_districts.py CACHE_DIR crates/timefly/assets
```

It downloads 4.6 GB to `CACHE_DIR` once and takes about three minutes after that. The packs are pinned with the [historical surveys](../../historical/), whose tiles the caption line reads beside them; publish them as its guide describes.

## Credits

© [OpenStreetMap contributors](https://www.openstreetmap.org/copyright) (ODbL 1.0), [geoBoundaries](https://www.geoboundaries.org/) (CC BY 4.0) and Esri Community Maps contributors (CC BY 4.0), via the [Overture Maps Foundation](https://docs.overturemaps.org/attribution/). The packs are a derived database under the ODbL 1.0.
