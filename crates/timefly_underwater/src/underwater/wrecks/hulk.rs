//! What a wreck is built from: a hull drawn from its [`Lines`], decks, houses, masts and the gear
//! on them, and what the sea has done to it since ([`Sea`]).
//!
//! A ship is built upright about the middle of its keel, `+x` toward the bow, `+y` up and `+z` to
//! starboard, in metres. [`Hulk::painted`] then lays it down on the bed and paints it, so that what
//! grows and settles does so on whatever faces up now.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;
use timefly_core::vegetation::bed_life::Grown;
use timefly_geom::{Builder, taper};

use super::{Made, Part};
use crate::underwater::growth_models::{Shapes, Stand};

/// What a part is made of. Its colour is sRGB.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stuff {
    /// Bare steel, rusted.
    Rust,
    /// Steel with some of its grey or black paint left.
    Plate,
    /// White paint, flaking.
    White,
    /// The red paint under the waterline.
    Boot,
    /// What is seen through a port or a window.
    Dark,
    Timber,
    /// Oak that has lain in the mud.
    BlackOak,
    /// A deck's bleached planks.
    Planks,
    Bronze,
    /// Iron guns and anchors in their crust.
    Crust,
    Copper,
    /// Silver, black with tarnish.
    Silver,
    Clay,
    PaleClay,
    Marble,
    Celadon,
    Porcelain,
    Stone,
    /// A temple's pale blocks.
    Limestone,
    /// The red granite of Aswan.
    Granite,
    Basalt,
    /// A lorry's paint.
    Lorry,
    Rubber,
    /// Carved figures, with traces of paint and gilding.
    Carving,
    /// A bronze statue, green all over.
    Verdigris,
    /// The pale cement that sculptures for divers are cast in, on which coral takes hold.
    Cement,
}

impl Stuff {
    fn colour(self) -> [u8; 3] {
        match self {
            Stuff::Rust => [116, 76, 54],
            Stuff::Plate => [86, 82, 76],
            Stuff::White => [168, 164, 150],
            Stuff::Boot => [112, 54, 44],
            Stuff::Dark => [13, 14, 15],
            Stuff::Timber => [98, 78, 56],
            Stuff::BlackOak => [66, 54, 42],
            Stuff::Planks => [128, 110, 84],
            Stuff::Bronze => [84, 122, 104],
            Stuff::Crust => [92, 74, 60],
            Stuff::Copper => [74, 132, 112],
            Stuff::Silver => [74, 76, 80],
            Stuff::Clay => [162, 108, 78],
            Stuff::PaleClay => [178, 150, 116],
            Stuff::Marble => [176, 172, 156],
            Stuff::Celadon => [122, 148, 126],
            Stuff::Porcelain => [188, 192, 186],
            Stuff::Stone => [122, 118, 106],
            Stuff::Limestone => [172, 160, 132],
            Stuff::Granite => [156, 102, 90],
            Stuff::Basalt => [66, 66, 68],
            Stuff::Lorry => [126, 98, 62],
            Stuff::Rubber => [34, 34, 34],
            Stuff::Carving => [150, 118, 62],
            Stuff::Verdigris => [132, 172, 148],
            Stuff::Cement => [160, 154, 138],
        }
    }

    /// How readily things grow on it, 0 to 1.
    fn takes_growth(self) -> f32 {
        match self {
            Stuff::Dark => 0.0,
            Stuff::Bronze
            | Stuff::Verdigris
            | Stuff::Copper
            | Stuff::Silver
            | Stuff::Porcelain
            | Stuff::Celadon => 0.35,
            Stuff::BlackOak | Stuff::Marble | Stuff::Granite | Stuff::Carving => 0.5,
            _ => 1.0,
        }
    }
}

/// What the water a wreck lies in does to it.
#[derive(Clone, Copy, Debug)]
pub struct Sea {
    /// The colours (linear) of what grows in patches on it.
    pub growth: [Vec3; 3],
    /// The share of it they cover in the end.
    pub cover: f32,
    /// How much of an upward face the silt hides.
    pub silt: f32,
    /// Sea fans and corals to the 100 m2 of plate that faces up or out, in the end.
    pub stands: f32,
}

