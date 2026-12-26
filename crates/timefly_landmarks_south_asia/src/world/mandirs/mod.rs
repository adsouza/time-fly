//! Hindu temples of India: Khajuraho, Hampi, Thanjavur, Mahabalipuram, Pattadakal, Elephanta,
//! Somanathapura and Ramappa, and the churches of Old Goa.
use super::greek::order::spread;
use super::maya::Plan;
use super::persia::LEAF;
use super::*;

mod elephanta;
mod goa;
mod hampi;
mod khajuraho;
mod mamalla;
mod pattadakal;
mod ramappa;
mod somanathapura;
mod thanjavur;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "khajuraho-western-temples" => khajuraho::park(s),
        "hampi-virupaksha" => hampi::virupaksha(s),
        "hampi-vittala" => hampi::vittala(s),
        "thanjavur-brihadisvara" => thanjavur::court(s),
        "mahabalipuram-shore-temple" => mamalla::shore(s),
        "mahabalipuram-five-rathas" => mamalla::rathas(s),
        "pattadakal" => pattadakal::cluster(s),
        "elephanta-great-cave" => elephanta::cave(s),
        "somanathapura-keshava" => somanathapura::court(s),
        "ramappa-temple" => ramappa::compound(s),
        "goa-bom-jesus" => goa::bom_jesus(s),
        "goa-se-cathedral" => goa::cathedral(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

const SANDSTONE: Colour = [204, 170, 122];
const GRANITE: Colour = [176, 158, 134];
const STUCCO: Colour = [222, 206, 172];
const SHADE: Colour = [44, 36, 32];
const GILT: Colour = [214, 172, 72];
const TURF: Colour = [112, 136, 74];

impl Site<'_> {
    /// The ribbed stone wheel and the pot that finish a tower, `r` out.
    fn wheel_and_pot(&mut self, c: Colour, p: Vec2, y: f32, r: f32) {
        let n = if r < 1. {
            self.steps(8, 6, 4)
        } else {
            self.steps(16, 9, 5)
        };
        let line = [
            (0.62 * r, y),
            (0.62 * r, y + 0.25 * r),
            (r, y + 0.5 * r),
            (0.95 * r, y + 0.78 * r),
            (0.4 * r, y + r),
            (0.42 * r, y + 1.35 * r),
            (0., y + 2.1 * r),
        ];
        if self.near() {
            self.post(c, p, &line, n);
        } else {
            self.post(
                c,
                p,
                &[(0.8 * r, y), (0.8 * r, y + 0.8 * r), (0., y + 2.1 * r)],
                n,
            );
        }
    }

    /// A northern temple tower: straight ribs that curve in to a wheel, `[wide, high]` in all.
    fn curved_spire(&mut self, c: Colour, p: Vec2, lo: f32, [wide, high]: [f32; 2]) {
        let small = wide < 4.;
        let n = if small {
            self.steps(4, 3, 2)
        } else {
            self.steps(11, 6, 4)
        };
        let body = 0.86 * high;
        let at = |t: f32| wide * (1. - 0.56 * t.powf(2.1));
        for i in 0..n {
            let [a, b] = [i, i + 1].map(|k| k as f32 / n as f32);
            let [w0, w1] = [at(a), at(b)];
            let [y0, y1] = [a, b].map(|t| lo + body * t);
            self.taper(c, [p.x, p.y, w0, w0], y0, y1, [w1, w1]);
            // The rib down the middle of each face stands forward.
            if self.near() && !small {
                let out = 0.07 * wide;
                self.taper(
                    c,
                    [p.x, p.y, w0 + out, 0.46 * w0],
                    y0,
                    y1,
                    [w1 + out, 0.46 * w1],
                );
                self.taper(
                    c,
                    [p.x, p.y, 0.46 * w0, w0 + out],
                    y0,
                    y1,
                    [0.46 * w1, w1 + out],
                );
            }
        }
        self.wheel_and_pot(c, p, lo + body, 0.14 * high.min(2.6 * wide));
    }

    /// A curved spire with smaller ones leaning on it, rank above rank.
    fn spire_of_spires(&mut self, c: Colour, p: Vec2, lo: f32, [wide, high]: [f32; 2]) {
        self.curved_spire(c, p, lo, [0.8 * wide, high]);
        let ranks: &[[f32; 3]] = &[[0.24, 0.52, 0.72], [0.36, 0.42, 0.5], [0.46, 0.3, 0.32]];
        for &[off, w, h] in &ranks[..self.steps(3, 2, 1)] {
            for k in 0..4 {
                let q = p + radial(k, 4) * off * wide;
                self.curved_spire(c, q, lo, [w * wide, h * high]);
            }
        }
        if !self.near() {
            return;
        }
        for (off, w, h) in [(0.34, 0.24, 0.4), (0.44, 0.16, 0.24)] {
            for k in 0..4 {
                let way = Vec2::from_angle(0.25 * PI + 0.5 * PI * k as f32) * 2_f32.sqrt();
                self.curved_spire(c, p + way * off * wide, lo, [w * wide, h * high]);
            }
        }
    }

    /// A southern temple tower: a pyramid of `n` storeys, each edged with little shrines, under a
    /// rounded cap. `[l, w]` is its foot and `hi` its top.
    fn storeyed_tower(
        &mut self,
        c: Colour,
        p: Vec2,
        [l, w]: [f32; 2],
        [lo, hi]: [f32; 2],
        n: usize,
    ) {
        let cap = 0.24;
        let body = (hi - lo) * (1. - 0.2);
        let step = body / n as f32;
        for i in 0..n {
            let t = i as f32 / n as f32;
            let k = 1. - (1. - 1.2 * cap) * t;
            let next = 1. - (1. - 1.2 * cap) * (t + 1. / n as f32);
            let y = lo + step * i as f32;
            let size = [k * l, k * w];
            let core = [(0.5 * (k + next)) * l, (0.5 * (k + next)) * w];
            self.taper(c, [p.x, p.y, size[0], size[1]], y, y + 0.55 * step, core);
            self.block(
                c,
                [p.x, p.y, 0.97 * size[0], 0.97 * size[1]],
                y + 0.5 * step,
                y + 0.64 * step,
            );
            self.block(c, [p.x, p.y, core[0], core[1]], y + 0.6 * step, y + step);
            if self.near() {
                self.little_shrines(c, p, size, [y + 0.62 * step, 0.46 * step]);
            }
        }
        let r = 0.5 * cap * l.max(w) * 1.15;
        let y = lo + body;
        let line = [
            (0.7 * r, y),
            (0.7 * r, y + 0.2 * (hi - y)),
            (1.1 * r, y + 0.3 * (hi - y)),
            (r, y + 0.52 * (hi - y)),
            (0.5 * r, y + 0.76 * (hi - y)),
            (0.1 * r, y + 0.82 * (hi - y)),
        ];
        self.post(c, p, &line, self.steps(16, 8, 8));
        let pot = [
            (0.14 * r, y + 0.8 * (hi - y)),
            (0.2 * r, y + 0.88 * (hi - y)),
            (0., hi),
        ];
        self.post(GILT, p, &pot, self.steps(8, 6, 4));
    }

    /// A row of little domed shrines along each edge of a storey.
    fn little_shrines(&mut self, c: Colour, p: Vec2, [l, w]: [f32; 2], [y, h]: [f32; 2]) {
        for (long, across, on_x) in [(l, w, true), (w, l, false)] {
            let n = ((long / (1.6 * h)) as usize).clamp(3, self.steps(7, 3, 3));
            for i in 0..n {
                let u = (long - h) * (i as f32 / (n - 1) as f32 - 0.5);
                for side in [-1., 1.] {
                    let v = side * 0.5 * (across - 0.9 * h);
                    let q = p + if on_x {
                        Vec2::new(u, v)
                    } else {
                        Vec2::new(v, u)
                    };
                    let at = [q.x, q.y, 0.8 * h, 0.8 * h];
                    self.block(c, at, y, y + 0.55 * h);
                    self.taper(c, at, y + 0.55 * h, y + h, [0.2 * h; 2]);
                }
            }
        }
    }

    /// A gate tower with a way through along `x`: `[deep, wide]` at the foot, its stone part `mid`
    /// high and `n` storeys of brick and plaster above, up to `hi`.
    fn gate_tower(
        &mut self,
        [stone, brick]: [Colour; 2],
        p: Vec2,
        [deep, wide]: [f32; 2],
        [mid, hi]: [f32; 2],
        n: usize,
    ) {
        let gap = 0.24 * wide;
        let part = 0.5 * (wide - gap);
        for side in [-1., 1.] {
            let z = p.y + side * 0.5 * (gap + part);
            self.block(stone, [p.x, z, deep, part], 0., mid);
            if self.near() {
                self.block(stone, [p.x, z, deep + 0.5, part + 0.5], 0., 0.12 * mid);
            }
        }
        self.block(stone, [p.x, p.y, deep, gap], 0.72 * mid, mid);
        self.block(
            stone,
            [p.x, p.y, deep + 0.7, wide + 0.7],
            0.93 * mid,
            mid + 0.02,
        );
        if hi <= mid {
            return;
        }
        let top = mid + 0.88 * (hi - mid);
        let step = (top - mid) / n as f32;
        for i in 0..n {
            let [k, next] = [i, i + 1].map(|j| 1. - 0.56 * j as f32 / n as f32);
            let y = mid + step * i as f32;
            let at = [p.x, p.y, 0.9 * k * deep, 0.94 * k * wide];
            let cap = [0.9 * next * deep, 0.94 * next * wide];
            self.taper(brick, at, y, y + step, cap);
            if self.near() {
                let ledge = [p.x, p.y, at[2] + 0.4, at[3] + 0.4];
                self.block(brick, ledge, y + 0.78 * step, y + 0.92 * step);
                self.gate_storey(brick, p, [at[2], at[3]], [y, step]);
            }
        }
        // The top is a barrel vault with a row of pots along its ridge.
        let [d, w] = [0.4 * deep, 0.42 * wide];
        self.placed(p, 0.5 * PI, |s| {
            let r = 0.5 * d;
            let rows = s.steps(8, 5, 3);
            s.shell(brick, rows, 1, |u, v| {
                let (sin, cos) = (PI * u).sin_cos();
                Vec3::new(w * (v - 0.5), top + 0.75 * (hi - top) * sin, r * cos)
            });
            s.block(brick, [0., 0., w, 0.8 * d], top, top + 0.42 * (hi - top));
            for i in 0..s.steps(7, 5, 2) {
                let u = w * 0.9 * (i as f32 / (s.steps(7, 5, 2) - 1) as f32 - 0.5);
                let y = top + 0.7 * (hi - top);
                let pot = [(0.04 * d, y), (0.06 * d, y + 0.1 * (hi - top)), (0., hi)];
                s.post(GILT, Vec2::new(u, 0.), &pot, 5);
            }
        });
    }

    /// The niches and the little window over the gate in one storey of a gate tower.
    fn gate_storey(&mut self, c: Colour, p: Vec2, [d, w]: [f32; 2], [y, h]: [f32; 2]) {
        for side in [-1., 1.] {
            let x = p.x + side * 0.5 * d;
            self.block(SHADE, [x, p.y, 0.24, 0.1 * w], y + 0.12 * h, y + 0.66 * h);
            let n = self.steps(3, 2, 0);
            for i in 1..=n {
                for turn in [-1., 1.] {
                    let z = p.y + turn * w * (0.06 + 0.4 * i as f32 / n as f32);
                    self.block(c, [x, z, 0.7, 0.07 * w], y + 0.06 * h, y + 0.8 * h);
                }
            }
        }
    }

    /// An open hall of stone pillars, `[nx, nz]` of them, on a floor at `floor` and under a flat
    /// roof whose top is `hi`.
    fn pillared(
        &mut self,
        c: Colour,
        [x, z, l, w]: [f32; 4],
        [floor, hi]: [f32; 2],
        [nx, nz]: [usize; 2],
    ) {
        self.block(c, [x, z, l, w], 0., floor);
        let slab = 0.13 * (hi - floor);
        self.block(c, [x, z, l + 0.9, w + 0.9], hi - slab, hi);
        self.taper(
            c,
            [x, z, l + 2.2, w + 2.2],
            hi - 1.7 * slab,
            hi - slab,
            [l + 0.4, w + 0.4],
        );
        let [nx, nz] = if self.near() {
            [nx, nz]
        } else {
            [nx.div_ceil(2).max(2), nz.div_ceil(2).max(2)]
        };
        let thick = (0.13 * (hi - floor)).clamp(0.45, 1.1);
        for i in 0..nx {
            for k in 0..nz {
                let edge = i == 0 || k == 0 || i + 1 == nx || k + 1 == nz;
                if !edge && !self.near() {
                    continue;
                }
                let u = (l - 1.6 * thick) * (i as f32 / (nx - 1) as f32 - 0.5);
                let v = (w - 1.6 * thick) * (k as f32 / (nz - 1) as f32 - 0.5);
                self.stone_pillar(c, Vec2::new(x + u, z + v), [floor, hi - slab], thick);
            }
        }
    }

    /// A square pillar with a block at its foot and a bracket at its head.
    fn stone_pillar(&mut self, c: Colour, p: Vec2, [lo, hi]: [f32; 2], t: f32) {
        self.block(c, [p.x, p.y, 0.72 * t, 0.72 * t], lo, hi);
        if self.full() {
            self.block(c, [p.x, p.y, t, t], lo, lo + 0.24 * (hi - lo));
            self.block(
                c,
                [p.x, p.y, t, t],
                lo + 0.5 * (hi - lo),
                lo + 0.62 * (hi - lo),
            );
            self.block(c, [p.x, p.y, 1.7 * t, 1.7 * t], hi - 0.09 * (hi - lo), hi);
        }
    }

    /// A stone elephant that stands looking along `way`.
    pub(super) fn elephant(&mut self, c: Colour, p: Vec2, way: Vec2, lo: f32, h: f32) {
        self.placed(p, way.to_angle(), |s| {
            for (x, z) in [(1., 1.), (1., -1.), (-1., 1.), (-1., -1.)] {
                s.block(
                    c,
                    [0.34 * h * x, 0.17 * h * z, 0.2 * h, 0.2 * h],
                    lo,
                    lo + 0.45 * h,
                );
            }
            s.block(c, [0., 0., 0.98 * h, 0.54 * h], lo + 0.36 * h, lo + 0.8 * h);
            s.taper(
                c,
                [0., 0., 0.98 * h, 0.54 * h],
                lo + 0.8 * h,
                lo + h,
                [0.5 * h, 0.2 * h],
            );
            s.block(
                c,
                [0.6 * h, 0., 0.34 * h, 0.36 * h],
                lo + 0.5 * h,
                lo + 0.98 * h,
            );
            s.block(c, [0.74 * h, 0., 0.13 * h, 0.13 * h], lo, lo + 0.6 * h);
        });
    }

    /// A bull lying down, `h` high to its hump, that looks along `way`.
    fn bull(&mut self, c: Colour, p: Vec2, way: Vec2, lo: f32, h: f32) {
        self.placed(p, way.to_angle(), |s| {
            s.taper(
                c,
                [-0.1 * h, 0., 1.6 * h, 0.8 * h],
                lo,
                lo + 0.66 * h,
                [1.3 * h, 0.5 * h],
            );
            s.block(c, [0.66 * h, 0., 0.4 * h, 0.7 * h], lo, lo + 0.22 * h);
            s.taper(
                c,
                [0.4 * h, 0., 0.42 * h, 0.42 * h],
                lo + 0.5 * h,
                lo + h,
                [0.3 * h, 0.3 * h],
            );
            s.block(c, [0.72 * h, 0., 0.42 * h, 0.3 * h], lo + 0.76 * h, lo + h);
            for side in [-1., 1.] {
                let foot = Vec3::new(0.56 * h, lo + 0.98 * h, side * 0.12 * h);
                let tip = foot + Vec3::new(0., 0.18 * h, side * 0.08 * h);
                s.rod(c, foot, tip, 0.04 * h);
            }
        });
    }
}
