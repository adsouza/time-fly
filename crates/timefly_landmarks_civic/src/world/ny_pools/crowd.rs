//! Who is at a pool on a summer's day: swimmers in a third of the lanes, people in the rest of the
//! water, on its edge and on their towels, and lifeguards on their chairs.
use super::basins::{Basin, Fill, bed, level};
use super::*;
use crate::geometry::bathers::{Act, Bather, Kind};
use crate::geometry::people::roll;
use timefly_landmarks_kit::parts::within;

/// The water is shared out in squares this large (m), so that nobody swims into anybody.
const CELL_M: f32 = 5.6;
/// How far from the middle of theirs people get (m).
const REACH_M: f32 = 2.5;
/// How many people a deck's towels and one basin's edges have room for.
const TOWELS: usize = 14;
const EDGES: usize = 9;
/// How high a lifeguard's seat is over the deck (m).
const SEAT_M: f32 = 1.95;
/// A towel's length and breadth (m).
const TOWEL_M: [f32; 2] = [1.95, 0.85];

/// The number that whoever is at `p` picks who they are by.
fn seed(p: Vec2) -> u64 {
    let part = |v: f32| u64::from((v * 16.).round() as i32 as u32);
    part(p.x) << 32 | part(p.y)
}

/// How someone who faces along `way` is turned.
fn facing(way: Vec2) -> f32 {
    (-way.y).atan2(way.x)
}

fn add(s: &mut Site, p: Vec2, y: f32, way: Vec2, (act, kind): (Act, Kind)) {
    s.m.bathers.push(Bather {
        at: point(p, y),
        yaw: facing(way),
        act,
        kind,
        seed: seed(p),
    });
}

/// Everyone in the `basins` and on the deck round them, whose outlines are `rings`.
pub(super) fn gather(s: &mut Site, deck: [f32; 4], basins: &[Basin], rings: &[Vec<Vec2>]) {
    for (basin, ring) in basins.iter().zip(rings) {
        // How many of its squares have people in them.
        let groups = match basin.1 {
            Fill::Water => 19.,
            Fill::Deep => 6.,
            Fill::Wading => 8.,
            _ => continue,
        };
        mill(s, basin.1, ring, groups);
        perch(s, basin.1, ring);
        if basin.1 == Fill::Water {
            lounge(s, deck, ring, rings);
        }
    }
}

/// People here and there in a basin.
fn mill(s: &mut Site, what: Fill, ring: &[Vec2], groups: f32) {
    let (lo, hi) = (ring.iter()).fold((Vec2::MAX, Vec2::MIN), |(lo, hi), p| {
        (lo.min(*p), hi.max(*p))
    });
    let count = ((hi - lo) / CELL_M).floor().max(Vec2::ONE);
    let cell = (hi - lo) / count;
    let mut free = Vec::new();
    for i in 0..count.x as usize {
        for k in 0..count.y as usize {
            let p = lo + cell * Vec2::new(i as f32 + 0.5, k as f32 + 0.5);
            if (0..8).all(|a| within(ring, p + REACH_M * radial(a, 8))) {
                free.push(p);
            }
        }
    }
    let share = (groups / free.len() as f32).min(0.7);
    for p in free {
        if roll(seed(p), 301) < share {
            group(s, what, p);
        }
    }
}

