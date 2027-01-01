# Time Fly: An Interactive Memoir of Earth — Design

**Status:** Ready for approval (review revisions incorporated) · **Date:** 2026-11-21 · **Revised:** 2026-11-22
**Engine:** Bevy 0.20.1 (WESL shaders) · **Targets:** WebGPU (`wasm32-unknown-unknown`) and Vulkan desktop; development on macOS (Metal) · **Physics:** avian3d 0.8 · **Distribution:** free

Lines marked *(call)* are decisions I made that the owner hasn't explicitly confirmed. Everything else was decided in conversation.

---

## 1. Intent

Time Fly is a calm, single-player 3D wandering game about Earth's history. You are a tiny creature that can't change anything. You fly through the air and swim through water, across the whole planet and back through deep time. You can descend from orbit to a region, on down to its grass and trees, and at chosen places into a city street. A time slider moves the world through snapshots of the past, spaced further apart the further back they go.

**Why it exists:** to let people *feel* the scale of Earth's history (continents drifting, ice advancing, the first cities) through wandering rather than reading. Accuracy is "within reason": the big-picture facts are real, the close-up detail is plausible generated content, and it has to be fun to be in.

**The session:** pure wander. There are no goals, scores, quests or story. You drift, dive, surface and move the slider because looking is the reward. The product is atmosphere: era-appropriate light, sky, weather, water, sound, and how the creature moves.

## 2. Goals, non-goals, anti-goals

**Goals**
- The whole globe is explorable at any snapshot, with continental drift animating as you drag the slider.
- Natural worlds can be entered **anywhere**, at any era.
- Street worlds exist at a **chosen** list of city-and-era sites, each with a building kit appropriate to its culture and era.
- **Generated small settlements** (camps, hamlets, villages, small towns) appear in natural worlds wherever population reconstructions say people lived in that era (§12.1).
- **Ships and boats** sail rivers, coasts and seas wherever and whenever the historical record supports watercraft, with vessel types suited to the era and region (§12.2).
- Moving between levels feels like nesting: zoom-and-swap with continuous visuals.
- It runs identically on WebGPU and Vulkan.
- The art style is painterly naturalism: real landforms and biome colours, simplified brushy surfaces, warm art-directed light.

**Non-goals (for now)**
- Narration, story, a journal, collectibles or quests.
- **Visible animals or people (deferred).** For now, plants are the only visible life; fauna and crowds are heard, not seen (§13). The owner **will** want ambient fauna later, so the design leaves room for it (§18).
- Interacting with the world (picking things up, moving objects, NPC behaviour).
- Photorealism.
- Seamless continuous descent from orbit to street.
- Generated **large cities**. Big cities exist only as chosen, explicitly modelled sites. Generation stops at small towns.
- Multiplayer, saving or user accounts.

**Anti-goals (would make it a failure even if it works)**
- Anything that feels like a task list or a UI-heavy encyclopedia. The UI stays nearly invisible.
- Confidently wrong big-picture facts: coastlines, ice, the existence of plants, animals and cities must match their era (no grass in the Jurassic, no birdsong in the Triassic, no cities 50,000 years ago).
- Visible cracks, popping or z-fighting that break the dreamlike flow.

## 3. Constraints

- **Bevy 0.20.1.** WESL is Bevy's built-in shader composer in 0.20 (`bevy_shader` depends on `wesl`; `naga_oil` is gone), so all shaders are `.wesl`.
- **The WebGPU baseline is the ceiling** (carried over from the draft architecture): no mesh shaders, no `MeshletMesh`, no 64-bit atomics, no unbounded `binding_array`, no `std::thread` in core loops (use Bevy task pools or compute shaders). Use only 32-bit atomics. WebGPU has no multi-draw-indirect, so on the web Bevy batches on the CPU and draw-call budgets matter.
- **Textures** are `.ktx2` (Basis Universal / UASTC).
- **Cargo changes from the draft:** the Bevy feature is `zstd_rust` (there is no `zstd` feature in 0.20). Add `webgpu` on wasm32. `avian3d = "0.8"` (targets `bevy ^0.20`). Drop `fastnoise-lite` (see §8.3).
- **Free distribution.** Datasets with non-commercial terms are acceptable, but every dataset's attribution terms must be met. Credits live on a small credits screen reached from a minimal menu, not in the in-world UI. Distribution channels (web build, desktop downloads) are the builder's call.
- **Content is mostly generated, plus CC0 libraries** (§17). There is no dedicated artist or audio designer, so the art style must stay forgiving.
- **Precision:** rendering uses f32 inside each world. Geographic positions and era times are kept in f64 on the CPU.

## 4. Approaches considered

| | Approach | Trade-off | Verdict |
|---|---|---|---|
| **1** | **A renderer per level.** Each level of the tree uses the technique suited to its scale, and all of them share one world generator. | Four renderers instead of one, but each is small, testable and can ship on its own. The globe never needs ground-level detail, because zoom-and-swap hands you to a child world first. | **Chosen** |
| 2 | One engine everywhere: a cube-sphere CDLOD system with all four detail tiers in every world (closest to the draft). | Uniform, but over-built. It solves ground-level globe detail that zoom-and-swap makes unnecessary, and plate motion is awkward on one continuous height map. | Rejected |
| 3 | One continuous planet with a floating origin and seamless descent. | Contradicts the chosen zoom-and-swap transitions and brings back planet-scale precision problems. | Rejected |

## 5. World model

### 5.1 The tree

```
Globe  (whole planet; era-specific continents, ice, sea level)
 └─ Region  ~300 km square   (call)       CDLOD terrain; close-up ground, plants and boulders near the fly
     └─ Street  ~0.5 km      (call)       CDLOD ground + building kits; only at chosen sites and eras
```

The Local level is gone: a region's own close-up detail (§7.3) replaces it, and street sites hang off the region. There is no region ↔ local transition and no local ↔ local hop *(owner, 2026-11-27, approach B: `docs/superpowers/specs/2026-11-27-milestone-4-close-up-vegetation-design.md` §3)*. The voxel tier and underwater attach to the region's close-up detail when they are built.

Level sizes are chosen so f32 world coordinates stay precise inside every world *(call)*. At grass height f32 is not enough for a region: it resolves only 1.6 cm at a region's edge, against a 3.3 cm-per-frame step in grass height. M4 therefore adds a floating render origin and f64 fly positions (M4 plan ruling R4).

### 5.2 A world is a function

For a given build and source inputs (including fallback choices), a world is fully determined by **(level, crust position, era, seed)**. Generation is deterministic, and nothing generated is saved.

**Positions on tracked crust** use the source model's stable plate ID and canonical plate-fixed latitude/longitude. The forward lookup applies the plate rotation only when its rotation and the position's footprint are both valid at that age. Normalize longitude to `(-180°, 180°]` and use zero longitude at the poles. Dense rotation-table indices are internal to a particular bake.

**Looking up a position in the other direction** *(call)*: at the requested age, inverse-rotate the era-space direction for each candidate plate and query the plate-fixed footprint at the resulting point. Reject candidates without a valid circuit or footprint at that age. Among valid overlaps, use the highest visible land surface, breaking ties by ascending source plate ID. Where there is no visible land, use the lowest valid plate ID. A point with no valid candidate uses an **era-fixed** key (snapshot age and canonical geographic coordinates). It remains explorable in that era. Deep-time gaps beyond the available terrain coverage use the ocean surface and a coarse ocean-floor fallback. When time changes, a traveller on era-fixed terrain or newly invalid crust returns to the globe.

- Use this lookup for each terrain sample, including across plate boundaries. The generator uses **resolved position, era, and seed** for terrain and a canonical crust-space lattice for seeding small-scale detail. A world's centre only sets its window. Compare overlapping worlds at the same geographic point, resolution and source level, including at boundaries and in fallback areas. Base terrain, continental keys and river samples agree bit for bit.
- **Derived fields.** Region projections have different texel centres. On aligned windows, riparian and water-fade bytes agree within one step where the same water sources and paths fit inside both windows. Roughness agrees with a complete slope stencil. Neighbourhoods cut off by an edge can differ, including water distance, one-sided slopes and farmland redistribution. A city's boundary can reflect interpolation of local ground. For the rapids rock exclusions see §7.
- Each world is laid out in its era's frame, with north up for that era. On a snapshot change, rebuild around the same still-valid crust position in the new era's orientation, hidden by the crossfade.
- The recent globe displays the ice and sea-level grids in geographic coordinates. For those ages, use the present-day plate orientation in both lookup directions and evaluate validity at the requested age.

GPU noise has to be evaluated without f32 precision loss at planet-scale coordinates. The generator therefore splits each position into an integer lattice-cell index (hashed to make the per-cell seed) plus a local fraction *(call; the builder chooses the scheme)*.

