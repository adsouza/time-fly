# D-PLACE Ethnographic Atlas House-Shape Audit & Binford Forager Summary

> **Licence:** CC BY-NC 4.0 (separate non-commercial audit report).
> **Sources:** D-PLACE `dplace-dataset-ea` v3.3 (Murdock et al. 1999; Gray 1999) and `dplace-dataset-binford` v3.3 (Binford 2001), Kirby et al. (2016), *PLOS ONE* 11(7): e0158391.
> **Reproduce:** `uv run --project tools/bake python tools/bakers/bake_dplace.py`

## Caveats

- Ethnographic Atlas and Binford records come mostly from 19th- and 20th-century accounts, many after displacement or colonial contact. They are used as a comparative guide, not a literal prehistoric record.
- Outdated source ethnonyms are normalized to respectful current names in this report.
- Game shapes are evaluated for traditional rural villages (`Tier::Village`) at **1510 CE** (pre-colonial defaults) against `EA079` (ground plan: `round` = 1–4, `rect` = 5–6) and `EA082` (roof shape: `curved_cone` = 1–5, `flat` = 7, `pitched` = 6/8/9).

## Overall Agreement

- **Ground plan (`EA079`):** 985 / 1197 (82.3%)
- **Roof shape (`EA082`):** 909 / 1135 (80.1%)
- **Pre-fix baseline (`origin/main` 83621b8):** ground plan 816 / 1197 (68.2%), roof shape 753 / 1135 (66.3%)

## Agreement by Kit Family

| Kit family | Game plan/roof | n | Plan mismatches | Roof mismatches | EA plans | EA roofs |
| --- | --- | ---: | ---: | ---: | --- | --- |
| `african-homestead` | round/curved_cone | 318 | 50/318 | 46/312 | rect:50, round:268 | curved_cone:266, flat:23, pitched:23 |
| `north-american` | rect/pitched | 40 | 25/40 | 20/38 | rect:15, round:25 | curved_cone:20, pitched:18 |
| `lowland-longhouse` | rect/pitched | 62 | 20/62 | 20/60 | rect:42, round:20 | curved_cone:20, pitched:40 |
| `african-forest` | rect/pitched | 110 | 18/110 | 21/102 | rect:92, round:18 | curved_cone:20, flat:1, pitched:81 |
| `near-east-mud-brick` | rect/flat | 70 | 9/70 | 26/67 | rect:61, round:9 | curved_cone:17, flat:41, pitched:9 |
| `northern-arctic` | round/curved_cone | 47 | 18/47 | 17/47 | rect:18, round:29 | curved_cone:30, flat:4, pitched:13 |
| `camps` | round/curved_cone | 98 | 13/98 | 18/98 | rect:13, round:85 | curved_cone:80, pitched:18 |
| `pacific-islands` | rect/pitched | 88 | 13/88 | 10/79 | rect:75, round:13 | curved_cone:10, pitched:69 |
| `eastern-woodlands` | round/curved_cone | 20 | 10/20 | 4/17 | rect:10, round:10 | curved_cone:13, pitched:4 |
| `mediterranean-stone` | rect/pitched | 23 | 6/23 | 7/20 | rect:17, round:6 | curved_cone:6, flat:1, pitched:13 |
| `pueblo` | rect/flat | 20 | 6/20 | 7/20 | rect:14, round:6 | curved_cone:5, flat:13, pitched:2 |
| `egyptian-mud-brick` | rect/flat | 12 | 3/12 | 8/12 | rect:9, round:3 | curved_cone:4, flat:4, pitched:4 |
| `south-asian-village` | rect/pitched | 40 | 2/40 | 6/38 | rect:38, round:2 | curved_cone:2, flat:5, pitched:31 |
| `asian-stilts` | rect/pitched | 55 | 4/55 | 4/47 | rect:51, round:4 | curved_cone:3, flat:1, pitched:43 |
| `african-round-house` | round/curved_cone | 3 | 3/3 | 1/1 | rect:3 | pitched:1 |
| `european-timber` | rect/pitched | 21 | 2/21 | 2/18 | rect:19, round:2 | curved_cone:2, pitched:16 |
| `chinese-earth-timber` | rect/pitched | 24 | 1/24 | 3/16 | rect:23, round:1 | curved_cone:2, flat:1, pitched:13 |
| `chibchan` | round/curved_cone | 4 | 2/4 | 2/4 | rect:2, round:2 | curved_cone:2, pitched:2 |
| `american-adobe-stone` | rect/pitched | 25 | 2/25 | 1/24 | rect:23, round:2 | flat:1, pitched:23 |
| `northwest-plank` | rect/pitched | 31 | 2/31 | 0/31 | rect:29, round:2 | pitched:31 |
| `plains` | round/curved_cone | 27 | 1/27 | 1/27 | rect:1, round:26 | curved_cone:26, pitched:1 |
| `tropical-lowlands` | round/curved_cone | 1 | 1/1 | 1/1 | rect:1 | pitched:1 |
| `steppe-yurt` | round/curved_cone | 6 | 1/6 | 0/5 | rect:1, round:5 | curved_cone:5 |
| `malagasy-east` | rect/pitched | 1 | 0/1 | 1/1 | rect:1 | curved_cone:1 |
| `ethiopian-highland` | round/curved_cone | 26 | 0/26 | 0/26 | round:26 | curved_cone:26 |
| `russian-izba` | rect/pitched | 14 | 0/14 | 0/14 | rect:14 | pitched:14 |
| `east-slavic-khata` | rect/pitched | 1 | 0/1 | 0/0 | rect:1 |  |
| `ottoman-timber` | rect/pitched | 1 | 0/1 | 0/1 | rect:1 | pitched:1 |
| `japanese-timber` | rect/pitched | 2 | 0/2 | 0/2 | rect:2 | pitched:2 |
| `malagasy-west` | rect/pitched | 3 | 0/3 | 0/3 | rect:3 | pitched:3 |
| `malagasy-highland` | rect/pitched | 1 | 0/1 | 0/1 | rect:1 | pitched:1 |
| `southeast-asian-ground` | rect/pitched | 3 | 0/3 | 0/3 | rect:3 | pitched:3 |

