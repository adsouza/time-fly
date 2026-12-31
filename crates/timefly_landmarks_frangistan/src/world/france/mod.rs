//! The churches of France: a kit for long churches with aisles, vaults and a ring of
//! chapels, hollow so that the fly can go in, and what each of them has of its own.
use super::super::parts::triangulate;
use super::anatolia::arch;
use super::greek::order::spread;
use super::*;

mod albi;
pub(super) mod church;
pub(super) mod fronts;
mod gothic;
mod palaces;
mod romanesque;

use church::{Church, Look};

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "chartres-cathedral" => gothic::chartres(s),
        "reims-cathedral" => gothic::reims(s),
        "amiens-cathedral" => gothic::amiens(s),
        "bourges-cathedral" => gothic::bourges(s),
        "strasbourg-cathedral" => gothic::strasbourg(s),
        "albi-cathedral" => albi::cathedral(s),
        "vezelay-basilica" => romanesque::vezelay(s),
        "fontenay-abbey" => romanesque::fontenay(s),
        "saint-savin-abbey" => romanesque::savin(s),
        "conques-sainte-foy" => romanesque::conques(s),
        _ => return palaces::build(s, id),
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// The top of the paving over the pad.
pub(super) const LOW: f32 = 0.66;
pub(super) const DARK: Colour = [58, 56, 60];
pub(super) const FLAGS: Colour = [176, 168, 152];
pub(super) const TURF: Colour = [112, 134, 78];
pub(super) const LEAD: Colour = [124, 130, 136];
pub(super) const SLATE: Colour = [94, 100, 112];
pub(super) const COPPER: Colour = [128, 170, 148];
pub(super) const TILE: Colour = [158, 92, 66];
pub(super) const OAK: Colour = [96, 70, 48];
pub(super) const GOLD: Colour = [214, 176, 84];

/// How far to turn a part so that its front, `+z`, looks along `out`.
pub(super) fn facing(out: Vec2) -> f32 {
    (-out.x).atan2(out.y)
}

