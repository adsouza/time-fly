//! Aigai, the first capital of Macedon: Philip's palace round its court, and the Great Tumulus
//! heaped over the royal graves.
//!
//! The palace's local `+x` is east, where its great door is, and `+z` south.
use super::*;

/// The middle of the court along `x`, and the half width of its square of columns.
const COURT_X: f32 = -2.;
const COURT_M: f32 = 28.;
/// Half the building's length and width.
const HALF: [f32; 2] = [52., 44.];
/// The rooms' inner walls, behind the covered walk.
const WALK_M: f32 = 33.4;
const FLOOR: f32 = 0.9;
/// Sixteen columns to a side.
const SIDE: usize = 16;
const COLUMN: [f32; 2] = [0.42, 6.];
const EAVES: f32 = FLOOR + COLUMN[1] + 1.3;
const STUCCO: Colour = [224, 212, 186];

/// The court's columns, counted from its north-east corner round by the south.
fn court() -> impl Iterator<Item = (usize, Vec2)> {
    let at = |t: usize| 2. * COURT_M * (t as f32 / (SIDE - 1) as f32 - 0.5);
    (0..4 * (SIDE - 1)).map(move |i| {
        let (side, t) = (i / (SIDE - 1), at(i % (SIDE - 1)));
        let p = [
            Vec2::new(COURT_M, t),
            Vec2::new(-t, COURT_M),
            Vec2::new(-COURT_M, -t),
            Vec2::new(t, -COURT_M),
        ][side];
        (i, p + Vec2::X * COURT_X)
    })
}

pub(super) fn palace(s: &mut Site) {
    let [l, w] = HALF.map(|v| 2. * v);
    let whole = s.phase == Some("palace");
    let stone = if whole { ASHLAR } else { RUBBLE };
    s.with_finish(Finish::Stone, |s| s.block(stone, [0., 0., l, w], 0., FLOOR));
    s.block(
        EARTH,
        [COURT_X, 0., 2. * COURT_M - 1.6, 2. * COURT_M - 1.6],
        FLOOR,
        FLOOR + 0.05,
    );
    if whole {
        rooms(s);
        front(s);
    } else {
        // Footings of the rooms, and of the court's columns.
        s.with_finish(Finish::Stone, |s| {
            for z in [-HALF[1] + 0.8, -WALK_M, WALK_M, HALF[1] - 0.8] {
                s.broken(RUBBLE, [0., z, l - 1.6, 1.2], FLOOR, 0.8);
            }
            for x in [
                -HALF[0] + 0.8,
                COURT_X - WALK_M,
                COURT_X + WALK_M,
                HALF[0] - 0.8,
            ] {
                s.broken(RUBBLE, [x, 0., 1.2, w - 1.6], FLOOR, 0.8);
            }
            for i in -4..=4 {
                for z in [-1., 1.] {
                    let z = z * 0.5 * (HALF[1] + WALK_M);
                    s.broken(RUBBLE, [10. * i as f32, z, 0.9, 9.], FLOOR, 0.7);
                }
            }
        });
    }
    let phase = s.phase;
    for (i, p) in court() {
        let (c, share) = match phase {
            Some("palace") => (MARBLE, 1.),
            Some("restored") if raised_again(i) => (PATCH, 1.),
            _ if spread(i) > 0.45 => (WORN, 0.05 + 0.14 * spread(i + 60)),
            _ => continue,
        };
        s.order_column(c, Order::Doric, p, FLOOR, COLUMN, share);
    }
    if phase == Some("restored") {
        // The beam and frieze over the south side.
        let south: Vec<Vec2> = court().map(|(_, p)| p).skip(SIDE - 1).take(SIDE).collect();
        let (a, b) = (south[0], south[SIDE - 1]);
        s.block(
            PATCH,
            [0.5 * (a.x + b.x), a.y, (a.x - b.x).abs() + 0.9, 0.75],
            FLOOR + COLUMN[1],
            FLOOR + COLUMN[1] + 0.7,
        );
    }
}

