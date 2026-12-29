use super::*;
use crate::fly_camera::FlyState;
use crate::terrain::tests::scene::{region, scene_app};

/// The hill the scene's tanks climb and come down.
fn heath(x: f64, _: f64) -> f32 {
    (60. + 0.03 * x) as f32
}

fn tanks_app() -> (App, Drive) {
    let grid = region(50.7126, -2.2473, 1950, heath);
    let mut app = scene_app(&grid);
    app.init_resource::<FlyState>().add_systems(Update, sync);
    let drive = tanks::drives(&grid.spec).remove(0);
    (app, drive)
}

fn now(app: &App) -> f64 {
    app.world().resource::<Time<Virtual>>().elapsed_secs_f64()
}

fn drawn(app: &mut App) -> Vec<(DVec3, bool, Quat)> {
    app.world_mut()
        .query_filtered::<(&ScatterAnchor, Has<SoundLoop>, &Transform), With<Spottable>>()
        .iter(app.world())
        .map(|(a, heard, t)| (a.local_m, heard, t.rotation))
        .collect()
}

fn fly_to(app: &mut App, at: DVec3) {
    app.world_mut().resource_mut::<FlyState>().pos_m = at;
    for _ in 0..3 {
        app.update();
    }
}

#[test]
fn every_tank_is_one_light_mesh_with_a_box_down_to_the_ground() {
    let mut meshes = Assets::<Mesh>::default();
    let mut materials = Assets::<StandardMaterial>::default();
    let drive = tanks_app().1;
    for class in Tank::all() {
        let mut column = drive.column.clone();
        column.class = class;
        let m = model(&column, &mut meshes, &mut materials);
        let vertices = meshes.get(&m.hull).unwrap().count_vertices();
        assert!((700..40_000).contains(&vertices), "{class:?}: {vertices}");
        let hull = &m.body.parts[0];
        assert!((hull.centre.y - hull.half.y).abs() < 1e-5, "{class:?}");
        assert!(
            f64::from(2. * hull.half.x) < 1.1 * class.frame().hull,
            "{class:?}"
        );
        assert!(m.gears.iter().all(|g| g.len() == STEPS));
    }
}

#[test]
fn a_heavy_tank_growls_lower_than_a_light_one() {
    assert!(engine_voice(Tank::MarkVIII).rate < engine_voice(Tank::M1917).rate);
    assert!(engine_voice(Tank::Abrams).rate > 1.);
}

/// At Bovington in 1950: three Centurions on the slope, one of them heard, gone when the fly is
/// far off, back again near them, and gone with the region.
#[test]
fn sync_draws_a_column_near_the_fly_and_drops_it_on_leaving() {
    let (mut app, drive) = tanks_app();
    let at = drive.pose(now(&app), 0, |p| f64::from(heath(p.x, p.y))).at;
    fly_to(&mut app, at + DVec3::Y * 30.);
    let near = drawn(&mut app);
    assert_eq!(near.len(), 3);
    assert_eq!(near.iter().filter(|(_, heard, _)| *heard).count(), 1);
    for (at, _, turn) in &near {
        let ground = f64::from(heath(at.x, at.z));
        assert!((at.y - ground).abs() < 0.2, "{at} over {ground}");
        // They lie on the slope, not level.
        let up = *turn * Vec3::Y;
        assert!((up.x + 0.03).abs() < 0.01, "{up}");
    }
    fly_to(
        &mut app,
        at + DVec3::Y * (DRAWN_M + 1e4) + DVec3::X * (DRAWN_M + 3e3),
    );
    assert_eq!(drawn(&mut app).len(), 0);
    fly_to(&mut app, at + DVec3::Y * 30.);
    assert_eq!(drawn(&mut app).len(), 3);
    app.world_mut()
        .remove_resource::<crate::region::ActiveRegion>();
    for _ in 0..3 {
        app.update();
    }
    assert_eq!(drawn(&mut app).len(), 0);
}

/// As the clock runs the tanks move on, and the running gear shown changes with them.
#[test]
fn the_tracks_turn_as_the_tanks_roll() {
    let (mut app, drive) = tanks_app();
    let at = drive.pose(now(&app), 0, |_| 60.).at;
    fly_to(&mut app, at + DVec3::Y * 30.);
    let shown = |app: &mut App| {
        app.world_mut()
            .query_filtered::<&Mesh3d, With<Gear>>()
            .iter(app.world())
            .map(|m| m.0.id())
            .collect::<Vec<_>>()
    };
    let (before, stood) = (shown(&mut app), drawn(&mut app));
    assert_eq!(before.len(), 6);
    let step = drive.column.speed_ms;
    let mut seen = std::collections::HashSet::new();
    for _ in 0..40 {
        app.world_mut()
            .resource_mut::<Time<Virtual>>()
            .advance_by(std::time::Duration::from_millis(20));
        app.update();
        seen.extend(shown(&mut app));
    }
    let after = drawn(&mut app);
    let gone = stood[0].0.distance(after[0].0);
    assert!((0.7 * step..1.5 * step).contains(&gone), "{gone}");
    // Every step of both sides was shown.
    assert_eq!(seen.len(), 2 * STEPS);
}
