# Power lines

The game strings the world's overhead power lines from pylon to pylon where OpenStreetMap maps them: every line of 100 kV and more, and the lesser ones that end at a solar or wind farm. That is 643,000 lines with about 18 million pylons. They run beside freeways, round towns and out to power stations wherever the real ones do.

`modern-power/{N}.pwl` packs hold the lines (50 MB in all). They stream by area with the [other surveys](../modern/), so a flight fetches only the packs round it. [`index.json`](index.json) gives each pack's bounds and years; it is one of the game's startup tables. Byte layouts are in the [bake script](../../tools/bakers/bake_power_lines.py)'s docstring.

## What is mapped and what is made up

- **Pylons** stand where the line's mapped points are. Where a line is mapped with few points, the bake puts pylons between them, as far apart as is usual for its voltage.
- **Their shape** comes from the towers' own tags (1.5 million have one). A line without tagged towers gets the shape that most tagged lines of its voltage have in its country, or else a guess (`_usual`). Their height follows the voltage and the shape, and rises where the wires would hang too low over a hill. It is not the real height.
- **Lines to farms**: many solar and wind farms have no mapped line, because their cables run underground or nobody has mapped them. A farm of at least 20 hectares or 5 turbines that lies 0.4 to 6 km from a mapped line gets a made-up row of poles to the nearest one, 21,625 of them. None crosses the sea.
- **Yards** stand where a line ends within a mapped substation. The gantry, switches and transformer are the same everywhere, sized by the line. The game's made-up power company, Megawatt Mogul, has its logo over the gantry and on the transformer, and on the transformers of the streets' utility poles.

## Years

A line stands from its mapped year on; only 3,487 have one. For the rest, `undated_share` in `crates/timefly_core/src/settlement/power.rs` says what share of a country's lines stood by a year: none before 1908, some in 1929 in North America, Europe and Japan, and most by 1991. It is a guess from when each country built up its supply. No voltage appears before it was first used anywhere (220 kV in 1923, 380 kV in 1952, 735 kV in 1965). Lines below 100 kV and the made-up ones belong to today's farms, so they appear only at the Present.

## Rebuild

```sh
uv run --script tools/bakers/bake_power_lines.py fetch CACHE_DIR
uv run --script tools/bakers/bake_power_lines.py bake CACHE_DIR crates/timefly/assets
```

The bake also reads the [wind](../industry/wind_README.md) and [solar](../industry/solar_README.md) tables, for the farms. Then follow [Updating the data](../modern/README.md#updating-the-data).

## Credits

© [OpenStreetMap contributors](https://www.openstreetmap.org/copyright), [ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/), via [Overture Maps](https://overturemaps.org), base theme, release 2026-12-16.0. The packs are shared under the ODbL 1.0. Countries: Natural Earth 5.1.2 (public domain).
