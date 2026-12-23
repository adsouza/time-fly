//! Jordan, Sinai and the hills between them and the sea: Quseir Amra, Um er-Rasas, Umm al-Jimal,
//! the Baptism Site, As-Salt, Wadi Rum, Aqaba's reef, Saint Catherine's Monastery, Battir, the
//! Shrine of the Báb and Dizengoff Square.
use super::anatolia::{ROOF, arch};
use super::castles::segment;
use super::greek::order::spread;
use super::greek::{CLAY_TILE, EARTH, GILT, MARBLE, PATCH, TIMBER};
use super::holy_land::acre::palm;
use super::holy_land::nativity::pitched;
use super::levant::HONEY;
use super::persia::{LEAF, MUD, PLASTER};
use super::*;

mod amra;
mod aqaba;
mod bab;
mod battir;
mod bethany;
mod catherine;
mod dizengoff;
mod jimal;
mod rasas;
mod rum;
mod salt;
#[cfg(test)]
mod tests;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "quseir-amra" => amra::bath(s),
        "um-er-rasas" => rasas::tower(s),
        "umm-al-jimal" => jimal::barracks(s),
        "bethany-beyond-the-jordan" => bethany::pool(s),
        "as-salt" => salt::house(s),
        "wadi-rum" => rum::bridge(s),
        "aqaba-reef" => aqaba::reef(s),
        "saint-catherines-monastery" => catherine::monastery(s),
        "battir" => battir::terraces(s),
        "shrine-of-the-bab" => bab::shrine(s),
        "dizengoff-square" => dizengoff::square(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// A wall with no doorway in it, for [`Site::room`].
const NONE: [f32; 2] = [0., 0.];

impl Site<'_> {
    /// A half-round vault `t` thick over a room `[x, z, l, w]` (measured inside), its axis along
    /// `x`, or along `z` when `turned`, springing at `lo`. Its ends are walled up.
    pub(super) fn half_round(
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

    /// Round-headed windows or niches along the wall face through `at`, whose outer side looks
    /// along `out`: `n` of them `gap` apart, `[wide, tall]` each.
    pub(super) fn lights(
        &mut self,
        c: Colour,
        at: Vec3,
        out: Vec2,
        [n, gap]: [f32; 2],
        size: [f32; 2],
    ) {
        let line = arch(size[0], size[1], false, self.steps(5, 2, 1));
        for i in 0..n as usize {
            let u = gap * (i as f32 - 0.5 * (n - 1.));
            self.relief(c, at + point(out.perp(), 0.) * u, out, &line, 0.06);
        }
    }
}
