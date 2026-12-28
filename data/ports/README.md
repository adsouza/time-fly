# Container docks

[quays.json](quays.json) is a separate database derived from © OpenStreetMap contributors,
available under [ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/).
See [OpenStreetMap copyright and attribution](https://www.openstreetmap.org/copyright).
It comes by way of the [Overture Maps Foundation](https://overturemaps.org), release 2026-12-16.0.

It lists 425 quays of 241 container docks, where the game's cranes load containers from ships onto
trucks. Desktop and web builds embed it. A row holds

- `at`: the latitude and longitude of the middle of the quay's edge,
- `out`: the bearing out over the water, in degrees,
- `length` along the edge and `depth` of the yard behind it, in metres,
- `from` and `until`: the years the dock opened and closed. A dock without `from` shows at the
  Present only,
- `name`: OpenStreetMap's names for the yards there.

The quays lie on the shore that the game draws, which can be some tens of metres off the real one.
281 docks lie where the game has no fine shore yet and are left out, among them Hamburg,
Tanger Med and Yangshan. Others are missing because nobody has mapped their yards as such, among
them Busan and Kaohsiung. The ships, their berths and the companies on the containers are made up.

[years.json](years.json) has the years, each with the page it comes from. It is edited by hand: the
quays within `within_m` metres of `at` take a dock's years, and a later dock overrides an earlier
one. Only docks with a source are in it, so many old ones are missing at 1974 and 1991.

After a change to either the years or the drawn shores:

```sh
PYTHONPATH=tools/bake uv run --script tools/bakers/bake_port_quays.py /tmp/port-cache
```

[bake_port_quays.py](../../tools/bakers/bake_port_quays.py) describes how the quays are fitted.
