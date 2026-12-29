//! Three-wheelers for hire: India's auto rickshaw, Thailand's tuk-tuk, Cambodia's remork, the
//! Philippines' tricycle and Peru's mototaxi, each with its driver. All are open at the sides.
//!
//! The shapes are close to photographs of a Bajaj RE, a Bangkok tuk-tuk, a Phnom Penh remork, a
//! Manila tricycle and a Lima mototaxi.
use super::display::Line;
use super::*;
use std::f32::consts::PI;
use timefly_core::transport::buses::trikes::{Hue, Trike};
use timefly_geom::oval;

const CHROME: [u8; 3] = [196, 200, 204];
const TYRE: [u8; 3] = [38, 39, 42];
const LAMP: [u8; 3] = [244, 244, 236];
const GLOW: [u8; 3] = [255, 238, 178];
const INDICATOR: [u8; 3] = [236, 132, 30];
const SEAT: [u8; 3] = [64, 52, 50];
const ENGINE: [u8; 3] = [92, 94, 98];
const FLOOR: [u8; 3] = [70, 72, 76];

/// Its height, and half its width (m).
pub(super) const fn size(trike: Trike) -> [f32; 2] {
    match trike {
        Trike::Auto => [1.78, 0.65],
        Trike::TukTuk => [1.96, 0.68],
        Trike::Remork => [2.02, 0.72],
        Trike::Tricycle => [1.78, 0.78],
        Trike::Mototaxi => [1.8, 0.62],
    }
}

/// The front and back axles (m along it).
fn axles(trike: Trike) -> [f32; 2] {
    Frame::of(Kind::Trike(trike, Hue::Any), 0.0).axles
}

pub(super) fn build(trike: Trike, shapes: &mut Shapes) {
    match trike {
        Trike::Auto => auto(shapes),
        Trike::TukTuk => tuk_tuk(shapes),
        Trike::Remork => remork(shapes),
        Trike::Tricycle => tricycle(shapes),
        Trike::Mototaxi => mototaxi(shapes),
    }
}

/// A body and hood for each owner's taste.
const TASTES: [[[u8; 3]; 2]; 7] = [
    [[196, 32, 36], [30, 31, 34]],
    [[26, 84, 170], [236, 196, 40]],
    [[28, 134, 72], [30, 31, 34]],
    [[242, 190, 30], [168, 28, 32]],
    [[236, 236, 230], [26, 84, 170]],
    [[222, 92, 28], [38, 60, 110]],
    [[112, 40, 120], [236, 196, 40]],
];

/// The colours of the body and the hood of the one of number `id`.
pub(super) fn livery(hue: Hue, id: usize) -> [[u8; 3]; 2] {
    const GREEN: [u8; 3] = [20, 122, 64];
    match hue {
        Hue::BlackYellow => [BLACK, [244, 190, 28]],
        Hue::GreenYellow => [GREEN, [244, 190, 28]],
        Hue::Yellow => [[246, 196, 30], BLACK],
        Hue::Green => [GREEN, [16, 98, 52]],
        Hue::Orange => [[226, 92, 24], BLACK],
        Hue::Blue => [[34, 104, 190], [28, 84, 158]],
        Hue::BlueWhite => [[36, 92, 176], [236, 236, 230]],
        Hue::Any => TASTES[id % TASTES.len()],
    }
}

/// A wheel at `[x, z]`, `radius` m, `wide` m across.
fn wheel(shapes: &mut Shapes, [x, z]: [f32; 2], radius: f32, wide: f32) {
    for (out, reach, colour) in [(0.0, 1.0, TYRE), (0.006, 0.6, CHROME), (0.012, 0.2, BLACK)] {
        let b = shapes.fixed(colour);
        for side in [-1.0, 1.0] {
            // Two halves, back to back.
            let (face, thick) = (side * (wide / 2.0 + out), wide / 2.0);
            let turned = Turned { b, z };
            turned.half(x, radius, face, radius * reach, thick);
        }
    }
}

/// Draws on a wheel whose middle is not on the car's.
struct Turned<'a> {
    b: &'a mut Builder,
    z: f32,
}

