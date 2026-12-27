//! One range of rooms: walls with rows of windows, a cornice, a roof with dormers, and chimneys.
use super::*;

/// The colours of a building.
#[derive(Clone, Copy)]
pub struct Walls {
    pub wall: Colour,
    pub trim: Colour,
    pub roof: Colour,
    pub pane: Colour,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Top {
    /// Four slopes up to a short ridge.
    Hip,
    /// Two slopes along the range's length.
    Gable,
    /// Steep below and shallow above.
    Mansard,
    /// Flat behind a rail of stone.
    Flat,
}

#[derive(Clone, Copy)]
pub struct Range<'a> {
    pub walls: Walls,
    /// Its middle and how long it is along `x` and along `z`.
    pub plan: [f32; 4],
    /// The foot of the walls, their top and the ridge's.
    pub foot: f32,
    pub eaves: f32,
    pub ridge: f32,
    pub top: Top,
    /// The sill and the height of each row of windows, how wide they are and how far apart.
    pub rows: &'a [[f32; 2]],
    pub wide: f32,
    pub bay: f32,
    pub arched: bool,
    pub dormers: bool,
    pub chimneys: usize,
}

impl Site<'_> {
    /// The flat shape of an arch, laid on a wall at `at` (the middle of its foot) that looks along
    /// `out`.
    pub fn light(&mut self, c: Colour, at: Vec3, out: Vec2, [wide, high]: [f32; 2], pointed: bool) {
        let line = super::anatolia::arch(wide, high, pointed, self.steps(4, 2, 1));
        let across = point(out.perp(), 0.);
        let base = at + point(out * 0.06, 0.);
        let part = self.m.part(c);
        for t in crate::parts::triangulate(&line) {
            face(
                part,
                &t.map(|i| base + across * line[i].x + Vec3::Y * line[i].y),
                point(out, 0.),
            );
        }
    }

    /// A small round pane of glass.
    pub fn medal(&mut self, c: Colour, at: Vec3, out: Vec2, r: f32) {
        let across = point(out.perp(), 0.);
        let line: Vec<_> = (0..8)
            .map(|i| {
                let v = radial(i, 8) * r;
                at + across * v.x + Vec3::Y * v.y
            })
            .collect();
        face(self.m.part(c), &line, point(out, 0.));
    }

    /// A pointed roof with `n` sides over `p`, in steps so that its boxes stay close to it.
    pub fn steep(&mut self, c: Colour, p: Vec2, [r, lo, hi]: [f32; 3], n: usize) {
        let k = self.steps(5, 3, 2);
        for i in 0..k {
            let at = |i: usize| i as f32 / k as f32;
            let foot = |t: f32| (r * (1. - t), lo + (hi - lo) * t);
            self.post(c, p, &[foot(at(i)), foot(at(i + 1))], n);
        }
    }

    /// Tall openings in the four sides of a square tower at `p`, `half` out: `[n, wide, lo, high]`.
    pub fn louvres(&mut self, p: Vec2, half: f32, [n, wide, lo, high]: [f32; 4], pointed: bool) {
        for out in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
            for i in 0..n as usize {
                let u = 2. * half * ((i as f32 + 0.5) / n - 0.5) * 0.72;
                let at = p + out * half + out.perp() * u;
                self.light(DARK, point(at, lo), out, [wide, high], pointed);
            }
        }
    }
}

