//! Helpers shared across `persia/later/*` subregions now split across crates.

use super::anatolia::arch;
use super::greek::order::spread;
use super::*;

pub use super::greek::{EARTH, RUBBLE, SCRUB, TIMBER, WORN as GREEK_WORN};

/// The top of the paving over the pad.
pub const LOW: f32 = 0.66;

pub const BUFF: Colour = [196, 160, 114];

pub const FIRED: Colour = [178, 138, 96];

pub const WORN: Colour = [172, 146, 110];

pub const TURQUOISE: Colour = [48, 156, 172];

pub const COBALT: Colour = [38, 74, 144];

pub const CREAM: Colour = [228, 216, 184];

pub const NIGHT: Colour = [54, 44, 36];

pub const FLAGS: Colour = [186, 170, 140];

pub const CYPRESS: Colour = [52, 84, 48];

/// How far to turn a part so that its front, `+z`, looks along `out`.
pub fn facing(out: Vec2) -> f32 {
    (-out.x).atan2(out.y)
}

/// An arch as a flat outline, its foot at the middle of the bottom.
pub fn pointed(wide: f32, high: f32, n: usize) -> Vec<Vec2> {
    arch(wide, high, true, n)
}

/// A tall arched porch with a room's depth behind it.
#[derive(Clone, Copy)]
pub struct Iwan {
    /// Its front's middle, and the way it looks.
    pub at: Vec2,
    pub out: Vec2,
    /// The arch's width and height, and the wall's.
    pub wide: f32,
    pub crown: f32,
    pub top: f32,
    /// The jambs' width together, and how deep it goes.
    pub pier: f32,
    pub deep: f32,
    /// The frame round the arch, and the wall at the back.
    pub frame: Colour,
    pub back: Colour,
}

impl Site<'_> {
    pub fn iwan(&mut self, c: Colour, i: Iwan) {
        let near = self.near();
        self.placed(i.at, facing(i.out), |s| {
            let mid = Vec2::new(0., -0.5 * i.deep);
            let whole = i.wide + i.pier;
            if near {
                s.bay(c, mid, 0., [i.wide, i.crown, i.top], [i.pier, i.deep], true);
            } else {
                s.block(c, [0., mid.y, whole, i.deep], 0., i.top);
                s.panel(NIGHT, Vec2::ZERO, Vec2::Y, [i.wide, i.crown], 0.);
                return;
            }
            s.block(
                i.back,
                [0., 0.4 - i.deep, i.wide + 0.4, 0.8],
                0.,
                i.top - 0.4,
            );
            // Tiles round the arch, a step out of the wall.
            let edge = 0.13 * whole;
            for side in [-1., 1.] {
                let x = side * 0.5 * (whole - edge);
                s.block(i.frame, [x, 0.06, edge, 0.24], LOW, i.top - 0.2);
            }
            let lintel = [0., 0.06, whole - 2. * edge, 0.24];
            s.block(i.frame, lintel, i.top - 0.2 - edge, i.top - 0.2);
        });
    }

    /// The flat shape of a pointed arch, laid on a wall that looks along `out`.
    pub fn panel(&mut self, c: Colour, at: Vec2, out: Vec2, [wide, high]: [f32; 2], lo: f32) {
        let line = pointed(wide, high, self.steps(4, 2, 1));
        self.relief(c, point(at, lo), out, &line, 0.07);
    }

    /// `n` blind arches along a wall from `a` to `b`, `wide` of each bay and `high`.
    pub fn blind(
        &mut self,
        c: Colour,
        [a, b]: [Vec2; 2],
        out: Vec2,
        n: usize,
        [lo, wide, high]: [f32; 3],
    ) {
        for i in 0..n {
            let p = a.lerp(b, (i as f32 + 0.5) / n as f32);
            self.panel(c, p, out, [wide, high], lo);
        }
    }

    /// A pointed dome of radius `r` and `rise` from `lo`; `swell` is how much wider it gets above
    /// its foot.
    pub fn onion(&mut self, c: Colour, p: Vec2, lo: f32, [r, rise]: [f32; 2], swell: f32) {
        let n = self.steps(8, 5, 3);
        let line: Vec<_> = (0..=n)
            .map(|i| {
                let t = i as f32 / n as f32;
                let wide = (1. - t.powf(2.1)).max(0.).powf(0.62) * (1. + swell * (PI * t).sin());
                (if i == n { 0. } else { r * wide }, lo + rise * t)
            })
            .collect();
        self.turn(c, p.into(), &line);
    }

    /// A slim round tower with two rings of tiles and a balcony near its top.
    pub fn spire(&mut self, c: Colour, band: Colour, p: Vec2, [lo, h, r]: [f32; 3]) {
        let n = self.steps(12, 8, 5);
        self.post(c, p, &[(r, lo), (0.66 * r, lo + 0.84 * h)], n);
        let deck = lo + 0.84 * h;
        self.post(band, p, &[(0.7 * r, deck), (1.25 * r, deck + 0.05 * h)], n);
        self.post(
            c,
            p,
            &[
                (0.5 * r, deck + 0.05 * h),
                (0.46 * r, deck + 0.13 * h),
                (0., lo + h),
            ],
            n,
        );
        if self.near() {
            for t in [0.34, 0.6] {
                let wide = r * (1. - 0.4 * t) + 0.06;
                let y = lo + t * h;
                self.post(band, p, &[(wide, y), (wide, y + 0.05 * h)], n);
            }
        }
    }

    /// Rows of little domes over a flat roof `[x, z, l, w]`, about `gap` apart, but for `skip`.
    pub fn cupolas(
        &mut self,
        c: Colour,
        [x, z, l, w]: [f32; 4],
        y: f32,
        gap: f32,
        skip: impl Fn(Vec2) -> bool,
    ) {
        let gap = gap * self.steps(2, 3, 100) as f32 * 0.5;
        if !self.near() {
            return;
        }
        let n = [l, w].map(|v| (v / gap).floor() as usize);
        for i in 0..n[0] {
            for k in 0..n[1] {
                let p = Vec2::new(
                    x + l * ((i as f32 + 0.5) / n[0] as f32 - 0.5),
                    z + w * ((k as f32 + 0.5) / n[1] as f32 - 0.5),
                );
                if !skip(p) {
                    let r = 0.4 * gap * (0.92 + 0.12 * spread(i * 31 + k * 7));
                    let line = [(r, y), (0.72 * r, y + 0.42 * r), (0., y + 0.66 * r)];
                    self.post(c, p, &line, self.steps(8, 6, 4));
                }
            }
        }
    }

    pub fn cypress(&mut self, p: Vec2, lo: f32, h: f32) {
        let n = self.steps(7, 5, 4);
        let line = [
            (0.05 * h, lo),
            (0.12 * h, lo + 0.25 * h),
            (0.09 * h, lo + 0.62 * h),
            (0., lo + h),
        ];
        self.post(CYPRESS, p, &line, n);
    }
}

