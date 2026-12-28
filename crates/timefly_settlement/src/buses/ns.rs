//! The London General's NS of the 1920s: an open cab beside the bonnet, a roof over the upper
//! deck, and a stair curling up outside the back.
use super::*;

pub const HEIGHT_M: f32 = 4.34;
/// Half its width (m).
pub const SIDE: f32 = 1.09;
const END: f32 = Kind::Ns.build().length_m as f32 / 2.0;

const LOWER: [f32; 2] = [1.42, 2.1];
const DECK_M: f32 = 2.36;
const UPPER: [f32; 2] = [2.95, 3.6];
const FLOOR_M: f32 = 0.42;
/// Where the lower saloon ends, and the upper one (m along the bus).
const FRONT_M: f32 = END - 1.55;
const BACK_M: f32 = -END + 1.2;
const UPPER_FRONT_M: f32 = END - 0.62;
/// The roof's canvas.
const CANVAS: [u8; 3] = [186, 184, 174];

pub(super) fn build(shapes: &mut Shapes) {
    lower_deck(shapes);
    upper_deck(shapes);
    platform(shapes);
    cab(shapes);
    let frame = Frame::of(Kind::Ns, SIDE);
    frame.wheels(shapes, 0.47, RED);
    display::boards(shapes, Kind::Ns);
    let middle = (frame.axles[0] - 1.0 + frame.axles[1]) / 2.0;
    display::owner(shapes, "GENERAL", [middle, 1.12, SIDE], 0.066);
}

fn lower_deck(shapes: &mut Shapes) {
    let (f, b, s) = (FRONT_M, -BACK_M, SIDE);
    hull(
        shapes.fixed(RED),
        &[
            level(FLOOR_M, f, b, s - 0.06, 0.03),
            level(0.8, f, b, s, 0.03),
            level(LOWER[0], f, b, s, 0.03),
        ],
    );
    hull(
        shapes.fixed(GLASS),
        &[
            level(LOWER[0], f - 0.02, b - 0.02, s - 0.04, 0.03),
            level(LOWER[1], f - 0.02, b - 0.02, s - 0.04, 0.03),
        ],
    );
    let cream = shapes.fixed(CREAM);
    hull(
        cream,
        &[
            level(LOWER[1], f, b, s - 0.01, 0.03),
            level(DECK_M, f, b, s - 0.01, 0.03),
        ],
    );
    for k in 0..=5 {
        let x = (BACK_M + 0.05).lerp(FRONT_M - 0.05, k as f32 / 5.0);
        for z in [-s + 0.025, s - 0.025] {
            block(cream, [x, 1.76, z], [0.09, 0.68, 0.05]);
        }
    }
}

fn upper_deck(shapes: &mut Shapes) {
    let (f, b, s) = (UPPER_FRONT_M, -BACK_M, SIDE);
    hull(
        shapes.fixed(RED),
        &[
            level(DECK_M, f + 0.02, b, s, 0.12),
            level(UPPER[0], f, b, s, 0.12),
        ],
    );
    hull(
        shapes.fixed(GLASS),
        &[
            level(UPPER[0], f - 0.03, b - 0.02, s - 0.04, 0.12),
            level(UPPER[1], f - 0.03, b - 0.02, s - 0.04, 0.12),
        ],
    );
    let cream = shapes.fixed(CREAM);
    hull(
        cream,
        &[
            level(UPPER[1], f, b, s - 0.01, 0.12),
            level(UPPER[1] + 0.18, f, b, s - 0.01, 0.12),
        ],
    );
    for k in 0..=5 {
        let x = (BACK_M + 0.05).lerp(f - 0.15, k as f32 / 5.0);
        for z in [-s + 0.025, s - 0.025] {
            block(cream, [x, 3.27, z], [0.09, 0.66, 0.05]);
        }
    }
    for z in [-0.34, 0.34, -s + 0.13, s - 0.13] {
        block(cream, [f - 0.03, 3.27, z], [0.08, 0.66, 0.08]);
    }
    hull(
        shapes.fixed(CANVAS),
        &[
            level(UPPER[1] + 0.18, f + 0.06, b + 0.08, s + 0.02, 0.14),
            level(4.05, f + 0.02, b + 0.04, s - 0.08, 0.14),
            level(4.24, f - 0.05, b, s - 0.4, 0.14),
            level(HEIGHT_M, f - 0.2, b - 0.1, s - 0.8, 0.14),
        ],
    );
}

/// The open platform at the back, and the stair from it to the landing above.
fn platform(shapes: &mut Shapes) {
    let s = SIDE;
    let wood = shapes.fixed(WOOD);
    span(
        wood,
        [-END + 0.06, 0.34, -s + 0.04],
        [BACK_M, FLOOR_M, s - 0.04],
    );
    span(
        wood,
        [-END + 0.5, DECK_M - 0.06, -s + 0.06],
        [BACK_M, DECK_M, s - 0.3],
    );
    let red = shapes.fixed(RED);
    // The landing's panel.
    span(
        red,
        [-END + 0.4, DECK_M - 0.1, -s + 0.02],
        [BACK_M, UPPER[0], -s + 0.05],
    );
    span(red, [-END + 0.02, 2.5, -0.5], [-END + 0.06, 3.05, 0.62]);
    let black = shapes.fixed(BLACK);
    span(black, [BACK_M - 0.015, 0.46, -0.6], [BACK_M, 2.06, 0.1]);
    span(black, [BACK_M - 0.015, 2.4, -0.7], [BACK_M, 3.6, 0.0]);
    let pole = [
        Vec3::new(-END + 0.55, FLOOR_M, -s + 0.1),
        Vec3::new(-END + 0.55, DECK_M, -s + 0.1),
    ];
    taper(shapes.fixed(CREAM), pole[0], pole[1], 0.025, 0.025);
    let round = Vec3::new(-END + 0.98, 0.0, 0.0);
    stair(
        shapes,
        Paint::Fixed(RED),
        (round, [0.42, 0.93]),
        [FLOOR_M, DECK_M],
    );
    let tail = shapes.fixed(TAIL);
    block(tail, [-END + 0.07, 0.4, 0.9], [0.05, 0.12, 0.1]);
}

