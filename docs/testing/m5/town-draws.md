# Dense-town draw calls, plain boxes (M5 riskiest checks)

The plan asks for "a draw-call and frame-time test of a dense town pose drawn as plain boxes,
before any kit art", so the building caps can tighten before Task 12 if the budget fails. The
budget (plan, Budgets): settlements and vessels add at most **40 draw calls natively and 24 on
the web** at the densest town pose.

Measured on 2026-12-03 in the cloud with `examples/town_draws.rs` (debug build, Mesa's software
Vulkan driver, 2560×1440). The frame-time half is not measured here (R9, below).

## How it counts

- **As on the web.** The example creates the device without first-instance indirect draws,
  immediates or binding arrays, which is what WebGPU lacks. Bevy then runs GPU preprocessing
  without culling or multi-draw, and binds each material on its own, as it does in a browser.
  Every bin (one mesh with one material and pipeline) is one draw call, and the example asserts
  that no multi-draw bins are left.
- **Natively** (Metal on the M4), Bevy multi-draws, but Metal runs a multi-draw as a loop of
  indirect draws, so each bin still costs a draw. Bindless materials merge the bins of different
  materials, so natively the material count doesn't multiply. The native count is therefore at
  most the web's.
- **What is summed.** After each frame's queue: the camera's opaque pass, its depth prepass, and
  each of the sun's 4 shadow cascades (`SHADOW_CASCADES`, with `region_cascades` at the camera's
  height). The camera stands 300 m up at the town's edge, looking over all of it, so every form
  is in every pass: the worst case.
- **The town.** 1,493 boxes on a jittered grid over a 50 ha disc, the Town tier's top at
  `DOCUMENTED_BUILDINGS_PER_HA` = 30. A form is a box of its own proportions, its own mesh asset,
  as each kit form will be.
- **Added draws** are each scene's total less the ground-only scene's (6 with the prepass, 5
  without).

## Results

| Scene | Meshes | Opaque | Prepass | Shadow (4 cascades) | Total | Added |
|---|---|---|---|---|---|---|
| Ground only | 1 | 1 | 1 | 4 | 6 | (base) |
| Town, 1 form, 1 material | 1 | 2 | 2 | 8 | 12 | **6** |
| Town, 4 forms, 1 material | 4 | 5 | 5 | 20 | 30 | **24** |
| Town, 8 forms, 1 material | 8 | 9 | 9 | 36 | 54 | **48** |
| Town, 8 forms, 3 materials | 8 | 25 | 25 | 100 | 150 | **144** |
| Town, 8 forms, no shadows cast | 8 | 9 | 9 | 4 | 22 | **16** |
| Ground only, no prepass | 1 | 1 | 0 | 4 | 5 | (base) |
| Town, 4 forms, no prepass | 4 | 5 | 0 | 20 | 25 | **20** |
| Town, 8 forms, no prepass | 8 | 9 | 0 | 36 | 45 | **40** |
| 100 villages within 12 km, one merged mesh each, no shadows | 100 | 101 | 101 | 4 | 206 | **200** |
| The same 3,935 blocks as one instanced box, no shadows | 1 | 2 | 2 | 4 | 8 | **2** |
| The same, no prepass | 1 | 2 | 0 | 4 | 6 | **1** |

The instance counts in each pass matched the buildings in view (1,482 to 3,936), so every box
was drawn.

## What it means

- **The number of buildings costs no draws.** 1,493 boxes in one form cost the same 6 draws as
  one box would; 3,935 instanced blocks cost 2. The caps on instances (6,000 / 3,000 full meshes)
  are about vertex and fill cost, not draw calls.
- **Each (mesh, material) pair costs one draw per pass that draws it:** up to 6 with the depth
  prepass and 4 cascades, 5 without the prepass, 1 with neither prepass nor shadows.
- **Fails as the plan reads today:** eight shadowed forms (48 added, 40 without the prepass, over
  both budgets once the blocks are added), one material per kit material (three triple it on the
  web), and the far tier as "one merged mesh per site" (200 for 100 villages).
- **Passes:** four shadowed forms without the prepass (20) plus the instanced blocks (1) is 21 of
  the web's 24; natively, seven shadowed forms (35) plus the blocks (1) is 36 of 40.

The draw-call fallback is therefore structural rather than lower instance caps, and is logged as
**R8** in `rulings-for-review.md` for Task 12:

1. One material per kit: its materials packed in texture arrays (D7 already packs them).
2. The block and far tiers draw one instanced unit box, scaled and coloured per building, not
   one merged mesh per site.
3. Settlements opt out of the depth prepass, as the scatter material does.
4. At most 4 full-mesh forms or vessels cast shadows in view on the web, 7 natively. Further
   forms draw without shadows, at one draw each, within the remaining budget.

## Frame time (R9)

Not measured. The cloud has no GPU, and software Vulkan's frame times say nothing about the M4 or
a browser. Since building count adds no draws, the remaining risk is vertex and fill cost, which
Task 15's town bench measures on the M4 (16.67 ms p95 at 2560×1440, render scale ≥ 0.85).

## The shipped kit (Task 12)

Measured on 2026-12-03 with `town_draws kit`, the same harness and passes as above. The kit's
scene places one Town of 1,500 buildings, two villages, a camp and 12 far villages, laid out by
the core and drawn through the game's own `spawn_tile`, so the meshes, the kit's one material
and the tiers are the shipped ones. The settlements draw on the terrain layer, like the scatter;
the harness's camera and sun see both layers.

| Scene | Buildings | Forms | Opaque | Prepass | Shadow (4 cascades) | Total | Added |
|---|---|---|---|---|---|---|---|
| Kit (three forms, one material, the block tier instanced) | 2,226 | 3 | 4 | 1 | 16 | 21 | **15** |

The prepass draw is the ground's own (settlements opt out, R8), so the 15 added draws are the
three forms' full meshes in the opaque pass and the cascades, plus the instanced block. That is
inside the web's 24 and the native 40. The example fails if the added draws pass 24.

**Startup.** Generating the kit's texture arrays (eight surfaces, colour and normal, with mips)
took 262 ms and 247 ms on two runs (cloud CPU, dev profile at opt-level 1). That is the whole
startup cost the generated textures add; the M4 will be faster.

**In the game.** `region_tour` renders at Mohenjo-daro in 2260 BCE (5 km, 500 m, 50 m, an eye
5 m up) and at Dholavira (500 m and 5 m) show the city as its placeholder houses and the
villages round it. The shaded shot now waits for the settlement tiles to settle (at most
120 s), since a software renderer places Mohenjo-daro's 39 tiles in about a minute.

## Rerunning

```sh
# Software Vulkan in a container without a GPU: apt-get install mesa-vulkan-drivers libvulkan1
cargo build -p timefly --example town_draws
WGPU_BACKEND=vulkan target/debug/examples/town_draws <scene> [out.png] [no-prepass]
```

Scenes: `base`, `town-1`, `town-4`, `town-8`, `town-8x3`, `town-8-noshadow`, `far-merged`,
`far-instanced`, `kit`. Each prints one `scene ...` line with the counts per pass.
