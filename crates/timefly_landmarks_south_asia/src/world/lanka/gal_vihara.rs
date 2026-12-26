//! Gal Vihara at Polonnaruwa: four Buddhas cut out of one long face of rock. `+x` runs along the
//! rock to the north-east, and the Buddhas look out along `+z`.
use super::*;

const ROCK: Colour = [138, 128, 114];
/// Where the rock was cut back, it shows its grain.
const CUT: Colour = [174, 156, 132];
const FLOOR: f32 = 0.7;
/// The cut face, and how far the rock runs back.
const FACE: f32 = -1.5;
const BACK: f32 = -17.;

pub(super) fn rock(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let wild = phase == "jungle";
    let ground = if wild { TURF } else { SAND };
    s.block(ground, [0., 0., 72., 44.], 0., FLOOR);
    mass(s);
    seated_large(s);
    cave(s);
    s.standing(CUT, Vec2::new(-0.6, FACE + 1.), Vec2::Y, FLOOR + 0.3, 6.93);
    s.block(CUT, [-0.6, FACE + 1., 2.4, 2.2], FLOOR, FLOOR + 0.35);
    // The last sleep: 14.12 m of him, his head beside the standing figure.
    let p = Vec2::new(10.2, FACE + 1.9);
    s.sleeper(CUT, p, Vec2::NEG_X, FLOOR + 0.2, 14.12);
    match phase {
        "new" => houses(s),
        "jungle" => {
            s.forest([0., 6., 70., 30.], s.steps(46, 30, 16), [7., 13.], |p| {
                (p.y > 3.).then_some(FLOOR - 0.3)
            });
        }
        _ => {
            stumps(s);
            if phase == "now" {
                canopy(s);
            }
        }
    }
    // Trees behind the rock and on it.
    for i in 0..s.steps(16, 12, 8) {
        let x = 4.4 * i as f32 - 33.;
        let z = -19.6 - 1. * spread(i);
        s.tree(Vec2::new(x, z), FLOOR - 0.2, 6. + 3. * spread(i + 7));
    }
}

/// How high the rock stands at `x` along it.
fn height(x: f32) -> f32 {
    let t = (x / 30.).abs().min(1.);
    FLOOR + 8.6 * (1. - t.powf(3.)).powf(0.5) * (0.9 + 0.1 * (0.3 * x).sin())
}

/// The great whale-back of gneiss, cut to a sheer face in front.
fn mass(s: &mut Site) {
    let half = 30.;
    let round = |z: f32| {
        let t = ((FACE - z) / (FACE - BACK)).clamp(0., 1.);
        (1. - t.powf(2.6)).max(0.).powf(0.5)
    };
    let (n, m) = (s.steps(30, 18, 10), s.steps(9, 6, 4));
    s.shell(ROCK, n, m, |u, v| {
        let x = half * (2. * u - 1.);
        let z = FACE + (BACK - FACE) * v;
        Vec3::new(x, FLOOR + (height(x) - FLOOR) * round(z), z)
    });
    // The face, but for the mouth of the little cave.
    let [a, b] = MOUTH;
    for [x0, x1, lift] in [[-half, a, 0.], [a, b, 3.89], [b, half, 0.]] {
        let n = ((x1 - x0) / 2.).ceil() as usize;
        s.shell(CUT, n, 2, |u, v| {
            let x = x0 + (x1 - x0) * u;
            let lo = FLOOR + lift;
            Vec3::new(x, lo + (height(x) - lo).max(0.) * v, FACE)
        });
    }
    let cell = 2.;
    for i in 0..30 {
        for k in 0..8 {
            let x = cell * (i as f32 + 0.5) - half;
            let z = FACE - cell * (k as f32 + 0.5);
            let top = FLOOR + (height(x) - FLOOR) * round(z);
            // The first rows leave the cave open.
            let lo = if k < 1 && (a..b).contains(&x) {
                FLOOR + 3.89
            } else {
                0.
            };
            if top > lo + 0.3 {
                s.m.collide(
                    Vec3::new(x, 0.5 * (lo + top), z),
                    Vec3::new(cell, top - lo, cell),
                );
            }
        }
    }
}

const MOUTH: [f32; 2] = [-14.2, -6.3];

fn seated_large(s: &mut Site) {
    let x = -21.;
    // A throne carved with lions and thunderbolts, and an arch behind him.
    s.block(CUT, [x, FACE + 1.5, 5.4, 3.], FLOOR, FLOOR + 1.3);
    s.seated(CUT, Vec2::new(x, FACE + 1.5), Vec2::Y, FLOOR + 1.3, 4.64);
    let at = Vec3::new(x, FLOOR + 1.3, FACE);
    let line = arch(4.6, 5., true, s.steps(6, 4, 2));
    s.relief(ROCK, at, Vec2::Y, &line, 0.18);
}

