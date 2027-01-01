//! Island Southeast Asia: a sultan's bathing pools and a round mosque in Yogyakarta, a water
//! temple on Bali, the coal silos of Sawahlunto, the fossil beds of Sangiran, the red square of
//! Melaka, a clan house in George Town, two caves where the first people of Malaysia lived, a
//! forest planted on tin mines, the cathedral of Vigan and a bandstand in Singapore.
use super::greek::TIMBER;
use super::greek::order::spread;
use super::*;

mod bali;
mod caves;
mod clan_house;
mod gardens;
mod liang_bua;
mod melaka;
mod sangiran;
mod vigan;
mod yogya;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "taman-sari" => yogya::pools(s),
        "sumur-gumuling" => yogya::round_mosque(s),
        "pura-taman-ayun" => bali::water_temple(s),
        "sangiran" => sangiran::beds(s),
        "melaka-dutch-square" => melaka::square(s),
        "khoo-kongsi" => clan_house::hall(s),
        "gua-gunung-runtuh" => caves::small_cave(s),
        "niah-west-mouth" => caves::west_mouth(s),
        "liang-bua" => liang_bua::cave(s),
        "frim-kepong" => gardens::planted_forest(s),
        "vigan-cathedral" => vigan::cathedral(s),
        "singapore-bandstand" => gardens::bandstand(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

const LIME: Colour = [232, 224, 206];
const TILE: Colour = [168, 88, 58];
const DARK: Colour = [46, 40, 36];
const TURF: Colour = [104, 132, 68];
const PATH: Colour = [188, 172, 144];
const STONE: Colour = [150, 146, 136];
const WATER: Colour = [70, 122, 118];
/// The top of the ground each model lays, clear of the pad it stands on.
const LOW: f32 = 0.66;

impl Site<'_> {
    /// A roof four_slopes at both ends over `[x, z, l, w]`, its ridge along the longer side.
    fn four_slopes(&mut self, c: Colour, [x, z, l, w]: [f32; 4], eaves: f32, rise: f32) {
        let ridge = |a: f32, b: f32| if a > b { a - 0.8 * b } else { 0.12 * b };
        self.block(c, [x, z, l, w], eaves - 0.18, eaves);
        let cap = [ridge(l, w), ridge(w, l)];
        self.taper(c, [x, z, l, w], eaves, eaves + rise, cap);
    }

    /// Dark openings `size` wide and high in a wall from `a` to `b` that faces `out`, `n` of them.
    fn openings(
        &mut self,
        c: Colour,
        [a, b]: [Vec2; 2],
        out: Vec2,
        n: usize,
        y: f32,
        size: [f32; 2],
    ) {
        for i in 0..n {
            let p = a.lerp(b, (i as f32 + 0.5) / n as f32) + out * 0.02;
            let along = (b - a).normalize().abs() * size[0] + out.abs() * 0.12;
            self.block(c, [p.x, p.y, along.x, along.y], y, y + size[1]);
        }
    }

    /// A stepped foot or crown over `[x, z, l, w]`, in `n` courses that draw in to `cap`.
    fn stepped(
        &mut self,
        c: Colour,
        [x, z, l, w]: [f32; 4],
        [lo, hi]: [f32; 2],
        n: usize,
        cap: [f32; 2],
    ) {
        let n = n.min(self.steps(n, n, 2));
        for i in 0..n {
            let (t, u) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
            let size = [l + (cap[0] - l) * t, w + (cap[1] - w) * t];
            let y = |t: f32| lo + (hi - lo) * t;
            self.block(c, [x, z, size[0], size[1]], y(t), y(u));
        }
    }
}
