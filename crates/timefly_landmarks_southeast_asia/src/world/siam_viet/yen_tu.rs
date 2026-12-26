//! The top of Yen Tu, where a small shrine stands among bare boulders over a thousand metres up:
//! first of bronze, then of concrete, and since 2007 of seventy tonnes of bronze. It looks along
//! `+z`, south-west.
use super::*;
use crate::sculpt::melt;

const HALF: Vec2 = Vec2::new(20., 17.);
const ROCK: Colour = [142, 138, 128];
const SHADOW: Colour = [108, 106, 98];
const DEEP: Colour = [78, 78, 72];
const BRONZE: Colour = [148, 106, 54];
const DARK_BRONZE: Colour = [104, 76, 44];
const CONCRETE: Colour = [186, 182, 170];
/// The level the shrine stands on.
const DECK: f32 = 3.;

/// Boulders: middle, and radii.
const STONES: [([f32; 3], [f32; 3]); 11] = [
    ([-9., 1.4, -4.], [4.4, 3.4, 3.2]),
    ([-12., 1., 4.], [3.6, 2.4, 4.4]),
    ([9., 1.2, -6.], [4.8, 3.6, 3.]),
    ([12.6, 0.8, 1.], [3.4, 2.6, 4.2]),
    ([-4., 1., -9.4], [4.2, 3.2, 2.8]),
    ([3., 0.6, -11.], [3.6, 2.4, 2.2]),
    ([-7., 0.6, 10.], [3.2, 1.9, 2.6]),
    ([9.6, 0.6, 9.4], [3.4, 2.1, 2.8]),
    ([-14., 0.6, -9.], [2.6, 1.8, 2.6]),
    ([14., 0.6, -11.], [2.6, 2., 2.4]),
    ([15., 0.4, 9.6], [2.2, 1.5, 2.6]),
];

fn rock(p: Vec3) -> f32 {
    let ragged = 0.26 * (0.7 * p.x + 1.1 * (0.6 * p.z).sin()).sin()
        + 0.16 * (1.6 * p.z + 1.2 * p.y).sin()
        + 0.1 * (2.7 * p.x - 1.4 * p.y).sin();
    // The crown of the hill, level where the shrine stands, falling away all round.
    let out = (p.xz() / (HALF - 1.4)).length();
    let crown = 0.9 + 1.9 * (1. - out * out).max(0.) * (1. + 0.2 * (0.4 * p.x).sin());
    let mut d = (p.y - crown) * 0.8;
    for (c, r) in STONES {
        let r = Vec3::from(r);
        let stone = (((p - Vec3::from(c)) / r).length() - 1.) * r.min_element();
        d = melt(d, stone, 0.6);
    }
    (d + ragged * (p.y / 3.).clamp(0., 1.)).max((out - 1.) * 14.)
}

pub(super) fn summit(s: &mut Site) {
    let phase = s.phase.unwrap_or("bronze");
    let cell = match s.lod {
        Lod::Full => 0.5,
        Lod::Mid => 0.9,
        Lod::Far => 1.8,
    };
    s.ground(TURF, HALF);
    let (lo, hi) = (point(-HALF, -1.6), point(HALF, 6.4));
    s.rock_skin(rock, [lo, hi], cell, [DEEP, SHADOW, ROCK], None);
    s.solid_rock(HALF, 6., 0.8, rock);
    let c = if phase == "bronze" { CONCRETE } else { ROCK };
    s.block(c, [0., 0., 8.4, 8.2], 0.8, DECK);
    match phase {
        "shrine" => shrine(s, BRONZE, [2., 1.6, 1.9]),
        "concrete" => shrine(s, CONCRETE, [2.8, 2.6, 2.7]),
        "bare" => {
            // Only the sockets of its posts.
            for (x, z) in [(-0.8, -0.6), (0.8, -0.6), (0.8, 0.6), (-0.8, 0.6)] {
                s.block(SHADOW, [x, z, 0.4, 0.4], DECK, DECK + 0.16);
            }
        }
        _ => {
            s.block(BRONZE, [0., 0., 5.6, 4.6], DECK, DECK + 0.2);
            shrine(s, BRONZE, [4.6, 3.6, 3.35]);
            bell_and_gong(s);
            rails(s);
        }
    }
    // The steps up between the boulders.
    for i in 0..9 {
        let y = DECK - 0.24 * (i as f32 + 1.);
        s.block(c, [0., 4.4 + 0.5 * i as f32, 3., 0.6], 0.6, y.max(0.9));
    }
    for i in 0..s.steps(9, 7, 4) {
        let way = radial(i, s.steps(9, 7, 4));
        let p = way * (HALF - 2.2);
        if p.y < 6. || p.x.abs() > 4. {
            s.tree(p, LOW, 1.6 + 1.2 * spread(i));
        }
    }
}