impl Turned<'_> {
    /// Half a wheel, its outer face `face` m from the wheel's middle.
    fn half(self, x: f32, y: f32, face: f32, radius: f32, thick: f32) {
        const SIDES: usize = 18;
        let ring = |z: f32| {
            std::array::from_fn::<Vec3, SIDES, _>(|k| {
                let turn = std::f32::consts::TAU * k as f32 / SIDES as f32 * face.signum();
                Vec3::new(x + radius * turn.cos(), y + radius * turn.sin(), self.z + z)
            })
        };
        let (outer, inner) = (ring(face), ring(face - face.signum() * thick));
        for k in 0..SIDES {
            let j = (k + 1) % SIDES;
            let rim = [inner[k], inner[j], outer[j], outer[k]];
            self.b.add(&rim, &[[0, 1, 2], [0, 2, 3]]);
        }
        let fan: Vec<[usize; 3]> = (1..SIDES - 1).map(|k| [0, k, k + 1]).collect();
        self.b.add(&outer, &fan);
    }
}

/// A round bar.
fn bar(b: &mut Builder, from: [f32; 3], to: [f32; 3], radius: f32) {
    taper(b, from.into(), to.into(), radius, radius);
}

/// The same bar on both sides.
fn bars(b: &mut Builder, from: [f32; 3], to: [f32; 3], radius: f32) {
    for z in [-1.0, 1.0] {
        let on = |[x, y, w]: [f32; 3]| [x, y, w * z];
        bar(b, on(from), on(to), radius);
    }
}

/// A round lamp that looks ahead from `x`, in a chrome ring.
fn headlamp(shapes: &mut Shapes, [x, y, z]: [f32; 3], radius: f32) {
    bar(shapes.fixed(CHROME), [x - 0.1, y, z], [x, y, z], radius);
    bar(
        shapes.fixed(LAMP),
        [x, y, z],
        [x + 0.012, y, z],
        radius * 0.84,
    );
}

/// The lamps at its back, and its number plate.
fn tail(shapes: &mut Shapes, x: f32, y: f32, out: f32) {
    for z in [-out, out] {
        block(shapes.fixed(TAIL), [x, y, z], [0.03, 0.1, 0.07]);
        block(
            shapes.fixed(INDICATOR),
            [x, y + 0.09, z],
            [0.03, 0.06, 0.07],
        );
    }
    block(shapes.fixed(WHITE), [x, y - 0.03, 0.0], [0.02, 0.13, 0.26]);
}

/// A bench across, its cushion's top at `y` and its back leaning at `x`.
fn bench(shapes: &mut Shapes, [x, y]: [f32; 2], wide: f32, colour: [u8; 3]) {
    let b = shapes.fixed(colour);
    span(b, [x, y - 0.13, -wide], [x + 0.46, y, wide]);
    span(b, [x - 0.1, y, -wide], [x + 0.02, y + 0.46, wide]);
}

/// A roof or hood: flat below, and curved above. `ends` are its front and back (m along it).
fn roof(b: &mut Builder, ends: [f32; 2], side: f32, y: [f32; 2]) {
    let rise = y[1] - y[0];
    let at = |up: f32, by: f32| level(y[0] + rise * up, ends[0] - by, ends[1] + by, side - by, 0.1);
    // `Level` counts the back from the middle backward.
    let at = |up: f32, by: f32| Level {
        back: -(ends[1] + by),
        ..at(up, by)
    };
    hull(
        b,
        &[at(0.0, 0.0), at(0.4, 0.0), at(0.8, 0.07), at(1.0, 0.2)],
    );
}

/// How long the motorcycles of a remork and a tricycle are between their axles, and how far to the
/// right the tricycle's is.
const REMORK_M: f32 = 1.24;
const TRICYCLE_M: f32 = 1.26;
const TRICYCLE_LEFT: f32 = -0.42;
/// How far ahead of its back axle a motorcycle's rider sits.
const SADDLE_M: f32 = 0.32;
/// Where the backs of the passengers' benches are, and how high their cushions.
const AUTO_BENCH: [f32; 2] = [-0.82, 0.74];
const TUK_TUK_BENCH: [f32; 2] = [-1.1, 0.72];
const MOTOTAXI_BENCH: [f32; 2] = [-0.98, 0.76];
/// How high the edge of a roof is.
const AUTO_ROOF_M: f32 = 1.62;
const AUTO_FLOOR_M: f32 = 0.33;
const TUK_TUK_FLOOR_M: f32 = 0.37;