## Remaining Regional Disagreements (`n >= 5` and `>= 45%` mismatch)

Many remaining entries reflect genuine mixed traditions or nomadic tent dwellings inside regions whose settled villages build in mud brick or thatch (for example, desert tents in the Maghreb and northern Sahel alongside flat-roofed oases and towns).

| EA region | Kit family | n | Plan bad | Roof bad | Examples |
| --- | --- | ---: | ---: | ---: | --- |
| Western Canada | `north-american` | 15 | 11 | 7 | Tsek'ene (56.0, -123.0): round/curved_cone, same as roof/grass/leaves/thatch; Dane-zaa (58.0, -117.0): round/curved_cone, same as roof/grass/leaves/thatch; Kaska (59.0, -128.0): round/curved_cone, same as roof/earth/turf |
| West Tropical Africa | `near-east-mud-brick` | 20 | 7 | 10 | Koro (18.0, 8.0): round/curved_cone, adobe/dried brick/grass/leaves/thatch; Susu (15.0, -13.0): round/curved_cone, adobe/dried brick/grass/leaves/thatch; Tigon (17.0, 11.0): round/curved_cone, adobe/dried brick/grass/leaves/thatch |
| Russian Far East | `northern-arctic` | 9 | 6 | 7 | Nivkh (53.0, 142.0): rect/flat, wood/bamboo/earth/turf; Koryak (62.0, 164.2): round/flat, wood/bamboo/earth/turf; Itelmen (55.0, 161.8): rect/pitched, wood/bamboo/earth/turf |
| Northern Africa | `near-east-mud-brick` | 21 | 1 | 10 | Azjer (25.0, 10.0): rect/pitched, mats/lattice/hides/skins; Chaambra (32.0, 3.0): round/curved_cone, fabric/felt/fabric/felt; Tuareg Ahaggar (23.0, 6.0): rect/curved_cone, mats/lattice/hides/skins |
| Southwestern U.S.A. | `pueblo` | 8 | 5 | 6 | Havasupai (36.0, -112.0): round/curved_cone, same as roof/grass/leaves/thatch; Antarianunts (37.0, -110.0): round/pitched, same as roof/grass/leaves/thatch; Panguitch (38.0, -112.0): round/curved_cone, same as roof/bark |
| Mexico | `north-american` | 9 | 5 | 5 | Kiliwa (31.0, -115.0): round/pitched, same as roof/grass/leaves/thatch; Kumeyaay (32.0, -116.0): round/curved_cone, same as roof/earth/turf; Chiricahua (31.0, -108.0): round/curved_cone, same as roof/grass/leaves/thatch |
| Northeast Tropical Africa | `egyptian-mud-brick` | 6 | 3 | 6 | Amarar (20.0, 36.0): rect/pitched, fabric/felt/fabric/felt; Beni-Amer (18.0, 38.0): rect/curved_cone, mats/lattice/mats; Blin (16.0, 36.0): round/curved_cone, same as roof/grass/leaves/thatch |
| Northeastern U.S.A. | `eastern-woodlands` | 7 | 5 | 2 | New Englanders (42.0, -73.0): rect/pitched, wood/bamboo/wood/bamboo/shingles; Eastern Ojibwe (46.0, -85.0): rect/pitched, same as roof/mats; Myaamia (40.0, -86.0): rect/-, mats/lattice/mats |
| Southeastern U.S.A. | `north-american` | 8 | 3 | 4 | Caddo (33.0, -93.0): round/curved_cone, same as roof/grass/leaves/thatch; Choctaw (33.0, -88.0): round/curved_cone, plaster/wattle-and-daub/bark; Natchez (32.0, -91.0): rect/curved_cone, plaster/wattle-and-daub/grass/leaves/thatch |
| Australia | `camps` | 5 | 3 | 2 | Northern Aranda (-24.0, 134.0): rect/pitched, same as roof/grass/leaves/thatch; Walbiri (-22.0, 132.0): round/pitched, same as roof/grass/leaves/thatch; Gidjingali (-12.3, 134.3): rect/curved_cone, same as roof/bark |
| Eastern Canada | `eastern-woodlands` | 5 | 3 | 1 | French Canadians (47.0, -72.0): rect/pitched, wood/bamboo/wood/bamboo/shingles; Ottawa (46.0, -82.0): rect/curved_cone, same as roof/bark; Huron (44.0, -78.0): rect/curved_cone, stone/stucco/brick/bark |

