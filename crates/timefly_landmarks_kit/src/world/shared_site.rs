//! Cross-region `Site` methods lifted from individual world modules.

use super::anatolia::ROOF;
use super::greek::order::spread;
use super::persia::{MUD, PLASTER};
use super::*;
use crate::castles::segment;
const HONEY_WORN: Colour = [192, 162, 118];
const SIDES: [f32; 2] = [-1., 1.];
const THATCH: Colour = [170, 144, 92];

/// Cells of a grid cut by the edges of `holes`, joined along `x`, that lie in none of them.
pub fn round_holes([x, z, l, w]: [f32; 4], holes: &[[f32; 4]]) -> Vec<[f32; 4]> {
    let edges = |lo: f32, hi: f32, k: usize| {
        let mut e = vec![lo, hi];
        for h in holes {
            e.extend([h[k] - 0.5 * h[k + 2], h[k] + 0.5 * h[k + 2]].map(|v| v.clamp(lo, hi)));
        }
        e.sort_by(f32::total_cmp);
        e.dedup_by(|a, b| (*a - *b).abs() < 0.01);
        e
    };
    let (xs, zs) = (
        edges(x - 0.5 * l, x + 0.5 * l, 0),
        edges(z - 0.5 * w, z + 0.5 * w, 1),
    );
    let open = |px: f32, pz: f32| {
        holes
            .iter()
            .any(|h| (px - h[0]).abs() < 0.5 * h[2] && (pz - h[1]).abs() < 0.5 * h[3])
    };
    let mut cells = Vec::new();
    for v in zs.windows(2) {
        let mid = 0.5 * (v[0] + v[1]);
        let mut from = None;
        for (i, u) in xs.windows(2).enumerate() {
            let solid = !open(0.5 * (u[0] + u[1]), mid);
            if solid && from.is_none() {
                from = Some(u[0]);
            }
            let ends = i + 2 == xs.len();
            if let Some(a) = from.filter(|_| !solid || ends) {
                let b = if solid { u[1] } else { u[0] };
                cells.push([0.5 * (a + b), mid, b - a, v[1] - v[0]]);
                from = None;
            }
        }
    }
    cells
}

