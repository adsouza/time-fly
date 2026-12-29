# Bus, cab and ambulance streets

[london.bin](london.bin), [karachi.bin](karachi.bin) and [new_york.bin](new_york.bin) are separate databases derived from
© OpenStreetMap contributors, available under
[ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/).
See [OpenStreetMap copyright and attribution](https://www.openstreetmap.org/copyright).
Their tiles come from [OpenFreeMap](https://openfreemap.org), © [OpenMapTiles](https://openmaptiles.org).

They hold the streets that the game's buses, cabs and ambulances drive on, with the bus stops and the
traffic lights along them. Desktop and web builds embed them.

| | London | Karachi | New York |
| --- | --- | --- | --- |
| Ground | out to about the North and South Circular Roads | its surveyed streets, from Clifton to Liaquatabad and Gulshan-e-Iqbal | Manhattan up to about 155th Street, with the parts of Brooklyn and Queens across the river |
| Stretches of street | 6,381 | 4,567 | 2,753 |
| Main streets kept | 986 of 1,111 km | 878 of 1,010 km | 608 of 812 km |
| Stops | 4,210 | 48 | 1,081 |
| Lights | 6,502 | 481 | 6,762 |

The vehicles of the older stops (London's back to 1857, Karachi's and New York's in 1991) use the
same streets where the game draws them, and go by the signals drawn there instead of the lights in
the table.

Karachi's map has few stops: its minibuses also halt anywhere along the road, as passengers wave
them down.

- The streets, stops and lights are the ones the [modern street packs](../roads/modern/README.md)
  draw: tertiary streets and up, without motorways, slip roads and tunnels.
- A pack doesn't say which way a one-way street runs. That comes from the OpenFreeMap tiles the
  packs were baked from. In London the two sources agree on all but one of the 19,360 pieces that
  carry both.
- Only streets that lead on to one another for ever are kept, so no bus is stranded in a dead end
  or has to turn round.
- A stop belongs to the side of the street it stands on. London and Karachi drive on the
  left, New York on the right.

New York's streets are for its cabs, from 1929 on, and its ambulances. Neither stop at the bus
stops: a cab halts wherever someone waves it down. Half of the ambulances are on a call: the lights
turn green for those.

London's hansoms, cabs, drays and delivery vans of 1857, 1900 and 1929 drive the same streets among
its buses. The horse and ox carts of every other town have no table: the game puts their streets
together from those it draws in the year shown
([laid.rs](../../crates/timefly_core/src/transport/buses/laid.rs)). Which carts each land had, and
when, is in [carts.rs](../../crates/timefly_core/src/transport/buses/carts.rs). The tuk-tuks, auto
rickshaws and other three-wheelers that followed them drive on such streets too, by the tables in
[trikes.rs](../../crates/timefly_core/src/transport/buses/trikes.rs); Karachi's drive among its
minibuses. The cars that drive themselves about American cities today have no table either: where they go, and which cars they are,
is in [cars.rs](../../crates/timefly_core/src/transport/buses/cars.rs), with New York's cabs.

The buses do not follow real routes. They turn where they like, and the numbers on their displays
are only names. The lights change to suit them: no real timings are used.

Rebuild one with the present-day packs installed
(`python3 packaging/fetch_modern.py crates/timefly/assets`):

```sh
uv run --script tools/bakers/bake_buses.py london TILE_CACHE
```

[bake_buses.py](../../tools/bakers/bake_buses.py) describes the format.
