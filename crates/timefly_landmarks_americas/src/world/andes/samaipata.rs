//! El Fuerte de Samaipata: a ridge of red sandstone carved all over with channels, seats and
//! niches, and the Inca and Spanish town on the slope south of it. `+x` runs east.
use super::*;

const PLAN: Plan = Plan {
    mid: Vec2::new(-6., -34.),
    yaw: 90.,
};
const ROCK: Colour = [178, 120, 92];
const WORN: Colour = [158, 118, 96];
const CREST: Colour = [190, 140, 108];
const CUT: Colour = [104, 66, 54];
const WALLING: Colour = [170, 146, 116];
const PLASTER: Colour = [224, 206, 168];
const PALE: Colour = [234, 228, 212];
const TILE: Colour = [172, 96, 66];

/// The carved rock's middle on the plan.
const MIDDLE: [f32; 2] = [-6., 64.];
/// Its outline round that: easts and norths.
const OUTLINE: [[f32; 2]; 14] = [
    [-115., -4.],
    [-104., 14.],
    [-70., 24.],
    [-30., 33.],
    [20., 37.],
    [66., 33.],
    [100., 20.],
    [115., 2.],
    [104., -16.],
    [70., -28.],
    [30., -37.],
    [-20., -38.],
    [-66., -30.],
    [-102., -18.],
];
const RISE: f32 = 9.;

pub(super) fn rock(s: &mut Site) {
    let p = PLAN.at(MIDDLE[0], MIDDLE[1]);
    s.placed(p, 0., ridge);
    match s.phase {
        Some("carved") => huts(s),
        Some("inca") => {
            for at in houses() {
                house(s, at);
            }
            hall(s, true);
            platforms(s);
        }
        Some("spanish") => {
            for (i, at) in houses().enumerate() {
                if i % 3 == 0 {
                    house(s, at);
                } else {
                    let [x, z, l, w] = at;
                    s.rooms_left(WALLING, [x, z, l, w], [1, 1], 0.8, [0., 1.2]);
                }
            }
            hall(s, false);
            platforms(s);
            farm(s);
        }
        _ => {
            for [x, z, l, w] in houses() {
                s.rooms_left(WALLING, [x, z, l, w], [1, 1], 0.8, [0., 1.2]);
            }
            hall(s, false);
            platforms(s);
            let q = PLAN.at(-92., -82.);
            s.rooms_left(WALLING, [q.x, q.y, 24., 24.], [3, 3], 0.7, [0., 1.2]);
        }
    }
}

fn outline(share: f32) -> Vec<Vec2> {
    OUTLINE
        .iter()
        .map(|p| Vec2::new(p[0], -p[1]) * share)
        .collect()
}

/// The rock, with its carvings on top and the niches along its foot.
fn ridge(s: &mut Site) {
    let rings = [
        (outline(1.), 0.),
        (outline(0.94), 0.45 * RISE),
        (outline(0.8), 0.8 * RISE),
        (outline(0.6), RISE),
    ];
    s.crag(&[WORN, ROCK, CREST, ROCK], &rings, 4., 0.012);
    let top = RISE;
    // Two long channels edged with a zigzag, the "rattlesnake's back".
    let n = s.steps(30, 14, 4);
    for side in [-1., 1.] {
        let z = side * 1.6 - 1.;
        s.block(CUT, [-14., z, 72., 0.5], top, top + 0.06);
        for i in 0..n {
            let x = -50. + 72. * (i as f32 + 0.5) / n as f32;
            let turn = if i % 2 == 0 { 0.7 } else { -0.7 };
            let half = Vec2::from_angle(turn) * 1.25;
            let q = Vec2::new(x, z + side * 1.7);
            segment(&mut s.m, CUT, q - half, q + half, top, top + 0.05, 0.3);
        }
    }
    // The ring of seats at the highest point.
    let c = Vec2::new(40., 1.);
    let m = 18;
    s.arc(
        CREST,
        c,
        [4.4, 1.2],
        [0.3, TAU - 0.3],
        s.steps(18, 12, 8),
        [top, top + 1.3],
    );
    if s.near() {
        for i in 0..m {
            let a = 0.45 + (TAU - 0.9) * i as f32 / (m - 1) as f32;
            let q = c + Vec2::from_angle(a) * 4.36;
            let half = Vec2::from_angle(a).perp() * 0.42;
            segment(
                &mut s.m,
                CUT,
                q - half,
                q + half,
                top + 0.35,
                top + 1.15,
                0.12,
            );
        }
        // Pools, seats and a cat in a ring.
        for i in 0..22 {
            let at = [-54. + 86. * spread(i * 3), 4. + 9. * spread(i * 7 + 1)];
            let z = if i % 2 == 0 { at[1] } else { -at[1] - 1. };
            let size = [1.4 + 2.4 * spread(i + 5), 1. + 1.4 * spread(i + 9)];
            s.block(CUT, [at[0], z, size[0], size[1]], top - 0.2, top + 0.05);
        }
        s.ring(CUT, Vec2::new(-58., 0.), [1.5, 1.9], top - 0.4, top + 0.08);
        s.block(CUT, [-58., 0., 1.7, 0.7], top - 0.4, top + 0.08);
    }
    // Niches as tall as doors, cut into a wall of rock along the south foot.
    let face = 33.;
    s.block(ROCK, [-6., face, 92., 9.], 0., 4.6);
    let out = Vec2::Y;
    if s.near() {
        for i in 0..21 {
            let x = -48. + 4.2 * i as f32;
            let at = Vec3::new(x, 0.8, face + 4.53);
            s.patch(CUT, at, out, [-0.75, 0.75], [0., 2.4]);
            s.patch(SHADE, at + Vec3::Z * 0.02, out, [-0.6, 0.6], [0.15, 2.2]);
        }
    }
}