// Shared Islamic portal/minaret helpers lifted from medieval.rs and mosques.rs.
const LAPIS: Colour = [33, 66, 122];
const GOLD: Colour = [229, 178, 65];
const BLUE: Colour = [43, 137, 166];

/// A pishtak: an arched portal screen `w` wide, `d` deep and `h` high whose arch opens towards
/// `front` (+1 or −1 along z). `arch` is false once the arch has fallen.
pub fn pishtak(s: &mut Site, [x, z]: [f32; 2], [w, d, h]: [f32; 3], front: f32, arch: bool) {
    let pier = w * 0.24;
    let gap = w - 2. * pier;
    for side in [-1., 1.] {
        s.block(BUFF, [x + side * (w - pier) * 0.5, z, pier, d], 0., h);
        s.block(
            LAPIS,
            [
                x + side * (gap * 0.5 + 0.4),
                z + front * (d * 0.5 + 0.05),
                0.8,
                0.1,
            ],
            1.,
            h * 0.95,
        );
    }
    s.block(
        BUFF,
        [x, z - front * d * 0.3, gap, d * 0.4],
        0.,
        h * if arch { 1. } else { 0.55 },
    );
    if arch {
        s.block(BUFF, [x, z + front * d * 0.2, gap, d * 0.6], h * 0.74, h);
        s.block(
            TURQUOISE,
            [x, z + front * (d * 0.5 + 0.05), w, 0.1],
            h * 0.92,
            h,
        );
    }
}

