//! Columns of the three orders, and what is left of a wall.
use super::super::super::models::Collider;
use super::super::super::parts::{lathe, lathe_caps, lathe_sides};
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::world) enum Order {
    /// Fluted straight up from the floor, under a plain round capital.
    Doric,
    /// On a moulded foot, under a capital with scrolls.
    Ionic,
    /// On a moulded foot, under a bell of leaves.
    Corinthian,
}

/// A repeatable number from 0 to 1 for each `seed`.
pub(in crate::world) fn spread(seed: usize) -> f32 {
    let h = (seed as u32 + 1)
        .wrapping_mul(0x9E37_79B9)
        .rotate_left(15)
        .wrapping_mul(0x85EB_CA6B);
    (h >> 8) as f32 / (1 << 24) as f32
}

/// How much a shaft narrows by its top.
const NARROWING: f32 = 0.8;
const FLUTES: usize = 20;

impl Site<'_> {
    /// A column `[radius, height]` standing at `p` on the floor at `lo`. `share` of it is left: 1
    /// has its capital, and less is broken off.
    pub(in crate::world) fn order_column(
        &mut self,
        c: Colour,
        order: Order,
        p: Vec2,
        lo: f32,
        [r, height]: [f32; 2],
        share: f32,
    ) {
        let capital = match order {
            Order::Doric => 0.95 * r,
            Order::Ionic => 0.9 * r,
            Order::Corinthian => 2.2 * r,
        };
        let foot = if order == Order::Doric { 0. } else { 0.8 * r };
        let whole = share >= 1.;
        let top = if whole {
            lo + height - capital
        } else {
            lo + (height * share).max(foot + 0.2)
        };
        let shaft = height - capital;
        // A slight swelling: the shaft narrows less over its lower half.
        let radius = |y: f32| {
            let t = ((y - lo) / shaft).clamp(0., 1.);
            r * (1. - (1. - NARROWING) * t * (0.7 + 0.3 * t))
        };
        let start = lo + foot;
        let mut rings = vec![start, top];
        if self.full() && top - start > 0.5 * shaft {
            rings.insert(1, 0.5 * (start + top));
        }
        if self.full() {
            let at = |i: usize, y: f32| {
                let hollow = if i.is_multiple_of(2) { 1. } else { 0.93 };
                point(p + radial(i, 2 * FLUTES) * radius(y) * hollow, y)
            };
            let part = self.m.part(c);
            for band in rings.windows(2) {
                for i in 0..2 * FLUTES {
                    let out = point(radial(2 * i + 1, 4 * FLUTES), 0.);
                    let quad = [
                        at(i, band[0]),
                        at(i + 1, band[0]),
                        at(i + 1, band[1]),
                        at(i, band[1]),
                    ];
                    face(part, &quad, out);
                }
            }
            if !whole {
                lathe_caps(part, p, &[(0., lo), (radius(top) * 0.95, top)], 12, 0.);
            }
        } else {
            let n = self.steps(12, 9, 6);
            let profile = [(radius(start), start), (radius(top), top)];
            lathe_sides(self.m.round_part(c), p, &profile, n, 0.);
            lathe_caps(self.m.part(c), p, &profile, n, 0.);
        }
        if foot > 0. && self.near() {
            let n = self.steps(16, 8, 6);
            lathe(
                self.m.part(c),
                p,
                &[
                    (1.32 * r, lo),
                    (1.32 * r, lo + 0.28 * r),
                    (1.12 * r, lo + 0.42 * r),
                    (1.24 * r, lo + 0.58 * r),
                    (1.08 * r, lo + foot),
                ],
                n,
                0.,
            );
        }
        self.m.collide(
            point(p, 0.5 * (lo + top)),
            Vec3::new(1.7 * r, top - lo, 1.7 * r),
        );
        if whole {
            self.capital(c, order, p, top, r, capital);
        }
    }

    fn capital(&mut self, c: Colour, order: Order, p: Vec2, lo: f32, r: f32, height: f32) {
        let n = self.steps(16, 8, 6);
        let neck = NARROWING * r;
        let top = lo + height;
        let slab = top - 0.42 * r;
        if self.near() {
            let part = self.m.part(c);
            match order {
                Order::Doric => {
                    lathe_sides(part, p, &[(neck, lo), (1.2 * r, slab)], n, 0.);
                }
                Order::Ionic => {
                    lathe_sides(part, p, &[(neck, lo), (neck, slab)], n, 0.);
                    if self.full() {
                        // A roll at each side ends in a scroll at front and back.
                        for side in [-1., 1.] {
                            let q = p + Vec2::Y * side * 1.05 * r;
                            let ends = [-1., 1.].map(|e| point(q + Vec2::X * e * r, lo + 0.25 * r));
                            self.m.part(c).prism(ends[0], ends[1], 0.42 * r);
                        }
                    }
                }
                Order::Corinthian => {
                    let mid = 0.5 * (lo + slab);
                    lathe_sides(
                        part,
                        p,
                        &[
                            (neck, lo),
                            (1.12 * neck, mid - 0.1 * r),
                            (1.32 * neck, mid),
                            (1.06 * neck, mid + 0.02),
                            (1.5 * neck, slab),
                        ],
                        n.min(12),
                        0.,
                    );
                }
            }
        }
        let wide = 2.5 * r;
        self.block(c, [p.x, p.y, wide, wide], slab, top);
    }

    /// Drums of a column that fell from `p` toward `way`, still in a row like cut sausage.
    pub(in crate::world) fn fallen(
        &mut self,
        c: Colour,
        p: Vec2,
        way: Vec2,
        lo: f32,
        r: f32,
        drums: usize,
    ) {
        let n = self.steps(14, 9, 5);
        let thick = 1.05 * r;
        for i in 0..drums {
            let seed = i + (p.x.abs() * 31. + p.y.abs() * 7.) as usize;
            let along = p + way * (thick + 0.35 * r) * (i as f32 + 0.5);
            // Each slumps toward the one before it.
            let lean = 0.25 + 0.35 * spread(seed);
            let axis = (point(way, 0.) + Vec3::Y * lean).normalize();
            let across = Vec3::new(-way.y, 0., way.x);
            let up = across.cross(axis);
            let up = if up.y < 0. { -up } else { up };
            let centre = point(along, lo + r * 0.86);
            let ring = |end: f32| -> Vec<Vec3> {
                (0..n)
                    .map(|k| {
                        let a = radial(k, n) * r * 0.92;
                        centre + axis * end * thick * 0.5 + across * a.x + up * a.y
                    })
                    .collect()
            };
            let (back, front) = (ring(-1.), ring(1.));
            let part = self.m.part(c);
            face(part, &back, -axis);
            face(part, &front, axis);
            for k in 0..n {
                let j = (k + 1) % n;
                let quad = [back[k], back[j], front[j], front[k]];
                let out = (quad[0] + quad[1] + quad[2] + quad[3]) * 0.25 - centre;
                face(part, &quad, out);
            }
        }
        let length = drums as f32 * (thick + 0.35 * r);
        self.m.colliders.push(Collider {
            shell: None,
            yaw: -way.to_angle(),
            centre: point(p + way * 0.5 * length, lo + 0.8 * r),
            half: Vec3::new(0.5 * length, 0.8 * r, 0.9 * r),
        });
    }

    /// A broken wall over `[x, z, l, w]`, some `mean` metres high above `lo`.
    pub(in crate::world) fn broken(
        &mut self,
        c: Colour,
        [x, z, l, w]: [f32; 4],
        lo: f32,
        mean: f32,
    ) {
        let long = l.max(w);
        let n = self
            .steps(
                (long / 2.2).ceil() as usize,
                (long / 5.).ceil() as usize,
                (long / 12.).ceil() as usize,
            )
            .max(1);
        for i in 0..n {
            let t = (i as f32 + 0.5) / n as f32 - 0.5;
            let seed = i + (x.abs() * 17. + z.abs() * 5. + long) as usize;
            let top = lo + mean * (0.55 + 0.9 * spread(seed));
            let at = if l >= w {
                [x + t * l, z, l / n as f32, w]
            } else {
                [x, z + t * w, l, w / n as f32]
            };
            self.block(c, at, lo, top);
        }
    }
}
