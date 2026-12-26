//! The mine of Naica in Chihuahua, a lead, zinc and silver mine in a ridge of limestone, and the
//! caves of selenite its miners broke into: the Cave of Swords in 1910, and in 2000 the Cave of the
//! Crystals, whose crystals are the largest known, up to 11.4 m long.
//!
//! The caves were full of hot water until the pumps drew it down. They went off in 2015, and nobody
//! has been let in since; whether the water is back is told both ways, and the cave is drawn dry.
//!
//! Local `+x` points into the ridge. The Cave of the Crystals lies about 290 m down in life, at the
//! end of a long ramp: here it is some 70 m down, so that the fly gets there. The horseshoe of the
//! cave is as long as the real one, and each crystal's place is the builder's.
use super::super::interiors as kit;
use super::super::mine::{Hall, Mine, Paint, Roof, Tone, noise};
use super::super::models::Dusk;
use super::super::parts::unit;
use super::mining::{FRONT_X, START_X, Yard, arch, hang, porch, rails, shut};
use super::*;
use crate::geometry::Builder;

pub(super) const ID: &str = "naica-mine";

const HALF_M: f32 = 2.6;
const HEIGHT_M: f32 = 5.0;
const FLOOR_M: f32 = kit::FLOOR_Y;
/// The floors of the upper level, by the Cave of Swords, and of the lower, by the great crystals.
const UPPER_M: f32 = -17.0;
const LOWER_M: f32 = -68.0;
/// Where the way in reaches the upper level, where the ramp leaves it, and the ramp's foot.
const DOWN_X: f32 = 92.0;
const RAMP_X: f32 = 118.0;
const FOOT_X: f32 = 231.0;
/// The door that kept the air of the crystals' cave in.
const DOOR_X: f32 = 254.0;

const LIMESTONE: [Colour; 4] = [
    [104, 98, 90],
    [130, 122, 111],
    [152, 143, 129],
    [174, 164, 148],
];
/// The walls behind the crystals, red with iron.
const RUSTY: [Colour; 4] = [[98, 70, 54], [122, 86, 64], [142, 104, 78], [160, 124, 96]];
const TRODDEN: Colour = [126, 108, 88];
const CLAY: Colour = [134, 98, 74];
const MASONRY: Colour = [170, 158, 140];
/// The wall round the iron door.
const BULKHEAD: Colour = [164, 153, 136];
const GRAVEL: Colour = [158, 144, 122];
const SCREE: Colour = [164, 146, 118];
const TIMBER: Colour = [112, 86, 60];
const STEEL: Colour = [120, 128, 132];
const SHADE: Colour = [48, 46, 46];
const ORE: Colour = [86, 86, 92];
const PANE: Colour = [150, 182, 186];
/// Selenite, clear and milky, and dulled by the years on show.
const SELENITE: [Colour; 3] = [[238, 241, 236], [222, 230, 230], [244, 238, 222]];
const DULLED: [Colour; 3] = [[206, 200, 186], [190, 186, 176], [214, 204, 184]];

const SHINE: f32 = 2.0;
const CANDLE: Vec3 = Vec3::new(1.0, 0.70, 0.38);
const BULB: Vec3 = Vec3::new(1.0, 0.88, 0.70);
const COOL: Vec3 = Vec3::new(0.86, 0.94, 1.0);

/// How far the mine has come.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Age {
    /// 1900: silver and lead out of the upper ground.
    Works,
    /// 1910: the Cave of Swords.
    Swords,
    /// 2000: the Cave of the Crystals.
    Crystals,
}

impl Age {
    fn of(phase: &str) -> Option<Self> {
        Some(match phase {
            "works" => Self::Works,
            "swords" => Self::Swords,
            "crystals" => Self::Crystals,
            _ => return None,
        })
    }
}

fn bore() -> Hall {
    Hall {
        fall: (FLOOR_M - UPPER_M) / (DOWN_X - START_X),
        ..Hall::level([START_X, DOWN_X], [-HALF_M, HALF_M], FLOOR_M, HEIGHT_M)
    }
}

fn gallery() -> Hall {
    Hall::level(
        [DOWN_X - 1.0, RAMP_X + 1.0],
        [-HALF_M, HALF_M],
        UPPER_M,
        HEIGHT_M,
    )
}

/// The chimney of ore that has been dug out, and the way into it.
fn chimney() -> [Hall; 2] {
    [
        Hall::level([106.0, 112.0], [1.6, 7.0], UPPER_M, 4.4),
        Hall {
            roof: Roof::Dome(9.0),
            ..Hall::level([98.0, 120.0], [5.0, 27.0], UPPER_M, 17.0)
        },
    ]
}

