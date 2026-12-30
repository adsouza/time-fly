//! Edmonton's High Level Bridge of 1913: the Canadian Pacific's black steel trestle, 777 m from bank
//! to bank, with the railway and the streetcars on its top deck and the road and the footways through
//! the trusses below. Local `+x` runs from the south bank to the north; heights are above the river.
//!
//! The lengths of the spans, the decks' heights and the four concrete river piers are the city's
//! (<https://www.edmonton.ca/documents/HighLevelBridgeFactSheet.pdf>) and Wikipedia's
//! (<https://en.wikipedia.org/wiki/High_Level_Bridge_(Edmonton)>); the order of the spans on the
//! south slope is fitted to its length. The road leaves the trusses 62 m short of the rails' ends, on
//! the line OpenStreetMap maps.
use super::*;

const STEEL: Colour = [52, 54, 58];
const ASPHALT: Colour = [92, 92, 92];
const CONCRETE: Colour = [178, 172, 160];
const TIMBER: Colour = [108, 92, 76];

const HALF: f32 = 388.5;
/// The rails' height: 156 feet over the water.
const RAIL: f32 = 47.5;
/// The road's, 20 feet under the rails.
const ROAD: f32 = 41.4;
/// The four river piers, under three spans of 288 feet.
const PIERS: [f32; 4] = [-87., 0.8, 88.6, 176.4];
/// How far out the road keeps under the rails, between the trusses. Past it the rails run on over
/// girders, and the road comes out from under them on the lines of [`SOUTH`] and [`NORTH`].
const ROAD_HALF: f32 = 326.;
/// The bent that carries the girders between the trusses and each bank.
const OUTER_BENT: f32 = 364.;
/// The road's line `(x, z)` from the trusses to the street on each bank, as surveyed: one way out
/// to the south, and the two arms of 109 Street coming in from the north.
const SOUTH: [[f32; 2]; 7] = [
    [-326., 0.],
    [-333., 1.],
    [-341., 3.7],
    [-348.5, 7.1],
    [-363.7, 14.7],
    [-372.5, 18.2],
    [-386., 21.4],
];
const NORTH: [[[f32; 2]; 7]; 2] = [
    [
        [326., 0.],
        [330.6, 0.7],
        [336.9, 3.2],
        [355.5, 12.9],
        [361.5, 15.2],
        [368., 16.6],
        [380., 16.2],
    ],
    [
        [326., 0.],
        [332.8, -1.5],
        [341.1, -5.],
        [359.1, -17.4],
        [365.5, -20.4],
        [373.2, -22.5],
        [384., -23.8],
    ],
];
const SPAN: f32 = 29.3;
const TOWER: f32 = 14.3;

pub(super) fn bridge(s: &mut Site, ends: Option<[f32; 2]>) {
    // The road never comes up into the deck above it.
    let ends = ends.unwrap_or([RAIL - 3.6; 2]).map(|y| y.min(RAIL - 3.6));
    decks(s, ends);
    for x in PIERS {
        pier(s, x);
    }
    for w in PIERS.windows(2) {
        truss(s, [w[0], w[1]], 32.2, 8);
    }
    let mut x = PIERS[0];
    while x > -ROAD_HALF + SPAN {
        truss(s, [x - SPAN, x], 37., 4);
        x -= SPAN;
        if x - TOWER > -ROAD_HALF {
            tower(s, [x - TOWER, x]);
            x -= TOWER;
        }
    }
    truss(s, [-ROAD_HALF, x], 38.6, 2);
    let mut x = PIERS[3];
    for _ in 0..2 {
        truss(s, [x, x + SPAN], 37., 4);
        tower(s, [x + SPAN, x + SPAN + TOWER]);
        x += SPAN + TOWER;
    }
    let mid = 0.5 * (x + ROAD_HALF);
    truss(s, [x, mid], 36., 5);
    bent(s, mid);
    truss(s, [mid, ROAD_HALF], 36., 5);
    for side in [-1., 1.] {
        for x in [ROAD_HALF, OUTER_BENT] {
            bent(s, side * x);
        }
        for z in [-3.2, 3.2] {
            let long = HALF - ROAD_HALF;
            s.block(
                STEEL,
                [side * (HALF - 0.5 * long), z, long, 0.5],
                RAIL - 2.2,
                RAIL - 0.9,
            );
        }
        s.block(
            CONCRETE,
            [side * (HALF - 1.5), 0., 3., 12.6],
            20.,
            RAIL - 0.9,
        );
    }
}

/// The rails' deck, and the road between its two footways under it.
fn decks(s: &mut Site, ends: [f32; 2]) {
    s.block(STEEL, [0., 0., 2. * HALF, 11.9], RAIL - 0.9, RAIL - 0.3);
    s.block(TIMBER, [0., 0., 2. * HALF, 6.4], RAIL - 0.3, RAIL - 0.05);
    if s.near() {
        for z in [-5.8, 5.8] {
            s.rod(
                STEEL,
                Vec3::new(-HALF, RAIL + 0.9, z),
                Vec3::new(HALF, RAIL + 0.9, z),
                0.07,
            );
        }
    }
    let n = s.steps(24, 12, 4);
    s.roadway(ASPHALT, [7.2, 0.7], n, |t| {
        Vec3::new(ROAD_HALF * (2. * t - 1.), ROAD, 0.)
    });
    for z in [-4.9, 4.9] {
        s.roadway(TIMBER, [2.2, 0.7], n, |t| {
            Vec3::new(ROAD_HALF * (2. * t - 1.), ROAD + 0.16, z)
        });
    }
    // The north arms part, so each keeps only its outer footway.
    ramp(s, &SOUTH, ends[0], &[-4.9, 4.9]);
    ramp(s, &NORTH[0], ends[1], &[4.9]);
    ramp(s, &NORTH[1], ends[1], &[-4.9]);
}

