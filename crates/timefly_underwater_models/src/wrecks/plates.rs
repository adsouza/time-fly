//! The solid parts of a wreck, found by where they are.

use std::collections::{HashMap, HashSet};

use bevy_math::IVec3;

use crate::prelude::*;

/// The side (m) of the boxes its solid parts are sorted into.
const CELL_M: f32 = 4.0;

/// A wreck's solid parts, sorted by where they are.
#[derive(Clone, Debug, Default)]
pub struct Plates {
    /// About the wreck's middle, turned as it lies in the region (m).
    corners: Vec<[Vec3; 3]>,
    cells: HashMap<IVec3, Vec<u32>>,
}

fn cell(p: Vec3) -> IVec3 {
    (p / CELL_M).floor().as_ivec3()
}

pub(super) fn cells([lo, hi]: [Vec3; 2]) -> impl Iterator<Item = IVec3> {
    let (lo, hi) = (cell(lo), cell(hi));
    (lo.x..=hi.x).flat_map(move |x| {
        (lo.y..=hi.y).flat_map(move |y| (lo.z..=hi.z).map(move |z| IVec3::new(x, y, z)))
    })
}

pub(super) fn bounds([a, b, c]: [Vec3; 3]) -> [Vec3; 2] {
    [a.min(b).min(c), a.max(b).max(c)]
}

impl Plates {
    pub fn new(corners: Vec<[Vec3; 3]>) -> Plates {
        let mut sorted: HashMap<IVec3, Vec<u32>> = HashMap::new();
        for (k, plate) in corners.iter().enumerate() {
            for cell in cells(bounds(*plate)) {
                sorted.entry(cell).or_default().push(k as u32);
            }
        }
        Plates {
            corners,
            cells: sorted,
        }
    }

    /// Those whose boxes come within `reach` metres of `eye`, once each.
    pub fn near(&self, eye: Vec3, reach: f32) -> Vec<[Vec3; 3]> {
        let (lo, hi) = (eye - Vec3::splat(reach), eye + Vec3::splat(reach));
        let mut seen = HashSet::new();
        cells([lo, hi])
            .filter_map(|cell| self.cells.get(&cell))
            .flatten()
            .filter(|k| seen.insert(**k))
            .map(|k| self.corners[*k as usize])
            .filter(|plate| {
                let [from, to] = bounds(*plate);
                from.cmple(hi).all() && to.cmpge(lo).all()
            })
            .collect()
    }
}
