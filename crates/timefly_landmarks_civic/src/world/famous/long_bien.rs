//! Long Biên Bridge at Hanoi: Daydé and Pillé's steel cantilevers of 1902, 1,682 m over both
//! arms of the Red River and the island between, with the railway through the middle and a road
//! hung on each side. Local `+x` runs from the city, west-south-west, to Gia Lâm; heights are
//! above the river.
use super::*;

const PALE_STONE: Colour = [196, 190, 174];
const RUST: Colour = [122, 92, 78];
const ASPHALT: Colour = [92, 92, 92];

/// Half the steel's length: nineteen spans, 1,682 m.
const HALF: f32 = 841.;
/// The approaches' far ends: the track goes on level over a stone viaduct while the roads
/// come down beside it.
const END: f32 = 929.;
/// The deck, high enough to clear the summer floods.
const DECK: f32 = 12.;
/// The river piers on the Gia Lâm side; the city side mirrors them. Anchor spans of 75 m
/// alternate with 106 m spans, as the trusses' arms and hung middles pair off, which puts a
/// pier in place of every one the bombing's stopgap girders stand between today
/// (OpenStreetMap maps those).
const PIERS: [f32; 9] = [53.1, 128.1, 234.3, 309.3, 415.5, 490.5, 596.7, 671.7, 777.9];
/// The spans American bombs brought down between 1967 and 1972 lie between these piers.
const FELL: [f32; 2] = [53.1, 671.7];
/// The stopgap girders' extra piers, one or two to a lost span.
const STOPGAPS: [f32; 11] = [
    74., 98., 176., 255., 280., 362., 429., 467., 537., 568., 615.,
];

/// The bridge, whole, or as patched after the bombing: plain girders on new piers where the
/// trusses fell.
pub(super) fn long_bien(s: &mut Site, ends: Option<[f32; 2]>) {
    let patched = s.phase == Some("damaged");
    decks(s);
    approaches(s, ends.unwrap_or([5.; 2]));
    let feet: Vec<f32> = [-HALF]
        .into_iter()
        .chain(PIERS.iter().rev().map(|x| -x))
        .chain(PIERS)
        .chain([HALF])
        .collect();
    for &x in &feet[1..feet.len() - 1] {
        pier(s, x);
    }
    for span in feet.windows(2) {
        let [a, b] = [span[0], span[1]];
        if patched && a >= FELL[0] && b <= FELL[1] {
            girders(s, a, b);
        } else {
            trusses(s, a, b);
        }
    }
    if patched {
        for x in STOPGAPS {
            s.block(PALE_STONE, [x, 0., 2.6, 9.], -6., DECK - 2.4);
        }
    }
}

/// The railway's deck through the middle and the roads and footways outside the trusses.
fn decks(s: &mut Site) {
    let len = 2. * HALF;
    s.block(RUST, [0., 0., len, 5.], DECK - 0.7, DECK);
    for z in [-4.9, 4.9] {
        s.block(ASPHALT, [0., z, len, 3.6], DECK - 0.5, DECK - 0.05);
        if s.near() {
            s.block(PALE_STONE, [0., z * 1.37, len, 0.25], DECK - 0.1, DECK + 1.);
        }
    }
}

/// The stone viaduct that carries the track on from each abutment, and the roads' ramps down
/// to the streets at `ends` (m).
fn approaches(s: &mut Site, ends: [f32; 2]) {
    for (side, end) in [(-1., ends[0]), (1., ends[1])] {
        let mid = side * 0.5 * (HALF + END);
        s.block(
            PALE_STONE,
            [side * (HALF + 3.), 0., 8., 14.],
            -6.,
            DECK - 0.7,
        );
        s.block(PALE_STONE, [mid, 0., END - HALF, 5.4], DECK - 1.9, DECK);
        for i in 1..7 {
            let x = side * (HALF + 13. * i as f32);
            s.block(PALE_STONE, [x, 0., 3., 5.], -4., DECK - 1.9);
        }
        for z in [-4.9, 4.9] {
            s.roadway(ASPHALT, [3.6, 0.6], 6, |t| {
                let x = side * (HALF + (END - HALF) * t);
                Vec3::new(x, DECK - 0.05 + (end + 0.1 - DECK) * t, z)
            });
        }
    }
}

/// A stone pier with rounded cutwaters.
fn pier(s: &mut Site, x: f32) {
    let top = DECK - 0.9;
    s.taper(PALE_STONE, [x, 0., 6.4, 12.], -6., top, [4.4, 10.4]);
    for z in [-5.6, 5.6] {
        s.turn(
            PALE_STONE,
            [x, z],
            &[(3.2, -6.), (2.2, top - 1.), (2.6, top - 0.8), (2.6, top)],
        );
    }
}

/// Plain girders over a lost span.
fn girders(s: &mut Site, a: f32, b: f32) {
    for z in [-2.8, 2.8] {
        s.block(RUST, [0.5 * (a + b), z, b - a, 0.5], DECK - 2.4, DECK + 1.);
    }
}

/// The trusses' height over the deck, `t` of the way from a pier (0) to the middle of its
/// span (1).
fn chord(t: f32) -> f32 {
    12.4 - 7.6 * (t * PI * 0.5).sin().powf(0.8)
}

/// The two trusses of the span from `a` to `b`: peaked over the piers, low in the middle and
/// at the abutments, with posts, crossed ties and braces over the track.
fn trusses(s: &mut Site, a: f32, b: f32) {
    let n = 2 * s.steps((0.055 * (b - a)).round() as usize, 3, 2);
    // Its height falls all the way to an abutment, which has no tower.
    let (from, over) = if a <= -HALF {
        (1., 1.)
    } else if b >= HALF {
        (0., 1.)
    } else {
        (0., 2.)
    };
    let height = |t: f32| {
        let u = if from > 0. { 1. - t } else { over * t };
        chord(if u > 1. { 2. - u } else { u })
    };
    for z in [-2.9, 2.9] {
        let at = |k: usize, top: bool| {
            let t = k as f32 / n as f32;
            let y = if top { DECK + height(t) } else { DECK - 0.6 };
            Vec3::new(a + (b - a) * t, y, z)
        };
        for k in 0..n {
            s.beam(RUST, at(k, true), at(k + 1, true), 0.3);
            s.rod(RUST, at(k, false), at(k, true), 0.2);
            if s.near() {
                let part = s.m.part(RUST);
                wire(part, at(k, false), at(k + 1, true), 0.16);
                wire(part, at(k, true), at(k + 1, false), 0.16);
            }
        }
        s.rod(RUST, at(n, false), at(n, true), 0.2);
        s.m.collide(
            Vec3::new(0.5 * (a + b), DECK + 0.6, z),
            Vec3::new(b - a, 2.4, 0.5),
        );
    }
    if s.near() {
        for k in 0..=n {
            let t = k as f32 / n as f32;
            sway(s, a + (b - a) * t, DECK + height(t));
        }
    }
}

/// The braces over the track between the two trusses at `x`, whose chords stand at `y`.
fn sway(s: &mut Site, x: f32, y: f32) {
    let part = s.m.part(RUST);
    wire(part, Vec3::new(x, y, -2.9), Vec3::new(x, y, 2.9), 0.2);
    for z in [-2.9, 2.9] {
        wire(part, Vec3::new(x, y - 1.4, z), Vec3::new(x, y, 0.), 0.12);
    }
}
