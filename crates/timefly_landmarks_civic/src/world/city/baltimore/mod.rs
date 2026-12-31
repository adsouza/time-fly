//! Baltimore: its fort, the ships and halls of its Inner Harbor, and the towers over the town.
//!
//! Plans come from OpenStreetMap outlines (via Overture Maps) and the USDA's orthophoto of
//! 25 May 2023. Heights that no source gives are the builder's estimates, named in each
//! stage's sources.
mod aquarium;
mod constellation;
mod domino;
mod douglass;
mod fort_mchenry;
mod marine_railway;
mod maritime;
mod mount_vernon;
mod peabody;
mod pratt;
mod roundhouse;
mod science;
mod shell;
mod shipwrights;
mod st_michael;
#[cfg(test)]
mod tests;
mod towers;
mod uptown;

use super::*;

/// The town's dark red brick, and the marble of its steps and monuments.
const TOWN_BRICK: Colour = [146, 78, 60];
const MARBLE: Colour = [226, 222, 211];
/// Slate, and the brick paving of the piers.
const SLATE: Colour = [84, 90, 98];
const PAVED: Colour = [160, 112, 94];

pub(super) fn build(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "fort-mchenry" => fort_mchenry::draw(s)?,
        "uss-constellation" => constellation::draw(s)?,
        "national-aquarium" => aquarium::draw(s)?,
        "domino-sugars" => domino::draw(s)?,
        "roundhouse" => roundhouse::draw(s),
        "shot-tower" => towers::shot_tower(s),
        "bromo-seltzer-tower" => towers::bromo_seltzer(s)?,
        "world-trade-center" => towers::trade_center(s),
        "seven-foot-knoll" => towers::seven_foot_knoll(s),
        "city-hall" => uptown::city_hall(s),
        "washington-monument" => uptown::washington_monument(s),
        "basilica" | "mount-vernon-church" | "st-michael-ukrainian" => church(s, name)?,
        "peabody-library" => peabody::institute(s)?,
        "pratt-library" => pratt::central(s),
        "pratt-library-annex" => pratt::annex(s),
        "science-center" => science::center(s)?,
        "dinosaur-halls" => science::dinosaur_halls(s),
        "maritime-park" | "marine-railway" => shipyard(s, name)?,
        _ => return None,
    }
    s.m.batch_flat_parts();
    Some(())
}

/// The town's churches.
fn church(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "basilica" => uptown::basilica(s)?,
        "mount-vernon-church" => mount_vernon::draw(s)?,
        _ => st_michael::draw(s),
    }
    Some(())
}

/// The marine railways where wooden ships are hauled out: the park's of today and the old yard's.
fn shipyard(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "maritime-park" => maritime::park(s),
        _ => marine_railway::yard(s),
    }
}

impl Site<'_> {
    /// Something drawn about its own origin, then stood at `at` with its `+x` turned `yaw`
    /// (radians) toward `+z`.
    pub(super) fn set_down(&mut self, at: [f32; 2], yaw: f32, draw: impl FnOnce(&mut Site)) {
        let mut own = Site::new(self.lod, self.phase, self.founded);
        draw(&mut own);
        self.m.extend_placed(own.0.m, at.into(), yaw);
    }
}