/// Where the driver's hips are.
pub(super) fn seat(trike: Trike) -> Vec3 {
    let [front, _] = axles(trike);
    match trike {
        Trike::Auto => Vec3::new(0.2, 0.57, 0.0),
        Trike::TukTuk => Vec3::new(0.24, 0.66, 0.0),
        Trike::Remork => Vec3::new(front - REMORK_M + SADDLE_M, 0.76, 0.0),
        Trike::Tricycle => Vec3::new(front - TRICYCLE_M + SADDLE_M, 0.76, TRICYCLE_LEFT),
        Trike::Mototaxi => Vec3::new(0.08, 0.77, 0.0),
    }
}

/// Where its passengers' hips are, side by side but for a remork's, who may face each other.
pub(super) fn benches(trike: Trike) -> Vec<Seat> {
    let bench = |[x, y]: [f32; 2], roof: f32, apart: f32| {
        [-apart, apart].map(|z| Seat {
            at: Vec3::new(x + 0.25, y, z),
            yaw: 0.0,
            drop: -0.31,
            room: roof - y,
        })
    };
    match trike {
        Trike::Auto => bench(AUTO_BENCH, AUTO_ROOF_M, 0.27).into(),
        Trike::TukTuk => bench(TUK_TUK_BENCH, 1.62, 0.29).into(),
        Trike::Mototaxi => bench(MOTOTAXI_BENCH, 1.66, 0.26).into(),
        Trike::Remork => {
            let [front, back] = axles(trike);
            let (nose, end) = (front - REMORK_M - 0.5, back - 0.83);
            let seat = |x, yaw, z| Seat {
                at: Vec3::new(x, 0.76, z),
                yaw,
                drop: -0.21,
                room: 1.05,
            };
            vec![
                seat(end + 0.29, 0.0, -0.27),
                seat(end + 0.29, 0.0, 0.27),
                seat(nose - 0.27, PI, 0.27),
                seat(nose - 0.27, PI, -0.27),
            ]
        }
        Trike::Tricycle => vec![Seat {
            at: Vec3::new(-0.5, 0.64, 0.27),
            yaw: 0.0,
            drop: -0.22,
            room: 1.0,
        }],
    }
}

/// The top of the floor under the driver's feet (m), where there is one.
pub(super) fn floor(trike: Trike) -> Option<f32> {
    match trike {
        Trike::Auto => Some(AUTO_FLOOR_M),
        Trike::TukTuk => Some(TUK_TUK_FLOOR_M),
        Trike::Remork | Trike::Tricycle | Trike::Mototaxi => None,
    }
}