impl Sea {
    /// Warm and clear: hard and soft corals.
    pub const CORAL: Sea = Sea {
        growth: [
            Vec3::new(0.33, 0.20, 0.14),
            Vec3::new(0.25, 0.16, 0.18),
            Vec3::new(0.33, 0.27, 0.13),
        ],
        cover: 0.55,
        silt: 0.35,
        stands: 7.0,
    };
    /// The Mediterranean: brown algae, sponges in orange and purple.
    pub const TEMPERATE: Sea = Sea {
        growth: [
            Vec3::new(0.13, 0.13, 0.06),
            Vec3::new(0.27, 0.13, 0.06),
            Vec3::new(0.17, 0.12, 0.14),
        ],
        cover: 0.4,
        silt: 0.5,
        stands: 0.6,
    };
    /// Cold and rich: plumose anemones, white and orange.
    pub const COLD: Sea = Sea {
        growth: [
            Vec3::new(0.48, 0.42, 0.33),
            Vec3::new(0.42, 0.20, 0.08),
            Vec3::new(0.15, 0.11, 0.07),
        ],
        cover: 0.45,
        silt: 0.6,
        stands: 0.0,
    };
    /// A warm harbour, murky and still: silt, sponges and a few corals.
    pub const HARBOUR: Sea = Sea {
        growth: [
            Vec3::new(0.21, 0.17, 0.09),
            Vec3::new(0.28, 0.13, 0.07),
            Vec3::new(0.17, 0.16, 0.10),
        ],
        cover: 0.45,
        silt: 0.6,
        stands: 2.0,
    };
    /// The brackish Baltic, where hardly anything grows on wood and no worm eats it.
    pub const BRACKISH: Sea = Sea {
        growth: [
            Vec3::new(0.06, 0.07, 0.035),
            Vec3::new(0.05, 0.05, 0.035),
            Vec3::new(0.08, 0.075, 0.05),
        ],
        cover: 0.25,
        silt: 0.65,
        stands: 0.0,
    };

    /// As it is `years` after the sinking: bare at first, grown over in some decades.
    pub fn after(self, years: f32) -> Sea {
        let grown = 1.0 - (-years.max(0.0) / 18.0).exp();
        Sea {
            cover: self.cover * grown,
            silt: self.silt * (0.4 + 0.6 * grown),
            stands: self.stands * grown,
            ..self
        }
    }
}

/// Linear colour of the silt.
const SILT: Vec3 = Vec3::new(0.150, 0.135, 0.095);

/// A number from 0 to 1 of `k`'s own.
pub fn chance(k: usize) -> f32 {
    let mut h = (k as u32)
        .wrapping_mul(0x9e37_79b9)
        .wrapping_add(0x7f4a_7c15);
    h = (h ^ (h >> 15)).wrapping_mul(0x2c1b_3c6d);
    h = (h ^ (h >> 12)).wrapping_mul(0x297a_2d39);
    (h ^ (h >> 15)) as f32 / u32::MAX as f32
}

/// [`chance`] about 0, up to `most` either way.
pub fn about(k: usize, most: f32) -> f32 {
    (2.0 * chance(k) - 1.0) * most
}

/// Smooth noise, 0 to 1, that changes over about `cell` metres.
fn mottle(p: Vec3, cell: f32, seed: usize) -> f32 {
    let q = p / cell;
    let foot = q.floor();
    let t = q - foot;
    let t = t * t * (Vec3::splat(3.0) - 2.0 * t);
    let at = |dx: i32, dy: i32, dz: i32| {
        let c = foot.as_ivec3() + IVec3::new(dx, dy, dz);
        let mixed = (c.x as usize).wrapping_mul(73_856_093)
            ^ (c.y as usize).wrapping_mul(19_349_663)
            ^ (c.z as usize).wrapping_mul(83_492_791);
        chance(mixed.wrapping_add(seed))
    };
    let along = |dy, dz| at(0, dy, dz).lerp(at(1, dy, dz), t.x);
    let across = |dz| along(0, dz).lerp(along(1, dz), t.y);
    across(0).lerp(across(1), t.z)
}

