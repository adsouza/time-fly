//! Roman, Etruscan and early Christian Italy: Hadrian's villa, the Villa del Casale, Cerveteri,
//! Aquileia, Ravenna, the nuraghe of Barumini, the fairy houses of Montessu and Benevento.
use super::anatolia::arch;
use super::castles::segment;
use super::greek::order::spread;
use super::greek::{CLAY_TILE, EARTH, GILT, MARBLE, PATCH, SCRUB, TIMBER, WORN};
use super::persia::PLASTER;
use super::*;

mod aquileia;
mod barumini;
mod benevento;
mod casale;
mod cerveteri;
mod montessu;
mod ravenna;
#[cfg(test)]
mod tests;
mod tivoli;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "villa-adriana-maritime-theatre" => tivoli::island(s),
        "villa-adriana-canopus" => tivoli::canopus(s),
        "villa-del-casale" => casale::villa(s),
        "cerveteri-banditaccia" => cerveteri::tombs(s),
        "aquileia-basilica" => aquileia::basilica(s),
        "ravenna-san-vitale" => ravenna::vitale(s),
        "ravenna-classe" => ravenna::classe(s),
        "ravenna-theodoric" => ravenna::theodoric(s),
        "barumini-su-nuraxi" => barumini::nuraghe(s),
        "montessu" => montessu::houses(s),
        "benevento-santa-sofia" => benevento::sophia(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// Thin Roman brick, and the same worn.
pub(super) const BRICK: Colour = [184, 122, 92];
pub(super) const WORN_BRICK: Colour = [170, 126, 98];
pub(super) const STEEL: Colour = [132, 138, 142];
pub(super) const GRASS: Colour = [128, 142, 82];
/// The floor inside a church.
pub(super) const FLOOR: f32 = 0.62;
/// A wall with no doorway in it, for [`Site::room`].
pub(super) const NONE: [f32; 2] = [0., 0.];

/// A church with a high nave between two rows of columns, its altar toward `+x`.
pub(super) struct Church {
    /// The middle, length and width of the walls.
    pub at: [f32; 4],
    pub nave: f32,
    pub columns: usize,
    /// The columns' radius and height.
    pub column: [f32; 2],
    /// The aisles' eaves and the nave's, above the floor.
    pub eaves: [f32; 2],
    /// The west door.
    pub door: [f32; 2],
    /// The round end behind the altar.
    pub apse: f32,
    pub walls: Colour,
}

impl Church {
    pub(super) fn lay(&self, s: &mut Site) {
        let [x, z, l, w] = self.at;
        let [aisle, high] = self.eaves.map(|h| FLOOR + h);
        let c = self.walls;
        s.block(PATCH, [x, z, l - 0.4, w - 0.4], 0., FLOOR);
        // The end wall opens on the apse.
        let end = [2. * self.apse - 0.6, 0.8 * self.eaves[0]];
        s.room(c, self.at, 0.9, [0., aisle], [self.door, end, NONE, NONE]);
        let v = 0.5 * self.nave;
        let arcade = FLOOR + self.column[1];
        let n = self.columns;
        let step = (l - 2.) / n as f32;
        for side in [-1., 1.] {
            let ends = [-1., 1.].map(|u| Vec2::new(x + u * 0.5 * (l - 2. - step), z + side * v));
            s.row(MARBLE, ends, n, FLOOR, self.column, 1.);
            s.block(c, [x, z + side * v, l - 0.2, 0.8], arcade, high);
            if s.near() {
                for i in 0..n {
                    let u = x + step * (i as f32 - 0.5 * (n - 1) as f32);
                    let line = arch(0.5 * step, 2.4, false, s.steps(4, 2, 1));
                    let out = Vec2::Y * side;
                    let up = Vec3::new(u, high - 3.2, z + side * (v + 0.4));
                    s.relief(DARK, up, out, &line, 0.05);
                    let low = Vec3::new(u, aisle - 3.4, z + side * 0.5 * w);
                    s.relief(DARK, low, out, &line, 0.05);
                }
            }
            // The aisle's roof leans on the nave.
            let (a, b) = (z + side * (v + 0.4), z + side * (0.5 * w + 0.4));
            let up = aisle + 0.28 * (b - a).abs();
            let line = [
                Vec2::new(b, aisle),
                Vec2::new(a, up),
                Vec2::new(a, up + 0.25),
                Vec2::new(b, aisle + 0.25),
            ];
            s.with_finish(Finish::RoofTile, |s| {
                let ends = [x - 0.5 * l - 0.2, x + 0.5 * l + 0.2];
                crate::parts::slab(s.m.part(CLAY_TILE), ends[0], ends[1], &line);
            });
            s.m.collide(
                Vec3::new(x, 0.5 * (aisle + up), 0.5 * (a + b)),
                Vec3::new(l, up - aisle + 0.3, (b - a).abs()),
            );
            let gap = [x + side * 0.5 * (l - 0.9), z, 0.9, self.nave + 0.8];
            s.block(c, gap, aisle, high);
        }
        let rise = 0.26 * self.nave;
        s.gable(c, [x, z, l - 0.2, self.nave + 0.6], high, rise - 0.15);
        s.with_finish(Finish::RoofTile, |s| {
            let over = [x, z, l + 0.4, self.nave + 1.8];
            s.gable(CLAY_TILE, over, high + 0.05, rise);
        });
        // Three round-headed windows over the door.
        for i in -1..=1 {
            let line = arch(1.5, 3., false, s.steps(5, 3, 1));
            let at = Vec3::new(x - 0.5 * l, high - 4.6, z + 2.2 * i as f32);
            s.relief(DARK, at, Vec2::NEG_X, &line, 0.05);
        }
        s.apse(c, Vec2::new(x + 0.5 * l - 0.45, z), self.apse, aisle);
        // The altar.
        s.block(MARBLE, [x + 0.5 * l - 2.6, z, 1., 2.], FLOOR, FLOOR + 1.1);
    }
}

impl Site<'_> {
    /// The round end of a church about `p`, open toward `-x`, `r` outside, under a half cone of tiles.
    pub(super) fn apse(&mut self, c: Colour, p: Vec2, r: f32, top: f32) {
        let n = self.steps(12, 8, 5);
        self.bow(c, p, [r - 0.4, 0.8], [-0.5 * PI, 0.5 * PI], n, [0., top]);
        let floor: Vec<_> = (0..=n)
            .map(|i| p + Vec2::from_angle(PI * (i as f32 / n as f32 - 0.5)) * (r - 0.2))
            .collect();
        self.polygon(PATCH, &floor, 0., FLOOR - 0.01);
        self.with_finish(Finish::RoofTile, |s| {
            let lid: Vec<_> = floor.iter().map(|q| p + (*q - p) * 1.06).collect();
            s.polygon(CLAY_TILE, &lid, top, top + 0.3);
            let small: Vec<_> = floor.iter().map(|q| p + (*q - p) * 0.62).collect();
            s.polygon(CLAY_TILE, &small, top + 0.3, top + 0.16 * r + 0.3);
        });
        for a in [-0.25 * PI, 0., 0.25 * PI] {
            let out = Vec2::from_angle(a);
            let line = arch(1.4, 0.36 * top, false, self.steps(4, 2, 1));
            self.relief(DARK, point(p + out * r, 0.42 * top), out, &line, 0.06);
        }
    }

    /// Double round-headed windows on the four sides of a square tower `wide` across.
    pub(super) fn twin_lights(&mut self, p: Vec2, wide: f32, y: f32, size: [f32; 2]) {
        let line = arch(size[0], size[1], false, self.steps(5, 3, 1));
        for out in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
            for u in [-0.62, 0.62] {
                let at = p + out * 0.5 * wide + out.perp() * u * size[0];
                self.relief(DARK, point(at, y), out, &line, 0.06);
            }
        }
    }
}
