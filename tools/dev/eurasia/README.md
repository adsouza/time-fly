# Present-day Eurasia at 20 m³/s

Run `bash tools/dev/eurasia/run.sh` from the project root using the
[regional prerequisites](../south-america/README.md) and
[estuary dependencies](../south-america/estuaries/README.md).
Use the official HydroRIVERS v1 eu, as, si, au and af shapefile ZIPs under
~/Data. The Siberia download was expanded by Safari and re-zipped locally.
The benchmark uses Natural Earth 1:10m Europe and Asia map units, including
islands. It keeps every downstream reach above threshold after intersection.
Australasia provides Asian island coverage. Africa was checked for boundary
overlap. Source regions are drainage partitions, separate from political borders.

The December 5 run used the local temperature-dependent meltwater changes in
both builds on Apple M4. The experiment replaced 789 courses with 7,682
courses (297,452 vertices) from 250,060 reaches including 1,176 restored
downstream links. It regenerated slope exclusions and floors. Native exports
were identical within each build across 13 runs and the separate landmark
trace. Timing excludes pair 0 and asset loading. These paired fresh-process
runs overlapped other work on this machine. [Measurements](measurements.csv)
include whole-process memory and instructions. Brotli quality 6 sizes sum
the three global tables and exclude every display overlay.

| Metric | Current | Prototype |
|---|---:|---:|
| Regional length, km | 620,487 | 664,918 |
| Simulated length within 2 km | 36.03% | 45.27% |
| Within 5 km | 67.25% | 80.71% |
| Within 10 km | 81.63% | 89.52% |
| Reference length covered within 5 km | 59.41% | 75.12% |
| Covered within 10 km | 76.57% | 87.40% |
| Ocean / lake / dry sink endpoints | 1442 / 262 / 18 | 1388 / 248 / 13 |
| Global pass median | 2.096 s | 2.221 s |
| Course stage median | 65.35 ms | 163.99 ms |
| Median peak RSS | 280.53 MiB | 288.90 MiB |
| Median peak footprint | 276.54 MiB | 280.52 MiB |
| Raw bytes | 2,142,799 | 6,744,907 |
| Compressed bytes | 736,791 | 1,993,337 |

Placement measures agreement with the 821,064 km routing input. For the
883 ocean terminals with 50 km of qualifying upstream network, find a
simulated channel within 10 km at that upstream point, follow its links and
require an ocean endpoint within 20 km. The nearby-channel count was 614
vs 757. The prototype gained 233 passes and lost 21.

| Source | Current | Prototype | Gained | Lost |
|---|---:|---:|---:|---:|
| Europe and Middle East | 105/266 | 164/266 | 65 | 6 |
| Asia | 142/293 | 200/293 | 68 | 10 |
| Siberia | 49/113 | 74/113 | 28 | 3 |
| Asian islands from Australasia | 97/211 | 167/211 | 72 | 2 |

[Landmark results](landmarks.csv) use the core lake-aware trace on the
13 Eurasian routes in hydro_check.rs with a 30 km start search, 15 km
waypoint and 150 km outlet limits. Volga must end in a lake. The others
must reach the ocean. Score fell from 11 to 9. Lena mouth error rose
from 72.38 to 244.81 km. Mekong missed the Phnom Penh check at 15.70 km.
Yangtze and Yenisei missed their outlets in both variants. In particular
the Yenisei Gulf is a large estuary. The display overlay cannot correct
these scores or the routing. Retain curated exceptions before rollout.

The separate estuary screen includes all 1,806 regional ocean terminals.
It uses generalized named OpenStreetMap lines and WorldCover permanent
water. The initial boundary scan was reconciled against the full list of
terminal IDs, removing 11 outside the region and adding 44 downstream
island terminals in a second batch. The runner now selects exact IDs up
front. Tile clipping and later source updates can change proposed lines.
The Amazon reference and African and South American review decisions
are excluded. High scores are candidates for review, not validated mouths.

Of 212 proposed lines, 67 passed the geometric screen, 81 need review
and 64 failed. The other 1,594 outlets lack a qualifying named continuation.
The 67 proposed extensions total 1,902.77 km and cost 11,724 bytes together
at Brotli quality 6. Including review cases would cost 27,898 bytes.
The Yangtze proposal follows 100.64 km of additional waterway. The Yenisei
proposal ends on a tile edge. Neither the Lena nor the Mekong main outlet
has a qualifying continuation. The full atlas shows every proposed line.