fn ramp(low: f32, high: f32, x: f32) -> f32 {
    let t = ((x - low) / (high - low)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The shape of a ship's hull.
#[derive(Clone, Copy, Debug)]
pub struct Lines {
    pub length: f32,
    pub beam: f32,
    /// From the keel to the weather deck amidships.
    pub depth: f32,
    /// How full the ends are, bow and stern: 2 is a leaf, 8 a box with rounded ends.
    pub full: [f32; 2],
    /// The deck's rise at the bow and at the stern (m).
    pub sheer: [f32; 2],
    /// How far (m) the stem's foot lies behind its head, and the sternpost's before the taffrail.
    pub rake: [f32; 2],
    /// How much of the depth the bottom rises by at the stern, over the screw.
    pub counter: f32,
    /// The bilge's turn: 0.35 is nearly square, 1 round.
    pub bilge: f32,
}

impl Lines {
    /// The deck edge's height at `u`, from the stern (-1) to the bow (1).
    pub fn top(&self, u: f32) -> f32 {
        let rise = if u > 0.0 {
            self.sheer[0]
        } else {
            self.sheer[1]
        };
        self.depth + rise * u.abs().powf(2.6)
    }

    fn plan(&self, u: f32) -> f32 {
        let full = if u > 0.0 { self.full[0] } else { self.full[1] };
        let taper = (1.0 - u.abs().powf(full)).max(0.0);
        taper.powf(if u > 0.0 { 0.75 } else { 0.5 })
    }

    fn foot(&self, u: f32) -> f32 {
        let t = ((-u - 0.72) / 0.28).max(0.0);
        self.counter * self.depth * t * t
    }

    /// Where the plating is at `u` along the hull and at the height `y`: `x`, and its distance
    /// from the middle line.
    pub fn side(&self, u: f32, y: f32) -> Vec2 {
        let (foot, top) = (self.foot(u), self.top(u));
        let up = ((y - foot) / (top - foot)).clamp(0.0, 1.0);
        let round = 2.0 / self.bilge;
        let out = (1.0 - (1.0 - up).powf(round)).max(0.0).powf(1.0 / round);
        self.at(u, y, out)
    }

    fn at(&self, u: f32, y: f32, out: f32) -> Vec2 {
        let under = (1.0 - y / self.depth).clamp(0.0, 1.0);
        let end = |from: f32, u: f32| ((u - from) / (1.0 - from)).max(0.0).powi(2);
        let x = 0.5 * self.length * u - self.rake[0] * under * end(0.6, u)
            + self.rake[1] * under * end(0.7, -u);
        let half = 0.5 * self.beam * out * self.plan(u).powf(1.0 + 1.5 * under);
        Vec2::new(x, half)
    }

    /// The hull's skin at `u` along it and `girth` from the keel (0) to the deck's edge (1), on
    /// the side `z` = ±1.
    pub fn skin(&self, u: f32, girth: f32, z: f32) -> Vec3 {
        let (s, c) = (girth * FRAC_PI_2).sin_cos();
        let (foot, top) = (self.foot(u), self.top(u));
        let y = foot + (top - foot) * (1.0 - c.max(0.0).powf(self.bilge));
        let p = self.at(u, y, s.powf(self.bilge));
        Vec3::new(p.x, y, z * p.y)
    }

    /// `u` at `x` metres ahead of the middle, high on the hull.
    pub fn u(&self, x: f32) -> f32 {
        2.0 * x / self.length
    }

    /// The deck's half width at `x`, `inside` metres in from its edge.
    pub fn half_deck(&self, x: f32) -> f32 {
        self.side(self.u(x), self.top(self.u(x))).y
    }
}

/// A patch of growth that stands out from the plate.
struct Plant {
    kind: Grown,
    foot: Vec3,
    tall: f32,
    seed: usize,
}

/// A wreck as it is built.
#[derive(Default)]
pub struct Hulk {
    layers: Vec<(Stuff, Builder)>,
    solid: Vec<[Vec3; 3]>,
}

impl Hulk {
    /// Adds a part that the nymph can't swim through.
    pub fn solid(&mut self, stuff: Stuff, build: impl FnOnce(&mut Builder)) {
        let mut b = Builder::default();
        build(&mut b);
        self.solid.extend(b.faces());
        self.put(stuff, &b);
    }

    /// The triangles of the parts that the nymph can't swim through.
    pub fn solid_parts(&self) -> &[[Vec3; 3]] {
        &self.solid
    }

    /// The lowest and the highest corner of the box round every part.
    pub fn span(&self) -> [Vec3; 2] {
        self.points()
            .fold([Vec3::INFINITY, Vec3::NEG_INFINITY], |[lo, hi], p| {
                [lo.min(p), hi.max(p)]
            })
    }

    /// Adds a part too slight to be in the way.
    pub fn slight(&mut self, stuff: Stuff, build: impl FnOnce(&mut Builder)) {
        let mut b = Builder::default();
        build(&mut b);
        self.put(stuff, &b);
    }

    fn put(&mut self, stuff: Stuff, b: &Builder) {
        let k = self.layers.iter().position(|(s, _)| *s == stuff);
        let k = k.unwrap_or_else(|| {
            self.layers.push((stuff, Builder::default()));
            self.layers.len() - 1
        });
        self.layers[k].1.append_shifted(b, Vec3::ZERO);
    }

    /// Every corner of every part.
    pub fn points(&self) -> impl Iterator<Item = Vec3> + '_ {
        self.layers.iter().flat_map(|(_, b)| b.positions()).copied()
    }

    /// Adds another hulk's parts, moved by `f`.
    pub fn add(&mut self, other: &Hulk, f: impl Fn(Vec3) -> Vec3) {
        for (stuff, b) in &other.layers {
            let mut moved = Builder::default();
            moved.append_with(b, &f);
            self.put(*stuff, &moved);
        }
        self.solid.extend(other.solid.iter().map(|t| t.map(&f)));
    }

    /// A box.
    pub fn block(&mut self, stuff: Stuff, centre: Vec3, size: Vec3, turn: Quat) {
        self.solid(stuff, |b| b.cuboid(centre, size, turn));
    }

    /// A spar, pipe or post.
    pub fn spar(&mut self, stuff: Stuff, a: Vec3, b: Vec3, radius: f32) {
        self.solid(stuff, |m| m.prism(a, b, radius));
    }

    /// The hull's skin: `stuff` by height (m over the keel), left out where `open` says so of a
    /// plate's middle (`u` along the hull, metres over the keel, side ±1).
    pub fn hull(
        &mut self,
        lines: &Lines,
        plate_m: f32,
        stuff: impl Fn(f32) -> Stuff,
        open: impl Fn(f32, f32, f32) -> bool,
    ) {
        let long = (lines.length / plate_m).ceil() as usize;
        let round = ((lines.depth + 0.4 * lines.beam) / plate_m).ceil().max(6.0) as usize;
        let u = |i: usize| 2.0 * i as f32 / long as f32 - 1.0;
        let girth = |j: usize| j as f32 / round as f32;
        for z in [-1.0, 1.0] {
            for i in 0..long {
                for j in 0..round {
                    let p = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)]
                        .map(|(i, j)| lines.skin(u(i), girth(j), z));
                    let middle_y = (p[0].y + p[2].y) / 2.0;
                    if open((u(i) + u(i + 1)) / 2.0, middle_y, z) {
                        continue;
                    }
                    self.solid(stuff(middle_y), |b| quad(b, p, z > 0.0));
                }
            }
        }
    }

    /// A deck `down` metres under the hull's edge, left out where `open` says so of a place on it
    /// (`x`, `z`).
    pub fn deck(
        &mut self,
        lines: &Lines,
        down: f32,
        stuff: Stuff,
        plank_m: f32,
        open: impl Fn(f32, f32) -> bool,
    ) {
        let long = (lines.length / plank_m).ceil() as usize;
        let wide = (lines.beam / plank_m).ceil().max(2.0) as usize;
        let at = |i: usize, j: usize| {
            let u = (2.0 * i as f32 / long as f32 - 1.0) * 0.995;
            let y = lines.top(u) - down;
            let p = lines.side(u, y);
            Vec3::new(p.x, y, p.y * (2.0 * j as f32 / wide as f32 - 1.0))
        };
        for i in 0..long {
            for j in 0..wide {
                let p = [at(i, j), at(i, j + 1), at(i + 1, j + 1), at(i + 1, j)];
                let middle = (p[0] + p[2]) / 2.0;
                if !open(middle.x, middle.z) {
                    self.solid(stuff, |b| quad(b, p, true));
                }
            }
        }
    }

    /// A wall across the hull at `x`, up to `down` metres under its edge.
    pub fn bulkhead(&mut self, lines: &Lines, x: f32, down: f32, stuff: Stuff) {
        let u = lines.u(x);
        let top = lines.top(u) - down;
        let rows = 5;
        let edge = |k: usize| {
            let y = lines.foot(u) + (top - lines.foot(u)) * k as f32 / rows as f32;
            (y, lines.side(u, y).y)
        };
        for k in 0..rows {
            let ((y0, z0), (y1, z1)) = (edge(k), edge(k + 1));
            let p = [(y0, -z0), (y0, z0), (y1, z1), (y1, -z1)].map(|(y, z)| Vec3::new(x, y, z));
            self.solid(stuff, |b| quad(b, p, true));
        }
    }

    /// Ribs inside the hull between `from` and `to` (m ahead of the middle), up to `high(x, side)`
    /// metres over the keel.
    pub fn ribs(
        &mut self,
        lines: &Lines,
        [from, to]: [f32; 2],
        (every, thick): (f32, f32),
        stuff: Stuff,
        high: impl Fn(f32, f32) -> f32,
    ) {
        let count = ((to - from) / every) as usize;
        for k in 0..=count {
            let x = from + every * k as f32;
            for z in [-1.0, 1.0] {
                let top = high(x, z).min(lines.top(lines.u(x)));
                let mut last = None;
                for j in 0..=9 {
                    let p = lines.skin(lines.u(x), j as f32 / 9.0, z);
                    let p = Vec3::new(p.x, p.y + 0.5 * thick, p.z * 0.97);
                    if p.y > top {
                        break;
                    }
                    if let Some(last) = last {
                        self.spar(stuff, last, p, thick / 2.0);
                    }
                    last = Some(p);
                }
            }
        }
    }

    /// Round ports in the side at the height `y`, from `from` to `to`, on both sides.
    pub fn ports(&mut self, lines: &Lines, y: f32, [from, to]: [f32; 2], every: f32) {
        for k in 0..=((to - from) / every) as usize {
            let u = lines.u(from + every * k as f32);
            for z in [-1.0, 1.0] {
                let p = lines.side(u, y);
                let q = lines.side(u + 0.01, y);
                let way = Vec3::new(q.x - p.x, 0.0, z * (q.y - p.y)).normalize();
                let out = way.cross(Vec3::Y) * z;
                let at = Vec3::new(p.x, y, z * p.y) + out * 0.03;
                self.slight(Stuff::Dark, |b| disc(b, at, out, 0.24));
            }
        }
    }

    /// A deckhouse from `lo` to `hi` with a row of windows all round it. Its roof stays on if
    /// `roofed`.
    pub fn house(&mut self, stuff: Stuff, lo: Vec3, hi: Vec3, roofed: bool) {
        let corners = [
            Vec3::new(lo.x, lo.y, lo.z),
            Vec3::new(hi.x, lo.y, lo.z),
            Vec3::new(hi.x, lo.y, hi.z),
            Vec3::new(lo.x, lo.y, hi.z),
        ];
        let high = hi.y - lo.y;
        let rows = [0.0, 0.42 * high, 0.76 * high, high];
        for k in 0..4 {
            let (a, b) = (corners[k], corners[(k + 1) % 4]);
            let bays = (a.distance(b) / 2.4).round().max(1.0) as usize;
            for bay in 0..bays {
                for (part, [from, to]) in [[0.0, 0.3], [0.3, 0.7], [0.7, 1.0]].iter().enumerate() {
                    let at = |t: f32| a.lerp(b, (bay as f32 + t) / bays as f32);
                    for r in 0..3 {
                        // The panes are gone.
                        if part == 1 && r == 1 {
                            continue;
                        }
                        let [low, up] = [rows[r], rows[r + 1]].map(|y| Vec3::Y * y);
                        let p = [at(*from) + low, at(*to) + low, at(*to) + up, at(*from) + up];
                        self.solid(stuff, |b| quad(b, p, false));
                    }
                }
            }
        }
        if roofed {
            let bays = |d: f32| (d / 2.0).ceil().max(1.0) as usize;
            let (rows, cols) = (bays(hi.z - lo.z), bays(hi.x - lo.x));
            self.solid(stuff, |b| {
                b.sheet(rows, cols, |x, z| {
                    Vec3::new(lo.x.lerp(hi.x, x), hi.y, hi.z.lerp(lo.z, z))
                });
            });
        }
    }

    /// Posts and two bars from point to point.
    pub fn rail(&mut self, stuff: Stuff, points: &[Vec3]) {
        for w in points.windows(2) {
            self.slight(stuff, |b| {
                b.prism(w[0], w[0] + Vec3::Y, 0.03);
                for up in [0.5, 1.0] {
                    b.prism(w[0] + Vec3::Y * up, w[1] + Vec3::Y * up, 0.022);
                }
            });
        }
    }

    /// A rail along both edges of the deck, with stretches of it gone.
    pub fn bulwark_rail(&mut self, lines: &Lines, stuff: Stuff, [from, to]: [f32; 2]) {
        for z in [-1.0, 1.0] {
            let count = ((to - from) / 1.8) as usize;
            let at = |k: usize| {
                let u = lines.u(from + 1.8 * k as f32);
                let p = lines.side(u, lines.top(u));
                Vec3::new(p.x, lines.top(u), z * (p.y - 0.1))
            };
            for k in 0..count {
                if chance(k / 5 + 97 * usize::from(z > 0.0)) < 0.7 {
                    self.rail(stuff, &[at(k), at(k + 1)]);
                }
            }
        }
    }

    /// A tube open at both ends: a funnel, or a boiler without its ends.
    pub fn tube(&mut self, stuff: Stuff, a: Vec3, b: Vec3, radii: Vec2) {
        let axis = (b - a).normalize();
        let u = axis.any_orthonormal_vector();
        // Keep an oval funnel's long way fore and aft.
        let u = (Vec3::X - axis * axis.x).try_normalize().unwrap_or(u);
        let v = axis.cross(u);
        self.solid(stuff, |m| {
            m.sheet(4, 20, |round, along| {
                let (s, c) = (TAU * round).sin_cos();
                a.lerp(b, along) + u * c * radii.x + v * s * radii.y
            });
        });
    }

    /// A closed drum.
    pub fn drum(&mut self, stuff: Stuff, a: Vec3, b: Vec3, radius: f32) {
        self.tube(stuff, a, b, Vec2::splat(radius));
        let axis = (b - a).normalize();
        self.solid(stuff, |m| {
            disc(m, a, -axis, radius);
            disc(m, b, axis, radius);
        });
    }

    /// A screw of `blades` on a shaft that points along `-x`, about `hub`.
    pub fn screw(&mut self, stuff: Stuff, hub: Vec3, radius: f32, blades: usize) {
        self.solid(stuff, |b| {
            taper(
                b,
                hub + Vec3::X * 0.3 * radius,
                hub - Vec3::X * 0.35 * radius,
                0.2 * radius,
                0.1 * radius,
            );
            for k in 0..blades {
                let turn = Quat::from_rotation_x(TAU * k as f32 / blades as f32 + 0.4);
                b.sheet(5, 3, |across, along| {
                    let r = radius * (0.12 + 0.88 * along);
                    let wide = 0.34 * radius * (PI * (0.12 + 0.86 * along)).sin().max(0.05);
                    let side = (across - 0.5) * 2.0 * wide;
                    let pitch = 0.9 - 0.5 * along;
                    hub + turn * Vec3::new(side * pitch.sin(), r, side * pitch.cos())
                });
            }
        });
    }

    /// An anchor with its ring at `at`, lying toward `way` for `long` metres.
    pub fn anchor(&mut self, stuff: Stuff, at: Vec3, way: Vec3, long: f32) {
        let way = way.normalize();
        let side = way.cross(Vec3::Y).try_normalize().unwrap_or(Vec3::Z);
        let crown = at + way * long;
        let bar = 0.045 * long;
        self.solid(stuff, |b| {
            b.prism(at, crown, bar);
            // The stock stands across the arms.
            let stock = at + way * 0.12 * long;
            b.prism(
                stock - Vec3::Y * 0.1 * long,
                stock + Vec3::Y * 0.42 * long,
                0.8 * bar,
            );
            for s in [-1.0, 1.0] {
                let elbow = crown + (side * s * 0.26 - way * 0.1) * long;
                let tip = crown + (side * s * 0.4 - way * 0.32) * long;
                b.prism(crown, elbow, bar);
                taper(b, elbow, tip, bar, 0.4 * bar);
                b.cuboid(
                    elbow.lerp(tip, 0.6),
                    Vec3::new(0.16, 0.05, 0.16) * long,
                    Quat::from_rotation_arc(Vec3::X, way),
                );
            }
        });
    }

    /// A muzzle-loading gun, its breech at `at`.
    pub fn cannon(&mut self, stuff: Stuff, at: Vec3, way: Vec3, long: f32) {
        let way = way.normalize();
        let bore = 0.062 * long;
        let p = |t: f32| at + way * long * t;
        self.solid(stuff, |b| {
            taper(b, p(-0.07), p(0.0), 0.35 * bore, 0.55 * bore);
            taper(b, p(0.0), p(0.45), 1.5 * bore, 1.2 * bore);
            taper(b, p(0.45), p(0.94), 1.15 * bore, 0.85 * bore);
            taper(b, p(0.94), p(1.0), 1.05 * bore, 1.15 * bore);
            let side = way.cross(Vec3::Y).try_normalize().unwrap_or(Vec3::Z);
            b.prism(
                p(0.45) - side * 2.3 * bore,
                p(0.45) + side * 2.3 * bore,
                0.45 * bore,
            );
        });
        self.slight(Stuff::Dark, |b| disc(b, p(1.004), way, 0.5 * bore));
    }

    /// Paints the ship with every point put in its `place` over the bed (y = 0).
    pub fn painted(self, place: impl Fn(Vec3) -> Vec3, sea: &Sea, seed: usize) -> Made {
        let mut plants = Vec::new();
        let mut meshes: Vec<Mesh> = Vec::new();
        let plating: f32 = self
            .layers
            .iter()
            .flat_map(|(_, b)| b.faces())
            .map(area)
            .sum();
        let cell_m = (3.0 * plating / PATCHES).sqrt().max(FINEST_M);
        for (stuff, b) in &self.layers {
            let mut laid = Builder::default();
            laid.append_with(b, &place);
            if matches!(
                stuff,
                Stuff::Rust | Stuff::Plate | Stuff::White | Stuff::Crust
            ) {
                root(&laid, sea, seed, &mut plants);
            }
            let mut mesh = finer(&laid, cell_m).smooth_mesh();
            let colours = colours(&mesh, *stuff, Grain::SHIP, sea, seed);
            mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colours);
            mesh.remove_attribute(Mesh::ATTRIBUTE_UV_0);
            mesh.remove_attribute(Mesh::ATTRIBUTE_UV_1);
            match meshes.first_mut() {
                Some(whole) => whole.merge(&mesh).expect("the parts share attributes"),
                None => meshes.push(mesh),
            }
        }
        // The biggest ships carry fewer to the metre, all over alike.
        let share = MOST_PLANTS / plants.len().max(1) as f32;
        plants.retain(|p| chance(p.seed + 9) < share);
        let mut shapes = Shapes::default();
        for plant in &plants {
            shapes.grow(
                plant.kind,
                &Stand {
                    foot: plant.foot,
                    tall_m: plant.tall,
                    yaw: TAU * chance(plant.seed + 1),
                    shade: chance(plant.seed + 2),
                    drift: Vec2::ZERO,
                    slope: Vec2::ZERO,
                },
            );
        }
        if !shapes.is_empty() {
            meshes.push(shapes.mesh());
        }
        let solid = self.solid.iter().map(|t| t.map(&place)).collect();
        Made {
            parts: meshes.into_iter().map(Part::whole).collect(),
            solid,
        }
    }
}

