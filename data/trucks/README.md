# Highways without trucks

[bans.bin](bans.bin) is a separate database derived from © OpenStreetMap contributors,
available under [ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/).
See [OpenStreetMap copyright and attribution](https://www.openstreetmap.org/copyright).
It comes by way of the [Overture Maps Foundation](https://overturemaps.org), release 2026-12-16.0.

It lists the highways and slip roads that trucks may never use, such as New York's parkways and
FDR Drive: 6,079 OpenStreetMap ways, by their ids. The game's container trucks keep off them.
Desktop and web builds embed it.

- Only ways that the [modern street packs](../roads/modern/README.md) draw as a highway or slip
  road are listed.
- A ban at some hours, in one direction or with an exception for deliveries doesn't count, nor
  does a limit on weight or height alone.

The trucks do not follow real routes, and the companies on their containers are made up.

Rebuild it with the present-day packs installed
(`python3 packaging/fetch_modern.py crates/timefly/assets`):

```sh
PYTHONPATH=tools/bake uv run --script tools/bakers/bake_truck_bans.py
```

[bake_truck_bans.py](../../tools/bakers/bake_truck_bans.py) describes the format.
