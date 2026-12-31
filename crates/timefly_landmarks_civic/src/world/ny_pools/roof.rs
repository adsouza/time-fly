//! A swimming pool and a wading pool sunk in a deck that is not on the ground, for a park on a roof.
use super::basins::{Basin, Fill, KERB, Shape, deck, guards, lanes};
use super::*;

/// Such a pool: its deck and the boxes `[x0, x1, z0, z1]` of the water in it.
pub(in crate::world) struct RoofPool {
    pub deck: [f32; 4],
    pub swim: [f32; 4],
    pub lanes: usize,
    /// The wading pool, with its corners cut this far along each side.
    pub wade: ([f32; 4], f32),
}

/// Draws the pool with its deck at `y`, and the people who came to swim.
pub(in crate::world) fn on_roof(s: &mut Site, pool: &RoofPool, y: f32) {
    let mut own = Site::new(s.lod, s.phase, false);
    let (wade, cut) = pool.wade;
    let basins = [
        Basin(Shape::Box(pool.swim), Fill::Water),
        Basin(Shape::Cut(wade, cut), Fill::Wading),
    ];
    deck(&mut own, pool.deck, KERB, &basins);
    lanes(&mut own, pool.swim, pool.lanes);
    guards(&mut own, pool.swim);
    crowd::settle(&mut own);
    own.m.raise(y - DECK_M);
    s.m.extend_placed(own.0.m, Vec2::ZERO, 0.);
}
