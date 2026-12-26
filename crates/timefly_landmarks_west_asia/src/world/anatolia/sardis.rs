//! Sardis: the temple of Artemis, planned as one of the largest anywhere and never finished, and
//! the marble court of the great baths.
use super::*;

const TEMPLE: Temple = Temple {
    floor: [97.6, 44.6],
    columns: [20, 8],
    radius: 1.0,
    height: 17.87,
    order: Order::Ionic,
    steps: (4, 0.38),
    walls: ([-35., 33.], 11.3, 1.9),
    porches: [6., 12.],
    entablature: 2.8,
    rise: 5.,
    tile: CLAY_TILE,
};
/// The columns of the east end in the ring: the back row between the two flanks' last ones.
const EAST: std::ops::Range<usize> = 26..34;

pub(super) fn temple(s: &mut Site) {
    let room = |s: &mut Site| {
        TEMPLE.walls(s, true);
        let ([back, front], half, _) = TEMPLE.walls;
        let top = TEMPLE.eaves_m() - 0.14 * TEMPLE.entablature;
        let at = [
            0.5 * (back + front),
            0.,
            front - back + 1.6,
            2. * half + 3.4,
        ];
        s.block(MARBLE, at, top, top + 0.6);
        s.with_finish(Finish::RoofTile, |s| s.gable(CLAY_TILE, at, top + 0.6, 3.4));
    };
    match s.phase {
        Some("room") => {
            s.with_finish(Finish::Stone, |s| {
                s.block(ASHLAR, [-1., 0., 74., 29.], 0., 0.8)
            });
            TEMPLE.platform(s, ASHLAR);
            room(s);
        }
        Some("columns") => {
            TEMPLE.platform(s, ASHLAR);
            room(s);
            let lo = TEMPLE.floor_m();
            let ring = TEMPLE.ring();
            let size = [TEMPLE.radius, TEMPLE.height];
            for (i, &p) in ring.iter().enumerate() {
                let share = if EAST.contains(&i) || (23..37).contains(&i) {
                    1.
                } else if i % 3 == 0 {
                    0.05 + 0.4 * spread(i)
                } else {
                    0.06
                };
                s.order_column(MARBLE, TEMPLE.order, p, lo, size, share);
            }
            let head = TEMPLE.head_m();
            let (a, b) = (ring[EAST.start - 1], ring[EAST.end]);
            s.block(
                MARBLE,
                [a.x, 0., 1.9, (a.y - b.y).abs() + 2.],
                head,
                head + 1.4,
            );
        }
        Some("chapel") => {
            broken(s, &[2, 5, 24, 27, 28, 30, 31, 35], 8.);
            // A small church of brick and stone against the corner.
            let at = [-46.5, 24.5, 12., 7.5];
            s.with_finish(Finish::Stone, |s| {
                s.block(BRICK, at, 0., 5.);
                s.turn(BRICK, [-53., 24.5], &[(3., 0.), (3., 4.2)]);
            });
            s.with_finish(Finish::RoofTile, |s| {
                s.gable(CLAY_TILE, [at[0], at[1], 12.7, 8.4], 5., 2.2);
                s.turn(CLAY_TILE, [-53., 24.5], &[(3.4, 4.2), (0., 5.8)]);
            });
        }
        Some("buried") => {
            // Slides from the citadel hill left only the tallest columns showing.
            s.block(SCRUB, [0., 0., 94., 42.], 0., 0.8);
            let ring = TEMPLE.ring();
            for i in [24, 27, 28, 30, 31, 35] {
                let up = if [28, 31].contains(&i) {
                    10.6
                } else {
                    6. + 3. * spread(i)
                };
                let p = ring[i] * 0.97;
                s.turn(WORN, p.into(), &[(1., 0.), (0.9, up)]);
                if up > 10. {
                    s.block(WORN, [p.x, p.y, 2.3, 2.6], up, up + 0.8);
                }
            }
        }
        _ => broken(s, &[28, 31], 4.),
    }
}

fn broken(s: &mut Site, whole: &[usize], walls: f32) {
    TEMPLE.ruin(
        s,
        &Ruin {
            whole,
            broken: &[
                (26, 0.45),
                (29, 0.4),
                (33, 0.5),
                (25, 0.35),
                (34, 0.45),
                (36, 0.3),
                (0, 0.2),
            ],
            stumps: 0.05,
            beams: false,
            walls,
            fallen: &[1, 7, 12, 40],
        },
    );
}

/// Marble veined in rose, facing the walls.
const VEINED: Colour = [188, 150, 132];
/// Half the court's width, its depth from the back wall to the open side, and its storeys.
const HALF: f32 = 21.;
const BACK: f32 = -8.;
const FRONT: f32 = 10.;
const FLOORS: [f32; 5] = [2.2, 8.2, 9.6, 14.2, 15.4];