/// About the most stands of coral, sea fans and sponges on one ship.
const MOST_PLANTS: f32 = 700.0;

/// About how many triangles a ship's plating is cut into for its patches of rust and growth, and
/// the least side (m) of one.
const PATCHES: f32 = 20_000.0;
const FINEST_M: f32 = 0.6;

fn area([p, q, r]: [Vec3; 3]) -> f32 {
    (q - p).cross(r - p).length() / 2.0
}

/// `b` with no side of a triangle longer than `most_m`, but for slivers, for its corners to carry the
/// colours. A side is halved at its middle, so no gap opens.
fn finer(b: &Builder, most_m: f32) -> Builder {
    let mut fine = Builder::default();
    let mut left: Vec<[Vec3; 3]> = b.faces().collect();
    while let Some([p, q, r]) = left.pop() {
        let sides = [
            p.distance_squared(q),
            q.distance_squared(r),
            r.distance_squared(p),
        ];
        let longest = sides.into_iter().fold(0.0, f32::max);
        if longest <= most_m * most_m || area([p, q, r]) < most_m * most_m / 12.0 {
            fine.add(&[p, q, r], &[[0, 1, 2]]);
            continue;
        }
        // Turned so that the longest side is the first.
        let [p, q, r] = match sides.iter().position(|s| *s == longest) {
            Some(1) => [q, r, p],
            Some(2) => [r, p, q],
            _ => [p, q, r],
        };
        let half = (p + q) / 2.0;
        left.extend([[p, half, r], [half, q, r]]);
    }
    fine
}

