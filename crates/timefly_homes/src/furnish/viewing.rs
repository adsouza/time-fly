//! Where a room has its television: about the middle of a wall and never in a corner, with a seat
//! across the room that faces it and nothing tall between the two.

use super::{Filling, Spread};
use crate::patch::Stand;
use crate::stock::Model;
use crate::stock::Piece::{self, Armchair, Bench, Divan, Settle, Sofa, Television};
use crate::style::Style;
use bevy_math::{Vec2, Vec3};

/// How far (m) a set's side is from the nearest corner at least.
const FROM_CORNER_M: f32 = 0.5;
/// How far (m) a seat's back is from the set's wall at most, and what has to be free behind one
/// that stands out in the floor.
const WATCH_M: f32 = 3.6;
const PASS_M: f32 = 0.9;
/// The least floor (m) between the set and the seat.
const BETWEEN_M: f32 = 1.0;
/// What people sit on before a set, the best first.
const SEATS: [Piece; 5] = [Sofa, Divan, Settle, Armchair, Bench];

/// A piece as it would stand: its model, its place and the floor it takes.
struct Set {
    model: Model,
    stand: Stand,
    spread: Spread,
}

/// `model` with its back at `at`, facing `front`.
fn set(filling: &Filling, model: &Model, at: Vec2, front: Vec2) -> Option<Set> {
    let [lo, hi] = model.bounds();
    let stand = Stand {
        at: Vec3::new(at.x, filling.room.y[0], at.y),
        front,
    };
    let spread = Spread {
        mid: at + front * hi.z / 2.0,
        half: Vec2::new(lo.x.abs().max(hi.x), hi.z / 2.0),
        along: stand.right(),
        y: [0.0, hi.y],
    };
    filling.fits(&spread).then(|| Set {
        model: model.clone(),
        stand,
        spread,
    })
}

impl Filling<'_> {
    /// Places the television, if it is among `chosen`, and a seat that faces it, and takes both
    /// off the lists. A set that has no place but a corner is left out.
    pub(super) fn place_television(
        &mut self,
        style: &Style,
        chosen: &mut Vec<Piece>,
        spare: &mut Vec<Piece>,
    ) -> usize {
        spare.retain(|p| *p != Television);
        let Some(k) = chosen.iter().position(|p| *p == Television) else {
            return 0;
        };
        chosen.remove(k);
        let has = |p: &Piece| chosen.contains(p) || spare.contains(p);
        let seat = SEATS.into_iter().find(has);
        let seat_model = seat.map(|p| self.made(p, style));
        let model = self.made(Television, style);
        let Some((tv, facing)) = self.before_a_wall(&model, seat_model.as_ref()) else {
            return 0;
        };
        // What stands between them later is low enough to look over.
        let far = facing
            .as_ref()
            .map_or(BETWEEN_M + 1.0, |s| s.stand.at.distance(tv.stand.at));
        let view = Spread {
            mid: tv.spread.mid + tv.stand.front * far / 2.0,
            half: Vec2::new(0.35, far / 2.0),
            along: tv.spread.along,
            y: [0.5, 1.2],
        };
        self.stand(Television, tv);
        let mut placed = 1;
        if let (Some(piece), Some(facing)) = (seat, facing) {
            self.stand(piece, facing);
            placed += 1;
            let list = if chosen.contains(&piece) {
                chosen
            } else {
                spare
            };
            if let Some(k) = list.iter().position(|p| *p == piece) {
                list.remove(k);
            }
        }
        // Among the openings, which come before the furniture.
        self.taken.insert(0, view);
        placed
    }

    fn stand(&mut self, piece: Piece, set: Set) {
        self.settle(piece, &set.model, set.stand);
        self.taken.push(set.spread);
    }

    /// The place nearest the middle of a wall where the set of `model` fits and `seat` can face
    /// it, or where the set fits at least.
    fn before_a_wall(&mut self, model: &Model, seat: Option<&Model>) -> Option<(Set, Option<Set>)> {
        const STEP_M: f32 = 0.15;
        let half = model.bounds()[1].x.max(-model.bounds()[0].x);
        let walls = self.room.walls.len();
        let first = (self.dice.roll() * walls as f32) as usize;
        let mut alone = None;
        for k in 0..40_u32 {
            let off = STEP_M * k.div_ceil(2) as f32 * if k % 2 == 0 { 1.0 } else { -1.0 };
            for w in 0..walls {
                let run = &self.room.walls[(w + first) % walls];
                if off.abs() > run.length() / 2.0 - half - FROM_CORNER_M {
                    continue;
                }
                let front = run.inward();
                let at = run.a + run.dir() * (run.length() / 2.0 + off) + front * 0.01;
                let deep = self.across(at, front);
                if deep < model.bounds()[1].z + 2.0 * BETWEEN_M {
                    continue;
                }
                let Some(tv) = set(self, model, at, front) else {
                    continue;
                };
                let facing = seat.and_then(|s| self.facing(&tv, s, deep));
                if facing.is_some() || seat.is_none() {
                    return Some((tv, facing));
                }
                alone.get_or_insert(tv);
            }
        }
        alone.map(|tv| (tv, None))
    }

    /// A place for `seat` across from `tv`, `deep` metres from its wall at most.
    fn facing(&self, tv: &Set, seat: &Model, deep: f32) -> Option<Set> {
        let front = tv.stand.front;
        let at = Vec2::new(tv.stand.at.x, tv.stand.at.z);
        let near = tv.model.bounds()[1].z + BETWEEN_M + seat.bounds()[1].z;
        let out = [WATCH_M, WATCH_M - 0.4, WATCH_M - 0.8];
        let backs = out.into_iter().filter(|b| *b < deep - PASS_M);
        let backs = backs.chain([deep - 0.01]).filter(|b| *b > near);
        let mut places = backs.flat_map(|b| {
            [0.0, 0.2, -0.2, 0.4, -0.4, 0.7, -0.7].map(|x| at + front * b + tv.stand.right() * x)
        });
        places.find_map(|p| set(self, seat, p, -front).filter(|s| !s.spread.meets(&tv.spread)))
    }

    /// How far (m) it is from `at` to the wall that `way` leads to.
    fn across(&self, at: Vec2, way: Vec2) -> f32 {
        let walls = self.room.walls.iter().filter_map(|w| {
            let nearing = -w.inward().dot(way);
            (nearing > 1e-3).then(|| (at - w.a).dot(w.inward()) / nearing)
        });
        walls.fold(f32::INFINITY, f32::min)
    }
}
