use bevy::mesh::VertexAttributeValues;

use super::*;

#[test]
fn boxes_hold_what_turns() {
    let parts = models::turbine_parts();
    let look = arm_boxes(3, 9, [0.03, 1.], |out| {
        Vec3::new(0.012, 0., 0.034 - 0.024 * out)
    });
    let Some(VertexAttributeValues::Float32x3(points)) =
        parts.rotor.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        panic!("no points");
    };
    // Most of the blades are in them, and they are not a disc.
    let held = points.iter().map(|p| Vec3::from(*p)).filter(|p| {
        let within = |b: &Bounds| ((*p - b.centre).abs() - b.half).max_element() < 0.03;
        look.parts.iter().any(within)
    });
    assert!(held.count() as f32 > 0.95 * points.len() as f32);
    let between = Quat::from_rotation_x(1.) * Vec3::Y * 0.6;
    let hit = |b: &Bounds| ((between - b.centre).abs() - b.half).max_element() < 0.;
    assert!(!look.parts.iter().any(hit));
}

#[test]
fn sails_turn_by_the_clock_about_their_shaft() {
    let shaft = Vec3::new(0.99, 0.14, 0.).normalize();
    let turns = Turns {
        lies: Quat::from_rotation_arc(Vec3::X, shaft),
        axis: Vec3::X,
        speed: 1.2,
        phase: 0.4,
    };
    for now in [0., 3., 90_000.] {
        let turned = turns.at(now) * Vec3::X;
        assert!(turned.distance(shaft) < 1e-4);
    }
    let whole = std::f64::consts::TAU / 1.2;
    assert!(turns.at(5.).angle_between(turns.at(5. + whole)) < 1e-3);
    assert!(turns.at(5.).angle_between(turns.at(6.)) > 1.);
}

#[test]
fn a_big_turbine_is_seen_for_kilometres_and_a_pump_is_not() {
    let placed = |engine, rotor_m: f32| Placed {
        at: Vec3::ZERO,
        engine,
        hub_m: rotor_m,
        rotor_m,
        at_sea: false,
        yaw: 0.,
        banded: false,
        look: 0,
        seed: 1,
    };
    assert!(reach_m(&placed(Engine::Turbine, 160.)) > 10_000.);
    assert!(reach_m(&placed(Engine::Lattice, 17.)) < 2_000.);
    let mill = |mill| reach_m(&placed(Engine::Mill(mill), 0.));
    assert!(mill(Mill::Smock) > 2. * mill(Mill::FarmPump));
}

#[test]
fn mill_sweep_covers_every_mill_kind() {
    assert!(mill_sweep(Mill::Panemone, 8.0).parts.is_empty());
    assert_eq!(mill_sweep(Mill::FarmPump, 6.0).parts.len(), 24);
    assert_eq!(mill_sweep(Mill::WoodPump, 6.0).parts.len(), 24);
    assert_eq!(mill_sweep(Mill::Cloth, 10.0).parts.len(), 48);
    assert_eq!(mill_sweep(Mill::SailPump, 10.0).parts.len(), 48);
    let smock = mill_sweep(Mill::Smock, 10.0);
    assert_eq!(smock.parts.len(), 24);
    assert!(smock.parts.iter().any(|b| b.half.z == 1.0));
    assert!(smock.parts.iter().any(|b| b.half.z == 0.2));
}

fn wind_test_app() -> App {
    use bevy::asset::AssetPlugin;
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Mesh>()
        .init_asset::<StandardMaterial>()
        .init_resource::<SettlementTiles>()
        .init_resource::<WindDrawn>()
        .add_systems(Update, draw);
    app
}

fn wind_placed(x: f32, engine: Engine, rotor_m: f32, at_sea: bool) -> Placed {
    Placed {
        at: Vec3::new(x, 10.0, 0.0),
        engine,
        hub_m: rotor_m.max(12.0),
        rotor_m,
        at_sea,
        yaw: 0.0,
        banded: false,
        look: 0,
        seed: 1,
    }
}

fn wind_view(grid: &std::sync::Arc<timefly_core::region::grid::RegionGrid>, x: f64) -> PlantView {
    use timefly_core::terrain::LodSettings;
    PlantView {
        grid: grid.clone(),
        camera_local_m: DVec3::new(x, 20.0, 0.0),
        heading: DVec2::NEG_Y,
        settings: LodSettings::region(),
    }
}

#[test]
fn draws_turbines_and_mills_and_despawns_when_left() {
    use crate::settlement::scene_tests::{region, shown_tile};
    use timefly_settlement::tiles::{SettlementTileKey, TileLayout};

    let grid = region(52.0, 5.0, 2026, |_, _| 10.0);
    let mut app = wind_test_app();
    app.update();

    let key = SettlementTileKey::containing(DVec2::ZERO);
    let mut layout = TileLayout::default();
    layout.survey.wind = vec![
        wind_placed(10.0, Engine::Turbine, 80.0, false),
        wind_placed(30.0, Engine::Lattice, 17.0, true),
        wind_placed(50.0, Engine::Mill(Mill::Smock), 0.0, false),
        wind_placed(70.0, Engine::Mill(Mill::Panemone), 0.0, false),
        wind_placed(200_000.0, Engine::Turbine, 80.0, false),
    ];
    let tile = app.world_mut().spawn_empty().id();
    app.world_mut()
        .resource_mut::<SettlementTiles>()
        .shown
        .insert(key, shown_tile(key, tile, layout));
    app.insert_resource(wind_view(&grid, 0.0));
    for _ in 0..5 {
        app.update();
        if !app.world().resource::<WindDrawn>().building() {
            break;
        }
    }
    assert_eq!(app.world().resource::<WindDrawn>().standing().count(), 4);

    app.insert_resource(wind_view(&grid, 100_000.0));
    app.update();
    assert_eq!(app.world().resource::<WindDrawn>().standing().count(), 0);

    app.world_mut().remove_resource::<PlantView>();
    app.update();
    assert!(!app.world().resource::<WindDrawn>().building());
}

#[test]
fn shortens_reach_when_more_than_most_turbines_stand_near() {
    use crate::settlement::scene_tests::{region, shown_tile};
    use timefly_settlement::tiles::{SettlementTileKey, TileLayout};

    let grid = region(52.0, 5.0, 2026, |_, _| 10.0);
    let mut app = wind_test_app();
    let key = SettlementTileKey::containing(DVec2::ZERO);
    let mut layout = TileLayout::default();
    layout.survey.wind = (0..MOST + 10)
        .map(|i| wind_placed(i as f32 * 5.0, Engine::Turbine, 80.0, false))
        .collect();
    let tile = app.world_mut().spawn_empty().id();
    app.world_mut()
        .resource_mut::<SettlementTiles>()
        .shown
        .insert(key, shown_tile(key, tile, layout));
    app.insert_resource(wind_view(&grid, 0.0));
    app.update();
    assert!(app.world().resource::<WindDrawn>().reach < 1.0);
    app.world_mut().resource_mut::<WindDrawn>().reach = 1.0;
    app.insert_resource(wind_view(&grid, 500.0));
    app.update();
    assert!(app.world().resource::<WindDrawn>().reach < 1.0);
}
