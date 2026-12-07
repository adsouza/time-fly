# Airports in regional flight

Use the [coverage report](../../data/aviation/coverage.json) and [source notes](../../data/aviation/README.md)
when interpreting the flights. Coverage is partial and quiet fields may have a parked
aircraft for a long time between movements.

Run a single view with a fresh output and log directory. Coordinates are in degrees,
age is years before 2026 and the final argument is height above ground in metres.

```sh
TIMEFLY_LOG_DIR=/tmp/timefly-heathrow-1980 cargo run -p timefly --example region_tour -- /tmp/airports 1280x720 51.455,-0.46,46 heathrow1980 high 950
```

| Scene | Position and age | Height | Inspect |
| --- | --- | ---: | --- |
| Croydon | 51.3526,-0.125,100 | 100 | Grass field, early aircraft, small hangars |
| Maywood | 41.864,-87.837,100 | 350 | Mail biplanes and occasional Stout monoplanes |
| Ford Airport | 42.301,-83.222,100 | 250 | Single-engine Stout with one high wing |
| Pearson | 45.620,-122.657,100 | 250 | Ryan mail monoplanes and biplanes |
| Heathrow | 51.455,-0.46,46 | 950 | Two parallel strips, central gates, early jet fleet |
| Heathrow | 51.455,-0.46,0 | 950 | Additional western and southern terminals and parked jets |
| Kai Tak | 22.300,114.206,46 | 880 | Runway projecting into the harbour, no Chek Lap Kok flights |
| Chek Lap Kok | 22.285,113.915,0 | 1200 | New airport and no Kai Tak service |
| Pre-aviation | 51.455,-0.46,266 | 950 | No airport entities or graded strips |

Inspect a moving aircraft through the whole cycle at normal speed. Look away and
back during final approach. At a quiet site, change era while it is parked. Check
that no old planes, obstacles or grading remain. Check intersecting runways and
approaches near high terrain separately. The current scheduler coordinates a
single strip and cannot guarantee separation across intersecting runways.

Focused checks:

```sh
cargo test -p timefly_core --lib aviation::
cargo test -p timefly --lib -- airports:: railways::tests::railway_clearance plants::obstacles::tests::the_list_keeps credits_cite_every_dataset
```