### 5.3 Coarse truth, amplified

Past-era elevation data is coarse (about 1° per pixel, every 5 Myr). Present-day data is fine but too large to bundle for the web. Every level below the globe therefore follows one rule: **real data decides the large scale, and generation adds detail below the data's resolution.**

- Real data fixes: elevation trend, coastline / sea level, ice cover, biome, and climate band.
- Generated detail adds: landforms below the data's resolution (ridges, valleys, dunes, river meanders), vegetation placement, rock formations, and close-up 3D detail.
- Generated detail must never contradict the data. For example, it can't raise land above sea level where the data says ocean. That needs a coastline-preserving blend.
- Within roughly the last 26,000 years, accuracy improves sharply, because the present-day elevation model plus ice and sea-level reconstructions are high resolution.

## 6. Time model

### 6.1 Snapshots

The slider maps **log(years before present)** to position, with an offset so present maps to a finite value. That scale has one bend, at 12 ka: the last 12,000 years, which hold most of the stops, take 70% of the slider (34% on the plain log scale) and deep time shares the rest *(owner, 2026-12-23: more of the slider for recent years; the 70% is a call)*. Use a fixed game reference year of **2026 CE** *(call)* so saved data assets and cultural stops remain reproducible. Dated sources using the 1950 BP convention are converted to game age by adding 76 years. Deep-time model ages retain their published Myr values. The standard snapshots are *(call)*:

> present · 97 · 500 · 1 ka · 2 ka · 5 ka · 10 ka · 21 ka (Last Glacial Maximum) · 50 ka · 100 ka · 1 Ma · 5 Ma · 10 Ma · 20 Ma · 35 Ma · 50 Ma · 66 Ma · 100 Ma · 150 Ma · 200 Ma · 250 Ma · 300 Ma · 400 Ma · 540 Ma

**Extra snapshots** *(owner, 2026-12-02)*: cultural stops are spaced evenly on the log scale between 1 ka and 12 ka, rather than at chosen CSV dates. So recent stops are closer together in years (about 90 years apart near 900 CE) and older ones farther apart (about 900 years near 9000 BCE). There are 27, each rounded to a calendar decade, and every stop, standard or cultural, sits at least 0.0025 of the log scale from every other. On arrival, a caption says how long the culture below has already existed (M5 plan, D4 and D5).

**Recent stops** *(owner, 2026-12-06)*. The two additional historical stops are 1776 and 1991 CE. For the last millennium, show the calendar year below the elapsed time in smaller text. Label 1991 “A few decades ago” and 1929 “About a century ago”. Keep the exact ages for simulation and navigation.

**Stops in the gaps** *(owner, 2026-12-23)*. With recent years spread out on the slider, four stops fill its widest gaps: 1820, 1900 and 1974 CE, and 300,000 years ago, when the first *Homo sapiens* lived in Africa (Jebel Irhoud, 315,000 ± 34,000 years). A stop stands for 1 January of its year, so 1974 has what opened during 1973. At 300,000 years ago only Africa is peopled, the landscape is today's under that age's sea and climate, and other human kinds in Europe and Asia are not drawn *(call)*.

### 6.2 Slider behaviour by level

- **Globe:** continuous. Dragging animates plate motion, and ice sheets and sea level animate too (§7.1).
- **Region and street:** the slider snaps to the nearest snapshot. Changing snapshot regenerates the current world for the new era and crossfades to it (about 1 s). The creature keeps its **crust position** (§5.2) and its height above ground.
- **A place that doesn't exist in that era** (a street world at a site with no city in that era): the creature is lifted, using the same zoom used for exiting a world, to the nearest ancestor level that does exist.

### 6.3 What the era controls

Everything follows the era: elevation and coastline, ice, climate band and biome, **vegetation palette**, fauna-dependent ambient sound, and whether street worlds exist. Proposed vegetation eras *(call; the builder refines these with references)*:

| Era (years ago) | Land vegetation |
|---|---|
| > 470 Ma | Barren rock; microbial mats at shorelines |
| 470–385 Ma | Mosses, low early plants near water |
| 385–300 Ma | First forests; ferns, horsetails, giant clubmosses (coal swamps) |
| 300–130 Ma | Conifers, cycads, ginkgos, ferns; no flowers, no grass |
| 130–20 Ma | Flowering plants spread; broadleaf forests |
| < 20 Ma | Grasslands and savannas spread; modern biomes |

**Human land use** *(call)*: from about 10 ka to the present, farmland, pasture and cleared forest change the vegetation and colour layers of natural worlds, based on land-use reconstructions for the past and land-cover data for the present. Settlements are handled separately (§12.1). Together, land use and settlements avoid the "confidently wrong" pristine-everywhere look in the most visited eras.

## 7. Rendering by level

All levels share: **painterly shading** (§9), the **world generator** (§8), Bevy's lights, shadows and fog, and the **underwater pipeline** (§7.6).

### 7.1 Globe: a sphere made of plate pieces

- **Data:** bake each source elevation snapshot into a geographic cube map and record its timeline age and source reconstruction age. Bake plate-fixed footprints with all candidate plate IDs and validity intervals per cell, plus rotations with explicit missing-circuit flags. Check alignment against the source coastlines, including at 540 Ma.
- **Runtime:** build separate cube-sphere pieces with one plate per triangle and duplicate vertices along plate boundaries. Rotate each piece with its currently valid rotation. For each bracketing snapshot, rotate the same plate-fixed sample direction into that snapshot's source frame before sampling. Blend valid samples in plate-fixed coordinates. Use an ocean shell to cover gaps. Resolve overlaps with the highest visible land surface and break ties deterministically by source plate ID *(call)*.
- **Recent eras:** render the recent source grids on a fixed geographic sphere. Use ICE-6G_C signed `Topo` for relief and bathymetry and the `sftlf` and `sftgif` masks for land and ice coverage, including floating ice. Blend coverage between snapshots. Use a short crossfade to the deep-time globe beyond the ICE-6G_C interval. Any interval represented by an approximation needs an explicit data note.
- **Visuals:** painterly atmosphere rim, clouds, a day/night terminator *(call)*. There is no LOD beyond normal mip-mapping: the camera never gets closer than about region altitude before the dive.
- **Data budget:** measure compressed transfer, decoded resident textures and peak client memory separately. Verify startup and full-range scrubbing with the full bake in Chrome WebGPU.

### 7.2 Region: CDLOD terrain

- Uses the owner's `terrain_cdlod.wesl`, fixed as follows:
  - Snap morphing vertices by **whole-number grid index** (`grid_uv * N`), not by rounding world positions at exactly .5, which is ambiguous in floating point and causes cracks.
  - Integrate with Bevy's lighting, shadows and fog rather than hand-lit colour. The shader uses its own per-patch storage buffer and `instance_index`, so it needs a custom render pipeline or another Bevy-0.20-compatible route. The builder chooses, but lighting must match the other levels.
  - Fix the clip-radius inconsistency (the draft doc says `voxel_window.w`, the shader reads `.z`).
- The height source is the world generator, sampled into a height texture per world on load (GPU compute or task pool), then streamed in as detail is needed.
- Beyond the world's edge, the outer CDLOD rings continue **to the horizon at a coarser resolution, from the same generator** (the region's apron), so the land never ends at the edge. The parent world itself is not drawn past the edge: under the M3 design's approach A, only the region is drawn below the cloud *(owner, 2026-11-24; `docs/superpowers/specs/2026-11-24-milestone-3-zoom-and-swap-design.md` §1.1 item 6, §4; see §11.2)*.

### 7.3 Close-up detail: CDLOD + plants and boulders (replaces Local)

*(Owner, 2026-11-27: the Local level is dropped; M4 builds this tier inside the region. Design: `docs/superpowers/specs/2026-11-27-milestone-4-close-up-vegetation-design.md`.)*