fn auto(shapes: &mut Shapes) {
    let [front, back] = axles(Trike::Auto);
    let side = 0.62;
    wheel(shapes, [front, 0.0], 0.21, 0.1);
    for z in [-0.52, 0.52] {
        wheel(shapes, [back, z], 0.21, 0.11);
    }
    // The round nose over the front wheel, down to a mudguard.
    let nose = |y, front, side, cut| Level {
        back: -0.74,
        ..level(y, front, 0.0, side, cut)
    };
    let body = shapes.of(Paint::Livery);
    hull(
        body,
        &[
            nose(0.3, 1.1, 0.5, 0.24),
            nose(0.46, 1.27, 0.58, 0.36),
            nose(0.8, 1.24, 0.62, 0.34),
            nose(0.96, 1.08, 0.62, 0.22),
        ],
    );
    // The tub under the bench, over the engine.
    let tub = |y, back, side| level(y, -0.28, back, side, 0.08);
    hull(
        body,
        &[
            tub(0.3, 1.24, 0.6),
            tub(0.5, 1.3, 0.65),
            tub(0.6, 1.28, 0.64),
            tub(0.64, 1.22, 0.6),
        ],
    );
    span(
        shapes.fixed(FLOOR),
        [-0.4, 0.26, -0.58],
        [0.9, AUTO_FLOOR_M, 0.58],
    );
    span(shapes.fixed(SEAT), [0.02, 0.33, -0.3], [0.42, 0.58, 0.3]);
    bench(shapes, AUTO_BENCH, 0.54, SEAT);
    // The windscreen's frame and glass, leaning back to the hood.
    let (low, high) = ([1.0, 0.95], [0.72, 1.64]);
    let black = shapes.fixed(BLACK);
    bars(
        black,
        [low[0], low[1], 0.57],
        [high[0], high[1], 0.55],
        0.024,
    );
    let glass = |z: f32, [x, y]: [f32; 2]| Vec3::new(x + 0.01, y, z);
    shapes.fixed(GLASS).add(
        &[
            glass(0.56, low),
            glass(-0.56, low),
            glass(-0.54, high),
            glass(0.54, high),
        ],
        &[[0, 1, 2], [0, 2, 3], [0, 2, 1], [0, 3, 2]],
    );
    // The hood comes down behind the bench, round its corners.
    let hood = shapes.of(Paint::Trim);
    roof(hood, [0.8, -1.22], side, [AUTO_ROOF_M, 1.78]);
    span(hood, [-1.22, 0.6, -side], [-1.17, 1.65, side]);
    for z in [-side, side - 0.03] {
        span(hood, [-1.2, 0.6, z], [-0.78, 1.65, z + 0.03]);
    }
    let black = shapes.fixed(BLACK);
    span(black, [-1.235, 1.16, -0.3], [-1.215, 1.42, 0.3]);
    bars(black, [-0.3, 0.6, 0.6], [-0.3, 1.65, 0.6], 0.018);
    bars(black, [0.92, 1.02, 0.3], [0.62, 0.9, 0.24], 0.018);
    bars(black, [0.92, 1.02, 0.3], [0.86, 1.02, 0.0], 0.018);
    bars(
        shapes.fixed(CHROME),
        [1.0, 1.12, 0.58],
        [1.04, 1.2, 0.72],
        0.012,
    );
    for z in [-0.76, 0.76] {
        oval(
            shapes.fixed(BLACK),
            Vec3::new(1.04, 1.22, z),
            Vec3::new(0.02, 0.07, 0.05),
        );
        oval(
            shapes.fixed(INDICATOR),
            Vec3::new(1.12, 0.78, z * 0.62),
            Vec3::splat(0.045),
        );
    }
    headlamp(shapes, [1.29, 0.68, 0.0], 0.085);
    block(shapes.fixed(WHITE), [1.27, 0.5, 0.0], [0.02, 0.09, 0.3]);
    tail(shapes, -1.305, 0.62, 0.5);
}

