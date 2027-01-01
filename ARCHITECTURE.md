# Architecture

The crates, and what each one uses. Blue crates run on the Bevy engine; green ones are pure code
with no Bevy app or systems, which tests run without the engine; gray is data and tools. A solid
arrow runs from a crate to one it uses. A direct use has no arrow where the arrows already lead
there, or where `geom` and `texgen` say who uses them. Dotted arrows are data. Names drop the
`timefly_` prefix. Update this diagram when a crate is added, moved or removed, or starts to use
another.

```mermaid
flowchart TB
    subgraph game["The game: crates on the Bevy engine"]
        app["<b>timefly</b><br/>puts the plugins together; sailing ships, moving animals, voxel rock"]
        bench["<b>bench</b><br/>speed tests, offscreen captures"]
        underwater["<b>underwater</b><br/>sea bed, wrecks, nymph mode"]
        transport["<b>transport</b><br/>subway, airfields, airships, ropeways, tanks"]
        landforms["<b>landforms</b><br/>volcanoes, geysers, waterfalls"]
        ui["<b>ui</b><br/>time slider, captions, readouts"]
        plants["<b>plants</b><br/>trees, grass and crops near the fly"]
        scene["<b>settlement_scene</b><br/>streams towns, crowds, open homes"]
        shell["<b>shell</b><br/>globe, terrain, water, input, navigation, sound"]
        materials["<b>materials</b><br/>shader materials"]
    end

    subgraph pure["Pure crates"]
        wildlife["<b>wildlife</b><br/>animal models and where they stand"]
        undermodels["<b>underwater_models</b><br/>sea animals, bed growth, wrecks"]
        plantmodels["<b>plant_models</b><br/>trees, flowers, crops, fruit, beach things"]
        homes["<b>homes</b><br/>rooms behind open windows"]
        ships["<b>ships</b><br/>boat models, their crews and landings"]
        worker["<b>worker</b><br/>web only: makes regions off the page"]
        landmarks["<b>landmarks</b><br/>14 crates of builders on landmarks_kit"]
        railways["<b>railways</b><br/>tracks, bridges, train motion"]
        flow["<b>flow</b><br/>which region loads; each navigation step"]
        settlement["<b>settlement</b><br/>buildings and roads, tile by tile"]
        worldgen["<b>worldgen</b><br/>turns real data into a 300 km region"]
        people["<b>people</b><br/>how people look, move and dress by date"]
        wording["<b>wording</b><br/>what signs, shops, books, papers and ads say"]
    end

    subgraph base["Foundations: use no other crate here"]
        core["<b>core</b><br/>the world as functions of place and date: plates, sea level, rivers, plants, towns, culture, boats, flight"]
        geom["<b>geom</b><br/>shared meshes, for every crate that builds models"]
        texgen["<b>texgen</b><br/>texture pixels, for towns, homes, boats and the shell"]
        score["<b>score</b><br/>music and sampler"]
    end

    core ~~~ geom
    core ~~~ texgen

    subgraph data["Where the data comes from"]
        sources["<b>Public datasets</b><br/>elevation, climate, plates, land use, maps"]
        bake["<b>Bake tools, in Python</b><br/>tools/bake, tools/bakers"]
        files["<b>Loaded as files</b><br/>globe, terrain, climate, streets, buildings, rail, large tables"]
        tables["<b>Compiled in</b><br/>small tables in data/"]
    end

    app --> bench & underwater & ui & transport & landforms
    bench & underwater --> plants
    underwater --> undermodels --> wildlife
    ships --> settlement
    ui & plants --> scene
    plants --> plantmodels --> people
    scene & transport & landforms --> shell
    scene ---> homes
    shell --> materials
    shell ---> landmarks & railways & flow & settlement & worldgen & score
    app ----> ships
    homes --> settlement
    ships ~~~ worker ~~~ homes
    worker ---> settlement & worldgen
    railways & settlement --> wording & people
    landmarks --> people
    wildlife & flow & worldgen & wording & people --> core

    sources -.-> bake
    bake -.-> files & tables
    files -.-> shell
    tables -.-> core

    classDef engine fill:#cfe3ff,stroke:#2f6fbf,color:#10233d
    classDef clean fill:#cdeccf,stroke:#2f8a3b,color:#10301a
    classDef plain fill:#e6e6e6,stroke:#7a7a7a,color:#222222
    class app,bench,underwater,transport,landforms,ui,plants,scene,shell,materials engine
    class wildlife,ships,undermodels,plantmodels,homes,worker,landmarks,railways,flow,settlement,worldgen,wording,people,core,geom,texgen,score clean
    class sources,bake,files,tables plain
```

What happens when the fly goes down into a region, in the same colours:

```mermaid
flowchart LR
    ask["<b>1. shell</b><br/>the fly descends; navigation asks for the region below"]
    pick["<b>2. flow</b><br/>decides which region request wins"]
    load["<b>3. shell</b><br/>loads that place's terrain, climate and land use"]
    make["<b>4. core, worldgen</b><br/>trace the age's rivers, then make the ground"]
    draw["<b>5. shell and the rest</b><br/>draw it as the cloud clears; stream towns and plants"]
    ask --> pick --> load --> make --> draw

    classDef engine fill:#cfe3ff,stroke:#2f6fbf,color:#10233d
    classDef clean fill:#cdeccf,stroke:#2f8a3b,color:#10301a
    class ask,load,draw engine
    class pick,make clean
```

This document is a map of the Time Fly codebase: what each part does, how data flows from the
source datasets to the screen, and where to look when you need to change something. It describes
the code as it is. The design intent and its history live in
[`docs/superpowers/specs/`](docs/superpowers/specs/) (start with
[`2026-11-21-time-fly-design.md`](docs/superpowers/specs/2026-11-21-time-fly-design.md)), and the
step-by-step plans for each milestone live in [`docs/superpowers/plans/`](docs/superpowers/plans/).
Module docs (`//!`) in the code cite those specs by section, for example "M3 design §7.1".

## The big picture

The main components are listed below.

1. **The bake tool** (`tools/bake`, Python) downloads pinned scientific datasets and converts them
   into compact binary assets under `crates/timefly/assets/data/`.
2. **`timefly_core`** (Rust) is the functional core: pure functions and validated values for deep
   time, plate tectonics, the paleo-surface timeline, the region kernel, rivers and lakes,
   vegetation, flight, and the people of the last 12,000 years: the chronology and its captions,
   land use, settlements and boats. It has no Bevy app, ECS, I/O or clocks. Its shared tables are fixed by the build.
   **`timefly_worldgen`** (Rust) is region generation: the one place that puts the core's
   contexts together into a region's grid (terrain, rivers and lakes, ecology, land use, built
   works), natively or time-sliced on the web, and the worker's wire format. It is pure like the
   core, and nothing in the core imports it, so an edit to generation rebuilds none of the core.
3. **`timefly_flow`** (Rust) decides which region request wins, how loading proceeds, how a
   saved flight returns to the world, and what navigation does each frame (`navigate::step_nav`).
   The game and headless replay share the decisions. It depends on `timefly_core` and
   `bevy_math` only, so its decisions build and test without Bevy.
4. **`timefly_geom`** (Rust) holds the shared procedural mesh primitives (flat, smooth and graded
   meshes, profiles, ovals, tapers) with no ECS or domain dependencies.
5. **`timefly_materials`** (Rust) holds the game's Bevy PBR and UI material structs, their
   `Material` / `MaterialExtension` / `UiMaterial` impls, and their `MaterialPlugin` /
   `UiMaterialPlugin` registrations, with no `timefly_*` domain dependencies. Keeping them in
   their own crate compiles and caches those Bevy generic monomorphizations outside `timefly`.
6. **`timefly_landmarks`** (Rust) is the thin facade and dispatcher over **`timefly_landmarks_kit`**
   (shared model types, primitive builders, surveyed-parts loader and world-site helpers) and fourteen
   landmark crates: six thematic (`timefly_landmarks_{castles,mines,sacred,art,engineering,civic}`)
   and eight regional
   (`timefly_landmarks_{frangistan,west_asia,central_asia,africa,south_asia,east_asia,southeast_asia,americas}`).
   The fourteen crates hold both the typed landmark generators and the `WorldSite` builders;
   `timefly_landmarks` dispatches from the core's typed params, seats each model on the drawn
   ground, re-exports shared APIs, and runs cross-crate tests. They use `timefly_geom`, `timefly_people` and Bevy's
   math, mesh and colour crates with no ECS (`tools/dev/check-architecture.py` holds them to that),
   so models build and test without the game; the shell spawns them. Splitting the crate keeps each
   `rustc` invocation well under the monolith's memory peak.
7. **`timefly_railways`** (Rust) holds pure railway geometry, tile decoding, bridge and approach
   fitting, urban beds, terrain cuts, cable-car paths, and train route/model/motion math. It
   depends only on `timefly_core`, `timefly_wording`, `timefly_people`, `timefly_geom`, `ruzstd`, and Bevy's math/mesh/transform crates
   with no ECS, audio, landmark, or settlement dependencies; the shell's `railways` module spawns
   meshes, streams `INDEX` tiles, and runs traffic.
8. **`timefly_wildlife`** (Rust) builds the animal models with their motions and decides what a
   shrub tile shows (`survey::decide`): which animals, where they stand on the drawn ground and
   what they feed at. Like the landmarks it uses `timefly_geom` and Bevy's math, mesh and colour
   crates with no ECS; the shell's `wildlife` module spawns, animates and sounds them, and gives it
   the plant meshes' leaf cards (`Land::leaves`). Its `roam` module walks the animals of the older
   stops: `Party` is a dinosaur going from plant to plant (`Wander`) or hunters round prey that
   keeps turning to face them (`Hunt`), played forward from a seed in short steps. Today a
   `Herd` grazes, looks up and follows its leader to fresh grass: Iceland's horses (`horses`), and
   the animals a survey stands together (`Party::group`), such as zebras (`zebras`), elephants and
   mammoths; one on its own, a tiger or a moose say, wanders. Camels march in single file
   (`Caravan`): the foremost lays a track that the others follow. Each kind has its pace and way of
   stepping (`paces`): cats, bears, hoofed animals, elephants, big birds, and the apes on their
   knuckles or fists; `kangaroo`s hop. `legs` builds their legs, and `on_foot` the cats and bears
   that also rest. Pythons and boas wind over the ground (`Slither`), each part of the body passing
   where the head went; `snakes` gives the body's joints and the skin that bends with them.
   Each foot stays where it is set down (`Gait`) and `limbs` bends the leg to reach it.
9. **`timefly_settlement`** (Rust) builds the settlements' buildings from the core's layouts
   (the form meshes, the kit families with their materials and finishes, the kit textures'
   texels) and lays out a settlement tile a step at a time (`tiles::TileJob`): its sites, the
   surveyed buildings and roads it reads from the survey packs, street frontages, suburban
   infill, factories, playgrounds, mapped roofs, golf courses and power lines. `tennis` works out the
   rallies on tennis courts and how the players move, as functions of time, and `baseball` the
   practice games on ball fields. `roads::grades::rides`
   notes where people ride bicycles as the lanes, paths and streets are drawn, the core's
   `transport::bikes` moves them there, and `cyclists` has how they pedal and dress. It has no ECS either; the shell's
   `settlement` module streams the tiles, loads the survey packs as assets, and draws the
   buildings and roads, packing the textures into GPU arrays. The texels come from **`timefly_texgen`**,
   plain procedural texture helpers (periodic noise, cells, mips, the natural ground textures)
   with no dependencies, which the shell's ground and plant textures share.
10. **`timefly_homes`** (Rust) makes the insides of people's homes: it finds the windows that the
   settlement shader paints on a building, cuts the open ones through its mesh, plans the rooms
   and stairs behind them from a stock of layouts, and furnishes and lights them for their place
   and year. It gives back meshes, the boxes the fly meets and the rooms it may be in. It has no
   ECS; the settlement scene's `homes` module opens the homes near the fly, draws them and its
   looking glasses. Those round the fire of a foragers' camp are made here too, dressed for their
   climate and date; the scene's `campfires` module lights the fires near the fly.
   Fires indoors are made without their flames (`flames`), which the scene moves
   (`homes/fires.rs`). Their light on a room flickers with them (`firelight.wesl`): the alpha of
   the room's vertices is how much of the light on them is steady (`light`).
11. **`timefly`** (Rust, Bevy 0.20) is the game: the imperative shell that loads the assets, runs
   the core's functions from Bevy systems, renders with WESL shaders, and handles input, UI and
   diagnostics. It builds natively and for the web (`wasm32-unknown-unknown`, once for WebGPU and once for WebGL2).
12. **`timefly_score`** (Rust) holds the game's music, MIDI files, and the sampler that performs
   it: the score's events, the orchestra's table, voices, the hall and the player that fades,
   rests and starts over. It has no Bevy and does not allocate while playing; the shell's
   `audio::music` loads the instruments' recordings and runs it on the audio thread.
13. **`timefly_worker`** (Rust, WebAssembly) schedules generation and water passes for the web,
   and between them places the settlement tiles of the regions it made. It depends only on the
   core, worldgen, the settlements and the JavaScript bindings. The game tests its engine
   natively using the same wire messages.
14. **`timefly_wording`** (Rust) holds the words that towns show and picks which of them a place and
   year has: shop names in each language and what the shops sell, street and highway signs, book
   covers, newspapers, and the ads of the game's companies. It has no engine and reads only the
   core, which keeps the rule for the language that a place's signs are in
   (`settlement::city::sign_language`) and never reads a word. New wording goes here, not in the
   core.
15. **`timefly_people`** (Rust) makes the game's people: how they look by place and year (skin, hair,
   glasses, hats, swimsuits, babies), their bodies and heads, and the poses of rowers, riders,
   bathers, caulkers and children on swings. It gives back meshes and has no ECS; the shell's
   `people` module paints them and turns their heads to the fly. A person's own trade, such as a
   bus driver's or a tennis player's, stays with the crate that places them.
16. **`timefly_transport`** and **`timefly_landforms`** (Rust, Bevy) are features that stand on the
   shell and that nothing but the game imports: the subway, airfields, airships, balloons,
   ropeways, escalators, military aircraft and tanks in the one, and volcanoes, geysers and
   waterfalls in the other. What the rest of the game must know of them is a resource in the
   shell that they fill in (`scene::obstacles::{SubwayObstacles, AirportObstacles}`,
   `application::view::Underground`). A new feature that only needs the shell goes in a crate like
   these, not in the shell. Their tests stand it on the shell's `terrain::testkit` ground.
17. **`timefly_ships`** (Rust) builds the boats' models from the core's vessel table: the kits that
   most are put together from (`kits`, `meshes`), the craft modelled whole (`fleet`, with a module
   for each kind), submarines, cruise ships, who works and rides in them, and the landings, ferry
   slips and piers they call at. It also tells how high a boat stands (`pose`) and which lanes the
   floes leave open (`ice`). It has no ECS; the game's `ships` module traces the routes, spawns the
   boats and moves and sounds them. A new vessel's model goes here.
18. **`timefly_underwater_models`** (Rust) does the same for what a nymph sees under the water:
   every swimmer (`animal_models`), what grows on the bed (`growth_models`), the famous wrecks,
   sunken towns and sculptures (`wrecks`), and what was lost in the canals (`finds`). `shading` is
   what the material makes a model do: wave, flap and glow. `timefly_underwater` puts them in the
   water and moves them.
19. **`timefly_plant_models`** (Rust) builds what `timefly_plants` places near the fly: every kind of
   plant at its levels of detail (`meshes`), the rows of the fields (`crops`), the plants with fruit
   low down, coconuts and flytraps, and the shells, pebbles, sandcastles and bathers' things of the
   beaches (`beach`). `look` holds what a vertex tells the plants' shader and that shader's steps in
   Rust, which `timefly_plants`' tests hold `plants.wesl` to. A new plant's model goes here.