impl Site<'_> {
    pub fn boulder(&mut self, c: Colour, p: Vec2, lo: f32, r: f32) {
        let n = self.steps(8, 6, 4);
        self.post(
            c,
            p,
            &[
                (0.9 * r, lo - 0.3 * r),
                (r, lo + 0.25 * r),
                (0.6 * r, lo + 0.75 * r),
                (0., lo + 0.85 * r),
            ],
            n,
        );
    }

    pub fn gabled(&mut self, c: Colour, [x, z, w, d]: [f32; 4], [y, ridge]: [f32; 2]) {
        let cap = if w > d { [w, 0.4] } else { [0.4, d] };
        self.taper(c, [x, z, w, d], y, ridge, cap);
    }

    pub fn ridged(&mut self, c: Colour, [x, z, l, w]: [f32; 4], eaves: f32, rise: f32) {
        let cap = if l >= w { [l, 0.1] } else { [0.1, w] };
        self.taper(c, [x, z, l, w], eaves, eaves + rise, cap);
    }

    pub fn rooms_broken(&mut self, c: Colour, [x, z, l, w]: [f32; 4], t: f32, mean: f32) {
        for side in [-0.5, 0.5] {
            self.broken(c, [x, z + side * (w - t), l, t], 0., mean);
            self.broken(c, [x + side * (l - t), z, t, w - 2. * t], 0., mean);
        }
    }

    pub fn standing(&mut self, c: Colour, p: Vec2, way: Vec2, lo: f32, h: f32) {
        self.placed(p, way.to_angle(), |s| {
            s.taper(
                c,
                [0., 0., 0.15 * h, 0.26 * h],
                lo,
                lo + 0.52 * h,
                [0.13 * h, 0.2 * h],
            );
            s.taper(
                c,
                [0., 0., 0.14 * h, 0.22 * h],
                lo + 0.52 * h,
                lo + 0.83 * h,
                [0.12 * h, 0.3 * h],
            );
            let n = s.steps(10, 6, 4);
            let head = [
                (0.035 * h, lo + 0.83 * h),
                (0.06 * h, lo + 0.88 * h),
                (0.055 * h, lo + 0.95 * h),
                (0., lo + h),
            ];
            s.post(c, Vec2::ZERO, &head, n);
            if s.full() {
                for side in [-1., 1.] {
                    let shoulder = Vec3::new(0., lo + 0.8 * h, side * 0.15 * h);
                    let elbow = Vec3::new(0.05 * h, lo + 0.63 * h, side * 0.17 * h);
                    let hand = Vec3::new(0.09 * h, lo + 0.69 * h, side * 0.02 * h);
                    s.rod(c, shoulder, elbow, 0.028 * h);
                    s.rod(c, elbow, hand, 0.024 * h);
                }
            }
        });
    }

    pub fn gateway(
        &mut self,
        c: Colour,
        p: Vec2,
        [lo, top]: [f32; 2],
        [wide, deep]: [f32; 2],
        openings: &[[f32; 3]],
    ) {
        let half = 0.5 * wide;
        let high = top - lo;
        let mut line = vec![
            Vec2::new(half, 0.),
            Vec2::new(half, high),
            Vec2::new(-half, high),
            Vec2::new(-half, 0.),
        ];
        let mut from = -half;
        let mut solid = |z0: f32, z1: f32, y0: f32, y1: f32| {
            self.m.collide(
                Vec3::new(p.x, 0.5 * (y0 + y1), p.y + 0.5 * (z0 + z1)),
                Vec3::new(deep, y1 - y0, z1 - z0),
            );
        };
        for &[u, w, h] in openings {
            solid(from, u - 0.5 * w, lo, top);
            solid(u - 0.5 * w, u + 0.5 * w, lo + h, top);
            from = u + 0.5 * w;
        }
        solid(from, half, lo, top);
        let n = self.steps(8, 4, 2);
        for &[u, w, h] in openings {
            line.extend(
                crate::world::anatolia::arch(w, h, false, n)
                    .iter()
                    .rev()
                    .map(|q| *q + Vec2::X * u),
            );
        }
        self.pierced(c, point(p, lo), Vec2::Y, &line, deep);
    }

    pub fn smooth_column(&mut self, c: Colour, p: Vec2, lo: f32, [r, h]: [f32; 2]) {
        let top = lo + h;
        let shaft = [(r, lo + 0.5 * r), (0.84 * r, top - 2.1 * r)];
        let line = if self.full() {
            vec![
                (1.35 * r, lo),
                (1.3 * r, lo + 0.35 * r),
                shaft[0],
                shaft[1],
                (1.35 * r, top - 0.3 * r),
                (1.45 * r, top),
            ]
        } else {
            vec![(r, lo), shaft[1], (1.4 * r, top)]
        };
        self.post(c, p, &line, self.steps(12, 6, 4));
    }

    pub fn stump(&mut self, c: Colour, p: Vec2, lo: f32, [r, h]: [f32; 2], share: f32) {
        let line = [
            (1.3 * r, lo),
            (r, lo + 0.5 * r),
            (0.95 * r, lo + r + share * h),
        ];
        self.post(c, p, &line, self.steps(12, 6, 4));
    }

    pub fn row(
        &mut self,
        c: Colour,
        [a, b]: [Vec2; 2],
        n: usize,
        lo: f32,
        size: [f32; 2],
        share: f32,
    ) {
        for i in 0..n {
            let p = a.lerp(b, i as f32 / (n - 1).max(1) as f32);
            if share >= 1. {
                self.smooth_column(c, p, lo, size);
            } else {
                let left = share
                    * (0.2
                        + 1.6 * crate::world::greek::order::spread(i * 7 + n + a.x.abs() as usize));
                self.stump(c, p, lo, size, left.min(0.95));
            }
        }
    }

    pub fn bow(
        &mut self,
        c: Colour,
        at: Vec2,
        [r, t]: [f32; 2],
        [a, b]: [f32; 2],
        n: usize,
        y: [f32; 2],
    ) {
        let on = |i: usize| at + Vec2::from_angle(a + (b - a) * i as f32 / n as f32) * r;
        for i in 0..n {
            segment(&mut self.m, c, on(i), on(i + 1), y[0], y[1], t);
        }
    }

    pub fn crag(&mut self, tones: &[Colour], rings: &[(Vec<Vec2>, f32)], cell: f32, rough: f32) {
        let n = self.steps(180, 72, 30);
        let last = rings.len() - 1;
        let out = |k: usize, way: Vec2| {
            let a = way.to_angle();
            let wander = (17. * a).sin() + 0.7 * (41. * a + 1.).sin() + 0.4 * (7. * a + 2.).sin();
            let share = if k == last { 0. } else { rough };
            crate::world::levant::reach(&rings[k].0, way) * (1. + share * wander)
        };
        let ring = |k: usize| -> Vec<Vec3> {
            (0..n)
                .map(|i| point(radial(i, n) * out(k, radial(i, n)), rings[k].1))
                .collect()
        };
        let lines: Vec<_> = (0..=last).map(ring).collect();
        for (band, pair) in lines.windows(2).enumerate() {
            let (low, high) = (&pair[0], &pair[1]);
            for i in 0..n {
                let j = (i + 1) % n;
                let quad = [low[i], low[j], high[j], high[i]];
                let away = point(radial(i, n), 0.4);
                face(self.m.part(tones[band]), &quad, away);
            }
        }
        let rim = &lines[last];
        let cap = tones[tones.len() - 1];
        for i in 0..n {
            let fan = [Vec3::Y * rim[i].y, rim[i], rim[(i + 1) % n]];
            face(self.m.part(cap), &fan, Vec3::Y);
        }
        let half = rings[0].0.iter().fold(Vec2::ZERO, |m, p| m.max(p.abs()));
        self.heap(half, cell, |p| {
            let way = p.normalize_or(Vec2::X);
            let r = p.length();
            let outs: Vec<_> = (0..=last).map(|k| (out(k, way), rings[k].1)).collect();
            if r <= outs[last].0 {
                return outs[last].1;
            }
            crate::world::anatolia::on(&outs, r)
        });
    }

    pub fn rooms_left(
        &mut self,
        c: Colour,
        [x, z, l, w]: [f32; 4],
        [n, m]: [usize; 2],
        t: f32,
        [lo, mean]: [f32; 2],
    ) {
        for i in 0..=n {
            let u = (l - t) * (i as f32 / n as f32 - 0.5);
            self.broken(c, [x + u, z, t, w], lo, mean);
        }
        for i in 0..=m {
            let v = (w - t) * (i as f32 / m as f32 - 0.5);
            self.broken(c, [x, z + v, l, t], lo, mean);
        }
    }

    pub fn yard_house(&mut self, c: Colour, [x, z, l, w]: [f32; 4], deep: f32, [lo, hi]: [f32; 2]) {
        for side in [-1., 1.] {
            let u = x + side * 0.5 * (l - deep);
            self.block(c, [u, z, deep, w], lo, hi);
            self.block(ROOF, [u, z, deep - 0.9, w - 0.9], hi, hi + 0.12);
        }
        let v = 0.5 * (w - deep);
        self.block(c, [x, z - v, l - 2. * deep, deep], lo, hi);
        self.block(ROOF, [x, z - v, l - 2. * deep, deep - 0.9], hi, hi + 0.12);
        let gate = [2.4, 3.];
        let inner = [x, z + v, l - 2. * deep, deep];
        self.room(c, inner, 0.9, [lo, hi], [[0., 0.], [0., 0.], gate, gate]);
        self.block(ROOF, inner, hi, hi + 0.13);
    }

    pub fn mound(&mut self, c: Colour, profile: &[(f32, f32)], cell: f32) {
        let n = self.m.colliders.len();
        self.turn(c, [0., 0.], profile);
        self.m.colliders.truncate(n);
        self.heap(Vec2::splat(profile[0].0), cell, |p| {
            crate::world::anatolia::on(profile, p.length())
        });
    }

    pub fn houses(
        &mut self,
        [x, z, l, w]: [f32; 4],
        lo: f32,
        gap: f32,
        h: f32,
        keep: impl Fn(Vec2) -> bool,
    ) {
        let (n, m) = ((l / gap) as usize, (w / gap) as usize);
        for i in 0..n * m {
            let cell = Vec2::new((i % n) as f32 + 0.5, (i / n) as f32 + 0.5) * gap;
            let p = Vec2::new(x - 0.5 * l, z - 0.5 * w) + cell;
            if !keep(p) {
                continue;
            }
            let (a, b) = (
                crate::world::greek::order::spread(i * 3 + 5),
                crate::world::greek::order::spread(i * 5 + 9),
            );
            let hi = lo + h * (0.7 + 0.6 * a);
            let c = [MUD, PLASTER, HONEY_WORN][i % 3];
            let size = 0.86 * gap;
            let side = if b < 0.5 { 1. } else { -1. };
            // An L of rooms, and a wall round the rest of the yard.
            let at = [p.x, p.y - side * 0.29 * size, size, 0.42 * size];
            self.block(c, at, lo, hi);
            if self.near() {
                let wing = [p.x + side * 0.3 * size, p.y + side * 0.21 * size];
                self.block(c, [wing[0], wing[1], 0.4 * size, 0.58 * size], lo, hi - 1.);
                let wall = [p.x - side * 0.2 * size, p.y + side * 0.48 * size];
                self.block(c, [wall[0], wall[1], 0.6 * size, 0.5], lo, lo + 2.6);
            }
            if self.full() {
                self.block(
                    ROOF,
                    [at[0], at[1], at[2] - 0.8, at[3] - 0.8],
                    hi,
                    hi + 0.12,
                );
                let door = p.y - side * 0.08 * size + side * 0.03;
                self.block(
                    DARK,
                    [p.x - side * 0.2 * size, door, 1.2, 0.1],
                    lo,
                    lo + 2.1,
                );
            }
        }
    }

    pub fn slab_round(&mut self, c: Colour, at: [f32; 4], holes: &[[f32; 4]], lo: f32, hi: f32) {
        for cell in round_holes(at, holes) {
            self.block(c, cell, lo, hi);
        }
    }

    pub fn land(
        &mut self,
        half: Vec2,
        cells: [usize; 2],
        height: impl Fn(Vec2) -> f32,
        tone: impl Fn(Vec2, f32) -> Option<Colour>,
    ) {
        let n = cells.map(|n| self.steps(n, n / 2, n / 4));
        let step = 2. * half / Vec2::new(n[0] as f32, n[1] as f32);
        let at = |i: usize, k: usize| Vec2::new(i as f32, k as f32) * step - half;
        for i in 0..n[0] {
            for k in 0..n[1] {
                let quad = [at(i, k), at(i + 1, k), at(i + 1, k + 1), at(i, k + 1)];
                let high = quad.map(&height);
                let steep =
                    (high[0] - high[2]).abs().max((high[1] - high[3]).abs()) / step.length();
                let Some(c) = tone(0.5 * (quad[0] + quad[2]), steep) else {
                    continue;
                };
                let top: [Vec3; 4] = std::array::from_fn(|j| point(quad[j], high[j]));
                face(self.m.part(c), &top, Vec3::Y);
                let edges = [
                    (k == 0, [0, 1], Vec3::NEG_Z),
                    (i + 1 == n[0], [1, 2], Vec3::X),
                    (k + 1 == n[1], [2, 3], Vec3::Z),
                    (i == 0, [3, 0], Vec3::NEG_X),
                ];
                for (_, [a, b], out) in edges.into_iter().filter(|e| e.0) {
                    let foot = |j: usize| Vec3::new(top[j].x, 0., top[j].z);
                    face(self.m.part(c), &[top[a], top[b], foot(b), foot(a)], out);
                }
            }
        }
    }

    pub fn seated(&mut self, c: Colour, p: Vec2, way: Vec2, lo: f32, h: f32) {
        self.placed(p, way.to_angle(), |s| {
            s.taper(
                c,
                [0.06 * h, 0., 0.56 * h, 0.86 * h],
                lo,
                lo + 0.22 * h,
                [0.42 * h, 0.66 * h],
            );
            s.taper(
                c,
                [-0.05 * h, 0., 0.3 * h, 0.44 * h],
                lo + 0.22 * h,
                lo + 0.7 * h,
                [0.22 * h, 0.5 * h],
            );
            let n = s.steps(10, 6, 4);
            let head = [
                (0.07 * h, lo + 0.7 * h),
                (0.12 * h, lo + 0.8 * h),
                (0.1 * h, lo + 0.91 * h),
                (0.05 * h, lo + 0.95 * h),
                (0., lo + h),
            ];
            s.post(c, Vec2::new(-0.03 * h, 0.), &head, n);
            if s.full() {
                for side in [-1., 1.] {
                    let shoulder = Vec3::new(-0.04 * h, lo + 0.66 * h, side * 0.25 * h);
                    let elbow = Vec3::new(0.04 * h, lo + 0.36 * h, side * 0.31 * h);
                    let hand = Vec3::new(0.2 * h, lo + 0.26 * h, side * 0.08 * h);
                    s.rod(c, shoulder, elbow, 0.055 * h);
                    s.rod(c, elbow, hand, 0.045 * h);
                }
            }
        });
    }

    pub fn crest(&mut self, c: Colour, at: Vec3, out: Vec2, outline: &[Vec2], deep: f32) {
        self.relief(c, at, out, outline, 0.5 * deep);
        let back: Vec<_> = outline.iter().map(|p| Vec2::new(-p.x, p.y)).collect();
        self.relief(c, at, -out, &back, 0.5 * deep);
    }

    pub fn roadway(&mut self, c: Colour, [w, d]: [f32; 2], n: usize, at: impl Fn(f32) -> Vec3) {
        for i in 0..n {
            let [a, b] = [i, i + 1].map(|j| at(j as f32 / n as f32));
            self.girder(c, w, a, b, [a.y - d, b.y - d]);
            if self.near() {
                for side in SIDES {
                    let off = Vec3::new(0., 0.9, side * (w * 0.5 - 0.12));
                    self.rod(c, a + off, b + off, 0.12);
                    self.rod(c, a + off - Vec3::Y, a + off, 0.09);
                }
            }
        }
    }

    pub fn arch_bay(
        &mut self,
        c: Colour,
        [x, z, l, w]: [f32; 4],
        spring: f32,
        rise: f32,
        top: f32,
    ) {
        self.voussoirs(c, w, self.steps(16, 10, 6), |t| {
            let angle = t * PI;
            (
                Vec3::new(x - l * 0.5 * angle.cos(), top, z),
                spring + rise * angle.sin(),
            )
        });
    }

    pub fn range(&mut self, [wall, roof]: [Colour; 2], [x, z, l, w]: [f32; 4], h: f32, rise: f32) {
        self.block(wall, [x, z, l, w], 0., h);
        let ridge = if l >= w { [l - 1., 0.4] } else { [0.4, w - 1.] };
        self.taper(roof, [x, z, l + 0.8, w + 0.8], h, h + rise, ridge);
        if self.near() {
            let along = if l >= w { Vec2::X } else { Vec2::Y };
            let n = (l.max(w) / 4.).floor().max(1.) as usize;
            for sign in [-1., 1.] {
                let normal = along.perp() * sign;
                let p = Vec2::new(x, z) + normal * (l.min(w) * 0.5 + 0.06);
                for i in 0..n {
                    let q = p + along * l.max(w) * ((i as f32 + 0.5) / n as f32 - 0.5);
                    let rows = if self.full() && h > 9. { 2 } else { 1 };
                    for j in 0..rows {
                        let y = h / rows as f32;
                        let base = y * (j as f32 + 0.22);
                        let window = [
                            (-0.82, 0.),
                            (0.82, 0.),
                            (0.82, 0.54),
                            (0., 0.65),
                            (-0.82, 0.54),
                        ]
                        .map(|(u, v)| point(q + along * u, base + y * v));
                        face(self.m.part(DARK), &window, point(normal, 0.));
                    }
                }
            }
        }
    }

    pub fn girder(&mut self, c: Colour, w: f32, a: Vec3, b: Vec3, bottom: [f32; 2]) {
        let section = |p: Vec3, y: f32| {
            let z = Vec3::Z * (w * 0.5);
            let q = Vec3::new(p.x, y, p.z);
            [p - z, p + z, q + z, q - z]
        };
        let [lo, hi] = bottom;
        let left = section(a, lo);
        let right = section(b, hi);
        let part = self.m.part(c);
        face(part, &left, Vec3::NEG_X);
        face(part, &right, Vec3::X);
        for (i, out) in [Vec3::Y, Vec3::Z, Vec3::NEG_Y, Vec3::NEG_Z]
            .into_iter()
            .enumerate()
        {
            let j = (i + 1) % 4;
            face(part, &[left[i], left[j], right[j], right[i]], out);
        }
        let min = a.min(b).with_y(lo.min(hi));
        let max = a.max(b);
        // At long spans rounding the centre can otherwise exclude a shared
        // edge from both boxes. Enclose both endpoints after rounding.
        let centre = (min + max) * 0.5;
        let half = (centre - min).max(max - centre);
        self.m.collide(centre, 2. * half + Vec3::Z * w);
    }

    pub fn voussoirs(&mut self, c: Colour, w: f32, n: usize, at: impl Fn(f32) -> (Vec3, f32)) {
        for i in 0..n {
            let [(a, h), (b, k)] = [i, i + 1].map(|j| at(j as f32 / n as f32));
            self.girder(c, w, a, b, [h, k]);
            if self.near() {
                for side in SIDES {
                    let off = Vec3::Z * (side * w * 0.5);
                    self.rod(PALE, a.with_y(h) + off, b.with_y(k) + off, 0.21);
                }
            }
        }
    }

    pub fn patch(&mut self, c: Colour, at: Vec3, out: Vec2, u: [f32; 2], y: [f32; 2]) {
        let along = point(out.perp(), 0.);
        let p = |i: usize, j: usize| at + along * u[i] + Vec3::Y * y[j];
        let quad = [p(0, 0), p(1, 0), p(1, 1), p(0, 1)];
        face(self.m.part(c), &quad, point(out, 0.));
    }

    pub fn forest(
        &mut self,
        [x, z, l, w]: [f32; 4],
        n: usize,
        [least, most]: [f32; 2],
        lo: impl Fn(Vec2) -> Option<f32>,
    ) {
        for i in 0..n {
            let p = Vec2::new(
                x + l * (spread(i * 17 + 3) - 0.5),
                z + w * (spread(i * 31 + 11) - 0.5),
            );
            if let Some(lo) = lo(p) {
                self.tree(p, lo, least + (most - least) * spread(i * 3 + 7));
            }
        }
    }

    pub fn arc(
        &mut self,
        c: Colour,
        p: Vec2,
        [r, t]: [f32; 2],
        [a, b]: [f32; 2],
        n: usize,
        y: [f32; 2],
    ) {
        let way = |i: usize| Vec2::from_angle(a + (b - a) * i as f32 / n as f32);
        for i in 0..n {
            let (u, v) = (way(i), way(i + 1));
            let quad = [u * r, u * (r + t), v * (r + t), v * r].map(|q| p + q);
            self.polygon(c, &quad, y[0], y[1]);
        }
    }

    pub fn round_wall(
        &mut self,
        c: Colour,
        p: Vec2,
        [r, t]: [f32; 2],
        y: [f32; 2],
        way: f32,
        wide: f32,
    ) {
        let gap = 0.5 * wide / r;
        let n = self.steps(14, 9, 6);
        self.arc(c, p, [r - t, t], [way + gap, way + TAU - gap], n, y);
    }

    pub fn cone(&mut self, p: Vec2, r: f32, [eaves, rise]: [f32; 2]) {
        let n = self.steps(12, 8, 6);
        let line = [
            (r, eaves),
            (0.55 * r, eaves + 0.5 * rise),
            (0., eaves + rise),
        ];
        self.post(THATCH, p, &line, n);
    }

    pub fn half_round(
        &mut self,
        c: Colour,
        [x, z, l, w]: [f32; 4],
        [lo, rise]: [f32; 2],
        t: f32,
        turned: bool,
    ) {
        let (long, half) = if turned { (w, 0.5 * l) } else { (l, 0.5 * w) };
        let lay = |along: f32, across: f32, y: f32| {
            if turned {
                Vec3::new(x + across, y, z + along)
            } else {
                Vec3::new(x + along, y, z + across)
            }
        };
        let n = self.steps(12, 8, 5);
        for d in [0., t] {
            if d == 0. && !self.near() {
                continue;
            }
            self.shell(c, n, 1, |u, v| {
                let (sin, cos) = (PI * u).sin_cos();
                lay(
                    (v - 0.5) * (long + 2. * d),
                    (half + d) * cos,
                    lo + (rise + d) * sin,
                )
            });
        }
        let line: Vec<_> = (0..=n)
            .map(|i| {
                let (sin, cos) = (PI * i as f32 / n as f32).sin_cos();
                Vec2::new((half + t) * cos, (rise + t) * sin)
            })
            .collect();
        let way = if turned { Vec2::X } else { Vec2::Y };
        for side in [-1., 1.] {
            let at = lay(side * 0.5 * (long + t), 0., lo);
            self.pierced(c, at, way, &line, t);
            let size = lay(t, 1.5 * half, 0.8 * rise) - lay(0., 0., 0.);
            self.m.collide(at + Vec3::Y * 0.4 * rise, size.abs());
        }
    }
}

