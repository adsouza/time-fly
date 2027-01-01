use std::sync::Arc;
use std::time::Duration;

use bevy::time::TimeUpdateStrategy;
use timefly_core::deep_time::PRESENT_YEAR_CE;
use timefly_core::transport::scooters::{clear_half_sep_m, clear_mid_m};
use timefly_settlement::paving::CONCRETE;
use timefly_settlement::ranking::Ranking;
use timefly_settlement::street_detail::Piece;
use timefly_settlement::survey::CHUNK_M;

use super::*;
use crate::application::flight::FlyState;
use crate::settlement::scene_tests;
use crate::settlement::tiles::{SettlementTileKey, ShownTile, TileLayout};

const GROUND_M: f32 = 3.0;
const SLAB_TOP_M: f32 = 3.38;
const BLOCK_HALF: f64 = 50.0;
const WALK_M: f64 = 3.0;

/// Builds a 100×100 m city block surrounded by 4 sidewalk slabs and 4 `Walk` entries.
fn app(year: i32) -> App {
    let grid = scene_tests::region(40.75, -74.01, year, |_, _| GROUND_M);
    let mut app = scene_tests::scene_app(&grid);
    let fly = FlyState {
        pos_m: DVec3::new(0.0, 12.0, 0.0),
        ..default()
    };
    app.init_resource::<SettlementTiles>()
        .init_resource::<Scooters>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            20,
        )))
        .insert_resource(fly)
        .add_systems(Update, ride);

    let mut layouts: HashMap<SettlementTileKey, TileLayout> = HashMap::new();
    let corners = [
        DVec2::new(-BLOCK_HALF, BLOCK_HALF),
        DVec2::new(BLOCK_HALF, BLOCK_HALF),
        DVec2::new(BLOCK_HALF, -BLOCK_HALF),
        DVec2::new(-BLOCK_HALF, -BLOCK_HALF),
    ];
    let mid = clear_mid_m(WALK_M);
    let half_sep = clear_half_sep_m(WALK_M) as f32;
    let over = Over::Slab {
        fallback_rise: SLAB_TOP_M - GROUND_M,
        paved: true,
    };
    for k in 0..4 {
        let (a, b) = (corners[k], corners[(k + 1) % 4]);
        let axis = (b - a).normalize();
        let mut out = axis.perp();
        if out.dot((a + b) * 0.5) < 0.0 {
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
        let steps = 5;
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
fn kids_scoot_around_block_in_both_directions_on_slabs() {
    let mut app = app(PRESENT_YEAR_CE);
    run(&mut app, 120);
    let count = drawn(&mut app);
    assert!((4..=MOST).contains(&count), "{count}");

    let (mut cw, mut ccw) = (0usize, 0usize);
    let riding = app.world().resource::<Scooters>().local.as_ref().unwrap();
    for r in &riding.riders.riders {
        assert!(
            (r.at.y - f64::from(SLAB_TOP_M)).abs() < 1e-2,
            "not on slab top: {:?}",
            r.at
        );
        let cross = r.at.x * r.ahead.y - r.at.z * r.ahead.x;
        if cross > 0.0 {
            cw += 1;
        } else {
            ccw += 1;
        }
    }
    assert!(
        cw > 0 && ccw > 0,
        "expected both directions: cw={cw} ccw={ccw}"
    );

    let id = riding.riders.riders[0].id;
    let (body, parts) = (riding.drawn[&id].body, riding.drawn[&id].parts.clone());
    let at = |app: &App, e: Entity| *app.world().get::<Transform>(e).unwrap();
    let before = at(&app, body);
    let still: Vec<Transform> = parts.iter().map(|p| at(&app, p.0)).collect();
    let mut wheel_turned = false;
    let mut leg_moved = false;
    for _ in 0..40 {
        app.update();
        for ((ent, kind), was) in parts.iter().zip(&still) {
            let now = at(&app, *ent);
            match kind {
                Part::Wheel(_) if now.rotation.angle_between(was.rotation) > 0.2 => {
                    wheel_turned = true;
                }
                Part::Leg(_) | Part::Shoe if now.translation.distance(was.translation) > 0.05 => {
                    leg_moved = true;
                }
                _ => {}
            }
        }
    }
    let gone = at(&app, body).translation.distance(before.translation);
    assert!(gone > 0.5, "kid barely moved: {gone} m");
    assert!(wheel_turned, "wheels did not spin");
    assert!(leg_moved, "kicking leg did not animate");
}

#[test]
fn nobody_scoots_high_far_or_before_1920() {
    let mut today = app(PRESENT_YEAR_CE);
    run(&mut today, 80);
    assert!(drawn(&mut today) > 0);
    let base = DVec3::new(0.0, 12.0, 0.0);
    for away in [DVec3::Y * 200.0, DVec3::X * 900.0] {
        today.world_mut().resource_mut::<FlyState>().pos_m = base + away;
        run(&mut today, 2);
        assert_eq!(drawn(&mut today), 0, "{away}");
        today.world_mut().resource_mut::<FlyState>().pos_m = base;
        run(&mut today, 200);
        assert!(drawn(&mut today) > 0, "kids return when fly comes back");
    }
    for year in [1857, 1900] {
        let mut old = app(year);
        run(&mut old, 80);
        assert_eq!(drawn(&mut old), 0, "{year}");
    }
    let mut early = app(1929);
    run(&mut early, 80);
    assert!(drawn(&mut early) > 0, "1929 should have classic scooters");
}