impl Range<'_> {
    pub fn build(&self, s: &mut Site) {
        let w = self.walls;
        let [x, z, l, d] = self.plan;
        s.block(w.wall, self.plan, self.foot, self.eaves);
        if s.near() {
            s.block(
                w.trim,
                [x, z, l + 0.5, d + 0.5],
                self.eaves - 0.55,
                self.eaves + 0.15,
            );
            s.block(w.trim, [x, z, l + 0.3, d + 0.3], self.foot, self.foot + 0.9);
        }
        self.roof(s);
        for (out, long) in [
            (Vec2::Y, l),
            (Vec2::NEG_Y, l),
            (Vec2::X, d),
            (Vec2::NEG_X, d),
        ] {
            self.windows(s, out, long);
        }
        for i in 0..if s.near() {
            self.chimneys
        } else {
            self.chimneys.min(1)
        } {
            let t = (i as f32 + 0.5) / self.chimneys as f32 - 0.5;
            let p = if l >= d {
                [x + t * l * 0.9, z]
            } else {
                [x, z + t * d * 0.9]
            };
            let side = if l >= d { [1., 2.4] } else { [2.4, 1.] };
            s.block(
                w.trim,
                [p[0], p[1], side[0], side[1]],
                self.eaves,
                self.ridge + 1.6,
            );
        }
    }

    fn roof(&self, s: &mut Site) {
        let (c, [x, z, l, d]) = (self.walls.roof, self.plan);
        let (lo, hi) = (self.eaves + 0.1, self.ridge);
        let short = l.min(d);
        let hip = |k: f32| [(l - k * short).max(0.12 * l), (d - k * short).max(0.12 * d)];
        match self.top {
            Top::Hip => s.taper(c, [x, z, l + 0.6, d + 0.6], lo, hi, hip(0.94)),
            Top::Gable => {
                s.ridged(c, [x, z, l + 0.6, d + 0.6], lo, hi - lo);
            }
            Top::Mansard => {
                let mid = lo + 0.68 * (hi - lo);
                let shelf = hip(0.26);
                s.taper(c, [x, z, l + 0.4, d + 0.4], lo, mid, shelf);
                s.taper(c, [x, z, shelf[0], shelf[1]], mid, hi, hip(0.9));
            }
            Top::Flat => {
                s.block(self.walls.trim, [x, z, l - 0.6, d - 0.6], lo, hi);
            }
        }
    }

    /// The rows of windows on the side that looks along `out`, and the dormers over them.
    fn windows(&self, s: &mut Site, out: Vec2, long: f32) {
        let w = self.walls;
        let [x, z, l, d] = self.plan;
        let deep = 0.5 * if out.x == 0. { d } else { l };
        let coarse = if s.near() { 1. } else { 2. };
        let n = (long / (self.bay * coarse)).floor().max(1.) as usize;
        let across = out.perp();
        for i in 0..n {
            let u = ((i as f32 + 0.5) / n as f32 - 0.5) * (long - 0.4);
            let p = Vec2::new(x, z) + across * u + out * deep;
            for &[sill, high] in self.rows {
                let at = point(p, self.foot + sill);
                if s.full() {
                    let frame = [self.wide + 0.5, high + 0.35];
                    self.pane(s, w.trim, at - Vec3::Y * 0.12, out, frame, 0.);
                }
                self.pane(s, w.pane, at, out, [self.wide * coarse.sqrt(), high], 0.03);
            }
            if self.dormers && s.near() && i % 2 == 0 && long > 2. * self.bay {
                let q = p - out * 1.3;
                let side = if out.x == 0. { [1.8, 2.4] } else { [2.4, 1.8] };
                let lo = self.eaves;
                s.block(w.trim, [q.x, q.y, side[0], side[1]], lo, lo + 2.3);
                s.taper(
                    w.roof,
                    [q.x, q.y, side[0] + 0.3, side[1] + 0.3],
                    lo + 2.3,
                    lo + 3.4,
                    [0.2, 0.2],
                );
                if s.full() {
                    let at = point(q + out * 1.2, lo + 0.6);
                    self.pane(s, w.pane, at, out, [1.1, 1.5], 0.02);
                }
            }
        }
    }

    fn pane(&self, s: &mut Site, c: Colour, at: Vec3, out: Vec2, size: [f32; 2], off: f32) {
        let at = at + point(out * off, 0.);
        if self.arched {
            let line = super::anatolia::arch(size[0], size[1], false, s.steps(4, 2, 1));
            let across = point(out.perp(), 0.);
            let base = at + point(out * 0.06, 0.);
            let part = s.m.part(c);
            for t in crate::parts::triangulate(&line) {
                face(
                    part,
                    &t.map(|i| base + across * line[i].x + Vec3::Y * line[i].y),
                    point(out, 0.),
                );
            }
            return;
        }
        let (side, at) = (
            point(out.perp(), 0.) * 0.5 * size[0],
            at + point(out * 0.06, 0.),
        );
        let up = Vec3::Y * size[1];
        face(
            s.m.part(c),
            &[at - side, at + side, at + side + up, at - side + up],
            point(out, 0.),
        );
    }
}
