use std::sync::Arc;
use std::time::Duration;

use bevy::time::TimeUpdateStrategy;
use timefly_core::deep_time::PRESENT_YEAR_CE;
use timefly_core::transport::scooters::{clear_half_sep_m, clear_mid_m};
use timefly_settlement::paving::CONCRETE;
use timefly_settlement::ranking::Ranking;
use timefly_settlement::street_detail::Piece;
use timefly_settlement::survey::CHUNK_M;
use timefly_settlement::survey_types::Strip;

use super::*;
use crate::application::flight::FlyState;
use crate::settlement::scene_tests;
use crate::settlement::tiles::{SettlementTileKey, ShownTile, TileLayout};

const GROUND_M: f32 = 3.0;
const SLAB_TOP_M: f32 = 3.38;
const ROAD_TOP_M: f32 = 3.23;
const BLOCK_HALF: f64 = 24.0;
const WALK_M: f64 = 3.0;
const STREET_GAP: f64 = 12.0;

fn add_block(layouts: &mut HashMap<SettlementTileKey, TileLayout>, x0: f64, over: WalkOver) {
    let corners = [
        DVec2::new(x0, BLOCK_HALF),
        DVec2::new(x0 + 2.0 * BLOCK_HALF, BLOCK_HALF),
        DVec2::new(x0 + 2.0 * BLOCK_HALF, -BLOCK_HALF),
        DVec2::new(x0, -BLOCK_HALF),
    ];
    let centre = DVec2::new(x0 + BLOCK_HALF, 0.0);
    let mid = clear_mid_m(WALK_M);
    let half_sep = clear_half_sep_m(WALK_M) as f32;
    for k in 0..4 {
        let (a, b) = (corners[k], corners[(k + 1) % 4]);
        let axis = (b - a).normalize();
        let mut out = axis.perp();
        if out.dot((a + b) * 0.5 - centre) < 0.0 {
            out = -out;
        }
        let a_ext = a - axis * WALK_M;
        let b_ext = b + axis * WALK_M;
        let walk_line = out * (WALK_M - mid);
        let middle = (a + b) * 0.5 + walk_line;
        let key = SettlementTileKey::containing(middle);
        let survey = &mut layouts.entry(key).or_default().survey;
        Arc::make_mut(&mut survey.sidewalks).push(Walk {
            ends: [a_ext + walk_line, b_ext + walk_line],
            out: -out,
            half_sep,
            over,
            left_hand: false,
        });
        let steps = 4;
        for i in 0..steps {
            let p0 = a_ext.lerp(b_ext, f64::from(i) / f64::from(steps));
            let p1 = a_ext.lerp(b_ext, f64::from(i + 1) / f64::from(steps));
            let k0 = p0 + out * WALK_M;
            let k1 = p1 + out * WALK_M;
            let slab_mid = (p0 + p1) * 0.5 + out * (WALK_M * 0.5);
            let slab_key = SettlementTileKey::containing(slab_mid);
            let slab_survey = &mut layouts.entry(slab_key).or_default().survey;
            let cell = (slab_mid / CHUNK_M).floor().as_ivec2();
            Arc::make_mut(&mut slab_survey.chunks)
                .entry((cell.x, cell.y))
                .or_default()
                .street
                .push(Piece::Slab {
                    edge: [
                        Vec3::new(k0.x as f32, SLAB_TOP_M - 0.15, k0.y as f32),
                        Vec3::new(k1.x as f32, SLAB_TOP_M - 0.15, k1.y as f32),
                    ],
                    rise: 0.15,
                    outer: [
                        Vec3::new(p0.x as f32, SLAB_TOP_M, p0.y as f32),
                        Vec3::new(p1.x as f32, SLAB_TOP_M, p1.y as f32),
                    ],
                    back: 0.15,
                    quay: false,
                    colour: CONCRETE,
                });
        }
    }
}