/// Shared polygonal wall helper for Waterloo campus buildings and Blue Lagoon works.
pub struct FacadeWall {
    pub a: Vec2,
    pub along: Vec2,
    pub out: Vec2,
    pub length: f32,
    pub lo: f32,
    pub hi: f32,
}

impl FacadeWall {
    pub fn round(outline: &[Vec2], lo: f32, hi: f32) -> Vec<Self> {
        let area: f32 = (0..outline.len())
            .map(|i| outline[i].perp_dot(outline[(i + 1) % outline.len()]))
            .sum();
        let turn = area.signum();
        let n = outline.len();
        (0..n)
            .filter_map(|i| {
                let (a, b) = (outline[i], outline[(i + 1) % n]);
                let along = (b - a).try_normalize()?;
                (hi - lo > 0.1).then_some(Self {
                    a,
                    along,
                    out: -along.perp() * turn,
                    length: a.distance(b),
                    lo,
                    hi,
                })
            })
            .collect()
    }

    fn at(&self, u: f32, y: f32, off: f32) -> Vec3 {
        point(self.a + self.along * u + self.out * off, y)
    }

    pub fn panel(&self, s: &mut Site, c: Colour, [u0, u1]: [f32; 2], [y0, y1]: [f32; 2], off: f32) {
        let corners = [
            self.at(u0, y0, off),
            self.at(u1, y0, off),
            self.at(u1, y1, off),
            self.at(u0, y1, off),
        ];
        face(s.m.part(c), &corners, point(self.out, 0.));
    }

