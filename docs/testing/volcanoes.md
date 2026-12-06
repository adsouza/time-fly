# Volcanoes before M5 Task 22

The first four [landforms](../../data/volcanoes/README.md) exercise the
shared region generator, the caption queue and flight collision. The globe
continues to use the ordinary overview.

| Site | Launch argument | What to check |
| --- | --- | --- |
| Fuji | `--low-flight-bench --region=35.361,138.728,0` | Descend vertically into the crater, skim the floor, fly over the north rim. |
| Crater Lake | `--low-flight-bench --region=42.942,-122.107,0` | Skim the flat lake, then compare with Mazama at 8,000 years ago. |
| St. Helens | `--region=46.2,-122.18,0` | Fly through the north breach. At 100 years ago the cone is intact. |
| Parícutin | `--region=19.49306,-102.25139,0` | Compare the modern cinder cone with the plain at 100 years ago. |

The two low flights also run in the standard low-flight bench. The scripted
descent lasts 15 seconds. The subsequent 15-second skim covers 120 metres
at the usual boosted cruise speed.

## Automated checks

- `cargo test -p timefly_core --lib volcano` checks the catalog, era changes,
  overlaps, coast protection, collision and local caption timing.
- `cargo test -p timefly_core --test real_bake_region volcano_flight_floors_on_real_tiles -- --ignored --nocapture`
  reads the local terrain bake at production grid resolution. It checks the
  modern LOD 0 floor and small crater rims within 3 m, allowing for surface relief.
  Older heights allow 25 m for the local ICE-6G displacement.
  This probe runs without the continental hydrology pass.
- `cargo test -p timefly --lib volcano_drop` checks the scripted descent and exit.

## Full catalog checks

Use `cargo test -p timefly_core --test real_bake_region volcano_catalog_on_real_tiles -- --ignored`
to probe all 51 centers on the terrain bake. The test reads canonical directions,
independent of grid alignment. The separate flight test samples the drawn mesh.

The core checks also cover five coastal exceptions, nested cones, overlapping
Hawaiian shields, multiple summits in one region and each event’s stop.

## Remaining milestone work

Check the four flights visually on Metal and WebGPU. Add
volcanic surface materials, dated activity, plumes and crater glow. Verify
performance and captures before Task 22. Check regional seams at the start of
[M5 Task 22](../superpowers/plans/2026-12-02-milestone-5.md#task-22-verification-documentation-and-close-out).

## Local terrain probe on 2026-12-05

The seven production-resolution probes used the local ETOPO and ICE-6G bake.
Fuji's floor measured 3,526 m and Parícutin's 2,709 m. Both rim checks passed.
The earlier Parícutin plain measured 2,385 m. St. Helens measured 1,914 m in
the crater and 2,950 m atop the earlier peak. The reconstructed Mazama peak
measured 3,722 m including local displacement. The modern lake surface
measured 1,883 m over a bed at 1,289 m. These are numerical checks only.
