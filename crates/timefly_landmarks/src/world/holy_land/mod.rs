//! The Holy Land: Masada, Acre, Avdat, Megiddo, the bell caves of Bet Guvrin, the tombs of
//! Bet She'arim, the caves of Mount Carmel, Bethlehem, Hebron, Sebastia and Saint Hilarion.
use super::anatolia::{ROOF, arch};
use super::castles::segment;
use super::greek::order::{Order, spread};
use super::greek::temple::{PLAIN, Temple};
use super::greek::{ASHLAR, CLAY_TILE, EARTH, MARBLE, PATCH, SCRUB, TIMBER};
use super::levant::{HONEY_WORN, reach};
use super::persia::{LEAF, MUD, PLASTER};
use super::*;

pub(super) mod acre;
mod avdat;
mod carmel;
mod guvrin;
mod hebron;
mod hilarion;
mod masada;
mod megiddo;
pub(super) mod nativity;
mod sebastia;
mod shearim;
#[cfg(test)]
mod tests;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "masada" => masada::rock(s),
        "acre-hospitaller-fortress" => acre::fortress(s),
        "acre-jazzar-mosque" => acre::mosque(s),
        "avdat" => avdat::town(s),
        "megiddo" => megiddo::mound(s),
        "bet-guvrin-bell-caves" => guvrin::bells(s),
        "bet-shearim" => shearim::tombs(s),
        "carmel-caves" => carmel::cliff(s),
        "church-of-the-nativity" => nativity::church(s),
        "hebron-ibrahimi-mosque" => hebron::enclosure(s),
        "sebastia" => sebastia::hill(s),
        "saint-hilarion" => hilarion::monastery(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// `outline` moved out from the origin by `d` on every side.
fn wider(outline: &[Vec2], d: f32) -> Vec<Vec2> {
    outline.iter().map(|p| *p + p.normalize() * d).collect()
}

impl Site<'_> {
    /// Rock rising through `rings`, outlines round the origin with the heights they stand at, from
    /// the foot up to the rim of a flat top. Each band and then the top takes its own colour.
    /// `rough` is how far, as a share, the foot of each band wanders in and out.
    pub(super) fn crag(
        &mut self,
        tones: &[Colour],
        rings: &[(Vec<Vec2>, f32)],
        cell: f32,
        rough: f32,
    ) {
        let n = self.steps(180, 72, 30);
        let last = rings.len() - 1;
        let out = |k: usize, way: Vec2| {
            let a = way.to_angle();
            let wander = (17. * a).sin() + 0.7 * (41. * a + 1.).sin() + 0.4 * (7. * a + 2.).sin();
            let share = if k == last { 0. } else { rough };
            reach(&rings[k].0, way) * (1. + share * wander)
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
            super::anatolia::on(&outs, r)
        });
    }

    /// The walls of a block of `[n, m]` rooms over `[x, z, l, w]`, `t` thick, broken down to some
    /// `mean` metres above `lo`.
    pub(super) fn rooms_left(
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

    /// A flat-roofed block of rooms round a yard, over `[x, z, l, w]`, the rooms `deep` across,
    /// with a door on the side `+z`.
    pub(super) fn yard_house(
        &mut self,
        c: Colour,
        [x, z, l, w]: [f32; 4],
        deep: f32,
        [lo, hi]: [f32; 2],
    ) {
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
}
