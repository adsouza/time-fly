# Africa HydroRIVERS prototype

Run `bash tools/dev/africa/run.sh` from the checkout root. Use the [South America
prerequisites](../south-america/README.md) with the [Africa archive](https://data.hydrosheds.org/file/HydroRIVERS/HydroRIVERS_v10_af_shp.zip)
in ~/Data (SHA-256 63cc615134d8812b73f27ee9dfd9d790c520af96bc609dfc97bcd47811fec125).
The shared scripts build a scratch copy. Do not ship the experimental table, whose
original header does not describe the replacement courses.

On Apple M4 at fd92385 with the local temperature-dependent meltwater changes,
the prototype replaces 265 courses with 2,098 rank-8 courses (98,659 vertices).
Of 1,527,551 reaches, 86,264 meet 20 m³/s. African land including Madagascar
intersects 86,041. Following downstream links restores 218 more, giving 86,259.
Each region runs separately. See the [shared method](../south-america/README.md#method).

## Results

| Metric | Current | Prototype |
|---|---:|---:|
| Simulated length (295,592 km reference) | 173,498 km | 188,782 km |
| Simulation within 2 km | 40.65% | 46.77% |
| Simulation within 5 km | 75.99% | 85.60% |
| Simulation within 10 km | 90.38% | 95.88% |
| Reference covered within 5 km | 52.51% | 63.21% |
| Reference covered within 10 km | 67.76% | 81.63% |
| West Africa within 5 km | 73.08% | 80.99% |
| West Africa coverage within 5 km | 45.37% | 53.57% |
| Coastal outlets | 108/221 | 154/221 |
| Global pass | 1.896 s | 1.915 s |
| Course stage | 59.45 ms | 86.42 ms |
| Peak RSS | 280.39 MiB | 281.20 MiB |
| Peak physical footprint | 276.41 MiB | 275.91 MiB |
| Raw global tables | 2,142,799 B | 3,510,923 B |
| Brotli quality 6 | 736,791 B | 1,109,378 B |

[Measurements](measurements.csv) show a paired median time increase of 1.00%.
The pass ranges overlap. West Africa spans 18°W–10°E and 4–12°N.
146 vs 178 probes found a channel. The prototype gained 51 matches and lost 5.
Using raw HydroRIVERS endpoints gives the same totals. Restricting the rerun to
the original 184 probes reproduces 92 vs 127 passes. The extra 37 contribute
16 vs 27 passes.

The separate long routes follow lakes using trace_outlet. All seven waypoints
passed within 15 km. The Nile shifted from Damietta (11.41 km) to Rosetta
(16.01 km, 148.74 km from Damietta). This does not establish that both branches
survive. Congo improved from 43.05 to 13.50 km, versus 72.62 km in the clipped
prototype. The Niger shifted from Ramos (15.78 km) to Sombreiro (19.22 km).
The former reference was inland. Nun entrance is now the primary reference.
