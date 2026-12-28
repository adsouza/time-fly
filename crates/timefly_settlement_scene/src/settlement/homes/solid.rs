//! What the fly meets of the open homes, put in the place of their buildings' own boxes.

use std::sync::Arc;

use bevy::prelude::*;
use timefly_core::flight::obstacles::Obstacle;
use timefly_homes::facade::Rect;
use timefly_homes::patch::Solid;
use timefly_homes::solids::outside_of;

use super::{Key, Stand};
use crate::scene::obstacles::BoxObstacles;

type Chunks = Arc<Vec<Arc<[Obstacle]>>>;

/// The settlements' list of boxes as this module last found it and left it.
#[derive(Default)]
pub(super) struct Boxes {
    /// Theirs, with every building shut.
    base: Chunks,
    /// Ours, for the homes entered then.
    ours: Option<Chunks>,
    entered: Vec<Key>,
}

/// One building's change of boxes.
pub(super) struct Instead<'a> {
    /// Its tile's own boxes: the chunk of the list it is in.
    pub tile: &'a Arc<[Obstacle]>,
    pub own: &'a [Obstacle],
    pub outer: &'a [Obstacle],
    pub inner: &'a [Obstacle],
}

impl Boxes {
    /// Writes the list with the `homes` open, if they have `changed`, the fly has come near the
    /// inside of others, or the settlements have written a list of their own since.
    pub(super) fn publish(
        &mut self,
        boxes: &mut BoxObstacles,
        homes: &[Instead],
        entered: Vec<Key>,
        changed: bool,
    ) {
        let theirs = self
            .ours
            .as_ref()
            .is_none_or(|ours| !Arc::ptr_eq(ours, &boxes.0));
        if theirs {
            self.base = Arc::clone(&boxes.0);
        } else if !changed && entered == self.entered {
            return;
        }
        self.entered = entered;
        if homes.is_empty() {
            self.ours = None;
            if !theirs {
                boxes.0 = Arc::clone(&self.base);
            }
            return;
        }
        let ours: Chunks = Arc::new(self.base.iter().map(|c| edited(c, homes)).collect());
        boxes.0 = Arc::clone(&ours);
        self.ours = Some(ours);
    }
}

/// A tile's boxes with its `homes` open.
fn edited(chunk: &Arc<[Obstacle]>, homes: &[Instead]) -> Arc<[Obstacle]> {
    let here = || homes.iter().filter(|h| Arc::ptr_eq(h.tile, chunk));
    if here().next().is_none() {
        return Arc::clone(chunk);
    }
    let kept = chunk
        .iter()
        .filter(|o| !here().any(|h| h.own.contains(o)))
        .copied();
    let new = here().flat_map(|h| h.outer.iter().chain(h.inner).copied());
    kept.chain(new).collect()
}

/// `solids` of a building's own axes, in the region.
pub(super) fn placed(stand: &Stand, solids: &[Solid]) -> Vec<Obstacle> {
    let turned = |s: &Solid| Obstacle::OrientedBox {
        centre_m: stand.region(s.centre),
        half_m: s.half,
        yaw: stand.yaw as f32 + (-s.along.y).atan2(s.along.x),
    };
    solids.iter().map(turned).collect()
}

/// What the building at `stand` meets the air with: what is left of its `own` boxes outside of
/// its rooms, and its walls with their open windows.
pub(super) fn outer(
    stand: &Stand,
    own: &[Obstacle],
    hollow: &[(Rect, [f32; 2])],
    walls: &[Solid],
) -> Vec<Obstacle> {
    let mut out = Vec::new();
    for o in own {
        let Obstacle::OrientedBox {
            centre_m, half_m, ..
        } = *o
        else {
            out.push(*o);
            continue;
        };
        let centre = stand.own(centre_m);
        let mut parts = vec![[centre - half_m, centre + half_m]];
        for h in hollow {
            parts = parts.into_iter().flat_map(|p| outside_of(p, h)).collect();
        }
        let solids: Vec<Solid> = parts
            .into_iter()
            .map(|[lo, hi]| Solid::between(lo, hi))
            .collect();
        out.extend(placed(stand, &solids));
    }
    out.extend(placed(stand, walls));
    out
}
