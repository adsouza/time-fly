//! Laying loose cargo down on a wreck so that no piece passes through another, or through the ship.

use std::collections::HashMap;

use crate::prelude::*;

use super::hulk::Hulk;
use super::plates::{bounds, cells};

/// The box round a piece: its middle, its half sizes and how it is turned.
#[derive(Clone, Copy, Debug)]
pub struct Crate {
    pub middle: Vec3,
    pub half: Vec3,
    pub turn: Quat,
}

impl Crate {
    /// The box round what is drawn between `lo` and `hi`, with its origin put at `at` and turned.
    pub fn round([lo, hi]: [Vec3; 2], at: Vec3, turn: Quat) -> Crate {
        Crate {
            middle: at + turn * ((lo + hi) / 2.0),
            half: (hi - lo) / 2.0,
            turn,
        }
    }

    fn bounds(&self) -> [Vec3; 2] {
        let axes = Mat3::from_quat(self.turn);
        let reach = axes.abs() * self.half;
        [self.middle - reach, self.middle + reach]
    }

    /// Whether any of the triangle is in the box: they are apart if they are along a side of the
    /// box, across the triangle's face, or along what is square to a side of each.
    fn meets(&self, triangle: [Vec3; 3]) -> bool {
        let back = self.turn.inverse();
        let [a, b, c] = triangle.map(|p| back * (p - self.middle));
        let sides = [b - a, c - b, a - c];
        let along = |axis: Vec3| {
            let spots = [a, b, c].map(|p| p.dot(axis));
            let reach = self.half.dot(axis.abs());
            let (lo, hi) = (
                spots[0].min(spots[1]).min(spots[2]),
                spots[0].max(spots[1]).max(spots[2]),
            );
            lo <= reach && hi >= -reach
        };
        Vec3::AXES.into_iter().all(along)
            && along(sides[0].cross(sides[1]))
            && Vec3::AXES
                .iter()
                .all(|x| sides.iter().all(|s| along(x.cross(*s))))
    }
}

/// The solid parts of a ship, sorted by where they are, as its cargo is laid down on it.
#[derive(Default)]
pub struct Stow {
    sorted: usize,
    cells: HashMap<IVec3, Vec<u32>>,
}

/// How many places are tried for a piece before it is left out.
const TRIES: usize = 40;

/// The seeds of a piece's places, the first its own.
pub fn tries(seed: usize) -> impl Iterator<Item = usize> {
    (0..TRIES).map(move |k| seed + 10_007 * k)
}

/// How far (m) a piece is lifted at a time to find where it rests.
const LIFT_M: f32 = 0.03;

impl Stow {
    /// Whether nothing solid of `h` is in the crate.
    fn is_clear(&mut self, h: &Hulk, piece: &Crate) -> bool {
        let solid = h.solid_parts();
        for (k, plate) in solid.iter().enumerate().skip(self.sorted) {
            for cell in cells(bounds(*plate)) {
                self.cells.entry(cell).or_default().push(k as u32);
            }
        }
        self.sorted = solid.len();
        let [lo, hi] = piece.bounds();
        !cells([lo, hi])
            .filter_map(|cell| self.cells.get(&cell))
            .flatten()
            .any(|k| {
                let plate = solid[*k as usize];
                let [from, to] = bounds(plate);
                from.cmple(hi).all() && to.cmpge(lo).all() && piece.meets(plate)
            })
    }

    /// Where a piece that fills `size` (its lowest and highest corner) comes to rest: at the first
    /// of the `spots` where it is clear of everything once lifted along `up` by no more than
    /// `most_m`. None if there is no room for it.
    pub fn find(
        &mut self,
        h: &Hulk,
        size: [Vec3; 2],
        (up, most_m): (Vec3, f32),
        spots: impl IntoIterator<Item = (Vec3, Quat)>,
    ) -> Option<(Vec3, Quat)> {
        let steps = (most_m / LIFT_M).round() as usize;
        spots.into_iter().find_map(|(at, turn)| {
            (0..=steps)
                .map(|k| at + up * LIFT_M * k as f32)
                .find(|at| self.is_clear(h, &Crate::round(size, *at, turn)))
                .map(|at| (at, turn))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::super::hulk::Stuff;
    use super::*;

    fn post(h: &mut Hulk) {
        h.block(
            Stuff::Stone,
            Vec3::Y,
            Vec3::new(0.2, 2.0, 0.2),
            Quat::IDENTITY,
        );
    }

    const LOG: [Vec3; 2] = [Vec3::new(-2.0, -0.1, -0.1), Vec3::new(2.0, 0.1, 0.1)];

    #[test]
    fn a_piece_is_laid_on_what_is_in_its_way_or_beside_it() {
        let mut h = Hulk::default();
        post(&mut h);
        let mut stow = Stow::default();
        let low = Vec3::Y * 0.5;
        // Across the post it must go over its top, which is 1.5 m further up.
        let over = stow.find(&h, LOG, (Vec3::Y, 2.0), [(low, Quat::IDENTITY)]);
        let (at, _) = over.expect("there is room on top");
        assert!((2.1..2.15).contains(&at.y), "{at}");
        assert_eq!(
            stow.find(&h, LOG, (Vec3::Y, 1.0), [(low, Quat::IDENTITY)]),
            None
        );
        // A turned one passes beside it.
        let beside = low + Vec3::X * 0.5;
        let turn = Quat::from_rotation_y(std::f32::consts::FRAC_PI_2);
        let spots = [(low, Quat::IDENTITY), (beside, turn)];
        assert_eq!(
            stow.find(&h, LOG, (Vec3::Y, 0.0), spots),
            Some((beside, turn))
        );
    }

    #[test]
    fn what_was_laid_last_is_in_the_way_of_the_next() {
        let mut h = Hulk::default();
        let mut stow = Stow::default();
        let spots = [(Vec3::Y, Quat::IDENTITY)];
        assert!(stow.find(&h, LOG, (Vec3::Y, 0.0), spots).is_some());
        post(&mut h);
        assert!(stow.find(&h, LOG, (Vec3::Y, 0.0), spots).is_none());
    }
}
