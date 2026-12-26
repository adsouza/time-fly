//! Shared Persian palette constants and `Site` column/room/tree/rock helpers.

use super::anatolia::arch;
use super::greek::TIMBER;
use super::*;
use crate::parts::triangulate;
use crate::parts::{lathe_caps, lathe_sides};
use crate::sculpt::surface;

pub const MUD: Colour = [190, 162, 120];
pub const PLASTER: Colour = [220, 204, 170];
pub const LEAF: Colour = [74, 104, 58];

impl Site<'_> {
    pub fn post(&mut self, c: Colour, p: Vec2, profile: &[(f32, f32)], n: usize) {
        let side = if n > 8 {
            self.m.round_part(c)
        } else {
            self.m.part(c)
        };
        lathe_sides(side, p, profile, n, 0.);
        lathe_caps(self.m.part(c), p, profile, n, 0.);
        let r = profile.iter().map(|q| q.0).fold(0., f32::max);
        let (lo, hi) = (profile[0].1, profile[profile.len() - 1].1);
        self.m.collide(
            point(p, 0.5 * (lo + hi)),
            Vec3::new(1.8 * r, hi - lo, 1.8 * r),
        );
    }

    pub fn room(
        &mut self,
        c: Colour,
        [x, z, l, w]: [f32; 4],
        t: f32,
        [lo, hi]: [f32; 2],
        doors: [[f32; 2]; 4],
    ) {
        for (i, [wide, tall]) in doors.into_iter().enumerate() {
            let side = if i % 2 == 0 { -1. } else { 1. };
            let (long, across) = if i < 2 { (w, l) } else { (l - 2. * t, w) };
            let off = side * 0.5 * (across - t);
            let mut wall = |u: f32, len: f32, lo: f32, hi: f32| {
                if len <= 0.01 || hi <= lo {
                    return;
                }
                let at = if i < 2 {
                    [x + off, z + u, t, len]
                } else {
                    [x + u, z + off, len, t]
                };
                self.block(c, at, lo, hi);
            };
            if wide <= 0. {
                wall(0., long, lo, hi);
                continue;
            }
            let part = 0.5 * (long - wide);
            for s in [-1., 1.] {
                wall(s * 0.5 * (wide + part), part, lo, hi);
            }
            wall(0., wide, lo + tall, hi);
        }
    }

    pub fn tree(&mut self, p: Vec2, lo: f32, h: f32) {
        self.post(
            TIMBER,
            p,
            &[(0.05 * h, lo), (0.04 * h, lo + 0.4 * h)],
            self.steps(5, 4, 3),
        );
        let r = 0.26 * h;
        let n = self.steps(8, 6, 4);
        let crown = [
            (0.4 * r, lo + 0.32 * h),
            (r, lo + 0.55 * h),
            (0.75 * r, lo + 0.82 * h),
            (0., lo + h),
        ];
        self.post(LEAF, p, &crown, n);
    }

    pub fn rock_skin(
        &mut self,
        rock: impl Fn(Vec3) -> f32,
        [lo, hi]: [Vec3; 2],
        cell: f32,
        tones: [Colour; 3],
        turf: Option<(f32, Colour)>,
    ) {
        let skin = surface(&rock, lo, hi, cell);
        for (tone, c) in skin.by_openness(&rock, 2.6).into_iter().zip(tones) {
            for t in tone {
                let up = (t[1] - t[0]).cross(t[2] - t[0]).normalize_or_zero().y;
                let c = match turf {
                    Some((lo, green)) if up > 0.9 && t[0].y > lo => green,
                    _ => c,
                };
                self.m.smooth_part(c).add(&t, &[[0, 1, 2]]);
            }
        }
    }

    pub fn solid_rock(&mut self, half: Vec2, high: f32, cell: f32, rock: impl Fn(Vec3) -> f32) {
        let n = (half / cell).as_ivec2();
        let top = (2. * high) as i32;
        for i in -n.x..n.x {
            for k in -n.y..n.y {
                let p = (Vec2::new(i as f32, k as f32) + 0.5) * cell;
                let mut from: Option<f32> = None;
                for j in 0..=top {
                    let y = 0.5 * j as f32;
                    let inside = j < top && rock(point(p, y)) < 0.;
                    match (inside, from) {
                        (true, None) => from = Some(y),
                        (false, Some(lo)) => {
                            if y - lo > 0.4 {
                                let size = Vec3::new(cell, y - lo, cell);
                                self.m.collide(point(p, 0.5 * (lo + y)), size);
                            }
                            from = None;
                        }
                        _ => (),
                    }
                }
            }
        }
    }

    pub fn door_frame(
        &mut self,
        c: Colour,
        p: Vec2,
        turned: bool,
        lo: f32,
        [wide, tall]: [f32; 2],
    ) {
        let t = 0.32 * wide;
        let lay = |u: f32, l: f32| {
            if turned {
                [p.x, p.y + u, 1.1 * t, l]
            } else {
                [p.x + u, p.y, l, 1.1 * t]
            }
        };
        for side in [-1., 1.] {
            self.block(c, lay(side * 0.5 * (wide + t), t), lo, lo + tall);
        }
        self.block(c, lay(0., wide + 2.3 * t), lo + tall, lo + tall + 1.1 * t);
    }

    pub fn teeth(&mut self, c: Colour, [x, z, l, w]: [f32; 4], y: f32, gap: f32) {
        let k = 0.3 * gap;
        for side in [-1., 1.] {
            if !self.full() {
                self.block(c, [x, z + side * 0.5 * (w - k), l, k], y, y + 0.7 * k);
                self.block(c, [x + side * 0.5 * (l - k), z, k, w], y, y + 0.7 * k);
                continue;
            }
            for (long, on_x) in [(l, true), (w, false)] {
                let n = (long / gap).round().max(2.) as usize;
                for i in 0..n {
                    let u = long * ((i as f32 + 0.5) / n as f32 - 0.5);
                    let at = if on_x {
                        [x + u, z + side * 0.5 * (w - k), 2. * k, k]
                    } else {
                        [x + side * 0.5 * (l - k), z + u, k, 2. * k]
                    };
                    self.block(c, at, y, y + 1.2 * k);
                }
            }
        }
    }

    pub fn climb(&mut self, c: Colour, a: Vec3, b: Vec3, wide: f32, base: f32) {
        let mut n = self.steps(20, 10, 5);
        if a.y < 0.1 {
            // A first tread clears the ground.
            n = n.min((b.y / 0.62) as usize).max(1);
        }
        let way = b - a;
        let flat = way.xz().abs();
        for i in 0..n {
            let t = (i as f32 + 0.5) / n as f32;
            let p = a + way * t;
            let size = if flat.x > flat.y {
                [flat.x / n as f32, wide]
            } else {
                [wide, flat.y / n as f32]
            };
            self.block(
                c,
                [p.x, p.z, size[0], size[1]],
                base,
                a.y + way.y * (i as f32 + 1.) / n as f32,
            );
        }
    }

    pub fn cupola(&mut self, c: Colour, p: Vec2, lo: f32, r: f32, rise: f32) {
        let n = self.steps(10, 6, 4);
        let line = [
            (r, lo),
            (0.88 * r, lo + 0.5 * rise),
            (0.5 * r, lo + 0.87 * rise),
            (0., lo + rise),
        ];
        self.post(c, p, &line, n);
    }

    pub fn bay(
        &mut self,
        c: Colour,
        p: Vec2,
        lo: f32,
        [wide, crown, top]: [f32; 3],
        [pier, deep]: [f32; 2],
        pointed: bool,
    ) {
        let half = 0.5 * (wide + pier);
        let mut line = vec![
            Vec2::new(-half, 0.),
            Vec2::new(-half, top - lo),
            Vec2::new(half, top - lo),
            Vec2::new(half, 0.),
        ];
        line.extend(arch(wide, crown - lo, pointed, self.steps(6, 3, 2)));
        self.pierced(c, point(p, lo), Vec2::X, &line, deep);
        for side in [-1., 1.] {
            let x = p.x + side * (half - 0.25 * pier);
            self.m.collide(
                Vec3::new(x, 0.5 * (lo + top), p.y),
                Vec3::new(0.5 * pier, top - lo, deep),
            );
        }
        self.m.collide(
            Vec3::new(p.x, 0.5 * (crown + top), p.y),
            Vec3::new(2. * half, top - crown, deep),
        );
    }

    pub fn pierced(&mut self, c: Colour, at: Vec3, way: Vec2, outline: &[Vec2], deep: f32) {
        let (along, out) = (point(way, 0.), point(way.perp(), 0.));
        let lay = |p: Vec2, d: f32| at + along * p.x + Vec3::Y * p.y + out * d;
        let part = self.m.part(c);
        for t in triangulate(outline) {
            for d in [-0.5 * deep, 0.5 * deep] {
                face(part, &t.map(|i| lay(outline[i], d)), out * d);
            }
        }
        let next = |i: usize| outline[(i + 1) % outline.len()];
        let area: f32 = (0..outline.len())
            .map(|i| outline[i].perp_dot(next(i)))
            .sum();
        for (i, &a) in outline.iter().enumerate() {
            let b = next(i);
            // To the right of an anticlockwise outline is out of it.
            let away = (a - b).perp() * area.signum();
            let (h, up) = (0.5 * deep, along * away.x + Vec3::Y * away.y);
            face(part, &[lay(a, -h), lay(b, -h), lay(b, h), lay(a, h)], up);
        }
    }
}
