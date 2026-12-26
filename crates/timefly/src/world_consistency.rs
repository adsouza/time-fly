//! Settlements and boats follow the shown world (M5 plan Task 14): whatever the region job does
//! (a request superseded mid-generation, a hop to a neighbour and back, a reload at the same
//! pose, a generation that times out), the settlements and the boats drawn are those of the
//! region grid on screen, and only of it.
//!
//! The region job's own half is tested in `region/job.rs` (`finish_step`) and
//! `tests/region_loading.rs` (a superseding request wins; a neighbour never replaces the shown
//! grid). This module drives the other half, the settlement tiles and the boats, headless, with
//! the region job's outputs as it writes them: the shown grid (through [`PlantView`], which
//! `sync_plant_view` copies from the terrain scene), [`RegionSnapshotChanged`] the frame a new
//! date's region is shown, and the era's vessel routes once its continental pass is in (a
//! stand-in for [`HydroCache`](crate::hydro::HydroCache), which needs the globe).
//!
//! Every case runs on a region round Mohenjo-daro (Lima for the uninhabited land) whose land is
//! one of: uninhabited (before people), pre-farming camps, a floodplain, dense farmland, a channel too narrow for the boat,
//! and water no river joins.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use bevy::asset::AssetPlugin;
use bevy::math::{DVec2, DVec3};
use bevy::prelude::*;
use proptest::prelude::*;
use timefly_core::deep_time::YearsBp;
use timefly_core::formats::{DType, Grid, GridKind};
use timefly_core::geo::{geo_to_render, latlon_to_geo};
use timefly_core::landuse::{DEFAULT_DENSITY_SCALE, LandUseSteps};
use timefly_core::maritime::routes::Route;
use timefly_core::maritime::shipped_vessels;
use timefly_core::region::biome::{BiomeClass, vegetation_era};
use timefly_core::region::grid::encode_river;
use timefly_core::region::grid::{Field, RegionGrid, RegionSpec};
use timefly_core::region::{APRON_SIZE_M, REGION_SIZE_M};
use timefly_core::settlement::{Tier, bce_age};
use timefly_core::terrain::LodSettings;
use timefly_core::vegetation::continent::Continent;

use crate::landuse::LandUse;
use crate::region::RegionSnapshotChanged;
use crate::scene::PlantView;
use crate::settlement::material::SettlementMaterial;
use crate::settlement::tiles::{SettlementSource, place_settlement_tile};
use crate::settlement::{
    SettlementBuilding, SettlementSettings, SettlementTileEntity, SettlementTiles,
    add_headless_settlement_systems,
};
use crate::ships::{Ship, Ships, VesselRoutes, add_headless_ship_systems, boat_pose};

/// The river's centreline runs along z = this (m), 5 km south of Mohenjo-daro (at the centre),
/// so the town stands on dry ground.
const RIVER_Z_M: f64 = 5_000.0;
/// The ground stands this high (m); the river's water at 10 m.
const PLAIN_M: f32 = 11.0;
const WATER_M: f32 = 10.0;
/// The camera's place (region-local metres): between the town and the river.
const CAMERA: DVec2 = DVec2::new(0.0, 2_500.0);
/// The clock at which boat positions are compared (s).
const CLOCK_S: f64 = 1_000.0;

/// The land a test region holds.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
enum Land {
    /// Lima 24,000 years ago: no one has reached the Americas yet.
    Uninhabited,
    /// 9000 BCE, before farming reached the Indus (7000 BCE): HYDE has people, only camps.
    Camps,
    /// 2260 BCE, ground a metre over a broad river: raised villages and the boat.
    Floodplain,
    /// 2260 BCE, HYDE's cropland everywhere and people at 100 per km², by the river.
    Farmland,
    /// 2260 BCE, the river a 4 m channel: too narrow for the 3 m hull to keep clear of its banks.
    NarrowChannel,
    /// 2260 BCE, a lake no river joins, where the river would be.
    DisconnectedWater,
}

