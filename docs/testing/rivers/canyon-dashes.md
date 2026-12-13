# Grand Canyon rivers drawn as dashes: river floors for coarse vertices

The owner's bug shots of 2026-11-28 (build `f9348bd`, `~/Pictures/Time Fly/`), shots at
36.401° N, 35.827° N and 36.340° N, 111.88° W, about 21 km up: the Colorado in the Grand Canyon
draws as a row of evenly spaced black dashes, not a ribbon. Replayed on `59e98ae` with
`region_tour --from-shot` the same dashes show.

## Cause

A terrain vertex reads the height fields at one point (`vertex_height` in
`terrain_cdlod.wesl`, `vertex_ground_m` on the CPU). At 40–60 km from the camera a quad is
0.6–1.8 km wide (`distance / 68` to `distance / 34` with 16-quad patches), wider than the inner
gorge, so a quad's triangles dip into the gorge only where a vertex lands in it and elsewhere span
rim to rim, hundreds of metres over the water, which they hide. The water's depth pull (tens of
metres) cannot reach under such a bridge. One dash per quad: the period is the quad.

`f9348bd` (ruling R2-3, 16 quads per patch instead of 32) doubled the quad at every distance, so
the gaps doubled; the dashes were there before (render-defects.md §C notes "a few short breaks").

**Proof.** The same shots replayed with 64 quads per patch and 18 levels (the same finest quad,
quads a quarter as wide at a given distance) and nothing else changed draw the river whole.

## Fix

Coarse vertices are lowered onto the **river floor**: the least ground of the wet river texels
within one quad of the vertex (`timefly_core::terrain::river_floor`, whose module docs state the
rule). Every quad a river crosses then has all four corners at or under the river's ground, and
the water shows along its whole length. Only vertices whose quad is wider than an inner texel
(LOD 11 and up) have floors; plains rivers barely move (their bed is metres under the banks), and
a gorge becomes a trench about two quads wide at range. A morphing vertex blends its own LOD's
floor into the next LOD's at the cell it slides to, so neighbouring patches still meet exactly.

The shader reads the floors from the inner height texture's mip levels (mip 0 is the heights,
mips 1 and up a min pyramid of the river floors, `height_image`), so no binding is added: four
`textureLoad`s for an unmorphed coarse vertex, eight while it morphs, none for LOD 10 and finer.
The mips add 436,906 texels (1.7 MiB) to an upload.

## Evidence

- [`defects/canyon-dashes-before-after.jpg`](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/rivers/defects/canyon-dashes-before-after.jpg): shots 9 and 10 replayed on `59e98ae` (left) and with
  the fix (right).
- The Phoenix, Andes and Kanto shots replay unchanged.
- **Tests.** `coarse_quads_never_bridge_a_gorge_over_its_river` (a 1,000 m plain cut by a
  one-texel gorge: at LODs 16–18 the drawn ground stood at 1,000 m over a 210 m river; the
  fixture asserts the unlowered quads bridge most river texels; LOD 15 needs no floor),
  `floors_lower_only_coarse_vertices_near_rivers`, the pyramid's folded last cell
  (`pyramid_cells_hold_the_least_wet_river_ground`, `cell_ranges_fold_the_remainder_into_the_last_cell`)
  and, on the GPU, `wesl_river_floors_match_rust` (LODs 11, 13 and 16 over a 900 m gorge: 419
  vertices lowered, the GPU's height the CPU's exactly; 619 partly morphed vertices between two
  different floors within 3.5 cm). Mutants caught: the morph blending into its own LOD's floor
  instead of the next (GPU test), the window losing its `n − 1` cells (CPU test). The other GPU
  parity tests run with the production mip chain now.
- **Cost.** `region_tour time` over the canyon, GPU timestamp medians, 1280 × 720, interleaved
  `59e98ae` / fix: 20 km up 1.39 / 1.45 and 1.45 / 1.49 ms (about +0.05 ms); 2 km up 1.63 / 1.82
  and 1.58 / 1.68 ms (no difference beyond noise).

`the_cloud_veils_geometry_nearer_than_its_plane` failed on `59e98ae` too, unrelated to this
change: since `448800b` `cloud.wesl` holds three pipeline variants behind `@if`, which the test's
raw WGSL loader could not parse. The next commit resolves the material variant in the test.