/// Four walls `t` thick and `h` high round the court `[x, z, l, w]`, on `y0`.
pub fn court_walls(s: &mut Site, c: Colour, [x, z, l, w]: [f32; 4], y0: f32, h: f32, t: f32) {
    let hl = l * 0.5 - t * 0.5;
    let hw = w * 0.5 - t * 0.5;
    s.block(c, [x, z - hw, l, t], y0, y0 + h);
    s.block(c, [x, z + hw, l, t], y0, y0 + h);
    s.block(c, [x - hl, z, t, w], y0, y0 + h);
    s.block(c, [x + hl, z, t, w], y0, y0 + h);
}

pub mod mosques_kit {
    use super::*;
    const CYAN: Colour = [37, 158, 173];

    /// Recessed pointed arches painted onto a vertical wall. Keep the relief out
    /// of the collision mesh, especially along the two-storey loggias.
    pub fn niches(s: &mut Site, start: Vec2, end: Vec2, normal: Vec2, count: usize) {
        let pitch = (end - start) / count as f32;
        let n = if s.full() { 2 } else { 1 };
        for i in 0..count {
            let c = start + pitch * (i as f32 + 0.5);
            for level in 0..n {
                let base = 1.3 + level as f32 * 5.15;
                let h = 10. / n as f32;
                for (size, offset, col) in
                    [(1., 0.05, CYAN), (0.8, 0.09, LAPIS), (0.55, 0.13, DARK)]
                {
                    let wall = |x: f32, y: f32| {
                        point(
                            c + pitch * (x * size) + normal * offset,
                            base + y * h * size,
                        )
                    };
                    let panel = [
                        wall(-0.46, 0.),
                        wall(0.46, 0.),
                        wall(0.46, 0.56),
                        wall(0.33, 0.78),
                        wall(0., 0.97),
                        wall(-0.33, 0.78),
                        wall(-0.46, 0.56),
                    ];
                    face(s.m.part(col), &panel, point(normal, 0.));
                }
            }
        }
    }

    pub fn minaret(s: &mut Site, c: Colour, [x, z]: [f32; 2], h: f32, r: f32) {
        s.roundel(
            c,
            [x, z],
            &[(r, 0.), (r * 0.65, h * 0.7), (r * 0.48, h * 0.86)],
        );
        for k in [0.51, 0.68, 0.83] {
            s.roundel(
                PALE,
                [x, z],
                &[(r * 0.58, h * k - r * 0.48), (r, h * k), (r, h * k + 0.55)],
            );
        }
        s.roundel(GOLD, [x, z], &[(r * 0.62, h * 0.86), (0., h)]);
    }
    pub fn iwan(s: &mut Site, x: f32, z: f32, y: f32) {
        s.block(BLUE, [x, z, 24., 8.], 0., y);
        s.block(PALE, [x, z + 4., 21., 0.8], 1., y - 1.);
        s.block(DARK, [x, z + 4.4, 16., 0.6], 1., y * 0.61);
        s.taper(DARK, [x, z + 4.4, 16., 0.6], y * 0.61, y * 0.92, [0.4, 0.6]);
    }
}

pub mod arabia {
    use super::super::greek::order::spread;
    use super::super::*;

    /// The dust of the towns, the mud of their walls, and the white of gypsum and lime.
    pub const DUST: Colour = [188, 164, 126];

    pub const GYPSUM: Colour = [232, 226, 212];

    /// A flat patch, `[wide, high]`, on a wall at `at`, the middle of its foot, that looks along `out`.
    pub fn pane(s: &mut Site, c: Colour, at: Vec3, out: Vec2, [wide, high]: [f32; 2]) {
        let across = point(out.perp() * 0.5 * wide, 0.);
        let up = Vec3::Y * high;
        let a = at + point(out * 0.06, 0.);
        let part = s.m.part(c);
        face(
            part,
            &[a - across, a + across, a + across + up, a - across + up],
            point(out, 0.),
        );
    }

    /// Lumps of an old mud wall from `a` to `b`, `t` thick and between `low` and `high`.
    pub fn worn_wall(
        s: &mut Site,
        c: Colour,
        [a, b]: [Vec2; 2],
        t: f32,
        [low, high]: [f32; 2],
        seed: usize,
    ) {
        let way = b - a;
        let long = way.length();
        let n = ((long / 5.) as usize).clamp(1, s.steps(9, 4, 2));
        s.placed(0.5 * (a + b), way.y.atan2(way.x), |s| {
            for i in 0..n {
                let u = long * ((i as f32 + 0.5) / n as f32 - 0.5);
                let h = low + (high - low) * spread(seed * 13 + i * 7);
                let l = long / n as f32 + 0.05;
                s.taper(c, [u, 0., l, t], 0., h, [0.94 * l, 0.7 * t]);
            }
        });
    }

