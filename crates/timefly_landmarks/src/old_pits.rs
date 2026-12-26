//! Two great pits dug by hand: the copper mine of Falun, whose Great Pit opened when the rock over
//! its chambers fell in on Midsummer's Day of 1687, and the diamond mine of Kimberley, the Big
//! Hole. Neither has benches: the walls fall in one sweep, which the ground takes too
//! ([`crater_level`]).
//!
//! In metres from the middle of the pit at the rim's level: with the site's axis due east, `+x` is
//! east and `+z` south.
use std::f32::consts::TAU;

use timefly_core::landmarks::params::modern::{PitWorks, SheerPit};
use timefly_core::region::ground_feature::crater_level;

use crate::prelude::*;

use super::geometry::Builder;
use super::mine::{cut_at, noise};
use super::models::{Finish, Lod, Model};
use super::parts::{block, face, lathe, solid, unit, wire};

type Colour = [u8; 3];

/// How far (m) the drawn rock stands over the ground, whose own grid is coarser: the least, and
/// how much rougher.
const OVER_M: [f32; 2] = [1.1, 1.3];

/// Falun's rock, stained by copper, iron and sulphur.
const FALUN: [Colour; 5] = [
    [112, 82, 66],
    [138, 96, 68],
    [160, 114, 76],
    [180, 142, 98],
    [150, 138, 120],
];
/// Kimberley's walls: red soil and yellow shale at the top, grey lava under it.
const KIMBERLEY: [Colour; 7] = [
    [164, 104, 68],
    [186, 158, 112],
    [146, 138, 118],
    [116, 114, 106],
    [98, 99, 96],
    [118, 115, 106],
    [92, 94, 92],
];
const RUBBLE: [Colour; 2] = [[132, 112, 92], [112, 108, 98]];
const LAKE: Colour = [44, 92, 78];
const TIMBER: Colour = [118, 92, 66];
const STEEL: Colour = [104, 112, 116];
const DARK: Colour = [46, 44, 44];
const TIN: Colour = [168, 170, 166];
const SOOT: Colour = [74, 60, 52];
const BRICK: Colour = [150, 82, 60];
const EMBER: Colour = [238, 122, 40];
const PLANK: Colour = [150, 124, 92];
const FALU_RED: Colour = [136, 44, 34];

/// The pit `[radius, depth]` with what stands round it.
pub(super) fn build([radius, depth]: [f32; 2], sheer: SheerPit, lod: Lod) -> Model {
    let mut m = Model::default();
    let pit = Pit {
        radius,
        depth,
        falun: matches!(sheer.works, PitWorks::Windlasses | PitWorks::Slide),
    };
    // The floor under the rock that is drawn on it.
    let floor = 0.4 * radius;
    m.collide(Vec3::new(0., -depth - 0.7, 0.), Vec3::new(floor, 2., floor));
    pit.walls(&mut m, lod);
    if let Some(level) = sheer.water_m {
        pit.lake(&mut m, level, lod);
    }
    if lod == Lod::Far {
        return m;
    }
    match sheer.works {
        PitWorks::Windlasses => windlasses(&mut m, pit),
        PitWorks::Slide => slide(&mut m, pit, lod),
        PitWorks::Headgears => headgears(&mut m, pit),
        PitWorks::Idle => {}
        PitWorks::Platform => platform(&mut m, pit),
    }
    m
}

#[derive(Clone, Copy)]
struct Pit {
    radius: f32,
    depth: f32,
    falun: bool,
}

impl Pit {
    /// The ground at `turn` (radians from east, toward the south) and `u` of the way to the rim.
    fn ground(self, u: f32, turn: f32) -> Vec3 {
        let r = self.radius * u;
        Vec3::new(r * turn.cos(), crater_level(u, self.depth), r * turn.sin())
    }

    /// The drawn rock over it.
    fn rock(self, u: f32, turn: f32) -> Vec3 {
        let p = self.ground(u, turn);
        // Ribs and gullies run down the walls.
        let round = Vec3::new(turn.cos(), 0., turn.sin()) * self.radius * (u / 0.14).min(1.);
        let rib = noise(round * 0.055 + Vec3::Y * p.y * 0.012);
        let rough = 0.5 + 0.3 * rib + 0.2 * noise(p * 0.13);
        // It meets the ground at the rim.
        let edge = ((1. - u) / 0.04).clamp(0., 1.);
        p + Vec3::Y * (0.35 + (OVER_M[0] - 0.35 + OVER_M[1] * rough) * edge)
    }

