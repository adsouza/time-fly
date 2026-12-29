# Wind turbines, windmills and wind pumps

| File | What it says | Read by |
|---|---|---|
| `wind.bin` | Every turbine and surviving windmill with a known place | `timefly_core::settlement::wind` |
| `windmills.json` | Which villages had mills to grind their grain or pump their water, when, and of which kinds | `settlement::wind::villages` |
| `wind_pumps.json` | Where pumps stood out in the country, away from the villages | `settlement::wind::pumps` |

`timefly_settlement::wind` puts them on the ground of a settlement tile: the mapped ones where they
stand, before anything else is laid out; a village's on the highest open ground beside it; and the
country's pumps on a grid with some play, where the ground is open, level and dry.

## `wind.bin`

Baked by `tools/bakers/bake_wind.py`, whose docstring gives the layout. It is stored in
[Time Fly Data](https://github.com/adsouza/time-fly-data) and fetched by
`python3 packaging/fetch_tables.py`.

- **Turbines today** (479,000): OpenStreetMap's wind generators, through Overture Maps, and those
  that only the registers behind GOWIRES know. Turbines on roofs and those that turn about an upright
  shaft are left out. Hub heights and rotors come from OpenStreetMap's own tags, or else from GOWIRES,
  the European offshore turbine database or the US Wind Turbine Database. A turbine with no size
  anywhere takes one from its power, at 400 W a square metre, or else its country's median, as far as
  the gap to the next one allows.
- **Turbines of 1991** (9,600): the US database's first release, which still lists California's farms
  of the 1980s; the turbines that OpenStreetMap dates to 1991 or before; and Vindeby, at sea off
  Lolland. **Estimated:** Denmark had about 3,000 by then, and no open map says where, so an even
  share of today's Danish places on land stand in for them, with small machines. The figure of 3,000
  is an estimate too.
- **Windmills** (5,800): Wikidata's, with a place, and OpenStreetMap's where Wikidata has none within
  60 m, for La Mancha, Nashtifan, western Portugal, the west of the Netherlands and East Frisia. One that is lost, with no year given, is taken to have stood until 1940. One with
  no date stands from 1820. Kinderdijk's are dated by hand: 1740.

| Source | Licence |
|---|---|
| © [OpenStreetMap](https://www.openstreetmap.org/copyright) contributors, through [Overture Maps](https://overturemaps.org) `base/infrastructure` 2026-12-16.0 and the Overpass API | ODbL 1.0 |
| [GOWIRES](https://zenodo.org/records/18768952), a global table of wind turbines | CC BY 4.0 |
| [European offshore wind turbines](https://zenodo.org/records/17311571) | ODbL 1.0 |
| [US Wind Turbine Database](https://energy.usgs.gov/uswtdb/) v1.0 and v9.0 (Hoen et al.) | public domain |
| [Wikidata](https://www.wikidata.org) | CC0 1.0 |

The table is shared under the [ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/).

## `windmills.json` and `wind_pumps.json`

Hand-kept, in the box format of [`data/ecology`](../ecology/README.md). In both, the first row with
an area that holds the place and date decides. The dates are when a kind was usual, not its first or
last example. The chances and distances are **estimates** made to agree with these counts:

- The Netherlands had 6,000 to 8,000 mills in 1750 and 9,000 in 1850; Britain 5,000 to 10,000 in
  1820; France 8,700 in 1847; Germany 18,242 in 1895; Finland 20,000 in 1900
  ([Low-tech Magazine](https://solar.lowtechmagazine.com/2009/10/history-of-industrial-windmills.html),
  [Wind-Works](https://wind-works.org/traditional-windmills-in-germany-at-the-turn-of-the-19th-century/),
  [Wikipedia](https://en.wikipedia.org/wiki/Windmill)).
- Drainage mills are written of at Alkmaar in 1408, large ones with eight sides came about 1565, and
  steam took over from the middle of the 19th century
  ([Flevolands Geheugen](https://www.flevolandsgeheugen.nl/page/12815/discharge-from-polders-by-windmills)).
- Halladay's self-governing pump dates from 1854. Pumps came to the Plains in numbers in the 1870s and
  had their best years from the 1880s to the 1920s, wood giving way to steel
  ([Encyclopedia of the Great Plains](https://plainshumanities.unl.edu/encyclopedia/doc/egp.ii.062.html),
  [National Park Service](https://www.nps.gov/articles/windmills.htm)). The United States had about
  600,000 in 1930 and 60,000 today ([Wikipedia](https://en.wikipedia.org/wiki/Windpump)).
- About a million farm pumps are at work, most of them in Australia and Argentina
  ([FAO](https://www.fao.org/docrep/010/ah810e/AH810E10.htm)). South Africa's are thickest in the
  Karoo, the Free State and the Northern Cape
  ([Heritage Portal](https://www.theheritageportal.co.za/node/6682)).
- The Lasithi plateau of Crete had over 10,000, with white cloth sails, from the early 20th century;
  fewer than 5,000 stand, most of them idle
  ([Amusing Planet](https://www.amusingplanet.com/2016/01/the-windmills-of-lasithi-plateau.html)).
- Persian mills with upright vanes are written of in the 9th century, and Nashtifan's stand
  ([UNESCO tentative list](https://whc.unesco.org/fr/listesindicatives/6192)).