/// A stair curling up round the back of a bus about `round`, between two radii (m), from height
/// `low` on the right to `high` on the left, with a panel outside it.
pub(super) fn stair(
    shapes: &mut Shapes,
    paint: Paint,
    (round, [inner, outer]): (Vec3, [f32; 2]),
    [low, high]: [f32; 2],
) {
    const STEPS: usize = 8;
    // About the bus's back, from its right to its left.
    let [from, to] = [70.0f32, 230.0].map(f32::to_radians);
    let at = |t: f32, r: f32, y: f32| {
        let (sin, cos) = from.lerp(to, t).sin_cos();
        round + Vec3::new(cos * r, y, sin * r)
    };
    for k in 0..STEPS {
        let [a, b] = [k, k + 1].map(|k| k as f32 / STEPS as f32);
        let y = low.lerp(high, b);
        // Each step's top, its foot and its edge.
        let top = [
            at(a, inner, y),
            at(a, outer, y),
            at(b, outer, y),
            at(b, inner, y),
        ];
        let foot = top.map(|p| p - Vec3::Y * 0.05);
        let wood = shapes.fixed(WOOD);
        let faces = [[0, 1, 2], [0, 2, 3]];
        wood.add(&top, &faces);
        wood.add(&top, &faces.map(|[a, b, c]| [a, c, b]));
        for (p, q) in [(0, 1), (2, 3)] {
            let quad = [foot[p], foot[q], top[q], top[p]];
            wood.add(&quad, &faces);
            wood.add(&quad, &faces.map(|[a, b, c]| [a, c, b]));
        }
        let rise = |t: f32| low.lerp(high, t);
        let panel = [
            at(a, outer, rise(a) - 0.12),
            at(b, outer, rise(b) - 0.12),
            at(b, outer, (rise(b) + 0.8).min(high + 0.6)),
            at(a, outer, (rise(a) + 0.8).min(high + 0.6)),
        ];
        let board = shapes.of(paint);
        board.add(&panel, &faces);
        let inside = panel.map(|p| p.lerp(round.with_y(p.y), 0.02));
        board.add(&inside, &faces.map(|[a, b, c]| [a, c, b]));
    }
}

/// The driver's seat in the open on the right, the bonnet beside it, and the canopy over both.
fn cab(shapes: &mut Shapes) {
    let s = SIDE;
    let red = shapes.fixed(RED);
    span(red, [FRONT_M, 0.5, s - 0.08], [END - 0.42, 1.3, s - 0.02]);
    span(red, [END - 0.46, 0.5, 0.16], [END - 0.4, 1.42, s - 0.02]);
    span(red, [FRONT_M, 0.5, -0.72], [END - 0.14, 1.2, 0.12]);
    span(red, [FRONT_M, 1.2, -0.6], [END - 0.18, 1.3, 0.0]);
    // Its wings.
    for z in [-s + 0.16, s - 0.16] {
        let black = shapes.fixed(BLACK);
        block(black, [END - 0.6, 1.02, z], [1.06, 0.05, 0.3]);
        block(black, [END - 0.06, 0.86, z], [0.05, 0.34, 0.3]);
    }
    let black = shapes.fixed(BLACK);
    span(black, [FRONT_M, 0.9, 0.2], [FRONT_M + 0.4, 1.12, s - 0.1]);
    let wheel = Vec3::new(END - 0.72, 1.5, 0.62);
    taper(black, wheel, wheel + Vec3::new(0.03, 0.03, 0.0), 0.22, 0.22);
    taper(
        black,
        wheel - Vec3::new(-0.3, 0.45, 0.0),
        wheel,
        0.025,
        0.025,
    );
    let grey = shapes.fixed(GREY);
    span(grey, [END - 0.16, 0.5, -0.74], [END - 0.04, 1.38, 0.14]);
    let black = shapes.fixed(BLACK);
    span(black, [END - 0.05, 0.6, -0.66], [END - 0.025, 1.24, 0.06]);
    for z in [-s + 0.18, s - 0.18] {
        let at = Vec3::new(END - 0.14, 1.14, z);
        let tip = at + Vec3::X * 0.13;
        taper(shapes.fixed(GREY), at, tip, 0.12, 0.12);
        taper(shapes.fixed(WHITE), at, tip + Vec3::X * 0.01, 0.1, 0.1);
    }
    block(
        shapes.fixed(WHITE),
        [END - 0.03, 0.42, -0.3],
        [0.03, 0.12, 0.5],
    );
}