fn tuk_tuk(shapes: &mut Shapes) {
    let [front, back] = axles(Trike::TukTuk);
    let end = front + 0.35;
    wheel(shapes, [front, 0.0], 0.23, 0.11);
    for z in [-0.55, 0.55] {
        wheel(shapes, [back, z], 0.25, 0.14);
    }
    // The nose: a narrow shield over the wheel, wider up to the windscreen.
    let nose = |y, front, back: f32, side, cut| Level {
        back: -back,
        ..level(y, front, 0.0, side, cut)
    };
    let body = shapes.of(Paint::Livery);
    hull(
        body,
        &[
            nose(0.4, end - 0.12, 0.78, 0.3, 0.14),
            nose(0.62, end - 0.04, 0.76, 0.42, 0.2),
            nose(0.98, end - 0.22, 0.74, 0.54, 0.16),
        ],
    );
    oval(body, Vec3::new(front, 0.4, 0.0), Vec3::new(0.3, 0.12, 0.09));
    // The tub, with a band along it and rails over it.
    let tub = |y, back, side| level(y, -0.56, back, side, 0.05);
    hull(
        body,
        &[
            tub(0.34, 1.32, 0.62),
            tub(0.6, 1.4, 0.67),
            tub(0.64, 1.4, 0.67),
        ],
    );
    for z in [-0.67, 0.63] {
        span(body, [-0.6, 0.34, z], [-0.05, 0.64, z + 0.04]);
    }
    let trim = shapes.of(Paint::Trim);
    for z in [-0.675, 0.665] {
        span(trim, [-1.3, 0.5, z], [-0.12, 0.6, z + 0.01]);
    }
    span(
        shapes.fixed(FLOOR),
        [-0.6, 0.3, -0.63],
        [0.84, TUK_TUK_FLOOR_M, 0.63],
    );
    span(shapes.fixed(SEAT), [0.05, 0.37, -0.32], [0.46, 0.66, 0.32]);
    bench(shapes, TUK_TUK_BENCH, 0.58, [176, 30, 40]);
    let chrome = shapes.fixed(CHROME);
    bars(chrome, [0.96, 0.97, 0.5], [0.74, 1.62, 0.56], 0.022);
    bars(chrome, [-0.12, 0.6, 0.63], [-0.12, 1.62, 0.6], 0.02);
    bars(chrome, [-1.32, 0.6, 0.62], [-1.32, 1.62, 0.6], 0.02);
    bars(chrome, [-1.32, 1.0, 0.63], [-0.12, 1.0, 0.63], 0.016);
    bar(chrome, [-1.36, 1.2, -0.6], [-1.36, 1.2, 0.6], 0.016);
    bar(chrome, [0.8, 1.08, -0.4], [0.8, 1.08, 0.4], 0.018);
    let glass = |z: f32, [x, y]: [f32; 2]| Vec3::new(x, y, z);
    let (low, high) = ([0.96, 1.0], [0.76, 1.58]);
    shapes.fixed(GLASS).add(
        &[
            glass(0.48, low),
            glass(-0.48, low),
            glass(-0.53, high),
            glass(0.53, high),
        ],
        &[[0, 1, 2], [0, 2, 3], [0, 2, 1], [0, 3, 2]],
    );
    roof(shapes.of(Paint::Livery), [0.92, -1.45], 0.67, [1.62, 1.78]);
    let trim = shapes.of(Paint::Trim);
    for z in [-0.678, 0.67] {
        span(trim, [-1.35, 1.56, z], [0.82, 1.63, z + 0.008]);
    }
    // Its sign, lit.
    block(
        shapes.of(Paint::Lit(GLOW)),
        [0.55, 1.87, 0.0],
        [0.13, 0.18, 0.6],
    );
    for out in [Vec3::X, Vec3::NEG_X] {
        let dot = 0.024;
        let at = Vec3::new(0.55, 1.87 + 2.5 * dot, 0.0) + out * 0.072;
        Line { at, out, dot }.write(shapes.fixed([176, 24, 30]), "TAXI", 1.0);
    }
    headlamp(shapes, [end - 0.06, 0.78, 0.0], 0.1);
    for z in [-0.3, 0.3] {
        headlamp(shapes, [end - 0.14, 0.74, z], 0.05);
    }
    tail(shapes, -1.41, 0.62, 0.52);
}

/// A motorcycle whose axles are at `axles`, `z` m to the right, ridden by its driver.
fn motorcycle(shapes: &mut Shapes, axles: [f32; 2], z: f32) {
    let [front, back] = axles;
    const WHEEL: f32 = 0.29;
    let v = |x: f32, y: f32| [x, y, z];
    for x in [front, back] {
        wheel(shapes, [x, z], WHEEL, 0.08);
    }
    let (head, seat) = (front - 0.3, back + SADDLE_M);
    let chrome = shapes.fixed(CHROME);
    for side in [-0.07, 0.07] {
        bar(
            chrome,
            [front, WHEEL, z + side],
            [head, 0.94, z + side],
            0.018,
        );
    }
    bar(chrome, [head - 0.1, 1.0, z - 0.32], [head, 0.98, z], 0.013);
    bar(chrome, [head - 0.1, 1.0, z + 0.32], [head, 0.98, z], 0.013);
    bar(
        chrome,
        [seat + 0.1, 0.26, z + 0.13],
        [back - 0.25, 0.3, z + 0.13],
        0.035,
    );
    let engine = Vec3::new((front + back) / 2.0, 0.4, z);
    oval(shapes.fixed(ENGINE), engine, Vec3::new(0.2, 0.17, 0.12));
    let black = shapes.fixed(BLACK);
    bar(black, v(head, 0.86), v(engine.x, 0.36), 0.028);
    bar(black, v(engine.x, 0.36), v(back, WHEEL), 0.03);
    bar(black, v(seat - 0.2, 0.68), v(back, WHEEL), 0.022);
    oval(
        black,
        Vec3::new(seat - 0.03, 0.72, z),
        Vec3::new(0.34, 0.06, 0.12),
    );
    let paint = shapes.of(Paint::Livery);
    oval(
        paint,
        Vec3::new(seat + 0.38, 0.76, z),
        Vec3::new(0.21, 0.12, 0.12),
    );
    oval(
        paint,
        Vec3::new(front, 0.58, z),
        Vec3::new(0.2, 0.045, 0.06),
    );
    headlamp(shapes, [head + 0.14, 0.9, z], 0.085);
}

