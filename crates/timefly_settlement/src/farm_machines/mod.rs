//! Tractors with a harrow behind them, combine harvesters, and the bales, stooks and haycocks a
//! harvest leaves ([`timefly_core::settlement::farm_work`] says which are where and when).
//!
//! In every model +X is ahead, +Z to the right and y = 0 the ground. A tractor's origin is under
//! its rear axle and a combine's under its front one: the axle that follows the line it drives.
//! Colours are generic ones of the trade, without any maker's name.
use crate::prelude::*;
use bevy_mesh::Mesh;
use std::f32::consts::TAU;
use timefly_geom::{Builder, oval, taper, vertex_colour};

pub mod bales;
mod combine;
mod tractor;

pub use combine::{HEADERS, combine, combine_reach, knife_m, tail_m};
pub use tractor::{TRACTOR_PAINTS, tractor, tractor_reach};

pub(crate) use crate::trucks::{block, loft};

/// Part of a model that turns about an axle as the machine rolls: a pair of wheels, or the reel
/// that bends the crop onto a combine's knife.
pub struct Spinning {
    /// About its axle, which runs along z.
    pub mesh: Mesh,
    pub at: Vec3,
    /// How far (m) the machine goes while it turns by one radian.
    pub radius: f32,
}

/// A machine, in one mesh with its colours in the vertices but for what moves.
pub struct Model {
    pub body: Mesh,
    /// The harrow or the header, which is lifted at the end of a line.
    pub tool: Mesh,
    /// How far (m) it is lifted.
    pub lift: f32,
    pub wheels: Vec<Spinning>,
    /// What turns on the tool, and only while that is down.
    pub reel: Option<Spinning>,
    /// Boxes about its solid parts: middles and half sizes.
    pub solid: Vec<(Vec3, Vec3)>,
    /// How far ahead the other axle is (behind, if negative), and half the way between the
    /// wheels: where the ground is felt.
    pub base: f32,
    pub track: f32,
    /// Its length (m) with its tool.
    pub length: f32,
}

pub(crate) type Colour = [u8; 3];

/// A machine's paint, and its wheels'.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Paint {
    pub body: Colour,
    pub rims: Colour,
}

const BLACK: Colour = [30, 30, 32];
const GLASS: Colour = [44, 56, 66];
const IRON: Colour = [92, 92, 94];
const STEEL: Colour = [168, 170, 172];
const LAMP: Colour = [244, 238, 214];
const TAIL: Colour = [160, 18, 18];
const BEACON: Colour = [236, 128, 20];

/// Whoever drives a machine without a cab.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Driver {
    pub skin: Colour,
    pub shirt: Colour,
    pub trousers: Colour,
    pub hat: Colour,
    /// A straw hat's wide brim, and not a cap's.
    pub brim: bool,
}

impl Driver {
    /// A driver of the country about a present-day `lat`, `lon` (degrees), by a roll in [0, 1).
    pub fn at(lat: f64, lon: f64, roll: f32) -> Driver {
        const SHIRTS: [Colour; 5] = [
            [86, 112, 150],
            [168, 60, 52],
            [214, 206, 188],
            [104, 124, 92],
            [150, 140, 124],
        ];
        let within = |south: f64, north: f64, west: f64, east: f64| {
            (south..north).contains(&lat) && (west..east).contains(&lon)
        };
        let africa = within(-35., 16., -18., 52.);
        let south_asia = within(5., 32., 66., 92.);
        let skin = if africa {
            [92, 62, 44]
        } else if south_asia {
            [138, 96, 68]
        } else if within(-56., 32.5, -118., -34.) || within(12., 42., -18., 66.) {
            [178, 132, 100]
        } else if within(-11., 54., 92., 146.) {
            [206, 164, 128]
        } else {
            [218, 174, 146]
        };
        let hot = lat.abs() < 40.;
        Driver {
            skin,
            shirt: SHIRTS[(roll * SHIRTS.len() as f32) as usize % SHIRTS.len()],
            trousers: [58, 64, 82],
            hat: if hot { [206, 184, 132] } else { [70, 72, 66] },
            brim: hot,
        }
    }
}

/// A model's parts by colour, added as they come.
#[derive(Default)]
pub(crate) struct Parts(Vec<(Colour, Builder)>);

impl Parts {
    pub(crate) fn of(&mut self, colour: Colour) -> &mut Builder {
        let k = match self.0.iter().position(|(c, _)| *c == colour) {
            Some(k) => k,
            None => {
                self.0.push((colour, Builder::default()));
                self.0.len() - 1
            }
        };
        &mut self.0[k].1
    }

    pub(crate) fn block(&mut self, colour: Colour, centre: [f32; 3], size: [f32; 3]) {
        block(self.of(colour), centre, size);
    }

    /// The same on either side: `centre`'s z is the right one's.
    pub(crate) fn pair(&mut self, colour: Colour, [x, y, z]: [f32; 3], size: [f32; 3]) {
        for z in [-z, z] {
            self.block(colour, [x, y, z], size);
        }
    }

