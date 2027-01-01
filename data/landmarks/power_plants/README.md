# Power plants

`plants.json` holds the world's larger power plants, other than wind and solar farms, which have
tables of their own ([wind](../../industry/wind_README.md), [solar](../../industry/solar_README.md)).
The game reads it in `timefly_core::landmarks::power_plants` as generic landmarks without captions, and
`timefly_landmarks_engineering::power_plants` builds them. All of them are Megawatt Mogul's, the
game's made-up power company, and carry its logo.

## Sources

| Source | What it gives | Licence |
| --- | --- | --- |
| [OpenStreetMap](https://www.openstreetmap.org/copyright), through [Overture Maps](https://overturemaps.org) 2026-12-16.0 (`base/infrastructure`) | Each plant's outline, fuel, capacity and year; its generators; its cooling towers with their widths | ODbL 1.0 |
| [Global Power Plant Database v1.3.0](https://datasets.wri.org/datasets/global-power-plant-database), World Resources Institute (2021), pinned in [`data/sources.json`](../../sources.json) | Capacity, fuel and commissioning year | CC BY 4.0 |
| [Wikidata](https://www.wikidata.org) | Opening and closing years, and the plants that are gone | CC0 |

`plants.json` is a database derived from OpenStreetMap's and is available under the
[ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/).

WRI's database alone would not do. Its points are often a kilometre or more out, half its plants have
no commissioning year, it says almost nothing of plants that closed, and it ends in 2021.

## What is in it

One row a plant: name, style, latitude, longitude, yaw (degrees clockwise from north), length and
width (m) of the works, capacity (MW), units, the years it was built, built anew and pulled down
(0 for none), low cooling cells, and the great cooling towers (along, across and width of the foot, in
metres from the middle of the works), and the plant's whole site (how far its middle lies along and
across from that of the works, its length and its width). The styles are numbered as in
`PowerPlantStyle`.

- **Which plants.** At least 50 MW for coal; 100 MW for gas, oil and hydro; 30 MW for biomass; 20 MW
  for waste; 10 MW for nuclear and geothermal. Of plants mapped one inside another, the biggest.
- **Where.** The works are a rectangle that fits inside the outline, clear of the cooling towers and as
  near the mapped generators as it goes. A plant with no room for the smallest works is left out.
- **The site** is the largest rectangle round the works that the outline holds. The buildings that
  other maps have on it are the plant's own boiler houses and chimneys, so the game does not raise
  them as offices beside the model.
- **Hydro plants** get a powerhouse only where the outline is the powerhouse's own. Those at the dams
  the game builds itself ([`dam_walls.json`](../dam_walls.json), [`gorges.json`](../../hydrology/gorges.json)
  and the named dams) are left out, so that nothing stands there twice.
- **When.** The earliest year the three sources give. WRI's is an average over a plant's units.
- **Named landmarks** such as Battersea take the place of the plant in this table.
- **At the shore** the game's coast may leave a plant in the sea. It stands on a quay there.

## What is a guess

- **Undated plants.** Some 2,700 plants have no year anywhere. They stand only at the Present (the
  table gives them 2001), so 1991 has fewer plants than it had.
- **Older works.** A plant from before 1946 that was built anew on its ground is a brick station until
  then. One from before 1968 that runs gas turbines today had boilers until 1995 or the database's
  year, whichever is later.
- **Plants that are gone** come from Wikidata's point, so they lie along the compass, and have no
  cooling towers. One with no closing year is gone by 2001. A reactor's buildings stand for 25
  years after it closes.
- **The buildings.** Everything inside the rectangle, the chimneys included: Overture has none.
  Chimneys and halls take their height and number from the capacity and the units; a cooling tower
  is a quarter higher than its foot is wide.
- **Reactors** stand under domes, except where the map or the plant's name says that they boil their
  water or are cooled by gas.

## Reproduction

```sh
uv run --script tools/bakers/bake_power_plants.py fetch CACHE_DIR
uv run --script tools/bakers/bake_power_plants.py bake CACHE_DIR data/landmarks/power_plants/plants.json
```