/// Finds places for sea fans and corals on the faces that don't look down.
fn root(b: &Builder, sea: &Sea, seed: usize, plants: &mut Vec<Plant>) {
    if sea.stands <= 0.0 {
        return;
    }
    for (k, [p, q, r]) in b.faces().enumerate() {
        let cross = (q - p).cross(r - p);
        let area = area([p, q, r]);
        // Hulls are open: a plate's back may be the face that looks up.
        let up = cross.y.abs() / (2.0 * area).max(1e-6);
        let seed = seed.wrapping_add(k.wrapping_mul(7919));
        let expected = area * sea.stands / 100.0 * (0.35 + up);
        // Slight things carry nothing.
        if area < 0.2 || chance(seed) >= expected {
            continue;
        }
        let (s, t) = (chance(seed + 3), chance(seed + 4));
        let (s, t) = if s + t > 1.0 {
            (1.0 - s, 1.0 - t)
        } else {
            (s, t)
        };
        let foot = p + (q - p) * s + (r - p) * t;
        let pick = chance(seed + 5);
        let (kind, tall) = match up {
            up if up > 0.6 && pick < 0.3 => (Grown::BrainCoral, 0.2 + 0.3 * chance(seed + 6)),
            up if up > 0.6 && pick < 0.45 => (Grown::TableCoral, 0.3 + 0.4 * chance(seed + 6)),
            up if up > 0.6 && pick < 0.65 => (Grown::StaghornCoral, 0.3 + 0.4 * chance(seed + 6)),
            _ if pick < 0.82 => (Grown::SeaFan, 0.4 + 0.7 * chance(seed + 6)),
            _ => (Grown::Sponge, 0.25 + 0.35 * chance(seed + 6)),
        };
        plants.push(Plant {
            kind,
            foot,
            tall,
            seed,
        });
    }
}