impl Land {
    /// The region's centre: Mohenjo-daro, but for the uninhabited land, Lima.
    fn centre(self) -> (f64, f64) {
        match self {
            Land::Uninhabited => (-12.05, -77.04),
            _ => (27.32917, 68.13889),
        }
    }

    fn age(self) -> YearsBp {
        match self {
            Land::Uninhabited => YearsBp(24_000.0),
            Land::Camps => bce_age(9000.0),
            _ => bce_age(2260.0),
        }
    }

    /// The river's half width (m), if it has one.
    fn river_half_width_m(self) -> Option<f64> {
        match self {
            Land::Floodplain | Land::Farmland => Some(60.0),
            Land::NarrowChannel => Some(2.0),
            _ => None,
        }
    }

    /// HYDE's steps for the region (none: the region reads no HYDE), as `[density byte,
    /// cropland byte]` everywhere over two steps bracketing its age.
    fn landuse(self) -> Option<LandUseSteps> {
        let (ages, fill) = match self {
            // 10^(80/40) − 1 = 99 people per km², no cropland.
            Land::Camps => ([bce_age(9500.0), bce_age(8500.0)], [80, 0, 0, 0]),
            Land::Farmland => ([bce_age(2500.0), bce_age(2000.0)], [80, 200, 0, 0]),
            _ => return None,
        };
        let mut steps = LandUseSteps::new(&ages, DEFAULT_DENSITY_SCALE);
        for age in ages {
            let grid = Grid {
                kind: GridKind::LatLon,
                dtype: DType::U8,
                channels: 4,
                width: 8,
                height: 4,
                data: fill.repeat(32),
            };
            assert!(steps.insert(age, Arc::new(grid)));
        }
        Some(steps)
    }
}

/// The region of `land` at `age` round its centre ([`Land::centre`]): a hot plain [`PLAIN_M`] up, with the
/// land's water near z = [`RIVER_Z_M`] from x = −100 km to the sea east of x = 100 km (the
/// river's texels as the generator writes them, flow freed as on the shown grid).
fn region(land: Land, age: YearsBp) -> Arc<RegionGrid> {
    let (lat, lon) = land.centre();
    let spec = RegionSpec::new(geo_to_render(latlon_to_geo(lat, lon)), age, 1);
    let era = vegetation_era(age) as u8;
    let n = (spec.inner_res * spec.inner_res) as usize;
    let mut inner = Field::dry(
        spec.inner_res,
        REGION_SIZE_M,
        vec![PLAIN_M; n],
        vec![[BiomeClass::HotDesert as u8, era, 0, 0]; n],
    );
    for e in inner.ecology_mut().iter_mut() {
        *e = [0, Continent::Eurasia as u8, 60, 255];
    }
    let res = inner.res();
    let wave = std::f64::consts::TAU / 30_000.0;
    let spacing = inner.spacing_m();
    for row in 0..res {
        for col in 0..res {
            let (x, z) = inner.local_of(row, col);
            let i = (row * res + col) as usize;
            if x > 100_000.0 {
                inner.elevation_m_mut()[i] = -5.0;
                inner.water_level_m_mut()[i] = 0.0;
                continue;
            }
            if x < -100_000.0 {
                continue;
            }
            let centre = RIVER_Z_M + 2_000.0 * (wave * x).sin();
            let slope = 2_000.0 * wave * (wave * x).cos();
            let offset = (centre - z) / (1.0 + slope * slope).sqrt();
            match land.river_half_width_m() {
                Some(half_width) if offset.abs() <= half_width + 2.0 * spacing => {
                    inner.elevation_m_mut()[i] = WATER_M - 3.0;
                    inner.water_level_m_mut()[i] = WATER_M;
                    inner.river_mut()[i] =
                        encode_river((half_width - offset.abs()) as f32, 0.0, 0.0, offset as f32);
                }
                None if land == Land::DisconnectedWater
                    && (x.abs() < 3_000.0 && (z - RIVER_Z_M).abs() < 1_000.0) =>
                {
                    // Standing water: a lake's level, no river.
                    inner.elevation_m_mut()[i] = WATER_M - 3.0;
                    inner.water_level_m_mut()[i] = WATER_M;
                }
                _ => {}
            }
        }
    }
    inner.free_rivers();
    let an = (spec.apron_res * spec.apron_res) as usize;
    let apron = Field::dry(
        spec.apron_res,
        APRON_SIZE_M,
        vec![PLAIN_M; an],
        vec![[BiomeClass::HotDesert as u8, era, 0, 0]; an],
    );
    Arc::new(RegionGrid {
        spec,
        inner,
        apron,
        boulders: Vec::new(),
    })
}

