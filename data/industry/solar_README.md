# Solar farms

| File | What it says |
|---|---|
| `solar_osm.bin` | 85,500 of today's plants, from OpenStreetMap |
| `solar_sam.bin` | 98,900 plants found in satellite pictures, many of them the same ones |
| `solar_plants.json` | The plants of the 1980s, and the towers that fields of mirrors shine at |

`timefly_core::settlement::solar` reads them. It leaves out a plant of `solar_sam.bin` that
`solar_osm.bin` covers a good part of, each time a region is made. So the two tables stay apart, as
their licences ask, and neither holds anything of the other's.

Each plant is an outline, a kind and the way its rows run. The kinds are panels that lie fixed, panels
that turn after the sun about an axis from north to south, long troughs of mirrors, and flat mirrors
on posts round a tower. `tools/bakers/bake_solar.py` bakes the two `.bin` files, and its docstring gives
their layout. They are stored in [Time Fly Data](https://github.com/adsouza/time-fly-data) and fetched
by `python3 packaging/fetch_tables.py`.

## What is measured and what is guessed

- **Which way the rows run** is measured where OpenStreetMap maps a plant's rows one by one, which also
  tells fixed panels from those that turn. Another of its plants takes after the nine nearest of about
  its latitude. **A guess:** a plant of `solar_sam.bin` goes by its country and size (`TRACKERS` in the
  baker), with rows from east to west if fixed and from north to south if they turn.
- **Dates.** Most plants of today have none and stand from 2012 on; the game's last stop before today is
  1991, so only the hand-kept ones show there.
- **How far apart the rows stand** is a usual distance for the latitude, not each plant's own.
- **1991.** The outlines of Solar One, the nine SEGS plants, Lugo and Rancho Seco in California, and
  Themis in France, were read off Landsat 5 pictures of 1990 and 1991. The plant of 1983 on the Carrizo
  Plain could not be made out in them and is left out.
- **Towers.** Their places were read off Sentinel-2 pictures of 2025 and 2026 and are good to about 50 m.
  Their heights and years are the usual published figures, entered by hand with no source noted for
  each. **Estimated:** the heights of China's towers from 2024 on, 200 m for most.
- Plants below half a hectare, and panels on roofs, are left out.

## Sources

| Source | Licence |
|---|---|
| `solar_osm.bin`: © [OpenStreetMap](https://www.openstreetmap.org/copyright) contributors, through [Overture Maps](https://overturemaps.org) `base/infrastructure` 2026-12-16.0 | [ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/), and so is the table |
| `solar_sam.bin`: TransitionZero, [Solar Asset Mapper](https://zenodo.org/records/20843067) (TZ-SAM), outlines made simpler and kinds added | [CC BY-NC 4.0](https://creativecommons.org/licenses/by-nc/4.0/) (non-commercial), and so is the table |
| `solar_plants.json`: read off [Landsat 5](https://www.usgs.gov/landsat-missions) (USGS, public domain) and Copernicus Sentinel-2 pictures | the repository's own |

The sheep that graze between some farms' panels are made up: which farms let a flock in is not mapped.
