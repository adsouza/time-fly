//! The news truck in the wall: Citytv's old "Live Eye", a Chevrolet pickup of the 1970s, which
//! Nigel Stanley made into a sculpture in 1993. Its front wheels turn and its two beacons flash.
//!
//! It is drawn level, with its nose along `+x`, its right side toward `+z` and the middle of its
//! front axle at the origin, and then tipped into its place ([`held`]).
use super::*;
use timefly_landmarks_kit::whirls::{Make, Whirl};

const PAINT: Colour = [224, 226, 224];
const TRIM: Colour = [168, 160, 146];
const PANEL: Colour = [158, 30, 44];
const LENS: Colour = [214, 120, 34];
const LAMP: Colour = [240, 238, 224];
const RUBBLE: Colour = [150, 142, 128];
const DARK_RUBBLE: Colour = [92, 86, 82];

/// Half its breadth, and a front wheel's radius.
const HALF: f32 = 1.;
const WHEEL: f32 = 0.41;
/// The middle of the hole in the wall, as the distance south of the yard's middle and the height.
const HOLE: [f32; 2] = [-18.9, 8.4];
/// Where the front axle hangs.
const AXLE: Vec3 = Vec3::new(14.1, 9.95, -17.2);

/// How it is held: turned from the wall toward the south, its nose in the air.
fn held() -> Quat {
    Quat::from_rotation_y(-0.5) * Quat::from_rotation_z(0.44) * Quat::from_rotation_x(0.06)
}

pub(super) fn burst(s: &mut Site) {
    hole(s);
    let mut own = Site::new(s.lod, None, false);
    body(&mut own);
    if s.near() {
        cab(&mut own);
        dress(&mut own);
        lettering(&mut own);
    }
    s.m.extend_tipped(own.0.m, |p| AXLE + held() * p);
    whirls(s);
    // Boxes along its lean.
    for (x, y, size) in [(0.2, 0.35, 1.8), (-1.2, 0.5, 1.9), (-2.3, 0.7, 1.9)] {
        let at = AXLE + held() * Vec3::new(x, y, 0.);
        s.m.collide(at, Vec3::new(size, 1.4, size));
    }
}

/// What moves: the two front wheels, and the light in each beacon.
fn whirls(s: &mut Site) {
    let tyre = |side: f32| Whirl {
        make: Make::Wheel { radius: WHEEL },
        at: AXLE + held() * Vec3::new(0., 0., side * (HALF - 0.1)),
        // Its face looks out from the truck, so the two turn opposite ways about their own axles.
        held: held() * Quat::from_rotation_y(if side > 0. { 0. } else { PI }),
        turn_s: -1.1 * side,
        starts: 0.,
    };
    let beacon = |side: f32| Whirl {
        make: Make::Beacon { radius: 0.125 },
        at: AXLE + held() * Vec3::new(-1.62, 1.48, side * 0.5),
        held: held(),
        turn_s: 0.9 * side,
        starts: 0.25 * side,
    };
    s.m.whirls
        .extend([tyre(1.), tyre(-1.), beacon(1.), beacon(-1.)]);
}

/// Both sides of the truck: which way each looks.
const SIDES: [f32; 2] = [-1., 1.];

/// A flat patch on a side of the truck through `[x, y]` points, `z` from its middle.
fn flank(s: &mut Site, c: Colour, side: f32, z: f32, at: &[[f32; 2]]) {
    let corners: Vec<Vec3> = at.iter().map(|&[x, y]| Vec3::new(x, y, side * z)).collect();
    face(s.m.part(c), &corners, Vec3::Z * side);
}