    /// The rock's colours, and at which values of [`Pit::bed`] each gives way to the next.
    fn paint(self, floor: bool) -> (&'static [Colour], &'static [f32]) {
        if floor {
            (&RUBBLE, &[0.])
        } else if self.falun {
            (&FALUN, &[-0.55, -0.12, 0.3, 0.72])
        } else {
            (&KIMBERLEY, &[13., 46., 84., 112., 126., 158.])
        }
    }

    /// Where `p` lies among the rock's colours.
    fn bed(self, p: Vec3, floor: bool) -> f32 {
        let patch = noise(p * Vec3::new(0.05, 0.09, 0.05)) + 0.5 * noise(p * 0.21);
        if floor {
            patch
        } else if self.falun {
            // Stains drawn out down the wall.
            1.1 * noise(p * Vec3::new(0.036, 0.011, 0.036)) + 0.35 * patch
        } else {
            // Level beds, over lava from about 90 m down.
            -p.y + 5. * patch
        }
    }

    /// The colour of the rock at `p`.
    fn colour(self, p: Vec3) -> Colour {
        let (colours, ends) = self.paint(false);
        let bed = self.bed(p, false);
        colours[ends.iter().filter(|&&end| bed > end).count()]
    }

    fn walls(self, m: &mut Model, lod: Lod) {
        let (n, rows) = match lod {
            Lod::Full => (132, 30),
            Lod::Mid => (72, 18),
            Lod::Far => (36, 10),
        };
        // Close rows where the wall is steep.
        let u = |k: usize| {
            let t = k as f32 / rows as f32;
            if k == 0 { 0. } else { 0.14 + 0.86 * t }
        };
        let turn = |j: usize| TAU * (j % n) as f32 / n as f32;
        for k in 0..rows {
            let floor = u(k + 1) < 0.36;
            let (colours, ends) = self.paint(floor);
            for j in 0..n {
                let at = |k: usize, j: usize| {
                    let p = self.rock(u(k), turn(j));
                    (p, self.bed(p, floor))
                };
                let quad = [at(k, j), at(k + 1, j), at(k + 1, j + 1), at(k, j + 1)];
                for tri in [[0, 1, 2], [0, 2, 3]] {
                    if k == 0 && tri[2] == 3 {
                        continue;
                    }
                    let mut rest = tri.map(|i| quad[i]).to_vec();
                    for (i, c) in colours.iter().enumerate() {
                        let here = match ends.get(i) {
                            Some(&end) => {
                                let [below, above] = cut_at(&rest, end);
                                rest = above;
                                below
                            }
                            None => std::mem::take(&mut rest),
                        };
                        let ring: Vec<Vec3> = here.iter().map(|v| v.0).collect();
                        if ring.len() > 2 {
                            face(m.part(*c), &ring, Vec3::Y);
                        }
                    }
                }
            }
        }
        // The rock's body: down its outside against the uncut land, and under its floor.
        let under = m.part(RUBBLE[1]);
        let low = |p: Vec3| p.with_y(-self.depth - 1.);
        for j in 0..n {
            let (a, b) = (self.rock(1., turn(j)), self.rock(1., turn(j + 1)));
            face(under, &[a, b, low(b), low(a)], (a + b).with_y(0.));
            face(under, &[low(a), low(b), low(Vec3::ZERO)], Vec3::NEG_Y);
        }
    }

