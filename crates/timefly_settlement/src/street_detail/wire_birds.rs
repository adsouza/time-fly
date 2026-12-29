//! The pigeons and crows on the wires ([`Piece::Wire`]): which wires a flock sits on, and where
//! on them each bird does. The country and the year say which birds there are
//! ([`timefly_core::settlement::city::wire_birds`]); how often they sit and how close together is general
//! knowledge: pigeons side by side with a gap here and there, crows well apart, house crows
//! nearer each other.

use bevy_math::{DVec2, Vec3, Vec3Swizzles};
use timefly_core::settlement::city::wire_birds::{WireBird, WireBirds};

use super::Piece;
use super::generic::{WIRE_RADIUS_M, hash_at, wire_point};

/// How many (0 to 1) of the wires have a flock on them: with three to a span, one span in four.
const TAKEN_SHARE: f64 = 0.1;
/// How far (m) from its poles a wire is left free.
const POLE_CLEAR_M: f32 = 1.2;
/// Of ten birds in a flock, how many face the same way.
const FACING_ALIKE: f64 = 0.8;

const SALT_TAKEN: u32 = 0xB12D_0001;
const SALT_BIRD: u32 = 0xB12D_0002;
const SALT_COUNT: u32 = 0xB12D_0003;
const SALT_START: u32 = 0xB12D_0004;
const SALT_FACING: u32 = 0xB12D_0005;
/// Each bird of a flock takes a few of the salts from here on.
const SALT_EACH: u32 = 0xB12D_1000;

/// A bird on a wire.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Perched {
    pub bird: WireBird,
    /// Where its toes are, on the wire's top (region-local, m).
    pub at: Vec3,
    /// The way it faces: its model's +X turned by this about Y.
    pub yaw: f32,
    /// A number (0 to 1) of its own: its plumage, its size and when it stirs.
    pub own: f32,
    /// Whether it is its flock's first, the one that calls.
    pub leads: bool,
}

/// A flock's fewest and most birds, and the least and the most room (m) from one to the next.
struct Flock {
    birds: [usize; 2],
    room_m: [f32; 2],
}

fn flock(bird: WireBird) -> Flock {
    let (birds, room_m) = match bird {
        WireBird::Pigeon => ([3, 10], [0.17, 0.42]),
        WireBird::HouseCrow => ([2, 6], [0.28, 0.95]),
        WireBird::Crow | WireBird::HoodedCrow | WireBird::PiedCrow => ([1, 3], [0.6, 2.6]),
    };
    Flock { birds, room_m }
}

/// The birds on the wires among `pieces`, the same each time.
pub fn perch(pieces: &[Piece], birds: WireBirds) -> Vec<Perched> {
    let mut out = Vec::new();
    for piece in pieces {
        if let Piece::Wire { a, b, sag } = piece {
            settle(&mut out, (*a, *b, *sag), birds);
        }
    }
    out
}