/// The nose, the fenders round the wheels, and what goes back into the wall.
fn body(s: &mut Site) {
    const ARCH: f32 = 0.54;
    let n = s.steps(8, 4, 2);
    for side in SIDES {
        flank(
            s,
            PAINT,
            side,
            HALF,
            &[[ARCH, -0.05], [0.95, -0.05], [0.95, 0.62], [ARCH, 0.65]],
        );
        flank(
            s,
            PAINT,
            side,
            HALF,
            &[[-3.4, -0.1], [-ARCH, -0.1], [-ARCH, 0.7], [-3.4, 0.74]],
        );
        for i in 0..n {
            let [a, b] = [i, i + 1].map(|i| {
                let (sin, cos) = (PI * i as f32 / n as f32).sin_cos();
                [ARCH * cos, ARCH * sin - 0.05]
            });
            let top = |x: f32| [x, 0.675 - 0.045 * x];
            flank(s, PAINT, side, HALF, &[a, b, top(b[0]), top(a[0])]);
        }
    }
    let level = |s: &mut Site, c, [x0, x1]: [f32; 2], y: [f32; 2], up: Vec3| {
        let corners = [[x0, -HALF], [x1, -HALF], [x1, HALF], [x0, HALF]].map(|[x, z]| {
            let t = (x - x0) / (x1 - x0);
            Vec3::new(x, y[0] + (y[1] - y[0]) * t, z)
        });
        face(s.m.part(c), &corners, up);
    };
    // The hood, and the dark works under it.
    level(s, PAINT, [-0.95, 0.95], [0.71, 0.62], Vec3::Y);
    level(s, PAINT, [-3.4, -0.95], [0.74, 0.71], Vec3::Y);
    level(s, BLACK, [-3.4, 0.95], [-0.02, 0.1], Vec3::NEG_Y);
    let front = [[-HALF, -0.05], [HALF, -0.05], [HALF, 0.62], [-HALF, 0.62]]
        .map(|[z, y]| Vec3::new(0.95, y, z));
    face(s.m.part(PAINT), &front, Vec3::X);
    let lo = Vec3::new(-3., -0.3, -0.42);
    crate::interiors::deco_box(&mut s.m, BLACK, lo, Vec3::new(0.7, 0.05, 0.42));
}

/// The cab, which draws in toward its roof, with glass all round.
fn cab(s: &mut Site) {
    const ROOF_HALF: f32 = 0.78;
    /// Its outline from the side: the foot and the head of the windscreen, then of its back.
    const OUTLINE: [[f32; 2]; 4] = [[-0.85, 0.7], [-1.3, 1.4], [-2.5, 1.42], [-2.75, 0.72]];
    let half = |y: f32| HALF - 0.02 + (ROOF_HALF - HALF) * (y - 0.7) / 0.7;
    let at = |[x, y]: [f32; 2], side: f32| Vec3::new(x, y, side * half(y));
    let [foot, head, back, tail] = OUTLINE;
    for [a, b] in [[foot, head], [head, back], [back, tail]] {
        let corners = [at(a, -1.), at(b, -1.), at(b, 1.), at(a, 1.)];
        let out = Vec3::new(b[1] - a[1], a[0] - b[0], 0.);
        face(s.m.part(PAINT), &corners, out);
    }
    for side in SIDES {
        let out = Vec3::new(0., 0.3, side);
        let ring = OUTLINE.map(|p| at(p, side));
        face(s.m.part(PAINT), &ring, out);
        // The door's window, and the one behind it.
        for pane in [
            [[-1.08, 0.79], [-1.4, 1.3], [-1.88, 1.31], [-1.88, 0.79]],
            [[-1.98, 0.79], [-1.98, 1.31], [-2.42, 1.32], [-2.6, 0.79]],
        ] {
            let ring = pane.map(|p| at(p, side) + out * 0.012);
            s.skin(GLASS, |s, c| face(s.m.part(c), &ring, out));
        }
    }
    // The windscreen.
    let out = Vec3::new(0.7, 0.45, 0.).normalize();
    let ring = [[-0.92, -0.86], [-0.92, 0.86], [-1.24, 0.72], [-1.24, -0.72]].map(|[x, z]| {
        let t = (-0.85 - x) / 0.45;
        Vec3::new(x, 0.7 + 0.7 * t, z) + out * 0.012
    });
    s.skin(GLASS, |s, c| face(s.m.part(c), &ring, out));
}

