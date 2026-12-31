//! Puts up the piers of the cruise ports ([`timefly_ships::cruise_pier`]) and the ships at them, with
//! the ferries' landings ([`super::boating`]). A ship at its pier is a [`Moored`] one, marked
//! [`Docked`].

use bevy::math::DVec2;
use bevy::prelude::*;
use timefly_core::region::grid::RegionGrid;
use timefly_core::terrain::blended_water;
use timefly_core::transport::cruise_berths::for_region;
use timefly_core::work::Checkpoint;
use timefly_ships::cruise_pier::{model, ship};

use super::boating::Stage;
use super::harbour::Moored;
use super::inside;

/// A ship at a cruise pier, which no ferry moves off.
#[derive(Component)]
pub struct Docked;

/// The cruise piers of the region of `grid`, and the ships at them.
pub async fn piers(
    grid: &RegionGrid,
    checkpoint: &mut impl Checkpoint,
) -> (Vec<Stage>, Vec<Moored>) {
    let (mut stages, mut ships) = (Vec::new(), Vec::new());
    for berth in for_region(&grid.spec) {
        let at = berth.ship_at();
        if !inside(at) {
            continue;
        }
        let level_m = blended_water(grid, at.x, at.y).level_m;
        let land_m = |p: DVec2| -blended_water(grid, p.x, p.y).thickness_m;
        let model = model(&berth, land_m);
        stages.push(Stage { model, level_m });
        ships.extend(ship(&berth).map(|(vessel, at)| Moored {
            vessel,
            berth: at,
            seed: u64::from(berth.seed),
            level_m: Some(level_m),
        }));
        checkpoint.checkpoint().await;
    }
    (stages, ships)
}
