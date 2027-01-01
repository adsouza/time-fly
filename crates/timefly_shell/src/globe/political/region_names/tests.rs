use super::super::position_labels;
use super::super::tests::{camera, shipped, shown, spawn_labels};
use super::*;
use crate::application::position::Place;
use bevy::math::{Affine2, DVec2};
use std::time::Duration;
use timefly_core::region::grid::{Field, RegionSpec};
use timefly_core::region::{APRON_SIZE_M, REGION_SIZE_M};
use timefly_core::terrain::LodSettings;

const EYE_M: f32 = 150_000.0;

/// A region of bare ground 200 m up round a place, `years` ago.
fn region(lat: f64, lon: f64, years: f64) -> Arc<RegionGrid> {
    let ground = |size_m| Field::dry(3, size_m, vec![200.0; 9], vec![[0; 4]; 9]);
    let center = geo_to_render(latlon_to_geo(lat, lon));
    Arc::new(RegionGrid {
        spec: RegionSpec::new(center, timefly_core::deep_time::YearsBp(years), 1),
        inner: ground(REGION_SIZE_M),
        apron: ground(APRON_SIZE_M),
        boulders: Vec::new(),
    })
}

fn fly_over(lat_deg: f64, lon_deg: f64, era_years: f64) -> FlyPlace {
    FlyPlace(Some(Place {
        world: ShotWorld::Region,
        lat_deg,
        lon_deg,
        altitude_m: 100_000.0,
        heading_deg: 0.0,
        look_pitch_deg: 90.0,
        era_years,
    }))
}

/// The fly so high (m) over ground 200 m up.
fn at_height(agl_m: f32) -> FlyAltitude {
    FlyAltitude(Some(Altitude::Metres {
        asl_m: agl_m + 200.0,
        agl_m,
    }))
}

/// Straight down on the region's centre with north up, against a render origin off it.
fn overhead(origin: RenderOrigin) -> Transform {
    let eye = origin.to_render(bevy::math::DVec3::new(0.0, f64::from(EYE_M), 0.0));
    Transform::from_translation(eye).looking_to(Vec3::NEG_Y, Vec3::NEG_Z)
}

/// The region round a place from straight above, with the minimap at the top left.
fn above(lat: f64, lon: f64, years: f64) -> App {
    let mut app = App::new();
    let mut surveys = Assets::<Borders>::default();
    let atlas = surveys.add(shipped());
    let origin = RenderOrigin {
        origin_m: DVec2::new(9_375.0, -4_687.5),
    };
    let eye = app
        .world_mut()
        .spawn((RegionCamera, camera(1.0), overhead(origin)))
        .id();
    app.world_mut().spawn((
        Minimap,
        ComputedNode {
            size: Vec2::splat(476.0),
            inverse_scale_factor: 0.5,
            ..default()
        },
        // 238 logical pixels square, from (12, 150).
        UiGlobalTransform::from(Affine2::from_translation(Vec2::new(262.0, 538.0))),
    ));
    app.insert_resource(surveys)
        .init_resource::<super::super::DrawnMap>()
        .init_resource::<RegionCities>()
        .init_resource::<Time<Real>>()
        .init_resource::<CloudDensity>()
        .insert_resource(origin)
        .insert_resource(DrawnRegion {
            grid: region(lat, lon, years),
            camera: eye,
            settings: LodSettings::region(),
            holds_cloud: false,
        })
        .insert_resource(PoliticalMap {
            globe: Some(atlas),
            language: "en".into(),
            ..default()
        })
        .insert_resource(fly_over(lat, lon, years))
        .insert_resource(at_height(100_000.0))
        .add_systems(Update, (find_region_cities, position_labels).chain());
    spawn_labels(&mut app);
    app.update();
    app
}

/// Where the label reading `name` starts (HUD pixels).
fn place_of(app: &mut App, name: &str) -> Vec2 {
    let world = app.world_mut();
    let mut labels = world.query::<(&Text, &Node)>();
    let (_, node) = labels.iter(world).find(|(text, _)| text.0 == name).unwrap();
    let (Val::Px(x), Val::Px(y)) = (node.left, node.top) else {
        panic!("{name}: {node:?}");
    };
    Vec2::new(x, y)
}

fn later(app: &mut App) {
    let mut clock = app.world_mut().resource_mut::<Time<Real>>();
    clock.advance_by(Duration::from_millis(200));
    app.update();
}

