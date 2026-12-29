//! The stock of room layouts: ways of cutting a storey up into rooms, each for floors of a
//! range of sizes. A layout is laid along the longer side of its floor and turned end for end
//! by the home's seed.

use bevy_math::Vec2;

use crate::facade::{Rect, pcg};

/// What a room is for.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Role {
    /// The only room there is, or a hall where everything is done.
    One,
    Living,
    Kitchen,
    Bed,
    Hall,
    Store,
    Study,
    Bath,
    /// A saloon's one room ([`crate::saloon`]), which no layout has.
    Saloon,
    /// A shop open to the street ([`crate::market`]), which no layout has either.
    Shop,
}

/// A floor cut in two, and in two again, down to its rooms.
#[derive(Copy, Clone, Debug)]
enum Cut {
    Room(Role),
    /// Cut across its length at a share of it.
    Across(f32, &'static [Cut; 2]),
    /// Cut along its length at a share of its breadth.
    Along(f32, &'static [Cut; 2]),
}

/// Which homes a layout is for.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A house's ground floor, before rooms had one use each, or since.
    Old,
    New,
    /// The floors over it.
    Up,
    /// A flat.
    Flat,
}

/// A layout, and the least and greatest length and breadth (m) of the floors it is for.
struct Layout {
    kinds: &'static [Kind],
    least: [f32; 2],
    most: [f32; 2],
    cut: Cut,
}

use Cut::{Across, Along, Room as R};
use Kind::{Flat, New, Old, Up};
use Role::*;

const BIG: [f32; 2] = [60.0, 60.0];

static STOCK: [Layout; 21] = [
    // One room.
    Layout {
        kinds: &[Old],
        least: [0.0, 0.0],
        most: [9.0, 6.5],
        cut: R(One),
    },
    Layout {
        kinds: &[New, Flat],
        least: [0.0, 0.0],
        most: [6.4, 5.0],
        cut: R(One),
    },
    Layout {
        kinds: &[Up],
        least: [0.0, 0.0],
        most: [5.6, 5.0],
        cut: R(Bed),
    },
    // A room and a chamber.
    Layout {
        kinds: &[Old],
        least: [5.2, 2.8],
        most: [9.5, 6.0],
        cut: Across(0.6, &[R(One), R(Bed)]),
    },
    Layout {
        kinds: &[Old],
        least: [5.4, 2.8],
        most: [9.5, 6.0],
        cut: Across(0.63, &[R(One), R(Store)]),
    },
    // Three in a row: the byre or barn, the hall, and the chamber.
    Layout {
        kinds: &[Old],
        least: [8.4, 2.8],
        most: [26.0, 7.5],
        cut: Across(0.3, &[R(Store), Across(0.62, &[R(One), R(Bed)])]),
    },
    Layout {
        kinds: &[Old],
        least: [9.6, 2.8],
        most: [30.0, 8.0],
        cut: Across(
            0.5,
            &[
                Across(0.46, &[R(Kitchen), R(Living)]),
                Across(0.5, &[R(Bed), R(Store)]),
            ],
        ),
    },
    // Two rooms deep.
    Layout {
        kinds: &[Old],
        least: [6.4, 5.2],
        most: BIG,
        cut: Across(
            0.58,
            &[
                Along(0.56, &[R(Living), R(Kitchen)]),
                Along(0.5, &[R(Bed), R(Store)]),
            ],
        ),
    },
    Layout {
        kinds: &[Old],
        least: [7.0, 5.0],
        most: BIG,
        cut: Along(
            0.57,
            &[
                Across(0.62, &[R(Living), R(Bed)]),
                Across(0.45, &[R(Kitchen), R(Store)]),
            ],
        ),
    },
    // A passage from front to back, or along one side.
    Layout {
        kinds: &[New],
        least: [6.6, 4.4],
        most: [18.0, 8.6],
        cut: Along(0.3, &[R(Hall), Across(0.54, &[R(Living), R(Kitchen)])]),
    },
    Layout {
        kinds: &[New],
        least: [8.2, 6.0],
        most: BIG,
        cut: Across(
            0.42,
            &[
                Along(0.52, &[R(Living), R(Study)]),
                Across(0.3, &[R(Hall), Along(0.55, &[R(Kitchen), R(Living)])]),
            ],
        ),
    },
    Layout {
        kinds: &[New],
        least: [6.4, 5.2],
        most: BIG,
        cut: Across(
            0.55,
            &[
                Along(0.58, &[R(Living), R(Kitchen)]),
                Along(0.46, &[R(Hall), R(Study)]),
            ],
        ),
    },
    // Two rooms end to end.
    Layout {
        kinds: &[New],
        least: [5.6, 2.8],
        most: [13.0, 5.4],
        cut: Across(0.56, &[R(Living), R(Kitchen)]),
    },
    // Upstairs.
    Layout {
        kinds: &[Up],
        least: [5.2, 2.6],
        most: [10.5, 5.6],
        cut: Across(0.55, &[R(Bed), R(Bed)]),
    },
    Layout {
        kinds: &[Up],
        least: [7.6, 3.6],
        most: [22.0, 6.6],
        cut: Across(0.4, &[R(Bed), Across(0.36, &[R(Hall), R(Bed)])]),
    },
    Layout {
        kinds: &[Up],
        least: [7.0, 5.4],
        most: BIG,
        cut: Across(
            0.4,
            &[
                Along(0.5, &[R(Bed), R(Bed)]),
                Across(0.34, &[R(Hall), Along(0.56, &[R(Bed), R(Bath)])]),
            ],
        ),
    },
    Layout {
        kinds: &[Up],
        least: [6.6, 4.6],
        most: BIG,
        cut: Along(0.32, &[R(Hall), Across(0.52, &[R(Bed), R(Bed)])]),
    },
    // Flats.
    Layout {
        kinds: &[Flat],
        least: [5.6, 4.2],
        most: [9.0, 8.0],
        cut: Across(
            0.58,
            &[
                Along(0.62, &[R(Living), R(Kitchen)]),
                Along(0.66, &[R(Bed), R(Bath)]),
            ],
        ),
    },
    Layout {
        kinds: &[Flat],
        least: [7.6, 5.4],
        most: BIG,
        cut: Along(
            0.55,
            &[
                Across(0.6, &[R(Living), R(Kitchen)]),
                Across(0.4, &[R(Bed), Across(0.38, &[R(Bath), R(Bed)])]),
            ],
        ),
    },
    Layout {
        kinds: &[Flat],
        least: [7.0, 3.0],
        most: [16.0, 5.6],
        cut: Across(0.42, &[R(Living), Across(0.4, &[R(Kitchen), R(Bed)])]),
    },
    Layout {
        kinds: &[Flat],
        least: [8.0, 6.0],
        most: BIG,
        cut: Across(
            0.36,
            &[
                Along(0.55, &[R(Bed), R(Study)]),
                Across(0.62, &[R(Living), Along(0.6, &[R(Kitchen), R(Bath)])]),
            ],
        ),
    },
];

/// The narrowest a room comes out (m).
const LEAST_ROOM_M: f32 = 1.7;

fn lay(cut: &Cut, floor: Rect, long_x: bool, flip: [bool; 2], out: &mut Vec<(Role, Rect)>) {
    let (share, parts, x) = match cut {
        R(role) => return out.push((*role, floor)),
        Across(share, parts) => (*share, parts, long_x),
        Along(share, parts) => (*share, parts, !long_x),
    };
    let flipped = flip[usize::from(!x)];
    let share = if flipped { 1.0 - share } else { share };
    let size = floor.size();
    let (mut first, mut second) = (floor, floor);
    if x {
        first.hi.x = floor.lo.x + share * size.x;
        second.lo.x = first.hi.x;
    } else {
        first.hi.y = floor.lo.y + share * size.y;
        second.lo.y = first.hi.y;
    }
    if flipped {
        std::mem::swap(&mut first, &mut second);
    }
    lay(&parts[0], first, long_x, flip, out);
    lay(&parts[1], second, long_x, flip, out);
}

/// Whether the outline `r` of a room on a floor of `rooms` has a wall on the street, which is to
/// the front.
fn on_street(rooms: &[(Role, Rect)], r: &Rect) -> bool {
    let front = rooms.iter().map(|r| r.1.hi.y).fold(f32::MIN, f32::max);
    r.hi.y > front - 0.2
}

/// Turns the floor round, front to back, where that takes a bathroom off the street.
fn bath_to_the_back(floor: Rect, rooms: &mut [(Role, Rect)]) {
    let street = |rooms: &[(Role, Rect)]| {
        let mut baths = rooms.iter().filter(|r| r.0 == Bath);
        baths.any(|r| on_street(rooms, &r.1))
    };
    if !street(rooms) {
        return;
    }
    let about = floor.lo.y + floor.hi.y;
    let turn = |rooms: &mut [(Role, Rect)]| {
        for (_, r) in rooms {
            (r.lo.y, r.hi.y) = (about - r.hi.y, about - r.lo.y);
        }
    };
    turn(rooms);
    if street(rooms) {
        turn(rooms);
    }
}

/// Every way of laying `floor` out for a home of `kind`, the one its `seed` picks first: the
/// rooms with their outlines, wall to wall.
pub fn layouts(floor: Rect, kind: Kind, seed: u32) -> Vec<Vec<(Role, Rect)>> {
    let size = floor.size();
    let long_x = size.x >= size.y;
    let (long, short) = (size.max_element(), size.min_element());
    let flip = [seed & 1 == 0, seed & 2 == 0];
    let fits = |l: &&Layout| {
        l.kinds.contains(&kind)
            && long >= l.least[0]
            && short >= l.least[1]
            && long <= l.most[0]
            && short <= l.most[1]
    };
    let mut found: Vec<_> = STOCK
        .iter()
        .filter(fits)
        .map(|l| {
            let mut rooms = Vec::new();
            lay(&l.cut, floor, long_x, flip, &mut rooms);
            bath_to_the_back(floor, &mut rooms);
            rooms
        })
        .filter(|rooms| {
            let narrow = |r: &(Role, Rect)| r.1.size().min_element() < LEAST_ROOM_M;
            rooms.len() == 1 || !rooms.iter().any(narrow)
        })
        .collect();
    if found.is_empty() {
        let role = if kind == Up { Bed } else { One };
        return vec![vec![(role, floor)]];
    }
    let first = pcg(seed) as usize % found.len();
    found.rotate_left(first);
    found
}

/// The rooms round an open court: the wings `outer` less `court`, cut into rooms along them.
pub fn round_court(outer: Rect, court: Rect, up: bool, seed: u32) -> Vec<(Role, Rect)> {
    let wings = [
        Rect::new(outer.lo, [outer.hi.x, court.lo.y]),
        Rect::new([outer.lo.x, court.hi.y], outer.hi),
        Rect::new([outer.lo.x, court.lo.y], [court.lo.x, court.hi.y]),
        Rect::new([court.hi.x, court.lo.y], [outer.hi.x, court.hi.y]),
    ];
    let ground = [Living, Kitchen, Store, Bed, Living, Bed, Store];
    let upper = [Bed, Living, Bed, Store];
    let turn = pcg(seed ^ 0x2f0b_4a97) as usize;
    let mut out = Vec::new();
    for wing in wings {
        let size = wing.size();
        let along = if size.x >= size.y { Vec2::X } else { Vec2::Y };
        let rooms = (size.max_element() / 5.2).ceil().max(1.0);
        for k in 0..rooms as u32 {
            let k0 = k as f32 / rooms;
            let role = if up {
                upper[(turn + out.len()) % upper.len()]
            } else {
                ground[(turn + out.len()) % ground.len()]
            };
            let lo = wing.lo + size * along * k0;
            let hi = wing.hi - size * along * (1.0 - (k0 + 1.0 / rooms));
            out.push((role, Rect::new(lo, hi)));
        }
    }
    out
}

/// The size (m) of a bathroom: along its fittings and across it, at least and as built.
const BATH_LEAST_M: f32 = 1.8;
const BATH_M: f32 = 2.3;

/// A bathroom walled off from one of a home's rooms.
#[derive(Clone, Copy)]
struct WalledOff {
    /// How well it lies: below 0 on the street.
    score: f32,
    floor: usize,
    room: usize,
    bath: Rect,
    /// What the room keeps.
    rest: Rect,
}

/// The best place for one on `floors`, clear of the stairs as `off_stairs` has it.
fn walled_off(
    floors: &[Vec<(Role, Rect)>],
    off_stairs: impl Fn(&Rect) -> bool,
) -> Option<WalledOff> {
    let mut best: Option<WalledOff> = None;
    for (f, floor) in floors.iter().enumerate() {
        for (n, (role, room)) in floor.iter().enumerate() {
            let size = room.size();
            let of = match role {
                Store | Study => 40.0,
                Hall => 15.0,
                Bed | Kitchen => 8.0,
                _ => 0.0,
            };
            let long_x = size.x >= size.y;
            for (along, end) in [
                (Vec2::X, false),
                (Vec2::X, true),
                (Vec2::Y, false),
                (Vec2::Y, true),
            ] {
                let (long, short) = (size.dot(along), size.dot(Vec2::ONE - along));
                let deep = (long * 0.42).min(BATH_M);
                if deep < BATH_LEAST_M || short < BATH_LEAST_M {
                    continue;
                }
                let (mut bath, mut rest) = (*room, *room);
                if end {
                    bath.lo += along * (long - deep);
                    rest.hi -= along * deep;
                } else {
                    bath.hi -= along * (long - deep);
                    rest.lo += along * deep;
                }
                if !off_stairs(&bath) {
                    continue;
                }
                let mut score = 1.0 + of + size.element_product().min(40.0);
                score += if end { 0.5 } else { 0.0 };
                // A room is cut across its length unless that leaves the bathroom on the street.
                score *= if (along == Vec2::X) == long_x {
                    1.0
                } else {
                    0.3
                };
                score -= if on_street(floor, &bath) { 1000.0 } else { 0.0 };
                if best.is_none_or(|b| score > b.score) {
                    best = Some(WalledOff {
                        score,
                        floor: f,
                        room: n,
                        bath,
                        rest,
                    });
                }
            }
        }
    }
    best
}

/// Makes one of the rooms on `floors` a bathroom, or walls one off from another: a small back
/// room for choice, clear of the `stairs`, and one on the street only where there is no other.
/// Whether there was room for one.
pub fn with_bath(floors: &mut [Vec<(Role, Rect)>], stairs: Option<Rect>) -> bool {
    if floors.iter().flatten().any(|r| r.0 == Bath) {
        return true;
    }
    let off_stairs = |r: &Rect| stairs.is_none_or(|s| !s.meets(&r.grown(0.1)));
    let small = |(role, r): &(Role, Rect)| {
        matches!(role, Store | Study) && r.size().element_product() < 11.0 && off_stairs(r)
    };
    let walled = walled_off(floors, off_stairs);
    let quiet = walled.is_some_and(|w| w.score > 0.0);
    for street in [false, true] {
        for floor in &mut *floors {
            let fits = |r: &(Role, Rect)| small(r) && on_street(floor, &r.1) == street;
            if let Some(n) = floor.iter().position(fits)
                && !(street && quiet)
            {
                floor[n].0 = Bath;
                return true;
            }
        }
    }
    let Some(WalledOff {
        floor: f,
        room: n,
        bath,
        rest,
        ..
    }) = walled
    else {
        return false;
    };
    floors[f][n].1 = rest;
    let size = bath.size();
    // A long strip has a cupboard or a wardrobe at its other end.
    if size.max_element() > 2.0 * BATH_M {
        let along = if size.x >= size.y { Vec2::X } else { Vec2::Y };
        let part = along * (size.max_element() - BATH_M - 0.4);
        floors[f].push((Store, Rect::new(bath.lo + along * (BATH_M + 0.4), bath.hi)));
        floors[f].push((Bath, Rect::new(bath.lo, bath.hi - part)));
    } else {
        floors[f].push((Bath, bath));
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_floor_is_laid_out_whole_in_rooms_wide_enough() {
        for kind in [Old, New, Up, Flat] {
            for (w, d) in [
                (3.0, 3.0),
                (5.0, 9.0),
                (8.0, 6.0),
                (12.0, 7.0),
                (18.0, 14.0),
                (25.0, 5.0),
            ] {
                let floor = Rect::new([-w / 2.0, -d / 2.0], [w / 2.0, d / 2.0]);
                for seed in 0..16 {
                    for rooms in layouts(floor, kind, seed) {
                        let area: f32 = rooms.iter().map(|r| r.1.size().element_product()).sum();
                        assert!((area - w * d).abs() < 1e-2, "{kind:?} {w}×{d}: {rooms:?}");
                        assert!(
                            rooms
                                .iter()
                                .all(|r| r.1.size().min_element() >= LEAST_ROOM_M),
                            "{kind:?} {w}×{d}: {rooms:?}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn homes_of_one_size_differ() {
        let floor = Rect::new([-4.5, -3.2], [4.5, 3.2]);
        let firsts: std::collections::BTreeSet<String> = (0..64)
            .map(|seed| format!("{:?}", layouts(floor, New, seed)[0]))
            .collect();
        assert!(firsts.len() >= 6, "{}", firsts.len());
    }

    #[test]
    fn a_bathroom_fits_in_all_but_the_smallest_homes() {
        for (w, d) in [
            (4.4, 3.0),
            (5.0, 9.0),
            (8.0, 6.0),
            (12.0, 7.0),
            (18.0, 14.0),
        ] {
            let floor = Rect::new([-w / 2.0, -d / 2.0], [w / 2.0, d / 2.0]);
            for kind in [New, Old, Flat] {
                for rooms in layouts(floor, kind, 5) {
                    let mut floors = vec![rooms];
                    assert!(with_bath(&mut floors, None), "{w}×{d}");
                    let area: f32 = floors[0].iter().map(|r| r.1.size().element_product()).sum();
                    assert!((area - w * d).abs() < 1e-2);
                    let bath = floors[0].iter().find(|r| r.0 == Bath).unwrap().1;
                    assert!(bath.size().min_element() >= 1.7, "{w}×{d}: {bath:?}");
                    // It is off the street wherever a room can be cut in two from front to back.
                    let street = on_street(&floors[0], &bath);
                    assert!(!street || d < 4.3, "{kind:?} {w}×{d}: {floors:?}");
                }
            }
        }
    }

    #[test]
    fn a_court_has_rooms_all_round() {
        let rooms = round_court(
            Rect::new([-7.0, -7.0], [7.0, 7.0]),
            Rect::new([-2.8, -2.8], [2.8, 2.8]),
            false,
            3,
        );
        let area: f32 = rooms.iter().map(|r| r.1.size().element_product()).sum();
        assert!((area - (196.0 - 31.36)).abs() < 1e-2);
    }
}