- **Ground.** Region CDLOD continues down to about 0.29 m quads at the fly: 20 levels of 16-quad patches, the finest added levels selected only by height above the ground, so high flight selects what it did before. Detail relief and close-range colour come from the shared noise in the shader, with a CPU twin that collision, camera clearance and plant seating read. The relief fades to zero within a margin of drawn water and never moves a coastline (§5.3). It is anchored to the region's finest-cell lattice rather than the crust, so overlapping regions draw different bumps at one point; only one region is drawn at a time (M4 plan ruling R1, a departure from §5.2's crust-space lattice for detail relief only).
- **Plants and boulders.** Era- and climate-right plants (trees, shrubs, ground plants, cacti, clubmosses and the Carboniferous kinds) and boulders are placed on a lattice anchored to the era frame, so overlapping regions agree, and seated on the drawn ground. Distant trees thin by distance with a dithered fade (never a disc or a tile edge). The web draws a lighter tier with its own ranges, caps and a 1.5 ms per-frame placement budget.
- **Depth prepass** *(M4 Task 13c, ruling R13-4)*: the region camera runs a depth prepass with the plants as its only occupants, so foliage shades each pixel once. It costs a fixed 0.4–1.0 ms at sparse sites and saves 1.7–7.5 ms in dense canopy (Amazon, 20–100 m); the owner kept it, to be judged on the shown-window benches *(owner, 2026-11-30, ruling R13c-5)*.
- **Noise and render-scale ladder** *(owner, 2026-11-30, M4 Task 13d)*: when the frame misses its budget the terrain's paint noise simplifies first, then the 3D scene's resolution drops in 0.05 steps to a floor of 0.5. The scaled scene is stretched to the window by a second camera, with the UI at full resolution. Both are keyed on the frame budget. On the web the noise starts simplifying below 28 fps *(owner, 2026-11-30)*. The HUD shows "Simplified noise" and "Render scale NN%", with "(pinned)" when `--noise=` or `--render-scale=` fixes them.
- **Voxel tier: rock on top only** *(owner, 2026-12-08, ruling V-R1; [plan](../plans/2026-12-08-voxel-rock.md))*. Real 3D rock within 256 m of the fly where the height field can't show it: sea stacks, sea and desert arches, overhangs, ledges and karst pinnacles, 3–40 m across, placed by the era's coast, biome, ice, slope and rock exposure (karst only inside an invented carbonate province). The rock stands on the ground or the seabed and may lean over it; nothing is carved. No caves, tunnels or ways into volcanoes, so the fly's floor stays the drawn ground and the CDLOD terrain gets no clip or blend band. Each feature is a signed distance meshed alone on the CPU by surface nets (async natively, time-boxed on the web), drawn with the boulders' scatter material with a dithered fade from 192 m to 256 m and no shadows, and collided against through the same signed distance. Plants keep off rock. Reefs and the seafloor wait for underwater (ruling V-R3). The owner's `voxel_surface_nets.wesl` stays a reference, needed only if the CPU route misses the web budget. Carving would reopen the plan.

### 7.4 Street: chosen sites only

- A street site hangs off the region that holds it (§5.1): it is entered from the region's close-up detail (§11.2), with no level between them.
- Ground is CDLOD, flattened and graded along streets and block footprints.
- Buildings are assembled by a deterministic grammar or WFC generator from **modular kits** (wall bays, windows, cornices, roofs, doors, street furniture). Each kit is specific to a **culture and era**: a Uruk mud-brick kit, a Roman insula kit, and so on. Shared mesh and material handles enable automatic batching.
- **Discrete LOD** per kit piece through `VisibilityRange` with dithered transitions.
- **Distant blocks:** each is merged into one simplified mesh on a background task, coloured with vertex colours or a small shared palette rather than baked atlases *(call)*, and swapped in with `VisibilityRange`, so a distant block costs one draw.
- **Interiors:** chosen buildings have interiors that stay hidden until the creature approaches a **window or door opening**, revealed through portal or line-of-sight checks.
- **Landmarks** (e.g. a ziggurat, a pyramid) can be hand-made glTF assets with offline `meshoptimizer` LODs. Large landmarks outside chosen sites are features of natural worlds (§12.3).

### 7.5 Water surface

- A water plane at the era's sea level, with painterly Fresnel, depth tint and shoreline foam.
- Lakes and rivers come from the generator's hydrology *(builder; can start with sea level only)*. **Built in the rivers and lakes milestone, with open items** (`docs/superpowers/specs/2026-11-25-rivers-and-lakes-design.md`, plan `docs/superpowers/plans/2026-11-25-rivers-and-lakes.md`; the open items are listed under §14):
  - A continental pass per era routes runoff over a cube lattice (about 10 km for the last 0.2 Myr, 51 km deeper) into rivers by discharge and lakes at their own levels. Today's lakes come from a present-day lake map (Natural Earth) with a hand-made, cited level table for the big deep lakes whose bed ETOPO holds (the Caspian, Baikal, the Great Lakes). Today's major river courses (Natural Earth) are burnt into the routing in every era with today's terrain.
  - Each region refines the rivers on its own terrain: relaxed into real valleys, meandering on flats, carved at hydraulic width and depth, with tributaries joining down their own valleys. Rapids get clustered boulders and white water. Overlapping regions agree bit for bit, with two exceptions: where the boulder cap's guard fires a region keeps a prefix of its rocks, which its neighbour may not (it never fires in the bench regions; it logs a warning), and rocks are left out of the band where the inner field blends into the apron, which lies in a different place in each region (by design).
  - The water draws at the era's sea level, at each lake's own level and along each river's surface, from one packed water texture per field.
  - **Climate source:** runoff and evaporation come from Beyer, Krapp & Manica 2020 (annual mean temperature BIO1 and precipitation BIO12; figshare article 12293345, CC BY 4.0), read by HTTP range requests and baked at 1° for every Beyer age up to 26 ka and every 10 kyr from 30 to 120 ka: 35 grids, about 2.5 MB. Ages past 120 ka use the deep biome zonal rule *(rivers and lakes design §4.1)*. Köppen still drives the region's biome look.
  - Land runoff uses a Turc–Pike exponent of 2 outside the tropics. In warm tropical climates it rises to 6 as annual temperature approaches 25 °C and latitude approaches the equatorial belt (within 10°). The calibrated modern pass gives 3,262 m³/s at Aswan, 1.18× the published mean.
  - On flowing reaches, local heat sets gross evaporation and aridity raises it by up to 25% before rainfall is deducted. Channels lose net open-water evaporation over their hydraulic surface area. Flat, rainy reaches also evaporate water on connected low land. Inundation contracts as flow recedes. Flow can decrease between lakes and end at a dry receiver. Modern-terrain coastlines use Natural Earth land spans. The present-day lake map uses matched HydroLAKES elevations, cited table levels and ETOPO estimates for unmatched footprints.
  - On modern terrain the Volga, Nile, Lena, Mississippi and Ganges share flow and contributing area at surveyed delta heads. Each arm gains tributary inflow and pays its own reach losses. Only the present-day Ganges receives the regulated Farakka diversion. Earlier modern-terrain snapshots use the natural Bhagirathi offtake at Giria.
  - A reality check (`docs/testing/rivers/reality-check.md`) compares the present-day pass with a 1′ reference over the Indus and the Amazon, eight lakes and 22 river outlets.

### 7.6 Underwater

- Carried over from the draft: Beer–Lambert depth absorption and animated caustics on terrain, voxels and buildings below the water surface.
- When the camera is underwater, switch to dense underwater fog, colour grading and drifting particles.

### 7.7 Volcanoes

The [volcano milestone](../plans/2026-12-07-volcanoes.md) expands the original 51 sites to 99 groups. Regional terrain restores summits and craters lost at 60″ resolution. Dated states compose nested calderas, vent chains, lava-flow footprints, sector collapses and shoreline changes. Deposit age controls ground colour and ecological recovery. Settlements, fields and farm animals avoid buried ground and deposits younger than 30 years.

Caption an eruption at the first eligible stop only when its effect remains visible in the landscape there. Regional plumes and lava-lake glow require activity in at least six years of the decade centred on the stop, or of the preceding decade at Present *(owner, 2026-12-08)*. Use steady effects with drift and identify schematic reconstructions for playtest review (owner rulings V1–V4, 2026-12-07).

## 8. World generator and data pipeline

### 8.1 Data sources (candidates; the builder verifies licences and fitness)

| Need | Candidate |
|---|---|
| Present-day elevation and bathymetry | ETOPO 2022 or GEBCO grid |
| Past elevation, 0–540 Ma | PALEOMAP PaleoDEMs (Scotese & Wright), 1°, 5 Myr intervals |
| Plate polygons and rotations | PALEOMAP plate model via GPlates / pyGPlates (**must match the PaleoDEMs**) |
| Ice sheets and sea level, last ~26 ka | ICE-6G_C or similar |
| Past climate and biome | Quaternary: CHELSA-TraCE21k or PaleoClim. Deep time: PALEOMAP climate-belt reconstructions. *(Rivers and lakes: runoff uses Beyer et al. 2020, BIO1 and BIO12 baked at 1° up to 120 ka; see §7.5.)* |
| Present-day land cover | ESA WorldCover or MODIS land cover |
| Past human land use and **population density**, ~10 ka to present | HYDE 3.x (cropland, pasture, population) |
| Watercraft by region and era | A hand-authored **maritime presence table** (waters, era range, vessel types) compiled from the literature and cross-checked with the CSV (builder compiles; owner reviews) |
| Human presence before ~10 ka | A coarse hand-authored map of known human range per era, from the archaeological literature (builder compiles) |
| Volcanoes: positions, heights, forms, eruptions | Smithsonian Global Volcanism Program, *Volcanoes of the World*, plus a cited paper per dated shape change (§7.7) |
| Reservoirs and dams, with dates | GRanD (Global Reservoir and Dam database) (§12.3) |
| Long landmark paths (the Great Wall) | OpenStreetMap (ODbL), if its terms fit the release (§12.3) |

