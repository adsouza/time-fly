//! Where the ground's paint changed since its tiles were last chosen ([`GroundChanges`]).

use std::collections::{HashMap, HashSet};

use bevy::prelude::*;

use crate::terrain::clearings::{CLEARING_EDGE_M, CLEARING_RECT0, CLEARING_SWING_M};
use crate::terrain::material::PatchInstance;

/// A buffer slot, to compare whole.
type SlotBits = [u32; 8];

/// Where the ground's paint changed since the tiles were last chosen.
#[derive(Resource, Default)]
pub struct GroundChanges {
    pub(super) areas: Vec<Rect>,
    /// The clearings the paint last read, and their window.
    clearings: HashSet<SlotBits>,
    window: Rect,
    /// The mapped roofs the paint last read.
    roofs: HashMap<Entity, Rect>,
    /// The golf courses' tiles the paint last read, and their window's middle.
    golf: HashMap<Entity, Rect>,
    golf_window: [f64; 2],
    marks: Vec<PatchInstance>,
}

/// The areas of the tiles only one of `a` and `b` has.
fn differing(a: &HashMap<Entity, Rect>, b: &HashMap<Entity, Rect>) -> Vec<Rect> {
    let only = |a: &HashMap<Entity, Rect>, b: &HashMap<Entity, Rect>| {
        a.iter()
            .filter(|(k, _)| !b.contains_key(*k))
            .map(|(_, r)| *r)
            .collect::<Vec<_>>()
    };
    [only(a, b), only(b, a)].concat()
}

impl GroundChanges {
    /// The paint's clearings are now `slots` ([`super::clearings`]).
    pub(in crate::terrain) fn clearings(&mut self, slots: Vec<PatchInstance>) {
        let [count, ..] = slots[0].cells;
        let [x, z, side, n] = slots[0].morph;
        let window = Rect::from_corners(Vec2::new(x, z), Vec2::new(x, z) + side * n);
        let now: HashSet<SlotBits> = slots[CLEARING_RECT0..][..count as usize]
            .iter()
            .map(|slot| bytemuck::cast(*slot))
            .collect();
        let differ = now.symmetric_difference(&self.clearings).map(clearing_area);
        self.areas.extend(differ);
        // A clearing at the window's edge is painted only inside it.
        if window != self.window {
            let kept = window.intersect(self.window);
            let cut = now
                .intersection(&self.clearings)
                .map(clearing_area)
                .filter(|a| !(kept.contains(a.min) && kept.contains(a.max)));
            self.areas.extend(cut);
        }
        self.clearings = now;
        self.window = window;
    }

    /// The paint's ground marks are now `slots`: a region has few, so all of it is due.
    pub(in crate::terrain) fn marks(&mut self, slots: Vec<PatchInstance>) {
        if self.marks != slots {
            self.marks = slots;
            self.everywhere();
        }
    }

    /// The paint's mapped roofs are now those of `tiles`, each with its bounds.
    pub fn roofs(&mut self, tiles: HashMap<Entity, Rect>) {
        self.areas.extend(differing(&tiles, &self.roofs));
        self.roofs = tiles;
    }

    /// The paint's golf courses are now those of `tiles`, each with its bounds.
    pub fn golf(&mut self, tiles: HashMap<Entity, Rect>) {
        self.areas.extend(differing(&tiles, &self.golf));
        self.golf = tiles;
    }

    /// The golf courses' window is now round `middle`: it paints far courses more plainly than
    /// near ones, and those past its edge not at all.
    pub(in crate::terrain) fn golf_window(&mut self, middle: [f64; 2]) {
        if self.golf_window != middle {
            self.golf_window = middle;
            self.areas.extend(self.golf.values());
        }
    }

    /// Test hook: the changed areas, for those outside the terrain who tell them.
    pub fn areas(&self) -> &[Rect] {
        &self.areas
    }

    pub(super) fn everywhere(&mut self) {
        self.areas
            .push(Rect::from_center_half_size(Vec2::ZERO, Vec2::splat(1e7)));
    }
}

