//! USS Constellation (1854), the last warship that the Navy built to sail and nothing else, at
//! Pier 1 with her bowsprit over the promenade.
//!
//! Local `+x` runs east, 2.8° south of it, and `+z` out into the harbour. Heights are over the
//! water. The pier and the berth are from the orthophoto of 2023; the spars are estimates.
use super::*;
use crate::world::intrepid::hulls::{Station, hull};

const COPPER_SHEATH: Colour = [104, 84, 66];
const TAR: Colour = [34, 35, 38];
const BAND: Colour = [232, 229, 216];
const DECK: Colour = [186, 160, 120];
const SPAR: Colour = [176, 128, 76];
const ROPE: Colour = [70, 62, 54];

/// Where her middle lies, and the heights of her gun band's edges and her rail amidships.
const BERTH: [f32; 2] = [-12., 3.4];
const PORT_SILL: f32 = 2.5;
const PORT_HEAD: f32 = 4.;
const RAIL: f32 = 6.2;
const PIER_TOP: f32 = 1.9;

pub(super) fn draw(s: &mut Site) -> Option<()> {
    // Until 1994 she wore a frigate's second row of gunports, to look like the ship of 1797.
    let frigate = match s.phase? {
        "frigate" => true,
        "restored" => false,
        _ => return None,
    };
    // Her own frame has the bow toward `+x`.
    s.set_down(BERTH, -std::f32::consts::FRAC_PI_2, |s| {
        body(s, frigate);
        rig(s);
    });
    pier(s);
    Some(())
}

/// Her lines at `x` (m from amidships): half her width at the water, at the ports and at the
/// rail, and how far the sheer lifts her there.
fn lines(x: f32) -> ([f32; 3], f32) {
    let t = x / 30.5;
    let bow = (1. - t.max(0.).powi(3)).max(0.);
    let stern = (1. - 0.45 * (-t).max(0.).powi(4)).max(0.);
    let water = 6.05 * bow * (1. - 0.9 * (-t).max(0.).powi(6));
    let ports = 6.4 * bow.powf(0.85) * stern;
    let rail = 6.1 * bow.powf(0.7) * stern;
    let sheer = if t > 0. { 1.5 * t * t } else { 1.1 * t * t };
    ([water.max(0.12), ports.max(0.2), rail.max(0.3)], sheer)
}