/// The continental route over `grid`: 10 km chords along the river's line to the sea.
fn route(grid: &RegionGrid) -> Route {
    let basis = grid.spec.frame().basis();
    let points = (0..=22)
        .map(|k| {
            basis
                .local_to_dir(-100_000.0 + 10_000.0 * f64::from(k), RIVER_Z_M)
                .0
        })
        .collect();
    Route::new(points, true)
}

/// The era's routes, once its continental pass is in: what `route_vessels` writes, for the
/// Indus boat (the cases are the Indus slice's; the other river craft's routes are the same
/// mock route and would only crowd it).
fn routes_for(grid: &RegionGrid) -> VesselRoutes {
    let age = grid.spec.snapshot;
    VesselRoutes {
        age: Some(age),
        routes: shipped_vessels()
            .iter()
            .enumerate()
            .filter(|(_, v)| v.id == "harappan-river-boat" && crate::ships::sails(v, age))
            .map(|(k, _)| (k, Ok(route(grid))))
            .collect(),
    }
}

/// A headless app with the settlement tiles (one placed per frame, so a generation spans many
/// frames) and the boats, and `landuse` as the region's HYDE.
fn app(landuse: Option<LandUseSteps>) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Image>()
        .init_asset::<Mesh>()
        .init_asset::<SettlementMaterial>()
        .init_asset::<StandardMaterial>();
    add_headless_settlement_systems(&mut app);
    add_headless_ship_systems(&mut app);
    app.insert_resource(SettlementSettings {
        budgeted: Some(Duration::from_millis(1)),
        block_crowds: false,
        ..default()
    });
    if let Some(steps) = landuse {
        app.insert_resource(LandUse::with_steps(steps));
    }
    app
}

/// Shows `grid`, as the terrain scene does once the job's region is active.
fn show(app: &mut App, grid: &Arc<RegionGrid>) {
    app.insert_resource(PlantView {
        grid: grid.clone(),
        settings: LodSettings::region(),
        camera_local_m: DVec3::new(CAMERA.x, 60.0, CAMERA.y),
        heading: DVec2::new(0.0, -1.0),
    });
}

/// Shows `grid` as a new date's region: [`RegionSnapshotChanged`] from the shown one, then the
/// grid.
fn change_date(app: &mut App, from: &RegionGrid, grid: &Arc<RegionGrid>) {
    app.world_mut().write_message(RegionSnapshotChanged {
        from: from.spec.snapshot,
        to: grid.spec.snapshot,
        spec: grid.spec,
    });
    show(app, grid);
}

/// Leaves the region (back to the globe, or a load that failed with nothing shown).
fn leave(app: &mut App) {
    app.world_mut().remove_resource::<PlantView>();
}

/// What the world shows: every building drawn (its tile, place, form, kit, seat and platform)
/// and every boat (its vessel, slot, phase and place on the clock at [`CLOCK_S`]).
#[derive(Clone, Debug, PartialEq)]
struct Shown {
    buildings: Vec<String>,
    boats: Vec<String>,
}

