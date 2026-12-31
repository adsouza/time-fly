//! New York's eleven outdoor pools of 1936, opened one after another through that summer with
//! money and labour from the Works Progress Administration: the basins, the bathhouses, the
//! stands, what became of each, and the people who swim there.
//!
//! Each plan is measured in metres from the middle of its main pool, `+x` along the pool and `+z`
//! to the right of it, on orthophotos of 2011 to 2024 (USDA NAIP) laid over the heights of the
//! 2013-14 lidar survey (USGS 3DEP). `landmarks.json` holds each one's bearing.
pub(super) mod basins;
mod crowd;
mod halls;
mod plans;
mod roof;
#[cfg(test)]
mod tests;

pub(super) use roof::{RoofPool, on_roof};

use super::*;

/// How high a pool's deck stands over the street (m). The basins are sunk in it, so that an empty
/// one shows its floor above the ground.
const DECK_M: f32 = 1.8;

/// One of the eleven.
struct Pool {
    id: &'static str,
    /// The deck: `[x0, x1, z0, z1]` from the main pool's middle.
    deck: [f32; 4],
    draw: fn(&mut Site, &str) -> Option<()>,
}

impl Pool {
    /// The landmark's middle, from the main pool's.
    fn middle(&self) -> Vec2 {
        let [x0, x1, z0, z1] = self.deck;
        0.5 * Vec2::new(x0 + x1, z0 + z1)
    }
}

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    let pool = plans::POOLS.iter().find(|p| p.id == id)?;
    let phase = s.phase?;
    let mut own = Site::new(s.lod, s.phase, false);
    (pool.draw)(&mut own, phase)?;
    crowd::settle(&mut own);
    s.m.extend_placed(own.0.m, -pool.middle(), 0.);
    s.m.batch_flat_parts();
    Some(())
}
