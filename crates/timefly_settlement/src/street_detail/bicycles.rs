//! Bicycles, as they stand in the racks ([`super::bike_racks`]) and as people ride them
//! ([`crate::cyclists`]), whose wheels and cranks turn.
//!
//! A bicycle stands upright on y = 0, heads +x and has its middle at the origin; its chain is on
//! its right (+z).
use std::collections::HashMap;
use std::f32::consts::TAU;

use bevy_math::{Quat, Vec2, Vec3};
use timefly_core::settlement::city::bike_racks::Bike;
use timefly_geom::Builder;
use timefly_geom::people::{Layers, Surface};

pub(super) const BLACK_STEEL: [u8; 3] = [38, 40, 42];
pub(super) const TYRE: [u8; 3] = [30, 30, 31];
pub(super) const CHROME: [u8; 3] = [188, 192, 196];
pub(super) const LEATHER: [u8; 3] = [92, 58, 38];
pub(super) const BLACK_SEAT: [u8; 3] = [34, 34, 36];
pub(super) const WICKER: [u8; 3] = [168, 128, 80];
pub(super) const BOX_WOOD: [u8; 3] = [178, 138, 92];

/// The paints of bicycles: before the 1950s nearly all black.
pub(crate) const OLD_PAINT: [[u8; 3]; 4] = [[30, 30, 32], [30, 30, 32], [34, 52, 42], [74, 28, 30]];
pub(crate) const PAINT: [[u8; 3]; 10] = [
    [30, 30, 32],
    [30, 30, 32],
    [40, 62, 98],
    [150, 34, 36],
    [44, 86, 62],
    [172, 178, 182],
    [222, 218, 206],
    [62, 146, 150],
    [206, 158, 52],
    [116, 60, 112],
];

/// The parts of a rack or a bicycle, one builder a colour.
#[derive(Default)]
pub(crate) struct Parts(pub(super) HashMap<[u8; 3], Builder>);

impl Parts {
    /// Paints them on someone's clothes, in no particular place but always the same order.
    pub(crate) fn on(&self, layers: &mut Layers) {
        let mut parts: Vec<_> = self.0.iter().collect();
        parts.sort_by_key(|(colour, _)| **colour);
        for (colour, builder) in parts {
            let plain = layers.on(Surface::Plain, *colour);
            plain.append_with(builder, |p| p);
        }
    }

    pub(super) fn of(&mut self, colour: [u8; 3]) -> &mut Builder {
        self.0.entry(colour).or_default()
    }

    /// Adds `other`, turned and moved by `f`.
    pub(super) fn append(&mut self, other: &Parts, f: impl Fn(Vec3) -> Vec3) {
        for (colour, builder) in &other.0 {
            self.of(*colour).append_with(builder, &f);
        }
    }
}

/// A thin square tube through `points`, open at its ends: bicycles are too small to need
/// round ones.
pub(super) fn tube(b: &mut Builder, points: &[Vec3], radius: f32) {
    for pair in points.windows(2) {
        let axis = (pair[1] - pair[0]).normalize_or(Vec3::Y);
        let (u, v) = axis.any_orthonormal_pair();
        let corners = [u, v, -u, -v].map(|c| c * radius);
        let p: Vec<Vec3> = pair
            .iter()
            .flat_map(|&end| corners.map(|c| end + c))
            .collect();
        let sides: Vec<[usize; 3]> = (0..4)
            .flat_map(|i| {
                let j = (i + 1) % 4;
                [[i, j, j + 4], [i, j + 4, i + 4]]
            })
            .collect();
        b.add(&p, &sides);
    }
}

/// A circle of `radius` in the xy plane round `centre`, closed, in `n` steps.
pub(super) fn circle(centre: Vec3, radius: f32, n: usize) -> Vec<Vec3> {
    (0..=n)
        .map(|i| centre + Vec2::from_angle(TAU * i as f32 / n as f32).extend(0.0) * radius)
        .collect()
}

