//! The road surface of the settlement tiles shown, for what drives and rides on it: worked out chunk
//! by chunk as it is asked for.
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::collections::hash_map::Entry;

use bevy::math::DVec2;
use bevy::prelude::*;
use timefly_settlement::roads::surface::Surface;
use timefly_settlement::survey::CHUNK_M;

use super::tiles::{SettlementTileKey, SettlementTiles};

/// The most survey chunks whose road surface is kept.
const MOST_CHUNKS: usize = 64;
/// And how many are looked up afresh in one frame.
const CHUNKS_PER_FRAME: u32 = 2;
/// A strip of road is filed under the chunk that holds its middle: it reaches this far (m) into
/// the next.
const STRIP_REACH_M: f64 = 24.0;

/// The chunks worked out so far, by their tile's entity.
#[derive(Default)]
pub(super) struct RoadSurfaces(HashMap<(Entity, IVec2), Surface>);

impl RoadSurfaces {
    /// To look at in one frame, with the `tiles` shown.
    pub fn shown<'a>(&'a mut self, tiles: &'a SettlementTiles) -> ShownSurfaces<'a> {
        if self.0.len() > MOST_CHUNKS {
            self.0.clear();
        }
        ShownSurfaces {
            tiles,
            surfaces: RefCell::new(&mut self.0),
            left: Cell::new(CHUNKS_PER_FRAME),
        }
    }
}

pub(super) struct ShownSurfaces<'a> {
    tiles: &'a SettlementTiles,
    surfaces: RefCell<&'a mut HashMap<(Entity, IVec2), Surface>>,
    left: Cell<u32>,
}

impl ShownSurfaces<'_> {
    /// Whether no more chunks are worked out in this frame: what isn't found may still be there.
    pub fn is_spent(&self) -> bool {
        self.left.get() == 0
    }

    /// Hands the surface of the chunk `cell`, if its tile is shown, to `look`.
    pub fn chunk<T>(&self, cell: IVec2, look: impl FnOnce(&Surface) -> Option<T>) -> Option<T> {
        let key = SettlementTileKey::containing((cell.as_dvec2() + 0.5) * CHUNK_M);
        let tile = self.tiles.shown.get(&key)?;
        let id = (tile.entity, cell);
        let mut surfaces = self.surfaces.borrow_mut();
        let surface = match surfaces.entry(id) {
            Entry::Occupied(held) => held.into_mut(),
            Entry::Vacant(free) => {
                self.left.set(self.left.get().checked_sub(1)?);
                let chunk = tile.layout.survey.chunks.get(&(cell.x, cell.y));
                free.insert(chunk.map(Surface::new).unwrap_or_default())
            }
        };
        look(surface)
    }

    /// Hands the surfaces about `at` to `look`, one by one, until it finds something: a strip is
    /// drawn with the chunk its middle lies in.
    pub fn about<T>(&self, at: DVec2, look: impl Fn(&Surface) -> Option<T>) -> Option<T> {
        let cell = |p: DVec2| (p / CHUNK_M).floor().as_ivec2();
        let here = cell(at);
        self.chunk(here, &look).or_else(|| {
            let (low, high) = (cell(at - STRIP_REACH_M), cell(at + STRIP_REACH_M));
            [
                low,
                high,
                IVec2::new(low.x, high.y),
                IVec2::new(high.x, low.y),
            ]
            .into_iter()
            .filter(|c| *c != here)
            .find_map(|c| self.chunk(c, &look))
        })
    }
}
