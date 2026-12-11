# Documented settlement sites

The tables here place real settlements where the record puts them (M5 plan D7, ruling O15).
`timefly-bake sites --csv indus.csv --out indus.json` checks a table and compiles it; the core
compiles `indus.json` and `americas.json` in (`settlement::shipped_sites`). The columns are described in
`tools/bake/timefly_bake/sites.py`.

## `indus.csv`: the Harappan sites

One row per site with published coordinates and a published area. Phases are years BCE; where
a source gives a founding or abandonment date the row uses it, and where it doesn't, the phase
takes Possehl's (2002) period bounds, written `EH` (Early Harappan, 3200–2600), `MH` (Mature,
2600–1900) or `LH` (Late, 1900–1300), as D7 says. Areas are the sources' excavated or
surveyed extents (a site's mound, not its modern town). Pirak is listed under its own culture,
as its occupation (1800–800 BCE) follows the Harappan.

Not yet in the table, for want of a published area or coordinates in the sources read:
Kalibangan, Banawali, Bhirrana, Kunal, Mitathal, Rojdi, Nausharo, Kot Bala, Daimabad (two
areas given), Chanhudaro, Allahdino, Babar Kot and Lakhan-jo-daro (their articles give areas but no coordinates), and
the Kachchh dataset of Mhaske and Conesa (2026, CC BY 4.0, Zenodo 10.5281/zenodo.18796737) and
Green and Petrie (2018), which the build machine couldn't reach.

## Sources and licences

Coordinates, areas and dates are facts. The Wikipedia articles' text is CC BY-SA 4.0; no prose
from them is copied here, only the facts listed (read on 2026-12-03 from each article's
coordinates and infobox, or its text where the infobox has no area or dates).

| Key | Source |
|---|---|
| `wp-mohenjo-daro` | [Mohenjo-daro](https://en.wikipedia.org/wiki/Mohenjo-Daro) |
| `wp-harappa` | [Harappa](https://en.wikipedia.org/wiki/Harappa) |
| `wp-rakhigarhi` | [Rakhigarhi](https://en.wikipedia.org/wiki/Rakhigarhi) |
| `wp-ganweriwala` | [Ganweriwala](https://en.wikipedia.org/wiki/Ganeriwala) |
| `wp-dholavira` | [Dholavira](https://en.wikipedia.org/wiki/Dholavira) |
| `wp-amri` | [Amri](https://en.wikipedia.org/wiki/Amri,_Sindh) |
| `wp-lothal` | [Lothal](https://en.wikipedia.org/wiki/Lothal) |
| `wp-farmana` | [Farmana](https://en.wikipedia.org/wiki/Farmana) |
| `wp-rehman-dheri` | [Rehman Dheri](https://en.wikipedia.org/wiki/Rehman_Dheri) |
| `wp-kot-diji` | [Kot Diji](https://en.wikipedia.org/wiki/Kot_Diji) |
| `wp-gola-dhoro` | [Gola Dhoro](https://en.wikipedia.org/wiki/Gola_Dhoro) |
| `wp-shikarpur-gujarat` | [Shikarpur (Gujarat)](https://en.wikipedia.org/wiki/Shikarpur,_Gujarat) |
| `wp-surkotada` | [Surkotada](https://en.wikipedia.org/wiki/Surkotada) |
| `wp-kuntasi` | [Kuntasi](https://en.wikipedia.org/wiki/Kuntasi) |
| `wp-vejalka` | [Vejalka](https://en.wikipedia.org/wiki/Vejalka) |
| `wp-baror` | [Baror](https://en.wikipedia.org/wiki/Baror) |
| `wp-sutkagan-dor` | [Sutkagan Dor](https://en.wikipedia.org/wiki/Sutkagan_Dor) |
| `wp-shortugai` | [Shortugai](https://en.wikipedia.org/wiki/Shortugai) |
| `wp-pirak` | [Pirak](https://en.wikipedia.org/wiki/Pirak) |
| `possehl2002` | Possehl, G. L. (2002). *The Indus Civilization: A Contemporary Perspective*. AltaMira. The default phase bounds (D7). |

## `americas.json`: Cahokia, the Lenape and Haudenosaunee villages, Cusco

Written by hand in the compiled form (the bake's `start-end` phases are years BCE and can't
spell CE dates, which the JSON writes as negative years BCE: `-1049` is 1050 CE). Cahokia is represented from 1000 CE, before the rapid expansion around 1050 ([Illinois State Archaeological Survey](https://www.isas.illinois.edu/cms/One.aspx?pageId=260711)). Its footprint represents the
central precinct round its Grand Plaza (the town's houses spread far wider at its height,
1050–1200 CE; left by about 1350), and the Lenape (Munsee) villages and landings of Manhattan and
western Long Island the Dutch records and the place-name studies name, from about 1300 CE (the
Late Woodland villages) to their sale and abandonment in the 1630s and 1640s. Their areas are
calls: a hamlet of a few longhouses (Kraft 2001). The Haudenosaunee villages stand at the 1526 and 1776 stops: Temperance House (Onondaga, the first half of the 16th century, on the Pompey–Cazenovia town line) and Garoga (Mohawk, about 1520–1545, 1.8 ha, nine or more longhouses, about 700 people), and the towns the Revolution burned: Onondaga on Onondaga Creek (from 1720, some 50 houses, razed by Van Schaick in April 1779), Kanonwalohale (Oneida, from about 1700, destroyed by Brant's party in July 1780) and Kanadaseaga (Seneca, from about 1754, some 60 houses, burned by Sullivan in September 1779). Archaeological sites' exact points are kept back by their stewards, so Temperance House and Garoga stand at their towns' points, within a few kilometres; their 16th-century areas other than Garoga's are calls. Cusco is the Inca capital's planned core round its paired plazas, from Pachacuti's rebuilding (about 1438) to the Spanish taking of the city (1533); the city's wider districts and the valley's villages are left to the generated sites (owner's request, 2026-12-09).

| Key | Source |
|---|---|
| `pauketat2004` | Pauketat, T. R. (2004). *Ancient Cahokia and the Mississippians*. Cambridge University Press. |
| `wp-cahokia` | [Cahokia](https://en.wikipedia.org/wiki/Cahokia) |
| `grumet1981` | Grumet, R. S. (1981). *Native American Place Names in New York City*. Museum of the City of New York. |
| `bolton1922` | Bolton, R. P. (1922). *Indian Paths in the Great Metropolis*. Museum of the American Indian, Heye Foundation. |
| `sanderson2009` | Sanderson, E. W. (2009). *Mannahatta: A Natural History of New York City*. Abrams. |
| `worldhistory-cuzco` | [Cuzco](https://www.worldhistory.org/Cuzco/) (World History Encyclopedia: the Inca city's core of some 40 ha, about 40,000 people in the city proper at the conquest) |
| `tuck1971` | Tuck, J. A. (1971). *Onondaga Iroquois Prehistory: A Study in Settlement Archaeology*. Syracuse University Press. |
| `tdar-temperance-house` | [Temperance House Fort](https://core.tdar.org/collection/14606/temperance-house-fort) (tDAR: first half of the 16th century, on the Onondaga–Madison county line) |
| `wp-garoga` | [Garoga Site](https://en.wikipedia.org/wiki/Garoga_Site) |
| `funk-kuhn2003` | Funk, R. E. and Kuhn, R. D. (2003). *Three Sixteenth-Century Mohawk Iroquois Village Sites*. New York State Museum Bulletin 503. |
| `wp-onondaga-village` | [Onondaga (village)](https://en.wikipedia.org/wiki/Onondaga_(village)) |
| `nps-van-schaick` | [The Van Schaick Expedition, April 1779](https://www.nps.gov/articles/000/the-van-schaick-expedition-april-1779.htm) (National Park Service) |
| `wp-oneida-castle` | [Oneida Castle, New York](https://en.wikipedia.org/wiki/Oneida_Castle,_New_York) |
| `wp-kanadaseaga` | [Kanadaseaga](https://en.wikipedia.org/wiki/Kanadaseaga) |
| `dAltroy2015` | D'Altroy, T. N. (2015). *The Incas* (2nd ed.). Wiley-Blackwell. |
