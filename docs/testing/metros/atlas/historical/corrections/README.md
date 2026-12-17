# Historical metro corrections and flight replay

The game now places early settlements where their evidence puts them, including cases where a modern-centre flight misses the older town. At the 1526 stop, 66 of the 109 surveyed centres have at least one eligible settlement in range, up from 58. The 1929 count falls by one because the old Abuja emirate seat belongs at Suleja, outside the federal capital's 25 km search radius. [Implementation plan and merged PRs](../../../../../superpowers/plans/2026-12-11-historical-metro-fixes.md) · [Original survey](../README.md) · [Evidence and limits by place](evidence.md)

| Playable stop | Approaches with a settlement before | After |
| --- | ---: | ---: |
| 9970 BCE | 1 | 0 |
| 26 CE | 34 | 34 |
| 1026 | 34 | 38 |
| 1526 | 58 | 66 |
| 1776 | 86 | 91 |
| 1929 | 108 | 107 |

This counts a region once when it has an eligible population district, occupied documented site or active mapped footprint. A neighbouring settlement can qualify a region. For example, correcting Osaka's own town changes what the player finds even though Sakai already qualified that approach. Removing Londinium in 26 CE likewise leaves other evidence in the search radius. The flight comparisons use target coordinates to distinguish these cases. [All 5,777 corrected records](catalogue.jsonl.gz) · [Every changed catalogue row](catalogue-changes.csv)

## What changed on the ground

- **Dates and identities.** At the 9970 BCE stop both İzmir mounds are now inactive. Ulucak is occupied by the 6720 BCE stop, and both Ulucak and Yeşilova are occupied by 6050 BCE. Londinium is absent in 26 CE and present at Bank in 250. In 1929 the old Abuja settlement appears at Suleja. At the Futian civic site the unsupported 1410 point is gone, while Nantou and the later Shenzhen Market retain their independent dates.
- **Local history in the HUD.** Victoria Harbour shows British Hong Kong in 1929. Central Johannesburg names the Witwatersrand goldfields. Golkonda identifies the Qutb Shahi sultanate. On the new 1526 port and river flights, Sunda Kelapa identifies the kingdom of Sunda and Dhaka identifies the Bengal Sultanate. The precolonial Sydney Cove arrival names Gadigal Country at Warrane.
- **Settlements and ports.** Tondo and Maynila occupy different banks of the Pasig. The Ciliwung landing and the separate port era now precede Jayakarta and Batavia. Mylapore stands apart from Fort St George. Lahore's small Ghaznavid nucleus gives way to population districts at the old city. The additional approaches include Narinda, Krapyak, Labuhan Deli, the Miami River mouth, yile’qwud, Curral del Rei and the old Casablanca medina. Some supported intervals, including the Sutanuti landing and the fourteenth-century Temasek precinct, lie between the slider stops and have separate dated flights.
- **Urban size and shape.** Munich, Osaka and Surabaya now draw 1526 districts using their existing estimates of 14,954, 8,376 and 4,618 residents. The Osaka district follows the Ishiyama settlement and the Surabaya district follows Ampel, with Sakai and Gresik intact. In the 1929 comparisons Jaipur extends toward the bazaar axis and Surat follows the irregular riverside core. The two outlines guide population growth and allow suburbs outside them. Their blocks and houses are schematic.

## Catalogue method

The audit used the original 102 metros plus Moscow and St. Petersburg, splitting component centres and including London at Bank. It compared the same 109 surveyed centres at each of the 53 playable stops. Occupation names, dates, coordinates, district eligibility, mapped outlines, monuments, ports, walls and modern built-cell probes came from the game catalogues. In the row comparison, list order was ignored and site coordinates were rounded to eight decimal places to remove submillimetre trigonometric variation. The full archive retains the game coordinates. [Baseline catalogue](../catalogue.jsonl.gz) · [Game audit tool](../../../../../../crates/timefly_core/examples/metro_audit.rs)

The comparison found 53 changed rows across 23 surveyed centres. Of those rows, 41 changed their site list, 13 their population records and three their port list. A row can change more than one field. Modern GHSL probe results matched throughout. Captions and the shape of a generated district are visible changes outside those catalogue counts. [Catalogue differences](catalogue-changes.csv)

## Flight comparisons

