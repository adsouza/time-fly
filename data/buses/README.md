# London's bus streets

[london.bin](london.bin) is a separate database derived from © OpenStreetMap contributors,
available under [ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/).
See [OpenStreetMap copyright and attribution](https://www.openstreetmap.org/copyright).
Its tiles come from [OpenFreeMap](https://openfreemap.org), © [OpenMapTiles](https://openmaptiles.org).

It holds the streets that the game's double-deckers drive on, with the bus stops and the traffic
lights along them. The buses of the older stops, back to 1857, use the same streets where the
game draws them, and go by the signals drawn there instead of the lights below. It covers inner London, out to about the North and South
Circular Roads: 6,381 stretches of street (986 of 1,111 km of main streets), 4,210 stops and
6,502 lights. Desktop and web builds embed it.

- The streets, stops and lights are the ones the [modern street packs](../roads/modern/README.md)
  draw: tertiary streets and up, without motorways, slip roads and tunnels.
- A pack doesn't say which way a one-way street runs. That comes from the OpenFreeMap tiles the
  packs were baked from. The two sources agree on all but one of the 19,360 pieces that carry
  both.
- Only streets that lead on to one another for ever are kept, so no bus is stranded in a dead end
  or has to turn round.
- A stop belongs to the side of the street it stands on.

The buses do not follow real routes. They turn where they like, and the numbers on their displays
are only names. The lights change to suit them: no real timings are used.

Rebuild it with the present-day packs installed
(`python3 packaging/fetch_modern.py crates/timefly/assets`):

```sh
uv run --script tools/bakers/bake_buses.py TILE_CACHE
```

[bake_buses.py](../../tools/bakers/bake_buses.py) describes the format.
