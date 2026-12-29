use bevy::ecs::system::RunSystemOnce;
use timefly_core::region::land_cover::{Cover, Survey};
use timefly_core::settlement::solar::Rows;
use timefly_core::terrain::LodSettings;

use super::*;
use crate::settlement::scene_tests;

const GROUND_M: f32 = 900.0;
/// Between the three towers of Ivanpah.
const IVANPAH: (f64, f64) = (35.555, -115.4685);

/// Others of the region are further off.
const NEAR_M: f64 = 10_000.0;

/// Ground with a field of such rows on all of it that is east of the middle.
fn field(kind: Kind, year: i32) -> Arc<RegionGrid> {
    let mut grid = scene_tests::region(IVANPAH.0, IVANPAH.1, year, |x, _| {
        GROUND_M + 0.02 * x as f32
    });
    let code = Cover::Solar as u32 | Rows::at(kind, 90, IVANPAH.0).code();
    let far = 9_000.0;
    let whole = Arc::get_mut(&mut grid).unwrap();
    whole.inner.set_surveyed_land(Survey::from_rows(vec![
        [0., -far, 0., far],
        [far, 0., code as f32, -2.],
    ]));
    grid
}

fn look_from(app: &mut App, grid: &Arc<RegionGrid>, at: DVec3) {
    app.insert_resource(PlantView {
        grid: grid.clone(),
        settings: LodSettings::region(),
        camera_local_m: at,
        heading: DVec2::Y,
    });
    for _ in 0..400 {
        app.update();
        if !app.world().resource::<SolarDrawn>().building() {
            return;
        }
    }
    panic!("the squares were never all built");
}

fn app(grid: &Arc<RegionGrid>) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
        .init_asset::<Image>()
        .init_asset::<Mesh>()
        .init_asset::<StandardMaterial>()
        .init_resource::<SolarDrawn>()
        .add_systems(Update, draw);
    let world = app.world_mut();
    world
        .run_system_once(crate::settlement::livestock::load)
        .unwrap();
    look_from(&mut app, grid, over(300., 20.));
    app
}

/// So far east of the middle, and so high over the ground there.
fn over(x: f64, up: f64) -> DVec3 {
    DVec3::new(x, f64::from(GROUND_M) + 0.02 * x + up, 0.)
}

fn count<C: Component>(app: &mut App) -> usize {
    app.world_mut().query::<&C>().iter(app.world()).count()
}

fn farms(app: &App) -> Vec<Sight> {
    let all = app.world().resource::<SolarDrawn>().sights();
    all.filter(|s| s.kind.is_some() && s.sheep.is_none())
        .collect()
}

fn flock(app: &App) -> Vec<Sight> {
    let all = app.world().resource::<SolarDrawn>().sights();
    all.filter(|s| s.sheep.is_some()).collect()
}

#[test]
fn a_field_stands_about_the_fly_and_goes_when_it_leaves() {
    for kind in Kind::ALL {
        let grid = field(kind, 1_991);
        let mut app = app(&grid);
        let all = farms(&app);
        assert!(all.len() > 40, "{kind:?}: {}", all.len());
        for sight in &all {
            assert_eq!(sight.kind, Some(kind));
            assert!(sight.at.x > -1., "{sight:?}");
            let ground = f64::from(GROUND_M) + 0.02 * sight.at.x;
            assert!((sight.at.y - ground).abs() < 12., "{sight:?}");
        }
        assert!(count::<Spottable>(&mut app) > 10);
        // Some of it is solid near the fly.
        let near = |t: &GlobalTransform| t.translation().is_finite();
        assert!(count::<Body>(&mut app) > 10);
        assert!(
            app.world_mut()
                .query::<&GlobalTransform>()
                .iter(app.world())
                .all(near)
        );
        // High up there is only the paint, and far off nothing.
        look_from(&mut app, &grid, over(300., 2_000.));
        assert_eq!(farms(&app), [], "{kind:?}");
        look_from(&mut app, &grid, over(-4_000., 20.));
        assert_eq!(farms(&app), []);
        look_from(&mut app, &grid, over(300., 20.));
        assert_eq!(farms(&app).len(), all.len());
        app.world_mut().remove_resource::<PlantView>();
        app.update();
        assert_eq!(count::<Body>(&mut app) + count::<Mesh3d>(&mut app), 0);
    }
}

#[test]
fn ivanpahs_towers_stand_today() {
    let grid = field(Kind::Mirrors, 2_026);
    let app = app(&grid);
    let solar = app.world().resource::<SolarDrawn>();
    let towers = solar.sights().filter(|s| s.kind.is_none());
    let towers: Vec<Sight> = towers.filter(|s| s.at.xz().length() < NEAR_M).collect();
    assert_eq!(towers.len(), 3);
    for tower in &towers {
        let ground = f64::from(GROUND_M) + 0.02 * tower.at.x;
        assert!((tower.at.y - ground).abs() < 0.5, "{tower:?}");
    }
    let old = field(Kind::Mirrors, 1_991);
    let land = Land::new(&PlantView {
        grid: old,
        settings: LodSettings::region(),
        camera_local_m: DVec3::ZERO,
        heading: DVec2::Y,
    });
    let near = |(t, _): &(Tower, f32)| t.at.length() < NEAR_M;
    assert!(!land.spots.iter().any(near));
}

#[test]
fn a_square_is_built_quickly() {
    let grid = field(Kind::Fixed, 1_991);
    let mut app = app(&grid);
    // Beyond what is already there.
    let started = std::time::Instant::now();
    look_from(&mut app, &grid, over(4_000., 20.));
    let built = farms(&app).len();
    let each = started.elapsed().as_secs_f64() * 1e3 / built as f64;
    println!("{built} squares, {each:.2} ms each");
    assert!(each < 60., "{each} ms");
}

/// Sheep graze some squares of the panels and stay on the ground, and none are among the mirrors.
#[test]
fn flocks_graze_between_the_panels() {
    let round = |kind| {
        let grid = field(kind, 2_026);
        let mut app = app(&grid);
        let mut all = Vec::new();
        for x in (300..4_500).step_by(500) {
            look_from(&mut app, &grid, over(f64::from(x), 20.));
            all.extend(flock(&app));
        }
        all
    };
    let sheep = round(Kind::Tracked);
    assert!(sheep.len() > 20, "{}", sheep.len());
    for s in &sheep {
        let ground = f64::from(GROUND_M) + 0.02 * s.at.x;
        assert!((s.at.y - ground).abs() < 0.5 && s.at.x > 0., "{s:?}");
    }
    assert_eq!(round(Kind::Mirrors), []);
}

/// Without what the sheep are drawn with, the rows are built all the same.
#[test]
fn the_rows_do_not_wait_for_the_sheep() {
    let grid = field(Kind::Fixed, 2_026);
    let mut app = app(&grid);
    app.world_mut().remove_resource::<LivestockAssets>();
    let at = over(3_000., 20.);
    app.world_mut().resource_mut::<PlantView>().camera_local_m = at;
    for _ in 0..200 {
        app.update();
    }
    let near = |s: &&Sight| s.at.distance(at) < 200.;
    assert!(farms(&app).iter().filter(near).count() > 4);
    assert_eq!(flock(&app), []);
}
