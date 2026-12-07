# Airports in regional flight

Use the [coverage report](../../data/aviation/coverage.json) and [source notes](../../data/aviation/README.md)
when interpreting the flights. Coverage is partial and quiet fields may have a parked
aircraft for a long time between movements.

Run a single view with a fresh output and log directory. Coordinates are in degrees,
age is years before 2026 and the final argument is height above ground in metres.

```sh
TIMEFLY_LOG_DIR=/tmp/timefly-heathrow-1991 cargo run -p timefly --example region_tour -- /tmp/airports 1280x720 51.455,-0.46,35 heathrow1991 high 950
```

| Scene | Position and age | Height | Inspect |
| --- | --- | ---: | --- |
| Croydon | 51.3526,-0.125,97 | 100 | Grass field, early aircraft, small hangars |
| Chicago Municipal | 41.786,-87.752,97 | 350 | Mail biplanes and occasional Ford Trimotors |
| Ford Airport | 42.301,-83.222,97 | 250 | High-wing Ford with three propellers |
| Newark | 40.702,-74.167,97 | 350 | Metropolitan field, no LaGuardia or JFK |
| Pearson | 45.620,-122.657,97 | 250 | Ryan mail monoplanes and biplanes |
| Heathrow | 51.455,-0.46,35 | 950 | Two parallel strips, central gates, Terminal 4 and period jets |
| Heathrow | 51.455,-0.46,0 | 950 | Additional western terminal and satellites and parked jets |
| Kai Tak | 22.300,114.206,35 | 880 | Runway projecting into the harbour, no Chek Lap Kok flights |
| Chek Lap Kok | 22.285,113.915,0 | 1200 | New airport and no Kai Tak service |
| Pre-aviation | 51.455,-0.46,250 | 950 | No airport entities or graded strips |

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