/// The Cave of Swords: about 80 m by 70 m in life.
fn swords_cave() -> [Hall; 3] {
    [
        Hall::level([100.0, 109.0], [-13.0, -1.6], UPPER_M, 5.0),
        Hall::level([92.0, 124.0], [-40.0, -12.0], UPPER_M, 8.0),
        Hall::level([123.0, 142.0], [-34.0, -19.0], UPPER_M, 6.0),
    ]
}

fn ramp() -> Hall {
    Hall {
        fall: (UPPER_M - LOWER_M) / (FOOT_X - RAMP_X),
        ..Hall::level([RAMP_X, FOOT_X], [-HALF_M, HALF_M], UPPER_M, HEIGHT_M)
    }
}

fn drift() -> Hall {
    Hall::level([FOOT_X - 1.0, 260.0], [-HALF_M, HALF_M], LOWER_M, HEIGHT_M)
}

/// The Cave of the Crystals: the round chamber found first, and the horseshoe behind it.
fn crystal_cave() -> [Hall; 4] {
    [
        Hall::level([259.0, 269.0], [-5.0, 5.0], LOWER_M, 7.5),
        Hall::level([268.0, 306.0], [-10.0, 10.0], LOWER_M, 12.0),
        Hall::level([299.0, 322.0], [-39.0, 10.0], LOWER_M, 13.0),
        Hall::level([266.0, 300.0], [-39.0, -21.0], LOWER_M, 11.0),
    ]
}

fn mine(age: Age) -> Mine {
    let mut halls = vec![bore(), gallery()];
    halls.extend(chimney());
    if age >= Age::Swords {
        halls.extend(swords_cave());
    }
    if age >= Age::Crystals {
        halls.extend([ramp(), drift()]);
        halls.extend(crystal_cave());
    }
    Mine {
        halls,
        porch: porch(&bore()),
        sky: f32::INFINITY,
    }
}

/// Where the way in comes out of the ridge.
pub(super) fn mouth() -> super::super::Mouth {
    let at = |x: f32| Vec3::new(x, bore().floor(x), 0.0).as_dvec3();
    super::super::Mouth {
        ends: [at(START_X), at(60.0)],
        half_width_m: HALF_M + 1.0,
        height_m: HEIGHT_M + 1.0,
    }
}

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    if id != ID {
        return None;
    }
    let age = Age::of(s.phase?)?;
    yard(s, age);
    if !s.full() {
        shut(s, SHADE, &bore());
        return Some(());
    }
    let gate = [[-HALF_M, HALF_M, FLOOR_M + HEIGHT_M]];
    s.m.hang_doors(TIMBER, false, &gate, [FRONT_X + 0.4, 1.0], FLOOR_M);
    s.m.dusk = Some(Dusk {
        mouth: Vec3::X * START_X,
        inward: Vec3::X,
        fade_m: 9.0,
    });
    let mine = mine(age);
    let paint = Paint {
        tone,
        bed,
        ends: [-0.34, 0.08, 0.44],
        water: None,
    };
    mine.carve(&mut s.m, START_X + 1.0, &paint);
    mine.collide(&mut s.m);
    timbers(s, age);
    diggings(s);
    if age >= Age::Swords {
        blades(s, age);
    }
    if age >= Age::Crystals {
        door(s);
        giants(s);
    }
    lamps(s, age);
    Some(())
}

/// Whether `p` lies in the Cave of the Crystals or in the Cave of Swords.
fn in_caves(p: Vec3) -> bool {
    (p.y < LOWER_M + 16.0 && p.x > 257.0) || (p.z < -8.0 && p.y > UPPER_M - 3.0)
}

fn tone(p: Vec3, n: Vec3) -> Tone {
    match (n.y > 0.8, in_caves(p)) {
        (true, false) => Tone::Plain(TRODDEN),
        (true, true) => Tone::Plain(CLAY),
        (false, false) => Tone::Beds(LIMESTONE),
        (false, true) => Tone::Beds(RUSTY),
    }
}

/// Which bed `p` lies in: they climb gently into the ridge, a dome of limestone.
fn bed(p: Vec3) -> f32 {
    let warp = noise(p * Vec3::new(0.07, 0.12, 0.07));
    0.5 * (1.3 * p.y - 0.25 * p.x + 2.2 * warp).sin() + 0.45 * noise(p * Vec3::new(0.14, 0.7, 0.14))
}

