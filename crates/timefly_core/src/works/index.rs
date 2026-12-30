//! Where a region's works are kept: filed under squares of the ground, so that a lookup reads
//! only those round its spot. Every way to a work goes through [`hand_out`], so the tests can tell
//! how many a lookup reads.

use super::Work;
use crate::cell_map::CellMap;
use crate::lookup::examined;
use bevy_math::DVec2;

/// The side of a square (m).
const BUCKET_M: f64 = 500.0;

/// Counts `n` more works handed out, for the tests of what each lookup reads.
fn hand_out(n: usize) {
    #[cfg(test)]
    tests::HANDED_OUT.set(tests::HANDED_OUT.get() + n);
    #[cfg(not(test))]
    let _ = n;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Index {
    works: Vec<Work>,
    buckets: CellMap<(i32, i32), Vec<u32>>,
    /// The landmarks, wall pieces and open areas among the works: a region can hold thousands
    /// of ropeway towers and canal pieces besides.
    landmarks: Vec<u32>,
    walls: Vec<u32>,
    open: Vec<u32>,
}

fn buckets(lo: DVec2, hi: DVec2) -> impl Iterator<Item = (i32, i32)> {
    let (lo, hi) = (
        (lo / BUCKET_M).floor().as_ivec2(),
        (hi / BUCKET_M).floor().as_ivec2(),
    );
    (lo.y..=hi.y).flat_map(move |j| (lo.x..=hi.x).map(move |i| (i, j)))
}

impl Index {
    pub(super) fn push(&mut self, w: Work) {
        let id = self.works.len() as u32;
        let (lo, hi) = w.bounds();
        for at in buckets(lo, hi) {
            self.buckets.entry(at).or_default().push(id);
        }
        match w {
            Work::Landmark(_) => self.landmarks.push(id),
            Work::Wall(_) => self.walls.push(id),
            Work::Open(_) => self.open.push(id),
            Work::Strip(_)
            | Work::Canal(_)
            | Work::Support(_)
            | Work::Stair(_)
            | Work::Forecourt(_) => {}
        }
        self.works.push(w);
    }

    /// The works whose squares the box from `lo` to `hi` touches, in the order given but one in
    /// several squares as often: a walk without a list, since placement asks for every plant and
    /// boulder. `name` is the lookup's ([`examined`]).
    pub(super) fn round(
        &self,
        name: &'static str,
        lo: DVec2,
        hi: DVec2,
    ) -> impl Iterator<Item = (u32, &Work)> {
        let ids = buckets(lo, hi)
            .filter_map(|at| self.buckets.get(&at))
            .flatten();
        examined(name, ids).map(|&k| (k, self.at(k)))
    }

    pub(super) fn landmarks(&self) -> impl Iterator<Item = &Work> {
        self.landmarks.iter().map(|&k| self.at(k))
    }

    pub(super) fn walls(&self) -> impl Iterator<Item = &Work> {
        self.walls.iter().map(|&k| self.at(k))
    }

    pub(super) fn open(&self) -> impl Iterator<Item = &Work> {
        self.open.iter().map(|&k| self.at(k))
    }

    fn at(&self, id: u32) -> &Work {
        hand_out(1);
        &self.works[id as usize]
    }

    pub(super) fn as_slice(&self) -> &[Work] {
        hand_out(self.works.len());
        &self.works
    }

    pub(super) fn into_works(self) -> Vec<Work> {
        self.works
    }
}

#[cfg(test)]
mod tests;