/// Builds two adjacent blocks separated by a north-south street along `x in [-6, 6]`.
fn app(year: i32) -> App {
    let grid = scene_tests::region(40.75, -74.01, year, |_, _| GROUND_M);
    let mut app = scene_tests::scene_app(&grid);
    let fly = FlyState {
        pos_m: DVec3::new(0.0, 12.0, 0.0),
        ..default()
    };
    app.init_resource::<SettlementTiles>()
        .init_resource::<Skateboards>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            20,
        )))
        .insert_resource(fly)
        .add_systems(Update, ride);

    let mut layouts: HashMap<SettlementTileKey, TileLayout> = HashMap::new();
    let over = WalkOver::Slab {
        fallback_rise: SLAB_TOP_M - GROUND_M,
        paved: true,
    };
    let west_x = -STREET_GAP * 0.5 - 2.0 * BLOCK_HALF;
    let east_x = STREET_GAP * 0.5;
    add_block(&mut layouts, west_x, over);
    add_block(&mut layouts, east_x, over);

    // North-south carriageway strip running between the two blocks so mapped crossing checks pass.
    for iz in -3..=3 {
        let z0 = iz as f32 * 12.0;
        let z1 = z0 + 12.0;
        let mid = DVec2::new(0.0, f64::from((z0 + z1) * 0.5));
        let key = SettlementTileKey::containing(mid);
        let cell = (mid / CHUNK_M).floor().as_ivec2();
        let survey = &mut layouts.entry(key).or_default().survey;
        Arc::make_mut(&mut survey.chunks)
            .entry((cell.x, cell.y))
            .or_default()
            .roads
            .push(Strip {
                corners: [
                    Vec3::new(-STREET_GAP as f32 * 0.5, ROAD_TOP_M, z0),
                    Vec3::new(-STREET_GAP as f32 * 0.5, ROAD_TOP_M, z1),
                    Vec3::new(STREET_GAP as f32 * 0.5, ROAD_TOP_M, z1),
                    Vec3::new(STREET_GAP as f32 * 0.5, ROAD_TOP_M, z0),
                ],
                colour: [60, 60, 64],
            });
    }

    for (key, layout) in layouts {
        let entity = app.world_mut().spawn(Transform::default()).id();
        let tile = ShownTile {
            key,
            max_height_m: 0.0,
            kite_roofs: default(),
            pens: default(),
            layout: Arc::new(layout),
            field: default(),
            ranking: Ranking::of(&[], DVec3::ZERO),
            obstacles: Arc::from([]),
            entity,
            full: Vec::new(),
            block: Vec::new(),
            block_hidden: Vec::new(),
            occupied_slots: 0,
        };
        let mut tiles = app.world_mut().resource_mut::<SettlementTiles>();
        tiles.shown.insert(key, tile);
    }
    app
}

fn run(app: &mut App, frames: usize) {
    for _ in 0..frames {
        app.update();
    }
}

fn drawn(app: &mut App) -> usize {
    let mut all = app.world_mut().query::<&ScatterAnchor>();
    all.iter(app.world()).count()
}

