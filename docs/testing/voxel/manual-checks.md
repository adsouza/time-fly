# Voxel rock (rock on top only): manual checks

The voxel tier adds sea stacks, arches, overhangs, ledges and karst pinnacles within 256 m of
the fly ([plan](../../superpowers/plans/2026-12-08-voxel-rock.md), ruling V-R1: nothing is
carved). Placement is inferred from the region (coast, biome, slope, rock exposure, ice), so
the exact rocks at a spot are generated, not surveyed. The places below are where each kind
should appear; if a kind is missing at its place, note it with a bug shot rather than hunting
nearby.

```sh
TIMEFLY_LOG_DIR=$(mktemp -d) target/release/timefly --region=LAT,LON,AGE_YEARS
```

Rock streams only when the fly is under 600 m above the ground, so descend first.

| Kind | `--region=` | What to check |
| --- | --- | --- |
| Sea stacks | `-38.665,143.105,0` (Twelve Apostles coast) | Stacks stand off the cliffed coast in shallow sea, wet and darker below the waterline, their feet hidden in the water. Fly round one at water level and through the gap between two. |
| Desert arch | `38.733,-109.592,0` (Arches, Utah) | Arches stand on dry ground, opening across the ground. Fly through the hole: no bounce while it is clear. |
| Karst pinnacles | `24.82,103.33,0` (Shilin, Yunnan) | Grey fluted pinnacles 10–40 m tall in the green. Shilin lies in the South China tower-karst district (`voxel::karst::AREAS`), so towers stand at least at the district floor. Also check `40.737,-74.009,500` (Sapohanikan, 1526 Manhattan): no tower in the oak forest. |
| Overhangs and ledges | `46.5,8.0,0` (the low-flight bench's Alps scree) | Overhangs lean out downhill over steep rocky slopes; ledges step down the slope in shelves. No plants or boulders under or on them. |
| Era change | the sea-stack place at `20000` | The ice-age coast stands well out, so the stacks move with it (or are gone where the shelf is dry). |

For each kind:

- **Seated:** no gap or float at the foot, from close up and from 200 m.
- **No pop:** rock fades in by dither between 256 m and 192 m as the camera closes in, and
  never appears or vanishes whole.
- **Collision:** flying into rock bounces as boulders do; the fly never ends inside it, and the
  chase camera never sees through it.
- **Look:** the rock takes the terrain palette's rock for its biome and era, with the natural
  rock detail up close; it casts no shadow (call C6).
- **Clears from above:** climbing over 600 m removes it, and a time change rebuilds it.

## Kind sheet

`cargo run --release -p timefly --example rock_sheet -- rock-sheet.png` draws one feature of each
kind, meshed and shaded as the game draws it, on its own ground (the slopes in profile), and
prints each one's triangles and meshing time. `ROCK_SHEET_FOCUS=0`–`5` frames one cell close up;
`ROCK_SHEET_SEED=n` reseeds the noise. It runs headless, so it works on the cloud's software
renderer too.

## Automated checks

- `cargo test -p timefly_core --lib voxel` checks the shapes (solid inside, empty outside
  their bounds, the arch's hole clear, the gradient within its Lipschitz bound), the
  placement rules (lattice agreement across regions, coast, desert, slope, karst province,
  biome and era, ice, lakes, settlements) and the mesher (closed, outward, on the surface,
  bounded, resumable in steps).
- `cargo test -p timefly_core --lib flight::obstacles::tests::rock` checks the push-out, the
  sweep (the arch's hole included) and the clear height.
- `cargo test -p timefly_core --lib nothing_grows_on_or_under_rock` checks the plant exclusion.
- `cargo test -p timefly --lib voxel` checks the streaming (tiles round a low camera, cleared
  from high up), the drawn scale and tag, and a fly flown into a stack from 24 headings.
- The region bench's blocks have a `rock` line: the tiles, features and triangles shown at
  their peak, the streaming time each flight frame and each feature's meshing time.