/// A wheel of `radius` about its `hub`, its tyre `tyre` m thick to either side.
fn wheel(parts: &mut Parts, hub: Vec3, radius: f32, tyre: f32) {
    tube(
        parts.of(TYRE),
        &circle(hub, radius - tyre, 14),
        tyre * std::f32::consts::SQRT_2,
    );
    let spokes = parts.of(CHROME);
    for i in 0..5 {
        let r = Vec2::from_angle(TAU * i as f32 / 10.0 + 0.2).extend(0.0) * (radius - tyre);
        tube(spokes, &[hub - r, hub + r], 0.003);
    }
    tube(spokes, &[hub - Vec3::Z * 0.05, hub + Vec3::Z * 0.05], 0.018);
}

/// A mudguard over the wheel of `radius` at `x`, from `from` to `to` (turns, 0 ahead, 0.25 up).
fn mudguard(b: &mut Builder, x: f32, radius: f32, (from, to): (f32, f32)) {
    let at = |t: f32, z: f32| {
        let r = Vec2::from_angle(TAU * (from + (to - from) * t)) * (radius + 0.03);
        Vec3::new(x + r.x, radius + r.y, z)
    };
    for flip in [1.0, -1.0] {
        b.sheet(6, 1, |s, t| at(t, (s - 0.5) * 0.055 * flip));
    }
}

/// How a form's frame is shaped.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Shape {
    /// Its wheels' axles (x) and radii, back then front, and its tyres' half thickness.
    axles: [f32; 2],
    pub radii: [f32; 2],
    tyre: f32,
    /// Its handlebars' and saddle's heights (m).
    bars_m: f32,
    pub saddle_m: f32,
    everyday: bool,
}

impl Shape {
    pub fn of(bike: Bike) -> Shape {
        let everyday = Shape {
            axles: [-0.54, 0.54],
            radii: [0.35, 0.35],
            tyre: 0.018,
            bars_m: 1.08,
            saddle_m: 0.93,
            everyday: true,
        };
        match bike {
            Bike::Roadster | Bike::StepThrough => everyday,
            Bike::Racer => Shape {
                axles: [-0.5, 0.5],
                radii: [0.34, 0.34],
                tyre: 0.012,
                bars_m: 0.92,
                saddle_m: 0.96,
                everyday: false,
            },
            Bike::Mountain => Shape {
                axles: [-0.53, 0.55],
                tyre: 0.028,
                bars_m: 1.0,
                saddle_m: 0.92,
                everyday: false,
                ..everyday
            },
            Bike::Cargo => Shape {
                axles: [-1.0, 0.95],
                radii: [0.33, 0.25],
                ..everyday
            },
        }
    }

    /// Its wheels' hubs, back then front.
    pub fn hubs(&self) -> [Vec3; 2] {
        [0, 1].map(|i| Vec3::new(self.axles[i], self.radii[i], 0.0))
    }

    /// Where the pedals turn: ahead of the back wheel by the same reach on every form.
    pub fn cranks(&self) -> Vec3 {
        Vec3::new(self.axles[0] + 0.46, 0.29, 0.0)
    }

    pub fn saddle(&self) -> Vec3 {
        Vec3::new(self.axles[0] + 0.28, self.saddle_m, 0.0)
    }

    /// The steering column's top and bottom.
    fn column(&self) -> [Vec3; 2] {
        let x = self.axles[0] + 0.94;
        [
            Vec3::new(x - 0.03, 0.86, 0.0),
            Vec3::new(x + 0.02, 0.70, 0.0),
        ]
    }
}

