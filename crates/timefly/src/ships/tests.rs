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
use timefly_core::region::grid::encode_river;
use timefly_core::region::grid::{Field, RegionGrid, RegionSpec};
use timefly_core::region::{APRON_SIZE_M, REGION_SIZE_M};
use timefly_core::settlement::bce_age;
use timefly_core::terrain::LodSettings;

use super::company::Taken;
use super::*;
use crate::fly_camera::FlyState;
use crate::region::RegionSnapshotChanged;
use crate::scene::PlantView;
use crate::scene::obstacles::MovingObstacles;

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

pub(super) fn app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Mesh>()
        .init_asset::<Image>()
        .init_asset::<StandardMaterial>();
    add_headless_ship_systems(&mut app);
    app
}

pub(super) fn look_at(app: &mut App, grid: &Arc<RegionGrid>) {
    app.insert_resource(PlantView {
        grid: grid.clone(),
        settings: LodSettings::region(),
        camera_local_m: DVec3::new(0.0, 200.0, 0.0),
        heading: DVec2::new(0.0, 1.0),
    });
}

fn finish_tracing(app: &mut App) {
    for _ in 0..10_000 {
        app.update();
        if app.world().resource::<Ships>().built {
            return;
        }
    }
    panic!("ship routes did not finish");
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
    finish_tracing(&mut app);
    let ships = boats(&mut app);
    let shown = app.world().resource::<Ships>().shown().to_vec();
    // The river, and its course on past the mouth over the sea (an estuary's stretch).
    assert_eq!(shown.len(), 2);
    let length = shown[0].path.length_m();
    assert!(length > 200_000.0, "{length}");
    assert!(shown[1].path.points().iter().all(|p| p.x > 100_000.0));
    let v = &shipped_vessels()[indus()];
    let count: u32 = shown.iter().map(|s| v.count_on(s.path.length_m())).sum();
    assert_eq!(ships.len() as u32, count);
    // Every boat on the river floats on it, at its level, heading along it.
    for ship in ships.iter().filter(|s| s.route == 0) {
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
            let [hull, mast] = pose.obstacles(v, kit_heights()[indus()].as_ref().unwrap());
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

/// A river vessel whose whole course is tidal sails it: the region draws no river there for its
/// hull to fit (2026-12-28: no barge was under way on the Thames at London).
#[test]
fn a_river_boat_sails_a_course_that_is_all_tidal_water() {
    let grid = river_grid(bce_age(2260.0));
    let basis = grid.spec.frame().basis();
    let tidal = [-60_000.0, 0.0, 60_000.0].map(|z| basis.local_to_dir(120_000.0, z).0);
    let shown = trace_routes(
        &grid,
        &VesselRoutes {
            age: Some(grid.spec.snapshot),
            routes: vec![(indus(), Ok(Route::new(tidal.to_vec(), true)))],
        },
    );
    assert_eq!(shown.len(), 1);
    let path = &shown[0].path;
    assert!(path.length_m() > 100_000.0, "{}", path.length_m());
    assert!(
        path.points()
            .iter()
            .all(|&p| drawn_water_at(&grid, p) == DrawnWater::Standing)
    );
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
    finish_tracing(&mut app);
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
    finish_tracing(&mut app);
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
    finish_tracing(&mut app);
    app.update();
    assert!(boats(&mut app).is_empty());
    // Back to 2260 BCE: the boats return where the clock says.
    look_at(&mut app, &old);
    app.insert_resource(VesselRoutes {
        age: Some(old.spec.snapshot),
        routes: vec![(indus(), Ok(route(&old)))],
    });
    finish_tracing(&mut app);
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
    finish_tracing(&mut app);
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
    finish_tracing(&mut app);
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
    finish_tracing(&mut app);
    app
}

fn archived_liners() -> timefly_core::maritime::VesselTable {
    timefly_core::maritime::table_from_json(include_str!(
        "../../../../data/culture/archived-liners.json"
    ))
    .unwrap()
}

/// A hull with its deck.
fn whole_hull(
    h: &timefly_core::maritime::Hull,
    form: &kits::HullForm,
) -> timefly_landmarks::geometry::Builder {
    let shell = meshes::hull(h, form);
    let mut all = shell.skin;
    all.append(&shell.deck, Vec3::ZERO);
    all.shape().clone()
}

/// Every kit's hull keeps to its type's length and beam and reaches its draft; its spars,
/// cabins, funnels and sails keep to its length (a dragon reaches a little past it); and a boat
/// stays a handful of draws of at most a couple of thousand triangles, a few hundred more where
/// it is hung with shields.
#[test]
fn every_kit_keeps_to_its_hull() {
    let table = timefly_core::maritime::shipped_table();
    let mut kitted = Vec::new();
    let archive = archived_liners();
    for t in table.types.iter().chain(&archive.types) {
        let Some(kit) = kits::kit(&t.id) else {
            continue;
        };
        kitted.push(t.id.as_str());
        let (half_l, half_b) = (t.hull.length_m as f32 / 2.0, t.hull.beam_m as f32 / 2.0);
        let hull = whole_hull(&t.hull, &kit.form);
        let mut lowest = f32::MAX;
        for p in hull.positions() {
            assert!(
                p.x.abs() <= half_l + 1e-3 && p.z.abs() <= half_b + 1e-3,
                "{}: {p:?}",
                t.id
            );
            lowest = lowest.min(p.y);
        }
        assert!(
            (lowest + t.hull.draft_m as f32).abs() < 1e-3,
            "{}: {lowest}",
            t.id
        );
        let g = meshes::kit_geometry(&kit, &t.hull);
        let mut triangles = 0;
        let reach = half_l + if kit.dragon.is_some() { 1.4 } else { 0.0 };
        for b in g.body.iter().map(|p| p.part.shape()) {
            triangles += meshes::triangle_count(&b.mesh());
            for p in b.positions() {
                assert!(p.x.abs() <= reach + 1e-3, "{}: {p:?}", t.id);
            }
        }
        for (b, foot) in g
            .sails
            .iter()
            .flat_map(|(s, foot)| [(&s.cloth, foot), (&s.yards, foot)])
        {
            triangles += meshes::triangle_count(&b.mesh());
            for p in b.positions() {
                assert!((*p + *foot).x.abs() <= half_l + 1e-3, "{}: {p:?}", t.id);
            }
        }
        // Every oar shares one mesh and material (one instanced draw), as does the wheel.
        if let Some((oar, pins)) = &g.oars {
            triangles += meshes::triangle_count(&oar.part.shape().mesh()) * pins.len();
            for (thole, _) in pins {
                assert!(thole.x.abs() <= half_l + 1e-3, "{}: {thole:?}", t.id);
            }
        }
        if let Some((wheel, axle)) = &g.wheel {
            triangles += meshes::triangle_count(&wheel.part.shape().mesh());
            for p in wheel.part.shape().positions() {
                assert!((*p + *axle).x.abs() <= half_l + 1e-3, "{}: {p:?}", t.id);
            }
        }
        let draws = g.body.len()
            + g.sails.len()
            + usize::from(g.oars.is_some())
            + usize::from(g.wheel.is_some());
        // A cruise ship is the largest thing on the water, and few are ever near.
        let cruises = cruise::of_type(&t.id).is_some();
        assert!(
            draws <= if cruises { 13 } else { 8 },
            "{}: {draws} draws",
            t.id
        );
        let most = match (cruises, kit.shields.is_some()) {
            (true, _) => 9_000,
            (_, true) => 2_800,
            _ => 2_000,
        };
        assert!(triangles < most, "{}: {triangles}", t.id);
    }
    // The river types sail first.
    for id in [
        "harappan-river-boat",
        "nile-reed-skiff",
        "egyptian-plank-boat",
        "mesopotamian-reed-boat",
        "quffa",
        "chinese-junk",
        "river-paddle-steamer",
        "river-cargo-ship",
        "european-river-barge",
        "motor-barge",
        "dugout-canoe",
        "birchbark-canoe",
    ] {
        assert!(kitted.contains(&id), "{id}");
    }
    // The Harappan prow and stern rise above its deck.
    let harappan = kits::kit("harappan-river-boat").unwrap();
    let v = &shipped_vessels()[indus()];
    let hull = whole_hull(&v.hull, &harappan.form);
    let highest = hull
        .positions()
        .iter()
        .map(|p| p.y)
        .fold(f32::MIN, f32::max);
    assert!(highest > harappan.form.deck_m + 1.5, "{highest}");
}

#[test]
fn cargo_ship_hull_closes_ends_and_extends_deck_to_bow_and_stern() {
    let kit = kits::kit("cargo-ship").unwrap();
    let v = shipped_vessels()
        .iter()
        .find(|v| v.type_id == "cargo-ship")
        .unwrap();
    let b = whole_hull(&v.hull, &kit.form);
    let half_l = v.hull.length_m as f32 / 2.0;
    let deck_y = kit.form.deck_m - kit.form.deck_drop_m;
    let positions = b.positions();
    let has_end_cap = |sign: f32| {
        b.faces()
            .any(|pts| pts.iter().all(|p| (p.x - sign * half_l).abs() < 1e-3))
    };
    assert!(has_end_cap(-1.0), "stern transom must be closed");
    assert!(has_end_cap(1.0), "bow transom must be closed");
    let has_deck_at = |sign: f32| {
        positions
            .iter()
            .any(|p| (p.x - sign * half_l).abs() < 1e-3 && (p.y - deck_y).abs() < 0.2)
    };
    assert!(has_deck_at(-1.0), "deck must reach stern ring");
    assert!(has_deck_at(1.0), "deck must reach bow ring");
}

/// A longship's stem and sternpost sweep clear of the water into a dragon that stands over the
/// rail and looks ahead, and its shields hang along both sides over the oars' ports; a knarr, a
/// merchant's ship, has neither.
#[test]
fn a_longship_carries_a_dragon_and_a_row_of_shields_a_side() {
    let table = timefly_core::maritime::shipped_table();
    let of = |id: &str| {
        let t = table.types.iter().find(|t| t.id == id).unwrap();
        (kits::kit(id).unwrap(), t.hull)
    };
    let (kit, h) = of("norse-longship");
    let (half_l, half_b) = (h.length_m as f32 / 2.0, h.beam_m as f32 / 2.0);
    let ends = meshes::bottom_m(&kit.form, 1.0, h.draft_m as f32);
    assert!(ends > 2.0, "the stem's foot at {ends} m");
    let g = meshes::kit_geometry(&kit, &h);
    let points = |colour: usize| -> Vec<Vec3> {
        let pieces = g.body.iter().filter(|p| p.colour == colour);
        pieces
            .flat_map(|p| p.part.shape().positions().to_vec())
            .collect()
    };
    let stem = meshes::sheer_m(&kit.form, 1.0);
    let head = points(kit.spar_colour)
        .into_iter()
        .filter(|p| p.x > half_l + 0.7)
        .collect::<Vec<_>>();
    assert!(!head.is_empty() && head.iter().all(|p| p.y > stem + 1.0));

    let shields = kit.shields.unwrap();
    let bosses = points(shields.boss_colour);
    // Each boss stands farthest out at its middle.
    let middles: Vec<Vec3> = bosses.chunks(bosses.len() / 64).map(|b| b[0]).collect();
    assert_eq!(middles.len(), 64);
    let oars = g.oars.as_ref().unwrap();
    assert_eq!(oars.1.len(), 32);
    for m in &middles {
        let u = m.x / half_l;
        let rail = half_b * meshes::half_beam_share(&kit.form, u);
        assert!(m.z.abs() > rail - 0.05, "{m}: outside the rail at {rail}");
        let near = |a: f32, b: f32| (a - b).abs() < 0.6;
        let port = oars
            .1
            .iter()
            .find(|(p, side)| near(p.x, m.x) && side * m.z > 0.0);
        assert!(
            port.is_some_and(|(p, _)| p.y < m.y - 0.3 && p.y > 0.3),
            "{m}"
        );
    }
    // Yellow and black by turns.
    let [yellow, black] = shields
        .colours
        .map(|c| points(c).iter().filter(|p| p.x.abs() < 9.0).count());
    assert_eq!(yellow, black);

    let (knarr, _) = of("norse-knarr");
    assert!(knarr.dragon.is_none() && knarr.shields.is_none());
}

/// Oars sweep aft through the water and come out of it to swing forward; the stern wheel's
/// paddles move aft along the bottom; a mast that carries sail is rigged.
#[test]
fn oars_row_wheels_turn_and_masts_are_rigged() {
    let quarter = super::OAR_STROKE_S / 4.0;
    for side in [-1.0f32, 1.0] {
        let tip = |t: f32| {
            let stroke = super::ShipStroke::Oar {
                thole: Vec3::ZERO,
                side,
            };
            stroke
                .pose(t)
                .transform_point(Vec3::new(0.0, -0.55, 0.8).normalize() * 4.0)
        };
        // At the catch the blade is forward, at the finish aft; it is out over the
        // water only on the way forward, and always on its own side.
        assert!(tip(0.0).x > 1.0 && tip(2.0 * quarter).x < -1.0, "{side}");
        assert!(tip(quarter).y < tip(3.0 * quarter).y, "{side}");
        for k in 0..8 {
            assert!(tip(k as f32 * quarter / 2.0).z * side > 2.0, "{side} {k}");
        }
    }
    let wheel = super::ShipStroke::Wheel { axle: Vec3::ZERO };
    let paddle = |t: f32| wheel.pose(t).transform_point(Vec3::new(0.0, -1.0, 0.0));
    assert!(paddle(0.1).x < paddle(0.0).x, "the bottom paddle moves aft");
    let kit = kits::kit("european-sailing-ship").unwrap();
    let v = shipped_vessels()
        .iter()
        .find(|v| v.type_id == "european-sailing-ship")
        .unwrap();
    let rigged = meshes::kit_geometry(&kit, &v.hull);
    let mut bare = kit.clone();
    for m in &mut bare.masts {
        m.rig = kits::Rig::None;
    }
    let unrigged = meshes::kit_geometry(&bare, &v.hull);
    let ropes = |g: &meshes::KitGeometry| {
        g.body
            .iter()
            .find(|p| p.timber == Some(timber::SPAR))
            .map_or(0, |p| p.part.shape().positions().len())
    };
    assert!(ropes(&rigged) > ropes(&unrigged));
}

/// The boat renders of 2026-12-04: a boat 8 km off floated 5 m over the curved water, and the
/// wake, 4 cm over a surface whose depth is pulled up to a metre toward the eye, never showed.
#[test]
fn boats_drop_with_the_curvature_and_wakes_are_drawn_over_the_pulled_water() {
    // The sagitta at the boats' range.
    let c = Vec3::new(0.0, 60.0, 0.0);
    let far = dropped(Vec3::new(SHIP_RANGE_M, 10.0, 0.0), c);
    assert!((far.y - (10.0 - 5.023)).abs() < 0.01, "{}", far.y);
    assert_eq!(dropped(Vec3::new(0.0, 10.0, 0.0), c).y, 10.0);
    // The wake keeps its pixels (each point on its own view ray) and every point of it comes
    // nearer by at least the water's pull there: seen from astern too, where its arms reach
    // toward the camera (the renders' wake lost its near arms when the share was the apex's).
    for (at, size) in [
        (Vec3::new(30.0, 10.0, 20.0), 1.0),
        (Vec3::new(0.0, 10.0, 75.0), 1.0),
        (Vec3::new(-400.0, 10.0, 900.0), 1.0),
        (Vec3::new(5_000.0, 8.0, -2_000.0), 1.0),
        (Vec3::new(0.0, 10.0, 75.0), 0.35),
        (Vec3::new(-400.0, 10.0, 900.0), WAKE_MAX_SIZE),
    ] {
        let (placed, k) = wake_placement(at, c, size);
        let (ray, distance) = ((at - c).normalize(), (at - c).length());
        assert!((placed - c).normalize().dot(ray) > 1.0 - 1e-6);
        assert!(((placed - c).length() - k * distance).abs() < 1e-2);
        assert!((0.5..1.0).contains(&k));
        for i in 0..64 {
            let a = i as f32 / 64.0 * std::f32::consts::TAU;
            let r = WAKE_REACH_M * size * (i % 4) as f32 / 3.0;
            let p = at + Vec3::new(a.cos() * r, 0.0, a.sin() * r);
            let d = (p - c).length();
            assert!((1.0 - k) * d >= water_pull_m(d, 1.0) - 1e-4, "{at} {p}");
        }
    }
    assert_eq!(wake_placement(c, c, 1.0), (c, 1.0));

    // A gondola's low floor hides the water behind it from near and far (the renders of 2026-12-28
    // showed the canal in the boats).
    let c = Vec3::new(0.0, 4.0, 0.0);
    for away in [12.0, 30.0, 80.0, 300.0] {
        let (at, reach_m) = (Vec3::new(away, 0.0, 0.0), 5.4);
        let (placed, k) = over_water(at, c, reach_m);
        for along in [-2.6, 0.0, 2.2] {
            let floor = Vec3::new(along, craft::FLOOR_M, 0.0);
            let drawn = (placed + floor * k - c).length();
            let sees = at + floor - c;
            let water = sees.length() * c.y / -sees.y;
            assert!(drawn < water - water_pull_m(water, 1.0), "{away} {along}");
        }
    }

    // In the app: a camera 3 km off the route drops every boat by its own distance.
    let grid = river_grid(bce_age(2260.0));
    let mut app = app_with(&grid);
    let camera = Vec3::new(0.0, 200.0, 3_000.0);
    app.world_mut().spawn((
        RegionCamera,
        GlobalTransform::from(Transform::from_translation(camera)),
    ));
    app.update();
    let world = app.world_mut();
    let posed: Vec<(Transform, Entity)> = world
        .query::<(&Ship, &Transform)>()
        .iter(world)
        .map(|(s, t)| (*t, s.wake))
        .collect();
    assert!(!posed.is_empty());
    // The river's boats (those past its mouth float at the sea's level).
    for (boat, wake) in posed
        .into_iter()
        .filter(|(b, _)| b.translation.x < 100_000.0)
    {
        let d = boat.translation.xz().distance(camera.xz());
        let drop = curvature_drop_m(f64::from(d)) as f32;
        assert!(drop > 0.7, "{d}");
        // Level 10 m, give or take the heave.
        assert!((boat.translation.y - (10.0 - drop)).abs() < 0.1, "{boat:?}");
        let wake = *world.get::<Transform>(wake).unwrap();
        assert!(wake.scale.x < 1.0 && wake.scale.x > 0.99, "{wake:?}");
        // Undoing the pull finds the stern's point: on the water, dropped by its own distance.
        let stern = camera + (wake.translation - camera) / wake.scale.x;
        let stern_drop = curvature_drop_m(f64::from(stern.xz().distance(camera.xz()))) as f32;
        assert!(
            (stern.y - (10.0 + WAKE_LIFT_M - stern_drop)).abs() < 0.02,
            "{stern:?}"
        );
        assert!(
            stern.xz().distance(boat.translation.xz()) < 7.0,
            "{stern:?}"
        );
    }
}

/// A comb-like mark hung over the sea bed of Monterey: a ship 7.9 km off, half faded out (nymph
/// pictures of 2026-12-23).
#[test]
fn under_the_water_far_boats_are_lost_in_the_murk() {
    let grid = river_grid(bce_age(2260.0));
    let mut app = app_with(&grid);
    app.update();
    let world = app.world_mut();
    let near = world.query::<(&Ship, &Transform)>().iter(world).next();
    let near = near.expect("a boat").1.translation + Vec3::Y * -3.0;
    world.spawn((RegionCamera, GlobalTransform::from_translation(near)));
    // The farthest boat and wake drawn (m).
    let farthest = |app: &mut App| {
        app.update();
        let world = app.world_mut();
        let ships: Vec<(Entity, Entity)> = world
            .query::<(Entity, &Ship)>()
            .iter(world)
            .map(|(boat, s)| (boat, s.wake))
            .collect();
        ships
            .into_iter()
            .flat_map(|(boat, wake)| [boat, wake])
            .filter(|e| world.get::<Visibility>(*e) != Some(&Visibility::Hidden))
            .map(|e| world.get::<Transform>(e).unwrap().translation)
            .map(|at| at.distance(near))
            .fold(0.0, f32::max)
    };
    assert!(farthest(&mut app) > 2.0 * UNDER_RANGE_M, "from the air");
    app.insert_resource(DiveState {
        dive: timefly_core::flight::dive::Dive::Under { held_s: 0.0 },
        ..default()
    });
    let under = farthest(&mut app);
    assert!(under > 0.0 && under <= UNDER_RANGE_M, "{under}");
    app.insert_resource(DiveState::default());
    assert!(farthest(&mut app) > 2.0 * UNDER_RANGE_M, "back in the air");
}

/// Every type has a kit, so every vessel sails in its era, on any water.
#[test]
fn vessels_sail_in_their_eras() {
    let age = bce_age(2260.0);
    let by_id = |id: &str| shipped_vessels().iter().find(|v| v.id == id).unwrap();
    for id in [
        "harappan-river-boat",
        "nile-reed-skiff",
        "euphrates-reed-boat",
    ] {
        assert!(sails(by_id(id), age), "{id}");
    }
    for id in ["solent-dinghy", "solent-yacht"] {
        let v = by_id(id);
        assert!(sails(v, YearsBp(0.0)));
        assert!(!sails(v, YearsBp(100.0)));
        let kit = kits::kit(&v.type_id).unwrap();
        assert!(matches!(kit.masts[0].rig, kits::Rig::Sloop { .. }));
        assert_eq!(meshes::kit_geometry(&kit, &v.hull).sails.len(), 1);
    }
    // Before glass fibre, the same waters carry wooden gaff yachts and dinghies.
    for (id, modern) in [
        ("solent-wooden-dinghy", "solent-dinghy"),
        ("solent-gaff-yacht", "solent-yacht"),
    ] {
        let (old, new) = (by_id(id), by_id(modern));
        assert!(
            sails(old, YearsBp(97.0)) && !sails(new, YearsBp(97.0)),
            "{id}"
        );
        assert!(
            !sails(old, YearsBp(35.0)) && sails(new, YearsBp(35.0)),
            "{id}"
        );
        let kit = kits::kit(&old.type_id).unwrap();
        assert!(matches!(kit.masts[0].rig, kits::Rig::Gaff { .. }), "{id}");
        assert_eq!(meshes::kit_geometry(&kit, &old.hull).sails.len(), 1);
    }
    assert!(sails(by_id("solent-gaff-yacht"), YearsBp(169.0)));
    assert!(!sails(by_id("solent-wooden-dinghy"), YearsBp(169.0)));
    // The Mediterranean's sailing ships, from 1526 to the end of sail (none at 1929).
    let cadiz = by_id("med-west-ship");
    assert!(sails(cadiz, YearsBp(500.)) && sails(cadiz, YearsBp(250.)));
    assert!(!sails(cadiz, YearsBp(97.)));
    // A sea lane's.
    assert!(sails(by_id("aegean-galley"), bce_age(1340.0)));
    assert!(!sails(by_id("aegean-galley"), bce_age(2975.0)));
    assert!(!sails(by_id("harappan-river-boat"), bce_age(1340.0)));
}

#[test]
fn distant_route_points_are_dropped_without_joining_separate_visits() {
    let grid = river_grid(bce_age(2260.0));
    let basis = grid.spec.frame().basis();
    let points = (0..=300)
        .chain((0..300).rev())
        .map(|k| basis.local_to_dir(f64::from(k) * 10_000.0, 0.0).0)
        .collect();
    let runs = route_in_region(&grid, &Route::new(points, false));
    assert_eq!(runs.len(), 2);
    assert_eq!(runs[0].len(), 18);
    assert!(runs[0].iter().eq(runs[1].iter().rev()));
}

#[test]
fn passenger_generations_have_distinct_profiles_and_working_funnels() {
    let archive = archived_liners();
    // Each stack is its casing and its mouth, but for a cruise ship's, in its big top.
    for (id, age, funnels, working) in [
        ("ocean-mail", 136., 4, 2),
        ("ocean-express", 97., 8, 3),
        ("ocean-normandie", 91., 6, 2),
        ("ocean-cunard", 0., 2, 0),
        ("ocean-alaska", 0., 1, 0),
    ] {
        let v = shipped_vessels()
            .iter()
            .chain(&archive.vessels)
            .find(|v| v.id == id)
            .unwrap();
        assert!(sails(v, YearsBp(age)));
        assert_eq!(sails(v, YearsBp(0.)), age == 0.);
        let kit = kits::kit(&v.type_id).unwrap();
        assert_eq!(kit.funnels.len(), funnels);
        let mouths = exhausts(&kit, v.hull.length_m as f32);
        assert_eq!(mouths.len(), working);
        assert!(mouths.iter().all(|p| p.y > kit.form.deck_m + 15.));
        assert!(kit.colours.iter().any(|p| p.luminous));
    }
}

#[test]
fn deep_sea_traffic_passes_to_starboard() {
    let v = shipped_vessels()
        .iter()
        .find(|v| v.id == "ocean-cunard")
        .unwrap();
    let mut spec = RegionSpec::new(geo_to_render(latlon_to_geo(43., -45.)), YearsBp(0.), 7);
    spec.inner_res = 65;
    spec.apron_res = 65;
    let field = |size| {
        let mut f = Field::dry(65, size, vec![-100.; 65 * 65], vec![[0; 4]; 65 * 65]);
        f.water_level_m_mut().fill(0.);
        f
    };
    let grid = RegionGrid {
        spec,
        inner: field(REGION_SIZE_M),
        apron: field(APRON_SIZE_M),
        boulders: vec![],
    };
    let path = DrawnPath::new(vec![-DVec2::X * 5000., DVec2::X * 5000.], vec![1000.; 2]);
    let at = |phase_m| {
        boat_pose(
            &grid,
            &path,
            v,
            &Ship {
                route: 0,
                slot: 0,
                seed: 1,
                phase_m,
                wake: Entity::PLACEHOLDER,
            },
            0.,
        )
    };
    let (a, b) = (at(5000.), at(15000.));
    assert_eq!(a.heading, -b.heading);
    assert!(a.at_m.z > 0. && b.at_m.z < 0.);
    assert!(a.at_m.z - b.at_m.z > v.hull.beam_m);
}

#[test]
fn polar_ice_detour_rejoins_lane_and_dense_pack_closes_it() {
    let (k, v) = shipped_vessels()
        .iter()
        .enumerate()
        .find(|(_, v)| matches!(v.water, Water::SeaLane { .. }) && v.in_era(YearsBp(0.)))
        .unwrap();
    let mut spec = RegionSpec::new(geo_to_render(latlon_to_geo(69., -45.)), YearsBp(0.), 7);
    spec.inner_res = 65;
    spec.apron_res = 65;
    let field = |size| {
        let mut f = Field::dry(65, size, vec![-500.; 65 * 65], vec![[0; 4]; 65 * 65]);
        f.water_level_m_mut().fill(0.);
        f
    };
    let mut grid = RegionGrid {
        spec,
        inner: field(REGION_SIZE_M),
        apron: field(APRON_SIZE_M),
        boulders: vec![],
    };
    let rendered = crate::boulders::ice::field(&grid, IVec2::ZERO, 0.);
    let berg = rendered
        .iter()
        .filter(|i| i.shape(8) >= 4)
        .min_by_key(|i| i.translation.length() as i32)
        .unwrap();
    let p = berg.translation.xz().as_dvec2();
    let chart = ice::Chart::new(&grid);
    assert!(!chart.clear(p, v.hull, 0.), "no berth inside the iceberg");
    let run = |g: &RegionGrid| {
        let basis = g.spec.frame().basis();
        let points = [-4000., 0., 4000.].map(|x| basis.local_to_dir(p.x + x, p.y).0);
        trace_routes(
            g,
            &VesselRoutes {
                age: Some(g.spec.snapshot),
                routes: vec![(k, Ok(Route::new(points.to_vec(), true)))],
            },
        )
    };
    let shown = run(&grid);
    assert_eq!(shown.len(), 1);
    let path = &shown[0].path;
    assert!(path.length_m() > 7800.);
    assert!(
        path.points()
            .iter()
            .any(|q| q.x > p.x + 1000. && (q.y - p.y).abs() < 1.)
    );
    for phase in 0..=(2. * path.length_m() / 10.) as usize {
        let pose = boat_pose(
            &grid,
            path,
            v,
            &Ship {
                route: 0,
                slot: 0,
                seed: 1,
                phase_m: phase as f64 * 10.,
                wake: Entity::PLACEHOLDER,
            },
            0.,
        );
        let at = pose.at_m.xz();
        assert!(chart.clear(at, v.hull, 0.));
        for i in rendered.iter().filter(|i| i.shape(8) >= 4) {
            assert!(
                at.distance(i.translation.xz().as_dvec2())
                    > f64::from(i.scale) + 0.5 * v.hull.length_m.hypot(v.hull.beam_m)
            );
        }
    }
    grid.spec.center = geo_to_render(latlon_to_geo(81., -45.));
    assert!(run(&grid).is_empty());
}

#[test]
fn a_dated_obstruction_breaks_the_route_between_samples() {
    let pts: Vec<_> = (0..6).map(|i| DVec2::new(f64::from(i) * 20., 0.)).collect();
    let path = DrawnPath::new(pts.clone(), vec![8.; 6]);
    let after = navigable_stretches(path.clone(), |_, _| false);
    assert_eq!(after, vec![path.clone()]);
    let before = navigable_stretches(path, |a, b| a.x < 50. && b.x > 50.);
    assert_eq!(before.len(), 2);
    assert_eq!(before[0].points(), &pts[..3]);
    assert_eq!(before[1].points(), &pts[3..]);
}

#[test]
fn steamers_sound_engines_rowed_boats_oars_and_sailing_ships_creak() {
    use crate::audio::Cue;
    let mut cues = std::collections::BTreeSet::new();
    for v in shipped_vessels() {
        let Some(kit) = kits::kit(&v.type_id) else {
            continue;
        };
        let voice = boat_voice(&kit, v.hull.length_m);
        if !kit.funnels.is_empty() {
            let cue = voice.unwrap().cue;
            assert!(matches!(cue, Cue::ShipEngine | Cue::BoatMotor), "{}", v.id);
        } else if kit.oars.is_some() {
            assert_eq!(voice.unwrap().cue, Cue::Oars, "{}", v.id);
        }
        if let Some(voice) = voice {
            assert!(voice.rate.is_finite() && voice.rate > 0., "{}", v.id);
            cues.insert(voice.cue);
        }
    }
    assert!(
        cues.contains(&Cue::SailCreak) && cues.contains(&Cue::ShipEngine),
        "{cues:?}"
    );
}

/// Every kitted boat has its body, its rig, what turns or rows it and what lies under the water;
/// furled at a mooring its sails and its smoke are gone.
#[test]
fn a_boat_is_spawned_with_all_its_kit() {
    use bevy::ecs::system::RunSystemOnce;
    let mut app = app();
    app.update();
    let world = app.world_mut();
    let kits = world.resource::<ShipAssets>().kits.clone();
    let (mut smoking, mut rowed, mut driven) = (0, 0, 0);
    for (index, kit) in kits.iter().enumerate() {
        let Some(kit) = kit else { continue };
        for furled in [false, true] {
            let root = world
                .run_system_once(move |mut commands: Commands, assets: Res<ShipAssets>| {
                    let rig = if furled { Rig::Furled } else { Rig::Set(5) };
                    spawn_hull(&mut commands, &assets, index, rig)
                })
                .unwrap();
            assert_eq!(world.get::<Visibility>(root), Some(&Visibility::Hidden));
            let parts: Vec<Entity> = world.get::<Children>(root).unwrap().to_vec();
            let smoke = parts.iter().filter(|e| world.get::<Smoke>(**e).is_some());
            let smoke = smoke.count();
            assert_eq!(smoke, if furled { 0 } else { 5 * kit.exhaust.len() });
            let under = parts
                .iter()
                .filter(|e| world.get::<UnderwaterOnly>(**e).is_some());
            let below = kit.below.as_ref();
            let screws = below
                .and_then(|b| b.screw.as_ref())
                .map_or(0, |s| s.1.len());
            assert_eq!(under.count(), below.map_or(0, |_| 1 + screws));
            let oars = kit.oars.as_ref().map_or(0, |(.., pins)| pins.len());
            let strokes = parts
                .iter()
                .filter(|e| world.get::<ShipStroke>(**e).is_some());
            let wheels = kit.wheels.as_ref().map_or(0, |(.., axles)| axles.len());
            let scopes = usize::from(kit.scope.is_some());
            let limbs = kit.crew.iter().map(|limb| limb.motions.len());
            let crew = if furled { 0 } else { limbs.sum() };
            assert_eq!(strokes.count(), oars + wheels + screws + scopes + crew);
            let sails: Vec<Visibility> = parts
                .iter()
                .filter(|e| world.get::<ShipSail>(**e).is_some())
                .map(|e| *world.get::<Visibility>(*e).unwrap())
                .collect();
            let look = if furled {
                Visibility::Hidden
            } else {
                Visibility::Inherited
            };
            assert_eq!(sails, vec![look; kit.sails.len()]);
            let aboard = parts.iter().filter(|e| world.get::<Taken>(**e).is_some());
            let aboard = aboard.count();
            assert!(!furled || aboard == 0);
            let whole = kit.body.len() + sails.len() + smoke + oars + wheels + scopes + crew;
            let whole = whole + aboard;
            assert_eq!(parts.len(), whole + below.map_or(0, |_| 1 + screws));
            smoking += usize::from(smoke > 0);
            rowed += usize::from(oars > 0);
            driven += wheels + screws;
            world.despawn(root);
        }
    }
    assert!(smoking > 0 && rowed > 0 && driven > 0);
}

/// A submarine shows its periscope and the surface over it from the air, its hull only from under
/// the water; it hardly rocks, and no harbour moors it.
#[test]
fn a_submarine_shows_its_periscope_above_and_its_hull_below() {
    let mut app = app();
    app.update();
    let world = app.world_mut();
    let vessels = shipped_vessels();
    let assets = world.resource::<ShipAssets>().clone();
    let mut seen = 0;
    for (v, kit) in vessels.iter().zip(&assets.kits) {
        if !submarine::is_submarine(&v.type_id) {
            continue;
        }
        seen += 1;
        let kit = kit.as_ref().unwrap();
        assert!(kit.below.is_some() && kit.surface.is_some(), "{}", v.id);
        assert!(kit.sails.is_empty() && kit.exhaust.is_empty(), "{}", v.id);
        assert!(v.era.0.0 >= 0.0 && sails(v, v.era.0), "{}", v.id);
        // Its keel is as deep as its periscope needs, so its water is too.
        let size = wake_fit(v);
        assert_eq!((size.size, size.astern_m), (1.0, 0.0), "{}", v.id);
        assert!(f64::from(size.reach * WAKE_REACH_M) >= v.hull.length_m / 2.0);
    }
    assert!(seen > 50, "{seen}");
    // Turning about its foot, a periscope stays upright.
    let foot = Vec3::new(3.0, -2.0, 0.0);
    let turned = ShipStroke::Scope { foot }.pose(2.0);
    assert_eq!(turned.translation, foot);
    assert!((turned.rotation * Vec3::Y - Vec3::Y).length() < 1e-6);
    assert!((turned.rotation * Vec3::X - Vec3::X).length() > 0.1);
    // Of three routes by a quay, only the cargo ship's moors a vessel there: a cruise
    // ship lies at its own pier.
    let index = |id: &str| vessels.iter().position(|v| v.id == id).unwrap();
    let route = |id: &str| ShownRoute {
        vessel: index(id),
        path: Arc::new(DrawnPath::new(
            vec![DVec2::X * -5_000.0, DVec2::X * 5_000.0],
            vec![1_000.0; 2],
        )),
    };
    let shown = [
        route("sub-kilo-hormuz"),
        route("cruise-med-west"),
        route("med-west-cargo"),
    ];
    assert_eq!(
        harbour::harbour_vessels(&shown, DVec2::Y * 100.0, true),
        vec![index("med-west-cargo")]
    );
}

/// The Turtle rides the swell the sea is drawn with from the air, and floats at the level surface
/// a nymph looks up at (she hung half out of it: picture of 2026-12-24).
#[test]
fn an_awash_boat_floats_at_the_surface_drawn_above_and_below() {
    let grid = river_grid(YearsBp(250.0));
    let basis = grid.spec.frame().basis();
    let points = (0..=8)
        .map(|k| {
            basis
                .local_to_dir(104_000.0 + 1_000.0 * f64::from(k), 0.0)
                .0
        })
        .collect();
    let mut app = app();
    app.insert_resource(PlantView {
        grid: grid.clone(),
        settings: LodSettings::region(),
        camera_local_m: DVec3::new(108_000.0, 5.0, 0.0),
        heading: DVec2::X,
    });
    let turtle = shipped_vessels()
        .iter()
        .position(|v| v.id == "sub-turtle")
        .unwrap();
    app.insert_resource(VesselRoutes {
        age: Some(grid.spec.snapshot),
        routes: vec![(turtle, Ok(Route::new(points, true)))],
    });
    finish_tracing(&mut app);
    // How far she stands off the sea's level (m).
    let off_level = |app: &mut App| {
        app.update();
        let world = app.world_mut();
        let at = world.query::<(&Ship, &Transform)>().iter(world).next();
        at.expect("the Turtle").1.translation.y.abs()
    };
    let above = off_level(&mut app);
    assert!(above > 0.1, "{above}");
    app.insert_resource(DiveState {
        dive: timefly_core::flight::dive::Dive::Under { held_s: 0.0 },
        ..default()
    });
    let under = off_level(&mut app);
    assert!(under < 0.06, "{under}");
}
