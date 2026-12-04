//! Headless tests of the boats (M5 plan Task 13): boats appear on a valid route's drawn river in
//! their era, float on it and collide, a date change to the 1340 BCE stop removes them before the
//! new world shows, and the meshes keep to their hull.

use std::sync::Arc;

use bevy::asset::AssetPlugin;
use bevy::math::{DVec2, DVec3};
use bevy::prelude::*;
use timefly_core::deep_time::YearsBp;
use timefly_core::flight::obstacles::Obstacle;
use timefly_core::geo::{geo_to_render, latlon_to_geo};
use timefly_core::maritime::drawn::{DrawnWater, drawn_water_at};
use timefly_core::maritime::routes::Route;
use timefly_core::maritime::shipped_vessels;
use timefly_core::settlement::bce_age;
use timefly_core::terrain::LodSettings;
use timefly_core::worldgen::generate::{Field, RegionGrid, RegionSpec};
use timefly_core::worldgen::grid::encode_river;
use timefly_core::worldgen::{APRON_SIZE_M, REGION_SIZE_M};

use super::*;
use crate::fly_camera::FlyState;
use crate::plants::PlantView;
use crate::plants::obstacles::MovingObstacles;
use crate::region::RegionSnapshotChanged;

fn indus() -> usize {
    shipped_vessels()
        .iter()
        .position(|v| v.id == "harappan-river-boat")
        .unwrap()
}

/// A region at Mohenjo-daro at `age` whose plain stands 20 m up, crossed west to east by a
/// gently meandering river 120 m wide (water at 10 m) from x = −100 km to the sea east of
/// x = 100 km, its texels as the generator writes them, flow freed as on the shown grid.
fn river_grid(age: YearsBp) -> Arc<RegionGrid> {
    let spec = RegionSpec::new(geo_to_render(latlon_to_geo(27.33, 68.14)), age, 1);
    let n = (spec.inner_res * spec.inner_res) as usize;
    let mut inner = Field::dry(
        spec.inner_res,
        REGION_SIZE_M,
        vec![20.0; n],
        vec![[0; 4]; n],
    );
    let half_width = 60.0;
    let band = half_width + 2.0 * inner.spacing_m();
    let res = inner.res();
    let wave = std::f64::consts::TAU / 30_000.0;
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
            let centre = 2_000.0 * (wave * x).sin();
            let slope = 2_000.0 * wave * (wave * x).cos();
            let offset = (centre - z) / (1.0 + slope * slope).sqrt();
            if offset.abs() <= band {
                inner.elevation_m_mut()[i] = 7.0;
                inner.water_level_m_mut()[i] = 10.0;
                inner.river_mut()[i] =
                    encode_river((half_width - offset.abs()) as f32, 0.0, 0.0, offset as f32);
            }
        }
    }
    inner.free_rivers();
    let an = (spec.apron_res * spec.apron_res) as usize;
    let apron = Field::dry(
        spec.apron_res,
        APRON_SIZE_M,
        vec![20.0; an],
        vec![[0; 4]; an],
    );
    Arc::new(RegionGrid {
        spec,
        inner,
        apron,
        boulders: Vec::new(),
    })
}

/// The continental route across the test region: 10 km chords along z = 0 to the sea.
fn route(grid: &RegionGrid) -> Route {
    let basis = grid.spec.frame().basis();
    let points = (0..=22)
        .map(|k| {
            basis
                .local_to_dir(-100_000.0 + 10_000.0 * f64::from(k), 0.0)
                .0
        })
        .collect();
    Route::new(points, true)
}

fn app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Mesh>()
        .init_asset::<StandardMaterial>();
    add_headless_ship_systems(&mut app);
    app
}

fn look_at(app: &mut App, grid: &Arc<RegionGrid>) {
    app.insert_resource(PlantView {
        grid: grid.clone(),
        settings: LodSettings::region(),
        camera_local_m: DVec3::new(0.0, 200.0, 0.0),
        heading: DVec2::new(0.0, 1.0),
    });
}

fn boats(app: &mut App) -> Vec<Ship> {
    let world = app.world_mut();
    world.query::<&Ship>().iter(world).cloned().collect()
}

