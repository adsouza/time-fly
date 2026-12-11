# Moscow and St. Petersburg in flight

The Russian extension compares both cities at all 53 playable stops. The [baseline](moscow-petersburg-5198da1e.jsonl.gz) records the data shipped at `5198da1e`. It adds two cities to the original 101. The four original modern controls for each city are its core, feature, approach camera and open space. Each has a point in the [route fixture](approaches.json).

| Game stop | Moscow | St. Petersburg |
|---|---|---|
| 1026 | No recorded-city footprint at the Kremlin. The first written mention is in 1147. Earlier occupation in the larger region is archaeologically documented. | No imperial city. The Neva valley was inhabited before the foundation. The specific Okhta trading village enters the written record in 1500. |
| 1526 | An interpolated 86,777 inhabitants and 40 Kremlin components. The walled ensemble and Ivan the Great’s earlier tower are active. St. Basil’s has yet to be built. | The corrected catalogue includes Nevskoye Ustye at the Okhta mouth, upstream of the later city. One hectare approximates part of the occupation of 18 recorded households. |
| 1776 | An interpolated 180,400 inhabitants, the heightened bell tower and St. Basil’s. | An interpolated 130,635 inhabitants and a port on the Neva. The old city anchor was about six kilometres southwest. The corrected city grows near the later Admiralty quarter from 1703. |
| 1929 | An interpolated 2.09 million inhabitants. | An interpolated 1.58 million. The corrected label reads Leningrad. |
| 1991 and Present | Both GHSL epochs cover the Kremlin, the core and the approach. Red Square also lies in a built cell. The Kremlin and St. Basil’s supply a recognizable group at both stops. | Both epochs cover the core and fortress target. The approach over the Neva is unbuilt in both. Palace Square shares a built cell. The city has a port and the baseline landmark catalogue has no entry for the Peter and Paul Fortress. |

Population figures here describe the game’s historical series. Modern fabric uses the 1990 and 2020 GHSL built-surface grids. A cell shared with a square measures its surroundings at raster resolution. The historical population anchor can therefore move independently of the modern footprint.

## What the approaches show

The [modern flight and reference-map pair](atlas/russia/moscow-and-st.-petersburg.jpg) shows the Kremlin ensemble within repetitive low blocks. From across the Neva, the integration build draws a narrow river and a grid where the fortress should break the horizon. The Moscow window contains 100 mapped buildings, including 47 with reported heights. The St. Petersburg window contains 52, with one reported height. Its tallest proxy is 15 m. The individual tower of Peter and Paul Cathedral needs a separately dated profile. [Building-height sources](atlas/russia/height-sources.csv) · [Map scale and attribution](atlas/README.md#reading-the-reference-map)

The Neva correction uses Overture Maps’ November 2026 water polygons for the broad distributaries. The banks approximate earlier shores. The shore grid smooths narrow channels. At the cathedral the 61 m nave, western bell tower and eastern dome have separate shapes. The 1756 fire interrupts the earlier wooden spire, which reappears in 1773. The 122.5 m metal spire begins in 1858. Roof and tower sections are schematic. The cathedral is one component of the fortress ensemble. [State Museum cathedral description](https://spbmuseum.ru/exhibits_and_exhibitions/permanent_displays/1316/?lang_ui=en) · [Spire chronology](https://pravenc.ru/text/2580504.html) · [State Museum on the metal spire](https://spbmuseum.ru/themuseum/news/53731/?lang_ui=en)

## Historical evidence and limits

Moscow’s 1147 mention and the later timber, white-stone and brick fortifications concern different stages. Population counts begin in 1337. The catalogue resolves the later Kremlin in much greater detail than the early settlement. [Kremlin Museums](https://unesco.kreml.ru/en/archaeology) · [UNESCO](https://whc.unesco.org/en/list/545/)

Near St. Petersburg the 1500 record constrains the scale of Nevskoye Ustye. Its precise house positions are unknown. In 1632 the town of Nyen occupied the opposite bank from the Swedish fortress of Nyenschantz. The three-hectare schematic core represents only part of that town. Its late seventeenth-century population is estimated at 2,000–2,500. The 1300–1301 fort of Landskrona and the much older material on the cape are separate occupations. [Archaeological survey](https://www.spbae.ru/en/arkheo-len-obl/11-prineve-v-dopetrovskoe-vremya) · [Okhta excavations](https://bashne.net/wp-content/uploads/2011/07/NAUKA-3-2011_-eng.pdf) · [Saint Petersburg Encyclopaedia](https://encspb.ru/object/2804035483?lc=en)

The foundation of the Peter and Paul Fortress on Hare Island in 1703 marks the new city downstream. The pre-1950 model uses one representative city centre. The original settlement on the Petrograd side and the later development around the Admiralty were distinct. The first city population observation is 74,200 in 1750. Earlier population growth is modeled. [State Museum of the History of St. Petersburg](https://spbmuseum.ru/themuseum/museum_complex/peterpaul_fortress/ppk.php?lang_ui=en) · [UNESCO](https://whc.unesco.org/en/list/540/)

The same population series carries the names Saint Petersburg, Petrograd, Leningrad and Saint Petersburg. The 1991 stop uses the numerical instant 1991.0, before the September restoration of the name Saint Petersburg. The later months of that year use the restored name. [Petrostat](https://78.rosstat.gov.ru/storage/mediabank/Spb_eng.pdf) · [University of Oldenburg](https://ome-lexikon.uni-oldenburg.de/en/places/st-petersburg-st-petersburg)

The [Moscow flight sequence](moscow-flights.jpg) holds the southeast approach fixed in 1526, 1776, 1991 and Present. The [St. Petersburg comparisons](neva-flights.jpg) show the river and the Okhta settlement in 1526, the imperial city in 1776, Leningrad in 1929 and a modern low pass at the cathedral. The Okhta houses are the small ochre group on the far bank just right of centre. The camera position and game year matched in each pair with real terrain and completed hydrology.

## The fortress on Hare Island

The 1776 and Present approaches reveal the six bastions of the masonry fortress, the cathedral within them and the channel north of Hare Island. The museum dates the masonry reconstruction from 1706 into the 1740s. The model uses the later stone outline from 1740. Its walls rise 10.5 m and span 20 m. The Commandant’s and Engineers’ houses appear in the 1740s at their mapped footprints, with schematic rooflines. The intermediate timber and earth works, gates and outlying ravelins remain unresolved. [State Museum history](https://spbmuseum.ru/themuseum/museum_complex/peterpaul_fortress/ppk.php?lang_ui=en) · [Peter the Great route](https://eng.petersway.org/monuments/russia/saint-petersburg/peter_and_paul_fortress/) · [Mapped fortress footprint](https://www.openstreetmap.org/relation/227969/history/44)

The mapped 50 m Kronverksky Strait is narrower than the shore grid can resolve. The waterway renderer follows its centreline from the 1703 foundation. This represents its documented island setting from that date. The present-day trace approximates the earlier course. The cleared ground inside the bastions keeps generic housing away from the cathedral and its neighbouring courtyards. [Strait centreline](https://www.openstreetmap.org/way/218557162) · [OpenStreetMap attribution](https://www.openstreetmap.org/copyright)

![Matched Hare Island approaches with the fortress and northern channel](hare-island.jpg)
