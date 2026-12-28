//! The homes of a town, headless.

use super::*;
use crate::fly_camera::FlyState;
use crate::region::ActiveRegion;
use crate::settlement::material::SettlementMaterial;
use crate::settlement::scene_tests::region;
use crate::settlement::{SettlementSettings, add_headless_settlement_systems};
use bevy::asset::AssetPlugin;
use std::time::Duration;

/// Paris's outskirts in 1776, on flat ground 40 m up, with the fly at `at`.
fn town(at: DVec3) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Image>()
        .init_asset::<Mesh>()
        .init_asset::<StandardMaterial>()
        .init_asset::<SettlementMaterial>();
    add_headless_settlement_systems(&mut app);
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
    .add_plugins(HomesPlugin);
    let grid = region(48.8566, 2.3522, 1776, |_, _| 40.0);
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

fn meets(world: &World, p: DVec3) -> bool {
    world
        .resource::<BoxObstacles>()
        .iter()
        .any(|o| o.holds(p, 0.1))
}

#[test]
fn homes_open_by_the_fly_and_shut_behind_it() {
    let mut app = town(DVec3::new(0.0, 48.0, 0.0));
    let open = |w: &World| w.resource::<Homes>().open.len();
    assert!(run_until(&mut app, |w| open(w) >= 3), "no homes opened");
    let world = app.world();
    let homes = world.resource::<Homes>();
    let rooms = homes.open.values().map(|h| h.rooms.len()).sum::<usize>();
    assert_eq!(world.resource::<Underground>().homes.0.len(), rooms);
    let tiles = world.resource::<SettlementTiles>();
    let mut middles = Vec::new();
    for (key, home) in &homes.open {
        let drawn = drawn_as(tiles, *key).expect("drawn in full");
        assert_eq!(world.get::<Mesh3d>(drawn).unwrap().0, home.cut);
        for r in &home.rooms {
            middles.push((r.ends[0] + r.ends[1]) / 2.0 + DVec3::Y * (r.height_m - 0.4));
        }
    }
    // High in a room there is air, where the building's own boxes left none.
    let free = middles.iter().filter(|p| !meets(world, **p)).count();
    assert!(
        free * 10 >= middles.len() * 9,
        "{free} of {}",
        middles.len()
    );
    let at_home = |p: &DVec3| Underground::at_home(world.get_resource(), *p);
    assert!(middles.iter().all(at_home));
    assert!(!at_home(&DVec3::new(0.0, 90.0, 0.0)));

    // Far off they are shut, and the buildings as they were.
    move_to(&mut app, DVec3::new(0.0, 400.0, 0.0));
    app.update();
    app.update();
    let world = app.world();
    assert_eq!(open(world), 0);
    assert!(world.resource::<Underground>().homes.0.is_empty());
    assert!(middles.iter().all(|p| meets(world, *p)));
}

#[test]
fn a_home_goes_with_its_region() {
    let mut app = town(DVec3::new(0.0, 48.0, 0.0));
    assert!(run_until(&mut app, |w| !w
        .resource::<Homes>()
        .open
        .is_empty()));
    app.world_mut().remove_resource::<PlantView>();
    app.world_mut().remove_resource::<ActiveRegion>();
    app.update();
    app.update();
    let world = app.world_mut();
    assert!(world.resource::<Homes>().open.is_empty());
    assert!(world.resource::<Underground>().homes.0.is_empty());
    let mut roots = world.query::<&ScatterAnchor>();
    assert_eq!(roots.iter(world).count(), 0);
}
