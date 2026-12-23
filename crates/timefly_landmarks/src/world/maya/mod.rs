//! The Maya and their neighbours, and the Spanish towns after them: Copan, Quirigua, Calakmul,
//! Tak'alik Ab'aj, Joya de Cerén, the stone spheres of the Diquís, Antigua Guatemala, León Viejo and
//! the cathedral of León. `Plan` turns a survey's metres east and north into a model's own axes.
use super::greek::order::spread;
use super::greek::{EARTH, TIMBER};
use super::holy_land::nativity::pitched;
use super::italy::GRASS;
use super::*;

mod antigua;
mod calakmul;
mod ceren;
mod copan;
mod diquis;
mod leon;
mod quirigua;
mod takalik;
#[cfg(test)]
mod tests;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "copan" => copan::city(s),
        "quirigua" => quirigua::city(s),
        "calakmul-structure-ii" => calakmul::plaza(s),
        "calakmul-structure-i" => calakmul::lone(s),
        "takalik-abaj" => takalik::plaza(s),
        "joya-de-ceren" => ceren::village(s),
        "diquis-finca-6" => diquis::plaza(s),
        "antigua-santa-catalina" => antigua::arch_over_street(s),
        "antigua-la-merced" => antigua::merced(s),
        "antigua-cathedral" => antigua::cathedral(s),
        "leon-viejo" => leon::old_town(s),
        "leon-cathedral" => leon::cathedral(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// Smooth stucco, painted the red of the Maya's temples and the cream of their steps.
const STUCCO_RED: Colour = [168, 70, 52];
const CREAM: Colour = [222, 208, 176];
/// The bare green tuff of Copan, and limestone long out in the rain.
const TUFF: Colour = [168, 166, 142];
const GREY_LIME: Colour = [178, 172, 154];
const THATCH: Colour = [172, 144, 94];
/// A hill of ruins under the forest.
const OVERGROWN: Colour = [92, 116, 66];
const LIMEWASH: Colour = [236, 232, 220];

/// Where a model's middle lies on its survey, and the bearing of its `+x` (degrees).
pub(super) struct Plan {
    pub(super) mid: Vec2,
    pub(super) yaw: f32,
}

impl Plan {
    /// A place `e` metres east and `n` north on the survey.
    pub(super) fn at(&self, e: f32, n: f32) -> Vec2 {
        let (sin, cos) = self.yaw.to_radians().sin_cos();
        let d = Vec2::new(e, n) - self.mid;
        Vec2::new(d.x * sin + d.y * cos, d.x * cos - d.y * sin)
    }

    /// An oblong between two easts and two norths, for a model whose `+x` runs east.
    pub(super) fn span(&self, [e0, e1]: [f32; 2], [n0, n1]: [f32; 2]) -> [f32; 4] {
        let p = self.at(0.5 * (e0 + e1), 0.5 * (n0 + n1));
        [p.x, p.y, e1 - e0, n1 - n0]
    }
}

/// Which side of a building something is on.
#[derive(Clone, Copy, PartialEq)]
enum Side {
    West,
    East,
    North,
    South,
}

impl Side {
    /// Its way out, in a model whose `+x` runs east.
    fn out(self) -> Vec2 {
        match self {
            Side::West => Vec2::NEG_X,
            Side::East => Vec2::X,
            Side::North => Vec2::NEG_Y,
            Side::South => Vec2::Y,
        }
    }
}

impl Site<'_> {
    /// A stepped platform over `[x, z, l, w]`, in `n` tiers that draw in to `cap`.
    fn tiers(&mut self, c: Colour, at: [f32; 4], [lo, hi]: [f32; 2], n: usize, cap: [f32; 2]) {
        let [x, z, l, w] = at;
        let n = n.min(self.steps(n, n, 3));
        for i in 0..n {
            let (t, u) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
            let size = [l + (cap[0] - l) * t, w + (cap[1] - w) * t];
            let base = [x, z, size[0], size[1]];
            // Each tier leans in a little under its edge.
            let lean = [size[0] - 0.06 * (hi - lo), size[1] - 0.06 * (hi - lo)];
            self.taper(c, base, lo + (hi - lo) * t, lo + (hi - lo) * u, lean);
        }
    }

    /// A stair up one `side` of a building: its middle `at` the head, `run` long and `wide` across,
    /// between two low walls.
    fn flight(
        &mut self,
        c: Colour,
        at: Vec2,
        side: Side,
        [lo, hi]: [f32; 2],
        [run, wide]: [f32; 2],
    ) {
        let out = side.out();
        let foot = point(at + out * run, lo);
        self.climb(c, foot, point(at, hi), wide, lo);
    }

    /// A temple of one room with a door in its front, a corbelled roof and (if `comb` is above 0)
    /// a wall of stucco figures along its ridge.
    fn temple(
        &mut self,
        c: Colour,
        [x, z, l, w]: [f32; 4],
        front: Side,
        [lo, h]: [f32; 2],
        comb: f32,
    ) {
        let mut doors = [[0.; 2]; 4];
        let i = match front {
            Side::West => 0,
            Side::East => 1,
            Side::North => 2,
            Side::South => 3,
        };
        doors[i] = [2.2, 0.42 * h];
        let eaves = lo + 0.56 * h;
        self.room(c, [x, z, l, w], 1.4, [lo, eaves], doors);
        self.block(CREAM, [x, z, l + 0.5, w + 0.5], eaves, eaves + 0.05 * h);
        self.taper(
            c,
            [x, z, l, w],
            eaves + 0.05 * h,
            lo + h,
            [0.72 * l, 0.6 * w],
        );
        if comb <= 0. {
            return;
        }
        let along = l > w;
        let long = 0.62 * l.max(w);
        let bays = self.steps(5, 3, 1);
        for i in 0..bays {
            let u = long * ((i as f32 + 0.5) / bays as f32 - 0.5);
            let piece = 0.72 * long / bays as f32;
            let at = if along {
                [x + u, z, piece, 1.1]
            } else {
                [x, z + u, 1.1, piece]
            };
            self.block(c, at, lo + h, lo + h + 0.8 * comb);
        }
        let top = if along {
            [x, z, long, 1.1]
        } else {
            [x, z, 1.1, long]
        };
        self.block(CREAM, top, lo + h + 0.8 * comb, lo + h + comb);
    }

    /// What is left of a temple: its four walls, broken off.
    fn temple_left(&mut self, c: Colour, [x, z, l, w]: [f32; 4], lo: f32, mean: f32) {
        self.rooms_left(c, [x, z, l, w], [2, 1], 1.2, [lo, mean]);
    }

    /// A roof of palm leaves over `[x, z, l, w]`, from its `eaves` up.
    pub(super) fn thatched(&mut self, [x, z, l, w]: [f32; 4], [eaves, rise]: [f32; 2]) {
        let ridge = [(l - 0.8 * w).max(0.4), (w - 0.8 * l).max(0.4)];
        self.taper(THATCH, [x, z, l, w], eaves, eaves + rise, ridge);
    }

    /// A roof of palm leaves on posts at its corners.
    fn shelter(&mut self, [x, z, l, w]: [f32; 4], [lo, eaves, rise]: [f32; 3]) {
        for (a, b) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
            let p = Vec2::new(x + a * (0.5 * l - 0.7), z + b * (0.5 * w - 0.7));
            self.post(TIMBER, p, &[(0.14, lo), (0.12, eaves + 0.1)], 6);
        }
        self.thatched([x, z, l, w], [eaves, rise]);
    }

    /// A carved stone: a king in a tall headdress on each broad face, glyphs down the sides.
    fn stela(&mut self, c: Colour, p: Vec2, [w, d]: [f32; 2], h: f32) {
        self.block(c, [p.x, p.y, 0.8 * w, 0.8 * d], 0., h);
        if !self.near() {
            return;
        }
        let bands = [
            (0., 0.12, 1.1),
            (0.14, 0.4, 0.86),
            (0.42, 0.56, 1.),
            (0.58, 0.7, 0.8),
            (0.72, 0.96, 1.08),
        ];
        for (lo, hi, k) in bands {
            self.block(c, [p.x, p.y, k * w, k * d], lo * h, hi * h);
        }
        if self.full() {
            // The belt, the bar in the arms and the face.
            for side in [-1., 1.] {
                let z = p.y + side * 0.5 * d;
                self.block(c, [p.x, z, 1.12 * w, 0.3], 0.47 * h, 0.51 * h);
                self.block(c, [p.x, z, 0.34 * w, 0.34], 0.6 * h, 0.69 * h);
            }
        }
    }

    /// A great boulder carved as a beast.
    fn beast(&mut self, c: Colour, p: Vec2, r: f32, h: f32) {
        let line = [
            (0.86 * r, 0.),
            (r, 0.4 * h),
            (0.8 * r, 0.8 * h),
            (0.3 * r, h),
        ];
        self.post(c, p, &line, self.steps(12, 8, 6));
        if self.full() {
            for side in [-1., 1.] {
                self.block(
                    c,
                    [p.x + side * 0.55 * r, p.y, 0.6 * r, 1.9 * r],
                    0.25 * h,
                    0.62 * h,
                );
            }
        }
    }

    /// `n` forest trees over `[x, z, l, w]`, on ground `lo` gives, where `keep` allows.
    pub(super) fn forest(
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
}