```
data/sources.json ──timefly-fetch──▶ data/raw/ ──timefly-bake──▶ crates/timefly/assets/data/
                                                                   ├─ globe/    (frames, plates, rotations)
                                                                   ├─ tiles/    (present-day 5° tiles + overview)
                                                                   └─ climate/  (past climate grids, 0–120 ka)
                                                                            │
HYDE 3.3 (owner's machine) ──timefly-bake landuse──▶ crates/timefly/assets/landuse/ (committed)
data/culture/ (committed tables) ───────────────────────────────────────────┤
time-fly-data (pinned surveys) ── stream or install locally ────────────────┤
                                                                            │
                                         timefly (Bevy shell) ◀── loads ────┘
                                                  │ calls
                                                  ▼
                                         timefly_core + timefly_flow (pure logic)
                                         timefly_wording (what signs, shops and papers say)
                                         timefly_worldgen (region generation)
                                         timefly_geom (shared mesh primitives)
                                         timefly_people (what people look like, their poses)
                                         timefly_materials (Bevy PBR/UI materials and plugins)
                                         timefly_landmarks (landmark models)
                                         timefly_railways (railway geometry, tiles, routing, stock)
                                         timefly_wildlife (animal models and survey)
                                         timefly_ships (boat models)
                                         timefly_underwater_models (sea animals, bed growth, wrecks)
                                         timefly_plant_models (plants, crops, beach things)
                                         timefly_settlement (building kits, tile layout) + timefly_texgen
                                         timefly_homes (the insides of homes)
                                         timefly_score (the game's music)
```

## Repository layout