/// The grille, lamps and bumper, the axle, the mirrors, the beacons and the horn behind them.
fn dress(s: &mut Site) {
    let boxed = |s: &mut Site, c, lo: [f32; 3], hi: [f32; 3]| {
        crate::interiors::deco_box(&mut s.m, c, lo.into(), hi.into());
    };
    boxed(s, BLACK, [0.94, 0.2, -0.62], [0.975, 0.52, 0.62]);
    for y in [0.3, 0.4] {
        boxed(s, TRIM, [0.97, y, -0.62], [0.985, y + 0.02, 0.62]);
    }
    boxed(s, TRIM, [0.9, -0.12, -1.04], [1.12, 0.1, 1.04]);
    for side in SIDES {
        let z = |a: f32, b: f32| if side > 0. { [a, b] } else { [-b, -a] };
        let [a, b] = z(0.67, 0.93);
        boxed(s, LAMP, [0.94, 0.26, a], [0.98, 0.5, b]);
        let [a, b] = z(HALF, HALF + 0.24);
        boxed(s, PAINT, [-1.22, 0.86, a], [-1.12, 1.14, b]);
        // The beacon's stem and glass, with room between for the light that goes round in it.
        let foot = Vec3::new(-1.62, 1.39, side * 0.5);
        s.rod(BLACK, foot, foot + Vec3::Y * 0.09, 0.1);
        s.roundel(
            LENS,
            [foot.x, foot.z],
            &[(0.11, 1.48), (0.11, 1.6), (0.07, 1.68), (0., 1.71)],
        );
        // A dark line along the side.
        flank(
            s,
            BLACK,
            side,
            HALF + 0.008,
            &[[0.5, 0.58], [0.5, 0.6], [-3., 0.69], [-3., 0.66]],
        );
    }
    s.rod(
        BLACK,
        Vec3::new(0., 0., -0.85),
        Vec3::new(0., 0., 0.85),
        0.05,
    );
    // The horn that sent the pictures home.
    let [a, b] = [Vec3::new(-2.1, 1.72, -0.12), Vec3::new(-2.1, 1.72, 0.34)];
    s.rod(
        BLACK,
        Vec3::new(-2.1, 1.4, 0.1),
        Vec3::new(-2.1, 1.6, 0.1),
        0.06,
    );
    s.rod(PAINT, a, b, 0.24);
}

/// "NEWS" on each door and "LIVE EYE" on the red panel behind it.
fn lettering(s: &mut Site) {
    for side in SIDES {
        flank(
            s,
            PANEL,
            side,
            HALF + 0.01,
            &[[-1.95, 0.06], [-1.95, 0.42], [-3.2, 0.42], [-3.2, 0.06]],
        );
        let mut paint = Site::new(s.lod, None, false);
        for (colour, word, [x, y], size, pitch) in [
            (BLACK, "NEWS", [-1.27, 0.14], [0.17, 0.34], 0.26),
            (PAINT, "LIVE EYE", [-2.57, 0.13], [0.085, 0.21], 0.135),
        ] {
            let stroke = size[0] * 0.17;
            let letters = Lettering {
                colour,
                size,
                pitch,
                stroke,
            };
            letters.paint(&mut paint, word, [x * side, y, HALF + 0.02]);
        }
        // What reads from the left side faces the other way.
        s.m.extend_tipped(paint.0.m, |p| Vec3::new(p.x * side, p.y, p.z * side));
    }
}

