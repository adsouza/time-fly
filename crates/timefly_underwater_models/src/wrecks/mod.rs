//! The famous wrecks ([`timefly_core::landmarks::wrecks`]), each as it lies at a date.
//!
//! [`hulk`] is what they are built from; [`steel`], [`freighters`], [`warships`], [`timber`] and
//! [`galleons`] the ships; [`towns`] the two towns that sank; and [`stow`] keeps their loose cargo and
//! fallen blocks apart. Their [`plates`] are what is in the nymph's way. [`art`] is the sculptures that lie among them in the table.

mod art;
mod freighters;
mod galleons;
mod hulk;
pub mod plates;
mod steel;
mod stow;
mod timber;
mod towns;
mod warships;

use timefly_core::landmarks::wrecks::{Ship, State, Wreck};

use self::hulk::{Hulk, Sea};
use crate::prelude::*;

/// How a wreck was put on the bed.
#[derive(Clone, Copy)]
enum Seat {
    /// Laid over as its list says, its lowest part this deep (m) in the bed.
    Listing(f32),
    /// Built as it lies, this deep (m) in the bed.
    AsBuilt(f32),
}

/// The model of `ship`, how it sits and the sea it lies in.
fn build(ship: Ship, state: State) -> (Hulk, Seat, Sea) {
    use Seat::{AsBuilt, Listing};
    match ship {
        Ship::Uluburun => (timber::uluburun(state), AsBuilt(0.05), Sea::TEMPERATE),
        Ship::Antikythera => (timber::antikythera(state), AsBuilt(0.1), Sea::TEMPERATE),
        Ship::NanhaiOne => {
            let deep = if state == State::Whole { 0.8 } else { 2.5 };
            (timber::nanhai(state), AsBuilt(deep), Sea::BRACKISH)
        }
        Ship::MaryRose => (timber::mary_rose(state), Listing(2.4), Sea::COLD),
        Ship::Vasa => (timber::vasa(state), AsBuilt(2.0), Sea::BRACKISH),
        Ship::QueenAnnesRevenge => (
            timber::queen_annes_revenge(state),
            AsBuilt(0.1),
            Sea::TEMPERATE,
        ),
        Ship::Rhone => (steel::rhone(state), AsBuilt(0.2), Sea::CORAL),
        Ship::Yongala => (steel::yongala(state), Listing(1.2), Sea::CORAL),
        Ship::EmpressOfIreland => (steel::empress(state), Listing(2.5), Sea::COLD),
        Ship::Thistlegorm => (steel::thistlegorm(state), AsBuilt(0.4), Sea::CORAL),
        Ship::PresidentCoolidge => (steel::coolidge(state), Listing(1.5), Sea::CORAL),
        Ship::Zenobia => (steel::zenobia(state), Listing(0.8), Sea::TEMPERATE),
        Ship::CedarPride => (steel::cedar_pride(state), AsBuilt(0.0), Sea::CORAL),
        Ship::Atocha => (galleons::atocha(state), AsBuilt(0.1), Sea::CORAL),
        Ship::Batavia => (galleons::batavia(state), AsBuilt(0.1), Sea::CORAL),
        Ship::Carnatic => (freighters::carnatic(state), AsBuilt(0.6), Sea::CORAL),
        Ship::Karlsruhe => (warships::karlsruhe(state), AsBuilt(0.6), Sea::COLD),
        Ship::Arizona => (warships::arizona(state), Listing(7.5), Sea::HARBOUR),
        Ship::FujikawaMaru => (freighters::fujikawa(state), AsBuilt(0.8), Sea::CORAL),
        Ship::Liberty => (freighters::liberty(state), AsBuilt(0.9), Sea::CORAL),
        Ship::SpiegelGrove => (warships::spiegel_grove(state), AsBuilt(0.5), Sea::CORAL),
        Ship::ThonisHeracleion => (towns::thonis(), AsBuilt(0.0), Sea::TEMPERATE),
        Ship::Canopus => (towns::canopus(), AsBuilt(0.0), Sea::TEMPERATE),
        Ship::ChristOfTheAbyss
        | Ship::ChristOfKeyLargo
        | Ship::ChristOfMolinere
        | Ship::OceanAtlas
        | Ship::MusaManchones
        | Ship::MusaNizuc => {
            unreachable!("sculptures are carved ([`art::jobs`])")
        }
    }
}

/// A mesh of a wreck, and everywhere it stands about the wreck's middle.
pub struct Part {
    pub mesh: Mesh,
    pub at: Vec<Transform>,
    /// Between which distances (m) it is drawn, if not from everywhere.
    pub seen_m: Option<[f32; 2]>,
}

impl Part {
    fn whole(mesh: Mesh) -> Part {
        Part {
            mesh,
            at: vec![Transform::IDENTITY],
            seen_m: None,
        }
    }
}

/// A wreck, or some of it, about its middle on the bed, its bow along `+x`: what is drawn, and what
/// is in the nymph's way.
#[derive(Default)]
pub struct Made {
    pub parts: Vec<Part>,
    pub solid: Vec<[Vec3; 3]>,
}

/// Builds some of a wreck.
pub type Job = Box<dyn FnOnce() -> Made + Send>;

/// What there is to do to build `wreck` as it lies `years` after it sank.
pub fn jobs(wreck: &'static Wreck, state: State, years: f32) -> Vec<Job> {
    let seed = wreck.ship as usize * 10_007;
    let sea = match wreck.ship {
        Ship::ChristOfTheAbyss => Sea::TEMPERATE,
        _ => Sea::CORAL,
    };
    if wreck.ship.is_art() {
        return art::jobs(wreck.ship, sea.after(years), seed);
    }
    vec![Box::new(move || settle(wreck, state, years))]
}

/// The ship or town `wreck` as it lies `years` after it sank.
pub fn settle(wreck: &Wreck, state: State, years: f32) -> Made {
    let (hulk, seat, sea) = build(wreck.ship, state);
    let pitch = Quat::from_rotation_z((wreck.falls_m / wreck.length_m).asin() as f32);
    let (lay, down) = match seat {
        Seat::AsBuilt(deep) => (Quat::IDENTITY, Vec3::Y * deep),
        Seat::Listing(deep) => {
            let lay = Quat::from_rotation_x(wreck.list_deg.to_radians() as f32);
            let lowest = hulk.points().map(|p| (lay * p).y);
            let down = deep + lowest.fold(f32::INFINITY, f32::min);
            // The hull's middle, not its keel, is over the middle of the bed.
            let (count, beside) = hulk
                .points()
                .fold((0.0, 0.0), |(n, z), p| (n + 1.0, z + (lay * p).z));
            (lay, Vec3::new(0.0, down, beside / count))
        }
    };
    let place = |p: Vec3| pitch * (lay * p - down);
    hulk.painted(place, &sea.after(years), wreck.ship as usize * 10_007)
}

#[cfg(test)]
mod tests;