/// The yard before the ridge: a headframe, heaps of ore, and the rails.
fn yard(s: &mut Site, age: Age) {
    let yard = Yard {
        stone: MASONRY,
        paved: GRAVEL,
        trodden: TRODDEN,
        bank: SCREE,
        bore: bore(),
        head: 7.6,
        hill: [3.4, 0.1],
        far: 62.0,
        walls: [1.6, 0.7, 6.0],
    };
    if !yard.build(s) {
        return;
    }
    let top = FLOOR_M + HEIGHT_M;
    s.block(TIMBER, [FRONT_X - 0.2, 0., 0.6, 7.], top + 0.1, top + 0.6);
    rails(s, [-21.5, FRONT_X + 1.], 0., |_| FLOOR_M);
    headframe(s, if age < Age::Crystals { TIMBER } else { STEEL });
    for (x, z, r) in [(4., -10., 2.6), (9.4, -10.6, 2.2)] {
        let foot = FLOOR_M;
        s.roundel(
            ORE,
            [x, z],
            &[
                (r, foot - 0.1),
                (0.4 * r, foot + 0.55 * r),
                (0., foot + 0.7 * r),
            ],
        );
    }
}

/// The frame over the shaft beside the yard, with its wheel.
fn headframe(s: &mut Site, c: Colour) {
    let (x, z) = (-8., 8.6);
    let head = 13.5;
    for (dx, dz) in [(-1.8, -1.8), (1.8, -1.8), (1.8, 1.8), (-1.8, 1.8)] {
        s.beam(
            c,
            Vec3::new(x + dx, 0.2, z + dz),
            Vec3::new(x + 0.6 * dx, head, z + 0.6 * dz),
            0.16,
        );
    }
    for y in [4.5, 9.] {
        s.block(c, [x, z, 3.4, 3.4], y, y + 0.22);
    }
    // The strut toward the winder.
    for dz in [-1., 1.] {
        s.beam(
            c,
            Vec3::new(x - 7.5, 0.2, z + dz),
            Vec3::new(x - 0.8, head - 0.4, z + 0.8 * dz),
            0.16,
        );
    }
    s.block(c, [x, z, 3., 3.], head - 0.1, head + 0.25);
    let hub = Vec3::new(x, head + 1.4, z);
    let rim = |k: usize| {
        let d = radial(k, 12) * 1.15;
        hub + Vec3::new(d.x, d.y, 0.)
    };
    for k in 0..12 {
        s.rod(SHADE, rim(k), rim(k + 1), 0.09);
        if k % 3 == 0 {
            s.rod(SHADE, hub, rim(k), 0.05);
        }
    }
    s.block(SHADE, [x, z, 2.6, 2.6], 0.5, 0.74);
}

/// Sets of timber down the way in, and steel ones on the ramp.
fn timbers(s: &mut Site, age: Age) {
    let bore = bore();
    let part = s.m.part(TIMBER);
    for i in 0..11 {
        let x = START_X + 3. + 6. * i as f32;
        arch(
            part,
            [x, bore.floor(x)],
            [HALF_M, HEIGHT_M],
            0.15,
            &[-1., 1.],
        );
    }
    rails(s, [START_X, DOWN_X], 0., |x| bore.floor(x));
    rails(s, [DOWN_X, RAMP_X - 0.5], 0., |_| UPPER_M);
    if age < Age::Crystals {
        return;
    }
    let way = ramp();
    let part = s.m.part(STEEL);
    for i in 0..10 {
        let x = RAMP_X + 6. + 11. * i as f32;
        arch(part, [x, way.floor(x)], [HALF_M, HEIGHT_M], 0.1, &[-1., 1.]);
    }
    // The pipes that kept the lower ground dry.
    for (z, y, r) in [(-2.2, 3.3, 0.16), (-2.2, 3.8, 0.16), (-2.25, 2.9, 0.09)] {
        let at = |x: f32| Vec3::new(x, way.floor(x) + y, z);
        let part = s.m.part(STEEL);
        part.prism(at(RAMP_X + 1.), at(FOOT_X), r);
        let end = Vec3::new(DOOR_X - 1., LOWER_M + y, z);
        part.prism(at(FOOT_X), end, r);
    }
}

