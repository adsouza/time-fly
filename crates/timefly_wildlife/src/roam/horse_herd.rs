//! Iceland's horses as they are met: a herd of grown horses and a few foals in many coats, on a
//! wider ground than one tile.

use super::herd::place;
use super::{Build, Dice, Herd, Mover, Placed, Range, way};
use crate::horses::{HORSE, coat_of, kind_of};
use crate::limbs::Limb;
use bevy_math::DVec2;

/// Half the side of the ground a herd keeps to (m), about where it is met.
pub const HOME_M: f64 = 48.0;
/// How many grown horses a herd has, and foals.
const GROWN: [f64; 2] = [8., 14.];
const FOALS: [f64; 2] = [1., 3.];
/// The fewest that make a herd.
const FEWEST: usize = 4;
/// How far apart they stand (m).
const APART_M: f64 = 3.6;

/// A herd with legs like `limbs` round `at` on `range`, facing about `heading`. `None` where too
/// few have room.
pub(super) fn gather(
    limbs: &[Limb],
    range: Range,
    at: DVec2,
    heading: f64,
    seed: u32,
) -> Option<Herd> {
    let mut dice = Dice::new(seed ^ 0x2545_f491);
    let grown = dice.between(GROWN[0], GROWN[1] + 1.).floor() as usize;
    let foals = dice.between(FOALS[0], FOALS[1] + 1.).floor() as usize;
    let mut members: Vec<Placed> = Vec::with_capacity(grown + foals);
    for i in 0..3 * grown {
        if members.len() < grown {
            let jitter = DVec2::new(dice.between(-0.7, 0.7), dice.between(-0.7, 0.7));
            let horse = Placed {
                kind: kind_of(coat_of(seed ^ (i as u32 * 7919))),
                build: Build::new(HORSE, limbs.to_vec(), dice.between(0.92, 1.06) as f32)?,
                at: at + place(i, heading, APART_M) + jitter,
                heading: heading + dice.between(-1.4, 1.4),
                dam: None,
            };
            members.extend(has_room(&horse, &members, &range).then_some(horse));
        }
    }
    if members.len() < FEWEST {
        return None;
    }
    for i in 0..foals.min(members.len() - 1) {
        // The lead mare goes first and alone.
        let dam = 1 + i;
        let side = way(members[dam].heading).perp() * dice.sign();
        let foal = Placed {
            kind: kind_of(coat_of(seed ^ (0x5bd1 + i as u32 * 104_729))),
            build: Build::new(HORSE, limbs.to_vec(), dice.between(0.6, 0.7) as f32)?,
            at: members[dam].at + side * 1.5,
            heading,
            dam: Some(dam),
        };
        members.extend(has_room(&foal, &members, &range).then_some(foal));
    }
    Some(Herd::new(range, members, seed))
}

fn has_room(horse: &Placed, others: &[Placed], range: &Range) -> bool {
    let near = others.iter().filter(|o| o.at.distance(horse.at) < 5.);
    let bodies: Vec<_> = near
        .flat_map(|o| Mover::new(&o.build, o.at, o.heading).body(&o.build))
        .collect();
    Mover::room(&horse.build, range, &bodies, horse.at, horse.heading) >= 0.1
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::{horses, limbs::limbs};

    fn legs() -> Vec<Limb> {
        limbs(horses::model(0).iter().map(|(_, m)| *m))
    }

    pub fn herd(range: Range, seed: u32) -> Option<Herd> {
        gather(&legs(), range, DVec2::new(4., -6.), 0.8, seed)
    }

    fn meadow() -> Range {
        Range::new(DVec2::ZERO, HOME_M, Vec::new(), |_| 0., |_| false)
    }

    #[test]
    fn a_herd_has_grown_horses_foals_and_many_coats() {
        let mut coats = std::collections::HashSet::new();
        for seed in 0..30 {
            let h = herd(meadow(), seed * 977).unwrap();
            let (foals, grown): (Vec<_>, Vec<_>) = h.animals().partition(|(_, s)| *s < 0.8);
            assert!((8..=14).contains(&grown.len()), "{}", grown.len());
            assert!(foals.len() <= 3);
            coats.extend(h.animals().map(|(k, _)| k));
            assert!(h.animals().all(|(k, _)| horses::is_horse(k)));
        }
        assert_eq!(coats.len(), horses::COATS.len());
    }

    #[test]
    fn a_grazing_mouth_is_at_the_grass() {
        let [neck, head] = horses::NECK.bent(1.);
        // The nose and the poll as modelled.
        let nose = horses::nose();
        let at = head.apply(nose);
        assert!((-0.01..0.08).contains(&at.y), "the mouth is {} m up", at.y);
        let poll = horses::NECK.poll;
        assert!(neck.apply(poll).distance(head.apply(poll)) < 1e-4);
        assert!(at.x > 0.75, "{} m ahead", at.x);
        let [_, up] = horses::NECK.bent(0.);
        assert!(up.apply(nose).distance(nose) < 1e-5);
    }

    #[test]
    fn no_herd_where_there_is_no_room() {
        let range = Range::new(
            DVec2::ZERO,
            HOME_M,
            Vec::new(),
            |_| 0.,
            |p| p.length() > 2.5,
        );
        assert!(gather(&legs(), range, DVec2::ZERO, 0., 4).is_none());
    }
}