/// One to three people about `p` in a basin.
fn group(s: &mut Site, what: Fill, p: Vec2) {
    let r = |salt| roll(seed(p), salt);
    let y = level(what);
    let deep = y - bed(what);
    let way = Vec2::from_angle(TAU * r(302));
    let alone = |s: &mut Site, act| add(s, p, y, way, (act, Kind::Adult));
    let kind = r(303);
    let round = Act::Round {
        radius: 1.3 + 0.7 * r(304),
    };
    match what {
        Fill::Deep if kind < 0.35 => alone(s, round),
        Fill::Deep if kind < 0.5 => alone(s, Act::Float),
        Fill::Deep => {
            for side in [-0.9, 0.9] {
                add(s, p + side * way, y, -side * way, (Act::Tread, Kind::Adult));
            }
        }
        Fill::Water if kind < 0.28 => alone(s, round),
        Fill::Water if kind < 0.4 => alone(s, Act::Float),
        // Two children throw water at each other.
        _ if kind < 0.68 => {
            for side in [-0.95, 0.95] {
                let who = (Act::Splash { deep }, Kind::Child);
                add(s, p + side * way, y, -side * way, who);
            }
        }
        _ => {
            let n = 2 + usize::from(r(305) < 0.5);
            for k in 0..n {
                let from = radial(k, n).rotate(way) * 0.85;
                let small = k > 0 && (what == Fill::Wading || r(306 + k as u64) < 0.4);
                let who = if small { Kind::Child } else { Kind::Adult };
                add(s, p + from, y, -from, (Act::Stand { deep }, who));
            }
        }
    }
}

/// People on a basin's edge with their feet in the water.
fn perch(s: &mut Site, what: Fill, ring: &[Vec2]) {
    let y = level(what);
    let high = DECK_M + 0.08 - y;
    let mid = ring.iter().copied().sum::<Vec2>() / ring.len() as f32;
    let mut left = EDGES;
    for (&a, &b) in ring.iter().zip(ring.iter().cycle().skip(1)) {
        let along = (b - a).normalize_or_zero();
        let mut inward = along.perp();
        if !within(ring, a.midpoint(b) + 0.1 * inward) {
            inward = -inward;
        }
        let spots = ((a.distance(b) - 2.) / 6.5).max(0.) as usize;
        for k in 0..spots {
            let p = a.lerp(b, (k as f32 + 0.5) / spots as f32);
            if left == 0 || roll(seed(p), 311) > 0.32 {
                continue;
            }
            left -= 1;
            let child = roll(seed(p), 312) < 0.4;
            let kind = if child { Kind::Child } else { Kind::Adult };
            add(s, p, y, inward, (Act::Sit { high }, kind));
            // Often with a friend.
            if roll(seed(p), 313) < 0.5 && p.distance(mid) > 1. {
                let beside = p + 0.75 * along;
                add(s, beside, y, inward, (Act::Sit { high }, kind));
            }
        }
    }
}

/// People on towels a few metres from the main pool, their feet toward it.
fn lounge(s: &mut Site, [x0, x1, z0, z1]: [f32; 4], pool: &[Vec2], rings: &[Vec<Vec2>]) {
    let mut left = TOWELS;
    let clear = |p: Vec2| {
        let on_deck = (x0 + 2.5..x1 - 2.5).contains(&p.x) && (z0 + 2.5..z1 - 2.5).contains(&p.y);
        let dry = |ring: &Vec<Vec2>| (0..8).all(|k| !within(ring, p + 1.9 * radial(k, 8)));
        on_deck && rings.iter().all(dry)
    };
    for (&a, &b) in pool.iter().zip(pool.iter().cycle().skip(1)) {
        let along = (b - a).normalize_or_zero();
        let mut out = along.perp();
        if within(pool, a.midpoint(b) + 0.1 * out) {
            out = -out;
        }
        let spots = (a.distance(b) / 5.) as usize;
        for k in 0..spots {
            let p = a.lerp(b, (k as f32 + 0.5) / spots as f32);
            let r = |salt| roll(seed(p), salt);
            if left == 0 || r(321) > 0.42 {
                continue;
            }
            let p = p + (3.2 + 2.2 * r(322)) * out;
            let way = (-out).rotate(Vec2::from_angle(0.5 * (r(323) - 0.5)));
            for beside in [0., 1.25].into_iter().take(1 + usize::from(r(324) < 0.6)) {
                let p = p + beside * along;
                if clear(p) {
                    left = left.saturating_sub(1);
                    add(s, p, DECK_M + 0.02, way, (Act::Bask, Kind::Basker));
                }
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