/// Broken ore on the floor of the chimney, and a tub to fill.
fn diggings(s: &mut Site) {
    for (x, z, r) in [(104., 21., 2.6), (113.4, 20., 2.1), (116., 13.4, 1.3)] {
        let f = UPPER_M;
        s.roundel(
            ORE,
            [x, z],
            &[(r, f - 0.2), (0.45 * r, f + 0.5 * r), (0., f + 0.62 * r)],
        );
    }
    let (x, z, f) = (102.4, 12.4, UPPER_M);
    s.taper(STEEL, [x, z, 1.4, 0.8], f + 0.25, f + 1.1, [1.8, 1.1]);
    s.block(SHADE, [x, z, 1.1, 0.7], f - 0.05, f + 0.3);
}

/// A crystal from its root `a` to its tip `b`, `r` thick: six sides cut slantwise to an edge.
fn blade(part: &mut Builder, a: Vec3, b: Vec3, r: f32) {
    let along = (b - a).normalize_or(Vec3::Y);
    let side = if along.y.abs() < 0.9 {
        Vec3::Y
    } else {
        Vec3::X
    };
    let u = along.cross(side).normalize();
    let v = along.cross(u);
    // Broader than it is thick.
    let ring = [
        (1., 0.),
        (0.45, 0.62),
        (-0.45, 0.62),
        (-1., 0.),
        (-0.45, -0.62),
        (0.45, -0.62),
    ]
    .map(|(p, q)| (u * p + v * q) * r);
    let shoulder = |d: Vec3| b - along * r * (1.5 + 0.9 * d.dot(u) / r) + d;
    for k in 0..6 {
        let (p, q) = (ring[k], ring[(k + 1) % 6]);
        face(part, &[a + p, a + q, shoulder(q), shoulder(p)], p + q);
        face(part, &[shoulder(p), shoulder(q), b], p + q + along * r);
    }
}

fn holds(h: &Hall, p: Vec3) -> bool {
    p.cmpge(h.lo).all() && p.cmple(h.hi).all()
}

/// Hashed numbers in `[0, 1)`, one after another.
struct Dice(u32, u32);

impl Dice {
    fn roll(&mut self) -> f32 {
        self.1 += 1;
        unit(self.0, self.1)
    }
    fn within(&mut self, [a, b]: [f32; 2]) -> f32 {
        a + (b - a) * self.roll()
    }
    /// A place on the rock of `halls` and the way out of it, unless the roll falls on an opening.
    fn root(&mut self, halls: &[Hall], floors: f32) -> Option<(Vec3, Vec3)> {
        let area = |h: &Hall| {
            let d = h.hi - h.lo;
            d.x * d.z + (d.x + d.z) * d.y
        };
        let mut left = self.roll() * halls.iter().map(area).sum::<f32>();
        let h = halls
            .iter()
            .find(|h| {
                left -= area(h);
                left < 0.
            })
            .unwrap_or(&halls[0]);
        let t = Vec3::new(self.roll(), self.roll(), self.roll());
        let p = h.lo + (h.hi - h.lo) * t;
        let d = h.hi - h.lo;
        let sides = (d.x + d.z) * d.y;
        let pick = self.roll() * (sides + d.x * d.z);
        let (at, out) = if pick < d.x * d.z {
            if self.roll() < floors {
                (p.with_y(h.lo.y), Vec3::Y)
            } else {
                (p.with_y(h.hi.y), Vec3::NEG_Y)
            }
        } else if self.roll() * (d.x + d.z) < d.z {
            if t.x < 0.5 {
                (p.with_x(h.lo.x), Vec3::X)
            } else {
                (p.with_x(h.hi.x), Vec3::NEG_X)
            }
        } else if t.z < 0.5 {
            (p.with_z(h.lo.z), Vec3::Z)
        } else {
            (p.with_z(h.hi.z), Vec3::NEG_Z)
        };
        let open = halls.iter().any(|h| holds(h, at - out * 0.3));
        (!open).then_some((at, out))
    }
    /// A way that leans from `out` by up to `lean`.
    fn lean(&mut self, out: Vec3, lean: f32) -> Vec3 {
        let mut turn = || 2. * self.roll() - 1.;
        (out + lean * Vec3::new(turn(), turn(), turn())).normalize_or(out)
    }
}

/// How near the way of the fly `(a, b)` comes to the crystal from `p` to `q`.
fn gap([a, b]: [Vec3; 2], [p, q]: [Vec3; 2]) -> f32 {
    let n = 24;
    (0..=n)
        .map(|i| {
            let c = p.lerp(q, i as f32 / n as f32);
            let t = ((c - a).dot(b - a) / (b - a).length_squared()).clamp(0., 1.);
            c.distance(a.lerp(b, t))
        })
        .fold(f32::INFINITY, f32::min)
}