fn remork(shapes: &mut Shapes) {
    let [front, back] = axles(Trike::Remork);
    let motorcycle_back = front - REMORK_M;
    motorcycle(shapes, [front, motorcycle_back], 0.0);
    // The carriage: a tub open at its sides, with two benches face to face.
    let (nose, end) = (motorcycle_back - 0.5, back - 0.83);
    for z in [-0.6, 0.6] {
        wheel(shapes, [back, z], 0.27, 0.1);
    }
    let black = shapes.fixed(BLACK);
    bar(
        black,
        [motorcycle_back + 0.1, 0.72, 0.0],
        [nose - 0.1, 0.46, 0.0],
        0.03,
    );
    span(shapes.fixed(FLOOR), [end, 0.4, -0.52], [nose, 0.47, 0.52]);
    let body = shapes.of(Paint::Livery);
    let panel = |b: &mut Builder, x: f32| span(b, [x, 0.42, -0.6], [x + 0.05, 1.0, 0.6]);
    panel(body, end);
    panel(body, nose - 0.05);
    for z in [-0.62, 0.57] {
        // Low at the middle, where one steps in.
        span(body, [end, 0.42, z], [end + 0.55, 0.9, z + 0.05]);
        span(body, [nose - 0.5, 0.42, z], [nose, 0.9, z + 0.05]);
    }
    let trim = shapes.of(Paint::Trim);
    for z in [-0.632, 0.62] {
        span(trim, [end, 0.72, z], [end + 0.55, 0.78, z + 0.012]);
        span(trim, [nose - 0.5, 0.72, z], [nose, 0.78, z + 0.012]);
    }
    let cushion = shapes.fixed([176, 40, 44]);
    span(cushion, [end + 0.05, 0.62, -0.55], [end + 0.47, 0.76, 0.55]);
    span(
        cushion,
        [nose - 0.42, 0.62, -0.55],
        [nose - 0.05, 0.76, 0.55],
    );
    span(cushion, [end + 0.05, 0.76, -0.55], [end + 0.12, 1.16, 0.55]);
    // Turned posts, and a roof that curves up over the way in.
    let posts = shapes.of(Paint::Trim);
    for x in [end + 0.04, nose - 0.04] {
        bars(posts, [x, 0.9, 0.6], [x, 1.84, 0.6], 0.022);
    }
    let roofing = shapes.of(Paint::Livery);
    roof(roofing, [nose + 0.12, end - 0.08], 0.7, [1.82, 2.02]);
    let fringe = shapes.of(Paint::Trim);
    for z in [-0.71, 0.70] {
        span(fringe, [end - 0.02, 1.75, z], [nose + 0.06, 1.83, z + 0.01]);
    }
    tail(shapes, end - 0.012, 0.6, 0.46);
}