    /// A roofed ring over `whole` with an open `court`, both `[x, z, l, w]`.
    pub fn ring(s: &mut Site, c: Colour, whole: [f32; 4], court: [f32; 4], [lo, hi]: [f32; 2]) {
        let edge = |[x, z, l, w]: [f32; 4]| [x - 0.5 * l, x + 0.5 * l, z - 0.5 * w, z + 0.5 * w];
        let [x0, x1, z0, z1] = edge(whole);
        let [a0, a1, b0, b1] = edge(court);
        for [x0, x1, z0, z1] in [
            [x0, x1, z0, b0],
            [x0, x1, b1, z1],
            [x0, a0, b0, b1],
            [a1, x1, b0, b1],
        ] {
            let at = [0.5 * (x0 + x1), 0.5 * (z0 + z1), x1 - x0, z1 - z0];
            s.block(c, at, lo, hi);
        }
    }
}

pub mod caucasus {
    use super::super::*;

    /// Ground heights over a model's `half` measured from its base, on a lattice, read bilinearly. The
    /// rows run along `z`.
    pub struct Lie {
        pub half: [f32; 2],
        pub cell: f32,
        pub decimetres: &'static [i16],
    }

    impl Lie {
        pub fn at(&self, p: Vec2) -> f32 {
            let n = self.half.map(|h| (2. * h / self.cell).round() as usize + 1);
            let u = ((p.x + self.half[0]) / self.cell).clamp(0., n[0] as f32 - 1.001);
            let v = ((p.y + self.half[1]) / self.cell).clamp(0., n[1] as f32 - 1.001);
            let (i, k) = (u as usize, v as usize);
            let get = |i: usize, k: usize| 0.1 * f32::from(self.decimetres[k * n[0] + i]);
            let (f, g) = (u.fract(), v.fract());
            let row = |k: usize| get(i, k) * (1. - f) + get(i + 1, k) * f;
            row(k) * (1. - g) + row(k + 1) * g
        }
    }
}

pub mod coast {
    use super::super::greek::order::spread;
    use super::super::*;

    const BARK: Colour = [146, 130, 120];

    /// A baobab `h` high whose trunk is `r` thick at the foot, with a crown of leaves or bare.
    pub fn baobab(s: &mut Site, foot: Vec3, h: f32, r: f32, leaves: bool) {
        let (p, y) = (foot.xz(), foot.y);
        let line = [
            (1.25 * r, y),
            (r, y + 0.14 * h),
            (0.86 * r, y + 0.42 * h),
            (0.34 * r, y + 0.55 * h),
        ];
        s.post(BARK, p, &line, s.steps(14, 9, 6));
        let n = s.steps(9, 7, 5);
        for i in 0..n {
            let way = Vec2::from_angle(2.4 * i as f32 + h);
            let from = point(p + way * 0.45 * r, y + (0.36 + 0.015 * i as f32) * h);
            let out = (0.24 + 0.16 * spread(i * 5)) * h;
            let up = if i == 0 {
                0.88
            } else {
                0.68 + 0.2 * spread(i * 3)
            };
            let tip = point(p + way * out, y + up * h);
            s.rod(BARK, from, tip, 0.22 * r);
            if s.full() {
                for turn in [-0.5, 0.5] {
                    let end = tip + point(Vec2::from_angle(turn).rotate(way) * 0.12 * h, 0.05 * h);
                    s.rod(BARK, tip, end, 0.09 * r);
                }
            }
            if leaves {
                let w = 0.15 * h;
                let puff = [
                    (0.3 * w, tip.y - 0.4 * w),
                    (w, tip.y + 0.1 * w),
                    (0.6 * w, tip.y + 0.7 * w),
                    (0., tip.y + w),
                ];
                s.post([98, 118, 66], tip.xz(), &puff, s.steps(8, 6, 4));
            }
        }
    }

    /// A palm `h` high.
    pub fn palm(s: &mut Site, p: Vec2, h: f32) {
        let top = point(p + Vec2::new(0.06 * h, 0.03 * h), h);
        s.rod(BARK, point(p, 0.), top, 0.18);
        let n = s.steps(10, 7, 5);
        for i in 0..n {
            let way = radial(i, n);
            let mid = top + point(way * 1.7, 0.7);
            let side = point(way.perp() * 0.45, 0.);
            let end = top + point(way * 3.4, -0.9);
            let part = s.m.part([88, 116, 58]);
            for up in [Vec3::Y, Vec3::NEG_Y] {
                face(
                    part,
                    &[top - side * 0.3, top + side * 0.3, mid + side, mid - side],
                    up,
                );
                face(part, &[mid - side, mid + side, end], up);
            }
        }
    }
}