impl Site<'_> {
    /// The flat shape of an arch, laid on a wall at `at` (the middle of its foot) that looks along
    /// `out`.
    pub(in crate::world) fn light(
        &mut self,
        c: Colour,
        at: Vec3,
        out: Vec2,
        [wide, high]: [f32; 2],
        pointed: bool,
    ) {
        let line = arch(wide, high, pointed, self.steps(4, 2, 1));
        let across = point(out.perp(), 0.);
        let base = at + point(out * 0.06, 0.);
        let part = self.m.part(c);
        for t in triangulate(&line) {
            face(
                part,
                &t.map(|i| base + across * line[i].x + Vec3::Y * line[i].y),
                point(out, 0.),
            );
        }
    }

    /// A small round pane of glass.
    pub(in crate::world) fn medal(&mut self, c: Colour, at: Vec3, out: Vec2, r: f32) {
        let across = point(out.perp(), 0.);
        let line: Vec<_> = (0..8)
            .map(|i| {
                let v = radial(i, 8) * r;
                at + across * v.x + Vec3::Y * v.y
            })
            .collect();
        face(self.m.part(c), &line, point(out, 0.));
    }

    /// A round window of radius `r`: glass in rings of stone.
    pub(in crate::world) fn round_window(
        &mut self,
        c: Colour,
        glass: [Colour; 2],
        at: Vec3,
        out: Vec2,
        r: f32,
    ) {
        let n = self.steps(24, 12, 8);
        let across = point(out.perp(), 0.);
        let lay = |a: usize, r: f32, d: f32| {
            let v = radial(a, n) * r;
            at + across * v.x + Vec3::Y * v.y + point(out * d, 0.)
        };
        let mut ring = |c: Colour, [a, b]: [f32; 2], d: f32| {
            let part = self.m.part(c);
            for i in 0..n {
                let quad = [
                    lay(i, a, d),
                    lay(i, b, d),
                    lay(i + 1, b, d),
                    lay(i + 1, a, d),
                ];
                let quad = if a <= 0. { &quad[1..] } else { &quad[..] };
                let middle = [at + point(out * d, 0.), lay(i, b, d), lay(i + 1, b, d)];
                face(part, if a <= 0. { &middle } else { quad }, point(out, 0.));
            }
        };
        ring(glass[0], [0., 0.52 * r], 0.05);
        ring(glass[1], [0.52 * r, r], 0.05);
        ring(c, [r, 1.14 * r], 0.16);
        if self.near() {
            let mut ring = |[a, b]: [f32; 2]| {
                let part = self.m.part(c);
                for i in 0..n {
                    let quad = [
                        lay(i, a, 0.1),
                        lay(i, b, 0.1),
                        lay(i + 1, b, 0.1),
                        lay(i + 1, a, 0.1),
                    ];
                    face(part, &quad, point(out, 0.));
                }
            };
            ring([0.16 * r, 0.22 * r]);
            ring([0.52 * r, 0.6 * r]);
            for i in 0..self.steps(12, 8, 0) {
                let v = radial(i, self.steps(12, 8, 1));
                let p = |k: f32| {
                    at + across * v.x * k * r + Vec3::Y * v.y * k * r + point(out * 0.1, 0.)
                };
                self.rod(c, p(0.2), p(1.), 0.028 * r);
            }
        }
    }

    /// A slab cut to `outline` (away from the wall, and up) that stands out from a wall at `at` along
    /// `out`, `thick` through: a buttress or a flying arch.
    pub(in crate::world) fn fin(
        &mut self,
        c: Colour,
        at: Vec2,
        out: Vec2,
        outline: &[Vec2],
        thick: f32,
    ) {
        self.pierced(c, point(at, 0.), out, outline, thick);
    }

    /// Two slopes from a ridge along `x` at `ridge` down to `eaves`, `half` out on each side. The ridge
    /// runs between the first two ends and the eaves between the others.
    pub(in crate::world) fn slopes(
        &mut self,
        c: Colour,
        [top, foot]: [[f32; 2]; 2],
        half: f32,
        [eaves, ridge]: [f32; 2],
    ) {
        for side in [-1., 1.] {
            let at = |x: f32, t: f32, d: f32| {
                Vec3::new(x, ridge + (eaves - ridge) * t + d, side * half * t)
            };
            for (d, up) in [(0., Vec3::Y), (-0.3, Vec3::NEG_Y)] {
                face(
                    self.m.part(c),
                    &[
                        at(top[0], 0., d),
                        at(top[1], 0., d),
                        at(foot[1], 1., d),
                        at(foot[0], 1., d),
                    ],
                    up,
                );
            }
            let n = 4;
            for i in 0..n {
                let t = (i as f32 + 0.5) / n as f32;
                let [x0, x1] = [0, 1].map(|k| top[k] + (foot[k] - top[k]) * t);
                let size = Vec3::new(x1 - x0, (ridge - eaves) / n as f32 + 0.3, half / n as f32);
                self.m.collide(at(0.5 * (x0 + x1), t, -0.3), size);
            }
        }
    }

    /// The end of a roof: a triangle of wall `half` wide on each side, across `x` at `x`.
    pub(in crate::world) fn roof_end(
        &mut self,
        c: Colour,
        x: f32,
        half: f32,
        [lo, hi]: [f32; 2],
        thick: f32,
    ) {
        let line = [
            Vec2::new(-half, 0.),
            Vec2::new(half, 0.),
            Vec2::new(0., hi - lo),
        ];
        self.pierced(c, Vec3::new(x, lo, 0.), Vec2::Y, &line, thick);
        for (t, h) in [(0.75, 0.25), (0.4, 0.6)] {
            let tall = h * (hi - lo);
            self.m.collide(
                Vec3::new(x, lo + 0.5 * tall, 0.),
                Vec3::new(thick, tall, 2. * half * t),
            );
        }
    }

    /// A pointed roof with `n` sides over `p`, in steps so that its boxes stay close to it.
    pub(in crate::world) fn steep(&mut self, c: Colour, p: Vec2, [r, lo, hi]: [f32; 3], n: usize) {
        let k = self.steps(5, 3, 2);
        for i in 0..k {
            let at = |i: usize| i as f32 / k as f32;
            let foot = |t: f32| (r * (1. - t), lo + (hi - lo) * t);
            self.post(c, p, &[foot(at(i)), foot(at(i + 1))], n);
        }
    }

    /// Tall openings in the four sides of a square tower at `p`, `half` out: `[n, wide, lo, high]`.
    pub(in crate::world) fn louvres(
        &mut self,
        p: Vec2,
        half: f32,
        [n, wide, lo, high]: [f32; 4],
        pointed: bool,
    ) {
        for out in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
            for i in 0..n as usize {
                let u = 2. * half * ((i as f32 + 0.5) / n - 0.5) * 0.72;
                let at = p + out * half + out.perp() * u;
                self.light(DARK, point(at, lo), out, [wide, high], pointed);
            }
        }
    }
}
