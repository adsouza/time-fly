//! Shared East Asian timber hall palette, roof, pine, and easing helpers.

use super::greek::order::spread;
use super::japan_roof::{self as roof, Cover};
use super::*;

const LIME: Colour = [226, 218, 200];
const GREY_TILE: Colour = [96, 98, 96];
const SHADE: Colour = [52, 44, 40];
const PINE: Colour = [62, 88, 60];
const BARK: Colour = [96, 78, 60];

#[derive(Clone, Copy)]
pub struct Look {
    pub post: Colour,
    pub wall: Colour,
    pub tile: Colour,
}

/// What a Japanese building is made of.
#[derive(Clone, Copy)]
pub struct Style {
    pub post: Colour,
    pub wall: Colour,
    pub roof: Colour,
    /// What is on the roof: tiles, or layers of bark.
    pub laid: Finish,
    /// The gable's face and its boards.
    pub gable: Colour,
    pub trim: Colour,
}

/// 0 at `a`, 1 at `b`, with no corner at either.
pub fn eased(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

/// `n` openings `wide` across in the wall from `a` to `b` that looks to the right of the way
/// from one to the other, each from `y[0]` up to `y[1]`, drawn on its face.
pub fn openings_in(s: &mut Site, c: Colour, [a, b]: [Vec2; 2], n: usize, wide: f32, y: [f32; 2]) {
    let way = (b - a).normalize_or_zero();
    let out = -way.perp();
    let part = s.m.part(c);
    for i in 0..n {
        let p = a.lerp(b, (i as f32 + 0.5) / n as f32) + out * 0.07;
        let (u, v) = (p - way * 0.5 * wide, p + way * 0.5 * wide);
        let quad = [
            point(u, y[0]),
            point(v, y[0]),
            point(v, y[1]),
            point(u, y[1]),
        ];
        face(part, &quad, point(out, 0.));
    }
}

/// The four walls of `[x, z, l, w]`, each to the right of the way from its first corner.
pub fn sides([x, z, l, w]: [f32; 4]) -> [[Vec2; 2]; 4] {
    let at = |u: f32, v: f32| Vec2::new(x + 0.5 * u * l, z + 0.5 * v * w);
    let (a, b, c, d) = (at(-1., -1.), at(1., -1.), at(1., 1.), at(-1., 1.));
    [[a, b], [b, c], [c, d], [d, a]]
}

/// Windows `wide` across, about `gap` apart, on all four walls of a house.
pub fn glazed(s: &mut Site, c: Colour, at: [f32; 4], gap: f32, wide: f32, y: [f32; 2]) {
    for wall in sides(at) {
        let n = ((wall[1] - wall[0]).length() / gap).round().max(1.) as usize;
        openings_in(s, c, wall, n, wide, y);
    }
}

impl Site<'_> {
    /// A hipped roof that sags like cloth and turns up at its corners: `half` its eaves' half
    /// sizes, `ridge` the half length of its ridge along `x` (0 for a pyramid).
    pub fn swept_roof(
        &mut self,
        c: Colour,
        p: Vec2,
        half: Vec2,
        ridge: f32,
        [eaves, rise]: [f32; 2],
    ) {
        let (rows, cols) = (self.steps(5, 3, 2), self.steps(8, 4, 2));
        let lift = 0.09 * half.min_element() + 0.12;
        let top = Vec2::new(ridge, 0.);
        let at = |side: usize, u: f32, t: f32| {
            let h = half.lerp(top, t);
            let w = 2. * u - 1.;
            let q = match side {
                0 => Vec2::new(w * h.x, h.y),
                1 => Vec2::new(h.x, -w * h.y),
                2 => Vec2::new(-w * h.x, -h.y),
                _ => Vec2::new(-h.x, w * h.y),
            };
            let turned = lift * w.abs().powi(5) * (1. - t).powi(3);
            point(p + q, eaves + rise * (0.62 * t + 0.38 * t * t) + turned)
        };
        self.with_finish(Finish::RoofTile, |s| {
            for side in 0..4 {
                let out = [Vec2::Y, Vec2::X, Vec2::NEG_Y, Vec2::NEG_X][side];
                for i in 0..rows {
                    for j in 0..cols {
                        let n = [cols as f32, rows as f32];
                        let f = |a: usize, b: usize| {
                            at(side, (j + a) as f32 / n[0], (i + b) as f32 / n[1])
                        };
                        let quad = [f(0, 0), f(1, 0), f(1, 1), f(0, 1)];
                        for t in [[0, 1, 2], [0, 2, 3]] {
                            face(s.m.part(c), &t.map(|k: usize| quad[k]), point(out, 0.8));
                        }
                    }
                }
            }
        });
        let y = eaves - 0.05;
        let under = [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)]
            .map(|(a, b)| point(p + half * Vec2::new(a, b), y));
        face(self.m.part(SHADE), &under, Vec3::NEG_Y);
        let n = self.steps(4, 4, 3);
        for i in 0..n {
            let [a, b] = [i, i + 1].map(|k| k as f32 / n as f32);
            let h = half.lerp(top, a).max(Vec2::splat(0.1));
            let [lo, hi] = [a, b].map(|t| eaves + rise * (0.62 * t + 0.38 * t * t));
            self.m.collide(
                point(p, 0.5 * (lo + hi)),
                Vec3::new(2. * h.x, hi - lo, 2. * h.y),
            );
        }
    }

    /// The ridge of a roof `half` long each way, with a horned beast's tail at either end.
    pub fn ridge(&mut self, c: Colour, p: Vec2, half: f32, y: f32, size: f32) {
        self.block(
            c,
            [p.x, p.y, 2. * half, 0.6 * size],
            y - 0.2,
            y + 0.6 * size,
        );
        for side in [-1., 1.] {
            let x = p.x + side * half;
            self.taper(
                c,
                [x, p.y, 1.2 * size, 0.7 * size],
                y - 0.2,
                y + 1.7 * size,
                [0.5 * size, 0.4 * size],
            );
        }
    }

    /// A timber hall over `[x, z, l, w]`, its front to `+z`: `bays` across, posts to `tall`, then
    /// brackets as deep as a third of that, then the roof. Its middle door stands open.
    pub fn hall(
        &mut self,
        look: Look,
        [x, z, l, w]: [f32; 4],
        lo: f32,
        bays: usize,
        size: [f32; 2],
    ) {
        let [tall, rise] = size;
        let top = lo + tall;
        let bay = l / bays as f32;
        let t = 0.35;
        self.block(look.wall, [x, z - 0.5 * w, l, t], lo, top);
        for side in [-1., 1.] {
            self.block(look.wall, [x + side * 0.5 * l, z, t, w], lo, top);
            let part = 0.5 * (l - bay);
            let u = x + side * (0.5 * bay + 0.5 * part);
            self.block(look.post, [u, z + 0.5 * w, part, 0.8 * t], lo, top);
            if self.near() {
                for k in 0..bays / 2 {
                    let u = x + side * bay * (k as f32 + 1.);
                    let pane = [u, z + 0.5 * w + 0.16, 0.7 * bay, 0.1];
                    self.block(LIME, pane, lo + 0.42 * tall, lo + 0.82 * tall);
                }
            }
        }
        self.block(look.post, [x, z + 0.5 * w, bay, t], top - 0.12 * tall, top);
        if self.near() {
            for i in 0..=bays {
                let u = x + bay * i as f32 - 0.5 * l;
                for v in [-1., 1.] {
                    let q = Vec2::new(u, z + v * (0.5 * w + 0.12));
                    let r = 0.05 * tall;
                    self.post(
                        look.post,
                        q,
                        &[(r, lo), (0.9 * r, top)],
                        self.steps(7, 5, 4),
                    );
                }
            }
        }
        let deep = 0.3 * tall;
        let over = 0.42 * tall;
        self.block(look.post, [x, z, l + 0.3, w + 0.3], top, top + 0.4 * deep);
        if self.full() {
            for i in 0..=2 * bays {
                let u = x + 0.5 * bay * i as f32 - 0.5 * l;
                for v in [-1., 1.] {
                    let arm = [u, z + v * (0.5 * w + 0.22 * tall), 0.3 * deep, 0.5 * tall];
                    self.block(look.wall, arm, top + 0.45 * deep, top + 0.95 * deep);
                }
            }
        }
        let half = 0.5 * Vec2::new(l, w) + over;
        self.block(look.wall, [x, z, l, w], top + 0.4 * deep, top + deep);
        let ridge = (half.x - half.y * 1.05).max(0.25 * half.x);
        let p = Vec2::new(x, z);
        self.swept_roof(look.tile, p, half, ridge, [top + deep, rise]);
        self.ridge(look.tile, p, ridge, top + deep + rise, 0.09 * tall + 0.2);
    }

    /// An old pine: a leaning trunk, and flat shelves of needles.
    pub fn old_pine(&mut self, p: Vec2, lo: f32, h: f32, seed: usize) {
        let n = self.steps(7, 5, 4);
        self.post(BARK, p, &[(0.04 * h, lo), (0.02 * h, lo + 0.85 * h)], n);
        for k in 0..self.steps(4, 3, 2) {
            let y = lo + h * [1., 0.78, 0.6, 0.45][k];
            let r = h * [0.2, 0.27, 0.3, 0.22][k];
            let away = radial(seed * 5 + k * 4, 9) * 0.1 * h * k as f32 / 2.;
            let shelf = [(0.3 * r, y - 0.42 * r), (r, y - 0.26 * r), (0., y)];
            self.post(PINE, p + away, &shelf, n);
        }
    }

    /// `n` pines `[low, high]` tall over `half`, where `lo` gives them ground. The highest stands
    /// at every distance.
    pub fn pines(
        &mut self,
        half: Vec2,
        n: usize,
        [low, high]: [f32; 2],
        lo: impl Fn(Vec2) -> Option<f32>,
    ) {
        let trees: Vec<_> = (0..n)
            .filter_map(|i| {
                let p = 2. * half * (Vec2::new(spread(i * 13 + 7), spread(i * 31 + 3)) - 0.5);
                let h = low + (high - low) * spread(i * 7 + 2);
                lo(p).map(|y| (p, y - 0.3, h))
            })
            .collect();
        let highest = trees.iter().map(|t| t.1 + t.2).fold(0., f32::max);
        let shown = self.steps(n, 2 * n / 3, n / 3);
        for (i, &(p, y, h)) in trees.iter().enumerate() {
            if i < shown || y + h == highest {
                self.old_pine(p, y, h, i);
            }
        }
    }

    /// A narrow roof round all four sides of a storey `half` across, its eaves at `y`.
    pub fn cliff_free_eaves(&mut self, p: Vec2, half: Vec2, y: f32) {
        let out = 1.7;
        self.taper(
            GREY_TILE,
            [p.x, p.y, 2. * (half.x + out), 2. * (half.y + out)],
            y,
            y + 1.1,
            [2. * half.x, 2. * half.y],
        );
    }

    /// A hip-and-gable roof over walls of `[x, z, l, w]`, its eaves `over` out at `y`, `rise`
    /// high, its ridge along the longer side.
    pub fn irimoya(&mut self, st: Style, [x, z, l, w]: [f32; 4], y: f32, [over, rise]: [f32; 2]) {
        let (size, turn) = if l >= w {
            (Vec2::new(l, w), 0.)
        } else {
            (Vec2::new(w, l), 0.5 * PI)
        };
        let cover = self.cover(st);
        let mut laid = Model::default();
        roof::hip_and_gable(&mut laid, cover, size, y, over, y + rise);
        let whole = size + 2. * over;
        for (long, deep, lo, hi) in [
            (1., 1., 0., 0.2),
            (0.93, 0.78, 0.2, 0.42),
            (0.86, 0.42, 0.42, 0.72),
            (0.86, 0.18, 0.72, 1.),
        ] {
            laid.collide(
                Vec3::new(0., y + 0.5 * (lo + hi) * rise, 0.),
                Vec3::new(whole.x * long, (hi - lo) * rise, whole.y * deep),
            );
        }
        self.m.extend_placed(laid, Vec2::new(x, z), turn);
    }

    pub fn cover(&self, st: Style) -> Cover {
        Cover {
            tile: st.roof,
            gable: st.gable,
            trim: st.trim,
            laid: st.laid,
            lod: self.lod,
        }
    }

    /// A closed room over `[x, z, l, w]`: plaster between posts, doors along its front (`+z`).
    pub fn shut_room(
        &mut self,
        st: Style,
        [x, z, l, w]: [f32; 4],
        [lo, hi]: [f32; 2],
        bays: usize,
    ) {
        self.block(st.wall, [x, z, l, w], lo, hi);
        let tall = hi - lo;
        for y in [lo, hi - 0.12 * tall] {
            let h = if y == lo { 0.1 } else { 0.12 } * tall;
            self.block(st.post, [x, z, l + 0.24, w + 0.24], y, y + h);
        }
        if !self.near() {
            return;
        }
        let deep = ((w * bays as f32 / l).round() as usize).max(1);
        for (n, long, across, turned) in [(bays, l, w, false), (deep, w, l, true)] {
            for i in 0..=n {
                let u = (long - 0.1) * (i as f32 / n as f32 - 0.5);
                for v in [-1., 1.] {
                    let v = v * 0.5 * across;
                    let (px, pz) = if turned { (v, u) } else { (u, v) };
                    self.block(st.post, [x + px, z + pz, 0.42, 0.42], lo, hi);
                }
            }
        }
        for i in 0..bays {
            let u = l * ((i as f32 + 0.5) / bays as f32 - 0.5);
            let door = [x + u, z + 0.5 * w, 0.72 * l / bays as f32, 0.2];
            self.block(st.post, door, lo, lo + 0.78 * tall);
        }
    }

    /// Rows of posts round `[x, z, l, w]`, with a beam on top of them: a hall with no walls.
    pub fn posts(
        &mut self,
        c: Colour,
        [x, z, l, w]: [f32; 4],
        [lo, hi]: [f32; 2],
        [n, k]: [usize; 2],
        thick: f32,
    ) {
        for i in 0..=n {
            for j in 0..=k {
                if (1..n).contains(&i) && (1..k).contains(&j) {
                    continue;
                }
                let u = l * (i as f32 / n as f32 - 0.5);
                let v = w * (j as f32 / k as f32 - 0.5);
                self.block(c, [x + u, z + v, thick, thick], lo, hi);
            }
        }
        for v in [-1., 1.] {
            self.block(
                c,
                [x, z + v * 0.5 * w, l + thick, 0.8 * thick],
                hi - 0.4,
                hi,
            );
            self.block(
                c,
                [x + v * 0.5 * l, z, 0.8 * thick, w + thick],
                hi - 0.4,
                hi,
            );
        }
    }

    /// `n` openings `wide` across in the wall from `a` to `b`.
    pub fn openings_in(&mut self, c: Colour, wall: [Vec2; 2], n: usize, wide: f32, y: [f32; 2]) {
        openings_in(self, c, wall, n, wide, y);
    }

    /// Windows `wide` across, about `gap` apart, on all four walls of a house.
    pub fn glazed(&mut self, c: Colour, at: [f32; 4], gap: f32, wide: f32, y: [f32; 2]) {
        glazed(self, c, at, gap, wide, y);
    }
}