/// Which of the court's columns the restorers put up again: nearly thirty, with all the south side.
fn raised_again(i: usize) -> bool {
    (8..37).contains(&i)
}

fn rooms(s: &mut Site) {
    let head = FLOOR + COLUMN[1];
    let [hl, hw] = HALF;
    let long = 2. * hl - 21.;
    // The beam round the court.
    for side in [-1., 1.] {
        let z = side * COURT_M;
        s.block(MARBLE, [COURT_X, z, 2. * COURT_M + 0.8, 0.8], head, EAVES);
        s.block(
            MARBLE,
            [COURT_X + z, 0., 0.8, 2. * COURT_M - 0.8],
            head,
            EAVES,
        );
    }
    let deep = hw - WALK_M;
    s.with_finish(Finish::Plaster, |s| {
        for side in [-1., 1.] {
            let z = side * (hw - 0.5 * deep);
            s.block(STUCCO, [-10.5, z, long, deep], FLOOR, EAVES);
        }
        let west = hl + COURT_X - WALK_M;
        s.block(
            STUCCO,
            [-hl + 0.5 * west, 0., west, 2. * WALK_M],
            FLOOR,
            EAVES,
        );
        // The east side has a second storey.
        s.block(STUCCO, [hl - 13., 0., 17., 2. * hw], FLOOR, 13.);
    });
    s.with_finish(Finish::RoofTile, |s| {
        // Each roof runs over its rooms and the walk before them.
        let span = hw - COURT_M + 1.4;
        for side in [-1., 1.] {
            let z = side * (hw + 0.5 - 0.5 * span);
            s.taper(
                CLAY_TILE,
                [-10.5, z, long + 1., span],
                EAVES,
                EAVES + 3.4,
                [long - 14., 0.4],
            );
        }
        let west = hl + COURT_X - COURT_M + 1.4;
        s.taper(
            CLAY_TILE,
            [-hl - 0.5 + 0.5 * west, 0., west, 2. * hw + 0.8],
            EAVES,
            EAVES + 3.5,
            [0.4, 2. * hw - 18.],
        );
        s.taper(
            CLAY_TILE,
            [hl - 11.2, 0., 22.4, 2. * hw + 1.],
            13.,
            17.2,
            [0.4, 2. * hw - 18.],
        );
    });
    // The walk on the court's east side opens under the upper storey.
    let x = COURT_X + 0.5 * (COURT_M + WALK_M);
    s.block(
        TIMBER,
        [x, 0., WALK_M - COURT_M + 1., 2. * COURT_M],
        EAVES,
        8.8,
    );
    if s.near() {
        for i in -5..=5 {
            for side in [-1., 1.] {
                let z = side * (WALK_M - 0.05);
                s.block(
                    DARK,
                    [COURT_X + 5.4 * i as f32, z, 1.7, 0.2],
                    FLOOR,
                    FLOOR + 3.9,
                );
            }
        }
    }
}