/// A `bike` painted `paint`; `basket`: with one on its bars, and `old`: a leather saddle.
pub(super) fn bicycle(bike: Bike, paint: [u8; 3], basket: bool, old: bool) -> Parts {
    let shape = Shape::of(bike);
    let mut parts = still(bike, &shape, paint, (basket, old));
    for (hub, radius) in shape.hubs().into_iter().zip(shape.radii) {
        wheel(&mut parts, hub, radius, shape.tyre);
    }
    let arm = Vec3::new(0.15, -0.07, 0.0);
    cranks(&mut parts, shape.cranks(), arm);
    for foot in pedals(arm) {
        pedal(&mut parts, shape.cranks() + foot);
    }
    parts
}

/// What of a bicycle neither rolls nor turns.
fn still(bike: Bike, shape: &Shape, paint: [u8; 3], (basket, old): (bool, bool)) -> Parts {
    let mut parts = Parts::default();
    frame(&mut parts, bike, shape, paint);
    handlebars(&mut parts, bike, shape);
    chain(&mut parts, shape);
    let saddle = shape.saddle();
    parts.of(if old { LEATHER } else { BLACK_SEAT }).cuboid(
        saddle,
        Vec3::new(0.27, 0.06, if shape.everyday { 0.19 } else { 0.13 }),
        Quat::IDENTITY,
    );
    let post = [shape.cranks().lerp(saddle, 0.78), saddle];
    tube(parts.of(CHROME), &post, 0.012);
    if shape.everyday {
        everyday(&mut parts, shape, paint);
    }
    if basket && shape.everyday && bike != Bike::Cargo {
        let at = shape.column()[0] + Vec3::new(0.22, 0.06, 0.0);
        parts
            .of(WICKER)
            .cuboid(at, Vec3::new(0.26, 0.24, 0.34), Quat::IDENTITY);
        // Its open top.
        let top = Vec3::new(0.22, 0.01, 0.30);
        parts
            .of(LEATHER)
            .cuboid(at + Vec3::Y * 0.12, top, Quat::IDENTITY);
    }
    parts
}

/// A bicycle that someone rides, in the parts that move.
pub(crate) struct Ridden {
    pub still: Parts,
    /// The back wheel and the front one, about their hubs.
    pub wheels: [Parts; 2],
    /// The chainring and cranks about their middle, the right crank ahead (+x).
    pub cranks: Parts,
    /// A pedal, about its middle.
    pub pedal: Parts,
}

impl Ridden {
    /// With `extras`: a basket on its bars, and a leather saddle.
    pub fn new(bike: Bike, shape: &Shape, paint: [u8; 3], extras: (bool, bool)) -> Ridden {
        let part = |draw: &dyn Fn(&mut Parts)| {
            let mut parts = Parts::default();
            draw(&mut parts);
            parts
        };
        Ridden {
            still: still(bike, shape, paint, extras),
            wheels: shape
                .radii
                .map(|r| part(&|p| wheel(p, Vec3::ZERO, r, shape.tyre))),
            cranks: part(&|p| cranks(p, Vec3::ZERO, Vec3::X * CRANK_M)),
            pedal: part(&|p| pedal(p, Vec3::ZERO)),
        }
    }
}

fn frame(parts: &mut Parts, bike: Bike, shape: &Shape, paint: [u8; 3]) {
    let (cranks, saddle, [top, bottom]) = (shape.cranks(), shape.saddle(), shape.column());
    let [back, front] = [0, 1].map(|i| Vec3::new(shape.axles[i], shape.radii[i], 0.0));
    // A point up the seat tube.
    let seat = |up: f32| cranks.lerp(saddle, up);
    let b = parts.of(paint);
    tube(b, &[cranks, seat(0.8)], 0.017);
    tube(b, &[top + (top - bottom) * 0.2, bottom], 0.021);
    match bike {
        Bike::StepThrough | Bike::Cargo => {
            let low = cranks.lerp(bottom, 0.45) + Vec3::Y * 0.1;
            tube(b, &[top, low, seat(0.3)], 0.016);
        }
        Bike::Mountain => tube(b, &[top, seat(0.62)], 0.019),
        _ => tube(b, &[top, seat(0.78)], 0.016),
    }
    tube(b, &[bottom, cranks], 0.019);
    let forked = |z: f32| Vec3::Z * z;
    for z in [-0.05, 0.05] {
        tube(b, &[back + forked(z), cranks + forked(z * 0.6)], 0.010);
        tube(b, &[back + forked(z), seat(0.75)], 0.008);
    }
    if bike == Bike::Cargo {
        cargo_front(parts, bottom, cranks, front, paint);
    } else {
        for z in [-0.05, 0.05] {
            tube(b, &[bottom + forked(z * 0.8), front + forked(z)], 0.011);
        }
    }
}