/// The shrine: posts, three walls, a low roof with its corners swept up, and inside it the
/// Buddha with the three patriarchs before him.
fn shrine(s: &mut Site, c: Colour, [l, w, h]: [f32; 3]) {
    let lo = if h > 3. { DECK + 0.2 } else { DECK };
    let eaves = lo + 0.52 * h;
    let (a, b) = (0.72 * l, 0.68 * w);
    s.block(c, [0., 0., 0.86 * l, 0.86 * w], lo, lo + 0.08 * h);
    let floor = lo + 0.08 * h;
    for x in [-0.5, -0.18, 0.18, 0.5] {
        for z in [-0.5, 0.5] {
            s.post(
                c,
                Vec2::new(x * a, z * b),
                &[(0.024 * l, floor), (0.024 * l, eaves)],
                s.steps(8, 6, 4),
            );
        }
    }
    s.block(c, [0., -0.5 * b, a, 0.04 * w], floor, eaves);
    for side in [-1., 1.] {
        s.block(c, [side * 0.5 * a, 0., 0.03 * l, b], floor, eaves);
    }
    // Two roofs, the upper one small, their ridges ending in clouds.
    let tile = if c == BRONZE { DARK_BRONZE } else { c };
    let mid = eaves + 0.24 * h;
    s.taper(tile, [0., 0., l, w], eaves, mid, [0.56 * l, 0.46 * w]);
    s.block(c, [0., 0., 0.5 * l, 0.4 * w], mid, mid + 0.07 * h);
    let y = mid + 0.07 * h;
    s.taper(
        tile,
        [0., 0., 0.72 * l, 0.62 * w],
        y,
        lo + h,
        [0.44 * l, 0.03 * w],
    );
    if s.near() {
        for (u, v) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
            for (a, b, y) in [(l, w, eaves), (0.72 * l, 0.62 * w, y)] {
                let foot = Vec3::new(0.48 * u * a, y + 0.02 * h, 0.48 * v * b);
                let tip = Vec3::new(0.54 * u * a, y + 0.08 * h, 0.55 * v * b);
                s.beam(tile, foot, tip, 0.014 * l);
            }
        }
        let k = h / 3.35;
        let back = -0.24 * b;
        s.block(c, [0., back, 0.7 * a, 0.3 * b], floor, floor + 0.4 * k);
        s.seated(
            GOLD,
            Vec2::new(0., back),
            Vec2::Y,
            floor + 0.4 * k,
            0.86 * k,
        );
        for i in -1..=1 {
            let p = Vec2::new(0.62 * k * i as f32, 0.12 * b);
            s.seated(GOLD, p, Vec2::Y, floor, 0.6 * k);
        }
    }
}

fn bell_and_gong(s: &mut Site) {
    for (side, gong) in [(-1., false), (1., true)] {
        let x = side * 3.5;
        for z in [1.4, 3.] {
            s.block(BRONZE, [x, z, 0.14, 0.14], DECK, DECK + 2.3);
        }
        s.block(BRONZE, [x, 2.2, 0.2, 2.2], DECK + 2.2, DECK + 2.4);
        let p = Vec2::new(x, 2.2);
        if gong {
            let y = DECK + 1.4;
            s.beam(
                DARK_BRONZE,
                Vec3::new(x - 0.06, y, 2.2),
                Vec3::new(x + 0.06, y, 2.2),
                0.55,
            );
        } else {
            let line = [
                (0.42, DECK + 0.9),
                (0.36, DECK + 1.2),
                (0.32, DECK + 1.8),
                (0.12, DECK + 2.),
                (0.05, DECK + 2.2),
            ];
            s.post(DARK_BRONZE, p, &line, s.steps(16, 9, 6));
        }
    }
    // The urn for incense.
    let urn = [
        (0.2, DECK),
        (0.16, DECK + 0.3),
        (0.42, DECK + 0.5),
        (0.46, DECK + 0.85),
    ];
    s.post(DARK_BRONZE, Vec2::new(0., 3.1), &urn, s.steps(14, 9, 6));
}

fn rails(s: &mut Site) {
    for k in 0..4 {
        let way = radial(k, 4);
        for i in 0..=6 {
            let u = 8. * (i as f32 / 6. - 0.5);
            if k == 1 && u.abs() < 1.6 {
                continue;
            }
            let p = way * 4. + way.perp() * u;
            s.block(CONCRETE, [p.x, p.y, 0.2, 0.2], DECK, DECK + 0.9);
        }
        let halves = if k == 1 {
            vec![[-4., -1.3], [1.3, 4.]]
        } else {
            vec![[-4., 4.]]
        };
        for [a, b] in halves {
            let at = |u: f32| point(way * 4. + way.perp() * u, DECK + 0.8);
            s.beam(CONCRETE, at(a), at(b), 0.07);
        }
    }
}
