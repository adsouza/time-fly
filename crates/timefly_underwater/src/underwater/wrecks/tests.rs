use super::*;
use crate::application::dive::WaterHere;
use timefly_core::landmarks::wrecks::shipped;
use timefly_underwater_models::wrecks::settle;

#[test]
fn a_hull_stops_the_nymph_from_either_side_and_its_hatches_let_it_in() {
    use bevy::math::DVec2;
    use timefly_core::flight::dive::{NYMPH_RADIUS_M, Swim, swim};
    use timefly_core::water::Column;
    let thistlegorm = shipped()
        .iter()
        .find(|w| w.ship == Ship::Thistlegorm)
        .unwrap();
    let settled = settle(thistlegorm, State::Broken, 80.0);
    let there = SunkenWreck {
        ship: Ship::Thistlegorm,
        spec: RegionSpec::new(
            thistlegorm.direction(),
            timefly_core::deep_time::YearsBp(0.0),
            1,
        ),
        at: DVec3::new(1_000.0, -30.0, -2_000.0),
        plates: Plates::new(settled.solid),
    };
    let sea = |_: DVec2| {
        Some(Column {
            bed_m: -30.0,
            level_m: 0.0,
        })
    };
    let swum = |from: DVec3, way: DVec3, seconds: usize| {
        let (mut at, mut motion) = (there.at + from, Swim::default());
        for _ in 0..seconds * 30 {
            let near: Vec<_> = there.obstacles(at, 3.0).collect();
            (at, motion) = swim(at, motion, way * 2.0, DVec2::ZERO, 1.0 / 30.0, sea, &near);
        }
        at - there.at
    };
    // In from the side, amidships, and out from the hold.
    let outside = swum(DVec3::new(30.0, 5.0, 16.0), DVec3::NEG_Z, 10);
    assert!(outside.z > 8.0, "stopped by the plating: {outside}");
    let inside = swum(DVec3::new(35.0, 7.5, 0.0), DVec3::Z, 10);
    assert!(inside.z < 8.9 && inside.z > 3.0, "kept in: {inside}");
    // Down through the open hatch of the second hold.
    let down = swum(DVec3::new(25.6, 14.0, 1.0), DVec3::NEG_Y, 5);
    assert!(down.y < 7.0, "in through the hatch: {down}");
    let near: Vec<_> = there.obstacles(there.at + down, 3.0).collect();
    assert!(
        near.iter()
            .all(|o| !o.holds(there.at + down, 0.9 * NYMPH_RADIUS_M))
    );
}

/// The Cedar Pride is laid under the nymph that dives to her, and taken up when it leaves.
#[test]
fn a_wreck_is_on_the_bed_while_the_nymph_is_under_the_water_near_it() {
    use crate::application::flight::FlyState;
    use bevy::ecs::system::RunSystemOnce;
    use timefly_core::flight::dive::Dive;
    use timefly_core::water::{Column, Water};
    use timefly_shell::terrain::testkit::region;
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Mesh>()
        .init_asset::<SubmergedMaterial>()
        .insert_resource(DrawnRegion {
            grid: region(29.43087, 34.97292, 2026, |_, _| -25.0),
            camera: Entity::PLACEHOLDER,
            settings: timefly_core::terrain::LodSettings::region(),
            holds_cloud: false,
        })
        .add_systems(Update, lay_wrecks);
    let mut laid = |dive: Dive, x: f64| {
        let column = Column {
            bed_m: -25.0,
            level_m: 0.0,
        };
        app.insert_resource(DiveState {
            dive,
            water: Some(WaterHere::new(column, Water::Sea, -10.0)),
            ..default()
        });
        app.insert_resource(FlyState {
            pos_m: DVec3::new(x, -10.0, 0.0),
            ..default()
        });
        for _ in 0..2_000 {
            app.update();
            std::thread::sleep(std::time::Duration::from_millis(2));
            let count = |wrecks: Query<&SunkenWreck>| wrecks.iter().count();
            let count = app.world_mut().run_system_once(count).unwrap();
            if (count > 0) == (x < 1_000.0 && dive != Dive::default()) {
                return count;
            }
        }
        panic!("nothing changed");
    };
    assert_eq!(laid(Dive::default(), 0.0), 0);
    assert_eq!(laid(Dive::Under { held_s: 0.0 }, 0.0), 1);
    assert_eq!(laid(Dive::Under { held_s: 0.0 }, 5_000.0), 0);
    assert_eq!(laid(Dive::Under { held_s: 0.0 }, 20.0), 1);
    assert_eq!(laid(Dive::default(), 20.0), 0);
}
