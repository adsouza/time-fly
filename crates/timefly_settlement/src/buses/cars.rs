//! Cars: New York's cabs of every age, and the ones that drive themselves under their lidars.
//!
//! A body is a skin drawn through a few slices across it ([`shapes`]), with a cabin of glass on
//! top, whose pillars and roof are painted. The shapes are close to photographs of a Checker A4
//! and Marathon, a Chevrolet Caprice, a Toyota RAV4 and Sienna, a Jaguar I-Pace and an Ojai van.
use super::display::{Line, SIDES};
use super::*;
use timefly_core::transport::buses::cars::Car;

mod lidar;
mod model_k;
mod shapes;

pub use lidar::{Spinner, TURNS_A_SECOND, spinner};
use shapes::{Shape, Slice, shape};

/// Today's cab yellow, and the older one.
const CAB: [u8; 3] = [247, 184, 20];
const OLD_CAB: [u8; 3] = [240, 178, 28];
const CHROME: [u8; 3] = [196, 200, 204];
const TYRE: [u8; 3] = [38, 39, 42];
const LAMP: [u8; 3] = [244, 244, 236];
const GLOW: [u8; 3] = [255, 238, 178];
const INDICATOR: [u8; 3] = [236, 132, 30];

/// A paint lies this far (m) over the skin, and one on top of that so much further.
const COAT_M: f32 = 0.007;
/// The skin at a share of the way up from its foot to its top edge: how far out it is, as a
/// share of its widest.
const SECTION: [[f32; 2]; 5] = [
    [0.0, 0.86],
    [0.12, 0.97],
    [0.55, 1.0],
    [0.88, 0.95],
    [1.0, 0.82],
];
/// How much higher (m) its middle is than that edge.
const CROWN_M: f32 = 0.03;

impl Slice {
    /// Its outline, from the foot of one side over the top to that of the other.
    fn ring(&self) -> [Vec3; 11] {
        let side = |[up, out]: [f32; 2], z: f32| {
            let y = self.low + (self.top - self.low) * up;
            Vec3::new(self.x, y, self.half * out * z)
        };
        std::array::from_fn(|k| match k {
            0..5 => side(SECTION[k], 1.0),
            5 => Vec3::new(self.x, self.top + CROWN_M, 0.0),
            _ => side(SECTION[10 - k], -1.0),
        })
    }
}

impl Shape {
    /// The skin's slice `x` m along the car.
    fn slice(&self, x: f32) -> Slice {
        let next = self.slices.partition_point(|s| s.x > x);
        let next = next.clamp(1, self.slices.len() - 1);
        let (a, b) = (self.slices[next - 1], self.slices[next]);
        let t = ((x - a.x) / (b.x - a.x)).clamp(0.0, 1.0);
        let mix = |a: f32, b: f32| a + (b - a) * t;
        Slice {
            x,
            low: mix(a.low, b.low),
            top: mix(a.top, b.top),
            half: mix(a.half, b.half),
        }
    }

    /// How far out (m) the skin is, `x` m along and `y` m up.
    fn out(&self, x: f32, y: f32) -> f32 {
        let slice = self.slice(x);
        let up = ((y - slice.low) / (slice.top - slice.low)).clamp(0.0, 1.0);
        let k = SECTION.partition_point(|s| s[0] < up).clamp(1, 4);
        let ([y0, z0], [y1, z1]) = (SECTION[k - 1], SECTION[k]);
        slice.half * (z0 + (z1 - z0) * (up - y0) / (y1 - y0))
    }

    /// Paints both sides from `x[0]` to `x[1]` along and between two heights, `coat` coats deep.
    fn patch(&self, b: &mut Builder, coat: u8, x: [f32; 2], y: [f32; 2]) {
        let cells = |d: f32, size: f32| (d.abs() / size).ceil().max(1.0) as usize;
        let (rows, cols) = (cells(y[1] - y[0], 0.1), cells(x[1] - x[0], 0.25));
        let off = COAT_M * f32::from(coat);
        for z in [1.0, -1.0] {
            b.sheet(rows, cols, |t, s| {
                // Turned about, so that both look outward.
                let t = if z < 0.0 { t } else { 1.0 - t };
                let (x, y) = (x[0] + (x[1] - x[0]) * t, y[0] + (y[1] - y[0]) * s);
                Vec3::new(x, y, z * (self.out(x, y) + off))
            });
        }
    }