    pub(crate) fn bar(&mut self, colour: Colour, a: [f32; 3], b: [f32; 3], radius: f32) {
        taper(self.of(colour), a.into(), b.into(), radius, radius);
    }

    pub(crate) fn body(&mut self, colour: Colour, slices: &[crate::trucks::Slice], cut: f32) {
        loft(self.of(colour), slices, cut);
    }

    /// One mesh, smooth where it is round, its colours in the vertices.
    pub(crate) fn mesh(&self) -> Mesh {
        let mut layers = self.0.iter().filter(|(_, b)| !b.is_empty()).map(|(c, b)| {
            let value = vertex_colour(*c);
            let mesh = b.smooth_mesh();
            let corners = mesh.count_vertices();
            mesh.with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vec![value; corners])
        });
        let mut whole = layers.next().expect("a part");
        for layer in layers {
            whole.merge(&layer).expect("the same attributes");
        }
        whole
    }

    /// The box about everything, as its middle and half size.
    fn bounds(&self) -> (Vec3, Vec3) {
        let points = self.0.iter().flat_map(|(_, b)| b.positions());
        let (low, high) = points.fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(l, h), p| {
            (l.min(*p), h.max(*p))
        });
        ((low + high) / 2., (high - low) / 2.)
    }
}

/// A body turned about the z axis through the `(z, radius)` points of `outline`, which goes
/// round it from its left side over the top to its right one.
fn lathe(b: &mut Builder, outline: &[(f32, f32)], middle: f32, sides: usize) {
    let point = |(z, r): (f32, f32), k: usize| {
        let (s, c) = (TAU * (k % sides) as f32 / sides as f32).sin_cos();
        Vec3::new(r * c, r * s, middle + z)
    };
    for pair in outline.windows(2) {
        for k in 0..sides {
            let corners = [
                point(pair[0], k),
                point(pair[0], k + 1),
                point(pair[1], k + 1),
                point(pair[1], k),
            ];
            b.add(&corners, &[[0, 1, 2], [0, 2, 3]]);
        }
    }
}

/// A pair of wheels.
#[derive(Clone, Copy)]
struct Wheel {
    radius: f32,
    width: f32,
    /// How far from the middle (m) its own middle is.
    track: f32,
    /// Whether its tread has the bars of a driving wheel.
    lugs: bool,
}

impl Wheel {
    /// Rubber tires on dished rims.
    fn pair(self, rims: Colour) -> Mesh {
        let Wheel {
            radius: r,
            width: w,
            track,
            lugs,
        } = self;
        let tread = if lugs { r - 0.045 } else { r };
        let half = [
            (0.4 * w, 0.6 * r),
            (0.5 * w, 0.78 * r),
            (0.45 * w, 0.95 * tread),
            (0.3 * w, tread),
        ];
        let tire = mirrored(&half);
        let rim = mirrored(&[
            (0.16 * w, 0.0),
            (0.16 * w, 0.14 * r),
            (0.06 * w, 0.18 * r),
            (0.04 * w, 0.48 * r),
            (0.34 * w, 0.56 * r),
            (0.4 * w, 0.62 * r),
        ]);
        let mut parts = Parts::default();
        for side in [-1.0, 1.0f32] {
            lathe(parts.of(BLACK), &tire, side * track, 24);
            lathe(parts.of(rims), &rim, side * track, 16);
            if lugs {
                self.bars(parts.of(BLACK), side * track, tread);
            }
        }
        parts.mesh()
    }

    /// The slanted bars of a tread, by turns on either side of it.
    fn bars(self, b: &mut Builder, middle: f32, tread: f32) {
        let n = (TAU * self.radius / 0.2) as usize * 2;
        for k in 0..n {
            let side = if k % 2 == 0 { 1.0 } else { -1.0 };
            let turn = Quat::from_rotation_z(TAU * k as f32 / n as f32);
            let at =
                turn * Vec3::X * (tread + 0.015) + Vec3::Z * (middle + side * self.width * 0.22);
            let slant = Quat::from_rotation_x(side * 0.7);
            b.cuboid(at, Vec3::new(0.06, 0.05, self.width * 0.56), turn * slant);
        }
    }

    /// Bare steel wheels: a flat rim on spokes, with cleats if it drives.
    fn spoked(self, colour: Colour) -> Mesh {
        let Wheel {
            radius: r,
            width: w,
            track,
            lugs,
        } = self;
        let rim = r - if lugs { 0.06 } else { 0. };
        let half = w / 2.;
        let band = [
            (-half, rim),
            (half, rim),
            (half, rim - 0.03),
            (-half, rim - 0.03),
            (-half, rim),
        ];
        let mut parts = Parts::default();
        for side in [-1.0, 1.0f32] {
            let b = parts.of(colour);
            lathe(b, &band, side * track, 24);
            let hub = Vec3::Z * side * track;
            taper(b, hub - Vec3::Z * half, hub + Vec3::Z * half, 0.07, 0.07);
            for k in 0..10 {
                let turn = Quat::from_rotation_z(TAU * k as f32 / 10.);
                let lean = if k % 2 == 0 { 0.35 } else { -0.35 };
                let out = turn * Vec3::X * (rim - 0.02) + Vec3::Z * lean * w;
                taper(b, hub - Vec3::Z * lean * w, hub + out, 0.014, 0.014);
            }
            for k in (0..if lugs { 16 } else { 0 }).map(|k| k as f32) {
                let turn = Quat::from_rotation_z(TAU * k / 16.);
                let slant = Quat::from_rotation_x(0.5);
                let at = hub + turn * Vec3::X * (rim + 0.03);
                b.cuboid(at, Vec3::new(0.06, 0.03, w * 1.05), turn * slant);
            }
        }
        parts.mesh()
    }
}

