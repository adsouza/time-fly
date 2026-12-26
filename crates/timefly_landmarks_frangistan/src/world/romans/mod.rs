//! The Romans in the west and the Balkans, and the Dacians, Thracians and Bulgars beside them:
//! Orange, Nîmes, Split, Gamzigrad, Pécs, Butrint, Chersonese, Las Médulas, Sarmizegetusa, the
//! tombs of Kazanlak and Sveshtari and the rider of Madara.
use super::anatolia::arch;
use super::castles::segment;
use super::greek::order::{Order, spread};
use super::greek::theatre::{Seats, Theatre, Tier};
use super::greek::{
    ASHLAR, CLAY_TILE, EARTH, MARBLE, PAINT_BLUE, PAINT_RED, PATCH, RUBBLE, SCRUB, TIMBER, WORN,
};
use super::italy::{BRICK, Church, FLOOR, NONE, STEEL, WORN_BRICK};
use super::persia::PLASTER;
use super::*;
use serde::Deserialize;
use std::sync::LazyLock;

mod butrint;
mod chersonese;
mod gamzigrad;
mod madara;
mod medulas;
mod nimes;
mod orange;
mod pecs;
mod sarmizegetusa;
mod split;
#[cfg(test)]
mod tests;
mod tombs;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "orange-theatre" => orange::theatre(s),
        "maison-carree" => nimes::temple(s),
        "diocletians-palace" => split::palace(s),
        "gamzigrad-romuliana" => gamzigrad::palace(s),
        "pecs-cella-septichora" => pecs::cella(s),
        "butrint-theatre" => butrint::theatre(s),
        "butrint-baptistery" => butrint::baptistery(s),
        "chersonese-1935-basilica" => chersonese::basilica(s),
        "chersonese-st-vladimir" => chersonese::cathedral(s),
        "las-medulas" => medulas::cliffs(s),
        "sarmizegetusa-regia" => sarmizegetusa::terrace(s),
        "kazanlak-tomb" => tombs::kazanlak(s),
        "sveshtari-tomb" => tombs::sveshtari(s),
        "madara-rider" => madara::rider(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// Outlines of the two walled palaces, in their models' own axes.
#[derive(Debug, Deserialize)]
struct Plans {
    split: Town,
    gamzigrad: Fort,
}

/// The houses that stand inside the palace at Split.
#[derive(Debug, Deserialize)]
struct Town {
    houses: Vec<Vec<Vec2>>,
}

#[derive(Debug, Deserialize)]
struct Fort {
    /// The corners of its walls.
    wall: Vec<Vec2>,
    /// Its round towers' middles and radii.
    towers: Vec<[f32; 3]>,
    /// The walls of its palace, as far as they are dug out.
    rooms: Vec<Vec<Vec2>>,
}

static PLANS: LazyLock<Plans> = LazyLock::new(|| {
    serde_json::from_str(include_str!(
        "../../../../../data/landmarks/sites/roman-provinces.json"
    ))
    .expect("the palaces' outlines read")
});

impl Site<'_> {
    /// A roof of tiles over a gable whose ends face `±x`, thin enough to leave the stone in the
    /// gable to be seen.
    fn tiles(&mut self, [x, z, l, w]: [f32; 4], lo: f32, rise: f32) {
        let (half, t) = (0.5 * w, 0.32);
        let line = [
            (-half, 0.),
            (0., rise),
            (half, 0.),
            (half, t),
            (0., rise + t),
            (-half, t),
        ]
        .map(Vec2::from);
        self.pierced(CLAY_TILE, Vec3::new(x, lo + 0.03, z), Vec2::Y, &line, l);
    }
}