/// Seats a flock on the wire from `a` to `b`, if one has taken it.
fn settle(out: &mut Vec<Perched>, (a, b, sag): (Vec3, Vec3, f32), birds: WireBirds) {
    // A span's wires hang within a metre of each other: tell them apart by the centimetre.
    let key = ((a + b) * 0.5).as_dvec3();
    let key = DVec2::new(key.x + key.y, key.z - key.y) * 100.0;
    if hash_at(key, SALT_TAKEN) >= TAKEN_SHARE {
        return;
    }
    let bird = match birds.crow {
        Some(crow) if hash_at(key, SALT_BIRD) < birds.crow_share => crow,
        _ => WireBird::Pigeon,
    };
    let len = a.distance(b);
    let free = len - 2.0 * POLE_CLEAR_M;
    if free <= 0.0 {
        return;
    }
    let Flock { birds, room_m } = flock(bird);
    let spare = (birds[1] - birds[0] + 1) as f64;
    let count = birds[0] + (hash_at(key, SALT_COUNT) * spare) as usize;
    let along = (b - a).xz().normalize_or_zero();
    // Model +X to the wire's right, or its left.
    let across = (-along.x).atan2(-along.y);
    let side = if hash_at(key, SALT_FACING) < 0.5 {
        0.0
    } else {
        std::f32::consts::PI
    };
    let mut at_m = POLE_CLEAR_M + free * 0.75 * hash_at(key, SALT_START) as f32;
    for i in 0..count {
        let own = |k: u32| hash_at(key, SALT_EACH + 4 * i as u32 + k);
        if i > 0 {
            // Squared, so most sit close and a few leave a gap.
            let room = own(0) as f32;
            at_m += room_m[0] + (room_m[1] - room_m[0]) * room * room;
        }
        if at_m > len - POLE_CLEAR_M {
            break;
        }
        let turned = if own(1) < FACING_ALIKE {
            0.0
        } else {
            std::f32::consts::PI
        };
        out.push(Perched {
            bird,
            at: wire_point(a, b, sag, at_m / len) + Vec3::Y * WIRE_RADIUS_M,
            yaw: across + side + turned + 0.5 * (own(2) as f32 - 0.5),
            own: own(3) as f32,
            leads: i == 0,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INDIA: WireBirds = WireBirds {
        crow: Some(WireBird::HouseCrow),
        crow_share: 0.65,
    };

    /// A town's worth of spans, three wires to each, running every way.
    fn wires() -> Vec<Piece> {
        let mut out = Vec::new();
        for i in 0..900 {
            let at = Vec3::new((i % 30) as f32 * 41.3, 8.4, (i / 30) as f32 * 38.7);
            let (s, c) = (i as f32 * 0.7).sin_cos();
            for (side, drop) in [(-0.72, 0.0), (0.72, 0.0), (0.35, 0.83)] {
                let a = at + Vec3::new(-s * side, -drop, c * side);
                let b = a + Vec3::new(c * 30.0, 1.0, s * 30.0);
                out.push(Piece::Wire { a, b, sag: 0.5 });
            }
        }
        out
    }

    /// The wires each bird of `out` sits on, as indices into `wires`.
    fn wire_under(bird: &Perched, wires: &[Piece]) -> Option<(Vec3, Vec3)> {
        wires.iter().find_map(|w| {
            let Piece::Wire { a, b, sag } = w else {
                return None;
            };
            let t = (bird.at - *a).xz().dot((*b - *a).xz()) / (*b - *a).xz().length_squared();
            if !(0.0..=1.0).contains(&t) {
                return None;
            }
            let on = wire_point(*a, *b, *sag, t) + Vec3::Y * WIRE_RADIUS_M;
            (on.distance(bird.at) < 0.002).then_some((*a, *b))
        })
    }

    #[test]
    fn every_bird_stands_on_the_drawn_wire_and_faces_across_it() {
        let wires = wires();
        let birds = perch(&wires, INDIA);
        assert!(birds.len() > 200, "{}", birds.len());
        for bird in &birds {
            let (a, b) = wire_under(bird, &wires).expect("a wire under its toes");
            assert!(bird.at.distance(a).min(bird.at.distance(b)) > POLE_CLEAR_M - 0.1);
            let facing = Vec3::new(bird.yaw.cos(), 0.0, -bird.yaw.sin());
            let along = facing.dot((b - a).normalize()).abs();
            assert!(along < 0.3, "faces along the wire: {along}");
        }
    }

    #[test]
    fn some_wires_have_a_flock_and_most_have_none() {
        let wires = wires();
        let flocks = perch(&wires, INDIA).iter().filter(|b| b.leads).count() as f64;
        let share = flocks / wires.len() as f64;
        assert!((0.08..0.12).contains(&share), "{share}");
    }

    #[test]
    fn birds_leave_each_other_room() {
        let birds = perch(&wires(), INDIA);
        for pair in birds.windows(2).filter(|p| !p[1].leads) {
            let room = pair[0].at.distance(pair[1].at);
            let [least, most] = flock(pair[0].bird).room_m;
            assert_eq!(pair[0].bird, pair[1].bird);
            assert!((least - 0.01..most + 0.05).contains(&room), "{room}");
        }
    }

    #[test]
    fn the_crows_are_the_places_and_pigeons_sit_everywhere() {
        let wires = wires();
        let leaders = |birds| {
            let all = perch(&wires, birds);
            let crows = all.iter().filter(|b| b.leads && b.bird != WireBird::Pigeon);
            let share = crows.count() as f64 / all.iter().filter(|b| b.leads).count() as f64;
            (all, share)
        };
        let (birds, share) = leaders(INDIA);
        assert!((0.55..0.75).contains(&share), "{share}");
        assert!(
            birds
                .iter()
                .all(|b| matches!(b.bird, WireBird::Pigeon | WireBird::HouseCrow))
        );
        let (_, share) = leaders(WireBirds {
            crow: None,
            crow_share: 0.0,
        });
        assert_eq!(share, 0.0);
        assert_eq!(birds, perch(&wires, INDIA));
    }

    #[test]
    fn a_wire_too_short_for_birds_has_none() {
        let short: Vec<Piece> = (0..500)
            .map(|i| Piece::Wire {
                a: Vec3::new(i as f32 * 9.0, 8.0, 0.0),
                b: Vec3::new(i as f32 * 9.0 + 2.0, 8.0, 0.0),
                sag: 0.25,
            })
            .collect();
        assert!(perch(&short, INDIA).is_empty());
    }
}