#[test]
fn adults_skate_across_clear_intersection_and_stop_for_crossing_motor_vehicle() {
    let mut app = app(PRESENT_YEAR_CE);
    run(&mut app, 120);
    let count = drawn(&mut app);
    assert!((2..=MOST).contains(&count), "{count}");

    // Verify animations run on active skaters.
    let (body, parts) = {
        let riding = app
            .world()
            .resource::<Skateboards>()
            .local
            .as_ref()
            .unwrap();
        let id = riding.riders.riders[0].id;
        (riding.drawn[&id].body, riding.drawn[&id].parts.clone())
    };
    let at = |app: &App, e: Entity| *app.world().get::<Transform>(e).unwrap();
    let before = at(&app, body);
    let still: Vec<Transform> = parts.iter().map(|p| at(&app, p.0)).collect();
    let mut wheel_turned = false;
    let mut leg_moved = false;
    for _ in 0..50 {
        app.update();
        for ((ent, kind), was) in parts.iter().zip(&still) {
            let now = at(&app, *ent);
            match kind {
                Part::Wheel(_) if now.rotation.angle_between(was.rotation) > 0.2 => {
                    wheel_turned = true;
                }
                Part::Leg(_) | Part::Shoe if now.translation.distance(was.translation) > 0.04 => {
                    leg_moved = true;
                }
                _ => {}
            }
        }
    }
    assert!(at(&app, body).translation.distance(before.translation) > 0.5);
    assert!(wheel_turned, "skateboard wheels did not spin");
    assert!(leg_moved, "pushing leg did not animate");

    // Verify crossing behavior on a deterministic collinear two-sidewalk corridor separated by
    // the 12 m road strip (no corner turn branch to divert the skater):
    // - with an approaching motor vehicle -> stops on the sidewalk and crossing_vehicles() is empty;
    // - with a clear road -> rolls straight across (height drops toward ROAD_TOP_M) and is exposed.
    let mut waiting_case = app_with_crossing_skater(true);
    let mut saw_waiting = false;
    for _ in 0..260 {
        waiting_case.update();
        let skateboards = waiting_case.world().resource::<Skateboards>();
        assert_eq!(
            skateboards.crossing_vehicles().count(),
            0,
            "waiting skater should not be emitted to street vehicles"
        );
        let r = &skateboards.local.as_ref().unwrap().riders.riders[0];
        assert!(!r.crossing, "skater entered crossing against motor vehicle");
        if r.waiting {
            saw_waiting = true;
        }
    }
    assert!(saw_waiting, "skater should stop and wait at kerb");

    let mut clear_case = app_with_crossing_skater(false);
    let mut saw_crossing = false;
    let mut saw_road_height = false;
    let mut exposed_while_crossing = false;
    for _ in 0..260 {
        clear_case.update();
        let skateboards = clear_case.world().resource::<Skateboards>();
        let r = &skateboards.local.as_ref().unwrap().riders.riders[0];
        if r.crossing {
            saw_crossing = true;
            if skateboards.crossing_vehicles().count() > 0 {
                exposed_while_crossing = true;
            }
            if r.at.y < f64::from(SLAB_TOP_M) - 0.04 {
                saw_road_height = true;
            }
        }
    }
    assert!(saw_crossing, "skater should cross clear intersection");
    assert!(
        exposed_while_crossing,
        "mid-crossing skater should be exposed to street vehicles"
    );
    assert!(
        saw_road_height,
        "skater height should drop toward carriageway while crossing"
    );
}

fn add_strip_walk(
    layouts: &mut HashMap<SettlementTileKey, TileLayout>,
    x0: f64,
    x1: f64,
    over: WalkOver,
) {
    let mid = clear_mid_m(WALK_M);
    let half_sep = clear_half_sep_m(WALK_M) as f32;
    let y = -BLOCK_HALF - (WALK_M - mid);
    let key = SettlementTileKey::containing(DVec2::new((x0 + x1) * 0.5, y));
    let survey = &mut layouts.entry(key).or_default().survey;
    Arc::make_mut(&mut survey.sidewalks).push(Walk {
        ends: [DVec2::new(x0, y), DVec2::new(x1, y)],
        out: DVec2::Y,
        half_sep,
        over,
        left_hand: false,
    });
    let steps = 4;
    for i in 0..steps {
        let px0 = x0 + (x1 - x0) * f64::from(i) / f64::from(steps);
        let px1 = x0 + (x1 - x0) * f64::from(i + 1) / f64::from(steps);
        let slab_mid = DVec2::new((px0 + px1) * 0.5, y - WALK_M * 0.5);
        let slab_key = SettlementTileKey::containing(slab_mid);
        let slab_survey = &mut layouts.entry(slab_key).or_default().survey;
        let cell = (slab_mid / CHUNK_M).floor().as_ivec2();
        Arc::make_mut(&mut slab_survey.chunks)
            .entry((cell.x, cell.y))
            .or_default()
            .street
            .push(Piece::Slab {
                edge: [
                    Vec3::new(px0 as f32, SLAB_TOP_M - 0.15, (y - mid) as f32),
                    Vec3::new(px1 as f32, SLAB_TOP_M - 0.15, (y - mid) as f32),
                ],
                rise: 0.15,
                outer: [
                    Vec3::new(px0 as f32, SLAB_TOP_M, (y + (WALK_M - mid)) as f32),
                    Vec3::new(px1 as f32, SLAB_TOP_M, (y + (WALK_M - mid)) as f32),
                ],
                back: 0.15,
                quay: false,
                colour: CONCRETE,
            });
    }
}

fn crossing_car() -> Vehicle {
    Vehicle {
        at: DVec2::new(0.0, -BLOCK_HALF - 18.0),
        ahead: DVec2::Y,
        half: DVec2::new(2.3, 0.95),
        speed: 8.0,
    }
}

