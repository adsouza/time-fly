//! Herds as they are met on a wider ground than one tile, grown animals and a few young:
//! Iceland's horses in many coats, and the duckbills of Laramidia.

use super::herd::place;
use super::{Build, Dice, Herd, Mover, Placed, Range, way};
use crate::horses::{HORSE, coat_of, kind_of};
use crate::limbs::Limb;
use crate::ornithischians::EDMONTOSAUR;
use bevy_math::DVec2;

/// Who makes up a herd, and on what ground.
pub(super) struct Muster {
    kind: usize,
    /// Half the side of the ground it keeps to (m), about where it is met.
    home_m: f64,
    /// How many grown ones it has, and young.
    grown: [f64; 2],
    young: [f64; 2],
    /// The fewest grown ones that make a herd.
    fewest: usize,
    /// How far apart they stand, and how far a young one from its dam (m).
    apart_m: f64,
    beside_m: f64,
    /// How big they are over the model's size, grown and young.
    size: [f64; 2],
    small: [f64; 2],
}

const HORSES: Muster = Muster {
    kind: HORSE,
    home_m: 48.,
    grown: [8., 14.],
    young: [1., 3.],
    fewest: 4,
    apart_m: 3.6,
    beside_m: 1.5,
    size: [0.92, 1.06],
    small: [0.6, 0.7],
};
/// Bonebeds hold herds of thousands; this many are a small band of one.
const DUCKBILLS: Muster = Muster {
    kind: EDMONTOSAUR,
    home_m: 62.,
    grown: [5., 8.],
    young: [1., 3.],
    fewest: 3,
    apart_m: 10.5,
    beside_m: 3.6,
    size: [0.86, 1.08],
    small: [0.42, 0.6],
};

impl Muster {
    /// That of the herds of `kind`, for one met as a herd on a ground of its own.
    pub fn of(kind: usize) -> Option<&'static Self> {
        [&HORSES, &DUCKBILLS].into_iter().find(|m| m.kind == kind)
    }

    /// The model of the one with `seed`.
    fn model(&self, seed: u32) -> usize {
        match self.kind {
            HORSE => kind_of(coat_of(seed)),
            kind => kind,
        }
    }
}

/// Half the side of the ground (m) that a herd of `kind` keeps to about where it is met; `None`
/// for a kind that isn't met as a herd on a ground wider than a tile.
pub fn home_m(kind: usize) -> Option<f64> {
    Muster::of(kind).map(|m| m.home_m)
}

/// A herd like `of` with legs like `limbs` round `at` on `range`, facing about `heading`. `None`
/// where too few have room.
pub(super) fn gather(
    of: &Muster,
    limbs: &[Limb],
    range: Range,
    at: DVec2,
    heading: f64,
    seed: u32,
) -> Option<Herd> {
    let mut dice = Dice::new(seed ^ 0x2545_f491);
    let grown = dice.between(of.grown[0], of.grown[1] + 1.).floor() as usize;
    let foals = dice.between(of.young[0], of.young[1] + 1.).floor() as usize;
    let mut members: Vec<Placed> = Vec::with_capacity(grown + foals);
    for i in 0..3 * grown {
        if members.len() < grown {
            let jitter = DVec2::new(dice.between(-0.7, 0.7), dice.between(-0.7, 0.7));
            let size = dice.between(of.size[0], of.size[1]) as f32;
            let horse = Placed {
                kind: of.model(seed ^ (i as u32 * 7919)),
                build: Build::new(of.kind, limbs.to_vec(), size)?,
                at: at + place(i, heading, of.apart_m) + jitter,
                heading: heading + dice.between(-1.4, 1.4),
                dam: None,
            };
            members.extend(has_room(&horse, &members, &range).then_some(horse));
        }
    }
    if members.len() < of.fewest {
        return None;
    }
    for i in 0..foals.min(members.len() - 1) {
        // The lead mare goes first and alone.
        let dam = 1 + i;
        let side = way(members[dam].heading).perp() * dice.sign();
        let size = dice.between(of.small[0], of.small[1]) as f32;
        let foal = Placed {
            kind: of.model(seed ^ (0x5bd1 + i as u32 * 104_729)),
            build: Build::new(of.kind, limbs.to_vec(), size)?,
            at: members[dam].at + side * of.beside_m,
            heading,
            dam: Some(dam),
        };
        members.extend(has_room(&foal, &members, &range).then_some(foal));
    }
    Some(Herd::new(range, members, seed))
}

fn has_room(horse: &Placed, others: &[Placed], range: &Range) -> bool {
    let reach = 2. * horse.build.sweep().max(2.5);
    let near = (others.iter()).filter(|o| o.at.distance(horse.at) < reach);
    let bodies: Vec<_> = near
        .flat_map(|o| Mover::new(&o.build, o.at, o.heading).body(&o.build))
        .collect();
    Mover::room(&horse.build, range, &bodies, horse.at, horse.heading) >= 0.1
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::{horses, limbs::limbs, ornithischians};

    const HOME_M: f64 = HORSES.home_m;

    fn legs() -> Vec<Limb> {
        limbs(horses::model(0).iter().map(|(_, m)| *m))
    }

    pub fn herd(range: Range, seed: u32) -> Option<Herd> {
        gather(&HORSES, &legs(), range, DVec2::new(4., -6.), 0.8, seed)
    }

    #[test]
    fn duckbills_come_as_a_band_with_young_that_have_room() {
        let legs = limbs(ornithischians::model(EDMONTOSAUR).iter().map(|(_, m)| *m));
        for seed in 0..20 {
            let home = home_m(EDMONTOSAUR).unwrap();
            let range = Range::new(DVec2::ZERO, home, Vec::new(), |_| 0., |_| false);
            let herd = gather(&DUCKBILLS, &legs, range, DVec2::ZERO, 1.3, seed * 613).unwrap();
            let (young, grown): (Vec<_>, Vec<_>) = herd.animals().partition(|(_, s)| *s < 0.7);
            assert!((5..=8).contains(&grown.len()), "{}", grown.len());
            assert!((1..=3).contains(&young.len()), "{}", young.len());
            assert!(herd.animals().all(|(k, _)| k == EDMONTOSAUR));
        }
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
        assert!(gather(&HORSES, &legs(), range, DVec2::ZERO, 0., 4).is_none());
    }
}
