use std::time::Duration;

use bevy::time::TimeUpdateStrategy;
use timefly_core::region::grid::{LANDUSE_CROPLAND, LANDUSE_PASTURE, encode_landuse_share};
use timefly_core::settlement::{FieldPatch, OrientedRect};
use timefly_core::terrain::LodSettings;

use super::*;
use crate::settlement::material::SettlementMaterial;
use crate::settlement::{SettlementSettings, add_headless_settlement_systems, scene_tests};

const IOWA: (f64, f64) = (42.0, -93.5);
const GROUND_M: f32 = 300.0;

/// Farmland, a field or a meadow everywhere, at a place in `year` on ground `height(x, z)`.
fn farmland(
    (lat, lon): (f64, f64),
    year: i32,
    height: impl Fn(f64, f64) -> f32,
) -> Arc<RegionGrid> {
    let mut grid = scene_tests::region(lat, lon, year, height);
    let whole = Arc::get_mut(&mut grid).unwrap();
    for field in [&mut whole.inner, &mut whole.apron] {
        for shares in field.landuse_mut() {
            shares[LANDUSE_CROPLAND] = encode_landuse_share(Some(0.7));
            shares[LANDUSE_PASTURE] = encode_landuse_share(Some(0.3));
        }
    }
    grid
}

fn look_from(app: &mut App, grid: &Arc<RegionGrid>, at: DVec2) {
    app.insert_resource(PlantView {
        grid: grid.clone(),
        settings: LodSettings::region(),
        camera_local_m: DVec3::new(at.x, f64::from(GROUND_M) + 20., at.y),
        heading: DVec2::Y,
    });
}

/// The fly over `grid`'s middle, once every field about it has been measured.
fn app(grid: &Arc<RegionGrid>, farms: Vec<FieldPatch>) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
        .init_asset::<Image>()
        .init_asset::<Mesh>()
        .init_asset::<StandardMaterial>()
        .init_asset::<SettlementMaterial>()
        .init_resource::<FarmWork>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            100,
        )));
    add_headless_settlement_systems(&mut app);
    app.insert_resource(SettlementSettings {
        budgeted: Some(Duration::from_secs(600)),
        block_crowds: false,
        ..default()
    })
    .add_systems(
        Update,
        (
            // In place of those of the settlements shown: there are none here.
            move |mut commands: Commands| {
                let farms = farms.clone();
                commands.insert_resource(TerrainClearings { farms, ..default() });
            },
            drive,
        )
            .chain(),
    );
    look_from(&mut app, grid, DVec2::ZERO);
    settle(&mut app);
    app
}

fn settle(app: &mut App) {
    for _ in 0..400 {
        app.update();
        let land = app.world().resource::<FarmWork>().land.as_ref();
        if land.is_some_and(|l| l.looked.is_some() && l.waiting.is_empty()) {
            return;
        }
    }
    panic!("the fields were never all measured");
}

fn sights(app: &App) -> Vec<Sight> {
    app.world().resource::<FarmWork>().sights().collect()
}

fn now(app: &App) -> f64 {
    app.world().resource::<Time<Virtual>>().elapsed_secs_f64()
}

fn is_machine(sight: &Sight) -> bool {
    matches!(sight.work, Work::Tillage(_) | Work::Harvest(..))
}

fn count<C: Component>(app: &mut App) -> usize {
    let mut all = app.world_mut().query::<&C>();
    all.iter(app.world()).count()
}

#[test]
fn modern_farmland_has_machines_and_bales() {
    let grid = farmland(IOWA, 2026, |_, _| GROUND_M);
    let mut app = app(&grid, Vec::new());
    let before = sights(&app);
    let machines = before.iter().filter(|s| is_machine(s)).count();
    let bales = before.len() - machines;
    assert!((1..15).contains(&machines), "{machines}");
    assert!((10..110).contains(&bales), "{bales}");
    assert_eq!(count::<Spottable>(&mut app), machines);
    for sight in &before {
        assert!((sight.at.y - f64::from(GROUND_M)).abs() < 1., "{sight:?}");
        assert!(sight.at.xz().length() < REACH_M + 100., "{sight:?}");
    }
    // They work on while time passes, and stop with it.
    for _ in 0..20 {
        app.update();
    }
    let moved = |a: &[Sight], b: &[Sight]| {
        let of = |s: &[Sight]| -> Vec<DVec3> {
            s.iter().filter(|s| is_machine(s)).map(|s| s.at).collect()
        };
        let (a, b) = (of(a), of(b));
        a.iter().zip(b).filter(|(a, b)| a.distance(*b) > 1.).count()
    };
    assert_eq!(moved(&before, &sights(&app)), machines);
    app.world_mut().resource_mut::<Time<Virtual>>().pause();
    app.update();
    let held = sights(&app);
    app.update();
    assert_eq!(moved(&held, &sights(&app)), 0);
}

#[test]
fn fields_left_behind_are_taken_away_and_look_the_same_again() {
    let grid = farmland(IOWA, 2026, |_, _| GROUND_M);
    let mut app = app(&grid, Vec::new());
    app.world_mut().resource_mut::<Time<Virtual>>().pause();
    let sorted = |app: &App| {
        let mut all: Vec<_> = sights(app).iter().map(|s| format!("{s:?}")).collect();
        all.sort();
        all
    };
    let first = sorted(&app);
    look_from(&mut app, &grid, DVec2::new(3_000., 0.));
    settle(&mut app);
    let away = sights(&app);
    assert!(away.iter().all(|s| s.at.x > 1_900.));
    look_from(&mut app, &grid, DVec2::ZERO);
    settle(&mut app);
    assert_eq!(sorted(&app), first);
    // Everything goes with the region.
    app.world_mut().remove_resource::<PlantView>();
    app.update();
    assert!(sights(&app).is_empty());
    assert_eq!(count::<Body>(&mut app), 0);
}