/// How many times smaller than a ship's the patches on a thing are.
#[derive(Clone, Copy, Debug)]
pub struct Grain(f32);

impl Grain {
    pub const SHIP: Grain = Grain(1.0);
    /// Things as big as people.
    pub const MAN: Grain = Grain(5.0);
    /// A figure as high as a house.
    pub const GIANT: Grain = Grain(2.2);
}

/// The colour of each of the mesh's corners: its own in blotches, what grows on it in patches, and
/// silt on whatever faces up.
pub fn colours(
    mesh: &Mesh,
    stuff: Stuff,
    Grain(finer): Grain,
    sea: &Sea,
    seed: usize,
) -> Vec<[f32; 4]> {
    let read = |a| match mesh.attribute(a) {
        Some(VertexAttributeValues::Float32x3(v)) => v.as_slice(),
        _ => &[],
    };
    let (points, normals) = (read(Mesh::ATTRIBUTE_POSITION), read(Mesh::ATTRIBUTE_NORMAL));
    let [r, g, b] = stuff.colour();
    let own = Color::srgb_u8(r, g, b).to_linear().to_vec3();
    let takes = stuff.takes_growth();
    points
        .iter()
        .zip(normals)
        .map(|(p, n)| {
            let (p, up) = (Vec3::from(*p) * finer, n[1].max(0.0));
            let blotch = 0.6 * mottle(p, 2.3, seed) + 0.4 * mottle(p, 0.6, seed + 11);
            let mut colour = own * (0.55 + 0.9 * blotch);
            // Streaks of rust run down what is left of the paint.
            if matches!(
                stuff,
                Stuff::White | Stuff::Plate | Stuff::Boot | Stuff::Lorry
            ) {
                let streak = mottle(p * Vec3::new(1.0, 0.3, 1.0), 0.9, seed + 23);
                let rust = Color::srgb_u8(122, 70, 42).to_linear().to_vec3();
                colour = colour.lerp(rust, 0.75 * ramp(0.45, 0.75, streak));
            }
            let patch = 0.65 * mottle(p, 1.7, seed + 5) + 0.35 * mottle(p, 0.5, seed + 7);
            let least = 1.0 - sea.cover * (0.75 + 0.5 * up);
            let grown = takes * ramp(least - 0.12, least + 0.08, patch + 0.12);
            let kind = (mottle(p, 2.9, seed + 31) * 3.4 - 0.7).clamp(0.0, 1.999);
            let next = ramp(0.3, 0.7, kind.fract());
            let growth = sea.growth[kind as usize].lerp(sea.growth[kind as usize + 1], next);
            let shade = 0.7 + 0.6 * mottle(p, 0.4, seed + 41);
            colour = colour.lerp(growth * shade, 0.85 * grown);
            colour = colour.lerp(SILT, sea.silt * up * up * (0.6 + 0.4 * blotch));
            colour.extend(1.0).to_array()
        })
        .collect()
}