    /// How far out (of the radius) the ground lies `down` metres under the rim.
    fn reach(self, down: f32) -> f32 {
        let (mut lo, mut hi) = (0.32, 1.);
        for _ in 0..24 {
            let mid = 0.5 * (lo + hi);
            if -crater_level(mid, self.depth) > down {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        lo
    }

    /// Still water `level` metres under the rim.
    fn lake(self, m: &mut Model, level: f32, lod: Lod) {
        let r = self.radius * self.reach(level) + 3.;
        let n = if lod == Lod::Full { 64 } else { 32 };
        let was = m.set_finish(Finish::Pond);
        let part = m.part(LAKE);
        let at = |j: usize| {
            let t = TAU * j as f32 / n as f32;
            Vec3::new(r * t.cos(), -level, r * t.sin())
        };
        for j in 0..n {
            face(part, &[at(j), at(j + 1), Vec3::Y * -level], Vec3::Y);
        }
        m.set_finish(was);
        // The fly skims it.
        for i in 0..8 {
            let x = r * (2. * (i as f32 + 0.5) / 8. - 1.);
            let half = (r * r - x * x).sqrt();
            m.collide(
                Vec3::new(x, -level - 1.5, 0.),
                Vec3::new(0.25 * r, 3., 2. * half),
            );
        }
    }
}

/// A closed beam of timber or steel.
fn beam(m: &mut Model, c: Colour, a: Vec3, b: Vec3, r: f32) {
    m.part(c).prism(a, b, r);
}

/// Windlasses at the rim with their ropes down the wall, and fires against the rock: the miners
/// cracked it with heat until gunpowder came.
fn windlasses(m: &mut Model, pit: Pit) {
    let n = (pit.radius / 14.) as usize;
    for i in 0..n {
        let turn = TAU * (i as f32 + 0.3 * unit(7, i as u32)) / n as f32;
        let out = Vec3::new(turn.cos(), 0., turn.sin());
        let side = Vec3::new(-out.z, 0., out.x);
        let foot = pit.ground(1., turn) + out * 2. + Vec3::Y * 0.3;
        for s in [-1.5, 1.5] {
            for lean in [-0.8, 0.8] {
                let top = foot + side * s + Vec3::Y * 2.1;
                beam(m, TIMBER, foot + side * s + out * lean, top, 0.11);
            }
        }
        let axle = foot + Vec3::Y * 2.;
        beam(m, TIMBER, axle - side * 2., axle + side * 2., 0.22);
        m.collide(foot + Vec3::Y * 1.1, Vec3::new(3.4, 2.4, 3.4));
        // The rope goes over the lip and down to the kibble it lifts.
        let lip = pit.rock(0.97, turn) + Vec3::Y * 1.2;
        let u = 0.5 + 0.2 * unit(11, i as u32);
        let hang = pit.rock(u, turn) + Vec3::Y * 1.6;
        let rope = m.part(DARK);
        wire(rope, axle, lip, 0.05);
        wire(rope, lip, hang, 0.05);
        lathe(
            m.part(SOOT),
            hang.xz(),
            &[(0.42, hang.y - 1.), (0.55, hang.y)],
            8,
            0.,
        );
    }
    for i in 0..5 {
        let turn = TAU * (i as f32 + 0.4) / 5. + 0.4;
        let at = pit.rock(0.34, turn);
        for k in 0..5 {
            let a = TAU * k as f32 / 5.;
            let foot = at + Vec3::new(1.1 * a.cos(), -0.1, 1.1 * a.sin());
            beam(m, SOOT, foot, at + Vec3::Y * 1.7, 0.13);
        }
        lathe(
            m.part(EMBER),
            at.xz(),
            &[(0.7, at.y), (0.45, at.y + 0.8), (0., at.y + 1.6)],
            7,
            0.,
        );
        m.collide(at + Vec3::Y * 0.8, Vec3::new(2., 1.8, 2.));
    }
}

/// A jutting rock, its foot in the wall at `at`.
fn crag(part: &mut Builder, at: Vec3, size: Vec3, seed: u32) {
    let n = 7;
    let ring = |level: f32, share: f32, shift: u32| -> Vec<Vec3> {
        (0..n)
            .map(|k| {
                let t = TAU * k as f32 / n as f32;
                let r = share * (0.8 + 0.3 * unit(seed + shift, k as u32));
                at + Vec3::new(r * size.x * t.cos(), level * size.y, r * size.z * t.sin())
            })
            .collect()
    };
    let rings = [ring(-0.5, 0.5, 0), ring(0.1, 0.5, 1), ring(0.5, 0.36, 2)];
    for pair in rings.windows(2) {
        for k in 0..n {
            let j = (k + 1) % n;
            let quad = [pair[0][k], pair[0][j], pair[1][j], pair[1][k]];
            face(part, &quad[..3], quad[0] - at);
            face(part, &[quad[0], quad[2], quad[3]], quad[0] - at);
        }
    }
    face(part, &rings[2], Vec3::Y);
}

/// The Great Pit: broken ledges, the black mouths of old galleries, and the stair and the walk
/// that the miners took down the wall.
fn slide(m: &mut Model, pit: Pit, lod: Lod) {
    let full = lod == Lod::Full;
    for i in 0..if full { 74 } else { 40 } {
        let turn = TAU * unit(1687, i);
        let u = 0.42 + 0.44 * unit(1688, i);
        let at = pit.ground(u, turn);
        let size = Vec3::new(5., 4., 5.) * (0.7 + 1.3 * unit(1689, i));
        let c = pit.colour(at * 1.02);
        crag(m.part(c), at + Vec3::Y * 0.2 * size.y, size, 40 * i);
        m.collide(at + Vec3::Y * 0.2 * size.y, 0.9 * size);
    }
    // Galleries cut open by the fall, framed in timber.
    for i in 0..13 {
        let turn = TAU * (i as f32 + 0.5 * unit(61, i)) / 13.;
        let u = 0.5 + 0.28 * unit(62, i);
        let at = pit.ground(u, turn) + Vec3::Y * 1.6;
        let out = Vec3::new(turn.cos(), 0., turn.sin());
        let side = Vec3::new(-out.z, 0., out.x);
        let r = Quat::from_rotation_y(-turn);
        let inward = at - out * 1.4;
        m.part(FALUN[4])
            .cuboid(at + out * 0.6, Vec3::new(5., 5.2, 6.4), r);
        m.part(DARK)
            .cuboid(inward - out * 0.52, Vec3::new(0.12, 3., 2.6), r);
        for s in [-1.5, 1.5] {
            let foot = inward - out * 0.7 + side * s;
            beam(m, TIMBER, foot - Vec3::Y * 1.6, foot + Vec3::Y * 1.7, 0.17);
        }
        let cap = inward - out * 0.7 + Vec3::Y * 1.7;
        beam(m, TIMBER, cap - side * 1.9, cap + side * 1.9, 0.19);
        m.collide(at, Vec3::new(5.4, 5.2, 5.4));
    }
    if !full {
        return;
    }
    // The wooden stair from the south-east rim, landing by landing.
    let along = |i: usize| {
        let t = i as f32 / 12.;
        pit.rock(0.97 - 0.5 * t, 0.62 + 0.5 * t + 0.05 * (i % 2) as f32) + Vec3::Y * 0.9
    };
    for i in 0..12 {
        let (a, b) = (along(i), along(i + 1));
        let run = b - a;
        let side = Vec3::new(-run.z, 0., run.x).normalize_or(Vec3::X) * 0.8;
        let steps = 10;
        for k in 0..steps {
            let p = a + run * (k as f32 + 0.5) / steps as f32;
            beam(m, PLANK, p - side, p + side, 0.16);
        }
        for s in [-1., 1.] {
            beam(m, TIMBER, a + side * s, b + side * s, 0.09);
            let up = Vec3::Y * 1.05;
            wire(m.part(FALU_RED), a + side * s + up, b + side * s + up, 0.05);
        }
        block(
            m.part(PLANK),
            a - Vec3::new(1., 0.2, 1.),
            a + Vec3::new(1., 0., 1.),
        );
        beam(m, TIMBER, a - Vec3::Y * 3., a, 0.14);
    }
}

/// A headgear of four legs and two back stays `high` metres tall, its winding wheels on top, over
/// the shaft at `at`; the engine that turns them stands away along `away`.
fn headgear(m: &mut Model, at: Vec2, away: Vec2, high: f32) {
    let p = |along: f32, across: f32, y: f32| {
        let q = at + away * along + away.perp() * across;
        Vec3::new(q.x, y, q.y)
    };
    for (a, c) in [(-3., -2.6), (3., -2.6), (3., 2.6), (-3., 2.6)] {
        let (foot, head) = (p(a, c, 0.), p(0.45 * a, 0.6 * c, high));
        beam(m, TIMBER, foot, head, 0.28);
        m.collide(
            0.5 * (foot + head),
            (head - foot).abs() + Vec3::new(0.6, 0., 0.6),
        );
    }
    for i in 1..4 {
        let t = i as f32 / 4.;
        let (a, c, y) = (3. - 1.65 * t, 2.6 - 1.04 * t, high * t);
        for s in [-1., 1.] {
            beam(m, TIMBER, p(-a, s * c, y), p(a, s * c, y), 0.16);
            beam(m, TIMBER, p(s * a, -c, y), p(s * a, c, y), 0.16);
        }
    }
    for s in [-1., 1.] {
        beam(
            m,
            TIMBER,
            p(0.75 * high, 2.4 * s, 0.),
            p(1., 1.4 * s, high),
            0.28,
        );
    }
    let deck = p(0., 0., high);
    solid(m, TIMBER, deck, Vec3::new(4.6, 0.4, 4.6));
    for s in [-0.9, 0.9] {
        let hub = p(0., s, high + 1.9);
        let rim = |k: usize| {
            let t = TAU * k as f32 / 14.;
            p(1.6 * t.cos(), s, high + 1.9 + 1.6 * t.sin())
        };
        for k in 0..14 {
            wire(m.part(DARK), rim(k), rim(k + 1), 0.11);
            if k % 2 == 0 {
                wire(m.part(DARK), hub, rim(k), 0.05);
            }
        }
        // The rope to the engine.
        wire(m.part(DARK), p(0.6, s, high + 3.3), p(26., s, 4.4), 0.05);
        wire(m.part(DARK), p(-1.6, s, high + 1.9), p(-1.6, s, 0.4), 0.05);
    }
    m.collide(deck + Vec3::Y * 2., Vec3::new(3.6, 3.6, 3.6));
}

/// Kimberley about 1900: the engine house of a shaft under corrugated iron, its stack beside it.
fn engine_house(m: &mut Model, at: Vec2, along_x: bool) {
    let half = if along_x {
        Vec2::new(8., 5.)
    } else {
        Vec2::new(5., 8.)
    };
    let at3 = |x: f32, y: f32, z: f32| Vec3::new(at.x + x, y, at.y + z);
    solid(
        m,
        BRICK,
        at3(0., 3., 0.),
        Vec3::new(2. * half.x, 6., 2. * half.y),
    );
    // A gabled roof along the longer side.
    let end = |s: f32| {
        if along_x {
            [
                at3(s * (half.x + 0.4), 5.9, -half.y - 0.4),
                at3(s * (half.x + 0.4), 9., 0.),
                at3(s * (half.x + 0.4), 5.9, half.y + 0.4),
            ]
        } else {
            [
                at3(-half.x - 0.4, 5.9, s * (half.y + 0.4)),
                at3(0., 9., s * (half.y + 0.4)),
                at3(half.x + 0.4, 5.9, s * (half.y + 0.4)),
            ]
        }
    };
    let (a, b) = (end(-1.), end(1.));
    let roof = m.part(TIN);
    let out = |p: Vec3| Vec3::new(p.x - at.x, 2., p.z - at.y);
    face(roof, &[a[0], a[1], b[1], b[0]], out(a[0].lerp(b[0], 0.5)));
    face(roof, &[a[2], a[1], b[1], b[2]], out(a[2].lerp(b[2], 0.5)));
    face(roof, &a, a[1] - b[1]);
    face(roof, &b, b[1] - a[1]);
    face(roof, &[a[0], a[2], b[2], b[0]], Vec3::NEG_Y);
    m.collide(at3(0., 7., 0.), Vec3::new(1.4 * half.x, 2.6, 1.4 * half.y));
    let stack = at
        + if along_x {
            Vec2::new(0., 8.6)
        } else {
            Vec2::new(8.6, 0.)
        };
    lathe(
        m.part(BRICK),
        stack,
        &[(1.6, 0.), (1.05, 24.), (1.35, 24.4), (1.35, 25.4)],
        12,
        0.,
    );
    m.collide(Vec3::new(stack.x, 12.7, stack.y), Vec3::new(2.4, 25.4, 2.4));
}

/// Kimberley's works on the rim: three shafts' headgears, and stagings with the wires on which
/// tubs of blue ground ran up out of the pit.
fn headgears(m: &mut Model, pit: Pit) {
    let r = pit.radius;
    for (turn, high) in [(0.42_f32, 26.), (2.7, 22.), (5.2, 24.)] {
        let away = Vec2::from_angle(turn);
        headgear(m, away * (r + 24.), away, high);
        engine_house(m, away * (r + 58.), away.x.abs() > away.y.abs());
    }
    for i in 0..4 {
        let turn = 1.15 + 0.32 * i as f32;
        let out = Vec2::from_angle(turn);
        let side = out.perp();
        let foot = out * (r + 7.);
        let at = |a: f32, s: f32, y: f32| {
            let p = foot + out * a + side * s;
            Vec3::new(p.x, y, p.y)
        };
        for (a, s) in [(-2., -4.), (2., -4.), (2., 4.), (-2., 4.)] {
            beam(m, TIMBER, at(a, s, 0.), at(a, s, 9.5), 0.2);
        }
        for y in [3.2, 6.3, 9.5] {
            let q = Quat::from_rotation_y(-turn);
            m.part(PLANK)
                .cuboid(at(0., 0., y), Vec3::new(4.6, 0.2, 8.6), q);
        }
        m.collide(at(0., 0., 4.8), Vec3::new(8., 9.8, 8.));
        for s in [-3., -1., 1., 3.] {
            let head = at(-2., s, 9.9);
            let low = pit.rock(0.3, turn + 0.012 * s) + Vec3::Y * 1.5;
            wire(m.part(DARK), head, low, 0.06);
            // A tub on its way up.
            let t = 0.2 + 0.6 * unit(1871, (10 * i) as u32 + (s + 3.) as u32);
            let p = head.lerp(low, t) - Vec3::Y * 0.7;
            m.part(SOOT)
                .cuboid(p, Vec3::new(1.5, 0.9, 1.1), Quat::from_rotation_y(-turn));
        }
    }
}

/// The platform that takes visitors out over the edge on the west side.
fn platform(m: &mut Model, pit: Pit) {
    let r = pit.radius;
    let deck = 4.6;
    // The way up from the rim, and the deck out over the drop: open between its rails.
    let ways = [[-r - 34., -r + 26., 1.6], [-r + 10., -r + 26., 5.]];
    for [x0, x1, half] in ways {
        solid(
            m,
            PLANK,
            Vec3::new(0.5 * (x0 + x1), deck - 0.15, 0.),
            Vec3::new(x1 - x0, 0.3, 2. * half),
        );
    }
    for s in [-1., 1.] {
        let post = |m: &mut Model, x: f32, z: f32| {
            beam(
                m,
                STEEL,
                Vec3::new(x, deck, z),
                Vec3::new(x, deck + 1.15, z),
                0.05,
            );
        };
        let rail = |m: &mut Model, x0: f32, x1: f32, z: f32| {
            for y in [0.4, 0.78, 1.15] {
                let at = |x: f32| Vec3::new(x, deck + y, z);
                wire(m.part(STEEL), at(x0), at(x1), 0.04);
            }
        };
        rail(m, -r - 34., -r + 10., 1.6 * s);
        rail(m, -r + 10., -r + 26., 5. * s);
        for i in 0..15 {
            post(m, -r - 34. + 3. * i as f32, 1.6 * s);
        }
        for i in 0..6 {
            post(m, -r + 10.6 + 3. * i as f32, 5. * s);
        }
        // The girders under it, and the struts back to the rock.
        let at = |x: f32, y: f32| Vec3::new(x, y, 1.5 * s);
        beam(
            m,
            STEEL,
            at(-r - 34., deck - 0.6),
            at(-r + 26., deck - 0.6),
            0.3,
        );
        beam(m, STEEL, at(-r + 24., deck - 0.8), at(-r - 3., 0.2), 0.3);
        for x in [-r - 32., -r - 18., -r - 4.] {
            beam(m, STEEL, at(x, 0.), at(x, deck - 0.6), 0.24);
        }
    }
    for y in [0.4, 0.78, 1.15] {
        let at = |z: f32| Vec3::new(-r + 26., deck + y, z);
        wire(m.part(STEEL), at(-5.), at(5.), 0.04);
    }
    // The shade over the end.
    solid(
        m,
        TIN,
        Vec3::new(-r + 18., deck + 3.4, 0.),
        Vec3::new(12., 0.18, 8.),
    );
    for (x, z) in [(12.6, -3.6), (12.6, 3.6), (23.4, -3.6), (23.4, 3.6)] {
        let at = |y: f32| Vec3::new(-r + x, y, z);
        beam(m, STEEL, at(deck), at(deck + 3.3), 0.1);
    }
    // The foot of the way up.
    for i in 0..10 {
        let (x, y) = (-r - 34. - 0.9 * i as f32, deck - 0.46 * i as f32);
        solid(
            m,
            PLANK,
            Vec3::new(x - 0.45, 0.5 * y, 0.),
            Vec3::new(0.9, y, 3.2),
        );
    }
}

#[cfg(test)]
#[path = "old_pits_tests.rs"]
mod tests;
