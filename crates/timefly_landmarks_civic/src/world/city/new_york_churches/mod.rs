//! Five of New York's churches, each as it stood in each of its building stages: Trinity on
//! Broadway and the church it took the place of, St. Paul's Chapel, Old St. Patrick's, Riverside
//! and St. John the Divine.
//!
//! The plans and most heights are OpenStreetMap's, turned so that `+x` runs along the church
//! ([`Hall`]); the fronts follow photographs. Each model's file says what is a guess.
mod divine;
mod old_st_patricks;
mod riverside;
mod st_pauls;
#[cfg(test)]
mod tests;
mod trinity;

use super::*;
use crate::castles::section;
use crate::models::Side;
use crate::ornament::Panel;
use crate::parts::{lathe, round_colliders, slab};
use crate::stained::{Glass, Stained};
use facade::{Head, Opening, Wall};

/// Where the middle of `name`'s footprint lies in its own frame, whose origin is the tower's foot
/// or the middle of a door.
fn middle(name: &str) -> Vec2 {
    match name {
        "trinity-church" => Vec2::new(-24.5, 3.7),
        "riverside-church" => Vec2::new(4.6, 11.3),
        "cathedral-of-st-john-the-divine" => Vec2::new(-1.4, -7.4),
        _ => Vec2::ZERO,
    }
}

pub(super) fn build(s: &mut Site, name: &str) -> Option<()> {
    let mut done = None;
    s.placed(-middle(name), 0., |s| done = draw(s, name));
    s.m.one_finish_a_colour();
    s.m.batch_flat_parts();
    done
}

fn draw(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "trinity-church" => trinity::draw(s)?,
        "st-pauls-chapel" => st_pauls::draw(s)?,
        "old-st-patricks-cathedral" => old_st_patricks::draw(s)?,
        "cathedral-of-st-john-the-divine" => divine::draw(s)?,
        "riverside-church" => riverside::draw(s),
        "riverside-church-parish-house" => riverside::parish_house(s),
        _ => return None,
    }
    Some(())
}

/// The way a roof's ridge runs.
#[derive(Clone, Copy, PartialEq)]
enum Along {
    X,
    Z,
}

/// The lowest and highest points of the convex `line` at `u`.
fn span(line: &[Vec2], u: f32) -> [f32; 2] {
    let mut y = [f32::INFINITY, f32::NEG_INFINITY];
    for (i, &p) in line.iter().enumerate() {
        let q = line[(i + 1) % line.len()];
        if (p.x - u) * (q.x - u) <= 0. && p.x != q.x {
            let at = p.y + (q.y - p.y) * (u - p.x) / (q.x - p.x);
            y = [y[0].min(at), y[1].max(at)];
        }
    }
    y
}

/// A solid with the convex cross section `line` (across, up) from `a` to `b`.
fn extrude(s: &mut Site, c: Colour, along: Along, [a, b]: [f32; 2], line: &[Vec2]) {
    match along {
        Along::X => slab(s.m.part(c), a, b, line),
        Along::Z => section(&mut s.m, c, line, a, b),
    }
    let lo = line.iter().map(|p| p.x).fold(f32::INFINITY, f32::min);
    let hi = line.iter().map(|p| p.x).fold(f32::NEG_INFINITY, f32::max);
    let n = ((hi - lo) / 2.).ceil().clamp(1., 12.);
    for i in 0..n as usize {
        let u = lo + (hi - lo) * (i as f32 + 0.5) / n;
        let [foot, top] = span(line, u);
        let (mid, y) = (0.5 * (a + b), 0.5 * (foot + top));
        let (across, long, high) = ((hi - lo) / n, b - a, top - foot);
        match along {
            Along::X => {
                s.m.collide(Vec3::new(mid, y, u), Vec3::new(long, high, across));
            }
            Along::Z => {
                s.m.collide(Vec3::new(u, y, mid), Vec3::new(across, high, long));
            }
        }
    }
}

/// An upright solid of `n` sides about `p`, one of them square to each axis, from a profile of
/// `(half its width, height)`.
fn turned(s: &mut Site, c: Colour, p: [f32; 2], n: usize, profile: &[(f32, f32)]) {
    let grow = 1. / (PI / n as f32).cos();
    let line: Vec<_> = profile.iter().map(|&(half, y)| (half * grow, y)).collect();
    lathe(s.m.part(c), p.into(), &line, n, PI / n as f32);
    // A long slope is several short ones to whoever flies into it.
    let mut steps = vec![profile[0]];
    for w in profile.windows(2) {
        let k = ((w[1].0 - w[0].0).abs() / 0.6).ceil().max(1.) as usize;
        steps.extend((1..=k).map(|i| {
            let t = i as f32 / k as f32;
            (
                w[0].0 + (w[1].0 - w[0].0) * t,
                w[0].1 + (w[1].1 - w[0].1) * t,
            )
        }));
    }
    round_colliders(&mut s.m, p.into(), &steps);
}

