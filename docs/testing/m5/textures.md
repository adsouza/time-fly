# Generated textures for terrain, rocks and plants (M5 Task 12a, O16)

Every natural surface now has a texture made in code, as the settlement kit's are: nothing is
loaded from image files. Rendered on 2026-12-03 in the cloud with `examples/region_tour.rs`
(debug build, Mesa's software Vulkan driver, 1280×720, `--eye-agl=2` or `3`), before on main at
`ad57e46` and after on this branch.

## What was added

- **The generator is shared.** `crates/timefly/src/textures.rs` holds the noise, cell noise,
  normals, mips and texture arrays; the kit's surfaces (`settlement/textures.rs`) now use it,
  with the same math as before (their tests are unchanged and pass).
- **Nine natural surfaces**, each a detail layer and a normal-and-roughness layer, 256 px with
  9 mips, in one `Rgba8Unorm` array that the terrain, the boulders and the plants share
  (`NATURAL_TEXTURES`, built once at startup):
  - terrain: soil, sand (wind ripples), rock face (fractured blocks), gravel (pebbles lying
    apart on grit), grass, moss and litter;
  - boulders: rock with grain, pits, fine cracks and lichen;
  - plants: bark (ridges and furrows) and leaf (midrib and veins).
- **The palettes stay the colour.** A detail texel holds a factor whose mean over the texture is
  1, and the palette colour under it (biome and era) is multiplied by it. So every biome and era
  keeps its look, and a texture never shifts a surface's mean colour. The tests check this
  against the colour each surface was drawn for, within 3 per channel.
- **Where it shows.** Only near the camera; the far terrain keeps the palette only (the plan's
  fallback, and what bounds the cost):

| Surface | Mapping | Repeats every | Whole below / gone above (pixel footprint) |
|---|---|---|---|
| Terrain, ground | flat on the finest-cell lattice | 4.6 m (16 cells) | 0.25 m / 0.6 m |
| Terrain, rock | three-axis projection | 9.2 m (32 cells) | 0.25 m / 0.6 m |
| Boulders | three-axis projection in the rock's own frame, offset by its seed | 1.2 m | 0.05 m / 0.15 m |
| Bark | wrapped twice round the stem | 1.5 m up it | 0.03 m / 0.1 m |
| Leaf cards | the card's own uv, twice each way | the card | 0.03 m / 0.1 m |

- **The textures themselves.** `natural-texture-sheet.png` in the render folder shows all nine
  over the colour each was drawn for, two repeats each way; the ignored test
  `write_natural_texture_sheet` writes them (`TIMEFLY_TEXTURE_SHEET_DIR`).
- **Which terrain surface.** The paint weighs them as it layers its colours: grass where the
  ground colour is green, soil elsewhere, moss and litter under the canopy, then sand on beaches
  and sand seas, gravel on the stony plain, rock on slopes and strata. The two heaviest are
  sampled per pixel, and snow covers them all.
- **Lattice, not metres.** The terrain's textures are laid on the finest-cell lattice, so they
  stay put when the render origin moves, and the boulders' ride with each rock.
- **No derivatives.** Every sample takes an explicit mip from the pixel's footprint
  (`natural.wesl`'s `natural_lod`), since the shaders sample after per-pixel branches and
  discards.

## Budgets

- **Memory.** The natural array is 6,291,432 bytes with mips, the kit's two arrays
  5,592,384, together 11.3 MiB of the 12 MiB `GENERATED_TEXTURE_BUDGET_BYTES`
  (`all_generated_textures_fit_the_budget`). Task 17 added the kit's ninth surface, roof tile:
  its arrays are now 6,291,432 bytes too, and the two together 12,582,864, 48 bytes inside the
  budget. The kit has no room for a tenth surface at 256 px; a later family needing one
  reuses a surface under its tint, or the budget is ruled on again.
- **Startup.** Building the natural array took 252 ms in the cloud's debug build (logged as
  `natural textures generated`).
- **Bindings.** The terrain binds one more texture and sampler (110, 111): its pipeline now needs
  18 sampled textures per stage (19 since Task 9's land-use texture at 112, 20 since the wet bank's inner water at 113). The web build warns when the adapter allows fewer
  (`diagnostics/session/web.rs`). The boulders bind theirs at 105 and 106, the plants at 102 and
  103.
- **Frame time.** Not measured here: the cloud has software Vulkan only (R9, R13). The region,
  low-flight and journey benches, native and web, run at the playtest; if a gate fails there,
  lower the ranges above first, then drop the terrain's texture.

## Goldens

No region golden changes: they pin the generated fields (`m3_golden_regions`), not the drawn
colour, and the shaders' change is all in drawing.

## Renders

Before (main) and after (this branch), eye 2 to 3 m above the ground. The images are in the
project's render folder (`m5-renders/textures/`), not in the repository:

| Scene | Before | After |
|---|---|---|
| Indus plain near Mohenjo-daro, 2260 BCE (stony plain and soil) | `before/indus-eye2-shaded.png` | `after/indus-eye2-shaded.png` |
| Thar sand sea, 2260 BCE (sand ripples) | `before/thar-eye2-shaded.png` | `after/thar-eye2-shaded.png` |
| Kaibab plateau, today (grass, boulders, bark) | `before/canyon-eye3-shaded.png` | `after/canyon-eye3-shaded.png` |
| Black Forest, today (moss, bark, leaf cards) | `before/forest-eye2-shaded.png` | `after/forest-eye2-shaded.png` |

The first after shot packed the stony plain with gravel like paving stones; the gravel was then
made into sparse pebbles on grit, its weight on the plain lowered, and the terrain's normal tilt
cut from 0.7 to 0.5, which these renders show. The boulders' first texture barely changed the
rocks at 10 to 20 m (a mean difference of 2 levels in 255 over a rock), so its mottling, cracks
and lichen were strengthened (and the rock face's cells, which read as paving, were broken by
bedding layers and a warp) and its repeat cut from 2 m to 1.2 m; the Kaibab after shot is that
version (`boulders-before-crop.png` and `boulders-after-crop.png` enlarge the rocks). At 15 m
the rock's detail is still subtle: the rocks' brown palette takes most of the lichen's contrast.

No cliff close-up yet: four tries (Everest, the Zagros, two Alps spots) found snow or gentle
ground at the region's centre. The rock face shows on any slope over about 30° within the range
above; the playtest is the place to judge it.