#[test]
fn boats_sail_their_drawn_river_in_their_era() {
    let grid = river_grid(bce_age(2260.0));
    let mut app = app();
    look_at(&mut app, &grid);
    // No route yet (the era's pass is not ready): no boats.
    app.update();
    assert!(boats(&mut app).is_empty());
    app.insert_resource(VesselRoutes {
        age: Some(grid.spec.snapshot),
        routes: vec![(indus(), Ok(route(&grid)))],
    });
    app.update();
    let ships = boats(&mut app);
    let shown = app.world().resource::<Ships>().shown().to_vec();
    assert_eq!(shown.len(), 1);
    let length = shown[0].path.length_m();
    assert!(length > 200_000.0, "{length}");
    let v = &shipped_vessels()[indus()];
    assert_eq!(ships.len() as u32, v.count_on(length));
    // Every boat floats on the drawn river, at its level, heading along it.
    for ship in &ships {
        for t in [0.0, 600.0, 86_400.0] {
            let pose = boat_pose(&grid, &shown[0].path, v, ship, t);
            let at = DVec2::new(pose.at_m.x, pose.at_m.z);
            assert!(
                matches!(drawn_water_at(&grid, at), DrawnWater::River { ribbon_m } if f64::from(ribbon_m) >= v.hull.beam_m),
                "{at:?}"
            );
            assert!((pose.at_m.y - 10.0).abs() < 0.1, "{}", pose.at_m.y);
            assert!((pose.heading.length() - 1.0).abs() < 1e-9);
            // Its hull and mast: the box about it, turned to its heading.
            let [hull, mast] = pose.obstacles(v);
            let Obstacle::OrientedBox {
                centre_m, half_m, ..
            } = hull
            else {
                panic!("{hull:?}");
            };
            assert!((centre_m.xz() - at).length() < 1e-9);
            assert_eq!(half_m.x, 6.0);
            assert_eq!(half_m.z, 1.5);
            let Obstacle::Capsule { base_m, .. } = mast else {
                panic!("{mast:?}");
            };
            assert!((base_m.xz() - at).length() < v.hull.length_m / 2.0);
            // Ahead of the hull's centre along its heading (the mast stands forward).
            assert!((base_m.xz() - at).dot(pose.heading) > 0.0);
        }
    }
    // Shown, with their wakes.
    let world = app.world_mut();
    let hidden = world
        .query_filtered::<&Visibility, With<Ship>>()
        .iter(world)
        .filter(|v| **v == Visibility::Hidden)
        .count();
    assert_eq!(hidden, 0);
}

#[test]
fn a_hull_near_the_fly_is_an_obstacle_that_moves_with_it() {
    let grid = river_grid(bce_age(2260.0));
    let mut app = app();
    look_at(&mut app, &grid);
    app.insert_resource(VesselRoutes {
        age: Some(grid.spec.snapshot),
        routes: vec![(indus(), Ok(route(&grid)))],
    });
    app.update();
    assert!(app.world().resource::<MovingObstacles>().0.is_empty());
    // Put the fly beside the first boat as it is now.
    let ship = boats(&mut app)[0].clone();
    let shown = app.world().resource::<Ships>().shown()[0].clone();
    let v = &shipped_vessels()[indus()];
    let elapsed = app.world().resource::<Time<Virtual>>().elapsed_secs_f64();
    let pose = boat_pose(&grid, &shown.path, v, &ship, elapsed);
    app.insert_resource(FlyState {
        pos_m: pose.at_m + DVec3::new(0.0, 3.0, 0.0),
        ..default()
    });
    app.update();
    let near = app.world().resource::<MovingObstacles>().0.clone();
    assert!(
        near.iter()
            .any(|o| matches!(o, Obstacle::OrientedBox { .. })),
        "{near:?}"
    );
    assert!(near.iter().any(|o| matches!(o, Obstacle::Capsule { .. })));
}

#[test]
fn a_date_change_to_the_1340_bce_stop_removes_the_boat_before_the_new_world_shows() {
    let old = river_grid(bce_age(2260.0));
    let mut app = app();
    look_at(&mut app, &old);
    app.insert_resource(VesselRoutes {
        age: Some(old.spec.snapshot),
        routes: vec![(indus(), Ok(route(&old)))],
    });
    app.update();
    assert!(!boats(&mut app).is_empty());
    // The date changes to 1340 BCE: the old world still shows while the new one generates, but
    // its boats go at once.
    let new = river_grid(bce_age(1340.0));
    app.world_mut().write_message(RegionSnapshotChanged {
        from: old.spec.snapshot,
        to: new.spec.snapshot,
        spec: new.spec,
    });
    app.update();
    assert!(boats(&mut app).is_empty());
    assert!(app.world().resource::<Ships>().shown().is_empty());
    // Nor do they come back while the old grid is still the one shown.
    app.update();
    assert!(boats(&mut app).is_empty());
    // The new world shows, with the same river: the Harappan boat's era is over, so even a
    // route for it draws nothing.
    look_at(&mut app, &new);
    app.insert_resource(VesselRoutes {
        age: Some(new.spec.snapshot),
        routes: vec![(indus(), Ok(route(&new)))],
    });
    app.update();
    app.update();
    assert!(boats(&mut app).is_empty());
    // Back to 2260 BCE: the boats return where the clock says.
    look_at(&mut app, &old);
    app.insert_resource(VesselRoutes {
        age: Some(old.spec.snapshot),
        routes: vec![(indus(), Ok(route(&old)))],
    });
    app.update();
    assert!(!boats(&mut app).is_empty());
}