/// Single-owner writer for [`GroundChanges`].
#[derive(bevy::ecs::system::SystemParam)]
pub struct GroundChangesWriter<'w> {
    changes: Option<ResMut<'w, GroundChanges>>,
}

impl GroundChangesWriter<'_> {
    pub fn is_present(&self) -> bool {
        self.changes.is_some()
    }

    pub(in crate::terrain) fn clearings(&mut self, slots: Vec<PatchInstance>) {
        if let Some(changes) = &mut self.changes {
            changes.clearings(slots);
        }
    }

    pub(in crate::terrain) fn marks(&mut self, slots: Vec<PatchInstance>) {
        if let Some(changes) = &mut self.changes {
            changes.marks(slots);
        }
    }

    pub fn roofs(&mut self, tiles: HashMap<Entity, Rect>) {
        if let Some(changes) = &mut self.changes {
            changes.roofs(tiles);
        }
    }

    pub fn golf(&mut self, tiles: HashMap<Entity, Rect>) {
        if let Some(changes) = &mut self.changes {
            changes.golf(tiles);
        }
    }

    pub(in crate::terrain) fn golf_window(&mut self, middle: [f64; 2]) {
        if let Some(changes) = &mut self.changes {
            changes.golf_window(middle);
        }
    }

    pub(super) fn clear_areas(&mut self) {
        if let Some(changes) = &mut self.changes {
            changes.areas.clear();
        }
    }

    pub(super) fn everywhere(&mut self) {
        if let Some(changes) = &mut self.changes {
            changes.everywhere();
        }
    }

    pub(super) fn drain_into(&mut self, target: &mut Vec<Rect>) {
        if let Some(changes) = &mut self.changes {
            target.append(&mut changes.areas);
        }
    }
}

/// The ground a clearing's slot can change: its reach in `land_slots_outlined`, at its widest.
fn clearing_area(slot: &SlotBits) -> Rect {
    let [x, z, half_x, half_z] = bytemuck::cast::<_, PatchInstance>(*slot).morph;
    // A landmark's edge wanders, and a parcel it or a village's outline meets goes whole.
    let parcel = timefly_core::landuse::parcels::MAX_PARCEL_DIAGONAL_M
        + timefly_core::settlement::params::TOWN_PARCEL_MARGIN_M as f32;
    let reach = half_x.hypot(half_z)
        + CLEARING_EDGE_M
        + CLEARING_SWING_M.max(parcel)
        + timefly_core::settlement::farms::YARD_M as f32;
    Rect::from_center_half_size(Vec2::new(x, z), Vec2::splat(reach))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_changed_clearing_is_the_only_ground_that_changed() {
        use crate::terrain::clearings::land_slots;
        use timefly_core::settlement::layout::OrientedRect;
        let rect = |x: f64| OrientedRect {
            centre: [x, 100.0],
            half: [40.0, 30.0],
            yaw: 0.3,
        };
        let mut changes = GroundChanges::default();
        changes.clearings(land_slots(&[rect(0.0)], 0, &[], [0.0; 2]));
        assert_eq!(changes.areas.len(), 1);
        changes.areas.clear();
        changes.clearings(land_slots(&[rect(0.0), rect(5_000.0)], 0, &[], [0.0; 2]));
        assert_eq!(changes.areas.len(), 1);
        let area = changes.areas.pop().unwrap();
        assert!(area.contains(Vec2::new(5_000.0, 100.0)) && area.width() < 700.0);
        // The window moves two buckets on: both clearings are still well inside it.
        changes.clearings(land_slots(
            &[rect(0.0), rect(5_000.0)],
            0,
            &[],
            [4_000.0, 0.0],
        ));
        assert!(changes.areas.is_empty());
        // And off the first.
        changes.clearings(land_slots(&[rect(5_000.0)], 0, &[], [18_000.0, 0.0]));
        assert_eq!(changes.areas.len(), 1);
    }
}
