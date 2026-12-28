use std::sync::Arc;
use std::time::Duration;

use bevy::time::TimeUpdateStrategy;
use timefly_core::terrain::LodSettings;
use timefly_settlement::ranking::Ranking;
use timefly_settlement::roads::freeway::Span;
use timefly_settlement::street_detail::Piece;
use timefly_settlement::survey::Chunk;

use super::*;
use crate::application::flight::FlyState;
use crate::settlement::scene_tests;
use crate::settlement::street_detail;
use crate::settlement::tiles::{ShownTile, TileLayout};

const ROAD_M: f32 = 3.0;
/// How far out the made-up town goes, in chunks.
const TOWN: i32 = 3;

/// The traffic lights along the streets about the region's centre.
fn lights(basis: &FrameBasis, lat: f64, lon: f64) -> Vec<DVec2> {
    let net = london();
    let mut out = Vec::new();
    for run in net.near(lat, lon, 900.0) {
        let path = net.path(run, basis).unwrap_or_default();
        for mut left in net.lights(run) {
            for ends in path.windows(2) {
                let length = ends[0].distance(ends[1]);
                if left <= length {
                    out.push(ends[0].lerp(ends[1], left / length.max(0.01)));
                    break;
                }
                left -= length;
            }
        }
    }
    out
}

/// Ground paved all over, with a signal at every light, as settlement tiles.
fn town(app: &mut App, basis: &FrameBasis, lat: f64, lon: f64) {
    let lights = lights(basis, lat, lon);
    assert!(lights.len() > 20);
    let mut layouts: HashMap<SettlementTileKey, TileLayout> = HashMap::new();
    for cx in -TOWN..TOWN {
        for cz in -TOWN..TOWN {
            let low = IVec2::new(cx, cz).as_dvec2() * CHUNK_M;
            let (a, side) = (low.as_vec2(), CHUNK_M as f32);
            let corner = |x: f32, z: f32| Vec3::new(a.x + x * side, ROAD_M, a.y + z * side);
            let paved = [(0., 0.), (1., 0.), (1., 1.), (0., 1.)].map(|(x, z)| corner(x, z));
            let here = |p: &&DVec2| p.cmpge(low).all() && p.cmplt(low + CHUNK_M).all();
            let street = lights.iter().filter(here).map(|p| Piece::Signal {
                at: Vec3::new(p.x as f32, ROAD_M, p.y as f32),
                arm: 0.0,
                reach: 0.0,
                faces: vec![0.0, 1.6],
                pedestrian: vec![],
                style: default(),
            });
            let chunk = Chunk {
                freeways: vec![Span::ordinary(paved, [50; 3], None)],
                street: street.collect(),
                ..default()
            };
            let layout = layouts
                .entry(SettlementTileKey::containing(low + CHUNK_M / 2.0))
                .or_default();
            Arc::make_mut(&mut layout.survey.chunks).insert((cx, cz), chunk);
        }
    }
    for (key, layout) in layouts {
        let entity = app
            .world_mut()
            .spawn((Transform::default(), Visibility::default()));
        let tile = ShownTile {
            key,
            max_height_m: 0.0,
            kite_roofs: default(),
            pens: default(),
            layout: Arc::new(layout),
            field: default(),
            ranking: Ranking::of(&[], DVec3::ZERO),
            obstacles: Arc::from([]),
            entity: entity.id(),
            full: Vec::new(),
            block: Vec::new(),
            block_hidden: Vec::new(),
            occupied_slots: 0,
        };
        let mut tiles = app.world_mut().resource_mut::<SettlementTiles>();
        tiles.shown.insert(key, tile);
    }
}

const OXFORD_CIRCUS: (f64, f64) = (51.5155, -0.1417);

/// A paved town about Oxford Circus in `year`, with the fly in its middle.
fn london_app(year: i32) -> App {
    let (lat, lon) = OXFORD_CIRCUS;
    let grid = scene_tests::region(lat, lon, year, |_, _| ROAD_M);
    let mut app = scene_tests::scene_app(&grid);
    app.init_resource::<SettlementTiles>()
        .init_resource::<Buses>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            50,
        )))
        .insert_resource(FlyState {
            pos_m: DVec3::Y * 30.0,
            ..default()
        })
        .add_systems(Update, drive)
        .add_systems(Update, street_detail::draw.after(drive));
    town(&mut app, &grid.spec.frame().basis(), lat, lon);
    app.world_mut().insert_resource(crate::scene::PlantView {
        grid,
        settings: LodSettings::region(),
        camera_local_m: DVec3::Y * 30.0,
        heading: DVec2::X,
    });
    app
}