fn body(s: &mut Site, frigate: bool) {
    let n = s.steps(22, 12, 6);
    let stations: Vec<_> = (0..=n)
        .map(|i| {
            let x = -30.5 + 61. * i as f32 / n as f32;
            let ([water, ports, rail], sheer) = lines(x);
            let keel = if x < 27. { -3.8 } else { -1.6 };
            Station(
                x,
                [
                    [keel, water * 0.25],
                    [0.3, water],
                    [PORT_SILL + sheer, ports],
                    [PORT_HEAD + sheer, ports],
                    [RAIL + sheer, rail],
                ],
            )
        })
        .collect();
    hull(s, 0., &stations, &[COPPER_SHEATH, TAR, BAND, TAR], DECK);
    if !s.near() {
        return;
    }
    // Ten ports a side on the gun deck, their lids and muzzles.
    let rows: &[(f32, usize)] = if frigate {
        &[(PORT_SILL, 11), (4.6, 9)]
    } else {
        &[(PORT_SILL, 10)]
    };
    for &(sill, ports) in rows {
        for i in 0..ports {
            let x = 40. * (i as f32 / (ports - 1) as f32 - 0.5) - 1.5;
            let ([_, wide, rail], sheer) = lines(x);
            for side in [-1., 1.] {
                let z = side
                    * (if sill > PORT_SILL {
                        rail.max(wide)
                    } else {
                        wide
                    } + 0.05);
                let y = sill + sheer + 0.3;
                let port = [(-0.55, y), (0.55, y), (0.55, y + 0.95), (-0.55, y + 0.95)];
                face(
                    s.m.part(DARK),
                    &port.map(|(u, y)| Vec3::new(x + u, y, z)),
                    Vec3::Z * side,
                );
                if s.full() {
                    let muzzle = Vec3::new(x, y + 0.5, z);
                    s.rod(TAR, muzzle, muzzle + Vec3::Z * side * 0.7, 0.17);
                }
            }
        }
    }
    // Her stern windows, a white band across the round of it.
    let ([_, wide, _], lift) = lines(-30.5);
    s.block(BAND, [-30.55, 0., 0.3, wide * 1.7], 3. + lift, 4.4 + lift);
    for z in [-2.4, -1.2, 0., 1.2, 2.4] {
        s.block(DARK, [-30.75, z, 0.1, 0.8], 3.2 + lift, 4.2 + lift);
    }
    // Bulwarks stand above the spar deck, with hatches, boats and the wheel between them.
    let deck = RAIL + 0.02;
    for (x, l, w, h) in [
        (-19., 4., 2.6, 1.1),
        (-8., 5., 3., 0.8),
        (4., 7., 3.2, 0.8),
        (17., 3., 2.4, 0.9),
    ] {
        s.block(SPAR, [x, 0., l, w], deck, deck + h + 0.4);
    }
    for side in [-1., 1.] {
        for (i, w) in stations.windows(2).enumerate() {
            let [a, b] = [&w[0], &w[1]];
            if i == 0 || i + 2 > n {
                continue;
            }
            let [p, q] = [a, b].map(|k| Vec3::new(k.0, k.1[4][0] + 0.5, side * (k.1[4][1] - 0.15)));
            s.beam(TAR, p, q, 0.22);
        }
        // Whaleboats in their davits.
        let ([_, wide, _], _) = lines(-12.);
        let boat = [-12., side * (wide + 0.9), 7.4, 1.6];
        s.taper(
            BAND,
            [boat[0], boat[1], 5., 0.7],
            deck,
            deck + 0.9,
            [boat[2], boat[3]],
        );
    }
}

/// Three masts: where each stands, its head, its half thickness, and its yards as heights and
/// half lengths.
struct Mast {
    x: f32,
    head: f32,
    thick: f32,
    yards: [(f32, f32); 4],
}
const MASTS: [Mast; 3] = [
    Mast {
        x: 17.5,
        head: 45.,
        thick: 0.42,
        yards: [(17.5, 12.), (27., 9.4), (35.5, 6.4), (41., 4.2)],
    },
    Mast {
        x: -1.5,
        head: 50.,
        thick: 0.46,
        yards: [(19., 13.), (30., 10.2), (39.5, 6.8), (45.5, 4.4)],
    },
    Mast {
        x: -18.,
        head: 39.,
        thick: 0.34,
        yards: [(16.5, 9.), (24.5, 7.2), (31.5, 4.8), (35.8, 3.2)],
    },
];