| Path | What it holds |
|---|---|
| `crates/timefly_core/` | The functional core library. |
| `crates/timefly_wording/` | The words of the towns' shops, signs, books, newspapers and ads, by language, place and year; pure, like the core. |
| `crates/timefly_worker/` | Web worker engine, request scheduling and transport bindings. |
| `crates/timefly_worldgen/` | Region generation: the generator, its passes, the native and time-sliced runs and the worker's wire format; pure, like the core. |
| `crates/timefly_flow/` | Pure application decisions and a JSON replay example. |
| `crates/timefly_geom/` | Shared procedural mesh primitives; no ECS and no domain dependencies. |
| `crates/timefly_people/` | The game's people as meshes: looks by place and year, bodies, poses, babies, bathers, caulkers and swings; no ECS. |
| `crates/timefly_materials/` | Bevy PBR/UI material types, shader handles, and `MaterialPlugin` / `UiMaterialPlugin` registrations; no `timefly_*` dependencies. |
| `crates/timefly_landmarks/` | Thin facade/dispatcher over the 14 landmark crates, drawn-ground seating, and cross-crate tests; no ECS. |
| `crates/timefly_landmarks_kit/` | Shared landmark model types, primitive builders, surveyed-parts loader and world-site helpers; no ECS. A helper that two landmark crates need goes here; `own_site!` gives a crate its own `Site`, and `test_models` (feature `test-support`) has the tests' questions of a model. |
| `crates/timefly_landmarks_{castles,mines,sacred,art,engineering,civic}/` | Thematic landmark builders — typed generators and `WorldSite` builders (castles/forts, mines/underground galleries, sacred monuments, art/rock art/parks, engineering/crossings/stations/locks/oil rigs, civic/cities/campuses); no ECS. |
| `crates/timefly_landmarks_{frangistan,west_asia,central_asia,africa,south_asia,east_asia,southeast_asia,americas}/` | Regional landmark builders — typed generators and `WorldSite` builders for sites not in a thematic crate; no ECS. |
| `crates/timefly_railways/` | Pure railway geometry, tile decoding, bridge/approach fitting, urban beds, cuts, cable paths, and train motion math; no ECS. |
| `crates/timefly_wildlife/` | The animal models, rosters and the shrub-tile survey; no ECS. |
| `crates/timefly_ships/` | The boats' models: kits, whole craft, submarines, cruise ships, crews and passengers, landings and piers; no ECS. |
| `crates/timefly_underwater_models/` | The models under the water: swimmers, bed growth, wrecks, sunken towns, sculptures and lost things; no ECS. |
| `crates/timefly_plant_models/` | The plants' models: every kind's meshes, crop rows, ground fruit, what the plant shader reads, and the beaches' small things; no ECS. |
| `crates/timefly_settlement/` | The settlements' building kits and tile layout (placement, survey, roads, frontages); no ECS. |
| `crates/timefly_homes/` | The insides of homes: room layouts, furniture by place and year, open windows and what is solid; no ECS. |
| `crates/timefly_texgen/` | Procedural texture texels (noise, cells, mips, natural ground textures); no dependencies. |
| `crates/timefly_score/` | The game's music (`data/deep_time.mid`, `data/ages/`, `data/clouds/`) and the sampler that plays it; no Bevy. |
| `crates/timefly/` | The game binary and library: assembly, `warmup`, `ships`, `voxel`, `wildlife`, `hydro_check`, shaders (`assets/shaders/*.wesl`), examples and integration tests. |
| `crates/timefly_shell/` | Core Bevy runtime shell shared by `timefly` and the plugin crates (terrain, region, globe, navigation, cameras, input, audio, diagnostics, landmarks, railways, water, sky). |
| `crates/timefly_settlement_scene/` | Settlement streaming, pools, crowds, markers, livestock, the homes the fly can enter and the campfires of foragers. |
| `crates/timefly_ui/` | In-game UI plugin suite (HUD, slider, key strip, minimap, captions, tally, credits, bug shots, share links). |
| `crates/timefly_plants/` | Region vegetation plugin (the plants' material, thinning, crowds, tiles, obstacles). |
| `crates/timefly_underwater/` | Underwater (nymph mode) plugin (bed, growth, shipwrecks, canals, submerged animals, fog). |
| `crates/timefly_transport/` | What carries people about, as plugins on the shell: the subway and its trains, airfields, airships, balloons, ropeways, escalators, military aircraft and tanks. |
| `crates/timefly_landforms/` | The land's moving parts, as plugins on the shell: volcanoes' plumes and lava, geysers, and the great waterfalls. |
| `crates/timefly_bench/` | Scrub, region, journey, and globe benchmarks plus offscreen capture. |
| `crates/timefly/assets/data/` | Baked data (git-ignored; produced by the bake tool). |
| `crates/timefly/assets/landuse/` | HYDE 3.3 land-use steps, baked on the owner's machine and committed (HYDE's host blocks automated downloads, ruling R21). |
| `crates/timefly/tests/assets/` | A tiny committed bake and fixture tiles that the tests run against. |
| `tools/bake/` | The Python bake tool (`timefly-fetch`, `timefly-bake`, `timefly-hydro-ref`), managed with `uv`. |
| `tools/bakers/` | Standalone Python baker, tracer, codec scripts and their tests (all decorated with `@traced`). |
| `tools/dev/` | Developer scripts: the `target/` disk guard, the real-data test lists, the browser shader check, screenshot helpers. |
| `tools/shader-check/` | The browser shader check's Node script, with its pinned `webgpu` package (`npm ci`). |
| `data/` | Dataset pins (`sources.json`), dataset documentation (`README.md`) and committed tables used by the game (`hydrology/`, and `culture/`: the chronology, culture regions, human arrival, documented sites, settlement kits and the vessel table). |
| [Survey manifests](data/README.md#survey-storage) | The game pins three commits of [Time Fly Data](https://github.com/adsouza/time-fly-data). Local copies of the packs under `crates/timefly/assets/` are ignored by Git. |
| `packaging/` | The web page (`web/index.html`), Linux and Mac packages and scripts for fetching surveys, checking railway tiles and staging assets. |
| `docs/` | Design specs and plans (`superpowers/`), test evidence and performance notes (`testing/`), and developer notes (`dev/`). |
| `.github/workflows/` | CI (`ci.yml`), the GitHub Pages deploy (`pages.yml`), Linux packages (`linux-package.yml`), the Mac download (`mac-package.yml`), newer map data for that (`map-data.yml`), the tests the two packages can run (`package-tests.yml`) and cache cleanup. |

## Principles that shape the code

These come from the design spec (§19 and §20) and are followed throughout:

- **Functional core, imperative shell.** Anything that decides what the player sees belongs in a
  pure function in `timefly_core`, another pure Rust crate or the shell, where a unit test can
  reach it. Shell systems follow *gather → decide → apply*: read components and resources, call a
  pure function, write the result. For example, navigation's decision is
  `timefly_flow::navigate::step_nav`, a pure function of one frame's inputs, and
  `navigation` is the shell around it.
  An opaque hop placement requests a throttle reset. The shell applies it to the input
  resources before placing the fly.
  Tile streaming uses the same pattern in stages. Plants and rocks share
  [the grid transition rules](crates/timefly_shell/src/scene/stream.rs). After collecting finished
  work, [the plant planner](crates/timefly_plants/src/plants/tiles/plan.rs) decides visibility,
  distance caps, pool refreshes, eviction and placement priority. The shell gathers settlement
  reservations one tile at a time so the budget check includes each lookup and the cost of
  starting earlier placements. [The rock planner](crates/timefly/src/voxel.rs) keeps finished
  tiles in a wider window than the one used for starting work.
  The core can cache immutable, build-pinned data:
  `hydrology::levels::shipped_lake_levels` parses the same shipped bytes once, independently
  of the clock, caller and order of queries.
- **Deterministic memos.** Apart from those `OnceLock`s, the core holds no locks, cells or
  leaked statics. A few memos may: each keeps answers that are pure functions of their key, so
  the cache never changes a result, and each is listed with its reason in `MEMOS` in
  `tools/dev/check-architecture.py` (the era's `EraMemo` and inlet bits, the past courses' lines for the last two eras, the coarse field's
  support nodes, the settlement style and kit cells, the cities' footprints and walls per region).
  City caches read only the shipped catalogue. Their keys include the region spec, both
  fields' dimensions and their ground revisions. Copies share a revision until a writer
  requests elevations, water, river geometry or ground features. Land-use paint and
  lossless river compaction preserve it. Each key keeps its token alive without retaining
  the terrain arrays. The tokens are absent from grid equality and the worker format.
  Region generation keeps fine heights in the era's `EraMemo`, so hydrology holds them
  without importing generation.
- **Time writes and HUD reads.** Runtime age changes go through `GlobeTimeWriter::set`,
  which updates the age and emits one `TimeChanged` in the same system call. Likewise every
  placement of the fly (a jump, not flight) goes through `FlyPlacer`, which records it in
  `FlyPlacements` in the same call, so the speed HUD skips the jump. Readers such
  as the slider use `GlobeTime` directly. A separate read model serves a different question:
  the speed HUD reads `MeasuredSpeeds`, derived from successive flight samples so that it
  shows actual motion during strafing, scrolling and automatic flight.
- **A world is a function.** Generation repeats for the same region spec, seed and
  source inputs, including the same fallback choices. Generated regions are never saved.
  Overlap depends on what is compared (design §5.2).
  - **Exact.** Compare the same direction, resolution and source level. Base terrain,
    continental keys and river samples agree bit for bit. Two independently projected
    regions generally have different texel centres.
  - **Bounded.** On aligned windows with the same water sources and paths, riparian
    and water-fade bytes agree within one quantization step. Roughness matches where
    the slope stencil fits both windows.
  - **Window dependent.** A lake outside one window, a one-sided slope at the edge,
    local farmland redistribution and the inner/apron rock exclusion band can change
    derived values. The rapids boulder cap can also truncate a region's list.
    [Overlap tests](crates/timefly_worldgen/src/generate/tests.rs) cover exact point
    samples and the limits of the ecology comparison.
- **One source of truth across CPU and GPU.** Logic that both the CPU and a shader need keeps a CPU
  reference in the core, and tests compare the two. Examples: `timefly_core::globe` mirrors
  `globe.wesl`, `region::noise` mirrors `noise.wesl` (pinned by golden tables in
  `crates/timefly_core/tests/fixtures/`), and `terrain::drawn_ground` is the CPU twin of the
  terrain's vertex stage so that what the fly collides with is what is drawn.
- **Validating aggregates.** The crust model and the timeline have validating constructors, so the
  shell only ever holds valid ones. A failed validation is a load error, never a panic.
- **The bake tool is the anti-corruption layer.** Source quirks (plate numbering, netCDF axis order,
  source BP timestamps) are normalized at the bake. The domain uses conventional BP for
  geological epoch labels. The game reads only the bake's own formats.
- **Units and newtypes.** Quantities that share a representation but must not mix get newtypes
  (for example `YearsBp`, plate ID versus plate index). Elsewhere names carry unit suffixes
  (`_m`, `_km`, `_myr`, `_s`). The globe world uses kilometres; region worlds use metres.
- **Diagnostics as an aspect.** Registering a domain event or state also registers its logger
  (`diagnostics::aspects`), so call sites don't log by hand. Navigation phase changes
  (`NavPhaseChanged`), region outcomes, slider drags (`SliderDragged`) and time changes (with
  their `TimeChangeCause`) all log this way. Asset loaders and file writes carry
  `#[instrument(err)]` at their seam (`storage::replace` for state and `storage::cache_file` for downloads). Each plugin's
  `build` has a named debug span with arguments skipped. These run once during setup,
  including on the web. Once the subscriber is installed, the flight recorder keeps the
  plugin name on entry so even a failure before the first event leaves a record. The
  diagnostics plugin itself starts before the subscriber is installed.
  The architecture check enforces setup spans and event registration. Every `Message` type registers through
  `DiagnosticsAppExt` unless `QUIET_MESSAGES` names it, every `AssetLoader::load` is
  instrumented, and file writes, file reads and downloads outside `storage`, diagnostics and
  the headless tools sit in an instrumented function (`FILE_WRITERS`, `FILE_READERS`).
  The region job and the terrain report through their own events (`region::job_events`:
  `RegionDataFallback`, `RegionJobProgress`, `RegionGenerationMetrics`; `terrain::events`),
  so the checker refuses a hand-written `info!`, `warn!` or `error!` there (`EVENT_LOGGED`);
  `debug!` traces stay.

## Ownership and dependency checks

- In the core, `spatial` owns deterministic lattice sampling and `deep_time` owns calendar
  conversion. Vegetation and settlements use the same spatial rules. Maritime owns shore
  geometry and hulls. Settlement decides how many berths a settlement supports.
- City fabric lives in `settlement::city`: footprints, fabric districts, walls, skylines, GHSL
  outlines, playgrounds, golf courses, surveyed ground and the Harappan plan. Every site can be a city
  district, so the city stays inside `settlement` rather than becoming a context of its own,
  but the rest of the core reaches it only through the names `city/mod.rs` re-exports
  (`claims`, `encloses`, `sites_in`, `layout` and a few types). The checker refuses a path
  into a city module from outside it (`CITY_DOOR`). The city reads the site model freely.
- `ranges` owns the hand-kept lat/lon boxes with dates that the tables in
  `data/ecology` are made of. The tables say where and when an animal, crop or herd lived;
  the code that reads them decides how often it turns up and where it stands.
- In the game, `application::placement` owns discontinuous moves and their counter.
  `application::position` projects the active flight for consumers including the HUD and
  resume saver. `session::snapshot` owns the sidecar format and restoration. The UI
  owns screenshot capture, downloads, shared links' clipboard and address, buttons and toasts.
  `session::own_place` starts the flight to the player's own place, which `geolocation`
  asks the browser for. The place has no `Debug`, so it cannot be logged by accident.
- Commands describe intent. Navigation requests a leave with `RegionLeaveRequested`.
  The region system queues `RegionLeft` after removing the active region and job.
  A failed generation carries its purpose and typed cause in `RegionGenerationFailed`.
  Consumers can respond without parsing log messages.
- `grid_load` checks bytes, hashes and timeouts. Climate and land use supply their shape
  checks, cache capacities and fallback rules. Each frame they release pending handles
  that no consumer polled. `work` shares slice timing, frame admission and cancellation
  on drop. Each job chooses its own budget and points where work can stop.
- `storage` shares native file replacement and browser storage access. Diagnostics choose
  tab storage when locks are unavailable. Resume uses local storage across launches.
  Storage, snapshot, manifest and globe failures keep typed causes until callers decide
  how to recover or display them.
- An error stays typed until something shows, logs or sends it. The core's table readers share
  `table_read::ReadError`: a `Fault` and the row it is in. The web worker sends its errors to
  the page as text, which the page keeps as `WorkerError::Reported`, beside the ways the link
  itself can fail. The checker refuses `Result<_, String>` in the pure crates, the worker and
  the shell's state and adapters.

### Layers in the game crate

`timefly` has three layers. Presentation may import state and use cases; state and use cases
may not import presentation. Asset loaders are adapters too. The table is generated from the
checker's lists (`--write-context-table`).

The state layer has an order of its own, bottom to top in the table: a module imports only the
ones before it, and the checker refuses the rest. `application` holds what the others share: the
flight state and its pure step (`application::flight`), the navigation state, the frame's system
sets (`application::schedule`), the placements and the HUD's read models. `region` is the region
job. `flight_input` turns the devices into intent, `fly_camera` and `globe_flight` fly it,
`navigation` moves the player between the worlds, and `session` saves and restores the flight.

<!-- layers: generated from tools/dev/check-architecture.py, do not edit by hand -->
| Layer | Modules |
|---|---|
| State and use cases | `clock`, `time`, `render_origin`, `application`, `region`, `flight_input`, `fly_camera`, `globe_flight`, `navigation`, `session` |
| Adapters | `asset_retry`, `data`, `device_tilt`, `discoveries`, `downloads`, `geolocation`, `grid_load`, `hydro`, `landuse`, `resume`, `settings`, `storage`, `updates`, `usage`, `web_startup`, `window_memory`, `work` |
| Presentation | `aerialways`, `airports`, `airships`, `art`, `audio`, `balloons`, `bathers`, `boulders`, `caulkers`, `cloud`, `clusters`, `creature`, `escalators`, `globe`, `gpu_table`, `idle_views`, `landmarks`, `night`, `people`, `plants`, `railways`, `scatter`, `scene`, `settlement`, `ships`, `signs`, `sky`, `spotting`, `subway`, `swings`, `tanks`, `terrain`, `textures`, `ui`, `ui_bridge`, `underwater`, `volcano`, `voxel`, `voxel_bridge`, `warmup`, `warplanes`, `water`, `waterfalls`, `webgl`, `wildlife`, `wildlife_bridge` |
| Support & tools | `args`, `bench`, `build_features`, `check_data`, `diagnostics`, `gpu`, `hydro_check`, `ridged_bake`, `tables`, `task_pools`, `world_consistency` |
<!-- /layers -->

The checker classifies every top-level Rust module. Its `LAYER_SEAMS` list allows
five state imports from presentation. Adapters have no presentation imports. Snapshot
capture reads render settings, input yields to UI focus, both cameras animate the
creature and long flight steps query scene obstacles. An unused exception fails CI.

`application::view` owns the contract between navigation and presentation. Terrain
publishes `DrawnRegion` after syncing its scene, including the camera, grid, LOD settings
and whether a staged upload still needs cloud cover. Navigation sees the previous frame
before synchronization. Flight, position and snapshot readers see the new one afterwards.
Plants publish `PlantReadiness` after streaming. Placement waits for the exact grid
whose obstacles it must clear. The same module owns the nearby obstacles, terrain
settings, camera markers, globe readiness and cloud density. A held camera is an input
to `step_nav`, so replay also checks frames where a restored shot suppresses an automatic
dive or climb.

Presentation imports must be acyclic. For example, audio reads the drawn settlement tiles
through a snapshot in `scene`. What several features share lives in `scene`, which imports no other presentation
module: the render layers, the region and globe suns, the region's light and air
(`sky_tint`, `region_look`), the shade floor, the shared noise shader and
fonts, the plants' view, tier ranges and mesh tag, the obstacle types the fly collides with
(`scene::obstacles`, with the moving `Body` and the animals' tail and peck motions), the
settlement tile grid and road decks, and the geyser clearings. The shader warm-up, which builds
every feature's pipeline, is a module of its own (`warmup`) that nothing imports. The benches drive the game from outside, so only `bench/` and the app's wiring (`lib.rs`,
`main.rs`, `args.rs`) may import `bench`.

A calendar year is a `deep_time::CalendarYear` everywhere outside the UI and the launch flags:
`YearsBp::year` makes one (the date floored, exact at the slider's stops), and a dated table
reads one, through `deep_time::chronology_year` where the table writes BCE years as negative
numbers with no year zero. A date with a fraction of a year, such as a border change or the
snapshot a region is built for, is a `deep_time::YearCe`, which `YearsBp::date` makes. In every
crate the checker refuses bare `i32` and `f64` year fields and parameters, bare `f64` ages, hand
rounding of `calendar_year()`, and sums with `PRESENT_YEAR_CE` outside `deep_time`. A constant that
says from or until when (`*_CE`, `*_FROM`, `*_SINCE`, `*_UNTIL`) has one of the three types too, so
that 1667 CE and 157 years ago can't be taken for each other. A date doesn't compare with a plain
number either: write `year >= YearCe(1950.0)`. The checker refuses `year.0 >= 1950.0`.

Shared state has one writer each. A resource that a second file writes is listed in the checker's
`WRITERS` with every file that writes it and the reason they may share it, or the check fails.
Otherwise a second writer goes through its owner's writer `SystemParam` (`GlobeTimeWriter`, `FlyPlacer`, `ThrottleControl`) or a
command message (`TimeSelectionRequested`: the slider picks a time, navigation decides whether it
queues or applies). The HUD reads read models (`FlyPlace`, `FlyMotion`, `MeasuredSpeeds`,
`NavigationNotices`), never the flight or navigation state. The rest of presentation reads where
the fly is through `application::flight::FlyEye` (a `FlySpot`), never `FlyState`; the checker
refuses `FlyState` in a presentation module outside its tests.

A system gathers what it needs from the ECS, hands it to a decide fn that tests reach without an
`App` (`timefly_wildlife::survey::decide`, `flight_input::decide_intent`, `pools::Tier::slot`,
`railways::advance`, `crops::plan_rows`, `birds::select_perches`, `plant_admission`, `rock_placements`), and applies what comes back. The checker counts each
system's own branches and refuses more than `FAT_SYSTEM_BRANCHES` (40); `FAT_SYSTEMS` lists the
scripted bench drivers, and only shrinks. Dated cutoffs the shell reads have one name in the core
(`deep_time::LAST_GLACIAL_MAXIMUM` for the recent stops, `fauna::is_cenozoic` and
`fauna::anchors_encounter` for which animals can appear).

The parts inside one module, or inside one crate, may import each other only in small knots. The
checker finds the largest import cycle in each and refuses more than `KNOT_LIMIT` (5) parts, or
more than the size `KNOTS` lists for the ones that were bigger when the rule came in. Those sizes
only shrink. A new part that would join a knot takes what it shares from a part below both.

Run `python3 tools/dev/check-architecture.py` to reproduce the CI boundary check. It
checks core dependencies, grouped imports, simple aliases, Bevy resource writers and the
diagnostics aspect (above). Even in approved memo files it flags direct uses of common
filesystem, network, environment, clock, random and console APIs in pure crates. The web worker
and the materials are held to the same, but for the worker's own state and clock (`WORKER_SHELL`).
It also refuses a link in this guide or a README of `data/` to a file that isn't there. Navigation draws nothing: it publishes `NavigationNotices`, and
`ui::notices` draws them, so `region` may not import `ui`.
It checks explicit mutable access, removal and constructor-based insertion. Resource
types inferred from variables, cross-file re-exports and macros still need review.
The time module owns both initial age selection and changes during play. Only the
latter emit `TimeChanged`.

## Region outcomes and replay

A `RegionRequested` writer gets a Bevy message ID. Wrap its numeric value in `RequestId`
to match the single terminal `RegionOutcome` for that command in the current world. The
result is shown, preloaded, rejected, cancelled or failed. A ready preload has finished its
request even if the player later discards it. A swap promotes its provenance with its grid.
Restoration waits for its own successful result and a flyable region. A rejection ends the
wait immediately. The 120-second deadline covers missing responses and stalled transitions.

`RegionProvenance` records the spec, timeline indices, available and missing terrain tiles,
overview use, climate bracket, land-use steps and hydrology age. Ages are in years before
present. A fallback identifies the reason an optional input was omitted. The provenance
describes the inputs supplied to generation, without retaining grid handles.

`session::snapshot::wire` owns the saved version and JSON fields. Its decoder reads
the version first. The v1 reader accepts earlier saves without noise or render scale.
`RestorePose::from` converts the saved record to live flight, region and camera state.
Keep migrations at this boundary so restore decisions remain independent of the file layout.

For a headless reproduction, insert `application::ReplayTrace::default()` into the app
before the scenario. Serialize `trace.events()` with `serde_json`. Capture stops at 16,384
events and `trace.truncated()` reports an incomplete recording. The trace includes request
arbitration, tile results, climate deadlines and region restoration. It omits rendered frames,
raw assets and player identifiers. Run the checked-in example from the repository root.

```sh
cargo run --locked -p timefly_flow --example replay < crates/timefly_flow/examples/recovery.json
```

## Generation contracts and performance

The dependency table in `tools/dev/check-architecture.py` (`CONTEXTS`) lists every core
module and the modules it may import, and the checker rejects any cycle among them and any
module missing from the table. `region` is the shared kernel of a region world: the frame, the
grid and its byte layouts, the coarse field over the real data, the tiles, the noise, the
biomes, the wind and the dated volcanic landforms. Feature contexts read it, and it imports none
of them. Culture owns captions and reads dated volcanic events. Geodynamics owns plates,
hydrology owns the continental water pass, land use owns historical interpolation, and
vegetation owns placement. Settlement and maritime own sites and water traffic respectively.
Flight consumes geographic and frame types. Fauna decides which land animal turns up where.
Only region generation, the `timefly_worldgen` crate, puts the contexts together, and nothing in
the core imports it. The
source check cannot resolve arbitrary macros or aliases. The checker's `OWNS` gives each context
a line, and the bounded-context table in spec §19 is generated from the two
(`--write-context-table`); the check fails when the spec's copy drifts.

`RegionPrep` steps the lattice and water stages. Both execution modes then join row blocks,
run the same `PostPass` state machine for each field, and finish with
`timefly_worldgen::generate::finalize_grid` (built-works grading, navigation canals and
recorded-city footprints). An ecology strip processes up to
16 rows. Land use follows in strips of 8 rows when data is available. Native workers check
cancellation between strips. The time-sliced runner checks its budget between strips.
`RegionGenerated.prep_ms` carries preparation times, post-pass times, output bytes and
slice overruns. The generation log also records terrain reuse, missing tiles and fallbacks.
Output bytes measure the completed grid. Peak process memory is outside this metric.
CI compares native and time-sliced grids and checks the existing slice time limit.

A new `GenerationContract` accompanies each generated region. It records the generator
version, manifest hashes, hydrology resolution, missing tiles and optional inputs used.
The region spec carries the seed, snapshot and field resolutions. Shots and saved flights
include the contract when the drawn region matches the active provenance. An older
sidecar without this field remains readable. On restore, a mismatch logs a warning.
Reproducing an old world still requires its matching build and data. Increment
`GENERATOR_VERSION` when generation intentionally changes for the same spec and data.

Frame slots belong to the globe manifest digest. Terrain tiles survive a manifest change
only if their file entries still match. The overview is checked independently. Climate,
land use and overview failures share retry classification and fallback diagnostics.

### Flight replay

Insert `application::simulation::SimulationTrace::default()` before the flight to capture
globe controls, local movement, sampled ground, nearby obstacles, navigation decisions
and slider holds. `first_divergence()` reruns each step with its recorded inputs and
returns the first mismatching index. Capture stops at an estimated 8 MiB of samples.
This in-memory trace complements the JSON request replay above. It does not retain
terrain grids or reproduce rendering. Navigation publishes a notice model that a
separate presentation system uses to update captions and fallback messages.

## The world model

The game has two levels:

- **The globe**: the whole planet at any age from the present back to 540 million years ago (Ma),
  drawn from the baked frames.
- **Regions**: a 300 km square of generated terrain (`REGION_SIZE_M`, 1025 × 1025 texels, about
  293 m each) surrounded by a coarser 2,400 km apron (`APRON_SIZE_M`). You fly into a region from
  the globe and can hop to a neighbouring region by flying off the edge.

Close up, a region is its own detail: Milestone 4 adds detail relief, plants and boulders down to
grass height in the region itself, with no separate "Local" level to swap to. Milestone 5 puts
people in it: farmland, settlements and boats at the ages they existed, and captions naming what
happened at the place below (see [People](#people-culture-land-use-settlements-and-boats)).

### Time

`timefly_core::deep_time` owns the game age (`YearsBp`, years before 2026 CE), the log-scaled slider
mapping, the 24 standard snapshots, the stop catalog (`StopCatalog`: the snapshots plus 27 cultural
stops between 1 ka and 12 ka, M5 D4, plus 1200, 1350, 1450, 1600, 1655, 1728, 1776, 1857, 1950 and 1991 CE) and the
age labels. The recent sequence is 1026, 1200, 1350, 1450, 1526, 1600, 1655, 1728, 1776, 1857, 1929, 1950, 1991 and
Present (1857 added 2026-12-13, 1950 on 2026-12-17, 1200, 1350 and 1450 on 2026-12-20, 1600, 1655 and 1728 on 2026-12-22). The slider shows a calendar year below the age through the most recent millennium. Changes to the stop list require
explicit owner approval.

The shell's `time` module holds the
current `GlobeTime` resource and steps through the catalog's stops with `[` and `]`. The game opens
at the stop nearest 12 ka (11,995 years ago, 9970 BCE).

`timefly_core::surface` turns an age into a `FrameSelection`:

- **`Recent`**: blend two ICE-6G_C frames (0 to 26 ka). Ice and sea level come from these.
- **`Deep`**: blend two PaleoDEM frames (from about 30 ka to 540 Ma), drawn as rigid plates.
- **`Bridge`**: crossfade from the last recent frame to the deep result between the two.

### Plates

`timefly_core::geodynamics` holds the rotation table (`.tfrot`) and plate footprints (`.tfplates`)
and resolves positions both ways: a crust position (plate ID plus plate-fixed latitude and longitude)
to an era-frame direction, and back. Coordinate frames and the cube-map convention, shared with the
bake tool, are in `geo` and `cube`.

### People: culture, land use, settlements and boats

Milestone 5 (plan: `docs/superpowers/plans/2026-12-02-milestone-5.md`, design sections D1–D8)
adds four contexts to the core. Each is pure and reads committed tables pinned by the build,
so a place and an age always give the same answer on every region that covers it.

- **Culture** (`timefly_core::culture`): the chronology (`data/culture/chronology.json`, baked by
  `timefly-bake chronology` from the owner's `civilizations.csv` and the reviewed `mapping.json`),
  the culture regions as spherical polygons (`regions.json`), which culture a place belongs to at
  an age (`attribution`), the geologic epoch at a deep-time age (`epochs`), and which caption
  shows and when (`captions::caption_step`, D5).
- **Land use** (`timefly_core::landuse`): HYDE 3.3's population density and cropland, grazing and
  built-up shares at a point and an age, bilinear within a step and linear between steps, with
  the KK09 clearing floor applied at bake time. Whether people lived there at all comes from the
  human arrival table (`landuse::arrival`, `human_arrival.json`), at every age. `landuse::parcels`
  lays out the field parcels, a CPU twin of the terrain shader's `fields_at`, so trees stay off
  farmed ground.
- **Settlements** (`timefly_core::settlement`): documented sites first (`data/culture/sites/`,
  baked by `timefly-bake sites`; the largest Harappan ones get a city plan, `settlement::city`),
  then an era-frame lattice of candidate sites gated by arrival, ground, water and population
  density. Each site uses its own tangent frame. A city's footprint also depends on
  terrain and water sampled from its region, so interpolation can affect the boundary. Each culture builds in a layout style
  (`styles`) and with a kit family (`coverage`, `data/culture/kits.json`). The reserved
  footprints (`SettlementField`) keep plants out of buildings, paths and fields.
- **Watercraft** (`timefly_core::maritime`): the cited vessel table (`maritime.json`): hull types
  with a speed and span of use, and entries putting a type on a river reach, a lake, a coast, a
  sea lane, a boating place or a ferry network for an era. `routes` builds and validates a river route on the era's river graph,
  `lanes` coasts, sea lanes and lake loops on the era's water, `drawn` the part a region draws,
  `motion` a boat's place, bob, roll and sway at a clock, and `harbours` where a settlement at
  water moors boats. A boating place (Venice) is canals of the canal table with courses over the
  open water beside them. `rounds` works out closed rounds through them that keep right and clear
  of the walls and of every other boat, a water bus's line with its stops, and berths; a boat's
  place on its round is a function of the clock. `ferries` sails a harbour's ferries
  on a timetable in which no two meet: those with one bow (New York's small ones, `ferries.json`) bow
  first to their berths and back off them, and double-enders (the Staten Island Ferry and the steam
  ferries of 1820 to 1950, `double_enders.json`) either end first in and out of their slips.
  `world_ferries.json` has both, in 39 more harbours and straits, and `river_cruises.json` a boat that lies
  along a quay, sails a round and comes back to it (the Steamboat Natchez). A submarine's draft is the depth of its keel with the periscope up, so its
  lanes keep to water that hides it.

### Nature, works and landforms

Later work in M5 and the start of M6 add more pure contexts on the same pattern: committed
tables and answers that depend only on the place and the age.

- **Fauna** (`timefly_core::fauna`): which land animal turns up at a place and date. Where and
  when each lived is in `data/ecology/animals.json`; the code keeps how often each turns up.
  The stops split into the Palaeozoic and dinosaur stops (`ancient`, which also says who hunted
  whom, by age and land), fossil Cenozoic
  assemblages from 50 Ma (`cenozoic`) and living animals in the last 21,000 years (`modern`).
  Fenced herds (`paddocks`, `paddocks.json`: Golden Gate Park's bison) keep places fixed on
  Earth; `timefly_settlement::paddocks` clears their meadow and builds the fence.
  Real penguin colonies (`colonies`) and the rare animals worth marking from the air
  (`sightings`) are fauna rules too. Marine wildlife (`maritime::wildlife`) seeds ocean encounters on the drawn water,
  near the camera for the pool and tile by tile ahead of it for the marks.
- **Discoveries** (`timefly_core::discoveries`): every kind of thing the player can find, made
  from the other tables (animals, vessels, aircraft, rolling stock, volcanoes, landmarks), how
  near counts as seen, where one encounter ends and the next begins, and the saved record with
  the tally made from it. The shell's `spotting` says what is in view, its `discoveries` keeps
  the record, and `ui::tally` shows it.
- **Crops and farms** (`landuse::crops`, `settlement::farms`): which crop a field grows
  (`data/ecology/crops.json`, with wheat standing in for the small grains), livestock by region
  (`livestock.json`), and the fields and tracks a farming settlement cultivates on its
  accessible side, laid out in site metres after water fitting. Troughs (`settlement::troughs`,
  `troughs.json`) stand in every stockyard and, before 1900, outside some buildings where horses
  carried people; `timefly_settlement::troughs` places both as street detail, and the shell stands
  animals at them. What goes on in a field (`settlement::farm_work`, `farm_machines.json`) follows
  from the field's key alone: a tractor or a combine at work, or bales, stooks or haycocks lying
  on it. So the crop rows (`timefly_plants`), which leave out what has been cut, and the machines
  (`settlement/farm_work.rs` in the settlement scene, models in
  `timefly_settlement::farm_machines`) agree without asking one another, but for how far a
  combine has got.
- **Wind** (`timefly_core::settlement::wind`, `data/industry/wind*`): the turbines and surviving
  windmills with a known place, for today and 1991 (`wind.bin`), the mills that villages had
  (`villages`) and the pumps out in the country (`pumps`), the last two worked out from the year and
  the place alone. `timefly_settlement::wind` stands them on a tile's ground and
  `wind_models` builds them; `settlement/wind.rs` in the settlement scene draws those near enough
  to see, whichever tile they came from, and turns them.
- **Power plants** (`timefly_core::landmarks::power_plants`, `data/landmarks/power_plants/`): every
  other kind of plant is a generic landmark, as the stadiums are, so it reserves its ground and grades
  its pad. `timefly_landmarks_engineering::power_plants` builds it from its kind and the rectangle
  that its ground leaves it. Its signs and its steam (`timefly_landmarks_kit::power`) are kept apart
  from its walls, and `landmarks/power_signs.rs` in the shell draws them.
- **Solar farms** (`timefly_core::settlement::solar`, `data/industry/solar*`): region generation files
  the plants' outlines with the surveyed land (`Cover::Solar`), over any other cover, so trees, crops,
  boulders and made-up villages keep off them. A triangle's code also holds its `Rows`: which way they
  run, how far apart, and of what. `solar_ground` in `terrain.wesl` paints the rows from that, and
  `timefly_settlement::solar` works out the same ones, a square at a time, to stand the panels, troughs
  and mirrors on them; `settlement/solar.rs` in the settlement scene builds the squares near the fly.
  They need no settlement tile. The towers of a region are all built when it opens.
  On some farms a flock grazes there (`timefly_settlement::solar_flock`); the sheep's wool is
  `timefly_settlement::fleece`, shells round the body that show the curls of one picture.
- **Power lines** (`timefly_core::settlement::power`, `data/power/`): the world's mapped lines in runs
  of up to 32 pylons, which stream as the survey layer `modern-power`. `timefly_settlement::power`
  stands a tile's pylons on its ground, high enough for their wires to clear it, and keeps trees and
  made-up houses from under them; every tile works out a pylon from its line alone, so two tiles
  that share a span agree. `pylons` builds the models and says where the wires hang.
  `settlement/power.rs` in the settlement scene draws those near the fly; its wires are ribbons
  that `wire.wesl` turns to the viewer and never draws thinner than a pixel, only fainter.
- **Aviation** (`timefly_core::aviation`, `data/aviation/`): dated landing areas from 1919 on,
  keyed to the year (each site opens, closes and changes layout between the 1929, 1991 and
  present tables; `years.json`), their strips, the real aircraft types and fleets that use them, and a representative
  operating day's schedule, with one scheduler across all of a field's runways.
- **Landmarks** (`timefly_core::landmarks`, `data/landmarks/`): the M6 catalog of large
  human-made features, each with dated stages (built, altered, in ruins). The context decides
  which landmarks reach a region, in what stage and where their footprints lie; captions read
  "Name · stage". Each stage's model params are parsed at table load into a typed
  `landmarks::params::Params` (one struct per model, years as `CalendarYear`); a stage that
  doesn't parse fails the load instead of drawing nothing. The table and the site files hold every
  date: a model asks for its stage's phase (`landmarks::params::phases`) or whether a dated
  `Feature` of its site is there, and the checker refuses a year compared in
  `timefly_landmarks`.
- **The works index** (`timefly_core::works`): every built footprint in a region (airport strips,
  landmarks, wall courses, canals) in one bucketed index, so plants, boulders, crops, houses and
  rock ask one place whether a point is taken. `works::grade` is the one pass that bakes works
  into the region grid after the post pass, so CPU collision and GPU terrain read the same ground.
- **Volcanoes** (`region::volcano`, `data/volcanoes/`): dated, cited, region-scale volcanic
  landforms (cones, calderas, flows) that edit the recent terrain at the stops where they stood.
- **Voxel rock** (`timefly_core::voxel`): real 3D rock where the height field can't show it: sea
  stacks, arches, overhangs, ledges and karst towers. Every feature stands on the drawn ground
  or seabed and nothing is carved out of it (owner ruling V-R1), so the fly's floor stays the
  drawn ground. Each feature is a signed-distance shape in its own frame, placed purely.

## Data pipeline

The bake tool is documented in detail in [`data/README.md`](data/README.md). In short:

| Command | Writes | Used for |
|---|---|---|
| `timefly-fetch` | `data/raw/` | Downloads every file pinned in `data/sources.json` and checks its SHA-256. |
| `timefly-bake` | `assets/data/globe/` | Globe frames (ICE-6G_C and PaleoDEMs), plate rotations, footprints, sea level, `manifest.json`. |
| `timefly-bake tiles` | `assets/data/tiles/` | 2,592 present-day 5° tiles (ETOPO 2022 elevation and Köppen-Geiger climate class) plus an overview, for region terrain. |
| `timefly-bake climate` | `assets/data/climate/` | Past temperature and rainfall grids (Beyer et al. 2020) for 0 to 120 ka, read with HTTP range requests. |
| `timefly-bake lakemap`, `rivers-today` | `data/hydrology/` | Present-day lakes and river courses, committed and pinned by the build. |
| `timefly-bake chronology`, `regions`, `arrival`, `sites` | `data/culture/` | The chronology, culture regions, human arrival table and documented sites, committed and pinned by the build. |
| `timefly-bake landuse`, `landuse-kk09` | `assets/landuse/` | HYDE 3.3 land-use steps with the KK09 clearing floor. Run on the owner's machine from HYDE files fetched in a browser; the output is committed. |

The fetcher, climate bake and CI cache key use the same
[manifest parser](tools/bake/timefly_bake/source_manifest.py). It indexes downloads by path
and streamed inputs by name, rejects duplicate fields and ambiguous paths, and preserves
each entry's metadata for cache keys. The fetcher validates the full download plan before
starting it. The climate bake validates the selected source and its array pins before
requesting the remote file metadata. Recording new pins skips the array pin check.

The Grand Canal and Panama survey scripts pass Overpass JSON through
[one adapter](tools/bake/timefly_bake/overpass.py). It resolves selected ways into ordered
latitude and longitude pairs. The route calculations work on those pairs in memory.
[Catalogue assembly](tools/bake/timefly_bake/canal_sources.py) checks the survey data
before replacing a file. Tests rebuild the shipped bundle from the committed surveys.

The binary formats (`.tfgrid`, `.tfrot`, `.tfplates`) are each a small header plus one zstd frame.
The Python writers are in `tools/bake/timefly_bake/formats.py` and the Rust readers in
`timefly_core::formats`, which treat every input as possibly corrupt (checked sizes, capped
decompression). Baked payloads carry their SHA-256 in the file name, and a manifest written last
selects the active set, so an interrupted bake never leaves a half-updated globe.

Large hydrology tables load at startup and smaller files are compiled in. Some are hand-made tables (lake levels, straits, the climate table). The lake map
and today's rivers come from the bake tool, and `ridged_steps.bin` comes from the game's own hidden
`--bake-ridged-steps` mode, which reads the baked tiles.

## The game crate at runtime

### Startup

`main.rs` starts diagnostics before the Bevy `App` exists, so even a crash during startup is
recorded. Natively it then handles the hidden headless modes (`--check-data`, `--hydro-check`,
`--bake-ridged-steps`, `--diagnostics-probe`), checks that a GPU adapter exists (`gpu.rs`) and
runs `timefly::app`. On the web the same steps run asynchronously, report progress to the HTML
loading overlay (`web_startup.js`) and read flags from the URL query string. `args.rs` parses both
argv and the query string into one `LaunchArgs`.

The page counts how it is played in GoatCounter (`packaging/web/usage.js`), on the published site
only and each thing once a visit: the page is opened, the globe is up (`showGlobe` in
`web_startup.js`), the player's first input, the minutes they have played, and, from the game
(`usage`), their first dive, each date they fly in a region at, and each landmark and kind of
animal, vehicle and natural phenomenon the tally (`discoveries`) says they saw. It never sends the page's address, which can hold a shared view.
The packaged desktop game (`TIMEFLY_COUNT_USAGE` at build time) sends the same counts itself
(`usage::native`), and only after the player has answered `ui::count_question` at the first launch;
the player's username and hostname go along only if they said so.

`lib.rs::app` assembles the plugins:

| Plugin | Module | Responsibility |
|---|---|---|
| `DiagnosticsPlugin` | `diagnostics` | Session records, log files, the flight recorder, the crash notice. |
| `NoClusteringPlugin`, `IdleViewTexturesPlugin` | `clusters`, `idle_views` | Disables clustered lighting and holds shared idle view textures. |
| `TimePlugin` | `time` | `GlobeTime`, stop stepping, the `TimeChanged` event. |
| `GlobeDataPlugin` | `data` | Loads the globe manifest, frames, footprints and rotations; builds the `Timeline` and `CrustModel`. |
| `GlobePlugin`, `DiveOutlinePlugin`, `PoliticalMapPlugin` | `globe` | Globe meshes, materials, cameras, render modes, dive outlines and political map labels/borders. |
| `RegionPlugin`, `HydroPlugin`, `LandUsePlugin` | `region`, `hydro`, `landuse` | Region generation jobs, the per-era continental water pass, and the land-use steps a region's age reads. |
| `TerrainCdlodPlugin`, `LandingMarkPlugin`, `WildlifeMarkPlugin` | `terrain`, `wildlife::marks` | Draws the active region's terrain with CDLOD patches, landing marker, and wildlife markers. |
| `SkyPlugin`, `WaterPlugin` | `sky`, `water` | The region's sky dome and fog, and its sea, lakes and rivers. |
| `ScatterPlugin`, `BoulderPlugin`, `PlantPlugin` | `scatter`, `boulders`, `plants` | Instanced rocks and plants around the fly, and the obstacles the fly collides with near it. |
| `SettlementPlugin` | `settlement` | Settlement tiles streamed around the camera, drawn with each culture's kit. |
| `AerialwaysPlugin` | `aerialways` | Fits nearby passenger cables to the terrain and animates trams and gondolas. |
| `EscalatorsPlugin` | `escalators` | Fits nearby outdoor escalators to the terrain and moves their steps. |
| `SubwayPlugin` | `subway` | Lays out New York's subway stations near the fly, draws their entrances and insides, and publishes their rooms and obstacles. |
| `RailwayPlugin` | `railways` | Streams dated track, reserves space for railways, builds bridges and viaducts and animates nearby trains. |
| `ShipsPlugin` | `ships` | Vessel routes for the shown era, boats sailing on the region's drawn water, and boats moored at harbours. Marine wildlife shares its pool. |
| `WildlifePlugin` | `wildlife` | Land, air and sea animals over the plant tiles and beside the boats, and their coat material. |
| `AirportsPlugin` | `airports` | Local airfields: strips, aprons and buildings, and aircraft flying the field's schedule. |
| `AirshipsPlugin` | `airships` | The airships of the year over their home towns, each flying its round by the clock. |
| `BalloonsPlugin` | `balloons` | The gas and hot-air balloons of the year over the places they flew, each drifting round its box by the clock. |
| `TanksPlugin` | `tanks` | The tanks of the year on their training grounds, each column going round its dirt circuit by the clock. |
| `WarplanesPlugin` | `warplanes` | The military aircraft of the year near their bases, each flight going round its oval by the clock. |
| `LandmarksPlugin` | `landmarks` | The landmarks reaching the region, in their stage, in three tiers by distance, with colliders. |
| `VolcanoPlugin` | `volcano` | Dated volcanic activity (eruption plumes, fumarole steam, lava lakes, sulfur glow) that follows the region grid across stop changes. |
| `VoxelRockPlugin` | `voxel` | Streams rock tiles near the camera and meshes each feature off the main thread. |
| `RegionWarmupPlugin` | `warmup` | Compiles the region pipelines while the globe loads, so the first dive doesn't stall. |
| `GlobeFlightPlugin`, `FlyCameraPlugin` | `globe_flight`, `fly_camera` | The dragonfly's flight and chase camera over the globe and in a region. |
| `RegionNavigationPlugin` | `navigation` | Diving, climbing, hopping and snapshot changes between the two worlds. |
| `CreaturePlugin` | `creature` | The dragonfly's mesh and animation. |
| `CloudPlugin` | `cloud` | The full-screen cloud every transition hides behind. |
| `GameUiPlugins` | `ui` | Time slider, captions, loading status, crash notice, credits, altitude, position and compass, measured speeds, frame-rate readouts, bug shots. |
| `ShotRestorePlugin` | `session::snapshot` | Restores captured bug-shot camera/pose state. |
| `SoundPlugin` | `audio` | Kira audio beds and cues (enabled in plain play; silent in benches and headless tools). |
| `WindowMemoryPlugin` | `window_memory` | Remembers and restores native window size/position across launches. |
| `UpdatesPlugin` | `updates` | Looks for another release of the Mac app, downloads it when asked, swaps them when the game ends, and ends the game for a restart. |
| `MapDataPlugin` | `updates::data` | Downloads newer map data for a packaged game's next launch, and deletes from the cache what that replaced. |

Benchmarks (`--scrub-bench`, `--region-bench`, `--low-flight-bench`, `--journey-bench`) add their
own plugins from `bench/`. The low-flight bench flies the region bench's machinery low over the
plants in its own regions. The region and journey benches pin the render scale at 1.0 (unless
`--render-scale=` says otherwise), so their timings compare with earlier milestones; the
low-flight bench lets it adapt and reports it.

### Input

`flight_input` turns keyboard, mouse and touch input into one `FlightIntent` per frame, which both
flight models and navigation read. Keys map in `flight_input::keyboard`, touch gestures in
`flight_input::touch`, and a double-tap or double-click target in `flight_input::target`. The keys
set two throttles (cruise and climb, `Throttles`), which keep their speed with no key held; the
modes that take over the controls (a dive, a globe swap, a destination) stop them. The touchscreens'
`Ascend` and `Descend` buttons (`ui::climb_buttons`) and a double-tap on a place set `AutoClimb`,
and `flight_input::auto_climb` then asks for the climb each frame until its next stop (about 50 m
above the ground, the ground, under the water, the bed; or the water's surface, out of it, over the
globe), waiting out the clouds and any flight to a place. A button held down asks for it only until
it is let go. Two fingers that spread or pinch climb exactly as far as they move. After a swipe the
fly glides on (`flight_input::swipe`), at a speed set by the swipe's pace and length; the glide is
kept with the throttles, and stops with them. A tipped phone (`device_tilt`, from the browser's
`deviceorientation` events) turns the fly and tilts the view by `flight_input::tilt`, while
`ui::tilt_button` has it switched on. Region hops reset climb and carry cruise through the clouds at
up to 3×. Turnbacks stop both. Input over UI is ignored for flight. The HUD's `Cruise` and `Climb`
lines show the fly's measured speeds (`ui::measured_speed`), not the throttles: each frame the meter
samples the fly in the world on screen and smooths its forward and vertical speed over `Time<Real>`,
skipping any frame across a world change or a placement (`FlyPlacements`, recorded by navigation,
the benches and bug-shot repros, so a hop's ~100 km re-base never reads as speed).

### The globe

`data.rs` parses the manifest off the main thread, builds the core aggregates, and loads each frame
file as a GPU image through a custom `.tfgrid` asset loader. `globe/` draws:

- a fixed geographic globe for the `Recent` path, drawn as level-of-detail patches
  (`timefly_core::globe::lod`, `globe::patches`, Plan B step 2): a quadtree per cube face, fine
  near the camera, coarse far away and dropped behind the horizon, crack-free across LODs and
  faces, each vertex lifted by the same detailed height the shading reads at its own spacing,
- rigid plates over an ocean shell for the `Deep` path (`timefly_core::globe::plate_lod`,
  Plan B step 3): each plate draws level-of-detail patches of its own fixed lattice, selected
  for the camera in the plate's frame and pruned to the footprint cells it owns or skirts,
  placed by its rotation. Per pixel the footprint table decides what draws (own crust, a skirt
  of frame land at most a cell past the rim, or nothing); where plates meet (seams) they
  share era-keyed detail, and there or where they overlap in era space (a per-age candidate
  map) they rank at the pixel's common era direction, so overlaps resolve as
  `rendered_surface` does; elsewhere a plate's own detailed surface sets the depth, so relief
  hides what lies behind it,
- for the `Bridge`, two offscreen cameras that render both globes with the same view, crossfaded by
  the globe camera,
- an atmosphere, drawn once by the globe camera in every mode.

All globe surfaces share `assets/shaders/globe.wesl`, specialised by shader defines. Close up
they draw finer than the 1° frames (continuous detail, owner's option A, 2026-12-04): the recent
globe and the deep bridge endpoint read the 5′ overview (bound once the region loader has it), and
below the source spacing the region generator's own detail noise and coastline rule add relief,
mirrored constant for constant and seeded per plate as regions are. Near the fly a tile clipmap
(`timefly_core::region::clip`, `globe::clip`, Plan B step 1) takes over from the overview: two
toroidal windows of the region's own 1′ tiles (1′ and a 2′ tent), streamed into the shared
`TileCache` by `region::globe_tiles` while no foreground region job runs (one load at a time
beside an approach), each tile fading in once its nodes
are written. Each finer level fades in only once a pixel can resolve it, so the land stays sharp
down to the 400 km dive without shimmering from orbit. On the recent globe the patches carry
that detail into the geometry down to their quads (about 1/70 to 1/140 of their distance), and
the shading's bump adds what lies between, and the deep plates' patches do the same; the CPU
height query still keeps the frames' (the drawn relief stays under 20 km, far below the 400 km
flight floor). The CPU
reference of its sampling rules is `timefly_core::globe::rendered_surface`, used by the region
generator, the coastline diagnostic example and the fixture tests.

Both globes also draw the era's rivers and lakes (Plan B step 4, `globe::water`): once the
continental water pass of the slider's nearest stop is in the `HydroCache` (the pass regions use),
`timefly_core::hydrology::globe_water` packs one lake level per lattice node into a cube texture
and the drawn rivers (the regions' apron threshold) into smoothed chains bucketed per cube cell,
uploaded as data textures (not storage buffers, which WebGPU caps at eight per stage). The
fragment fills land below a lake's level (with a shore ramp across the footprint's edge) and
paints a river where a pixel lies within its half width, drawn wider and stronger from orbit by
discharge; rivers off today's mapped courses meander by midpoint displacement. The water fades
out halfway to the next stop.

Near the dive (from 2,500 km of camera altitude down, whole below 900 km) the globe's land blends
toward the colours the era's regions paint (Plan B step 5, `globe::paint`), so the land above the
cloud reads as the land below it. The water pass keeps its inputs in the `HydroCache`; from them
`timefly_core::hydrology::globe_paint` classifies each texel of a cube map with the region texels'
own biome rule (`region::biome::surface_biome`: today's Köppen code from the overview, else the
zonal rule with the pass's coast distances, the era's climate, the vegetation era), and the shell
turns each biome into the mean colour a region's paint gives it from afar (ground under the
canopy's share of patches). It fades with the water between stops. The shader reads the cube
through the region's own class warp (`detail_mirror::CLASS_WARP`), so biome edges wander as a
region's do rather than following texel rows, and sea texels within two rings of land carry the
land's colour whole. Over the same altitudes the globe's sun light turns from its fixed direction
to a sun over the fly from the region's sun's bearing, 45° up (`paint::dive_sun`), since a region
is in daylight, or under the horizon where the region is in a polar night; captures switch this
off (`SunFollowsDive`) and place their own light. The shell of air darkens both polar caps and
carries the auroras' ovals (`night::globe_aurora`, `aurora.wesl`).

`globe_flight.rs` flies the dragonfly over the sphere (a direction, heading and altitude in f64),
and the globe camera chases it. `globe::dive_outline` draws a red square on the globe around the
ground under the fly: the region a dive from there would request (`RegionFrame::square_outline`),
pulled toward the eye along each sight line so the exaggerated relief can't hide it and the fly
stays in front.

### Navigation: zoom and swap

Only one world draws at a time. `navigation` moves the player between the globe and a region
behind the cloud (`cloud.rs`), and swaps views only on a frame where the cloud is fully opaque:

- **Dive.** Descending over the globe to the dive altitude snaps the time to the nearest stop
  and requests the region under the fly. When the region is ready and the cloud is opaque, the fly
  is placed in the region and eases down as the cloud clears. On the way down the region is
  already generating (the approach, a background `RequestPurpose::Approach` job): from 800 km,
  or up to 2,500 km once the descent would reach the dive within 2 s, centred where the descent
  will reach it (`flight::globe::predicted_dive_point`) and moved as that point moves. A dive
  within 25 km of its centre requests that centre, and the region job adopts the approach's job
  or ready region instead of starting again; the fly lands at its own place in it.
- **Climb.** Climbing to the region's cloud base, or pressing `Backspace`, gathers the cloud and
  puts the fly back over the globe above the same place.
- **Hop.** Flying near the edge of a region preloads the neighbouring region, lifts the fly into
  the cloud, and swaps to the neighbour when it is ready.
- **Snapshot change.** Changing time inside a region regenerates it at the new snapshot behind the
  cloud. If the crust under the fly doesn't exist at that age, the fly climbs out to the globe.

### Region generation

A `RegionRequested` event runs one job at a time through these stages (`region/job.rs`):

1. **Frames.** Load the globe frames the snapshot needs as CPU grids (`region::frames`).
2. **Tiles.** Load the present-day tiles the region covers (`region::tiles`), following plate
   rotations. A missing or corrupt tile makes the region fall back to globe-resolution data with a
   notice, never a failure.
3. **Water pass.** Wait for the era's continental water pass (`hydro`). It runs once per era and
   is cached. On the globe it is prefetched once the slider settles.
4. **Climate and land use.** For ages up to 120 ka, read the era's climate grids for biomes.
   Wait for the land-use steps bracketing the age (`landuse::LandUseGate`); a step that fails to
   load leaves the region natural.
5. **Generation.** Run `timefly_worldgen::generate`. Natively this runs on Bevy's async
   compute pool. On the web it runs in a worker or in slices on the page (see Native and web).

The tile manifest, terrain overview and climate manifest load when the globe is ready. A
transient failure lets jobs use fallback data. The load retries in the background after two and
eight load-clock seconds. No job waits on a retry: until it lands, the input counts as
unavailable, so a deep era or a hop's preload is never held up. Recovering the tile manifest
also starts its dependent overview load. A continental pass records the inputs it did without
(the overview, the climate manifest, a climate grid). Once one of them loads, the cached pass is
dropped, so the era's next region gets a pass on it, as a fresh session's would. While a region
of that era is shown, the pass is kept, marked stale, for that region's neighbours only, so a
hop shows no river seam; any other job drops it and waits for the pass to run again. Likewise a
neighbour of a region shown with today's biomes takes today's biomes (`ShownBiomes`). The next
entry or snapshot change gets the recovered inputs.

`RegionGenerated` records inner-tile fallback, apron overview use, historical biome input and
hydrology availability. `HydroPassFinished` records whether the pass used Beyer rainfall.

The result is inserted as an `ActiveRegion` and the state enters `RegionState::InRegion`.

The job's policy is pure and sits at the top of `region/job.rs`: `tile_step` (wait for a tile,
take it in, or fail a neighbour's preload on a timeout), `climate_step` (start, or give up after
what the hop's hold leaves) and `finish_step` (stash a neighbour, or show and announce the
region). The stage systems gather load states and clock times and apply the step.

In the core, generation follows "coarse truth, amplified":

- `region::coarse` samples the real data. That is ETOPO plus the ICE-6G change for recent eras,
  or the globe's own rendered surface for deep eras, so a region always agrees with the globe.
- `timefly_worldgen::generate` adds detail noise only below the data's resolution, and clamps the coastline
  so detail never raises land where the data says ocean.
- `timefly_worldgen::generate::rivers` and `water` carve the era's rivers and lakes into the terrain.
- `timefly_worldgen::generate::ecology` and `region::biome` produce the biome, palette and ecology fields.
- `region::grid` holds what generation produces (`RegionGrid`, its fields and their byte
  layouts). Readers such as `terrain` and `vegetation` depend on the `region` kernel, not on the
  generator, so the generator can use `terrain`'s drawn-surface rules without a module cycle.

`timefly_core::hydrology` is the continental water pass: priority-flood routing on a global cube
lattice, runoff from climate, lakes by water balance, and a river graph. It is resumable, so the
web can time-slice it. A Python reference (`timefly-hydro-ref`) mirrors its rules, and the hidden
`--hydro-check` compares the game's rivers with a reference network.

### Drawing a region

- **Terrain** (`terrain/`, `terrain_cdlod.wesl`, `ground.wesl`): the region's fields are uploaded
  as textures, and one grid mesh is drawn as pooled CDLOD patches. Patch selection is
  `timefly_core::terrain::cdlod`. The material extends Bevy's `StandardMaterial`, so terrain gets
  PBR lighting and shadows. `F2` toggles a wireframe.
- **Ground paint** (`terrain/ground_tiles.rs`, `terrain.wesl`): the ground's colours and shading
  normals before the light are drawn once into tiles of texels, a few tiles a frame, and
  `ground.wesl` reads those. Whatever changes the paint in a region must say where
  (`GroundChanges`), or its tiles keep their old picture.
- **Far shadows** (`terrain/held_shadows.rs`): the sun's shadow maps past the first (2.5 km) are
  drawn a little too wide and kept between frames. One is drawn again when the view leaves it, when
  the sun turns, and in turn at least once every 60 frames, so far shadows of what moves or has
  just loaded can be up to a second old.
- **Render origin** (`render_origin.rs`): all region drawing is relative to a floating origin near
  the camera, so f32 precision holds anywhere in the 300 km field. Simulation (flight, collision,
  patch selection, placement) stays in region-local f64 metres.
- **Water** (`water.rs`, `water.wesl`, `waves.wesl`): the sea, lakes and rivers from the region's
  water textures.
- **Aerialways** (`timefly_transport::aerialways`) project the [embedded line database](data/aerialways/README.md)
  into the current terrain grid. A line owns its structures and cabins under one floating-origin
  anchor. Cabins follow the same sampled spans as the cables, driven by virtual time.
- **Escalators** (`timefly_transport::escalators`) fit the [mapped outdoor escalators](data/escalators/README.md)
  near the fly to the drawn ground, where it climbs. A flight's steps are one mesh that slides a
  step's length and starts again, its ends hidden under the landing plates.
- **Subway** (`timefly_transport::subway`) draws New York's underground stations. The table of stations and the
  rules for where the street is open are `timefly_core::transport::subway`; the plans, collision
  shapes and models `timefly_railways::subway`. Whatever stands on a sidewalk asks
  `subway::openings` and `Opening::in_the_way` to keep clear of a stair. The street is opened by
  what draws it: the ground by `railways` through `TerrainRailCuts`, the roads and sidewalks by
  the settlements' meshes (`Builder::pierce`). Under the street the fly's floor is
  `Underground::stations`, as a mine's is `Underground::mines`.
- **Railways** (`railways.rs`, `railways/bridge.rs`) load [5-degree tiles](data/README.md#railway-tracks)
  for the current region. A rebuild reads the tracks round the fly for 3 ms a frame
  (`railways/gather.rs`), then lays them in slices of its own. The tree and canopy streams
  share an index of active tracks.
  In the present day, settlement placement also uses the surveyed segments of that
  index to keep generated buildings clear. Mapped footprints keep priority. The
  survey covers the building stream's outer ring, tile diagonal and site reach.
  Surveyed tracks bypass mountain grading. Their encoded endpoint rises interpolate
  above drawn ground, including where the radius or an airfield clips the edge.
  Other tracks are chords; one that cuts across the bend of a mapped river is led round it on its own bank
  (`timefly_core::hydrology::bankside`).
  The survey bake matches urban rail bridges to conventional track by position
  and heading. Split edges keep the original train service. `railways/urban.rs`
  draws steel girders, masonry arches, concrete spans, narrow monorail guideways
  or sloping earth shoulders. Nearby spans get additional detail. The water deck
  still sets a minimum elevation at river crossings.
  The bridge builder samples the water ribbon and depth along each edge at intervals of
  up to 10 m. It raises the deck 8 m over water and follows connected edges up to 160 m
  inland to taper the approaches. Piers, girders and trusses are procedural scenery.
  The water crossings have no individual construction dates.
  On unsurveyed land, `railways/mountain.rs` estimates a bed elevation from terrain up to 400 m
  along each side of a connected alignment. It stops at junctions and leaves water
  approaches to the bridge builder. Raised sections get viaducts. Lowered sections
  expose rock walls and transition to lined tunnels at 8 m of cover. A spatial index
  (terrain binding 114) clips the terrain surface over the cutting while retaining
  the hill above the bore. These visual structures do not change flight collision.
  `railways/traffic` groups the final track surface by compatible service.
  From 1825 onward, each group can run one nearby train with its own departure
  clock. Ordinary, freight and electric rail share a graph. The two high-speed
  classes, metro, light rail and each kind of monorail have independent graphs.
  Where a high-speed line stops, its trains run on over ordinary track.
  A train that reaches the end of its line stands there and goes back with its last car
  leading. `railways/mouths.rs` leads tracks that the tiles mark as running into a tunnel
  down a walled ramp to a portal, and a train is removed once it is inside.
  The metro uses the nearest track point and the survey's city bounds to select
  Chicago, New York or Vancouver cars, with generic stock elsewhere.
  Each vehicle samples two bogie positions on its route. When the track mesh
  rebuilds within a region, the dispatcher matches each train's position and
  heading on compatible track in the new mesh.
  Suspended vehicles follow the beam from below on roof mounts, with portal
  supports outside the cabin. Changing regions or eras clears the service.
  `railways/cable` adds [cable railways](data/README.md#street-cable-cars-and-funiculars)
  to the same track mesh and building clearance map. Each nearby line has
  its own car. The simulation clock sets its distance along the fitted rails,
  including time spent in tunnels and at terminals. Shared rails draw once.
  A separate graph and dispatcher follow the [streetcar database](data/streetcars/README.md).
  Nearby tram cells load independently of network tiles. Their street rails use
  the same clipping and clearance pass with a narrower strip, lower waterfront
  decks and direction-aware routing. Articulated sections follow the bends separately.
- **Buses** (`settlement/buses.rs` in the settlement scene) drive about the fly over London at the
  Present. `timefly_core::transport::buses` holds the [street network](data/buses/README.md), the
  lights and the motion: each bus picks its turns, asks the lights ahead to let it through, and
  minds the others. The scene gives it the height of the drawn roads
  (`timefly_settlement::roads::surface`) and places the models. The street detail draws the lamps
  of the traffic signals apart from their poles, and draws a chunk's lamps anew when a light in it
  changes. New York's cabs and ambulances share the fleet. Where no table holds a town's streets
  they are put together from the tiles' (`transport::buses::laid`): for carts, for tuk-tuks and
  other three-wheelers (`transport::buses::trikes`), and for the cars that drive themselves about
  American cities at the Present (`transport::buses::cars`), whose lidars `buses::spin` turns on
  the streets and the highways alike.
- **Trucks** (`settlement/trucks.rs` in the settlement scene) carry shipping containers along the
  highways about the fly at the Present. As a settlement tile paints its highways
  (`timefly_settlement::roads::freeway`) it keeps them as stretches, leaving out
  [those that ban trucks](data/trucks/README.md). `timefly_core::transport::trucks` joins the
  stretches of all tiles near the fly into one network and drives the trucks over it: they keep
  their lanes and distance, and come and go where the player can't see it. The cars that drive
  themselves go among them, in the same fleet. They stay off the
  landmarks' own bridges, whose decks the settlement doesn't draw.
- **Container docks** (`settlement/docks.rs` in the settlement scene): cranes lift containers off a
  ship and onto trucks, which take them to a yard crane and come back for more, from the year
  [each dock](data/ports/README.md) opened. `timefly_core::transport::docks` cuts the quays into
  berths; its `cycle` says where everything at a berth is at any time, with no state of its own,
  so nothing has to be simulated for the docks out of sight. The region's ground is levelled under
  the yard and dredged before the quay (`works::grade`). Models: `timefly_settlement::docks`; the
  trucks and their companies are the highways'.
- **Cruise ports** (`timefly_ships::cruise_pier`): ships of the made-up line Ocean Circus at piers of
  their own, from the year each [port](data/ports/README.md) is known to have had them.
  `timefly_core::transport::cruise_berths` says which ship lies at a berth at a date, and where its
  pier and causeway go; `works::grade` dredges the water there. The piers stand with the ferries'
  landings (`ships/boating.rs`) and their ships are moored ones. `timefly_ships::cruise` has the five
  designs, at sea as well, and `water_slides` the slides on top of the two largest at the
  Present. Every cargo ship has the name of another made-up company, Tijara Tides,
  on its sides (`timefly_geom::lettering`).
- **Sky** (`sky.rs`): a gradient dome and distance fog, tinted by vegetation era and biome.
- **Polar night** (`night/`): the world has no day and night but this: a region is always in
  daylight, except beyond the polar circles, where it is always night (`heavens::polar`, by the
  fly's latitude, with a short dusk). The region camera's exposure falls with the night
  (`NIGHT_STOPS`), so every material dims alike whatever its shade floor, and the sun's light turns
  to a full moon's. A colour meant for the screen is raised by `night_gain` first. The dome walks
  its line of sight through the auroras' layer (`aurora.wesl`, shared with the globe) and adds the
  Milky Way; `night/stars.rs` draws the bright stars and the constellations as one mesh, for the
  region's date (`heavens::stars`: precession, each star's own drift, and a made-up sky beyond a
  million years). Some of a modern facade's windows are lit: `settlement.wesl` tells the night by the
  lowered exposure (`window_light`). `--night` shows any region so.
- **Scatter** (`scatter.rs`): a generic instanced-drawing pool. Boulders (`boulders.rs`) and plants
  (`plants/`) use it with their own materials.
- **Geometry** (`timefly_geom`, re-exported as `timefly_landmarks::geometry`) builds flat-shaded meshes from boxes, prisms, sheets, elliptical
  profiles, ovals and tapers. Ships, wildlife and plant details share the builder.
- **Wildlife** (`wildlife/`) owns animal models and animation. The plant plugin registers land
  encounters and perched birds because vegetation tiles determine their lifetime. The ship
  plugin registers aquatic encounters, which share the boats’ water surface and wake assets.
  Animals take poses suited to them: grazers swish their tails, cats lie down or rest on
  boughs, grizzlies rear against trees, herds gather and penguins crowd ice-shelf edges.
  Animals exist only within a few hundred metres of the camera, so penguin colonies and rare
  animals on snow, ice and sand are picked ahead of it and marked from altitude with dots and
  dashes in each animal's colour, shadowed away from the sun, that swell into blobs and fade
  as the animals draw (`colonies`, `sightings`, `marks`); the survey puts the animal on its
  spot. The dinosaurs and the reptiles before them walk about their tiles, clear of trunks, rocks,
  water and steep ground, and hunt there (`roaming`); parties farther off than they are drawn
  stand still. Iceland's horses roam the same way, as herds of a dozen that are met only where they
  are marked and range past their tile, but not into a village.
  The animals of later times roam within the tile they stand in, together if they stand in a group,
  but for those in a paddock, at the water or at rest. A caravan marches out over the dunes round
  its tile. Pythons and boas
  slither about their tile, coil up and set off again; theirs are the only skinned meshes
  (`Motion::Spine`), and are only spawned with their joints. Sea animals are sought the same way in 2 km tiles out to 12 km (`aquatic`), and boats
  on coasts and sea lanes are marked too, as dashes in their sails' or decks' colour.
- **Plants** (`plants/`): every plant kind's meshes are generated in code (`timefly_plant_models`).
  Tiles of plants stream
  around the fly, placed by the pure `timefly_core::vegetation::place`, with distance thinning
  and LOD crossfades. The region camera runs Bevy's depth prepass with the plants as the only
  thing in it, so the terrain behind a canopy fails the depth test before it is shaded.
- **Quality ladder** (`terrain::noise_quality`, `terrain::render_scale`): when the frame runs
  over its budget (60 fps natively, 30 fps on the web), the terrain first drops its optional
  paint-noise octaves, then the region's 3D scene draws at a lower render scale (down to half
  the window's size, stretched back up under a full-resolution HUD). Going back up, the scale
  restores first and the noise last. The controllers are pure (`timefly_core::render_scale`),
  and `--noise=` and `--render-scale=` pin either rung.
- **Generated textures** (`textures.rs`, owner ruling O16): every surface texture is made in
  code, a pure function of its surface that tiles seamlessly. The natural surfaces (soil, sand,
  rock, grass, bark, leaves) are detail layers that multiply the biome palette; the settlement
  kits have their own arrays (`settlement::textures`), and the wooden boats four woods
  (`timefly_texgen::wood`: caulked planks, lapped strakes, bare grain, painted boards). All of
  it fits a 15 MB budget.
- **Farmland** (`terrain.wesl`): where land use says people farmed, the terrain paints field
  parcels, cropland and grazing at HYDE's shares, matching `landuse::parcels` on the CPU.
  Fields gather round village sites with field tracks out to them; the crop and livestock in
  them come from `landuse::crops`; livestock stand in farm stockyards owned by the pen's
  building (`settlement::livestock`). Cattle, zebu, buffalo and horses swish their tails, and
  chickens peck at the ground in bouts, each bird out of step (`scene::peck`), their neck
  and head drawn apart from the body and turned only while in view.
- **Works on the ground** (terrain patch buffer): landmark pads, verges and clearings are cut
  into the terrain as clearing slots, ground paint (Nazca's lines, field verges) as mark
  strokes, and golf courses as strokes of their own (`terrain::golf`), which the settlement
  tiles read from the survey packs; the terrain shader reads all three.
- **Landmarks** (`landmarks/`): each landmark stage's model is generated in code by the
  `timefly_landmarks` crate (`models`, re-exported as `landmarks::models`, from the core's typed params plus the `Seat` the shell measures:
  street ends and the ground grid) in three levels of detail, seated on the drawn ground, lowered by the
  Earth's curvature as seen from the fly, with boxes the fly bounces off.
- **Airfields** (`timefly_transport::airports`): dated strips graded into the ground by the works pass, with
  aircraft of the era's real types taking off and landing on the field's schedule.
- **Airships** (`timefly_transport::airships`): `timefly_core::aviation::airships` holds each type's shape and, from
  the [airships' table](data/aviation/README.md#airships), who flew where in which years. A round
  is a smooth closed curve and a ship's place on it is a function of the clock, so nothing is saved
  when the fly leaves. The plugin draws one mesh per type and trim, turns its propellers with the
  aircraft's, and gives the hull short solid stretches the fly bounces off.
- **Balloons** (`timefly_transport::balloons`): `timefly_core::aviation::balloons` lays out each site's
  balloons from the [balloons' table](data/aviation/README.md#balloons), far enough apart
  never to touch, and gives each one's place, and whether a hot-air balloon's burner is lit, as
  functions of the clock. The plugin draws one mesh per size and look, and shows the flame, which
  carries the burner's roar, while it burns. A gas balloon has a net and a trail rope instead.
- **Tanks** (`timefly_transport::tanks`): `timefly_core::transport::tanks` holds each type's size and, from the
  [training grounds' table](data/military/README.md), the circuit over each ground and the tanks
  that drive it in which years. A tank's place, its lie on the drawn ground and how far each of its
  tracks has run are functions of the clock. The models are `timefly_landmarks::tanks`; the running
  gear is drawn at eight steps, and the one shown follows how far its track has run. The settlement
  tiles paint the circuit's dirt and keep trees and houses off it (`timefly_settlement::tank_circuits`).
- **Military aircraft** (`timefly_transport::warplanes`): `timefly_core::aviation::warplanes` holds each type's size
  and, from the [military aircraft's table](data/aviation/README.md#military-aircraft), which unit
  flew what near which base in which years. A flight's place, turn and lean on its oval are
  functions of the clock. The models are `timefly_landmarks::aircraft`, the ones that stand on the
  Intrepid's deck, with their wheels up and their blades turning.
- **Volcanoes** (`timefly_landforms::volcano`): the dated landform is already in the terrain; this adds the
  activity of the stop (at most eight plumes per region, plus lava lakes and sulfur glow) and
  swaps it with the grid.
- **Voxel rock** (`voxel.rs`): rock tiles within a window of the camera are placed from the core,
  wait for the settlements' reservation as plants do, and are meshed one feature at a time on
  a task pool, then fade out with height.
- **Settlements** (`settlement/`): tiles of sites stream around the camera, placed by the pure
  `timefly_core::settlement`, and drawn as instanced building forms generated in code with the
  culture's kit material. `settlement::architecture::regional_layout` assigns dated forms
  in site-local coordinates before water fitting. The renderer maps those forms to shared
  meshes and finishes over the existing kit textures. Far buildings collapse to one
  instanced block tier. Mapped buildings have first claim on nearby full meshes.
  Distant blocks compete for one budget by apparent height, with mapped roofs
  eligible 25% farther away than equally tall generated roofs at the cap.
  The tiles hand the plants their reservation.
- **Chimneys**: `timefly_core::settlement::chimneys` tells by country, year and climate which
  houses of the cold lands have one, whether a wood stove or a fireplace is under it, and when it
  smokes. `timefly_settlement::chimneys` stands a stack on the ridge of a house, of the
  settlement's own or a mapped one, as a last step of a tile's placement; blocks of flats, tents
  and lands that warmed a brazier have none. The scene draws it as a child of the house near the
  fly, and the smoke of the nearest ones as one mesh of puffs (`settlement/chimney_smoke.rs`).
- **Signs and awnings** (`timefly_settlement::street_signs`): the maps hold no street names, so
  every junction has made-up ones ("This Way" at "That Way"). `timefly_wording::street_signs`
  holds the words, for streets and for highways, in each
  language the shops speak and a few more, and tells how each country hangs and paints them:
  plates on a corner post, on the houses' walls, or on low boards. A street keeps its name
  across a tile's crossings (`names`). Signs over highways stand past exits and now and then
  between them, and say what suits their number of lanes (`highways`). Tall buildings have
  awnings over their doors, which take the place of a shop there (`canopies`). The lettering is
  drawn once for each language into an atlas (`settlement::street_signs` in the scene crate).
- **Bike lanes and paths**: `timefly_core`'s `settlement::city::cycle_colours` tells how each
  country, and a few cities that differ from it, colours its cycle lanes, their crossings and its
  paths apart from the streets. The colours travel in the street `Style`. Lanes and tracks tagged
  on a street are drawn with its kerbs, and carried past side streets in the crossings' colour.
  Today's paved cycleways that the map draws as ways of their own come as paths in the street
  packs (`Road::cycleway`); `roads::grades::cycleways` draws each as its nearest street's track
  where one runs close beside it, and elsewhere as a wider path for both directions, with a
  dashed line, bicycle symbols, and paint where it crosses a street.
- **People on bicycles** ride the lanes and paths, and by the kerbs of the streets without any, in
  every year from 1900 that people did (`bike_racks::ridden`, by how much a country cycles then).
  They have the year's bicycles and clothes (`cyclists::dress`). The lanes have their riders first,
  the streets the rest (`transport::bikes::Riders`). Riders and what drives there see one another as
  `bikes::Vehicle`s: a bus or a cart moves out to pass (`buses::drive::bicycles`) or stays behind.
- **Street trees**: `timefly_core`'s `settlement::city::street_trees` tells which cities planted
  their streets in a year, how many of them, with what and behind which railing: a few recorded
  ones before 1850, all of them after. `timefly_settlement::street_trees` notes the sides of the
  streets as they are laid (`Row`) and plants them once the lamps, signs, awnings, racks,
  mailboxes, bins and hydrants are out, evenly from corner to corner. The railings are drawn with
  the street detail. The trees join the plant tiles over them (`plants::street_trees`), so they
  thin, sway and stand in the fly's way like any other.
- **Bicycle racks and corner bins** (`street_detail::bike_racks`, `street_detail::street_bins`):
  the maps record neither, so the core's `city::bike_racks` and `city::street_bins` tell how many
  a country has in a year and of which designs. Racks stand along the kerbs once the lamps, poles
  and stops do; bins go out after the signs, a few steps from a corner's. A rack and its
  bicycles are one of a few shared meshes a kind, drawn as entities of their own near the
  camera; bins join their chunk's shops.
- **Postal mailboxes** (`street_detail::mailboxes`): the maps the game carries record none
  either. The core's `city::mailboxes` tells which design and paint a country's have in a year,
  from 1850 on, and whether a second box for other mail stands beside them. The Earth is ruled in
  squares of 220 m; a square has one mailbox at most, at the corner nearest a spot fixed in it, so
  a city's are still there on the way back. Where lanes have no kerbs it stands against a corner
  house. They go out before the bins and join their chunk's shops too.
- **Fire hydrants** (`street_detail::hydrants`): not on the maps either. The core's `city::hydrants`
  tells which design and paint a city's or a country's have in a year, from 1803 on, and how much
  of a city has them above the ground; a country that keeps them under lids has none. They use the
  mailboxes' squares, at 85 m, along the kerbs that street trees use (`Row::kerb_points`), and go
  out after the bins and before the trees, so nothing that stood there before has moved.
- **LinkNYC kiosks** (`street_detail::link_kiosks`): the core's `city::link_kiosks` holds the
  city's own list of Manhattan's 1,227, at the Present only. Each goes to the kerb nearest its
  listed place, and along that kerb until nothing is in its way, before the mailboxes and bins
  are put out. Its body joins its chunk's shops; its screens are meshes of their own in four sets,
  each with one material (`settlement::kiosks` in the scene crate), which go on to the next picture
  every 8 s. The pictures are ads of the game's companies (`timefly_wording::ads::kiosks`) in turn with
  a tourist board's posters of landmarks not yet in the tally (`ads::posters`), each drawn
  from the landmark's own model. One is printed at a time, on another thread, or on the web a step
  in each frame, and few are kept.
- **Pigeons and crows on the wires** (`street_detail::wire_birds`): the core's `city::wire_birds`
  tells which crow a country's cities have, if any, and how many of the flocks on the wires are
  crows; the rest are pigeons. One wire in ten holds a flock, always the same one while its tile
  stays. The shell's `wildlife::wire_birds` draws the birds within 170 m of the camera and turns
  their heads to the fly.
- **Dumpsters and raccoons** (`street_detail::dumpsters`): the core's `city::dumpsters` tells how
  many squares of 190 m have an open dumpster (towns of the United States and Canada, from 1950).
  It stands by the wall of a building of 170 m² or more that faces no street, nearest a spot fixed
  in its square, as the mailboxes do; it goes out after the bins and joins its chunk's shops. It
  says itself where its raccoons are; the shell's `wildlife::raccoons` draws them. What they share
  with the birds on the wires is in `wildlife::street_animals`.
- **Squirrels** (the shell's `wildlife::squirrels`): the core's `city::squirrels` tells which kind a
  country's cities have, and since when. Each tile of trees by streets laid in detail keeps its
  pairs of broad trees with a gap of open air that a squirrel leaps (`meshes::climb` gives their
  wood); `timefly_wildlife::squirrels::route` is the way round through both.
- **Stick nests** (the shell's `wildlife::nests`): one in six of the tall trees where an eagle or a
  hawk perches holds its nest (the bald eagle's only within 2 km of water), and the tallest trees by
  streets laid in detail and in the landmark parks hold crows' nests, at least 110 m apart. Each lies
  where the leaves over the trunk end (`meshes::LEAVES_END`), and is gone before distance thins its
  tree out. The models and the sources are in `timefly_wildlife::nests`.
- **Ducks** (the shell's `wildlife::ducks`): the core's `fauna::ducks` says which kinds live at a
  place and year, and gives each tile of 36 m at most one party on still or slow water: its home,
  its round as a function of the clock, who dabbles, who dozes, the ducklings behind their mother,
  or its places on the bank. The shell looks at the tiles near the camera a few at a time, draws the
  parties and moves them aside for boats. A park's pond is drawn flat on a plane that touches the
  Earth at the park's middle, so `Ponds::level_m` raises its ducks with it toward the park's ends.
- **Hippos** (the shell's `wildlife::hippos`): the core's `fauna::hippos` gives each tile of 240 m at
  most one pod in a pool of a lake or a slow river, and each hippo's pose twice over, as a function
  of the clock: at rest in the water, and dancing on the bed, each by itself with moves that its
  own seed picks. The shell draws the first from above.
  Once the fly is the nymph under the water it eases them into the second, on the bed that `Waters`
  tells, and moves them aside for the nymph. It lists the pods' pools in `application::dive`'s
  `ClearPools`, and the dive's step clears the water's murk there, or the dance would be hidden.
- **Monkeys** (the shell's `wildlife::monkeys`): the core's `fauna::monkeys` says which kinds live at
  a place and year. Each tile of trees keeps its troops. Where trees whose trunks are bare at
  one height (`meshes::climb` gives their wood) stand in line with nothing in the way,
  `timefly_wildlife::monkeys::boughs` gives each of them side branches under its crown, drawn with
  the troop, with one grip to a branch. `monkeys::route` poses each monkey as it swings from grip to
  grip and flies across the gaps from tree to tree. The arms reach the grips by bending at the elbow
  (`monkeys::placed`).
- **Marine wildlife** uses the maritime core's seeded ocean encounters and virtual-clock
  poses. The ship plugin supplies the active grid and draws the animals, spray and wakes
  from a fixed pool. [Habitat rules and checks](docs/testing/m5/marine-wildlife.md).
- **Boats** (`ships/`): once the era's continental water pass is in, each vessel sailing at that
  age gets a route; the part entering the region is traced along every stretch of the drawn
  river the hull fits (`maritime::drawn::trace_all`) and on out through its estuary, offshore
  along the drawn coast, or round a lake, and boats travel it as a function of the clock, with a wake.
  Wooden hulls carry their planks along the sheer, and spars their grain (`timefly_ships::timber`).
  Settlements at water moor the craft of the nearest route (`ships::harbour`). The boats of
  boating places (`ships::boating`) have rowers whose oars and bodies keep one stroke
  (`timefly_ships::craft`, with a module for each kind). The Mississippi's packets, its showboat and the
  Natchez (`timefly_ships::steamboat`) turn their paddle wheels as they go. It also runs harbour ferries, with the floating
  landings (`timefly_ships::landing`) or the slips and ferry houses (`timefly_ships::slip`) they call at. Submarines
  (`timefly_ships::submarine`, one row of measures a type) show only their periscope, its foam and a dim
  shape from the air, and their whole hull to the nymph under the water. A date or region
  change despawns every boat before the new world shows, and `world_consistency.rs` tests that
  settlements and boats always follow the grid on screen.
- **Flight** (`fly_camera.rs`): the dragonfly's region flight and chase camera. Speed scales with
  height above the ground, and the fly collides with the drawn ground, water, trunks and boulders.

### UI and diagnostics

`ui/` holds the time slider, the captions (`ui::caption`: one fading line in the lower third
naming the culture or geologic epoch below the fly, chosen by the core's `caption_step`, and held
back while a transition line or the cloud shows), loading and failure status, credits (`Esc`), altitude, position and
compass readouts, the regional minimap (`?`: the land and water of the 7 × 7 regions round the
current one, read from the region's apron and turned heading-up; while it shows, a view from
straight above and over 8 km up also names the cities below, `globe::political::region_names`), frame-rate and polygon
counters, and bug shots (`F12` or the camera button saves a screenshot plus a JSON pose that
`--from-shot` can restore; on the web, a download without the JSON). The link button beside it copies a
shared link (`ui::share_link`): the same pose packed into the web game's `?view=` by `session::snapshot::link`,
which `--from-shot` also reads. The link holds the region's spec and the fly and camera to the bit,
and a checksum of the ground's generation inputs, so a build that makes it from others says so; the camera
is held all the same, unless the new ground is over it.
Old links must keep opening: a change to the fields takes a new version. Its fonts (`scene::fonts`) are subset
OFL fonts embedded in the binary with `include_bytes!`, the same bytes natively and on the web,
and a test checks every string the UI draws against each font's glyphs.

`diagnostics/` records each session (build, platform, adapter, outcome) with a lock, keeps a log
file natively and `localStorage` records on the web, holds a ring buffer of recent events, and
shows a "didn't close normally" notice on the next launch after a crash. Nothing is uploaded. When
the browser takes WebGL away from the page (`webglcontextlost`), the game stops, says so, and
reloads once the player closes that notice: wgpu would draw on into nothing.

### Sound

`audio` plays the game's sounds through Kira (`bevy_kira_audio`; Bevy's own audio feature
stays off) on channels each on a track whose volume control is one of the player's two volumes, so
a sound keeps its own level beneath it: the ambient volume for the beds, the hush under water and
the music, the effects' for the struck sounds, the placed loops and the strokes under water. `M`
mutes, `-` and `=` step both volumes, the touchscreens' sliders (`ui::sound_panel`) set each, `N`
turns the ambient beds and the music off and on (the placed loops and effects play on), and all of
it is remembered as `"sound"` in the player's settings file (`settings`); `--ambient=on|off`
overrides `N`'s setting for one launch. Short struck sounds are synthesised in code
(`audio::synth`); recorded sounds are Ogg Vorbis files in `assets/sounds/`, loaded when needed and listed with
source and licence in `data/sounds/manifest.json`, which a test holds to the files and the
credits. Benches, headless tools and capture tours never open the audio device
(`audio::plays_sound`). On the web `web_startup.js` resumes the audio context at the first
click or key press, as browsers require; it finds the context through the Web Audio
prototype, since the generated loader keeps its own copy of the `AudioContext` constructor.
The browser's sound is made on the page's main thread, which a long frame holds up, and more so with
WebGL, so `web_startup.js` also queues it (`installAudioQueue`): 0.1 to 0.35 s ahead, as long as the
latest hold-ups were, with no two blocks at once.
A sound file that fails to load for a passing reason (a 503 from Pages) is asked for again
(`audio::retry`), and the ambience fades in over 6 s when its first bed starts.

Sounds in the region are placed: anything may send `audio::SoundAt` (a `Voice`, which is a
`Cue` at a pitch and level, from a region-local point) for a one-shot, or give an entity an
`audio::SoundLoop` for a continuous source. `audio::place` hears them from the region camera,
quieter with distance (`mix::distance_db`, out to each voice's reach) and panned to their side;
it keeps only the six loudest loops and spaces repeats of one cue, so a herd that notices the
fly together doesn't sound as one chord. Animals call when their
attention response starts a display (`wildlife::voices` maps each model to its voice; extinct
animals borrow a living relative's call, slowed for size), llamas spit, clawing bears rake
bark, and each penguin colony's spot carries a din loop. Cue files load once the first region
is shown, so the first dive doesn't compete with the globe's downloads.

Every big animal that walks (from about 35 kg, `timefly_wildlife::weight`) is heard to tread:
`roam::Party::take_footfalls` tells each foot as it lands, `wildlife::roaming` and
`wildlife::aquatic` (crocodiles) send it as an `audio::Footfall`, and `audio::footfalls` plays a
thud made in code for its kind of foot (pillar, hoof, pad or claw) and the weight on it: a sauropod's
is deep and carries 260 m, a tiger's soft and heard from close by. A foot set down in water splashes,
and at most ten steps sound at once.

Vehicles carry loops: a train's engine chuffs, hums or drones at a rate that follows its speed
and whistles, sounds its horn or rings its bell as it comes on (`railways::traffic`); cable
cars and ropeway cabins, moving aircraft (jets or propellers, quieter taxiing) and boats under
way (engines by hull length, oars, sailing ships' creaking timbers) sound too. A loop on an
entity that moves by its transform is marked `audio::Carried`, and `place::follow_carriers`
keeps its place on the entity (silent while hidden).

The earth sounds too (`volcano`): each geyser's spring bubbles and its eruption roars as it
starts (deeper for taller geysers), each drawn vent carries a loop (a plume's rumble, a lava
lake's gloop, a fumarole's hiss), restless volcanoes belch on a rhythm of their own, and lava
fountains boom as they burst. Code with only `Commands` sends a one-shot with
`audio::play_at`, which drops it where the sound messages aren't registered.

Over the globe `audio::music` plays an original score, "Deep Time". It is kept as notes, a MIDI
file written by `tools/music/compose.py` and compiled in, and `timefly_score` performs it as it
plays, on an effect that sits on the music's track and writes the sound on Kira's audio thread.
Its orchestra is 93 short recordings of single notes (2.2 MB, about 29 MB in memory), cut by
`tools/music/build_instruments.py` from CC0 libraries and fetched four at a time once the globe
is up, and only if the music would be heard. It fades out as a descent meets the cloud and takes
up again, clear of it, from the start of the section it had reached.

"Deep Time" has the present, where the game opens, and the ages before people. For the years
between, a piece of their own takes over as the time slider turns to them: `audio::age_music` has the table of years and
waits until the slider has rested in a stretch for 0.7 s. There are 22
(`tools/music/compose_ages.py`), about half a minute each, round and round: seven for the time from
the first people to 1800, fifteen since. A piece's files (0.2 to 1 MB) are fetched when it is
turned to; the one before plays on until they are there, then makes way within about a second. The
electric and electronic instruments among them are made up (`tools/music/machines.py`).

In the clouds a short piece plays, about 15 s round and round, while the fly waits for a region:
at the end of a descent, in a hop, in a time jump. There are 31 (`tools/music/compose_clouds.py`),
one for each part of the world back to 3000 BCE (the Americas have others while their own
peoples hold them), one for people everywhere before that, back to
100,000 years ago, and one for the ages before people, whose instruments are made-up animals'
voices (`tools/music/beasts.py`). `timefly_core::settlement::world_parts` says which a place and
age belong to, and `audio::cloud_music` looks ahead to the region that comes next, so that the
piece's few files (0.1 to 0.5 MB) arrive while the fly still descends, and waits out clouds of
about a second in silence. A flight taken up again, or one to a shared view or the player's own
place (`ResumeDescent`), has the piece of the place it goes to from the first second of its descent
over the globe, since that is all one wait for the region. Only one cloud's piece is kept in memory, and one age's. The performer has
a chair for "Deep Time", one for the cloud's piece and two that the ages' take in turn, so one dies
away as another starts.

The web page's loading screen has music too, once a click or a tap lets it: the globe's waltz played
by the clouds' animals, then the first people, then the orchestra, whose part goes round until the
game is ready. The performer is still in the wasm the page is fetching, so this one is a recording,
`packaging/web/loading-music.mp3` (0.7 MB, fetched only when asked for), which
`tools/music/compose_loading.py` writes with its MIDI file. `packaging/web/loading-music.js` plays
it through Web Audio, which carries on while the engine's start blocks the page, at the player's own
volume and switch. `audio::music::relieve_the_page` ends it as the globe's music starts.

To hear a change to a score without the game: `cargo run --release -p timefly_score --example
render out.wav [score.mid]`; a piece that goes round is played twice, to hear its seam.

Under everything in the region, `audio::beds` plays long ambient loops mixed from what is around the fly. A
few times a second `beds::survey` reads the region's coarse inner field within 2.5 km (nearest
shore, river and lake shore, the shares of sea, ice, built land and each biome) and the nearest
rapids boulder; `beds::levels`, pure rules, turns that, the height above ground, the speed and
the age into a level per bed: wind always (synthesised), surf or open sea, rivers, rapids,
lakes, ice, the land's life by biome and era (songbirds from 50 Ma, jungle and cicadas from
66 Ma, crickets from 240 Ma, frogs by fresh water), and towns. Life fades fast with height; at
most five beds play beside the wind.

A town from the 1929 stop on plays a street or market recorded where its language is spoken.
`timefly_core::settlement::languages` gives the language group of a place: that of the nearest
recorded city's country, with Australia told by its outline and India, Sri Lanka, Nigeria, Mali,
Sudan and Uganda split where their language families meet. `audio::streets` gives each group its
recording, or a neighbour's where no free one was found. Before 1929 a town has a market's voices
and hooves, except the Americas' own towns, which have talk in Tapirapé, a Tupi language of
Brazil. The game has no cars, so no recording may have motor traffic or horns. These town
recordings load when first wanted and are dropped when the next town's is.

The game's own moments are synthesised at startup (`audio::synth::Gesture`) and played by
`audio::gestures`: a gust and a dragonfly darting off once at launch (on the web, at the first
click, when the browser lets audio start), a falling rush as a dive commits and a rising one as
a climb starts (`NavPhaseChanged`), a soft tick when a slider or key time change passes a stop
(`TimeChanged`, at most one every 60 ms), and a shutter when a bug shot is named (`LastShot`).

## Native and web

The same code builds for both targets. The main differences are:

- **Concurrency.** Natively, region generation and the water pass run on Bevy's task pools.
  Desktop browsers default to a dedicated worker, and so do phones and tablets whose browser
  reports 8 GB of memory or more. Others default to time-boxed slices on the page. Use
  `?worker=0` for page slices or `?worker=1` for the worker.
  [The JavaScript pump](packaging/web/region-worker.js) transfers buffers and yields between
  30 ms slices so the engine can receive cancellation. The shell's `region::worker` link
  assigns request IDs to regions and water passes. Refinement names the exact pass whose
  inputs match. A pass has a page waiter, one or more regions waiting on its replica, or both.
  Cancelling the last owner stops the pass and releases its input keys for eviction.
  The page discards retired replies by header before decoding their grid or era. The page keeps the generation inputs while
  waiting. While it is busy the worker says so about once a second. A broken link, or 20 seconds
  on the load clock without a sign of work, retires the worker; its start may take as long as any
  download of its engine's size. Outstanding jobs can then restart through the page's sliced runners.
  Another worker takes the place of one that died or fell silent, after the waits of
  `asset_retry::PATIENT_DELAYS_S`, which start over once a worker has finished a pass or a region.
  The page does the work until the new worker is ready.
  The worker keeps the grids of its last regions and places their settlement tiles
  (`timefly_settlement::remote`): the page sends the survey frames a tile reads and awaits at
  most two tiles, nearest first, and region work goes ahead of them. A region the worker did not
  make, one with the Great Wall in it, or a lost worker leaves the tiles to the page, which
  places them in 1 ms a frame.
  While the fly is in a region the worker makes its likeliest neighbours ahead of need
  (`region::early`; the positions are fixed, `flight::hop::early_neighbour`): 5 on a phone or
  tablet, 8 elsewhere, 43 MB each. The script opens a file for each in the browser's private file
  system and the engine keeps them there (`timefly_worker::shelf`), so a hop, or the way back,
  reads its region instead of making it. They go when the player leaves for the globe, picks
  another region or moves in time; files left by a closed page go at the next visit. Where the
  browser has no such files or too little room, and wherever the page makes the regions, a
  neighbour is made when the fly nears the edge, as natively.
- **Tracing spans.** The `system-spans` feature wraps every system in a span on native builds only.
  On the web those spans would leak browser memory, and CI checks the wasm build has none.
- **Storage and files.** Native builds use the platform's log, data and pictures folders and
  remember window geometry. The web uses `localStorage` and browser downloads. Both save the
  flight as it goes (`resume`: a bug shot's sidecar in the state folder's `resume.json`, or
  `localStorage`'s `timefly.resume`) and restore it at the next plain launch through the
  bug-shot repro's steps. What the fly has seen is kept the same way (`discoveries`: a line of JSON for each
  sighting, added to `sightings.jsonl` or `timefly.sightings`). A shared link (`?view=`) opens through them too, and leaves the
  address at the player's first input, so that a reload resumes their own flight.
- **Build.** `cargo run --profile web-release --target wasm32-unknown-unknown -p timefly` from
  `crates/timefly` serves the app locally through `wasm-server-runner`. The Pages workflow builds
  the same profile, runs `wasm-bindgen`, and assembles `packaging/web/index.html` with the baked
  assets.
- **Two graphics backends.** Bevy has room for one in a build, so the workflow builds the game
  twice: `timefly` with the `webgpu` feature (the default) and `timefly_webgl` with `webgl` in its
  place. The page asks for a WebGPU adapter and loads the one that fits; `?graphics=webgl` (or
  `webgpu`) asks for one by name. A browser with neither gets a message and no build. WebGL2 has
  no storage buffers, so under `webgl` `gpu_table` keeps each one's bytes in a texture and gives
  the shaders the `TABLE_TEXTURES` def, under which they read it there. It also promises only 16
  textures to a pipeline (the ground, the globe and the scatter use all of them, so a new one
  there needs a place), one sampler to a texture, one shadow cascade and one sun, no sample masks
  or depth prepass, and levels of detail that change at once, not in a crossfade (`webgl`). Where
  WebGL2 runs without a graphics card, the driver builds a shader's machine code at its first
  draw, so `warmup` makes the region's pipelines there but draws nothing with them. So the Pages
  check runs the WebGPU build to a globe, but the WebGL2 one only until it has built the globe's
  scene.
- **Survey streaming.** The game uses local indexes to choose packs by location and date.
  For the browser, `lib.rs` registers four Bevy asset sources. `modern://`, `osm://`, `ohm://` and
  `railways://` resolve to the corresponding [pinned commits](data/README.md#survey-storage) on
  `raw.githubusercontent.com`. The settlement and political map loaders request geometry
  directly from those sources. Pages serves the tables, audits and credits and excludes the packs.
- **Native downloads.** During play, `downloads.rs` wraps Bevy's file reader before the asset
  plugin starts. For a missing file it checks the verified cache before trying HTTPS.
  The three survey manifests authorize downloads from the same commits as the browser.
  `data/railways/packs.json` does so for the raw railway tiles, which the browser gets compressed
  from `railways-web/` at the same commit. `data/native_downloads.json` pins the terrain manifest on Pages.
  That terrain manifest pins the overview and regional grids.
  Six concurrent workers share a connection pool. Downloads and cache reads
  are size-limited and checked against SHA-256. Each cache entry is named by digest and published
  by atomic rename. Existing local files always go through the game's normal loaders.
  `downloads::ahead` fills the same cache with the OpenHistoricalMap roads and regional borders
  that a slim install leaves out: four at a time, closest to the fly first. It stands aside while
  the game waits for a download, holds back after a failure, and carries on at the next launch.
  Set `TIMEFLY_OFFLINE=1` to disable HTTPS. Benchmarks, background captures and headless checks
  bypass the wrapper and need local packs for surveyed scenery. With `--game-cache` the picture
  tools `region_tour` and `globe_shot` use it too, without the downloads ahead of need, and
  `region_tour` waits for a shot's files before taking it. The assets folder then needs only what
  Git holds and the baked globe and climate.
- **Linux packages.** CI builds slim packages by default; full packages are opt-in via the
  `full` `workflow_dispatch` input. Full packages ship all runtime surveys. Slim packages retain dated
  OSM roads, industry, piers and the globe's borders. They download OpenHistoricalMap roads,
  regional borders, modern streets, buildings, world tables, terrain grids and rail files as needed.
  Only the slim Flatpak adds network permission. The `arch` input picks x86-64 (the default, and
  what tags build) or ARM64, each built on a GitHub runner of that architecture. The baked data
  always comes from x86-64, so that every install holds the same bytes as the web game.
- **Mac download.** `mac-package.yml`, run by hand on main, cross-compiles the game on Linux with
  `packaging/macos/cross.sh`: stub libraries made from the names in
  `packaging/macos/system-symbols.txt` stand in for Apple's SDK, so a system function that is not
  listed fails the link. It packs the slim tree as `Time Fly.app` with `packaging/macos/package.sh`, and
  `packaging/macos/publish.sh` gives every build a release of its own, which is never changed. The
  README's install command, the only `zsh` block there, resolves the latest release once; the
  script runs it against the new release before that becomes the latest. So no other release of
  this repository may be marked as the latest. The program has only the linker's ad-hoc signature,
  which macOS accepts because `curl` sets no quarantine mark.
- **Mac updates.** Each release also holds `time-fly-app.json`, the commit, size and SHA-256 of its
  archive. At launch the packaged app (`updates`) compares the latest release's commit with the one
  in its own `Info.plist`, and `ui::update_notice` offers the release if they differ, so marking an
  older release as the latest takes players back to it. A click downloads the archive, checks it,
  and unpacks it with macOS's `tar` beside the installed app. A running game still reads its app's
  files, so the two are swapped, by renaming, only when the game's world is torn down, which every
  quit does (`InstallOnTeardown`). If the player chose to restart, `main` then opens the new one. A
  failure leaves the old app. `TIMEFLY_OFFLINE=1` turns the
  check off. To try an update without publishing one, compile with `TIMEFLY_STAND_IN_RELEASES` set to
  the address of a server that answers as GitHub's releases do. It may be plain HTTP.
- **Newer map data.** A packaged game can draw newer surveyed streets, railways, buildings,
  industry, golf courses and power lines than its package was made with. The binary holds its package's commit
  (`TIMEFLY_PACKAGE_COMMIT`), and `updates::data` asks the release `map-data` for the list with that
  name: the commits and hashes of the tables and packs to use, in place of the compiled ones
  (`downloads::map_data`). The tables that differ are downloaded in the background and all of it
  takes effect at the next launch. After two launches in a row that don't end well, the game goes
  back to its package's data, until there is another list. The borders, water, coasts and ground
  stay as in the package, because other files or compiled data must agree with them.
  `map-data.yml` runs when that data changes on main or a Mac package is published. It checks out
  the latest Mac package's code, reads the changed packs with it and lays out some of their
  settlements and tracks (`newer_packs_tests` in `timefly_settlement`, `newer_tiles_tests` in
  `timefly_railways`), and only then publishes the list
  (`packaging/map_data_list.py`). Data that this code can't read needs a new package.
  To try it all without publishing, also compile with `TIMEFLY_STAND_IN_REPOSITORIES` set to the
  address of a server that has files as `raw.githubusercontent.com/adsouza` does.
- **Terrain and railway pins.** Pages checks the terrain pin, and package staging checks both.
  After an intentional dataset update, verify
  the raw bake with `python3 packaging/check_railways.py crates/timefly/assets/railways`.
  Full Linux builds run `packaging/stage_railways.py` to compress each tile. The browser's
  copies in Time Fly Data were made with it too, and CI compares them with the raw tiles.
  Regenerate the terrain manifest's pin from the staged assets with
  `python3 packaging/native_downloads.py _site/assets --write` so its hash covers the wire bytes.
  To smoke-test the deployed data with a temporary cache, run
  `cargo test --locked -p timefly --lib downloads::tests::pages_then_offline -- --ignored`.
- **World tables.** Both targets load the tables in `data/fetched_tables.txt`. Desktop does so
  before play. The web game starts once it has those in `data/globe_tables.txt`, a few MB of the
  155, and the rest come behind the globe: no region or river is worked out until they are
  in (`packed::all_in`), and a dive before then says what it waits for.
  The large baked ones are kept in Time Fly Data and pinned in `data/tables/`.
  `packaging/fetch_tables.py` puts them under `data/`, where tests, examples and the packages
  need them (`data/tables/README.md`).
  The core build script records each path, byte count and SHA-256. The shell supplies bytes
  to `packed::TableBatch`, which verifies them and publishes the complete set atomically, once
  per process (on the web, the globe's own set before it): the core's one ambient global (spec §19). Either loader fails with a
  `tables::TablesError` that names the table.
  Tests and examples that call core APIs without a game session have fixtures through the
  dev-only `test-tables` feature. The core does no filesystem or network I/O.
  The browser fetches `assets/tables/` at startup, where Pages has each compressed, and its loading screen counts what has
  arrived (`tables::arrivals`; a new folder of tables needs a name there). On desktop, Cargo runs prefer the source
  checkout's `data/` and full packages supply `assets/tables/` beside the executable.
  For missing files, `tables::native` checks the digest cache, then the repository that keeps the table: Time Fly Data at its pinned commit, or this one at the last Git revision
  touching the tables when known. Only verified downloads
  enter the cache. Tools and benchmarks read local files only, but for the picture tools
  with `--game-cache`. Offline play can use cached files.
  Run `cargo test --locked -p timefly --lib tables::native::tests::cold_start_then_offline -- --ignored`
  to exercise a fresh cache, an offline restart and repair of a corrupt entry.

## Testing

Use the [survey test setup](data/README.md#survey-tests) in a fresh checkout. CI fetches
modern and OpenHistoricalMap packs for the affected jobs. The bake tests also need the
political polygon shards. The live survey check exercises downloads and offline replay
with `cargo test --locked -p timefly --lib -- --ignored --exact downloads::tests::buildings_then_offline`.

- **Unit tests** sit next to the code (`tests.rs` modules), mostly on the pure functions. Property
  tests use `proptest`.
- **Golden fixtures** in `crates/timefly_core/tests/fixtures/` pin the binary formats, the noise
  functions and the water pass, shared with the Python side.
- **Integration tests** in `crates/timefly/tests/` run the real plugins headless against the tiny
  committed bake in `crates/timefly/tests/assets/`. These cover data loading, region loading,
  plants, the benches, crash detection and shader compilation through `naga`. Headless
  settlement and ship systems (`add_headless_settlement_systems`, `add_headless_ship_systems`)
  let the consistency tests drive settlements and boats without a renderer.
- **Browser shader check:** `tools/dev/tint-check.sh` compiles every composed shader variant with
  Tint, Chrome's WebGPU shader compiler, through Dawn's Node bindings (`tools/shader-check/`, no GPU
  needed). Tint enforces rules `naga` skips (fragment-stage uniformity for derivatives, f32 literal
  range), and one shader it rejects leaves the web build black. For WebGL2, `shader_compile` writes
  every variant as the GLSL that wgpu hands the browser.
- **GPU tests** (`region_gpu`, the globe fixture's render test) are `#[ignore]`d and need an
  adapter. CI runs them all on Mesa Vulkan but `the_gpu_frame_time_is_measured_on_this_gpu`, which
  needs a real GPU's timestamps.
- **Real-data tests** are `#[ignore]`d tests that read the full bake. `tools/dev/real-data-tests.sh`
  keeps the list of which ones CI runs, and CI's `real-data` job bakes (with caching) and runs them:
  the core suite in two shards balanced by the script's cost table (tests that build the same
  continental passes, its `SHARE` units, stay on one shard, since a test process builds each pass
  once), and the rivers' older courses (its `RIVER_HISTORY`) only on pushes to main and on PRs that
  touch river-drawing code or data.
- **Bake tool tests** run `pytest` over `tools/bake/tests` and `packaging` in required PR CI and the Linux package workflow. Both fetch the pinned city and Natural Earth inputs for the table reproducibility tests.
- **Examples** in `crates/timefly/examples/` render review images: `globe_shot`, `region_tour`,
  `ui_tour`, `plant_sheet` and `coastline_diagnostic`. `town_draws` counts the draw calls a dense
  town adds under the web renderer's limits. Keep the notes in [docs/testing](docs/testing/README.md)
  and publish [reference screenshots](docs/testing/README.md#reference-screenshots) in Time Fly Data.

CI (`ci.yml`) runs formatting, Clippy, the test suite, the browser shader check, a wasm build
check, the benches headless and the real-data job. Builds use the `ci-test` profile. The optional pre-commit hook in `.githooks/`
(`git config core.hooksPath .githooks`) runs the water shader's tests when a `.wesl` file is
staged and, on a Mac, every GPU test when a shader or the ground it draws changes.
The pre-push hook there refuses a branch that changes a crate whose unit tests nobody has timed.
`tools/dev/test-times.py --record` times them and fails on slow ones: a test over 10 seconds, or
over 20 seconds of new tests in one branch. The hook itself builds nothing.

## Where to start

- To change what the player sees, find the pure decision in `timefly_core` or the module's pure
  function first. The Bevy system around it is usually a thin gather and apply.
- To change a shader that has a CPU twin, change both and run the tests that compare them.
- To add a culture, settlement or vessel fact, edit the committed table in `data/culture/` with
  its citation (rebaking with the matching `timefly-bake` subcommand where one produces it), and
  run the core's table tests.
- For survey packs, follow the [data publication order](data/README.md#publishing-surveys).
- To add a bake-tool dataset, pin it in `data/sources.json`, bake it in `tools/bake`, document it in
  `data/README.md`, and add its credit to `crates/timefly/assets/credits.txt`.