/// A box between a cargo bicycle's bars and its small front wheel, on a long low tube.
fn cargo_front(parts: &mut Parts, column: Vec3, cranks: Vec3, front: Vec3, paint: [u8; 3]) {
    let b = parts.of(paint);
    let nose = Vec3::new(front.x - 0.08, 0.62, 0.0);
    tube(
        b,
        &[cranks, Vec3::new(front.x - 0.32, 0.27, 0.0), nose],
        0.024,
    );
    tube(b, &[column, Vec3::new(column.x + 0.03, 0.27, 0.0)], 0.018);
    for z in [-0.05, 0.05] {
        tube(b, &[nose + Vec3::Z * z, front + Vec3::Z * z], 0.012);
    }
    // Open at the top: a floor and four sides that lean out.
    let wood = parts.of(BOX_WOOD);
    let (from, to) = (column.x + 0.1, front.x - 0.14);
    let middle = (from + to) * 0.5;
    let half = (to - from) * 0.5;
    wood.cuboid(
        Vec3::new(middle, 0.36, 0.0),
        Vec3::new(half * 1.7, 0.03, 0.46),
        Quat::IDENTITY,
    );
    for side in [-1.0, 1.0] {
        wood.cuboid(
            Vec3::new(middle, 0.55, side * 0.27),
            Vec3::new(half * 1.9, 0.4, 0.025),
            Quat::from_rotation_x(side * 0.18),
        );
        wood.cuboid(
            Vec3::new(middle + side * half * 0.92, 0.55, 0.0),
            Vec3::new(0.025, 0.4, 0.52),
            Quat::from_rotation_z(-side * 0.12),
        );
    }
}

impl Shape {
    /// Where the bars are clamped.
    fn stem(&self) -> Vec3 {
        Vec3::new(self.column()[0].x - 0.01, self.bars_m, 0.0)
    }

    /// The bar on a `side` (-1 left, 1 right), from the stem to its end.
    fn bar(&self, bike: Bike, side: f32) -> Vec<Vec3> {
        let stem = self.stem();
        let at = |x: f32, y: f32, z: f32| stem + Vec3::new(x, y, z * side);
        match bike {
            Bike::Racer => vec![
                at(0.07, 0.0, 0.0),
                at(0.07, 0.0, 0.2),
                at(0.16, -0.02, 0.2),
                at(0.17, -0.11, 0.2),
                at(0.05, -0.14, 0.2),
            ],
            Bike::Mountain => vec![at(0.05, 0.0, 0.0), at(0.03, 0.01, 0.32)],
            _ => vec![
                at(0.04, 0.0, 0.0),
                at(0.04, 0.03, 0.2),
                at(-0.16, 0.02, 0.27),
            ],
        }
    }

    /// Where the hand on a `side` holds on: a racer's on the hoods of its brakes.
    pub fn grip(&self, bike: Bike, side: f32) -> Vec3 {
        let bar = self.bar(bike, side);
        let end = bar.len() - 1;
        let at = if bike == Bike::Racer {
            bar[1].lerp(bar[2], 0.9)
        } else {
            bar[end].lerp(bar[end - 1], 0.25)
        };
        at + Vec3::Y * 0.02
    }
}

