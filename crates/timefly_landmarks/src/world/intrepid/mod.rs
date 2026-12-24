//! The Intrepid Museum at Pier 86 on the Hudson: the aircraft carrier Intrepid, open since 1982,
//! with the aircraft parked on her flight deck, and the ships moored round her.
//!
//! The ship, the pier and today's aircraft are placed from orthophotos of 2023 and 2025 (USDA
//! NAIP), the aircraft of 1989 from the Navy's photographs of that May. Local `+x` runs along the
//! pier toward Manhattan (bearing 118.9°), as her bow does, and `+z` downriver. Heights are over
//! the water.
mod aeroplanes;
mod airframes;
mod carrier;
mod decks;
mod helicopters;
mod hulls;
mod pier;
#[cfg(test)]
mod tests;

use super::*;
use airframes::Parked;
use decks::ENTERPRISE_AT;

/// Where the carrier's middle lies in the landmark's frame.
const CARRIER_AT: Vec2 = Vec2::new(-6., 26.);
/// The submarine's and the destroyer's, along the pier's upriver side.
const GROWLER_AT: Vec2 = Vec2::new(57., -46.);
const EDSON_AT: Vec2 = Vec2::new(-86., -49.);

/// What is on show.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Fleet {
    /// The carrier alone.
    Opened,
    /// With the submarine Growler and the destroyer Edson beside her.
    Moored,
    /// The rebuilt pier: Growler, a Concorde, and the shuttle Enterprise on the flight deck.
    Today,
}

/// Aircraft that stand on one deck.
struct Berth {
    /// Its height (m).
    deck: f32,
    craft: &'static [Parked],
}

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    if id != "newyorkcity-intrepid" {
        return None;
    }
    let fleet = match s.phase? {
        "opened" => Fleet::Opened,
        "moored" => Fleet::Moored,
        "shuttle" => Fleet::Today,
        _ => return None,
    };
    let ship = part(s, |s| {
        carrier::draw(s, fleet);
        let craft = if fleet == Fleet::Today {
            decks::TODAY
        } else {
            decks::FIRST_YEARS
        };
        park(
            s,
            &Berth {
                deck: carrier::FLIGHT_DECK,
                craft,
            },
        );
    });
    s.m.extend_placed(ship, CARRIER_AT, 0.);
    if fleet != Fleet::Opened {
        let growler = part(s, hulls::growler);
        s.m.extend_placed(growler, GROWLER_AT, 0.);
    }
    if fleet == Fleet::Moored {
        let edson = part(s, hulls::edson);
        s.m.extend_placed(edson, EDSON_AT, 0.);
    }
    pier::draw(s, fleet);
    s.m.batch_flat_parts();
    Some(())
}

/// Something drawn about its own origin.
fn part(s: &Site, draw: impl FnOnce(&mut Site)) -> Model {
    let mut own = Site {
        m: Model::default(),
        lod: s.lod,
        phase: s.phase,
        founded: false,
    };
    draw(&mut own);
    own.m
}

/// Stand each aircraft of `berth` on its deck.
fn park(s: &mut Site, berth: &Berth) {
    for p in berth.craft {
        let mut m = airframes::build(p, s.lod);
        m.raise(berth.deck);
        s.m.extend_placed(m, p.at.into(), p.yaw.to_radians());
    }
}