/// The road along `line` from under the rails to a street at height `end`, with a footway at each
/// of `walks` to its side.
fn ramp(s: &mut Site, line: &[[f32; 2]; 7], end: f32, walks: &[f32]) {
    let n = s.steps(12, 6, 6);
    let at = |t: f32| {
        let u = t * (line.len() - 1) as f32;
        let k = (u as usize).min(line.len() - 2);
        let [a, b] = [Vec2::from(line[k]), Vec2::from(line[k + 1])];
        (a.lerp(b, u - k as f32), b - a)
    };
    let height = |t: f32| ROAD + (end - ROAD) * t;
    s.roadway(ASPHALT, [7.2, 0.7], n, |t| {
        let p = at(t).0;
        Vec3::new(p.x, height(t), p.y)
    });
    let out = line[0][0].signum();
    for &walk in walks {
        s.roadway(TIMBER, [2.2, 0.7], n, |t| {
            let (p, along) = at(t);
            let p = p + along.normalize().perp() * out * walk;
            Vec3::new(p.x, height(t) + 0.16, p.y)
        });
    }
}

/// A river pier: a pair of concrete shafts on a boat-shaped foot, with steel above.
fn pier(s: &mut Site, x: f32) {
    s.taper(CONCRETE, [x, 0., 8., 24.], -8., 5., [6.4, 20.]);
    for z in [-6.5, 6.5] {
        s.taper(CONCRETE, [x, z, 5., 6.4], 5., 22., [3.4, 4.4]);
    }
    s.block(CONCRETE, [x, 0., 2.6, 12.], 17., 20.);
    leg_pair(s, x, 22., RAIL - 0.9);
}

/// Two raked legs, braced across, from `lo` to the deck.
fn leg_pair(s: &mut Site, x: f32, lo: f32, hi: f32) {
    let foot = |side: f32, y: f32| {
        let t = (y - lo) / (hi - lo);
        Vec3::new(x, y, side * (6.8 - 1.2 * t))
    };
    for side in [-1., 1.] {
        s.beam(STEEL, foot(side, lo), foot(side, hi), 0.55);
    }
    let n = s.steps(3, 2, 1);
    for i in 0..n {
        // Nothing crosses the road.
        let at = |k: usize| lo + (ROAD - 1.4 - lo).max(0.) * k as f32 / n as f32;
        s.rod(STEEL, foot(-1., at(i)), foot(1., at(i + 1)), 0.22);
        s.rod(STEEL, foot(1., at(i)), foot(-1., at(i + 1)), 0.22);
        s.beam(STEEL, foot(-1., at(i + 1)), foot(1., at(i + 1)), 0.24);
    }
}

/// How far up the valley side stands under `x`, less a little for its footing.
fn slope(x: f32) -> f32 {
    let foot = if x < 0. { 225. } else { 175. };
    let t = ((x.abs() - foot) / (HALF - foot)).clamp(0., 1.);
    (34. * t * t - 3.).max(-3.)
}

/// One steel bent on its concrete footings.
fn bent(s: &mut Site, x: f32) {
    let lo = slope(x);
    for z in [-6.8, 6.8] {
        s.block(CONCRETE, [x, z, 2.4, 2.4], lo - 6., lo + 2.4);
    }
    leg_pair(s, x, lo + 2.4, RAIL - 0.9);
}

/// A trestle tower: two bents, braced along the bridge.
fn tower(s: &mut Site, [a, b]: [f32; 2]) {
    bent(s, a);
    bent(s, b);
    truss(s, [a, b], 38.6, 1);
    if !s.near() {
        return;
    }
    let lo = slope(a).max(slope(b)) + 2.6;
    for z in [-6.2, 6.2] {
        let n = s.steps(3, 2, 1);
        for i in 0..n {
            let at = |k: usize| lo + (38.4 - lo) * k as f32 / n as f32;
            for (p, q) in [(a, b), (b, a)] {
                s.rod(
                    STEEL,
                    Vec3::new(p, at(i), z),
                    Vec3::new(q, at(i + 1), z),
                    0.2,
                );
            }
            s.rod(
                STEEL,
                Vec3::new(a, at(i + 1), z),
                Vec3::new(b, at(i + 1), z),
                0.24,
            );
        }
    }
}

/// The two trusses of a span, from under the rails down to `foot`, in `panels` of posts and ties.
fn truss(s: &mut Site, [a, b]: [f32; 2], foot: f32, panels: usize) {
    let top = RAIL - 1.;
    let n = s.steps(panels, panels, panels.div_ceil(2));
    for z in [-6.3, 6.3] {
        let at = |k: usize, y: f32| Vec3::new(a + (b - a) * k as f32 / n as f32, y, z);
        s.beam(STEEL, at(0, top), at(n, top), 0.4);
        s.beam(STEEL, at(0, foot), at(n, foot), 0.4);
        for k in 0..=n {
            s.beam(STEEL, at(k, foot), at(k, top), 0.26);
        }
        for k in 0..n {
            // A Pratt truss: the ties fall toward the middle of the span.
            let (p, q) = if 2 * k < n { (k, k + 1) } else { (k + 1, k) };
            s.beam(STEEL, at(p, top), at(q, foot), 0.2);
        }
    }
    if s.near() {
        for k in 0..=n {
            let x = a + (b - a) * k as f32 / n as f32;
            s.block(STEEL, [x, 0., 0.45, 12.6], ROAD - 1.4, ROAD - 0.7);
            s.block(STEEL, [x, 0., 0.35, 12.6], foot, foot + 0.4);
        }
    }
}