#[test]
fn before_machines_the_sheaves_stand_in_stooks() {
    let grid = farmland((52.4, 0.8), 1857, |_, _| GROUND_M);
    let app = app(&grid, Vec::new());
    let all = sights(&app);
    assert!(all.len() > 10);
    for sight in all {
        assert!(
            matches!(sight.work, Work::Cut(Left::Stook | Left::Haycock)),
            "{sight:?}"
        );
    }
    let ancient = farmland((52.4, 0.8), -2000, |_, _| GROUND_M);
    assert!(sights(&self::app(&ancient, Vec::new())).is_empty());
}

#[test]
fn nothing_works_on_a_steep_hillside() {
    let grid = farmland(IOWA, 2026, |x, _| GROUND_M + 0.3 * x as f32);
    let mut app = app(&grid, Vec::new());
    assert!(sights(&app).is_empty());
    assert_eq!(count::<Spottable>(&mut app), 0);
}

/// A modern farm's field, somewhere near the fly, with `wanted` going on in one of its strips.
fn farm(grid: &RegionGrid, wanted: impl Fn(Work) -> bool) -> (FieldPatch, Field) {
    let (lat, lon) = geo_to_latlon(render_to_geo(grid.spec.center));
    let practice = practice(grid.spec.snapshot, lat, lon).unwrap();
    (0..200)
        .find_map(|k| {
            let patch = FieldPatch {
                area: OrientedRect {
                    centre: [f64::from(k) * 10. - 900., 40.],
                    half: [190., 135.],
                    yaw: 0.4,
                },
                strip_m: 135.,
                lane_m: 5.,
            };
            let strip = strips(&patch).into_iter().find(|f| {
                let roll = unit_hash(f.key, SEED_CROP);
                let crop = choose(grid.spec.snapshot, lat, lon, roll).unwrap();
                f.centre.length() < 500. && wanted(practice.on_crop(f.key, crop, f.holding))
            });
            Some((patch, strip?))
        })
        .expect("a farm with that")
}

#[test]
fn a_combine_cuts_a_farms_field_and_leaves_straw() {
    let grid = farmland(IOWA, 2026, |x, z| GROUND_M + (0.02 * x + 0.01 * z) as f32);
    let (patch, field) = farm(&grid, |w| matches!(w, Work::Harvest(_, true)));
    let mut app = app(&grid, vec![patch]);
    let machine = |app: &App| {
        let work = app.world().resource::<FarmWork>();
        let at = |m: &&Machine| m.job.field.centre.distance(field.centre) < 1.;
        let m = work.combines().find(at).expect("a combine on it");
        (m.sight, m.field, m.rows.len(), m.laid)
    };
    let (sight, part, rows, laid) = machine(&app);
    assert!(rows > 0);
    let share = |app: &App| {
        let work = app.world().resource::<FarmWork>();
        // Close enough together that some lie in every swath.
        let points: Vec<DVec2> = (0..2_500)
            .map(|i| DVec2::new((i % 50) as f64, (i / 50) as f64) / 24.5 - 1.)
            .map(|at| part.place(at * part.half))
            .collect();
        let cut = points.iter().filter(|p| work.harvested(**p, now(app)));
        cut.count() as f64 / points.len() as f64
    };
    let before = share(&app);
    assert!(before < 0.95, "{before}");
    // Level with its slope, and on its field.
    assert!((sight.ahead.y).abs() < 0.03, "{sight:?}");
    assert!(part.within(sight.at.xz()).abs().cmple(part.half).all());
    assert!(
        app.world()
            .resource::<FarmWork>()
            .harvesting_near(field.centre, 1.)
    );
    let far = field.centre + 5_000.;
    assert!(!app.world().resource::<FarmWork>().harvested(far, now(&app)));
    for _ in 0..3_000 {
        app.update();
    }
    let (_, _, _, later) = machine(&app);
    assert!(share(&app) > before, "{before}");
    assert!(later > laid + 200., "{laid} {later}");
}

#[test]
fn a_tractors_harrow_is_lifted_only_to_turn() {
    let grid = farmland(IOWA, 1950, |_, _| GROUND_M);
    let (patch, field) = farm(&grid, |w| matches!(w, Work::Tillage(_)));
    let mut app = app(&grid, vec![patch]);
    let (mut down, mut up) = (0, 0);
    for _ in 0..2_500 {
        app.update();
        let work = app.world().resource::<FarmWork>();
        let land = work.land.as_ref().unwrap();
        let machine = land.fields.values().find_map(|w| match w {
            Worked::Machine(m) if m.job.field.centre.distance(field.centre) < 1. => Some(m),
            _ => None,
        });
        let machine = machine.expect("a tractor on it");
        assert!(machine.straw.is_none() && machine.rows.is_empty());
        down += usize::from(machine.raised == 0.);
        up += usize::from(machine.raised == 1.);
    }
    assert!(down > 1_000 && up > 20, "{down} {up}");
}