/// A square pinnacle `wide` across: its shaft from `lo` to `shoulder` and its point.
fn pinnacle(s: &mut Site, c: Colour, p: [f32; 2], wide: f32, [lo, shoulder, tip]: [f32; 3]) {
    let half = 0.5 * wide;
    if s.near() {
        let rise = (tip - shoulder).min(wide);
        let line = [
            (half, lo),
            (half, shoulder),
            (1.25 * half, shoulder),
            (1.25 * half, shoulder + 0.18 * rise),
            (0.85 * half, shoulder + 0.3 * rise),
            (0., tip),
        ];
        turned(s, c, p, 4, &line);
    } else {
        turned(s, c, p, 4, &[(half, lo), (half, shoulder), (0., tip)]);
    }
}

/// A gabled hall: four walls and a roof of two slopes.
#[derive(Clone, Copy)]
struct Hall {
    along: Along,
    /// Its ends, along the ridge.
    run: [f32; 2],
    /// Its sides, across it.
    across: [f32; 2],
    foot: f32,
    eaves: f32,
    ridge: f32,
    /// How far the roof stands out over the sides.
    eave: f32,
}

impl Hall {
    fn rect(&self) -> [f32; 4] {
        let [a, b] = self.run;
        let [c, d] = self.across;
        match self.along {
            Along::X => [0.5 * (a + b), 0.5 * (c + d), b - a, d - c],
            Along::Z => [0.5 * (c + d), 0.5 * (a + b), d - c, b - a],
        }
    }

    /// Its gable's outline over the eaves, `out` of the walls and `up` over the roof.
    fn gable(&self, out: f32, up: f32) -> Vec<Vec2> {
        let [c, d] = self.across;
        let half = 0.5 * (d - c);
        let lift = up * (1. + ((self.ridge - self.eaves) / half).powi(2)).sqrt();
        let slope = (self.ridge - self.eaves) / half;
        let edge = self.eaves - out * slope + lift;
        let mut line = vec![
            Vec2::new(d + out, edge),
            Vec2::new(0.5 * (c + d), self.ridge + lift),
            Vec2::new(c - out, edge),
        ];
        if lift > 0. {
            line.extend([Vec2::new(c, self.eaves), Vec2::new(d, self.eaves)]);
        }
        line
    }

    /// The walls, the roof and a gable at each end that stands `coping` over the slopes.
    fn draw(&self, s: &mut Site, wall: Colour, roof: Colour, coping: f32) {
        s.with_finish(Finish::Stone, |s| {
            s.block(wall, self.rect(), self.foot, self.eaves);
            let [a, b] = self.run;
            for ends in [[a, a + 0.6], [b - 0.6, b]] {
                extrude(s, wall, self.along, ends, &self.gable(0., coping));
            }
        });
        let ends = [self.run[0] + 0.6, self.run[1] - 0.6];
        extrude(s, roof, self.along, ends, &self.gable(self.eave, 0.));
    }

    /// The face that looks along `out`, one of the axes.
    fn wall(&self, out: Vec2, lod: Lod) -> Wall {
        let [x, z, l, w] = self.rect();
        let at = Vec2::new(x, z) + out * 0.5 * Vec2::new(l, w);
        Wall { at, out, lod }
    }
}

/// How far along `wall` the point `p` lies.
fn along(wall: &Wall, p: [f32; 2]) -> f32 {
    (Vec2::from(p) - wall.at).dot(Vec2::new(wall.out.y, -wall.out.x))
}

/// A run of windows of one kind: their stone, their glass and how many lights each has.
#[derive(Clone, Copy)]
struct Tracery {
    /// The stone or wood between the lights, and the moulding round the whole.
    bars: Colour,
    trim: Colour,
    glass: Glass,
    lights: usize,
}

impl Tracery {
    fn stained(&self, s: &Site) -> Stained {
        // From outside the glass is dark, and needs less than from within.
        let lod = match s.lod {
            Lod::Full => Lod::Mid,
            lod => lod,
        };
        Stained::new(Side::Outside, lod, self.bars, self.glass)
    }

    /// A pointed window under a moulding, its sill's middle `u` along the wall and `sill` up.
    fn lancet(&self, s: &mut Site, wall: &Wall, [u, sill]: [f32; 2], [wide, high]: [f32; 2]) {
        let mut glass = self.stained(s);
        let at = Panel::wall(wall.point(u, sill, 0.03), point(wall.out, 0.));
        glass.window(&at, [wide, high], self.lights);
        glass.draw(&mut s.m);
        hood(s, self.trim, wall, [u, sill], [wide, high], Head::Pointed);
    }

