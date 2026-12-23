# Medieval monasteries

The Cistercian abbeys and Franciscan friaries of 90 regions of Europe, from

> Boranbay, S. and Guerriero, C. (2019). A novel dataset on a culture of cooperation and inclusive
> political institutions in 90 European historical regions observed between 1000 and 1600.
> *Data in Brief* 27, 104731. <https://doi.org/10.1016/j.dib.2019.104731>.

| File | What it holds | Licence |
|---|---|---|
| `cistercians.csv` | The authors' sheet "Cistercians", 699 abbeys, unaltered | [CC BY-NC-ND 4.0](https://creativecommons.org/licenses/by-nc-nd/4.0/) |
| `franciscans.csv` | The authors' sheet "Franciscans", 2,979 friaries, unaltered | CC BY-NC-ND 4.0 |
| `places.json` | Our own positions, `[row, lat, lon]`, by the row's number from 0 | [ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/), © OpenStreetMap contributors (Overture Maps); Wikidata (CC0) |

**Never edit the two CSV files.** The licence allows sharing the tables but not altered versions. Only
the file format differs from the published workbook (`mmc2.xlsx`): every row and cell is as the authors
wrote it, with their notes at the foot. Put a better position in `places.json` and a rule about dates in
code. The game joins them when it loads ([`monasteries.rs`](../../../crates/timefly_core/src/landmarks/monasteries.rs)).

## What the game does with them

- **Cistercian abbeys** settled in remote valleys. Each is a landmark of rank 0 in group `monasteries`, as
  the generic [stadiums](../README.md#stadiums) are: it grades its ground and keeps it clear, and never
  captions. It stands from its founding to its closure. In Britain and Ireland it is a ruin from then on.
  Elsewhere it is gone.
- **Franciscan friaries** settled in the towns, so
  [`friaries.rs`](../../../crates/timefly_core/src/settlement/friaries.rs) builds them into the towns'
  own plans. A town that no gazetteer has is added as a market town of 6 ha from the year its first friary
  opened.
- A house within 150 m of a named landmark is left to the landmark.

## What the tables leave open

- **Abbeys' positions** are cut off to a hundredth of a degree (about a kilometre). 430 of them have a
  Wikidata item within 4 km, whose coordinates we use. Every abbey then moves to the nearest dry, gentle
  ground on the game's own terrain, dry at 1200, 1350 and 1776: 0 to 1,100 m away. Two are published at sea: New Romney (its longitude has
  the wrong sign and is off by a degree and a half) and Valvisciolo di Carpineto. They stand at their
  towns. Savigny is listed twice and drawn once.
- **Friaries' positions** are their towns', to the minute of arc. 2,223 match a place of the same name in
  Overture's divisions, some of them far off: Paris is published at 48°05′ rather than 48°50′.
- **Friaries' closures** are not recorded: all but 19 are written as active in 2011. The game closes them
  by country and region instead: England and Wales 1538, Scotland 1560, Ireland 1540 to 1603, the Dutch
  Republic 1580, Lutheran Germany by 1535, France 1790, Belgium 1796, the rest of Germany 1803, Portugal 1834,
  Spain 1835, Italy 1866. The full table, with reasons, is `CLOSED` in `friaries.rs`. These are our
  dates, not the authors'.

## Rebuild

`tools/bakers/bake_monasteries.py` writes all three files. Its header lists the inputs.