/// The way left open past the great crystals, round the horseshoe.
fn way_round() -> [Vec3; 5] {
    let y = LOWER_M + 3.2;
    [
        Vec3::new(DOOR_X, LOWER_M + 2.4, 0.),
        Vec3::new(276., y, 0.),
        Vec3::new(311., y, -1.),
        Vec3::new(311., y, -30.),
        Vec3::new(272., y, -30.),
    ]
}

/// The way left open through the Cave of Swords.
fn way_through() -> [Vec3; 4] {
    let y = UPPER_M + 2.6;
    [
        Vec3::new(104.5, y, 0.),
        Vec3::new(104.5, y, -26.),
        Vec3::new(120., y, -26.5),
        Vec3::new(138., y, -26.5),
    ]
}

fn clear(way: &[Vec3], ends: [Vec3; 2], room: f32) -> bool {
    way.windows(2).all(|w| gap([w[0], w[1]], ends) > room)
}

/// The Cave of Swords: blades on every wall, up to 2 m long.
fn blades(s: &mut Site, age: Age) {
    let halls = swords_cave();
    let way = way_through();
    let mut dice = Dice(1910, 0);
    // Many went to museums, and those left have dulled.
    let (n, colours) = if age < Age::Crystals {
        (2100, SELENITE)
    } else {
        (1500, DULLED)
    };
    let lit = [gallery(), halls[0]];
    for i in 0..n {
        let Some((at, out)) = dice.root(&halls, 0.45) else {
            continue;
        };
        let along = dice.lean(out, 0.9);
        let long = 0.35 + 1.65 * dice.roll().powi(2);
        let ends = [at - along * 0.35, at + along * long];
        let r = (0.05 + 0.055 * long) * dice.within([0.7, 1.2]);
        // None hangs in the way in.
        if !clear(&way, ends, 1.9) || holds(&lit[0], ends[1]) {
            continue;
        }
        blade(s.m.part(colours[i % 3]), ends[0], ends[1], r);
        if long > 1.4 {
            let mid = 0.5 * (at + ends[1]);
            s.m.collide(mid, (ends[1] - at).abs().max(Vec3::splat(2. * r)));
        }
    }
}

/// The great crystals: beams of selenite that lean across the cave from floor to roof, with
/// smaller ones on every face of the rock.
fn giants(s: &mut Site) {
    let halls = crystal_cave();
    let way = way_round();
    let mut dice = Dice(2000, 0);
    let inside = |p: Vec3| halls.iter().any(|h| holds(h, p));
    // Up to 11.4 m long and about a metre thick.
    let mut beams = 0;
    while beams < 86 && dice.1 < 60_000 {
        let Some((at, out)) = dice.root(&halls[1..], 0.75) else {
            continue;
        };
        let along = dice.lean(out, 1.1);
        let most = if beams == 0 {
            11.4
        } else {
            dice.within([5.0, 11.0])
        };
        let mut long = 0.;
        while long < most && inside(at + along * (long + 0.2)) {
            long += 0.2;
        }
        let ends = [at - along * 0.5, at + along * (long + 0.3)];
        let r = dice.within([0.24, 0.52]);
        let short = long < if beams == 0 { 11. } else { 4.2 };
        if short || !clear(&way, ends, r + 1.75) {
            continue;
        }
        beams += 1;
        blade(s.m.part(SELENITE[beams % 3]), ends[0], ends[1], r);
        let n = (long / 1.1).ceil();
        let step = (ends[1] - at) / n;
        for i in 0..n as usize {
            s.m.collide(
                at + step * (i as f32 + 0.5),
                (0.8 * step.abs()) + Vec3::splat(1.3 * r),
            );
        }
    }
    for i in 0..1500 {
        let Some((at, out)) = dice.root(&halls, 0.7) else {
            continue;
        };
        let along = dice.lean(out, 0.8);
        let long = 0.4 + 3.0 * dice.roll().powi(3);
        let ends = [at - along * 0.4, at + along * long];
        let r = (0.07 + 0.05 * long) * dice.within([0.7, 1.2]);
        if !clear(&way, ends, r + 1.7) {
            continue;
        }
        blade(s.m.part(SELENITE[i % 3]), ends[0], ends[1], r);
        if long > 1.5 {
            let mid = 0.5 * (at + ends[1]);
            let size = 0.8 * (ends[1] - at).abs() + Vec3::splat(r);
            s.m.collide(mid, size);
        }
    }
}