    /// Writes `text` on both sides, its middle at `[x, y]`.
    fn write(&self, b: &mut Builder, text: &str, [x, y]: [f32; 2], dot: f32) {
        for out in SIDES {
            let at = Vec3::new(x, y + 2.5 * dot, 0.0) + out * (self.out(x, y) + 3.0 * COAT_M);
            Line { at, out, dot }.write(b, text, 1.0);
        }
    }

    /// The point of the cabin's side `u` of the way from its front to its back and `v` up, `off`
    /// m out of it.
    fn cabin(&self, [u, v]: [f32; 2], side: f32, off: f32) -> Vec3 {
        let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;
        let [foot, roof] = self.glass;
        let along = |l: Level| mix(l.front - l.cut, l.cut - l.back, u);
        let x = mix(along(foot), along(roof), v);
        let out = mix(foot.side, roof.side, v) + off;
        Vec3::new(x, mix(foot.y, roof.y, v), side * out)
    }
}

/// The body's skin, painted `paint`.
fn skin(shapes: &mut Shapes, paint: Paint, slices: &[Slice]) {
    let b = shapes.of(paint);
    for pair in slices.windows(2) {
        let (front, back) = (pair[0].ring(), pair[1].ring());
        for k in 0..11 {
            let j = (k + 1) % 11;
            let corners = [front[k], back[k], back[j], front[j]];
            b.add(&corners, &[[0, 2, 1], [0, 3, 2]]);
        }
    }
    let fan: Vec<[usize; 3]> = (1..10).map(|k| [0, k + 1, k]).collect();
    let turned: Vec<[usize; 3]> = fan.iter().map(|&[a, b, c]| [a, c, b]).collect();
    b.add(&slices[0].ring(), &fan);
    b.add(&slices[slices.len() - 1].ring(), &turned);
}

/// The cabin: glass all round, with painted corners, pillars and roof.
fn cabin(shapes: &mut Shapes, shape: &Shape, paint: Paint) {
    let [foot, roof] = shape.glass;
    let (low, high) = (foot.ring(), roof.ring());
    for k in 0..8 {
        let j = (k + 1) % 8;
        let paint = if k % 2 == 1 {
            paint
        } else {
            Paint::Fixed(GLASS)
        };
        let corners = [low[k], high[k], high[j], low[j]];
        shapes.of(paint).add(&corners, &[[0, 1, 2], [0, 2, 3]]);
    }
    let b = shapes.of(paint);
    for &[from, to] in shape.pillars {
        for side in [1.0, -1.0] {
            let at = |u: f32, v: f32| shape.cabin([u, v], side, COAT_M);
            let mut corners = [at(from, 0.0), at(from, 1.0), at(to, 1.0), at(to, 0.0)];
            if side > 0.0 {
                corners.reverse();
            }
            b.add(&corners, &[[0, 2, 1], [0, 3, 2]]);
        }
    }
    let up = |y: f32, by: f32| Level {
        y,
        front: roof.front + by,
        back: roof.back + by,
        side: roof.side + by,
        cut: roof.cut + 0.04,
    };
    let rise = shape.top - roof.y;
    hull(
        b,
        &[
            up(roof.y - 0.03, 0.02),
            up(roof.y + rise * 0.45, -0.01),
            up(roof.y + rise * 0.85, -0.12),
            up(shape.top, -0.3),
        ],
    );
}

/// Its wheels in dark arches, with hubs painted `hub`.
fn wheels(shapes: &mut Shapes, car: Car, shape: &Shape, hub: [u8; 3]) {
    let radius = shape.wheel;
    for x in Frame::of(Kind::Car(car), 0.0).axles {
        for side in SIDES {
            let out = |m: f32| side.z * (shape.slice(x).half + m);
            disc(
                shapes.fixed(BLACK),
                x,
                radius + 0.04,
                out(0.004),
                radius + 0.035,
                0.2,
            );
            disc(shapes.fixed(TYRE), x, radius, out(0.014), radius, 0.24);
            disc(shapes.fixed(hub), x, radius, out(0.022), radius * 0.68, 0.1);
            disc(
                shapes.fixed(BLACK),
                x,
                radius,
                out(0.026),
                radius * 0.16,
                0.1,
            );
        }
    }
}