/// An outline whose left half mirrors its right one, given from the axle or the bead out.
fn mirrored(half: &[(f32, f32)]) -> Vec<(f32, f32)> {
    let left = half.iter().map(|(z, r)| (-z, *r));
    left.chain(half.iter().rev().copied()).collect()
}

/// A fender over a wheel of `radius` about `axle`, between two angles from straight ahead.
fn fender(b: &mut Builder, axle: Vec3, radius: f32, width: f32, [from, to]: [f32; 2]) {
    const PARTS: usize = 8;
    let step = (to - from) / PARTS as f32;
    for k in 0..PARTS {
        let turn = Quat::from_rotation_z(from + (k as f32 + 0.5) * step);
        let long = 2. * radius * (step / 2.).tan() * 1.06;
        let at = axle + turn * Vec3::X * radius;
        b.cuboid(at, Vec3::new(0.03, long, width), turn);
    }
}

/// A person on a seat at `hips`, with both hands on a steering wheel at `wheel`.
fn seated(parts: &mut Parts, driver: Driver, hips: Vec3, wheel: Vec3) {
    let shoulders = hips + Vec3::new(-0.04, 0.5, 0.);
    taper(parts.of(driver.shirt), hips, shoulders, 0.16, 0.19);
    oval(
        parts.of(driver.shirt),
        shoulders,
        Vec3::new(0.12, 0.09, 0.23),
    );
    for side in [-1.0, 1.0f32] {
        let z = Vec3::Z * side;
        let elbow = shoulders.lerp(wheel, 0.5) + z * 0.24 - Vec3::Y * 0.1;
        let hand = wheel + z * 0.15;
        taper(
            parts.of(driver.shirt),
            shoulders + z * 0.2,
            elbow,
            0.055,
            0.048,
        );
        taper(parts.of(driver.skin), elbow, hand, 0.042, 0.035);
        let knee = hips + Vec3::new(0.42, 0.06, 0.) + z * 0.17;
        let foot = knee + Vec3::new(0.12, -0.44, 0.);
        taper(parts.of(driver.trousers), hips + z * 0.09, knee, 0.09, 0.07);
        taper(parts.of(driver.trousers), knee, foot, 0.065, 0.055);
        let shoe = foot + Vec3::new(0.06, -0.02, 0.);
        parts.block(BLACK, shoe.to_array(), [0.24, 0.08, 0.1]);
    }
    let head = shoulders + Vec3::new(0.03, 0.24, 0.);
    taper(parts.of(driver.skin), shoulders, head, 0.06, 0.06);
    oval(parts.of(driver.skin), head, Vec3::new(0.1, 0.125, 0.085));
    let brow = head + Vec3::Y * 0.045;
    let hat = parts.of(driver.hat);
    taper(hat, brow, brow + Vec3::Y * 0.1, 0.108, 0.085);
    if driver.brim {
        taper(hat, brow, brow + Vec3::Y * 0.015, 0.22, 0.21);
    } else {
        let peak = brow + Vec3::new(0.12, 0.01, 0.);
        hat.cuboid(peak, Vec3::new(0.12, 0.015, 0.14), Quat::IDENTITY);
    }
}

/// A steering wheel on its column, which leans back from `foot`.
fn steering(parts: &mut Parts, foot: Vec3, wheel: Vec3) {
    let b = parts.of(BLACK);
    taper(b, foot, wheel, 0.025, 0.02);
    let up = (wheel - foot).normalize();
    let along = up.any_orthonormal_vector();
    let across = up.cross(along);
    let at = |k: usize| {
        let (s, c) = (TAU * k as f32 / 12.).sin_cos();
        wheel + (along * c + across * s) * 0.2
    };
    for k in 0..12 {
        taper(b, at(k), at(k + 1), 0.016, 0.016);
        if k % 4 == 0 {
            taper(b, wheel, at(k), 0.01, 0.01);
        }
    }
}

/// How the vertices of a turning part move with it, for the reel's tines that hang straight.
fn turned(b: &mut Builder, part: &Builder, angle: f32, radius: f32) {
    let at = Quat::from_rotation_z(angle) * Vec3::X * radius;
    b.append_shifted(part, at);
}

#[cfg(test)]
mod tests;
