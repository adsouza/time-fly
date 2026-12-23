//! Roman and Punic North Africa, and the holy mountain of Kush: Timgad, Djémila, the royal
//! mausoleum near Tipasa, Sabratha, Cyrene, Dougga, Volubilis, Kerkuane, Abu Mena and Gebel Barkal.
use super::anatolia::arch;
use super::castles::segment;
use super::greek::order::{Order, spread};
use super::greek::temple::{Ruin, Temple};
use super::greek::theatre::{Seats, Theatre, Tier};
use super::greek::{CLAY_TILE, EARTH, GILT, MARBLE, PATCH, SCRUB, TIMBER, WORN};
use super::persia::{MUD, PLASTER};
use super::*;

mod barkal;
mod cyrene;
mod djemila;
mod dougga;
mod kerkuane;
mod mausoleum;
mod mena;
mod sabratha;
#[cfg(test)]
mod tests;
mod timgad;
mod volubilis;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "timgad-trajan-arch" => timgad::gate(s),
        "djemila-severan-forum" => djemila::forum(s),
        "mauretanian-mausoleum" => mausoleum::tomb(s),
        "sabratha-theatre" => sabratha::theatre(s),
        "cyrene-zeus-temple" => cyrene::temple(s),
        "dougga-capitol" => dougga::capitol(s),
        "volubilis-basilica" => volubilis::centre(s),
        "kerkuane" => kerkuane::town(s),
        "abu-mena" => mena::shrine(s),
        "gebel-barkal" => barkal::mountain(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// A wall with no doorway in it, for [`Site::room`].
const NONE: [f32; 2] = [0., 0.];

impl Site<'_> {
    /// A wall across `x` with round arches through it, about `p` and `wide` along `z`, from `lo` to
    /// `top`. Each opening is `[along, wide, tall]`, in order.
    pub(super) fn gateway(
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
            line.extend(arch(w, h, false, n).iter().rev().map(|q| *q + Vec2::X * u));
        }
        self.pierced(c, point(p, lo), Vec2::Y, &line, deep);
    }

    /// A smooth column `[radius, height]` with its foot and capital in one turning, for rows of
    /// them.
    pub(super) fn smooth_column(&mut self, c: Colour, p: Vec2, lo: f32, [r, h]: [f32; 2]) {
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

    /// The same column broken off at `share` of its height.
    pub(super) fn stump(&mut self, c: Colour, p: Vec2, lo: f32, [r, h]: [f32; 2], share: f32) {
        let line = [
            (1.3 * r, lo),
            (r, lo + 0.5 * r),
            (0.95 * r, lo + r + share * h),
        ];
        self.post(c, p, &line, self.steps(12, 6, 4));
    }

    /// `n` columns from `a` to `b`, whole or broken to some `share` of their height.
    pub(super) fn row(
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
                let left = share * (0.2 + 1.6 * spread(i * 7 + n + a.x.abs() as usize));
                self.stump(c, p, lo, size, left.min(0.95));
            }
        }
    }

    /// A curved wall `t` thick, `r` out from `at`, from angle `a` to `b` in `n` flat pieces.
    pub(super) fn bow(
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
}