/// The broken wall: a dark hole, the masonry thrown out round it, and what has fallen from it.
fn hole(s: &mut Site) {
    let [z, y] = HOLE;
    let wall = QUEEN[1];
    let n = s.steps(17, 11, 7);
    let rim = |k: usize, r: f32| {
        let t = TAU * k as f32 / n as f32;
        let jag = r * (0.82 + 0.3 * hash(k as u32, 3));
        Vec2::new(jag * t.cos() * 1.05, jag * t.sin())
    };
    let patch = |r: f32, off: f32| -> Vec<Vec3> {
        (0..n)
            .map(|k| Vec3::new(wall + off, y + rim(k, r).y, z - rim(k, r).x))
            .collect()
    };
    fan(
        s,
        DARK_RUBBLE,
        Vec3::new(wall + 0.25, y, z),
        &patch(3.5, 0.25),
    );
    fan(s, BLACK, Vec3::new(wall + 0.28, y, z), &patch(2.75, 0.28));
    if !s.near() {
        return;
    }
    // The stones leave the cab and its beacons clear.
    for k in 0..34 {
        let t = TAU * (k as f32 + hash(k, 1)) / 34.;
        let r = 2.2 + 1.1 * hash(k, 2);
        let out = 0.35 + 0.85 * hash(k, 4) * (1.3 - 0.3 * r).max(0.3);
        let at = Vec3::new(wall + out, y + r * t.sin(), z - r * t.cos());
        let size = 0.4 + 0.75 * hash(k, 5);
        let seen = held().inverse() * (at - AXLE);
        let on_the_cab = seen.x > -2.6 && seen.z.abs() < HALF + 0.35 && seen.y > -0.4;
        if !on_the_cab {
            stone(s, k, at, size);
        }
    }
    for (k, (down, along, size)) in [
        (4.0, 0.2, 0.6),
        (4.7, -0.7, 0.4),
        (5.4, 0.4, 0.5),
        (6.6, -0.3, 0.4),
    ]
    .into_iter()
    .enumerate()
    {
        let at = Vec3::new(wall + 0.3, y - down, z - along);
        stone(s, 40 + k as u32, at, size);
    }
}

/// A jagged patch of wall round its middle.
fn fan(s: &mut Site, c: Colour, middle: Vec3, ring: &[Vec3]) {
    let b = s.m.part(c);
    for (k, &p) in ring.iter().enumerate() {
        face(b, &[middle, p, ring[(k + 1) % ring.len()]], Vec3::X);
    }
}

/// A broken block, about `size` across.
fn stone(s: &mut Site, seed: u32, at: Vec3, size: f32) {
    let turn = Quat::from_euler(
        EulerRot::XYZ,
        6. * hash(seed, 6),
        6. * hash(seed, 7),
        6. * hash(seed, 8),
    );
    let colour = if hash(seed, 9) > 0.35 {
        RUBBLE
    } else {
        DARK_RUBBLE
    };
    let half = size / 2. * Vec3::new(1.2, 0.7 + 0.3 * hash(seed, 10), 0.8);
    let corner = |i: u32| {
        let sign = |bit: u32| if i >> bit & 1 == 1 { 1. } else { -1. };
        let chipped = 0.7 + 0.35 * hash(seed * 8 + i, 11);
        at + turn * (half * Vec3::new(sign(0), sign(1), sign(2)) * chipped)
    };
    let b = s.m.part(colour);
    for side in [
        [0, 2, 3, 1],
        [4, 5, 7, 6],
        [0, 1, 5, 4],
        [2, 6, 7, 3],
        [0, 4, 6, 2],
        [1, 3, 7, 5],
    ] {
        let [p, q, r, t] = side.map(corner);
        let out = (p + q + r + t) / 4. - at;
        face(b, &[p, q, r], out);
        face(b, &[p, r, t], out);
    }
}

/// A made-up number from 0 to 1 for `seed`.
fn hash(seed: u32, salt: u32) -> f32 {
    let mut x = seed.wrapping_mul(0x9E37_79B9) ^ salt.wrapping_mul(0x85EB_CA6B);
    x = (x ^ (x >> 15)).wrapping_mul(0x2C1B_3C6D);
    x = (x ^ (x >> 12)).wrapping_mul(0x297A_2D39);
    ((x ^ (x >> 15)) % 1000) as f32 / 999.
}