#[test]
fn a_region_from_straight_above_names_its_cities_where_they_stand() {
    // Leipzig in 1991, with Halle 32 km to its north-west.
    let mut app = above(51.34, 12.37, 36.0);
    let names = shown(&mut app);
    assert!(names.len() > 2 && names.len() <= LABELS, "{names:?}");
    assert_eq!(names[0], "Leipzig", "{names:?}");
    let leipzig = place_of(&mut app, "Leipzig");
    let centre = Vec2::new(640.0, 400.0);
    assert!(leipzig.distance(centre) < 25.0, "{leipzig}");
    let halle = names.iter().find(|n| n.starts_with("Halle"));
    let halle = place_of(&mut app, halle.expect("Halle"));
    assert!(halle.x < leipzig.x && halle.y < leipzig.y, "{halle}");
    // The HUD drawn twice as big: a node's place is multiplied by it.
    app.insert_resource(UiScale(2.0));
    later(&mut app);
    let big = place_of(&mut app, "Leipzig");
    assert!((big * 2.0).distance(leipzig) < 0.5, "{big}");
}

#[test]
fn a_past_region_uses_the_names_of_its_day() {
    // Istanbul in 1526 (500 years before 2026).
    let mut app = above(41.01, 28.96, 501.0);
    let names = shown(&mut app);
    assert!(names.contains(&"Constantinople".to_owned()), "{names:?}");
}

#[test]
fn the_names_need_the_minimap_a_clear_view_and_a_camera_looking_straight_down() {
    let mut app = above(51.34, 12.37, 36.0);
    let origin = *app.world().resource::<RenderOrigin>();
    assert!(!shown(&mut app).is_empty());

    let set_map = |app: &mut App, size: f32| {
        let world = app.world_mut();
        let mut map = world.query_filtered::<&mut ComputedNode, With<Minimap>>();
        map.single_mut(world).unwrap().size = Vec2::splat(size);
        later(app);
    };
    set_map(&mut app, 0.0);
    assert!(shown(&mut app).is_empty(), "the map is hidden");
    set_map(&mut app, 476.0);
    assert!(!shown(&mut app).is_empty());

    app.insert_resource(CloudDensity(1.0));
    later(&mut app);
    assert!(shown(&mut app).is_empty(), "in the cloud");
    app.insert_resource(CloudDensity(0.0));

    let tilt = |app: &mut App, deg: f32| {
        let mut pose = overhead(origin);
        pose.rotate_local_x(deg.to_radians());
        let world = app.world_mut();
        let mut eye = world.query_filtered::<&mut Transform, With<RegionCamera>>();
        *eye.single_mut(world).unwrap() = pose;
        later(app);
    };
    tilt(&mut app, 10.0);
    assert!(shown(&mut app).is_empty(), "tilted");
    tilt(&mut app, 0.5);
    assert!(!shown(&mut app).is_empty(), "as good as straight down");
}

#[test]
fn the_names_show_only_from_over_8_km_above_the_ground() {
    let mut app = above(51.34, 12.37, 36.0);
    for (height, named) in [
        (8_100.0, true),
        (7_900.0, false), // 8,100 m over the sea.
        (900.0, false),
        (8_100.0, true),
    ] {
        app.insert_resource(at_height(height));
        later(&mut app);
        assert_eq!(!shown(&mut app).is_empty(), named, "{height} m");
    }
}

#[test]
fn names_keep_off_the_minimap() {
    let mut app = above(51.34, 12.37, 36.0);
    let hud = Rect::new(12.0, 0.0, 250.0, 388.0);
    for name in shown(&mut app) {
        assert!(!hud.contains(place_of(&mut app, &name)), "{name}");
    }
    // Over a map as big as the screen there is room for none.
    let world = app.world_mut();
    let mut map = world.query_filtered::<&mut ComputedNode, With<Minimap>>();
    map.single_mut(world).unwrap().size = Vec2::splat(9_000.0);
    later(&mut app);
    assert!(shown(&mut app).is_empty());
}

#[test]
fn a_new_region_brings_its_own_cities() {
    let mut app = above(51.34, 12.37, 36.0);
    let eye = app.world().resource::<DrawnRegion>().camera;
    app.insert_resource(DrawnRegion {
        grid: region(48.86, 2.35, 36.0),
        camera: eye,
        settings: LodSettings::region(),
        holds_cloud: false,
    })
    .insert_resource(fly_over(48.86, 2.35, 36.0));
    app.update();
    let names = shown(&mut app);
    assert_eq!(names[0], "Paris", "{names:?}");
    assert!(!names.contains(&"Leipzig".to_owned()), "{names:?}");
}

#[test]
fn an_ancient_region_names_its_documented_sites() {
    let mut app = above(30.585, 31.177, 5000.0);
    let names = shown(&mut app);
    // Tell el-Samara and Tell el-Iswid crowd Tell el-Farkha in the 1280×800 test viewport.
    for expected in ["Buto", "Tell el-Farkha"] {
        assert!(
            names.iter().any(|n| n == expected),
            "{expected} missing: {names:?}"
        );
    }
    assert!(!names.iter().any(|n| n == "Bouto"), "{names:?}");

    let mut lower = above(29.97, 31.28, 5000.0);
    let lower_names = shown(&mut lower);
    for expected in ["Memphis", "Maadi"] {
        assert!(
            lower_names.iter().any(|n| n == expected),
            "{expected} missing: {lower_names:?}"
        );
    }
}
