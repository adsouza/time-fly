# LinkNYC kiosks

[link_kiosks.json](link_kiosks.json) lists Manhattan's 1,227 LinkNYC kiosks: 1,207 of the first make, most of them put up from 2016 to 2018, and 20 of the 32 ft 5G towers from 2022 on, three of those without screens. They come from the [LinkNYC kiosk locations](https://data.cityofnewyork.us/d/s4kf-3yrf) of [NYC Open Data](https://opendata.cityofnewyork.us), read on 2026-12-29. A row has the latitude, the longitude, the year of installation and the make. Six that are away to be put back count as standing; four old payphones in the city's list are left out. [The bake](../../tools/bakers/bake_link_kiosks.py) writes it.

The city places a kiosk to a few metres, and the game's streets are not quite as wide as the real ones, so the game moves each to the nearest kerb where it is in nobody's way. Their sizes are those of the city's [Street Design Manual](https://www.nycstreetdesign.info).