fn shown(app: &mut App) -> Shown {
    let tiles = app.world().resource::<SettlementTiles>();
    let mut buildings: Vec<String> = tiles
        .shown()
        .flat_map(|(k, t)| {
            t.layout
                .buildings
                .iter()
                .map(move |b| format!("{k:?} {b:?}"))
        })
        .collect();
    buildings.sort();
    let ships = app.world().resource::<Ships>();
    let grid = ships.grid().cloned();
    let routes = ships.shown().to_vec();
    let world = app.world_mut();
    let mut boats: Vec<String> = world
        .query::<&Ship>()
        .iter(world)
        .map(|s| {
            let r = &routes[s.route];
            let v = &shipped_vessels()[r.vessel];
            let grid = grid.as_ref().expect("a boat with no grid");
            let pose = boat_pose(grid, &r.path, v, s, CLOCK_S);
            format!(
                "{} {} {:.3} {:.1} {:.1}",
                v.id, s.slot, s.phase_m, pose.at_m.x, pose.at_m.z
            )
        })
        .collect();
    boats.sort();
    Shown { buildings, boats }
}

/// How long [`settle`] keeps updating past its frames while placement is still running: the
/// app places a millisecond a frame, as the web does, so a settle takes thousands of frames and
/// on a slow, unoptimised build the frames run out before the work does. The farmland world, the
/// densest, settles in about 30 s alone on a 4-vCPU cloud machine (2026-12-17); before the caps
/// stopped re-ranking every building every frame it took 90 s and more, and CI's busy runner
/// pushed it past this cap.
const SETTLE_WALL: std::time::Duration = std::time::Duration::from_secs(180);

/// Updates until every needed settlement tile is drawn and the boats are built (at least
/// `frames` frames, and at least [`SETTLE_WALL`] of wall time, before giving up), handing the
/// era's routes over after `routes_after` frames.
fn settle(app: &mut App, routes_after: usize, frames: usize) -> Shown {
    let start = std::time::Instant::now();
    for f in 0.. {
        if f >= frames && start.elapsed() >= SETTLE_WALL {
            break;
        }
        if f == routes_after
            && let Some(view) = app.world().get_resource::<PlantView>()
        {
            let routes = routes_for(&view.grid);
            app.insert_resource(routes);
        }
        app.update();
        if f > routes_after
            && app.world().resource::<SettlementTiles>().settled()
            && app.world().resource::<Ships>().built
        {
            app.update();
            return shown(app);
        }
    }
    panic!("the world did not settle within {frames} frames and {SETTLE_WALL:?}");
}

fn count<C: Component>(app: &mut App) -> usize {
    let world = app.world_mut();
    world.query_filtered::<(), With<C>>().iter(world).count()
}

/// The world `land` shows when it is the first and only region of a fresh app.
fn fresh(land: Land) -> Shown {
    let mut app = app(land.landuse());
    show(&mut app, &region(land, land.age()));
    settle(&mut app, 0, 400)
}

/// What a case's world must hold to be the case it says.
fn check_land(land: Land, world: &Shown, tiers: &[Tier]) {
    let boats = !world.boats.is_empty();
    match land {
        Land::Uninhabited => {
            assert!(
                world.buildings.is_empty(),
                "{land:?}: {} buildings",
                world.buildings.len()
            );
            assert!(!boats);
        }
        Land::Camps => {
            assert!(!tiers.is_empty(), "{land:?}: no sites");
            assert!(
                tiers.iter().all(|t| *t == Tier::Camp),
                "{land:?}: {tiers:?}"
            );
            assert!(!boats);
        }
        Land::Floodplain => {
            assert!(!world.buildings.is_empty());
            assert!(boats, "{land:?}: no boats");
        }
        Land::Farmland => {
            assert!(
                tiers.iter().any(|t| *t >= Tier::Village),
                "{land:?}: {tiers:?}"
            );
            assert!(boats, "{land:?}: no boats");
        }
        Land::NarrowChannel | Land::DisconnectedWater => {
            assert!(!world.buildings.is_empty());
            assert!(!boats, "{land:?}: {:?}", world.boats);
        }
    }
}