fn handlebars(parts: &mut Parts, bike: Bike, shape: &Shape) {
    let stem = shape.stem();
    let metal = parts.of(CHROME);
    tube(metal, &[shape.column()[0], stem], 0.012);
    let mut grips = Vec::new();
    for side in [-1.0, 1.0] {
        let bend = shape.bar(bike, side);
        tube(metal, &bend, 0.011);
        let end = bend[bend.len() - 1];
        grips.push([end.lerp(bend[bend.len() - 2], 0.5), end]);
    }
    for grip in grips {
        tube(parts.of(BLACK_SEAT), &grip, 0.017);
    }
    if bike == Bike::Racer {
        // Its stem reaches forward to the bars.
        tube(parts.of(CHROME), &[stem, stem + Vec3::X * 0.07], 0.012);
    }
}

/// How long (m) a crank is, how far out from the middle, and the chainring's radius.
pub(crate) const CRANK_M: f32 = 0.166;
const CRANK_OUT_M: f32 = 0.09;
const RING_M: f32 = 0.085;
/// How far out (m) a pedal's middle is.
const PEDAL_OUT_M: f32 = 0.14;
/// How far (m) to the right the chain runs.
const CHAIN_M: f32 = 0.06;

/// Where the pedals are, left then right, from the cranks' middle, the right crank along `arm`.
pub(crate) fn pedals(arm: Vec3) -> [Vec3; 2] {
    let out = Vec3::Z * PEDAL_OUT_M;
    [-arm - out, arm + out]
}

/// The chainring and cranks about `at`, the right crank along `arm`.
fn cranks(parts: &mut Parts, at: Vec3, arm: Vec3) {
    let ring = circle(at + Vec3::Z * CHAIN_M, RING_M, 8);
    tube(parts.of(CHROME), &ring, 0.008);
    for (arm, z) in [(arm, CRANK_OUT_M), (-arm, -CRANK_OUT_M)] {
        let hub = at + Vec3::Z * z;
        tube(parts.of(CHROME), &[hub, hub + arm], 0.010);
    }
}

/// A pedal about `middle`.
fn pedal(parts: &mut Parts, middle: Vec3) {
    let size = Vec3::new(0.09, 0.025, 0.09);
    parts.of(TYRE).cuboid(middle, size, Quat::IDENTITY);
}

/// The chain between the chainring and the back wheel.
fn chain(parts: &mut Parts, shape: &Shape) {
    let side = Vec3::Z * CHAIN_M;
    let (at, back) = (shape.cranks() + side, shape.hubs()[0] + side);
    for y in [-0.08, 0.05] {
        let run = [at + Vec3::Y * y, back + Vec3::Y * y * 0.5];
        tube(parts.of(TYRE), &run, 0.006);
    }
}

/// What everyday bicycles carry: mudguards, a carrier over the back wheel, a lamp.
fn everyday(parts: &mut Parts, shape: &Shape, paint: [u8; 3]) {
    let guards = parts.of(paint);
    mudguard(guards, shape.axles[0], shape.radii[0], (0.12, 0.55));
    mudguard(guards, shape.axles[1], shape.radii[1], (0.10, 0.45));
    let deck = 2.0 * shape.radii[0] + 0.07;
    let back = shape.axles[0];
    let metal = parts.of(BLACK_STEEL);
    metal.cuboid(
        Vec3::new(back - 0.06, deck, 0.0),
        Vec3::new(0.36, 0.015, 0.12),
        Quat::IDENTITY,
    );
    for z in [-0.06, 0.06] {
        let foot = Vec3::new(back, shape.radii[0], z);
        tube(metal, &[foot, Vec3::new(back - 0.14, deck, z)], 0.006);
    }
    let lamp = shape.column()[0] + Vec3::new(0.08, 0.02, 0.0);
    parts
        .of(CHROME)
        .cuboid(lamp, Vec3::splat(0.07), Quat::IDENTITY);
}