fn tricycle(shapes: &mut Shapes) {
    let [front, back] = axles(Trike::Tricycle);
    // The motorcycle on the left, and the sidecar's wheel beside its back one.
    let (left, right) = (TRICYCLE_LEFT, 0.66);
    motorcycle(shapes, [front, front - TRICYCLE_M], left);
    wheel(shapes, [back + 0.22, right], 0.27, 0.08);
    let body = shapes.of(Paint::Livery);
    let tub = |y, front, back, cut| Level {
        side: 0.4,
        ..level(y, front, back, 0.0, cut)
    };
    // The sidecar: a bullet nose, and a tub about a bench.
    let mut car = Builder::default();
    hull(
        &mut car,
        &[
            tub(0.3, 0.62, 0.72, 0.1),
            tub(0.5, 0.84, 0.84, 0.18),
            tub(0.78, 0.76, 0.86, 0.16),
            tub(0.84, 0.66, 0.86, 0.12),
        ],
    );
    for face in car.faces() {
        body.add(&face.map(|p| p + Vec3::Z * 0.27), &[[0, 1, 2]]);
    }
    let trim = shapes.of(Paint::Trim);
    span(trim, [-0.8, 0.56, 0.665], [0.6, 0.66, 0.68]);
    // Its passenger is down in it.
    span(shapes.fixed(BLACK), [-0.74, 0.83, -0.04], [0.2, 0.85, 0.58]);
    let seat = shapes.fixed([158, 34, 38]);
    span(seat, [-0.84, 0.9, -0.06], [-0.72, 1.36, 0.6]);
    // One roof over both, on posts, with a windscreen before the passenger.
    let chrome = shapes.fixed(CHROME);
    for z in [-0.08, 0.62] {
        bar(chrome, [0.66, 0.82, z], [0.5, 1.64, z], 0.018);
        bar(chrome, [-0.84, 0.86, z], [-0.84, 1.64, z], 0.018);
    }
    bar(chrome, [-0.84, 0.72, -0.62], [-0.84, 1.64, -0.66], 0.016);
    bar(chrome, [0.6, 0.98, -0.62], [0.46, 1.64, -0.66], 0.016);
    let glass = |z: f32, [x, y]: [f32; 2]| Vec3::new(x + 0.02, y, z);
    let (low, high) = ([0.66, 0.84], [0.52, 1.56]);
    shapes.fixed(GLASS).add(
        &[
            glass(0.61, low),
            glass(-0.07, low),
            glass(-0.07, high),
            glass(0.61, high),
        ],
        &[[0, 1, 2], [0, 2, 3], [0, 2, 1], [0, 3, 2]],
    );
    let top = shapes.of(Paint::Livery);
    roof(top, [0.7, -0.98], 0.75, [1.64, 1.78]);
    let fringe = shapes.of(Paint::Trim);
    for z in [-0.76, 0.75] {
        span(fringe, [-0.88, 1.58, z], [0.6, 1.65, z + 0.01]);
    }
    headlamp(shapes, [0.86, 0.6, 0.27], 0.06);
    let tail = Vec3::new(-0.875, 0.6, 0.0);
    for z in [0.0, 0.54] {
        block(shapes.fixed(TAIL), [tail.x, tail.y, z], [0.03, 0.1, 0.07]);
    }
}

fn mototaxi(shapes: &mut Shapes) {
    let [front, back] = axles(Trike::Mototaxi);
    // The motorcycle's own back wheel gave way to an axle with two.
    let wheels = [front, back];
    for z in [-0.52, 0.52] {
        wheel(shapes, [back, z], 0.26, 0.1);
    }
    motorcycle_front(shapes, wheels);
    // The cabin: a tub, a bench and a hood that reaches out over the driver.
    let body = shapes.of(Paint::Livery);
    let tub = |y, back, side| level(y, -0.32, back, side, 0.06);
    hull(
        body,
        &[
            tub(0.36, 1.2, 0.56),
            tub(0.54, 1.3, 0.61),
            tub(0.66, 1.3, 0.61),
        ],
    );
    span(
        shapes.fixed(FLOOR),
        [-0.5, 0.32, -0.54],
        [-0.05, 0.38, 0.54],
    );
    bench(shapes, MOTOTAXI_BENCH, 0.52, SEAT);
    let hood = shapes.of(Paint::Trim);
    roof(hood, [0.78, -1.32], 0.61, [1.66, 1.8]);
    span(hood, [-1.31, 0.64, -0.6], [-1.27, 1.68, 0.6]);
    for z in [-0.6, 0.57] {
        span(hood, [-1.29, 0.64, z], [-0.92, 1.68, z + 0.03]);
    }
    let black = shapes.fixed(BLACK);
    span(black, [-1.325, 1.2, -0.28], [-1.305, 1.46, 0.28]);
    bars(black, [-0.34, 0.84, 0.58], [-0.34, 1.68, 0.58], 0.018);
    bars(black, [0.86, 0.92, 0.4], [0.68, 1.68, 0.52], 0.018);
    let glass = |z: f32, [x, y]: [f32; 2]| Vec3::new(x + 0.02, y, z);
    let (low, high) = ([0.86, 0.96], [0.7, 1.62]);
    shapes.fixed(GLASS).add(
        &[
            glass(0.38, low),
            glass(-0.38, low),
            glass(-0.5, high),
            glass(0.5, high),
        ],
        &[[0, 1, 2], [0, 2, 3], [0, 2, 1], [0, 3, 2]],
    );
    tail(shapes, -1.31, 0.6, 0.46);
}