/// The tiers of the sites drawn.
fn tiers(app: &App) -> Vec<Tier> {
    app.world()
        .resource::<SettlementTiles>()
        .shown()
        .flat_map(|(_, t)| t.layout.sites.iter().map(|(s, _)| s.tier))
        .collect()
}

/// In every land: a fresh region shows its own kind of world; a reload at the same pose (the
/// same grid generated again: another `Arc`) shows the same buildings and boats; a request
/// superseded mid-generation leaves nothing of its own; and a hop to another date and back
/// shows the same layout with the boats where the clock puts them.
fn check_world_consistency(land: Land) {
    let grid = region(land, land.age());
    let mut app = app(land.landuse());
    show(&mut app, &grid);
    let first = settle(&mut app, 0, 400);
    check_land(land, &first, &tiers(&app));

    // A reload at the same pose: the region generated again.
    show(&mut app, &region(land, land.age()));
    assert_eq!(settle(&mut app, 0, 400), first, "{land:?}: reload");
    assert_eq!(fresh(land), first, "{land:?}: a fresh app");

    // A hop to another date, left mid-generation, and back: the same world.
    let other = region(land, bce_age(1340.0));
    change_date(&mut app, &grid, &other);
    for _ in 0..3 {
        app.update();
    }
    let back = region(land, land.age());
    change_date(&mut app, &other, &back);
    assert_eq!(settle(&mut app, 2, 400), first, "{land:?}: hop and return");
}

#[test]
fn consistent_world_uninhabited() {
    check_world_consistency(Land::Uninhabited);
}

#[test]
fn consistent_world_camps() {
    check_world_consistency(Land::Camps);
}

#[test]
fn consistent_world_floodplain() {
    check_world_consistency(Land::Floodplain);
}

#[test]
fn consistent_world_farmland() {
    check_world_consistency(Land::Farmland);
}

#[test]
fn consistent_world_narrow_channel() {
    check_world_consistency(Land::NarrowChannel);
}

#[test]
fn consistent_world_disconnected_water() {
    check_world_consistency(Land::DisconnectedWater);
}

/// The plan's case: the region entered at 2610 BCE is still generating its settlements when the
/// date changes to 3410 BCE; only 3410 BCE's settlements appear. 2610 BCE is just before the
/// boat's era (2600 to 1900 BCE), so the same is run from 2260 BCE, mid-generation with its
/// boats out: they go with the change, and 2260 BCE's routes coming in late bring none back.
#[test]
fn a_superseded_job_never_spawns_buildings_or_boats() {
    let late = region(Land::Floodplain, bce_age(3410.0));
    let only_late = settle(&mut app_with(&late), 0, 400);
    assert!(only_late.boats.is_empty());
    for early_bce in [2610.0, 2260.0] {
        let early = region(Land::Floodplain, bce_age(early_bce));
        let mut app = app_with(&early);
        app.insert_resource(routes_for(&early));
        // Mid-generation: the first tiles drawn (and in the boat's era its boats), on the task
        // pool's time, not a count of frames.
        let start = std::time::Instant::now();
        for f in 0.. {
            app.update();
            let drawn = app.world().resource::<SettlementTiles>().shown().count() > 0;
            if drawn && (early_bce != 2260.0 || count::<Ship>(&mut app) > 0) {
                break;
            }
            assert!(
                f < 400 || start.elapsed() < SETTLE_WALL,
                "{early_bce} BCE: nothing drawn"
            );
        }
        let tiles = app.world().resource::<SettlementTiles>();
        assert!(
            tiles.shown().count() > 0 && !tiles.settled(),
            "{early_bce} BCE"
        );
        assert_eq!(
            count::<Ship>(&mut app) > 0,
            early_bce == 2260.0,
            "{early_bce} BCE"
        );
        change_date(&mut app, &early, &late);
        // The early date's routes arrive after the change (its pass was slow).
        app.insert_resource(routes_for(&early));
        let start = std::time::Instant::now();
        for f in 0.. {
            app.update();
            assert_eq!(count::<Ship>(&mut app), 0);
            if app.world().resource::<SettlementTiles>().settled()
                || (f >= 400 && start.elapsed() >= SETTLE_WALL)
            {
                break;
            }
        }
        app.update();
        assert_eq!(shown(&mut app), only_late, "from {early_bce} BCE");
    }
}

