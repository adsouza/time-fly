//! A container ship at its berth: a long hull with a raked bow, and one house for the crew and
//! the bridge, set well aft.

use timefly_core::transport::docks::{ABREAST_M, BAY_M, BIG, Berth, TALL_M, mix};
use timefly_geom::lettering;

use super::{BLACK, GLASS, HOUSE, Paints, Rgb};
use crate::prelude::*;

/// The colours of hulls over the water, and of every hull under it.
const HULLS: [Rgb; 5] = [
    [28, 44, 74],
    [30, 86, 62],
    [128, 34, 34],
    [70, 126, 158],
    [40, 42, 46],
];
const BOTTOM: Rgb = [132, 42, 34];
/// The line that every cargo ship sails for, a made-up company (Tony, 2026-12-29).
const LINE: &str = "TIJARA TIDES";
const HATCH: Rgb = [112, 66, 50];
/// How deep it lies in the water, and how high the red shows over it (m).
const DRAFT_M: f32 = 9.0;
const BOOT_M: f32 = 1.2;

/// The bays (counted from the ship's middle, forward) that the house and the funnel take.
fn house(berth: &Berth) -> [i32; 2] {
    if berth.class == BIG {
        [-4, -5]
    } else {
        [-5, -6]
    }
}

/// Half the deck's breadth `at` of the way from the middle (-1, the stern, to 1, the bow), as a
/// share of the beam's half.
fn breadth(at: f32) -> f32 {
    let bow = ((at - 0.62) / 0.38).clamp(0.0, 1.0);
    let stern = ((-0.86 - at) / 0.14).clamp(0.0, 1.0);
    (1.0 - bow * bow) * (1.0 - 0.12 * stern) + 0.03 * bow
}

/// How many containers stand abreast in bay `bay`: fewer where the bow narrows, none where the
/// house is or past the ends.
pub fn abreast(berth: &Berth, bay: i32) -> u32 {
    if house(berth).contains(&bay) {
        return 0;
    }
    let half = berth.class.length / 2.0;
    let ends = [-0.5, 0.5].map(|e| (bay as f32 + e) * BAY_M / half);
    if ends[0] < -0.93 || ends[1] > 0.93 {
        return 0;
    }
    let wide = breadth(ends[0]).min(breadth(ends[1])) * berth.class.beam;
    // An even number, to keep it in the middle.
    ((wide / ABREAST_M) as u32 / 2 * 2).min(berth.class.rows)
}

/// The bays that hold containers.
pub fn bays(berth: &Berth) -> impl Iterator<Item = i32> + '_ {
    let most = (berth.class.length / 2.0 / BAY_M) as i32;
    (-most..=most).filter(|&bay| abreast(berth, bay) > 0)
}

