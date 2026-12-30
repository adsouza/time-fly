//! Who is at a pool on a summer's day: swimmers in a third of the lanes, people in the rest of the
//! water, on its edge and on their towels, and lifeguards on their chairs.
use super::basins::{Basin, Fill, bed, level};
use super::*;
use crate::geometry::bathers::{Act, Bather, Fashion, Kind};
use timefly_landmarks_kit::bathing::{self, Bath, Water, someone};

/// How many people a deck's towels and one basin's edges have room for.
const TOWELS: usize = 14;
const EDGES: usize = 9;
/// How high a lifeguard's seat is over the deck (m).
const SEAT_M: f32 = 1.95;

fn add(s: &mut Site, p: Vec2, y: f32, way: Vec2, who: (Act, Kind)) {
    s.m.bathers.push(someone(p, y, way, who, Fashion::Fifties));
}

/// Everyone in the `basins` and on the deck round them, whose outlines are `rings`.
pub(super) fn gather(s: &mut Site, deck: [f32; 4], basins: &[Basin], rings: &[Vec<Vec2>]) {
    let [x0, x1, z0, z1] = deck;
    let on_deck =
        |p: Vec2| (x0 + 2.5..x1 - 2.5).contains(&p.x) && (z0 + 2.5..z1 - 2.5).contains(&p.y);
    for (basin, ring) in basins.iter().zip(rings) {
        bathe(s, basin.1, ring);
        if basin.1 == Fill::Water {
            lounge(s, on_deck, ring, rings);
        }
    }
}

/// People in a basin, if it holds water, and on its edge.
pub(super) fn bathe(s: &mut Site, what: Fill, ring: &[Vec2]) {
    // How many of its squares have people in them.
    let (water, groups) = match what {
        Fill::Water => (Water::Swim, 19.),
        Fill::Deep => (Water::Deep, 6.),
        Fill::Wading => (Water::Wade, 8.),
        _ => return,
    };
    let bath = Bath {
        water,
        level: level(what),
        deep: level(what) - bed(what),
        since: Fashion::Fifties,
    };
    bath.mill_in(&mut s.m.bathers, ring, groups);
    let high = DECK_M + 0.08 - bath.level;
    bath.perch(&mut s.m.bathers, ring, high, EDGES);
}

/// People on towels a few metres from the main pool, their feet toward it.
pub(super) fn lounge(
    s: &mut Site,
    on_deck: impl Fn(Vec2) -> bool,
    pool: &[Vec2],
    rings: &[Vec<Vec2>],
) {
    let who = (DECK_M + 0.02, TOWELS, Fashion::Fifties);
    bathing::lounge(&mut s.m.bathers, on_deck, pool, rings, who);
}

/// Swimmers in the first third of `n` lanes, which run along `x`, or along `z` if they go
/// `across`: whoever was there makes way.
pub(super) fn laps(s: &mut Site, water: [f32; 4], n: usize, across: bool) {
    let level = level(Fill::Water);
    bathing::laps(
        &mut s.m.bathers,
        water,
        (n, across),
        level,
        Fashion::Fifties,
    );
}

/// A lifeguard's chair at `p` whose back is toward `back` along `z`, with someone on it if it is
/// `kept`. Nobody lies or sits right under it.
pub(super) fn chair(s: &mut Site, [x, z]: [f32; 2], back: f32, kept: bool) {
    s.m.bathers
        .retain(|one| one.act.swims() || one.at.xz().distance(Vec2::new(x, z)) > 2.);
    if kept {
        let way = Vec2::new(0., -back);
        let p = Vec2::new(x, z);
        add(s, p, DECK_M + SEAT_M, way, (Act::Watch, Kind::Guard));
    }
}

/// Once everything stands: those in its way are gone, and the others' towels are laid.
pub(super) fn settle(s: &mut Site) {
    let blocks = std::mem::take(&mut s.m.colliders);
    s.m.bathers.retain(|one| {
        let hit = |ahead: f32| {
            let way = Quat::from_rotation_y(one.yaw) * Vec3::X * ahead;
            let p = one.at + way + Vec3::Y * 0.7;
            blocks.iter().any(|b| b.hits(p, 0.5))
        };
        one.act != Act::Bask || ![-0.9, 0., 0.9].into_iter().any(hit)
    });
    s.m.colliders = blocks;
    let lying: Vec<Bather> = (s.m.bathers.iter())
        .filter(|one| one.act == Act::Bask)
        .copied()
        .collect();
    for one in lying {
        towel(s, &one);
    }
}

fn towel(s: &mut Site, one: &Bather) {
    for (tone, quad) in bathing::towel(one) {
        face(s.m.part(tone), &quad, Vec3::Y);
    }
}