pub mod gulf {
    use super::super::*;

    pub const GRAVEL: Colour = [168, 146, 116];
    pub const PALE: Colour = [204, 186, 152];

    /// A round tower, wider at the foot, with a ring of teeth.
    pub fn drum(s: &mut Site, c: Colour, p: Vec2, r: f32, [lo, hi]: [f32; 2]) {
        let n = s.steps(18, 11, 7);
        let lip = 0.86 * r;
        s.post(
            c,
            p,
            &[(r, lo), (0.83 * r, hi - 1.), (lip, hi - 0.8), (lip, hi)],
            n,
        );
        for i in 0..s.steps(12, 0, 0) {
            let q = p + radial(i, 12) * 0.76 * r;
            s.post(c, q, &[(0.13 * r, hi), (0.05 * r, hi + 0.9)], 4);
        }
    }

    /// Calls `f` with each side of the outline and its way out.
    pub fn each_side(line: &[Vec2], mut f: impl FnMut(Vec2, Vec2, Vec2)) {
        let turn: f32 = (0..line.len())
            .map(|i| line[i].perp_dot(line[(i + 1) % line.len()]))
            .sum();
        for i in 0..line.len() {
            let (a, b) = (line[i], line[(i + 1) % line.len()]);
            f(a, b, -(b - a).normalize_or_zero().perp() * turn.signum());
        }
    }

    /// A wall from `a` to `b` between two heights, `t` thick at the foot and thinner above, with
    /// `teeth` along its top.
    pub fn rampart(
        s: &mut Site,
        c: Colour,
        [a, b]: [Vec2; 2],
        [lo, hi]: [f32; 2],
        t: f32,
        teeth: f32,
    ) {
        let way = b - a;
        s.placed(0.5 * (a + b), way.y.atan2(way.x), |s| {
            let l = way.length() + 0.5 * t;
            s.taper(c, [0., 0., l, t], lo, hi, [l, 0.62 * t]);
            if teeth > 0. && s.near() {
                let n = (l / (2.2 * teeth)) as usize;
                for i in 0..n {
                    let x = l * ((i as f32 + 0.5) / n as f32 - 0.5);
                    s.taper(c, [x, 0., teeth, 0.4], hi, hi + teeth, [0.5 * teeth, 0.36]);
                }
            }
        });
    }
}

pub mod maghreb {
    use super::super::*;

    /// The four ways out of a square, for things that stand on every side of it.
    pub const WAYS: [Vec2; 4] = [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y];

    /// The skin of a hill whose height over the pad is `f`, in squares `cell` wide over `half` each way,
    /// darker where it is steep, and solid underneath.
    pub fn hillside(
        s: &mut Site,
        [flat, steep]: [Colour; 2],
        half: Vec2,
        cell: f32,
        f: &dyn Fn(Vec2) -> f32,
    ) {
        let cell = cell * s.steps(4, 6, 10) as f32 * 0.25;
        let n = (2. * half / cell).ceil();
        let step = 2. * half / n;
        let at = |i: usize, k: usize| {
            let p = Vec2::new(i as f32, k as f32) * step - half;
            point(p, f(p))
        };
        for i in 0..n.x as usize {
            for k in 0..n.y as usize {
                let quad = [at(i, k), at(i + 1, k), at(i + 1, k + 1), at(i, k + 1)];
                if quad.iter().all(|p| p.y <= 0.01) {
                    continue;
                }
                let up = (quad[1] - quad[0])
                    .cross(quad[3] - quad[0])
                    .normalize_or_zero();
                let c = if up.y.abs() < 0.78 { steep } else { flat };
                face(s.m.part(c), &quad[..3], Vec3::Y);
                face(s.m.part(c), &[quad[0], quad[2], quad[3]], Vec3::Y);
            }
        }
        s.heap(half, 6., f);
    }
}

pub mod rumelia {
    use super::super::anatolia::arch;
    use super::super::*;
    use super::LOW;
    use super::NIGHT;
    use super::arabia::pane;
    use super::maghreb::WAYS;