fn app_with_crossing_skater(with_car: bool) -> App {
    let grid = scene_tests::region(40.75, -74.01, PRESENT_YEAR_CE, |_, _| GROUND_M);
    let mut app = scene_tests::scene_app(&grid);
    let fly = FlyState {
        pos_m: DVec3::new(0.0, 12.0, -BLOCK_HALF),
        ..default()
    };
    app.init_resource::<SettlementTiles>()
        .init_resource::<Skateboards>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            20,
        )))
        .insert_resource(fly)
        .add_systems(Update, ride);

    let mut layouts: HashMap<SettlementTileKey, TileLayout> = HashMap::new();
    let over = WalkOver::Slab {
        fallback_rise: SLAB_TOP_M - GROUND_M,
        paved: true,
    };
    add_strip_walk(&mut layouts, -54.0, -6.0, over);
    add_strip_walk(&mut layouts, 6.0, 54.0, over);
    for iz in -3..=3 {
        let z0 = iz as f32 * 12.0;
        let z1 = z0 + 12.0;
        let mid = DVec2::new(0.0, f64::from((z0 + z1) * 0.5));
        let key = SettlementTileKey::containing(mid);
        let cell = (mid / CHUNK_M).floor().as_ivec2();
        let survey = &mut layouts.entry(key).or_default().survey;
        Arc::make_mut(&mut survey.chunks)
            .entry((cell.x, cell.y))
            .or_default()
            .roads
            .push(Strip {
                corners: [
                    Vec3::new(-6.0, ROAD_TOP_M, z0),
                    Vec3::new(-6.0, ROAD_TOP_M, z1),
                    Vec3::new(6.0, ROAD_TOP_M, z1),
                    Vec3::new(6.0, ROAD_TOP_M, z0),
                ],
                colour: [60, 60, 64],
            });
    }
    for (key, layout) in layouts {
        let entity = app.world_mut().spawn(Transform::default()).id();
        let tile = ShownTile {
            key,
            max_height_m: 0.0,
            kite_roofs: default(),
            pens: default(),
            layout: Arc::new(layout),
            field: default(),
            ranking: Ranking::of(&[], DVec3::ZERO),
            obstacles: Arc::from([]),
            entity,
            full: Vec::new(),
            block: Vec::new(),
            block_hidden: Vec::new(),
            occupied_slots: 0,
        };
        app.world_mut()
            .resource_mut::<SettlementTiles>()
            .shown
            .insert(key, tile);
    }
    run(&mut app, 4);
    let mut skateboards = app.world_mut().resource_mut::<Skateboards>();
    skateboards.set_traffic(with_car.then(crossing_car).into_iter());
    let local = skateboards.local.as_mut().unwrap();
    let mut r = local.riders.riders.remove(0);
    local.riders.riders.clear();
    let cross_y = -BLOCK_HALF - (WALK_M - clear_mid_m(WALK_M)) - clear_half_sep_m(WALK_M);
    r.at = DVec3::new(-16.0, f64::from(SLAB_TOP_M), cross_y);
    r.ahead = DVec2::X;
    r.speed = 4.0;
    r.crossing = false;
    r.waiting = false;
    local.riders.riders.push(r);
    local.from = None;
    app
}

#[test]
fn nobody_skates_high_far_or_before_1960() {
    let mut today = app(PRESENT_YEAR_CE);
    run(&mut today, 80);
    assert!(drawn(&mut today) > 0);
    let base = DVec3::new(0.0, 12.0, 0.0);
    for away in [DVec3::Y * 220.0, DVec3::X * 900.0] {
        today.world_mut().resource_mut::<FlyState>().pos_m = base + away;
        run(&mut today, 2);
        assert_eq!(drawn(&mut today), 0, "{away}");
        today.world_mut().resource_mut::<FlyState>().pos_m = base;
        run(&mut today, 200);
        assert!(drawn(&mut today) > 0, "skaters return when fly comes back");
    }
    for year in [1950, 1955] {
        let mut old = app(year);
        run(&mut old, 80);
        assert_eq!(drawn(&mut old), 0, "{year}");
    }
    let mut early = app(1965);
    run(&mut early, 80);
    assert!(drawn(&mut early) > 0, "1965 should have cruiser skaters");
}