    /// A rose of `petals` in a round moulding, its middle `u` along the wall and `y` up.
    fn rose(&self, s: &mut Site, wall: &Wall, [u, y]: [f32; 2], r: f32, petals: usize) {
        let mut glass = self.stained(s);
        let middle = Panel::wall(wall.point(u, y, 0.05), point(wall.out, 0.));
        glass.rose(&middle, r, petals, 0.);
        glass.draw(&mut s.m);
        if !s.near() {
            return;
        }
        let n = s.steps(28, 14, 8);
        let part = s.m.part(self.trim);
        for k in 0..n {
            let at = |k: usize, r: f32, off: f32| {
                let v = radial(k, n) * r;
                wall.point(u + v.x, y + v.y, off)
            };
            let ring = [
                at(k, r, 0.3),
                at(k + 1, r, 0.3),
                at(k + 1, 1.14 * r, 0.3),
                at(k, 1.14 * r, 0.3),
            ];
            face(part, &ring, point(wall.out, 0.));
            let rim = [
                at(k, 1.14 * r, 0.),
                at(k + 1, 1.14 * r, 0.),
                ring[2],
                ring[3],
            ];
            let away = at(k, 2. * r, 0.) - at(k, r, 0.);
            face(part, &rim, away);
        }
    }
}

/// A moulding round an opening and the sill under it.
fn hood(
    s: &mut Site,
    trim: Colour,
    wall: &Wall,
    [u, sill]: [f32; 2],
    [wide, high]: [f32; 2],
    head: Head,
) {
    if !s.near() {
        return;
    }
    let t = (0.12 * wide).clamp(0.16, 0.6);
    let part = s.m.part(trim);
    let o = Opening::new(u, wide, sill, sill + high, head);
    wall.frame(part, o, t, 0.22);
    // A door has no sill.
    if sill > 1.2 * t {
        let half = 0.5 * wide + t;
        wall.rib(part, [u - half, u + half], [sill - 1.2 * t, sill], 0.3);
    }
}

/// The two sloping cornices of a gable `half` wide each way that climbs `rise` from `foot`: from
/// `lo` to `hi` over its slopes, and from `back` to `out` off the wall.
fn raking(
    s: &mut Site,
    c: Colour,
    wall: &Wall,
    [half, foot, rise]: [f32; 3],
    [lo, hi]: [f32; 2],
    [back, out]: [f32; 2],
) {
    let part = s.m.part(c);
    for side in [-1.0_f32, 1.] {
        let at =
            |t: f32, y: f32, off: f32| wall.point(side * half * (1. - t), foot + rise * t + y, off);
        let strip = |a: [f32; 2], b: [f32; 2]| {
            [
                at(0., a[0], a[1]),
                at(1., a[0], a[1]),
                at(1., b[0], b[1]),
                at(0., b[0], b[1]),
            ]
        };
        let ahead = point(wall.out, 0.);
        face(part, &strip([lo, out], [hi, out]), ahead);
        face(part, &strip([lo, back], [hi, back]), -ahead);
        face(part, &strip([hi, back], [hi, out]), Vec3::Y);
        face(part, &strip([lo, back], [lo, out]), Vec3::NEG_Y);
    }
}

/// Something that stands out of a wall and is solid: from `u[0]` to `u[1]` along it.
fn proud(s: &mut Site, c: Colour, wall: &Wall, u: [f32; 2], y: [f32; 2], out: f32) {
    wall.rib(s.m.part(c), u, y, out);
    let [a, b] = [wall.point(u[0], y[0], 0.), wall.point(u[1], y[1], out)];
    s.m.collide(0.5 * (a + b), (a - b).abs());
}

/// A buttress `wide` across in stages of `(how far it stands out, how high it goes)`, each with
/// a sloping top.
fn buttress(s: &mut Site, c: Colour, wall: &Wall, u: f32, wide: f32, stages: &[[f32; 2]]) {
    s.with_finish(Finish::Stone, |s| {
        let mut lo = 0.;
        for (i, &[out, top]) in stages.iter().enumerate() {
            let run = [u - 0.5 * wide, u + 0.5 * wide];
            proud(s, c, wall, run, [lo, top], out);
            let next = stages.get(i + 1).map_or(0., |n| n[0]);
            if s.near() {
                let rise = top + 1.1 * (out - next);
                let at = |i: usize, off: f32, y: f32| wall.point(run[i], y, off);
                let slope = [
                    at(0, out, top),
                    at(1, out, top),
                    at(1, next, rise),
                    at(0, next, rise),
                ];
                let part = s.m.part(c);
                face(part, &slope, point(wall.out, 1.));
                for i in [0, 1] {
                    let side = wall.point(run[i], 0., 0.) - wall.point(u, 0., 0.);
                    let cheek = [at(i, out, top), at(i, next, rise), at(i, next, top)];
                    face(part, &cheek, side);
                }
            }
            lo = top;
        }
    });
}

/// A gilded cross, its arms along `x` or `z`.
fn cross(s: &mut Site, c: Colour, [x, z]: [f32; 2], [lo, hi]: [f32; 2], arms: Along) {
    let r = 0.05 * (hi - lo);
    s.beam(c, Vec3::new(x, lo, z), Vec3::new(x, hi, z), r);
    let reach = 0.32 * (hi - lo);
    let half = match arms {
        Along::X => Vec3::X * reach,
        Along::Z => Vec3::Z * reach,
    };
    let at = Vec3::new(x, lo + 0.68 * (hi - lo), z);
    s.beam(c, at - half, at + half, r);
}
