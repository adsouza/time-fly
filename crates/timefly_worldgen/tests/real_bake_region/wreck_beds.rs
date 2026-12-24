//! That the famous wrecks lie on the ground the game draws, with the sea over them.

use super::lighthouse_shores::Drawn;
use timefly_core::landmarks::wrecks::{Wreck, place};
use timefly_core::terrain::{blended_height_m, blended_water};

/// The drawn bed under the wreck's keel is at its charted depth, and open sea stands over it, down
/// both its sides too.
pub fn check(wreck: &Wreck, drawn: &Drawn) {
    let grid = &drawn.grid;
    let middle = place(wreck, &grid.spec).expect("in its own region");
    let ahead = wreck.ahead();
    for along in [-0.5, -0.25, 0.0, 0.25, 0.5].map(|t| t * wreck.length_m) {
        for beside in [-1.0, 0.0, 1.0].map(|t| t * wreck.beam_m) {
            let at = middle + ahead * along + ahead.perp() * beside;
            let bed_m = f64::from(blended_height_m(grid, at.x, at.y));
            let off_m = bed_m - wreck.bed_m(along);
            let water = blended_water(grid, at.x, at.y);
            println!(
                "{} {along:.0} {beside:.0}: {bed_m:.1} m, {off_m:.1} m out",
                wreck.name
            );
            assert!(off_m.abs() < 2.0, "{}: {off_m} m out", wreck.name);
            assert!(
                water.ribbon_m >= 0.0 && water.level_m.abs() < 1.0,
                "{}: no sea at {along}, {beside}: {water:?}",
                wreck.name
            );
        }
    }
}