/// Within the boat's era too: a date change from 2260 to 2000 BCE, then 2260 BCE's pass
/// reporting late (its route refused) draws nothing on 2000 BCE's grid and doesn't stop 2000
/// BCE's own routes from drawing exactly the boats a fresh 2000 BCE region shows.
#[test]
fn routes_from_another_date_are_never_traced_on_the_shown_grid() {
    use timefly_core::maritime::routes::RouteError;
    let early = region(Land::Floodplain, bce_age(2260.0));
    let late = region(Land::Floodplain, bce_age(2000.0));
    let only_late = settle(&mut app_with(&late), 0, 400);
    assert!(!only_late.boats.is_empty());
    let mut app = app_with(&early);
    settle(&mut app, 0, 400);
    change_date(&mut app, &early, &late);
    let indus = shipped_vessels()
        .iter()
        .position(|v| v.id == "harappan-river-boat")
        .unwrap();
    app.insert_resource(VesselRoutes {
        age: Some(early.spec.snapshot),
        routes: vec![(indus, Err(RouteError::NoRiver))],
    });
    for _ in 0..3 {
        app.update();
        assert_eq!(count::<Ship>(&mut app), 0);
    }
    assert_eq!(settle(&mut app, 0, 400), only_late);
}

fn app_with(grid: &Arc<RegionGrid>) -> App {
    let mut app = app(None);
    show(&mut app, grid);
    app
}

/// A generation that times out mid-way leaves no partial settlement: leaving the region (a
/// failed entry falls back to the globe) despawns every building, tile and boat at once, and
/// nothing placed for it is drawn later; a failed date change shows no new region, so the shown
/// one keeps its whole layout.
#[test]
fn an_interrupted_generation_leaves_no_partial_settlement() {
    let grid = region(Land::Floodplain, bce_age(2260.0));
    let mut app = app_with(&grid);
    app.insert_resource(routes_for(&grid));
    // The web's time-boxed placement takes a tile over several frames (Task 18): leave as soon
    // as some are drawn, while the rest are still being placed.
    let start = std::time::Instant::now();
    for f in 0.. {
        app.update();
        if count::<SettlementBuilding>(&mut app) > 0 || (f >= 400 && start.elapsed() >= SETTLE_WALL)
        {
            break;
        }
    }
    assert!(count::<SettlementBuilding>(&mut app) > 0);
    leave(&mut app);
    for _ in 0..3 {
        app.update();
        assert_eq!(count::<SettlementBuilding>(&mut app), 0);
        assert_eq!(count::<SettlementTileEntity>(&mut app), 0);
        assert_eq!(count::<Ship>(&mut app), 0);
    }
    // A whole region, then a date change whose job times out: no change is announced and the
    // grid stays, so the layout does too.
    show(&mut app, &grid);
    let whole = settle(&mut app, 0, 400);
    for _ in 0..10 {
        app.update();
    }
    assert_eq!(shown(&mut app), whole);
}

/// The reference layout of each tile of each grid, placed directly (pure, so it is what the app
/// must draw).
#[derive(Default)]
struct Reference(HashMap<(usize, crate::settlement::tiles::SettlementTileKey), Vec<String>>);

impl Reference {
    fn buildings(
        &mut self,
        k: usize,
        grid: &Arc<RegionGrid>,
        key: crate::settlement::tiles::SettlementTileKey,
    ) -> &Vec<String> {
        self.0.entry((k, key)).or_insert_with(|| {
            let source = SettlementSource::of(
                grid.clone(),
                LodSettings::region(),
                Default::default(),
                None,
            );
            place_settlement_tile(&source, key)
                .buildings
                .iter()
                .map(|b| format!("{b:?}"))
                .collect()
        })
    }
}

