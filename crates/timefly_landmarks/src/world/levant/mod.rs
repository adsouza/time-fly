//! Syria, Iraq and Lebanon: Palmyra, Bosra, Aleppo, Saint Simeon, Hatra, Ashur, Erbil, Byblos,
//! Anjar, the Cedars of God, the fair at Tripoli and Beaufort Castle. The Roman parts use the kit
//! in [`greek`](super::greek), the mud-brick ones that in [`persia`](super::persia).
use super::anatolia::{ROOF, arch};
use super::castles::segment;
use super::greek::order::{Order, spread};
use super::greek::temple::Temple;
use super::greek::theatre::{Seats, Theatre, Tier};
use super::greek::{ASHLAR, BRONZE, CLAY_TILE, EARTH, MARBLE, PATCH, RUBBLE, SCRUB, TIMBER, WORN};
use super::persia::{LEAF, MUD, PLASTER};
use super::*;

mod aleppo;
mod anjar;
mod ashur;
mod beaufort;
mod bosra;
mod byblos;
mod cedars;
mod erbil;
mod hatra;
mod palmyra;
mod simeon;
#[cfg(test)]
mod tests;
mod tripoli;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "palmyra-bel-temple" => palmyra::bel(s),
        "palmyra-arch" => palmyra::street(s),
        "palmyra-theatre" => palmyra::theatre(s),
        "bosra-theatre" => bosra::theatre(s),
        "aleppo-citadel" => aleppo::citadel(s),
        "aleppo-great-mosque" => aleppo::mosque(s),
        "saint-simeon" => simeon::church(s),
        "hatra-great-temple" => hatra::sanctuary(s),
        "ashur-ziggurat" => ashur::ziggurat(s),
        "erbil-citadel" => erbil::citadel(s),
        "byblos-castle" => byblos::castle(s),
        "byblos-obelisk-temple" => byblos::obelisks(s),
        "anjar" => anjar::city(s),
        "cedars-of-god" => cedars::grove(s),
        "tripoli-fair" => tripoli::fair(s),
        "beaufort-castle" => beaufort::castle(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// The honey-coloured limestone of the desert cities.
pub(super) const HONEY: Colour = [216, 188, 142];
pub(super) const HONEY_WORN: Colour = [192, 162, 118];

/// How far out from the origin `outline` lies toward `way`.
pub(super) fn reach(outline: &[Vec2], way: Vec2) -> f32 {
    let mut far = 0_f32;
    for (i, &a) in outline.iter().enumerate() {
        let edge = outline[(i + 1) % outline.len()] - a;
        let across = way.perp_dot(edge);
        if across.abs() < 1e-6 {
            continue;
        }
        let (along, out) = (a.perp_dot(way) / across, a.perp_dot(edge) / across);
        if (0. ..=1.).contains(&along) && out > 0. {
            far = far.max(out);
        }
    }
    far
}

impl Site<'_> {
    /// A hill with a flat top, from the outline of its `foot` on the ground up to that of its
    /// `top`, `h` high. Both go round the origin.
    pub(super) fn hill(&mut self, c: Colour, cap: Colour, foot: &[Vec2], top: &[Vec2], h: f32) {
        let n = self.steps(72, 36, 18);
        let ring = |line: &[Vec2], y: f32| -> Vec<Vec3> {
            (0..n)
                .map(|i| {
                    let way = radial(i, n);
                    point(way * reach(line, way), y)
                })
                .collect()
        };
        let (low, high) = (ring(foot, 0.), ring(top, h));
        for i in 0..n {
            let j = (i + 1) % n;
            let out = low[i] + Vec3::Y * 3.;
            face(self.m.part(c), &[low[i], low[j], high[j], high[i]], out);
            face(self.m.part(cap), &[Vec3::Y * h, high[i], high[j]], Vec3::Y);
        }
        let half = foot.iter().fold(Vec2::ZERO, |m, p| m.max(p.abs()));
        self.heap(half, 9., |p| {
            let way = p.normalize_or(Vec2::X);
            let (a, b, r) = (reach(foot, way), reach(top, way), p.length());
            h * ((a - r) / (a - b).max(0.1)).clamp(0., 1.)
        });
    }

    /// Fallen blocks strewn over `[x, z, l, w]` on `lo`.
    pub(super) fn strewn(
        &mut self,
        c: Colour,
        [x, z, l, w]: [f32; 4],
        lo: f32,
        n: usize,
        size: f32,
    ) {
        for i in 0..n {
            let k = size * (0.5 + spread(i * 3 + 11));
            let p = Vec2::new(
                x + (l - 2. * k) * (spread(i * 5 + 1) - 0.5),
                z + (w - 2. * k) * (spread(i * 7 + 2) - 0.5),
            );
            let hi = (lo + k * (0.4 + 0.7 * spread(i + 40))).max(0.62);
            let cap = [0.8 * k, 0.6 * k];
            self.taper(c, [p.x, p.y, 1.3 * k, k], lo, hi, cap);
        }
    }

    /// Houses with flat roofs round their yards, one to each square of `gap` over `[x, z, l, w]`,
    /// where `keep` allows, `h` metres high or so.
    pub(super) fn houses(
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
            let (a, b) = (spread(i * 3 + 5), spread(i * 5 + 9));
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
}