/// Two triangles over `p`, in the order given or turned round.
pub fn quad(b: &mut Builder, p: [Vec3; 4], turned: bool) {
    b.add(
        &p,
        &if turned {
            [[0, 2, 1], [0, 3, 2]]
        } else {
            [[0, 1, 2], [0, 2, 3]]
        },
    );
}

/// A flat disc about `at` that faces `out`.
pub fn disc(b: &mut Builder, at: Vec3, out: Vec3, radius: f32) {
    let u = out.any_orthonormal_vector();
    let v = out.cross(u);
    let sides = 10;
    let mut points = vec![at];
    points.extend((0..sides).map(|k| {
        let (s, c) = (TAU * k as f32 / sides as f32).sin_cos();
        at + (u * c + v * s) * radius
    }));
    let faces: Vec<_> = (0..sides)
        .map(|k| [0, 1 + k, 1 + (k + 1) % sides])
        .collect();
    b.add(&points, &faces);
}

/// A shape turned on the wheel about `foot`, leaning as `lay` says: radii and heights from the foot
/// up, `sides` round. It starts and ends on its axis, so that no hole is left in it.
pub fn turned(b: &mut Builder, foot: Vec3, lay: Quat, profile: &[[f32; 2]], sides: usize) {
    debug_assert!(
        [profile.first(), profile.last()]
            .iter()
            .all(|p| p.is_some_and(|p| p[0] == 0.0))
    );
    let rows = profile.len() - 1;
    b.sheet(rows, sides, |round, along| {
        let [r, y] = profile[(along * rows as f32).round() as usize];
        let (s, c) = (TAU * round).sin_cos();
        foot + lay * Vec3::new(r * c, y, -r * s)
    });
}

/// A low heap of stones or lumps about `at`, `long` by `wide` and `high` in the middle.
pub fn mound(h: &mut Hulk, stuff: Stuff, at: Vec3, [long, wide, high]: [f32; 3], seed: usize) {
    let (rows, cols) = ((wide / 0.5) as usize, (long / 0.5) as usize);
    h.solid(stuff, |b| {
        b.sheet(rows.max(6), cols.max(6), |s, t| {
            let (x, z) = (2.0 * s - 1.0, 2.0 * t - 1.0);
            let dome = (1.0 - x * x).max(0.0) * (1.0 - z * z).max(0.0);
            let k = seed + (s * 999.0) as usize * 131 + (t * 999.0) as usize;
            let y = high * dome.sqrt() * (0.75 + 0.5 * chance(k)) - 0.12;
            at + Vec3::new(x * long / 2.0, y, -z * wide / 2.0)
        });
    });
}
