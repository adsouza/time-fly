//! What the animals that walk in and out of the water ([`timefly_core::shore_walk`]) need
//! of the land: the trunks and rocks they go round ([`solids`]), and the turtles that nest on a
//! shore, set out on their walks ([`turtle_walk`]). [`crate::underwater`] has their bodies, which
//! are the same as those it draws under the water.

use bevy::math::DVec2;
use bevy::prelude::*;
use std::sync::Arc;
use timefly_core::fauna::swimmers::Swimmer;
use timefly_core::region::grid::RegionGrid;
use timefly_core::shore_walk::{POND_TURTLE, SEA_TURTLE, ShoreWalk, drawn_spot, seek};
use timefly_core::vegetation::kinds::SizeClass;
use timefly_wildlife::herds;

use crate::plants::PlantTiles;
pub use crate::plants::solids;
pub use timefly_shell::wildlife_bridge::Walker;

/// Whether the trees round `at` have been placed on `grid`, or it grows none.
pub fn trees_known(tiles: &PlantTiles, grid: &Arc<RegionGrid>, at: DVec2) -> bool {
    tiles.grid().is_some_and(|g| Arc::ptr_eq(g, grid))
        && tiles.placed().any(|t| {
            let half = 0.5 * t.key.rect().size_m;
            t.key.class == SizeClass::Tree && (t.key.centre() - at).abs().max_element() <= half
        })
}

/// The walk of the turtle that nests at `at`, round the `solids` and off cleared ground: a sea
/// turtle's by the sea, a pond turtle's by fresh water.
pub fn turtle_walk(
    habitat: &herds::Habitat,
    solids: &[(DVec2, f64)],
    at: DVec2,
) -> Option<(Swimmer, ShoreWalk)> {
    let land = habitat.view;
    let laid = |gait, body_m: f64| {
        seek(at, gait, |p| {
            let clear = !(habitat.cleared)(p.x, p.y)
                && solids.iter().all(|(s, r)| p.distance(*s) > r + body_m);
            clear.then(|| drawn_spot(land.grid, land.settings, p))
        })
    };
    let sea = |walk: &ShoreWalk| {
        let end = walk.ashore().xz() + walk.out() * walk.long_m();
        let level = drawn_spot(land.grid, land.settings, end).level_m;
        level.is_some_and(|l| l.abs() < 0.01)
    };
    let turtle = laid(&SEA_TURTLE, 0.6).filter(sea);
    let turtle = turtle.map(|w| (Swimmer::SeaTurtle, w));
    turtle.or_else(|| Some((Swimmer::PondTurtle, laid(&POND_TURTLE, 0.2)?)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_wildlife::Land;
    use timefly_wildlife::test_support::bank;

    fn walk(level: f32, solids: &[(DVec2, f64)], cleared: bool) -> Option<(Swimmer, ShoreWalk)> {
        let bank = bank(level, 0.08, false);
        let land: Land<'_> = bank.land();
        let at = DVec2::new(-6.0, 0.0);
        let habitat = herds::Habitat {
            view: &land,
            centre: at,
            forest: &[],
            trees: &[],
            cleared: &|x, _| cleared && x > -3.0,
        };
        turtle_walk(&habitat, solids, at)
    }

    #[test]
    fn turtles_walk_to_their_own_water_round_what_stands_in_the_way() {
        let (kind, straight) = walk(0.0, &[], false).unwrap();
        assert_eq!(kind, Swimmer::SeaTurtle);
        assert!(straight.out().x > 0.9);
        // A pond is no sea.
        assert_eq!(walk(80.0, &[], false).unwrap().0, Swimmer::PondTurtle);
        let palm = (DVec2::new(-3.0, 0.0), 0.4);
        let (_, round) = walk(0.0, &[palm], false).unwrap();
        let line = round.ashore().xz();
        let off = (palm.0 - line).perp_dot(round.out()).abs();
        assert!(off > 1.0, "{off}");
        // A street along the shore keeps them where they are.
        assert!(walk(0.0, &[], true).is_none());
    }
}