/// The bumpers, lamps, mirrors and the seams of the doors.
fn trimmings(shapes: &mut Shapes, shape: &Shape, bumper: [u8; 3]) {
    let (nose, tail) = (shape.slices[0], shape.slices[shape.slices.len() - 1]);
    let wide = 2.0 * nose.half;
    let [front, back] = shape.bumpers;
    let bar = shapes.fixed(bumper);
    block(bar, [nose.x - 0.05, front, 0.0], [0.16, 0.14, wide + 0.1]);
    block(bar, [tail.x + 0.05, back, 0.0], [0.16, 0.14, wide + 0.1]);
    let [lamps, tails] = shape.lamps;
    for z in [-1.0, 1.0] {
        let [y, tall, broad] = lamps;
        let at = [nose.x - 0.05, y, z * (nose.half - broad / 2.0 + 0.02)];
        block(shapes.fixed(LAMP), at, [0.14, tall, broad]);
        let [y, tall, broad] = tails;
        let at = [tail.x + 0.05, y, z * (tail.half - broad / 2.0 + 0.02)];
        block(shapes.fixed(TAIL), at, [0.14, tall, broad]);
    }
    let front = Canvas::new([nose.x, 0.0, 0.0], Vec3::X);
    let [y, tall, broad] = shape.grille;
    front.panel(shapes.fixed(BLACK), 1, [0.0, y], [broad, tall]);
    let plate = |shapes: &mut Shapes, x: f32, y: f32, out: Vec3| {
        let c = Canvas::new([x, y, 0.0], out);
        c.panel(shapes.fixed(WHITE), 2, [0.0, 0.0], [0.32, 0.15]);
    };
    plate(shapes, nose.x + 0.03, shape.bumpers[0], Vec3::X);
    plate(shapes, tail.x - 0.005, shape.bumpers[1] + 0.2, Vec3::NEG_X);
    let dark = shapes.fixed(BLACK);
    let foot = shape.glass[0];
    for &x in shape.seams {
        let slice = shape.slice(x);
        shape.patch(dark, 1, [x + 0.007, x - 0.007], [slice.low + 0.1, foot.y]);
    }
    for z in [-1.0, 1.0] {
        let at = [foot.front - 0.52, foot.y + 0.1, z * (foot.side + 0.13)];
        block(shapes.fixed(BLACK), at, [0.12, 0.14, 0.2]);
    }
}

/// A box on the roof that glows and says `text`, its middle `x` along the car.
fn roof_light(shapes: &mut Shapes, shape: &Shape, x: f32, text: &str) {
    const SIZE: [f32; 3] = [0.17, 0.17, 0.58];
    let y = shape.top + SIZE[1] / 2.0 - 0.01;
    block(shapes.of(Paint::Lit(GLOW)), [x, y, 0.0], SIZE);
    for out in [Vec3::X, Vec3::NEG_X] {
        let dot = 0.022;
        let at = Vec3::new(x, y + 2.5 * dot, 0.0) + out * (SIZE[0] / 2.0 + COAT_M);
        Line { at, out, dot }.write(shapes.fixed(BLACK), text, 1.0);
    }
}

/// The band of black and white checks along a Checker's sides.
fn checks(shapes: &mut Shapes, shape: &Shape, ends: [f32; 2], y: f32) {
    const SQUARE: f32 = 0.075;
    let count = ((ends[0] - ends[1]) / SQUARE) as usize;
    let last = ends[0] - SQUARE * count as f32;
    shape.patch(
        shapes.fixed(WHITE),
        2,
        [ends[0], last],
        [y - SQUARE, y + SQUARE],
    );
    let black = shapes.fixed(BLACK);
    for k in 0..count {
        let x = ends[0] - SQUARE * k as f32;
        let low = if k % 2 == 0 { y } else { y - SQUARE };
        shape.patch(black, 3, [x, x - SQUARE], [low, low + SQUARE]);
    }
}