    pub const CLAY: Colour = [172, 92, 62];
    pub const LEAD: Colour = [128, 138, 144];
    pub const LIME: Colour = [234, 230, 218];
    pub const BEAM: Colour = [104, 76, 52];
    pub const RUBBLE: Colour = [162, 150, 130];
    pub const GRASS: Colour = [118, 128, 72];
    pub const PALE_STONE: Colour = [212, 202, 178];

    /// A roof with four slopes over `[x, z, l, w]`, standing out half a metre from the walls.
    pub fn hip(s: &mut Site, c: Colour, [x, z, l, w]: [f32; 4], eaves: f32, rise: f32) {
        let (l, w) = (l + 1., w + 1.);
        let cap = [(l - w).max(0.1), (w - l).max(0.1)];
        s.block(c, [x, z, l, w], eaves, eaves + 0.14);
        s.taper(c, [x, z, l, w], eaves + 0.14, eaves + rise, cap);
    }

    /// A roof with two slopes whose ridge runs along `x`.
    pub fn saddle(s: &mut Site, c: Colour, [x, z, l, w]: [f32; 4], eaves: f32, rise: f32) {
        s.taper(
            c,
            [x, z, l + 0.5, w + 0.7],
            eaves,
            eaves + rise,
            [l + 0.5, 0.1],
        );
    }

    /// A small dome on a drum of eight sides with a window in each: `[r, lo, hi, tip]`.
    pub fn lantern(s: &mut Site, wall: Colour, roof: Colour, p: Vec2, [r, lo, hi, tip]: [f32; 4]) {
        let n = s.steps(16, 8, 8);
        s.post(wall, p, &[(r, lo), (r, hi)], n);
        let rise = tip - hi;
        let cap = [
            (1.14 * r, hi - 0.1),
            (1.1 * r, hi + 0.1 * rise),
            (0.78 * r, hi + 0.62 * rise),
            (0.36 * r, hi + 0.92 * rise),
            (0., tip),
        ];
        s.post(roof, p, &cap, n);
        for i in 0..s.steps(8, 8, 0) {
            let way = radial(i, 8);
            let at = point(p + way * r, lo + 0.22 * (hi - lo));
            pane(s, NIGHT, at, way, [0.28 * r, 0.6 * (hi - lo)]);
        }
    }

    /// The round end of a church, half of it sunk in the wall behind, under half a cone.
    pub fn apse(s: &mut Site, wall: Colour, roof: Colour, p: Vec2, [r, top]: [f32; 2]) {
        let n = s.steps(16, 10, 6);
        s.post(wall, p, &[(r, 0.), (r, top)], n);
        s.post(roof, p, &[(1.1 * r, top - 0.05), (0., top + 0.6 * r)], n);
    }

    /// A thin cross on a small ball.
    pub fn cross(s: &mut Site, p: Vec2, y: f32, h: f32) {
        let c = [206, 172, 84];
        s.beam(c, point(p, y - 0.2), point(p, y + h), 0.05 * h);
        let arm = Vec3::X * 0.3 * h;
        let at = point(p, y + 0.66 * h);
        s.beam(c, at - arm, at + arm, 0.05 * h);
    }

    /// A minaret like a pencil: a square foot, a slim shaft, a balcony and a tall lead point.
    pub fn pencil(s: &mut Site, c: Colour, p: Vec2, [r, h]: [f32; 2], capped: bool) {
        let n = s.steps(14, 9, 6);
        s.block(c, [p.x, p.y, 2.5 * r, 2.5 * r], 0., 0.24 * h);
        s.post(
            c,
            p,
            &[(1.25 * r, 0.24 * h), (r, 0.3 * h), (0.94 * r, 0.7 * h)],
            n,
        );
        s.post(
            c,
            p,
            &[
                (0.94 * r, 0.665 * h),
                (1.6 * r, 0.7 * h),
                (1.6 * r, 0.735 * h),
            ],
            n,
        );
        s.post(c, p, &[(0.76 * r, 0.7 * h), (0.76 * r, 0.83 * h)], n);
        if capped {
            s.post(
                LEAD,
                p,
                &[(0.95 * r, 0.83 * h), (0.5 * r, 0.92 * h), (0., h)],
                n,
            );
        }
    }

    /// The colours of a house: its lower walls, the upper ones, and its shutters and timbers.
    #[derive(Clone, Copy)]
    pub struct Look {
        pub foot: Colour,
        pub wall: Colour,
        pub wood: Colour,
    }

