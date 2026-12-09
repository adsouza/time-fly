# Ecology ranges

Hand-kept tables of where and when wild animals and plants, farm crops and livestock appear. They are the
project's own approximations, compiled into the game with `include_str!`, so an edit
here takes effect on the next build. The code keeps the rest: how often each animal or
crop turns up, rarity, and where on a tile it stands.

| File | Read by | What it holds |
|---|---|---|
| `animals.json` | `crates/timefly/src/wildlife/ranges.rs` | Recent and Ice Age animals, deep-time Cenozoic mammals, the polar coast, camels, bamboo, Galápagos, sea turtles, dodos |
| `crops.json` | `crates/timefly/src/plants/ranges.rs` | Wheat, maize and rice in farm fields |
| `plants.json` | `crates/timefly/src/plants/ranges.rs` | Coconut palms, bananas, pineapples and Venus flytraps |
| `livestock.json` | `crates/timefly_core/src/settlement/farms.rs` | Cattle, zebu, water buffalo, sheep, goats, pigs, chickens, horses and llamas in farm stockyards |

## Boxes

Every range is a list of boxes in present-day degrees (`timefly_core::ranges::Area`):

```json
{"lat": [21, 39], "lon": [105, 120], "until": 50, "note": "South China tigers were common until the 1950s"}
```

- `lat`: south and north edges. `lon`: west and east edges. Boxes never cross the
  antimeridian; use two boxes there (see Wrangel Island).
- Dates, all optional and inclusive:
  - `since`: present at ages up to this many years before present (`"since": 9000` means from 9 ka on).
  - `until`: present at ages of at least this many years before present (`"until": 100` means up to 100 years ago).
  - `since_ce` and `until_ce`: the same in calendar years, for dates tied to history (`"since_ce": 1550`).
  A box with `"since": 50000000, "until": 50000000` holds at the 50 Ma stop only.
- `except`: smaller boxes cut out of this one (Isabela without Fernandina).
- `note`: free text for reviewers. The game ignores it.

A spot is in a range when any of its boxes holds it.

## How each table is read

- `animals.json`, `modern`: each row lists one animal, and optionally `continents`,
  `biomes` (the game's `BiomeClass` names), `elevation_m` and shared `regions`. Every
  row that holds a spot adds its animal, in table order, and the seed picks one of
  them. Rows for the same animal (Lion in Africa, Lion in the Maghreb) can sit side by side.
- `animals.json`, `cenozoic`: rows are tried in order and the first that holds gives the
  choice of animals (repeat an animal to make it more likely). `except_biomes` excludes
  biomes. Deep-time boxes use the present-day latitude and longitude of the crust under
  the player, as the game already did.
- `animals.json`, `regions`: named box lists that `modern` and `cenozoic` rows name in
  their `regions` list instead of repeating the boxes.
- `animals.json`, `penguin_colonies`: real breeding colonies as points, not boxes
  (`name`, `lat`, `lon`, optional `note`), each inside the `penguin` range. In the last
  21,000 years a large group always gathers on the nearest shore that suits penguins (within
  8 km), and the region marks it with black dots that show from altitude.
- The other lists in `animals.json`, `crops.json` and `plants.json` are plain ranges. The
  code combines them: for example, crops first check `farming`, then `americas` (maize, then colonial
  wheat), then `no_farming_yet`, `paddy`, `old_world_maize` and `wheat`.
- `livestock.json`: regions are tried in order and the first whose `areas` hold the farm
  decides. Within it, the first herd whose dates (and `areas`, if given) match is kept,
  otherwise none, so herds are listed newest first. Each pen keeps one of the herd's
  animals, picked by the farm's seed: repeat an animal to make it commoner.

Unknown keys, unknown animal or biome names, and malformed boxes fail the tests
(`cargo test -p timefly --lib ranges` and `cargo test -p timefly_core --lib farms`).
