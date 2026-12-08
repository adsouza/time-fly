# Regional terrain measurements, 7 December 2026

On an Apple M4, run the same ignored `volcanic_region_prep_times` probe
with the default test profile and incremental compilation disabled. The
baseline is `f01968e1f677b14c08b627edd29453f0b7fa03f2` with only the timing
probe appended. The candidate source tree is
`a803978844907c8f50b2d1b184f3910a361b046e`. SHA-256 of the test executables
distinguishes the two builds.

- Baseline `b0b41589bf1d9cbdb325a4b80934efaac68237b8122dce6ca624b0f8782efb98`
- Candidate `215822aff6d007345c2918e8749ee57f64f423a76ac1fd28ae80b9f6a7046c93`

Each process visits all five regions in the same order. Alternate the baseline
and candidate order for five pairs. Time RegionPrep and grid generation at
Present with the real bake, excluding tile I/O, continental routing, frame
rendering and GPU upload. This is a local CPU timing check.

| Region | Baseline runs (ms) | Candidate runs (ms) | Baseline median (ms) | Candidate median (ms) | Change |
|---|---|---|---:|---:|---:|
| Auvergne | 878.5, 889.0, 882.1, 894.2, 880.8 | 890.8, 891.3, 885.1, 880.9, 881.4 | 882.1 | 885.1 | +0.34% |
| Kamchatka | 909.3, 911.1, 909.5, 912.0, 909.7 | 945.1, 921.1, 925.4, 933.8, 932.6 | 909.7 | 932.6 | +2.52% |
| Java | 811.8, 822.3, 813.0, 812.0, 813.5 | 834.9, 827.0, 827.9, 827.1, 826.1 | 813.0 | 827.1 | +1.74% |
| Etna | 984.9, 985.7, 985.5, 982.9, 984.9 | 1013.5, 991.8, 1001.7, 999.8, 999.4 | 984.9 | 999.8 | +1.51% |
| Fuji | 1222.7, 1225.9, 1225.2, 1225.1, 1224.7 | 1267.5, 1249.3, 1250.9, 1251.0, 1255.2 | 1225.1 | 1251.0 | +2.12% |

All five median changes are below the 5% limit. The maximum increase was
2.52% in Kamchatka. The flight frame-time gates are separate.

## Collision and terrain checks

On the Apple M4, the Metal compute test passed its 1 mm limit for 200
and 300 mixed features. A separate Chrome WebGPU compute run on the same
machine used the production `crater_height` function and the compiled Rust
`Crater::height` from `186ebf7`. It sampled 300 features at 5,400 points
on both sides of the 139,264 m bin boundary. Maximum absolute differences
were 0.123 mm or less for each kind. The table gives one worst point per
kind in region metres, with an input bed at 1,200 m.

| Kind | x | z |
|---|---:|---:|
| Vent | 92,610 | 139,264.03125 |
| Crater | 108,817 | 139,264.03125 |
| Column | −137,030 | 139,264.03125 |
| Dike | 83,340 | 139,264.03125 |

These compute probes isolate analytic displacement. Complete rendered
LOD transitions, overlapping features and the full browser flight paths
still need separate checks. The shifted-region test compared shared
terrain and water samples at ten sites at Present and 1776. All three
real-tile tests passed on `186ebf7`. For the distinction between model
reproduction and historical accuracy, see the [survey notes](rulings-for-review.md).