    /// A house of the Ottoman kind: a stone foot, one or two floors that stand out over the street with
    /// a row of windows on every side, and a wide low roof. `[x, z, l, w]`, turned by `turn`.
    pub fn konak(
        s: &mut Site,
        look: Look,
        [x, z, l, w]: [f32; 4],
        turn: f32,
        [lo, foot, top]: [f32; 3],
    ) {
        s.placed(Vec2::new(x, z), turn, |s| {
            s.block(look.foot, [0., 0., l, w], (lo - 4.).max(0.), lo + foot);
            s.block(look.wall, [0., 0., l + 1., w + 1.], lo + foot, lo + top);
            hip(
                s,
                CLAY,
                [0., 0., l + 1., w + 1.],
                lo + top,
                0.2 * l.min(w) + 0.4,
            );
            if !s.near() {
                return;
            }
            let door = arch(1.7, 2.5, false, s.steps(4, 2, 1));
            s.relief(
                look.wood,
                Vec3::new(0.18 * l, lo.max(LOW), 0.5 * w),
                Vec2::Y,
                &door,
                0.08,
            );
            let floors = ((top - foot) / 2.7).round().max(1.) as usize;
            let high = (top - foot) / floors as f32;
            for f in 0..floors {
                let y = lo + foot + high * f as f32;
                s.block(look.wood, [0., 0., l + 1.14, w + 1.14], y - 0.1, y + 0.12);
                windows(s, look.wood, [l + 1., w + 1.], y + 0.3 * high, 0.56 * high);
            }
        });
    }

    /// Rows of tall windows with frames, on all four sides of a block about the origin.
    pub fn windows(s: &mut Site, frame: Colour, [l, w]: [f32; 2], y: f32, h: f32) {
        for (i, out) in WAYS.into_iter().enumerate() {
            let (long, deep) = if i % 2 == 0 { (w, l) } else { (l, w) };
            let n = (long / 2.).floor().max(1.) as usize;
            let across = out.perp();
            for k in 0..n {
                let u = long * ((k as f32 + 0.5) / n as f32 - 0.5);
                let at = point(out * 0.5 * deep + across * u, y);
                pane(s, frame, at, out, [1.05, h]);
                if s.full() {
                    let lift = point(out * 0.04, 0.1);
                    pane(s, NIGHT, at + lift, out, [0.8, h - 0.2]);
                }
            }
        }
    }
}

pub mod savanna {
    use super::super::castles::segment;
    use super::super::*;

    /// A mud wall from `a` to `b`, `t` thick, thinner at the top when seen from near.
    pub fn mudwall(s: &mut Site, c: Colour, [a, b]: [Vec2; 2], t: f32, [lo, hi]: [f32; 2]) {
        if a.distance(b) < 0.05 {
            return;
        }
        if s.near() && hi - lo > 1.25 {
            let mid = lo + 0.55 * (hi - lo);
            segment(&mut s.m, c, a, b, lo, mid, t);
            segment(&mut s.m, c, a, b, mid, hi, 0.72 * t);
        } else {
            segment(&mut s.m, c, a, b, lo, hi, 0.9 * t);
        }
    }

    /// Round walls under a pointed roof of straw: the wall's radius and height, and the roof's.
    pub fn hut(s: &mut Site, [wall, roof]: [Colour; 2], p: Vec2, lo: f32, [r, h, peak]: [f32; 3]) {
        let n = s.steps(14, 9, 6);
        s.post(wall, p, &[(r, lo), (0.94 * r, lo + h)], n);
        let eaves = lo + h - 0.2;
        s.post(
            roof,
            p,
            &[
                (1.32 * r, eaves),
                (0.62 * r, eaves + 0.58 * peak),
                (0., eaves + peak),
            ],
            n,
        );
    }

    /// A steep roof of straw over a hall `[x, z, l, w]`, hipped, or a low one of tin.
    pub fn thatch(s: &mut Site, c: Colour, [x, z, l, w]: [f32; 4], eaves: f32, rise: f32) {
        s.block(c, [x, z, l, w], eaves - 0.35, eaves);
        let ridge = if l > w {
            [l - 0.72 * w, 0.25]
        } else {
            [0.25, w - 0.72 * l]
        };
        s.taper(c, [x, z, l, w], eaves, eaves + rise, ridge);
    }
}