    fn rib(&self, s: &mut Site, c: Colour, u: [f32; 2], y: [f32; 2], deep: f32) {
        self.panel(s, c, u, y, deep);
        let ([u0, u1], [y0, y1]) = (u, y);
        let (along, up) = (point(self.along, 0.), Vec3::Y);
        let sides = [
            ([(u0, y1), (u1, y1)], up),
            ([(u0, y0), (u0, y1)], -along),
            ([(u1, y0), (u1, y1)], along),
        ];
        let flat = u1 - u0 > y1 - y0;
        for ([p, q], out) in if flat { &sides[..1] } else { &sides[1..] }.iter().copied() {
            let corners = [
                self.at(p.0, p.1, 0.),
                self.at(q.0, q.1, 0.),
                self.at(q.0, q.1, deep),
                self.at(p.0, p.1, deep),
            ];
            face(s.m.part(c), &corners, out);
        }
    }

    pub fn piers(&self, s: &mut Site, c: Colour, width: f32, thick: f32, deep: f32) {
        if !s.full() {
            return;
        }
        let wide = if s.full() { width } else { width * 2. };
        let n = (self.length / wide).round().max(1.) as usize;
        for i in 0..=n {
            let u = (self.length * i as f32 / n as f32).clamp(thick / 2., self.length - thick / 2.);
            self.rib(
                s,
                c,
                [u - thick / 2., u + thick / 2.],
                [self.lo, self.hi],
                deep,
            );
        }
    }
}