Licences: free distribution allows non-commercial-only terms. Every attribution requirement goes on the credits screen.

### 8.2 Offline preprocessing tool

A separate Rust (or Python + pyGPlates) tool in the repo converts the raw data into compact game assets: source-frame globe grids, plate-fixed footprints, plate rotations and validity, coarse global elevation / biome / ice / sea-level grids per snapshot, and present-day elevation tiles. The outputs are `.ktx2` or compact binary.

- **Desktop:** ships everything bundled.
- **Web:** ships the globe and the coarse grids, and streams present-day elevation tiles as static files from a CDN (no server logic). Hosting is the builder's call.

### 8.3 Noise: one source of truth

The draft paired `fastnoise-lite` on the CPU with a different hash noise on the GPU, which can never match. Instead, implement **one** small noise family twice, in Rust and in WESL, from a single spec, with **golden-value tests** asserting the two agree within an epsilon. The CPU copy serves height queries for creature collision avoidance and object placement. Exact bit-for-bit equality isn't required: a flyer only needs approximate agreement *(call)*.

## 9. Art direction: painterly naturalism

- Real landforms and biome colours from data. Era-aware palettes (§6.3).
- Soft ramped diffuse with hue-shifted shadows, brush-like triplanar noise breaking up surfaces, soft silhouettes on vegetation.
- Gradient skies with painted clouds. Atmospheric perspective tinted per era and biome.
- Light tilt-shift during zoom-and-swap transitions only *(call)*. *(Dropped in M3 Task 11 when the cloud pass was over budget, then restored at the owner's request on 2026-11-25; see the M3 plan's rulings.)*
- Optional painterly post-process (e.g. a cheap Kuwahara-style filter) only if it fits the web frame budget *(builder)*.

## 10. Cultural data (owner's CSV)

The source is `Chronology of global human civilizations - Sheet1.csv`. Columns are regions, rows are years, and cells are cultures, events or technologies. Import it into a data asset with these fixes:

- **Explicit dating convention.** Keep the owner's CSV as the source. During import, use a reviewed mapping to assign each dated row an explicit `approx_bp`, `bce`, or `ce` convention. Store the original value and convention alongside the normalized game age. In the current sheet, every row in the descending run (70,000 down to 1) is BCE and every row in the ascending run (100 to 960) is CE, so the first `100` is 100 BCE and the second is 100 CE *(owner, 2026-12-02)*. The importer keeps `approx_bp` for rows added later. Resolve ambiguous rows with the owner before using them.
- Convert CE year `n` to game age `2026 - n`, BCE year `n` to `2026 + n - 1`, and approximate BP `n` to `n + 76`. The BCE/CE calculation accounts for the absence of a calendar year zero. Reject zero-year BCE/CE values and leave entries later than the fixed game reference year out of the slider until the reference or import policy changes *(call)*.
- Sort by normalized age after import. Skip the empty `11,000` row. Manteños Guancavilcas starts in 850 CE (1,176 game years) *(owner, 2026-12-02)*. Test an approximate BP row and the 1 BCE / 1 CE boundary.
- **Entry kinds** *(owner, 2026-12-02)*: a dated civilization entry is its start date. A collapse ends the most recent civilization in its region column. A conquest is admixture: it neither starts nor ends a civilization. Events and technologies are captioned but start nothing. The M5 plan (D2) lists the kinds and their caption wording.
- **Corrections.** The owner made the sheet by hand and asked for clear errors to be corrected when spotted *(owner, 2026-12-02)*. Each correction is logged with its source in `data/culture/CORRECTIONS.md`. On 2026-12-02 that moved the Makah to North America (owner-confirmed), fixed nine dates and five spellings, and moved seven contested dates to their usual dates at the owner's request. A caption may name a smaller region than its column (the Minoans over the Aegean, not all of Europe). The CSV is the owner's own compilation with no separate licence.
- Map region names to geographic polygons. "Frangistan" is Europe.
- **Known gaps:** on 2026-12-02 the owner asked for the sheet to be extended. It gained columns for Southeast Asia, Japan and Korea, Australia, Oceania, Arabia, East Africa, Central Asia, the Arctic, and Amazonia and the Caribbean, entries for Southern Africa and deep prehistory, and more entries in the existing columns, each logged with a source in `data/culture/CORRECTIONS.md`. Still missing: northern Eurasia, and anything after 960 CE. The code must cope with missing data.

**Uses:**
1. **Captions.** A faint line (e.g. *"Natufians · Levant · began 12,000 BCE"*, or on arriving at a stop, *"Harappan civilization · Indus Valley · for 350 years, since 2610 BCE"*) fades in when you enter a matching region and era, then fades out. Show dates using their source convention.
2. **Arrival captions** at the extra snapshots (§6.1).
3. **Candidates for chosen city sites** (§12).

## 11. Navigation and creature

### 11.1 Creature and camera

- One small winged creature, **hummingbird or dragonfly scale (5–10 cm)**, cruising about 1–20 m above the ground in a region's close-up detail (§7.3) and in street worlds. It fits through windows. It flies in air and swims underwater (it tucks its wings and changes how it moves). Exact design is an art task *(call)*.
- **This scale sets the detail budget:** finest ground detail around 0.25–0.5 m, grass as painterly clumps or cards rather than individual blades, collision radius around 0.1 m, and a camera near plane to match. The builder sizes the CDLOD spacing, voxel size and vegetation density from these numbers.
- Third-person chase camera, slightly behind and above, so the world fills the frame *(call)*.
- Flight speed scales with level so every level feels quick to cross *(call)*.
- **Controls** *(call)*: keyboard and mouse, plus gamepad. Steer, climb and descend, boost. The slider is on screen and also bound to keys or shoulder buttons.
- **Collision avoidance:** the creature never clips through terrain or buildings. On the globe and in region worlds it uses CPU height queries from the generator (the drawn ground, detail relief included). Against trunks and boulders in a region, and against buildings in street worlds, it uses a hand-rolled swept sphere against the colliders of instances within ~50 m, inside the fly's own step, not avian3d shape casts *(owner, 2026-11-27, M4 design §8 A3)*. There is no full-world collider, and nothing is simulated physically beyond movement and drag.
- **Low flight** *(M4)*: the fly's clearance is 0.5 m above the drawn ground (`FLY_CLEARANCE_M`; navigation's own floors stay at 150 m as `NAV_FLOOR_M`), and its minimum speed is 2 m/s. Below about 30 m it eases to its true size, with the chase camera about 1 m behind it at grass height. The camera keeps clear of trunks and boulders by a swept spring arm, and foliage between camera and fly dithers out.
- **Obstacles bounce** *(owner, 2026-11-28, M4 design §8 A6)*: flown into a trunk or boulder the fly bounces off instead of stopping, once per push; glancing touches slide. Each bounce sends a `FlyBumped` event for the sound milestone; M4 plays no sound.
- **Fast descent** *(owner, 2026-11-29, "boost plus existing descend key")*: `Shift` with a descend key multiplies the descent by the boost, in a region and on the globe. A hop's return from 60 km now takes about 4.6 s instead of about 15 s.

### 11.2 Zoom-and-swap