pub(super) fn hull(m: &mut Paints, berth: &Berth) {
    let class = berth.class;
    let (half, beam, z) = (class.length / 2.0, class.beam / 2.0, berth.ship_z());
    let colour = HULLS[mix(berth.seed ^ 0x51) as usize % HULLS.len()];
    let deck = class.hatch - 1.8;
    // Each station's points down one side: the rail, the red's edge, and the bottom.
    let station = |at: f32| {
        let wide = breadth(at) * beam;
        let bow = ((at - 0.5) / 0.5).clamp(0.0, 1.0);
        let rise = 4.5 * ((at - 0.88) / 0.03).clamp(0.0, 1.0);
        // The bow leans out over the water, and the hull is finer under it.
        let x = |lean: f32| at * half - lean * bow * bow;
        let fine = 1.0 - 0.55 * bow;
        [
            (x(0.0), deck + rise, wide),
            (x(7.0), BOOT_M, (wide * fine).max(0.25)),
            (x(8.5), -DRAFT_M, (wide * fine * 0.8).max(0.2)),
        ]
    };
    let stops = [
        -1.0, -0.93, -0.86, -0.5, 0.0, 0.5, 0.62, 0.7, 0.78, 0.86, 0.88, 0.91, 0.96, 1.0,
    ]
    .map(station);
    let spot = |(x, y, w): (f32, f32, f32), side: f32| Vec3::new(x, y, z + side * w);
    for pair in stops.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        for (k, paint) in [(0, colour), (1, BOTTOM)] {
            for side in [-1.0, 1.0f32] {
                let corners = [a[k], b[k], b[k + 1], a[k + 1]].map(|p| spot(p, side));
                face(m, paint, corners, side > 0.0);
            }
        }
        let across = [
            spot(a[0], -1.0),
            spot(b[0], -1.0),
            spot(b[0], 1.0),
            spot(a[0], 1.0),
        ];
        face(m, HATCH, across, true);
    }
    // The flat stern.
    let stern = stops[0];
    for (k, paint) in [(0, colour), (1, BOTTOM)] {
        let corners = [(k, -1.0), (k, 1.0), (k + 1, 1.0), (k + 1, -1.0)];
        face(
            m,
            paint,
            corners.map(|(k, side)| spot(stern[k], side)),
            false,
        );
    }
    for bay in bays(berth) {
        let wide = abreast(berth, bay) as f32 * ABREAST_M;
        let x = bay as f32 * BAY_M;
        m.span(
            HATCH,
            [x - 6.3, deck, z - wide / 2.0],
            [x + 6.3, class.hatch, z + wide / 2.0],
        );
    }
    name(m, berth, deck);
    superstructure(m, berth, deck);
    // The foremast.
    let foot = Vec3::new(half * 0.93, deck + 4.0, z);
    m.bar(HOUSE, foot, foot + Vec3::Y * 11.0, 0.3);
}

/// The line's name down both sides, amidships, where they are flat.
fn name(m: &mut Paints, berth: &Berth, deck: f32) {
    let class = berth.class;
    let long = lettering::length(LINE);
    let tall = (0.62 * (deck - BOOT_M)).min(0.6 * class.length / long);
    let foot = BOOT_M + (deck - BOOT_M - tall) / 2.0;
    let letters = lettering::pieces(LINE);
    for side in [-1.0, 1.0f32] {
        let z = berth.ship_z() + side * (class.beam / 2.0 + 0.06);
        // To the right for one who reads it from the water or the quay.
        let at = |p: Vec2| {
            let x = side * (p.x - long / 2.0) * tall - 0.06 * class.length;
            Vec3::new(x, foot + p.y * tall, z)
        };
        for corners in &letters {
            face(m, HOUSE, corners.map(at), false);
        }
    }
}

/// The top of the house over the water, so that the bridge sees over the containers (m).
fn bridge_m(berth: &Berth) -> f32 {
    berth.class.hatch + berth.class.tiers as f32 * TALL_M + 8.0
}

fn superstructure(m: &mut Paints, berth: &Berth, deck: f32) {
    let [front, back] = house(berth).map(|bay| bay as f32 * BAY_M);
    let (z, beam) = (berth.ship_z(), berth.class.beam);
    let top = bridge_m(berth);
    let wide = beam * 0.36;
    m.span(
        HOUSE,
        [front - 6.0, deck, z - wide],
        [front + 5.0, top - 3.0, z + wide],
    );
    // The bridge reaches out to both sides, with a dark band of windows.
    let wing = beam * 0.49;
    m.span(
        HOUSE,
        [front - 1.0, top - 3.0, z - wing],
        [front + 5.6, top, z + wing],
    );
    m.span(
        GLASS,
        [front + 5.5, top - 1.9, z - wing + 0.4],
        [front + 5.7, top - 0.8, z + wing - 0.4],
    );
    let floors = ((top - 3.0 - deck) / 2.9) as i32;
    for floor in 0..floors {
        let y = deck + 1.2 + floor as f32 * 2.9;
        for k in 0..9 {
            let at = z + (k as f32 - 4.0) * wide * 0.22;
            m.block(GLASS, [front + 5.0, y + 0.6, at], [0.1, 0.8, 0.7]);
            m.block(GLASS, [front - 6.0, y + 0.6, at], [0.1, 0.8, 0.7]);
        }
    }
    let mast = Vec3::new(front, top, z);
    m.bar(HOUSE, mast, mast + Vec3::Y * 8.0, 0.35);
    m.block(HOUSE, [front, top + 5.0, z], [0.4, 0.4, 6.0]);
    let hull = HULLS[mix(berth.seed ^ 0x51) as usize % HULLS.len()];
    m.span(
        HOUSE,
        [back - 3.0, deck, z - 7.0],
        [back + 5.5, top - 14.0, z + 7.0],
    );
    m.span(
        hull,
        [back - 2.4, top - 14.0, z - 3.6],
        [back + 3.4, top - 3.0, z + 3.6],
    );
    m.span(
        BLACK,
        [back - 1.6, top - 3.0, z - 2.0],
        [back + 1.6, top - 1.6, z + 2.0],
    );
}

