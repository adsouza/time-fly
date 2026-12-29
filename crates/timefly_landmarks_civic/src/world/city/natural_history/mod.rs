//! The American Museum of Natural History on Manhattan's Upper West Side.
//!
//! `+x` looks east to Central Park West and `+z` south to 77th Street. The outline is New York
//! City's own survey of its buildings; the halls lie where the museum's guides of 1927 and 1945
//! draw them. The fly's way in is up the steps from either street. From the 77th Street side it
//! leads through the foyer to the Northwest Coast Hall, the Hall of Ocean Life, the elephants of
//! the Akeley Hall and the rotunda; a shaft beside the foyer climbs to the dinosaurs.
//!
//! The floors are simpler than the real ones: the first and the second are drawn as one, and the
//! heights inside are estimates.
mod beasts;
mod creatures;
mod gallery;
mod gilder;
mod halls;
mod ocean;
mod park_front;
mod rose;
mod rotunda;
mod south_front;
#[cfg(test)]
mod tests;

use super::galleries::*;
use super::*;
use crate::interiors::{deco_box, solid_box, wall};
use crate::world::facade::{Head, Opening, Wall};

/// The pink granite of the 77th Street front, its darker trim and its red tiles.
const GRANITE: Colour = [168, 132, 116];
const TRIM: Colour = [150, 110, 94];
const TILE: Colour = [122, 62, 52];
/// The paler granite of the park front, and the plain brick of the courts.
const MILFORD: Colour = [202, 188, 176];
const COURT: Colour = [150, 104, 84];
const PANE: Colour = [40, 50, 60];
const BRONZE: Colour = [84, 66, 44];
const BLACK: Colour = [40, 42, 42];
const WOOD: Colour = [104, 74, 50];

/// The main floor, at the head of the steps, and the dinosaurs' floor.
const LEVEL: f32 = 5.;
const UPPER: f32 = 15.4;
/// The roofs behind the parapets of most wings.
const EAVES: f32 = 23.2;
/// The middle of the rotunda from north to south, and from west to east.
const ROTUNDA_Z: f32 = -20.;
const ROTUNDA_X: f32 = 88.;

/// How much of the museum stands.
#[derive(Copy, Clone, PartialEq, PartialOrd)]
enum Age {
    /// The 77th Street front, the west wing and the southeast wing.
    South,
    /// The Roosevelt Memorial and the halls behind it, as in the 1990s.
    Memorial,
    /// Open to the Rose Center.
    Now,
}

/// One of the four models the museum is in.
pub(super) fn build(s: &mut Site, name: &str) {
    match name {
        "roosevelt-memorial" => memorial(s),
        "hayden-planetarium" => stars(s),
        "gilder-center" => gilder::draw(s),
        _ => museum(s),
    }
}

fn museum(s: &mut Site) {
    let age = match s.phase {
        Some("south") => Age::South,
        Some("memorial") => Age::Memorial,
        _ => Age::Now,
    };
    if s.near() {
        halls::draw(s, age);
        gallery::draw(s, age);
        if age >= Age::Memorial {
            ocean::draw(s);
        }
    } else {
        far(s, age);
    }
    south_front::draw(s);
    behind(s, age);
    if age == Age::South && s.near() {
        // The hall for ocean life is up already, and shut.
        let block = rect([21., 60., 4., 48.]);
        s.block(COURT, block, 0., 18.5);
        s.facade(PANE, block, 2., 17., false);
    }
}

/// The wings that hold the halls, from far off.
fn far(s: &mut Site, age: Age) {
    for (wing, top) in [
        ([-27., 25.6, 57., 84.], 24.),
        ([25.6, 76., 57., 77.7], EAVES),
        ([-12., 10.4, 0., 57.], EAVES),
        ([21., 60., 4., 48.], 18.5),
        ([74., 95.3, 8.6, 57.], EAVES),
    ] {
        s.block(GRANITE, rect(wing), 0., top);
    }
    if age >= Age::Memorial {
        s.block(MILFORD, rect([22., 74., -34., -6.]), 0., EAVES);
    }
}

/// The plain buildings round the courts, which nobody sees from the street.
fn behind(s: &mut Site, age: Age) {
    let mut blocks = vec![
        ([-16., 16., -33.7, -7.], 20.),
        ([-52., -25., -34., -12.9], 16.),
        ([-72., -20.5, 15., 42.5], 15.),
    ];
    if age < Age::Memorial {
        blocks.push(([-6., 22., -7., 0.], 12.));
    }
    for (wing, top) in blocks {
        s.block(COURT, rect(wing), 0., top);
        s.facade(PANE, rect(wing), 2., top - 1., false);
        s.roofing(rect(wing), top);
    }
}

/// The Roosevelt Memorial on Central Park West, a model of its own because the museum's other
/// halls fill theirs. Its way west joins the Akeley Hall's way east.
fn memorial(s: &mut Site) {
    if s.near() {
        rotunda::draw(s);
    } else {
        s.block(MILFORD, rect([74., 101., -40., 0.]), 0., rotunda::ROOF);
    }
    park_front::draw(s);
}

/// The Rose Center's ground: the Hayden Planetarium of 1935, and the glass cube since 2000.
fn stars(s: &mut Site) {
    if s.phase == Some("hayden") {
        rose::hayden(s);
    } else {
        rose::cube(s);
    }
}