/// The cave of the spirits of knowledge: a room with a small Buddha at its back.
fn cave(s: &mut Site) {
    let [a, b] = MOUTH;
    let (x, wide) = (0.5 * (a + b), b - a);
    let deep = 2.;
    s.block(ROCK, [x, FACE - deep - 0.3, wide, 0.6], FLOOR, FLOOR + 3.89);
    s.block(
        CUT,
        [x, FACE - 0.5 * deep, wide, deep],
        FLOOR + 3.84,
        FLOOR + 4.1,
    );
    for side in [-1., 1.] {
        let u = x + side * (0.5 * wide + 0.15);
        s.block(CUT, [u, FACE - 0.5 * deep, 0.3, deep], FLOOR, FLOOR + 3.89);
        let u = x + side * 1.9;
        s.block(CUT, [u, FACE - 0.4, 0.6, 0.6], FLOOR, FLOOR + 3.89);
    }
    s.block(CUT, [x, FACE - 1.2, 2.2, 1.5], FLOOR, FLOOR + 0.9);
    s.seated(CUT, Vec2::new(x, FACE - 1.2), Vec2::Y, FLOOR + 0.9, 1.4);
}

/// Each figure's own house: where it stands along the rock, and how wide.
const HOUSES: [[f32; 2]; 3] = [[-21., 9.], [-0.6, 6.4], [10.6, 16.]];

/// Brick halls with timber roofs that once stood round the figures.
fn houses(s: &mut Site) {
    for [x, wide] in HOUSES {
        let z = FACE + 4.6;
        for side in [-1., 1.] {
            let u = x + side * (0.5 * wide - 0.5);
            s.block(LIME, [u, z, 1., 9.2], FLOOR, FLOOR + 8.);
            let part = 0.5 * (wide - 2.4);
            let u = x + side * (1.2 + 0.5 * part);
            s.block(LIME, [u, z + 4.2, part, 1.], FLOOR, FLOOR + 8.);
        }
        s.block(LIME, [x, z + 4.2, 2.4, 1.], FLOOR + 5.4, FLOOR + 8.);
        s.hip_roof(TILE, [x, z + 0.2, wide + 1.2, 10.6], FLOOR + 7.9, 4.2);
    }
}

/// The feet of their walls.
fn stumps(s: &mut Site) {
    for (i, [x, wide]) in HOUSES.into_iter().enumerate() {
        let z = FACE + 4.6;
        for side in [-1., 1.] {
            let u = x + side * (0.5 * wide - 0.5);
            let h = 1.2 + 0.3 * spread(i);
            s.block(BRICK, [u, z, 1., 9.2], FLOOR, FLOOR + h);
            let part = 0.5 * (wide - 2.4);
            let u = x + side * (1.2 + 0.5 * part);
            s.block(BRICK, [u, z + 4.2, part, 1.], FLOOR, FLOOR + h);
        }
    }
}

/// The steel roof that keeps the rain off.
fn canopy(s: &mut Site) {
    let top = FLOOR + 12.6;
    for i in 0..7 {
        let x = 8.6 * i as f32 - 25.8;
        s.beam(
            STEEL,
            Vec3::new(x, FLOOR, 7.4),
            Vec3::new(x, top - 1.4, 7.4),
            0.16,
        );
        s.beam(
            STEEL,
            Vec3::new(x, FLOOR, -18.4),
            Vec3::new(x, top - 1.6, -18.4),
            0.16,
        );
        s.beam(
            STEEL,
            Vec3::new(x, top - 1.4, 7.4),
            Vec3::new(x, top, -5.),
            0.12,
        );
        s.beam(
            STEEL,
            Vec3::new(x, top - 1.6, -18.4),
            Vec3::new(x, top, -5.),
            0.12,
        );
    }
    for (z0, z1, y0) in [(8.4, -5., top - 1.5), (-19.4, -5., top - 1.7)] {
        let a = Vec3::new(0., y0 + 0.2, z0);
        let b = Vec3::new(0., top + 0.2, z1);
        for k in 0..5 {
            let [p, q] = [0., 1.].map(|t| a.lerp(b, (k as f32 + t) / 5.));
            s.m.collide(
                0.5 * (p + q),
                Vec3::new(56., (p.y - q.y).abs() + 0.2, (p.z - q.z).abs()),
            );
        }
        let part = s.m.part(SHEET);
        for up in [1., -1.] {
            let y = Vec3::Y * 0.06 * up;
            let quad = [
                a - Vec3::X * 28. + y,
                a + Vec3::X * 28. + y,
                b + Vec3::X * 28. + y,
                b - Vec3::X * 28. + y,
            ];
            face(part, &quad, Vec3::Y * up);
        }
    }
}

const STEEL: Colour = [92, 98, 102];
const SHEET: Colour = [150, 158, 150];