#[test]
fn leaving_the_region_removes_the_boats() {
    let grid = river_grid(bce_age(2260.0));
    let mut app = app();
    look_at(&mut app, &grid);
    app.insert_resource(VesselRoutes {
        age: Some(grid.spec.snapshot),
        routes: vec![(indus(), Ok(route(&grid)))],
    });
    app.update();
    assert!(!boats(&mut app).is_empty());
    app.world_mut().remove_resource::<PlantView>();
    app.update();
    assert!(boats(&mut app).is_empty());
    let world = app.world_mut();
    assert_eq!(world.query::<&Mesh3d>().iter(world).count(), 0);
}

#[test]
fn a_boat_is_where_the_clock_says_however_it_got_there() {
    let grid = river_grid(bce_age(2260.0));
    let mut app = app();
    look_at(&mut app, &grid);
    app.insert_resource(VesselRoutes {
        age: Some(grid.spec.snapshot),
        routes: vec![(indus(), Ok(route(&grid)))],
    });
    app.update();
    let ship = boats(&mut app)[1].clone();
    let shown = app.world().resource::<Ships>().shown()[0].clone();
    let v = &shipped_vessels()[indus()];
    let a = boat_pose(&grid, &shown.path, v, &ship, 5_000.0);
    // The same slot rebuilt in a fresh app is at the same place at the same clock.
    let mut again = app_with(&grid);
    let ship2 = boats(&mut again)[1].clone();
    let shown2 = again.world().resource::<Ships>().shown()[0].clone();
    assert_eq!(ship2.phase_m, ship.phase_m);
    assert_eq!(boat_pose(&grid, &shown2.path, v, &ship2, 5_000.0), a);
    // Ten minutes later it has moved on at its speed, no farther.
    let b = boat_pose(&grid, &shown.path, v, &ship, 5_600.0);
    let moved = (b.at_m.xz() - a.at_m.xz()).length();
    assert!(moved > 0.0 && moved <= 600.0 * v.speed_mps + 1.0, "{moved}");
}

fn app_with(grid: &Arc<RegionGrid>) -> App {
    let mut app = app();
    look_at(&mut app, grid);
    app.insert_resource(VesselRoutes {
        age: Some(grid.spec.snapshot),
        routes: vec![(indus(), Ok(route(grid)))],
    });
    app.update();
    app
}

#[test]
fn the_meshes_keep_to_the_hull() {
    let v = &shipped_vessels()[indus()];
    let hull = meshes::hull_mesh(&v.hull);
    let positions = hull
        .attribute(Mesh::ATTRIBUTE_POSITION)
        .and_then(|a| a.as_float3())
        .unwrap();
    let (half_l, half_b) = (v.hull.length_m as f32 / 2.0, v.hull.beam_m as f32 / 2.0);
    let mut lowest = f32::MAX;
    for p in positions {
        assert!(
            p[0].abs() <= half_l + 1e-4 && p[2].abs() <= half_b + 1e-4,
            "{p:?}"
        );
        lowest = lowest.min(p[1]);
    }
    assert!((lowest + v.hull.draft_m as f32).abs() < 1e-4, "{lowest}");
    // The prow and stern rise above the deck.
    let highest = positions.iter().map(|p| p[1]).fold(f32::MIN, f32::max);
    assert!(highest > meshes::DECK_M + 1.5, "{highest}");
    // Small: a boat is a handful of draws of a few hundred triangles.
    let triangles = meshes::triangle_count(&hull)
        + meshes::triangle_count(&meshes::sail_mesh())
        + meshes::triangle_count(&wake::wake_mesh());
    assert!(triangles < 400, "{triangles}");
}