fn rig(s: &mut Site) {
    let bowsprit = [
        Vec3::new(27., RAIL + 1., 0.),
        Vec3::new(45.5, RAIL + 8.4, 0.),
    ];
    s.beam(TAR, bowsprit[0], bowsprit[1], 0.34);
    for mast in &MASTS {
        let foot = Vec3::new(mast.x, RAIL - 0.4, 0.);
        let up = |t: f32| Vec3::new(mast.x, foot.y + (mast.head - foot.y) * t, 0.);
        s.beam(BAND, foot, up(0.42), mast.thick);
        s.beam(SPAR, up(0.36), up(0.75), mast.thick * 0.66);
        s.beam(SPAR, up(0.7), up(1.), mast.thick * 0.42);
        for (i, &(y, half)) in mast.yards.iter().enumerate() {
            if i > 1 && !s.near() {
                continue;
            }
            let r = 0.24 - 0.045 * i as f32;
            let at = |z: f32| Vec3::new(mast.x + mast.thick + 0.2, y, z);
            s.beam(TAR, at(-half), at(half), r);
            // The sail is furled along the top of its yard.
            if s.near() {
                let bunt = |z: f32| at(z) + Vec3::Y * (r + 0.16);
                s.rod(BAND, bunt(-half * 0.86), bunt(half * 0.86), 0.2);
            }
        }
        if !s.near() {
            continue;
        }
        // The top, and the shrouds that hold the mast to her sides.
        s.block(TAR, [mast.x, 0., 2.8, 4.2], up(0.36).y, up(0.36).y + 0.25);
        let ([_, _, wide], _) = lines(mast.x);
        let ropes = s.steps(6, 3, 0);
        for side in [-1., 1.] {
            for i in 0..ropes {
                let aft = 0.6 + 4.2 * i as f32 / ropes as f32;
                let rail = Vec3::new(mast.x - aft, RAIL + 0.6, side * wide);
                s.rod(ROPE, rail, up(0.38) + Vec3::Z * side * 0.5, 0.045);
                if i % 2 == 0 {
                    s.rod(ROPE, rail - Vec3::X, up(0.73), 0.04);
                }
            }
            if s.full() {
                for k in 1..9 {
                    let t = k as f32 / 9.;
                    let along = |aft: f32| {
                        Vec3::new(mast.x - aft, RAIL + 0.6, side * wide)
                            .lerp(up(0.38) + Vec3::Z * side * 0.5, t)
                    };
                    s.rod(ROPE, along(0.6), along(4.1), 0.03);
                }
            }
        }
    }
    if !s.near() {
        return;
    }
    // Stays run forward from each mast to the next, and from the foremast to the bowsprit.
    let head = |i: usize, t: f32| {
        let m = &MASTS[i];
        Vec3::new(m.x, RAIL + (m.head - RAIL) * t, 0.)
    };
    for (a, b) in [
        (head(0, 0.4), bowsprit[0].lerp(bowsprit[1], 0.35)),
        (head(0, 0.74), bowsprit[0].lerp(bowsprit[1], 0.75)),
        (head(0, 0.97), bowsprit[1]),
        (head(1, 0.4), head(0, 0.02)),
        (head(1, 0.74), head(0, 0.38)),
        (head(1, 0.97), head(0, 0.74)),
        (head(2, 0.4), head(1, 0.02)),
        (head(2, 0.74), head(1, 0.36)),
        (head(2, 0.97), head(1, 0.7)),
        (bowsprit[1], Vec3::new(30., 1.2, 0.)),
    ] {
        s.rod(ROPE, a, b, 0.05);
    }
    let gaff = [Vec3::new(-18.4, 14.5, 0.), Vec3::new(-29.5, 19.5, 0.)];
    s.beam(TAR, gaff[0], gaff[1], 0.18);
    s.beam(
        TAR,
        Vec3::new(-18.4, 9.4, 0.),
        Vec3::new(-33., 10., 0.),
        0.22,
    );
}

fn pier(s: &mut Site) {
    let deck = [9.7, 1.2, 31.6, 78.];
    s.block(PAVED, deck, PIER_TOP - 1., PIER_TOP);
    if s.full() {
        s.founded = true;
        for i in 0..3 {
            for j in 0..10 {
                let p = [-4.5 + 14.2 * i as f32, -35. + 8. * j as f32];
                s.block(DARK, [p[0], p[1], 0.7, 0.7], -4., PIER_TOP - 1.);
            }
        }
        s.founded = false;
    }
    // The ship's ticket hall and museum, and the gangways to her side.
    s.block(MARBLE, [6.2, 0.4, 10., 37.], PIER_TOP, PIER_TOP + 4.6);
    s.taper(
        SLATE,
        [6.2, 0.4, 12., 39.],
        PIER_TOP + 4.6,
        PIER_TOP + 6.4,
        [3., 30.],
    );
    s.block(MARBLE, [3.6, -25.4, 9., 11.], PIER_TOP, PIER_TOP + 3.8);
    if s.near() {
        s.block(GLASS, [6.2, 0.4, 10.2, 34.], PIER_TOP + 1., PIER_TOP + 3.2);
        for z in [-13., 14.] {
            let [ashore, aboard] = [
                Vec3::new(1.4, PIER_TOP + 4.4, z),
                Vec3::new(-6.4, RAIL + 0.6, z),
            ];
            s.beam(METAL, ashore, aboard, 0.5);
        }
    }
}