fn count<C: Component>(app: &mut App) -> usize {
    let mut all = app.world_mut().query::<&C>();
    all.iter(app.world()).count()
}

fn fly_to(app: &mut App, pos_m: DVec3) {
    app.world_mut().resource_mut::<FlyState>().pos_m = pos_m;
}

fn present() -> i32 {
    timefly_core::deep_time::PRESENT_YEAR_CE
}

#[test]
fn buses_drive_the_drawn_roads_and_leave_when_the_fly_climbs_away() {
    let mut app = london_app(present());
    let mut far = 0.0_f32;
    let mut before = HashMap::new();
    for _ in 0..1_200 {
        app.update();
        let mut bodies = app
            .world_mut()
            .query::<(Entity, &Transform, &TrackOrigin, &Body)>();
        for (e, at, origin, body) in bodies.iter(app.world()) {
            assert!(at.translation.y.abs() < 0.01, "{at:?}");
            assert!((at.right().y).abs() < 0.01, "{at:?}");
            assert!(origin.0.length() < 1_000.0);
            assert_eq!(body.parts.len(), 1);
            let start = *before.entry(e).or_insert(at.translation);
            far = far.max(at.translation.distance(start));
        }
    }
    let on = count::<Body>(&mut app);
    assert!(on > 8, "{on}");
    assert_eq!(count::<ScatterAnchor>(&mut app), on);
    assert_eq!(count::<SoundLoop>(&mut app), HEARD);
    assert!(far > 100.0, "{far}");

    fly_to(&mut app, DVec3::Y * (CEILING_M + 1.0));
    app.update();
    assert_eq!(count::<Body>(&mut app), 0);
    assert_eq!(count::<ScatterAnchor>(&mut app), 0);
    // And they come back.
    fly_to(&mut app, DVec3::Y * 30.0);
    for _ in 0..100 {
        app.update();
    }
    assert!(count::<Body>(&mut app) > 5);
}

#[test]
fn no_bus_drives_in_another_year_or_off_the_roads() {
    let mut app = london_app(1991);
    for _ in 0..40 {
        app.update();
    }
    assert_eq!(count::<Body>(&mut app), 0);

    let mut app = london_app(present());
    app.world_mut()
        .resource_mut::<SettlementTiles>()
        .shown
        .clear();
    for _ in 0..40 {
        app.update();
    }
    assert_eq!(count::<Body>(&mut app), 0);
}

#[test]
fn the_lamps_change_as_the_buses_come_to_them() {
    let mut app = london_app(present());
    // The meshes of the lit lamps, which are made anew only where a light changes.
    let lamps = |app: &mut App| {
        let mut all = app
            .world_mut()
            .query_filtered::<(&Mesh3d, &MeshMaterial3d<StandardMaterial>), Without<Body>>();
        let materials = app.world().resource::<Assets<StandardMaterial>>();
        let green = |m: &StandardMaterial| {
            let c = m.base_color.to_srgba();
            c.green > 0.7 && c.red < 0.3
        };
        let mut found: Vec<_> = all
            .iter(app.world())
            .filter(|(_, m)| materials.get(&m.0).is_some_and(green))
            .map(|(mesh, _)| mesh.0.id())
            .collect();
        found.sort();
        found
    };
    let changes = |app: &App| {
        let buses = app.world().resource::<Buses>();
        buses.lights().map_or(0, |l| l.changes)
    };
    for _ in 0..200 {
        app.update();
    }
    let (mut redrawn, mut quiet) = (0, 0);
    let mut before = (changes(&app), lamps(&mut app));
    for _ in 0..1_200 {
        app.update();
        let now = (changes(&app), lamps(&mut app));
        if now.0 == before.0 {
            quiet += 1;
            assert_eq!(now.1, before.1, "drawn anew for nothing");
        } else {
            redrawn += usize::from(now.1 != before.1);
        }
        before = now;
    }
    assert!(redrawn > 5 && quiet > 500, "{redrawn} {quiet}");
}