/// The steel door that shut the hot, wet air in, standing open.
fn door(s: &mut Site) {
    let (x, f) = (DOOR_X, LOWER_M);
    for side in [-1., 1.] {
        s.block(
            BULKHEAD,
            [x, side * 2.2, 0.5, 1.2],
            f - 0.2,
            f + HEIGHT_M + 0.3,
        );
        s.m.collide(
            Vec3::new(x, f + 0.5 * HEIGHT_M, side * 2.2),
            Vec3::new(0.5, HEIGHT_M, 1.2),
        );
        s.block(STEEL, [x, side * 1.55, 0.6, 0.16], f - 0.05, f + 3.9);
    }
    s.block(BULKHEAD, [x, 0., 0.5, 3.4], f + 3.9, f + HEIGHT_M + 0.3);
    s.block(STEEL, [x, 0., 0.6, 3.2], f + 3.75, f + 3.95);
    // The leaf, swung back against the wall, with a pane in it.
    s.block(STEEL, [x - 1.8, 2.3, 2.9, 0.12], f + 0.05, f + 3.7);
    s.block(PANE, [x - 1.8, 2.22, 1.5, 0.08], f + 1.5, f + 2.7);
}

fn lamps(s: &mut Site, age: Age) {
    let tint = match age {
        Age::Works => CANDLE,
        Age::Swords => Vec3::new(1.0, 0.80, 0.55),
        Age::Crystals => BULB,
    };
    let mut lamp = |h: &Hall, tint: Vec3, at: Vec3, reach: f32| hang(s, h, tint * SHINE, at, reach);
    let run = bore();
    for x in [31., 45., 59., 73., 87.] {
        lamp(&run, tint, Vec3::new(x, run.floor(x) + 3.9, 0.), 7.);
    }
    lamp(&gallery(), tint, Vec3::new(98., UPPER_M + 3.9, 0.), 7.5);
    lamp(&gallery(), tint, Vec3::new(112., UPPER_M + 3.9, 0.), 7.5);
    let [_, room] = chimney();
    lamp(&room, tint, Vec3::new(109., UPPER_M + 5., 14.), 13.);
    lamp(&room, tint, Vec3::new(109., UPPER_M + 11., 18.), 10.);
    if age < Age::Swords {
        return;
    }
    let [neck, cave, end] = swords_cave();
    let white = 0.5 * (tint + Vec3::ONE);
    lamp(&neck, white, Vec3::new(104.5, UPPER_M + 3.6, -8.), 7.);
    for (x, z) in [
        (99., -20.),
        (99., -33.),
        (110., -26.),
        (118., -19.),
        (118., -34.),
    ] {
        lamp(&cave, white, Vec3::new(x, UPPER_M + 4.6, z), 9.);
    }
    lamp(&end, white, Vec3::new(133., UPPER_M + 3.6, -26.5), 9.);
    if age < Age::Crystals {
        return;
    }
    let way = ramp();
    for i in 0..7 {
        let x = 126. + 16. * i as f32;
        lamp(&way, tint, Vec3::new(x, way.floor(x) + 3.9, 0.), 8.);
    }
    lamp(&drift(), tint, Vec3::new(243., LOWER_M + 3.9, 0.), 9.);
    let [first, one, bend, two] = crystal_cave();
    lamp(&first, COOL, Vec3::new(264., LOWER_M + 5., 0.), 8.);
    // Set low as well as high, so that the crystals glow.
    for (x, y, z) in [
        (276., 1.6, 5.),
        (277., 8., -4.),
        (287., 1.6, -6.),
        (289., 8.5, 4.),
        (298., 2., 5.),
    ] {
        lamp(&one, COOL, Vec3::new(x, LOWER_M + y, z), 11.);
    }
    for (x, y, z) in [
        (316., 2., 4.),
        (306., 9., -3.),
        (317., 8., -14.),
        (304., 2., -17.),
        (316., 2., -26.),
        (306., 9., -33.),
    ] {
        lamp(&bend, COOL, Vec3::new(x, LOWER_M + y, z), 12.);
    }
    for (x, y, z) in [
        (292., 2., -25.),
        (285., 7.5, -34.),
        (274., 2.4, -35.),
        (274., 7., -26.),
    ] {
        lamp(&two, COOL, Vec3::new(x, LOWER_M + y, z), 11.);
    }
}

#[cfg(test)]
#[path = "naica_tests.rs"]
mod tests;
