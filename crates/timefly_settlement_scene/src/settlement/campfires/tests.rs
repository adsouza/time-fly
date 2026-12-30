//! The fires of foragers' camps, headless.

use std::time::Duration;

use bevy::asset::AssetPlugin;
use timefly_core::flight::obstacles::Obstacle;
use timefly_core::settlement::SiteTile;

use super::*;
use crate::fly_camera::FlyState;
use crate::settlement::homes::HomesPlugin;
use crate::settlement::material::SettlementMaterial;
use crate::settlement::scene_tests::region;
use crate::settlement::{SettlementSettings, add_headless_settlement_systems};

/// Gently sloping ground on the plains north of the Black Sea in `year`.
fn plains(year: i32) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Image>()
        .init_asset::<Mesh>()
        .init_asset::<StandardMaterial>()
        .init_asset::<SettlementMaterial>();
    add_headless_settlement_systems(&mut app);
    let at = DVec3::new(0.0, 60.0, 0.0);
    app.insert_resource(SettlementSettings {
        budgeted: Some(Duration::from_secs(600)),
        block_crowds: false,
        ..default()
    })
    .init_resource::<crate::render_origin::RenderOrigin>()
    .insert_resource(FlyState {
        pos_m: at,
        ..default()
    })
    .add_plugins((HomesPlugin, CampfiresPlugin));
    let grid = region(48.0, 35.0, year, |x, _| 60.0 + 0.02 * x as f32);
    app.insert_resource(PlantView {
        grid,
        settings: LodSettings::region(),
        camera_local_m: at,
        heading: DVec2::Y,
    });
    app
}

fn move_to(app: &mut App, at: DVec3) {
    app.world_mut().resource_mut::<FlyState>().pos_m = at;
    app.world_mut().resource_mut::<PlantView>().camera_local_m = at;
}

fn run_until(app: &mut App, done: impl Fn(&World) -> bool) -> bool {
    (0..800).any(|_| {
        app.update();
        std::thread::sleep(Duration::from_millis(5));
        done(app.world())
    })
}

/// The middle of the camp nearest the region's, of all those in it: they stand about 20 km apart.
fn camp(world: &World) -> Option<DVec2> {
    const REACH_M: f64 = 60_000.0;
    let source = world.resource::<SettlementTiles>().source()?;
    let basis = source.grid.spec.frame().basis();
    let all = source.sites_in(SiteTile {
        min_m: [-REACH_M; 2],
        size_m: 2.0 * REACH_M,
    });
    (all.iter().filter(|site| camps(site)))
        .filter_map(|site| basis.dir_to_local(site.centre))
        .map(|(x, z)| DVec2::new(x, z))
        .min_by(|a, b| a.length().total_cmp(&b.length()))
}

fn at(p: DVec2, up: f64) -> DVec3 {
    DVec3::new(p.x, 60.0 + 0.02 * p.x + up, p.y)
}

#[test]
fn a_camps_people_sit_round_its_fire_till_the_fly_has_gone() {
    let mut app = plains(-19_000);
    assert!(run_until(&mut app, |w| camp(w).is_some()), "no camp");
    let middle = camp(app.world()).unwrap();
    move_to(&mut app, at(middle, 6.0));
    let there = |w: &World| w.resource::<Campfires>().sights().count();
    assert!(run_until(&mut app, |w| there(w) >= 2), "nobody there");
    let around: Vec<Sight> = app.world().resource::<Campfires>().sights().collect();
    let near: Vec<_> = (around.iter())
        .filter(|s| s.at.xz().distance(middle) < 2.0)
        .collect();
    assert!((2..=6).contains(&near.len()), "{}", near.len());
    for one in &near {
        // On the ground, whichever way it slopes.
        assert!((one.at.y - at(one.at.xz(), 0.0).y).abs() < 0.05, "{one:?}");
    }

    // The flames move.
    let sizes = |app: &mut App| -> Vec<Vec3> {
        let world = app.world_mut();
        let mut all = world.query_filtered::<&Transform, With<Tongue>>();
        all.iter(world).map(|t| t.scale).collect()
    };
    let was = sizes(&mut app);
    assert!(was.len() > 3);
    std::thread::sleep(Duration::from_millis(80));
    app.update();
    app.update();
    assert_ne!(was, sizes(&mut app));

    // Each is solid, and so is the fire.
    let world = app.world_mut();
    let mut bodies = world.query::<(&mut Body, &Transform)>();
    let mut boxes: Vec<Obstacle> = Vec::new();
    for (mut body, place) in bodies.iter_mut(world) {
        let pose = GlobalTransform::from(*place);
        body.publish(default(), pose, 0.0, &mut boxes);
    }
    let foot = at(middle, 0.0);
    let holds = |p: DVec3| boxes.iter().any(|o| o.holds(p - foot, 0.05));
    assert!(holds(foot + DVec3::Y * 0.3));
    for one in &near {
        assert!(holds(one.at + DVec3::Y * 0.4), "{one:?}");
    }
    assert!(!holds(foot + DVec3::Y * 2.5));

    move_to(&mut app, at(middle, 6.0) + DVec3::Y * 900.0);
    app.update();
    app.update();
    assert_eq!(there(app.world()), 0);
    assert!(sizes(&mut app).is_empty());
}

/// Where people farm nobody lives in the foragers' camps.
#[test]
fn villages_have_no_campfires() {
    let mut app = plains(1776);
    let settled = |w: &World| {
        let tiles = w.resource::<SettlementTiles>();
        tiles.shown.values().any(|t| !t.layout.sites.is_empty())
    };
    assert!(run_until(&mut app, settled));
    for _ in 0..10 {
        app.update();
    }
    assert_eq!(app.world().resource::<Campfires>().sights().count(), 0);
}

/// In the dark a fire's light on the ground and on its people comes and goes with the flames.
#[test]
fn a_fire_flickers_in_the_dark() {
    let mut app = plains(-19_000);
    app.insert_resource(Night(1.0));
    assert!(run_until(&mut app, |w| camp(w).is_some()), "no camp");
    let middle = camp(app.world()).unwrap();
    move_to(&mut app, at(middle, 6.0));
    let burns = |w: &World| w.resource::<Campfires>().sights().count() > 0;
    assert!(run_until(&mut app, burns), "no fire");
    // Each time as strong as the middle flame is tall.
    let mut seen = Vec::new();
    for _ in 0..12 {
        std::thread::sleep(Duration::from_millis(40));
        app.update();
        let world = app.world_mut();
        let now = campfire::glow(world.resource::<Time<Virtual>>().elapsed_secs());
        let mut all = world.query::<(&Glow, &MeshMaterial3d<StandardMaterial>)>();
        let (glow, ground) = all.iter(world).next().expect("a glow");
        let light = glow.light.map(|c| c * now);
        let people = world.resource::<Assets<PersonMaterial>>();
        let on_them = people.get(&glow.paint).unwrap().extension.light;
        assert_eq!([on_them.y, on_them.z, on_them.w], light);
        let materials = world.resource::<Assets<StandardMaterial>>();
        let on_it = materials.get(&ground.0).unwrap().base_color.to_linear();
        assert!((on_it.red - GROUND * light[0]).abs() < 1e-5);
        seen.push(now);
    }
    let [low, high] = [f32::min, f32::max].map(|of| seen.iter().copied().fold(1.0, of));
    assert!(high - low > 0.05, "{seen:?}");
}
