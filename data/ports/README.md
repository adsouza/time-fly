# Container docks

[quays.json](quays.json) is a separate database derived from © OpenStreetMap contributors,
available under [ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/).
See [OpenStreetMap copyright and attribution](https://www.openstreetmap.org/copyright).
It comes by way of the [Overture Maps Foundation](https://overturemaps.org), release 2026-12-16.0.

It lists 532 quays of 337 container docks, where the game's cranes load containers from ships onto
trucks. Desktop and web builds embed it. A row holds

- `at`: the latitude and longitude of the middle of the quay's edge,
- `out`: the bearing out over the water, in degrees,
- `length` along the edge and `depth` of the yard behind it, in metres,
- `from` and `until`: the years the dock opened and closed. A dock without `from` shows at the
  Present only,
- `name`: OpenStreetMap's names for the yards there.

The quays lie on the shore that the game draws, which can be some tens of metres off the real one.
272 docks lie where the game has no fine shore yet and are left out, among them Gdynia and
Melbourne's Swanson Dock. All of the 50 busiest container ports of 2024 have docks. The ships, their
berths and the companies on the containers are made up.

[terminals.json](terminals.json) marks 82 terminals by hand that OpenStreetMap has no container yard
for, or that the yards there don't fit, among them Busan, Tianjin, Hamburg and Long Beach. Each has
the two ends of its quay's `edge`, read off Copernicus Sentinel-2 pictures of 2025 and 2026, and
where a pier is narrow the greatest `depth` of its yard in metres. They take the place of
OpenStreetMap's yards there.

[years.json](years.json) has the years, each with the page it comes from. It is edited by hand: the
quays within `within_m` metres of `at` take a dock's years, and a later dock overrides an earlier
one. Only docks with a source are in it, so many old ones are missing at 1974 and 1991.

After a change to the years, the marked terminals or the drawn shores:

```sh
PYTHONPATH=tools/bake uv run --script tools/bakers/bake_port_quays.py /tmp/port-cache
```

[bake_port_quays.py](../../tools/bakers/bake_port_quays.py) describes how the quays are fitted.

# Cruise ports

[cruise_berths.json](cruise_berths.json) is a separate database derived from © OpenStreetMap
contributors, under the same licence and by the same way. It lists 157 berths at 99 of the world's
big cruise ports, where ships of Ocean Circus, a made-up company, lie at piers. A row holds

- `at`: the latitude and longitude of the middle of the pier's edge,
- `out`: the bearing out over the water, in degrees,
- `ship`: the largest kind of ship that comes there (`giant`, `modern`, `expedition` or `sail`),
- `prow`: 1 where the ship's prow points to the right of one who looks from the water to the pier,
  otherwise -1,
- `way` and `reach`: which way a causeway leads to the land (`back` from the pier's middle, or on past
  an end, `ahead` or `astern`) and how far it is, in metres,
- `from`, `until` and `name`: the port's years and name.

[cruise_ports.json](cruise_ports.json) has the ports and is edited by hand: where their ships lie,
how many berths to lay, the largest kind of ship, and the years with the pages they come from. A
port without `from` shows at the Present only. So far 16 have it. The berths are fitted to the shores
that the game draws and to OpenStreetMap's piers, so they can be some tens of metres off the real
ones. Nine ports lie where the game has no fine shore yet and get no berth: Cozumel's Punta Langosta,
Grand Turk, Falmouth, Castries, Roatán, Costa Maya, Bermuda, Civitavecchia and Flåm.

After a change to either the ports or the drawn shores:

```sh
PYTHONPATH=tools/bake uv run --script tools/bakers/bake_cruise_berths.py /tmp/cruise-cache
```

# Ferry harbors

[ferry_harbours.json](ferry_harbours.json) is edited by hand and derived in part from
© OpenStreetMap contributors, under the same licence: the places that the ferries of 39 harbors and
straits land at, their lines, how often they sail and the stops of the game they run at, with the pages they come
from. [World ferries](../README.md#world-ferries) tells how the game's lines are made from it.