Moving between levels uses altitude, with no menu *(call)*:
- **Down:** descending below the globe's dive altitude centres a region under the creature. When entering a region from the continuously timed globe, snap to the region's target snapshot before resolving its location (§5.2). The creature passes through a cloud: it gathers as the creature descends, the swap happens on a frame where the cloud is fully opaque, and the region emerges below it. **There is no region ↔ local transition** *(owner, 2026-11-27, M4 approach B)*: descending within a region simply reaches its close-up detail (§7.3), down to 0.5 m above the ground, with no cloud and no swap. *(Owner, 2026-11-24, M3: replaces the zoom and crossfade.)* The globe's relief flattens as the creature descends, so the land just above the cloud matches the region below it.
- **One world at a time:** below the cloud only the region is drawn. The globe is not visible past the region's edge *(owner, 2026-11-24, M3: this drops the earlier rule that the parent stays visible beyond the child)*.
- **Street worlds:** chosen sites are softly marked in the region's close-up detail (a gentle glow or landmark silhouette, no UI icon *(call)*). Descending into one enters the street world.
- **Up:** climbing through a world's ceiling (a region's cloud base), or pressing `Backspace`, reverses the dive through the cloud and returns to the parent at the matching geographic spot and heading.
- **Sideways and edges:** as the creature nears a region's border heading outward, the neighbouring region is preloaded. At the border the creature is lifted gently to about 60 km into cloud cover, the swap to the neighbour happens inside it, and the creature eases back down to its height above the ground. *(Owner, 2026-11-24, M3: replaces going up through the parent and back down, and the soft boundary that nudged the creature upward and out.)*
- **Loading:** the region or neighbour generates during the transition. If it isn't ready, the creature holds inside the opaque cloud, still moving gently, never a loading screen or a frozen view *(call)*. A hold of more than 1.5 s (a dive, a snapshot change or a hop) shows one centred line in the "Descending..." caption's style, "Reconstructing the world as it was 21 thousand years ago…", with the age formatted as the slider formats it; it never shows on a quick dive, and there is no spinner or progress bar *(owner, 2026-11-28, M4 design §8 A7)*. A hop keeps its date, so its line reads "Charting the land ahead…" instead, and it shows from 1 s in place of "Descending...", since a hop descends nowhere (the owner, 2026-12-14). On a phone the first descent holds long enough to look hung, so a smaller line under the centred one says what the region is at, in order, with a percentage where the step can be counted: "Measuring the continents… 42%", "Letting the rain fall…", "Shaping the ground… 40%" (the owner, 2026-12-24). The hold's picture (hourglass, time glass, faucet) lies over the cloud and under the fly, and the faucet's overflow falls on to the foot of the view (the owner, 2026-12-24). A dive's hourglass is the time step's, with the world the dive descends into as a turning globe in both bulbs, and the fly circles it, turning back after each circle (the owner, 2026-12-25). Late water's picture has no fly at first (the owner, 2026-12-25); once the lake is full its block of land turns a quarter round, to bring the side it spills over to the front, and a nymph comes out of the water, goes over the edge, becomes a dragonfly in the air and flies figures of eight round the two streams (the owner, 2026-12-25). A launch that resumes a flight saved in a region swings the view round to the saved place and descends to it over the globe while the region loads (about 4 s native, 8 s web, the rest within 1 s once the region is in), with the caption "Descending to your previous location…"; the region swaps in only under the opaque cloud, with the fly at its saved place (the owner, 2026-12-14).

## 12. Chosen city sites

The initial candidates come from the CSV: Göbekli Tepe (~9400 BCE), Çatalhöyük (~7000 BCE), Jericho, Uruk (~3300 BCE), Harappa / Mohenjo-daro (~2600 BCE), Giza (~2490 BCE), Caral, Rome (~100 CE), Teotihuacán (~150 CE), Tang Chang'an (~618 CE), Cahokia (~1000 CE), Venice (from the 9th century CE, with its canals and lagoon) *(owner, 2026-12-08)*, plus one present-day city.

The owner picks the final list and the first site at milestone 6. Until then, nothing depends on it.

**Site layouts** are generated (grammar or WFC) around hand-placed landmarks and the main axes recorded by archaeology (for example, a site's main avenue), stored per site. They are not full archaeological reconstructions *(call)*. Each site is a (location, era range, kit) entry in a data file, so adding sites doesn't need code changes. A site hangs off the region that holds it (§5.1), entered from the region's close-up detail (§11.2).

### 12.1 Generated small settlements

Beyond the chosen cities, natural worlds contain **generated settlements wherever people plausibly lived in that era**.

- **Where:** population density and land use for the era (HYDE, ~10 ka to present) set how likely settlement is and how big. Before ~10 ka, the human-range map allows only small, sparse camps. Placement within a cell favours plausible spots: near fresh water, on gentle slopes, above flood level, on farmland or coast. Where the archaeological record locates sites, they stand where they stood, sized from their excavated area, starting with the Harappan towns *(owner, 2026-12-02; M5 plan, O15)*. Elsewhere the exact spots are generated, so they're plausible rather than archaeologically real *(call)*. They are seeded on an era-frame cube-face lattice, like plants, rather than from crust position: within 12 ka the two frames differ by under a kilometre, and the shared lattice is what lets overlapping regions agree on houses and trees (M5 plan, D7). Before ~10 ka, an owner-reviewed table of arrival dates by landmass stands in for the human-range map.
- **What:** size follows the era and density: hunter-gatherer camps (shelters, hearth smoke), then hamlets, villages, and market towns up to a few hundred buildings. Anything bigger is a chosen city. Fields, paths and tracks connect them to the land-use layer.
- **How they look:** built from **vernacular kits** chosen by region, era and climate (mud brick, timber, stone, thatch, hide, reed, and so on), with the CSV's region columns supplying the cultural region. These are parametric kits generated from a small set of forms and materials, not hand-modelled per culture *(call)*. They're simpler than chosen-city kits and use the same batching and distant-block merging.
- **Textures:** building materials use tiling textures generated in code, like the meshes, with no image files *(owner, 2026-12-02; M5 plan, O16)*.
- **Where they live in the tree:** settlements are **features of the region's close-up detail (§7.3), not separate street worlds**. At 5–10 cm scale the creature can already fly between houses inside a region. They have **no interiors** *(call)*. If the owner later wants to enter a particular town, it can be promoted to a chosen site.
- **The era rule still holds:** no settlements where or when the data says nobody lived, and no towns before farming.

### 12.2 Ships and boats

Watercraft appear on rivers, lakes, coasts and seas **only where and when the historical record supports them**, so the anti-goal on confidently wrong facts applies.

- **Data:** a hand-authored maritime presence table lists waters (polygons or sea lanes), an era range and allowed vessel types. Illustrative entries: Nile reed boats and early plank boats from ~4000 BCE, Mesopotamian river craft, Bronze Age Mediterranean galleys, Indian Ocean dhows, Austronesian and Polynesian voyaging canoes (rolling out across the Pacific roughly 1500 BCE to 1200 CE), Norse longships ~800–1100 CE, Chinese junks, European sailing ships from ~1500, steamships from ~1850, modern cargo ships and ferries. The table is data, so the owner can extend or correct it without code changes.
- **Density:** follows settlement density and nearby chosen sites (§12.1, §12). Harbours and river towns get boats moored and under way; open sea lanes get occasional distant sails. No watercraft before the record supports them, and **no visible crew** (people stay non-visible, §2) *(call)*.
- **Motion:** ships move slowly along generated routes between settlements or along the sea lanes. Position is a deterministic function of route and clock time, so nothing is saved *(call)*. They sit on the painterly water with simple bobbing, wakes and sail sway.
- **Where they appear:** a region's close-up detail (§7.3) and street worlds show ships as full models near the creature. Seen from high over a region, they may show only as distant sails or wakes near coasts *(call; the builder decides whether it's worth it at 300 km scale)*.
- **Models:** generated **parametric vessel kits** (hull form, length, sail rig, oars, colours) per vessel type, plus CC0 meshes where they fit, with discrete LODs and the usual batching.
- **Creature:** ships get simple kinematic colliders only near the creature, so it flies around masts and sails, never through them.

### 12.3 Landmarks