## Fixes Applied in #1516

Core game tables remain Time Fly's own hand-written architectural rules (backed by Oliver 1997, Nabokov & Easton 1989, Denyer 1978, Ames & Maschner 1999, Vansina 1990), corrected where the audit flagged clear mismatches:

1. **South Sudan & rural southern/central Sahel (`coverage.rs`):** Rural villages (not towns) between 2°N–14.5°N in Sudan/Darfur/Nuba Mountains (`egyptian-mud-brick`) and southern/central Sahel & Senegambia (`near-east-mud-brick`, outside Mali's Niger-bend flat-roofed *banco* zone) now use `african-homestead` round conical thatch houses, keeping Sennar, Timbuktu, Djenné, Gao, Kano, and Bornu as mud-brick towns.
2. **African forest zone (`families.rs` `africa::Zone::at`):** Trimmed savanna rims (Albertine Rift/Rwanda/Burundi, southern Katanga, northern Guinea/Sierra Leone/Liberia, Benue valley) back to `Zone::Round` and included the Cameroon Grassfields/Bioko in `Zone::Forest`.
3. **Arctic & Subarctic Siberia (`families.rs` `steppe`):** Capped Siberian Russian log-village zone at 64°N and routed pre-1650 Siberia plus Arctic tundra (`>= 65°N`, east of 48°E) from `european-timber` to `northern-arctic` (conical tents and pit houses).
4. **Western & Boreal North America + Orinoco/Venezuela (`contact.json`, `kits.json`):** Switched `north-american` cold/warm houses from flat boxes to `pit_house`/`thatched_house`; narrowed `new-granada` (`chibchan`) west of -72.5°W so Venezuela/Orinoco build `lowland-longhouse` pitched thatch; expanded `northwest-plank` along the Oregon/Washington, BC, and SE Alaska coasts; moved California, Great Basin, Plateau, and Northern Rockies to `camps`; moved Subarctic Alaska (`far-north`) and `boreal-canada` to `northern-arctic`.

## Binford Mobile Forager Table (`data/culture/forager_camps.json`)

| BiomeClass | n (mobile/all) | Density (people/km²) | Camp people | Shelters | Note |
| --- | ---: | ---: | ---: | :---: | --- |
| *default* | 236 | 0.0491 | 24.5 | 3–7 | Global mobile hunter-gatherer median. |
| `TropicalRainforest` | 20/24 | 0.2549 | 22.8 | 4–7 |  |
| `MonsoonSavanna` | 29/34 | 0.2000 | 24.0 | 3–8 |  |
| `HotDesert` | 24/27 | 0.0155 | 16.8 | 2–6 |  |
| `ColdDesert` | 33/9 | 0.0212 | 16.8 | 3–6 | Pooled Koppen arid desert (BWh + BWk) mobile bands; unpooled BWk (n=9) skews toward Great Basin marsh oases. |
| `Steppe` | 44/50 | 0.0439 | 23.3 | 3–9 |  |
| `Mediterranean` | 8/48 | 0.2114 | 25.3 | 2–7 |  |
| `TemperateBroadleaf` | 46/57 | 0.0466 | 27.7 | 3–7 |  |
| `TemperateRainforest` | 7/13 | 0.1335 | 17.9 | 1–5 |  |
| `Boreal` | 34/54 | 0.0098 | 28.1 | 3–7 |  |
| `Tundra` | 15/23 | 0.0093 | 24.0 | 2–5 |  |
| `IceCap` | 15/0 | 0.0093 | 24.0 | 2–5 | Inherits Tundra mobile bands (n_mobile=0 in Binford for IceCap). |
| `Alpine` | 15/0 | 0.0093 | 24.0 | 2–5 | Inherits Tundra mobile bands (n_mobile=0 in Binford for Alpine). |