/// The Inca buildings on the terraces: `[x, z, length, width]`.
fn houses() -> impl Iterator<Item = [f32; 4]> {
    let row = [
        [-70., 6., 20., 8.],
        [-42., 4., 20., 8.],
        [-14., 2., 20., 8.],
        [16., 0., 20., 8.],
        [46., 2., 20., 8.],
        [-112., -112., 9., 24.],
        [-112., -146., 9., 24.],
        [8., -112., 9., 22.],
        [8., -142., 9., 22.],
        [60., -38., 18., 9.],
        [84., -48., 18., 9.],
        [70., -70., 18., 9.],
        [-46., -44., 18., 9.],
    ];
    row.into_iter().map(|[e, n, l, w]| {
        let p = PLAN.at(e, n);
        [p.x, p.y, l, w]
    })
}

fn house(s: &mut Site, at: [f32; 4]) {
    let [x, z, l, w] = at;
    let long = l > w;
    let door = [1.4, 2.2];
    let none = [0.; 2];
    let doors = if long {
        [none, none, none, door]
    } else {
        [none, door, none, none]
    };
    s.room(PLASTER, at, 0.8, [0., 3.], doors);
    if long {
        s.gable(THATCH, [x, z, l + 1., w + 1.4], 2.9, 0.5 * w + 0.6);
    } else {
        s.placed(Vec2::new(x, z), 0.5 * PI, |s| {
            s.gable(THATCH, [0., 0., w + 1., l + 1.4], 2.9, 0.5 * l + 0.6);
        });
    }
}

/// The great hall on the plaza, with its eight doors.
fn hall(s: &mut Site, whole: bool) {
    let p = PLAN.at(-60., -158.);
    let (l, w) = (70., 16.);
    if !whole {
        s.rooms_left(WALLING, [p.x, p.y, l, w], [1, 1], 1.2, [0., 1.3]);
        return;
    }
    // Eight doors open north on the plaza, between nine piers.
    s.room(
        PLASTER,
        [p.x, p.y + 0.6, l, w - 1.2],
        1.2,
        [0., 4.4],
        [[0.; 2], [0.; 2], [l - 2.4, 4.4], [0.; 2]],
    );
    let gap = l / 8.;
    for i in 0..=8 {
        let x = p.x - 0.5 * l + gap * i as f32;
        let x = x.clamp(p.x - 0.5 * l + 1.6, p.x + 0.5 * l - 1.6);
        s.block(
            PLASTER,
            [
                x,
                p.y - 0.5 * w + 0.6,
                if i % 8 == 0 { 3.2 } else { gap - 2.2 },
                1.2,
            ],
            0.,
            4.4,
        );
    }
    s.gable(THATCH, [p.x, p.y, l + 1.6, w + 2.4], 4.3, 10.);
}

/// Low terraces between the rock and the town.
fn platforms(s: &mut Site) {
    for [e, n, l, w] in [
        [-6., 18., 150., 3.],
        [-10., -12., 130., 2.4],
        [60., -56., 70., 2.],
    ] {
        let p = PLAN.at(e, n);
        s.block(WALLING, [p.x, p.y, l, w], 0., 1.1);
    }
}

/// Round huts of the Chané below their carved rock.
fn huts(s: &mut Site) {
    for i in 0..26 {
        let p = PLAN.at(
            -100. + 200. * spread(i * 3 + 2),
            -20. - 130. * spread(i * 5 + 1),
        );
        let r = 3. + 1.2 * spread(i + 6);
        s.round_wall(PLASTER, p, [r, 0.4], [0., 1.8], i as f32, 1.1);
        s.cone(p, r + 0.7, [1.7, 0.95 * r]);
    }
}

/// A Spanish house round a yard, whitewashed and tiled.
fn farm(s: &mut Site) {
    let p = PLAN.at(-92., -82.);
    for (dx, dz, l, w) in [(0., -9.4, 24., 5.2), (0., 9.4, 24., 5.2)] {
        let at = [p.x + dx, p.y + dz, l, w];
        s.room(
            PALE,
            at,
            0.7,
            [0., 3.2],
            [[0.; 2], [0.; 2], [1.6, 2.3], [1.6, 2.3]],
        );
        s.gable(TILE, [at[0], at[1], l + 1., w + 1.2], 3.1, 2.);
    }
    for side in [-1., 1.] {
        s.block(PALE, [p.x + side * 11.6, p.y, 0.7, 13.6], 0., 2.4);
    }
}