/// The front half of a motorcycle on `axles`, ridden by its driver.
fn motorcycle_front(shapes: &mut Shapes, [front, back]: [f32; 2]) {
    const WHEEL: f32 = 0.27;
    wheel(shapes, [front, 0.0], WHEEL, 0.09);
    let head = front - 0.26;
    let chrome = shapes.fixed(CHROME);
    for side in [-0.07, 0.07] {
        bar(chrome, [front, WHEEL, side], [head, 0.94, side], 0.018);
    }
    bars(chrome, [head - 0.1, 1.0, 0.32], [head, 0.98, 0.0], 0.013);
    oval(
        shapes.fixed(ENGINE),
        Vec3::new(0.28, 0.42, 0.0),
        Vec3::new(0.2, 0.17, 0.13),
    );
    let black = shapes.fixed(BLACK);
    bar(black, [head, 0.86, 0.0], [0.28, 0.36, 0.0], 0.03);
    bar(black, [0.28, 0.34, 0.0], [back, 0.28, 0.0], 0.035);
    oval(
        black,
        Vec3::new(0.05, 0.72, 0.0),
        Vec3::new(0.3, 0.07, 0.14),
    );
    let paint = shapes.of(Paint::Livery);
    oval(
        paint,
        Vec3::new(0.44, 0.77, 0.0),
        Vec3::new(0.21, 0.12, 0.13),
    );
    oval(
        paint,
        Vec3::new(front, 0.55, 0.0),
        Vec3::new(0.21, 0.045, 0.07),
    );
    headlamp(shapes, [head + 0.14, 0.9, 0.0], 0.085);
}

#[cfg(test)]
mod tests {
    use super::super::tests::points;
    use super::*;

    #[test]
    fn its_driver_sits_under_the_roof_and_three_wheels_touch_the_road() {
        for trike in Trike::ALL {
            let parts = model(Kind::Trike(trike, Hue::Any));
            let tyres = parts.iter().filter(|(p, _)| *p == Paint::Fixed(TYRE));
            let low: Vec<Vec3> = tyres
                .flat_map(|(_, m)| points(m))
                .filter(|p| p.y < 0.01)
                .collect();
            assert!(!low.is_empty(), "{trike:?}");
            // Somewhere ahead, and on both sides behind but for a sidecar's.
            assert!(low.iter().any(|p| p.x > 0.5), "{trike:?}");
            assert!(low.iter().any(|p| p.x < 0.0 && p.z > 0.3), "{trike:?}");
            assert!(low.iter().any(|p| p.x < 0.0 && p.z < -0.3), "{trike:?}");
        }
    }

    #[test]
    fn a_places_colours_are_its_own() {
        let hues = [
            Hue::BlackYellow,
            Hue::GreenYellow,
            Hue::Yellow,
            Hue::Green,
            Hue::Orange,
            Hue::Blue,
            Hue::BlueWhite,
        ];
        let looks: std::collections::HashSet<_> = hues.map(|h| livery(h, 0)).into();
        assert_eq!(looks.len(), hues.len());
        for hue in hues {
            assert_eq!(livery(hue, 0), livery(hue, 1), "{hue:?}");
        }
        assert_ne!(livery(Hue::Any, 0), livery(Hue::Any, 1));
    }
}