Large human-made features stand in natural worlds at the stops where they stood: the pyramids of Giza and the Sphinx, the Great Wall of China, Stonehenge, the Easter Island moai, Mount Rushmore, the Leshan and Bamiyan Buddhas, and major dams with their reservoirs (Hoover, Aswan, Three Gorges) *(owner, 2026-12-03)*. The [M6 landmark catalog](../plans/2026-12-03-volcanoes-and-landmarks.md#23-m6-landmark-catalog) ranks all 127 entries by implementation priority and labels each by category. All three tiers are in scope (64 entries approved 2026-12-03 and 63 added 2026-12-06, ranked together 2026-12-07). Like settlements, they are features of the region's close-up detail, not street worlds. A cited landmark table gives each one's location and dated stages (built, altered, ruined, destroyed, moved, restored), so the Bamiyan Buddhas are gone today and the moai lie toppled in 1929. Every large reservoir (GRanD, over about 100 km²) becomes a lake from its filling date *(owner, 2026-12-03)*. Check dated stages at 1526, 1776, 1929, 1991 and Present. Any change to the stop list requires explicit owner approval *(2026-12-06)*. Sculpted figures use openly licensed scans where they exist *(owner, 2026-12-03)*. Canals are drawn where they were in use at each stop: navigation canals from a cited table, irrigation canals generated where farmland was irrigated, and city canals placed by chosen sites *(owner, 2026-12-05)*. Close-up detail is tiered by rank, captions give the name and the stage shown, and the fly can enter open-air spaces and, after all 127 stand, a few great domed interiors *(owner, 2026-12-08)*. Part of M6; scope, dates, the full list and rulings in `docs/superpowers/plans/2026-12-03-volcanoes-and-landmarks.md`. The build plan is `docs/superpowers/plans/2026-12-08-landmarks.md`.

## 13. Sound

- Ambient soundscapes by biome and era (wind, water, insects, birds, city murmur), mixed according to altitude and the creature's surroundings.
- Fauna sounds respect the era: no birds before ~150 Ma, no city sounds before cities. Sound is the only way animals and people are present (§2).
- **Music over the globe** *(owner, 2026-12-22)*: an original orchestral score, "Deep Time", a heady waltz of about a minute and a half, plays while the fly is over the globe and fades away once a descent meets the cloud. It is kept as a MIDI file and performed by the game as it plays, on short CC0 recordings of single notes. The ambient sound's switch (`N`, `--ambient`) governs it too.
- **Music of the years** *(owner, 2026-12-22)*: when the time slider is changed over the globe, a piece for the years it shows takes over from "Deep Time", which has the present, where the game opens, and the ages before people. There are 22, of about half a minute, each going round: longer ranges going back to the first people, 315,000 years ago (seven before 1800), then shorter ones that follow popular music, from a string quartet through ragtime, swing, rock'n'roll and disco to one for each decade since 1970. A piece starts once the slider has rested in its years for a moment. The tunes are original. The same switch governs them.
- **Music in the clouds** *(owner, 2026-12-22)*: a very short piece plays while the fly is stuck in the clouds, on a descent, in a hop between regions or in a time jump, on the same switch. Back to 3000 BCE each part of the world has its own (South Asia four, Latin America five, the Inuit one), and the Americas others before European settlement; from there back to 315,000 years ago one simpler piece is used everywhere; before that, one whose instruments are simulated animals. The tunes are original, in each region's manner rather than its actual songs, and an instrument with no CC0 recording is played by its nearest relative. A cloud of a second or so stays silent. A flight taken up again has the piece of the place it returns to all through its descent, "Descending to your previous location…".
- **Music while the web page loads** *(owner, 2026-12-22)*: the globe's waltz once more, played first by the simulated animals, then by the first people's instruments, then by the modern orchestra, which goes round until the game is ready. Browsers allow no sound before a click or a tap, so the loading screen offers "Tap for music". It is a recording, softer than the game's music, on the same switch.
- **Sound effects throughout** *(owner, 2026-12-13, sound plan D1–D7)*: animals call when they notice the fly, machines (trains, trams, ropeways, aircraft, ships) sound as they pass, geysers and volcanoes erupt audibly, and the fly's bumps tock, click or knock. Recordings for animals, machines, geysers and places; sounds made in code for wind, water, rumble, bumps and the UI. CC0 or public domain, CC BY only where nothing CC0 fits (credited); never NC, ND, SA or terms that forbid sharing the raw files. No wing hum for the fly, no music for now (superseded for the globe and the clouds on 2026-12-22, above), light UI touches (dive whoosh, a tick at each slider stop, a shutter on F12). Extinct animals make closed-mouth booms, hisses and honks, not film roars. Sound is on at 70% to start; `M` mutes and `-`/`=` step the volume, remembered. `N` turns just the ambient beds off and on, remembered too, with `--ambient=on|off` for one launch *(owner, 2026-12-15)*. Sound files load when needed (fetched on the web, never in the wasm), about 15 MB in all.

## 14. Suggested build order

The [pre-M5 owner checks](../../testing/pre-m5.md) cover the remaining acceptance work on one build.
Linux/Vulkan on hardware was to gate M5; on 2026-12-02 the owner ruled that nothing waits for it for now, and M5's close-out decides whether it gates the close. Chrome WebGPU is the supported browser. Safari and iPhone
are best effort and can open the web app regardless of browser identity.

1. **Globe + slider (built):** plate-piece sphere, continuous drift, ice and sea level, painterly sky. Proves the data pipeline end to end.
2. **Region worlds (built):** world generator, CDLOD fixes, painterly terrain, water, era vegetation palette.
3. **Zoom-and-swap (built):** globe ↔ region and region ↔ region (M3). Region ↔ local moved to the local-worlds milestone, since local worlds didn't exist before it *(builder's call, proposed in the M3 design §1.1 item 8; the owner did not object)*; M4 then dropped local worlds, so there is no region ↔ local transition (§5.1, §11.2).
   - Then **lakes and rivers** at region scale, from the generator's hydrology (§7.5): a milestone of their own between M3 and M4 *(owner, 2026-11-24)*. **Built, with open items** (2026-11-27; `docs/testing/rivers/`):
     - Rank 8 courses and cited hand additions are baked. The Indus bar passes with eight named, endpoint-specific exceptions. The 24 gauges, 22 outlets and surveyed delta splits are checked on the modern pass. The Indus has five gauges with 2× targets against natural flows, plus an informative Kotri row. The four upstream stations run at 0.18–0.26× because the 1° climate grid's precipitation is too low there (M5 Task 1a). The Indus delta stays one arm, because no source gives a pre-barrage split among its creeks.
     - Chrome WebGPU (2026-11-27, the owner's run of `385bdfc` in Chrome 158): region bench and journey bench **PASS**; the continental pass 2.1–3.8 s per era (target ≤ 5 s); the deep eras' `sample` step runs past the 6 ms step goal (up to 17 ms, 39 ms at start-up), a follow-up.
     - The white-water look ships as it is *(owner, 2026-11-27: "Ship, tune later")*; the lacier wakes and the slow tint have captures for owner review.
     - The native hop-memory gate (+64 MiB) now judges a hop against the flight before it *(owner, 2026-11-27: "Fix the hop-memory baseline")*. At the final HEAD hop memory passes in every run (worst +32.6, +30.5 and +41.5 MiB; a first hop the old baseline read at +68.9 MiB now reads −253.9). One of the two judged journey runs failed its Andes flight (uncapped p95 16.81 ms against 16.67), which a third run did not repeat; the owner's call.

     Visual review after the river fixes uses the matched-camera captures and checks listed in `docs/testing/rivers/manual-checks.md` (the Andes valley steps, Sri Lanka's short rivers, the Volga's single-channel delta, Baikal's shore patches, Mega-Chad's speckled shore).
     Closed before this pass: the Andes water slivers, Phoenix hook, Sichuan pit, Kanto beach bands,
     Panama and Grand Canyon dashes, river bouncing and the 250 Ma plate gaps. The narrower Phoenix
     corner and the look of the Sichuan bend remain in the review.
4. **Close-up ground and vegetation (M4):** the region's own close-up detail replaces local worlds *(owner, 2026-11-27, approach B; §5.1, §7.3)*. Underwater follows M5, then the voxel tier (owner decision D0, 2026-12-01). **Built, with open items** (2026-11-30; `docs/testing/m4/`):
   - Built: CDLOD to 0.29 m quads, detail relief and close-range colour, era- and climate-right plants and boulders (ice-age Europe reads tundra or steppe), riparian ribbons, a 0.5 m fly with bounce-and-slide, a swept chase camera and a true-size dragonfly, a low-flight bench, and the depth prepass.
   - Added by the owner during the build: bounce off obstacles (2026-11-28), the centred "Reconstructing the world as it was ..." line during long cloud holds (2026-11-28), a faster hop return and `Shift` fast descent (2026-11-29), and, on 2026-11-30, a dynamic render scale on one ladder with the terrain-noise simplification, embedded UI fonts (Atkinson Hyperlegible Next and Mono, and Source Serif 4 as "Time Fly Serif", for glyph coverage) and a web noise simplification below 28 fps.
   - Open: the Amazon canopy at 20–100 m runs at 0.70–0.90 render scale on the M4 to hold 16.67 ms (0.80–0.85 at 40 m and 100 m in Task 14's re-measure; offscreen, display-paced; the prepass's fixed 0.4–1.0 ms at sparse sites is the executor's ruling R13c-3, awaiting the owner); the Sonoran dunes stay over budget at full noise; the native hop-memory gate and the journey memory cycles are judged on the owner's shown-window bench (ruling R13c-5, with a fallback of dropping the prepass's depth copy); the Chrome WebGPU run and the owner's visual pass (`docs/testing/m4/manual-checks.md`) are the owner's.
   - Tree pop-in was fixed in #29. The final Chrome low-flight run checks tree placement on the web tier.
5. **Captions, settlements and ships (M5):** one milestone in four phases *(owner, 2026-12-02)*: chronology, stops and captions; land use and the Indus slice; settlements worldwide; maritime coverage ([M5 plan](../plans/2026-12-02-milestone-5.md)). **Built, with open items** (2026-12-09; `docs/testing/m5/`, rulings in `docs/testing/m5/rulings-for-review.md`):
   - Built: the CSV import and chronology, 27 cultural stops between 1 and 12 ka plus 1526, 1776, 1857, 1929 and 1991 CE (1857 added by the owner 2026-12-13), and captions that name only cultures the settlements still depict (the ICS epoch in deep time). HYDE 3.3 land use with the KK09 clearing floor, painted fields gathered round villages and, in dry lands, moved onto the flats by their rivers (HYDE's totals kept), crops and livestock. Documented sites (Harappan towns and city plans first) and generated settlements worldwide in 14 kit families, with clearings, raised platforms in flood reach and generated textures (O16). The cited vessel table (23 hull types on 46 waters, 149 entries), each entry checked in CI against its era's water, and boats drawn along every stretch of their river and out through its estuary.
   - Added by the owner during the build: land and marine wildlife with stance-specific poses (2026-12-05 onward), farms, crops and livestock, and the KK09 floor.
   - **Volcanoes**, planned as a milestone of its own before M6 *(owner, 2026-12-03)*, were built alongside M5: a cited table of 99 dated site groups, terrain edits by era state, plumes, lava lakes, sulfur glow and eruption captions (§7.7; rulings V1–V4).
   - **[Airports and local air traffic](../plans/2026-12-06-airports.md)** were built too: dated fields for 1929, 1991 and Present, a field-wide multi-runway scheduler and 47 real aircraft types. M6 reuses their dated footprints, grading and clearance through the works index.
   - The voxel tier's **rock on top** (sea stacks, arches, overhangs, ledges, karst towers; owner ruling V-R1, 2026-12-08) is built; underwater remains.
   - Open: the owner's end-of-M5 playtest (Checkpoint C, every kit family), the Chrome WebGPU run, the owner's reviews of the coverage table, historical mappings and maritime entries, and the final benches. New Orleans 1926 fails its benches (reported only, R47); the Delaware's tidal reach and the Thames barge at 1526 draw short.
6. **Chosen sites and landmarks:** the first street site (one kit, distant blocks, interiors), then more sites. Large landmarks in natural worlds, with dated stages, canals, reclaimed land and dams with their reservoirs (§12.3) *(owner, 2026-12-03)*.
7. **Sound and polish.**

## 15. Verification (each milestone)

- `cargo check --target wasm32-unknown-unknown` and the native build pass. Verify rendering natively on Metal and in Chrome WebGPU on the development Mac, and on Vulkan using CI-built x86-64 Linux packages (.deb and Flatpak) that the owner runs manually on a test-only Linux machine. Record the adapter and backend used.
- No mesh shaders, `MeshletMesh`, `std::thread` in core loops, or 64-bit atomics.
- The generator is deterministic (same inputs, same outputs), and overlap checks distinguish exact samples, bounded ecology differences and window-dependent edges (§5.2).
- The Rust and WESL noise golden tests pass.
- No cracks or T-junctions between CDLOD rings. Voxel rock sits on the drawn ground with no float or gap (there is no voxel–terrain blend edge, ruling V-R1).
- Collider count stays bounded no matter how big the world is (M4: the swept test sees only instances within ~50 m, under a cap, in the densest forest).
- Performance targets *(call)*: 60 fps at 1440p on a mid-range desktop GPU; 30+ fps (aiming for 60) in Chrome WebGPU on an M1-class laptop. The desktop target is measured on the Linux machine. Browser numbers from the development Mac (Apple M4) are provisional against the M1-class reference.
- Low flight joins verification *(M4)*: the region bench gains a low-flight path (a skim at 2–20 m through boreal forest, rainforest, hot desert, alpine scree, a Carboniferous swamp and ice-age Europe), run native, with the owner's native shown-window run (hidden windows read wrong footprints and run uncapped), and in Chrome, with the existing frame-time and memory gates; the high-flight benches must not regress. Frame times that sit at the display's pace are judged by the GPU median. The bench and tour reports record the noise state and render scale (`--noise=full|simple`, `--render-scale=`). CPU and GPU ground agree to within float rounding at the finest LOD, and overlapping regions grow identical plants. The embedded UI fonts have a glyph-coverage test, so no label draws a missing-glyph box.
- Crash flow: a forced panic and a forced abort each lead to the next-run notice pointing at the right log, on native and (panic only) on the web.
- For the globe milestone, verify the full bake. Record cold-load time to the first interactive globe frame, transferred bytes, decoded texture bytes, peak client memory, and frame times during a full-range scrub.

## 16. Left to the builder

- The exact Bevy 0.20 integration route for the CDLOD pipeline (custom render pipeline vs. another route), provided lighting matches across levels.
- Noise family and lattice scheme; erosion and hydrology detail.
- Plate mesh tessellation and the visual treatment of ocean-filled boundaries within the §7.1 lookup and overlap rules.
- Data hosting for the web; preprocessing tool language.
- Painterly post-process, if any.
- Distribution channels and hosting for the free release.
- Module layout. Suggested plugins: `WorldTreePlugin` (levels, zoom-and-swap), `TimePlugin` (slider, snapshots), `GlobePlugin`, `TerrainCdlodPlugin`, `VoxelDetailPlugin`, `StreetSitePlugin`, `SettlementPlugin`, `ShipsPlugin`, `WaterPlugin`, `CreaturePlugin`, `CulturePlugin` (chronology and captions), `AmbiencePlugin`. Order them with explicit `SystemSet`s. Module boundaries follow the bounded contexts in §19.

## 17. Content sourcing

There's no dedicated artist or audio designer, so content is **mostly generated, supplemented by CC0 libraries**:

- **Generated:** terrain, era vegetation (procedural plant meshes or cards from a small set of parametric species per vegetation era), building-kit variation, site layouts, painterly materials (noise-driven, so few textures are needed), and the sky.
- **CC0 libraries:** base meshes for kit pieces and landmarks where they fit, ambient sound recordings (wind, water, insects, birds), and any texture detail. Each asset is recorded in a manifest with its source and licence, even under CC0.
- **Hand-made by the builder:** the creature (simple, stylised, animated procedurally rather than with keyframes where possible) and the first site's kit.
- The plan should keep each era's vegetation set and each site's kit small, then grow them. Painterly naturalism is what makes a small content set acceptable.

## 18. Leaving room for ambient fauna (later version)

Ambient fauna is deferred, not dropped. To keep adding it cheap later:

- The generator exposes **habitat queries**: biome, era, water depth, vegetation density and settlement proximity at any crust position. Fauna spawning will need the same inputs.
- The era- and biome-aware **fauna tables used for ambient sound** (§13) are structured so they can later become spawn tables (species, habitat, era range, group size).
- Leave a reserved `AmbientLifePlugin` slot in the plugin and `SystemSet` ordering, and reserve draw-call and frame-time headroom (about 10–15%, *(call)*) in the performance budget.

## 19. Architecture: functional core, imperative shell, domains

**Functional core, imperative shell.** Domain logic lives in pure functions over immutable values. The same inputs give the same outputs, with no I/O, clocks, globals or unseeded randomness. This matches the world model: a world is already a function (§5.2). The shell owns everything with effects: Bevy systems, asset loading, GPU resources, input, files and logging.

A shell system follows *gather → decide → apply*: read components and resources, call a pure function, write the result. Any branch that changes what the player sees belongs in the pure function, where a unit test can reach it. Shaders are pure functions of their bound data. Logic that must agree between CPU and GPU (footprint acceptance, sea level, endpoint selection) keeps a CPU reference in the core, and tests compare the two.

This stops where it stops paying. Render pipelines, mesh upload and per-frame GPU plumbing are shell code by nature; don't wrap them in domain abstractions.

**Bounded contexts** *(call)*. Each top-level module of the core is a context. "May use" is the rule `tools/dev/check-architecture.py` enforces on production imports; "shared" is the shared kernel (`geo`, `deep_time`), and `region` is the shared kernel of a region world. Rows are in dependency order. The table is generated from the checker's `CONTEXTS` and `OWNS` (`--write-context-table`), and CI fails when the two drift.

<!-- contexts: generated from tools/dev/check-architecture.py, do not edit by hand -->
| Context | Owns | May use |
|---|---|---|
| `cell_map` | fast hash maps keyed by grid cells and other whole numbers | – |
| `deep_time` | game age (`YearsBp`), slider scale, snapshots, reference year, labels | – |
| `ease` | smooth steps from 0 to 1 | – |
| `geo` | geographic and render frames | – |
| `hash` | the hashes that place and vary things | – |
| `lookup` | the limit on what one lookup may examine | – |
| `render_scale` | the region view's dynamic render scale controller | – |
| `sha256` | naming a bake revision | – |
| `surface` | the timeline of frames, the bridge, sea level, frame selection | – |
| `table_read` | reading a shipped table: its fields, its packed rows and why it was refused | – |
| `work` | cooperative checkpoints for budgeted computation | – |
| `cube` | the cube-map convention | geo |
| `heavens` | the polar nights: where they fall, the auroras' ovals, the stars and constellations of a date | deep_time, geo |
| `packed` | the large data tables: verified and published together before play | sha256 |
| `ranges` | hand-kept geographic ranges from `data/ecology` | deep_time, table_read |
| `geodynamics` | plates, rotations, footprints, crust positions, the resolver | cube, geo |
| `formats` | readers for the bake's binary formats | geodynamics |
| `globe` | globe sampling: rotations, endpoints, the visible surface | cube, formats, geo, geodynamics, surface |
| `region` | the shared kernel of a region world: frame, grid, coarse field, tiles, noise, biome | shared, cube, ease, formats, geodynamics, globe, packed, surface, table_read |
| `aviation` | dated landing areas and movement windows | shared, packed, region |
| `falls` | the great waterfalls: surveyed ground, rivers and falling water, by date | shared, packed, region, table_read |
| `hydrology` | the continental water pass: routing, rivers, lakes | shared, cube, formats, lookup, packed, region, surface, table_read, work |
| `landmarks` | large human-made features, their dated stages, footprints and typed model params | shared, hash, packed, region, table_read |
| `transport` | dated railways, streetcars, cable railways and ropeways: when each runs, its rolling stock | shared, cell_map, ease, packed, region, sha256 |
| `water` | what those who swim meet: depth and room, the kind of water, sight and daylight in it, the bed | ease, region |
| `city_ground` | the surveyed ground of hilly cities | falls, packed, region, table_read |
| `culture` | the chronology, the regions it captions and the captions' wording | shared, falls, globe, hydrology, landmarks, packed, region |
| `terrain` | region terrain geometry, detail relief and the drawn ground | ease, geo, hydrology, region |
| `works` | the ground built works take in a region: airport strips, landmarks and rail track | shared, aviation, cell_map, hydrology, landmarks, lookup, packed, region, transport |
| `landuse` | population, cropland, grazing and built-up shares; arrival; field crops | shared, culture, formats, packed, ranges, region, table_read |
| `shore_walk` | the walk of an animal down the bank into the water and back | region, terrain |
| `spatial` | the shared settlement and plant lattice | cube, geo, region, terrain |
| `maritime` | watercraft, their routes, sea life and sea ice | shared, ease, hash, hydrology, landmarks, packed, region, shore_walk, spatial, table_read, terrain, work |
| `settlement` | where people lived at an age and what they built | shared, cell_map, culture, hydrology, landmarks, landuse, lookup, maritime, packed, ranges, region, spatial, table_read, terrain, work, works |
| `voxel` | the voxel tier's rock features: where they stand, their shapes and meshes | shared, hydrology, region, settlement, spatial, terrain |
| `flight` | altitudes, cloud density, the chase camera, fly speed, the landing mark, position and compass | shared, ease, globe, region, voxel, water |
| `vegetation` | what grows where and when, cultivated plants included | shared, cube, ease, hydrology, landuse, maritime, packed, ranges, region, settlement, spatial, terrain, voxel, water |
| `fauna` | which land animal turns up at a place and date | shared, ease, hash, ranges, region, table_read, terrain, vegetation, water |
| `discoveries` | what there is to find, when it counts as seen, the record of sightings and its tally | shared, aviation, falls, fauna, landmarks, maritime, region, settlement, transport, voxel |
<!-- /contexts -->

Outside the core:

| Context | Owns | Lives in |
|---|---|---|
| Application decisions | navigation phases and holds, region request replay | `timefly_flow` |
| Data ingestion | translating external datasets into the game's terms | bake tool |
| Presentation | meshes, materials, UI, cameras, input; the shell's layers are in ARCHITECTURE.md | game crate (shell) |
| Diagnostics | logging, tracing, crash reports | game crate (generic subdomain, §20) |

The bake tool is the **anti-corruption layer**. Source quirks (PALEOMAP plate numbering, netCDF axis order, ICE-6G_C percentages, source BP timestamps) are normalized there. The domain retains a PaleoDEM's source reconstruction age for rendering. The calendar also converts game ages to conventional BP for geological epoch labels. Dataset-specific date conversion stays in the bake.

**Value objects.** Use a newtype wherever two quantities share a representation but must never mix: stable plate ID vs dense plate index, geographic vs render-frame direction. Elsewhere use unit suffixes (`_myr`, `_m`, `_km`).

**Aggregates** have validating constructors, so the shell only ever holds valid ones: the crust model (rotations and footprints with consistent indices) and the timeline (ordered frames, a bridge, a sea-level curve). A failed validation is a load error, never a panic. Built-in tables are the exception: they are part of the build, not input, so a malformed one panics on first use. Each has a test that parses it, so a bad table fails CI, never a player's session. Small ones the binary embeds with `include_str!` and parses once, in a `LazyLock`. The large ones are *fetched tables* (`data/fetched_tables.txt`): the build pins each one's size and SHA-256, and the shell loads the whole set before the game starts (`tables::native::prepare` on the desktop, `tables::load_tables` in the browser), checks every table against its pin and publishes the set once (`packed::TableBatch::publish`). That published set is the core's one ambient global, a write-once `OnceLock` in `packed.rs`, and it is sound for the same reason an embedded table is: it is fixed for the build before any core code runs, so core functions stay pure functions of their inputs and the build. Core code reads a table through `packed_bytes!`/`packed_text!`; a table missing from a complete set is a bug, and panics. Loading can fail (a download, a stale deploy), so it returns a structured `TablesError` that names the table and what the player sees, and both loaders are instrumented (§20).

**Domain events** (time changed, load state changed, frame selection changed, and later dives and world swaps) are Bevy messages. Registering one also registers its logger (§20).

**Ubiquitous language.** Code uses these terms exactly:
- **Game age:** years before 2026 CE.
- **Timeline age:** where a frame sits on the slider. **Source reconstruction age:** the age the source data was reconstructed for. The two can differ.
- **Snapshot:** a standard stop on the slider. **Frame:** one baked source image at a timeline age.
- **Bridge:** the transition from the recent (ICE-6G_C) globe to the deep-time globe.
- **Plate ID:** the source model's stable plate number. **Plate index:** a dense index inside one bake.
- **Crust position:** plate ID plus plate-fixed latitude/longitude. **Era-fixed position:** snapshot age plus geographic latitude/longitude, used where no crust is tracked.
- **Footprint:** where a plate exists, per cell, with valid age intervals. **Rotation circuit:** the chain of rotations that places a plate; it can be missing.
- **Ocean shell:** the sphere drawn under plate pieces to fill gaps.
- **Level / world / dive:** a tier of the world tree, one generated instance of it, and the zoom-and-swap descent.

## 20. Diagnostics and crash reporting

The goal is to debug a problem from what the session recorded, without reproducing it.

**Tracing as an aspect.** Instrumentation sits at seams, not scattered through function bodies *(call)*:
- On native builds Bevy's `trace` feature wraps every system and schedule in a span. Web builds omit these per-frame spans to limit browser memory use.
- Shell boundaries (asset loaders, file I/O, GPU resource creation, plugin setup) carry `#[instrument]` attributes that record identifying fields and log returned errors.
- Registering a domain event or a state also registers a generic logger for it, so every time change, load-state transition and frame selection is logged without per-site code.
- The core gets attributes only on coarse entry points (parsers, aggregate constructors, the resolver). It never instruments per-sample functions and has no log statements in function bodies.
- The bake tool applies a `@traced` decorator to every public function, and a test enforces coverage.

**Where records go:**
- The console (terminal or browser console).
- A per-session log file on native, in the platform's log location: macOS `~/Library/Logs/Time Fly`, Linux `$XDG_STATE_HOME/time-fly/logs` (default `~/.local/state/time-fly/logs`), Windows `%LOCALAPPDATA%\Time Fly\logs`. Keep the last 10 sessions.
- An in-memory **flight recorder** of the most recent detailed events. It goes into the crash report on a panic and into the session log at the first error (later errors add only the events since, and the file stops at 20 MB). On the web it is saved to browser storage every few seconds and when the page hides.

**Crash detection.** Each session records its build, platform, adapter and status, and holds a lock while it runs. A clean exit marks it clean. At the next launch, a session still marked running whose lock is free has crashed or been killed. Panics, aborts, driver crashes, out-of-memory kills and power loss all look the same from there, so the notice says the game "didn't close normally". A panic also writes a crash report: message, location, backtrace, build, last known game state and recent events.

**The notice.** The next run tells the player where the log is and asks them to send it to the developer. Buttons show the file (native) or download it (web), open the report page, or dismiss. The notice appears once per crash. If the crash came before the first frame, native builds show a system dialog before the renderer starts and the web shows an HTML overlay, so a broken GPU path can't hide the notice.

**Privacy.** Nothing is uploaded. Logs replace the home directory with `~` and contain no user names or host names, and the notice says what the log contains. The report page is the repository's issue tracker *(call; the owner can change it)*.