pub(super) fn court(s: &mut Site) {
    let ruined = !matches!(s.phase, Some("court" | "raised"));
    let new = s.phase == Some("court");
    s.with_finish(Finish::Stone, |s| {
        s.block(
            ASHLAR,
            [
                0.5 * (BACK + FRONT) - 1.,
                0.,
                FRONT - BACK + 4.,
                2. * HALF + 3.,
            ],
            0.,
            0.65,
        );
    });
    let sides: [(Vec2, Vec2, Vec2); 3] = [
        (Vec2::new(BACK, -HALF), Vec2::new(BACK, HALF), Vec2::X),
        (Vec2::new(BACK, -HALF), Vec2::new(FRONT, -HALF), Vec2::Y),
        (Vec2::new(BACK, HALF), Vec2::new(FRONT, HALF), Vec2::NEG_Y),
    ];
    let [plinth, head, floor, upper, top] = FLOORS;
    let slab = |s: &mut Site, c, a: Vec2, b: Vec2, wide: f32, lo, hi| {
        let mid = (a + b) * 0.5;
        let size = (b - a).abs() + Vec2::splat(wide);
        s.block(c, [mid.x, mid.y, size.x, size.y], lo, hi);
    };
    for (k, (a, b, out)) in sides.into_iter().enumerate() {
        let behind = out * -1.4;
        if ruined {
            s.with_finish(Finish::Stone, |s| {
                let mid = (a + b) * 0.5 + behind;
                let size = (b - a).abs() + Vec2::splat(1.5);
                s.broken(RUBBLE, [mid.x, mid.y, size.x, size.y], 0., 4.6);
            });
            slab(s, RUBBLE, a + out * 0.6, b + out * 0.6, 1.6, 0., 1.6);
            for i in 0..3 {
                let p = a.lerp(b, (i as f32 + 0.6) / 3.4) + out * 3.;
                s.fallen(WORN, p, (b - a).normalize(), 0.65, 0.36, 4);
            }
            continue;
        }
        // A wall faced with marble, its lower storey broken by doors and niches.
        s.with_finish(Finish::Brick, |s| {
            slab(s, BRICK, a + behind, b + behind, 1.4, 0., top - 0.4)
        });
        slab(
            s,
            VEINED,
            a + behind * 0.45,
            b + behind * 0.45,
            0.2,
            0.6,
            top - 0.4,
        );
        slab(s, MARBLE, a + out * 0.6, b + out * 0.6, 2., 0., plinth);
        let long = (b - a).length();
        let pairs = if k == 0 { 6 } else { 3 };
        let gate = |u: f32| k == 0 && u.abs() < 4.;
        for i in 0..pairs {
            let u = ((i as f32 + 0.5) / pairs as f32 - 0.5) * (long - 2.);
            let p = (a + b) * 0.5 + (b - a) / long * u + out * 0.9;
            let way = (b - a) / long;
            if gate(u) {
                continue;
            }
            for side in [-1.3, 1.3] {
                let q = p + way * side;
                s.order_column(
                    MARBLE,
                    Order::Corinthian,
                    q,
                    plinth,
                    [0.33, head - plinth],
                    1.,
                );
                let h = upper - floor;
                s.order_column(MARBLE, Order::Corinthian, q, floor, [0.27, h], 1.);
            }
            let wide = way * 2.1;
            slab(
                s,
                MARBLE,
                p - wide - out * 0.7,
                p + wide - out * 0.7,
                2.2,
                head,
                floor,
            );
            slab(
                s,
                MARBLE,
                p - wide - out * 0.7,
                p + wide - out * 0.7,
                2.2,
                upper,
                top,
            );
            // Niches with coloured marble backs.
            let back = p - out * 1.45;
            for (lo, hi) in [(plinth + 0.6, plinth + 4.2), (floor + 0.4, upper - 0.8)] {
                slab(
                    s,
                    PAINT_RED,
                    back - way * 0.7,
                    back + way * 0.7,
                    0.14,
                    lo,
                    hi,
                );
                if new && s.near() {
                    s.figure(MARBLE, back + out * 0.6, lo, 1.9);
                }
            }
        }
        slab(
            s,
            MARBLE,
            a - out * 0.2,
            b - out * 0.2,
            1.1,
            head,
            head + 0.6,
        );
        slab(s, MARBLE, a - out * 0.2, b - out * 0.2, 1.1, top - 0.8, top);
    }
    if ruined {
        return;
    }
    // The gate in the middle: an arch between tall columns with a broken gable.
    for z in [-3.4, 3.4] {
        s.block(MARBLE, [BACK + 1., z, 2., 1.8], 0., plinth);
        for x in [0.6, 1.5] {
            let p = Vec2::new(BACK + x, z);
            s.order_column(MARBLE, Order::Corinthian, p, plinth, [0.42, 8.6], 1.);
        }
        s.block(
            MARBLE,
            [BACK + 0.9, z, 2.4, 2.2],
            plinth + 8.6,
            plinth + 9.8,
        );
    }
    s.relief(
        DARK,
        Vec3::new(BACK - 0.5, 0.66, 0.),
        Vec2::X,
        &arch(4., 7., false, 8),
        0.06,
    );
    s.block(MARBLE, [BACK - 0.1, 0., 1., 9.], plinth + 8.6, plinth + 9.8);
    let gable = [Vec2::new(-4.7, 0.), Vec2::new(4.7, 0.), Vec2::new(0., 2.6)];
    s.relief(
        MARBLE,
        Vec3::new(BACK - 1.2, plinth + 9.8, 0.),
        Vec2::X,
        &gable,
        2.4,
    );
    // A light screen of columns across the open side.
    for i in 0..10 {
        let z = 3.9 * (i as f32 - 4.5);
        if z.abs() < 3. {
            continue;
        }
        let p = Vec2::new(FRONT, z);
        s.block(MARBLE, [p.x, p.y, 0.9, 0.9], 0., 1.4);
        s.order_column(MARBLE, Order::Corinthian, p, 1.4, [0.31, 5.6], 1.);
    }
    for z in [-1., 1.] {
        s.block(MARBLE, [FRONT, z * 11.7, 0.9, 13.6], 7., 7.9);
    }
}
