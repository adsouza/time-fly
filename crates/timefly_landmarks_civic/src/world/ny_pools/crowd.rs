//! Who is at a pool on a summer's day: swimmers in a third of the lanes, people in the rest of the
//! water, on its edge and on their towels, and lifeguards on their chairs.
use super::basins::{Basin, Fill, bed, level};
use super::*;
use crate::geometry::bathers::{Act, Bather, Fashion, Kind};
use crate::geometry::people::roll;
use timefly_landmarks_kit::bathing::{Bath, REACH_M, Spot, Water, round_the_edge, seed, someone};
use timefly_landmarks_kit::parts::within;

/// How many people a deck's towels and one basin's edges have room for.
const TOWELS: usize = 14;
const EDGES: usize = 9;
/// How high a lifeguard's seat is over the deck (m).
const SEAT_M: f32 = 1.95;
/// A towel's length and breadth (m).
const TOWEL_M: [f32; 2] = [1.95, 0.85];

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
    let mut left = TOWELS;
    let clear = |p: Vec2| {
        let dry = |ring: &Vec<Vec2>| (0..8).all(|k| !within(ring, p + 1.9 * radial(k, 8)));
        on_deck(p) && rings.iter().all(dry)
    };
    for Spot { p, along, inward } in round_the_edge(pool, 5.) {
        let r = |salt| roll(seed(p), salt);
        if left == 0 || r(321) > 0.42 {
            continue;
        }
        let p = p - (3.2 + 2.2 * r(322)) * inward;
        let way = inward.rotate(Vec2::from_angle(0.5 * (r(323) - 0.5)));
        for beside in [0., 1.25].into_iter().take(1 + usize::from(r(324) < 0.6)) {
            let p = p + beside * along;
            if clear(p) {
                left = left.saturating_sub(1);
                add(s, p, DECK_M + 0.02, way, (Act::Bask, Kind::Basker));
            }
        }
    }
}

/// Swimmers in the first third of `n` lanes, which run along `x`, or along `z` if they go
/// `across`: whoever was there makes way.
pub(super) fn laps(s: &mut Site, [x0, x1, z0, z1]: [f32; 4], n: usize, across: bool) {
    let taken = (n / 3).max(2);
    let share = taken as f32 / n as f32;
    let (long, way) = if across {
        (z1 - z0, Vec2::Y)
    } else {
        (x1 - x0, Vec2::X)
    };
    let far = if across {
        [x0 + share * (x1 - x0), z1]
    } else {
        [x1, z0 + share * (z1 - z0)]
    };
    s.m.bathers.retain(|one| {
        let lane = |v: f32, [a, b]: [f32; 2]| v > a - REACH_M && v < b + REACH_M;
        !(one.act.swims() && lane(one.at.x, [x0, far[0]]) && lane(one.at.z, [z0, far[1]]))
    });
    for i in 0..taken {
        let u = (i as f32 + 0.5) / n as f32;
        let p = if across {
            Vec2::new(x0 + (x1 - x0) * u, 0.5 * (z0 + z1))
        } else {
            Vec2::new(0.5 * (x0 + x1), z0 + (z1 - z0) * u)
        };
        let own = roll(seed(p), 331);
        for k in 0..if long > 40. { 2 } else { 1 } {
            let act = Act::Laps {
                long: long - 2.8,
                start: (own + 0.4 * k as f32).fract(),
            };
            let kind = Kind::Swimmer;
            add(s, p, level(Fill::Water), way, (act, kind));
            if let Some(one) = s.m.bathers.last_mut() {
                one.seed += k;
            }
        }
    }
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
    let tones: [Colour; 6] = [
        [214, 78, 70],
        [66, 132, 190],
        [240, 196, 84],
        [98, 168, 116],
        [226, 132, 164],
        [240, 236, 224],
    ];
    let pick = |salt| (roll(one.seed, salt) * 5.99) as usize;
    let (first, second) = (pick(341), pick(342));
    let second = if first == second { 5 - first } else { second };
    let turn = Quat::from_rotation_y(one.yaw);
    let [long, broad] = TOWEL_M;
    const STRIPES: usize = 6;
    for k in 0..STRIPES {
        let x = |k: usize| long * (k as f32 / STRIPES as f32 - 0.5);
        let corners = [(k, -0.5), (k + 1, -0.5), (k + 1, 0.5), (k, 0.5)];
        let quad = corners.map(|(k, z)| one.at + turn * Vec3::new(x(k), 0., z * broad));
        face(s.m.part(tones[[first, second][k % 2]]), &quad, Vec3::Y);
    }
}