/// A flat face through four corners, clockwise from outside unless `turned`.
fn face(m: &mut Paints, colour: Rgb, corners: [Vec3; 4], turned: bool) {
    let triangles = if turned {
        [[0, 2, 1], [0, 3, 2]]
    } else {
        [[0, 1, 2], [0, 2, 3]]
    };
    m.of(colour).add(&corners, &triangles);
}

/// What a fly bumps into: the hull with its containers, and the house.
pub(super) fn solids(berth: &Berth) -> [(Vec3, Vec3); 3] {
    let class = berth.class;
    let (half, z, wide) = (class.length / 2.0, berth.ship_z(), class.beam / 2.0);
    let low = class.hatch + class.tiers as f32 * TALL_M - 2.0 * TALL_M;
    let front = house(berth)[0] as f32 * BAY_M;
    let top = bridge_m(berth);
    [
        (
            Vec3::new(-half * 0.17, low / 2.0 - 3.0, z),
            Vec3::new(half * 0.8, low / 2.0 + 3.0, wide),
        ),
        (
            Vec3::new(half * 0.8, class.hatch / 2.0, z),
            Vec3::new(half * 0.17, class.hatch / 2.0, wide * 0.45),
        ),
        (
            Vec3::new(front, top / 2.0, z),
            Vec3::new(6.0, top / 2.0, wide * 0.8),
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::super::tests::berth;
    use super::*;
    use timefly_core::transport::docks::SMALL;

    #[test]
    fn every_crane_has_a_full_bay_under_it() {
        for class in [SMALL, BIG] {
            let b = berth(class);
            for x in b.cranes() {
                let bay = x / BAY_M;
                assert!((bay - bay.round()).abs() < 1e-3);
                assert_eq!(abreast(&b, bay.round() as i32), class.rows);
            }
            assert!(bays(&b).count() >= 9);
        }
    }

    #[test]
    fn the_lines_name_is_on_both_sides() {
        for class in [SMALL, BIG] {
            let b = berth(class);
            let mut m = Paints::default();
            name(&mut m, &b, class.hatch - 1.8);
            for side in [-1.0, 1.0f32] {
                let faces = m.0.iter().flat_map(|(_, b)| b.faces());
                let outward = faces.filter(|[a, b, c]| (*b - *a).cross(*c - *a).z * side > 0.0);
                let xs = outward.flatten().map(|p| {
                    assert!((p.z - b.ship_z()) * side > class.beam / 2.0);
                    p.x
                });
                let (from, to) = xs.fold((f32::MAX, f32::MIN), |(a, b), x| (a.min(x), b.max(x)));
                assert!(to - from > 0.15 * class.length);
                assert!(from > -0.43 * class.length && to < 0.25 * class.length);
            }
        }
    }

    #[test]
    fn a_ship_keeps_inside_its_beam_and_length() {
        for class in [SMALL, BIG] {
            let b = berth(class);
            let mut m = Paints::default();
            hull(&mut m, &b);
            for p in m.0.iter().flat_map(|(_, b)| b.positions()) {
                assert!(p.x.abs() <= class.length / 2.0 + 0.1, "{p}");
                assert!((p.z - b.ship_z()).abs() <= class.beam / 2.0 + 0.1, "{p}");
                assert!(p.z > 1.4, "{p} is in the fenders");
            }
        }
    }
}