/// One step of the property's region job.
#[derive(Clone, Debug)]
enum Step {
    /// Grid `k` shown as a new date's region (announced) or a new place's (not).
    Show { k: usize, announced: bool },
    /// The region left (or an entry that failed).
    Leave,
    /// The shown era's routes come in.
    Routes,
    /// Frames pass.
    Frames(u8),
}

fn any_step() -> impl Strategy<Value = Step> {
    prop_oneof![
        (0usize..3, any::<bool>()).prop_map(|(k, announced)| Step::Show { k, announced }),
        Just(Step::Leave),
        Just(Step::Routes),
        (1u8..6).prop_map(Step::Frames),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(timefly_core::testkit::proptest_cases(16)))]

    /// Extending `finish_step`'s property (only a shown request's region is shown): over any
    /// sequence of shown grids, date changes, departures and late routes, every building drawn
    /// is one the shown grid's tile places, every boat sails a route traced on the shown grid in
    /// its vessel's era, and with no region nothing is drawn.
    #[test]
    fn only_the_shown_requests_settlements_and_traffic_are_applied(
        steps in prop::collection::vec(any_step(), 1..14),
    ) {
        let grids = [
            region(Land::Floodplain, bce_age(2260.0)),
            region(Land::Floodplain, bce_age(3410.0)),
            region(Land::NarrowChannel, bce_age(2260.0)),
        ];
        let mut reference = Reference::default();
        let mut app = app(None);
        let mut current: Option<usize> = None;
        for step in steps {
            let frames = match step {
                Step::Show { k, announced } => {
                    if let (Some(c), true) = (current, announced) {
                        // The change is announced the frame the job's region becomes active;
                        // the terrain scene, and so the view, takes the grid a frame later.
                        // Meanwhile the old grid still shows, with nothing on it.
                        app.world_mut().write_message(RegionSnapshotChanged {
                            from: grids[c].spec.snapshot,
                            to: grids[k].spec.snapshot,
                            spec: grids[k].spec,
                        });
                        app.update();
                        if grids[c].spec != grids[k].spec {
                            prop_assert_eq!(count::<SettlementBuilding>(&mut app), 0);
                            prop_assert_eq!(count::<Ship>(&mut app), 0);
                        }
                    }
                    show(&mut app, &grids[k]);
                    current = Some(k);
                    1
                }
                Step::Leave => {
                    leave(&mut app);
                    current = None;
                    1
                }
                Step::Routes => {
                    if let Some(c) = current {
                        app.insert_resource(routes_for(&grids[c]));
                    }
                    1
                }
                Step::Frames(n) => n,
            };
            for _ in 0..frames {
                app.update();
                let Some(c) = current else {
                    prop_assert_eq!(count::<SettlementBuilding>(&mut app), 0);
                    prop_assert_eq!(count::<SettlementTileEntity>(&mut app), 0);
                    prop_assert_eq!(count::<Ship>(&mut app), 0);
                    continue;
                };
                let grid = &grids[c];
                let drawn: Vec<(crate::settlement::tiles::SettlementTileKey, Vec<String>)> = app
                    .world()
                    .resource::<SettlementTiles>()
                    .shown()
                    .map(|(k, t)| (*k, t.layout.buildings.iter().map(|b| format!("{b:?}")).collect()))
                    .collect();
                for (key, buildings) in drawn {
                    prop_assert_eq!(&buildings, reference.buildings(c, grid, key), "tile {:?}", key);
                }
                if count::<Ship>(&mut app) > 0 {
                    let ships = app.world().resource::<Ships>();
                    prop_assert!(ships.grid().is_some_and(|g| Arc::ptr_eq(g, grid)));
                    for r in ships.shown() {
                        prop_assert!(shipped_vessels()[r.vessel].in_era(grid.spec.snapshot));
                    }
                }
            }
        }
    }
}