/// The front to the city: a porch of two storeys under a gable, between two long colonnades.
fn front(s: &mut Site) {
    let x = HALF[0] - 0.9;
    let head = FLOOR + COLUMN[1];
    for side in [-1., 1.] {
        for i in 0..11 {
            let p = Vec2::new(x, side * (9.4 + 3.3 * i as f32));
            s.order_column(MARBLE, Order::Doric, p, FLOOR, COLUMN, 1.);
        }
        s.block(MARBLE, [x, side * 25.6, 1., 35.6], head, EAVES);
        s.with_finish(Finish::Plaster, |s| {
            // The upper storey stands over the colonnade.
            s.block(STUCCO, [x - 1.8, side * 25.6, 4.4, 35.6], EAVES, 13.);
        });
        if s.near() {
            for i in 0..9 {
                let z = side * (11.5 + 3.6 * i as f32);
                s.block(DARK, [x + 0.42, z, 0.12, 1.3], EAVES + 1.3, EAVES + 3.3);
            }
        }
    }
    for z in [-6., -2.1, 2.1, 6.] {
        let p = Vec2::new(x + 1.9, z);
        s.order_column(MARBLE, Order::Doric, p, 0.65, [0.46, 6.4], 1.);
        s.order_column(MARBLE, Order::Ionic, p, EAVES, [0.3, 4.4], 1.);
    }
    s.with_finish(Finish::Stone, |s| {
        s.block(ASHLAR, [x + 1.6, 0., 3.6, 16.], 0., 0.65);
    });
    s.block(MARBLE, [x + 1.5, 0., 1.9, 13.6], 7.05, EAVES);
    s.block(MARBLE, [x + 0.6, 0., 3.7, 13.6], EAVES + 4.4, 13.4);
    s.with_finish(Finish::Plaster, |s| {
        s.block(STUCCO, [x - 2.6, 0., 3.2, 14.4], FLOOR, 13.);
    });
    for z in [-4.1, 0., 4.1] {
        s.block(BRONZE, [x - 0.95, z, 0.2, 2.4], FLOOR, FLOOR + 4.8);
        s.block(DARK, [x - 0.95, z, 0.2, 1.8], EAVES + 0.8, EAVES + 3.4);
    }
    let gable = [
        Vec2::new(-7.2, 13.4),
        Vec2::new(7.2, 13.4),
        Vec2::new(0., 16.1),
    ];
    let end = x + 2.45;
    super::super::super::parts::slab(s.m.part(MARBLE), x - 8., end, &gable);
    s.m.collide(Vec3::new(x - 3., 14.3, 0.), Vec3::new(10., 1.8, 9.));
}

/// The mound's radius and height.
const MOUND: [f32; 2] = [55., 12.5];
const GRASSED: Colour = [118, 138, 78];

fn mound(s: &mut Site, c: Colour, [r, h]: [f32; 2]) {
    let profile: Vec<(f32, f32)> = (0..=6)
        .map(|i| {
            let t = i as f32 / 6.;
            (r * (1. - t).powf(0.72), h * t)
        })
        .collect();
    s.turn(c, [0., 0.], &profile);
}

pub(super) fn tumulus(s: &mut Site) {
    match s.phase {
        Some("mound") => mound(s, GRASSED, MOUND),
        Some("dug") => {
            // The diggers cut the middle away and roofed the graves with tin.
            s.turn(EARTH, [0., 0.], &[(MOUND[0], 0.), (MOUND[0] - 1., 0.7)]);
            for (a, c) in [
                (0.1, GRASSED),
                (0.34, GRASSED),
                (0.62, EARTH),
                (0.85, EARTH),
            ] {
                let p = Vec2::from_angle(TAU * a) * 41.;
                s.turn(
                    c,
                    p.into(),
                    &[(12.5, 0.6), (9.5, 4.2), (4., 6.6), (0., 7.2)],
                );
            }
            for (x, z, l) in [(-9., -4., 16.), (10., 6., 12.), (4., -13., 9.)] {
                for (dx, dz) in [(-0.45, -4.), (0.45, -4.), (-0.45, 4.), (0.45, 4.)] {
                    let foot = Vec3::new(x + dx * l, 0.6, z + dz);
                    s.beam(METAL, foot, foot + Vec3::Y * 3.6, 0.1);
                }
                s.taper(METAL, [x, z, l + 1.5, 10.], 4.2, 5.7, [l + 1.5, 0.3]);
            }
            s.block(STONE, [-9., -4., 9.6, 5.4], 0.6, 3.6);
        }
        _ => {
            // A shelter over the graves, heaped with earth so that it looks like the mound.
            mound(s, GRASSED, MOUND);
            // The two ways in, cut into the slope and faced with concrete.
            for (x, z) in [(46., -9.), (46., 9.)] {
                for side in [-1., 1.] {
                    s.block(STONE, [x, z + side * 2.4, 17., 0.5], 0., 5.6);
                }
                s.block(STONE, [x - 4., z, 9., 5.2], 4., 5.6);
                s.block(DARK, [x - 0.4, z, 9., 4.3], 0., 4.);
                s.block(EARTH, [x + 6.4, z, 4.4, 4.3], 0., 0.7);
            }
        }
    }
}