The 54 shaded flights include 35 repeats from the original audit and 19 visits to predecessor sites or geographic controls. For each image the native session log confirms the requested camera and year, with hydrology loaded. The 1929 Johannesburg and old Lahore flights hit the distant-building cap. Use those views to judge the approach and local fabric with that limit in mind. The manifest records the build, camera, settlement count and cap warning for every capture. [Flight manifest](flights.csv)

| Matched flights | Places shown |
| --- | --- |
| [1929](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/metros/atlas/historical/corrections/comparison-1.jpg) | Abuja, Hong Kong, Jaipur and Johannesburg |
| [1929 and 1776](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/metros/atlas/historical/corrections/comparison-2.jpg) | Surat Castle, the future Abuja capital site, Dayeuhkolot and the present centre of Belo Horizonte |
| [1776](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/metros/atlas/historical/corrections/comparison-3.jpg) | Casablanca, Jaipur, Medan and Mahim |
| [1776 and 1526](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/metros/atlas/historical/corrections/comparison-4.jpg) | Duwamish River, Shenzhen Market, Warrane and Begur |
| [1526](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/metros/atlas/historical/corrections/comparison-5.jpg) | Mylapore, Old Dhaka, Golkonda and Sunda Kelapa |
| [1526](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/metros/atlas/historical/corrections/comparison-6.jpg) | Osaka, Kumortuli, Tondo and the Miami River |
| [1526](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/metros/atlas/historical/corrections/comparison-7.jpg) | Moscow, Munich, Nantou and the Neva estuary before St. Petersburg |
| [1526 to 250 CE](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/metros/atlas/historical/corrections/comparison-8.jpg) | Surabaya, Lahore, Pune and Roman London |
| [26 CE and early İzmir controls](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/metros/atlas/historical/corrections/comparison-9.jpg) | Bank before Londinium, and Yeşilova at 6050 and 9970 BCE |

| Additional approaches | Places shown |
| --- | --- |
| [Old towns, river ports and landings](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/metros/atlas/historical/corrections/sites-1.jpg) | Walled Lahore, Suleja, Curral del Rei, yile’qwud, Labuhan Deli, the Casablanca medina, Sutanuti and Ampel |
| [Predecessors and dating controls](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/metros/atlas/historical/corrections/sites-2.jpg) | Futian, Ishiyama, Maynila, Narinda, Temasek, Ulucak at 9970 and 6720 BCE, and Mylapore |
| [Close approaches](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/metros/atlas/historical/corrections/sites-3.jpg) | Sunda Kelapa and Tondo in 1526, and Ghaznavid Lahore in 1026 |

The harbour and river flights show why approach matters. The 1526 Tondo and Sunda Kelapa clusters are small at the original survey height. At 125 m above ground the same clusters resolve into rows of houses. The screenshots verify the position, scale and local captions. Their house plans and the ancient shorelines remain approximate. [Port and landing views](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/metros/atlas/historical/corrections/sites-3.jpg) · [Evidence and limits](evidence.md)

## Check against the merged game

The final catalogue run at revision 6d824d0f reproduced all 5,777 corrected records under the comparison rules above. Eight additional flights used the same Git tree with the worldwide dated-building import and its asset packs present. They cover Hong Kong, Jaipur, old Lahore, Jakarta, Dhaka, Munich and both İzmir mounds. All eight loaded hydrology at the requested camera and date. The 35 earlier before-and-after pairs isolate the metro fixes. The catalogue counts settlement evidence separately from the individual structures introduced by the building import. [Eight integrated flights](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/metros/atlas/historical/corrections/merged-flights.jpg) · [Merged revision](https://github.com/adsouza/time-fly/commit/6d824d0f637ae4d81348cba57fa4ab355801e41d) · [Building import](https://github.com/adsouza/time-fly/pull/491)

## Reproduce the checks

The original survey includes the shared London fixture and commands for running the catalogue on all approaches. For a flight, use the camera parameters and years before 2026 in the corrected manifest. For example, the following command repeats the original Victoria Harbour approach with the [offline assets and survey packs](../../../../../../README.md#run-from-source) installed. [Catalogue command and mapped-footprint method](../README.md#data-and-attribution) · [Exact cameras and build revisions](flights.csv)

```sh
mkdir -p /tmp/historical-metro-shots
cargo run --locked -p timefly --example region_tour -- \
  /tmp/historical-metro-shots 720x450 22.304389,114.17,97 hong-kong-1-1929 \
  shaded 800 --heading=180 --pitch=-27 --require-water
```
