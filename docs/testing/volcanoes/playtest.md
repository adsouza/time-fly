# Volcano flight checklist

Run `cargo run -p timefly --` followed by a launch argument below. Use the time bar
to inspect the [stop pairs](../../superpowers/plans/2026-12-07-volcanoes.md#stop-pairs-to-check).
The final number is years before 2026. For 1991, 1929, 1776, 1526 and 1026, use
`35`, `97`, `250`, `500` and `1000`. At each site, descend to the rim, cross the
floor and check that water, vegetation and the flight floor follow the same surface.
Check plumes from upwind and downwind. Add `--night` to inspect glow, or
append `&night` to a web region URL. Compare Present and 1929 at Erebus
and approach Ijen from the south at Present. See the
[modeling decisions and survey limits](rulings-for-review.md).

All added relief profiles and coast, flow, collapse and burial outlines are schematic, apart from Fogo's 2014–15 lava and buried villages (Copernicus EMS) and Deception's coast (SCAR ADD).
The modern Kilimanjaro and Mount Kenya ice margins are simplified survey outlines.
Their historical reconstructions and all other local ice margins are approximate.
These are owner playtest targets. Automated probes do not mark a flight complete.

## Original (51)

| Site | Launch argument | Inspect |
|---|---|---|
| Fuji | `--region=35.361,138.728,0` | cone |
| Mount St. Helens | `--region=46.2,-122.18,0` | collapse, 1980 |
| Parícutin | `--region=19.49306,-102.25139,0` | cinder, 1943 |
| Crater Lake (Mount Mazama) | `--region=42.942,-122.107,0` | caldera |
| Sakurajima | `--region=31.5772,130.6589,0` | cone, coast, activity, 1914 |
| Mayon | `--region=13.257,123.685,0` | cone |
| Pinatubo | `--region=15.13,120.35,0` | caldera, 1991 |
| Taal | `--region=14.0106,120.9975,0` | caldera |
| Krakatau (Anak Krakatau) | `--region=-6.1009,105.4233,0` | cinder, coast, 1883, 2018 |
| Tambora | `--region=-8.25,118,0` | caldera, 1815 |
| Merapi | `--region=-7.54,110.446,0` | dome |
| Bromo and Tengger | `--region=-7.942,112.95,0` | caldera |
| Toba | `--region=2.6083,98.8417,0` | caldera |
| Mauna Loa | `--region=19.475,-155.608,0` | shield |
| Mauna Kea | `--region=19.82,-155.47,0` | shield |
| Kīlauea | `--region=19.421,-155.287,0` | shield, activity, 2018 |
| Taupō | `--region=-38.7811,175.893,0` | caldera |
| Ruapehu | `--region=-39.28,175.57,0` | cone |
| Taranaki | `--region=-39.3,174.07,0` | cone |
| Tarawera | `--region=-38.2269,176.5067,0` | rift, 1886 |
| Hunga Tonga–Hunga Haʻapai | `--region=-20.5532,-175.3841,0` | plain, coast, 2022 |
| Mount Rainier | `--region=46.853,-121.76,0` | cone |
| Mount Shasta | `--region=41.409,-122.193,0` | cone |
| Mount Hood | `--region=45.374,-121.695,0` | cone |
| Yellowstone | `--region=44.43,-110.67,0` | plateau |
| Popocatépetl | `--region=19.023,-98.622,0` | cone |
| Pico de Orizaba | `--region=19.03,-97.27,0` | cone |
| Cotopaxi | `--region=-0.677,-78.436,0` | cone |
| Chimborazo | `--region=-1.469,-78.817,0` | cone |
| Ojos del Salado | `--region=-27.109,-68.541,0` | cone |
| Villarrica | `--region=-39.42,-71.93,0` | cone |
| Mount Pelée | `--region=14.809,-61.166,0` | dome |
| Soufrière Hills | `--region=16.72,-62.18,0` | dome, 1995 |
| Vesuvius | `--region=40.821,14.426,0` | cone |
| Etna | `--region=37.748,14.999,0` | cone, activity |
| Stromboli | `--region=38.789,15.213,0` | cone, activity |
| Santorini (Thera) | `--region=36.404,25.396,0` | dome, coast |
| Hekla | `--region=63.983,-19.666,0` | cone |
| Eyjafjallajökull | `--region=63.633,-19.633,0` | cone |
| Surtsey | `--region=63.303,-20.604,0` | cinder, coast, 1963 |
| Teide and Las Cañadas | `--region=28.271,-16.641,0` | caldera |
| Kilimanjaro | `--region=-3.07,37.35,0` | cone |
| Ol Doinyo Lengai | `--region=-2.764,35.914,0` | cone |
| Nyiragongo | `--region=-1.52,29.25,0` | cone, activity |
| Erta Ale | `--region=13.601,40.666,0` | shield, activity |
| Mount Cameroon | `--region=4.203,9.17,0` | cone |
| Ararat | `--region=39.7,44.3,0` | cone |
| Damavand | `--region=35.951,52.109,0` | cone |
| Elbrus | `--region=43.351,42.442,0` | cone |
| Klyuchevskaya Sopka | `--region=56.056,160.642,0` | cone |
| Erebus | `--region=-77.53,167.17,0` | cone, activity |

## P1 (11)

| Site | Launch argument | Inspect |
|---|---|---|
| Batur | `--region=-8.242,115.375,0` | caldera, cone, flow |
| Rinjani | `--region=-8.41,116.4,0` | caldera, cone, dome, 1257, 1944, 1966, 1994 |
| Paektu | `--region=41.98,128.08,0` | caldera, 946 |
| Ngorongoro | `--region=-3.17,35.58,0` | caldera |
| Mount Aso | `--region=32.884,131.104,0` | caldera, activity, cone, dome |
| Lake Atitlán | `--region=14.69,-91.2,0` | caldera, cone |
| Laki | `--region=64.064,-18.226,0` | terrain, vent spacing, flow, 1783 |
| Piton de la Fournaise | `--region=-21.244,55.708,0` | shield, flow, 2007 |
| Novarupta and Katmai | `--region=58.27,-155.157,0` | dome, cone, caldera, deposit, 1912 |
| Deception Island | `--region=-62.960,-60.638,0` | surveyed coast, Neptune's Bellows, 1967 |
| Yasur | `--region=-19.532,169.447,0` | cinder, vent spacing, activity |

## P2 (18)

| Site | Launch argument | Inspect |
|---|---|---|
| Eldfell | `--region=63.4346,-20.2507,0` | cinder, coast, 1973 |
| Bandai | `--region=37.601,140.072,0` | collapse, caldera, deposit, 1888 |
| Capelinhos | `--region=38.603,-28.832,0` | cinder, coast, 1957 |
| Nishinoshima | `--region=27.247,140.874,0` | cinder, coast, 1973, 2013 |
| Rabaul | `--region=-4.271,152.203,0` | caldera, coast, deposit, 1878, 1937, 1994 |
| Unzen | `--region=32.761,130.299,0` | dome, caldera, 1792, 1990 |
| Bezymianny | `--region=55.972,160.595,0` | collapse, dome, 1956 |
| Santa María and Santiaguito | `--region=14.757,-91.552,0` | cone, caldera, dome, 1902, 1922 |
| Anak Ranakah | `--region=-8.637,120.5302,0` | dome, 1987 |
| Tolbachik | `--region=55.832,160.326,0` | cone, vent spacing, flow, 1975, 2012 |
| Arenal | `--region=10.463,-84.703,0` | cone, flow, 1968 |
| Fuego and Acatenango | `--region=14.473,-90.88,0` | cone, activity |
| Masaya | `--region=11.985,-86.165,0` | cone, activity, caldera |
| Ambrym | `--region=-16.25,168.12,0` | caldera, activity, cone |
| Nevado del Ruiz | `--region=4.892,-75.324,0` | cone, deposit, 1985 |
| Mount Kenya | `--region=-0.152,37.308,0` | cone |
| Mount Baker | `--region=48.777,-121.813,0` | cone, caldera |
| Longonot | `--region=-0.914,36.456,0` | cone |

## P3 (19)

| Site | Launch argument | Inspect |
|---|---|---|
| Rangitoto | `--region=-36.789,174.86,0` | cone, coast, 1450 |
| Devils Tower | `--region=44.5902,-104.7146,0` | plain, column |
| Shiprock | `--region=36.6874,-108.8365,0` | plain, dike, column |
| Arthur’s Seat | `--region=55.944,-3.161,0` | cone, dike |
| Puy de Dôme and Chaîne des Puys | `--region=45.775,2.97,0` | dome, vent spacing |
| Sete Cidades | `--region=37.87,-25.78,0` | caldera |
| Kelimutu | `--region=-8.77,121.82,0` | caldera |
| Ijen | `--region=-8.058,114.242,0` | caldera, activity, cone |
| Quilotoa | `--region=-0.858,-78.903,0` | caldera, 1280 |
| Suswa | `--region=-1.151,36.357,0` | caldera, dome |
| Ngauruhoe and Tongariro | `--region=-39.1567,175.632,0` | cone, caldera, 2012 |
| Whakaari / White Island | `--region=-37.52,177.18,0` | cone, coast, activity |
| Maug Islands | `--region=20.02,145.22,0` | plain, coast |
| Cleveland | `--region=52.825,-169.944,0` | cone, coast |
| Sarychev Peak | `--region=48.092,153.2,0` | cone, coast |
| Pico | `--region=38.47,-28.4,0` | cone, flow, 1718, 1720 |
| Fogo | `--region=14.95,-24.35,0` | collapse, cone, flow, 2014 |
| Nyamuragira | `--region=-1.408,29.2,0` | shield, flow, 2011 |
| Redoubt | `--region=60.485,-152.743,0` | collapse |