pub(super) fn build(car: Car, shapes: &mut Shapes) {
    if car == Car::ModelK {
        model_k::build(shapes);
        return;
    }
    let shape = &shape(car);
    let paint = match car {
        Car::CheckerA4 => Paint::Livery,
        Car::Marathon | Car::Caprice => Paint::Fixed(OLD_CAB),
        Car::Robotaxi => Paint::Fixed(lidar::WHITE),
        Car::RobotaxiVan => Paint::Fixed(lidar::PALE_BLUE),
        _ => Paint::Fixed(CAB),
    };
    skin(shapes, paint, shape.slices);
    cabin(shapes, shape, paint);
    let hub = match car {
        Car::Robotaxi | Car::RobotaxiVan | Car::Minivan => [120, 124, 130],
        _ => CHROME,
    };
    wheels(shapes, car, shape, hub);
    let bumper = match car {
        Car::CheckerA4 | Car::Marathon => CHROME,
        Car::Caprice => OLD_CAB,
        _ => BLACK,
    };
    trimmings(shapes, shape, bumper);
    match car {
        Car::CheckerA4 => {
            // The trim's band under the windows, and a grille of chrome bars.
            shape.patch(shapes.of(Paint::Trim), 1, [1.9, -1.75], [0.84, 0.96]);
            bars(shapes, shape, 4);
            shape.write(shapes.fixed(BLACK), "TAXI", [0.62, 0.64], 0.03);
            roof_light(shapes, shape, 0.1, "TAXI");
        }
        Car::Marathon => {
            checks(shapes, shape, [1.98, -2.05], 0.86);
            bars(shapes, shape, 3);
            shape.write(shapes.fixed(BLACK), "TAXI", [0.4, 0.62], 0.026);
            roof_light(shapes, shape, 0.05, "TAXI");
        }
        Car::Caprice => {
            shape.patch(shapes.fixed(BLACK), 1, [2.2, -2.3], [0.52, 0.57]);
            shape.write(shapes.fixed(BLACK), "NYC TAXI", [0.35, 0.72], 0.022);
            roof_light(shapes, shape, -0.25, "4N27");
        }
        Car::Suv | Car::Minivan => {
            // Plastic round the foot of the SUV.
            if car == Car::Suv {
                shape.patch(shapes.fixed(BLACK), 1, [2.1, -2.05], [0.3, 0.42]);
            }
            shape.write(shapes.fixed(BLACK), "NYC TAXI", [0.3, 0.78], 0.026);
            let (x, text) = if car == Car::Suv {
                (-0.4, "7Y82")
            } else {
                (-0.1, "3T45")
            };
            roof_light(shapes, shape, x, text);
        }
        Car::Robotaxi | Car::RobotaxiVan => lidar::build(car, shape, shapes),
        Car::ModelK => {}
    }
}

/// Chrome bars across the grille.
fn bars(shapes: &mut Shapes, shape: &Shape, count: u8) {
    let c = Canvas::new([shape.slices[0].x, 0.0, 0.0], Vec3::X);
    let [y, tall, broad] = shape.grille;
    for k in 0..count {
        let v = y - tall / 2.0 + tall * (f32::from(k) + 0.5) / f32::from(count);
        let size = [broad, tall / f32::from(count) * 0.5];
        c.panel(shapes.fixed(CHROME), 2, [0.0, v], size);
    }
}

/// The body and trim of the older cabs: most were yellow, and none had to be before 1967.
const LIVERIES: [[[u8; 3]; 2]; 5] = [
    [OLD_CAB, [150, 28, 26]],
    [OLD_CAB, BLACK],
    [[126, 30, 34], CREAM],
    [OLD_CAB, [32, 74, 52]],
    [[228, 218, 190], [178, 40, 34]],
];

pub(super) fn livery(car: Car, id: usize) -> [[u8; 3]; 2] {
    match car {
        Car::ModelK | Car::CheckerA4 => LIVERIES[id % LIVERIES.len()],
        _ => [CAB; 2],
    }
}

/// Its height, and half its width (m).
pub(super) fn size(car: Car) -> [f32; 2] {
    if car == Car::ModelK {
        return model_k::SIZE;
    }
    let shape = shape(car);
    let half = shape.slices.iter().map(|s| s.half).fold(0.0, f32::max);
    let over = if car.is_robotaxi() {
        lidar::OVER_ROOF_M
    } else {
        0.16
    };
    [shape.top + over, half]
}
